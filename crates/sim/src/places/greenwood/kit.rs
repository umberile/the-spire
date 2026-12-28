//! What the gardens are made of: walls, hedges, borders, lawns and dials.

use super::NORTH;
use crate::dials::{round, Dial};
use crate::geo::*;
use crate::level::*;
use crate::places::approach::tuft;
use crate::places::ascent::leaf;
use crate::places::exchange::town::IRON;
use crate::places::figures::ball;
use crate::places::gothic::{shade, Tint};
use crate::places::props::BRASS;
use crate::places::vestibule::part;
use crate::rng::{mix, noise2, noise3, smooth, Rng};
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3, Vec4};
use std::f32::consts::{PI, TAU};

/// Old garden wall, the colour of a loaf.
/// What is laid over the bricks' own colour.
pub const BRICK: Tint = [1.0, 0.97, 0.93];
pub const COPING: Tint = [0.80, 0.74, 0.62];
pub const YEW: Tint = [0.135, 0.205, 0.070];
pub const TURF: Tint = [0.150, 0.215, 0.062];
pub const PATH: Tint = [0.72, 0.58, 0.46];
pub const LEAD: Tint = [0.33, 0.35, 0.37];

/// Where a run of wall from `a` to `b` is: x along it, and +z to its right as
/// somebody walks from one to the other.
pub fn run(a: Vec2, b: Vec2) -> (Iso, f32) {
    let d = b - a;
    (Iso::new(v3(a.x, 0.0, a.y), Quat::from_rotation_arc(Vec3::X, v3(d.x, 0.0, d.y).normalize())), d.length())
}

pub const THICK: f32 = 0.42;

/// Every way from one garden to another is an arch like this in a wall.
pub const ARCH: Hole = Hole { x: 0.0, w: 2.5, sill: 0.0, spring: 1.75, rise: 0.72 };

/// A wall round a yard from corner to corner, in the order that keeps `+z` of
/// each run indoors, with arches where `gaps` says: which side, and how far
/// along it.
pub fn yard(g: &mut Geo, corners: &[Vec2], h: f32, gaps: &[(usize, f32)]) {
    let n = corners.len();
    for i in 0..n {
        let holes: Vec<Hole> = gaps.iter().filter(|s| s.0 == i).map(|s| Hole { x: s.1, ..ARCH }).collect();
        wall(g, corners[i], corners[(i + 1) % n], h, &holes);
        let (at, _) = run(corners[i], corners[(i + 1) % n]);
        for o in holes {
            surround(g, &at, o, THICK);
        }
    }
    for c in corners {
        g.mat(Mat::Carved, COPING);
        g.bevel(v3(c.x - 0.34, -0.4, c.y - 0.34), v3(c.x + 0.34, h + 0.12, c.y + 0.34), 0.03);
        g.bevel(v3(c.x - 0.42, h + 0.11, c.y - 0.42), v3(c.x + 0.42, h + 0.24, c.y + 0.42), 0.04);
        g.at(v3(c.x, h + 0.23, c.y), |g| g.lathe(&[v2(0.16, 0.0), v2(0.10, 0.05), v2(0.11, 0.09), v2(0.20, 0.17), v2(0.24, 0.28), v2(0.20, 0.40), v2(0.10, 0.48), v2(0.0, 0.50)], 18));
    }
}

/// The doorway in such an arch: `x` along the run from `a` to `b`.
pub fn way(b: &mut AreaBuilder, name: &str, from: Vec2, to: Vec2, x: f32) {
    let (at, _) = run(from, to);
    b.portal(name, Iso::new(at.point(v3(x, 0.022, 0.0)), at.q), ARCH);
}

/// A garden wall with a coping, and a pier every so often.
pub fn wall(g: &mut Geo, a: Vec2, b: Vec2, h: f32, holes: &[Hole]) {
    let (at, l) = run(a, b);
    g.place(at.p, at.q, |g| {
        g.mat(Mat::Brick, BRICK);
        let split = std::mem::replace(&mut g.split, 3.0);
        g.wall(0.0, l, -0.4, h, THICK, holes);
        g.split = split;
        let n = (l / 5.2).round().max(1.0) as usize;
        for k in 0..=n {
            let x = l * k as f32 / n as f32;
            if k == 0 || k == n || holes.iter().any(|o| (o.x - x).abs() < o.w * 0.5 + 0.7) {
                continue;
            }
            g.mat(Mat::Brick, shade(BRICK, 0.94));
            g.boxy(v3(x - 0.27, -0.4, -THICK * 0.5 - 0.11), v3(x + 0.27, h - 0.02, THICK * 0.5 + 0.11));
        }
        g.mat(Mat::Carved, COPING);
        let w = THICK * 0.5 + 0.09;
        // Two falls and a flat on top, in lengths.
        let n = (l / 1.1).ceil() as usize;
        for k in 0..n {
            let (x0, x1) = (l * k as f32 / n as f32 + 0.003, l * (k + 1) as f32 / n as f32 - 0.003);
            let lift = 0.006 * ((k * 5) % 3) as f32;
            let sec = [v2(-w, h - 0.03), v2(w, h - 0.03), v2(w, h + 0.05), v2(0.07, h + 0.17 + lift), v2(-0.07, h + 0.17 + lift), v2(-w, h + 0.05)];
            g.loft(2, Vec3::Y, false, true, 6, |i| v3(if i == 0 { x0 } else { x1 }, 0.0, 0.0), |_, k| v2(sec[k].x, sec[k].y));
        }
    });
}

/// A stone surround to an opening in such a wall, on both faces.
pub fn surround(g: &mut Geo, at: &Iso, o: Hole, t: f32) {
    g.place(at.p, at.q, |g| {
        g.mat(Mat::Carved, COPING);
        for s in [1.0f32, -1.0] {
            g.place(Vec3::ZERO, Quat::from_rotation_y(if s > 0.0 { 0.0 } else { PI }), |g| {
                let o = Hole { x: o.x * s, ..o };
                g.arch_trim(o, t * 0.5, &trim_section(-0.012, 0.20, 0.055), 18);
            });
        }
    });
}

/// Everything clipped or trained. A hedge's box is dark and solid; what one
/// sees is the sprigs standing off it, which are planted when all are done.
#[derive(Default)]
pub struct Hedges {
    /// Round what, what grows there, and how near it is all to be seen.
    all: Vec<(Vec3, Foliage, f32)>,
    /// What is kept clear in it, to be seen through.
    pub clear: Vec<(Vec3, Vec3)>,
}

/// The wood inside something clipped, which is what holds its rounds together.
pub fn stems(g: &mut Geo, at: &Iso, ways: &[Vec<Vec3>]) {
    g.mat(Mat::Bark, [0.16, 0.13, 0.09]);
    for w in ways {
        for p in w.windows(2) {
            g.bar(at.point(p[0]), at.point(p[1]), 0.022, 0.018, 5);
        }
    }
}

