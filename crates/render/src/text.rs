//! Letters: rasterised once into an atlas, then laid out by hand.

use fontdue::{Font, FontSettings};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Face {
    Regular,
    Italic,
    Bold,
}

#[derive(Clone, Copy, Debug)]
pub struct Glyph {
    pub uv: [f32; 4],
    pub off: [f32; 2],
    pub size: [f32; 2],
    pub advance: f32,
}

pub struct Fonts {
    faces: [Font; 3],
}

impl Default for Fonts {
    fn default() -> Self {
        Self::new()
    }
}

impl Fonts {
    pub fn new() -> Fonts {
        let f = |b: &[u8]| {
            Font::from_bytes(b, FontSettings { scale: 48.0, ..Default::default() }).expect("the built-in fonts are readable")
        };
        Fonts {
            faces: [
                f(include_bytes!("../../../assets/fonts/EBGaramond12-Regular.otf")),
                f(include_bytes!("../../../assets/fonts/EBGaramond12-Italic.otf")),
                f(include_bytes!("../../../assets/fonts/EBGaramond12-Bold.otf")),
            ],
        }
    }
    pub fn font(&self, f: Face) -> &Font {
        &self.faces[f as usize]
    }
    pub fn has(&self, c: char) -> bool {
        self.faces.iter().all(|f| f.lookup_glyph_index(c) != 0)
    }
    pub fn width(&self, f: Face, px: f32, s: &str) -> f32 {
        let font = self.font(f);
        let mut w = 0.0;
        let mut prev = None;
        for c in s.chars() {
            if let Some(p) = prev {
                w += font.horizontal_kern(p, c, px).unwrap_or(0.0);
            }
            w += font.metrics(c, px).advance_width;
            prev = Some(c);
        }
        w
    }
    /// The shape for a letter on a page. Garamond's own figures are the old kind
    /// that rise and fall among small letters, and its 1 is a small capital I. A
    /// list of keys and numbers wants the kind that stands level, which the font
    /// files hold under these numbers. Bold has none.
    pub fn shape(&self, f: Face, c: char, level: bool) -> u16 {
        match (f, c) {
            (Face::Regular, '0') if level => 1986,
            (Face::Regular, '1'..='9') if level => 1976 + c as u16 - '0' as u16,
            (Face::Italic, '0') if level => 1562,
            (Face::Italic, '1'..='9') if level => 1552 + c as u16 - '0' as u16,
            _ => self.font(f).lookup_glyph_index(c),
        }
    }
    /// Shapes and how far along each one stands, and how far the pen gets.
    pub fn set(&self, f: Face, px: f32, s: &str, level: bool) -> (Vec<(u16, f32)>, f32) {
        let font = self.font(f);
        let (mut out, mut pen, mut prev) = (vec![], 0.0, None);
        for c in s.chars() {
            let i = self.shape(f, c, level);
            if let Some(p) = prev {
                pen += font.horizontal_kern_indexed(p, i, px).unwrap_or(0.0);
            }
            out.push((i, pen));
            pen += font.metrics_indexed(i, px).advance_width;
            prev = Some(i);
        }
        (out, pen)
    }
    /// Break text into lines no wider than `max`. Existing line breaks stay.
    pub fn wrap(&self, f: Face, px: f32, s: &str, max: f32) -> Vec<String> {
        Self::wrap_by(s, max, |t| self.width(f, px, t))
    }
    pub fn wrap_by(s: &str, max: f32, width: impl Fn(&str) -> f32) -> Vec<String> {
        let mut out = vec![];
        for para in s.split('\n') {
            let mut line = String::new();
            for word in para.split(' ') {
                let trial = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
                if !line.is_empty() && width(&trial) > max {
                    out.push(std::mem::replace(&mut line, word.to_string()));
                } else {
                    line = trial;
                }
            }
            out.push(line);
        }
        out
    }
}

/// What was typed, as a printer would set it: curled quotation marks and
/// apostrophes, a proper ellipsis, a proper sign between two sizes. Bold has
/// none of these and is left alone.
pub fn dressed(f: Face, s: &str) -> String {
    if f == Face::Bold {
        return s.into();
    }
    let v: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len() + 8);
    let mut i = 0;
    while i < v.len() {
        let (before, after) = (i.checked_sub(1).map(|k| v[k]), v.get(i + 1).copied());
        // Nothing but a space, a bracket or another mark stands before one that opens.
        let opens = before.is_none_or(|c| c.is_whitespace() || "([\"'\u{2014}\u{2013}".contains(c)) && after.is_some_and(|c| !c.is_whitespace());
        out.push(match v[i] {
            '"' => if opens { '\u{201c}' } else { '\u{201d}' },
            '\'' => if opens { '\u{2018}' } else { '\u{2019}' },
            '.' if v[i..].starts_with(&['.', '.', '.']) => {
                i += 2;
                '\u{2026}'
            }
            'x' if i > 1 && before == Some(' ') && after == Some(' ') && v[i - 2].is_ascii_digit() && v.get(i + 2).is_some_and(|c| c.is_ascii_digit()) => '\u{d7}',
            c => c,
        });
        i += 1;
    }
    out
}

