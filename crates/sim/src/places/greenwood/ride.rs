//! The way over from High Water: a boat that goes by itself, a gate standing in
//! the sea, a landing, and a ride through the wood to the porter's garden.
//!
//! The boat is two boats keeping step, one in either place, and whoever is in
//! it goes through the gate with it. High Water's end of it is made here too.

use super::green::{head, sitter, NECK};
use super::kit::*;
use super::trees::{self, Kinds};
use super::{dial, sky, FOUR, REST};
use crate::geo::*;
use crate::level::*;
use crate::places::exchange::town::{boat, hull_at, IRON, TIMBER};
use crate::places::gothic::{shade, Tint};
use crate::places::props::{self, BRASS};
use crate::places::vestibule::part;
use crate::rng::{mix, noise2, smooth, Rng};
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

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

// ---- The wood's end of it ----

/// The water, where the garden's paths are 0.
pub const WATER: f32 = -0.90;
/// The gate in it, and the landing: where the boards start and end.
const SEAWARD: f32 = 52.0;
const STAGE: (f32, f32) = (16.6, 21.4);
const DECK: f32 = WATER + 0.32;
const BOAT_X: f32 = -2.12;
/// Where the boat comes to lie.
const BERTH: f32 = 20.15;
/// The garden wall, and where the arch in it is.
const WALL: f32 = -38.0;
const WAY_X: f32 = -3.0;
const TALL: f32 = 3.3;
/// How far one may stray.
const STRAY: f32 = 11.5;
const LAMP: Vec2 = Vec2::new(2.6, -5.0);
const SNOW: f32 = 3.3;

/// Where the water's edge is, along here.
fn edge(x: f32) -> f32 {
    18.0 + 1.4 * (x * 0.11 + 0.6).sin() + 0.5 * (x * 0.31).sin() + 0.004 * x * x
}
/// The middle of the ride.
fn way_at(z: f32) -> f32 {
    -5.5 * smooth(17.0, -6.0, z) + (5.5 + WAY_X) * smooth(-11.0, -34.0, z)
}
fn lie_of(x: f32, z: f32) -> f32 {
    let d = edge(x) - z;
    if d < 0.0 {
        return WATER + (0.34 * d).max(-1.9);
    }
    let a = (x - way_at(z.min(17.0))).abs();
    let base = WATER + 0.90 * (1.0 - (-d / 7.0).exp());
    // Worn down between its banks by everybody who has ever come this way.
    let bank = smooth(2.4, 8.0, a) * smooth(1.5, 13.0, d) * mix(0.22, 1.0, smooth(WALL + 1.0, WALL + 10.0, z));
    let far = v2(x, z).length();
    base + bank * (0.95 + 0.75 * noise2(v2(x, z) * 0.13, 21)) + smooth(6.0, 16.0, a) * (1.5 * noise2(v2(x, z) * 0.045, 22) + 0.0009 * (far - 20.0).max(0.0).powi(2)) * smooth(0.0, 9.0, d)
}

/// The light here: the garden's own, with the sea under it.
fn light(h: f32) -> Env {
    Env { mist_base: WATER, water: 0.45, wind: 0.42, ..sky(h) }
}

