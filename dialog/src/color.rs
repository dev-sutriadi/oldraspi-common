//! Choosing a colour by looking at it: [`ColorPalette`], the small grid that drops down from a
//! text colour or highlight button, and [`ColorDialog`], for any other colour. Both draw into
//! their own pixel buffer, like the other dialogs.

use ruztpi_text::t;
use ruztpi_ui::draw::{button, Canvas, Fonts, Rect, DARK, FACE, HILITE, LIGHT, SHADOW};

/// The 28 basic colours, in two rows of 14.
#[rustfmt::skip]
pub const COLORS: [u32; 28] = [
    0x000000, 0x808080, 0x800000, 0x808000, 0x008000, 0x008080, 0x000080, 0x800080, 0x808040, 0x004040,
    0x0080ff, 0x004080, 0x5a1030, 0x804000,
    0xffffff, 0xc0c0c0, 0xff0000, 0xffff00, 0x00ff00, 0x00ffff, 0x0000ff, 0xff00ff, 0xffff80, 0x00ff80,
    0x80ffff, 0x8080ff, 0xb8143c, 0xff8040,
];

/// The 40 colours of the classic office palette with their names, for 8 columns.
pub fn standard_colors() -> Vec<(u32, &'static str)> {
    vec![
        (0x000000, t("color.name.black")),
        (0x993300, t("color.name.brown")),
        (0x333300, t("color.name.olive_green")),
        (0x003300, t("color.name.dark_green")),
        (0x003366, t("color.name.dark_teal")),
        (0x000080, t("color.name.dark_blue")),
        (0x333399, t("color.name.indigo")),
        (0x333333, t("color.name.gray80")),
        (0x800000, t("color.name.dark_red")),
        (0xff6600, t("color.name.orange")),
        (0x808000, t("color.name.dark_yellow")),
        (0x008000, t("color.name.green")),
        (0x008080, t("color.name.teal")),
        (0x0000ff, t("color.name.blue")),
        (0x666699, t("color.name.blue_gray")),
        (0x808080, t("color.name.gray50")),
        (0xff0000, t("color.name.red")),
        (0xff9900, t("color.name.light_orange")),
        (0x99cc00, t("color.name.lime")),
        (0x339966, t("color.name.sea_green")),
        (0x33cccc, t("color.name.aqua")),
        (0x3366ff, t("color.name.light_blue")),
        (0x800080, t("color.name.violet")),
        (0x969696, t("color.name.gray40")),
        (0xff00ff, t("color.name.pink")),
        (0xffcc00, t("color.name.gold")),
        (0xffff00, t("color.name.yellow")),
        (0x00ff00, t("color.name.bright_green")),
        (0x00ffff, t("color.name.turquoise")),
        (0x00ccff, t("color.name.sky_blue")),
        (0x993366, t("color.name.plum")),
        (0xc0c0c0, t("color.name.gray25")),
        (0xff99cc, t("color.name.rose")),
        (0xffcc99, t("color.name.tan")),
        (0xffff99, t("color.name.light_yellow")),
        (0xccffcc, t("color.name.light_green")),
        (0xccffff, t("color.name.light_turquoise")),
        (0x99ccff, t("color.name.pale_blue")),
        (0xcc99ff, t("color.name.lavender")),
        (0xffffff, t("color.name.white")),
    ]
}

/// The 15 marker colours that a DOCX highlight can have, with their names, for 5 columns.
pub fn highlight_colors() -> Vec<(u32, &'static str)> {
    vec![
        (0xffff00, t("color.name.yellow")),
        (0x00ff00, t("color.name.bright_green")),
        (0x00ffff, t("color.name.turquoise")),
        (0xff00ff, t("color.name.pink")),
        (0x0000ff, t("color.name.blue")),
        (0xff0000, t("color.name.red")),
        (0x000080, t("color.name.dark_blue")),
        (0x008080, t("color.name.teal")),
        (0x008000, t("color.name.green")),
        (0x800080, t("color.name.violet")),
        (0x800000, t("color.name.dark_red")),
        (0x808000, t("color.name.dark_yellow")),
        (0x808080, t("color.name.gray50")),
        (0xc0c0c0, t("color.name.gray25")),
        (0x000000, t("color.name.black")),
    ]
}

