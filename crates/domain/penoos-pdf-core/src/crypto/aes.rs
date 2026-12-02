//! AES-128 and AES-256 (FIPS 197) in CBC mode. Decryption serves the standard security handler.
//! Encryption is used only by the revision 6 password hash (ISO 32000-2, Algorithm 2.B), so no
//! PDF writing path depends on it.
//!
//! The tables are computed at compile time from the field definition, so none are typed by hand.
//! The implementation uses table lookups and is not constant-time.

const fn gmul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0u8;
    while b != 0 {
        if b & 1 != 0 {
            p ^= a;
        }
        let carry = a & 0x80;
        a <<= 1;
        if carry != 0 {
            a ^= 0x1b;
        }
        b >>= 1;
    }
    p
}

/// Multiplicative inverse in GF(2^8), as `a^254`. Zero maps to zero.
const fn gf_inverse(a: u8) -> u8 {
    if a == 0 {
        return 0;
    }
    let mut result = 1u8;
    let mut base = a;
    let mut e = 254u8;
    while e > 0 {
        if e & 1 != 0 {
            result = gmul(result, base);
        }
        base = gmul(base, base);
        e >>= 1;
    }
    result
}

const fn build_sbox() -> [u8; 256] {
    let mut s = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        let b = gf_inverse(i as u8);
        s[i] = b ^ b.rotate_left(1) ^ b.rotate_left(2) ^ b.rotate_left(3) ^ b.rotate_left(4) ^ 0x63;
        i += 1;
    }
    s
}

const fn build_inv_sbox(sbox: &[u8; 256]) -> [u8; 256] {
    let mut inv = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        inv[sbox[i] as usize] = i as u8;
        i += 1;
    }
    inv
}

const fn build_mul(c: u8) -> [u8; 256] {
    let mut t = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        t[i] = gmul(i as u8, c);
        i += 1;
    }
    t
}

static SBOX: [u8; 256] = build_sbox();
static INV_SBOX: [u8; 256] = build_inv_sbox(&build_sbox());
static MUL2: [u8; 256] = build_mul(2);
static MUL3: [u8; 256] = build_mul(3);
static MUL9: [u8; 256] = build_mul(9);
static MUL11: [u8; 256] = build_mul(11);
static MUL13: [u8; 256] = build_mul(13);
static MUL14: [u8; 256] = build_mul(14);

/// An expanded AES key. Holds 11 round keys for AES-128 and 15 for AES-256.
pub(crate) struct Aes {
    round_keys: Vec<[u8; 16]>,
}

impl Aes {
    /// Expands a 16-byte (AES-128) or 32-byte (AES-256) key. Any other length yields `None`.
    pub(crate) fn new(key: &[u8]) -> Option<Self> {
        let nk = match key.len() {
            16 => 4usize,
            32 => 8,
            _ => return None,
        };
        let total = 4 * (nk + 7);
        let (words, _) = key.as_chunks::<4>();
        let mut w: Vec<[u8; 4]> = Vec::with_capacity(total);
        w.extend_from_slice(words);
        let mut rcon = 1u8;
        for i in nk..total {
            let mut t = w[i - 1];
            if i % nk == 0 {
                t = [
                    SBOX[usize::from(t[1])] ^ rcon,
                    SBOX[usize::from(t[2])],
                    SBOX[usize::from(t[3])],
                    SBOX[usize::from(t[0])],
                ];
                rcon = gmul(rcon, 2);
            } else if nk > 6 && i % nk == 4 {
                t = t.map(|b| SBOX[usize::from(b)]);
            }
            let prev = w[i - nk];
            w.push(std::array::from_fn(|j| prev[j] ^ t[j]));
        }
        let round_keys = w
            .as_chunks::<4>()
            .0
            .iter()
            .map(|words| {
                let mut rk = [0u8; 16];
                for (j, word) in words.iter().enumerate() {
                    rk[4 * j..4 * j + 4].copy_from_slice(word);
                }
                rk
            })
            .collect();
        Some(Self { round_keys })
    }

    /// Encrypts one 16-byte block.
    pub(crate) fn encrypt_block(&self, input: &[u8; 16]) -> [u8; 16] {
        let nr = self.round_keys.len() - 1;
        let mut s = *input;
        xor_block(&mut s, &self.round_keys[0]);
        for (round, key) in self.round_keys.iter().enumerate().take(nr + 1).skip(1) {
            for b in s.iter_mut() {
                *b = SBOX[usize::from(*b)];
            }
            shift_rows(&mut s);
            if round != nr {
                mix_columns(&mut s);
            }
            xor_block(&mut s, key);
        }
        s
    }

    /// Decrypts one 16-byte block.
    pub(crate) fn decrypt_block(&self, input: &[u8; 16]) -> [u8; 16] {
        let nr = self.round_keys.len() - 1;
        let mut s = *input;
        xor_block(&mut s, &self.round_keys[nr]);
        for round in (1..nr).rev() {
            inv_shift_rows(&mut s);
            for b in s.iter_mut() {
                *b = INV_SBOX[usize::from(*b)];
            }
            xor_block(&mut s, &self.round_keys[round]);
            inv_mix_columns(&mut s);
        }
        inv_shift_rows(&mut s);
        for b in s.iter_mut() {
            *b = INV_SBOX[usize::from(*b)];
        }
        xor_block(&mut s, &self.round_keys[0]);
        s
    }
}

