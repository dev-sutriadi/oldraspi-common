//! What a key types on a non-Latin layout. The Arabic, Russian and Greek XKB layouts still send
//! X11's old key symbols for those scripts, which are not Unicode code points.

/// Which layout a key event was typed on (0 is the first), from the `state` of the event.
pub fn group(state: u16) -> usize {
    usize::from((state >> 13) & 3)
}

/// Russian letters in the order of their key symbols 0x6c0..0x6df (the KOI8 order), lower case.
const KOI8: &str = "юабцдефгхийклмнопярстужвьызшэщчъ";

/// The text a key symbol types, for Arabic, Cyrillic, Greek and Unicode key symbols. Most are one
/// character; the Arabic layout also has lam-alef keys, which type two.
pub fn text(symbol: u32) -> Option<String> {
    let one = |code: u32| char::from_u32(code).map(String::from);
    match symbol {
        // The lam-alef keys send the joined shape; the stored text is the two letters.
        0x0100_fef5..=0x0100_fefc => {
            let alef = ['\u{622}', '\u{623}', '\u{625}', '\u{627}'][((symbol - 0x0100_fef5) / 2) as usize];
            Some(['\u{644}', alef].iter().collect())
        }
        0x0100_0100..=0x0110_ffff => one(symbol - 0x0100_0000),
        // Arabic comma, semicolon and question mark, then the letters and vowel signs.
        0x5ac => one(0x60c),
        0x5bb => one(0x61b),
        0x5bf => one(0x61f),
        0x5c1..=0x5da | 0x5e0..=0x5f2 => one(symbol + 0x60),
        // Russian.
        0x6a3 => one(0x451),
        0x6b3 => one(0x401),
        0x6c0..=0x6df => KOI8.chars().nth((symbol - 0x6c0) as usize).map(String::from),
        0x6e0..=0x6ff => KOI8.chars().nth((symbol - 0x6e0) as usize).map(|c| c.to_uppercase().collect()),
        // Greek capitals and small letters; 0x7f3 is the final sigma.
        0x7a1..=0x7a5 => one([0x386, 0x388, 0x389, 0x38a, 0x3aa][(symbol - 0x7a1) as usize]),
        0x7b1..=0x7b5 => one([0x3ac, 0x3ad, 0x3ae, 0x3af, 0x3ca][(symbol - 0x7b1) as usize]),
        0x7c1..=0x7d1 => one(symbol - 0x7c1 + 0x391),
        0x7d2 => one(0x3a3),
        0x7d4..=0x7d9 => one(symbol - 0x7d4 + 0x3a4),
        0x7e1..=0x7f1 => one(symbol - 0x7e1 + 0x3b1),
        0x7f2 => one(0x3c3),
        0x7f3 => one(0x3c2),
        0x7f4..=0x7f9 => one(symbol - 0x7f4 + 0x3c4),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_key_symbols_become_letters() {
        let typed = |s: &[u32]| s.iter().filter_map(|&k| text(k)).collect::<String>();
        assert_eq!(typed(&[0x5e3, 0x5ca, 0x5c7, 0x5c8]), "كتاب");
        assert_eq!(typed(&[0x100fefb, 0x5ac, 0x5ee]), "لا،\u{64e}");
        assert_eq!(typed(&[0x6ed, 0x6c9, 0x6d2, 0x6e1]), "МирА");
        assert_eq!(typed(&[0x7c1, 0x7e2, 0x7f3]), "Αβς");
        assert_eq!(group(0x2001), 1);
        assert_eq!(text(0x61), None);
    }
}
