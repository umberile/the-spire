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
    /// Break text into lines no wider than `max`. Existing line breaks stay.
    pub fn wrap(&self, f: Face, px: f32, s: &str, max: f32) -> Vec<String> {
        let mut out = vec![];
        for para in s.split('\n') {
            let mut line = String::new();
            for word in para.split(' ') {
                let trial = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
                if !line.is_empty() && self.width(f, px, &trial) > max {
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
    map: HashMap<(Face, u16, char), Glyph>,
}

impl Atlas {
    pub fn new(n: usize) -> Atlas {
        Atlas { n, px: vec![0; n * n], dirty: true, x: 1, y: 1, row: 0, room: 0, map: HashMap::new() }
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
        let q = (px * 4.0).round() as u16;
        if let Some(g) = self.map.get(&(f, q, c)) {
            return *g;
        }
        let (m, bits) = fonts.font(f).rasterize(c, q as f32 / 4.0);
        let room = if m.width > 0 { self.room } else { 0 };
        let (w, h) = (m.width + 2 * room, m.height + 2 * room);
        if self.x + w + 1 >= self.n {
            self.x = 1;
            self.y += self.row + 1;
            self.row = 0;
        }
        if self.y + h + 1 >= self.n {
            // Full: start again. Everything on screen is asked for every
            // frame, so it is all back by the next one.
            self.px.fill(0);
            self.map.clear();
            (self.x, self.y, self.row) = (1, 1, 0);
        }
        for r in 0..m.height {
            let at = (self.y + room + r) * self.n + self.x + room;
            self.px[at..at + m.width].copy_from_slice(&bits[r * m.width..(r + 1) * m.width]);
        }
        let k = 1.0 / self.n as f32;
        let g = Glyph {
            uv: [self.x as f32 * k, self.y as f32 * k, (self.x + w) as f32 * k, (self.y + h) as f32 * k],
            off: [m.xmin as f32 - room as f32, -(m.ymin as f32 + m.height as f32) - room as f32],
            size: [w as f32, h as f32],
            advance: m.advance_width,
        };
        self.x += w + 1;
        self.row = self.row.max(h);
        self.dirty = true;
        self.map.insert((f, q, c), g);
        g
    }
}
