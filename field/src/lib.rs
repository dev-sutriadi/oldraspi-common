//! The text of a one-line box: cursor, selection, word steps and undo, and the X clipboard.
//!
//! It draws nothing. An application passes key presses to [`TextField::key`], and draws
//! [`TextField::text`] with [`TextField::selection`] highlighted and a bar at
//! [`TextField::cursor`]. All positions are byte indices on character boundaries.
//!
//! ```
//! use ruztpi_field::{Edit, TextField};
//! let mut name = TextField::default();
//! name.set("surat.txt".to_string());
//! name.select_stem();
//! assert_eq!(name.key(u32::from('a'), false, false), Edit::Changed);
//! assert_eq!(name.text(), "a.txt");
//! ```

pub mod clipboard;

/// What a key press did to the box.
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum Edit {
    /// Not a key for a text box, such as Enter or Escape.
    Ignored,
    /// The cursor or the selection may have moved; draw again.
    Moved,
    /// The text changed.
    Changed,
}

#[derive(Default)]
pub struct TextField {
    text: String,
    /// Where typing goes, as a byte index into `text`.
    cursor: usize,
    /// The other end of the selection; equal to `cursor` when nothing is selected.
    anchor: usize,
    undo: Vec<(String, usize)>,
    redo: Vec<(String, usize)>,
    /// The last change was one typed character, so the next one joins it for undo.
    typing: bool,
}

/// Where the word before `at` starts. Spaces and punctuation before it are skipped.
fn word_left(s: &str, at: usize) -> usize {
    let mut i = at;
    let mut inside = false;
    for c in s[..at].chars().rev() {
        if c.is_alphanumeric() {
            inside = true;
        } else if inside {
            break;
        }
        i -= c.len_utf8();
    }
    i
}

/// Where the word after `at` ends.
fn word_right(s: &str, at: usize) -> usize {
    let mut i = at;
    let mut inside = false;
    for c in s[at..].chars() {
        if c.is_alphanumeric() {
            inside = true;
        } else if inside {
            break;
        }
        i += c.len_utf8();
    }
    i
}

impl TextField {
    /// The usual keys of a text box: the X11 key symbol, shifted as typed, and whether Ctrl
    /// and Shift are down.
    pub fn key(&mut self, symbol: u32, ctrl: bool, shift: bool) -> Edit {
        let changed = |yes: bool| if yes { Edit::Changed } else { Edit::Moved };
        match symbol {
            // Home, End and the arrows, then their keypad twins.
            0xff50 | 0xff95 => self.move_to(0, shift),
            0xff57 | 0xff9c => self.move_to(self.text.len(), shift),
            0xff51 | 0xff96 => self.left(ctrl, shift),
            0xff53 | 0xff98 => self.right(ctrl, shift),
            0xff08 => return changed(self.backspace(ctrl)),
            // Shift+Delete cuts, Ctrl+Insert copies and Shift+Insert pastes, the old way.
            0xffff | 0xff9f if shift => return changed(self.cut()),
            0xffff | 0xff9f => return changed(self.delete(ctrl)),
            0xff63 if ctrl => self.copy(),
            0xff63 if shift => return changed(self.paste(&clipboard::paste())),
            0x61 | 0x41 if ctrl => self.select_all(),
            0x63 | 0x43 if ctrl => self.copy(),
            0x78 | 0x58 if ctrl => return changed(self.cut()),
            0x76 | 0x56 if ctrl => return changed(self.paste(&clipboard::paste())),
            0x75 | 0x55 if ctrl => {
                self.clear();
                return Edit::Changed;
            }
            0x7a if ctrl && !shift => return changed(self.undo()),
            // Ctrl+Y and Ctrl+Shift+Z.
            0x79 | 0x59 | 0x5a | 0x7a if ctrl => return changed(self.redo()),
            _ if ctrl => return Edit::Ignored,
            _ => {
                // Arabic, Cyrillic and Greek keys; a lam-alef key types two letters.
                if let Some(text) = ruztpi_bidi::keys::text(symbol) {
                    text.chars().for_each(|c| self.type_char(c));
                    return Edit::Changed;
                }
                // Latin-1 symbols equal their character; others carry it in the low 24 bits.
                let c = match symbol {
                    0x20..=0x7e | 0xa0..=0xff => char::from_u32(symbol),
                    0x0100_0100..=0x0110_ffff => char::from_u32(symbol - 0x0100_0000),
                    0xffaa..=0xffb9 => char::from_u32(symbol - 0xff80),
                    _ => None,
                };
                let Some(c) = c else { return Edit::Ignored };
                self.type_char(c);
                return Edit::Changed;
            }
        }
        Edit::Moved
    }

    /// Puts the selection on the clipboard.
    pub fn copy(&self) {
        if !self.selected().is_empty() {
            clipboard::copy(self.selected());
        }
    }

