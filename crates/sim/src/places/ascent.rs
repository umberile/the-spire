//! Milestone 4, second part: the way up. A stone shaft that forgets, one wall
//! at a time, what it is the inside of.

use super::chamber::{self, hatch, rails, C, HATCH, NECK, SH, STONE, VOID};
use super::gothic::{self, facing, shade, Tint};
use super::stacks::{self, OAK};
use super::{figures, props};
use crate::geo::*;
use crate::level::*;
use crate::rng::Rng;
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3, Vec4};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

/// Where the walls give way to trees, and where they start again.
pub const WOOD: (f32, f32) = (46.0, 88.0);
/// The stretch that is somebody's corridor.
pub const HALL: (f32, f32) = (104.0, 184.0);
const BLACK: Tint = [0.24, 0.225, 0.215];
const T: f32 = 0.4;

/// Turns so that +z of what is built is wall `k`'s way in: 0 is the wall ahead
/// (-z), 1 the one at +x, 2 the one behind, 3 the one at -x.
fn wall(k: usize) -> Iso {
    let q = Quat::from_rotation_y(-FRAC_PI_2 * k as f32);
    Iso::new(C + q * v3(0.0, 0.0, -SH), q)
}

/// Plain walls round the car from one height to another.
fn tube(g: &mut Geo, y0: f32, y1: f32, which: &[usize]) {
    for &k in which {
        let w = wall(k);
        g.place(w.p, w.q, |g| g.boxy(v3(-SH - T, y0, -T), v3(SH + T, y1, 0.0)));
    }
}

/// A course of moulded stone all the way round.
fn course(g: &mut Geo, y: f32, h: f32, d: f32, which: &[usize]) {
    for &k in which {
        let w = wall(k);
        g.place(w.p, w.q, |g| {
            g.bevel(v3(-SH, y, -0.05), v3(SH, y + h * 0.55, d), h * 0.12);
            g.bevel(v3(-SH, y + h * 0.5, -0.05), v3(SH, y + h, d * 0.55), h * 0.12);
        });
    }
}

pub fn shaft(w: &mut World) -> AreaBuilder {
    let mut b = AreaBuilder::new("shaft", "");
    b.a.env = Env {
        ambient_up: v3(0.016, 0.017, 0.022),
        ambient_down: v3(0.013, 0.013, 0.014),
        exposure: 2.5,
        echo: 0.95,
        motes: 0.8,
        wind: 0.04,
        ..Default::default()
    };
    let all = [0usize, 1, 2, 3];
    b.ghost("shaft rails", Support::Fixed, |g| rails(g, NECK, VOID));
    stonework(w, &mut b);
    // ---- The edge of the wood ----
    b.ghost("shaft by the wood", Support::Shell, |g| {
        g.split = 4.0;
        g.mat(Mat::Ashlar, shade(STONE, 0.92));
        tube(g, WOOD.0, WOOD.1, &[2, 3]);
        g.split = 1e9;
    });
    b.ghost("edges of the wood", Support::Fixed, |g| {
        let trim = shade(STONE, 1.05);
        g.mat(Mat::Carved, trim);
        for (k, s) in [(0usize, -1.0f32), (1, 1.0)] {
            let p = wall(k);
            g.place(p.p, p.q, |g| {
                // The jamb on the side where the wall goes on, then sill and head.
                g.bevel(v3((s * SH).min(s * (SH - 0.14)), WOOD.0, -0.30), v3((s * SH).max(s * (SH - 0.14)), WOOD.1, 0.05), 0.03);
                g.bevel(v3(-SH, WOOD.0 - 0.34, -0.30), v3(SH, WOOD.0 + 0.004, 0.12), 0.04);
                g.bevel(v3(-SH, WOOD.1 - 0.004, -0.30), v3(SH, WOOD.1 + 0.34, 0.12), 0.04);
            });
        }
        // A thin pier where the two openings meet.
        g.at(C + v3(SH - 0.02, 0.0, -SH + 0.02), |g| {
            let mut y = WOOD.0;
            while y < WOOD.1 - 0.1 {
                g.cylinder(v3(0.0, y, 0.0), 0.095, 5.25, 12);
                g.at(v3(0.0, y + 5.05, 0.0), |g| g.lathe(&[v2(0.09, 0.0), v2(0.14, 0.03), v2(0.15, 0.09), v2(0.11, 0.13), v2(0.14, 0.18), v2(0.09, 0.20)], 14));
                y += 5.25;
            }
        });
        for i in 0..5 {
            course(g, WOOD.0 + 7.0 + 8.4 * i as f32, 0.30, 0.09, &[2, 3]);
        }
    });
    let mut creeper = Geo::new(Mat::Grass);
    b.ghost("moss on the sill", Support::Fixed, |g| {
        let mut r = Rng::new(17);
        for _ in 0..240 {
            let k = r.int(2);
            let p = wall(k);
            let at = p.point(v3(r.s() * SH, WOOD.0 - 0.02, -0.24 + 0.30 * r.f()));
            let s = r.range(0.05, 0.13);
            g.mat(Mat::Grass, shade([0.16, 0.24, 0.07], r.range(0.7, 1.4)));
            g.at(at, |g| g.with(Affine3A::from_scale(v3(s, s * 0.45, s)), |g| figures::ball(g, 6)));
        }
        // Creeper on the walls that are still walls.
        for _ in 0..26 {
            let k = 2 + r.int(2);
            let p = wall(k);
            let mut q = v2(r.s() * SH * 0.95, WOOD.0 + r.f() * 30.0);
            let mut path = vec![];
            let mut lean = r.s() * 0.6;
            for _ in 0..22 {
                path.push(p.point(q.extend(0.012)));
                lean = (lean + r.s() * 0.5).clamp(-1.0, 1.0);
                q += v2(lean * 0.18, 0.34);
                q.x = q.x.clamp(-SH + 0.05, SH - 0.05);
                for _ in 0..5 {
                    let s = r.range(0.035, 0.075);
                    creeper.mat(Mat::Grass, shade([0.18, 0.27, 0.07], r.range(0.6, 1.5)));
                    let c = p.point(v3(q.x + r.s() * 0.14, q.y + r.s() * 0.16, 0.03 + r.f() * 0.03));
                    leaf(&mut creeper, c, p.q * v3(r.s() * 0.7, r.s() * 0.7, 1.0).normalize(), p.q * v3(r.s(), -1.0, 0.1).normalize(), s);
                }
            }
            g.mat(Mat::Bark, [0.30, 0.25, 0.18]);
            g.sweep(&ngon(4, 0.008, 0.0), &path, p.q * Vec3::Z, false, false);
        }
    });
    b.ghost("creeper leaves", Support::Floats, |g| g.add(&creeper.mesh));
    hall(w, &mut b);

    for (y0, y1, name, fill, sky) in [
        (WOOD.0 - 5.0, WOOD.1 + 5.0, "beside the wood", v3(0.050, 0.070, 0.026), 0.4f32),
        (HALL.0 - 1.0, HALL.1 + 1.0, "corridor", v3(0.020, 0.012, 0.007), 0.4),
    ] {
        b.a.zones.push(Zone { name, center: v3(C.x, (y0 + y1) * 0.5, C.z), half: v3(SH + 0.6, (y1 - y0) * 0.5, SH + 0.6), yaw: 0.0, sky, echo: 0.5, fill, soft: 5.0, hush: 0.0 });
    }
    hatch(&mut b, "down", NECK, false);
    hatch(&mut b, "up", VOID, true);
    let o = Hole { x: 0.0, w: 2.0 * SH, sill: 0.0, spring: WOOD.1 - WOOD.0, rise: 0.0 };
    for (k, name) in ["forest ahead", "forest aside"].into_iter().enumerate() {
        let p = wall(k);
        b.portal(name, Iso::new(p.p + Vec3::Y * WOOD.0, p.q), o);
    }
    let _ = all;
    b.a.spawn = Iso::yaw(C + Vec3::Y * (NECK + 3.0), 0.0);
    b.a.floor = 0.0;
    b
}

/// The parts of the shaft that are only a shaft: courses, blind windows, and
/// recesses with the works in them, each with a candle left burning.
fn stonework(w: &mut World, b: &mut AreaBuilder) {
    let recess = [(0usize, 21.0f32), (2, 28.5), (0, 36.0), (2, 93.0)];
    let hole = |y: f32| Hole { x: 0.0, w: 2.7, sill: y, spring: y + 2.2, rise: 0.75 };
    b.ghost("shaft lining", Support::Shell, |g| {
        g.split = 4.0;
        for (y0, y1) in [(NECK, WOOD.0), (WOOD.1, HALL.0), (HALL.1, VOID)] {
            for k in 0..4 {
                g.mat(Mat::Ashlar, shade(STONE, 0.92));
                let p = wall(k);
                g.place(p.p, p.q, |g| g.at(v3(0.0, 0.0, -T * 0.5), |g| {
                    // One stretch of wall per recess, as openings can't be stacked.
                    let mut at = y0;
                    for &(_, y) in recess.iter().filter(|r| r.0 == k && r.1 > y0 && r.1 < y1) {
                        g.wall(-SH - T, SH + T, at, y + 5.0, T, &[hole(y)]);
                        at = y + 5.0;
                    }
                    if at < y1 {
                        g.wall(-SH - T, SH + T, at, y1, T, &[]);
                    }
                }));
            }
        }
        for (k, y) in recess {
            let p = wall(k);
            g.mat(Mat::Rubble, shade(STONE, 0.7));
            g.place(p.p, p.q, |g| {
                let (x, z) = (1.7, -1.5);
                g.boxy(v3(-x, y - 0.3, z - 0.3), v3(x, y + 3.8, z));
                g.boxy(v3(-x - 0.3, y - 0.3, z), v3(-x, y + 3.8, -T));
                g.boxy(v3(x, y - 0.3, z), v3(x + 0.3, y + 3.8, -T));
                g.boxy(v3(-x, y - 0.3, z), v3(x, y - 0.01, -T));
                g.boxy(v3(-x, y + 3.6, z), v3(x, y + 3.8, -T));
            });
        }
        g.split = 1e9;
    });
    b.ghost("shaft courses", Support::Fixed, |g| {
        let trim = shade(STONE, 1.1);
        let mut y = NECK + 2.4;
        while y < VOID - 1.0 {
            if !(WOOD.0 - 0.6..WOOD.1 + 0.6).contains(&y) && !(HALL.0 - 0.8..HALL.1 + 0.4).contains(&y) {
                g.mat(Mat::Carved, trim);
                let clear: Vec<usize> = (0..4).filter(|k| !recess.iter().any(|r| r.0 == *k && y > r.1 - 0.7 && y < r.1 + 3.7)).collect();
                course(g, y, 0.34, 0.085, &clear);
            }
            y += 3.75;
        }
        for (k, y) in recess {
            let p = wall(k);
            g.mat(Mat::Carved, trim);
            g.place(p.p, p.q, |g| {
                gothic::archivolt(g, hole(y), 0.0, 0.30, 0.08, 20);
                g.bevel(v3(-1.65, y - 0.22, -0.3), v3(1.65, y + 0.004, 0.085), 0.03);
            });
        }
        // Blind windows up the other two walls.
        for k in [1usize, 3] {
            let p = wall(k);
            g.place(p.p, p.q, |g| {
                for y in [20.2f32, 27.7, 35.2, 91.5] {
                    let o = Hole { x: 0.0, w: 2.4, sill: y, spring: y + 3.9, rise: 1.2 };
                    g.mat(Mat::Carved, trim);
                    gothic::archivolt(g, o, 0.0, 0.26, 0.085, 22);
                    g.at(v3(0.0, 0.0, 0.0), |g| gothic::tracery(g, o, 2, 0.10, 0.12, trim));
                }
            });
        }
    });
    // The works, going round whether or not anybody is looking.
    let mut lit = vec![];
    b.ghost("shaft candles", Support::Rests, |g| {
        for (k, y) in recess {
            let p = wall(k);
            let at = p.point(v3(0.98, y, -0.62));
            g.at(at, |g| { let h = props::candle(g, 0.045, 0.24); lit.push(at + Vec3::Y * h); });
        }
    });
    for (i, p) in lit.into_iter().enumerate() {
        w.wicks.push(WickDef { part: None, id: format!("shaft-candle-{i}"), area: 1, pos: p, body: None, fuel: Fuel::Candle, lit: true, shadow: false, mesh: None });
    }
    for (i, (k, y)) in recess.into_iter().enumerate() {
        let p = wall(k);
        for (j, (c, r, n, rate)) in [(v3(-0.42, 1.30, -1.05), 1.02f32, 26usize, 0.5f32), (v3(0.62, 2.28, -1.05), 0.46, 12, -1.083)].into_iter().enumerate() {
            let mut g = Geo::default();
            g.mat(Mat::Bronze, [0.60, 0.44, 0.30]);
            super::library::gear(&mut g, Vec3::ZERO, r, n, 0.13);
            g.mat(Mat::Iron, BLACK);
            g.bar(v3(0.0, 0.0, -0.5), v3(0.0, 0.0, 0.2), 0.05, 0.05, 12);
            w.meshes.push(g.mesh);
            let mesh = w.meshes.len() - 1;
            let id = [["works-0", "works-1", "works-2", "works-3"][i], ["works-4", "works-5", "works-6", "works-7"][i]][j];
            w.parts.push(Part { on: None, id, area: 1, pose: Iso::new(p.point(c + Vec3::Y * y), p.q), mesh, hull: None, solid: false, motion: Motion::Spin { axis: Vec3::Z, rate }, by: Drive::Flag("engine"), speed: 0.3, noise: Noise::None, plumb: false, flies: false });
        }
    }
}