/// The dense inside of a clipped lump, its face as fine as on a straight hedge.
fn knob(g: &mut Geo, c: Vec3, half: Vec3, seg: usize) {
    let from = g.mesh.verts.len();
    g.with(Affine3A::from_scale_rotation_translation(half, Quat::IDENTITY, c), |g| ball(g, seg));
    let k = half.element_sum() / 3.0;
    g.mesh.verts[from..].iter_mut().for_each(|v| v.uv = v.uv.map(|u| u * k));
}

impl Hedges {
    pub fn run(&mut self, g: &mut Geo, a: Vec2, b: Vec2, w: f32, h: f32, seed: u64) {
        let (at, l) = run(a, b);
        // In lengths, so that those out of sight need not be drawn.
        let n = (l / 7.0).ceil().max(1.0);
        for k in 0..n as usize {
            let (x0, x1) = (l * k as f32 / n, l * (k + 1) as f32 / n);
            self.block(g, &at, v3(x0, 0.0, -w * 0.5), v3(x1, h, w * 0.5), seed + k as u64, k > 0, k + 1 < n as usize);
        }
    }
    pub fn boxed(&mut self, g: &mut Geo, lo: Vec3, hi: Vec3, seed: u64) {
        self.block(g, &Iso::ID, lo, hi, seed, false, false);
    }

    /// Leaves on something trained along a wall: so many to a place, about
    /// `r` round it, facing `n`.
    #[allow(clippy::too_many_arguments)]
    pub fn trained(&mut self, at: &[Vec3], n: Vec3, r: f32, l: f32, many: usize, sort: usize, green: Tint, seed: u64) {
        let mut q = Rng::new(seed);
        let c = at.iter().copied().sum::<Vec3>() / at.len() as f32;
        let mut g = Foliage { sway: 0.015, ..Default::default() };
        for p in at {
            for _ in 0..many {
                let tone = q.range(0.78, 1.22);
                g.tint = [green[0] * tone * q.range(0.9, 1.3), green[1] * tone, green[2] * tone];
                g.open = q.range(0.65, 1.0);
                let along = v3(q.s(), q.s() + 0.2, q.s()).normalize_or(Vec3::Y);
                let along = (along - n * along.dot(n) * 0.6 + n * 0.15).normalize_or(Vec3::Y);
                let p = *p + v3(q.s(), q.s(), q.s()) * r;
                // Never in the wall behind.
                let p = p + n * (0.03 - (p - at[0]).dot(n)).max(0.0);
                let lit = (n + Vec3::Y * 0.4 + v3(q.s(), q.s(), q.s()) * 0.35).normalize();
                let face = (n + v3(q.s(), q.s(), q.s()) * 0.45).normalize();
                g.hang(p - along * l * 0.45 - c, along, face, lit, l * q.range(0.75, 1.25), -0.08, sort);
            }
        }
        self.all.push((c, g, 9.0));
    }

    #[allow(clippy::too_many_arguments)]
    fn block(&mut self, g: &mut Geo, at: &Iso, lo: Vec3, hi: Vec3, seed: u64, on0: bool, on1: bool) {
        let mut r = Rng::new(seed);
        let s = seed as f32 * 3.7;
        let heart = (lo + hi) * 0.5;
        let c = at.point(heart.with_y(lo.y));
        g.place(at.p, at.q, |g| {
            g.mat(Mat::Hedge, YEW);
            let d = Vec3::splat(0.045);
            g.boxy(lo + v3(if on0 { 0.0 } else { d.x }, 0.0, d.z), hi - v3(if on1 { 0.0 } else { d.x }, d.y, d.z));
        });
        let mut g = Foliage { sway: 0.012, ..Default::default() };
        let d = hi - lo;
        let mut faces = vec![(v3(lo.x, lo.y, hi.z), Vec3::X * d.x, Vec3::Y * d.y), (v3(hi.x, lo.y, lo.z), Vec3::NEG_X * d.x, Vec3::Y * d.y), (v3(lo.x, hi.y, hi.z), Vec3::X * d.x, Vec3::NEG_Z * d.z)];
        if !on1 {
            faces.push((v3(hi.x, lo.y, hi.z), Vec3::NEG_Z * d.z, Vec3::Y * d.y));
        }
        if !on0 {
            faces.push((v3(lo.x, lo.y, lo.z), Vec3::Z * d.z, Vec3::Y * d.y));
        }
        for (o, u, v) in faces {
            let (lu, lv) = (u.length(), v.length());
            let n = u.cross(v).normalize();
            let l = 0.19;
            let many = (lu * lv * 90.0) as usize;
            for _ in 0..many.max(6) {
                let p = o + u * r.f() + v * r.f();
                let lump = noise3((at.point(p)) * 0.9 + s) - 0.5;
                let p = p + n * r.range(-0.035, 0.012);
                let high = ((p.y - lo.y) / d.y).clamp(0.0, 1.0);
                let tone = r.range(0.84, 1.20) * mix(0.84, 1.10, high) * (1.0 + 0.5 * lump);
                g.tint = [YEW[0] * tone * r.range(0.9, 1.3), YEW[1] * tone, YEW[2] * tone];
                g.open = mix(0.66, 1.0, high);
                let along = v3(r.s(), r.s() + 0.25, r.s()).normalize_or(Vec3::Y);
                let along = (along - n * along.dot(n) * 0.66).normalize_or(Vec3::Y);
                let face = (n + v3(r.s(), r.s(), r.s()) * 0.40).normalize();
                let l = l * r.range(0.8, 1.2);
                let lit = (n + (p - heart).normalize_or(n) * 0.35 + v3(r.s(), r.s(), r.s()) * 0.18).normalize();
                let (foot, tip) = (at.point(p - along * l * 0.5), at.point(p + along * l * 0.5));
                if self.clear.iter().any(|(lo, hi)| (0..=4).any(|k| { let p = foot.lerp(tip, k as f32 / 4.0); p.cmpgt(*lo).all() && p.cmplt(*hi).all() })) {
                    continue;
                }
                g.hang(foot - c, at.dir(along), at.dir(face), at.dir(lit), l, 0.0, Leaf::BOUGH + 3);
            }
        }
        self.all.push((c, g, 6.0));
    }

    pub fn plant(self, w: &mut World, area: usize) {
        self.plant_on(w, area, None);
    }

    /// All of it on one part, in that part's own terms.
    pub fn plant_on(self, w: &mut World, area: usize, on: Option<usize>) {
        for (c, g, reach) in self.all {
            let seed = w.leaves.len() as u64;
            let leaves = w.grow(g, seed);
            w.areas[area].groves.push(Grove { name: "yew", wood: None, bare: 0.0, leaves, reach, inst: vec![(Iso::new(c, Quat::IDENTITY), 1.0, 1.0)], on });
        }
    }

