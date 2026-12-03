//! Primitives for the standard security handler: MD5, RC4, SHA-2 and AES, implemented on `std`
//! alone and tested against published vectors. They are not constant-time, so they must not be
//! used to protect secrets on a shared host; they only derive keys and decrypt a document.

pub(crate) mod aes;
pub(crate) mod md5;
pub(crate) mod rc4;
pub(crate) mod sha2;

/// A SHA-2 hash function, chosen at run time. Lets Algorithm 2.B pick its digest by value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Digest {
    Sha256,
    Sha384,
    Sha512,
}

impl Digest {
    /// Hashes the concatenation of `parts`.
    pub(crate) fn hash(self, parts: &[&[u8]]) -> Vec<u8> {
        let mut data = Vec::with_capacity(parts.iter().map(|p| p.len()).sum());
        for part in parts {
            data.extend_from_slice(part);
        }
        match self {
            Self::Sha256 => sha2::sha256(&data).to_vec(),
            Self::Sha384 => sha2::sha384(&data).to_vec(),
            Self::Sha512 => sha2::sha512(&data).to_vec(),
        }
    }
}

/// Compares two byte strings without returning early on the first difference.
pub(crate) fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

#[cfg(test)]
mod tests {
    use super::{Digest, ct_eq};

    #[test]
    fn digest_hashes_the_concatenation() {
        let whole = Digest::Sha256.hash(&[b"abc"]);
        let split = Digest::Sha256.hash(&[b"a", b"", b"bc"]);
        assert_eq!(whole, split);
        assert_eq!(Digest::Sha256.hash(&[b""]).len(), 32);
        assert_eq!(Digest::Sha384.hash(&[b""]).len(), 48);
        assert_eq!(Digest::Sha512.hash(&[b""]).len(), 64);
    }

    #[test]
    fn ct_eq_requires_equal_length_and_content() {
        assert!(ct_eq(b"same", b"same"));
        assert!(!ct_eq(b"same", b"sane"));
        assert!(!ct_eq(b"same", b"sam"));
    }
}
