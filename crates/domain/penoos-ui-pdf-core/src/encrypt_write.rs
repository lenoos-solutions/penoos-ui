//! Encryption on write: a full rewrite of a file with the standard security handler, revision 4
//! (`/V 4`, `/R 4`). Strings and streams use AES-128 in CBC mode with a per-object key
//! (`/CFM /AESV2`, crypt filter `/StdCF`).
//!
//! Only revision 4 is written. Revision 6 (AES-256) needs the Algorithm 2.B hash on the writing
//! side, which is not implemented, so a request for it is not offered. A source file may use any
//! revision that [`Document::open_with_password`] accepts.
//!
//! The output is a classic cross-reference table. Objects keep their numbers and generations.
//! Object streams and cross-reference streams are not copied; their members
//! are written as plain objects. The source's `/Encrypt` object is dropped. The passwords are only
//! borrowed for the call and are not kept.

use crate::crypto::aes::cbc_encrypt_pkcs5;
use crate::crypto::md5::md5;
use crate::crypto::rc4::rc4;
use crate::object::{Dict, ObjRef, Object};
use crate::object_text::{write_dict, write_object};
use crate::security::{PAD, object_key, pad_password};
use crate::xref::Entry;
use crate::{Document, Limits, PdfError};

/// The file key length for AES-128, in bytes.
const KEY_LEN: usize = 16;

/// A source of random bytes, supplied by the caller. The library keeps no global generator.
pub trait RandomSource {
    /// Fills `buf` with random bytes. Used for the file ID when the source has none, for the IV of
    /// each string and stream, and for the padding of `/U`.
    fn fill(&mut self, buf: &mut [u8]);
}

/// What [`encrypt_document`] writes.
pub struct EncryptOptions<'a> {
    /// The user password, needed to open the output. Passwords longer than 32 bytes are cut to 32.
    pub user_password: &'a [u8],
    /// The owner password, which can change the permissions. Empty means the user password.
    pub owner_password: &'a [u8],
    /// The password that opens the source, when the source is encrypted. Empty otherwise.
    pub source_password: &'a [u8],
    /// The `/P` permission bits. `-4` allows everything.
    pub permissions: i32,
    /// Where random bytes come from.
    pub rng: &'a mut dyn RandomSource,
}

