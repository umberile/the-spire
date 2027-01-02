//! The boat between High Water and the wood, the gate in the sea it goes
//! through, and what grows on the gate. Both ends of the crossing use it.

use super::hedge::Hedges;
use crate::geo::*;
use crate::level::*;
use crate::places::exchange::town::{boat, hull_at, IRON};
use crate::places::gothic::{shade, Tint};
use crate::places::props::BRASS;
use crate::places::vestibule::part;
use crate::rng::{mix, smooth, Rng};
use crate::world::World;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The gate on the wood's side of it, and where the boat comes to lie.
const SEAWARD: f32 = 52.0;
const BERTH: f32 = 20.15;

/// How far out from High Water's landing the gate is; how far it is from there
/// to this one; and how many seconds the whole of it takes. Both boats go the
/// whole way, so that they are one boat where they meet.
pub const OUT: f32 = 49.88;
pub const TRIP: f32 = OUT + SEAWARD - BERTH;
const TAKES: f32 = 31.0;
/// The way through the gate, whose `y` is the water.
pub const GATE: Hole = Hole { x: 0.0, w: 3.6, sill: -0.5, spring: 2.15, rise: 0.92 };
/// How far the boat's keel is under water, and its boards over the keel.
pub const DRAWS: f32 = 0.14;
const BOARDS: f32 = 0.205;
const LONG_OVER: f32 = 4.4;

/// One end of the crossing.
pub struct Shore {
    pub boat: &'static str,
    /// Where the boat lies when this place first has it, its bow along +z, and
    /// which way it goes from there.
    pub home: Iso,
    pub by: Vec3,
    /// How far along it is when it is here: 0 or 1.
    pub here: f32,
    /// The post it is tied to, and where on the post.
    pub post: Vec3,
    /// Where its bell hangs, and the way that faces.
    pub bell: Iso,
}

impl Shore {
    /// The boat as it lies here.
    fn berth(&self) -> Iso {
        Iso::new(self.home.p + self.by * self.here, self.home.q)
    }
}

/// What is dark and wet at the edge of it, on water at `y`: a line of points,
/// and how far out from each the shade goes.
pub fn shade_on_water(g: &mut Geo, y: f32, edge: &[(Vec3, Vec3)]) {
    // Dark at the edge and nothing by the end of it.
    const FADE: [(f32, u8); 4] = [(0.0, 80), (0.30, 125), (0.65, 205), (1.0, 255)];
    let first = g.mesh.idx.len();
    g.mat(Mat::Glow, [1.0; 3]);
    for k in FADE.windows(2) {
        for e in edge.windows(2) {
            let p = |e: &(Vec3, Vec3), t: f32| { let q = e.0 + e.1 * t; v3(q.x, y, q.z) };
            let from = g.mesh.verts.len();
            let q = [p(&e[0], k[0].0), p(&e[1], k[0].0), p(&e[1], k[1].0), p(&e[0], k[1].0)];
            g.quad(q[0], q[1], q[2], q[3]);
            for (i, v) in g.mesh.verts[from..].iter_mut().enumerate() {
                v.color[..3].fill(if i % 4 < 2 { k[0].1 } else { k[1].1 });
                v.mat |= OVERHEAD;
                v.normal = pack_n(Vec3::Y, 0.0);
            }
        }
    }
    // The right way up, whichever way round it was gone.
    let Mesh { verts, idx, .. } = &mut g.mesh;
    for t in idx[first..].chunks_exact_mut(3) {
        let p = |i: u32| Vec3::from(verts[i as usize].pos);
        if (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0])).y < 0.0 {
            t.swap(1, 2);
        }
    }
}

/// Wood is dark where the water has just been, and green where it always is.
/// Only what has been made so far is wetted.
pub fn wetted(g: &mut Geo, water: f32) {
    for v in &mut g.mesh.verts {
        let wet = smooth(water + 0.105, water + 0.045, v.pos[1]);
        for (c, k) in v.color.iter_mut().zip([0.30f32, 0.40, 0.34]) {
            *c = (*c as f32 * mix(1.0, k, wet)) as u8;
        }
    }
}

