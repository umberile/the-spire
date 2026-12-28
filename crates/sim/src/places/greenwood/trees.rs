//! Trees, each made once and stood about by the dozen, with a plainer copy
//! for further off and a plainer one still for the horizon.

use crate::geo::*;
use crate::level::*;
use crate::places::ascent::leaf;
use crate::places::gothic::Tint;
use crate::rng::{mix, smooth, Rng};
use crate::world::World;
use glam::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// How a sort of tree grows: height, trunk, where the crown starts, how wide
/// it is, and its green.
struct Sort {
    h: f32,
    r: f32,
    foot: f32,
    wide: f32,
    limbs: usize,
    green: Tint,
    bark: Tint,
    /// Which sprig.
    leaf: usize,
}

/// A round of foliage: middle, size, and how far out from the trunk.
struct Clump {
    c: Vec3,
    r: f32,
    out: f32,
}

/// The one the town was built round. Nothing of it grows where `clear` says
/// not: a middle, and how far round it. Returns the trunk and the limbs, which
/// belong in the place itself, and the leaves for a grove.
pub fn long_oak(clear: &dyn Fn(Vec3, f32) -> bool) -> (Mesh, [Mesh; 4]) {
    let s = Sort { h: 25.5, r: 1.80, foot: 10.0, wide: 11.5, limbs: 26, green: [0.105, 0.170, 0.040], bark: [0.34, 0.285, 0.21], leaf: 2 };
    let (mut limbs, mut clumps) = frame(&s, 6151);
    limbs.retain(|l| clear(l.0.lerp(l.1, 0.7), 0.5) && clear(l.1, 0.5));
    clumps.retain(|c| clear(c.c, c.r * 0.8));
    let leaf = |n, l, solid, seed| {
        let mut g = Geo::default();
        leaves(&mut g, &s, &clumps, n, l, solid, seed);
        g.mesh
    };
    let mut g = Geo::default();
    // Turned so that the hollow between two roots is at +z.
    trunk(&mut g, &s, &limbs, 40, true, PI * 0.5);
    (g.mesh, [leaf(330, 1.30, false, 6152), leaf(110, 2.1, false, 6153), leaf(40, 3.4, false, 6154), leaf(150, 1.05, true, 6155)])
}

fn frame(s: &Sort, seed: u64) -> (Vec<(Vec3, Vec3, f32)>, Vec<Clump>) {
    let mut r = Rng::new(seed);
    let (mut limbs, mut clumps) = (vec![], vec![]);
    let top = s.h * 0.90;
    for k in 0..s.limbs {
        let f = (k as f32 + 0.7 * r.f()) / s.limbs as f32;
        let y = mix(s.foot, top, f.powf(0.85));
        let a = k as f32 * 2.399 + r.s() * 0.4;
        // Widest a third of the way up the crown.
        let t = (y - s.foot) / (s.h - s.foot);
        let reach = s.wide * (PI * (0.20 + 0.80 * t)).sin().max(0.16).powf(0.75) * r.range(0.80, 1.12);
        let out = v3(a.cos(), 0.0, a.sin());
        let from = v3(0.0, y * 0.82, 0.0);
        let tip = out * reach + Vec3::Y * (y + reach * r.range(0.05, 0.28));
        limbs.push((from, tip, s.r * mix(0.42, 0.18, t)));
        let size = s.wide * r.range(0.30, 0.42) * mix(1.0, 0.72, t);
        clumps.push(Clump { c: tip, r: size, out: 1.0 });
        clumps.push(Clump { c: from.lerp(tip, 0.58) + v3(r.s(), 0.6 + r.f(), r.s()) * size * 0.5, r: size * 0.95, out: 0.6 });
    }
    clumps.push(Clump { c: v3(0.0, s.h * 0.95, 0.0), r: s.wide * 0.36, out: 0.8 });
    clumps.push(Clump { c: v3(0.0, s.h * 0.78, 0.0), r: s.wide * 0.52, out: 0.3 });
    (limbs, clumps)
}

