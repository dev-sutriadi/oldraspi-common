//! The Open and Save As dialog of the Ruztpi applications, in the classic layout.
//!
//! The library knows nothing about windows. It draws into its own [`WIDTH`] x [`HEIGHT`]
//! buffer of 0xRRGGBB pixels and takes X11 key symbols and pointer positions, so every
//! application shows it in whatever window it has.
//!
//! ```no_run
//! use ruztpi_dialog::{FileDialog, Outcome};
//! let mut dialog = FileDialog::save("/home/pi", "surat.txt").extensions(&["txt"]);
//! if let Outcome::Accept(path) = dialog.key(0xff0d, false) {
//!     // write to `path`; replacing an existing file was already confirmed
//! }
//! let pixels = dialog.render(); // copy into the window
//! ```

mod clipboard;
mod color;
mod field;
mod message;
mod password;

pub use color::{
    highlight_colors, parse_hex, standard_colors, ColorDialog, ColorOutcome, ColorPalette, Pick, COLORS,
    COLOR_HEIGHT, COLOR_WIDTH,
};
pub use message::{Answer, MessageBox};
pub use password::{sudo, PasswordDialog, PasswordOutcome, Secret, PASSWORD_WIDTH};

use field::TextField;
use ruztpi_text::{fill, t};
use ruztpi_ui::{
    draw::{button, Canvas, Fonts, Rect, DARK, FACE, HILITE, LIGHT, SHADOW},
    Part, ScrollBar, BAR,
};
use std::{
    collections::BTreeSet,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
};

pub const WIDTH: i32 = 426;
pub const HEIGHT: i32 = 280;

const ROW: i32 = 16;
const PATH: Rect = Rect { x: 76, y: 10, w: 310, h: 22 };
const UP: Rect = Rect { x: 392, y: 9, w: 24, h: 24 };
const LIST: Rect = Rect { x: 10, y: 40, w: 406, h: 164 };
const NAME: Rect = Rect { x: 100, y: 214, w: 226, h: 22 };
const TYPE: Rect = Rect { x: 100, y: 244, w: 226, h: 22 };
const OK: Rect = Rect { x: 336, y: 213, w: 80, h: 24 };
const CANCEL: Rect = Rect { x: 336, y: 243, w: 80, h: 24 };
const ROWS: usize = ((LIST.h - 4) / ROW) as usize;
/// The question before a file is replaced, and its two buttons.
const ASK: Rect = Rect { x: 53, y: 88, w: 320, h: 104 };
const YES: Rect = Rect { x: 125, y: 156, w: 80, h: 24 };
const NO: Rect = Rect { x: 221, y: 156, w: 80, h: 24 };

/// The picture in front of a file name.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FileIcon {
    /// A page of text.
    #[default]
    Document,
    Picture,
}

impl FileIcon {
    fn art(self) -> &'static [&'static str] {
        match self {
            FileIcon::Document => &ruztpi_icons::DOCUMENT,
            FileIcon::Picture => &ruztpi_icons::PICTURE,
        }
    }
}

/// What the dialog wants from the application after an event.
#[derive(PartialEq, Eq, Debug)]
pub enum Outcome {
    /// Keep the dialog open and draw it again.
    Stay,
    Cancel,
    /// The file to open, or to save to.
    Accept(PathBuf),
}

struct Entry {
    name: String,
    dir: bool,
    size: u64,
}

pub struct FileDialog {
    save: bool,
    /// Choosing a folder instead of a file.
    folders: bool,
    /// Several files may be chosen.
    multiple: bool,
    /// Indices of the marked files, and where a Shift+click range starts.
    marked: BTreeSet<usize>,
    anchor: usize,
    chosen: Vec<PathBuf>,
    dir: PathBuf,
    entries: Vec<Entry>,
    selected: Option<usize>,
    top: usize,
    name: TextField,
    /// The pointer is selecting text in the name box.
    selecting: bool,
    /// Lower case, without the dot. Empty lists every file.
    extensions: Vec<String>,
    type_label: Option<String>,
    icon: FileIcon,
    /// The file being edited: saving over it needs no question.
    current: Option<OsString>,
    hidden: bool,
    error: Option<&'static str>,
    /// Waiting for "replace this file?".
    replace: Option<PathBuf>,
    held: Option<Rect>,
    /// Scroll bar part held down, and where the thumb was grabbed.
    bar: Option<(Part, i32)>,
    canvas: Canvas,
    fonts: Fonts,
}

