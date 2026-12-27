//! Asking for the administrator password, the same way in every application.
//!
//! The password stays in a [`Secret`]: it is drawn only as stars, never printed, and overwritten
//! with zeros when dropped. Hand it to `sudo` through standard input, never through arguments or
//! the environment, which other processes and logs can see.
//!
//! ```no_run
//! use ruztpi_dialog::{sudo, PasswordDialog, PasswordOutcome};
//! use std::{path::Path, process::Stdio};
//! let mut dialog = PasswordDialog::new();
//! if let PasswordOutcome::Accept(password) = dialog.key(0xff0d, false) {
//!     let mut child = sudo(Path::new("/usr/bin/rapk")).arg("--helper").stdin(Stdio::piped()).spawn()?;
//!     password.send(&mut child.stdin.take().expect("piped"))?;
//! }
//! # Ok::<(), std::io::Error>(())
//! ```

use ruztpi_icons::{color, CHECK, KEY};
use ruztpi_text::t;
use ruztpi_ui::draw::{button, Canvas, Fonts, Rect, DARK, FACE, LIGHT};
use std::{io, path::Path, process::Command};

/// Longest password taken, in bytes. The buffer never grows, so no copies are left behind.
const MAX: usize = 256;

/// A password. It cannot be printed or cloned, and is wiped when dropped.
#[derive(PartialEq, Eq)]
pub struct Secret(Vec<u8>);

impl Secret {
    fn new() -> Self {
        Secret(Vec::with_capacity(MAX))
    }

    /// Writes the password and a newline, the form `sudo -S` reads.
    pub fn send(&self, to: &mut impl io::Write) -> io::Result<()> {
        to.write_all(&self.0)?;
        to.write_all(b"\n")?;
        to.flush()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn chars(&self) -> usize {
        self.0.iter().filter(|&&b| b & 0xc0 != 0x80).count()
    }

    fn push(&mut self, c: char) {
        let mut bytes = [0; 4];
        let bytes = c.encode_utf8(&mut bytes).as_bytes();
        if self.0.len() + bytes.len() <= MAX {
            self.0.extend_from_slice(bytes);
        }
    }

    fn pop(&mut self) {
        while let Some(b) = self.0.pop() {
            if b & 0xc0 != 0x80 {
                break;
            }
        }
        self.wipe_spare();
    }

    fn clear(&mut self) {
        self.0.clear();
        self.wipe_spare();
    }

    /// Zeroes what lies beyond the text, where removed characters were.
    fn wipe_spare(&mut self) {
        for b in self.0.spare_capacity_mut() {
            // SAFETY: a valid, exclusively borrowed byte; volatile so the write is not optimized away.
            unsafe { std::ptr::write_volatile(b.as_mut_ptr(), 0) };
        }
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(..)")
    }
}

impl Drop for Secret {
    fn drop(&mut self) {
        self.clear();
    }
}

/// `sudo` running `program`, asking for the password on standard input. `-k` ignores an earlier
/// login, so the password is always checked. Add the program's arguments and pipes to it.
pub fn sudo(program: &Path) -> Command {
    let mut c = Command::new("sudo");
    c.args(["-k", "-S", "-p", "", "--"]).arg(program);
    c
}

/// What a [`PasswordDialog`] was told.
#[derive(PartialEq, Eq, Debug)]
pub enum PasswordOutcome {
    Stay,
    Cancel,
    /// The dialog is empty again after this.
    Accept(Secret),
}

pub const PASSWORD_WIDTH: i32 = 340;
const BUTTON: (i32, i32) = (80, 24);
const TEXT_X: i32 = 56;
const LINE: i32 = 18;

/// The "enter your password" box. Show [`PasswordDialog::render`] in a window of
/// [`PasswordDialog::size`].
pub struct PasswordDialog {
    lines: Vec<String>,
    typed: Secret,
    remember: bool,
    /// Without the "remember" box.
    once: bool,
    held: Option<usize>,
    canvas: Canvas,
    fonts: Fonts,
}

impl Default for PasswordDialog {
    fn default() -> Self {
        Self::new()
    }
}

impl PasswordDialog {
    pub fn new() -> Self {
        Self::with_lines(&[t("password.prompt")])
    }