// ---- The corridor ----

/// A panelled door shut in its frame, its foot at the origin, facing +z.
pub fn door(g: &mut Geo, leaf: (Mat, Tint), frame: (Mat, Tint)) {
    let (w, h) = (0.96, 2.10);
    let x = w * 0.5;
    g.mat(leaf.0, leaf.1);
    g.boxy(v3(-x, 0.0, -0.06), v3(x, h, -0.012));
    // Rails and stiles, proud of the panels.
    let (s, t) = (0.115, 0.012);
    for (a, b) in [(v2(-x, 0.0), v2(-x + s, h)), (v2(x - s, 0.0), v2(x, h)), (v2(-x + s, 0.0), v2(x - s, 0.24)), (v2(-x + s, 0.92), v2(x - s, 1.06)), (v2(-x + s, h - 0.13), v2(x - s, h)), (v2(-0.05, 0.24), v2(0.05, 0.92)), (v2(-0.05, 1.06), v2(0.05, h - 0.13))] {
        g.bevel(v3(a.x, a.y, -0.02), v3(b.x, b.y, t), 0.007);
    }
    for (a, b) in [(v2(-x + s, 0.24), v2(-0.05, 0.92)), (v2(0.05, 0.24), v2(x - s, 0.92)), (v2(-x + s, 1.06), v2(-0.05, h - 0.13)), (v2(0.05, 1.06), v2(x - s, h - 0.13))] {
        g.bevel(v3(a.x + 0.045, a.y + 0.045, -0.02), v3(b.x - 0.045, b.y - 0.045, 0.004), 0.012);
    }
    g.mat(frame.0, frame.1);
    let f = 0.13;
    for e in [-1.0f32, 1.0] {
        let (a, b) = ((e * x).min(e * (x + f)), (e * x).max(e * (x + f)));
        g.bevel(v3(a, 0.0, -0.06), v3(b, h, 0.045), 0.012);
        g.bevel(v3(a - 0.012, 0.0, -0.06), v3(b + 0.012, 0.22, 0.058), 0.010);
    }
    g.bevel(v3(-x - f, h, -0.06), v3(x + f, h + 0.13, 0.045), 0.012);
    g.bevel(v3(-x - f - 0.05, h + 0.13, -0.06), v3(x + f + 0.05, h + 0.19, 0.085), 0.018);
    // A brass plate for the number, a lever and its keyhole.
    g.mat(Mat::Gilt, props::BRASS);
    g.bevel(v3(-0.135, 1.515, 0.0), v3(0.135, 1.665, 0.018), 0.006);
    g.bevel(v3(x - 0.090, 0.90, 0.006), v3(x - 0.030, 1.12, 0.020), 0.006);
    g.bar(v3(x - 0.060, 1.045, 0.015), v3(x - 0.060, 1.045, 0.070), 0.011, 0.011, 10);
    let p: Vec<Vec3> = (0..=6).map(|i| { let t = i as f32 / 6.0; v3(x - 0.060 - 0.125 * t, 1.045 - 0.010 * (PI * t).sin(), 0.070 - 0.004 * t) }).collect();
    g.sweep(&ngon(8, 0.0095, 0.0), &p, Vec3::Y, false, true);
    g.mat(Mat::Ash, [0.02; 3]);
    g.quad(v3(x - 0.066, 0.945, 0.0205), v3(x - 0.054, 0.945, 0.0205), v3(x - 0.056, 0.975, 0.0205), v3(x - 0.064, 0.975, 0.0205));
}

/// What the hotel has on its walls.
pub const PAPER: Tint = [0.50, 0.36, 0.17];

/// The hotel's carpet: red, with a gold lattice. It lies between two corners
/// at height `y`, or in a round of radius `round` about the middle of them.
pub fn carpet(g: &mut Geo, lo: Vec2, hi: Vec2, y: f32, round: Option<f32>) {
    let (red, gold) = ([0.40, 0.035, 0.035], [0.78, 0.50, 0.16]);
    let mid = (lo + hi) * 0.5;
    let half = (hi - lo) * 0.5;
    g.mat(Mat::Cloth, red);
    match round {
        Some(r) => {
            for k in 0..48 {
                let p = |k: usize| mid + Vec2::from_angle(TAU * k as f32 / 48.0) * r;
                let (a, b) = (p(k), p(k + 1));
                g.tri(v3(mid.x, y, mid.y), v3(b.x, y, b.y), v3(a.x, y, a.y));
            }
        }
        None => {
            let n = (2.0 * half.y / 4.0).ceil().max(1.0) as usize;
            for k in 0..n {
                let (a, b) = (lo.y + 2.0 * half.y * k as f32 / n as f32, lo.y + 2.0 * half.y * (k + 1) as f32 / n as f32);
                g.quad(v3(lo.x, y, b), v3(hi.x, y, b), v3(hi.x, y, a), v3(lo.x, y, a));
            }
        }
    }
    // The part of a line that lies on the carpet.
    let edge = 0.10;
    let clip = |p: Vec2, d: Vec2| -> Option<(f32, f32)> {
        if let Some(r) = round {
            let b = p.dot(d);
            let c = b * b - p.length_squared() + (r - edge).powi(2);
            return (c > 0.01).then(|| (-b - c.sqrt(), -b + c.sqrt()));
        }
        let (mut s, mut t) = (-1e6f32, 1e6f32);
        for i in 0..2 {
            let (u, v) = (((half[i] - edge) - p[i]) / d[i], (-(half[i] - edge) - p[i]) / d[i]);
            s = s.max(u.min(v));
            t = t.min(u.max(v));
        }
        (t > s + 0.02).then_some((s, t))
    };
    g.mat(Mat::Cloth, gold);
    let strip = |g: &mut Geo, a: Vec2, b: Vec2, w: f32, y: f32| {
        let d = (b - a).normalize_or(Vec2::X);
        let n = v2(-d.y, d.x) * w;
        let p = [a - n, b - n, b + n, a + n].map(|q| v3(q.x + mid.x, y, q.y + mid.y));
        g.quad(p[3], p[2], p[1], p[0]);
    };
    // Lozenges, taller than wide, with a small one in every other one.
    let (pw, ph) = (0.355f32, 0.52f32);
    let reach = half.x / pw + half.y / ph + 2.0;
    let n = reach.ceil() as i32;
    for s in [-1.0f32, 1.0] {
        let d = v2(pw * s, ph).normalize();
        for i in -n..=n {
            let p = v2(i as f32 * pw, 0.0);
            let p = p - d * p.dot(d);
            if let Some((a, b)) = clip(p, d) {
                strip(g, p + d * a, p + d * b, 0.0095, y + 0.0012);
                strip(g, p + d * a + v2(d.y, -d.x) * 0.026, p + d * b + v2(d.y, -d.x) * 0.026, 0.0030, y + 0.0012);
            }
        }
    }
    let (nx, ny) = ((half.x / pw).ceil() as i32 * 2, (half.y / ph).ceil() as i32 * 2);
    for i in -nx..=nx {
        for j in -ny..=ny {
            let c = v2(i as f32 * pw * 0.5, j as f32 * ph * 0.5);
            let clear = match round { Some(r) => c.length() < r - edge - 0.07, None => c.x.abs() < half.x - edge - 0.05 && c.y.abs() < half.y - edge - 0.07 };
            if !clear || (i + j) & 1 != 0 { continue; }
            // Even ones are crossings; the rest are the middles.
            let r = if i & 1 == 0 { 0.030 } else { 0.058 };
            let p = |x: f32, z: f32| v3(mid.x + c.x + x, y + 0.0018, mid.y + c.y + z);
            g.quad(p(-r * 0.7, 0.0), p(0.0, r), p(r * 0.7, 0.0), p(0.0, -r));
        }
    }
    // A gold line round the edge.
    match round {
        Some(r) => {
            for k in 0..64 {
                let p = |k: usize| Vec2::from_angle(TAU * k as f32 / 64.0) * (r - 0.06);
                strip(g, p(k), p(k + 1), 0.012, y + 0.0012);
            }
        }
        None => {
            let (x, z) = (half.x - 0.05, half.y - 0.05);
            for (a, b) in [(v2(-x, -z), v2(x, -z)), (v2(x, -z), v2(x, z)), (v2(x, z), v2(-x, z)), (v2(-x, z), v2(-x, -z))] {
                strip(g, a, b, 0.012, y + 0.0012);
            }
        }
    }
}