/// Which copy of a letter: whole, or this many quarters of a pixel to the right.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Stand {
    Whole,
    Quarter(u8),
}

/// A square of letters, filled row by row.
pub struct Atlas {
    pub n: usize,
    pub px: Vec<u8>,
    pub dirty: bool,
    x: usize,
    y: usize,
    row: usize,
    /// Blank pixels kept round each letter, and counted as part of it.
    room: usize,
    map: HashMap<(Face, u16, u16, Stand), Glyph>,
    /// It was full and began again, so what was laid out before that is gone.
    pub again: bool,
}

impl Atlas {
    pub fn new(n: usize) -> Atlas {
        Atlas { n, px: vec![0; n * n], dirty: true, x: 1, y: 1, row: 0, room: 0, map: HashMap::new(), again: false }
    }
    /// One whose letters are to be seen from afar, through smaller copies of
    /// the sheet (`shrunk`). The blank keeps each letter out of the next one.
    pub fn roomy(n: usize) -> Atlas {
        Atlas { room: 1 << (Self::SIZES - 1), ..Atlas::new(n) }
    }
    pub const SIZES: usize = 5;
    /// The sheet, then copies each half as wide as the one before.
    pub fn shrunk(&self) -> Vec<(usize, Vec<u8>)> {
        let mut all = vec![(self.n, self.px.clone())];
        for _ in 1..Self::SIZES {
            let (n, px) = all.last().unwrap();
            let half = n / 2;
            let sum = |x: usize, y: usize| px[y * n + x] as u32 + px[y * n + x + 1] as u32;
            let small = (0..half * half).map(|i| ((sum(i % half * 2, i / half * 2) + sum(i % half * 2, i / half * 2 + 1) + 2) / 4) as u8).collect();
            all.push((half, small));
        }
        all
    }
    pub fn glyph(&mut self, fonts: &Fonts, f: Face, px: f32, c: char) -> Glyph {
        let i = fonts.font(f).lookup_glyph_index(c);
        self.put(fonts, f, px, i, Stand::Whole)
    }
    /// A letter for a page, with the pen at `x`, and the whole pixel to count it
    /// from. A small letter moved to the nearest whole pixel leaves a gap that is
    /// too wide on one side and too narrow on the other, so it is drawn where it
    /// belongs, to a quarter. In large ones that does not show, and they are many
    /// pixels to keep four times over.
    pub fn along(&mut self, fonts: &Fonts, f: Face, px: f32, shape: u16, x: f32) -> (Glyph, f32) {
        if px >= 56.0 {
            return (self.put(fonts, f, px, shape, Stand::Whole), x.round());
        }
        let q = (x * 4.0).round() as i32;
        (self.put(fonts, f, px, shape, Stand::Quarter(q.rem_euclid(4) as u8)), q.div_euclid(4) as f32)
    }
    fn put(&mut self, fonts: &Fonts, f: Face, px: f32, shape: u16, stand: Stand) -> Glyph {
        let q = (px * 4.0).round() as u16;
        if let Some(g) = self.map.get(&(f, q, shape, stand)) {
            return *g;
        }
        let font = fonts.font(f);
        let advance = font.metrics_indexed(shape, q as f32 / 4.0).advance_width;
        // Left edge, foot, width and height, all in pixels.
        let (xmin, ymin, gw, gh, bits) = match stand {
            Stand::Whole => {
                let (m, bits) = font.rasterize_indexed(shape, q as f32 / 4.0);
                (m.xmin, m.ymin, m.width, m.height, bits)
            }
            Stand::Quarter(k) => {
                // Four times the size, and then the average of every four by four.
                let (m, big) = font.rasterize_indexed(shape, q as f32);
                let (x, y) = (m.xmin + k as i32, m.ymin);
                let (x0, y0) = (x.div_euclid(4), y.div_euclid(4));
                let (w, h) = if big.is_empty() { (0, 0) } else { (((x + m.width as i32 + 3).div_euclid(4) - x0) as usize, ((y + m.height as i32 + 3).div_euclid(4) - y0) as usize) };
                let mut sum = vec![0u32; w * h];
                for (i, b) in big.iter().enumerate() {
                    let (c, up) = (i % m.width, m.height - 1 - i / m.width);
                    let (c, up) = ((x - x0 * 4) as usize + c, (y - y0 * 4) as usize + up);
                    sum[(h - 1 - up / 4) * w + c / 4] += *b as u32;
                }
                (x0, y0, w, h, sum.iter().map(|s| ((s + 8) / 16) as u8).collect())
            }
        };
        let room = if gw > 0 { self.room } else { 0 };
        let (w, h) = (gw + 2 * room, gh + 2 * room);
        if self.x + w + 1 >= self.n {
            self.x = 1;
            self.y += self.row + 1;
            self.row = 0;
        }
        if self.y + h + 1 >= self.n {
            // Full: start again. Whoever is drawing sees `again` and lays the
            // page out once more.
            self.px.fill(0);
            self.map.clear();
            (self.x, self.y, self.row) = (1, 1, 0);
            self.again = true;
        }
        for r in 0..gh {
            let at = (self.y + room + r) * self.n + self.x + room;
            self.px[at..at + gw].copy_from_slice(&bits[r * gw..(r + 1) * gw]);
        }
        let k = 1.0 / self.n as f32;
        let g = Glyph {
            uv: [self.x as f32 * k, self.y as f32 * k, (self.x + w) as f32 * k, (self.y + h) as f32 * k],
            off: [xmin as f32 - room as f32, -(ymin as f32 + gh as f32) - room as f32],
            size: [w as f32, h as f32],
            advance,
        };
        self.x += w + 1;
        self.row = self.row.max(h);
        self.dirty = true;
        self.map.insert((f, q, shape, stand), g);
        g
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_marks_are_set_as_a_printer_would() {
        for (typed, set) in [
            ("The colossus's plinth", "The colossus\u{2019}s plinth"),
            ("\"Good morning,\" she says. \"You're late.\"", "\u{201c}Good morning,\u{201d} she says. \u{201c}You\u{2019}re late.\u{201d}"),
            ("(\"x\")", "(\u{201c}x\u{201d})"),
            ("and so on...", "and so on\u{2026}"),
            ("1: 2560 x 1440, 2 x", "1: 2560 \u{d7} 1440, 2 x"),
            ("the clerks' stair", "the clerks\u{2019} stair"),
        ] {
            assert_eq!(dressed(Face::Regular, typed), set);
            assert_eq!(dressed(Face::Bold, typed), typed, "Bold has none of these");
            for f in [Face::Regular, Face::Italic] {
                for c in set.chars() {
                    assert!(Fonts::new().font(f).has_glyph(c), "{f:?} has no {c}");
                }
            }
        }
    }

    /// The figures are asked for by number, so make sure that is what is there.
    #[test]
    fn level_figures_stand_as_tall_as_capitals() {
        let fonts = Fonts::new();
        for f in [Face::Regular, Face::Italic] {
            let font = fonts.font(f);
            let cap = font.metrics('H', 100.0).height as f32;
            let mut shapes = std::collections::HashSet::new();
            for c in '0'..='9' {
                let i = fonts.shape(f, c, true);
                let (m, old) = (font.metrics_indexed(i, 100.0), font.metrics(c, 100.0));
                assert!((m.height as f32 / cap - 1.0).abs() < 0.12, "{f:?} {c} is {} high beside {cap}", m.height);
                assert!(m.ymin.abs() <= 6, "{f:?} {c} does not stand on the line: {}", m.ymin);
                assert!((m.advance_width / old.advance_width - 1.0).abs() < 0.5);
                assert!(shapes.insert(i));
                assert_ne!(fonts.shape(f, c, false), i);
            }
            // The one that was taken for a capital I.
            let (m, bits) = font.rasterize_indexed(fonts.shape(f, '1', true), 100.0);
            let row = |r: usize| bits[r * m.width..(r + 1) * m.width].iter().filter(|b| **b > 128).count();
            assert!(row(m.height / 2) * 2 < row(m.height - 2), "a 1 has a foot and a thin stem");
        }
    }

    /// Moved by a quarter of a pixel, a letter is the same letter a quarter on.
    #[test]
    fn letters_stand_where_the_pen_is() {
        let (fonts, mut atlas) = (Fonts::new(), Atlas::new(512));
        for c in ['l', 'e', 'W', 'g'] {
            let shape = fonts.shape(Face::Regular, c, true);
            for q in 0..9 {
                let x = 7.0 + q as f32 * 0.25;
                let (g, from) = atlas.along(&fonts, Face::Regular, 23.0, shape, x);
                let (x0, y0) = ((g.uv[0] * 512.0).round() as usize, (g.uv[1] * 512.0).round() as usize);
                let (mut sum, mut mid, mut up) = (0.0, 0.0, 0.0);
                for r in 0..g.size[1] as usize {
                    for k in 0..g.size[0] as usize {
                        let v = atlas.px[(y0 + r) * 512 + x0 + k] as f32;
                        sum += v;
                        mid += v * (from + g.off[0] + k as f32 + 0.5 - x);
                        up += v * (g.off[1] + r as f32 + 0.5);
                    }
                }
                // Against the same letter drawn large.
                let (m, big) = fonts.font(Face::Regular).rasterize_indexed(shape, 230.0);
                let (mut s2, mut m2, mut u2) = (0.0, 0.0, 0.0);
                for (i, b) in big.iter().enumerate() {
                    s2 += *b as f32;
                    m2 += *b as f32 * (m.xmin as f32 + (i % m.width) as f32 + 0.5) / 10.0;
                    u2 += *b as f32 * -(m.ymin as f32 + m.height as f32 - (i / m.width) as f32 - 0.5) / 10.0;
                }
                assert!((mid / sum - m2 / s2).abs() < 0.07, "{c} at {x} is {:.2} px out of place", mid / sum - m2 / s2);
                assert!((up / sum - u2 / s2).abs() < 0.03, "{c} is too high or too low");
                assert!((sum / s2 * 100.0 - 1.0).abs() < 0.03, "{c} is darker or lighter than it should be");
            }
        }
    }
}