    fn with_lines(texts: &[&str]) -> Self {
        let mut fonts = Fonts::load();
        let lines: Vec<String> =
            texts.iter().flat_map(|s| fonts.wrap(s, PASSWORD_WIDTH - TEXT_X - 16)).collect();
        let height = 16 + lines.len() as i32 * LINE + 8 + 22 + 8 + 16 + 16 + BUTTON.1 + 12;
        PasswordDialog {
            lines,
            typed: Secret::new(),
            remember: false,
            once: false,
            held: None,
            canvas: Canvas::new(PASSWORD_WIDTH, height),
            fonts,
        }
    }

    /// The same question after sudo refused the password.
    pub fn wrong() -> Self {
        Self::with_lines(&[t("password.wrong"), t("password.prompt")])
    }

    /// Leaves out the "remember while open" box, for a program that needs the password only once.
    pub fn once(mut self) -> Self {
        if !self.once {
            self.once = true;
            let (w, h) = self.size();
            self.canvas = Canvas::new(w, h - 24);
        }
        self
    }

    pub fn title(&self) -> &'static str {
        t("password.title")
    }

    /// Width and height in pixels.
    pub fn size(&self) -> (i32, i32) {
        (self.canvas.w, self.canvas.h)
    }

    fn field(&self) -> Rect {
        Rect::new(TEXT_X, 16 + self.lines.len() as i32 * LINE + 8, PASSWORD_WIDTH - TEXT_X - 16, 22)
    }

    /// The "remember while open" box was ticked. The application then keeps the accepted
    /// [`Secret`] in memory, never on disk, and drops it as soon as sudo refuses it.
    pub fn remember(&self) -> bool {
        self.remember
    }

    fn check_rect(&self) -> Rect {
        let f = self.field();
        Rect::new(f.x, f.y + f.h + 8, f.w, 16)
    }

    fn rect(&self, i: usize) -> Rect {
        let x = PASSWORD_WIDTH / 2 - BUTTON.0 - 6 + i as i32 * (BUTTON.0 + 12);
        Rect::new(x, self.canvas.h - BUTTON.1 - 12, BUTTON.0, BUTTON.1)
    }

    fn accept(&mut self) -> PasswordOutcome {
        PasswordOutcome::Accept(std::mem::replace(&mut self.typed, Secret::new()))
    }

    fn cancel(&mut self) -> PasswordOutcome {
        self.typed.clear();
        PasswordOutcome::Cancel
    }

    /// A key press by X11 key symbol; `ctrl` lets Ctrl+U empty the field.
    pub fn key(&mut self, symbol: u32, ctrl: bool) -> PasswordOutcome {
        match symbol {
            0xff0d | 0xff8d => return self.accept(),
            0xff1b => return self.cancel(),
            0xff08 => self.typed.pop(),
            _ if ctrl => {
                if symbol == 0x75 || symbol == 0x55 {
                    self.typed.clear();
                }
            }
            _ => {
                let code = match symbol {
                    0x20..=0x7e | 0xa0..=0xff => Some(symbol),
                    // The keypad: digits and operators are ASCII with an offset.
                    0xffaa..=0xffb9 => Some(symbol - 0xff80),
                    0x0100_0100..=0x0110_ffff => Some(symbol - 0x0100_0000),
                    _ => None,
                };
                if let Some(c) = code.and_then(char::from_u32) {
                    self.typed.push(c);
                }
            }
        }
        PasswordOutcome::Stay
    }

    fn at(&self, x: i32, y: i32) -> Option<usize> {
        (0..2).find(|&i| self.rect(i).contains(x, y))
    }

    /// The left button went down.
    pub fn press(&mut self, x: i32, y: i32) {
        self.held = self.at(x, y);
        if !self.once && self.check_rect().contains(x, y) {
            self.remember = !self.remember;
        }
    }

    /// The left button went up.
    pub fn release(&mut self, x: i32, y: i32) -> PasswordOutcome {
        match self.held.take() {
            Some(i) if self.at(x, y) == Some(i) => {
                if i == 0 {
                    self.accept()
                } else {
                    self.cancel()
                }
            }
            _ => PasswordOutcome::Stay,
        }
    }