fn trunk(g: &mut Geo, s: &Sort, limbs: &[(Vec3, Vec3, f32)], seg: usize, twigs: bool, seed: f32) {
    g.mat(Mat::Bark, s.bark);
    let n = if seg > 12 { 12 } else { 5 };
    let h = s.h * 0.86;
    let ys: Vec<f32> = (0..=n).map(|i| { let t = i as f32 / n as f32; -0.5 + (h + 0.5) * t * mix(t, 1.0, 0.35) }).collect();
    g.loft(ys.len(), Vec3::X, false, false, seg, |i| { let t = ys[i].max(0.0) / h; v3(0.35 * (t * 4.0 + seed).sin() * t, ys[i], 0.30 * (t * 3.3 - seed).cos() * t) }, |i, k| {
        let (y, a) = (ys[i].max(0.0), TAU * k as f32 / seg as f32);
        let flare = (-y / (s.r * 1.6)).exp() * (0.35 + 0.75 * (0.5 + 0.5 * (a * 5.0 + seed).cos()).powf(1.5));
        Vec2::from_angle(a) * s.r * (1.0 - 0.80 * y / h + flare) * (1.0 + 0.04 * (a * 7.0 + y * 0.5).sin())
    });
    for (i, (a, b, r)) in limbs.iter().enumerate() {
        let sag = Vec3::Y * a.distance(*b) * 0.10;
        let m = if twigs { 6 } else { 3 };
        let at = |t: f32| a.lerp(*b, t) - sag * (PI * t).sin() * 0.6;
        g.loft(m + 1, Vec3::Y, false, false, if twigs { 7 } else { 4 }, |i| at(i as f32 / m as f32), |i, q| Vec2::from_angle(TAU * q as f32 / if twigs { 7.0 } else { 4.0 }) * r * (1.0 - 0.85 * i as f32 / m as f32));
        if twigs {
            let mut rr = Rng::new(31 * i as u64 + 7);
            for j in 0..4 {
                let p = at(0.45 + 0.15 * j as f32);
                g.bar(p, p + v3(rr.s(), 0.3 + rr.f(), rr.s()) * r * 7.0, r * 0.22, r * 0.05, 4);
            }
        }
    }
}

/// Foliage: `n` sprigs to a round of it, each `l` long. `mesh` leaves are for
/// throwing shadows with, since a shadow is drawn without holes.
fn leaves(g: &mut Geo, s: &Sort, clumps: &[Clump], n: usize, l: f32, solid: bool, seed: u64) {
    let mut r = Rng::new(seed);
    g.mat(if solid { Mat::Grass } else { Mat::Leaves }, s.green);
    let low = clumps.iter().map(|c| c.c.y - c.r).fold(f32::MAX, f32::min);
    let heart = v3(0.0, mix(s.foot, s.h, 0.45), 0.0);
    for c in clumps {
        let tone = r.range(0.86, 1.14);
        let many = (n as f32 * (c.r / (s.wide * 0.36)).powi(2)).max(5.0) as usize;
        for _ in 0..many {
            let d = v3(r.s(), r.s(), r.s()).normalize_or(Vec3::Y);
            let deep = r.f().powf(0.45);
            let p = c.c + d * v3(1.0, 0.72, 1.0) * c.r * deep;
            // Lit partly as its own round of leaves and partly as the whole crown.
            let n = (d * 0.75 + (p - heart).normalize_or(Vec3::Y) * 0.55 + Vec3::Y * 0.30).normalize();
            let up = 0.5 + 0.5 * d.y;
            g.open = (0.22 + 0.33 * up * deep + 0.25 * c.out * deep + 0.22 * smooth(low, s.h, p.y)).clamp(0.15, 1.0);
            g.sway = 0.05 + 0.10 * c.out;
            let k = tone * mix(0.62, 1.12, up * deep) * r.range(0.88, 1.14);
            g.tint = [s.green[0] * k * r.range(0.92, 1.18), s.green[1] * k, s.green[2] * k];
            let along = (d + Vec3::Y * r.range(-0.55, 0.25) + v3(r.s(), r.s(), r.s()) * 0.55).normalize_or(Vec3::Y);
            let size = l * r.range(0.78, 1.25);
            if solid {
                leaf(g, p - along * size * 0.5, n, along, size);
            } else {
                let face = (d + Vec3::Y * 0.5 + v3(r.s(), r.s(), r.s()) * 0.9).normalize_or(Vec3::Y);
                g.sprig(p - along * size * 0.55, along, face, n, size, 0.16, s.leaf);
            }
        }
    }
    g.open = 1.0;
    g.sway = 0.0;
}

/// Tree meshes by sort: oak, lime, poplar and a young one.
#[derive(Clone, Copy, Debug)]
pub struct Kinds {
    first: usize,
}
const SORTS: [Sort; 4] = [
    Sort { h: 17.0, r: 0.62, foot: 4.4, wide: 7.6, limbs: 15, green: [0.115, 0.180, 0.042], bark: [0.36, 0.30, 0.22], leaf: 2 },
    Sort { h: 21.0, r: 0.50, foot: 5.0, wide: 5.4, limbs: 17, green: [0.150, 0.220, 0.050], bark: [0.38, 0.35, 0.29], leaf: 0 },
    Sort { h: 24.0, r: 0.42, foot: 2.6, wide: 2.5, limbs: 18, green: [0.110, 0.175, 0.055], bark: [0.40, 0.37, 0.30], leaf: 1 },
    Sort { h: 7.5, r: 0.17, foot: 2.1, wide: 2.9, limbs: 9, green: [0.155, 0.230, 0.052], bark: [0.33, 0.27, 0.21], leaf: 1 },
];