/// Half as wide as one can stand in it, so far from the middle.
fn beam(z: f32) -> f32 {
    let t = (z / LONG_OVER + 0.5).clamp(0.0, 1.0);
    0.748 * (1.0 - (2.0 * t - 1.0).abs().powf(2.5)).max(0.0).powf(0.58)
}

/// The boat, its bow along +z and its keel at 0, and the shade it lies in.
fn skiff() -> Mesh {
    let mut g = Geo::default();
    let turn = Quat::from_rotation_y(FRAC_PI_2);
    g.place(Vec3::ZERO, turn, |g| boat(g, LONG_OVER, [0.20, 0.36, 0.18]));
    wetted(&mut g, DRAWS);
    // Bottom boards, a hand above the water.
    g.mat(Mat::Wood, [0.50, 0.44, 0.33]);
    for k in 0..7 {
        let x = -0.60 + 0.20 * k as f32;
        let mut z = 0.0f32;
        while z < 2.05 && beam(z) * 0.80 > x.abs() + 0.07 {
            z += 0.04;
        }
        g.bevel(v3(x - 0.097, 0.175, -z * 0.97), v3(x + 0.097, BOARDS, z), 0.006);
    }
    // An oar, for the look of the thing.
    g.mat(Mat::Wood, [0.58, 0.47, 0.31]);
    let (a, c) = (v3(0.36, 0.455, -1.10), v3(0.26, 0.470, 1.36));
    g.bar(a, c, 0.022, 0.019, 9);
    g.place(c, Quat::from_rotation_arc(Vec3::Z, (c - a).normalize()), |g| g.bevel(v3(-0.075, -0.010, -0.05), v3(0.075, 0.010, 0.46), 0.008));
    // Where the hull stands in it, the sea has its dark in it.
    let skin = |t: f32, v: f32, s: f32| turn * hull_at(LONG_OVER, LONG_OVER * 0.17, LONG_OVER * 0.13, t, v, s).0;
    let mut rim: Vec<Vec3> = vec![];
    for (s, back) in [(1.0f32, false), (-1.0, true)] {
        for k in 1..40 {
            let t = if back { 40 - k } else { k } as f32 / 40.0;
            if let Some(v) = (1..=100).map(|v| v as f32 / 100.0).find(|v| skin(t, *v, s).y > DRAWS) {
                rim.push(skin(t, v, s));
            }
        }
    }
    rim.push(rim[0]);
    let n = rim.len() - 1;
    let edge: Vec<(Vec3, Vec3)> = (0..=n).map(|i| {
        let (a, p, c) = (rim[(i + n - 1) % n], rim[i], rim[(i + 1) % n]);
        let out = (c - a).with_y(0.0).cross(Vec3::Y).normalize_or(Vec3::X);
        (p, if out.dot(p.with_y(0.0)) < 0.0 { -out } else { out } * 0.34)
    }).collect();
    shade_on_water(&mut g, DRAWS + 0.004, &edge);
    g.mesh
}

/// Where one gets in: over the side at -x, amidships.
const GAP: f32 = 0.62;

/// The same to bump into. Nobody falls out of it: it has sides to it that
/// can't be seen, and one of them slides.
fn skiff_hull() -> Mesh {
    let mut g = Geo::new(Mat::Wood);
    let zs = [-1.86f32, -1.45, -GAP, GAP, 1.45, 1.86];
    let wide = |z: f32| (beam(z) * 0.86).max(0.20);
    for z in zs.windows(2) {
        let (a, b) = (wide(z[0]), wide(z[1]));
        // Counter-clockwise from above, where a prism's y is -z.
        g.prism(&[v2(-b, -z[1]), v2(b, -z[1]), v2(a, -z[0]), v2(-a, -z[0])], 0.02, BOARDS);
        for s in [-1.0f32, 1.0] {
            let tall = if s < 0.0 && z[0] == -GAP { 0.50 } else { 2.5 };
            let q = [v2(s * a, -z[0]), v2(s * b, -z[1]), v2(s * (b + 0.10), -z[1]), v2(s * (a + 0.10), -z[0])];
            let q = if s < 0.0 { [q[3], q[2], q[1], q[0]] } else { q };
            g.prism(&q, 0.02, tall);
        }
    }
    for s in [-1.0f32, 1.0] {
        g.boxy(v3(-0.36, 0.02, if s > 0.0 { 1.86 } else { -1.96 }), v3(0.36, 2.5, if s > 0.0 { 1.96 } else { -1.86 }));
    }
    for t in [0.28f32, 0.72] {
        let z = (t - 0.5) * LONG_OVER;
        let w = beam(z) * 0.86;
        g.boxy(v3(-w, BOARDS - 0.01, z - 0.13), v3(w, LONG_OVER * 0.088 + 0.04, z + 0.13));
    }
    g.mesh
}

