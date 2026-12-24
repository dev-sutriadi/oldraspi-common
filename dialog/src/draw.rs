//! Software canvas, classic bevels, scroll bar and text in the Ruztpi colours.

use ab_glyph::{Font, FontRef, Glyph, PxScale, ScaleFont};
use std::{collections::HashMap, sync::OnceLock};

pub const FACE: u32 = 0xced7c5;
pub const LIGHT: u32 = 0xffffff;
pub const SHADOW: u32 = 0x73866b;
pub const DARK: u32 = 0x000000;
pub const HILITE: u32 = 0x296931;
const EM: f32 = 12.0;
const MAX_GLYPHS: usize = 512;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Rect { x, y, w, h }
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

#[derive(Clone)]
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Self {
        let (w, h) = (w.max(1), h.max(1));
        Canvas { w, h, px: vec![FACE; (w * h) as usize] }
    }

    pub fn set(&mut self, x: i32, y: i32, c: u32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = c;
        }
    }

    pub fn fill(&mut self, r: Rect, c: u32) {
        let (x0, x1) = (r.x.clamp(0, self.w), (r.x + r.w).clamp(0, self.w));
        for y in r.y.max(0)..(r.y + r.h).min(self.h) {
            let row = (y * self.w) as usize;
            if x0 < x1 {
                self.px[row + x0 as usize..row + x1 as usize].fill(c);
            }
        }
    }
    fn edge(&mut self, r: Rect, top_left: u32, bottom_right: u32) {
        self.fill(Rect::new(r.x, r.y, r.w - 1, 1), top_left);
        self.fill(Rect::new(r.x, r.y, 1, r.h - 1), top_left);
        self.fill(Rect::new(r.x, r.y + r.h - 1, r.w, 1), bottom_right);
        self.fill(Rect::new(r.x + r.w - 1, r.y, 1, r.h), bottom_right);
    }

    fn inner(r: Rect) -> Rect {
        Rect::new(r.x + 1, r.y + 1, r.w - 2, r.h - 2)
    }

    /// Raised button border.
    pub fn raised(&mut self, r: Rect) {
        self.edge(r, LIGHT, DARK);
        self.edge(Self::inner(r), FACE, SHADOW);
    }

    /// Pressed button border.
    pub fn pressed(&mut self, r: Rect) {
        self.edge(r, DARK, LIGHT);
        self.edge(Self::inner(r), SHADOW, FACE);
    }

    /// Thin sunken border of status bars and sliders.
    pub fn sunken(&mut self, r: Rect) {
        self.edge(r, SHADOW, LIGHT);
    }

    /// Sunken border of text fields and lists.
    pub fn field(&mut self, r: Rect, inside: u32) {
        self.fill(r, inside);
        self.edge(r, SHADOW, LIGHT);
        self.edge(Self::inner(r), DARK, FACE);
    }

    /// Dotted rectangle that marks the keyboard focus.
    pub fn focus(&mut self, r: Rect, c: u32) {
        for x in r.x..r.x + r.w {
            for y in [r.y, r.y + r.h - 1] {
                if (x + y) & 1 == 0 {
                    self.set(x, y, c);
                }
            }
        }
        for y in r.y..r.y + r.h {
            for x in [r.x, r.x + r.w - 1] {
                if (x + y) & 1 == 0 {
                    self.set(x, y, c);
                }
            }
        }
    }

    fn blend(&mut self, x: i32, y: i32, c: u32, a: u8) {
        if a == 0 || x < 0 || y < 0 || x >= self.w || y >= self.h {
            return;
        }
        let d = &mut self.px[(y * self.w + x) as usize];
        let a = a as u32;
        let mix = |s: u32| {
            let (f, b) = (c >> s & 255, *d >> s & 255);
            ((f * a + b * (255 - a) + 127) / 255) << s
        };
        *d = mix(16) | mix(8) | mix(0);
    }

    pub fn button(&mut self, r: Rect, down: bool) {
        self.fill(r, FACE);
        if down { self.pressed(r) } else { self.raised(r) }
    }

    pub fn folder(&mut self, x: i32, y: i32) {
        self.fill(Rect::new(x, y, 7, 3), 0x7b0a2c);
        self.fill(Rect::new(x, y + 2, 15, 10), 0x7b0a2c);
        self.fill(Rect::new(x + 1, y + 3, 13, 8), 0xe04870);
        self.fill(Rect::new(x + 1, y + 4, 13, 1), 0x7b0a2c);
    }

    pub fn document(&mut self, x: i32, y: i32) {
        self.fill(Rect::new(x, y, 11, 14), 0x3a1020);
        self.fill(Rect::new(x + 1, y + 1, 9, 12), LIGHT);
        for line in [4, 7, 10] {
            self.fill(Rect::new(x + 3, y + line, 5, 1), SHADOW);
        }
    }
}