/// The corridor's paper, and what is under and over it, on a wall facing +z.
pub fn papered(g: &mut Geo, x0: f32, x1: f32, h: f32, gaps: &[(f32, f32)]) {
    papered_on(g, x0, x1, h, gaps, [0.0; 2]);
}
/// The same, running on past its ends by this much, for a wall that carries
/// on in another place and must not look as if it stopped here.
pub fn papered_on(g: &mut Geo, x0: f32, x1: f32, h: f32, gaps: &[(f32, f32)], on: [f32; 2]) {
    // Runs of wall between the doors.
    let mut runs = vec![];
    let mut at = x0;
    for &(a, b) in gaps {
        runs.push((at, a));
        at = b;
    }
    runs.push((at, x1));
    for (a, b) in runs.into_iter().filter(|r| r.1 - r.0 > 0.02) {
        g.mat(Mat::Panel, shade(OAK, 0.42));
        let (s, e) = (if a == x0 { a - on[0] } else { a }, if b == x1 { b + on[1] } else { b });
        g.boxy(v3(s, 0.0, -0.02), v3(e, 1.06, 0.016));
        g.bevel(v3(s, 0.0, 0.0), v3(e, 0.17, 0.034), 0.008);
        g.bevel(v3(s, 1.02, 0.0), v3(e, 1.10, 0.045), 0.012);
        let n = ((b - a) / 0.62).round().max(1.0) as usize;
        for k in 0..n {
            let (p, q) = (a + (b - a) * k as f32 / n as f32, a + (b - a) * (k + 1) as f32 / n as f32);
            g.mat(Mat::Panel, shade(OAK, 0.50));
            g.bevel(v3(p + 0.07, 0.26, 0.0), v3(q - 0.07, 0.93, 0.030), 0.014);
        }
    }
    g.mat(Mat::Brocade, PAPER);
    let (x0, x1) = (x0 - on[0], x1 + on[1]);
    let mut x = x0;
    for &(a, b) in gaps.iter().chain([&(x1, x1)]) {
        for (p, q, y) in [(x, a, 1.05), (a, b, 2.18)] {
            let n = ((q - p) / 2.0).ceil() as usize;
            for k in 0..n {
                let (s, e) = (p + (q - p) * k as f32 / n as f32, p + (q - p) * (k + 1) as f32 / n as f32);
                g.quad(v3(s, y, 0.004), v3(e, y, 0.004), v3(e, h, 0.004), v3(s, h, 0.004));
            }
        }
        x = b;
    }
    g.mat(Mat::Gilt, shade(props::BRASS, 0.75));
    g.bevel(v3(x0, h - 0.62, 0.0), v3(x1, h - 0.57, 0.030), 0.008);
    g.mat(Mat::Wax, [0.84, 0.78, 0.68]);
    g.bevel(v3(x0, h - 0.24, 0.0), v3(x1, h - 0.10, 0.10), 0.03);
    g.bevel(v3(x0, h - 0.12, 0.0), v3(x1, h, 0.19), 0.03);
}

const NUMBERS: [&str; 32] = [
    "680", "681", "682", "683", "684", "685", "686", "687", "688", "689", "690", "691", "692", "693", "694", "695", "696", "697", "698", "699", "700", "701", "702", "703", "704", "705", "706", "707",
    "708", "709", "710", "711",
];

fn hall(w: &mut World, b: &mut AreaBuilder) {
    let (y0, y1) = HALL;
    let long = y1 - y0;
    // In here the wall ahead is the floor. Down the corridor is -z, its feet
    // at -z of the world.
    let on_end = Iso::new(v3(C.x, y0, C.z - SH), Quat::from_rotation_x(FRAC_PI_2));
    let high = 2.0 * SH;
    let step = long / 16.0;
    // One bay: a door each side, and between this door and the next a lamp.
    let left = Iso::new(v3(-SH, 0.0, 0.0), Quat::from_rotation_y(FRAC_PI_2));
    let right = Iso::new(v3(SH, 0.0, 0.0), Quat::from_rotation_y(-FRAC_PI_2));
    let at_door = |i: usize| -step * (i as f32 + 0.36);
    let at_lamp = |i: usize| -step * (i as f32 + 0.86);
    b.ghost("corridor on end", Support::Shell, |g| {
        g.split = 4.0;
        g.mat(Mat::Ashlar, shade(STONE, 0.5));
        for k in 0..4 {
            let p = wall(k);
            g.place(p.p, p.q, |g| g.boxy(v3(-SH - T, y0 - 0.2, -T), v3(SH + T, y1 + 0.2, -0.03)));
        }
        g.split = 1e9;
    });
    b.ghost("corridor walls", Support::Fixed, |g| g.place(on_end.p, on_end.q, |g| {
        // The left wall's x runs up the corridor, the right wall's down it.
        g.place(left.p, left.q, |g| papered(g, 0.0, long, high, &(0..16).map(|i| (-at_door(i) - 0.62, -at_door(i) + 0.62)).collect::<Vec<_>>()));
        g.place(right.p, right.q, |g| papered(g, -long, 0.0, high, &(0..16).rev().map(|i| (at_door(i) - 0.62, at_door(i) + 0.62)).collect::<Vec<_>>()));
        // Boards, and a runner down the middle of them.
        g.mat(Mat::Panel, shade(OAK, 0.45));
        for s in [-1.0f32, 1.0] {
            let (a, c) = ((s * SH).min(s * 1.55), (s * SH).max(s * 1.55));
            g.quad(v3(a, 0.0, 0.0), v3(c, 0.0, 0.0), v3(c, 0.0, -long), v3(a, 0.0, -long));
        }
        carpet(g, v2(-1.56, -long), v2(1.56, 0.0), 0.012, None);
        // Ceiling, crossed by a moulding at every bay.
        g.mat(Mat::Wax, [0.78, 0.73, 0.65]);
        for k in 0..16 {
            let (a, c) = (-step * k as f32, -step * (k + 1) as f32);
            g.quad(v3(SH, high, a), v3(-SH, high, a), v3(-SH, high, c), v3(SH, high, c));
        }
        for k in 0..=16 {
            let z = -step * k as f32;
            g.bevel(v3(-SH - 0.01, high - 0.14, z - 0.11), v3(SH + 0.01, high + 0.02, z + 0.11), 0.035);
        }
        for i in 0..16 {
            g.place(v3(0.0, high, at_door(i) - 0.2), Quat::from_rotation_x(PI), |g| {
                g.with(Affine3A::from_scale(Vec3::splat(0.8)), |g| gothic::boss(g, 0.42, shade(props::BRASS, 0.7)));
            });
        }
    }));
    let brown = (Mat::Panel, shade(OAK, 0.55));
    let trim = (Mat::Panel, shade(OAK, 0.36));
    b.ghost("corridor doors", Support::Fixed, |g| g.place(on_end.p, on_end.q, |g| {
        for i in 0..16 {
            for side in [left, right] {
                g.place(side.p + v3(0.0, 0.012, at_door(i)), side.q, |g| g.at(v3(0.0, 0.0, 0.012), |g| door(g, brown, trim)));
            }
        }
    }));
    for i in 0..16 {
        for (j, side) in [left, right].into_iter().enumerate() {
            let at = Iso::new(side.p + v3(0.0, 0.012, at_door(i)), side.q);
            let at = Iso::new(at.point(v3(0.0, 1.59, 0.0315)), at.q).then(&on_end);
            b.a.signs.push(Sign { text: NUMBERS[i * 2 + j], pose: at, w: 0.26, h: 0.13, size: 0.115, ink: [0.10, 0.06, 0.04], ..Default::default() });
        }
    }
    // A lamp to a bay, first one side and then the other.
    let mut lit = vec![];
    b.ghost("corridor lamps", Support::Fixed, |g| g.place(on_end.p, on_end.q, |g| {
        for i in 0..16 {
            let side = if i % 2 == 0 { left } else { right };
            let at = Iso::new(side.p + v3(0.0, 1.95, at_lamp(i)), side.q);
            g.place(at.p, at.q, |g| {
                let f = stacks::sconce(g);
                // A frosted shade like a tulip.
                g.at(v3(0.0, 0.10, 0.26), |g| {
                    g.mat(Mat::Wax, [0.98, 0.90, 0.74]);
                    g.lathe(&[v2(0.050, 0.0), v2(0.075, 0.03), v2(0.085, 0.10), v2(0.075, 0.16), v2(0.100, 0.21)], 18);
                    g.lathe(&[v2(0.096, 0.21), v2(0.071, 0.16), v2(0.081, 0.10), v2(0.071, 0.03), v2(0.046, 0.0)], 18);
                });
                lit.push(on_end.point(at.point(f)));
            });
        }
    }));
    for (i, p) in lit.into_iter().enumerate() {
        w.wicks.push(WickDef { part: None, id: format!("corridor-{i}"), area: 1, pos: p, body: None, fuel: Fuel::Lamp, lit: true, shadow: false, mesh: None });
    }
    // What guests leave out at night. It stays on the carpet.
    b.ghost("left outside the doors", Support::Fixed, |g| g.place(on_end.p, on_end.q, |g| {
        let shoe = props::boot();
        for (i, s, t) in [(1usize, -1.0f32, [0.22, 0.13, 0.08]), (4, 1.0, [0.10, 0.08, 0.08]), (9, -1.0, [0.40, 0.10, 0.09]), (12, 1.0, [0.30, 0.20, 0.12])] {
            for e in [-1.0f32, 1.0] {
                g.mat(Mat::Leather, t);
                g.place(v3(s * (SH - 0.32), 0.014, at_door(i) + 0.075 * e), Quat::from_rotation_y(-s * FRAC_PI_2 + 0.06 * e), |g| g.add_dyed(&shoe));
            }
        }
        for (i, s) in [(6usize, 1.0f32), (13, -1.0)] {
            // A tray, with a cover over whatever it was.
            g.at(v3(s * (SH - 0.46), 0.014, at_door(i)), |g| {
                g.mat(Mat::Gilt, [0.85, 0.84, 0.82]);
                g.lathe(&[v2(0.0, 0.0), v2(0.24, 0.0), v2(0.27, 0.025), v2(0.265, 0.03), v2(0.235, 0.012), v2(0.0, 0.012)], 30);
                g.lathe(&[v2(0.165, 0.012), v2(0.160, 0.05), v2(0.125, 0.115), v2(0.06, 0.15), v2(0.012, 0.158), v2(0.010, 0.18), v2(0.022, 0.19), v2(0.0, 0.205)], 26);
            });
        }
        // And one newspaper.
        g.mat(Mat::Paper, [0.86, 0.83, 0.75]);
        g.place(v3(-SH + 0.42, 0.014, at_door(7)), Quat::from_rotation_y(0.3), |g| g.bevel(v3(-0.13, 0.0, -0.19), v3(0.13, 0.018, 0.19), 0.006));
    }));
    // Where the carpet stops, at both ends.
    b.ghost("ends of the corridor", Support::Fixed, |g| {
        g.mat(Mat::Panel, shade(OAK, 0.9));
        for y in [y0 - 0.12, y1 - 0.10] {
            for k in 0..4 {
                let p = wall(k);
                g.place(p.p, p.q, |g| g.bevel(v3(-SH, y, -0.05), v3(SH, y + 0.22, 0.06), 0.02));
            }
        }
    });
}

// ---- The wood ----

/// One pointed leaf, folded along its rib.
pub fn leaf(g: &mut Geo, at: Vec3, n: Vec3, along: Vec3, l: f32) {
    let along = (along - n * along.dot(n)).normalize_or(n.any_orthonormal_vector());
    let side = n.cross(along) * l * 0.30;
    let up = n * l * 0.10;
    let i = g.vert(at, n, Vec2::ZERO);
    let j = g.vert(at + along * l * 0.45 + side + up, n, v2(l * 0.3, l * 0.45));
    let k = g.vert(at + along * l, n, v2(0.0, l));
    let m = g.vert(at + along * l * 0.45 - side + up, n, v2(-l * 0.3, l * 0.45));
    g.index3(i, j, k);
    g.index3(i, k, m);
}

