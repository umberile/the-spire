//! Rock faces: a skin of beds, blocks and ledges laid over the smooth sides of
//! a valley. It only ever stands out from the ground beneath, so the ground
//! still closes everything off behind it.

use super::land::Land;
use crate::geo::*;
use crate::rng::{fbm3, hash01, noise2, noise3, smooth};
use glam::{Vec2, Vec3};

/// One bed of stone after another: height of its underside, and its number.
fn bed(y: f32) -> (f32, f32, i32) {
    let (mut at, mut i) = (-30.0f32, 0);
    loop {
        let h = 2.5 + 4.6 * hash01(i, 7, 311).powf(1.6);
        if y < at + h {
            return (at, h, i);
        }
        at += h;
        i += 1;
    }
}

/// How far the rock stands out at `p`, given how steep the ground behind is.
pub fn stand_out(p: Vec3, along: f32, lean: f32, seed: i32) -> f32 {
    let y = p.y + 3.2 * noise2(Vec2::new(along / 46.0, 0.5), seed) + 0.5 * noise2(Vec2::new(along / 9.0, 0.5), seed + 1);
    let (y0, h, i) = bed(y);
    let t = (y - y0) / h;
    // Upright faces: the ground leans back, so the rock must lean out.
    let up = (y - y0) * lean * 0.94;
    // Each bed is split by upright cracks into blocks of its own size.
    let wide = 2.6 + 4.2 * hash01(i, 3, seed);
    let c = along / wide + hash01(i, 9, seed) * 7.0 + 0.10 * noise2(Vec2::new(y * 0.7, along * 0.2), seed + 3);
    let (k, f) = (c.floor() as i32, c - c.floor());
    let crack = smooth(0.0, 0.10, f.min(1.0 - f));
    let block = hash01(k, i, seed + 5);
    // Some blocks fell long ago.
    let gone = if hash01(k, i, seed + 6) > 0.86 { 1.1 } else { 0.0 };
    let worn = smooth(0.0, 0.10, t) * (1.0 - 0.45 * smooth(0.82, 1.0, t));
    0.45 + up + (0.30 + 0.95 * block) * worn * (0.45 + 0.55 * crack) - gone * worn + 0.75 * fbm3(p / 3.1, 3) + 0.22 * noise3(p * 1.15)
}

/// Face the valley's sides with rock from `z0` to `z1`. `foot(side, z)` is
/// the half-width of the floor, `reach(side, z)` how much further to go.
#[allow(clippy::too_many_arguments)]
pub fn faces(g: &mut Geo, land: &Land, axis: impl Fn(f32) -> f32, foot: impl Fn(f32, f32) -> f32, reach: impl Fn(f32, f32) -> f32, z0: f32, z1: f32, side: f32, rows: usize) {
    let cols = ((z1 - z0) / 0.66) as usize;
    let mut p = vec![Vec3::ZERO; (cols + 1) * (rows + 1)];
    let mut out = vec![0f32; p.len()];
    for j in 0..=cols {
        let z = z0 + (z1 - z0) * j as f32 / cols as f32;
        let (a, w, r) = (axis(z), foot(side, z) - 8.0, reach(side, z) + 8.0);
        // Walk up the ground, and share the rows out along the climb.
        let n = 120;
        let mut line = vec![(0.0f32, 0.0f32)];
        for i in 1..=n {
            let (u0, u1) = (w + r * (i - 1) as f32 / n as f32, w + r * i as f32 / n as f32);
            let dy = land.at(a + side * u1, z) - land.at(a + side * u0, z);
            let l = line[i - 1].0 + ((u1 - u0).powi(2) + dy * dy).sqrt();
            line.push((l, u1 - w));
        }
        let total = line[n].0;
        let mut k = 0;
        for i in 0..=rows {
            // Finer near the bottom, where people can come close.
            let want = total * (i as f32 / rows as f32).powf(1.22);
            while k + 1 < n && line[k + 1].0 < want {
                k += 1;
            }
            let t = ((want - line[k].0) / (line[k + 1].0 - line[k].0).max(1e-5)).clamp(0.0, 1.0);
            let u = w + line[k].1 + (line[k + 1].1 - line[k].1) * t;
            let x = a + side * u;
            let q = v3(x, land.at(x, z), z);
            let e = 1.6;
            let climb = (land.at(x + side * e, z) - land.at(x - side * e, z)) / (2.0 * e);
            let steep = smooth(0.70, 1.45, climb) * smooth(0.0, 5.0, z - z0) * smooth(0.0, 5.0, z1 - z) * smooth(1.0, 0.93, i as f32 / rows as f32);
            let o = stand_out(q, z, 1.0 / climb.max(1.2), if side < 0.0 { 40 } else { 60 }).max(0.12);
            let o = o * steep - 0.35 * (1.0 - steep);
            let id = j * (rows + 1) + i;
            out[id] = o;
            // Out over the floor; where there is no cliff, under the ground.
            p[id] = q + if o >= 0.0 { v3(-side * o, 0.0, 0.0) } else { v3(0.0, o, 0.0) };
        }
    }
    let at = |j: usize, i: usize| p[j * (rows + 1) + i];
    g.mat = Mat::Ground;
    let base = g.mesh.verts.len() as u32;
    for j in 0..=cols {
        for i in 0..=rows {
            let (j0, j1, i0, i1) = (j.max(1) - 1, (j + 1).min(cols), i.max(1) - 1, (i + 1).min(rows));
            let n = (at(j1, i) - at(j0, i)).cross(at(j, i1) - at(j, i0)) * side;
            let n = n.normalize_or(Vec3::Y);
            let q = at(j, i);
            // Cracks and the backs of ledges see less sky.
            let (j2, j3, i2, i3) = (j.max(3) - 3, (j + 3).min(cols), i.max(3) - 3, (i + 3).min(rows));
            let around = [(j2, i), (j3, i), (j, i2), (j, i3), (j2, i2), (j3, i3), (j2, i3), (j3, i2)].map(|(a, b)| out[a * (rows + 1) + b]).iter().sum::<f32>() / 8.0;
            g.open = (1.0 - 0.55 * (around - out[j * (rows + 1) + i]).max(0.0)).clamp(0.22, 1.0);
            // Turf holds on wherever it can lie.
            let turf = smooth(0.70, 0.90, n.y + 0.25 * noise2(v2(q.z / 2.3, q.y / 2.3), 77)) * 0.8;
            g.tint = [turf, 1.0 - turf, 0.0];
            g.vert(q, n, v2(q.x, q.z));
        }
    }
    g.open = 1.0;
    let w = rows as u32 + 1;
    for j in 0..cols as u32 {
        for i in 0..rows as u32 {
            let a = base + j * w + i;
            if side > 0.0 {
                g.index3(a, a + w, a + w + 1);
                g.index3(a, a + w + 1, a + 1);
            } else {
                g.index3(a, a + w + 1, a + w);
                g.index3(a, a + 1, a + w + 1);
            }
        }
    }
}