struct Glyphs {
    left: i32,
    top: i32,
    w: i32,
    adv: i32,
    data: Vec<u8>,
}

/// Distance from the top of a text line to its baseline.
const ASCENT: i32 = 11;

/// DejaVu Sans, mapped once from disk. A missing font only leaves the texts out.
fn face() -> Option<&'static FontRef<'static>> {
    static FACE: OnceLock<Option<FontRef<'static>>> = OnceLock::new();
    FACE.get_or_init(|| {
        static MAP: OnceLock<memmap2::Mmap> = OnceLock::new();
        let file = ["/usr/share/fonts/dejavu", "/usr/share/fonts/truetype/dejavu", "/usr/share/fonts/TTF"]
            .iter()
            .find_map(|d| std::fs::File::open(format!("{d}/DejaVuSans.ttf")).ok())?;
        // SAFETY: system font files are replaced, not rewritten in place, by the package manager.
        let map = unsafe { memmap2::Mmap::map(&file) }.ok()?;
        FontRef::try_from_slice(MAP.get_or_init(|| map)).ok()
    })
    .as_ref()
}

pub struct Fonts {
    cache: HashMap<char, Glyphs>,
}

impl Fonts {
    pub fn load() -> Self {
        if face().is_none() {
            eprintln!("ruztpi-dialog: DejaVu Sans not found (Alpine: apk add font-dejavu)");
        }
        Fonts { cache: HashMap::new() }
    }

    fn glyph(&mut self, ch: char) -> &Glyphs {
        if self.cache.len() >= MAX_GLYPHS && !self.cache.contains_key(&ch) {
            self.cache.clear();
        }
        self.cache.entry(ch).or_insert_with(|| {
            let Some(face) = face() else {
                return Glyphs { left: 0, top: 0, w: 0, adv: 7, data: Vec::new() };
            };
            let scale = PxScale::from(EM * face.height_unscaled() / face.units_per_em().unwrap_or(2048.0));
            let id = face.glyph_id(ch);
            let adv = face.as_scaled(scale).h_advance(id).round() as i32;
            let glyph: Glyph = id.with_scale(scale);
            let mut bmp = Glyphs { left: 0, top: 0, w: 0, adv, data: Vec::new() };
            if let Some(o) = face.outline_glyph(glyph) {
                let b = o.px_bounds();
                bmp.left = b.min.x as i32;
                bmp.top = b.min.y as i32;
                bmp.w = b.width() as i32;
                bmp.data = vec![0; bmp.w as usize * b.height() as usize];
                o.draw(|x, y, v| {
                    let i = y as usize * bmp.w as usize + x as usize;
                    if let Some(d) = bmp.data.get_mut(i) {
                        *d = (v.clamp(0.0, 1.0) * 255.0) as u8;
                    }
                });
            }
            bmp
        })
    }

    pub fn width(&mut self, s: &str) -> i32 {
        s.chars().map(|c| self.glyph(c).adv).sum()
    }

    /// Shorten `s` with an ellipsis so that it fits in `max` pixels.
    pub fn fit(&mut self, s: &str, max: i32) -> String {
        if self.width(s) <= max {
            return s.to_string();
        }
        // In a very narrow space a few letters say more than an ellipsis.
        let dots = if max < 48 { "" } else { "..." };
        let mut left = max - self.width(dots);
        let mut out = String::new();
        for c in s.chars() {
            left -= self.glyph(c).adv;
            if left < 0 {
                break;
            }
            out.push(c);
        }
        out.push_str(dots);
        out
    }

    /// Draw one line whose top-left corner is at (x, y).
    pub fn text(&mut self, c: &mut Canvas, x: i32, y: i32, s: &str, color: u32) {
        let base = y + ASCENT;
        let mut pen = x;
        for ch in s.chars() {
            let g = self.glyph(ch);
            for (i, &a) in g.data.iter().enumerate() {
                let i = i as i32;
                c.blend(pen + g.left + i % g.w, base + g.top + i / g.w, color, a);
            }
            pen += g.adv;
        }
    }