/// A bunch of leaves about `r` across. Fine ones are for close to.
fn bunch(g: &mut Geo, r: &mut Rng, c: Vec3, size: f32) {
    // Many small leaves where the car goes by, fewer and larger further off.
    let d = (c - C).with_y(0.0).length() - size;
    let (n, l) = if d < 9.0 { (460, 0.125) } else if d < 20.0 { (150, 0.21) } else { (34, 0.50) };
    let tone = r.range(0.75, 1.25);
    for _ in 0..n {
        let d = v3(r.s(), r.s() * 0.62, r.s());
        let d = d * (0.55 + 0.45 * r.f()) * size;
        let n = (d.normalize_or(Vec3::Y) * 0.55 + Vec3::Y * 0.8 + v3(r.s(), r.s(), r.s()) * 0.45).normalize();
        let deep = (d.length() / size).clamp(0.2, 1.0);
        g.open = 0.55 + 0.45 * deep;
        g.sway = 0.10 + 0.16 * deep;
        g.tint = [0.15 * tone * (0.8 + 0.5 * r.f()), 0.27 * tone * (0.85 + 0.3 * r.f()), 0.055 * tone];
        leaf(g, c + d, n, v3(r.s(), -0.35, r.s()), l * r.range(0.7, 1.3));
    }
    g.open = 1.0;
    g.sway = 0.0;
}

/// A great tree: trunk and limbs into `t`, leaves into `l`.
#[allow(clippy::too_many_arguments)]
fn tree(t: &mut Geo, l: &mut Geo, seed: u64, at: Vec3, h: f32, r0: f32, near: bool) {
    let mut r = Rng::new(seed);
    let lean = v2(r.s(), r.s()) * h * 0.035;
    let bow = v2(r.s(), r.s()) * h * 0.018;
    let axis = |y: f32| { let t = y / h; at + v3(lean.x * t * t + bow.x * (PI * t).sin(), y, lean.y * t * t + bow.y * (PI * t).sin()) };
    let phase = r.f() * TAU;
    let toes = 5 + r.int(3);
    let wide = |y: f32, a: f32| {
        let t = (y / h).clamp(0.0, 1.0);
        let flare = (-y.max(0.0) / (r0 * 1.7)).exp();
        let toe = (0.5 + 0.5 * (a * toes as f32 + phase + 0.5 * (a * 2.0).sin()).cos()).powf(1.6);
        r0 * ((1.0 - 0.72 * t) + flare * (0.35 + 1.5 * toe)) * (1.0 + 0.035 * (a * 9.0 + y * 0.35 + phase).sin())
    };
    let seg = if near { 40 } else { 14 };
    let ys: Vec<f32> = [-1.2f32, -0.4, 0.0, 0.25, 0.55, 0.95, 1.5, 2.2, 3.2, 4.6].iter().copied().filter(|y| near || *y == -1.2 || *y == 0.0 || *y == 0.95 || *y > 2.0).chain((1..=if near { 14 } else { 6 }).map(|k| 4.6 + (h - 4.6) * k as f32 / if near { 14.0 } else { 6.0 })).collect();
    let bark = shade([0.34, 0.29, 0.22], r.range(0.8, 1.15));
    t.mat(Mat::Bark, bark);
    t.loft(ys.len(), Vec3::X, false, false, seg, |i| axis(ys[i]), |i, k| { let a = TAU * k as f32 / seg as f32; Vec2::from_angle(a) * wide(ys[i], a) });
    // Limbs, from half-way up.
    let n = if near { 17 } else { 9 };
    for k in 0..n {
        let f = (k as f32 + r.f()) / n as f32;
        let y = h * (0.42 + 0.56 * f);
        let a = k as f32 * 2.399 + r.s() * 0.5;
        let out = v3(a.cos(), 0.0, a.sin());
        let len = h * (0.23 - 0.13 * f) * r.range(0.8, 1.2);
        let rb = r0 * 0.30 * (1.0 - 0.6 * f);
        let from = axis(y);
        let droop = r.range(0.05, 0.35);
        let bend = r.s() * 0.25;
        let at = |s: f32| from + out * len * s + v3(-out.z, 0.0, out.x) * len * bend * s * s + Vec3::Y * len * (0.42 * s - droop * s * s);
        let m = if near { 7 } else { 4 };
        t.mat(Mat::Bark, bark);
        let sg = if near { 9 } else { 5 };
        t.loft(m + 1, Vec3::Y, false, false, sg, |i| at(i as f32 / m as f32), |i, q| Vec2::from_angle(TAU * q as f32 / sg as f32) * rb * (1.0 - 0.86 * i as f32 / m as f32));
        let twigs = if near { 7 } else { 4 };
        for j in 0..twigs {
            let s = 0.30 + 0.70 * (j as f32 + 1.0) / twigs as f32;
            let p = at(s);
            let b = a + r.s() * 1.5;
            let tip = p + v3(b.cos(), r.range(-0.10, 0.45), b.sin()) * len * 0.26 * (1.25 - 0.5 * s);
            if near {
                t.bar(p, tip, rb * 0.22, rb * 0.08, 5);
            }
            let size = len * r.range(0.16, 0.24);
            bunch(l, &mut r, tip, size.max(0.9));
            if near {
                let c = p + v3(r.s(), 0.4, r.s()) * size * 0.8;
                bunch(l, &mut r, c, size.max(0.9));
            }
        }
    }
    bunch(l, &mut r, axis(h), h * 0.05);
}

/// The lie of the ground among the trees, level with the sill.
fn lie(x: f32, z: f32) -> f32 {
    let d = v2(x - C.x, z - C.z);
    let far = smooth(3.0, 16.0, d.length());
    let n = |a: f32, b: f32| (x * a + z * b).sin();
    WOOD.0 - 0.03 + far * (0.55 * n(0.11, 0.07) + 0.40 * n(-0.06, 0.17) + 0.22 * n(0.31, -0.23) + 0.10 * n(0.71, 0.53)) + 0.0009 * (d.length() - 16.0).max(0.0).powi(2)
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn fern(seed: u64, fronds: usize, steps: usize) -> Mesh {
    let mut g = Geo::new(Mat::Grass);
    let mut r = Rng::new(seed);
    for k in 0..fronds {
        let a = TAU * (k as f32 + 0.6 * r.f()) / fronds as f32;
        let out = v3(a.cos(), 0.0, a.sin());
        let side = v3(-out.z, 0.0, out.x);
        let (l, up) = (r.range(0.55, 0.95), r.range(0.55, 0.95));
        let at = |t: f32| out * l * t + Vec3::Y * (up * t * (1.25 - 0.95 * t) * 0.9);
        let tone = r.range(0.8, 1.2);
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let p = at(t * 0.97);
            let d = (at((t + 0.05).min(1.05)) - at(t - 0.05)).normalize();
            let n = side.cross(d).normalize();
            let n = if n.y < 0.0 { -n } else { n };
            let w = 0.21 * (PI * (0.10 + 0.88 * t)).sin().max(0.05) * l;
            g.open = 0.45 + 0.55 * t;
            g.sway = 0.35 * t * t;
            g.tint = [0.13 * tone + 0.07 * t, 0.25 * tone + 0.06 * t, 0.05 * tone];
            let thick = l / steps as f32 * 0.62;
            for s in [-1.0f32, 1.0] {
                let e = p + side * s * w + d * w * 0.55 - Vec3::Y * w * 0.18;
                let (a, b, c) = (g.vert(p - d * thick * 0.5, n, Vec2::ZERO), g.vert(p + d * thick * 0.5, n, v2(0.0, 0.1)), g.vert(e, n, v2(w, 0.05)));
                if s > 0.0 { g.index3(a, c, b) } else { g.index3(a, b, c) }
            }
        }
    }
    g.mesh
}

