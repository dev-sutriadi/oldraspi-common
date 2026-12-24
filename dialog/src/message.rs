//! Message, question, "save changes?" and About boxes.

use ruztpi_ui::{
    draw::{button, Canvas, Fonts, Rect, DARK, FACE},
    tr,
};

/// The button that closed a box.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answer {
    Ok,
    Yes,
    No,
    /// Also Escape.
    Cancel,
}

const BUTTON: (i32, i32) = (80, 24);

/// A small box with a text and a row of buttons. Like [`crate::FileDialog`] it draws into its
/// own pixel buffer; open a window of [`MessageBox::size`] for it.
pub struct MessageBox {
    title: String,
    lines: Vec<String>,
    buttons: &'static [Answer],
    /// 32x32 ARGB picture to the left of the text.
    picture: Option<Vec<u32>>,
    held: Option<usize>,
    canvas: Canvas,
    fonts: Fonts,
}

impl MessageBox {
    fn new(title: &str, text: &str, buttons: &'static [Answer], picture: Option<Vec<u32>>) -> Self {
        let mut fonts = Fonts::load();
        let left = if picture.is_some() { 68 } else { 16 };
        let lines = fonts.wrap(text, 340 - left - 16);
        let height = (18 + lines.len() as i32 * 18 + 52).max(if picture.is_some() { 150 } else { 110 });
        MessageBox {
            title: title.to_string(),
            lines,
            buttons,
            picture,
            held: None,
            canvas: Canvas::new(340, height),
            fonts,
        }
    }

    /// Something to tell, with OK.
    pub fn message(title: &str, text: &str) -> Self {
        Self::new(title, text, &[Answer::Ok], None)
    }

    /// A yes or no question.
    pub fn confirm(title: &str, text: &str) -> Self {
        Self::new(title, text, &[Answer::Yes, Answer::No], None)
    }

    /// A question with yes, no and cancel.
    pub fn ask(title: &str, text: &str) -> Self {
        Self::new(title, text, &[Answer::Yes, Answer::No, Answer::Cancel], None)
    }

    /// Asked before unsaved work in `name` is lost: Yes saves, No discards.
    pub fn save_changes(name: &str) -> Self {
        let text = format!("{} {name}?", tr("Simpan perubahan pada", "Save the changes to"));
        let title = tr("Simpan perubahan?", "Save changes?");
        Self::new(title, &text, &[Answer::Yes, Answer::No, Answer::Cancel], None)
    }

    /// The About box. `icon` is `_NET_WM_ICON` data (width, height, ARGB pixels, repeated);
    /// its 32x32 picture is shown.
    pub fn about(title: &str, lines: &[&str], icon: &[u32]) -> Self {
        let mut at = 0;
        let mut picture = None;
        while at + 2 <= icon.len() {
            let n = icon[at] as usize * icon[at + 1] as usize;
            if icon[at] == 32 && icon[at + 1] == 32 {
                picture = icon.get(at + 2..at + 2 + n).map(<[u32]>::to_vec);
            }
            at += 2 + n;
        }
        Self::new(title, &lines.join("\n"), &[Answer::Ok], picture)
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    /// Width and height in pixels.
    pub fn size(&self) -> (i32, i32) {
        (self.canvas.w, self.canvas.h)
    }

    fn rect(&self, i: usize) -> Rect {
        let n = self.buttons.len() as i32;
        let x = (self.canvas.w - n * BUTTON.0 - (n - 1) * 12) / 2 + i as i32 * (BUTTON.0 + 12);
        Rect::new(x, self.canvas.h - BUTTON.1 - 12, BUTTON.0, BUTTON.1)
    }

    fn at(&self, x: i32, y: i32) -> Option<usize> {
        (0..self.buttons.len()).find(|&i| self.rect(i).contains(x, y))
    }

    /// A key press by X11 key symbol. Enter takes the first button.
    pub fn key(&self, symbol: u32) -> Option<Answer> {
        let has = |a: Answer| self.buttons.contains(&a).then_some(a);
        match symbol {
            0xff0d | 0xff8d => self.buttons.first().copied(),
            0x20 => has(Answer::Ok),
            // Escape: the most harmless button there is.
            0xff1b => has(Answer::Cancel).or(has(Answer::No)).or(has(Answer::Ok)),
            // "Ya" or "Yes", "Tidak" or "No".
            0x79 | 0x59 => has(Answer::Yes),
            0x74 | 0x54 | 0x6e | 0x4e => has(Answer::No),
            _ => None,
        }
    }

    /// The left button went down.
    pub fn press(&mut self, x: i32, y: i32) {
        self.held = self.at(x, y);
    }

    /// The left button went up.
    pub fn release(&mut self, x: i32, y: i32) -> Option<Answer> {
        let held = self.held.take()?;
        (self.at(x, y) == Some(held)).then(|| self.buttons[held])
    }

    /// Draws the box: rows of 0xRRGGBB pixels as wide as [`MessageBox::size`] says.
    pub fn render(&mut self) -> &[u32] {
        let (w, h) = self.size();
        let left = if self.picture.is_some() { 68 } else { 16 };
        self.canvas.fill(Rect::new(0, 0, w, h), FACE);
        if let Some(picture) = &self.picture {
            for (i, &px) in picture.iter().enumerate() {
                if px >> 24 > 127 {
                    self.canvas.set(20 + i as i32 % 32, 18 + i as i32 / 32, px & 0xffffff);
                }
            }
            self.canvas.rule(10, h - 50, w - 20);
        }
        for (i, line) in self.lines.iter().enumerate() {
            self.fonts.text(&mut self.canvas, left, 18 + i as i32 * 18, line, DARK);
        }
        for (i, answer) in self.buttons.iter().enumerate() {
            let label = match answer {
                Answer::Ok => "OK",
                Answer::Yes => tr("Ya", "Yes"),
                Answer::No => tr("Tidak", "No"),
                Answer::Cancel => tr("Batal", "Cancel"),
            };
            let r = self.rect(i);
            button(&mut self.canvas, &mut self.fonts, r, label, self.held == Some(i));
        }
        &self.canvas.px
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_and_mouse_answer() {
        let mut b = MessageBox::save_changes("surat.txt");
        assert_eq!(b.key(0xff1b), Some(Answer::Cancel));
        assert_eq!(b.key(0x74), Some(Answer::No));
        assert_eq!(b.key(0xff0d), Some(Answer::Yes));
        let r = b.rect(1);
        b.press(r.x + 2, r.y + 2);
        assert_eq!(b.release(r.x + 3, r.y + 3), Some(Answer::No));
        b.press(r.x + 2, r.y + 2);
        assert_eq!(b.release(0, 0), None);
        assert_eq!(b.render().len(), (b.size().0 * b.size().1) as usize);
        assert_eq!(MessageBox::message("a", "b").key(0x79), None);
    }

    #[test]
    fn about_picks_the_large_icon() {
        let mut icon = vec![16, 16];
        icon.extend([0; 256]);
        icon.extend([32, 32]);
        icon.extend([0xff00_0000; 1024]);
        let mut b = MessageBox::about("Tentang", &["Ruztpi", "MIT"], &icon);
        assert_eq!(b.size(), (340, 150));
        assert_eq!(b.render()[(18 * 340 + 20) as usize], 0);
    }
}
