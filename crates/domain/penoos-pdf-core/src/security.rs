//! The standard security handler (ISO 32000-2, section 7.6.4), revisions 2 to 6.
//!
//! [`SecurityHandler::open`] checks a password against the `/Encrypt` dictionary and derives the
//! file key. Strings and streams are then decrypted per object. RC4 and AES-128 use a key derived
//! from the file key, the object number and the generation; AES-256 uses the file key directly.
//! The public-key handler (`/Adobe.PubSec`) and encryption for writing are not supported.

use crate::PdfError;
use crate::crypto::aes;
use crate::crypto::md5::md5;
use crate::crypto::rc4::{rc4, rc4_in_place};
use crate::crypto::{Digest, ct_eq};
use crate::object::{Dict, Object};
use crate::saslprep::saslprep;

/// The 32-byte padding string of Algorithm 2.
pub(crate) const PAD: [u8; 32] = [
    0x28, 0xBF, 0x4E, 0x5E, 0x4E, 0x75, 0x8A, 0x41, 0x64, 0x00, 0x4E, 0x56, 0xFF, 0xFA, 0x01, 0x08,
    0x2E, 0x2E, 0x00, 0xB6, 0xD0, 0x68, 0x3E, 0x80, 0x2F, 0x0C, 0xA9, 0xFE, 0x64, 0x53, 0x69, 0x7A,
];

/// Revisions 5 and 6 accept at most 127 bytes of password.
const MAX_PASSWORD: usize = 127;
/// Algorithm 2.B runs at least 64 rounds. Beyond that it may run this many more before the file is
/// refused, so a hostile file cannot keep the hash running.
const MIN_HASH_ROUNDS: usize = 64;
const MAX_EXTRA_HASH_ROUNDS: usize = 1000;

/// How a string or stream is encrypted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Method {
    /// Stored as is (`/Identity`, or `/CFM /None`).
    Identity,
    /// RC4 with a per-object key (`/V2`).
    Rc4,
    /// AES-128 in CBC mode with a per-object key (`/AESV2`).
    AesV2,
    /// AES-256 in CBC mode with the file key (`/AESV3`).
    AesV3,
}

/// The values from the `/Encrypt` dictionary that the password checks need.
struct Params {
    revision: i64,
    o: Vec<u8>,
    u: Vec<u8>,
    oe: Vec<u8>,
    ue: Vec<u8>,
    p: i32,
    id0: Vec<u8>,
    key_len: usize,
    encrypt_metadata: bool,
}

/// Named crypt filters from `/CF`, as name and method.
type CryptFilters = Vec<(Vec<u8>, Method)>;

/// A file key and the methods that use it.
pub(crate) struct SecurityHandler {
    file_key: Vec<u8>,
    strings: Method,
    streams: Method,
    /// Named crypt filters from `/CF`. Filters with unsupported methods are left out.
    filters: CryptFilters,
    encrypt_metadata: bool,
}

fn invalid(message: &str) -> PdfError {
    PdfError::Invalid(message.to_owned())
}