const CELL: i32 = 18;
const PAD: i32 = 6;
const ROW_H: i32 = 22;
const NAME_H: i32 = 16;
/// Room for the buttons and the colour name under narrow grids.
const MIN_W: i32 = 144;

/// What a [`ColorPalette`] was told.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pick {
    Stay,
    /// Escape.
    Cancel,
    Color(u32),
    /// The button above the grid: automatic text colour, or no highlight.
    NoColor,
    /// "More colors...": open a [`ColorDialog`].
    More,
}

/// A grid of named colour squares that drops down from a toolbar button. It may have a "no
/// colour" button above the grid and "More colors..." below; the name of the colour under the
/// pointer (else of the current one) is shown at the bottom. Show [`ColorPalette::render`] in a
/// popup of [`ColorPalette::size`].
pub struct ColorPalette {
    colors: Vec<(u32, String)>,
    cols: usize,
    none: Option<String>,
    more: bool,
    current: Option<u32>,
    /// Item under the pointer or the keyboard: 0.. are squares, then `NONE` and `MORE`.
    hot: Option<usize>,
    canvas: Canvas,
    fonts: Fonts,
}

const NONE: usize = usize::MAX - 1;
const MORE: usize = usize::MAX;

impl ColorPalette {
    /// `colors` is [`standard_colors`] (8 columns), [`highlight_colors`] (5) or the
    /// application's own `(0xRRGGBB, name)` list; `current` is marked.
    pub fn new(colors: &[(u32, &str)], cols: usize, current: Option<u32>) -> Self {
        let mut p = ColorPalette {
            colors: colors.iter().map(|&(c, n)| (c, n.to_string())).collect(),
            cols: cols.max(1),
            none: None,
            more: false,
            current,
            hot: None,
            canvas: Canvas::new(1, 1),
            fonts: Fonts::load(),
        };
        p.resize();
        p
    }

    /// Adds a button above the grid: `t("color.auto")`, `t("color.none")` or any other text.
    pub fn with_none(mut self, label: &str) -> Self {
        self.none = Some(label.to_string());
        self.resize();
        self
    }

    /// Adds "More colors..." below the grid.
    pub fn with_more(mut self) -> Self {
        self.more = true;
        self.resize();
        self
    }

    fn resize(&mut self) {
        let w = (self.cols as i32 * CELL).max(MIN_W) + 2 * PAD;
        let h = self.name_rect().y + NAME_H + PAD;
        self.canvas = Canvas::new(w, h);
    }

    /// Width and height in pixels.
    pub fn size(&self) -> (i32, i32) {
        (self.canvas.w, self.canvas.h)
    }

    fn inner_w(&self) -> i32 {
        (self.cols as i32 * CELL).max(MIN_W)
    }

    fn top(&self) -> i32 {
        PAD + if self.none.is_some() { ROW_H + 4 } else { 0 }
    }

    fn cell(&self, i: usize) -> Rect {
        let left = PAD + (self.inner_w() - self.cols as i32 * CELL) / 2;
        Rect::new(left + (i % self.cols) as i32 * CELL, self.top() + (i / self.cols) as i32 * CELL, CELL, CELL)
    }

    fn none_rect(&self) -> Rect {
        Rect::new(PAD, PAD, self.inner_w(), ROW_H)
    }

    fn grid_bottom(&self) -> i32 {
        self.top() + self.colors.len().div_ceil(self.cols) as i32 * CELL + 4
    }

    fn more_rect(&self) -> Rect {
        Rect::new(PAD, self.grid_bottom(), self.inner_w(), ROW_H)
    }

    fn name_rect(&self) -> Rect {
        let below = if self.more { ROW_H + 4 } else { 0 };
        Rect::new(PAD, self.grid_bottom() + below, self.inner_w(), NAME_H)
    }

    fn at(&self, x: i32, y: i32) -> Option<usize> {
        if self.none.is_some() && self.none_rect().contains(x, y) {
            return Some(NONE);
        }
        if self.more && self.more_rect().contains(x, y) {
            return Some(MORE);
        }
        (0..self.colors.len()).find(|&i| self.cell(i).contains(x, y))
    }