pub fn build(w: &mut World, kinds: &Kinds, sown: &Sown) -> usize {
    let area = w.areas.len();
    let mut b = AreaBuilder::new("the-ride", "The Ride");
    b.a.open_sky = true;
    b.a.day = Some(("ride", light));
    b.a.env = light(FOUR);
    let mut d = dial("ride", area, v3(0.0, -4.0, 0.0), 0.0, "", REST);
    d.pace = 0.16;
    w.dials.push(d);

    b.solid("ground", Support::Shell, ground);
    let sea = b.ghost("open water", Support::Floats, |g| {
        g.mat(Mat::Glow, [1.0; 3]);
        let o = 900.0f32;
        g.quad(v3(-o, WATER, o), v3(o, WATER, o), v3(o, WATER, 8.0), v3(-o, WATER, 8.0));
        for v in &mut g.mesh.verts {
            v.mat |= OVERHEAD;
        }
    });
    sea.shadowless = true;
    sea.solid = true;
    b.solid("the ride", Support::Rests, worn);

    // The garden wall across the end of it, and the way in.
    b.solid("garden wall", Support::Shell, |g| {
        wall(g, v2(-62.0, WALL), v2(62.0, WALL), TALL, &[Hole { x: 62.0 + WAY_X, ..ARCH }]);
        surround(g, &Iso::yaw(v3(WAY_X, 0.0, WALL), 0.0), ARCH, THICK);
        path(g, v2(WAY_X - 1.25, WALL - 0.3), v2(WAY_X + 1.25, WALL + 2.4));
    });
    b.portal("porter", Iso::new(v3(WAY_X, 0.022, WALL), Quat::IDENTITY), ARCH);

    // The gate, from this side of it.
    let gate = Iso::yaw(v3(BOAT_X, WATER, SEAWARD), PI);
    b.solid("bed of the gate", Support::Shell, |g| g.place(gate.p, gate.q, gate_bed));
    b.solid("water gate", Support::Rests, |g| g.place(gate.p, gate.q, water_gate));
    b.portal("sea", gate, GATE);
    b.a.signs.push(Sign { text: "HIGH WATER", pose: Iso::new(gate.point(v3(0.0, 4.48, 0.372)), gate.q), w: 2.6, h: 0.16, size: 0.115, ink: [0.16, 0.14, 0.10], ..Default::default() });
    landing(&mut b, &gate);
    lamp_post(&mut b, w, area);
    let mut yews = Hedges::default();
    let mut later = angler(w, &mut b, area, &mut yews);
    ivy(&mut yews, &gate, 900);
    left_there(&mut b);

    let bed = |p: Vec2| {
        let a = (p.x - way_at(p.y.min(17.0))).abs();
        p.y < edge(p.x) - 2.6
            && (p.y > WALL + 2.6 || p.y < WALL - 3.2)
            && !(p.y > WALL - 3.0 && a < 3.7 + 0.8 * noise2(p * 0.3, 4))
            && p.distance(LAMP) > 3.2
            && !(p.y > 9.0 && p.x > -9.0 && p.x < 9.0)
            // Nothing between it and whoever is getting off the boat.
            && !(p.y > LAMP.y - 6.0 && (p.x - mix(LAMP.x, 0.0, (p.y - LAMP.y) / 24.0)).abs() < 2.6)
    };
    let trees = trees::stand(3300, 165, 98.0, &lie_of, &bed);
    b.solid("trunks", Support::Rests, |g| trees::trunks(g, &trees, |p| (p.x - way_at(p.y)).abs() < STRAY + 2.0 && p.y > WALL && p.y < 19.0));

    b.a.beyond = vec![(v3(-300.0, -60.0, -300.0), v3(300.0, WATER + 0.06, 300.0))];
    let mut z = WALL;
    while z < 20.0 {
        let c = way_at((z + 1.5).min(17.0));
        b.a.beyond.push((v3(-300.0, -60.0, z), v3(c - STRAY, 60.0, z + 3.0)));
        b.a.beyond.push((v3(c + STRAY, -60.0, z), v3(300.0, 60.0, z + 3.0)));
        z += 3.0;
    }
    b.a.turned = "You go a little way in among the trees, and come out of them again where you went in.";
    b.a.triggers.push(Trigger { id: "greenwood-landing", center: v3(0.0, 0.6, 18.4), half: v3(1.4, 1.6, 2.8), text: "Warm boards, and hay somewhere. It is about four in the afternoon.", checkpoint: true });
    b.a.triggers.push(Trigger { id: "up-the-ride", center: v3(way_at(7.0), 0.8, 7.0), half: v3(9.0, 3.0, 1.5), text: "", checkpoint: false });
    b.a.spawn = Iso::yaw(v3(0.0, DECK + 0.01, 18.6), 0.0);
    b.a.floor = WATER - 30.0;
    w.areas.push(b.finish());
    for (y, on) in later.drain(..) {
        y.plant_on(w, area, on);
    }
    yews.plant(w, area);
    kinds.plant_all(w, area, &trees);

    ferry(w, area, &Shore {
        boat: "boat-wood",
        home: Iso::yaw(v3(BOAT_X, WATER - DRAWS, BERTH + TRIP), PI),
        by: Vec3::NEG_Z * TRIP,
        here: 1.0,
        post: v3(-1.05, DECK + 0.55, STAGE.0 + 0.55),
        bell: Iso::yaw(v3(1.05, DECK + 1.24, STAGE.1 - 0.10), -FRAC_PI_2 - 0.5),
    });

    // What grows.
    let on_stage = |p: Vec2| p.y > STAGE.0 - 0.1 && p.x.abs() < 1.35;
    let off = |p: Vec2| (p.x - way_at(p.y.min(17.0))).abs();
    let dry = |p: Vec2| p.y < edge(p.x) - 0.7 && p.y > WALL + 0.4 && !on_stage(p) && p.distance(LAMP) > SNOW - 0.5;
    let all = (v2(-24.0, WALL), v2(20.0, 20.0));
    sown.sow(w, area, LAWN, 3301, all, 9.0, &lie_of, &|p| dry(p) && off(p) > 0.95 + 0.4 * noise2(p * 0.8, 6) && off(p) < 6.5);
    // Up to the edge of the path, and a little over it.
    sown.sow(w, area, LAWN, 3306, (v2(-10.0, WALL + 2.6), v2(4.0, 17.0)), 26.0, &lie_of, &|p| dry(p) && off(p) > 0.86 + 0.25 * noise2(p * 1.1, 6) && off(p) < 1.9);
    sown.sow(w, area, LONG, 3302, all, 3.0, &lie_of, &|p| dry(p) && off(p) > 2.1 + noise2(p * 0.5, 7));
    sown.sow(w, area, DAISY, 3303, all, 0.7, &lie_of, &|p| dry(p) && off(p) > 1.4 && off(p) < 5.0);
    sown.sow(w, area, FOXGLOVE, 3304, all, 0.40, &lie_of, &|p| dry(p) && off(p) > 3.4 && noise2(p * 0.16, 9) > 0.05);
    // Reeds, standing in it.
    let reeds = |p: Vec2| { let d = p.y - edge(p.x); d > -0.9 && d < 1.5 && !(p.x > -3.6 && p.x < 1.5) && (p.x - 4.4).abs() > 0.9 && noise2(p * 0.35, 12) > -0.12 };
    sown.sow(w, area, LONG, 3305, (v2(-40.0, 12.0), v2(40.0, 27.0)), 6.0, &|x, z| lie_of(x, z).max(WATER - 0.15), &reeds);
    area
}