pub fn forest(w: &mut World) -> AreaBuilder {
    let mut b = AreaBuilder::new("forest", "");
    b.a.env = Env {
        sun_dir: v3(0.52, 0.66, -0.54).normalize(),
        sun: v3(1.0, 0.85, 0.55) * 3.7,
        sky: true,
        zenith: v3(0.42, 0.60, 0.50),
        horizon: v3(0.36, 0.47, 0.24),
        glow: v3(0.9, 0.8, 0.4) * 0.5,
        ground: v3(0.10, 0.13, 0.05),
        ambient_up: v3(0.15, 0.20, 0.12),
        ambient_down: v3(0.08, 0.10, 0.045),
        mist: v3(0.25, 0.33, 0.15),
        mist_density: 0.004,
        mist_height: 9.0,
        mist_base: WOOD.0,
        air: 110.0,
        air_pow: 1.5,
        shafts: 0.006,
        shaft_range: 60.0,
        exposure: 2.5,
        shadow_range: 85.0,
        wind: 0.55,
        echo: 0.05,
        weather: 0.5,
        motes: 1.0,
        ..Default::default()
    };
    b.a.open_sky = true;
    b.solid("forest floor", Support::Shell, |g| {
        // Fine near the opening, coarser away from it.
        let n = 72;
        let at = |i: usize| { let t = i as f32 / n as f32 * 2.0 - 1.0; t.signum() * (12.0 * t.abs() + 108.0 * t.abs().powi(3)) };
        g.mat = Mat::Ground;
        for i in 0..=n {
            for j in 0..=n {
                let (x, z) = (C.x + at(i), C.z + at(j));
                let e = 0.4;
                let m = v3(lie(x - e, z) - lie(x + e, z), 2.0 * e, lie(x, z - e) - lie(x, z + e)).normalize();
                let k = 0.5 + 0.5 * (x * 0.23 + 1.7 * (z * 0.19).sin()).sin();
                g.tint = [0.45 + 0.45 * k, 0.0, 0.0];
                g.vert(v3(x, lie(x, z), z), m, v2(x, z));
            }
        }
        let m = n as u32 + 1;
        for i in 0..n as u32 {
            for j in 0..n as u32 {
                let q = i * m + j;
                g.index3(q, q + 1, q + m);
                g.index3(q + 1, q + m + 1, q + m);
            }
        }
    });
    // Places for the great trees: a few by hand, where they are looked at.
    let mut spots: Vec<(Vec2, f32, f32, bool)> = vec![
        (v2(-3.6, -11.5), 46.0, 1.25, true), (v2(4.2, -17.5), 50.0, 1.55, true), (v2(12.0, -5.2), 47.0, 1.35, true), (v2(-10.5, -22.0), 52.0, 1.6, true), (v2(17.5, 3.4), 49.0, 1.5, true),
        (v2(11.5, -13.5), 44.0, 1.1, true), (v2(0.5, -29.0), 50.0, 1.4, true), (v2(25.0, -7.0), 51.0, 1.45, true), (v2(20.5, -21.0), 48.0, 1.3, true),
    ];
    let mut r = Rng::new(4711);
    while spots.len() < 96 {
        let (a, d) = (-FRAC_PI_2 + 0.75 + r.s() * 1.9, 17.0 + 92.0 * r.f().powf(0.7));
        let p = v2(a.cos(), a.sin()) * d;
        if spots.iter().all(|s| s.0.distance(p) > 6.0 + d * 0.03) {
            spots.push((p, r.range(40.0, 54.0), r.range(0.8, 1.5), false));
        }
    }
    let mut trunks = Geo::default();
    let mut leaves = Geo::new(Mat::Grass);
    for (i, (p, h, r0, near)) in spots.iter().enumerate() {
        let (x, z) = (C.x + p.x, C.z + p.y);
        tree(&mut trunks, &mut leaves, 900 + i as u64, v3(x, lie(x, z) - 0.05, z), *h, *r0, *near);
    }
    b.ghost("trees", Support::Fixed, |g| g.add(&trunks.mesh));
    // Held up by twigs too small to draw.
    b.ghost("leaves", Support::Floats, |g| g.add(&leaves.mesh));
    b.ghost("forest litter", Support::Fixed, |g| {
        let mut r = Rng::new(77);
        // Stones with moss on, and one trunk that came down a long time ago.
        for i in 0..26 {
            let (a, d) = (-FRAC_PI_2 + 0.75 + r.s() * 1.7, 5.0 + 24.0 * r.f());
            let (x, z) = (C.x + a.cos() * d, C.z + a.sin() * d);
            let s = r.range(0.25, 1.1);
            let m = figures::boulder(300 + i);
            g.mat(Mat::Rock, [0.42, 0.46, 0.34]);
            g.place(v3(x, lie(x, z) + s * 0.10, z), Quat::from_rotation_y(r.f() * TAU), |g| g.with(Affine3A::from_scale(v3(s, s * 0.7, s)), |g| g.add_dyed(&m)));
        }
        let (a, c) = (v3(6.6, 0.0, -20.2), v3(13.4, 0.0, -24.8));
        g.mat(Mat::Bark, [0.27, 0.28, 0.18]);
        let p: Vec<Vec3> = (0..=8).map(|i| { let q = a.lerp(c, i as f32 / 8.0); v3(q.x, lie(q.x, q.z) + 0.36, q.z) }).collect();
        g.loft(9, Vec3::Y, false, true, 18, |i| p[i], |i, k| Vec2::from_angle(TAU * k as f32 / 18.0) * (0.50 - 0.018 * i as f32) * (1.0 + 0.05 * (k as f32 * 2.1 + i as f32).sin()));
    });
    // Somebody has put a chair out, facing this way.
    let seat = v3(-1.35, 0.0, -18.6);
    b.ghost("chair in the wood", Support::Rests, |g| {
        let y = lie(seat.x, seat.z);
        let way = (C.x - seat.x).atan2(C.z - seat.z);
        g.place(v3(seat.x, y, seat.z), Quat::from_rotation_y(way), chair);
        g.place(v3(seat.x + 0.62, y, seat.z + 0.10), Quat::from_rotation_y(0.4), |g| {
            g.mat(Mat::Panel, shade(OAK, 0.9));
            g.lathe(&[v2(0.0, 0.50), v2(0.23, 0.50), v2(0.235, 0.53), v2(0.0, 0.535)], 28);
            g.bar(v3(0.0, 0.02, 0.0), v3(0.0, 0.51, 0.0), 0.028, 0.022, 10);
            g.lathe(&[v2(0.0, 0.0), v2(0.17, 0.0), v2(0.16, 0.03), v2(0.03, 0.07)], 20);
            g.mat(Mat::Marble, [0.92, 0.91, 0.88]);
            g.at(v3(-0.03, 0.535, 0.02), |g| {
                g.lathe(&[v2(0.0, 0.0), v2(0.05, 0.0), v2(0.075, 0.012), v2(0.0, 0.010)], 20);
                g.lathe(&[v2(0.022, 0.010), v2(0.036, 0.03), v2(0.042, 0.062), v2(0.038, 0.060), v2(0.030, 0.03), v2(0.0, 0.026)], 20);
            });
        });
    });
    w.meshes.extend([fern(5, 11, 11), fern(6, 7, 5), figures::pebble()]);
    let m = w.meshes.len() - 3;
    let mut inst = vec![];
    let mut r = Rng::new(909);
    while inst.len() < 2600 {
        let (a, d) = (-FRAC_PI_2 + 0.75 + r.s() * 1.8, 2.9 + 52.0 * r.f().powf(1.35));
        let (x, z) = (C.x + a.cos() * d, C.z + a.sin() * d);
        if (x - C.x).abs() < SH + 0.5 && (z - C.z).abs() < SH + 0.5 || v2(x - seat.x, z - seat.z).length() < 1.3 || spots[..9].iter().any(|s| v2(x - C.x - s.0.x, z - C.z - s.0.y).length() < s.2 * 1.6) {
            continue;
        }
        let near_path = v2(x - seat.x, z - seat.z).length() < 3.0;
        let s = r.range(0.55, 1.35) * if near_path { 0.6 } else { 1.0 };
        inst.push([v3(x, lie(x, z) - 0.03, z).extend(r.f() * TAU), Vec4::new(s, r.s() * 0.12, r.s() * 0.12, r.range(0.75, 1.15))]);
    }
    b.a.scatter.push(Scatter { name: "ferns", mesh: m, inst, range: 60.0, far: Some((m + 1, 15.0)), dense: true });
    let o = Hole { x: 0.0, w: 2.0 * SH, sill: 0.0, spring: WOOD.1 - WOOD.0, rise: 0.0 };
    for (k, name) in ["ahead", "aside"].into_iter().enumerate() {
        let p = wall(k);
        b.portal(name, Iso::new(p.p + Vec3::Y * WOOD.0, p.q * Quat::from_rotation_y(PI)), o);
    }
    b.a.spawn = Iso::yaw(v3(C.x, WOOD.0 + 0.1, C.z - SH - 1.6), 0.0);
    b.a.floor = WOOD.0 - 20.0;
    b
}

/// A bentwood chair. It faces +z.
pub fn chair(g: &mut Geo) {
    let wood = shade(OAK, 0.85);
    g.mat(Mat::Panel, wood);
    g.at(v3(0.0, 0.45, 0.0), |g| g.lathe(&[v2(0.0, -0.02), v2(0.195, -0.02), v2(0.21, 0.0), v2(0.20, 0.022), v2(0.17, 0.016), v2(0.0, 0.010)], 28));
    for (x, z) in [(-0.13f32, 0.13f32), (0.13, 0.13)] {
        g.bar(v3(x * 1.35, 0.0, z * 1.35), v3(x, 0.44, z), 0.013, 0.018, 9);
    }
    let bow: Vec<Vec3> = [(-0.19f32, 0.0f32, -0.20f32), (-0.17, 0.45, -0.15), (-0.18, 0.70, -0.20), (-0.15, 0.88, -0.235), (-0.06, 0.955, -0.25), (0.06, 0.955, -0.25), (0.15, 0.88, -0.235), (0.18, 0.70, -0.20), (0.17, 0.45, -0.15), (0.19, 0.0, -0.20)].map(|p| v3(p.0, p.1, p.2)).to_vec();
    g.sweep(&ngon(9, 0.017, 0.0), &bow, Vec3::Z, false, true);
    let inner: Vec<Vec3> = [(-0.10f32, 0.46f32, -0.16f32), (-0.11, 0.68, -0.20), (-0.06, 0.82, -0.225), (0.06, 0.82, -0.225), (0.11, 0.68, -0.20), (0.10, 0.46, -0.16)].map(|p| v3(p.0, p.1, p.2)).to_vec();
    g.sweep(&ngon(8, 0.011, 0.0), &inner, Vec3::Z, false, true);
    let ring: Vec<Vec3> = (0..24).map(|i| { let a = TAU * i as f32 / 24.0; v3(a.cos(), 0.0, a.sin()) * (0.236 - 0.024 * a.sin()) + Vec3::Y * 0.20 }).collect();
    g.sweep(&ngon(7, 0.010, 0.0), &ring, Vec3::Y, true, false);
}

// ---- Among the stars ----