/// CBC-decrypts whole blocks of `data` with `iv`. No padding is removed. `None` when the key length
/// is wrong or `data` is not a multiple of 16 bytes.
pub(crate) fn cbc_decrypt(key: &[u8], iv: &[u8; 16], data: &[u8]) -> Option<Vec<u8>> {
    if !data.len().is_multiple_of(16) {
        return None;
    }
    let aes = Aes::new(key)?;
    let mut out = Vec::with_capacity(data.len());
    let mut prev = *iv;
    for block in data.as_chunks::<16>().0 {
        let mut plain = aes.decrypt_block(block);
        xor_block(&mut plain, &prev);
        out.extend_from_slice(&plain);
        prev = *block;
    }
    Some(out)
}

/// CBC-encrypts whole blocks of `data` with `iv`. No padding is added.
pub(crate) fn cbc_encrypt(key: &[u8], iv: &[u8; 16], data: &[u8]) -> Option<Vec<u8>> {
    if !data.len().is_multiple_of(16) {
        return None;
    }
    let aes = Aes::new(key)?;
    let mut out = Vec::with_capacity(data.len());
    let mut prev = *iv;
    for chunk in data.as_chunks::<16>().0 {
        let mut block = *chunk;
        xor_block(&mut block, &prev);
        prev = aes.encrypt_block(&block);
        out.extend_from_slice(&prev);
    }
    Some(out)
}

/// PKCS#5-pads `data`, CBC-encrypts it with `iv`, and returns the IV followed by the ciphertext,
/// the layout that [`cbc_decrypt_pkcs5`] reads. `None` only for a bad key length.
pub(crate) fn cbc_encrypt_pkcs5(key: &[u8], iv: &[u8; 16], data: &[u8]) -> Option<Vec<u8>> {
    let pad = 16 - data.len() % 16;
    let mut padded = data.to_vec();
    padded.resize(data.len() + pad, pad as u8);
    let body = cbc_encrypt(key, iv, &padded)?;
    let mut out = Vec::with_capacity(16 + body.len());
    out.extend_from_slice(iv);
    out.extend_from_slice(&body);
    Some(out)
}

/// Decrypts `data` whose first 16 bytes are the IV, then removes PKCS#5 padding. Returns `None`
/// for a bad key length, a body that is not whole blocks, or invalid padding. An empty body after
/// the IV yields an empty result.
pub(crate) fn cbc_decrypt_pkcs5(key: &[u8], data: &[u8]) -> Option<Vec<u8>> {
    let (iv, body) = data.split_first_chunk::<16>()?;
    let mut out = cbc_decrypt(key, iv, body)?;
    let Some(&last) = out.last() else {
        return Some(out);
    };
    let pad = usize::from(last);
    if pad == 0 || pad > 16 || pad > out.len() {
        return None;
    }
    if out[out.len() - pad..]
        .iter()
        .any(|&b| usize::from(b) != pad)
    {
        return None;
    }
    out.truncate(out.len() - pad);
    Some(out)
}

fn xor_block(a: &mut [u8; 16], b: &[u8; 16]) {
    for (x, y) in a.iter_mut().zip(b) {
        *x ^= y;
    }
}

/// Row `r` of the column-major state is rotated left by `r` positions.
fn shift_rows(s: &mut [u8; 16]) {
    let old = *s;
    for r in 0..4 {
        for c in 0..4 {
            s[r + 4 * c] = old[r + 4 * ((c + r) % 4)];
        }
    }
}

fn inv_shift_rows(s: &mut [u8; 16]) {
    let old = *s;
    for r in 0..4 {
        for c in 0..4 {
            s[r + 4 * ((c + r) % 4)] = old[r + 4 * c];
        }
    }
}

fn mix_columns(s: &mut [u8; 16]) {
    for col in s.as_chunks_mut::<4>().0 {
        let a = [col[0], col[1], col[2], col[3]];
        let (a0, a1, a2, a3) = (
            usize::from(a[0]),
            usize::from(a[1]),
            usize::from(a[2]),
            usize::from(a[3]),
        );
        col[0] = MUL2[a0] ^ MUL3[a1] ^ a[2] ^ a[3];
        col[1] = a[0] ^ MUL2[a1] ^ MUL3[a2] ^ a[3];
        col[2] = a[0] ^ a[1] ^ MUL2[a2] ^ MUL3[a3];
        col[3] = MUL3[a0] ^ a[1] ^ a[2] ^ MUL2[a3];
    }
}