impl FileDialog {
    /// An Open dialog starting in `dir`.
    pub fn open(dir: impl AsRef<Path>) -> Self {
        Self::new(dir.as_ref(), false, "")
    }

    /// A Save As dialog starting in `dir` with `name` suggested.
    pub fn save(dir: impl AsRef<Path>, name: &str) -> Self {
        Self::new(dir.as_ref(), true, name)
    }

    fn new(dir: &Path, save: bool, name: &str) -> Self {
        let mut d = FileDialog {
            save,
            folders: false,
            multiple: false,
            marked: BTreeSet::new(),
            anchor: 0,
            chosen: Vec::new(),
            dir: PathBuf::from("/"),
            entries: Vec::new(),
            selected: None,
            top: 0,
            name: TextField::default(),
            selecting: false,
            extensions: Vec::new(),
            type_label: None,
            icon: FileIcon::default(),
            current: None,
            hidden: false,
            error: None,
            replace: None,
            held: None,
            bar: None,
            canvas: Canvas::new(WIDTH, HEIGHT),
            fonts: Fonts::load(),
        };
        if !d.enter(dir) {
            d.enter(Path::new("/"));
        }
        d.name.set(name.to_string());
        // Typing replaces the suggested name and keeps its extension.
        d.name.select_stem();
        d
    }

    /// A dialog that picks a folder, starting in `dir`. Only folders are listed. Enter and a
    /// double click go into one; the "Choose" button takes the selected folder, or the one shown.
    pub fn folder(dir: impl AsRef<Path>) -> Self {
        let mut d = Self::new(dir.as_ref(), false, "");
        d.folders = true;
        d.refresh();
        d
    }

    /// Lets an Open dialog take several files: Ctrl+click, Shift+click and Ctrl+A. On
    /// [`Outcome::Accept`] read them all with [`FileDialog::chosen`].
    pub fn multiple(mut self) -> Self {
        self.multiple = !self.save && !self.folders;
        self
    }

    /// Everything that was accepted, in list order. [`Outcome::Accept`] carries the first.
    pub fn chosen(&self) -> &[PathBuf] {
        &self.chosen
    }

    /// Lists only files with these extensions (without the dot, any case). When saving, a name
    /// with none of them gets the first one.
    pub fn extensions(mut self, extensions: &[&str]) -> Self {
        self.extensions = extensions.iter().map(|e| e.to_ascii_lowercase()).collect();
        self.refresh();
        self
    }

    /// Text of the "File type" box. Without it the extensions are listed.
    pub fn type_label(mut self, label: &str) -> Self {
        self.type_label = Some(label.to_string());
        self
    }

    /// The picture in front of the files, a document unless set.
    pub fn icon(mut self, icon: FileIcon) -> Self {
        self.icon = icon;
        self
    }

    /// The file the application has open, which may be saved over without asking.
    pub fn current(mut self, path: Option<&Path>) -> Self {
        self.current = path.and_then(|p| fs::canonicalize(p).ok()).map(PathBuf::into_os_string);
        self
    }