/// The bedroom, right way up: floor at y = 0, open on two sides. There is a
/// gap in the wall where its door has been taken out.
fn bedroom(g: &mut Geo) -> Vec3 {
    let (hx, hz, h) = (2.7, 2.3, 3.0);
    let paper = |g: &mut Geo, x0: f32, x1: f32, hole: Option<(f32, f32)>| {
        g.mat(Mat::Brocade, [0.50, 0.60, 0.50]);
        let mut runs = vec![(x0, x1, 1.0f32)];
        if let Some((a, b)) = hole {
            runs = vec![(x0, a, 1.0), (b, x1, 1.0), (a, b, 2.23)];
        }
        for (a, b, y) in runs {
            g.quad(v3(a, y, 0.005), v3(b, y, 0.005), v3(b, h, 0.005), v3(a, h, 0.005));
        }
        g.mat(Mat::Wood, [0.80, 0.78, 0.70]);
        for (a, b) in hole.map_or(vec![(x0, x1)], |(a, b)| vec![(x0, a), (b, x1)]) {
            g.boxy(v3(a, 0.0, 0.0), v3(b, 1.0, 0.014));
            g.bevel(v3(a, 0.0, 0.0), v3(b, 0.17, 0.034), 0.008);
            g.bevel(v3(a, 0.97, 0.0), v3(b, 1.04, 0.040), 0.010);
        }
        g.bevel(v3(x0, h - 0.14, 0.0), v3(x1, h, 0.11), 0.03);
    };
    // Boards on joists, broken off square, and two walls of lath and plaster.
    g.mat(Mat::Panel, shade(OAK, 0.95));
    for k in 0..23 {
        let x = -hx + 2.0 * hx * k as f32 / 23.0;
        let e = 0.10 * ((k * 7) % 5) as f32 / 4.0;
        g.bevel(v3(x + 0.004, -0.035, -hz), v3(x + 2.0 * hx / 23.0 - 0.004, 0.0, hz + e), 0.004);
    }
    g.mat(Mat::Wood, [0.42, 0.33, 0.25]);
    for k in 0..7 {
        let z = -hz + 0.12 + (2.0 * hz - 0.24) * k as f32 / 6.0;
        g.boxy(v3(-hx - 0.06, -0.24, z - 0.05), v3(hx + 0.10, -0.035, z + 0.05));
    }
    let gap = (0.55f32, 1.55f32);
    g.mat(Mat::Plaster, [0.70, 0.67, 0.61]);
    g.at(v3(0.0, 0.0, -hz - 0.08), |g| g.wall(-hx - 0.16, hx, -0.2, h, 0.15, &[Hole { x: (gap.0 + gap.1) * 0.5, w: gap.1 - gap.0, sill: 0.0, spring: 2.22, rise: 0.0 }]));
    g.place(v3(-hx - 0.08, 0.0, 0.0), Quat::from_rotation_y(FRAC_PI_2), |g| g.wall(-hz, hz, -0.2, h, 0.15, &[Hole { x: -0.2, w: 1.1, sill: 0.95, spring: 2.35, rise: 0.0 }]));
    g.at(v3(0.0, 0.0, -hz), |g| paper(g, -hx, hx, Some(gap)));
    g.place(v3(-hx, 0.0, 0.0), Quat::from_rotation_y(FRAC_PI_2), |g| paper(g, -hz, -0.75, None));
    g.place(v3(-hx, 0.0, 0.0), Quat::from_rotation_y(FRAC_PI_2), |g| paper(g, 0.35, hz, None));
    // Its window, sash up, with curtains.
    g.place(v3(-hx, 0.0, 0.0), Quat::from_rotation_y(FRAC_PI_2), |g| {
        g.mat(Mat::Wood, [0.84, 0.82, 0.74]);
        for (a, b) in [(v2(-0.80, 0.90), v2(0.40, 0.98)), (v2(-0.80, 2.32), v2(0.40, 2.42)), (v2(-0.80, 0.9), v2(-0.70, 2.4)), (v2(0.30, 0.9), v2(0.40, 2.4)), (v2(-0.70, 1.62), v2(0.30, 1.67)), (v2(-0.22, 1.65), v2(-0.18, 2.34))] {
            g.bevel(v3(a.x, a.y, -0.10), v3(b.x, b.y, 0.045), 0.010);
        }
        for s in [-1.0f32, 1.0] {
            let c = -0.2 + s * 0.80;
            g.mat(Mat::Cloth, [0.54, 0.20, 0.16]);
            g.sheet(16, 6, |i, j| {
                let (u, v) = (i as f32 / 16.0, j as f32 / 6.0);
                let f = (u * TAU * 3.5).sin();
                (v3(c + (u - 0.5) * (0.42 - 0.10 * v), 0.35 + 2.20 * v, 0.11 + 0.035 * f), v3(-(u * TAU * 3.5).cos() * 0.7, 0.0, 1.0).normalize(), v2(u * 0.5, v * 2.2))
            });
        }
        g.mat(Mat::Gilt, props::BRASS);
        g.bar(v3(-1.35, 2.56, 0.11), v3(0.95, 2.56, 0.11), 0.016, 0.016, 8);
    });
    one_rug(g, v2(-1.3, -0.4), v2(1.1, 1.4), 0.012, [0.80, 0.90, 1.0]);
    // A bed, turned down on one side.
    g.at(v3(-1.35, 0.0, -1.15), |g| {
        let (w, l) = (0.80, 1.05);
        g.mat(Mat::Gilt, shade(props::BRASS, 0.95));
        for z in [-l, l] {
            let top = if z < 0.0 { 1.22 } else { 0.86 };
            for s in [-1.0f32, 1.0] {
                g.bar(v3(s * w, 0.0, z), v3(s * w, top, z), 0.024, 0.024, 10);
                g.at(v3(s * w, top + 0.03, z), |g| g.with(Affine3A::from_scale(Vec3::splat(0.042)), |g| figures::ball(g, 12)));
            }
            for y in [0.42, top - 0.06] {
                g.bar(v3(-w, y, z), v3(w, y, z), 0.015, 0.015, 8);
            }
            for k in 1..8 {
                let x = -w + 2.0 * w * k as f32 / 8.0;
                g.bar(v3(x, 0.42, z), v3(x, top - 0.06, z), 0.008, 0.008, 6);
            }
        }
        g.mat(Mat::Cloth, [0.88, 0.86, 0.80]);
        g.bevel(v3(-w + 0.02, 0.30, -l + 0.03), v3(w - 0.02, 0.56, l - 0.03), 0.06);
        g.mat(Mat::Cloth, [0.94, 0.93, 0.89]);
        for s in [-1.0f32, 1.0] {
            g.place(v3(s * 0.38, 0.62, -l + 0.28), Quat::from_rotation_x(0.22), |g| g.with(Affine3A::from_scale(v3(0.33, 0.095, 0.20)), |g| figures::ball(g, 20)));
        }
        g.mat(Mat::Cloth, [0.44, 0.12, 0.11]);
        g.bevel(v3(-w - 0.015, 0.36, -0.28), v3(w + 0.015, 0.60, l - 0.02), 0.05);
        // The corner folded back.
        g.mat(Mat::Cloth, [0.94, 0.93, 0.89]);
        g.bevel(v3(-w - 0.018, 0.40, -0.44), v3(w + 0.018, 0.612, -0.24), 0.03);
        g.with(Affine3A::from_translation(v3(0.0, 0.606, 0.0)), |g| g.prism(&[v2(0.05, 0.27), v2(w, 0.27), v2(w, -0.38)].map(|p| v2(p.x, p.y)), 0.0, 0.020));
    });
    // By the bed: a small table, a lamp, a book face down, a glass.
    g.at(v3(-0.22, 0.0, -1.95), |g| {
        g.mat(Mat::Panel, shade(OAK, 0.8));
        g.bevel(v3(-0.24, 0.56, -0.22), v3(0.24, 0.60, 0.22), 0.010);
        g.bevel(v3(-0.21, 0.40, -0.19), v3(0.21, 0.56, 0.19), 0.006);
        for s in [-1.0f32, 1.0] {
            for t in [-1.0f32, 1.0] {
                g.bar(v3(s * 0.20, 0.0, t * 0.18), v3(s * 0.18, 0.41, t * 0.16), 0.011, 0.019, 8);
            }
        }
        g.mat(Mat::Leather, [0.16, 0.24, 0.17]);
        g.place(v3(0.12, 0.60, 0.10), Quat::from_rotation_y(0.4), |g| g.prism(&[v2(-0.085, 0.0), v2(0.0, 0.0), v2(0.085, 0.0), v2(0.0, 0.035)].map(|p| v2(p.x, p.y)), 0.0, 0.0001));
        g.place(v3(0.12, 0.60, 0.10), Quat::from_rotation_y(0.4), |g| {
            for s in [-1.0f32, 1.0] {
                g.place(v3(0.0, 0.038, 0.0), Quat::from_rotation_z(-s * 0.42), |g| g.boxy(v3((s * 0.10).min(0.0), -0.007, -0.075), v3((s * 0.10).max(0.0), 0.0, 0.075)));
            }
        });
        g.mat(Mat::Gilt, props::BRASS);
        g.at(v3(-0.08, 0.60, -0.04), |g| {
            g.lathe(&[v2(0.0, 0.0), v2(0.075, 0.0), v2(0.078, 0.012), v2(0.03, 0.03), v2(0.014, 0.07), v2(0.026, 0.13), v2(0.014, 0.19), v2(0.012, 0.27), v2(0.0, 0.27)], 18);
            g.mat(Mat::Wax, [1.0, 0.84, 0.60]);
            g.lathe(&[v2(0.155, 0.22), v2(0.085, 0.42)], 28);
            g.lathe(&[v2(0.083, 0.42), v2(0.153, 0.22)], 28);
        });
    });
    // Slippers, together, and a picture hung straight.
    for e in [-1.0f32, 1.0] {
        g.mat(Mat::Cloth, [0.50, 0.14, 0.12]);
        g.at(v3(-0.30 + e * 0.065, 0.012, -0.55), |g| g.with(Affine3A::from_scale(v3(0.045, 0.040, 0.125)), |g| figures::ball(g, 12)));
    }
    g.place(v3(-0.55, 1.95, -hz + 0.01), Quat::IDENTITY, |g| {
        g.mat(Mat::Gilt, shade(props::BRASS, 0.8));
        for (a, b) in [(v2(-0.42, -0.32), v2(0.42, -0.26)), (v2(-0.42, 0.26), v2(0.42, 0.32)), (v2(-0.42, -0.26), v2(-0.36, 0.26)), (v2(0.36, -0.26), v2(0.42, 0.26))] {
            g.bevel(a.extend(0.0), b.extend(0.045), 0.012);
        }
        // A tower in it, and the picture the right way up with the room.
        g.mat(Mat::Paper, [0.50, 0.56, 0.60]);
        g.quad(v3(-0.36, -0.26, 0.012), v3(0.36, -0.26, 0.012), v3(0.36, 0.26, 0.012), v3(-0.36, 0.26, 0.012));
        g.mat(Mat::Paper, [0.20, 0.18, 0.17]);
        g.quad(v3(-0.36, -0.26, 0.014), v3(0.36, -0.26, 0.014), v3(0.36, -0.15, 0.014), v3(-0.36, -0.12, 0.014));
        g.quad(v3(0.02, -0.16, 0.0145), v3(0.13, -0.16, 0.0145), v3(0.10, 0.26, 0.0145), v3(0.05, 0.26, 0.0145));
    });
    g.place(v3(1.75, 0.0, 0.75), Quat::from_rotation_y(-2.3), armchair);
    // Where the lamp's light is.
    v3(-0.30, 0.90, -1.99)
}

/// One whole carpet from `lo` to `hi` on the floor at y = 0, `t` thick, its
/// longer side along the longer side. The picture is a single carpet, so it is
/// drawn out to fit and never laid twice.
pub fn one_rug(g: &mut Geo, lo: Vec2, hi: Vec2, t: f32, tint: Tint) {
    g.mat(Mat::Cloth, [0.30 * tint[0], 0.07 * tint[1], 0.07 * tint[2]]);
    g.boxy(v3(lo.x, 0.0, lo.y), v3(hi.x, t - 0.001, hi.y));
    g.mat(Mat::Rug, tint);
    let (d, wide) = (hi - lo, hi.x - lo.x > hi.y - lo.y);
    g.sheet(1, 1, |i, j| {
        let (a, b) = (i as f32, 1.0 - j as f32);
        (v3(lo.x + d.x * a, t, lo.y + d.y * b), Vec3::Y, if wide { v2(b, a) } else { v2(a, 1.0 - b) })
    });
}

/// Upholstery: a box with round edges, `crown` of it risen in the middle of
/// each pair of sides.
pub fn stuffed(g: &mut Geo, lo: Vec3, hi: Vec3, r: f32, crown: Vec3) {
    const EDGE: usize = 4;
    const MID: usize = 5;
    let (c, inner) = ((lo + hi) * 0.5, (hi - lo) * 0.5 - Vec3::splat(r));
    // Round one edge, over the middle, and round the other: how far along the
    // flat part (-1 to 1), and how far turned from facing straight out.
    let steps: Vec<(f32, f32)> = (0..=EDGE)
        .map(|k| (-1.0, k as f32 / EDGE as f32 - 1.0))
        .chain((1..MID).map(|k| (2.0 * k as f32 / MID as f32 - 1.0, 0.0)))
        .chain((0..=EDGE).map(|k| (1.0, k as f32 / EDGE as f32)))
        .collect();
    let n = steps.len() - 1;
    let ax = [Vec3::X, Vec3::Y, Vec3::Z];
    for k in 0..3 {
        for s in [-1.0f32, 1.0] {
            let (out, u, v) = (ax[k] * s, ax[(k + 1) % 3] * s, ax[(k + 2) % 3]);
            let (eu, ev, rise) = (inner[(k + 1) % 3], inner[(k + 2) % 3], crown[k]);
            g.sheet(n, n, |i, j| {
                let ((a, ta), (b, tb)) = (steps[i], steps[j]);
                let turned = out + u * (ta * FRAC_PI_4).tan() + v * (tb * FRAC_PI_4).tan();
                let hump = |t: f32| (1.0 - t * t).powi(2);
                let slope = |t: f32| -4.0 * t * (1.0 - t * t);
                let lean = u * (rise * slope(a) * hump(b) / eu.max(0.01)) + v * (rise * slope(b) * hump(a) / ev.max(0.01));
                let d = turned.normalize();
                let p = c + out * (inner[k] + rise * hump(a) * hump(b)) + u * eu * a + v * ev * b + d * r;
                (p, (d - lean).normalize(), v2(a * eu + ta * r * 0.8, b * ev + tb * r * 0.8))
            });
        }
    }
}

