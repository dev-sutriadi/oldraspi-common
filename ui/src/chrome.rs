//! Menu bar, toolbar and status bar of a main window, in classic style.
//!
//! The application describes its menus and buttons in a [`Layout`] and says through [`State`]
//! which commands are enabled or checked.

use crate::draw::{Canvas, Fonts, Rect, DARK, FACE, HILITE, LIGHT, LINE_H, SHADOW};
use crate::tr;

/// Command, Indonesian and English label with `&` before the access key, and shortcut.
/// `None` is a separator.
pub type Item<C> = Option<(C, &'static str, &'static str, &'static str)>;

/// A menu: Indonesian and English title, and its items.
pub type Menu<C> = (&'static str, &'static str, &'static [Item<C>]);

/// What an application puts in the chrome.
pub struct Layout<C: 'static> {
    pub menus: &'static [Menu<C>],
    /// Toolbar buttons; `None` is a gap between groups.
    pub tools: &'static [Option<C>],
    /// The 16x16 picture of a toolbar button.
    pub icon: fn(C) -> &'static [&'static str],
    /// Colours of the characters of those pictures.
    pub color: fn(u8) -> Option<u32>,
    /// Explanation shown in the status bar.
    pub hint: fn(C) -> &'static str,
    /// Widths of the status fields to the right of the message.
    pub fields: &'static [i32],
}

/// What the commands need to know to look enabled or checked.
pub trait State<C> {
    fn enabled(&self, command: C) -> bool;
    fn checked(&self, command: C) -> bool;
    fn toolbar(&self) -> bool;
    fn status_bar(&self) -> bool;
}

pub const MENU_H: i32 = 19;
pub const TOOL_H: i32 = 28;
pub const STATUS_H: i32 = 20;
const ITEM_H: i32 = 18;
const RULE_H: i32 = 8;

/// Splits a label into its text and the character position of the access key.
pub fn label(text: &str) -> (String, Option<usize>) {
    (text.replacen('&', "", 1), text.chars().position(|c| c == '&'))
}

pub fn access_key(text: &str) -> Option<char> {
    let (plain, at) = label(text);
    plain.chars().nth(at?).map(|c| c.to_ascii_lowercase())
}

/// Text with its access key underlined.
fn draw_label(c: &mut Canvas, f: &mut Fonts, x: i32, y: i32, text: &str, color: u32) {
    let (plain, at) = label(text);
    f.text(c, x, y, &plain, color);
    if let Some(at) = at {
        let before: String = plain.chars().take(at).collect();
        let key: String = plain.chars().skip(at).take(1).collect();
        let (left, width) = (f.width(&before), f.width(&key));
        c.fill(Rect::new(x + left, y + 13, width, 1), color);
    }
}

/// Result of input on the chrome.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit<C> { Outside, Used, Run(C) }

pub struct Chrome<C: 'static> {
    layout: &'static Layout<C>,
    /// Open menu.
    pub open: Option<usize>,
    /// Highlighted item of the open menu.
    item: Option<usize>,
    /// Toolbar button held down, and the button under the pointer.
    held: Option<C>,
    hover: Option<C>,
    /// Horizontal extent of the menu titles.
    titles: Vec<(i32, i32)>,
}