fn ground(g: &mut Geo) {
    let lines = |lo: f32, a: f32, b: f32, hi: f32| {
        let mut v = vec![];
        let mut x = a;
        while x < b { v.push(x); x += 0.8; }
        let mut s = 0.8;
        while x < hi { v.push(x); s *= 1.22; x += s; }
        v.push(hi);
        let (mut x, mut s) = (a, 0.8);
        while x > lo { s *= 1.22; x -= s; v.push(x.max(lo)); }
        v.sort_by(f32::total_cmp);
        v
    };
    let (xs, zs) = (lines(-120.0, -18.0, 14.0, 120.0), lines(-120.0, -38.0, 25.0, 34.0));
    g.mat(Mat::Lawn, [1.0; 3]);
    let mut corner = |x: f32, z: f32| {
        let e = 0.3;
        let n = v3(lie_of(x - e, z) - lie_of(x + e, z), 2.0 * e, lie_of(x, z - e) - lie_of(x, z + e)).normalize();
        let up = lie_of(x, z) - WATER;
        // Wet sand, dry sand, and then grass.
        let green = Vec3::from(shade(TURF, 0.92 + 0.20 * noise2(v2(x, z) * 0.2, 31)));
        let sand = v3(0.52, 0.44, 0.29);
        let dry = smooth(0.10, 0.34, up + 0.10 * noise2(v2(x, z) * 0.9, 30));
        let c = (sand * mix(0.42, 1.0, smooth(0.0, 0.10, up))).lerp(green, dry);
        g.tint = c.into();
        g.vert(v3(x, lie_of(x, z), z), n, v2(x, z))
    };
    let at: Vec<Vec<u32>> = xs.iter().map(|x| zs.iter().map(|z| corner(*x, *z)).collect()).collect();
    for i in 1..xs.len() {
        for j in 1..zs.len() {
            let q = [at[i - 1][j], at[i][j], at[i][j - 1], at[i - 1][j - 1]];
            g.index3(q[0], q[1], q[2]);
            g.index3(q[0], q[2], q[3]);
        }
    }
}