    /// A lump of yew, clipped round: middle and half-sizes, turned by `at`.
    pub fn lump(&mut self, g: &mut Geo, at: &Iso, c: Vec3, half: Vec3, seed: u64) {
        let mut r = Rng::new(seed);
        let mid = at.point(c);
        g.place(at.p, at.q, |g| {
            g.mat(Mat::Hedge, YEW);
            knob(g, c, (half - 0.030).max(Vec3::splat(0.02)), 20);
        });
        let mut g = Foliage { sway: 0.004, ..Default::default() };
        let face = 4.0 * PI * (half.x * half.y * half.z).powf(2.0 / 3.0);
        let l = f32::min(0.13, half.min_element() * 0.95).max(0.045);
        for _ in 0..(face * 200.0 * (0.13 / l).powf(1.3)) as usize + 14 {
            let d = v3(r.s(), r.s(), r.s()).normalize_or(Vec3::Y);
            let n = (d / half).normalize();
            let p = c + d * (half - r.range(0.0, 0.25) * l);
            let tone = r.range(0.84, 1.20) * mix(0.80, 1.12, d.y * 0.5 + 0.5);
            g.tint = [YEW[0] * tone * r.range(0.9, 1.3), YEW[1] * tone, YEW[2] * tone];
            g.open = mix(0.62, 1.0, d.y * 0.5 + 0.5);
            let along = v3(r.s(), r.s() + 0.2, r.s()).normalize_or(Vec3::Y);
            let along = (along - n * along.dot(n) * 0.80).normalize_or(Vec3::Y);
            let up = (n + v3(r.s(), r.s(), r.s()) * 0.30).normalize();
            let l = l * r.range(0.8, 1.2);
            g.hang(at.point(p - along * l * 0.5) - mid, at.dir(along), at.dir(up), at.dir(n), l, 0.0, Leaf::BOUGH + 3);
        }
        self.all.push((mid, g, 7.0));
    }

    /// Somebody clipped out of one bush: limbs that run together, each a string
    /// of middles and half-sizes. Leaves only grow where there is an outside.
    pub fn figure(&mut self, g: &mut Geo, at: &Iso, limbs: &[&[(Vec3, Vec3)]], seed: u64) {
        let mut all = vec![];
        for limb in limbs {
            for w in limb.windows(2) {
                let ((c0, h0), (c1, h1)) = (w[0], w[1]);
                let n = (c0.distance(c1) / (h0.min(h1).min_element() * 0.55)).ceil().max(1.0) as usize;
                all.extend((0..n).map(|k| (c0.lerp(c1, k as f32 / n as f32), h0.lerp(h1, k as f32 / n as f32))));
            }
            all.extend(limb.last());
        }
        let mut r = Rng::new(seed);
        g.place(at.p, at.q, |g| {
            g.mat(Mat::Hedge, YEW);
            for &(c, h) in &all {
                knob(g, c, (h - 0.018).max(h * 0.75), 12);
            }
        });
        let mid = at.point(all.iter().map(|a| a.0).sum::<Vec3>() / all.len() as f32);
        let mut g = Foliage { sway: 0.003, ..Default::default() };
        for (i, &(c, half)) in all.iter().enumerate() {
            let l = f32::min(0.085, half.min_element() * 1.2);
            let face = 4.0 * PI * (half.x * half.y * half.z).powf(2.0 / 3.0);
            for _ in 0..(face * 440.0) as usize + 6 {
                let d = v3(r.s(), r.s(), r.s()).normalize_or(Vec3::Y);
                let out = c + d * half;
                if all.iter().enumerate().any(|(j, &(c, h))| j != i && ((out - c) / h).length_squared() < 0.94) {
                    continue;
                }
                let n = (d / half).normalize();
                let p = c + d * (half - half.min_element() * r.range(0.0, 0.14));
                let tone = r.range(0.86, 1.16) * mix(0.82, 1.10, n.y * 0.5 + 0.5);
                g.tint = [YEW[0] * tone * r.range(0.9, 1.3), YEW[1] * tone, YEW[2] * tone];
                g.open = mix(0.64, 1.0, n.y * 0.5 + 0.5);
                let along = v3(r.s(), r.s() + 0.2, r.s()).normalize_or(Vec3::Y);
                let along = (along - n * along.dot(n) * 0.92).normalize_or(Vec3::Y);
                let up = (n + v3(r.s(), r.s(), r.s()) * 0.22).normalize();
                let l = l * r.range(0.8, 1.2);
                g.hang(at.point(p - along * l * 0.5) - mid, at.dir(along), at.dir(up), at.dir(n), l, 0.0, Leaf::BOUGH + 3);
            }
        }
        self.all.push((mid, g, 4.0));
    }
}

/// Setts or bricks laid as a path: a slab a finger above the grass.
pub fn path(g: &mut Geo, lo: Vec2, hi: Vec2) {
    g.mat(Mat::Cobble, PATH);
    paving(g, |g| g.boxy(v3(lo.x, -0.10, lo.y), v3(hi.x, 0.022, hi.y)));
}

/// A round of the same, a hair lower, for paths to run into.
pub fn plaza(g: &mut Geo, at: Vec3, r: f32) {
    g.mat(Mat::Cobble, PATH);
    paving(g, |g| g.at(at - Vec3::Y * 0.10, |g| g.cylinder(Vec3::ZERO, r, 0.1205, 48)));
}

/// All of a garden's paving is one floor: stones do not change where one piece
/// of it meets another.
fn paving(g: &mut Geo, f: impl FnOnce(&mut Geo)) {
    let from = g.mesh.verts.len();
    f(g);
    g.mesh.verts[from..].iter_mut().filter(|v| v.normal[1] > 30_000).for_each(|v| v.uv = [v.pos[0], v.pos[2]]);
}

/// Ground that goes on past the walls, level as far as `flat` and then
/// rolling. Returns the height of it.
pub fn lie(flat: f32) -> impl Fn(f32, f32) -> f32 {
    move |x, z| {
        let d = (v2(x, z).length() - flat).max(0.0);
        let k = (d / 30.0).min(1.0);
        k * (1.6 * noise2(v2(x, z) * 0.021, 5) + 0.7 * noise2(v2(x, z) * 0.06, 6)) + 0.0011 * d * d
    }
}

pub fn land(g: &mut Geo, far: f32, lie: &dyn Fn(f32, f32) -> f32, hole: Option<(Vec2, Vec2)>) {
    let n = 48;
    g.mat(Mat::Lawn, TURF);
    // Fine in the middle and coarse at the edge.
    let c = |i: usize| { let t = i as f32 / n as f32 * 2.0 - 1.0; far * t * (0.35 + 0.65 * t * t) };
    for i in 0..n {
        for j in 0..n {
            let (a, b) = (v2(c(i), c(j)), v2(c(i + 1), c(j + 1)));
            if hole.is_some_and(|(lo, hi)| a.cmpge(lo - 0.01).all() && b.cmple(hi + 0.01).all()) {
                continue;
            }
            let p = |x: f32, z: f32| v3(x, lie(x, z), z);
            let nn = |x: f32, z: f32| v3(lie(x - 0.5, z) - lie(x + 0.5, z), 1.0, lie(x, z - 0.5) - lie(x, z + 0.5)).normalize();
            let q = [(a.x, b.y), (b.x, b.y), (b.x, a.y), (a.x, a.y)].map(|(x, z)| g.vert(p(x, z), nn(x, z), v2(x, z)));
            g.index3(q[0], q[1], q[2]);
            g.index3(q[0], q[2], q[3]);
        }
    }
}