/// A small bell on an iron arm, out along +z from the post it is on.
pub fn landing_bell(g: &mut Geo) {
    g.mat(Mat::Iron, IRON);
    g.bar(v3(0.0, 0.0, -0.05), v3(0.0, 0.03, 0.20), 0.011, 0.009, 7);
    g.bar(v3(0.0, -0.16, -0.05), v3(0.0, 0.02, 0.13), 0.008, 0.007, 6);
    g.mat(Mat::Gilt, shade(BRASS, 0.9));
    g.at(v3(0.0, -0.135, 0.185), |g| {
        g.lathe(&[v2(0.0, 0.155), v2(0.012, 0.155), v2(0.014, 0.130), v2(0.034, 0.122), v2(0.044, 0.095), v2(0.050, 0.045), v2(0.066, 0.008), v2(0.070, 0.0), v2(0.062, 0.0), v2(0.044, 0.045), v2(0.036, 0.095), v2(0.0, 0.108)], 20);
        g.bar(v3(0.0, 0.10, 0.0), v3(0.006, -0.012, 0.0), 0.004, 0.010, 7);
    });
    g.mat(Mat::Leather, [0.50, 0.40, 0.26]);
    g.bar(v3(0.006, -0.145, 0.185), v3(0.010, -0.36, 0.190), 0.005, 0.006, 5);
}

/// The boat as one end of the crossing has it, and everything that sends it.
pub fn ferry(w: &mut World, area: usize, s: &Shore) {
    let sea = s.here == 0.0;
    let (gone, tied, aboard, moves, away) = if sea {
        ("ferry:sea-gone", "ferry:sea-tied", "ferry:sea-aboard", "ferry:sea-moves", "ferry:sea-away")
    } else {
        ("ferry:wood-gone", "ferry:wood-tied", "ferry:wood-aboard", "ferry:wood-moves", "ferry:wood-away")
    };
    let m = w.meshes.len();
    let mut leaf = Geo::new(Mat::Wood);
    leaf.boxy(v3(-0.05, 0.52, -GAP), v3(0.05, 2.5, GAP));
    w.meshes.extend([skiff(), skiff_hull(), Mesh::default(), leaf.mesh]);
    let me = w.parts.len();
    w.parts.push(Part { on: None, id: s.boat, area, pose: s.home, mesh: m, hull: Some(m + 1), solid: true, motion: Motion::Climb { by: s.by, soft: 0.14 }, by: Drive::Flag("ferry"), speed: 1.0 / TAKES, noise: Noise::Wood, plumb: false, flies: false });
    // Shut from the first moment of it to the last.
    let side = s.home.point(v3(-beam(0.0) * 0.86 - 0.05, 0.0, -2.0 * GAP - 0.02));
    w.parts.push(Part { on: Some(me), id: if sea { "ferry-side-sea" } else { "ferry-side-wood" }, area, pose: Iso::new(side, s.home.q), mesh: m + 2, hull: Some(m + 3), solid: true, motion: Motion::Slide(s.home.q * v3(0.0, 0.0, 2.0 * GAP + 0.02)), by: Drive::Flag(moves), speed: 2.5, noise: Noise::None, plumb: false, flies: false });

    // A rope from the post to the bow, which lets go by itself.
    let mut g = Geo::default();
    g.mat(Mat::Bark, [0.46, 0.38, 0.26]);
    let to = s.berth().point(v3(-0.02, 0.60, 1.98));
    let line: Vec<Vec3> = (0..=16).map(|i| { let t = i as f32 / 16.0; s.post.lerp(to, t) - Vec3::Y * 0.30 * (t * (1.0 - t) * 4.0) }).collect();
    g.sweep(&ngon(6, 0.012, 0.0), &line, Vec3::Y, false, true);
    for k in 0..4 {
        let ring: Vec<Vec3> = (0..14).map(|i| { let t = TAU * i as f32 / 14.0; s.post + v3(0.093 * t.cos(), -0.05 + 0.024 * k as f32, 0.093 * t.sin()) }).collect();
        g.sweep(&ngon(5, 0.012, 0.0), &ring, Vec3::Y, true, false);
    }
    let under = Vec3::Y * -2.0;
    let (rest, slide, by) = if sea { (Vec3::ZERO, under, gone) } else { (under, -under, tied) };
    let rope = part(w, if sea { "painter-sea" } else { "painter-wood" }, area, Iso::new(rest, Quat::IDENTITY), g.mesh, Motion::Slide(slide), Drive::Flag(by), 1.1, Noise::None);
    w.parts[rope].solid = false;

    let rule = |flag, when: Vec<When>| Rule { flag, when, text: "", keeps: false };
    w.rules.extend([
        rule(moves, vec![When::Moves(s.boat)]),
        rule(tied, vec![When::At(s.boat, s.here)]),
        rule(away, vec![When::At(s.boat, 1.0 - s.here)]),
        rule(aboard, vec![When::Aboard(s.boat), When::Flag(tied)]),
        rule(gone, vec![When::Moves(s.boat)]),
        rule(gone, vec![When::Flag(away)]),
    ]);
    let berth = s.berth();
    let hand = berth.point(v3(0.30, 0.47, 0.55));
    let a = &mut w.areas[area];
    a.interacts.push(Interact::new(if sea { "to-the-greenwood" } else { "to-high-water" }, "Push off", Verb::Hail { flag: "ferry", note: 0.0 }, hand, 0.62, 2.6).after(aboard));
    a.interacts.push(Interact::new(if sea { "sea-bell" } else { "wood-bell" }, "Ring for the boat", Verb::Hail { flag: "ferry", note: 1480.0 }, s.bell.point(v3(0.0, -0.12, 0.185)), 0.20, 2.4).after(away));
}