/// The path up the middle of it, in two ruts, going off into the grass.
fn worn(g: &mut Geo) {
    let (z0, z1) = (STAGE.0 + 0.5, WALL + 2.35);
    let (n, m) = (210usize, 24usize);
    g.mat(Mat::Lawn, [1.0; 3]);
    let at = |i: usize, j: usize| {
        let z = mix(z0, z1, i as f32 / n as f32);
        let s = j as f32 / m as f32 * 2.0 - 1.0;
        let half = 1.62;
        let x = way_at(z) + s * half;
        // Under the grass at the edges, and lower where the wheels go.
        let rut = (1.0 - ((s.abs() - 0.36) / 0.15).powi(2)).max(0.0);
        // How far in from the edge of what is worn, which wanders.
        let bare = 0.70 + 0.11 * noise2(v2(z * 0.6, s.signum() * 3.0), 8) + 0.07 * noise2(v2(z * 2.3, s.signum() * 5.0), 9);
        let worn = smooth(bare + 0.10, bare - 0.10, s.abs());
        (v3(x, lie_of(x, z) + 0.030 - 0.075 * s.abs().powi(8) - 0.020 * rut, z), worn, s, rut)
    };
    let mut row: Vec<Vec<u32>> = vec![];
    for i in 0..=n {
        row.push((0..=m).map(|j| {
            let (p, worn, s, rut) = at(i, j);
            let dust = v3(0.50, 0.40, 0.265) * (0.90 + 0.22 * noise2(v2(p.x, p.z) * 0.8, 33));
            // A strip of grass has kept hold up the middle.
            let mid = smooth(0.17, 0.04, s.abs()) * smooth(-0.35, 0.25, noise2(v2(p.x * 0.5, p.z) * 0.45, 34));
            let c = (dust * mix(1.0, 0.78, rut)).lerp(Vec3::from(shade(TURF, 0.95)), (mid * 0.80).max(1.0 - worn));
            g.tint = c.into();
            g.vert(p, Vec3::Y, v2(p.x, p.z))
        }).collect());
    }
    for i in 1..=n {
        for j in 1..=m {
            let q = [row[i - 1][j - 1], row[i - 1][j], row[i][j], row[i][j - 1]];
            g.index3(q[0], q[1], q[2]);
            g.index3(q[0], q[2], q[3]);
        }
    }
}

