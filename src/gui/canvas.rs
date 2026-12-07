//! The layout's rectangles, in logical points and fractional, and the canvas
//! they are drawn on: NIRUKIT's, a tile of the window (0x00RRGGBB per
//! pixel) with the anti-aliased shapes the control panel needs. A frame is
//! drawn tile by tile into the shared-memory segment and sent from there.
pub use nirukit::canvas::Canvas;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && py >= self.y && px < self.x + self.w && py < self.y + self.h
    }
    pub fn intersect(&self, o: &Rect) -> Rect {
        let x0 = self.x.max(o.x);
        let y0 = self.y.max(o.y);
        let x1 = (self.x + self.w).min(o.x + o.w);
        let y1 = (self.y + self.h).min(o.y + o.h);
        Rect::new(x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0))
    }
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
    pub fn shrink(&self, dx: f32, dy: f32) -> Rect {
        Rect::new(
            self.x + dx,
            self.y + dy,
            (self.w - 2.0 * dx).max(0.0),
            (self.h - 2.0 * dy).max(0.0),
        )
    }
    pub fn scale(&self, s: f32) -> Rect {
        Rect::new(self.x * s, self.y * s, self.w * s, self.h * s)
    }
}

/// The whole pixels a fractional rectangle touches (a clip).
pub fn pixels(r: Rect) -> nirukit::canvas::Rect {
    let x0 = r.x.floor() as i32;
    let y0 = r.y.floor() as i32;
    let x1 = r.right().ceil() as i32;
    let y1 = r.bottom().ceil() as i32;
    nirukit::canvas::Rect::new(x0, y0, (x1 - x0).max(0), (y1 - y0).max(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clip_covers_every_touched_pixel() {
        let r = pixels(Rect::new(1.5, 2.25, 3.0, 4.0));
        assert_eq!((r.x, r.y, r.w, r.h), (1, 2, 4, 5));
        assert!(pixels(Rect::new(3.0, 3.0, 0.0, 0.0)).is_empty());
    }

    #[test]
    fn rounded_rects_and_lines_draw_like_before() {
        let mut c = Canvas::new(40, 20);
        c.round_rect_aa(0.0, 0.0, 40.0, 20.0, 8.0, 0xffffff, 1.0);
        assert_eq!(c.get(20, 10), 0xffffff);
        assert_eq!(c.get(0, 0), 0);
        assert_eq!(c.get(0, 10), 0xffffff);
        let mut c = Canvas::new(10, 10);
        c.set_clip(pixels(Rect::new(5.0, 5.0, 5.0, 5.0)));
        c.round_rect_aa(0.0, 0.0, 10.0, 10.0, 0.0, 0x123456, 1.0);
        assert_eq!(c.get(4, 4), 0);
        assert_eq!(c.get(5, 5), 0x123456);
        let mut c = Canvas::new(4, 4);
        c.round_rect_aa(0.0, 0.0, 4.0, 4.0, 0.0, 0xffffff, 0.5);
        let v = c.get(1, 1) & 0xff;
        assert!((125..=130).contains(&v), "{v}");
        let mut c = Canvas::new(20, 20);
        c.line_aa((2.0, 10.0), (18.0, 10.0), 2.0, 0xffffff);
        assert_eq!(c.get(10, 10) & 0xff, 0xff);
        assert_eq!(c.get(10, 2), 0);
    }
}
