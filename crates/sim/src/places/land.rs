//! Ground: one grid of heights, asked by everything that stands on it.

use crate::geo::*;
use glam::Vec3;

pub struct Land {
    /// Sideways offsets from the valley's middle line, rising.
    pub xs: Vec<f32>,
    pub zs: Vec<f32>,
    axis: Vec<f32>,
    h: Vec<f32>,
}

/// Lines `fine` apart out to `near`, then spreading out to `far`.
pub fn spread(near: f32, far: f32, fine: f32) -> Vec<f32> {
    let mut v = vec![0.0f32];
    let mut step = fine;
    while *v.last().unwrap() < far {
        let x = *v.last().unwrap();
        if x >= near {
            step *= 1.22;
        }
        v.push(x + step);
    }
    let mut all: Vec<f32> = v.iter().skip(1).rev().map(|x| -x).collect();
    all.extend(v);
    all
}

impl Land {
    /// `height` takes a sideways offset and z.
    pub fn new(xs: Vec<f32>, zs: Vec<f32>, axis: impl Fn(f32) -> f32, height: impl Fn(f32, f32) -> f32) -> Land {
        let ax: Vec<f32> = zs.iter().map(|z| axis(*z)).collect();
        let mut h = Vec::with_capacity(xs.len() * zs.len());
        for z in &zs {
            for x in &xs {
                h.push(height(*x, *z));
            }
        }
        Land { xs, zs, axis: ax, h }
    }

    /// Exactly the height of the drawn and collided surface.
    pub fn at(&self, x: f32, z: f32) -> f32 {
        let j = self.zs.partition_point(|v| *v <= z).clamp(1, self.zs.len() - 1) - 1;
        let t = ((z - self.zs[j]) / (self.zs[j + 1] - self.zs[j])).clamp(0.0, 1.0);
        let u = x - (self.axis[j] + (self.axis[j + 1] - self.axis[j]) * t);
        let i = self.xs.partition_point(|v| *v <= u).clamp(1, self.xs.len() - 1) - 1;
        let s = ((u - self.xs[i]) / (self.xs[i + 1] - self.xs[i])).clamp(0.0, 1.0);
        let n = self.xs.len();
        let (a, b, c, d) = (self.h[j * n + i], self.h[j * n + i + 1], self.h[(j + 1) * n + i + 1], self.h[(j + 1) * n + i]);
        // Split along a..c, as the mesh is.
        if s >= t { a + (b - a) * s + (c - b) * t } else { a + (d - a) * t + (c - d) * s }
    }

    /// Lowest ground under a round footprint.
    pub fn low(&self, x: f32, z: f32, r: f32) -> f32 {
        let mut y = self.at(x, z);
        for i in 0..8 {
            let a = i as f32 * std::f32::consts::FRAC_PI_4;
            y = y.min(self.at(x + a.cos() * r, z + a.sin() * r));
        }
        y
    }

    pub fn slope(&self, x: f32, z: f32) -> f32 {
        let e = 1.0;
        let (dx, dz) = (self.at(x + e, z) - self.at(x - e, z), self.at(x, z + e) - self.at(x, z - e));
        (dx * dx + dz * dz).sqrt() / (2.0 * e)
    }

    /// Draw it. `tint(x, z, slope)` gives the ground's recipe.
    pub fn mesh(&self, g: &mut Geo, tint: impl Fn(f32, f32, f32) -> [f32; 3]) {
        let n = self.xs.len();
        g.mat = Mat::Ground;
        let base = g.mesh.verts.len() as u32;
        let p = |i: usize, j: usize| v3(self.axis[j] + self.xs[i], self.h[j * n + i], self.zs[j]);
        for j in 0..self.zs.len() {
            for i in 0..n {
                let (l, r) = (p(i.max(1) - 1, j), p((i + 1).min(n - 1), j));
                let (b, f) = (p(i, j.max(1) - 1), p(i, (j + 1).min(self.zs.len() - 1)));
                let nn = (f - b).cross(r - l).normalize_or(Vec3::Y);
                let q = p(i, j);
                let slope = (1.0 - nn.y * nn.y).max(0.0).sqrt() / nn.y.max(0.05);
                g.tint = tint(q.x, q.z, slope);
                // Cliffs take their texture from the side, or it would smear.
                g.vert(q, nn, v2(q.x + q.y * 0.6 * nn.x.signum(), q.z + q.y * 0.35));
            }
        }
        let w = n as u32;
        for j in 0..self.zs.len() as u32 - 1 {
            for i in 0..w - 1 {
                let a = base + j * w + i;
                // z grows towards the viewer: a (x0,z0), b (x1,z0), c (x1,z1), d (x0,z1).
                g.index3(a, a + w + 1, a + 1);
                g.index3(a, a + w, a + w + 1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn asking_agrees_with_the_mesh() {
        let l = Land::new(spread(20.0, 60.0, 2.0), spread(20.0, 60.0, 2.0), |z| (z * 0.05).sin() * 6.0, |x, z| (x * 0.2).sin() * 2.0 + (z * 0.13).cos());
        let mut g = Geo::default();
        l.mesh(&mut g, |_, _, _| [0.0; 3]);
        for t in g.mesh.idx.chunks_exact(3) {
            let v = [0, 1, 2].map(|i| g.mesh.verts[t[i] as usize].p());
            assert!((v[1] - v[0]).cross(v[2] - v[0]).y > 0.0);
            let m = (v[0] * 0.5 + v[1] * 0.3 + v[2] * 0.2);
            assert!((l.at(m.x, m.z) - m.y).abs() < 1e-3, "{m} {}", l.at(m.x, m.z));
        }
    }
}
