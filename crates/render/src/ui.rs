//! Drawing the interface: soft plates, lines and words.

use crate::text::{Atlas, Face, Fonts};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct UiVert {
    pub pos: [f32; 2],
    pub uv: [f32; 2],
    pub color: [f32; 4],
    pub rect: [f32; 4],
}

pub struct Ui {
    pub fonts: Fonts,
    pub atlas: Atlas,
    pub verts: Vec<UiVert>,
    pub w: f32,
    pub h: f32,
    /// Where every plate and line of words went, so a test can check that
    /// words stay on their plates.
    pub marks: Vec<Mark>,
}

#[derive(Clone, Debug)]
pub struct Mark {
    /// Left, top, right, bottom.
    pub rect: [f32; 4],
    /// None for a plate.
    pub text: Option<String>,
}

pub type Rgba = [f32; 4];

#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}

impl Default for Ui {
    fn default() -> Self {
        Self::new()
    }
}

impl Ui {
    pub fn new() -> Ui {
        Ui { fonts: Fonts::new(), atlas: Atlas::new(2048), verts: vec![], w: 1.0, h: 1.0, marks: vec![] }
    }
    pub fn begin(&mut self, w: f32, h: f32) {
        self.verts.clear();
        self.marks.clear();
        (self.w, self.h) = (w, h);
    }
    fn quad(&mut self, p: [f32; 4], uv: [f32; 4], color: Rgba, rect: [f32; 4]) {
        let v = |x: usize, y: usize| UiVert { pos: [p[x], p[y]], uv: [uv[x], uv[y]], color, rect };
        self.verts.extend([v(0, 1), v(2, 1), v(2, 3), v(0, 1), v(2, 3), v(0, 3)]);
    }
    /// A plate with rounded corners whose edge fades over `soft` pixels.
    pub fn plate(&mut self, x: f32, y: f32, w: f32, h: f32, corner: f32, soft: f32, color: Rgba) {
        self.marks.push(Mark { rect: [x, y, x + w, y + h], text: None });
        let (a, b) = (w * 0.5 + soft, h * 0.5 + soft);
        self.quad(
            [x - soft, y - soft, x + w + soft, y + h + soft],
            [-a, -b, a, b],
            color,
            [a, b, (corner + soft).min(a.min(b)), soft.max(1.0)],
        );
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: Rgba) {
        self.quad([x, y, x + w, y + h], [-w * 0.5, -h * 0.5, w * 0.5, h * 0.5], color, [w * 0.5 + 1.0, h * 0.5 + 1.0, 0.0, 0.5]);
    }
    /// One line of words with its baseline at y. Returns its width.
    #[allow(clippy::too_many_arguments)]
    pub fn text(&mut self, f: Face, px: f32, x: f32, y: f32, align: Align, color: Rgba, s: &str) -> f32 {
        let w = self.fonts.width(f, px, s);
        let mut pen = match align {
            Align::Left => x,
            Align::Center => x - w * 0.5,
            Align::Right => x - w,
        };
        self.marks.push(Mark { rect: [pen, y - px * 0.72, pen + w, y + px * 0.24], text: Some(s.to_string()) });
        let mut prev = None;
        for c in s.chars() {
            if let Some(p) = prev {
                pen += self.fonts.font(f).horizontal_kern(p, c, px).unwrap_or(0.0);
            }
            let g = self.atlas.glyph(&self.fonts, f, px, c);
            let (gx, gy) = ((pen + g.off[0]).round(), (y + g.off[1]).round());
            if g.size[0] > 0.0 {
                self.quad([gx, gy, gx + g.size[0], gy + g.size[1]], g.uv, color, [0.0; 4]);
            }
            pen += g.advance;
            prev = Some(c);
        }
        w
    }
}
