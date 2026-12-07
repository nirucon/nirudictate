//! Text: a sans-serif face (with a bold variant) and a monospace face,
//! measuring, word wrap and ellipsis. Sizes are in pixels. Each face is a
//! NIRUKIT text (a mapped font file, cached glyph masks and advances).
use super::canvas::Canvas;
use crate::fonts::{self, Face};
use nirukit::text::{Size, Text as Face1};

/// Text set at size 15 in the 0.3 panel (egui and its Ubuntu font) was this
/// wide; every font is scaled so the panel keeps its proportions.
const REFERENCE: &str = "Speak, and the text appears where you type. Nothing leaves this computer.";
const REFERENCE_WIDTH_PER_PX: f32 = 504.0 / 15.0;

/// The size multiplier that makes `f` as wide as the reference.
fn calibrate(f: &mut Face1) -> f32 {
    let size = at(100.0);
    let w: f32 = REFERENCE.chars().map(|c| f.advance(c, size)).sum();
    if w <= 0.0 {
        return 1.0;
    }
    (REFERENCE_WIDTH_PER_PX * 100.0 / w).clamp(0.6, 2.0)
}

/// A size for advances and drawing (the whole-pixel metrics are not used).
fn at(px: f32) -> Size {
    Size {
        px,
        ascent: 0,
        height: 0,
    }
}

pub struct Text {
    sans: Face1,
    mult: f32,
    /// A custom NIRUX font is used for every face.
    custom: bool,
    bold: Option<Option<Face1>>,
    mono: Option<Option<Face1>>,
}

impl Text {
    /// `font_path`: the NIRUX appearance font, used for every face.
    pub fn new(font_path: Option<&std::path::Path>) -> Result<Self, String> {
        let custom = font_path.and_then(fonts::read);
        let is_custom = custom.is_some();
        let mut sans = match custom {
            Some(f) => f,
            None => fonts::load(Face::Sans).ok_or("no usable font found (install fonts-dejavu)")?,
        };
        Ok(Self {
            mult: calibrate(&mut sans),
            custom: is_custom,
            sans,
            bold: None,
            mono: None,
        })
    }

    /// The sans face as a NIRUKIT text and the size multiplier that keeps
    /// the panel's proportions (for NIRUKIT's help overlay).
    pub fn sans(&mut self) -> (&mut Face1, f32) {
        (&mut self.sans, self.mult)
    }

    fn face(&mut self, face: Face) -> &mut Face1 {
        let slot = match face {
            Face::Sans => None,
            _ if self.custom => None,
            Face::Bold => Some(&mut self.bold),
            Face::Mono => Some(&mut self.mono),
        };
        match slot {
            Some(slot) => {
                if slot.is_none() {
                    *slot = Some(fonts::load(face));
                }
                match slot {
                    Some(Some(f)) => f,
                    _ => &mut self.sans,
                }
            }
            None => &mut self.sans,
        }
    }

    pub fn ascent(&mut self, face: Face, px: f32) -> f32 {
        let m = self.mult;
        self.face(face).metrics(px * m).ascent
    }

    /// The line height for `px`.
    pub fn line_height(&mut self, face: Face, px: f32) -> f32 {
        let m = self.mult;
        let v = self.face(face).metrics(px * m);
        (v.ascent - v.descent + v.line_gap).max(px)
    }

    pub fn advance(&mut self, face: Face, c: char, px: f32) -> f32 {
        let size = at(px * self.mult);
        self.face(face).advance(c, size)
    }

    pub fn width(&mut self, face: Face, px: f32, s: &str) -> f32 {
        s.chars().map(|c| self.advance(face, c, px)).sum()
    }

    /// The x offset of each character boundary (len + 1 values).
    pub fn offsets(&mut self, face: Face, px: f32, s: &str) -> Vec<f32> {
        let mut out = Vec::with_capacity(s.len() + 1);
        let mut x = 0.0;
        out.push(0.0);
        for c in s.chars() {
            x += self.advance(face, c, px);
            out.push(x);
        }
        out
    }

    /// The longest prefix of `s` that fits `max`, with "…" when cut.
    pub fn ellipsize(&mut self, face: Face, px: f32, s: &str, max: f32) -> String {
        if self.width(face, px, s) <= max {
            return s.to_string();
        }
        let dots = self.advance(face, '…', px);
        let mut out = String::new();
        let mut w = 0.0;
        for c in s.chars() {
            let a = self.advance(face, c, px);
            if w + a + dots > max {
                break;
            }
            w += a;
            out.push(c);
        }
        out.push('…');
        out
    }

    /// Break `s` into lines of at most `max` pixels at spaces (explicit
    /// newlines are kept); a word longer than a line is broken anywhere.
    pub fn wrap(&mut self, face: Face, px: f32, s: &str, max: f32) -> Vec<String> {
        let mut lines = Vec::new();
        let space = self.advance(face, ' ', px);
        for para in s.split('\n') {
            let mut line = String::new();
            let mut w = 0.0;
            for word in para.split(' ') {
                let ww = self.width(face, px, word);
                if !line.is_empty() && w + space + ww > max {
                    lines.push(std::mem::take(&mut line));
                    w = 0.0;
                }
                if ww > max {
                    // Break the long word.
                    for c in word.chars() {
                        let a = self.advance(face, c, px);
                        if !line.is_empty() && w + a > max {
                            lines.push(std::mem::take(&mut line));
                            w = 0.0;
                        }
                        line.push(c);
                        w += a;
                    }
                    continue;
                }
                if !line.is_empty() {
                    line.push(' ');
                    w += space;
                }
                line.push_str(word);
                w += ww;
            }
            lines.push(line);
        }
        lines
    }

    /// Draw `s` with its top at `y` (pixels). Returns the width.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        cv: &mut Canvas,
        face: Face,
        px: f32,
        x: f32,
        y: f32,
        s: &str,
        color: u32,
    ) -> f32 {
        let base = (y + self.ascent(face, px)).round() as i32;
        let size = at(px * self.mult);
        self.face(face).draw_at(cv, x, base, s, size, color)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_words_and_keeps_newlines() {
        let mut t = Text::new(None).expect("a system font");
        let lines = t.wrap(Face::Sans, 15.0, "one two three four five six", 80.0);
        assert!(lines.len() > 1);
        assert!(lines
            .iter()
            .all(|l| t.width(Face::Sans, 15.0, l) <= 80.0 || !l.contains(' ')));
        assert_eq!(t.wrap(Face::Sans, 15.0, "a\nb", 500.0), ["a", "b"]);
        let e = t.ellipsize(Face::Sans, 15.0, &"x".repeat(100), 60.0);
        assert!(e.ends_with('…') && t.width(Face::Sans, 15.0, &e) <= 60.0);
    }

    #[test]
    fn faces_draw_and_measure() {
        let mut t = Text::new(None).expect("a system font");
        let mut c = Canvas::new(200, 40);
        let w = t.draw(&mut c, Face::Bold, 15.0, 2.5, 4.0, "Hello å", 0xffffff);
        assert!((w - t.width(Face::Bold, 15.0, "Hello å")).abs() < 1e-3);
        assert!(c.pixels().iter().any(|&p| p != 0));
        assert!(t.line_height(Face::Mono, 15.0) >= 15.0);
    }
}