impl SecurityHandler {
    /// Checks `password` against the `/Encrypt` dictionary and derives the file key. The password
    /// is tried as the user password, then as the owner password. `id0` is the first element of the
    /// trailer's `/ID` array, or empty.
    ///
    /// Fails with `PdfError::PasswordRequired` when neither validates, and with `PdfError::Invalid`
    /// for a handler, version, revision or crypt filter that is not supported.
    pub(crate) fn open(encrypt: &Dict, id0: &[u8], password: &[u8]) -> Result<Self, PdfError> {
        if !encrypt.name_is("Filter", "Standard") {
            return Err(invalid("unsupported security handler"));
        }
        let version = int(encrypt, "V").unwrap_or(0);
        let revision = int(encrypt, "R").ok_or_else(|| invalid("/Encrypt has no /R"))?;
        if !(2..=6).contains(&revision) {
            return Err(invalid("unsupported standard security revision"));
        }
        let (strings, streams, filters) = crypt_methods(encrypt, version)?;
        let uses_aes = strings == Method::AesV2 || streams == Method::AesV2;
        let key_len = if revision >= 5 {
            32
        } else if revision == 2 {
            5
        } else if uses_aes {
            16
        } else {
            let default_bits = if version >= 4 { 128 } else { 40 };
            let bits = int(encrypt, "Length").unwrap_or(default_bits);
            usize::try_from(bits / 8).unwrap_or(5).clamp(5, 16)
        };
        let encrypt_metadata = encrypt
            .get("EncryptMetadata")
            .and_then(Object::as_bool)
            .unwrap_or(true);
        let params = Params {
            revision,
            o: string(encrypt, "O"),
            u: string(encrypt, "U"),
            oe: string(encrypt, "OE"),
            ue: string(encrypt, "UE"),
            p: int(encrypt, "P").unwrap_or(0) as i32,
            id0: id0.to_vec(),
            key_len,
            encrypt_metadata,
        };
        let found = if revision >= 5 {
            params.v5_key(password)?
        } else {
            params.legacy_key(password)?
        };
        let file_key = found.ok_or(PdfError::PasswordRequired)?;
        Ok(Self {
            file_key,
            strings,
            streams,
            filters,
            encrypt_metadata,
        })
    }

    /// The method for a stream. Cross-reference streams are never encrypted. Metadata streams are
    /// not encrypted when `/EncryptMetadata` is false. A `/Crypt` filter picks a named crypt
    /// filter, and otherwise the document's `/StmF` applies.
    pub(crate) fn stream_method(&self, dict: &Dict) -> Result<Method, PdfError> {
        if dict.name_is("Type", "XRef") {
            return Ok(Method::Identity);
        }
        if dict.name_is("Type", "Metadata") && !self.encrypt_metadata {
            return Ok(Method::Identity);
        }
        if first_filter(dict) == Some(b"Crypt".as_slice()) {
            let name = first_parms(dict)
                .and_then(|p| p.get("Name"))
                .and_then(Object::as_name)
                .unwrap_or(&b"Identity"[..]);
            return self.named(name);
        }
        Ok(self.streams)
    }

