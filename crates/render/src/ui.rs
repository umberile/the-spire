//! Drawing the interface: soft plates, lines and words.

use crate::text::{dressed, Atlas, Face, Fonts};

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
    /// Figures that rise and fall among small letters, for a page of a letter or
    /// a book. Everywhere else they stand level.
    pub old_figures: bool,
}

#[derive(Clone, Debug)]
pub struct Mark {
    /// Left, top, right, bottom.
    pub rect: [f32; 4],
    /// None for a plate.
    pub text: Option<String>,
    pub face: Face,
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
        Ui { fonts: Fonts::new(), atlas: Atlas::new(2048), verts: vec![], w: 1.0, h: 1.0, marks: vec![], old_figures: false }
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
        self.marks.push(Mark { rect: [x, y, x + w, y + h], text: None, face: Face::Regular });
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
    /// How wide `text` will draw it.
    pub fn width(&self, f: Face, px: f32, s: &str) -> f32 {
        self.fonts.set(f, px, &dressed(f, s), !self.old_figures).1
    }
    /// Lines no wider than `max`, as `text` will draw them.
    pub fn wrap(&self, f: Face, px: f32, s: &str, max: f32) -> Vec<String> {
        Fonts::wrap_by(s, max, |t| self.width(f, px, t))
    }
    /// One line of words with its baseline at y. Returns its width.
    #[allow(clippy::too_many_arguments)]
    pub fn text(&mut self, f: Face, px: f32, x: f32, y: f32, align: Align, color: Rgba, s: &str) -> f32 {
        let s = dressed(f, s);
        let (shapes, w) = self.fonts.set(f, px, &s, !self.old_figures);
        let left = match align {
            Align::Left => x,
            Align::Center => x - w * 0.5,
            Align::Right => x - w,
        };
        self.marks.push(Mark { rect: [left, y - px * 0.72, left + w, y + px * 0.24], text: Some(s), face: f });
        for (shape, along) in shapes {
            let (g, gx) = self.atlas.along(&self.fonts, f, px, shape, left + along);
            if g.size[0] > 0.0 {
                let (gx, gy) = (gx + g.off[0], (y + g.off[1]).round());
                self.quad([gx, gy, gx + g.size[0], gy + g.size[1]], g.uv, color, [0.0; 4]);
            }
        }
        w
    }
}