/// Deep buttoning on a panel from `lo` to `hi` that faces +z: the leather is
/// drawn in at every button, and folds from one to the next.
fn buttoned(g: &mut Geo, lo: Vec2, hi: Vec2, across: f32, up: f32, deep: f32) {
    let mid = (lo + hi) * 0.5;
    let f = |x: f32, y: f32| {
        let (p, q) = ((x - mid.x) / across + (y - mid.y) / up, (x - mid.x) / across - (y - mid.y) / up);
        let puff = ((p * PI).sin().abs() * (q * PI).sin().abs()).powf(0.55);
        // Flat again where it is nailed down round the edge.
        let rim = ((x - lo.x).min(hi.x - x).min(y - lo.y).min(hi.y - y) / 0.05).clamp(0.0, 1.0);
        deep * (0.25 + 0.75 * puff) * (rim * (2.0 - rim)).sqrt()
    };
    // One patch to each diamond, so that its edges lie along the folds.
    const N: usize = 8;
    let reach = ((hi.x - lo.x) / across + (hi.y - lo.y) / up).ceil() as i32 / 2 + 1;
    for a in -reach..reach {
        for b in -reach..reach {
            let at = |s: f32, t: f32| {
                let (p, q) = (a as f32 + s, b as f32 + t);
                mid + v2((p + q) * 0.5 * across, (p - q) * 0.5 * up)
            };
            let c = at(0.5, 0.5);
            if c.x < lo.x - across * 0.5 || c.x > hi.x + across * 0.5 || c.y < lo.y - up * 0.5 || c.y > hi.y + up * 0.5 {
                continue;
            }
            g.sheet(N, N, |i, j| {
                // From one fold to the next the leather runs the other way.
                let (s, t) = (j as f32 / N as f32, i as f32 / N as f32);
                let w = at(s, t).clamp(lo, hi);
                let k = at(s.clamp(0.06, 0.94), t.clamp(0.06, 0.94)).clamp(lo, hi);
                let e = 0.004;
                let n = v3(f(k.x - e, k.y) - f(k.x + e, k.y), f(k.x, k.y - e) - f(k.x, k.y + e), 2.0 * e);
                (v3(w.x, w.y, f(w.x, w.y)), n.normalize(), w)
            });
        }
    }
}

/// A buttoned armchair, facing +z.
pub fn armchair(g: &mut Geo) {
    let c = [0.20, 0.30, 0.22];
    let brass = shade(props::BRASS, 0.75);
    g.mat(Mat::Leather, c);
    stuffed(g, v3(-0.40, 0.16, -0.38), v3(0.40, 0.34, 0.385), 0.035, v3(0.0, 0.0, 0.012));
    g.mat(Mat::Leather, shade(c, 1.12));
    stuffed(g, v3(-0.262, 0.325, -0.26), v3(0.262, 0.455, 0.425), 0.045, v3(0.0, 0.028, 0.018));
    // Piping along the cushion's seams.
    g.mat(Mat::Leather, shade(c, 0.70));
    for y in [0.355f32, 0.432] {
        let (x, z0, z1, r) = (0.262f32, -0.20f32, 0.427f32, 0.045f32);
        let path: Vec<Vec3> = [(v3(x - 0.002, y, z0), v3(x - 0.002, y, z1 - r)), (v3(-x + 0.002, y, z1 - r), v3(-x + 0.002, y, z0))]
            .into_iter()
            .enumerate()
            .flat_map(|(side, (a, b))| {
                let bend = (1..6).map(move |k| {
                    let t = FRAC_PI_2 * k as f32 / 6.0;
                    if side == 0 { v3(x - r + r * t.cos(), y, z1 - r + r * t.sin()) } else { v3(-x + r - r * t.sin(), y, z1 - r + r * t.cos()) }
                });
                let bend: Vec<Vec3> = bend.collect();
                if side == 0 { [vec![a, b], bend, vec![v3(x - r, y, z1)]].concat() } else { [vec![v3(-x + r, y, z1)], bend, vec![a, b]].concat() }
            })
            .collect();
        g.sweep(&ngon(6, 0.0055, 0.0), &path, Vec3::Y, false, true);
    }
    // The back leans, and is buttoned.
    g.place(v3(0.0, 0.30, -0.30), Quat::from_rotation_x(-0.16), |g| {
        g.mat(Mat::Leather, c);
        stuffed(g, v3(-0.395, 0.0, -0.105), v3(0.395, 0.80, 0.050), 0.068, v3(0.0, 0.020, 0.0));
        g.mat(Mat::Leather, shade(c, 1.08));
        let (lo, hi, across, up) = (v2(-0.325, 0.10), v2(0.325, 0.75), 0.185f32, 0.250f32);
        g.at(v3(0.0, 0.0, 0.046), |g| buttoned(g, lo, hi, across, up, 0.042));
        g.mat(Mat::Leather, shade(c, 0.85));
        let mid = (lo + hi) * 0.5;
        for i in -3i32..=3 {
            for j in -2i32..=2 {
                let (x, y) = (across * 0.5 * i as f32, up * 0.5 * j as f32);
                if (i + j).rem_euclid(2) == 0 && x.abs() < 0.29 && y.abs() < 0.29 {
                    g.at(v3(mid.x + x, mid.y + y, 0.056), |g| g.with(Affine3A::from_scale(v3(0.013, 0.013, 0.008)), |g| figures::ball(g, 12)));
                }
            }
        }
    });
    for s in [-1.0f32, 1.0] {
        let span = |a: f32, b: f32| ((s * a).min(s * b), (s * a).max(s * b));
        g.mat(Mat::Leather, c);
        let (a, b) = span(0.268, 0.425);
        stuffed(g, v3(a, 0.18, -0.34), v3(b, 0.56, 0.390), 0.030, v3(0.010, 0.0, 0.0));
        // The arm rolls over outwards, and has a round face to it.
        let (a, b) = span(0.255, 0.465);
        stuffed(g, v3(a, 0.435, -0.33), v3(b, 0.605, 0.410), 0.078, v3(0.0, 0.006, 0.006));
        g.mat(Mat::Gilt, brass);
        for k in 0..9 {
            let y = 0.205 + 0.026 * k as f32;
            for x in [0.292f32, 0.402] {
                g.at(v3(s * x, y, 0.390), |g| g.with(Affine3A::from_scale(v3(0.0065, 0.0065, 0.004)), |g| figures::ball(g, 8)));
            }
        }
        g.mat(Mat::Panel, shade(OAK, 0.6));
        for z in [-0.30f32, 0.32] {
            g.at(v3(s * 0.34, 0.0, z), |g| g.lathe(&[v2(0.0, 0.0), v2(0.016, 0.0), v2(0.021, 0.012), v2(0.018, 0.026), v2(0.030, 0.075), v2(0.040, 0.125), v2(0.036, 0.150), v2(0.043, 0.17), v2(0.0, 0.17)], 16));
        }
    }
}

/// A suitcase that has come open, and what was in it.
pub fn suitcase(g: &mut Geo) {
    let c = [0.42, 0.26, 0.15];
    for (tilt, up) in [(0.0f32, 1.0f32), (-1.9, -1.0)] {
        g.place(v3(0.0, 0.0, -0.20), Quat::from_rotation_x(tilt), |g| g.at(v3(0.0, 0.0, 0.20), |g| {
            g.mat(Mat::Leather, c);
            let y = 0.10 * up;
            let (lo, hi) = (y.min(0.0), y.max(0.0));
            g.bevel(v3(-0.36, if up > 0.0 { -0.012 } else { hi - 0.012 }, -0.20), v3(0.36, if up > 0.0 { 0.0 } else { hi }, 0.20), 0.004);
            for (a, b) in [(v2(-0.36, -0.20), v2(0.36, -0.188)), (v2(-0.36, 0.188), v2(0.36, 0.20)), (v2(-0.36, -0.188), v2(-0.348, 0.188)), (v2(0.348, -0.188), v2(0.36, 0.188))] {
                g.boxy(v3(a.x, lo, a.y), v3(b.x, hi, b.y));
            }
            g.mat(Mat::Gilt, props::BRASS);
            for x in [-0.33f32, 0.33] {
                for z in [-0.175f32, 0.175] {
                    g.at(v3(x, y * 0.5, z * 1.1), |g| g.with(Affine3A::from_scale(Vec3::splat(0.03)), |g| figures::ball(g, 8)));
                }
            }
        }));
    }
    let mut r = Rng::new(31);
    for (k, t) in [[0.90, 0.88, 0.82], [0.60, 0.66, 0.78], [0.90, 0.86, 0.74], [0.38, 0.12, 0.12]].into_iter().enumerate() {
        g.mat(Mat::Cloth, t);
        g.place(v3(r.s() * 0.5, 0.35 + 0.30 * k as f32, r.s() * 0.4), Quat::from_euler(glam::EulerRot::XYZ, r.s(), r.f() * 3.0, r.s()), |g| {
            g.sheet(10, 10, |i, j| {
                let (u, v) = (i as f32 / 10.0 - 0.5, j as f32 / 10.0 - 0.5);
                let f = |u: f32, v: f32| 0.05 * (u * 9.0 + k as f32).sin() + 0.045 * (v * 7.0 + u * 4.0).cos();
                let e = 0.02;
                let n = v3(-(f(u + e, v) - f(u - e, v)) / (2.0 * e), 1.0, -(f(u, v + e) - f(u, v - e)) / (2.0 * e)).normalize();
                (v3(u * 0.55, f(u, v), v * 0.70), n, v2(u, v))
            });
        });
    }
}

/// A bath on four feet, with its taps.
fn bath(g: &mut Geo) {
    g.with(Affine3A::from_scale(v3(1.0, 1.0, 2.1)), |g| {
        g.mat(Mat::Marble, [0.90, 0.90, 0.88]);
        g.lathe(&[v2(0.0, 0.14), v2(0.24, 0.15), v2(0.33, 0.24), v2(0.375, 0.42), v2(0.39, 0.57), v2(0.42, 0.59), v2(0.42, 0.615), v2(0.38, 0.61), v2(0.355, 0.44), v2(0.31, 0.27), v2(0.22, 0.19), v2(0.0, 0.18)], 40);
    });
    g.mat(Mat::Gilt, props::BRASS);
    for (x, z) in [(-0.24f32, -0.45f32), (0.24, -0.45), (-0.24, 0.45), (0.24, 0.45)] {
        g.at(v3(x, 0.0, z), |g| g.lathe(&[v2(0.0, 0.0), v2(0.045, 0.0), v2(0.05, 0.03), v2(0.025, 0.08), v2(0.05, 0.17), v2(0.06, 0.24), v2(0.0, 0.26)], 12));
    }
    for x in [-0.07f32, 0.07] {
        g.bar(v3(x, 0.55, -0.86), v3(x, 0.74, -0.86), 0.014, 0.014, 8);
        g.bar(v3(x - 0.035, 0.75, -0.86), v3(x + 0.035, 0.75, -0.86), 0.008, 0.008, 6);
        g.bar(v3(x, 0.75, -0.895), v3(x, 0.75, -0.825), 0.008, 0.008, 6);
    }
    let p = [v3(0.0, 0.70, -0.86), v3(0.0, 0.78, -0.85), v3(0.0, 0.79, -0.76), v3(0.0, 0.72, -0.72)];
    g.sweep(&ngon(9, 0.016, 0.0), &p, Vec3::X, false, true);
}