/// Boards on posts, a notice, somewhere to sit and wait, and the book.
fn landing(b: &mut AreaBuilder, gate: &Iso) {
    b.solid("landing", Support::Rests, |g| {
        let (z0, z1) = STAGE;
        let n = ((z1 - z0) / 0.235).round() as usize;
        for k in 0..n {
            let z = z0 + (z1 - z0) * k as f32 / n as f32;
            g.mat(Mat::Wood, shade([0.50, 0.45, 0.37], 0.90 + 0.06 * ((k * 7) % 4) as f32));
            g.bevel(v3(-1.15, DECK - 0.06, z + 0.006), v3(1.15, DECK, z + (z1 - z0) / n as f32 - 0.006), 0.008);
        }
        g.mat(Mat::Wood, TIMBER);
        for x in [-1.05f32, 1.05] {
            g.bevel(v3(x - 0.06, DECK - 0.20, z0), v3(x + 0.06, DECK - 0.055, z1), 0.01);
            for (k, z) in [z0 + 0.55, (z0 + z1) * 0.5, z1 - 0.10].into_iter().enumerate() {
                let up = if k == 1 { -0.02 } else if x > 0.0 && k == 2 { 1.36 } else { 0.75 };
                g.bar(v3(x, lie_of(x, z) - 0.8, z), v3(x, DECK + up, z), 0.085, 0.080, 9);
                g.mat(Mat::Wood, [0.075, 0.095, 0.055]);
                g.bar(v3(x, WATER - 0.40, z), v3(x, WATER + 0.045, z), 0.093, 0.089, 9);
                g.mat(Mat::Wood, shade(TIMBER, 0.45));
                g.bar(v3(x, WATER + 0.03, z), v3(x, WATER + 0.105, z), 0.087, 0.0845, 9);
                g.mat(Mat::Wood, TIMBER);
            }
        }
    });
    b.ghost("water in the shade", Support::Floats, |g| {
        for x in [-1.05f32, 1.05] {
            for z in [(STAGE.0 + STAGE.1) * 0.5, STAGE.1 - 0.10] {
                let ring: Vec<(Vec3, Vec3)> = (0..=14).map(|i| { let (s, c) = (TAU * i as f32 / 14.0).sin_cos(); (v3(x + 0.085 * c, 0.0, z + 0.085 * s), v3(c, 0.0, s) * 0.15) }).collect();
                shade_on_water(g, WATER + 0.004, &ring);
            }
        }
        gate_shade(g, gate);
        // And all along the edge of the land.
        let along: Vec<(Vec3, Vec3)> = (0..=160).map(|i| { let x = -40.0 + 0.5 * i as f32; (v3(x, 0.0, edge(x) - 0.32), Vec3::Z * 1.05) }).collect();
        shade_on_water(g, WATER + 0.003, &along);
    })
    .shadowless = true;
    let bell = Iso::yaw(v3(1.05, DECK + 1.24, STAGE.1 - 0.10), -FRAC_PI_2 - 0.5);
    b.solid("landing bell", Support::Fixed, |g| g.place(bell.point(Vec3::Z * 0.085), bell.q, landing_bell));

    // Facing whoever comes off the boat.
    let at = v3(2.05, lie_of(2.05, 15.6), 15.6);
    let board = Iso::yaw(at + Vec3::Y * 1.46, 0.30);
    b.solid("notice", Support::Rests, |g| {
        g.mat(Mat::Wood, TIMBER);
        for x in [-0.50f32, 0.50] {
            let foot = board.point(v3(x, -1.46, -0.035));
            g.bar(foot - Vec3::Y * 0.4, foot + Vec3::Y * 1.98, 0.042, 0.038, 8);
        }
        g.place(board.p, board.q, |g| {
            g.mat(Mat::Wood, [0.78, 0.73, 0.58]);
            g.bevel(v3(-0.62, -0.40, 0.0), v3(0.62, 0.40, 0.032), 0.008);
            // A small roof to it.
            g.mat(Mat::Wood, shade(TIMBER, 0.8));
            for s in [-1.0f32, 1.0] {
                g.place(v3(0.0, 0.60, 0.01), Quat::from_rotation_x(s * 0.62), |g| g.bevel(v3(-0.76, -0.018, if s > 0.0 { 0.0 } else { -0.25 }), v3(0.76, 0.012, if s > 0.0 { 0.25 } else { 0.0 }), 0.006));
            }
        });
    });
    b.a.signs.push(Sign { text: "GREENWOOD LANDING\n\nIt is four o'clock.\nPlease set your watch,\nand then leave it alone.", pose: Iso::new(board.point(v3(0.0, 0.0, 0.0326)), board.q), w: 1.16, h: 0.72, size: 0.088, ink: [0.08, 0.13, 0.08], ..Default::default() });

    let seat = v3(-2.5, lie_of(-2.5, 14.4), 14.4);
    let q = Quat::from_rotation_y(0.18);
    b.solid("waiting bench", Support::Rests, |g| g.place(seat, q, |g| {
        g.mat(Mat::Wood, [0.52, 0.46, 0.37]);
        for x in [-0.6f32, 0.6] {
            g.bevel(v3(x - 0.04, -0.15, -0.20), v3(x + 0.04, 0.42, 0.20), 0.008);
        }
        for z in [-0.195f32, -0.063, 0.069] {
            g.bevel(v3(-0.80, 0.418, z), v3(0.80, 0.46, z + 0.133), 0.008);
        }
    }));
    let book = seat + q * v3(0.22, 0.461, 0.0);
    b.solid("ferry book", Support::Rests, |g| g.place(book, q * Quat::from_rotation_y(-0.15), |g| props::open_book(g, 0.34, [0.14, 0.19, 0.24], 13)));
    b.interact(Interact::new("ferry-book", "Read the ferry book", Verb::Read("ferry-book"), book + Vec3::Y * 0.04, 0.24, 2.3));
}

