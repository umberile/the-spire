//! A surface being worked on: height in metres, colour as light, roughness.

use crate::pack::{Plane, Surface};
use matsynth::field::{Field, par_rows};
pub use matsynth::noise::{fbm, fbm_aniso, gnoise, gnoise_xy, lerp, lerp3, smooth, worley};
use matsynth::material::{Material, from_srgb, to_srgb};

pub type C = [f32; 3];
pub const N: usize = 1024;

#[derive(Clone, Copy, Default)]
pub struct Dot {
    pub h: f32,
    pub c: C,
    pub r: f32,
}

pub struct Skin {
    pub n: usize,
    pub metres: f32,
    pub d: Vec<Dot>,
}

pub fn mul(a: C, k: f32) -> C {
    a.map(|v| v * k)
}

pub fn rnd(a: i32, b: i32, s: u32) -> f32 {
    matsynth::rng::hashf(a, b, s)
}

impl Skin {
    pub fn paint(metres: f32, f: impl Fn(f32, f32) -> Dot + Sync) -> Skin {
        let mut d = vec![Dot::default(); N * N];
        par_rows(&mut d, N, |y, row| {
            for (x, o) in row.iter_mut().enumerate() {
                *o = f((x as f32 + 0.5) / N as f32, (y as f32 + 0.5) / N as f32);
            }
        });
        Skin { n: N, metres, d }
    }

    pub fn of(m: &Material) -> Skin {
        let d = (0..m.n * m.n).map(|i| Dot { h: m.height.d[i], c: m.albedo[i], r: m.rough.d[i] }).collect();
        Skin { n: m.n, metres: m.size_m, d }
    }

    pub fn height(&self) -> Field {
        Field { n: self.n, d: self.d.iter().map(|d| d.h).collect() }
    }

    /// Change each dot, knowing how far it stands above (or below) what is
    /// around it within `r` texels, in metres.
    pub fn worn(mut self, r: usize, f: impl Fn(&mut Dot, f32, f32, f32) + Sync) -> Skin {
        let h = self.height();
        let b = h.blur(r, 2);
        let n = self.n;
        par_rows(&mut self.d, n, |y, row| {
            for (x, o) in row.iter_mut().enumerate() {
                let i = y * n + x;
                f(o, h.d[i] - b.d[i], (x as f32 + 0.5) / n as f32, (y as f32 + 0.5) / n as f32);
            }
        });
        self
    }

    pub fn relief(&self) -> f32 {
        let (lo, hi) = self.height().range();
        hi - lo
    }

    /// Bring the average colour to `mean`, so that what tints it can stay the same.
    pub fn settle(&mut self, mean: Option<C>) {
        let Some(want) = mean else { return };
        for _ in 0..4 {
            let mut s = [0f64; 3];
            for d in &self.d {
                for k in 0..3 {
                    s[k] += d.c[k].clamp(0.0, 1.0) as f64;
                }
            }
            for k in 0..3 {
                let g = want[k] / (s[k] / self.d.len() as f64) as f32;
                self.d.iter_mut().for_each(|d| d.c[k] *= g);
            }
        }
    }

    pub fn pack(&self) -> Surface {
        let n = self.n;
        // A few stray spikes would waste the whole range.
        let mut s: Vec<f32> = self.d.iter().map(|d| d.h).collect();
        s.sort_by(f32::total_cmp);
        let (lo, hi) = (s[s.len() / 2000], s[s.len() - 1 - s.len() / 2000]);
        let relief = (hi - lo).max(1e-5);
        let ycc: Vec<[f32; 3]> = self
            .d
            .iter()
            .map(|d| {
                let [r, g, b] = d.c.map(to_srgb);
                let y = 0.299 * r + 0.587 * g + 0.114 * b;
                [y, (b - y) * 0.564 + 0.5, (r - y) * 0.713 + 0.5]
            })
            .collect();
        let full = |f: &dyn Fn(usize) -> f32| Plane { n, v: (0..n * n).map(f).collect() };
        let half = |f: &dyn Fn(usize) -> f32| Plane {
            n: n / 2,
            v: (0..n * n / 4)
                .map(|i| {
                    let j = (i / (n / 2)) * 2 * n + (i % (n / 2)) * 2;
                    (f(j) + f(j + 1) + f(j + n) + f(j + n + 1)) * 0.25
                })
                .collect(),
        };
        Surface {
            n,
            metres: self.metres,
            relief,
            y: full(&|i| ycc[i][0]),
            cb: half(&|i| ycc[i][1]),
            cr: half(&|i| ycc[i][2]),
            height: full(&|i| ((self.d[i].h - lo) / relief).clamp(0.0, 1.0)),
            rough: half(&|i| self.d[i].r.clamp(0.0, 1.0)),
        }
    }

    pub fn unpack(s: &Surface) -> Skin {
        let n = s.n;
        let d = (0..n * n)
            .map(|i| {
                let j = (i / n / 2) * (n / 2) + (i % n) / 2;
                let (y, cb, cr) = (s.y.v[i], s.cb.v[j] - 0.5, s.cr.v[j] - 0.5);
                let (r, b) = (y + cr / 0.713, y + cb / 0.564);
                let g = (y - 0.299 * r - 0.114 * b) / 0.587;
                Dot { h: s.height.v[i] * s.relief, c: [r, g, b].map(from_srgb), r: s.rough.v[j] }
            })
            .collect();
        Skin { n, metres: s.metres, d }
    }
}

/// All of them on one page, lit low from the left with a glint.
pub fn sheet(list: &[Skin], path: &str) {
    let w = (list.len() as f32).sqrt().ceil() as usize;
    let h = list.len().div_ceil(w);
    let side = if list.len() <= 2 { 1024 } else if list.len() <= 9 { 640 } else { 420 };
    let mut img = image::RgbImage::new((w * side) as u32, (h * side) as u32);
    let norm = |v: C| mul(v, 1.0 / (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt());
    let l = norm([-0.75, -0.40, 0.50]);
    let hv = norm([l[0], l[1], l[2] + 1.0]);
    for (i, s) in list.iter().enumerate() {
        let m = Material { n: s.n, size_m: s.metres, albedo: vec![], height: s.height(), rough: Field::new(1, 0.0) };
        let nn = m.normals();
        let ao = m.ao();
        // On a small tile, show a corner of it at full size rather than a blur.
        let step = if side >= 640 { 1024.0 / side as f32 } else { 1.6 };
        for y in 0..side {
            for x in 0..side {
                let j = (((y as f32 * step) as usize) % s.n) * s.n + ((x as f32 * step) as usize) % s.n;
                let v = [nn[j][0], -nn[j][1], nn[j][2]];
                let dot = |a: C, b: C| (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).max(0.0);
                let r = s.d[j].r.clamp(0.08, 1.0);
                let p = 2.0 / (r * r * r * r) - 2.0;
                let gl = dot(v, hv).powf(p) * (p + 2.0) * 0.012;
                let c = [0, 1, 2].map(|k| s.d[j].c[k] * (dot(v, l) * 1.25 + 0.22 * ao.d[j]) + gl);
                img.put_pixel(((i % w) * side + x) as u32, ((i / w) * side + y) as u32, image::Rgb(c.map(|c| (to_srgb(c) * 255.0) as u8)));
            }
        }
    }
    img.save(path).unwrap();
}