    fn pick(&self, item: Option<usize>) -> Pick {
        match item {
            Some(NONE) => Pick::NoColor,
            Some(MORE) => Pick::More,
            Some(i) => self.colors.get(i).map_or(Pick::Stay, |c| Pick::Color(c.0)),
            None => Pick::Stay,
        }
    }

    /// The pointer moved. True when the palette needs to be drawn again.
    pub fn motion(&mut self, x: i32, y: i32) -> bool {
        let hot = self.at(x, y);
        std::mem::replace(&mut self.hot, hot) != hot
    }

    /// The left button went up over the palette; this also serves press-drag-release menus.
    pub fn release(&mut self, x: i32, y: i32) -> Pick {
        self.pick(self.at(x, y))
    }

    /// A key press by X11 key symbol: arrows, Home and End move, Enter or Space takes,
    /// Escape leaves.
    pub fn key(&mut self, symbol: u32) -> Pick {
        let cols = self.cols as isize;
        // "No colour", the squares, "More colours", in one row of items.
        let first = isize::from(self.none.is_some());
        let n = self.colors.len() as isize;
        let total = first + n + isize::from(self.more);
        let at = self.hot.map(|i| match i {
            NONE => 0,
            MORE => total - 1,
            i => first + i as isize,
        });
        let to = match (symbol, at) {
            (0xff1b, _) => return Pick::Cancel,
            (0xff0d | 0xff8d | 0x20, _) => return self.pick(self.hot),
            (0xff50, _) => 0,
            (0xff57, _) => total - 1,
            (0xff51..=0xff54, None) => first,
            (0xff51, Some(at)) => (at - 1).rem_euclid(total),
            (0xff53, Some(at)) => (at + 1).rem_euclid(total),
            (0xff52, Some(at)) => (at - cols).max(0),
            (0xff54, Some(at)) => (at + cols).min(total - 1),
            _ => return Pick::Stay,
        };
        self.hot = Some(if to < first {
            NONE
        } else if to - first < n {
            (to - first) as usize
        } else {
            MORE
        });
        Pick::Stay
    }

    /// Draws the palette: rows of 0xRRGGBB pixels as wide as [`ColorPalette::size`] says.
    pub fn render(&mut self) -> &[u32] {
        let (w, h) = self.size();
        self.canvas.fill(Rect::new(0, 0, w, h), FACE);
        self.canvas.raised(Rect::new(0, 0, w, h));
        if let Some(label) = &self.none {
            let r = self.none_rect();
            button(&mut self.canvas, &mut self.fonts, r, label, self.current.is_none());
            if self.hot == Some(NONE) {
                self.canvas.focus(Rect::new(r.x + 3, r.y + 3, r.w - 6, r.h - 6), DARK);
            }
        }
        for (i, &(color, _)) in self.colors.iter().enumerate() {
            let r = self.cell(i);
            if self.hot == Some(i) || self.current == Some(color) {
                self.canvas.fill(r, if self.hot == Some(i) { HILITE } else { DARK });
                self.canvas.fill(Rect::new(r.x + 1, r.y + 1, r.w - 2, r.h - 2), LIGHT);
            }
            swatch(&mut self.canvas, Rect::new(r.x + 2, r.y + 2, r.w - 4, r.h - 4), color);
        }
        if self.more {
            let r = self.more_rect();
            button(&mut self.canvas, &mut self.fonts, r, t("color.more"), false);
            if self.hot == Some(MORE) {
                self.canvas.focus(Rect::new(r.x + 3, r.y + 3, r.w - 6, r.h - 6), DARK);
            }
        }
        let shown = match self.hot {
            Some(i) => self.colors.get(i),
            None => self.colors.iter().find(|c| Some(c.0) == self.current),
        };
        if let Some((_, name)) = shown {
            let r = self.name_rect();
            let name = self.fonts.fit(name, r.w);
            let x = r.x + (r.w - self.fonts.width(&name)) / 2;
            self.fonts.text(&mut self.canvas, x, r.y + 1, &name, DARK);
        }
        &self.canvas.px
    }
}

fn swatch(c: &mut Canvas, r: Rect, color: u32) {
    c.fill(r, SHADOW);
    c.fill(Rect::new(r.x + 1, r.y + 1, r.w - 2, r.h - 2), color);
}