    /// Lists names starting with a dot. The user toggles this with Ctrl+H.
    pub fn show_hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self.refresh();
        self
    }

    pub fn hidden_shown(&self) -> bool {
        self.hidden
    }

    pub fn is_save(&self) -> bool {
        self.save
    }

    /// Title for the window that holds the dialog.
    pub fn title(&self) -> &'static str {
        if self.folders {
            t("dialog.choose_folder")
        } else if self.save {
            t("file.save_as")
        } else {
            t("file.open")
        }
    }

    fn matches(&self, path: &Path) -> bool {
        self.extensions.is_empty()
            || path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| self.extensions.iter().any(|x| x.eq_ignore_ascii_case(e)))
    }

    fn read(&self, dir: &Path) -> Option<Vec<Entry>> {
        let mut entries: Vec<Entry> = fs::read_dir(dir)
            .ok()?
            .flatten()
            .filter_map(|e| {
                // Names that are not UTF-8 cannot be typed or shown.
                let name = e.file_name().into_string().ok()?;
                if !self.hidden && name.starts_with('.') {
                    return None;
                }
                let path = e.path();
                let meta = fs::metadata(&path).ok();
                let dir = meta.as_ref().is_some_and(|m| m.is_dir());
                let size = meta.map_or(0, |m| m.len());
                (dir || (!self.folders && self.matches(&path))).then_some(Entry { name, dir, size })
            })
            .collect();
        entries.sort_by_cached_key(|e| (!e.dir, e.name.to_lowercase()));
        Some(entries)
    }

    /// Lists the folder again after a filter changed, keeping the selection.
    fn refresh(&mut self) {
        let selected = self.selected.and_then(|i| self.entries.get(i)).map(|e| e.name.clone());
        if let Some(entries) = self.read(&self.dir) {
            self.entries = entries;
        }
        self.selected = selected.and_then(|n| self.entries.iter().position(|e| e.name == n));
        self.marked.clear();
        self.top = 0;
        self.reveal();
    }

    /// Goes to a folder. Leaves everything as it was if it cannot be read.
    fn enter(&mut self, dir: &Path) -> bool {
        let dir = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
        let Some(entries) = self.read(&dir) else {
            self.error = Some(t("error.folder_open"));
            return false;
        };
        self.entries = entries;
        self.marked.clear();
        // Coming back up selects the folder we left.
        self.selected = self
            .dir
            .strip_prefix(&dir)
            .ok()
            .and_then(|p| p.components().next())
            .and_then(|c| self.entries.iter().position(|e| c.as_os_str() == e.name.as_str()));
        self.dir = dir;
        self.top = 0;
        if !self.save {
            self.name.set(String::new());
        }
        self.error = None;
        self.reveal();
        true
    }

    fn up(&mut self) {
        if let Some(parent) = self.dir.parent().map(Path::to_path_buf) {
            self.enter(&parent);
        }
    }

    fn reveal(&mut self) {
        if let Some(i) = self.selected {
            self.top = self.top.clamp((i + 1).saturating_sub(ROWS), i);
        }
    }

    fn select(&mut self, i: usize) {
        let Some(entry) = self.entries.get(i) else { return };
        let entry_is_dir = entry.dir;
        if !entry.dir {
            let name = entry.name.clone();
            self.name.set(name);
        } else if !self.save {
            self.name.set(String::new());
        }
        self.selected = Some(i);
        self.anchor = i;
        self.marked.clear();
        if self.multiple && !entry_is_dir {
            self.marked.insert(i);
        }
        self.error = None;
        self.reveal();
    }

    /// What the name field says about the marked files.
    fn summarize(&mut self) {
        let name = match self.marked.len() {
            0 => String::new(),
            1 => self.marked.first().map(|&i| self.entries[i].name.clone()).unwrap_or_default(),
            n => fill(t("dialog.files_selected"), &[&n.to_string()]),
        };
        self.name.set(name);
        // A count of files is replaced by typing, not added to.
        if self.marked.len() > 1 {
            self.name.select_all();
        }
    }

    /// Ctrl+click adds or removes a file; Shift+click takes the range from the last plain click.
    fn mark(&mut self, i: usize, range: bool) {
        if range {
            let (a, b) = (self.anchor.min(i), self.anchor.max(i));
            self.marked = (a..=b).filter(|&j| self.entries.get(j).is_some_and(|e| !e.dir)).collect();
        } else {
            if !self.marked.remove(&i) && !self.entries[i].dir {
                self.marked.insert(i);
            }
            self.anchor = i;
        }
        self.selected = Some(i);
        self.error = None;
        self.summarize();
        self.reveal();
    }

    /// The paths are final: remember them and report the first.
    fn finish(&mut self, paths: Vec<PathBuf>) -> Outcome {
        match paths.first().cloned() {
            Some(first) => {
                self.chosen = paths;
                Outcome::Accept(first)
            }
            None => Outcome::Stay,
        }
    }

    /// The "Choose" button of the folder dialog.
    fn choose_folder(&mut self) -> Outcome {
        let typed = self.name.text().trim();
        let path = if !typed.is_empty() {
            self.typed_path(typed)
        } else {
            match self.selected {
                Some(i) => self.dir.join(&self.entries[i].name),
                None => self.dir.clone(),
            }
        };
        if path.is_dir() {
            return self.finish(vec![path]);
        }
        self.error = Some(t("error.folder_missing"));
        Outcome::Stay
    }

    fn typed_path(&self, typed: &str) -> PathBuf {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        match (typed, typed.strip_prefix("~/"), home) {
            ("~", _, Some(home)) => home,
            (_, Some(rest), Some(home)) => home.join(rest),
            _ => self.dir.join(typed),
        }
    }

    fn accept(&mut self) -> Outcome {
        if self.marked.len() > 1 {
            let paths = self.marked.iter().map(|&i| self.dir.join(&self.entries[i].name)).collect();
            return self.finish(paths);
        }
        if self.folders && self.selected.is_none() && self.name.text().trim().is_empty() {
            return self.choose_folder();
        }
        if let Some(i) = self.selected {
            if self.save && self.entries[i].dir {
                let dir = self.dir.join(&self.entries[i].name);
                self.selected = None;
                self.enter(&dir);
                return Outcome::Stay;
            }
        }
        let typed = self.name.text().trim().to_string();
        let typed = typed.as_str();
        let mut path = match (typed, self.selected) {
            ("", Some(i)) => self.dir.join(&self.entries[i].name),
            ("", None) => return Outcome::Stay,
            _ => self.typed_path(typed),
        };
        if path.is_dir() {
            self.name.set(String::new());
            self.enter(&path);
        } else if !self.save {
            if path.is_file() {
                return self.finish(vec![path]);
            }
            // Part of a name was typed: take the selected file that starts with it.
            if let Some(e) = self.selected.and_then(|i| self.entries.get(i)) {
                if !typed.is_empty() && e.name.to_lowercase().starts_with(&typed.to_lowercase()) {
                    let path = self.dir.join(&e.name);
                    if e.dir {
                        self.name.set(String::new());
                        self.enter(&path);
                        return Outcome::Stay;
                    }
                    return self.finish(vec![path]);
                }
            }
            self.error = Some(t("error.file_missing"));
        } else {
            if !self.matches(&path) {
                let mut name = path.file_name().unwrap_or_default().to_os_string();
                name.push(format!(".{}", self.extensions[0]));
                path.set_file_name(name);
            }
            if !path.parent().is_some_and(Path::is_dir) {
                self.error = Some(t("error.destination_missing"));
            } else if path.is_dir() || (path.exists() && !path.is_file()) {
                self.error = Some(t("error.not_regular"));
            } else if path.exists()
                && fs::canonicalize(&path).ok().map(PathBuf::into_os_string) != self.current
            {
                self.replace = Some(path);
                self.held = None;
            } else {
                return self.finish(vec![path]);
            }
        }
        Outcome::Stay
    }

    /// The answer to "replace this file?".
    fn answer(&mut self, yes: bool) -> Outcome {
        match self.replace.take() {
            Some(path) if yes => self.finish(vec![path]),
            _ => Outcome::Stay,
        }
    }

    /// A key press: the X11 key symbol, shifted as typed, and whether Ctrl or Alt is down.
    pub fn key(&mut self, symbol: u32, ctrl: bool) -> Outcome {
        self.key_with(symbol, ctrl, false)
    }

    /// [`FileDialog::key`] with Shift as well, which selects text with the arrows, Home and End.
    pub fn key_with(&mut self, symbol: u32, ctrl: bool, shift: bool) -> Outcome {
        // Keypad Enter and Delete.
        let symbol = match symbol {
            0xff8d => 0xff0d,
            0xff9f => 0xffff,
            _ => symbol,
        };
        if self.replace.is_some() {
            return match symbol {
                // "Ya" or "Yes"; Enter too, after pressing Save with it.
                0xff0d | 0x79 | 0x59 => self.answer(true),
                0xff1b | 0x74 | 0x54 | 0x6e | 0x4e => self.answer(false),
                _ => Outcome::Stay,
            };
        }
        let last = self.entries.len().saturating_sub(1);
        let at = self.selected;
        match symbol {
            0xff1b => return Outcome::Cancel,
            0xff0d => return self.accept(),
            // Alt+Up, for applications that pass Alt as Ctrl.
            0xff52 if ctrl => self.up(),
            // In a Save dialog, or with Shift, these belong to the name being written.
            0xff50 if self.save || shift => self.name.move_to(0, shift),
            0xff57 if self.save || shift => self.name.move_to(self.name.text().len(), shift),
            0xff51 => self.name.left(ctrl, shift),
            0xff53 => self.name.right(ctrl, shift),
            // Shift+Delete cuts, Ctrl+Insert copies and Shift+Insert pastes, the old way.
            0xffff if shift => self.cut(),
            0xffff => {
                if self.name.delete(ctrl) {
                    self.typed();
                }
            }
            0xff63 if ctrl => self.copy(),
            0xff63 if shift => self.paste(),
            0xff52 => self.select(at.map_or(0, |i| i.saturating_sub(1))),
            0xff54 => self.select(at.map_or(0, |i| (i + 1).min(last))),
            0xff55 => self.select(at.map_or(0, |i| i.saturating_sub(ROWS - 1))),
            0xff56 => self.select(at.map_or(0, |i| (i + ROWS - 1).min(last))),
            0xff50 => self.select(0),
            0xff57 => self.select(last),
            0xff08 if self.name.text().is_empty() => self.up(),
            0xff08 => {
                if self.name.backspace(ctrl) {
                    self.typed();
                }
            }
            0xff09 => self.complete(),
            0x68 | 0x48 if ctrl => {
                self.hidden = !self.hidden;
                self.refresh();
            }
            0x75 | 0x55 if ctrl => {
                self.name.clear();
                self.typed();
            }
            0x63 | 0x43 if ctrl => self.copy(),
            0x78 | 0x58 if ctrl => self.cut(),
            0x76 | 0x56 if ctrl => self.paste(),
            0x7a if ctrl && !shift => {
                if self.name.undo() {
                    self.typed();
                }
            }
            // Ctrl+Y and Ctrl+Shift+Z.
            0x79 | 0x59 | 0x5a | 0x7a if ctrl => {
                if self.name.redo() {
                    self.typed();
                }
            }
            0x61 | 0x41 if ctrl && self.multiple => {
                self.marked = (0..self.entries.len()).filter(|&i| !self.entries[i].dir).collect();
                self.summarize();
            }
            0x61 | 0x41 if ctrl => self.name.select_all(),
            _ if ctrl => {}
            _ => {
                // Latin-1 symbols equal their character; others carry it in the low 24 bits.
                let c = match symbol {
                    0x20..=0x7e | 0xa0..=0xff => char::from_u32(symbol),
                    0x0100_0100..=0x0110_ffff => char::from_u32(symbol - 0x0100_0000),
                    0xffaa..=0xffb9 => char::from_u32(symbol - 0xff80),
                    _ => None,
                };
                if let Some(c) = c {
                    self.name.type_char(c);
                    self.typed();
                }
            }
        }
        Outcome::Stay
    }

    /// Tab: takes the selected entry, going into it if it is a folder.
    fn complete(&mut self) {
        let Some(entry) = self.selected.and_then(|i| self.entries.get(i)) else { return };
        if entry.dir {
            let dir = self.dir.join(&entry.name);
            self.name.set(String::new());
            self.selected = None;
            self.enter(&dir);
        } else {
            let name = entry.name.clone();
            self.name.set(name);
        }
    }

    fn copy(&mut self) {
        if !self.name.selected().is_empty() {
            clipboard::copy(self.name.selected());
        }
    }

    fn cut(&mut self) {
        self.copy();
        if self.name.remove_selection() {
            self.typed();
        }
    }

    fn paste(&mut self) {
        self.name.paste(&clipboard::paste());
        self.typed();
    }

    /// The first character shown, so that the cursor stays inside the name box.
    fn name_start(&mut self) -> usize {
        let (text, cursor) = (self.name.text(), self.name.cursor());
        let mut start = 0;
        while self.fonts.width(&text[start..cursor]) > NAME.w - 14 {
            start += text[start..].chars().next().map_or(1, char::len_utf8);
        }
        start
    }

    /// Where in the text the pointer is, between the two nearest characters.
    fn index_at(&mut self, x: i32) -> usize {
        let start = self.name_start();
        let mut left = NAME.x + 6;
        let mut at = start;
        for c in self.name.text()[start..].chars() {
            let width = self.fonts.width(c.encode_utf8(&mut [0; 4]));
            if x < left + width / 2 || left + width > NAME.x + NAME.w - 6 {
                break;
            }
            left += width;
            at += c.len_utf8();
        }
        // Dragging past the left edge reaches the hidden characters one at a time.
        if x < NAME.x && start > 0 {
            at = self.name.text()[..start].char_indices().next_back().map_or(0, |c| c.0);
        }
        at
    }

    /// After typing, selects the first entry that starts with the name.
    fn typed(&mut self) {
        self.error = None;
        self.marked.clear();
        if self.save {
            self.selected = None;
            return;
        }
        let name = self.name.text().to_lowercase();
        self.selected = self
            .entries
            .iter()
            .position(|e| !name.is_empty() && e.name.to_lowercase().starts_with(&name));
        self.reveal();
    }

    fn scroll_bar(&self) -> Option<ScrollBar> {
        (self.entries.len() > ROWS).then(|| ScrollBar {
            rect: Rect::new(LIST.x + LIST.w - 2 - BAR, LIST.y + 2, BAR, LIST.h - 4),
            vertical: true,
            total: self.entries.len() as i32,
            page: ROWS as i32,
            pos: self.top as i32,
        })
    }

    /// The left button went down. `double` marks the second press of a double click.
    pub fn press(&mut self, x: i32, y: i32, double: bool) -> Outcome {
        self.press_with(x, y, double, false, false)
    }

    /// [`FileDialog::press`] with the modifier keys held, for dialogs that take several files.
    pub fn press_with(&mut self, x: i32, y: i32, double: bool, ctrl: bool, shift: bool) -> Outcome {
        if self.replace.is_some() {
            self.held = [YES, NO].into_iter().find(|r| r.contains(x, y));
            return Outcome::Stay;
        }
        self.held = [UP, OK, CANCEL].into_iter().find(|r| r.contains(x, y));
        if let Some((bar, part)) = self.scroll_bar().and_then(|b| b.hit(x, y).map(|p| (b, p))) {
            self.bar = Some((part, bar.grab(x, y)));
            self.top = bar.stepped(part, 1) as usize;
        } else if NAME.contains(x, y) {
            let at = self.index_at(x);
            self.name.move_to(at, shift);
            if double {
                self.name.select_word();
            } else {
                self.selecting = true;
            }
        } else if LIST.contains(x, y) {
            let i = self.top + ((y - LIST.y - 2).max(0) / ROW) as usize;
            if i < self.entries.len() {
                if self.multiple && (ctrl || shift) {
                    self.mark(i, shift);
                    return Outcome::Stay;
                }
                self.select(i);
                if double {
                    return self.accept();
                }
            }
        }
        Outcome::Stay
    }

    /// The pointer moved; only matters while the button is held on the scroll thumb or the name.
    pub fn motion(&mut self, x: i32, y: i32) {
        if self.selecting {
            let at = self.index_at(x);
            self.name.move_to(at, true);
        }
        if let (Some((Part::Thumb, grab)), Some(bar)) = (self.bar, self.scroll_bar()) {
            self.top = bar.dragged(x, y, grab) as usize;
        }
    }

    /// The left button went up.
    pub fn release(&mut self, x: i32, y: i32) -> Outcome {
        self.bar = None;
        self.selecting = false;
        match self.held.take().filter(|r| r.contains(x, y)) {
            Some(UP) => self.up(),
            Some(OK) if self.folders => return self.choose_folder(),
            Some(OK) => return self.accept(),
            Some(CANCEL) => return Outcome::Cancel,
            Some(YES) => return self.answer(true),
            Some(NO) => return self.answer(false),
            _ => {}
        }
        Outcome::Stay
    }

    /// Call on a timer while the button is down to repeat a scroll bar arrow.
    /// Returns whether anything moved.
    pub fn repeat(&mut self) -> bool {
        match (self.bar, self.scroll_bar()) {
            (Some((part, _)), Some(bar)) if part != Part::Thumb => {
                self.top = bar.stepped(part, 1) as usize;
                true
            }
            _ => false,
        }
    }

    /// The mouse wheel over the dialog.
    pub fn wheel(&mut self, down: bool) {
        if self.replace.is_some() {
            return;
        }
        let max = self.entries.len().saturating_sub(ROWS);
        self.top = if down { (self.top + 3).min(max) } else { self.top.saturating_sub(3) };
    }

    /// Draws the dialog: [`WIDTH`] x [`HEIGHT`] pixels of 0xRRGGBB, row by row.
    pub fn render(&mut self) -> &[u32] {
        self.draw();
        &self.canvas.px
    }

    fn draw(&mut self) {
        let bar = self.scroll_bar();
        let start = self.name_start();
        let (c, f) = (&mut self.canvas, &mut self.fonts);
        let held = self.held;
        c.fill(Rect::new(0, 0, WIDTH, HEIGHT), FACE);
        let look = format!("{}:", t(if self.save { "label.save_in" } else { "label.look_in" }));
        f.text(c, 10, PATH.y + 4, &look, DARK);
        c.field(PATH, LIGHT);
        // The end of a long path says more than its start.
        let path = f.tail(&self.dir.to_string_lossy(), PATH.w - 12);
        f.text(c, PATH.x + 6, PATH.y + 4, &path, DARK);
        button(c, f, UP, "", held == Some(UP));
        let push = i32::from(held == Some(UP));
        for i in 0..5 {
            c.fill(Rect::new(UP.x + 11 - i + push, UP.y + 6 + i + push, 1 + 2 * i, 1), DARK);
        }
        c.fill(Rect::new(UP.x + 10 + push, UP.y + 11 + push, 3, 6), DARK);

        c.field(LIST, LIGHT);
        let width = LIST.w - 4 - if bar.is_some() { BAR } else { 0 };
        for (row, entry) in self.entries.iter().enumerate().skip(self.top).take(ROWS) {
            let y = LIST.y + 2 + (row - self.top) as i32 * ROW;
            if entry.dir {
                c.art(LIST.x + 5, y + 3, &ruztpi_icons::FOLDER, ruztpi_icons::color);
            } else {
                c.art(LIST.x + 5, y, self.icon.art(), ruztpi_icons::color);
            }
            let size = if entry.dir { String::new() } else { human(entry.size) };
            let size_width = f.width(&size);
            let name = f.fit(&entry.name, width - 42 - size_width);
            let on = self.selected == Some(row) && self.marked.len() < 2 || self.marked.contains(&row);
            if on {
                let r = Rect::new(LIST.x + 23, y, f.width(&name) + 6, ROW);
                c.fill(r, HILITE);
            }
            if self.selected == Some(row) {
                c.focus(Rect::new(LIST.x + 23, y, f.width(&name) + 6, ROW), 0xffff00);
            }
            f.text(c, LIST.x + 26, y + 1, &name, if on { LIGHT } else { DARK });
            f.text(c, LIST.x + 2 + width - 6 - size_width, y + 1, &size, SHADOW);
        }
        if let Some(bar) = bar {
            bar.draw(c, self.bar.map(|b| b.0));
        }

        let field = if self.folders { "Folder:".to_string() } else { format!("{}:", t("label.file_name")) };
        f.text(c, 10, NAME.y + 4, &field, DARK);
        c.field(NAME, LIGHT);
        let text = self.name.text();
        let mut end = text.len();
        while f.width(&text[start..end]) > NAME.w - 14 && end > self.name.cursor() {
            end -= text[start..end].chars().next_back().map_or(1, char::len_utf8);
        }
        let shown = &text[start..end];
        f.text(c, NAME.x + 6, NAME.y + 4, shown, DARK);
        let (a, b) = self.name.selection();
        let (a, b) = (a.clamp(start, end), b.clamp(start, end));
        if a < b {
            let x = NAME.x + 6 + f.width(&text[start..a]);
            c.fill(Rect::new(x, NAME.y + 3, f.width(&text[a..b]), 16), HILITE);
            f.text(c, x, NAME.y + 4, &text[a..b], LIGHT);
        }
        let before = f.width(&text[start..self.name.cursor()]);
        c.fill(Rect::new(NAME.x + 6 + before, NAME.y + 4, 1, 14), DARK);
        if let Some(error) = self.error {
            f.text(c, 10, TYPE.y + 4, error, 0xb8143c);
        } else {
            f.text(c, 10, TYPE.y + 4, &format!("{}:", t("label.file_type")), DARK);
            c.sunken(TYPE);
            let label = match &self.type_label {
                Some(label) => label.clone(),
                None if self.folders => "Folder".to_string(),
                None if self.extensions.is_empty() => t("label.all_files").to_string(),
                None => self.extensions.join(", ").to_uppercase(),
            };
            let label = f.fit(&label, TYPE.w - 12);
            f.text(c, TYPE.x + 6, TYPE.y + 4, &label, DARK);
        }
        let ok = match (self.folders, self.save) {
            (true, _) => t("button.choose"),
            (_, true) => t("button.save"),
            _ => t("button.open"),
        };
        for (r, label) in [(OK, ok), (CANCEL, t("button.cancel"))] {
            button(c, f, r, label, held == Some(r));
        }

        if let Some(path) = &self.replace {
            c.fill(ASK, FACE);
            c.raised(ASK);
            c.fill(Rect::new(ASK.x + 3, ASK.y + 3, ASK.w - 6, 18), HILITE);
            f.text(c, ASK.x + 8, ASK.y + 5, t("dialog.replace_title"), LIGHT);
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let name = f.fit(&name, ASK.w - 24);
            f.text(c, ASK.x + 12, ASK.y + 28, &name, DARK);
            f.text(c, ASK.x + 12, ASK.y + 44, t("dialog.replace"), DARK);
            for (r, label) in [(YES, t("button.yes")), (NO, t("button.no"))] {
                button(c, f, r, label, held == Some(r));
            }
        }
    }
}

fn human(n: u64) -> String {
    match n {
        0..=1023 => format!("{n} B"),
        1024..=1_048_575 => format!("{} KB", n.div_ceil(1024)),
        _ => format!("{:.1} MB", n as f64 / 1_048_576.0),
    }
}

#[cfg(test)]
mod tests;
