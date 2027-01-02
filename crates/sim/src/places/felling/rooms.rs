//! What is wanted indoors: a hearth, shelves, a rug, a bed and a door.

use crate::geo::*;
use crate::level::*;
use crate::places::exchange::town::knob;
use crate::places::gothic::{shade, Tint};
use crate::places::greenwood::houses::{BEAM, DOOR};
use crate::places::lodging::fittings;
use crate::rng::Rng;
use crate::world::World;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::PI;

pub const WALLS: Tint = [0.66, 0.57, 0.43];

/// One broad leaf, both sides of it: out along `out` from `at`, curling up by
/// `curl` of its length, and dished.
pub fn frond(g: &mut Geo, at: Vec3, out: Vec3, l: f32, wide: f32, curl: f32) {
    let out = out.normalize();
    let side = out.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = side.cross(out);
    let p = |i: usize, j: usize| {
        let (u, v) = (i as f32 / 4.0, j as f32 / 2.0 - 1.0);
        let half = wide * (PI * (0.10 + 0.84 * u)).sin().max(0.08);
        at + out * l * u + side * v * half + up * (l * curl * u * u + half * 0.45 * v * v)
    };
    for i in 0..4 {
        for j in 0..4 {
            let q = [p(i, j), p(i, j + 1), p(i + 1, j + 1), p(i + 1, j)];
            g.quad(q[0], q[1], q[2], q[3]);
            g.quad(q[3], q[2], q[1], q[0]);
        }
    }
}

/// The leaf of either door, hinge at the origin, reaching along +x, its
/// outside at +z.
pub fn leaf(paint: Tint) -> Mesh {
    let mut g = Geo::default();
    let (w, h) = (DOOR.w - 0.012, (DOOR.spring - DOOR.sill) - 0.01);
    let n = 7;
    for k in 0..n {
        let (a, b) = (w * k as f32 / n as f32, w * (k + 1) as f32 / n as f32);
        g.mat(Mat::Wood, shade(paint, 0.94 + 0.04 * (k % 3) as f32));
        g.bevel(v3(a + 0.002, 0.006, -0.028), v3(b - 0.002, h, 0.022), 0.006);
    }
    // So that nothing shows between them.
    g.mat(Mat::Wood, shade(paint, 0.5));
    g.boxy(v3(0.004, 0.010, -0.012), v3(w - 0.004, h - 0.004, 0.004));
    g.mat(Mat::Iron, [0.22, 0.22, 0.21]);
    for y in [0.35f32, h - 0.35] {
        g.bevel(v3(0.02, y - 0.03, 0.020), v3(w * 0.7, y + 0.03, 0.036), 0.003);
        g.mat(Mat::Wood, shade(paint, 0.8));
        g.bevel(v3(0.05, y - 0.07, -0.056), v3(w - 0.05, y + 0.07, -0.026), 0.006);
        g.mat(Mat::Iron, [0.22, 0.22, 0.21]);
    }
    knob(&mut g, v3(w - 0.10, 1.04, 0.022));
    g.place(v3(w - 0.10, 1.04, -0.028), Quat::from_rotation_y(PI), |g| knob(g, Vec3::ZERO));
    g.mesh
}