pub fn kinds(w: &mut World) -> Kinds {
    let first = w.meshes.len();
    for (i, s) in SORTS.iter().enumerate() {
        let seed = 4400 + 13 * i as u64;
        let (limbs, clumps) = frame(s, seed);
        let k = s.wide / 7.6;
        let k = k.sqrt();
        let mut near = Geo::default();
        trunk(&mut near, s, &limbs, 22, true, i as f32);
        leaves(&mut near, s, &clumps, 105, 1.25 * k, false, seed + 1);
        let mut mid = Geo::default();
        trunk(&mut mid, s, &limbs, 9, false, i as f32);
        leaves(&mut mid, s, &clumps, 42, 1.95 * k, false, seed + 2);
        let mut far = Geo::default();
        trunk(&mut far, s, &limbs[..5], 5, false, i as f32);
        leaves(&mut far, s, &clumps, 14, 3.2 * k, false, seed + 3);
        let mut cast = Geo::default();
        trunk(&mut cast, s, &limbs, 9, false, i as f32);
        leaves(&mut cast, s, &clumps, 46, 0.95 * k, true, seed + 4);
        w.meshes.extend([near.mesh, mid.mesh, far.mesh, cast.mesh]);
    }
    Kinds { first }
}

impl Kinds {
    pub fn plant(&self, w: &mut World, area: usize, sort: usize, at: Vec3, turn: f32) {
        self.plant_sized(w, area, sort, at, turn, 1.0, 1.0);
    }
    pub fn plant_sized(&self, w: &mut World, area: usize, sort: usize, at: Vec3, turn: f32, size: f32, tone: f32) {
        let m = self.first + sort * 4;
        let all = &mut w.areas[area].groves;
        let k = all.iter().position(|g| g.mesh[0] == m).unwrap_or_else(|| {
            all.push(Grove { name: ["oaks", "limes", "poplars", "young trees"][sort], mesh: [m, m + 1, m + 2], from: [26.0, 62.0], cast: Some(m + 3), inst: vec![], on: None });
            all.len() - 1
        });
        all[k].inst.push((Iso::yaw(at, turn), size, tone));
    }

    /// Where the bark of such a tree is, if it stands there.
    pub fn twigs(&self, w: &World, sort: usize, at: Vec3, turn: f32, size: f32) -> Vec<Vec3> {
        let to = Iso::yaw(at, turn);
        w.meshes[self.first + sort * 4].verts.iter().filter(|v| v.mat & 0xff == Mat::Bark as u32).map(|v| to.point(v.p() * size)).collect()
    }

    /// A wood all round a place, clear of `keep`, out to `far`.
    pub fn wood(&self, w: &mut World, area: usize, seed: u64, n: usize, far: f32, lie: &dyn Fn(f32, f32) -> f32, keep: &dyn Fn(Vec2) -> bool) {
        self.plant_all(w, area, &stand(seed, n, far, lie, keep));
    }
    pub fn plant_all(&self, w: &mut World, area: usize, all: &[Stood]) {
        for t in all {
            self.plant_sized(w, area, t.sort, t.at, t.turn, t.size, t.tone);
        }
    }
}

/// One tree of a wood, before it is planted.
#[derive(Clone, Copy, Debug)]
pub struct Stood {
    pub at: Vec3,
    pub sort: usize,
    pub turn: f32,
    pub size: f32,
    pub tone: f32,
}

/// Where the trees of a wood would stand.
pub fn stand(seed: u64, n: usize, far: f32, lie: &dyn Fn(f32, f32) -> f32, keep: &dyn Fn(Vec2) -> bool) -> Vec<Stood> {
    let mut r = Rng::new(seed);
    let mut stood: Vec<(Vec2, f32)> = vec![];
    let mut all = vec![];
    for _ in 0..n * 30 {
        if stood.len() >= n {
            break;
        }
        let p = Vec2::from_angle(r.f() * TAU) * far * r.f().sqrt();
        let sort = if r.chance(0.50) { 0 } else if r.chance(0.7) { 1 } else { 3 };
        let room = SORTS[sort].wide * 0.62;
        if !keep(p) || stood.iter().any(|s| s.0.distance(p) < room + s.1) {
            continue;
        }
        stood.push((p, room));
        all.push(Stood { at: v3(p.x, lie(p.x, p.y) - 0.1, p.y), sort, turn: r.f() * TAU, size: r.range(0.85, 1.12), tone: r.range(0.84, 1.16) });
    }
    all
}

/// Something to walk into, inside the trunks of these.
pub fn trunks(g: &mut Geo, all: &[Stood], near: impl Fn(Vec2) -> bool) {
    for t in all.iter().filter(|t| near(v2(t.at.x, t.at.z))) {
        let s = &SORTS[t.sort];
        g.mat(Mat::Bark, s.bark);
        g.cylinder(t.at, s.r * t.size * 0.86, 2.6, 10);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn trees_are_not_too_dear() {
        let mut w = crate::world::World::default();
        super::kinds(&mut w);
        for (i, m) in w.meshes.iter().enumerate() {
            let limit = [14_000, 6_000, 2_500, 6_000][i % 4];
            println!("tree {} copy {}: {} triangles", i / 4, i % 4, m.tris());
            assert!(m.tris() < limit, "tree {} copy {} has {} triangles", i / 4, i % 4, m.tris());
        }
    }
}