/// The same with a clean hole in it, for a garden that has its own ground.
pub fn land_round(g: &mut Geo, far: f32, lie: &dyn Fn(f32, f32) -> f32, lo: Vec2, hi: Vec2) {
    let n = 44;
    let lines = |a: f32, b: f32| {
        let mut v: Vec<f32> = (0..=n).map(|i| { let t = i as f32 / n as f32 * 2.0 - 1.0; far * t * (0.35 + 0.65 * t * t) }).filter(|x| (x - a).abs() > 0.6 && (x - b).abs() > 0.6).collect();
        v.extend([a, b]);
        v.sort_by(f32::total_cmp);
        v
    };
    let (xs, zs) = (lines(lo.x, hi.x), lines(lo.y, hi.y));
    g.mat(Mat::Lawn, TURF);
    for x in xs.windows(2) {
        for z in zs.windows(2) {
            if x[0] >= lo.x - 1e-3 && x[1] <= hi.x + 1e-3 && z[0] >= lo.y - 1e-3 && z[1] <= hi.y + 1e-3 {
                continue;
            }
            let nn = |x: f32, z: f32| v3(lie(x - 0.5, z) - lie(x + 0.5, z), 1.0, lie(x, z - 0.5) - lie(x, z + 0.5)).normalize();
            let q = [(x[0], z[1]), (x[1], z[1]), (x[1], z[0]), (x[0], z[0])].map(|(x, z)| g.vert(v3(x, lie(x, z), z), nn(x, z), v2(x, z)));
            g.index3(q[0], q[1], q[2]);
            g.index3(q[0], q[2], q[3]);
        }
    }
}

/// Mown grass over a rectangle, level.
pub fn turf(g: &mut Geo, lo: Vec2, hi: Vec2) {
    g.mat(Mat::Lawn, TURF);
    let n = (((hi - lo).max_element()) / 4.0).ceil().max(1.0) as usize;
    let at = |i: usize, j: usize| { let t = v2(i as f32, j as f32) / n as f32; v3(lo.x + (hi.x - lo.x) * t.x, 0.0, lo.y + (hi.y - lo.y) * t.y) };
    for i in 0..n {
        for j in 0..n {
            g.quad(at(i, j + 1), at(i + 1, j + 1), at(i + 1, j), at(i, j));
        }
    }
}

/// The outline of something thrown on a wheel, drawn smoothly through these
/// points: `n` steps from each to the next.
pub fn thrown(p: &[Vec2], n: usize) -> Vec<Vec2> {
    let at = |i: isize| p[i.clamp(0, p.len() as isize - 1) as usize];
    let mut out = vec![];
    for i in 0..p.len() as isize - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 0..n {
            let t = k as f32 / n as f32;
            let q = 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
            out.push(q.max(Vec2::ZERO));
        }
    }
    out.push(*p.last().unwrap());
    out
}

/// A tortoise, going along +z, with a good many years on its back. Words on
/// its shell belong at `SHELL`.
pub const SHELL: Vec3 = Vec3::new(0.0, 0.162, -0.02);
pub fn tortoise(g: &mut Geo) {
    let hide = [0.36, 0.33, 0.22];
    g.mat(Mat::Leather, hide);
    for (x, z, t) in [(-0.105f32, 0.10f32, 0.35f32), (0.105, 0.085, 0.15), (-0.105, -0.12, -0.2), (0.105, -0.11, -0.4)] {
        g.bar(v3(x * 0.8, 0.055, z), v3(x * 1.15, 0.0, z + 0.05 * t), 0.030, 0.026, 8);
    }
    g.sweep(&ngon(8, 0.020, 0.0), &[v3(0.0, 0.055, 0.12), v3(0.0, 0.075, 0.175), v3(0.0, 0.105, 0.215)], Vec3::Y, false, true);
    g.at(v3(0.0, 0.112, 0.232), |g| g.with(Affine3A::from_scale(v3(0.025, 0.023, 0.034)), |g| ball(g, 10)));
    g.bar(v3(0.0, 0.05, -0.17), v3(0.01, 0.025, -0.215), 0.012, 0.004, 6);
    g.mat(Mat::Ash, [0.02; 3]);
    for s in [-1.0f32, 1.0] {
        g.at(v3(s * 0.0205, 0.119, 0.246), |g| g.with(Affine3A::from_scale(Vec3::splat(0.0052)), |g| ball(g, 6)));
    }
    // Shell: a dome in plates, with darker seams.
    g.mat(Mat::Leather, [0.55, 0.45, 0.22]);
    g.with(Affine3A::from_scale_rotation_translation(v3(0.145, 0.118, 0.190), Quat::IDENTITY, v3(0.0, 0.045, 0.0)), |g| ball(g, 22));
    g.mat(Mat::Leather, [0.30, 0.23, 0.12]);
    g.with(Affine3A::from_scale_rotation_translation(v3(0.158, 0.020, 0.203), Quat::IDENTITY, v3(0.0, 0.050, 0.0)), |g| ball(g, 22));
    let on = |a: f32, t: f32| { let (s, c) = t.sin_cos(); v3(0.147 * a.cos() * c, 0.045 + 0.1195 * s, 0.1925 * a.sin() * c) };
    g.mat(Mat::Leather, [0.24, 0.17, 0.08]);
    for t in [0.42f32, 0.92] {
        let ring: Vec<Vec3> = (0..28).map(|i| on(TAU * i as f32 / 28.0, t)).collect();
        g.sweep(&ngon(4, 0.0022, 0.0), &ring, Vec3::Y, true, false);
    }
    for k in 0..12 {
        let a = TAU * (k as f32 + 0.5) / 12.0;
        let line: Vec<Vec3> = (0..5).map(|i| on(a, 0.14 + 0.78 * i as f32 / 4.0 * if k % 2 == 0 { 1.0 } else { 0.36 })).collect();
        g.sweep(&ngon(4, 0.0020, 0.0), &line, Vec3::Y, false, false);
    }
}

/// Meshes sown about by the hundred.
#[derive(Clone, Copy, Debug)]
pub struct Sown {
    first: usize,
}
pub const LAWN: usize = 0;
pub const LONG: usize = 1;
pub const LAVENDER: usize = 2;
pub const DAISY: usize = 3;
pub const FOXGLOVE: usize = 4;
const SORTS: usize = 5;