    /// The end of `s` that fits in `max` pixels, marked with an ellipsis if it was cut.
    pub fn tail(&mut self, s: &str, max: i32) -> String {
        if self.width(s) <= max {
            return s.to_string();
        }
        let mut left = max - self.width("...");
        let mut from = s.len();
        for (i, c) in s.char_indices().rev() {
            left -= self.glyph(c).adv;
            if left < 0 {
                break;
            }
            from = i;
        }
        format!("...{}", &s[from..])
    }

    /// A button caption centred in `r`.
    pub fn label(&mut self, c: &mut Canvas, r: Rect, s: &str, down: bool) {
        let push = i32::from(down);
        let x = r.x + (r.w - self.width(s)) / 2 + push;
        self.text(c, x, r.y + (r.h - 14) / 2 + push, s, DARK);
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part { Less, More, PageLess, PageMore, Thumb }

pub const BAR: i32 = 16;

/// The vertical scroll bar of the list: `page` of `total` rows are visible from `pos`.
#[derive(Clone, Copy)]
pub struct ScrollBar {
    pub rect: Rect,
    pub total: i32,
    pub page: i32,
    pub pos: i32,
}

impl ScrollBar {
    fn length(&self) -> i32 {
        self.rect.h
    }

    fn track(&self) -> i32 {
        (self.length() - 2 * BAR).max(0)
    }

    /// Start, measured from the start of the bar, and length of the thumb.
    fn thumb(&self) -> (i32, i32) {
        let track = self.track();
        let len = (i64::from(track) * i64::from(self.page) / i64::from(self.total.max(1))) as i32;
        let len = len.max(8).min(track);
        let range = i64::from((self.total - self.page).max(1));
        (BAR + (i64::from(track - len) * i64::from(self.pos) / range) as i32, len)
    }

    fn along(&self, _x: i32, y: i32) -> i32 {
        y - self.rect.y
    }

    pub fn hit(&self, x: i32, y: i32) -> Option<Part> {
        if !self.rect.contains(x, y) {
            return None;
        }
        let at = self.along(x, y);
        let (start, len) = self.thumb();
        Some(match at {
            _ if at < BAR => Part::Less,
            _ if at >= self.length() - BAR => Part::More,
            _ if at < start => Part::PageLess,
            _ if at >= start + len => Part::PageMore,
            _ => Part::Thumb,
        })
    }

    /// Distance between the pointer and the thumb start, kept while dragging.
    pub fn grab(&self, x: i32, y: i32) -> i32 {
        self.along(x, y) - self.thumb().0
    }

    /// Position for a thumb dragged to the pointer.
    pub fn dragged(&self, x: i32, y: i32, grab: i32) -> i32 {
        let room = i64::from((self.track() - self.thumb().1).max(1));
        let at = i64::from(self.along(x, y) - grab - BAR).clamp(0, room);
        (at * i64::from((self.total - self.page).max(0)) / room) as i32
    }

    /// Position after one step of an arrow or of the track.
    pub fn stepped(&self, part: Part, line: i32) -> i32 {
        let page = (self.page - line).max(1);
        let delta = match part {
            Part::Less => -line,
            Part::More => line,
            Part::PageLess => -page,
            Part::PageMore => page,
            Part::Thumb => 0,
        };
        (self.pos + delta).clamp(0, (self.total - self.page).max(0))
    }

    pub fn draw(&self, c: &mut Canvas, pressed: Option<Part>) {
        let r = self.rect;
        c.fill(r, 0xe0e0e0);
        let part = |from: i32, len: i32| Rect::new(r.x, r.y + from, r.w, len);
        let (start, len) = self.thumb();
        for (b, which) in [
            (part(0, BAR), Part::Less),
            (part(self.length() - BAR, BAR), Part::More),
            (part(start, len), Part::Thumb),
        ] {
            let down = pressed == Some(which) && which != Part::Thumb;
            c.button(b, down);
            if which == Part::Thumb {
                continue;
            }
            let push = i32::from(down);
            for i in 0..4 {
                let along = if which == Part::Less { 5 + i } else { 10 - i } + push;
                c.fill(Rect::new(b.x + 7 - i + push, b.y + along, 1 + 2 * i, 1), DARK);
            }
        }
    }
}
