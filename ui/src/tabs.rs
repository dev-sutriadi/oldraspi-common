//! A row of document tabs. Tabs that do not all fit become narrower instead of leaving the row.

use crate::draw::{Canvas, Fonts, Rect, DARK, FACE, LIGHT, SHADOW};

/// Height of the tab row.
pub const TABS_H: i32 = 24;
const PAD: i32 = 10;
const MAX_W: i32 = 220;

/// Remembers where the tabs were drawn, so that clicks can be matched to them.
#[derive(Default)]
pub struct Tabs {
    rects: Vec<Rect>,
}

impl Tabs {
    pub fn new() -> Self {
        Self::default()
    }

    /// Draws one tab per label into `area` (normally [`TABS_H`] high).
    pub fn draw(&mut self, c: &mut Canvas, f: &mut Fonts, area: Rect, labels: &[&str], active: usize) {
        c.fill(area, FACE);
        let base = area.y + area.h - 2;
        let mut widths: Vec<i32> = labels.iter().map(|s| (f.width(s) + 2 * PAD).min(MAX_W)).collect();
        if widths.iter().sum::<i32>() > area.w - 4 && !widths.is_empty() {
            // The widest tabs give way first.
            let (mut low, mut high) = (1, MAX_W);
            while low < high {
                let mid = (low + high + 1) / 2;
                if widths.iter().map(|&w| w.min(mid)).sum::<i32>() <= area.w - 4 {
                    low = mid;
                } else {
                    high = mid - 1;
                }
            }
            widths.iter_mut().for_each(|w| *w = (*w).min(low));
        }
        self.rects.clear();
        let mut x = area.x + 2;
        for &w in &widths {
            self.rects.push(Rect::new(x, area.y, w, area.h));
            x += w;
        }
        c.fill(Rect::new(area.x, base, area.w, 1), LIGHT);
        for (i, (&label, r)) in labels.iter().zip(&self.rects).enumerate() {
            let on = i == active;
            let top = area.y + if on { 2 } else { 4 };
            // Left and top lit, right side shaded, with the corners taken off.
            c.fill(Rect::new(r.x, top + 2, 1, base - top - 2), LIGHT);
            c.set(r.x + 1, top + 1, LIGHT);
            c.fill(Rect::new(r.x + 2, top, r.w - 4, 1), LIGHT);
            c.set(r.x + r.w - 2, top + 1, DARK);
            c.fill(Rect::new(r.x + r.w - 1, top + 2, 1, base - top - 2), DARK);
            c.fill(Rect::new(r.x + r.w - 2, top + 2, 1, base - top - 2), SHADOW);
            if on {
                // The open tab joins the page below it.
                c.fill(Rect::new(r.x + 1, base, r.w - 3, 2), FACE);
            }
            let text = f.fit(label, r.w - 2 * PAD + 4);
            f.text(c, r.x + PAD.min(r.w / 4), top + 3, &text, DARK);
        }
    }

    /// The tab under the point.
    pub fn at(&self, x: i32, y: i32) -> Option<usize> {
        self.rects.iter().position(|r| r.contains(x, y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_shrink_to_fit() {
        let (mut tabs, mut f) = (Tabs::new(), Fonts::load());
        let mut c = Canvas::new(300, TABS_H);
        let labels = ["a.txt"; 20];
        tabs.draw(&mut c, &mut f, Rect::new(0, 0, 300, TABS_H), &labels, 3);
        assert_eq!(tabs.rects.len(), 20);
        assert!(tabs.rects.iter().all(|r| r.x + r.w <= 300));
        let r = tabs.rects[19];
        assert_eq!(tabs.at(r.x + 1, 10), Some(19));
        assert_eq!(tabs.at(299, 10), None);
    }
}