pub fn sown(w: &mut World) -> Sown {
    let first = w.meshes.len();
    for near in [true, false] {
        let k = if near { 1.0 } else { 0.35 };
        let fat = if near { 1.0 } else { 2.4 };
        let n = |v: f32| (v * k) as usize;
        let rings = if near { 3 } else { 1 };
        w.meshes.push(tuft(61, n(34.0), if near { 2 } else { 1 }, 0.26, (0.030, 0.070), 0.0036 * fat, [0.105, 0.150, 0.043], [0.200, 0.290, 0.086], false));
        w.meshes.push(tuft(62, n(30.0), rings, 0.34, (0.20, 0.55), 0.0068 * fat, [0.085, 0.120, 0.034], [0.290, 0.345, 0.115], false));
        w.meshes.push(flowers(63, if near { 46 } else { 26 }, 0.30, (0.38, 0.60), near, Bloom::Spike([0.36, 0.25, 0.62])));
        w.meshes.push(flowers(64, n(12.0), 0.26, (0.045, 0.095), near, Bloom::Star([0.92, 0.90, 0.84])));
        w.meshes.push(flowers(65, if near { 9 } else { 8 }, 0.20, (0.80, 1.45), near, Bloom::Bells([0.66, 0.27, 0.50])));
    }
    Sown { first }
}

enum Bloom {
    Spike(Tint),
    Star(Tint),
    Bells(Tint),
}

fn flowers(seed: u64, n: usize, wide: f32, tall: (f32, f32), near: bool, sort: Bloom) -> Mesh {
    let mut g = Geo::new(Mat::Grass);
    let mut r = Rng::new(seed);
    for _ in 0..n {
        let (a, d) = (r.f() * TAU, wide * r.f().sqrt());
        let foot = v3(a.cos() * d, 0.0, a.sin() * d);
        let h = r.range(tall.0, tall.1);
        let lean = v3(a.cos(), 0.0, a.sin()) * d * 0.7 + v3(r.s(), 0.0, r.s()) * 0.05;
        let top = foot + lean + Vec3::Y * h;
        let side = v3(-a.sin(), 0.0, a.cos());
        g.sway = 0.0;
        g.tint = [0.13, 0.19, 0.07];
        let t = if near { 0.004 } else { 0.009 };
        let (p, q) = (g.vert(foot - side * t, Vec3::Y, Vec2::ZERO), g.vert(foot + side * t, Vec3::Y, Vec2::X));
        g.sway = 0.25;
        g.tint = [0.24, 0.31, 0.13];
        let m = g.vert(top, Vec3::Y, Vec2::Y);
        g.index3(p, q, m);
        let mut petal = |g: &mut Geo, c: Vec3, out: Vec3, l: f32, dye: Tint| {
            g.tint = shade(dye, r.range(0.8, 1.2));
            leaf(g, c, (out + Vec3::Y * 0.6).normalize(), out, l);
        };
        match sort {
            Bloom::Spike(dye) => {
                spindle(&mut g, foot.lerp(top, 0.60), foot.lerp(top, 1.03), if near { 0.0065 } else { 0.013 }, shade(dye, 0.80), dye);
                for i in 0..if near { 12 } else { 0 } {
                    let t = 0.61 + 0.40 * i as f32 / 12.0;
                    let b = i as f32 * 2.4;
                    petal(&mut g, foot.lerp(top, t), v3(b.cos(), 0.9, b.sin()).normalize(), mix(0.024, 0.015, i as f32 / 12.0), dye);
                }
            }
            Bloom::Star(dye) => {
                let k = if near { 7 } else { 3 };
                for i in 0..k {
                    let b = TAU * i as f32 / k as f32;
                    petal(&mut g, top, v3(b.cos(), 0.15, b.sin()).normalize(), if near { 0.020 } else { 0.034 }, dye);
                }
            }
            Bloom::Bells(dye) => {
                let green = [0.150, 0.215, 0.070];
                if !near {
                    // From there it is a spire, dark at the foot and pale at the tip.
                    spindle(&mut g, foot.lerp(top, 0.40), foot.lerp(top, 1.0), 0.036, shade(dye, 0.85), mix3(dye, green, 0.4));
                    continue;
                }
                // Broad leaves round the foot, and a stalk that is seen to be one.
                spindle(&mut g, foot, top, 0.0055, green, green);
                for i in 0..6 {
                    let b = i as f32 * 2.4 + a;
                    g.sway = 0.02;
                    petal(&mut g, foot + Vec3::Y * (0.01 + 0.035 * i as f32), v3(b.cos(), 0.42, b.sin()).normalize(), mix(0.26, 0.15, i as f32 / 6.0), green);
                }
                g.sway = 0.25;
                let k = 22;
                for i in 0..k {
                    let u = i as f32 / k as f32;
                    // Most of them on the side that gets the light.
                    let b = a + 1.25 * (i as f32 * 2.4).sin();
                    let from = foot.lerp(top, 0.42 + 0.58 * u);
                    let out = v3(b.cos(), mix(-0.80, 0.25, u), b.sin()).normalize();
                    let l = mix(0.052, 0.013, u.powf(1.2));
                    let dye = mix3(dye, [0.40, 0.44, 0.22], smooth(0.70, 1.0, u));
                    bell(&mut g, from, out, l, shade(dye, r.range(0.85, 1.15)));
                }
            }
        }
    }
    g.sway = 0.0;
    g.mesh
}

/// Between two dyes.
fn mix3(a: Tint, b: Tint, t: f32) -> Tint {
    std::array::from_fn(|i| mix(a[i], b[i], t))
}

/// Tapering to a point at both ends, thickest low down.
fn spindle(g: &mut Geo, a: Vec3, b: Vec3, r: f32, low: Tint, high: Tint) {
    let ring = |g: &mut Geo, t: f32, r: f32, dye: Tint| {
        g.tint = dye;
        [0, 1, 2].map(|k| {
            let q = TAU * k as f32 / 3.0;
            let d = v3(q.cos(), 0.0, q.sin());
            g.vert(a.lerp(b, t) + d * r, (d + Vec3::Y * 0.5).normalize(), Vec2::ZERO)
        })
    };
    let rings = [ring(g, 0.0, r * 0.5, low), ring(g, 0.28, r, low), ring(g, 1.0, r * 0.12, high)];
    for w in rings.windows(2) {
        for k in 0..3 {
            let j = (k + 1) % 3;
            g.index3(w[0][k], w[1][k], w[1][j]);
            g.index3(w[0][k], w[1][j], w[0][j]);
        }
    }
}

/// The flower of a foxglove, hanging out from `at`: `l` long, open at the end.
fn bell(g: &mut Geo, at: Vec3, out: Vec3, l: f32, dye: Tint) {
    let side = out.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = side.cross(out);
    let n = 5;
    let ring = |g: &mut Geo, t: f32, r: f32, dye: Tint| -> Vec<u32> {
        g.tint = dye;
        (0..n).map(|k| {
            let q = TAU * k as f32 / n as f32;
            let d = side * q.cos() + up * q.sin();
            g.vert(at + out * l * t + d * l * r, (d + Vec3::Y * 0.4).normalize(), Vec2::ZERO)
        }).collect()
    };
    let rings = [ring(g, 0.0, 0.10, shade(dye, 0.75)), ring(g, 0.45, 0.27, dye), ring(g, 1.0, 0.36, shade(dye, 1.25))];
    for w in rings.windows(2) {
        for k in 0..n {
            let j = (k + 1) % n;
            for (p, q, r) in [(w[0][k], w[1][k], w[1][j]), (w[0][k], w[1][j], w[0][j])] {
                // Both sides of it are drawn as it is.
                g.index3(p, q, r);
            }
        }
    }
}

