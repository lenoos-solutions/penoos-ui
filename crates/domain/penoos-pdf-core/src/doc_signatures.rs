//! Digital signature status: the signature dictionaries of the AcroForm, their byte ranges, and the
//! SHA-256 of the signed bytes.
//!
//! This is a structural check only. The PKCS#7 or CAdES signature value is not verified, and no
//! certificate chain is built, so a [`SignatureStatus`] never says that a signature is valid.
//! [`SignatureStatus::unverified`] always names the two checks that were not run.

use crate::Document;
use crate::crypto::sha2::sha256;
use crate::object::Dict;

/// A check that this crate does not run, so its outcome is unknown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unverified {
    /// The signature value (PKCS#7 or CAdES) was not checked against the signed bytes.
    SignatureNotVerified,
    /// The signer's certificate chain was not built or checked, so trust in the signer is unknown.
    ChainNotVerified,
}

/// The structural status of one signature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignatureStatus {
    /// The dotted name of the signature field.
    pub field: String,
    /// The `/Name` of the signer, as written in the signature dictionary.
    pub signer: Option<String>,
    /// The `/Reason`.
    pub reason: Option<String>,
    /// The `/Location`.
    pub location: Option<String>,
    /// The `/M` signing time, as a PDF date string such as `D:20260101120000Z`. Not converted.
    pub signed_at: Option<String>,
    /// The `/SubFilter`, such as `adbe.pkcs7.detached`.
    pub subfilter: Option<String>,
    /// Whether `/ByteRange` is well formed, brackets the `/Contents` string, and covers every byte
    /// of the file outside that string. A file changed after signing fails this check.
    pub byte_range_ok: bool,
    /// The SHA-256 of the bytes in the byte ranges, when the ranges are well formed. It is computed
    /// even when the ranges do not cover the whole file.
    pub digest: Option<[u8; 32]>,
    /// The checks this crate did not run. Always both, so a status never reports a signature as
    /// valid.
    pub unverified: Vec<Unverified>,
}

/// The result of hashing the bytes named by a `/ByteRange`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Covered {
    /// SHA-256 of the ranges, concatenated.
    pub(crate) digest: [u8; 32],
    /// Whether the second range ends at the end of the file.
    pub(crate) covers_whole_file: bool,
}

/// Hashes the bytes of `data` named by `range` (`[start, length, gap_start, length]`), leaving out
/// the signature gap between the two ranges.
///
/// The ranges are well formed when the first starts at 0 and is not empty, the gap is at least two
/// bytes and starts with `<` and ends with `>`, and both ranges lie inside `data`. Returns `None`
/// otherwise.
pub(crate) fn covered_bytes(data: &[u8], range: [u64; 4]) -> Option<Covered> {
    let [start, first_len, gap_start, second_len] = range;
    let first_len = usize::try_from(first_len).ok()?;
    let gap_start = usize::try_from(gap_start).ok()?;
    let second_len = usize::try_from(second_len).ok()?;
    let end = gap_start.checked_add(second_len)?;
    let gap = gap_start.checked_sub(first_len)?;
    if start != 0 || first_len == 0 || gap < 2 || end > data.len() {
        return None;
    }
    if data[first_len] != b'<' || data[gap_start - 1] != b'>' {
        return None;
    }
    let mut signed = Vec::with_capacity(first_len + second_len);
    signed.extend_from_slice(&data[..first_len]);
    signed.extend_from_slice(&data[gap_start..end]);
    Some(Covered {
        digest: sha256(&signed),
        covers_whole_file: end == data.len(),
    })
}

impl<'a> Document<'a> {
    /// The signatures of the AcroForm, with their structural status. A signature field without a
    /// signature dictionary is skipped. Empty when the file has no signatures.
    pub fn signatures(&self) -> Vec<SignatureStatus> {
        let mut out = Vec::new();
        for field in self.terminal_fields() {
            if field.ft.as_deref() != Some(&b"Sig"[..]) {
                continue;
            }
            if let Some(sig) = self.dict_of(field.value.as_ref()) {
                out.push(self.signature_status(&field.name, &sig));
            }
        }
        out
    }

    fn signature_status(&self, field: &str, sig: &Dict) -> SignatureStatus {
        let covered = self.byte_range(sig).and_then(|range| {
            self.full_file()
                .ok()
                .and_then(|data| covered_bytes(data, range))
        });
        SignatureStatus {
            field: field.to_owned(),
            signer: self.text_value(sig.get("Name")),
            reason: self.text_value(sig.get("Reason")),
            location: self.text_value(sig.get("Location")),
            signed_at: self.text_value(sig.get("M")),
            subfilter: sig
                .get("SubFilter")
                .and_then(|v| self.resolve_value(v).ok())
                .and_then(|v| v.as_name().map(|n| String::from_utf8_lossy(n).into_owned())),
            byte_range_ok: covered.is_some_and(|c| c.covers_whole_file),
            digest: covered.map(|c| c.digest),
            unverified: vec![
                Unverified::SignatureNotVerified,
                Unverified::ChainNotVerified,
            ],
        }
    }

    /// The four integers of `/ByteRange`, or `None` when it is missing or not four non-negative
    /// integers.
    fn byte_range(&self, sig: &Dict) -> Option<[u64; 4]> {
        let items = self.array_of(sig.get("ByteRange"));
        if items.len() != 4 {
            return None;
        }
        let mut out = [0u64; 4];
        for (slot, item) in out.iter_mut().zip(&items) {
            let n = self.resolve_value(item).ok()?.as_int()?;
            *slot = u64::try_from(n).ok()?;
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn digest_of_the_ranges_matches_the_known_sha256() {
        // The ranges are "abc" and "def", with "<00>" as the signature gap.
        let covered = covered_bytes(b"abc<00>def", [0, 3, 7, 3]).unwrap();
        assert!(covered.covers_whole_file);
        assert_eq!(
            hex(&covered.digest),
            "bef57ec7f53a6d40beb640a780a639c83bc29ac8a9816f1fc6c5c6dcd93c4721"
        );
    }

    #[test]
    fn ranges_that_leave_bytes_uncovered_do_not_cover_the_file() {
        let covered = covered_bytes(b"abc<00>defXYZ", [0, 3, 7, 3]).unwrap();
        assert!(!covered.covers_whole_file);
        assert_eq!(
            hex(&covered.digest),
            "bef57ec7f53a6d40beb640a780a639c83bc29ac8a9816f1fc6c5c6dcd93c4721"
        );
    }

    #[test]
    fn malformed_ranges_are_rejected() {
        // Does not start at 0.
        assert!(covered_bytes(b"abc<00>def", [1, 3, 7, 3]).is_none());
        // The gap is not bracketed by a hex string.
        assert!(covered_bytes(b"abc[00]def", [0, 3, 7, 3]).is_none());
        // The second range runs past the end of the file.
        assert!(covered_bytes(b"abc<00>def", [0, 3, 7, 9]).is_none());
        // The gap is empty.
        assert!(covered_bytes(b"abc<>def", [0, 3, 3, 3]).is_none());
    }
}
