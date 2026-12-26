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
    map: HashMap<(Face, u16, char), Glyph>,
}

impl Atlas {
    pub fn new(n: usize) -> Atlas {
        Atlas { n, px: vec![0; n * n], dirty: true, x: 1, y: 1, row: 0, map: HashMap::new() }
    }
    pub fn glyph(&mut self, fonts: &Fonts, f: Face, px: f32, c: char) -> Glyph {
        let q = (px * 4.0).round() as u16;
        if let Some(g) = self.map.get(&(f, q, c)) {
            return *g;
        }
        let (m, bits) = fonts.font(f).rasterize(c, q as f32 / 4.0);
        if self.x + m.width + 1 >= self.n {
            self.x = 1;
            self.y += self.row + 1;
            self.row = 0;
        }
        if self.y + m.height + 1 >= self.n {
            // Full: start again. Everything on screen is asked for every
            // frame, so it is all back by the next one.
            self.px.fill(0);
            self.map.clear();
            (self.x, self.y, self.row) = (1, 1, 0);
        }
        for r in 0..m.height {
            let at = (self.y + r) * self.n + self.x;
            self.px[at..at + m.width].copy_from_slice(&bits[r * m.width..(r + 1) * m.width]);
        }
        let k = 1.0 / self.n as f32;
        let g = Glyph {
            uv: [self.x as f32 * k, self.y as f32 * k, (self.x + m.width) as f32 * k, (self.y + m.height) as f32 * k],
            off: [m.xmin as f32, -(m.ymin as f32 + m.height as f32)],
            size: [m.width as f32, m.height as f32],
            advance: m.advance_width,
        };
        self.x += m.width + 1;
        self.row = self.row.max(m.height);
        self.dirty = true;
        self.map.insert((f, q, c), g);
        g
    }
}