/// What has been built on a piece of ground: how far each spot of it is from
/// paving, and from what stands on it.
struct Built {
    lo: Vec2,
    n: (usize, usize),
    far: Vec<[f32; 2]>,
}

impl Built {
    const STEP: f32 = 0.10;
    /// Nothing is looked for further off than this.
    const NEAR: f32 = 0.36;

    fn round(w: &World, area: usize, lo: Vec2, hi: Vec2, y: &dyn Fn(f32, f32) -> f32) -> Built {
        let n = ((hi - lo) / Built::STEP).ceil();
        let n = (n.x as usize + 1, n.y as usize + 1);
        let mut all = Built { lo, n, far: vec![[f32::MAX; 2]; n.0 * n.1] };
        let a = &w.areas[area];
        let mut of = |m: &Mesh, to: &Iso, k: f32| {
            for t in m.idx.chunks_exact(3) {
                let v = [t[0], t[1], t[2]].map(|i| &m.verts[i as usize]);
                // Not the ground itself, nor what grows out of it.
                if matches!(Mat::from_u32(v[0].mat & 0xff), Mat::Lawn | Mat::Grass | Mat::Earth | Mat::Ground) {
                    continue;
                }
                // The top of a wall, a hedge or a trunk has all of it underneath.
                let lid = matches!(Mat::from_u32(v[0].mat & 0xff), Mat::Hedge | Mat::Brick | Mat::Carved | Mat::Ashlar | Mat::Bark);
                all.put(v.map(|v| to.point(v.p() * k)), lid, y);
            }
        };
        of(&a.mesh, &Iso::ID, 1.0);
        for p in w.parts.iter().filter(|p| p.area == area && p.on.is_none() && !p.flies) {
            of(&w.meshes[p.mesh], &p.pose, 1.0);
        }
        for g in &a.groves {
            let Some([_, wood]) = g.wood else { continue };
            for (at, k, _) in g.inst.iter().filter(|i| i.0.p.x > lo.x - 3.0 && i.0.p.x < hi.x + 3.0 && i.0.p.z > lo.y - 3.0 && i.0.p.z < hi.y + 3.0) {
                of(&w.meshes[wood], at, *k);
            }
        }
        all
    }

    fn put(&mut self, t: [Vec3; 3], lid: bool, y: &dyn Fn(f32, f32) -> f32) {
        let (low, high) = (t[0].y.min(t[1].y).min(t[2].y), t[0].y.max(t[1].y).max(t[2].y));
        let q = t.map(|p| v2(p.x, p.z));
        let (a, b) = (q[0].min(q[1]).min(q[2]) - Built::NEAR, q[0].max(q[1]).max(q[2]) + Built::NEAR);
        let (a, b) = ((a - self.lo) / Built::STEP, (b - self.lo) / Built::STEP);
        if b.x < 0.0 || b.y < 0.0 || a.x > self.n.0 as f32 || a.y > self.n.1 as f32 {
            return;
        }
        let c = (t[0] + t[1] + t[2]) / 3.0;
        let ground = y(c.x, c.z);
        let over = low > ground + 0.70;
        if high < ground + 0.012 || over && (!lid || low > ground + 3.4) {
            return;
        }
        let tall = (high > ground + 0.04) as usize;
        let out = |p: Vec2, a: Vec2, b: Vec2| { let d = b - a; (a + d * ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0) - p).length_squared() };
        let turn = (q[1] - q[0]).perp_dot(q[2] - q[0]);
        for j in a.y.max(0.0) as usize..=(b.y as usize).min(self.n.1 - 1) {
            for i in a.x.max(0.0) as usize..=(b.x as usize).min(self.n.0 - 1) {
                let p = self.lo + v2(i as f32, j as f32) * Built::STEP;
                let side = |k: usize| (q[(k + 1) % 3] - q[k]).perp_dot(p - q[k]) * turn.signum() >= 0.0;
                let inside = turn.abs() > 1e-7 && side(0) && side(1) && side(2);
                if over && !inside {
                    continue;
                }
                let d = if inside { 0.0 } else { (0..3).map(|k| out(p, q[k], q[(k + 1) % 3])).fold(f32::MAX, f32::min).sqrt() };
                let f = &mut self.far[j * self.n.0 + i][tall];
                *f = f.min(d);
            }
        }
    }

    fn clear(&self, p: Vec2, flat: f32, tall: f32) -> bool {
        let q = ((p - self.lo) / Built::STEP).round();
        let f = self.far[(q.y as usize).min(self.n.1 - 1) * self.n.0 + (q.x as usize).min(self.n.0 - 1)];
        f[0] >= flat && f[1] >= tall
    }
}

impl Sown {
    /// Sow a sort over a rectangle, so many to a square metre.
    pub fn sow(&self, w: &mut World, area: usize, sort: usize, seed: u64, (lo, hi): (Vec2, Vec2), thick: f32, y: &dyn Fn(f32, f32) -> f32, clear: &dyn Fn(Vec2) -> bool) {
        let mut r = Rng::new(seed);
        let n = ((hi.x - lo.x) * (hi.y - lo.y) * thick) as usize;
        let built = Built::round(w, area, lo, hi, y);
        // How near its middle may come to paving, and to anything that stands up.
        let (flat, tall) = [(0.06, 0.20), (0.24, 0.16), (0.10, 0.24), (0.27, 0.30), (0.20, 0.24)][sort];
        let mut inst = vec![];
        for _ in 0..n {
            let p = v2(r.range(lo.x, hi.x), r.range(lo.y, hi.y));
            if clear(p) && built.clear(p, flat, tall) {
                inst.push([v3(p.x, y(p.x, p.y) - 0.005, p.y).extend(r.f() * TAU), Vec4::new(r.range(0.75, 1.25), r.s() * 0.06, r.s() * 0.06, r.range(0.8, 1.1))]);
            }
        }
        let (range, near) = [(26.0, 9.0), (46.0, 14.0), (42.0, 9.0), (24.0, 9.0), (46.0, 9.0)][sort];
        w.areas[area].scatter.push(Scatter { name: ["lawn", "long grass", "lavender", "daisies", "foxgloves"][sort], mesh: self.first + sort, inst, range, far: Some((self.first + SORTS + sort, near)), dense: false });
    }
}