/// Among the trees, alight, with winter round the foot of it and nowhere else.
fn lamp_post(b: &mut AreaBuilder, w: &mut World, area: usize) {
    let foot = v3(LAMP.x, lie_of(LAMP.x, LAMP.y), LAMP.y);
    // How deep it lies. It thins to nothing between the blades and goes on
    // down, so that where it stops is up to the ground.
    let deep = |x: f32, z: f32| {
        let p = v2(x, z);
        let rim = SNOW + 0.75 * noise2(p * 0.55, 40) + 0.30 * noise2(p * 1.9, 41);
        let t = (rim - p.distance(LAMP)) / 1.5;
        let bed = 0.17 * smooth(0.0, 1.0, t) + 0.05 * t.clamp(-1.0, 0.2);
        bed + smooth(1.0, 0.0, t.abs()) * (0.022 * noise2(p * 4.6, 42) + 0.012 * noise2(p * 11.0, 43)) + 0.02 * noise2(p * 1.3, 44) * smooth(0.2, 1.0, t)
    };
    let top = |x: f32, z: f32| lie_of(x, z) + deep(x, z).max(-0.06);
    b.solid("a little snow", Support::Shell, |g| {
        g.mat(Mat::Wax, [0.86, 0.90, 0.97]);
        let n = 72;
        let at = |i: usize| (i as f32 / n as f32 * 2.0 - 1.0) * (SNOW + 1.5);
        g.sheet(n, n, |i, j| {
            let (x, z) = (LAMP.x + at(j), LAMP.y - at(i));
            let e = 0.10;
            let k = v3(top(x - e, z) - top(x + e, z), 2.0 * e, top(x, z - e) - top(x, z + e)).normalize();
            (v3(x, top(x, z), z), k, v2(x, z))
        });
    });
    b.solid("lamp-post", Support::Rests, |g| {
        g.at(foot, super::well::gas_lamp);
        g.mat(Mat::Wax, [0.86, 0.90, 0.97]);
        // Lying on the bar of it, and on its hat.
        g.at(foot + Vec3::Y * 2.79, |g| g.with(Affine3A::from_scale(v3(0.20, 0.016, 0.022)), |g| crate::places::figures::ball(g, 10)));
        g.place(foot, Quat::from_rotation_y(TAU / 8.0), |g| g.lathe(&[v2(0.235, 3.535), v2(0.215, 3.575), v2(0.155, 3.660), v2(0.070, 3.725), v2(0.050, 3.735)], 4));
        // A parcel in brown paper, dropped.
        let p = v3(LAMP.x - 0.95, 0.0, LAMP.y + 1.05);
        g.place(v3(p.x, top(p.x, p.z) + 0.045, p.z), Quat::from_rotation_y(0.7) * Quat::from_rotation_x(0.10), |g| {
            g.mat(Mat::Paper, [0.52, 0.37, 0.22]);
            g.bevel(v3(-0.16, -0.07, -0.11), v3(0.16, 0.07, 0.11), 0.012);
            g.mat(Mat::Cloth, [0.78, 0.72, 0.60]);
            g.boxy(v3(-0.004, -0.072, -0.112), v3(0.004, 0.0725, 0.112));
            g.boxy(v3(-0.162, -0.072, -0.004), v3(0.162, 0.0725, 0.004));
        });
        // Prints, two and two, going off to where there is no snow to show them.
        g.mat(Mat::Wax, [0.36, 0.42, 0.56]);
        for k in 0..9 {
            let t = k as f32 * 0.36;
            let s = if k % 2 == 0 { 1.0f32 } else { -1.0 };
            let c = LAMP + v2(0.55 + t * 0.80, -0.35 - t * 0.52);
            let c = c + v2(0.52, 0.80) * 0.09 * s;
            if deep(c.x, c.y) < 0.05 {
                break;
            }
            for e in [-0.022f32, 0.022] {
                let q = c + v2(0.52, 0.80) * e;
                g.at(v3(q.x, top(q.x, q.y) + 0.002, q.y), |g| g.with(Affine3A::from_scale_rotation_translation(v3(0.045, 0.004, 0.018), Quat::from_rotation_y(0.58), Vec3::ZERO), |g| crate::places::figures::ball(g, 8)));
            }
        }
    });
    let light = foot + Vec3::Y * 3.27;
    w.wicks.push(WickDef { id: "wood-lamp".into(), area, pos: light, body: None, part: None, fuel: Fuel::Vigil, lit: true, shadow: false, mesh: None });
    b.interact(Interact::new("wood-lamp-post", "Look at the lamp-post", Verb::Listen(&[
        "An iron lamp-post, alight, in the middle of a wood. There is snow on it, and round it, and nowhere else.",
        "Somebody has been standing under it. The prints are small and cloven and go off in a hurry, and there is a parcel they did not come back for.",
    ]), foot + v3(-0.10, 1.35, 0.10), 0.55, 3.4));
}

