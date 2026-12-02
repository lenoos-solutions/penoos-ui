//! SASLprep (RFC 4013), the stringprep profile that revisions 5 and 6 apply to UTF-8 passwords.
//!
//! Covered: the mapping of non-ASCII spaces to a space and of the characters commonly mapped to
//! nothing to nothing (tables B.1 and C.1.2 of RFC 3454), the prohibited code points of tables
//! C.2.2 and C.3 to C.9, and the bidirectional check of RFC 4013 section 2.4.
//!
//! Not covered: NFKC normalisation, which needs the Unicode compatibility data. The bidi check
//! takes the RandAL table of RFC 3454 D.1 and approximates the LCat table D.2 by the Unicode
//! Alphabetic property.

/// Applies SASLprep to `input`. Returns `None` when the string contains a prohibited code point or
/// breaks the bidirectional rules.
pub(crate) fn saslprep(input: &str) -> Option<String> {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        // Checked first, so that U+200B is removed rather than turned into a space.
        if maps_to_nothing(c) {
            continue;
        }
        out.push(if maps_to_space(c) { ' ' } else { c });
    }
    if out.chars().any(prohibited) {
        return None;
    }
    let chars: Vec<char> = out.chars().collect();
    bidi_allowed(&chars).then_some(out)
}

/// RFC 3454 C.1.2: non-ASCII space characters.
fn maps_to_space(c: char) -> bool {
    matches!(
        c as u32,
        0xA0 | 0x1680 | 0x2000..=0x200B | 0x202F | 0x205F | 0x3000
    )
}

/// RFC 3454 B.1: characters commonly mapped to nothing.
fn maps_to_nothing(c: char) -> bool {
    matches!(
        c as u32,
        0xAD | 0x34F | 0x1806 | 0x180B..=0x180D | 0x200B..=0x200D | 0x2060 | 0xFE00..=0xFE0F | 0xFEFF
    )
}

/// The code points that SASLprep prohibits after mapping: RFC 3454 C.2.2, C.3 to C.9. ASCII
/// control characters (C.2.1) are allowed.
fn prohibited(c: char) -> bool {
    let u = c as u32;
    matches!(
        u,
        // C.2.2 non-ASCII control characters
        0x80..=0x9F
            | 0x6DD
            | 0x70F
            | 0x180E
            | 0x2028
            | 0x2029
            | 0x2060..=0x2063
            | 0x206A..=0x206F
            | 0xFFF9..=0xFFFD
            | 0x1D173..=0x1D17A
            // C.3 private use
            | 0xE000..=0xF8FF
            | 0xF0000..=0xFFFFD
            | 0x100000..=0x10FFFD
            // C.4 non-character code points
            | 0xFDD0..=0xFDEF
            // C.7 inappropriate for canonical representation
            | 0x2FF0..=0x2FFB
            // C.8 change of display properties or deprecated
            | 0x340
            | 0x341
            | 0x200E
            | 0x200F
            | 0x202A..=0x202E
            // C.9 tagging characters
            | 0xE0001
            | 0xE0020..=0xE007F
    ) || (u & 0xFFFE) == 0xFFFE
}

/// RFC 3454 D.1: characters of bidirectional class R or AL.
fn is_randal(c: char) -> bool {
    matches!(
        c as u32,
        0x5BE
            | 0x5C0
            | 0x5C3
            | 0x5D0..=0x5EA
            | 0x5F0..=0x5F4
            | 0x61B
            | 0x61F
            | 0x621..=0x63A
            | 0x640..=0x64A
            | 0x66D..=0x66F
            | 0x671..=0x6D5
            | 0x6DD
            | 0x6E5..=0x6E6
            | 0x6FA..=0x6FE
            | 0x700..=0x70D
            | 0x710
            | 0x712..=0x72C
            | 0x780..=0x7A5
            | 0x7B1
            | 0x200F
            | 0xFB1D
            | 0xFB1F..=0xFB28
            | 0xFB2A..=0xFB36
            | 0xFB38..=0xFB3C
            | 0xFB3E
            | 0xFB40..=0xFB41
            | 0xFB43..=0xFB44
            | 0xFB46..=0xFBB1
            | 0xFBD3..=0xFD3D
            | 0xFD50..=0xFD8F
            | 0xFD92..=0xFDC7
            | 0xFDF0..=0xFDFC
            | 0xFE70..=0xFE74
            | 0xFE76..=0xFEFC
    )
}

/// RFC 4013 section 2.4: a string with right-to-left characters has no left-to-right letters, and
/// starts and ends with a right-to-left character.
fn bidi_allowed(chars: &[char]) -> bool {
    if !chars.iter().any(|&c| is_randal(c)) {
        return true;
    }
    if chars.iter().any(|&c| !is_randal(c) && c.is_alphabetic()) {
        return false;
    }
    match (chars.first(), chars.last()) {
        (Some(&first), Some(&last)) => is_randal(first) && is_randal(last),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::saslprep;

    #[test]
    fn ascii_and_plain_non_ascii_pass_through() {
        assert_eq!(saslprep("Penoos 123").as_deref(), Some("Penoos 123"));
        assert_eq!(saslprep("café").as_deref(), Some("café"));
        assert_eq!(saslprep("a\tb").as_deref(), Some("a\tb"));
    }

    #[test]
    fn non_ascii_spaces_map_to_ascii_space() {
        assert_eq!(saslprep("a\u{00A0}b\u{3000}c").as_deref(), Some("a b c"));
    }

    #[test]
    fn commonly_mapped_characters_are_removed() {
        assert_eq!(saslprep("pass\u{00AD}word").as_deref(), Some("password"));
        assert_eq!(saslprep("pa\u{200B}ss").as_deref(), Some("pass"));
    }

    #[test]
    fn prohibited_code_points_are_rejected() {
        assert_eq!(saslprep("a\u{0085}b"), None);
        assert_eq!(saslprep("a\u{E000}"), None);
        assert_eq!(saslprep("a\u{FFFE}"), None);
    }

    #[test]
    fn bidi_rules_are_enforced() {
        assert_eq!(
            saslprep("\u{5D0}\u{5D1}").as_deref(),
            Some("\u{5D0}\u{5D1}")
        );
        assert_eq!(saslprep("\u{5D0}1"), None);
        assert_eq!(saslprep("\u{5D0}a"), None);
    }
}