fn inv_mix_columns(s: &mut [u8; 16]) {
    for col in s.as_chunks_mut::<4>().0 {
        let a = [col[0], col[1], col[2], col[3]];
        let (a0, a1, a2, a3) = (
            usize::from(a[0]),
            usize::from(a[1]),
            usize::from(a[2]),
            usize::from(a[3]),
        );
        col[0] = MUL14[a0] ^ MUL11[a1] ^ MUL13[a2] ^ MUL9[a3];
        col[1] = MUL9[a0] ^ MUL14[a1] ^ MUL11[a2] ^ MUL13[a3];
        col[2] = MUL13[a0] ^ MUL9[a1] ^ MUL14[a2] ^ MUL11[a3];
        col[3] = MUL11[a0] ^ MUL13[a1] ^ MUL9[a2] ^ MUL14[a3];
    }
}

#[cfg(test)]
mod tests {
    use super::{cbc_decrypt, cbc_decrypt_pkcs5, cbc_encrypt, cbc_encrypt_pkcs5, Aes};

    fn unhex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap_or(0))
            .collect()
    }

    fn block(s: &str) -> [u8; 16] {
        unhex(s).try_into().unwrap_or([0; 16])
    }

    /// FIPS 197, appendix C.1 and C.3: plaintext 00112233...ff under keys 000102...0f and
    /// 000102...1f.
    #[test]
    fn fips197_block_vectors() {
        let plain = block("00112233445566778899aabbccddeeff");
        let key128 = unhex("000102030405060708090a0b0c0d0e0f");
        let aes128 = Aes::new(&key128).unwrap();
        let c128 = block("69c4e0d86a7b0430d8cdb78070b4c55a");
        assert_eq!(aes128.encrypt_block(&plain), c128);
        assert_eq!(aes128.decrypt_block(&c128), plain);

        let key256 = unhex("000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f");
        let aes256 = Aes::new(&key256).unwrap();
        let c256 = block("8ea2b7ca516745bfeafc49904b496089");
        assert_eq!(aes256.encrypt_block(&plain), c256);
        assert_eq!(aes256.decrypt_block(&c256), plain);
    }

    #[test]
    fn rejects_other_key_lengths() {
        assert!(Aes::new(&[0u8; 24]).is_none());
        assert!(Aes::new(&[]).is_none());
    }

    /// NIST SP 800-38A, F.2.2 (AES-128 CBC) and F.2.6 (AES-256 CBC), first two blocks.
    #[test]
    fn sp800_38a_cbc_vectors() {
        let iv = block("000102030405060708090a0b0c0d0e0f");
        let plain = unhex("6bc1bee22e409f96e93d7e117393172aae2d8a571e03ac9c9eb76fac45af8e51");
        let key128 = unhex("2b7e151628aed2a6abf7158809cf4f3c");
        let cipher128 = unhex("7649abac8119b246cee98e9b12e9197d5086cb9b507219ee95db113a917678b2");
        assert_eq!(cbc_decrypt(&key128, &iv, &cipher128).unwrap(), plain);
        assert_eq!(cbc_encrypt(&key128, &iv, &plain).unwrap(), cipher128);

        let key256 = unhex("603deb1015ca71be2b73aef0857d77811f352c073b6108d72d9810a30914dff4");
        let cipher256 = unhex("f58c4c04d6e5f1ba779eabfb5f7bfbd69cfc4e967edb808d679f777bc6702c7d");
        assert_eq!(cbc_decrypt(&key256, &iv, &cipher256).unwrap(), plain);
    }

    #[test]
    fn pkcs5_padding_is_removed() {
        let key = unhex("000102030405060708090a0b0c0d0e0f");
        let iv = [7u8; 16];
        let mut padded = b"hello".to_vec();
        padded.extend_from_slice(&[11u8; 11]);
        let mut data = iv.to_vec();
        data.extend(cbc_encrypt(&key, &iv, &padded).unwrap());
        assert_eq!(cbc_decrypt_pkcs5(&key, &data).unwrap(), b"hello");

        let mut bad = b"hello".to_vec();
        bad.extend_from_slice(&[0u8; 10]);
        bad.push(11);
        let mut data = iv.to_vec();
        data.extend(cbc_encrypt(&key, &iv, &bad).unwrap());
        assert_eq!(cbc_decrypt_pkcs5(&key, &data), None);
    }

    #[test]
    fn pkcs5_encrypt_round_trips_through_decrypt() {
        let key = unhex("000102030405060708090a0b0c0d0e0f");
        let iv = [9u8; 16];
        for len in [0usize, 1, 15, 16, 17, 40] {
            let data: Vec<u8> = (0..len as u8).collect();
            let enc = cbc_encrypt_pkcs5(&key, &iv, &data).unwrap();
            assert_eq!(enc.len(), 16 + (len / 16 + 1) * 16);
            assert_eq!(&enc[..16], &iv);
            assert_eq!(cbc_decrypt_pkcs5(&key, &enc).unwrap(), data);
        }
    }

    #[test]
    fn rejects_partial_blocks() {
        let key = unhex("000102030405060708090a0b0c0d0e0f");
        assert!(cbc_decrypt(&key, &[0; 16], &[0u8; 15]).is_none());
        assert!(cbc_decrypt_pkcs5(&key, &[0u8; 20]).is_none());
        assert!(cbc_decrypt_pkcs5(&key, &[0u8; 8]).is_none());
    }
}