pub const NUMBERS: [&str; 24] = ["XII", "I", "II", "III", "IIII", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII", "I", "II", "III", "IIII", "V", "VI", "VII", "VIII", "IX", "X", "XI"];

/// Height of a dial's plate above what it stands on.
pub const PLATE: f32 = 1.02;

/// A sundial on a stone baluster, with the night hours filled in, which is no
/// use to anybody. `p` is where it stands; its shadow is a part of its own.
pub fn sundial(w: &mut World, b: &mut AreaBuilder, area: usize, d: &'static str, hand: &'static str, p: Vec3, blade: bool) -> Vec3 {
    let top = p + Vec3::Y * PLATE;
    let q = Quat::from_rotation_y(NORTH);
    b.solid(&format!("dial {d}"), Support::Rests, |g| g.place(p, q, |g| {
        g.mat(Mat::Carved, COPING);
        if d == "night" {
            // His is a drum, and has cost more. (A light sent at a thin one from
            // the side comes to rest most of the way round it.)
            g.lathe(&[v2(0.40, 0.0), v2(0.40, 0.08), v2(0.375, 0.10), v2(0.35, 0.13), v2(0.345, 0.84), v2(0.37, 0.87), v2(0.37, 0.91), v2(0.41, 0.955), v2(0.43, 0.975), v2(0.43, 1.0), v2(0.0, 1.0)], 48);
            for k in 0..24 {
                let a = TAU * k as f32 / 24.0;
                let o = v3(a.cos(), 0.0, a.sin());
                g.bar(o * 0.345 + Vec3::Y * 0.16, o * 0.345 + Vec3::Y * 0.81, 0.021, 0.021, 7);
            }
        } else {
            g.lathe(&[v2(0.36, 0.0), v2(0.36, 0.10), v2(0.29, 0.13), v2(0.22, 0.17), v2(0.24, 0.23), v2(0.15, 0.29), v2(0.135, 0.36), v2(0.19, 0.50), v2(0.20, 0.60), v2(0.13, 0.76), v2(0.12, 0.82), v2(0.20, 0.87), v2(0.22, 0.91), v2(0.40, 0.955), v2(0.43, 0.975), v2(0.43, 1.0), v2(0.0, 1.0)], 40);
        }
        g.mat(Mat::Bronze, [0.62, 0.52, 0.34]);
        g.lathe(&[v2(0.40, 0.999), v2(0.40, 1.012), v2(0.394, PLATE), v2(0.0, PLATE)], 64);
        // Rings, and a line for every hour.
        g.mat(Mat::Bronze, [0.16, 0.14, 0.10]);
        for r in [0.375f32, 0.285] {
            let ring: Vec<Vec3> = (0..64).map(|i| { let a = TAU * i as f32 / 64.0; v3(a.cos() * r, PLATE + 0.0006, a.sin() * r) }).collect();
            for i in 0..64 {
                let (a, c) = (ring[i], ring[(i + 1) % 64]);
                let k = 1.0 - 0.004 / r;
                g.quad(c, a, (a * k).with_y(a.y), (c * k).with_y(c.y));
            }
        }
        for h in 0..48 {
            let o = round(h as f32 * 0.5);
            let o = v3(o.x, 0.0, o.y);
            let s = v3(-o.z, 0.0, o.x) * if h % 2 == 0 { 0.0016 } else { 0.0009 };
            let (a, c) = (o * if h % 2 == 0 { 0.11 } else { 0.262 } + Vec3::Y * (PLATE + 0.0006), o * 0.285 + Vec3::Y * (PLATE + 0.0006));
            g.quad(a - s, a + s, c + s, c - s);
        }
    }));
    for h in 0..24 {
        let o = round(h as f32);
        let face = Quat::from_rotation_y(NORTH - (h as f32 - 12.0) * PI / 12.0) * Quat::from_rotation_x(-PI * 0.5);
        let at = top + q * v3(o.x, 0.0, o.y) * 0.330 + Vec3::Y * 0.0008;
        let day = (5..=19).contains(&h);
        b.a.signs.push(Sign { text: NUMBERS[h], pose: Iso::new(at, face), w: 0.092, h: 0.075, size: if day { 0.044 } else { 0.034 }, ink: if day { [0.10, 0.09, 0.06] } else { [0.28, 0.24, 0.17] }, ..Default::default() });
    }
    if blade {
        b.solid(&format!("blade of {d}"), Support::Rests, |g| g.place(top, q, |g| gnomon(g)));
    }
    let mut s = Geo::default();
    s.mat(Mat::Ash, [0.030, 0.030, 0.034]);
    // What it throws, lying on the numbers. It points to twelve at midnight.
    let y = 0.0026;
    let edge = [v3(-0.007, y, 0.0), v3(-0.0085, y, 0.30), v3(0.0, y, 0.372), v3(0.0085, y, 0.30), v3(0.007, y, 0.0)];
    for k in 1..4 {
        s.tri(edge[0], edge[k], edge[k + 1]);
    }
    let k = part(w, hand, area, Iso::new(top, q), s.mesh, Motion::Step { axis: Vec3::Y, step: -PI / 12.0 }, Drive::Shadow(d), 1e6, Noise::None);
    w.parts[k].solid = false;
    top
}

/// The blade itself, standing on the plate with its slope to the north.
pub fn gnomon(g: &mut Geo) {
    g.mat(Mat::Bronze, [0.74, 0.60, 0.36]);
    let t = 0.0055;
    // Foot, heel, tip; a leaf cut out of the middle would be a nicety.
    let p = [v2(0.075, -0.004), v2(-0.115, -0.004), v2(-0.115, 0.185)];
    for s in [-1.0f32, 1.0] {
        let v = p.map(|p| v3(s * t, p.y, p.x));
        if s > 0.0 { g.tri(v[0], v[1], v[2]) } else { g.tri(v[2], v[1], v[0]) }
    }
    for i in 0..3 {
        let (a, b) = (p[i], p[(i + 1) % 3]);
        g.quad(v3(-t, a.y, a.x), v3(t, a.y, a.x), v3(t, b.y, b.x), v3(-t, b.y, b.x));
    }
    g.bevel(v3(-0.022, -0.004, -0.128), v3(0.022, 0.008, 0.086), 0.003);
}

/// A lantern to hang by its ring, which is the origin. The wick is at
/// `LANTERN`.
pub const LANTERN: Vec3 = Vec3::new(0.0, -0.285, 0.0);
pub fn lantern(g: &mut Geo) {
    g.mat(Mat::Iron, IRON);
    let ring: Vec<Vec3> = (0..14).map(|i| { let a = TAU * i as f32 / 14.0; v3(0.030 * a.cos(), -0.030 + 0.030 * a.sin(), 0.0) }).collect();
    g.sweep(&ngon(5, 0.004, 0.0), &ring, Vec3::Z, true, false);
    g.lathe(&[v2(0.0, -0.375), v2(0.090, -0.375), v2(0.092, -0.362), v2(0.078, -0.355), v2(0.0, -0.352)], 6);
    g.lathe(&[v2(0.0, -0.170), v2(0.080, -0.172), v2(0.098, -0.178), v2(0.095, -0.166), v2(0.052, -0.110), v2(0.030, -0.098), v2(0.030, -0.075), v2(0.040, -0.068), v2(0.0, -0.055)], 6);
    for k in 0..6 {
        let a = TAU * k as f32 / 6.0;
        let o = v3(a.cos(), 0.0, a.sin()) * 0.082;
        g.bar(o - Vec3::Y * 0.365, o - Vec3::Y * 0.168, 0.0045, 0.0045, 5);
    }
    g.mat(Mat::Wax, [0.86, 0.79, 0.62]);
    g.at(Vec3::Y * -0.354, |g| g.lathe(&[v2(0.0, 0.0), v2(0.017, 0.0), v2(0.016, 0.052), v2(0.0, 0.054)], 10));
    g.mat(Mat::Ash, [0.05; 3]);
    g.bar(v3(0.0, -0.302, 0.0), LANTERN, 0.0018, 0.0014, 4);
}

/// One leaf of a garden gate, hung at the origin and reaching along +x: boards
/// below, bars above.
pub fn gate_leaf(w: f32, h: f32, paint: Tint) -> Mesh {
    let mut g = Geo::new(Mat::Wood);
    g.mat(Mat::Wood, paint);
    let t = 0.032;
    for (a, c) in [(v2(0.0, 0.05), v2(0.11, h)), (v2(w - 0.11, 0.05), v2(w, h)), (v2(0.10, 0.05), v2(w - 0.10, 0.24)), (v2(0.10, h * 0.50), v2(w - 0.10, h * 0.50 + 0.12)), (v2(0.10, h - 0.13), v2(w - 0.10, h))] {
        g.bevel(v3(a.x, a.y, -t), v3(c.x, c.y, t), 0.006);
    }
    g.mat(Mat::Wood, shade(paint, 0.88));
    let n = ((w - 0.2) / 0.13).round() as usize;
    for k in 0..n {
        let (x0, x1) = (0.105 + (w - 0.21) * k as f32 / n as f32, 0.105 + (w - 0.21) * (k + 1) as f32 / n as f32);
        g.bevel(v3(x0 + 0.002, 0.23, -0.015), v3(x1 - 0.002, h * 0.50 + 0.01, 0.015), 0.004);
        g.bar(v3((x0 + x1) * 0.5, h * 0.50 + 0.10, 0.0), v3((x0 + x1) * 0.5, h - 0.11, 0.0), 0.015, 0.015, 7);
    }
    g.mat(Mat::Iron, IRON);
    for y in [0.32f32, h - 0.22] {
        for s in [-1.0f32, 1.0] {
            g.bevel(v3(-0.02, y - 0.025, s * t - 0.004), v3(w * 0.62, y + 0.025, s * t + 0.004), 0.002);
        }
    }
    crate::places::exchange::town::knob(&mut g, v3(w - 0.055, 1.05, t));
    g.place(v3(w - 0.055, 1.05, -t), Quat::from_rotation_y(PI), |g| crate::places::exchange::town::knob(g, Vec3::ZERO));
    g.mesh
}

/// A skep on a stand.
pub fn skep(g: &mut Geo) {
    g.mat(Mat::Wood, [0.46, 0.38, 0.28]);
    g.bevel(v3(-0.30, 0.42, -0.26), v3(0.30, 0.46, 0.28), 0.008);
    for (x, z) in [(-0.24f32, -0.20f32), (0.24, -0.20), (0.24, 0.20), (-0.24, 0.20)] {
        g.bar(v3(x * 1.1, 0.0, z * 1.1), v3(x, 0.43, z), 0.026, 0.024, 6);
    }
    g.mat(Mat::Bark, [0.74, 0.58, 0.32]);
    // Straw all the way through, under the coils of it.
    let body: Vec<Vec2> = (0..=8).map(|k| { let t = k as f32 / 8.0; v2(0.218 * (1.0 - t.powf(2.6)).max(0.0).sqrt(), 0.465 + 0.435 * t) }).collect();
    g.lathe(&body, 16);
    for k in 0..11 {
        let t = k as f32 / 10.0;
        let (y, r) = (0.48 + 0.42 * t, 0.225 * (1.0 - t.powf(2.6)).max(0.02).sqrt());
        let ring: Vec<Vec3> = (0..22).map(|i| { let a = TAU * i as f32 / 22.0; v3(r * a.cos(), y, r * a.sin()) }).collect();
        g.sweep(&ngon(6, 0.027, 0.0), &ring, Vec3::Y, true, false);
    }
    g.at(v3(0.0, 0.90, 0.0), |g| g.with(Affine3A::from_scale(Vec3::splat(0.045)), |g| ball(g, 8)));
    g.mat(Mat::Ash, [0.04, 0.03, 0.02]);
    g.at(v3(0.0, 0.485, 0.232), |g| g.with(Affine3A::from_scale(v3(0.050, 0.026, 0.022)), |g| ball(g, 8)));
}

/// What a dial says, as flags.
pub fn spans(w: &mut World, d: &'static str, s: &[(&'static str, f32, f32)]) {
    w.spans.extend(s.iter().map(|&(flag, from, to)| crate::dials::Span { dial: d, from, to, flag }));
}