    /// Draws the box: rows of 0xRRGGBB pixels as wide as [`PasswordDialog::size`] says.
    pub fn render(&mut self) -> &[u32] {
        let (w, h) = self.size();
        self.canvas.fill(Rect::new(0, 0, w, h), FACE);
        // The key, at twice its size.
        for (y, row) in KEY.iter().enumerate() {
            for (x, b) in row.bytes().enumerate() {
                if let Some(c) = color(b) {
                    self.canvas.fill(Rect::new(14 + 2 * x as i32, 16 + 2 * y as i32, 2, 2), c);
                }
            }
        }
        for (i, line) in self.lines.iter().enumerate() {
            self.fonts.text(&mut self.canvas, TEXT_X, 16 + i as i32 * LINE, line, DARK);
        }
        let field = self.field();
        self.canvas.field(field, LIGHT);
        let stars = "*".repeat(self.typed.chars());
        let shown = self.fonts.tail(&stars, field.w - 14);
        self.fonts.text(&mut self.canvas, field.x + 6, field.y + 4, &shown, DARK);
        let caret = field.x + 6 + self.fonts.width(&shown);
        self.canvas.fill(Rect::new(caret, field.y + 4, 1, 14), DARK);
        if !self.once {
            let r = self.check_rect();
            let square = Rect::new(r.x, r.y + 2, 13, 13);
            self.canvas.field(square, LIGHT);
            if self.remember {
                self.canvas.art(square.x + 3, square.y + 3, &CHECK, color);
            }
            self.fonts.text(&mut self.canvas, r.x + 20, r.y + 1, t("password.remember"), DARK);
        }
        for (i, label) in [t("button.ok"), t("button.cancel")].into_iter().enumerate() {
            let r = self.rect(i);
            button(&mut self.canvas, &mut self.fonts, r, label, self.held == Some(i));
        }
        &self.canvas.px
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(d: &mut PasswordDialog, text: &str) {
        for c in text.chars() {
            let code = u32::from(c);
            d.key(if code > 0xff { code + 0x0100_0000 } else { code }, false);
        }
    }

    fn sent(outcome: PasswordOutcome) -> Vec<u8> {
        let PasswordOutcome::Accept(secret) = outcome else { panic!("not accepted") };
        let mut out = Vec::new();
        secret.send(&mut out).unwrap();
        out
    }

    #[test]
    fn typing_editing_and_sending() {
        let mut d = PasswordDialog::new();
        typed(&mut d, "r4h a€");
        d.key(0xff08, false);
        d.key(0xffb7, false);
        d.render();
        assert_eq!(d.typed.chars(), 6);
        assert_eq!(sent(d.key(0xff0d, false)), b"r4h a7\n");
        assert!(d.typed.is_empty(), "nothing is kept after accepting");
        typed(&mut d, "abc");
        d.key(u32::from('u'), true);
        assert!(d.typed.is_empty());
        typed(&mut d, "abc");
        assert_eq!(d.key(0xff1b, false), PasswordOutcome::Cancel);
        assert!(d.typed.is_empty());
        typed(&mut d, &"x".repeat(600));
        assert_eq!(d.typed.0.len(), MAX);
        assert_eq!(d.typed.0.capacity(), MAX, "the buffer never moved");
    }

    #[test]
    fn asking_once_has_no_remember_box() {
        let mut d = PasswordDialog::new();
        let full = d.size().1;
        let r = d.check_rect();
        d = d.once().once();
        assert_eq!(d.size().1, full - 24);
        d.press(r.x + 4, r.y + 4);
        assert!(!d.remember());
        assert!(d.rect(0).y >= d.field().y + d.field().h, "the buttons stay below the field");
        d.render();
    }

    #[test]
    fn the_password_is_never_printed_and_buttons_work() {
        let mut d = PasswordDialog::wrong();
        typed(&mut d, "hush");
        let (x, y) = (d.rect(0).x + 2, d.rect(0).y + 2);
        d.press(x, y);
        let outcome = d.release(x, y);
        assert_eq!(format!("{outcome:?}"), "Accept(Secret(..))");
        assert_eq!(sent(outcome), b"hush\n");
        assert!(!d.remember(), "off unless ticked");
        let r = d.check_rect();
        d.press(r.x + 4, r.y + 4);
        assert!(d.remember());
        let c = sudo(Path::new("/bin/x"));
        assert_eq!(c.get_args().collect::<Vec<_>>(), ["-k", "-S", "-p", "", "--", "/bin/x"]);
    }
}