pub fn stars(w: &mut World) -> AreaBuilder {
    let mut b = AreaBuilder::new("stars", "");
    b.a.env = Env {
        sun_dir: v3(-0.55, 0.35, 0.75).normalize(),
        sun: v3(0.55, 0.70, 1.0) * 0.55,
        sky: true,
        stars: 0.30,
        zenith: v3(0.0006, 0.0008, 0.0016),
        horizon: v3(0.0006, 0.0008, 0.0016),
        ambient_up: v3(0.045, 0.052, 0.080),
        ambient_down: v3(0.036, 0.038, 0.058),
        exposure: 3.2,
        shadow_range: 40.0,
        echo: 0.0,
        motes: 0.0,
        air: 60000.0,
        ..Default::default()
    };
    b.a.open_sky = true;
    b.ghost("rails among the stars", Support::Floats, |g| {
        rails(g, VOID, HATCH);
        // Hoops that keep the four of them the same distance apart.
        let brass = shade(props::BRASS, 0.8);
        for k in 0..10 {
            let y = VOID + 6.5 + 6.6 * k as f32;
            for s in 0..4 {
                let p = wall(s);
                g.place(p.p, p.q, |g| {
                    g.mat(Mat::Iron, [0.30, 0.285, 0.275]);
                    g.bevel(v3(-SH - 0.12, y - 0.05, -0.13), v3(SH + 0.12, y + 0.05, -0.05), 0.012);
                    g.mat(Mat::Gilt, brass);
                    g.place(v3(0.0, y, -0.05), Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.02), v2(0.11, -0.02), v2(0.12, 0.0), v2(0.10, 0.02), v2(0.0, 0.03)], 18));
                });
            }
        }
    });
    // The end of the stone shaft, and further up a square of stone with
    // daylight in it.
    b.ghost("where the shaft ends", Support::Floats, |g| {
        let mut r = Rng::new(5);
        for (y0, y1, o) in [(VOID - 9.0, VOID, 0.85f32), (HATCH, HATCH + 1.6, 1.15)] {
            for k in 0..4 {
                let p = wall(k);
                g.mat(Mat::Ashlar, shade(STONE, 0.95));
                g.place(p.p, p.q, |g| {
                    g.boxy(v3(-SH - o, y0, -o), v3(SH + o, y1, 0.0));
                    g.mat(Mat::Carved, shade(STONE, 1.1));
                    let lip = if y1 > HATCH { y0 } else { y1 };
                    g.bevel(v3(-SH - o - 0.16, lip - 0.02, -o - 0.16), v3(SH + o + 0.16, lip + 0.36, -0.01), 0.06);
                    if y1 <= VOID {
                        // Broken away below, course by course.
                        for i in 0..12 {
                            let x = -SH - o + (2.0 * (SH + o)) * i as f32 / 12.0;
                            let h = r.range(0.2, 2.4);
                            g.mat(Mat::Ashlar, shade(STONE, 0.9));
                            g.boxy(v3(x + 0.01, y0 - h, -o + 0.03), v3(x + 2.0 * (SH + o) / 12.0 - 0.01, y0 + 0.01, -0.05));
                        }
                    }
                });
            }
        }
    });
    hatch(&mut b, "down", VOID, false);
    hatch(&mut b, "up", HATCH, true);

    // Everything that has come adrift, each turning in its own time.
    let mut lamp = Vec3::ZERO;
    let drift = |w: &mut World, id: &'static str, at: Vec3, q: Quat, motion: Motion, f: &mut dyn FnMut(&mut Geo)| {
        let mut g = Geo::default();
        f(&mut g);
        w.meshes.push(g.mesh);
        let mesh = w.meshes.len() - 1;
        w.parts.push(Part { on: None, id, area: 3, pose: Iso::new(at, q), mesh, hull: None, solid: false, motion, by: Drive::Flag("ascend"), speed: 1.0 / chamber::RIDE, noise: Noise::None, plumb: false, flies: false });
        w.parts.len() - 1
    };
    // Open sides towards the car as it goes by, two thirds of the way up.
    let over = Quat::from_rotation_y(2.30) * Quat::from_rotation_z(PI - 0.12);
    let turn = |axis: Vec3, angle: f32| Motion::Turn { axis: axis.normalize(), angle };
    let room = drift(w, "bedroom", v3(-5.0, 227.5, -17.9), over, turn(v3(0.05, 1.0, 0.08), 1.5), &mut |g| g.at(v3(0.0, -1.5, 0.0), |g| lamp = bedroom(g) - Vec3::Y * 1.5));
    w.wicks.push(WickDef { id: "bedside".into(), area: 3, pos: lamp, body: None, part: Some(room), fuel: Fuel::Lamp, lit: true, shadow: true, mesh: None });
    let tumble = |a: f32, b: f32, c: f32| Quat::from_euler(glam::EulerRot::YXZ, a, b, c);
    drift(w, "adrift-1", v3(5.4, 207.0, -15.2), tumble(0.5, 2.4, 0.6), turn(v3(0.4, 1.0, 0.2), 11.2), &mut |g| g.at(v3(0.0, -0.45, 0.0), chair));
    drift(w, "adrift-2", v3(6.6, 223.0, -14.5), tumble(2.1, 0.5, 0.3), turn(v3(0.2, 0.5, 0.9), 5.6), &mut |g| g.at(v3(0.0, -0.3, 0.0), suitcase));
    drift(w, "adrift-3", v3(7.2, 243.0, -18.0), tumble(0.9, 0.7, -0.5), turn(v3(1.0, 0.3, 0.1), 4.2), &mut |g| g.at(v3(0.0, -0.35, 0.0), bath));
    drift(w, "adrift-4", v3(-5.6, 249.0, -16.6), tumble(0.6, -0.4, 0.5), turn(v3(0.1, 1.0, 0.5), 6.3), &mut |g| {
        // A long-case clock, stopped where they all are.
        g.mat(Mat::Panel, shade(OAK, 0.75));
        g.bevel(v3(-0.24, -1.10, -0.16), v3(0.24, -0.62, 0.16), 0.02);
        g.bevel(v3(-0.18, -0.64, -0.13), v3(0.18, 0.42, 0.13), 0.015);
        g.bevel(v3(-0.25, 0.40, -0.16), v3(0.25, 0.98, 0.16), 0.02);
        g.bevel(v3(-0.29, 0.96, -0.19), v3(0.29, 1.05, 0.19), 0.02);
        g.mat(Mat::Ash, [0.05, 0.04, 0.04]);
        g.boxy(v3(-0.10, -0.50, 0.128), v3(0.10, 0.28, 0.133));
        g.mat(Mat::Gilt, props::BRASS);
        g.bar(v3(0.0, 0.25, 0.14), v3(0.03, -0.28, 0.14), 0.005, 0.005, 6);
        g.place(v3(0.032, -0.32, 0.14), Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.01), v2(0.06, 0.0), v2(0.0, 0.012)], 18));
        g.at(v3(0.0, 0.69, 0.158), |g| stacks::clock(g, 0.19, 7.2, 12.0));
    });
    drift(w, "adrift-5", v3(4.8, 236.5, -7.2), tumble(3.6, 0.9, 0.2), turn(v3(0.3, 1.0, -0.4), 8.4), &mut |g| {
        // An umbrella, open.
        let n = 8;
        for k in 0..n {
            let (a, c) = (TAU * k as f32 / n as f32, TAU * (k + 1) as f32 / n as f32);
            let p = |t: f32, a: f32| v3(a.cos() * 0.62 * (t * FRAC_PI_2).sin(), 0.36 * (t * FRAC_PI_2).cos(), a.sin() * 0.62 * (t * FRAC_PI_2).sin());
            for i in 0..6 {
                let (s, t) = (i as f32 / 6.0, (i + 1) as f32 / 6.0);
                g.mat(Mat::Cloth, [0.09, 0.09, 0.12]);
                g.quad(p(s, c), p(s, a), p(t, a), p(t, c));
                g.quad(p(t, c) - Vec3::Y * 0.004, p(t, a) - Vec3::Y * 0.004, p(s, a) - Vec3::Y * 0.004, p(s, c) - Vec3::Y * 0.004);
            }
            g.mat(Mat::Iron, BLACK);
            g.bar(p(1.0, a), v3(0.0, 0.16, 0.0), 0.003, 0.003, 4);
        }
        g.mat(Mat::Panel, shade(OAK, 0.7));
        g.bar(v3(0.0, -0.44, 0.0), v3(0.0, 0.44, 0.0), 0.009, 0.007, 8);
        let h: Vec<Vec3> = (0..=8).map(|i| { let a = PI * i as f32 / 8.0; v3(0.05 - a.cos() * 0.05, -0.44 - a.sin() * 0.06, 0.0) }).collect();
        g.sweep(&ngon(7, 0.011, 0.0), &h, Vec3::Z, false, true);
    });
    drift(w, "adrift-6", v3(-6.0, 209.5, -8.6), tumble(1.0, 0.3, 0.8), turn(v3(0.7, 0.6, 0.1), 3.5), &mut |g| {
        // Seven steps, off the middle of a staircase.
        for k in 0..7 {
            let (y, z) = (-0.6 + 0.18 * k as f32, 0.9 - 0.28 * k as f32);
            g.mat(Mat::Panel, shade(OAK, 0.8));
            g.bevel(v3(-0.75, y - 0.03, z - 0.30), v3(0.75, y, z + 0.02), 0.008);
            g.mat(Mat::Wood, [0.82, 0.80, 0.72]);
            g.boxy(v3(-0.72, y - 0.18, z - 0.012), v3(0.72, y - 0.03, z));
            g.mat(Mat::Rug, [1.0, 0.95, 0.9]);
            g.boxy(v3(-0.42, y, z - 0.29), v3(0.42, y + 0.008, z + 0.028));
            g.boxy(v3(-0.42, y - 0.18, z), v3(0.42, y + 0.006, z + 0.009));
        }
        let rail: Vec<Vec3> = (0..=6).map(|k| v3(0.68, 0.32 + 0.18 * k as f32, 0.76 - 0.28 * k as f32)).collect();
        g.mat(Mat::Panel, shade(OAK, 1.05));
        g.sweep(&[v2(-0.03, -0.025), v2(0.03, -0.025), v2(0.03, 0.025), v2(-0.03, 0.025)], &rail, Vec3::Y, false, true);
        for k in 0..7 {
            g.bar(v3(0.68, -0.6 + 0.18 * k as f32, 0.76 - 0.28 * k as f32), v3(0.68, 0.31 + 0.18 * k as f32, 0.76 - 0.28 * k as f32), 0.012, 0.012, 6);
        }
    });
    // Pages of something, strung out in a long curve.
    b.ghost("pages adrift", Support::Floats, |g| {
        let mut r = Rng::new(712);
        for k in 0..70 {
            let t = k as f32 / 70.0;
            let a = 2.2 + 3.4 * t;
            let d = 5.0 + 5.5 * t + r.s() * 0.9;
            let p = C + v3(a.cos() * d, 0.0, a.sin() * d) + Vec3::Y * (213.0 + 36.0 * t + r.s() * 1.2);
            g.place(p, Quat::from_euler(glam::EulerRot::XYZ, r.f() * TAU, r.f() * TAU, r.f() * TAU), |g| {
                g.mat(Mat::Paper, shade([0.90, 0.86, 0.76], r.range(0.8, 1.05)));
                let c = r.range(0.01, 0.05);
                g.sheet(4, 1, |i, j| { let u = i as f32 / 4.0; (v3(-0.105 + 0.21 * u, c * (PI * u).sin(), -0.15 + 0.30 * j as f32), v3(-c * 12.0 * (PI * u).cos(), 1.0, 0.0).normalize(), v2(u * 0.2, j as f32 * 0.3)) });
            });
        }
    });
    b.a.spawn = Iso::yaw(C + Vec3::Y * (VOID + 3.0), 0.0);
    b.a.floor = VOID - 40.0;
    let _ = (chamber::DECK, facing(Vec3::ZERO, Vec3::Z));
    b
}