    /// Moves the selection to the clipboard.
    pub fn cut(&mut self) -> bool {
        self.copy();
        self.remove_selection()
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Start and end of the selection, equal when there is none.
    pub fn selection(&self) -> (usize, usize) {
        (self.cursor.min(self.anchor), self.cursor.max(self.anchor))
    }

    pub fn selected(&self) -> &str {
        let (a, b) = self.selection();
        &self.text[a..b]
    }

    /// Replaces everything, with the cursor at the end and no history.
    pub fn set(&mut self, text: String) {
        self.cursor = text.len();
        self.anchor = self.cursor;
        self.text = text;
        self.undo.clear();
        self.redo.clear();
        self.typing = false;
    }

    /// Selects the name without its extension, so that typing keeps the extension.
    pub fn select_stem(&mut self) {
        self.anchor = 0;
        self.cursor = self.text.rfind('.').filter(|&i| i > 0).unwrap_or(self.text.len());
    }

    pub fn select_all(&mut self) {
        self.anchor = 0;
        self.cursor = self.text.len();
        self.typing = false;
    }

    pub fn select_word(&mut self) {
        let end = word_right(&self.text, self.cursor);
        self.anchor = word_left(&self.text, end);
        self.cursor = end;
        self.typing = false;
    }

    /// Moves the cursor; `select` keeps the other end of the selection where it is.
    pub fn move_to(&mut self, at: usize, select: bool) {
        self.cursor = at;
        if !select {
            self.anchor = at;
        }
        self.typing = false;
    }

    pub fn left(&mut self, word: bool, select: bool) {
        let (start, end) = self.selection();
        let at = if word {
            word_left(&self.text, self.cursor)
        } else if start != end && !select {
            start
        } else {
            self.text[..self.cursor].char_indices().next_back().map_or(0, |c| c.0)
        };
        self.move_to(at, select);
    }

    pub fn right(&mut self, word: bool, select: bool) {
        let (start, end) = self.selection();
        let at = if word {
            word_right(&self.text, self.cursor)
        } else if start != end && !select {
            end
        } else {
            self.cursor + self.text[self.cursor..].chars().next().map_or(0, char::len_utf8)
        };
        self.move_to(at, select);
    }

    fn remember(&mut self) {
        self.undo.push((self.text.clone(), self.cursor));
        self.redo.clear();
    }

    fn replace(&mut self, start: usize, end: usize, with: &str) {
        self.text.replace_range(start..end, with);
        self.cursor = start + with.len();
        self.anchor = self.cursor;
    }

    /// One typed character, over the selection if there is one.
    pub fn type_char(&mut self, c: char) {
        let (a, b) = self.selection();
        if !self.typing || a != b {
            self.remember();
        }
        self.replace(a, b, c.encode_utf8(&mut [0; 4]));
        self.typing = true;
    }

    /// Pasted text: the first line only, without control characters.
    pub fn paste(&mut self, text: &str) -> bool {
        let line: String = text.lines().next().unwrap_or("").chars().filter(|c| !c.is_control()).collect();
        if !line.is_empty() {
            let (a, b) = self.selection();
            self.remember();
            self.replace(a, b, &line);
            self.typing = false;
        }
        !line.is_empty()
    }

    /// Removes the selection, or from the cursor to `to`.
    fn cut_to(&mut self, to: usize) -> bool {
        let (mut a, mut b) = self.selection();
        if a == b {
            (a, b) = (a.min(to), b.max(to));
        }
        if a == b {
            return false;
        }
        self.remember();
        self.replace(a, b, "");
        self.typing = false;
        true
    }

    pub fn backspace(&mut self, word: bool) -> bool {
        let to = if word {
            word_left(&self.text, self.cursor)
        } else {
            self.text[..self.cursor].char_indices().next_back().map_or(0, |c| c.0)
        };
        self.cut_to(to)
    }

    pub fn delete(&mut self, word: bool) -> bool {
        let to = if word {
            word_right(&self.text, self.cursor)
        } else {
            self.cursor + self.text[self.cursor..].chars().next().map_or(0, char::len_utf8)
        };
        self.cut_to(to)
    }

    pub fn remove_selection(&mut self) -> bool {
        self.cut_to(self.cursor)
    }

    pub fn clear(&mut self) {
        self.select_all();
        self.remove_selection();
    }

    pub fn undo(&mut self) -> bool {
        let Some((text, cursor)) = self.undo.pop() else { return false };
        self.redo.push((std::mem::replace(&mut self.text, text), self.cursor));
        self.move_to(cursor, false);
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some((text, cursor)) = self.redo.pop() else { return false };
        self.undo.push((std::mem::replace(&mut self.text, text), self.cursor));
        self.move_to(cursor, false);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arabic_keys_type_arabic_and_lam_alef_two_letters() {
        let mut f = TextField::default();
        f.key(0x5c7, false, false);
        f.key(0x0100_fefb, false, false);
        assert_eq!(f.text(), "\u{627}\u{644}\u{627}");
    }

    #[test]
    fn keys_edit_the_text() {
        let mut f = TextField::default();
        f.set("satu dua".to_string());
        assert_eq!(f.key(0xff50, false, false), Edit::Moved);
        assert_eq!(f.key(0xffff, true, false), Edit::Changed);
        assert_eq!(f.text(), " dua");
        f.key(0xff57, false, true);
        assert_eq!(f.selected(), " dua");
        assert_eq!(f.key(u32::from('x'), true, false), Edit::Changed);
        assert_eq!(f.text(), "");
        assert_eq!(f.key(u32::from('v'), true, false), Edit::Changed);
        assert_eq!(f.text(), " dua");
        assert_eq!(f.key(0xff0d, false, false), Edit::Ignored);
        assert_eq!(f.key(u32::from('q'), true, false), Edit::Ignored);
    }
}
