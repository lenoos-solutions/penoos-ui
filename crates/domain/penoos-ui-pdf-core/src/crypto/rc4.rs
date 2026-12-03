//! RC4 stream cipher. Only for the legacy standard security handler (`/V` 1, 2 and 4 with `/CFM /V2`).
//! RC4 is broken; it is supported for reading existing files, never for writing.

/// Applies RC4 with `key` to `data`, returning the output. An empty key leaves `data` unchanged.
pub(crate) fn rc4(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut out = data.to_vec();
    rc4_in_place(key, &mut out);
    out
}

/// Applies RC4 with `key` to `data` in place.
pub(crate) fn rc4_in_place(key: &[u8], data: &mut [u8]) {
    if key.is_empty() {
        return;
    }
    let mut s = [0u8; 256];
    for (i, slot) in s.iter_mut().enumerate() {
        *slot = i as u8;
    }
    let mut j = 0u8;
    for i in 0..256 {
        j = j.wrapping_add(s[i]).wrapping_add(key[i % key.len()]);
        s.swap(i, usize::from(j));
    }
    let (mut i, mut j) = (0u8, 0u8);
    for byte in data.iter_mut() {
        i = i.wrapping_add(1);
        j = j.wrapping_add(s[usize::from(i)]);
        s.swap(usize::from(i), usize::from(j));
        let k = s[usize::from(s[usize::from(i)].wrapping_add(s[usize::from(j)]))];
        *byte ^= k;
    }
}

#[cfg(test)]
mod tests {
    use super::rc4;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02X}")).collect()
    }

    /// Vectors from the Wikipedia article on RC4.
    #[test]
    fn wikipedia_vectors() {
        assert_eq!(hex(&rc4(b"Key", b"Plaintext")), "BBF316E8D940AF0AD3");
        assert_eq!(hex(&rc4(b"Wiki", b"pedia")), "1021BF0420");
        assert_eq!(
            hex(&rc4(b"Secret", b"Attack at dawn")),
            "45A01F645FC35B383552544B9BF5"
        );
    }

    #[test]
    fn decrypting_twice_restores_input() {
        let plain = b"stream body bytes";
        let cipher = rc4(b"k3y", plain);
        assert_eq!(rc4(b"k3y", &cipher), plain);
    }
}