/// A hearth in the back wall at z = 0, facing -z, with a small fire in it, and
/// its chimney up to a ceiling `high` off the floor.
pub fn hearth(g: &mut Geo, high: f32) {
    g.mat(Mat::Brick, [0.92, 0.84, 0.76]);
    for s in [-1.0f32, 1.0] {
        g.boxy(v3(s * 0.70 - 0.20, 0.0, -0.52), v3(s * 0.70 + 0.20, 1.32, 0.02));
    }
    g.boxy(v3(-0.52, 0.0, -0.10), v3(0.52, 1.32, 0.02));
    g.mat(Mat::Slate, [0.05, 0.045, 0.04]);
    g.quad(v3(0.50, 0.02, -0.105), v3(-0.50, 0.02, -0.105), v3(-0.50, 1.10, -0.105), v3(0.50, 1.10, -0.105));
    g.mat(Mat::Brick, [0.92, 0.84, 0.76]);
    g.boxy(v3(-0.52, 1.08, -0.52), v3(0.52, 1.34, 0.02));
    g.mat(fittings::SMOOTH, shade(WALLS, 0.94));
    g.boxy(v3(-0.80, 1.45, -0.44), v3(0.80, high + 0.02, 0.02));
    // Soot.
    g.mat(Mat::Slate, [0.07, 0.055, 0.045]);
    for s in [-1.0f32, 1.0] {
        let x = s * 0.497;
        let q = [v3(x, 0.02, -0.12), v3(x, 0.02, -0.50), v3(x, 1.09, -0.50), v3(x, 1.09, -0.12)];
        if s > 0.0 { g.quad(q[1], q[0], q[3], q[2]) } else { g.quad(q[0], q[1], q[2], q[3]) }
    }
    g.mat(Mat::Wood, shade(BEAM, 1.1));
    g.bevel(v3(-1.02, 1.32, -0.66), v3(1.02, 1.46, 0.02), 0.015);
    g.mat(Mat::Carved, [0.62, 0.57, 0.49]);
    g.bevel(v3(-1.0, -0.02, -0.98), v3(1.0, 0.045, -0.50), 0.012);
    g.boxy(v3(-0.50, 0.0, -0.52), v3(0.50, 0.045, -0.05));
    // Logs, and a kettle on a crane.
    for (k, (x, y, a)) in [(-0.09f32, 0.10f32, 0.22f32), (0.10, 0.10, -0.18), (0.0, 0.19, 0.05)].into_iter().enumerate() {
        g.mat(Mat::Bark, [0.16 + 0.03 * k as f32, 0.11, 0.08]);
        g.place(v3(x, y, -0.28), Quat::from_rotation_y(a), |g| g.bar(v3(-0.27, 0.0, 0.0), v3(0.27, 0.0, 0.0), 0.050, 0.044, 9));
    }
    g.mat(Mat::Iron, [0.13, 0.13, 0.135]);
    g.bar(v3(0.46, 1.00, -0.16), v3(0.17, 1.00, -0.25), 0.012, 0.012, 6);
    g.bar(v3(0.22, 1.00, -0.24), v3(0.22, 0.86, -0.24), 0.006, 0.006, 5);
    g.at(v3(0.22, 0.52, -0.24), |g| {
        g.lathe(&[v2(0.0, 0.0), v2(0.11, 0.0), v2(0.135, 0.05), v2(0.125, 0.14), v2(0.07, 0.19), v2(0.03, 0.20), v2(0.022, 0.225), v2(0.0, 0.235)], 20);
        let bail: Vec<Vec3> = (0..=10).map(|i| { let a = PI * i as f32 / 10.0; v3(0.115 * a.cos(), 0.15 + 0.19 * a.sin(), 0.0) }).collect();
        g.sweep(&ngon(5, 0.006, 0.0), &bail, Vec3::Z, false, true);
        g.bar(v3(-0.11, 0.09, 0.0), v3(-0.21, 0.17, 0.0), 0.022, 0.012, 7);
    });
}

/// Shelves against a wall at z = 0, facing +z, with books on them: `full` of
/// the way along each.
pub fn shelves(g: &mut Geo, wide: f32, high: f32, rows: usize, full: f32, seed: u64) {
    let mut r = Rng::new(seed);
    let deep = 0.24;
    let h = wide * 0.5;
    g.mat(Mat::Wood, shade(BEAM, 1.35));
    for s in [-1.0f32, 1.0] {
        g.bevel(v3(s * h - 0.018, 0.0, 0.0), v3(s * h + 0.018, high, deep), 0.004);
    }
    g.boxy(v3(-h, 0.0, 0.0), v3(h, high, 0.012));
    let pitch = (high - 0.10) / rows as f32;
    for k in 0..=rows {
        let y = 0.06 + pitch * k as f32;
        g.mat(Mat::Wood, shade(BEAM, 1.45));
        g.bevel(v3(-h, y - 0.012, 0.0), v3(h, y + 0.012, deep - 0.004), 0.004);
        if k == rows {
            break;
        }
        let (mut x, end) = (-h + 0.03, -h + 0.03 + (wide - 0.06) * (full * r.range(0.75, 1.15)).min(1.0));
        while x < end - 0.05 {
            let (t, tall, d) = (r.range(0.018, 0.044), pitch * r.range(0.62, 0.84), r.range(0.14, 0.18));
            let c: [Tint; 6] = [[0.30, 0.09, 0.07], [0.10, 0.17, 0.12], [0.11, 0.13, 0.24], [0.36, 0.25, 0.12], [0.20, 0.13, 0.09], [0.42, 0.37, 0.27]];
            g.mat(Mat::Leather, shade(c[r.int(6)], r.range(0.8, 1.2)));
            g.bevel(v3(x, y + 0.012, 0.02), v3(x + t - 0.0015, y + 0.012 + tall, 0.02 + d), 0.003);
            x += t;
        }
    }
}