/// Sitting on the bank with a rod out, since four o'clock.
fn angler(w: &mut World, b: &mut AreaBuilder, area: usize, yews: &mut Hedges) -> Vec<(Hedges, Option<usize>)> {
    let (x, z) = (4.4f32, edge(4.4) - 0.95);
    let at = Iso::yaw(v3(x, lie_of(x, z + 0.3), z), 0.10);
    b.solid("angler", Support::Rests, |g| {
        g.place(at.p, at.q, |g| {
            g.mat(Mat::Wood, [0.44, 0.36, 0.26]);
            for k in 0..3 {
                g.bevel(v3(-0.26, 0.145 * k as f32 - 0.10, -0.19), v3(0.26, 0.145 * k as f32 + 0.140 - if k == 2 { 0.0 } else { 0.105 }, 0.19), 0.005);
            }
            g.boxy(v3(-0.245, -0.2, -0.175), v3(0.245, 0.425, 0.175));
        });
        sitter(yews, g, &at, 91);
    });
    let tip = at.point(v3(-0.25, 2.05, 3.05));
    let float = v3(tip.x - 0.10, WATER + 0.012, tip.z + 0.25);
    b.ghost("rod and line", Support::Hangs, |g| {
        let (a, c) = (at.point(v3(0.215, 0.795, 0.27)), at.point(v3(-0.16, 1.62, 2.1)));
        g.mat(Mat::Wood, [0.62, 0.46, 0.24]);
        g.bar(a, a.lerp(c, 0.5), 0.015, 0.011, 7);
        g.bar(a.lerp(c, 0.5), c, 0.0095, 0.007, 6);
        g.bar(c, tip, 0.006, 0.003, 5);
        g.mat(Mat::Cloth, [0.70, 0.70, 0.66]);
        g.bar(tip, float + Vec3::Y * 0.05, 0.0018, 0.0018, 4);
        g.mat(Mat::Wax, [0.72, 0.10, 0.07]);
        g.at(float, |g| g.lathe(&[v2(0.0, -0.05), v2(0.020, -0.02), v2(0.024, 0.005), v2(0.014, 0.030), v2(0.004, 0.045), v2(0.003, 0.075), v2(0.0, 0.076)], 12));
    });
    let mut y = Hedges::default();
    let mut g = Geo::default();
    head(&mut y, &mut g, 2, 93);
    let me = part(w, "angler-head", area, Iso::new(at.point(NECK), at.q), g.mesh, Motion::Turn { axis: Vec3::Y, angle: 2.05 }, Drive::Flag("angler-looked"), 60.0, Noise::None);
    w.parts[me].solid = false;
    w.rules.push(Rule { flag: "angler-looked", when: vec![When::Flag("up-the-ride"), When::Unseen("angler-head")], text: "", keeps: true });
    b.interact(Interact::new("angler", "Look at the angler", Verb::Listen(&[
        "Somebody has gone fishing, and a hedge has grown over them, and somebody else keeps it clipped. The float has not moved in nine hundred years.",
        "You look at the float for a while. It is catching.",
    ]), at.point(v3(0.0, 0.95, 0.0)), 0.55, 2.8));
    vec![(y, Some(me))]
}