/// Hue 0..360, saturation and value 0..1.
fn rgb((h, s, v): (f32, f32, f32)) -> u32 {
    let channel = |n: f32| {
        let k = (n + h / 60.0) % 6.0;
        ((v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)) * 255.0).round() as u32
    };
    channel(5.0) << 16 | channel(3.0) << 8 | channel(1.0)
}

fn hsv(color: u32) -> (f32, f32, f32) {
    let [r, g, b] = [16, 8, 0].map(|n| (color >> n & 255) as f32 / 255.0);
    let max = r.max(g).max(b);
    let d = max - r.min(g).min(b);
    let h = if d == 0.0 {
        0.0
    } else if max == r {
        60.0 * ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    (h, if max == 0.0 { 0.0 } else { d / max }, max)
}

/// Six hex digits, with or without `#`.
pub fn parse_hex(text: &str) -> Option<u32> {
    let digits = text.trim().trim_start_matches('#');
    (digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| u32::from_str_radix(digits, 16).ok())
        .flatten()
}

/// What a [`ColorDialog`] was told.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ColorOutcome {
    Stay,
    Cancel,
    Accept(u32),
}

pub const COLOR_WIDTH: i32 = 300;
pub const COLOR_HEIGHT: i32 = 260;

const FIELD: Rect = Rect { x: 10, y: 10, w: 242, h: 132 };
const SLIDER: Rect = Rect { x: 266, y: 10, w: 20, h: 132 };
const BASIC: (i32, i32) = (10, 150);
const BASIC_CELL: i32 = 20;
const BEFORE: Rect = Rect { x: 10, y: 196, w: 36, h: 24 };
const AFTER: Rect = Rect { x: 46, y: 196, w: 36, h: 24 };
const HEX: Rect = Rect { x: 180, y: 197, w: 110, h: 22 };
const OK: Rect = Rect { x: 62, y: 228, w: 80, h: 24 };
const CANCEL: Rect = Rect { x: 158, y: 228, w: 80, h: 24 };

#[derive(Clone, Copy, PartialEq)]
enum Held {
    Field,
    Slider,
    Ok,
    Cancel,
}

/// Any colour: a field of hues, a brightness slider, the basic colours and a `#rrggbb` box.
/// Show [`ColorDialog::render`] in a window of [`COLOR_WIDTH`] x [`COLOR_HEIGHT`].
pub struct ColorDialog {
    before: u32,
    color: u32,
    /// Kept apart from `color`, so that hue survives black and grey.
    hsv: (f32, f32, f32),
    hex: String,
    /// The hex box still shows the chosen colour; the first key replaces it.
    fresh: bool,
    held: Option<Held>,
    canvas: Canvas,
    fonts: Fonts,
}

impl ColorDialog {
    pub fn new(color: u32) -> Self {
        let color = color & 0xffffff;
        ColorDialog {
            before: color,
            color,
            hsv: hsv(color),
            hex: format!("#{color:06x}"),
            fresh: true,
            held: None,
            canvas: Canvas::new(COLOR_WIDTH, COLOR_HEIGHT),
            fonts: Fonts::load(),
        }
    }

