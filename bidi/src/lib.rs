//! Arabic for programs that draw one character at a time, left to right.
//!
//! [`visual`] turns a line as it is stored into the line as it is drawn: Arabic letters take
//! their joined forms (from Unicode's presentation forms, which DejaVu Sans has) and
//! right-to-left runs are put in reading order. No shaping engine and no font tables, so it
//! costs next to nothing on a Raspberry Pi 1, and a line without right-to-left letters is
//! returned as it is.
//!
//! ```
//! assert_eq!(ruztpi_bidi::visual("surat.txt"), "surat.txt");
//! assert_eq!(ruztpi_bidi::visual("باب"), "\u{fe8f}\u{fe8e}\u{fe91}");
//! ```

pub mod keys;

use std::borrow::Cow;
use unicode_bidi::{BidiInfo, Level};

/// Whether the first letter of the line is from a right-to-left script, so that a text box
/// shows its end, and its cursor, on the left.
pub fn starts_right_to_left(s: &str) -> bool {
    s.chars()
        .find(|c| c.is_alphabetic())
        .is_some_and(|c| matches!(c, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{fefc}'))
}

/// Which way the line as a whole runs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Base {
    /// For labels, file names and titles in a left-to-right interface.
    Ltr,
    /// For text of a document: the first letter with a direction decides.
    Auto,
}

/// One character as drawn, from left to right.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cell {
    pub ch: char,
    /// The byte of the stored line this comes from, for cursors and selections.
    pub at: usize,
    /// Part of a right-to-left run: the cursor before `at` is on its right side.
    pub rtl: bool,
}

/// Letters with joined forms: the letter, its isolated form, and how many forms follow in the
/// order isolated, final, initial, medial (2: the letter joins only the one before it).
const FORMS: [(char, u32, u8); 43] = [
    ('\u{621}', 0xfe80, 1),
    ('\u{622}', 0xfe81, 2),
    ('\u{623}', 0xfe83, 2),
    ('\u{624}', 0xfe85, 2),
    ('\u{625}', 0xfe87, 2),
    ('\u{626}', 0xfe89, 4),
    ('\u{627}', 0xfe8d, 2),
    ('\u{628}', 0xfe8f, 4),
    ('\u{629}', 0xfe93, 2),
    ('\u{62a}', 0xfe95, 4),
    ('\u{62b}', 0xfe99, 4),
    ('\u{62c}', 0xfe9d, 4),
    ('\u{62d}', 0xfea1, 4),
    ('\u{62e}', 0xfea5, 4),
    ('\u{62f}', 0xfea9, 2),
    ('\u{630}', 0xfeab, 2),
    ('\u{631}', 0xfead, 2),
    ('\u{632}', 0xfeaf, 2),
    ('\u{633}', 0xfeb1, 4),
    ('\u{634}', 0xfeb5, 4),
    ('\u{635}', 0xfeb9, 4),
    ('\u{636}', 0xfebd, 4),
    ('\u{637}', 0xfec1, 4),
    ('\u{638}', 0xfec5, 4),
    ('\u{639}', 0xfec9, 4),
    ('\u{63a}', 0xfecd, 4),
    ('\u{641}', 0xfed1, 4),
    ('\u{642}', 0xfed5, 4),
    ('\u{643}', 0xfed9, 4),
    ('\u{644}', 0xfedd, 4),
    ('\u{645}', 0xfee1, 4),
    ('\u{646}', 0xfee5, 4),
    ('\u{647}', 0xfee9, 4),
    ('\u{648}', 0xfeed, 2),
    ('\u{649}', 0xfeef, 2),
    ('\u{64a}', 0xfef1, 4),
    // Persian, Jawi and Pegon letters that have forms of their own.
    ('\u{67e}', 0xfb56, 4),
    ('\u{686}', 0xfb7a, 4),
    ('\u{698}', 0xfb8a, 2),
    ('\u{6a4}', 0xfb6a, 4),
    ('\u{6a9}', 0xfb8e, 4),
    ('\u{6af}', 0xfb92, 4),
    ('\u{6cc}', 0xfbfc, 4),
];

const TATWEEL: char = '\u{640}';

fn form(c: char) -> Option<(u32, u8)> {
    FORMS.iter().find(|f| f.0 == c).map(|f| (f.1, f.2))
}

/// Vowel signs and other marks drawn over or under the letter before them.
pub fn is_mark(c: char) -> bool {
    matches!(c, '\u{591}'..='\u{5bd}' | '\u{5bf}' | '\u{5c1}'..='\u{5c2}' | '\u{610}'..='\u{61a}'
        | '\u{64b}'..='\u{65f}' | '\u{670}' | '\u{6d6}'..='\u{6dc}' | '\u{6df}'..='\u{6e4}'
        | '\u{6e7}'..='\u{6e8}' | '\u{6ea}'..='\u{6ed}' | '\u{8d3}'..='\u{8ff}')
}

/// Whether a letter connects to the one after it.
fn joins_next(c: char) -> bool {
    c == TATWEEL || form(c).is_some_and(|f| f.1 == 4)
}

/// Whether a letter connects to the one before it.
fn joins_previous(c: char) -> bool {
    c == TATWEEL || form(c).is_some_and(|f| f.1 > 1)
}