/// A rag rug, `r` across half, wound out of whatever there was.
pub fn rug(g: &mut Geo, r: f32, long: f32, seed: u64) {
    let mut q = Rng::new(seed);
    let n = (r / 0.045) as usize;
    let dyes: [Tint; 6] = [[0.52, 0.17, 0.13], [0.66, 0.56, 0.38], [0.22, 0.30, 0.38], [0.36, 0.42, 0.28], [0.58, 0.36, 0.18], [0.40, 0.36, 0.32]];
    for k in 0..n {
        let (a, c) = (r * k as f32 / n as f32, r * (k + 1) as f32 / n as f32);
        g.mat(Mat::Cloth, shade(dyes[q.int(6)], q.range(0.85, 1.1)));
        g.with(Affine3A::from_scale(v3(1.0, 1.0, long)), |g| g.lathe(&[v2(c, 0.002), v2((a + c) * 0.5, 0.016), v2(a, 0.004)], 40));
    }
}

pub fn fire(w: &mut World, b: &mut AreaBuilder, area: usize, id: &str, at: Vec3) {
    for (k, (p, fuel)) in [(v3(-0.04, 0.24, -0.30), Fuel::Torch), (v3(-0.19, 0.19, -0.27), Fuel::Candle), (v3(0.13, 0.19, -0.33), Fuel::Candle)].into_iter().enumerate() {
        w.wicks.push(WickDef { id: format!("{id}-{k}"), area, pos: at + p, body: None, part: None, fuel, lit: true, shadow: false, mesh: None });
    }
    b.a.steam.push(Steam { pos: at + v3(0.01, 0.71, -0.24), size: 0.03, when: "", until: "" });
}

/// A plain bed, head at +z, made: half sizes.
pub fn cot(g: &mut Geo, w: f32, l: f32, wool: Tint) {
    g.mat(Mat::Wood, shade(BEAM, 1.5));
    for (z, h) in [(-l, 0.62f32), (l, 0.95)] {
        for s in [-1.0f32, 1.0] {
            g.bevel(v3(s * w - 0.03, 0.0, z - 0.03), v3(s * w + 0.03, h, z + 0.03), 0.008);
        }
        for y in [0.36, h - 0.08] {
            g.bevel(v3(-w, y - 0.05, z - 0.018), v3(w, y + 0.05, z + 0.018), 0.006);
        }
    }
    for s in [-1.0f32, 1.0] {
        g.bevel(v3(s * w - 0.018, 0.26, -l), v3(s * w + 0.018, 0.38, l), 0.006);
    }
    g.mat(fittings::LINEN, [0.90, 0.87, 0.80]);
    g.bevel(v3(-w + 0.02, 0.30, -l + 0.03), v3(w - 0.02, 0.50, l - 0.03), 0.04);
    g.mat(Mat::Cloth, wool);
    g.bevel(v3(-w - 0.022, 0.33, -l + 0.02), v3(w + 0.022, 0.535, l * 0.42), 0.035);
    g.mat(fittings::LINEN, [0.95, 0.93, 0.88]);
    g.bevel(v3(-w - 0.018, 0.42, l * 0.36), v3(w + 0.018, 0.548, l * 0.52), 0.020);
    g.at(v3(0.0, 0.575, l * 0.76), |g| fittings::pillow(g, v3(w * 0.74, 0.075, 0.17), 14));
}