    pub fn title(&self) -> &'static str {
        t("color.title")
    }

    fn set(&mut self, color: u32) {
        self.color = color;
        self.hsv = hsv(color);
        self.hex = format!("#{color:06x}");
        self.fresh = true;
    }

    fn drag(&mut self, x: i32, y: i32) {
        let part = |v: i32, from: i32, len: i32| (v - from).clamp(0, len - 1) as f32 / (len - 1) as f32;
        let (mut h, mut s, mut v) = self.hsv;
        match self.held {
            Some(Held::Field) => {
                h = part(x, FIELD.x, FIELD.w) * 359.0;
                s = 1.0 - part(y, FIELD.y, FIELD.h);
                // A colour picked from a dark slider would look black.
                if v < 0.05 {
                    v = 1.0;
                }
            }
            Some(Held::Slider) => v = 1.0 - part(y, SLIDER.y, SLIDER.h),
            _ => return,
        }
        self.hsv = (h, s, v);
        self.color = rgb(self.hsv);
        self.hex = format!("#{:06x}", self.color);
        self.fresh = true;
    }

    fn basic(i: usize) -> Rect {
        Rect::new(BASIC.0 + (i % 14) as i32 * BASIC_CELL, BASIC.1 + (i / 14) as i32 * BASIC_CELL, BASIC_CELL - 2, BASIC_CELL - 2)
    }

    pub fn press(&mut self, x: i32, y: i32) {
        self.held = [(FIELD, Held::Field), (SLIDER, Held::Slider), (OK, Held::Ok), (CANCEL, Held::Cancel)]
            .into_iter()
            .find_map(|(r, held)| r.contains(x, y).then_some(held));
        self.drag(x, y);
        if let Some(i) = (0..COLORS.len()).find(|&i| Self::basic(i).contains(x, y)) {
            self.set(COLORS[i]);
        }
        if BEFORE.contains(x, y) {
            self.set(self.before);
        }
    }

    pub fn motion(&mut self, x: i32, y: i32) {
        self.drag(x, y);
    }

    pub fn release(&mut self, x: i32, y: i32) -> ColorOutcome {
        match self.held.take() {
            Some(Held::Ok) if OK.contains(x, y) => ColorOutcome::Accept(self.color),
            Some(Held::Cancel) if CANCEL.contains(x, y) => ColorOutcome::Cancel,
            _ => ColorOutcome::Stay,
        }
    }

    /// A key press by X11 key symbol. Hex digits go to the `#rrggbb` box.
    pub fn key(&mut self, symbol: u32) -> ColorOutcome {
        match symbol {
            0xff1b => return ColorOutcome::Cancel,
            0xff0d | 0xff8d => return ColorOutcome::Accept(self.color),
            0xff08 => {
                self.fresh = false;
                self.hex.pop();
            }
            _ => {
                let c = char::from_u32(symbol).filter(|c| c.is_ascii_hexdigit() || *c == '#');
                let Some(c) = c else { return ColorOutcome::Stay };
                if self.fresh {
                    self.hex = String::from("#");
                    self.fresh = false;
                }
                if c != '#' && self.hex.trim_start_matches('#').len() < 6 {
                    self.hex.push(c.to_ascii_lowercase());
                }
            }
        }
        if let Some(color) = parse_hex(&self.hex) {
            self.color = color;
            self.hsv = hsv(color);
        }
        ColorOutcome::Stay
    }

    /// Draws the dialog: rows of [`COLOR_WIDTH`] 0xRRGGBB pixels.
    pub fn render(&mut self) -> &[u32] {
        let c = &mut self.canvas;
        let f = &mut self.fonts;
        c.fill(Rect::new(0, 0, c.w, c.h), FACE);
        let (h, s, v) = self.hsv;
        c.field(Rect::new(FIELD.x - 2, FIELD.y - 2, FIELD.w + 4, FIELD.h + 4), LIGHT);
        for y in 0..FIELD.h {
            let sat = 1.0 - y as f32 / (FIELD.h - 1) as f32;
            for x in 0..FIELD.w {
                c.set(FIELD.x + x, FIELD.y + y, rgb((x as f32 / (FIELD.w - 1) as f32 * 359.0, sat, 1.0)));
            }
        }
        // A ring marks the chosen hue and saturation.
        let mx = FIELD.x + (h / 359.0 * (FIELD.w - 1) as f32).round() as i32;
        let my = FIELD.y + ((1.0 - s) * (FIELD.h - 1) as f32).round() as i32;
        for (d, color) in [(4, DARK), (3, LIGHT)] {
            c.fill(Rect::new(mx - d, my - d, 2 * d + 1, 1), color);
            c.fill(Rect::new(mx - d, my + d, 2 * d + 1, 1), color);
            c.fill(Rect::new(mx - d, my - d, 1, 2 * d + 1), color);
            c.fill(Rect::new(mx + d, my - d, 1, 2 * d + 1), color);
        }
        c.field(Rect::new(SLIDER.x - 2, SLIDER.y - 2, SLIDER.w + 4, SLIDER.h + 4), LIGHT);
        for y in 0..SLIDER.h {
            let value = 1.0 - y as f32 / (SLIDER.h - 1) as f32;
            c.fill(Rect::new(SLIDER.x, SLIDER.y + y, SLIDER.w, 1), rgb((h, s, value)));
        }
        let sy = SLIDER.y + ((1.0 - v) * (SLIDER.h - 1) as f32).round() as i32;
        for i in 0..5 {
            c.fill(Rect::new(SLIDER.x + SLIDER.w + 3 + i, sy - i, 1, 2 * i + 1), DARK);
        }
        for (i, &color) in COLORS.iter().enumerate() {
            swatch(c, Self::basic(i), color);
        }
        c.field(Rect::new(BEFORE.x - 2, BEFORE.y - 2, BEFORE.w + AFTER.w + 4, BEFORE.h + 4), LIGHT);
        c.fill(BEFORE, self.before);
        c.fill(AFTER, self.color);
        c.field(HEX, LIGHT);
        f.text(c, HEX.x + 8, HEX.y + 4, &self.hex, DARK);
        if !self.fresh {
            c.fill(Rect::new(HEX.x + 8 + f.width(&self.hex), HEX.y + 4, 1, 14), DARK);
        }
        button(c, f, OK, t("button.ok"), self.held == Some(Held::Ok));
        button(c, f, CANCEL, t("button.cancel"), self.held == Some(Held::Cancel));
        &c.px
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENTER: u32 = 0xff0d;
    const RIGHT: u32 = 0xff53;

    fn middle(r: Rect) -> (i32, i32) {
        (r.x + r.w / 2, r.y + r.h / 2)
    }

    #[test]
    fn colors_survive_the_round_trip_through_hsv() {
        for c in COLORS.into_iter().chain(standard_colors().into_iter().chain(highlight_colors()).map(|c| c.0)) {
            assert_eq!(rgb(hsv(c)), c, "#{c:06x}");
        }
    }

    #[test]
    fn palette_takes_squares_and_buttons() {
        let colors = standard_colors();
        assert_eq!((colors.len(), highlight_colors().len()), (40, 15));
        let mut p = ColorPalette::new(&colors, 8, Some(0xff0000)).with_none("Otomatis").with_more();
        let (w, h) = p.size();
        assert_eq!(p.render().len(), (w * h) as usize);
        let (x, y) = middle(p.cell(16));
        assert!(p.motion(x, y));
        assert!(!p.motion(x, y));
        assert_eq!(p.release(x, y), Pick::Color(0xff0000));
        let (x, y) = middle(p.none_rect());
        assert_eq!(p.release(x, y), Pick::NoColor);
        let (x, y) = middle(p.more_rect());
        assert_eq!(p.release(x, y), Pick::More);
        assert_eq!(p.release(0, 0), Pick::Stay);
        p.key(0xff50);
        assert_eq!(p.key(ENTER), Pick::NoColor);
        p.key(RIGHT);
        assert_eq!(p.key(ENTER), Pick::Color(0));
        p.key(0xff57);
        assert_eq!(p.key(ENTER), Pick::More);
        assert_eq!(p.key(0xff1b), Pick::Cancel);
        // Without the extra buttons, End is the last colour.
        let mut p = ColorPalette::new(&highlight_colors(), 5, None);
        p.render();
        p.key(0xff57);
        assert_eq!(p.key(ENTER), Pick::Color(0));
    }

    #[test]
    fn dialog_takes_clicks_and_hex() {
        let mut d = ColorDialog::new(0x336699);
        d.render();
        assert_eq!(d.key(ENTER), ColorOutcome::Accept(0x336699));
        for c in "ff8800".chars() {
            d.key(c as u32);
        }
        assert_eq!(d.key(ENTER), ColorOutcome::Accept(0xff8800));
        // Top left of the field is pure red, the bottom of the slider black.
        d.press(FIELD.x, FIELD.y);
        d.release(FIELD.x, FIELD.y);
        assert_eq!(d.key(ENTER), ColorOutcome::Accept(0xff0000));
        d.press(SLIDER.x + 2, SLIDER.y);
        d.motion(SLIDER.x + 2, SLIDER.y + 400);
        d.release(SLIDER.x + 2, SLIDER.y + 400);
        assert_eq!(d.key(ENTER), ColorOutcome::Accept(0));
        let (x, y) = middle(ColorDialog::basic(17));
        d.press(x, y);
        d.press(OK.x + 2, OK.y + 2);
        assert_eq!(d.release(OK.x + 2, OK.y + 2), ColorOutcome::Accept(0xffff00));
        assert_eq!(parse_hex("#B8143c"), Some(0xb8143c));
        assert_eq!(parse_hex("12345"), None);
    }
}