/// Whether the line has anything that is written right to left.
pub fn is_needed(s: &str) -> bool {
    s.chars().any(|c| matches!(c, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{fefc}' | '\u{200f}' | '\u{202b}' | '\u{202e}' | '\u{2067}'))
}

/// A letter with its marks, in stored order.
struct Cluster {
    at: usize,
    base: char,
    marks: Vec<(char, usize)>,
}

fn mirrored(c: char) -> char {
    const PAIRS: [(char, char); 5] = [('(', ')'), ('[', ']'), ('{', '}'), ('<', '>'), ('«', '»')];
    PAIRS.iter().find_map(|&(a, b)| if c == a { Some(b) } else if c == b { Some(a) } else { None }).unwrap_or(c)
}

/// Give the Arabic letters their joined forms. Marks do not break a connection.
fn join(clusters: &mut Vec<Cluster>) {
    let stored: Vec<char> = clusters.iter().map(|c| c.base).collect();
    let mut out: Vec<Cluster> = Vec::with_capacity(clusters.len());
    let mut i = 0;
    let mut rest = std::mem::take(clusters).into_iter();
    while let Some(mut cluster) = rest.next() {
        let c = stored[i];
        let before = i > 0 && joins_next(stored[i - 1]) && joins_previous(c);
        let next = stored.get(i + 1).copied();
        // Lam followed by alef is always one shape.
        let lam_alef = match (c, next) {
            ('\u{644}', Some('\u{622}')) => Some(0xfef5),
            ('\u{644}', Some('\u{623}')) => Some(0xfef7),
            ('\u{644}', Some('\u{625}')) => Some(0xfef9),
            ('\u{644}', Some('\u{627}')) => Some(0xfefb),
            _ => None,
        };
        if let Some(code) = lam_alef {
            cluster.base = char::from_u32(code + u32::from(before)).unwrap_or(c);
            if let Some(alef) = rest.next() {
                cluster.marks.extend(alef.marks);
            }
            i += 2;
        } else {
            if let Some((isolated, forms)) = form(c) {
                let after = joins_next(c) && next.is_some_and(joins_previous);
                let which = match (before, after) {
                    (false, false) => 0,
                    (true, false) => 1,
                    (false, true) => 2,
                    (true, true) => 3,
                };
                if which < u32::from(forms) {
                    cluster.base = char::from_u32(isolated + which).unwrap_or(c);
                }
            }
            i += 1;
        }
        out.push(cluster);
    }
    *clusters = out;
}

/// The line as drawn, with where each character comes from. `line` has no line breaks.
pub fn layout(line: &str, base: Base) -> Vec<Cell> {
    if !is_needed(line) {
        return line.char_indices().map(|(at, ch)| Cell { ch, at, rtl: false }).collect();
    }
    let info = BidiInfo::new(line, (base == Base::Ltr).then(Level::ltr));
    let levels = match info.paragraphs.first() {
        Some(p) => info.reordered_levels(p, p.range.clone()),
        None => Vec::new(),
    };
    let mut clusters: Vec<Cluster> = Vec::new();
    for (at, c) in line.char_indices() {
        match clusters.last_mut() {
            Some(last) if is_mark(c) => last.marks.push((c, at)),
            _ => clusters.push(Cluster { at, base: c, marks: Vec::new() }),
        }
    }
    join(&mut clusters);
    let level = |c: &Cluster| levels.get(c.at).map_or(0, |l| l.number());
    let mut order: Vec<(u8, Cluster)> = clusters.into_iter().map(|c| (level(&c), c)).collect();
    // Reverse every run of each level, from the deepest up (rule L2 of the Unicode algorithm).
    let deepest = order.iter().map(|c| c.0).max().unwrap_or(0);
    for depth in (1..=deepest).rev() {
        for run in order.split_mut(|c| c.0 < depth) {
            run.reverse();
        }
    }
    let mut cells = Vec::with_capacity(line.len());
    for (level, c) in order {
        let rtl = level % 2 == 1;
        cells.push(Cell { ch: if rtl { mirrored(c.base) } else { c.base }, at: c.at, rtl });
        // Marks stay behind their letter, so that they are drawn over it.
        cells.extend(c.marks.into_iter().map(|(ch, at)| Cell { ch, at, rtl }));
    }
    cells
}

/// The line as drawn, for a label, a file name or a title.
pub fn visual(line: &str) -> Cow<'_, str> {
    if !is_needed(line) {
        return Cow::Borrowed(line);
    }
    Cow::Owned(layout(line, Base::Ltr).iter().map(|c| c.ch).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_join() {
        // Kitab: initial kaf, medial teh, final alef, isolated beh, drawn right to left.
        assert_eq!(visual("كتاب"), "\u{fe8f}\u{fe8e}\u{fe98}\u{fedb}");
        // Lam and alef become one shape, joined to the seen before them.
        assert_eq!(visual("سلام"), "\u{fee1}\u{fefc}\u{feb3}");
    }

    #[test]
    fn marks_stay_with_their_letter() {
        assert_eq!(visual("بَب"), "\u{fe90}\u{fe91}\u{64e}");
    }

    #[test]
    fn left_to_right_parts_keep_their_order() {
        assert_eq!(visual("باب.txt"), "\u{fe8f}\u{fe8e}\u{fe91}.txt");
        assert_eq!(visual("باب 123"), "123 \u{fe8f}\u{fe8e}\u{fe91}");
        assert_eq!(visual("(a) (ب)"), "(a) (\u{fe8f})");
        assert!(matches!(visual("Berkas (2)"), Cow::Borrowed(_)));
    }

    #[test]
    fn cells_point_back_to_the_stored_line() {
        let cells = layout("a بت", Base::Auto);
        assert_eq!(cells.iter().map(|c| (c.at, c.rtl)).collect::<Vec<_>>(), [(0, false), (1, false), (4, true), (2, true)]);
        // A line that starts in Arabic runs right to left as a whole.
        assert_eq!(layout("ب a", Base::Auto).first().map(|c| c.ch), Some('a'));
        assert_eq!(layout("ب a", Base::Ltr).first().map(|c| c.ch), Some('\u{fe8f}'));
    }
}