/// What it stands on, where nobody will see it.
pub fn gate_bed(g: &mut Geo) {
    let e = GATE.w * 0.5 + 2.8;
    g.mat(Mat::Rubble, [0.36, 0.35, 0.29]);
    g.taper(&[v2(-e, -1.5), v2(e, -1.5), v2(e, 1.5), v2(-e, 1.5)], -3.4, -1.66, 0.8, Vec2::ZERO);
}

/// A gate standing in the sea with nothing on either side of it. `x` across,
/// and the water at 0.
pub fn water_gate(g: &mut Geo) {
    const STONE: Tint = [0.62, 0.60, 0.50];
    let (deep, half) = (-1.7f32, GATE.w * 0.5);
    g.mat(Mat::Ashlar, STONE);
    g.wall(-half - 1.45, half + 1.45, deep, 4.62, 0.72, &[GATE]);
    g.mat(Mat::Carved, shade(STONE, 1.10));
    for s in [0.0f32, PI] {
        g.place(Vec3::ZERO, Quat::from_rotation_y(s), |g| g.arch_trim(GATE, 0.36, &trim_section(-0.012, 0.26, 0.075), 26));
    }
    let top = GATE.spring + half * GATE.rise;
    for s in [1.0f32, -1.0] {
        // A key to it, on either face.
        g.taper(&[v2(-0.15, s * 0.36 - 0.10), v2(0.15, s * 0.36 - 0.10), v2(0.15, s * 0.36 + 0.10), v2(-0.15, s * 0.36 + 0.10)], top - 0.04, top + 0.42, 1.28, v2(0.0, s * 0.36));
        // Piers, with a plinth, a band and a cap.
        let c = v3(s * (half + 1.02), 0.0, 0.0);
        g.at(c, |g| {
            g.mat(Mat::Ashlar, shade(STONE, 0.97));
            g.boxy(v3(-0.52, deep, -0.56), v3(0.52, 4.95, 0.56));
            g.mat(Mat::Carved, shade(STONE, 1.08));
            for (y0, y1, o) in [(deep, 0.62f32, 0.10f32), (0.61, 0.70, 0.055), (3.02, 3.14, 0.055), (4.94, 5.06, 0.08), (5.05, 5.20, 0.17), (5.19, 5.27, 0.09)] {
                g.bevel(v3(-0.52 - o, y0, -0.56 - o), v3(0.52 + o, y1, 0.56 + o), 0.02);
            }
            // A stone pineapple, as on any gate that thinks something of itself.
            g.at(Vec3::Y * 5.26, |g| g.lathe(&[v2(0.30, 0.0), v2(0.28, 0.05), v2(0.14, 0.11), v2(0.13, 0.17), v2(0.24, 0.24), v2(0.33, 0.38), v2(0.355, 0.55), v2(0.33, 0.73), v2(0.25, 0.89), v2(0.13, 0.99), v2(0.10, 1.02), v2(0.0, 1.03)], 26));
            for k in 0..9 {
                let a = TAU * k as f32 / 9.0;
                let l = v3(a.cos(), 0.0, a.sin());
                g.bar(l * 0.05 + Vec3::Y * 6.25, l * 0.20 + Vec3::Y * 6.58, 0.050, 0.006, 5);
            }
            g.bar(Vec3::Y * 6.24, Vec3::Y * 6.68, 0.060, 0.006, 6);
        });
    }
    // A cornice between, and a coping with two falls.
    g.mat(Mat::Carved, shade(STONE, 1.08));
    let x = half + 0.40;
    g.bevel(v3(-x, 4.30, -0.42), v3(x, 4.40, 0.42), 0.015);
    g.bevel(v3(-x, 4.56, -0.50), v3(x, 4.70, 0.50), 0.02);
    g.loft(2, Vec3::Y, false, true, 4, |i| v3(if i == 0 { -x } else { x }, 0.0, 0.0), |_, k| [v2(-0.44, 4.69), v2(0.44, 4.69), v2(0.06, 5.00), v2(-0.06, 5.00)][k]);
    // Green as far up as it is always wet, and a dark line above.
    let deep = deep + 0.08;
    for (up, out, dye) in [(0.055f32, 0.012f32, [0.085f32, 0.110, 0.060]), (0.130, 0.006, shade(STONE, 0.42))] {
        g.mat(Mat::Carved, dye);
        for s in [-1.0f32, 1.0] {
            let c = s * (half + 1.02);
            g.boxy(v3(c - 0.62 - out, deep, -0.66 - out), v3(c + 0.62 + out, up, 0.66 + out));
            let (a, e) = (s * (half - out), s * (half + 0.42));
            g.boxy(v3(a.min(e), deep, -0.36 - out), v3(a.max(e), up, 0.36 + out));
        }
    }
}