    fn named(&self, name: &[u8]) -> Result<Method, PdfError> {
        if name == b"Identity" {
            return Ok(Method::Identity);
        }
        self.filters
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, m)| *m)
            .ok_or_else(|| invalid("stream uses an unknown crypt filter"))
    }

    /// Decrypts stream data that was encrypted with `method` in object `num` generation `gen`.
    pub(crate) fn decrypt_stream(
        &self,
        method: Method,
        data: &[u8],
        num: u32,
        r#gen: u16,
    ) -> Result<Vec<u8>, PdfError> {
        self.decrypt_bytes(method, data, num, r#gen)
            .ok_or_else(|| invalid("encrypted stream is malformed"))
    }

    /// Decrypts every string in `obj`, including those inside dictionaries, arrays and streams.
    /// A string that cannot be decrypted is left as it is.
    pub(crate) fn decrypt_strings(&self, obj: &mut Object, num: u32, r#gen: u16) {
        match obj {
            Object::Str(bytes) => {
                if let Some(plain) = self.decrypt_bytes(self.strings, bytes.as_slice(), num, r#gen)
                {
                    *bytes = plain;
                }
            }
            Object::Array(items) => {
                for item in items {
                    self.decrypt_strings(item, num, r#gen);
                }
            }
            Object::Dict(dict) => self.decrypt_dict(dict, num, r#gen),
            Object::Stream(stream) => self.decrypt_dict(&mut stream.dict, num, r#gen),
            _ => {}
        }
    }

    /// Decrypts the strings in a dictionary's values.
    pub(crate) fn decrypt_dict(&self, dict: &mut Dict, num: u32, r#gen: u16) {
        for value in dict.values_mut() {
            self.decrypt_strings(value, num, r#gen);
        }
    }

    fn decrypt_bytes(&self, method: Method, data: &[u8], num: u32, r#gen: u16) -> Option<Vec<u8>> {
        match method {
            Method::Identity => Some(data.to_vec()),
            Method::Rc4 => Some(rc4(&self.object_key(false, num, r#gen), data)),
            Method::AesV2 => aes::cbc_decrypt_pkcs5(&self.object_key(true, num, r#gen), data),
            Method::AesV3 => aes::cbc_decrypt_pkcs5(&self.file_key, data),
        }
    }

    fn object_key(&self, aes_key: bool, num: u32, r#gen: u16) -> Vec<u8> {
        object_key(&self.file_key, aes_key, num, r#gen)
    }
}

/// Algorithm 1: the file key, object number and generation, and for AES the salt "sAlT", are
/// hashed with MD5. The result is truncated to the file key length plus five bytes, at most 16.
pub(crate) fn object_key(file_key: &[u8], aes_key: bool, num: u32, r#gen: u16) -> Vec<u8> {
    let mut buf = file_key.to_vec();
    buf.extend_from_slice(&num.to_le_bytes()[..3]);
    buf.extend_from_slice(&r#gen.to_le_bytes());
    if aes_key {
        buf.extend_from_slice(b"sAlT");
    }
    let digest = md5(&buf);
    let len = (file_key.len() + 5).min(digest.len());
    digest[..len].to_vec()
}

impl Params {
    /// Revisions 2 to 4: the user password, padded, must derive a key that validates `/U`.
    /// Otherwise the owner password recovers the user password from `/O`, and that is checked the
    /// same way.
    fn legacy_key(&self, password: &[u8]) -> Result<Option<Vec<u8>>, PdfError> {
        if let Some(key) = self.legacy_user_check(&pad_password(password)) {
            return Ok(Some(key));
        }
        let Some(user) = self.owner_to_user(&pad_password(password)) else {
            return Ok(None);
        };
        Ok(self.legacy_user_check(&user))
    }

    /// Algorithm 2 for a padded user password, followed by Algorithm 4 (revision 2) or 5 (3 and 4)
    /// to check the result against `/U`.
    fn legacy_user_check(&self, user: &[u8; 32]) -> Option<Vec<u8>> {
        let key = self.file_key(user);
        let valid = if self.revision == 2 {
            ct_eq(&rc4(&key, &PAD), self.u.get(..32)?)
        } else {
            let mut seed = PAD.to_vec();
            seed.extend_from_slice(&self.id0);
            let mut x = rc4(&key, &md5(&seed));
            for i in 1..=19u8 {
                let round_key: Vec<u8> = key.iter().map(|b| b ^ i).collect();
                x = rc4(&round_key, &x);
            }
            ct_eq(&x, self.u.get(..16)?)
        };
        valid.then_some(key)
    }

    /// Algorithm 2: the file key from the padded user password, `/O`, `/P`, `ID[0]`, and the
    /// metadata flag. Revisions 3 and up hash the first `key_len` bytes 50 more times.
    fn file_key(&self, user: &[u8; 32]) -> Vec<u8> {
        let owner = &self.o[..self.o.len().min(32)];
        let mut buf = user.to_vec();
        buf.extend_from_slice(owner);
        buf.extend_from_slice(&self.p.to_le_bytes());
        buf.extend_from_slice(&self.id0);
        if self.revision >= 4 && !self.encrypt_metadata {
            buf.extend_from_slice(&[0xFF; 4]);
        }
        let mut digest = md5(&buf);
        if self.revision >= 3 {
            for _ in 0..50 {
                digest = md5(&digest[..self.key_len]);
            }
        }
        digest[..self.key_len].to_vec()
    }

    /// Algorithm 3: recovers the padded user password from `/O` with a padded owner password.
    fn owner_to_user(&self, owner: &[u8; 32]) -> Option<[u8; 32]> {
        let mut digest = md5(owner);
        if self.revision >= 3 {
            for _ in 0..50 {
                digest = md5(&digest);
            }
        }
        let key = &digest[..self.key_len];
        let mut data = self.o.get(..32)?.to_vec();
        if self.revision == 2 {
            rc4_in_place(key, &mut data);
        } else {
            for i in (0..=19u8).rev() {
                let round_key: Vec<u8> = key.iter().map(|b| b ^ i).collect();
                rc4_in_place(&round_key, &mut data);
            }
        }
        <[u8; 32]>::try_from(data.as_slice()).ok()
    }

    /// Revisions 5 and 6: the user check, then the owner check. Each unwraps the file key from
    /// `/UE` or `/OE` with an AES-256 key derived from the password and a key salt.
    fn v5_key(&self, password: &[u8]) -> Result<Option<Vec<u8>>, PdfError> {
        let prepared = prepare_password(password);
        let pw = &prepared[..prepared.len().min(MAX_PASSWORD)];
        if let Some(key) = self.v5_user_key(pw)? {
            return Ok(Some(key));
        }
        self.v5_owner_key(pw)
    }

    fn v5_user_key(&self, pw: &[u8]) -> Result<Option<Vec<u8>>, PdfError> {
        let (Some(u), Some(ue)) = (self.u.get(..48), self.ue.get(..32)) else {
            return Ok(None);
        };
        let check = self.hash(pw, &u[32..40], &[])?;
        if !ct_eq(&check, &u[..32]) {
            return Ok(None);
        }
        let kek = self.hash(pw, &u[40..48], &[])?;
        Ok(unwrap_file_key(&kek, ue))
    }

    fn v5_owner_key(&self, pw: &[u8]) -> Result<Option<Vec<u8>>, PdfError> {
        let (Some(o), Some(oe), Some(u)) = (self.o.get(..48), self.oe.get(..32), self.u.get(..48))
        else {
            return Ok(None);
        };
        let check = self.hash(pw, &o[32..40], u)?;
        if !ct_eq(&check, &o[..32]) {
            return Ok(None);
        }
        let kek = self.hash(pw, &o[40..48], u)?;
        Ok(unwrap_file_key(&kek, oe))
    }

    /// Revision 5 hashes with SHA-256. Revision 6 uses Algorithm 2.B.
    fn hash(&self, pw: &[u8], salt: &[u8], udata: &[u8]) -> Result<Vec<u8>, PdfError> {
        if self.revision == 5 {
            return Ok(Digest::Sha256.hash(&[pw, salt, udata]));
        }
        hash_2b(pw, salt, udata)
    }
}

/// Algorithm 2.B: repeated AES-128 encryption of the password, the running hash and `udata`. The
/// next hash function is chosen by the first 16 bytes of each encryption, taken mod 3. The loop
/// stops once it has run at least 64 rounds and the last byte of the last output is at most the
/// round count minus 32.
fn hash_2b(pw: &[u8], salt: &[u8], udata: &[u8]) -> Result<Vec<u8>, PdfError> {
    let mut k = Digest::Sha256.hash(&[pw, salt, udata]);
    let mut round = 0usize;
    loop {
        let unit = [pw, k.as_slice(), udata].concat();
        let repeated = unit.repeat(64);
        let (Some(key), Some(iv)) = (k.get(..16), k.get(16..32)) else {
            return Err(invalid("password hash state is too short"));
        };
        let iv =
            <[u8; 16]>::try_from(iv).map_err(|_| invalid("password hash state is too short"))?;
        let e = aes::cbc_encrypt(key, &iv, &repeated)
            .ok_or_else(|| invalid("password hash cipher failed"))?;
        let selector = e.iter().take(16).map(|&b| u32::from(b)).sum::<u32>() % 3;
        let next = match selector {
            0 => Digest::Sha256,
            1 => Digest::Sha384,
            _ => Digest::Sha512,
        };
        k = next.hash(&[e.as_slice()]);
        round += 1;
        let last = usize::from(e.last().copied().unwrap_or(0));
        if round >= MIN_HASH_ROUNDS && last + 32 <= round {
            break;
        }
        if round >= MIN_HASH_ROUNDS + MAX_EXTRA_HASH_ROUNDS {
            return Err(PdfError::Limit(
                "password hash exceeds its round limit".to_owned(),
            ));
        }
    }
    k.truncate(32);
    Ok(k)
}

/// Decrypts a 32-byte wrapped file key with AES-256 in CBC mode, using a zero IV and no padding.
fn unwrap_file_key(kek: &[u8], wrapped: &[u8]) -> Option<Vec<u8>> {
    aes::cbc_decrypt(kek, &[0u8; 16], wrapped)
}

/// SASLprep of a revision 5 or 6 password, which is UTF-8. A password that is not UTF-8, or that
/// SASLprep rejects, is used as given, so that a file whose producer did not prepare it still opens.
fn prepare_password(password: &[u8]) -> Vec<u8> {
    std::str::from_utf8(password)
        .ok()
        .and_then(saslprep)
        .map_or_else(|| password.to_vec(), String::into_bytes)
}

/// Pads or truncates a password to 32 bytes (Algorithm 2, step a).
pub(crate) fn pad_password(password: &[u8]) -> [u8; 32] {
    let mut out = PAD;
    let n = password.len().min(32);
    out[..n].copy_from_slice(&password[..n]);
    let rest = out.len() - n;
    out[n..].copy_from_slice(&PAD[..rest]);
    out
}

/// Resolves `/V`, `/StmF`, `/StrF` and `/CF` into the string method, the stream method and the
/// named crypt filters.
fn crypt_methods(encrypt: &Dict, version: i64) -> Result<(Method, Method, CryptFilters), PdfError> {
    match version {
        1..=3 => Ok((Method::Rc4, Method::Rc4, Vec::new())),
        4 | 5 => {
            let mut filters = Vec::new();
            if let Some(cf) = encrypt.get("CF").and_then(Object::as_dict) {
                for (name, value) in cf.iter() {
                    let cfm = value
                        .as_dict()
                        .and_then(|d| d.get("CFM"))
                        .and_then(Object::as_name);
                    let method = match cfm {
                        None | Some(b"None") => Method::Identity,
                        Some(b"V2") => Method::Rc4,
                        Some(b"AESV2") => Method::AesV2,
                        Some(b"AESV3") => Method::AesV3,
                        Some(_) => continue,
                    };
                    filters.push((name.to_vec(), method));
                }
            }
            let stm = encrypt
                .get("StmF")
                .and_then(Object::as_name)
                .unwrap_or(&b"Identity"[..]);
            let str_ = encrypt
                .get("StrF")
                .and_then(Object::as_name)
                .unwrap_or(&b"Identity"[..]);
            let streams = resolve_filter(stm, &filters)?;
            let strings = resolve_filter(str_, &filters)?;
            Ok((strings, streams, filters))
        }
        _ => Err(invalid("unsupported /V in the encryption dictionary")),
    }
}

fn resolve_filter(name: &[u8], filters: &[(Vec<u8>, Method)]) -> Result<Method, PdfError> {
    if name == b"Identity" {
        return Ok(Method::Identity);
    }
    filters
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, m)| *m)
        .ok_or_else(|| invalid("/StmF or /StrF names an unknown crypt filter"))
}

fn first_filter(dict: &Dict) -> Option<&[u8]> {
    match dict.get("Filter")? {
        Object::Name(n) => Some(n.as_slice()),
        Object::Array(items) => items.first().and_then(Object::as_name),
        _ => None,
    }
}

fn first_parms(dict: &Dict) -> Option<&Dict> {
    match dict.get("DecodeParms")? {
        Object::Dict(d) => Some(d),
        Object::Array(items) => items.first().and_then(Object::as_dict),
        _ => None,
    }
}

fn int(dict: &Dict, key: &str) -> Option<i64> {
    dict.get(key).and_then(Object::as_int)
}

/// A string entry, or empty when it is missing or not a string.
fn string(dict: &Dict, key: &str) -> Vec<u8> {
    dict.get(key)
        .and_then(Object::as_str)
        .map(<[u8]>::to_vec)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::aes::cbc_encrypt;
    use crate::object::ObjRef;
    use crate::{Document, Limits};

    const USER: &[u8] = b"user";
    const OWNER: &[u8] = b"owner";
    const ID0: &[u8] = b"penoos-test-id";

    /// Everything the encryption side produces for one file.
    struct Fields {
        o: Vec<u8>,
        u: Vec<u8>,
        oe: Vec<u8>,
        ue: Vec<u8>,
        file_key: Vec<u8>,
    }

    /// Revisions 2 to 4: Algorithm 3 builds `/O` from the owner password, Algorithm 2 derives the
    /// file key from the user password, and Algorithm 5 builds `/U`.
    fn legacy_fields(revision: i64, key_len: usize, encrypt_metadata: bool) -> Fields {
        let mut digest = md5(&pad_password(OWNER));
        if revision >= 3 {
            for _ in 0..50 {
                digest = md5(&digest);
            }
        }
        let owner_key = digest[..key_len].to_vec();
        let mut o = pad_password(USER).to_vec();
        if revision == 2 {
            rc4_in_place(&owner_key, &mut o);
        } else {
            for i in 0..=19u8 {
                let round_key: Vec<u8> = owner_key.iter().map(|b| b ^ i).collect();
                rc4_in_place(&round_key, &mut o);
            }
        }
        let params = Params {
            revision,
            o: o.clone(),
            u: Vec::new(),
            oe: Vec::new(),
            ue: Vec::new(),
            p: -4,
            id0: ID0.to_vec(),
            key_len,
            encrypt_metadata,
        };
        let file_key = params.file_key(&pad_password(USER));
        let u = if revision == 2 {
            rc4(&file_key, &PAD)
        } else {
            let mut seed = PAD.to_vec();
            seed.extend_from_slice(ID0);
            let mut x = rc4(&file_key, &md5(&seed));
            for i in 1..=19u8 {
                let round_key: Vec<u8> = file_key.iter().map(|b| b ^ i).collect();
                rc4_in_place(&round_key, &mut x);
            }
            x.resize(32, 0);
            x
        };
        Fields {
            o,
            u,
            oe: Vec::new(),
            ue: Vec::new(),
            file_key,
        }
    }

    /// Revision 6: `/U` and `/O` hold Algorithm 2.B hashes with validation and key salts, and the
    /// file key is wrapped in `/UE` and `/OE` with AES-256 under keys from the same hash.
    fn r6_fields(user: &[u8], file_key: &[u8]) -> Fields {
        let (uvs, uks, ovs, oks) = ([1u8; 8], [2u8; 8], [3u8; 8], [4u8; 8]);
        let mut u = hash_2b(user, &uvs, &[]).unwrap();
        u.extend_from_slice(&uvs);
        u.extend_from_slice(&uks);
        let ue = cbc_encrypt(&hash_2b(user, &uks, &[]).unwrap(), &[0; 16], file_key).unwrap();
        let mut o = hash_2b(OWNER, &ovs, &u).unwrap();
        o.extend_from_slice(&ovs);
        o.extend_from_slice(&oks);
        let oe = cbc_encrypt(&hash_2b(OWNER, &oks, &u).unwrap(), &[0; 16], file_key).unwrap();
        Fields {
            o,
            u,
            oe,
            ue,
            file_key: file_key.to_vec(),
        }
    }

    /// Encrypts `data` for object `num` generation `gen` as the handler would decrypt it: RC4 or
    /// AES-128 with the per-object key, or AES-256 with the file key. AES output is IV, then CBC
    /// with PKCS#5 padding.
    fn encrypt_for(file_key: &[u8], method: Method, data: &[u8], num: u32, r#gen: u16) -> Vec<u8> {
        let handler = SecurityHandler {
            file_key: file_key.to_vec(),
            strings: method,
            streams: method,
            filters: Vec::new(),
            encrypt_metadata: true,
        };
        match method {
            Method::Identity => data.to_vec(),
            Method::Rc4 => rc4(&handler.object_key(false, num, r#gen), data),
            Method::AesV2 | Method::AesV3 => {
                let key = if method == Method::AesV2 {
                    handler.object_key(true, num, r#gen)
                } else {
                    file_key.to_vec()
                };
                let iv = [0x33u8; 16];
                let mut padded = data.to_vec();
                let pad = 16 - data.len() % 16;
                padded.resize(data.len() + pad, pad as u8);
                let mut out = iv.to_vec();
                out.extend(cbc_encrypt(&key, &iv, &padded).unwrap());
                out
            }
        }
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn stream_object(num: u32, entries: &str, data: &[u8]) -> Vec<u8> {
        let mut out = format!(
            "{num} 0 obj\n<< {entries} /Length {} >>\nstream\n",
            data.len()
        )
        .into_bytes();
        out.extend_from_slice(data);
        out.extend_from_slice(b"\nendstream\nendobj\n");
        out
    }

    fn plain_object(num: u32, body: &str) -> Vec<u8> {
        format!("{num} 0 obj\n{body}\nendobj\n").into_bytes()
    }

    /// Builds a one-page file. Revision 3 uses RC4-128 (`/V 2`), revision 4 uses AESV2 through a
    /// crypt filter, and revision 6 uses AESV3. Object 4 is the page content. Object 5 is `/Info`
    /// with an encrypted title. Object 6 is XMP metadata, encrypted only when `encrypt_metadata`.
    /// Object 7 has a `/Crypt /Identity` filter, so it is stored as is.
    fn build(revision: i64, encrypt_metadata: bool) -> Vec<u8> {
        build_with_user(revision, encrypt_metadata, USER)
    }

    /// As [`build`], with `user` as the revision 6 user password.
    fn build_with_user(revision: i64, encrypt_metadata: bool, user: &[u8]) -> Vec<u8> {
        let (method, key_len) = match revision {
            3 => (Method::Rc4, 16),
            4 => (Method::AesV2, 16),
            _ => (Method::AesV3, 32),
        };
        let fields = if revision >= 6 {
            r6_fields(user, &[0x5a; 32])
        } else {
            legacy_fields(revision, key_len, encrypt_metadata)
        };
        let fk = fields.file_key.clone();
        let meta = if encrypt_metadata {
            "/EncryptMetadata true"
        } else {
            "/EncryptMetadata false"
        };
        let (o, u) = (hex(&fields.o), hex(&fields.u));
        let encrypt = match revision {
            3 => format!("<< /Filter /Standard /V 2 /R 3 /Length 128 /O <{o}> /U <{u}> /P -4 >>"),
            4 => format!(
                "<< /Filter /Standard /V 4 /R 4 /Length 128 /CF << /StdCF << /CFM /AESV2 /Length 16 >> >> \
                 /StmF /StdCF /StrF /StdCF /O <{o}> /U <{u}> /P -4 {meta} >>"
            ),
            _ => format!(
                "<< /Filter /Standard /V 5 /R 6 /Length 256 /CF << /StdCF << /CFM /AESV3 /Length 32 >> >> \
                 /StmF /StdCF /StrF /StdCF /O <{o}> /U <{u}> /OE <{}> /UE <{}> /P -4 {meta} >>",
                hex(&fields.oe),
                hex(&fields.ue)
            ),
        };

        let title = encrypt_for(&fk, method, b"Penoos title", 5, 0);
        let xmp_plain = b"Penoos xmp";
        let xmp = if encrypt_metadata {
            encrypt_for(&fk, method, xmp_plain, 6, 0)
        } else {
            xmp_plain.to_vec()
        };
        let content = encrypt_for(&fk, method, b"BT (Penoos secret text) Tj ET", 4, 0);

        let bodies: Vec<Vec<u8>> = vec![
            plain_object(1, "<< /Type /Catalog /Pages 2 0 R /Metadata 6 0 R >>"),
            plain_object(2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>"),
            plain_object(
                3,
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R >>",
            ),
            stream_object(4, "", &content),
            plain_object(5, &format!("<< /Title <{}> >>", hex(&title))),
            stream_object(6, "/Type /Metadata /Subtype /XML", &xmp),
            stream_object(
                7,
                "/Filter /Crypt /DecodeParms << /Name /Identity >>",
                b"Penoos identity",
            ),
            plain_object(8, &encrypt),
        ];
        let mut out = b"%PDF-1.7\n".to_vec();
        let mut offsets = vec![0usize];
        for body in &bodies {
            offsets.push(out.len());
            out.extend_from_slice(body);
        }
        let xref_at = out.len();
        let size = offsets.len();
        out.extend_from_slice(format!("xref\n0 {size}\n0000000000 65535 f \n").as_bytes());
        for offset in &offsets[1..] {
            out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
        }
        let id = hex(ID0);
        out.extend_from_slice(
            format!(
                "trailer\n<< /Size {size} /Root 1 0 R /Info 5 0 R /Encrypt 8 0 R /ID [<{id}> <{id}>] >>\nstartxref\n{xref_at}\n%%EOF\n"
            )
            .as_bytes(),
        );
        out
    }

    fn content_of(doc: &Document<'_>, num: u32) -> Vec<u8> {
        let object = doc
            .object(ObjRef { num, r#gen: 0 })
            .expect("object resolves");
        let stream = object.as_stream().expect("object is a stream");
        doc.stream_data(stream).expect("stream decodes")
    }

    fn title_of(doc: &Document<'_>) -> Vec<u8> {
        let Some(Object::Ref(info)) = doc.trailer().get("Info").cloned() else {
            panic!("trailer has no /Info reference");
        };
        let object = doc.object(info).expect("/Info resolves");
        object
            .as_dict()
            .and_then(|d| d.get("Title"))
            .and_then(Object::as_str)
            .expect("/Title is a string")
            .to_vec()
    }

    #[test]
    fn revision_3_opens_with_user_or_owner_and_refuses_others() {
        let bytes = build(3, true);
        assert_eq!(
            Document::open(&bytes, Limits::default()).err(),
            Some(PdfError::PasswordRequired)
        );
        for password in [USER, OWNER] {
            let doc = Document::open_with_password(&bytes, Limits::default(), password).unwrap();
            assert_eq!(content_of(&doc, 4), b"BT (Penoos secret text) Tj ET");
            assert_eq!(title_of(&doc), b"Penoos title");
        }
        assert_eq!(
            Document::open_with_password(&bytes, Limits::default(), b"guess").err(),
            Some(PdfError::PasswordRequired)
        );
    }

    #[test]
    fn revision_4_decrypts_metadata_only_when_it_is_encrypted() {
        let encrypted = build(4, true);
        let doc = Document::open_with_password(&encrypted, Limits::default(), USER).unwrap();
        assert_eq!(content_of(&doc, 6), b"Penoos xmp");

        let bytes = build(4, false);
        let doc = Document::open_with_password(&bytes, Limits::default(), USER).unwrap();
        assert_eq!(content_of(&doc, 6), b"Penoos xmp");
        assert_eq!(content_of(&doc, 4), b"BT (Penoos secret text) Tj ET");
        assert_eq!(title_of(&doc), b"Penoos title");
        assert_eq!(content_of(&doc, 7), b"Penoos identity");
    }

    #[test]
    fn revision_6_decrypts_with_aes_256_for_both_passwords() {
        let bytes = build(6, true);
        for password in [USER, OWNER] {
            let doc = Document::open_with_password(&bytes, Limits::default(), password).unwrap();
            assert_eq!(content_of(&doc, 4), b"BT (Penoos secret text) Tj ET");
            assert_eq!(title_of(&doc), b"Penoos title");
        }
        assert_eq!(
            Document::open_with_password(&bytes, Limits::default(), b"guess").err(),
            Some(PdfError::PasswordRequired)
        );
    }

    #[test]
    fn revision_6_prepares_the_password_with_saslprep() {
        let bytes = build_with_user(6, true, "pass word".as_bytes());
        for password in ["pass word", "pass\u{00A0}word", "pass\u{00AD}\u{3000}word"] {
            let doc = Document::open_with_password(&bytes, Limits::default(), password.as_bytes());
            let doc = doc.unwrap_or_else(|_| panic!("{password:?} should open"));
            assert_eq!(title_of(&doc), b"Penoos title");
        }
        assert_eq!(
            Document::open_with_password(&bytes, Limits::default(), "pass\u{0085}word".as_bytes())
                .err(),
            Some(PdfError::PasswordRequired)
        );
    }

    #[test]
    fn revision_6_uses_a_prohibited_password_as_given() {
        let password = "pa\u{0085}ss".as_bytes();
        let bytes = build_with_user(6, true, password);
        let doc = Document::open_with_password(&bytes, Limits::default(), password).unwrap();
        assert_eq!(title_of(&doc), b"Penoos title");
    }
}