impl<C: Copy + PartialEq + 'static> Chrome<C> {
    pub fn new(layout: &'static Layout<C>, f: &mut Fonts) -> Self {
        let mut x = 2;
        let titles = layout
            .menus
            .iter()
            .map(|m| {
                let start = x;
                x += f.width(&label(tr(m.0, m.1)).0) + 14;
                (start, x)
            })
            .collect();
        Chrome { layout, titles, open: None, item: None, held: None, hover: None }
    }

    /// Space left for the picture, borders included.
    pub fn workspace(w: i32, h: i32, s: &impl State<C>) -> Rect {
        let top = MENU_H + if s.toolbar() { TOOL_H } else { 0 };
        let bottom = if s.status_bar() { STATUS_H } else { 0 };
        Rect::new(0, top, w, (h - top - bottom).max(0))
    }

    /// The toolbar buttons and where they are.
    pub fn tool_rects(&self) -> impl Iterator<Item = (C, Rect)> {
        let mut x = 6;
        self.layout.tools.iter().filter_map(move |t| {
            let at = x;
            x += if t.is_some() { 24 } else { 8 };
            t.map(|cmd| (cmd, Rect::new(at, MENU_H + 3, 24, 22)))
        })
    }

    fn tool_at(&self, s: &impl State<C>, x: i32, y: i32) -> Option<C> {
        self.tool_rects().find(|t| s.toolbar() && t.1.contains(x, y)).map(|t| t.0)
    }

    fn title_at(&self, x: i32, y: i32) -> Option<usize> {
        self.titles.iter().position(|t| (0..MENU_H).contains(&y) && x >= t.0 && x < t.1)
    }

    /// Rectangle of the open menu and of each of its items.
    pub fn drop_down(&self, f: &mut Fonts, w: i32) -> Option<(Rect, Vec<Rect>)> {
        let menu = self.open?;
        let (mut names, mut keys, mut h) = (0, 0, 3);
        for item in self.layout.menus[menu].2 {
            if let Some((_, id, en, key)) = item {
                names = names.max(f.width(&label(tr(id, en)).0));
                keys = keys.max(f.width(key));
            }
            h += if item.is_some() { ITEM_H } else { RULE_H };
        }
        let width = 24 + names + 24 + keys + 12;
        let r = Rect::new(self.titles[menu].0.min(w - width).max(0), MENU_H, width, h + 3);
        let mut y = r.y + 3;
        let rows = self.layout.menus[menu].2.iter().map(|item| {
            let h = if item.is_some() { ITEM_H } else { RULE_H };
            y += h;
            Rect::new(r.x + 3, y - h, width - 6, h)
        });
        Some((r, rows.collect()))
    }

    /// Opens a menu, with its first item selected when opened from the keyboard.
    pub fn open_menu(&mut self, menu: usize, first: bool) {
        self.open = Some(menu);
        self.item = first.then_some(0);
        self.held = None;
    }

    pub fn close(&mut self) {
        self.open = None;
        self.item = None;
    }

    fn run(&mut self, s: &impl State<C>, cmd: C) -> Hit<C> {
        if !s.enabled(cmd) {
            return Hit::Used;
        }
        self.close();
        Hit::Run(cmd)
    }

    fn command(&self, item: usize) -> Option<C> {
        self.layout.menus[self.open?].2.get(item).copied().flatten().map(|i| i.0)
    }

    fn item_at(&self, f: &mut Fonts, w: i32, x: i32, y: i32) -> (bool, Option<usize>) {
        let Some((r, rows)) = self.drop_down(f, w) else { return (false, None) };
        let item = rows.iter().position(|r| r.contains(x, y)).filter(|&i| self.command(i).is_some());
        (r.contains(x, y), item)
    }

    pub fn press(&mut self, f: &mut Fonts, s: &impl State<C>, w: i32, x: i32, y: i32) -> Hit<C> {
        if let Some(menu) = self.title_at(x, y) {
            if self.open == Some(menu) { self.close() } else { self.open_menu(menu, false) }
            return Hit::Used;
        }
        if self.open.is_some() {
            let (inside, item) = self.item_at(f, w, x, y);
            if inside { self.item = item } else { self.close() }
            return Hit::Used;
        }
        self.held = self.tool_at(s, x, y).filter(|&cmd| s.enabled(cmd));
        let top = MENU_H + if s.toolbar() { TOOL_H } else { 0 };
        if y < top { Hit::Used } else { Hit::Outside }
    }

    pub fn release(&mut self, f: &mut Fonts, s: &impl State<C>, w: i32, x: i32, y: i32) -> Hit<C> {
        if let Some(cmd) = self.held.take() {
            return if self.tool_at(s, x, y) == Some(cmd) { Hit::Run(cmd) } else { Hit::Used };
        }
        // Works both for click-click and for press-drag-release.
        match self.item_at(f, w, x, y).1.and_then(|i| self.command(i)) {
            Some(cmd) => self.run(s, cmd),
            None if self.open.is_some() => Hit::Used,
            None => Hit::Outside,
        }
    }

    pub fn motion(&mut self, f: &mut Fonts, s: &impl State<C>, w: i32, x: i32, y: i32) {
        self.hover = self.tool_at(s, x, y).filter(|_| self.open.is_none());
        if self.open.is_none() {
            return;
        }
        match self.title_at(x, y) {
            Some(menu) if self.open != Some(menu) => self.open_menu(menu, false),
            Some(_) => {}
            None => {
                let (inside, item) = self.item_at(f, w, x, y);
                if inside || item.is_some() {
                    self.item = item;
                }
            }
        }
    }

    pub fn leave(&mut self) {
        self.hover = None;
    }

    /// Handles a key when a menu is open, or Alt+letter and F10 that open one.
    pub fn key(&mut self, s: &impl State<C>, symbol: u32, alt: bool) -> Hit<C> {
        let letter = char::from_u32(symbol).filter(char::is_ascii_graphic).map(|c| c.to_ascii_lowercase());
        let Some(menu) = self.open else {
            let titles = self.layout.menus.iter().position(|m| alt && letter.is_some() && access_key(tr(m.0, m.1)) == letter);
            return match (symbol, titles) {
                (0xffc7, _) => { self.open_menu(0, true); Hit::Used }
                (_, Some(menu)) => { self.open_menu(menu, true); Hit::Used }
                _ => Hit::Outside,
            };
        };
        let items = self.layout.menus[menu].2;
        let n = items.len();
        match symbol {
            0xff1b | 0xffc7 => self.close(),
            0xff51 => self.open_menu((menu + self.layout.menus.len() - 1) % self.layout.menus.len(), true),
            0xff53 => self.open_menu((menu + 1) % self.layout.menus.len(), true),
            0xff52 | 0xff54 => {
                let step = if symbol == 0xff54 { 1 } else { n - 1 };
                let mut at = self.item.unwrap_or(if step == 1 { n - 1 } else { 0 });
                loop {
                    at = (at + step) % n;
                    if items[at].is_some() {
                        break;
                    }
                }
                self.item = Some(at);
            }
            0xff0d => {
                if let Some(cmd) = self.item.and_then(|i| self.command(i)) {
                    return self.run(s, cmd);
                }
            }
            _ => {
                let found = items.iter().flatten().find(|i| letter.is_some() && access_key(tr(i.1, i.2)) == letter);
                if let Some(item) = found {
                    return self.run(s, item.0);
                }
            }
        }
        Hit::Used
    }

    /// Explanation of what the pointer or the keyboard has selected.
    pub fn hint(&self) -> Option<&'static str> {
        self.item.and_then(|i| self.command(i)).or(self.held).or(self.hover).map(self.layout.hint)
    }

    pub fn draw(&self, c: &mut Canvas, f: &mut Fonts, s: &impl State<C>, status: &[&str]) {
        c.fill(Rect::new(0, 0, c.w, MENU_H), FACE);
        for (i, (menu, &(x0, x1))) in self.layout.menus.iter().zip(&self.titles).enumerate() {
            let on = self.open == Some(i);
            if on {
                c.fill(Rect::new(x0, 1, x1 - x0, MENU_H - 2), HILITE);
            }
            draw_label(c, f, x0 + 7, 2, tr(menu.0, menu.1), if on { LIGHT } else { DARK });
        }
        if s.toolbar() {
            c.fill(Rect::new(0, MENU_H, c.w, TOOL_H), FACE);
            c.rule(0, MENU_H, c.w);
            for (cmd, r) in self.tool_rects() {
                let down = s.checked(cmd) || (self.held == Some(cmd) && self.hover == Some(cmd));
                if down { c.pressed(r) } else { c.raised(r) }
                let push = i32::from(down);
                let (x, y) = (r.x + 4 + push, r.y + 3 + push);
                let art = (self.layout.icon)(cmd);
                let color = self.layout.color;
                if s.enabled(cmd) {
                    c.art(x, y, art, color);
                } else {
                    let ink = |b: u8| color(b).filter(|&c| c != LIGHT);
                    c.art(x + 1, y + 1, art, |b| ink(b).map(|_| LIGHT));
                    c.art(x, y, art, |b| ink(b).map(|_| SHADOW));
                }
            }
        }
        if s.status_bar() {
            self.draw_status(c, f, status);
        }
        self.draw_menu(c, f, s);
    }

    fn draw_status(&self, c: &mut Canvas, f: &mut Fonts, status: &[&str]) {
        let y = c.h - STATUS_H;
        c.fill(Rect::new(0, y, c.w, STATUS_H), FACE);
        let mut right = c.w - 2;
        for (text, &width) in status.iter().skip(1).zip(self.layout.fields).rev() {
            let r = Rect::new(right - width, y + 2, width, STATUS_H - 3);
            c.sunken(r);
            let text = f.fit(text, width - 8);
            f.text(c, r.x + 4, r.y + 1, &text, DARK);
            right -= width + 2;
        }
        let r = Rect::new(2, y + 2, right - 2, STATUS_H - 3);
        c.sunken(r);
        let text = f.fit(self.hint().unwrap_or(status.first().copied().unwrap_or_default()), r.w - 8);
        f.text(c, r.x + 4, r.y + 1, &text, DARK);
    }

    fn draw_menu(&self, c: &mut Canvas, f: &mut Fonts, s: &impl State<C>) {
        let (Some(menu), Some((r, rows))) = (self.open, self.drop_down(f, c.w)) else { return };
        c.fill(r, FACE);
        c.raised(r);
        for (i, (item, row)) in self.layout.menus[menu].2.iter().zip(rows).enumerate() {
            let Some((cmd, id, en, key)) = *item else {
                c.rule(row.x, row.y + RULE_H / 2 - 1, row.w);
                continue;
            };
            let on = self.item == Some(i);
            if on {
                c.fill(row, HILITE);
            }
            let text = tr(id, en);
            let y = row.y + (ITEM_H - LINE_H) / 2;
            let key_x = row.x + row.w - 9 - f.width(key);
            let mut line = |c: &mut Canvas, d: i32, ink: u32| {
                draw_label(c, f, row.x + 21 + d, y + d, text, ink);
                f.text(c, key_x + d, y + d, key, ink);
                if s.checked(cmd) {
                    c.art(row.x + 6 + d, row.y + 5 + d, &ruztpi_icons::CHECK, |b| (b == b'#').then_some(ink));
                }
            };
            match (s.enabled(cmd), on) {
                (true, true) => line(c, 0, LIGHT),
                (true, false) => line(c, 0, DARK),
                (false, true) => line(c, 0, SHADOW),
                (false, false) => {
                    line(c, 1, LIGHT);
                    line(c, 0, SHADOW);
                }
            }
        }
    }
}