/// On the other side of the boards, on a flat stone.
fn left_there(b: &mut AreaBuilder) {
    let (x, z) = (-4.9f32, edge(-4.9) - 1.9);
    let at = Iso::yaw(v3(x, lie_of(x, z), z), 0.5);
    b.solid("flat stone", Support::Rests, |g| g.place(at.p, at.q, |g| {
        g.mat(Mat::Carved, [0.52, 0.51, 0.46]);
        // Worn to a shallow seat, and no rounder than it has to be.
        g.with(Affine3A::from_scale(v3(1.18, 1.0, 0.86)), |g| g.lathe(&[v2(0.0, -0.2), v2(0.56, -0.2), v2(0.58, 0.02), v2(0.555, 0.09), v2(0.50, 0.145), v2(0.42, 0.172), v2(0.30, 0.182), v2(0.0, 0.180)], 30));
    }));
    b.solid("lacquer box", Support::Rests, |g| g.place(at.point(Vec3::Y * 0.181), at.q, |g| {
        let (l, d) = (0.170f32, 0.125);
        g.mat(Mat::Wax, [0.020, 0.016, 0.018]);
        g.bevel(v3(-l, 0.012, -d), v3(l, 0.135, d), 0.014);
        g.bevel(v3(-l + 0.02, 0.0, -d + 0.02), v3(l - 0.02, 0.02, d - 0.02), 0.004);
        g.bevel(v3(-l - 0.006, 0.118, -d - 0.006), v3(l + 0.006, 0.172, d + 0.006), 0.016);
        // Waves along the foot of it, in gold, and a small sun.
        g.mat(Mat::Gilt, shade(BRASS, 1.05));
        for s in [0.0f32, PI] {
            g.place(Vec3::ZERO, Quat::from_rotation_y(s), |g| {
                for k in 0..7 {
                    let c = v3(-0.132 + 0.044 * k as f32, 0.034, d + 0.0005);
                    for r in [0.020f32, 0.012] {
                        let arc: Vec<Vec3> = (0..=8).map(|i| { let a = PI * i as f32 / 8.0; c + v3(r * a.cos(), r * a.sin(), 0.0) }).collect();
                        g.sweep(&ngon(4, 0.0014, 0.0), &arc, Vec3::Z, false, false);
                    }
                }
            });
        }
        g.at(v3(0.090, 0.1722, -0.045), |g| g.lathe(&[v2(0.028, 0.0), v2(0.0, 0.0012)], 24));
        // Red cord both ways, and a knot nobody has tried.
        g.mat(Mat::Cloth, [0.62, 0.055, 0.045]);
        for q in [0.0f32, FRAC_PI_2] {
            let (h, e) = if q == 0.0 { (l + 0.011, d) } else { (d + 0.011, l) };
            let _ = e;
            g.place(Vec3::ZERO, Quat::from_rotation_y(q), |g| {
                g.sweep(&ngon(6, 0.0055, 0.0), &[v3(-h, 0.006, 0.0), v3(-h, 0.172, 0.0), v3(-h + 0.012, 0.177, 0.0), v3(h - 0.012, 0.177, 0.0), v3(h, 0.172, 0.0), v3(h, 0.006, 0.0)], Vec3::Z, true, false);
            });
        }
        for (a, r) in [(0.5f32, 0.040f32), (0.5 + PI, 0.040), (2.2, 0.030), (2.2 + PI, 0.030)] {
            let c = v3(a.cos(), 0.0, a.sin()) * r;
            let loop_: Vec<Vec3> = (0..12).map(|i| { let t = TAU * i as f32 / 12.0; v3(0.0, 0.186, 0.0) + c * (1.0 - t.cos()) * 0.62 + v3(-c.z, 0.0, c.x) * t.sin() * 0.42 + Vec3::Y * 0.010 * (1.0 - t.cos()) * 0.5 }).collect();
            g.sweep(&ngon(5, 0.0045, 0.0), &loop_, Vec3::Y, true, false);
        }
    }));
    b.interact(Interact::new("lacquer-box", "Look at the box", Verb::Listen(&[
        "A box of black lacquer, tied both ways with red cord. It is dry, and there is no dust on it, and whoever sat here has worn the stone.",
        "You could undo the knot. It is only that it weighs about as much as a very long time. You put it back.",
    ]), at.point(Vec3::Y * 0.27), 0.28, 2.4));
}