/// Rewrites `bytes` encrypted with the standard security handler, revision 4 and AES-128, and
/// returns the new file.
///
/// Fails with `PdfError::PasswordRequired` when the source is encrypted and
/// `options.source_password` does not open it, with `PdfError::Invalid` when the source has no
/// `/Root` or an object cannot be read, and with the parser's limit errors for an oversized source.
pub fn encrypt_document(bytes: &[u8], options: EncryptOptions<'_>) -> Result<Vec<u8>, PdfError> {
    let EncryptOptions {
        user_password,
        owner_password,
        source_password,
        permissions,
        rng,
    } = options;
    let doc = Document::open_with_password(bytes, Limits::default(), source_password)?;
    let Some(Object::Ref(root)) = doc.trailer().get("Root").cloned() else {
        return Err(invalid("the trailer has no /Root reference"));
    };
    let id = match original_id(&doc)? {
        Some(pair) => pair,
        None => {
            let mut fresh = [0u8; 16];
            rng.fill(&mut fresh);
            vec![fresh.to_vec(), fresh.to_vec()]
        }
    };

    let user = pad_password(user_password);
    let owner_source = if owner_password.is_empty() {
        user_password
    } else {
        owner_password
    };
    let owner = owner_value(&pad_password(owner_source), &user);
    let key = file_key(&user, &owner, permissions, &id[0]);
    let user_check = user_value(&key, &id[0], rng);

    let mut encrypt = Dict::new();
    let mut std_cf = Dict::new();
    std_cf.insert(b"CFM".to_vec(), Object::Name(b"AESV2".to_vec()));
    std_cf.insert(b"AuthEvent".to_vec(), Object::Name(b"DocOpen".to_vec()));
    std_cf.insert(b"Length".to_vec(), Object::Int(16));
    let mut cf = Dict::new();
    cf.insert(b"StdCF".to_vec(), Object::Dict(std_cf));
    encrypt.insert(b"Filter".to_vec(), Object::Name(b"Standard".to_vec()));
    encrypt.insert(b"V".to_vec(), Object::Int(4));
    encrypt.insert(b"R".to_vec(), Object::Int(4));
    encrypt.insert(b"Length".to_vec(), Object::Int(128));
    encrypt.insert(b"CF".to_vec(), Object::Dict(cf));
    encrypt.insert(b"StmF".to_vec(), Object::Name(b"StdCF".to_vec()));
    encrypt.insert(b"StrF".to_vec(), Object::Name(b"StdCF".to_vec()));
    encrypt.insert(b"O".to_vec(), Object::Str(owner.to_vec()));
    encrypt.insert(b"U".to_vec(), Object::Str(user_check.to_vec()));
    encrypt.insert(b"P".to_vec(), Object::Int(i64::from(permissions)));

    let encrypt_num = match doc.trailer().get("Encrypt") {
        Some(Object::Ref(r)) => Some(r.num),
        _ => None,
    };
    let mut nums: Vec<u32> = doc
        .xref
        .iter()
        .filter(|(num, entry)| {
            **num != 0 && !matches!(entry, Entry::Free) && Some(**num) != encrypt_num
        })
        .map(|(num, _)| *num)
        .collect();
    nums.sort_unstable();

    let (major, minor) = doc.version();
    let mut out = format!("%PDF-{major}.{minor}\n%").into_bytes();
    out.extend_from_slice(&[0xE2, 0xE3, 0xCF, 0xD3, b'\n']);
    let mut written: Vec<(u32, u16, usize)> = Vec::with_capacity(nums.len());
    for num in nums {
        let r#gen = match doc.xref.get(&num) {
            Some(Entry::Offset(at)) => gen_at(bytes, *at),
            _ => 0,
        };
        let mut object = (*doc.object(ObjRef { num, r#gen })?).clone();
        if is_structure_stream(&object) {
            continue;
        }
        encrypt_value(&mut object, &object_key(&key, true, num, r#gen), rng)?;
        written.push((num, r#gen, out.len()));
        out.extend_from_slice(format!("{num} {gen} obj\n").as_bytes());
        match object {
            Object::Stream(stream) => {
                let mut text = String::new();
                write_dict(&mut text, &stream.dict)?;
                out.extend_from_slice(text.as_bytes());
                out.extend_from_slice(b"\nstream\n");
                out.extend_from_slice(&stream.data);
                out.extend_from_slice(b"\nendstream\nendobj\n");
            }
            other => {
                let mut text = String::new();
                write_object(&mut text, &other)?;
                out.extend_from_slice(text.as_bytes());
                out.extend_from_slice(b"\nendobj\n");
            }
        }
    }

    let size = written
        .iter()
        .map(|(num, _, _)| u64::from(*num) + 1)
        .max()
        .unwrap_or(1);
    let size_usize = usize::try_from(size).map_err(|_| invalid("object numbers are too large"))?;
    let mut table: Vec<Option<(u16, usize)>> = vec![None; size_usize];
    for (num, r#gen, at) in &written {
        table[*num as usize] = Some((*r#gen, *at));
    }
    let xref_at = out.len();
    out.extend_from_slice(format!("xref\n0 {size}\n").as_bytes());
    out.extend_from_slice(b"0000000000 65535 f \n");
    for entry in table.iter().skip(1) {
        match entry {
            Some((r#gen, at)) => {
                out.extend_from_slice(format!("{at:010} {gen:05} n \n").as_bytes())
            }
            None => out.extend_from_slice(b"0000000000 00000 f \n"),
        }
    }

    let mut trailer = Dict::new();
    trailer.insert(b"Size".to_vec(), Object::Int(size as i64));
    trailer.insert(b"Root".to_vec(), Object::Ref(root));
    if let Some(info) = doc.trailer().get("Info") {
        trailer.insert(b"Info".to_vec(), info.clone());
    }
    trailer.insert(
        b"ID".to_vec(),
        Object::Array(id.into_iter().map(Object::Str).collect()),
    );
    trailer.insert(b"Encrypt".to_vec(), Object::Dict(encrypt));
    let mut trailer_text = String::new();
    write_dict(&mut trailer_text, &trailer)?;
    out.extend_from_slice(
        format!("trailer\n{trailer_text}\nstartxref\n{xref_at}\n%%EOF\n").as_bytes(),
    );
    Ok(out)
}

/// The two strings of the source's `/ID`, when it has both.
fn original_id(doc: &Document<'_>) -> Result<Option<Vec<Vec<u8>>>, PdfError> {
    let Some(id) = doc.trailer().get("ID") else {
        return Ok(None);
    };
    let Object::Array(items) = doc.resolve_value(id)? else {
        return Ok(None);
    };
    let mut out = Vec::new();
    for item in items.iter().take(2) {
        if let Object::Str(bytes) = doc.resolve_value(item)? {
            out.push(bytes);
        }
    }
    Ok((out.len() == 2).then_some(out))
}

/// The generation number of the object header `N G obj` at `at`, or 0 when it cannot be read.
fn gen_at(data: &[u8], at: usize) -> u16 {
    let Some(rest) = data.get(at..) else {
        return 0;
    };
    let mut tokens = rest
        .split(|b| b.is_ascii_whitespace())
        .filter(|token| !token.is_empty());
    tokens.next();
    tokens
        .next()
        .and_then(|token| std::str::from_utf8(token).ok())
        .and_then(|token| token.parse().ok())
        .unwrap_or(0)
}

/// Xref streams and object streams are not copied, because their contents are rebuilt.
fn is_structure_stream(object: &Object) -> bool {
    match object {
        Object::Stream(stream) => {
            stream.dict.name_is("Type", "XRef") || stream.dict.name_is("Type", "ObjStm")
        }
        _ => false,
    }
}

/// Replaces every string in `value` with its encrypted form, and every stream's data with the
/// encrypted data and a `/Length` that matches it.
fn encrypt_value(
    value: &mut Object,
    key: &[u8],
    rng: &mut dyn RandomSource,
) -> Result<(), PdfError> {
    match value {
        Object::Str(bytes) => *bytes = encrypt_bytes(key, bytes, rng)?,
        Object::Array(items) => {
            for item in items {
                encrypt_value(item, key, rng)?;
            }
        }
        Object::Dict(dict) => encrypt_dict(dict, key, rng)?,
        Object::Stream(stream) => {
            encrypt_dict(&mut stream.dict, key, rng)?;
            stream.data = encrypt_bytes(key, &stream.data, rng)?;
            stream
                .dict
                .insert(b"Length".to_vec(), Object::Int(stream.data.len() as i64));
        }
        _ => {}
    }
    Ok(())
}

fn encrypt_dict(dict: &mut Dict, key: &[u8], rng: &mut dyn RandomSource) -> Result<(), PdfError> {
    for value in dict.values_mut() {
        encrypt_value(value, key, rng)?;
    }
    Ok(())
}

/// AES-128-CBC with PKCS#5 padding and a fresh IV, returned as IV then ciphertext.
fn encrypt_bytes(key: &[u8], data: &[u8], rng: &mut dyn RandomSource) -> Result<Vec<u8>, PdfError> {
    let mut iv = [0u8; 16];
    rng.fill(&mut iv);
    cbc_encrypt_pkcs5(key, &iv, data).ok_or_else(|| invalid("the object key has the wrong length"))
}

fn xor_key(key: &[u8], i: u8) -> Vec<u8> {
    key.iter().map(|b| b ^ i).collect()
}

/// Algorithm 3: the owner value `/O`, which holds the padded user password encrypted under a key
/// derived from the padded owner password.
fn owner_value(owner: &[u8; 32], user: &[u8; 32]) -> [u8; 32] {
    let mut digest = md5(owner);
    for _ in 0..50 {
        digest = md5(&digest);
    }
    let key = &digest[..KEY_LEN];
    let mut data = user.to_vec();
    for i in 0..=19u8 {
        data = rc4(&xor_key(key, i), &data);
    }
    let mut out = [0u8; 32];
    out.copy_from_slice(&data[..32]);
    out
}

/// Algorithm 2: the file key from the padded user password, `/O`, `/P` and the first `/ID` string.
fn file_key(user: &[u8; 32], owner: &[u8; 32], permissions: i32, id0: &[u8]) -> Vec<u8> {
    let mut buf = user.to_vec();
    buf.extend_from_slice(owner);
    buf.extend_from_slice(&permissions.to_le_bytes());
    buf.extend_from_slice(id0);
    let mut digest = md5(&buf);
    for _ in 0..50 {
        digest = md5(&digest[..KEY_LEN]);
    }
    digest[..KEY_LEN].to_vec()
}

/// Algorithm 5: the user value `/U`. The first 16 bytes are the check value, and the remaining 16
/// are random padding.
fn user_value(key: &[u8], id0: &[u8], rng: &mut dyn RandomSource) -> [u8; 32] {
    let mut seed = PAD.to_vec();
    seed.extend_from_slice(id0);
    let mut x = rc4(key, &md5(&seed));
    for i in 1..=19u8 {
        x = rc4(&xor_key(key, i), &x);
    }
    let mut out = [0u8; 32];
    out[..KEY_LEN].copy_from_slice(&x[..KEY_LEN]);
    rng.fill(&mut out[KEY_LEN..]);
    out
}

fn invalid(message: &str) -> PdfError {
    PdfError::Invalid(message.to_owned())
}