/// The shade such a gate stands in.
pub fn gate_shade(g: &mut Geo, at: &Iso) {
    for s in [-1.0f32, 1.0] {
        let c = v3(s * (GATE.w * 0.5 + 1.02), 0.0, 0.0);
        let h = v2(0.632, 0.672);
        let ring: Vec<(Vec3, Vec3)> = [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)].into_iter().map(|(x, z)| (at.point(c + v3(x * h.x, 0.0, z * h.y)), at.dir(v3(x, 0.0, z)) * 0.42)).collect();
        shade_on_water(g, at.p.y + 0.004, &ring);
    }
}

/// Ivy, as high as it has got on either side.
pub fn ivy(y: &mut Hedges, at: &Iso, seed: u64) {
    let mut r = Rng::new(seed);
    for k in 0..5 {
        let s = if k % 2 == 0 { 1.0f32 } else { -1.0 };
        let (x, z) = (s * (GATE.w * 0.5 + r.range(0.62, 1.40)), 0.575);
        let top = [4.2f32, 2.9, 5.0, 3.8, 2.1][k];
        let bend = r.s() * 0.30;
        let line: Vec<Vec3> = (0..(top / 0.17) as usize).map(|i| { let t = i as f32 * 0.17 / top; at.point(v3(x + bend * (t * 5.0 + k as f32).sin() * t, 0.35 + top * t, z)) }).collect();
        y.trained(&line, at.dir(Vec3::Z), 0.17, 0.20, 5, 1, [0.100, 0.165, 0.045], seed + k as u64);
    }
}