/// A post with a bracket and a lantern, `up` from the ground, reaching `out`
/// along +x. Returns where the lantern's ring is.
pub fn bracket(g: &mut Geo, up: f32, out: f32) -> Vec3 {
    g.mat(Mat::Iron, IRON);
    g.lathe(&[v2(0.09, 0.0), v2(0.09, 0.05), v2(0.05, 0.10), v2(0.030, 0.16), v2(0.026, up + 0.10), v2(0.045, up + 0.13), v2(0.0, up + 0.19)], 10);
    let curl: Vec<Vec3> = (0..=10).map(|i| { let t = i as f32 / 10.0; v3(out * t, up - 0.30 * (1.0 - t).powi(2) + 0.06 * (PI * t).sin(), 0.0) }).collect();
    g.sweep(&ngon(6, 0.012, 0.0), &curl, Vec3::Z, false, true);
    v3(out, up - 0.008, 0.0)
}

pub fn gilt(g: &mut Geo) {
    g.mat(Mat::Gilt, BRASS);
}

impl Dial {
    /// Where to hold a light for this hour, so far from the middle.
    pub fn at(&self, hour: f32, far: f32) -> Vec3 {
        self.pose.p + self.way(hour) * far
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_hedge_is_leafy_all_round() {
        let mut h = Hedges::default();
        h.boxed(&mut Geo::default(), Vec3::ZERO, v3(1.1, 1.05, 1.1), 80);
        let (c, g, _) = &h.all[0];
        let mids: Vec<Vec3> = g.all.iter().map(|l| (l.foot() + l.tip()) * 0.5 + *c).collect();
        for (name, n) in [("+x", Vec3::X), ("-x", Vec3::NEG_X), ("+z", Vec3::Z), ("-z", Vec3::NEG_Z), ("+y", Vec3::Y)] {
            let far = v3(0.55, 0.525, 0.55).dot(n) + 0.55 - 0.025 * n.y;
            let k = mids.iter().filter(|p| p.dot(n) > far - 0.15).count();
            println!("{name}: {k} of {}", mids.len());
            assert!(k > 12, "only {k} sprigs on the {name} side");
        }
    }
}
