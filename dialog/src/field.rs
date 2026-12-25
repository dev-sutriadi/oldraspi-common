//! The text of a one-line box: cursor, selection, word steps and undo.

#[derive(Default)]
pub(crate) struct TextField {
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
    pub fn paste(&mut self, text: &str) {
        let line: String = text.lines().next().unwrap_or("").chars().filter(|c| !c.is_control()).collect();
        if !line.is_empty() {
            let (a, b) = self.selection();
            self.remember();
            self.replace(a, b, &line);
            self.typing = false;
        }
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
