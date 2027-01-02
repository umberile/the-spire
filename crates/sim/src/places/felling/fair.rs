//! The fair on the green, which was to have been from four o'clock, and the
//! brow at the top of it where somebody has dropped her tea. -z is up.

use super::kit::*;
use super::town::stall;
use super::well;
use super::wood::{self, Lay, Stood, Wood};
use crate::geo::*;
use crate::level::*;
use crate::places::figures::ball;
use crate::places::gothic::{shade, Tint};
use crate::places::props::{self, BRASS};
use crate::rng::{fbm2, mix, noise2, smooth, Rng};
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const IN: f32 = 38.0;
const RED: Tint = [0.60, 0.13, 0.10];
const CREAM: Tint = [0.90, 0.82, 0.64];
const BLUE: Tint = [0.16, 0.26, 0.42];
const GOLD: Tint = [0.78, 0.54, 0.17];
/// The gallopers, and how high their floor is.
pub const RIDE: Vec3 = Vec3::new(0.0, 0.0, 15.0);
const ROUND: f32 = 5.0;
pub const DECK: f32 = 0.22;
/// The wheel: its middle, how far out the cars hang, and how far down.
pub const HUB: Vec3 = Vec3::new(0.0, 9.70, -10.55);
pub const ARM: f32 = 7.0;
pub const HANG: f32 = 2.35;
/// The slide: its middle, and its top.
pub const SLIDE: Vec3 = Vec3::new(0.0, 0.0, -20.0);
pub const TOP: f32 = HUB.y - HANG;
const GONE: (f32, f32) = (0.30, 0.52);
pub const FELL: Vec3 = Vec3::new(5.6, -3.42, 2.2);
/// The swing-boat.
pub const BOAT: Vec3 = Vec3::new(0.0, 0.27, -26.7);
const LONG: f32 = 7.0;
const GUN: f32 = 0.95;
/// The brow.
pub const BANK: f32 = -33.6;
pub const BROW: f32 = 3.5;
pub const WELL: Vec3 = Vec3::new(5.6, BROW, -50.0);
pub const BENCH: Vec3 = Vec3::new(-2.4, BROW, -46.1);
pub const CUP: Vec3 = Vec3::new(-1.15, BROW + 0.78, -45.65);
/// The shed the ghost train is in, front and back, and its two doors.
pub const SHED: (f32, f32) = (-38.4, -41.4);
pub const DOORS: (f32, f32) = (-2.5, 2.5);
/// The engine, its fire, and where the belt runs.
const ENGINE: Vec3 = Vec3::new(-9.6, 0.0, -11.95);
pub const FIRE: Vec3 = Vec3::new(-11.16, 1.02, -11.95);
pub const BELT: Vec3 = Vec3::new(-5.9, 1.55, -11.0);
/// A hill a good way off, with somebody on it.
const FAR: Vec3 = Vec3::new(-7.0, 0.0, -93.5);

pub fn outside(p: Vec2) -> f32 {
    let green = (p.x.abs() - 20.0).max(p.y - 29.0).max(-54.5 - p.y);
    let lane = (p.x.abs() - 2.6).max(p.y - IN - 1.0).max(20.0 - p.y);
    green.min(lane)
}
pub fn lie(x: f32, z: f32) -> f32 {
    let p = v2(x, z);
    let d = outside(p);
    let easy = (x.abs() - 23.0).clamp(0.0, 14.0);
    let brow = BROW * smooth(BANK + 0.1 + easy, BANK - 0.5 - easy, z);
    let pit = 5.9 * smooth(1.75, 1.35, p.distance(v2(WELL.x, WELL.z)));
    // The far side falls away, and there is a hill beyond with nothing on it.
    let gap = smooth(46.0, 9.0, (x - FAR.x * smooth(-54.5, -87.5, z)).abs()) * smooth(-53.5, -63.5, z);
    let hill = 2.6 * smooth(0.0, 3.0, d + 0.3 * noise2(p * 0.7, 604)) + (d - 2.0).clamp(0.0, 40.0) * 0.11 + 1.3 * fbm2(p * 0.06, 601, 3) * smooth(1.8, 8.0, d) + 20.0 * smooth(38.0, 95.0, d);
    let q = (p - v2(FAR.x, FAR.z)) / v2(26.0, 15.0);
    let view = -5.5 * smooth(-55.5, -67.5, z) + 11.0 * (-q.length_squared()).exp();
    brow - pit + mix(hill, view, gap) + 0.05 * noise2(p * 0.5, 602) + 0.03
}
pub const LAY: Lay = Lay { lie, outside, bare: |_| false, rock: |_, _| false };
pub fn on(x: f32, z: f32) -> Vec3 {
    LAY.on(x, z)
}

pub fn build(w: &mut World, woods: &Wood) -> usize {
    let area = w.areas.len();
    w.areas.push(Area { name: "the-fair", ..Default::default() });
    let mut b = AreaBuilder::new("the-fair", "The Fair");
    under_it(w, &mut b, area, "fair", hour);
    b.a.spawn = Iso::yaw(on(0.0, 34.0) + Vec3::Y * 0.02, 0.0);
    b.a.floor = -14.0;
    b.a.deep = -4.0;
    b.a.turned = "There is nothing behind the hoardings but the backs of them.";
    for (lo, hi) in [
        (v3(-170.0, -20.0, -190.0), v3(-22.0, 90.0, 140.0)), (v3(22.0, -20.0, -190.0), v3(170.0, 90.0, 140.0)),
        (v3(-22.0, -20.0, 42.5), v3(22.0, 90.0, 140.0)), (v3(-22.0, -20.0, -190.0), v3(22.0, 90.0, -57.0)),
        (v3(-22.0, -20.0, 31.0), v3(-4.2, 90.0, 42.5)), (v3(4.2, -20.0, 31.0), v3(22.0, 90.0, 42.5)),
    ] {
        b.a.beyond.push((lo, hi));
    }
    let clear = |p: Vec2| outside(p) < 2.0 || p.y < -54.5 && (p.x - FAR.x * smooth(-54.5, -87.5, p.y)).abs() < 15.0;
    let all = LAY.stand(vec![
        Stood { at: v2(-6.6, 33.5), sort: 1, turn: 2.0, size: 1.0, tone: 0.98 },
        Stood { at: v2(6.9, 32.5), sort: 2, turn: 4.0, size: 1.0, tone: 1.04 },
        Stood { at: v2(-13.5, -48.5), sort: 0, turn: 1.0, size: 1.0, tone: 1.02 },
        Stood { at: v2(14.5, -45.5), sort: 2, turn: 3.0, size: 1.0, tone: 0.96 },
        // Round the shoulders of the hill across the way.
        Stood { at: v2(-27.0, -85.5), sort: 1, turn: 1.4, size: 1.0, tone: 1.02 },
        Stood { at: v2(-23.5, -95.5), sort: 0, turn: 5.0, size: 1.0, tone: 0.94 },
        Stood { at: v2(-32.0, -93.5), sort: 2, turn: 0.4, size: 1.0, tone: 1.05 },
        Stood { at: v2(13.0, -83.5), sort: 2, turn: 2.6, size: 1.0, tone: 0.98 },
        Stood { at: v2(9.5, -97.5), sort: 1, turn: 3.9, size: 1.0, tone: 1.05 },
        Stood { at: v2(18.0, -93.5), sort: 0, turn: 0.9, size: 1.0, tone: 0.96 },
    ], (210, 90), v2(0.0, -17.0), 108.0, 5490, &clear);
    b.solid("ground", Support::Shell, |g| LAY.land(g, &[(-60.0, -24.0, 1.6), (-24.0, 2.0, 0.9), (2.0, 9.2, 0.4), (9.2, 24.0, 0.9), (24.0, 60.0, 1.6)], &[(-103.0, -54.3, 1.6), (-54.3, -46.3, 0.4), (-46.3, -34.4, 0.8), (-34.4, -32.8, 0.2), (-32.8, 42.0, 0.9)], v2(-130.0, -170.0), v2(130.0, 130.0)));
    b.ghost("roots", Support::Fixed, |g| LAY.roots(g, &all));
    b.rough("trunks", Support::Rests, |g| LAY.trunks(g, &all, &|_| 3.6));
    way(&mut b, "back", Iso::yaw(v3(0.0, lie(0.0, IN), IN), PI), true, 7.5, 7.5, 2413);

    hoardings(w, &mut b, area);
    gallopers(w, &mut b, area);
    engine(w, &mut b, area);
    wheel(w, &mut b, area);
    slide(w, &mut b, area);
    boat(w, &mut b, area);
    about(w, &mut b, area);
    shed(w, &mut b, area);
    brow(w, &mut b, area);

    b.a.triggers.push(Trigger { id: "fair-in", center: on(0.0, 31.0) + Vec3::Y, half: v3(4.0, 2.0, 1.4), text: "A whole fair, with the music stopped in the middle of a bar.", checkpoint: true });
    b.a.triggers.push(Trigger { id: "fair-1", center: on(0.0, 7.5) + Vec3::Y, half: v3(5.0, 1.6, 1.6), text: "", checkpoint: true });
    b.a.triggers.push(Trigger { id: "fair-2", center: v3(0.0, TOP + 1.0, -20.0), half: v3(1.5, 1.2, 1.5), text: "You can see everything from here that has been waiting for you, all the way down to the river.", checkpoint: true });
    b.a.triggers.push(Trigger { id: "fair-3", center: on(0.0, -24.0) + Vec3::Y, half: v3(6.0, 1.6, 1.0), text: "", checkpoint: true });
    b.a.triggers.push(Trigger { id: "fair-4", center: v3(0.0, BROW + 1.0, -36.4), half: v3(6.0, 1.6, 1.8), text: "", checkpoint: true });
    b.a.triggers.push(Trigger { id: "fair-5", center: v3(0.0, BROW + 1.0, -43.4), half: v3(6.0, 1.6, 1.6), text: "A bench, where you can see all the way up.", checkpoint: true });
    for (name, path) in [
        ("up the lane", vec![on(0.0, 34.0), on(0.0, 26.0), on(0.0, 21.2)]),
        ("across", vec![on(0.0, 8.8), on(3.6, 4.0), on(0.0, -2.0), on(0.0, -8.6)]),
        ("to the engine", vec![on(0.0, -4.0), on(-7.0, -7.0), on(-13.0, -9.4), on(-12.4, -11.9)]),
        ("up top", vec![on(DOORS.1, -42.4), on(-1.0, -44.9), on(3.0, -45.5), on(5.6, -46.1)]),
    ] {
        b.opening(name, &path);
    }
    woods.plant(&LAY, w, area, &all);
    for g in &w.areas[area].groves {
        b.a.groves.push(g.clone());
    }
    w.areas[area] = b.finish();
    w.areas[area].name = "the-fair";
    let bald = |p: Vec2| p.y < SHED.0 + 0.3 && p.y > SHED.1 - 0.3 && p.x.abs() < 5.8 || p.distance(v2(WELL.x, WELL.z)) < 2.7 || p.distance(v2(RIDE.x, RIDE.z)) < 5.2 || (p.x + 0.1).abs() < 1.1 && p.y < -9.0 && p.y > -12.0;
    LAY.loose(w, area, (v2(-20.0, -54.5), v2(20.0, 40.0)), 7600, &bald);
    LAY.bracken(w, area, (v2(-30.0, -67.0), v2(30.0, 46.0)), 2600, &|p| outside(p) > 1.0 && !(p.y < -52.5 && p.x.abs() < 9.0));
    air(w, area);
    area
}

// ---- Canvas and paint ----

/// Something to keep people out who have not paid: striped canvas on poles.
fn hoarding(g: &mut Geo, x0: f32, x1: f32, z: f32, high: f32, seed: u64) {
    let n = ((x1 - x0) / 0.5).round() as usize;
    let sag = |x: f32, y: f32| 0.05 * ((x * 1.9 + seed as f32).sin() + 0.5 * (x * 4.3 + y).sin()) * (y / high * PI).sin();
    for k in 0..n {
        let (a, c) = (mix(x0, x1, k as f32 / n as f32), mix(x0, x1, (k + 1) as f32 / n as f32));
        g.mat(Mat::Cloth, if k % 2 == 0 { RED } else { CREAM });
        for j in 0..4 {
            let (y0, y1) = (mix(-0.3, high, j as f32 / 4.0), mix(-0.3, high, (j + 1) as f32 / 4.0));
            let q = [(a, y0), (c, y0), (c, y1), (a, y1)].map(|(x, y)| v3(x, y, z + sag(x, y.max(0.0))));
            g.quad(q[0], q[1], q[2], q[3]);
            let d = Vec3::Z * 0.02;
            g.quad(q[1] - d, q[0] - d, q[3] - d, q[2] - d);
        }
        // A scalloped edge over the top of it.
        g.mat(Mat::Cloth, if k % 2 == 0 { CREAM } else { BLUE });
        for (s, t) in [(1.0f32, 0.046f32), (-1.0, 0.046)] {
            let p = [v3(a, high + 0.04, z + s * t), v3(c, high + 0.04, z + s * t), v3(c, high - 0.16, z + s * t), v3((a + c) * 0.5, high - 0.30, z + s * t), v3(a, high - 0.16, z + s * t)];
            for i in 1..4 {
                if s > 0.0 { g.tri(p[0], p[i + 1], p[i]) } else { g.tri(p[0], p[i], p[i + 1]) }
            }
        }
    }
    let m = ((x1 - x0) / 3.0).round().max(1.0) as usize;
    g.mat(Mat::Wood, [0.72, 0.60, 0.42]);
    for k in 0..=m {
        let x = mix(x0 + 0.05, x1 - 0.05, k as f32 / m as f32);
        g.bar(v3(x, -0.4, z), v3(x, high + 0.30, z), 0.055, 0.048, 9);
        g.mat(Mat::Wax, GOLD);
        g.at(v3(x, high + 0.30, z), |g| g.lathe(&[v2(0.05, 0.0), v2(0.085, 0.07), v2(0.06, 0.15), v2(0.0, 0.19)], 12));
        g.mat(Mat::Wood, [0.72, 0.60, 0.42]);
    }
    g.bar(v3(x0, high - 0.02, z), v3(x1, high - 0.02, z), 0.050, 0.050, 9);
}

/// Little flags on a line, all of them out straight on a wind that has gone.
fn bunting(g: &mut Geo, a: Vec3, c: Vec3, n: usize, seed: u64) {
    rope(g, a, c, 0.35, 0.008);
    let mut r = Rng::new(seed);
    let d = (c - a).normalize();
    let out = (d.cross(Vec3::Y) * if seed % 2 == 0 { 1.0 } else { -1.0 } + v3(0.0, 0.25, 0.0)).normalize();
    for k in 0..n {
        let t = (k as f32 + 0.5) / n as f32;
        let p = a.lerp(c, t) - Vec3::Y * 0.35 * 4.0 * t * (1.0 - t);
        g.mat(Mat::Cloth, [RED, CREAM, BLUE, [0.84, 0.62, 0.20]][k % 4]);
        let tip = p + (out + v3(r.s(), r.s(), r.s()) * 0.16) * 0.30;
        let (q0, q1) = (p - d * 0.11, p + d * 0.11);
        g.tri(q0, q1, tip);
        g.tri(q1, q0, tip);
    }
}

fn hoardings(w: &mut World, b: &mut AreaBuilder, area: usize) {
    b.solid("hoardings", Support::Rests, |g| {
        for (x0, x1, z, s) in [(-22.0f32, -ROUND - 0.07, RIDE.z, 1u64), (ROUND + 0.07, 22.0, RIDE.z, 2), (-22.0, -2.93, SLIDE.z, 3), (2.93, 22.0, SLIDE.z, 4)] {
            hoarding(g, x0, x1, z, 3.2, s);
        }
        // Poles for the flags.
        for (x, z) in [(-4.2f32, 24.5f32), (4.2, 24.5), (-9.5, 3.0), (9.5, 3.0), (-3.6, -35.0), (3.6, -35.0)] {
            let p = on(x, z);
            g.mat(Mat::Wood, CREAM);
            g.bar(p - Vec3::Y * 0.4, p + Vec3::Y * 4.3, 0.060, 0.045, 10);
            g.mat(Mat::Wax, GOLD);
            g.at(p + Vec3::Y * 4.3, |g| g.lathe(&[v2(0.05, 0.0), v2(0.10, 0.09), v2(0.0, 0.22)], 12));
        }
    });
    b.ghost("bunting", Support::Hangs, |g| {
        let top = |x: f32, z: f32| on(x, z) + Vec3::Y * 4.25;
        bunting(g, top(-4.2, 24.5), top(4.2, 24.5), 26, 1);
        bunting(g, top(-9.5, 3.0), top(9.5, 3.0), 54, 2);
        bunting(g, top(-3.6, -35.0), top(3.6, -35.0), 22, 3);
        bunting(g, top(-4.2, 24.5), v3(-ROUND - 0.12, 3.45, RIDE.z), 26, 4);
        bunting(g, top(4.2, 24.5), v3(ROUND + 0.12, 3.45, RIDE.z), 26, 5);
    });
    // Lit, when there is any need.
    let mut g = Geo::default();
    g.mat(Mat::Glow, [2.6, 1.7, 0.75]);
    let bulb = |g: &mut Geo, p: Vec3| g.at(p, |g| g.lathe(&[v2(0.0, -0.045), v2(0.035, -0.02), v2(0.035, 0.02), v2(0.0, 0.045)], 7));
    for i in 0..40 {
        let t = TAU * i as f32 / 40.0;
        bulb(&mut g, RIDE + v3(t.cos() * 5.72, 3.42, t.sin() * 5.72));
    }
    for s in [-1.0f32, 1.0] {
        for i in 0..32 {
            let t = TAU * i as f32 / 32.0;
            bulb(&mut g, HUB + v3(s * 1.07, t.cos() * (ARM + 0.10), t.sin() * (ARM + 0.10)));
        }
    }
    for k in 0..40 {
        let t = (k as f32 + 0.5) / 40.0;
        let (q, _) = chute(t);
        if !(GONE.0 - 0.02..GONE.1 + 0.02).contains(&t) {
            bulb(&mut g, q(2.92) + Vec3::Y * 0.36);
        }
    }
    seen(w, area, "every lamp", Iso::ID, g.mesh, Motion::Here, Drive::Flag("evening"), 1.0, Noise::None);
    for (p, r) in [(RIDE + v3(0.0, 3.0, 5.4), 9.0f32), (RIDE + v3(0.0, 3.0, -5.4), 9.0), (HUB, 14.0), (SLIDE + v3(0.0, 3.0, -3.0), 9.0), (v3(0.0, 3.4, -4.5), 13.0), (v3(0.0, 3.6, 3.0), 12.0), (v3(0.0, BROW + 2.8, -36.6), 9.0), (v3(0.0, BROW + 2.8, -43.4), 9.0)] {
        b.a.beacons.push(Beacon { flag: "evening", pos: p, size: 0.0, color: v3(1.0, 0.66, 0.30) * 1.2, reach: r });
    }
}

// ---- The gallopers ----

/// A wooden horse at a gallop, facing +z, its girth 1.05 up.
fn galloper(g: &mut Geo, coat: Tint, cloth: Tint, seed: u64) {
    let ell = |r: Vec2, k: usize, n: usize| Vec2::from_angle(TAU * k as f32 / n as f32) * r;
    let y = 1.05;
    g.mat(Mat::Wax, coat);
    // Barrel.
    let b = [(-0.66f32, 0.02f32, 0.05f32, 0.07f32), (-0.60, 0.03, 0.13, 0.15), (-0.44, 0.03, 0.185, 0.215), (-0.18, 0.00, 0.180, 0.200), (0.10, -0.01, 0.180, 0.205), (0.34, 0.01, 0.175, 0.225), (0.50, 0.04, 0.140, 0.20), (0.60, 0.06, 0.07, 0.11)];
    g.loft(b.len(), Vec3::Y, false, true, 16, |i| v3(0.0, y + b[i].1, b[i].0), |i, k| ell(v2(b[i].2, b[i].3), k, 16));
    // Neck, and a head held well up.
    let n = [(0.36f32, 0.10f32, 0.10f32, 0.20f32), (0.50, 0.26, 0.088, 0.170), (0.60, 0.43, 0.072, 0.135), (0.655, 0.57, 0.062, 0.110), (0.68, 0.66, 0.050, 0.080)];
    g.loft(n.len(), Vec3::Z, false, true, 14, |i| v3(0.0, y + n[i].1, n[i].0), |i, k| ell(v2(n[i].2, n[i].3), k, 14));
    let h = [(0.585f32, 0.665f32, 0.040f32, 0.050f32), (0.64, 0.655, 0.066, 0.092), (0.72, 0.62, 0.066, 0.096), (0.84, 0.545, 0.050, 0.066), (0.95, 0.475, 0.042, 0.052), (1.00, 0.445, 0.036, 0.046), (1.02, 0.430, 0.018, 0.026)];
    g.loft(h.len(), Vec3::Y, false, true, 14, |i| v3(0.0, y + h[i].1, h[i].0), |i, k| ell(v2(h[i].2, h[i].3), k, 14));
    for s in [-1.0f32, 1.0] {
        g.bar(v3(s * 0.038, y + 0.72, 0.64), v3(s * 0.050, y + 0.86, 0.66), 0.026, 0.003, 7);
    }
    // Legs: fore ones tucked up, hind ones thrown out behind.
    let mut leg = |at: [Vec3; 4], r: [f32; 4]| {
        g.mat(Mat::Wax, coat);
        g.loft(4, Vec3::X, false, true, 10, |i| at[i], |i, k| ell(v2(r[i], r[i] * 1.15), k, 10));
        let d = (at[3] - at[2]).normalize();
        g.mat(Mat::Wax, [0.16, 0.12, 0.10]);
        g.bar(at[3] - d * 0.015, at[3] + d * 0.075, r[3] * 1.15, r[3] * 1.65, 10);
    };
    for (s, f) in [(-1.0f32, 0.0f32), (1.0, 0.09)] {
        let x = s * 0.105;
        leg([v3(x, y - 0.06, 0.40), v3(x, y - 0.28, 0.62 + f), v3(x, y - 0.47, 0.50 + f), v3(x, y - 0.56, 0.40 + f)], [0.095, 0.058, 0.036, 0.030]);
        leg([v3(x, y + 0.00, -0.46), v3(x, y - 0.30, -0.50 - f), v3(x, y - 0.44, -0.74 - f), v3(x, y - 0.62, -0.86 - f)], [0.115, 0.062, 0.040, 0.031]);
    }
    // Mane and tail.
    let hair = shade([0.86, 0.72, 0.40], if seed % 2 == 0 { 1.0 } else { 0.35 });
    g.mat(Mat::Wax, hair);
    for k in 0..9 {
        let t = k as f32 / 8.0;
        let p = v3(0.0, mix(y + 0.26, y + 0.74, t), mix(0.30, 0.60, t));
        g.loft(4, Vec3::X, false, true, 7, |i| p + v3(0.018 * (k % 2) as f32 - 0.009, -0.03 * i as f32 + 0.012 * (i * i) as f32, -0.060 * i as f32), |i, j| ell(v2(0.030, 0.042) * (1.0 - 0.27 * i as f32), j, 7));
    }
    let t = [v3(0.0, y + 0.09, -0.62), v3(0.0, y + 0.16, -0.76), v3(0.0, y + 0.06, -0.93), v3(0.0, y - 0.10, -1.06), v3(0.0, y - 0.16, -1.20)];
    g.loft(5, Vec3::X, false, true, 9, |i| t[i], |i, k| ell(v2(0.05, 0.06) * [0.6, 1.0, 1.1, 0.8, 0.15][i], k, 9));
    // Saddle, and what it stands on.
    g.mat(Mat::Wax, cloth);
    let sad = [(-0.26f32, 0.90f32), (-0.24, 1.0), (-0.02, 1.0), (0.20, 1.0), (0.22, 0.90)];
    g.loft(5, Vec3::Y, false, true, 20, |i| v3(0.0, y, sad[i].0), |i, k| { let a = PI * (-0.06 + 1.12 * k as f32 / 19.0); Vec2::from_angle(a) * v2(0.194, 0.222) * sad[i].1 });
    g.mat(Mat::Wax, GOLD);
    for z in [-0.262f32, 0.222] {
        let ring: Vec<Vec3> = (0..=14).map(|k| { let a = PI * k as f32 / 14.0; v3(0.196 * a.cos(), y + 0.222 * a.sin(), z) }).collect();
        g.sweep(&ngon(5, 0.011, 0.0), &ring, Vec3::Z, false, true);
    }
    g.mat(Mat::Leather, shade(cloth, 0.6));
    g.loft(5, Vec3::Y, false, true, 12, |i| v3(0.0, y + 0.215 + [0.06f32, 0.012, 0.0, 0.01, 0.05][i], -0.19 + 0.09 * i as f32), |i, k| ell(v2(0.11, 0.028) * [0.8, 1.0, 0.9, 0.9, 0.6][i], k, 12));
    // Bridle.
    g.mat(Mat::Leather, [0.44, 0.12, 0.10]);
    for (z, yy, rx, ry) in [(0.90f32, 0.505f32, 0.050f32, 0.064f32), (0.69, 0.635, 0.070, 0.101)] {
        let ring: Vec<Vec3> = (0..14).map(|k| { let a = TAU * k as f32 / 14.0; v3(rx * a.cos(), y + yy + ry * a.sin(), z + 0.45 * ry * a.sin()) }).collect();
        g.sweep(&ngon(4, 0.007, 0.0), &ring, Vec3::Z, true, false);
    }
    for s in [-1.0f32, 1.0] {
        g.mat(Mat::Wax, [0.05, 0.04, 0.04]);
        g.with(Affine3A::from_scale_rotation_translation(Vec3::splat(0.014), Quat::IDENTITY, v3(s * 0.060, y + 0.648, 0.735)), |g| ball(g, 8));
    }
    // Barley-sugar.
    g.mat(Mat::Wax, GOLD);
    g.bar(v3(0.0, 0.0, 0.02), v3(0.0, 3.25, 0.02), 0.021, 0.021, 9);
}

fn gallopers(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let mut g = Geo::default();
    let mut h = Geo::default();
    let seg = 40;
    g.mat(Mat::Wood, [0.56, 0.42, 0.27]);
    for k in 0..seg {
        // Boards, like slices of a cake.
        let (a, c) = (TAU * k as f32 / seg as f32, TAU * (k + 1) as f32 / seg as f32);
        let p = |t: f32, r: f32, y: f32| v3(t.cos() * r, y, -t.sin() * r);
        g.mat(Mat::Wood, shade([0.60, 0.45, 0.29], 0.88 + 0.06 * (k * 7 % 4) as f32));
        g.quad(p(a, 0.6, DECK), p(a, ROUND, DECK), p(c, ROUND, DECK), p(c, 0.6, DECK));
        g.mat(Mat::Wax, if k % 2 == 0 { RED } else { CREAM });
        g.quad(p(a, ROUND, 0.02), p(c, ROUND, 0.02), p(c, ROUND, DECK), p(a, ROUND, DECK));
    }
    h.lathe(&[v2(ROUND, 0.02), v2(ROUND, DECK), v2(0.0, DECK)], 28);
    h.lathe(&[v2(0.95, 0.1), v2(0.95, 3.3), v2(0.0, 3.3)], 12);
    // The middle of it, with looking-glasses, and the organ.
    g.mat(Mat::Wax, CREAM);
    g.lathe(&[v2(0.95, DECK), v2(0.95, 0.55), v2(0.88, 0.60), v2(0.88, 2.9), v2(1.02, 3.05), v2(1.02, 3.30)], 12);
    for k in 0..12 {
        g.place(Vec3::ZERO, Quat::from_rotation_y(TAU * (k as f32 + 0.5) / 12.0), |g| {
            g.mat(Mat::Wax, GOLD);
            g.bevel(v3(-0.17, 0.80, 0.845), v3(0.17, 2.72, 0.865), 0.008);
            g.mat(Mat::Wax, [0.56, 0.64, 0.70]);
            g.boxy(v3(-0.135, 0.85, 0.85), v3(0.135, 2.67, 0.869));
        });
    }
    // Two painted screens, from the middle out to the edge.
    for s in [-1.0f32, 1.0] {
        let (x0, x1) = ((s * 0.85).min(s * (ROUND - 0.02)), (s * 0.85).max(s * (ROUND - 0.02)));
        h.boxy(v3(x0, DECK, -0.05), v3(x1, 2.9, 0.05));
        g.mat(Mat::Wax, BLUE);
        g.bevel(v3(x0, DECK, -0.035), v3(x1, 2.75, 0.035), 0.010);
        g.mat(Mat::Wax, GOLD);
        for (y0, y1) in [(DECK, DECK + 0.10), (2.66, 2.78)] {
            g.bevel(v3(x0 + 0.004, y0, -0.05), v3(x1 - 0.004, y1, 0.05), 0.010);
        }
        for k in 0..4 {
            let x = s * (1.45 + 1.0 * k as f32);
            for f in [-1.0f32, 1.0] {
                g.place(v3(x, 1.50, f * 0.036), Quat::from_rotation_y(if f > 0.0 { 0.0 } else { PI }), |g| {
                    g.mat(Mat::Wax, CREAM);
                    let m = 28;
                    let p = |i: usize, k: f32| { let t = TAU * i as f32 / m as f32; v3(0.40 * k * t.cos(), 0.78 * k * t.sin(), 0.002) };
                    (0..m).for_each(|i| g.tri(v3(0.0, 0.0, 0.002), p(i, 1.0), p(i + 1, 1.0)));
                    // A sun, or a moon, looking sideways.
                    g.mat(Mat::Wax, if k % 2 == 0 { [0.90, 0.60, 0.16] } else { [0.60, 0.66, 0.78] });
                    for i in 0..if k % 2 == 0 { 14 } else { 0 } {
                        let t = TAU * i as f32 / 14.0;
                        let (d, e) = (v3(t.cos(), t.sin(), 0.0), v3(-t.sin(), t.cos(), 0.0));
                        g.tri(d * 0.22 - e * 0.045 + Vec3::Z * 0.004, d * 0.22 + e * 0.045 + Vec3::Z * 0.004, d * 0.37 + Vec3::Z * 0.004);
                    }
                    g.mat(Mat::Wax, if k % 2 == 0 { [0.90, 0.60, 0.16] } else { [0.60, 0.66, 0.78] });
                    let q = |i: usize, r: f32| { let t = TAU * i as f32 / 24.0; v3(r * t.cos(), r * t.sin(), 0.005) };
                    (0..24).for_each(|i| g.tri(Vec3::Z * 0.005, q(i, 0.235), q(i + 1, 0.235)));
                    g.mat(Mat::Wax, [0.22, 0.14, 0.12]);
                    for e in [-1.0f32, 1.0] {
                        g.boxy(v3(e * 0.065 - 0.028, 0.035, 0.004), v3(e * 0.065 + 0.028, 0.048, 0.007));
                    }
                    g.boxy(v3(-0.045, -0.085, 0.004), v3(0.055, -0.074, 0.007));
                });
            }
        }
    }
    // The horses, four to a side and two within.
    let coats: [Tint; 4] = [[0.90, 0.86, 0.78], [0.20, 0.14, 0.12], [0.52, 0.28, 0.14], [0.56, 0.56, 0.58]];
    let mut i = 0u64;
    for side in [FRAC_PI_2, -FRAC_PI_2] {
        for (a, r) in [(-1.02f32, 4.0f32), (-0.52, 4.05), (0.52, 4.05), (1.02, 4.0), (-0.62, 2.35), (0.62, 2.35)] {
            let q = Quat::from_rotation_y(side + a);
            let (p, face) = (q * Vec3::X * r, q * Quat::from_rotation_y(PI));
            let lift = DECK + 0.10 + 0.18 * (1.0 + (i as f32 * 2.3).sin());
            g.place(p.with_y(lift - 0.06), face, |g| galloper(g, coats[i as usize % 4], [RED, BLUE, [0.18, 0.36, 0.24], [0.72, 0.50, 0.14]][(i / 2) as usize % 4], i));
            g.mat(Mat::Wax, GOLD);
            g.place(p, face, |g| g.bar(v3(0.0, DECK - 0.01, 0.02), v3(0.0, lift + 0.5, 0.02), 0.021, 0.021, 9));
            h.place(p, face, |g| g.boxy(v3(-0.20, DECK, -0.75), v3(0.20, lift + 1.25, 0.62)));
            i += 1;
        }
    }
    // The top.
    let gores = 24;
    for k in 0..gores {
        let (a, c) = (TAU * k as f32 / gores as f32, TAU * (k + 1) as f32 / gores as f32);
        let p = |t: f32, r: f32, y: f32| v3(t.cos() * r, y, -t.sin() * r);
        g.mat(Mat::Cloth, if k % 2 == 0 { RED } else { CREAM });
        for (r0, y0, r1, y1) in [(5.6f32, 3.55f32, 2.9f32, 4.35f32), (2.9, 4.35, 0.5, 5.75), (0.5, 5.75, 0.02, 6.05)] {
            g.quad(p(a, r0, y0), p(c, r0, y0), p(c, r1, y1), p(a, r1, y1));
            g.quad(p(c, r0, y0 - 0.02), p(a, r0, y0 - 0.02), p(a, r1, y1 - 0.02), p(c, r1, y1 - 0.02));
        }
        for (r, s) in [(5.66f32, 1.0f32), (5.60, -1.0)] {
            g.mat(Mat::Wax, if k % 2 == 0 { BLUE } else { RED });
            let m = (a + c) * 0.5;
            let q = [p(a, r, 3.66), p(c, r, 3.66), p(c, r, 3.28), p(m, r * 0.995, 3.10), p(a, r, 3.28)];
            for i in 1..4 {
                if s > 0.0 { g.tri(q[0], q[i + 1], q[i]) } else { g.tri(q[0], q[i], q[i + 1]) }
            }
        }
        g.mat(Mat::Wax, GOLD);
        g.bar(p(a, 5.68, 3.66), p(c, 5.68, 3.66), 0.035, 0.035, 7);
        g.mat(Mat::Wood, [0.56, 0.42, 0.27]);
        if k % 2 == 0 {
            g.bar(p(a, 0.95, 3.30), p(a, 5.58, 3.36), 0.030, 0.026, 7);
        }
    }
    g.mat(Mat::Wax, GOLD);
    g.at(Vec3::Y * 6.0, |g| g.lathe(&[v2(0.0, -0.05), v2(0.14, 0.05), v2(0.16, 0.16), v2(0.05, 0.32), v2(0.02, 0.9), v2(0.0, 0.92)], 14));
    g.mat(Mat::Wax, [0.84, 0.78, 0.62]);
    g.bevel(v3(-1.42, 3.33, 5.20), v3(1.42, 3.61, 5.76), 0.012);
    let k = both(w, area, "gallopers", Iso::new(RIDE, Quat::IDENTITY), own(g.mesh), h.mesh, Motion::Turn { axis: Vec3::Y, angle: PI }, Drive::Flag("gallop"), 0.26, Noise::Engine);
    b.a.signs.push(Sign { text: "DO NOT RIDE IT BACKWARDS", pose: Iso::new(v3(0.0, 3.47, 5.7605), Quat::IDENTITY), w: 2.6, h: 0.2, size: 0.15, ink: [0.20, 0.07, 0.05], on: Some(k), ..Default::default() });
    w.stopped.push(Stopped { parts: vec![k], flag: "gallop", words: ["Let it go round", "Let it go back"], ..Default::default() });
    b.solid("under the gallopers", Support::Rests, |g| {
        g.mat(Mat::Wood, shade(OLD, 0.7));
        g.at(RIDE, |g| g.lathe(&[v2(1.5, -0.2), v2(1.5, 0.015), v2(0.0, 0.015)], 20));
    });
}

// ---- The engine ----

fn engine(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let green: Tint = [0.10, 0.26, 0.17];
    let e = ENGINE;
    let wheel = |g: &mut Geo, p: Vec3, r: f32, wide: f32, n: usize, dye: Tint| g.at(p, |g| {
        g.mat(Mat::Iron, dye);
        for z in [-wide * 0.3, wide * 0.3] {
            for i in 0..n {
                let t = TAU * (i as f32 + if z > 0.0 { 0.5 } else { 0.0 }) / n as f32;
                g.bar(v3(0.0, 0.0, z), v3(t.cos(), t.sin(), 0.0) * (r - 0.03) + Vec3::Z * z, 0.022, 0.018, 6);
            }
        }
        let ring: Vec<Vec3> = (0..36).map(|i| { let t = TAU * i as f32 / 36.0; v3(t.cos(), t.sin(), 0.0) * (r - 0.025) }).collect();
        g.mat(Mat::Iron, BLACK);
        g.sweep(&[v2(-0.025, -wide * 0.5), v2(0.025, -wide * 0.5), v2(0.025, wide * 0.5), v2(-0.025, wide * 0.5)], &ring, Vec3::Z, true, false);
        g.mat(Mat::Iron, dye);
        g.place(Vec3::ZERO, Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -wide * 0.55), v2(0.10, -wide * 0.55), v2(0.12, 0.0), v2(0.10, wide * 0.55), v2(0.0, wide * 0.55)], 14));
    });
    b.solid("engine", Support::Rests, |g| {
        // It faces the wheel, with its fire at the other end.
        g.at(e, |g| {
            g.place(v3(0.0, 1.42, 0.0), Quat::from_rotation_z(-FRAC_PI_2), |g| {
                g.mat(Mat::Wax, green);
                g.lathe(&[v2(0.44, -0.75), v2(0.44, 1.02), v2(0.0, 1.02)], 28);
                g.mat(Mat::Iron, BLACK);
                g.lathe(&[v2(0.47, 1.00), v2(0.47, 1.50), v2(0.44, 1.54), v2(0.0, 1.56)], 28);
                g.mat(Mat::Bronze, BRASS);
                for y in [-0.50f32, 0.25, 0.96] {
                    g.lathe(&[v2(0.445, y), v2(0.455, y + 0.01), v2(0.455, y + 0.05), v2(0.445, y + 0.06)], 28);
                }
            });
            // Firebox, footplate and bunker.
            g.mat(Mat::Wax, green);
            g.bevel(v3(-1.46, 0.55, -0.50), v3(-0.70, 1.78, 0.50), 0.03);
            g.mat(Mat::Iron, BLACK);
            for (y0, y1, z0, z1) in [(0.72f32, 0.80f32, -0.24f32, 0.24f32), (1.24, 1.32, -0.24, 0.24), (0.72, 1.32, -0.30, -0.22), (0.72, 1.32, 0.22, 0.30)] {
                g.bevel(v3(-1.54, y0, z0), v3(-1.44, y1, z1), 0.008);
            }
            g.mat(Mat::Slate, [0.04, 0.035, 0.03]);
            g.boxy(v3(-1.468, 0.78, -0.24), v3(-1.462, 1.26, 0.24));
            // Chimney, dome, whistle.
            g.at(v3(1.28, 1.80, 0.0), |g| { g.mat(Mat::Iron, BLACK); g.lathe(&[v2(0.20, 0.0), v2(0.13, 0.14), v2(0.11, 1.05), v2(0.12, 1.08)], 18); g.mat(Mat::Bronze, [0.90, 0.52, 0.28]); g.lathe(&[v2(0.12, 1.07), v2(0.20, 1.22), v2(0.18, 1.27), v2(0.10, 1.20)], 18) });
            g.mat(Mat::Bronze, BRASS);
            g.at(v3(0.15, 1.84, 0.0), |g| g.lathe(&[v2(0.16, 0.0), v2(0.13, 0.08), v2(0.13, 0.26), v2(0.08, 0.36), v2(0.0, 0.38)], 18));
            // The works on top: a cylinder, a rod, a shaft for the flywheel.
            g.mat(Mat::Wax, green);
            g.bevel(v3(0.42, 1.80, -0.22), v3(0.86, 2.06, 0.10), 0.03);
            g.mat(Mat::Iron, [0.55, 0.56, 0.58]);
            g.bar(v3(0.42, 1.95, -0.06), v3(-0.60, 1.95, -0.06), 0.024, 0.024, 8);
            g.bar(v3(-0.60, 1.95, -0.45), v3(-0.60, 1.95, 0.93), 0.040, 0.040, 10);
            g.mat(Mat::Iron, BLACK);
            for z in [-0.42f32, 0.42] {
                g.bevel(v3(-0.72, 1.70, z - 0.05), v3(-0.48, 2.02, z + 0.05), 0.012);
            }
            // Axles and a perch.
            for x in [-1.0f32, 1.15] {
                g.bar(v3(x, if x < 0.0 { 0.86 } else { 0.50 }, -0.78), v3(x, if x < 0.0 { 0.86 } else { 0.50 }, 0.78), 0.045, 0.045, 8);
            }
            g.bevel(v3(1.05, 0.48, -0.16), v3(1.25, 1.05, 0.16), 0.02);
            g.bevel(v3(-0.8, 0.95, -0.14), v3(1.1, 1.05, 0.14), 0.02);
            // A roof on four brass twists.
            g.mat(Mat::Bronze, BRASS);
            for (x, z) in [(-1.4f32, -0.62f32), (-1.4, 0.62), (1.0, -0.62), (1.0, 0.62)] {
                g.bar(v3(x, if x < 0.0 { 1.70 } else { 1.05 }, z * if x < 0.0 { 0.79 } else { 0.25 }), v3(x, 3.02, z), 0.024, 0.024, 8);
            }
            g.mat(Mat::Wax, CREAM);
            g.bevel(v3(-1.7, 3.00, -0.86), v3(1.16, 3.10, 0.86), 0.03);
            g.mat(Mat::Wax, RED);
            for s in [-1.0f32, 1.0] {
                g.bevel(v3(-1.7, 2.84, s * 0.85 - 0.02), v3(1.16, 3.05, s * 0.85 + 0.02), 0.012);
            }
        });
        for s in [-1.0f32, 1.0] {
            wheel(g, e + v3(-1.0, 0.88, s * 0.66), 0.88, 0.26, 12, RED);
            wheel(g, e + v3(1.15, 0.51, s * 0.60), 0.51, 0.18, 9, RED);
        }
        // Coal, in a heap, and a shovel in it.
        g.mat(Mat::Slate, [0.07, 0.07, 0.08]);
        let mut r = Rng::new(2431);
        for _ in 0..70 {
            let (a, d) = (r.f() * TAU, r.f().sqrt());
            let s = r.range(0.07, 0.14);
            let p = on(-12.9 + 0.75 * d * a.cos(), -13.9 + 0.75 * d * a.sin());
            g.place(p + Vec3::Y * (0.42 * (1.0 - d)), Quat::from_rotation_y(a * 3.0) * Quat::from_rotation_x(a), |g| g.bevel(Vec3::splat(-s), Vec3::splat(s), 0.02));
        }
    });
    // The wheel's own pulley, on a post.
    b.solid("drive", Support::Rests, |g| {
        let p = v3(-2.35, 0.0, -11.0);
        g.mat(Mat::Wood, shade(OLD, 0.8));
        for z in [-0.26f32, 0.26] {
            g.bevel(p + v3(-0.09, -0.3, z - 0.07), p + v3(0.09, 1.62, z + 0.07), 0.012);
        }
        g.mat(Mat::Iron, BLACK);
        g.bar(p + v3(0.0, 1.45, -0.36), p + v3(0.0, 1.45, 0.36), 0.035, 0.035, 9);
        g.place(p + Vec3::Y * 1.45, Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.10), v2(0.30, -0.10), v2(0.30, 0.10), v2(0.0, 0.10)], 24));
        g.mat(Mat::Iron, [0.40, 0.40, 0.42]);
        g.bar(p + v3(0.0, 1.45, -0.36), v3(-1.42, HUB.y - 0.2, HUB.z), 0.022, 0.022, 7);
    });
    let mut g = Geo::default();
    let (r0, r1) = (0.66f32, 0.315f32);
    let (c0, c1) = (v3(ENGINE.x - 0.60, 1.95, -11.0) - BELT, v3(-2.35, 1.45, -11.0) - BELT);
    let mut path = vec![];
    for i in 0..=14 {
        let t = FRAC_PI_2 + PI * i as f32 / 14.0;
        path.push(c0 + v3(t.cos(), t.sin(), 0.0) * r0);
    }
    for i in 0..=14 {
        let t = -FRAC_PI_2 + PI * i as f32 / 14.0;
        path.push(c1 + v3(t.cos(), t.sin(), 0.0) * r1);
    }
    g.mat(Mat::Leather, [0.40, 0.25, 0.14]);
    g.sweep(&[v2(-0.006, -0.065), v2(0.006, -0.065), v2(0.006, 0.065), v2(-0.006, 0.065)], &path, Vec3::Z, true, false);
    let off = v3(0.25, 0.42, 1.05);
    let mut h = Geo::default();
    for s in [(c0 + Vec3::Y * r0, c1 + Vec3::Y * r1), (c0 - Vec3::Y * r0, c1 - Vec3::Y * r1)] {
        h.bar(s.0, s.1, 0.09, 0.09, 5);
    }
    let k = both(w, area, "belt", Iso::new(BELT + off, Quat::IDENTITY), g.mesh, h.mesh, Motion::Slide(-off), Drive::Flag("belt-on"), 1.5, Noise::None);
    w.thin.push(k);
    w.parts[k].flies = true;
    w.stopped.push(Stopped { parts: vec![k], flag: "belt-on", words: ["Send it back on", "Let it come off"], until: "wheel", ..Default::default() });
    let mut g = Geo::default();
    wheel(&mut g, Vec3::ZERO, 0.65, 0.16, 6, RED);
    seen(w, area, "flywheel", Iso::new(v3(ENGINE.x - 0.60, 1.95, -11.0), Quat::IDENTITY), g.mesh, Motion::Spin { axis: Vec3::NEG_Z, rate: 5.0 }, Drive::Flag("fair:engine"), 1.0, Noise::None);
    w.wicks.push(WickDef { part: None, id: "firebox".into(), area, pos: FIRE, body: None, fuel: Fuel::Brazier, lit: false, shadow: false, mesh: None });
    b.a.steam.push(Steam { pos: ENGINE + v3(1.28, 3.10, 0.0), size: 0.22, when: "fair:engine", until: "" });
    w.rules.push(Rule { flag: "fair:engine", when: vec![When::Lit("firebox"), When::Flag("belt-on")], text: "It coughs, and turns over, and appears to remember what it was for.", keeps: false });
    // The last of its smoke, which has got as far as this.
    let mut g = Geo::default();
    for (k, (p, s)) in [(v3(1.20, 3.55, 0.1), 0.26f32), (v3(0.9, 4.05, 0.3), 0.40), (v3(0.35, 4.55, 0.55), 0.55), (v3(-0.5, 5.0, 0.9), 0.70)].into_iter().enumerate() {
        billow(&mut g, p, s, [0.34, 0.33, 0.33], 2440 + k as u64);
    }
    let k = seen(w, area, "smoke", Iso::new(ENGINE, Quat::IDENTITY), own(g.mesh), Motion::Here, Drive::While("", "fair:engine"), 1.0, Noise::None);
    w.parts[k].flies = true;
    notice(b, "fair-engine", "Read the notice", "fair-engine", Iso::yaw(on(-6.4, -7.9), 0.5));
}

// ---- The wheel ----

/// Something to sit in that hangs from a pin at the origin. Its floor is `HANG`
/// down, and it is open at both ends.
fn car(dye: Tint) -> [Mesh; 2] {
    let mut g = Geo::default();
    let y = -HANG;
    decking(&mut g, v3(-0.78, y - 0.05, -0.78), v3(0.78, y, 0.78), 0.195, DEAL, 2450);
    for s in [-1.0f32, 1.0] {
        g.mat(Mat::Wax, dye);
        g.bevel(v3(s * 0.76 - 0.025, y - 0.08, -0.80), v3(s * 0.76 + 0.025, y + 0.86, 0.80), 0.012);
        g.mat(Mat::Wax, GOLD);
        g.bar(v3(s * 0.76, y + 0.88, -0.80), v3(s * 0.76, y + 0.88, 0.80), 0.026, 0.026, 8);
        g.mat(Mat::Wood, [0.60, 0.44, 0.28]);
        g.bevel(v3((s * 0.44).min(s * 0.74), y + 0.40, -0.66), v3((s * 0.44).max(s * 0.74), y + 0.44, 0.66), 0.010);
        for t in [-0.62f32, 0.62] {
            g.bevel(v3(s * 0.50 - 0.03, y, t - 0.03), v3(s * 0.50 + 0.03, y + 0.405, t + 0.03), 0.008);
        }
        g.mat(Mat::Iron, BLACK);
        for t in [-0.74f32, 0.74] {
            g.bar(v3(s * 0.76, y - 0.04, t), v3(s * 0.76, -0.34, t), 0.018, 0.018, 7);
        }
        g.bar(v3(s * 0.76, -0.34, -0.74), v3(s * 0.90, 0.0, 0.0), 0.018, 0.018, 7);
        g.bar(v3(s * 0.76, -0.34, 0.74), v3(s * 0.90, 0.0, 0.0), 0.018, 0.018, 7);
    }
    // A striped top.
    for k in 0..8 {
        g.mat(Mat::Cloth, if k % 2 == 0 { dye } else { CREAM });
        let (a, c) = (-0.88 + 0.22 * k as f32, -0.66 + 0.22 * k as f32);
        for s in [-1.0f32, 1.0] {
            let q = [v3(0.0, -0.18, a), v3(0.0, -0.18, c), v3(s * 0.86, -0.36, c), v3(s * 0.86, -0.36, a)];
            let f = |g: &mut Geo, q: [Vec3; 4]| { g.quad(q[0], q[1], q[2], q[3]); let d = Vec3::Y * 0.012; g.quad(q[3] - d, q[2] - d, q[1] - d, q[0] - d) };
            f(&mut g, if s > 0.0 { q } else { [q[3], q[2], q[1], q[0]] });
            f(&mut g, if s > 0.0 { [q[3], q[2], q[2] - Vec3::Y * 0.14, q[3] - Vec3::Y * 0.14] } else { [q[2], q[3], q[3] - Vec3::Y * 0.14, q[2] - Vec3::Y * 0.14] });
        }
    }
    let h = boxes(&[(v3(-0.78, y - 0.05, -0.80), v3(0.78, y, 0.80)), (v3(-0.80, y, -0.80), v3(-0.72, y + 0.9, 0.80)), (v3(0.72, y, -0.80), v3(0.80, y + 0.9, 0.80))]);
    [own(g.mesh), h]
}

fn wheel(w: &mut World, b: &mut AreaBuilder, area: usize) {
    b.solid("wheel stand", Support::Rests, |g| {
        for s in [-1.0f32, 1.0] {
            g.mat(Mat::Wax, CREAM);
            let x = s * 1.42;
            for t in [-1.0f32, 1.0] {
                g.bar(v3(x + s * 0.45, -0.3, HUB.z + t * 3.1), v3(x, HUB.y, HUB.z), 0.13, 0.09, 10);
            }
            g.bar(v3(x + s * 0.24, 4.2, HUB.z - 1.62), v3(x + s * 0.24, 4.2, HUB.z + 1.62), 0.06, 0.06, 8);
            g.mat(Mat::Iron, BLACK);
            g.place(v3(x, HUB.y, HUB.z), Quat::from_rotation_z(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.14), v2(0.24, -0.14), v2(0.26, 0.0), v2(0.24, 0.14), v2(0.0, 0.14)], 18));
        }
        g.mat(Mat::Wood, shade(OLD, 0.9));
        g.bevel(v3(-0.95, -0.2, HUB.z + 0.86), v3(0.95, 0.19, HUB.z + 1.55), 0.015);
    });
    let mut g = Geo::default();
    for s in [-1.0f32, 1.0] {
        let x = s * 1.02;
        for (r, e, dye) in [(ARM, 0.060f32, RED), (ARM - 0.55, 0.034, CREAM), (2.4, 0.034, CREAM)] {
            let ring: Vec<Vec3> = (0..64).map(|i| { let t = TAU * i as f32 / 64.0; v3(x, t.cos() * r, t.sin() * r) }).collect();
            g.mat(Mat::Wax, dye);
            g.sweep(&ngon(7, e, 0.0), &ring, Vec3::X, true, false);
        }
        for i in 0..8 {
            let t = TAU * i as f32 / 8.0;
            let d = v3(0.0, t.cos(), t.sin());
            g.mat(Mat::Wax, RED);
            g.bar(v3(x, 0.0, 0.0), v3(x, 0.0, 0.0) + d * ARM, 0.055, 0.042, 8);
            g.mat(Mat::Wax, CREAM);
            let u = t + TAU / 16.0;
            g.bar(v3(x, 0.0, 0.0), v3(x, u.cos() * (ARM - 0.55), u.sin() * (ARM - 0.55)), 0.030, 0.026, 7);
            for (k, e) in [(t, 1.0f32), (t + TAU / 8.0, -1.0)] {
                let _ = e;
                g.bar(v3(x, k.cos() * ARM, k.sin() * ARM), v3(x, u.cos() * (ARM - 0.55), u.sin() * (ARM - 0.55)), 0.022, 0.022, 6);
            }
        }
    }
    g.mat(Mat::Iron, BLACK);
    g.bar(v3(-1.5, 0.0, 0.0), v3(1.5, 0.0, 0.0), 0.10, 0.10, 14);
    for i in 0..8 {
        let t = TAU * i as f32 / 8.0;
        g.bar(v3(-1.06, t.cos() * ARM, t.sin() * ARM), v3(1.06, t.cos() * ARM, t.sin() * ARM), 0.030, 0.030, 8);
    }
    let go = -1.5 * PI;
    let hub = w.parts.len();
    w.meshes.push(own(g.mesh));
    w.parts.push(Part { on: None, id: "big wheel", area, pose: Iso::new(HUB, Quat::IDENTITY), mesh: w.meshes.len() - 1, hull: None, solid: false, motion: Motion::Turn { axis: Vec3::X, angle: go }, by: Drive::Flag("wheel"), speed: 0.095, noise: Noise::Engine, plumb: false, flies: false });
    const CARS: [&str; 8] = ["car 0", "car 1", "car 2", "car 3", "car 4", "car 5", "car 6", "car 7"];
    let mut parts = vec![];
    for (i, id) in CARS.into_iter().enumerate() {
        let t = PI + TAU * i as f32 / 8.0;
        let [m, h] = car([RED, BLUE, [0.16, 0.36, 0.24], [0.74, 0.52, 0.14]][i % 4]);
        let k = both(w, area, id, Iso::new(HUB + v3(0.0, t.cos(), t.sin()) * ARM, Quat::IDENTITY), m, h, Motion::Turn { axis: Vec3::X, angle: -go }, Drive::Flag("wheel"), 0.095, Noise::None);
        w.parts[k].on = Some(hub);
        w.parts[k].solid = true;
        parts.push(k);
    }
    parts.push(hub);
    w.stopped.push(Stopped { parts, flag: "wheel", words: ["Let it go round", "Let it go back"], needs: vec![("fair:engine", true, "There is nothing turning it. The engine is out, and the belt is off.")], ..Default::default() });
}

// ---- The slide ----

/// How the slide lies at `t` of the way down: a point so far out from the
/// middle of the tower, and how far round it has got.
pub fn chute(t: f32) -> (impl Fn(f32) -> Vec3, f32) {
    let a = TAU * t;
    let y = mix(TOP - 0.02, 0.16, (t / 0.97).min(1.0));
    (move |r: f32| SLIDE + v3(a.sin() * r, y, -a.cos() * r), a)
}

/// A length of it, from one `t` to another.
fn length(g: &mut Geo, t0: f32, t1: f32) {
    let n = ((t1 - t0) * 72.0).round() as usize;
    let (ri, ro) = (1.60f32, 2.84f32);
    for k in 0..n {
        let (a, c) = (chute(mix(t0, t1, k as f32 / n as f32)).0, chute(mix(t0, t1, (k + 1) as f32 / n as f32)).0);
        for j in 0..5 {
            let (r0, r1) = (mix(ri, ro, j as f32 / 5.0), mix(ri, ro, (j + 1) as f32 / 5.0));
            g.mat(Mat::Wood, shade([0.84, 0.66, 0.42], 0.90 + 0.05 * (j % 3) as f32));
            g.quad(c(r0), c(r1), a(r1), a(r0));
            let d = Vec3::Y * 0.10;
            g.quad(a(r0) - d, a(r1) - d, c(r1) - d, c(r0) - d);
        }
        for (r, e, dye) in [(ro, 0.045f32, if k / 3 % 2 == 0 { RED } else { CREAM }), (ri, 0.03, RED)] {
            g.mat(Mat::Wax, dye);
            let (lo, hi) = (Vec3::Y * -0.11, Vec3::Y * 0.32);
            g.quad(c(r) + lo, c(r) + hi, a(r) + hi, a(r) + lo);
            g.quad(a(r + e) + lo, a(r + e) + hi, c(r + e) + hi, c(r + e) + lo);
            g.quad(a(r) + hi, c(r) + hi, c(r + e) + hi, a(r + e) + hi);
            g.quad(c(r) + lo, a(r) + lo, a(r + e) + lo, c(r + e) + lo);
        }
        for (e, f) in [(0usize, 1.0f32), (n - 1, -1.0)] {
            if k == e {
                let s = if f > 0.0 { &a } else { &c };
                let q = [s(ri), s(ro), s(ro) - Vec3::Y * 0.10, s(ri) - Vec3::Y * 0.10];
                g.mat(Mat::Wood, [0.70, 0.54, 0.34]);
                if f > 0.0 { g.quad(q[0], q[1], q[2], q[3]) } else { g.quad(q[3], q[2], q[1], q[0]) }
                let q = [s(ro) + Vec3::Y * 0.32, s(ro + 0.045) + Vec3::Y * 0.32, s(ro + 0.045) - Vec3::Y * 0.11, s(ro) - Vec3::Y * 0.11];
                if f > 0.0 { g.quad(q[0], q[1], q[2], q[3]) } else { g.quad(q[3], q[2], q[1], q[0]) }
            }
        }
    }
}

fn slide(w: &mut World, b: &mut AreaBuilder, area: usize) {
    b.solid("slide", Support::Shell, |g| {
        length(g, 0.0, GONE.0);
        length(g, GONE.1, 1.0);
    });
    b.solid("slide tower", Support::Rests, |g| g.at(SLIDE, |g| {
        // Striped like a stick of rock.
        let (n, m) = (16usize, 28usize);
        let r = 1.585;
        let p = |i: usize, j: usize| { let a = TAU * i as f32 / n as f32; v3(a.sin() * r, mix(-0.3, TOP - 0.12, j as f32 / m as f32), -a.cos() * r) };
        for i in 0..n {
            for j in 0..m {
                g.mat(Mat::Wax, if (i + j) / 4 % 2 == 0 { RED } else { CREAM });
                g.quad(p(i + 1, j), p(i, j), p(i, j + 1), p(i + 1, j + 1));
            }
        }
        g.mat(Mat::Wood, DEAL);
        g.lathe(&[v2(0.0, TOP - 0.14), v2(1.62, TOP - 0.14), v2(1.62, TOP), v2(0.0, TOP)], 32);
        // A top to it.
        g.mat(Mat::Wax, CREAM);
        for k in 0..4 {
            let a = FRAC_PI_2 * (k as f32 + 0.5);
            g.bar(v3(a.sin() * 1.48, TOP - 0.05, a.cos() * 1.48), v3(a.sin() * 1.48, TOP + 2.76, a.cos() * 1.48), 0.055, 0.050, 10);
        }
        g.mat(Mat::Wood, DEAL);
        g.lathe(&[v2(1.78, TOP + 2.38), v2(1.855, TOP + 2.38), v2(1.855, TOP + 2.47), v2(1.78, TOP + 2.47), v2(1.78, TOP + 2.38)], 16);
        for k in 0..16 {
            let (a, c) = (TAU * k as f32 / 16.0, TAU * (k + 1) as f32 / 16.0);
            let q = |t: f32, r: f32, y: f32| v3(t.cos() * r, TOP + y, -t.sin() * r);
            g.mat(Mat::Cloth, if k % 2 == 0 { RED } else { CREAM });
            for (r0, y0, r1, y1) in [(1.85f32, 2.45f32, 1.0f32, 3.10f32), (1.0, 3.10, 0.03, 4.75)] {
                g.quad(q(a, r0, y0), q(c, r0, y0), q(c, r1, y1), q(a, r1, y1));
                g.quad(q(c, r0, y0 - 0.02), q(a, r0, y0 - 0.02), q(a, r1, y1 - 0.02), q(c, r1, y1 - 0.02));
            }
            g.mat(Mat::Wax, BLUE);
            g.quad(q(a, 1.86, 2.22), q(c, 1.86, 2.22), q(c, 1.86, 2.50), q(a, 1.86, 2.50));
            g.quad(q(c, 1.84, 2.22), q(a, 1.84, 2.22), q(a, 1.84, 2.50), q(c, 1.84, 2.50));
        }
        g.mat(Mat::Wax, GOLD);
        g.at(Vec3::Y * (TOP + 4.7), |g| g.lathe(&[v2(0.0, -0.05), v2(0.10, 0.04), v2(0.12, 0.13), v2(0.02, 0.28), v2(0.015, 0.8), v2(0.0, 0.82)], 12));
        // A rail, but not where people get on and off.
        g.mat(Mat::Iron, BLACK);
        let m = 48;
        for i in 0..m {
            let t = TAU * i as f32 / m as f32;
            let deg = t.to_degrees();
            if deg < 40.0 || deg > 350.0 || (deg - 180.0).abs() < 32.0 {
                continue;
            }
            let (s, c) = (t.sin() * 1.56, -t.cos() * 1.56);
            g.bar(v3(s, TOP - 0.02, c), v3(s, TOP + 0.95, c), 0.013, 0.013, 6);
            let u = TAU * (i + 1) as f32 / m as f32;
            let e = u.to_degrees();
            if !(e > 350.0 || (e - 180.0).abs() < 32.0) {
                g.bar(v3(s, TOP + 0.95, c), v3(u.sin() * 1.56, TOP + 0.95, -u.cos() * 1.56), 0.020, 0.020, 7);
            }
        }
    }));
    b.solid("slide posts", Support::Rests, |g| {
        g.mat(Mat::Wax, CREAM);
        for t in [0.05f32, 0.125, 0.205, 0.285, 0.535, 0.60, 0.68, 0.76, 0.84] {
            let p = chute(t).0(2.72);
            g.bar(v3(p.x, -0.3, p.z), p - Vec3::Y * 0.09, 0.060, 0.050, 9);
        }
    });
    // What has come off it.
    let mut g = Geo::default();
    length(&mut g, GONE.0 + 0.0015, GONE.1 - 0.0015);
    let m = g.mesh;
    let k = both(w, area, "piece of the slide", Iso::new(FELL, Quat::IDENTITY), m.clone(), m, Motion::Climb { by: -FELL, soft: 0.2 }, Drive::Flag("slide-whole"), 0.62, Noise::Wood);
    w.stopped.push(Stopped { parts: vec![k], flag: "slide-whole", words: ["Send it back up", "Let it fall off"], ..Default::default() });
    // And what it has come down on.
    b.solid("bales", Support::Rests, |g| {
        let mut r = Rng::new(2461);
        let p = chute(GONE.0 + 0.03).0(2.2) + FELL;
        for (x, z, n) in [(p.x, p.z, 3usize), (p.x + 1.15, p.z + 0.1, 2), (p.x + 0.4, p.z - 0.85, 1)] {
            for k in 0..n {
                let h = ((p.y - 0.12) / 3.0).max(0.3);
                g.place(on(x, z).with_y(0.0) + Vec3::Y * h * k as f32, Quat::from_rotation_y(r.range(-0.12, 0.12)), |g| {
                    g.mat(Mat::Litter, [1.5, 1.35, 0.85]);
                    g.bevel(v3(-0.55, if k == 0 { -0.1 } else { 0.0 }, -0.40), v3(0.55, h, 0.40), 0.04);
                    g.mat(Mat::Cloth, HEMP);
                    for x in [-0.25f32, 0.25] {
                        g.boxy(v3(x - 0.012, 0.0, -0.405), v3(x + 0.012, h + 0.004, 0.405));
                    }
                });
            }
        }
    });
    notice(b, "fair-slide", "Read the notice", "fair-slide", Iso::yaw(on(3.3, -15.4), -0.35));
}

// ---- The swing-boat ----

fn boat(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let pivot = v3(BOAT.x, BOAT.y + GUN + LONG, BOAT.z);
    let up = ((pivot.y - (BROW + 0.05 + GUN)) / LONG).acos();
    b.solid("swing stand", Support::Rests, |g| {
        for s in [-1.0f32, 1.0] {
            g.mat(Mat::Wax, BLUE);
            let x = s * 1.30;
            for t in [-1.0f32, 1.0] {
                g.bar(v3(x + s * 0.5, -0.3, pivot.z + t * 2.6), v3(x, pivot.y, pivot.z), 0.12, 0.09, 10);
            }
            g.mat(Mat::Wax, GOLD);
            g.at(v3(x, pivot.y + 0.05, pivot.z), |g| g.lathe(&[v2(0.0, 0.0), v2(0.16, 0.05), v2(0.18, 0.18), v2(0.0, 0.36)], 14));
        }
        g.mat(Mat::Wax, CREAM);
        g.bar(v3(-1.35, pivot.y, pivot.z), v3(1.35, pivot.y, pivot.z), 0.09, 0.09, 12);
        g.mat(Mat::Wood, shade(OLD, 0.9));
        g.bevel(v3(-0.7, -0.2, BOAT.z + 1.06), v3(0.7, 0.19, BOAT.z + 1.60), 0.015);
    });
    let mut g = Geo::default();
    for s in [-1.0f32, 1.0] {
        g.mat(Mat::Iron, BLACK);
        g.bar(v3(s * 0.88, 0.0, 0.0), v3(s * 0.70, -LONG, 0.0), 0.030, 0.030, 9);
        g.place(v3(s * 0.88, 0.0, 0.0), Quat::from_rotation_z(FRAC_PI_2), |g| g.lathe(&[v2(0.13, -0.06), v2(0.15, 0.0), v2(0.13, 0.06), v2(0.0, 0.06)], 14));
    }
    g.bar(v3(-0.74, -LONG, 0.0), v3(0.74, -LONG, 0.0), 0.026, 0.026, 8);
    let arms = w.parts.len();
    w.meshes.push(g.mesh);
    w.parts.push(Part { on: None, id: "swing arms", area, pose: Iso::new(pivot, Quat::IDENTITY), mesh: w.meshes.len() - 1, hull: None, solid: false, motion: Motion::Turn { axis: Vec3::X, angle: up }, by: Drive::Flag("swing"), speed: 0.42, noise: Noise::Iron, plumb: false, flies: false });
    // A little boat, with a face at either end.
    let mut g = Geo::default();
    let y = -GUN;
    decking(&mut g, v3(-0.56, y - 0.05, -0.98), v3(0.56, y, 0.98), 0.19, DEAL, 2470);
    for s in [-1.0f32, 1.0] {
        for j in 0..4 {
            let (y0, y1) = (y - 0.08 + 0.235 * j as f32, y - 0.08 + 0.235 * (j + 1) as f32);
            g.mat(Mat::Wax, if j % 2 == 0 { RED } else { CREAM });
            let out = 0.57 + 0.022 * j as f32;
            g.bevel(v3((s * out).min(s * (out + 0.035)), y0, -1.0), v3((s * out).max(s * (out + 0.035)), y1 + 0.004, 1.0), 0.006);
        }
        g.mat(Mat::Wax, GOLD);
        g.bar(v3(s * 0.66, y + 0.87, -1.0), v3(s * 0.66, y + 0.87, 1.0), 0.026, 0.026, 8);
        g.mat(Mat::Iron, BLACK);
        g.bar(v3(s * 0.66, y + 0.84, 0.0), v3(s * 0.69, 0.02, 0.0), 0.030, 0.034, 8);
        g.mat(Mat::Wax, GOLD);
        for t in [-1.0f32, 1.0] {
            // Curled up at the corners.
            let c: Vec<Vec3> = (0..9).map(|k| { let a = k as f32 * 0.52; v3(s * 0.66, y + 0.87 + 0.13 * a.sin() + 0.02 * k as f32, t * (1.0 + 0.13 * (1.0 - a.cos()))) }).collect();
            g.sweep(&ngon(6, 0.024, 0.0), &c, Vec3::X, false, true);
        }
    }
    let h = boxes(&[(v3(-0.62, y - 0.05, -1.0), v3(0.62, y, 1.0)), (v3(-0.70, y, -1.0), v3(-0.57, y + 0.9, 1.0)), (v3(0.57, y, -1.0), v3(0.70, y + 0.9, 1.0))]);
    let k = both(w, area, "swing-boat", Iso::new(BOAT + Vec3::Y * GUN, Quat::IDENTITY), own(g.mesh), h, Motion::Turn { axis: Vec3::X, angle: -up }, Drive::Flag("swing"), 0.42, Noise::None);
    w.parts[k].on = Some(arms);
    w.parts[k].solid = true;
    w.stopped.push(Stopped { parts: vec![k, arms], flag: "swing", words: ["Send it back up", "Let it swing down"], ..Default::default() });
    notice(b, "fair-swing", "Read the notice", "fair-swing", Iso::yaw(on(2.5, -24.3), -0.3));
}

// ---- Round about ----

fn about(w: &mut World, b: &mut AreaBuilder, area: usize) {
    notice(b, "fair-bill", "Read the bill", "fair-bill", Iso::yaw(on(3.1, 23.0), -0.25));
    let p = on(-4.0, 22.2);
    b.solid("pay-box", Support::Rests, |g| g.place(p, Quat::from_rotation_y(0.25), |g| {
        for (k, (a, c)) in [(v3(-0.75, -0.2, -0.6), v3(0.75, 1.0, -0.54)), (v3(-0.75, -0.2, 0.54), v3(0.75, 1.0, 0.60)), (v3(-0.75, -0.2, -0.6), v3(-0.69, 2.3, 0.6)), (v3(0.69, -0.2, -0.6), v3(0.75, 2.3, 0.6)), (v3(-0.75, 1.0, -0.6), v3(0.75, 2.3, -0.54))].into_iter().enumerate() {
            g.mat(Mat::Wax, if k % 2 == 0 { RED } else { shade(RED, 0.94) });
            g.bevel(a, c, 0.010);
        }
        g.mat(Mat::Wood, [0.62, 0.46, 0.28]);
        for (x, z) in [(-0.71f32, -0.56f32), (0.71, -0.56), (-0.71, 0.56), (0.71, 0.56)] {
            g.bar(v3(x, -0.1, z), v3(x, 2.56, z), 0.035, 0.035, 7);
        }
        g.bevel(v3(-0.80, 0.98, 0.40), v3(0.80, 1.03, 0.78), 0.010);
        g.mat(Mat::Wax, GOLD);
        g.bevel(v3(-0.80, 2.05, 0.52), v3(0.80, 2.32, 0.64), 0.012);
        for k in 0..8 {
            g.mat(Mat::Cloth, if k % 2 == 0 { BLUE } else { CREAM });
            let (a, c) = (-0.9 + 0.225 * k as f32, -0.675 + 0.225 * k as f32);
            g.quad(v3(a, 2.28, 0.80), v3(c, 2.28, 0.80), v3(c * 0.15, 3.05, 0.0), v3(a * 0.15, 3.05, 0.0));
            g.quad(v3(c, 2.28, -0.75), v3(a, 2.28, -0.75), v3(a * 0.15, 3.05, 0.0), v3(c * 0.15, 3.05, 0.0));
        }
        g.mat(Mat::Cloth, BLUE);
        for s in [-1.0f32, 1.0] {
            let q = [v3(s * 0.9, 2.28, 0.80), v3(s * 0.9, 2.28, -0.75), v3(s * 0.135, 3.05, 0.0)];
            if s > 0.0 { g.tri(q[0], q[1], q[2]) } else { g.tri(q[1], q[0], q[2]) }
        }
    }));
    b.a.signs.push(Sign { text: "PAY HERE", pose: Iso::new(p + Quat::from_rotation_y(0.25) * v3(0.0, 2.185, 0.6425), Quat::from_rotation_y(0.25)), w: 1.4, h: 0.24, size: 0.16, ink: [0.20, 0.07, 0.05], ..Default::default() });
    b.interact(Interact::new("pay-box", "Look in the pay-box", Verb::Listen(&["A cash tin, a cushion, and half a pasty. In the tin is one coin, with a likeness on it that you have begun to recognise, and a note: \"For the wheel. Keep the change. C. V.\" There would not have been any."]), p + v3(0.1, 1.15, 0.45), 0.5, 2.6));
    b.interact(Interact::new("backwards", "Look at the little shoes", Verb::Listen(&["A man's boots, size ten, side by side on the grass where he got on. Next to them, where he got off, a pair of very small ones. There is a grey hair on the step."]), on(3.4, 20.9) + Vec3::Y * 0.15, 0.40, 2.6));
    let shoe = props::boot();
    b.solid("boots on the grass", Support::Rests, |g| {
        g.place(on(3.1, 20.9) + Vec3::Y * 0.01, Quat::from_rotation_y(2.9), |g| crate::places::lodging::fittings::boots(g, &shoe, [0.20, 0.13, 0.08]));
        g.with(Affine3A::from_scale_rotation_translation(Vec3::splat(0.48), Quat::from_rotation_y(0.3), on(3.75, 20.95) + Vec3::Y * 0.008), |g| crate::places::lodging::fittings::boots(g, &shoe, [0.20, 0.13, 0.08]));
    });
    // Stalls down one side, and a hoop-la.
    b.solid("fair stalls", Support::Rests, |g| {
        let mut r = Rng::new(2480);
        for (i, (x, z, turn)) in [(12.5f32, 4.5f32, -1.35f32), (13.0, -1.5, -1.5), (-13.0, 6.0, 1.4)].into_iter().enumerate() {
            g.place(on(x, z) - Vec3::Y * 0.03, Quat::from_rotation_y(turn), |g| stall(g, [0, 2, 1][i], &mut r));
        }
        let c = on(8.2, 8.2);
        g.at(c, |g| {
            g.mat(Mat::Wax, CREAM);
            g.lathe(&[v2(1.25, -0.2), v2(1.25, 0.70), v2(1.30, 0.74), v2(1.30, 0.78), v2(0.0, 0.78)], 28);
            g.mat(Mat::Wax, BLUE);
            g.lathe(&[v2(1.256, 0.06), v2(1.26, 0.07), v2(1.26, 0.20), v2(1.256, 0.21)], 28);
            g.mat(Mat::Cloth, RED);
            g.lathe(&[v2(1.18, 0.78), v2(1.18, 0.788), v2(0.0, 0.79)], 28);
            // A jug, a clock, a china dog's worth of nothing in particular; and a hat.
            for (k, (x, z)) in [(0.55f32, 0.30f32), (-0.50, 0.55), (-0.62, -0.35), (0.35, -0.70)].into_iter().enumerate() {
                g.mat(Mat::Wax, [[0.30, 0.44, 0.62], [0.80, 0.70, 0.30], [0.72, 0.34, 0.30], [0.86, 0.84, 0.78]][k]);
                g.at(v3(x, 0.789, z), |g| g.lathe(&[v2(0.0, 0.0), v2(0.055, 0.0), v2(0.085, 0.07), v2(0.05, 0.16), v2(0.07, 0.21), v2(0.05, 0.21), v2(0.0, 0.08)], 16));
            }
            g.mat(Mat::Cloth, [0.045, 0.045, 0.05]);
            g.at(v3(0.0, 0.79, -0.05), |g| {
                g.lathe(&[v2(0.0, 0.0), v2(0.125, 0.0), v2(0.118, 0.06), v2(0.135, 0.34), v2(0.24, 0.37), v2(0.235, 0.385), v2(0.125, 0.355), v2(0.108, 0.06), v2(0.0, 0.05)], 26);
                g.mat(Mat::Wax, [0.55, 0.05, 0.10]);
                g.lathe(&[v2(0.1375, 0.27), v2(0.139, 0.28), v2(0.139, 0.315), v2(0.1375, 0.325)], 26);
            });
        });
        // Rings, in the air, on their way.
        let _ = &mut r;
    });
    let c = on(8.2, 8.2);
    let mut g = Geo::default();
    g.mat(Mat::Wood, [0.80, 0.62, 0.36]);
    for (p, a) in [(v3(-1.2, 1.55, 0.9), 0.5f32), (v3(-0.45, 1.40, 0.45), 0.9), (v3(-1.8, 1.45, 1.35), 0.2)] {
        let ring: Vec<Vec3> = (0..24).map(|i| { let t = TAU * i as f32 / 24.0; p + Quat::from_rotation_x(a) * v3(0.15 * t.cos(), 0.0, 0.15 * t.sin()) }).collect();
        g.sweep(&ngon(6, 0.010, 0.0), &ring, Vec3::Y, true, false);
    }
    let k = seen(w, area, "hoops", Iso::new(c, Quat::IDENTITY), g.mesh, Motion::Here, Drive::While("", "evening"), 1.0, Noise::None);
    w.parts[k].flies = true;
    let mut g = Geo::default();
    for (k, (p, s)) in [(v3(0.03, 1.26, -0.05), 0.085f32), (v3(0.10, 1.46, 0.02), 0.11), (v3(0.24, 1.72, 0.10), 0.14)].into_iter().enumerate() {
        billow(&mut g, p, s, [0.93, 0.94, 0.97], 2490 + k as u64);
    }
    let k = seen(w, area, "small clouds", Iso::new(c, Quat::IDENTITY), own(g.mesh), Motion::Here, Drive::While("", "evening"), 1.0, Noise::None);
    w.parts[k].flies = true;
    b.interact(Interact::new("tall-hat", "Look at the prizes", Verb::Listen(&["A tall black hat, put down on its crown among the jugs. A leaf or two has blown into it. What is coming out of it, one after another, is small clouds. It has been nobody's turn to wonder about it since Thursday."]), c + v3(0.0, 1.05, 0.0), 0.62, 2.9));
    // Toffee apples, in the grass, where somebody put them down to point.
    notice(b, "fair-tally", "Read the slate", "fair-tally", Iso::yaw(on(-8.2, 11.6), 0.7));
}

/// The ghost train, from outside: a shed with a great deal of paint on it.
fn shed(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let (z0, z1) = SHED;
    let (half, high) = (5.3f32, 3.5f32);
    let y = BROW;
    const NIGHT: Tint = [0.10, 0.11, 0.20];
    b.solid("ghost train", Support::Shell, |g| {
        for (z, x, turn) in [(z0 - 0.1, DOORS.0, 0.0f32), (z1 + 0.1, DOORS.1, PI)] {
            g.place(v3(0.0, y, z), Quat::from_rotation_y(turn), |g| {
                g.mat(Mat::Wax, NIGHT);
                g.wall(-half, half, -0.5, high, 0.20, &[Hole { x: if turn > 0.0 { -x } else { x }, ..super::train::DOOR }]);
            });
        }
        g.mat(Mat::Wood, shade(NIGHT, 1.2));
        for s in [-1.0f32, 1.0] {
            g.boxy(v3((s * half).min(s * (half - 0.2)), y - 0.5, z1 + 0.2), v3((s * half).max(s * (half - 0.2)), y + high, z0 - 0.2));
        }
        g.mat(Mat::Slate, [0.20, 0.20, 0.24]);
        g.boxy(v3(-half - 0.1, y + high - 0.01, z1 - 0.1), v3(half + 0.1, y + high + 0.08, z0 + 0.1));
    });
    b.solid("ghost train front", Support::Fixed, |g| g.at(v3(0.0, y, z0), |g| {
        let trim: Tint = [0.52, 0.42, 0.16];
        // Hills, along the foot of it, and ghosts going over them.
        for (x, k, sad) in [(0.1f32, 1.15f32, false), (1.75, 0.92, true), (3.4, 1.05, false)] {
            g.place(v3(x, 0.62 + 0.12 * (x * 2.0).sin(), 0.030), Quat::from_rotation_z(-0.10), |g| super::train::board_ghost(g, k, sad));
        }
        g.mat(Mat::Wax, [0.05, 0.12, 0.09]);
        for k in 0..9 {
            let (a, c) = (-1.45 + 0.75 * k as f32, (-1.45 + 0.75 * (k + 1) as f32).min(half - 0.02));
            let h = |x: f32| 0.58 + 0.20 * (x * 1.3).sin() + 0.08 * (x * 3.1).sin();
            if c > a {
                g.quad(v3(a, -0.3, 0.055), v3(c, -0.3, 0.055), v3(c, h(c), 0.055), v3(a, h(a), 0.055));
                g.quad(v3(a, h(a), 0.055), v3(c, h(c), 0.055), v3(c, h(c), 0.0), v3(a, h(a), 0.0));
            }
        }
        g.mat(Mat::Wax, trim);
        for (a, c) in [(v3(-half - 0.05, high - 0.12, 0.0), v3(half + 0.05, high + 0.10, 0.10)), (v3(-half - 0.05, -0.3, 0.0), v3(-half + 0.14, high, 0.08)), (v3(half - 0.14, -0.3, 0.0), v3(half + 0.05, high, 0.08))] {
            g.bevel(a, c, 0.015);
        }
        for s in [-1.0f32, 1.0] {
            g.bevel(v3(DOORS.0 + s * 1.03 - 0.08, -0.3, 0.0), v3(DOORS.0 + s * 1.03 + 0.08, 2.45, 0.09), 0.012);
        }
        g.bevel(v3(DOORS.0 - 1.11, 2.36, 0.0), v3(DOORS.0 + 1.11, 2.52, 0.10), 0.012);
        // A board along the top, for the name of it.
        g.mat(Mat::Wax, [0.46, 0.10, 0.08]);
        g.bevel(v3(-3.6, high + 0.05, -0.16), v3(3.6, high + 1.05, -0.04), 0.02);
        g.mat(Mat::Wood, [0.50, 0.40, 0.28]);
        for x in [-2.8f32, 2.8] {
            g.bar(v3(x, high + 0.9, -0.16), v3(x, high + 0.06, -0.95), 0.03, 0.03, 7);
        }
    }));
    b.a.signs.push(Sign { text: "THE GHOST TRAIN", pose: Iso::new(v3(0.0, y + high + 0.55, z0 - 0.0385), Quat::IDENTITY), w: 7.0, h: 0.8, size: 0.62, ink: [2.0, 6.4, 3.4], ..Default::default() });
    b.solid("ghost train back", Support::Fixed, |g| g.place(v3(0.0, y, z1), Quat::from_rotation_y(PI), |g| {
        g.mat(Mat::Wood, [0.40, 0.34, 0.27]);
        for s in [-1.0f32, 1.0] {
            g.bevel(v3(-DOORS.1 + s * 1.03 - 0.07, -0.3, 0.0), v3(-DOORS.1 + s * 1.03 + 0.07, 2.45, 0.07), 0.010);
        }
        g.bevel(v3(-DOORS.1 - 1.10, 2.36, 0.0), v3(-DOORS.1 + 1.10, 2.50, 0.08), 0.010);
        for x in [-half + 0.1, 0.2, 1.9, 3.6, half - 0.1] {
            g.bevel(v3(x - 0.05, -0.3, 0.0), v3(x + 0.05, high, 0.06), 0.010);
        }
    }));
    b.a.signs.push(Sign { text: "WAY OUT\nMind your head.\nNot that anybody does.", pose: Iso::new(v3(-1.05, y + 1.6, z1 - 0.0105), Quat::from_rotation_y(PI)), w: 1.4, h: 0.7, size: 0.135, ink: [5.0, 4.4, 2.0], ..Default::default() });
    b.solid("third hoarding", Support::Rests, |g| {
        for (x0, x1, s) in [(-22.0f32, -half - 0.02, 5u64), (half + 0.02, 22.0, 6)] {
            g.at(Vec3::Y * y, |g| hoarding(g, x0, x1, (z0 + z1) * 0.5, 3.2, s));
        }
    });
    b.portal("train", Iso::yaw(v3(DOORS.0, y, z0 - 0.1), 0.0), super::train::DOOR);
    b.portal("train, out", Iso::yaw(v3(DOORS.1, y, z1 + 0.1), PI), super::train::DOOR);
    let _ = (w, area);
}

fn brow(w: &mut World, b: &mut AreaBuilder, area: usize) {
    b.solid("bank", Support::Fixed, |g| revet(g, -24.0, 24.0, BANK, -0.2, BROW, 1.1, 2501));
    // Paving round the well, and the well.
    b.solid("round the well", Support::Shell, |g| {
        let (r0, r1) = (0.715f32, 2.55f32);
        let n = 24;
        for k in 0..n {
            let (a, c) = (TAU * k as f32 / n as f32, TAU * (k + 1) as f32 / n as f32);
            let mid = (r0 + r1) * 0.55;
            for (i, (p, q)) in [(r0, mid), (mid, r1)].into_iter().enumerate() {
                g.mat(Mat::Ashlar, shade([0.64, 0.60, 0.52], 0.90 + 0.05 * ((k * 5 + i * 3) % 4) as f32));
                let at = |t: f32, r: f32, y: f32| v3(WELL.x + t.cos() * r, WELL.y + y, WELL.z - t.sin() * r);
                g.quad(at(a, p, 0.06), at(a, q, 0.06), at(c, q, 0.06), at(c, p, 0.06));
                if i == 1 {
                    g.quad(at(a, q, -0.5), at(c, q, -0.5), at(c, q, 0.06), at(a, q, 0.06));
                }
            }
        }
    });
    well::build(w, b, area, Iso::new(WELL + Vec3::Y * 0.02, Quat::IDENTITY));
    // A bench, and what she had with her.
    b.solid("bench", Support::Rests, |g| g.at(BENCH, |g| {
        g.mat(Mat::Wood, [0.56, 0.44, 0.30]);
        for k in 0..4 {
            g.bevel(v3(-1.0, 0.44, -0.24 + 0.125 * k as f32), v3(1.0, 0.48, -0.13 + 0.125 * k as f32), 0.008);
        }
        for k in 0..2 {
            g.bevel(v3(-1.0, 0.64 + 0.17 * k as f32, -0.30 - 0.02 * k as f32), v3(1.0, 0.76 + 0.17 * k as f32, -0.265 - 0.02 * k as f32), 0.008);
        }
        for s in [-0.86f32, 0.86] {
            g.mat(Mat::Iron, BLACK);
            g.bevel(v3(s - 0.03, -0.1, -0.28), v3(s + 0.03, 0.445, -0.22), 0.008);
            g.bevel(v3(s - 0.03, -0.1, 0.20), v3(s + 0.03, 0.445, 0.26), 0.008);
            g.bar(v3(s, 0.43, -0.25), v3(s, 0.98, -0.335), 0.024, 0.020, 7);
        }
        // A child's coat, folded; she had brought it in case.
        g.mat(Mat::Cloth, [0.24, 0.30, 0.42]);
        g.bevel(v3(-0.62, 0.48, -0.17), v3(-0.18, 0.545, 0.17), 0.03);
        g.mat(Mat::Cloth, [0.27, 0.33, 0.46]);
        g.bevel(v3(-0.59, 0.54, -0.14), v3(-0.22, 0.585, 0.13), 0.02);
    }));
    b.interact(Interact::new("small-coat", "Look at the coat", Verb::Listen(&["A boy's coat, folded, with the collar turned in. There is a bun in the pocket, in a handkerchief. She had thought of everything else."]), BENCH + v3(-0.40, 0.58, 0.0), 0.32, 2.4));
    paper(b, "fair-bench", "Read the card", "fair-bench", Iso::new(BENCH + v3(0.28, 0.483, -0.02), Quat::from_rotation_y(0.25) * Quat::from_rotation_x(-FRAC_PI_2)), v2(0.13, 0.085));
    // Her tea.
    let blue: Tint = [0.22, 0.34, 0.60];
    let mut g = Geo::default();
    g.place(Vec3::ZERO, Quat::from_rotation_z(-1.25) * Quat::from_rotation_x(0.35), |g| {
        g.mat(Mat::Wax, blue);
        g.lathe(&[v2(0.0, -0.035), v2(0.022, -0.035), v2(0.025, -0.026), v2(0.040, 0.005), v2(0.046, 0.036), v2(0.0425, 0.036), v2(0.036, 0.006), v2(0.0, -0.022)], 22);
        let ear: Vec<Vec3> = (0..9).map(|k| { let a = -1.3 + 2.6 * k as f32 / 8.0; v3(-0.040 - 0.022 * a.cos(), 0.004 + 0.021 * a.sin(), 0.0) }).collect();
        g.sweep(&ngon(6, 0.0042, 0.0), &ear, Vec3::Z, false, true);
    });
    let fall = v3(0.30, BROW + 0.055 - CUP.y, 0.10);
    let k = both(w, area, "cup", Iso::new(CUP, Quat::IDENTITY), g.mesh, boxes(&[(v3(-0.10, -0.10, -0.10), v3(0.16, 0.10, 0.10))]), Motion::Slide(fall), Drive::Flag("tea-down"), 2.6, Noise::None);
    w.parts[k].flies = true;
    w.thin.push(k);
    w.stopped.push(Stopped { parts: vec![k], flag: "tea-down", words: ["Let it fall", "Put it back"], until: "evening", ..Default::default() });
    let mut g = Geo::default();
    g.mat(Mat::Wax, [0.42, 0.20, 0.07]);
    let s = [(0.03f32, 0.01f32, 0.030f32), (0.085, 0.030, 0.024), (0.14, 0.030, 0.017), (0.19, 0.005, 0.021), (0.235, -0.035, 0.012), (0.26, -0.065, 0.003)];
    g.loft(s.len(), Vec3::Z, false, true, 12, |i| v3(s[i].0, s[i].1, 0.03 * s[i].0), |i, k| Vec2::from_angle(TAU * k as f32 / 12.0) * v2(s[i].2, s[i].2 * 1.5));
    for (p, r) in [(v3(0.29, -0.02, 0.05), 0.011f32), (v3(0.27, 0.05, -0.02), 0.008), (v3(0.33, -0.09, 0.0), 0.009), (v3(0.22, 0.07, 0.03), 0.006)] {
        g.with(Affine3A::from_scale_rotation_translation(Vec3::splat(r), Quat::IDENTITY, p), |g| ball(g, 9));
    }
    let k = seen(w, area, "tea, falling", Iso::new(CUP, Quat::IDENTITY), g.mesh, Motion::Here, Drive::While("", "tea-down"), 1.0, Noise::None);
    w.parts[k].flies = true;
    w.rules.push(Rule { flag: "evening", when: vec![When::At("cup", 1.0)], text: "That was her tea finished. Down in the town a clock strikes the last of four, and then, having got the idea, goes on.", keeps: true });

    // The hill over there, and who is on it once there is an evening to sit out in.
    let top = v3(FAR.x, lie(FAR.x, FAR.z), FAR.z);
    let mut g = Geo::default();
    let cloth = |g: &mut Geo, c: Vec3, h: Vec3, dye: Tint| {
        g.mat(Mat::Cloth, dye);
        g.with(Affine3A::from_scale_rotation_translation(h, Quat::IDENTITY, c), |g| ball(g, 12));
    };
    for (x, k, dye) in [(-0.45f32, 1.0f32, [0.36, 0.16, 0.14]), (0.45, 0.70, [0.62, 0.52, 0.36])] {
        g.with(Affine3A::from_scale_rotation_translation(Vec3::splat(k), Quat::IDENTITY, v3(x, 0.0, 0.0)), |g| {
            cloth(g, v3(0.0, 0.34, 0.0), v3(0.20, 0.36, 0.15), dye);
            cloth(g, v3(0.0, 0.10, 0.28), v3(0.19, 0.11, 0.42), dye);
            for s in [-1.0f32, 1.0] {
                g.bar(v3(s * 0.17, 0.56, -0.02), v3(s * 0.24, 0.02, -0.30), 0.060, 0.038, 8);
            }
            g.mat(Mat::Wax, [0.66, 0.50, 0.40]);
            g.with(Affine3A::from_scale_rotation_translation(v3(0.095, 0.115, 0.105), Quat::from_rotation_x(-0.4), v3(0.0, 0.83, -0.03)), |g| ball(g, 12));
            g.mat(Mat::Leather, [0.16, 0.10, 0.06]);
            g.with(Affine3A::from_scale_rotation_translation(v3(0.105, 0.110, 0.100), Quat::from_rotation_x(-0.4), v3(0.0, 0.85, -0.065)), |g| ball(g, 12));
        });
    }
    seen(w, area, "two people", Iso::new(top - Vec3::Y * 0.06, Quat::IDENTITY), g.mesh, Motion::Here, Drive::Flag("evening"), 1.0, Noise::None);
    b.a.beacons.push(Beacon { flag: "evening", pos: top + v3(0.02, 0.16, 0.55), size: 0.30, color: v3(1.0, 0.62, 0.26) * 1.6, reach: 4.5 });
    // Something to look at them through.
    let eye = on(-3.9, -52.9);
    let aim = Quat::from_rotation_y((-(FAR.x - eye.x)).atan2(-(FAR.z - eye.z)));
    b.solid("telescope", Support::Rests, |g| g.place(eye, aim, |g| {
        g.mat(Mat::Iron, BLACK);
        g.lathe(&[v2(0.20, -0.2), v2(0.20, 0.04), v2(0.07, 0.10), v2(0.055, 1.18), v2(0.08, 1.22), v2(0.0, 1.24)], 18);
        g.mat(Mat::Bronze, BRASS);
        g.bevel(v3(-0.07, 1.20, -0.09), v3(0.07, 1.34, 0.09), 0.02);
        g.bar(v3(0.0, 1.38, 0.34), v3(0.0, 1.42, -0.42), 0.055, 0.070, 16);
        g.bar(v3(0.0, 1.375, 0.44), v3(0.0, 1.38, 0.33), 0.034, 0.040, 14);
        g.mat(Mat::Slate, [0.04, 0.05, 0.06]);
        g.bar(v3(0.0, 1.42, -0.415), v3(0.0, 1.4205, -0.4225), 0.058, 0.058, 14);
    }));
    let at = eye + aim * v3(0.0, 1.40, 0.10);
    b.interact(Interact::new("telescope", "Look through it", Verb::Listen(&["A hill, a good way off, and a kite over it. There is nobody on the other end of the string. It is a good hill. You would want to sit on it, if there were ever an evening to do it in."]), at, 0.36, 2.4).until("evening"));
    b.interact(Interact::new("two-people", "Look through it", Verb::Listen(&["Two people on the far hill, sitting down, one large and one small, with a lantern. The small one has hold of the string and is pointing at the kite. The large one is looking at the small one."]), at, 0.36, 2.4).after("evening"));
    // A kite, over that hill, all afternoon.
    let kite = top + v3(6.0, 17.0, 10.0);
    let mut g = Geo::default();
    g.place(kite, Quat::from_rotation_y(0.4) * Quat::from_rotation_x(-0.5), |g| {
        let p = [v3(0.0, 0.95, 0.0), v3(0.62, 0.25, 0.0), v3(0.0, -0.95, 0.0), v3(-0.62, 0.25, 0.0)];
        let m = v3(0.0, 0.25, 0.10);
        for i in 0..4 {
            g.mat(Mat::Cloth, if i % 2 == 0 { RED } else { [0.84, 0.62, 0.20] });
            g.tri(p[i], p[(i + 1) % 4], m);
            g.tri(p[(i + 1) % 4], p[i], m);
        }
        let tail: Vec<Vec3> = (0..14).map(|k| v3(0.16 * (k as f32 * 0.9).sin(), -0.95 - 0.19 * k as f32, -0.10 * k as f32)).collect();
        g.mat(Mat::Cloth, HEMP);
        g.sweep(&ngon(4, 0.012, 0.0), &tail, Vec3::X, false, true);
        for k in 1..7 {
            g.mat(Mat::Cloth, [RED, CREAM, BLUE][k % 3]);
            let q = tail[k * 2 - 1];
            g.tri(q, q + v3(0.16, 0.07, 0.0), q + v3(0.16, -0.07, 0.0));
            g.tri(q, q + v3(-0.16, -0.07, 0.0), q + v3(-0.16, 0.07, 0.0));
            g.tri(q, q + v3(0.16, -0.07, 0.0), q + v3(0.16, 0.07, 0.0));
            g.tri(q, q + v3(-0.16, 0.07, 0.0), q + v3(-0.16, -0.07, 0.0));
        }
    });
    rope(&mut g, top + v3(0.5, 0.5, 0.3), kite + v3(0.0, 0.2, 0.1), 1.2, 0.010);
    let k = seen(w, area, "the kite", Iso::ID, g.mesh, Motion::Here, Drive::While("", ""), 1.0, Noise::None);
    w.parts[k].flies = true;
}

fn air(w: &mut World, area: usize) {
    let clear = |p: Vec3| {
        (p - RIDE).with_y(0.0).length() > 6.0 && !(p.x.abs() < 2.4 && (p - HUB).with_x(0.0).length() < ARM + 2.6) && (p - SLIDE).with_y(0.0).length() > 3.2 && !(p.x.abs() < 1.8 && p.z < -24.0 && p.z > -35.0) && !(p.x.abs() < 6.2 && p.z < -37.6 && p.z > -42.2 && p.y < BROW + 5.5)
    };
    for (i, (id, lo, hi, n)) in [
        ("fair-air-0", v3(-9.0, 0.2, 20.5), v3(9.0, 10.0, 37.0), 420usize),
        ("fair-air-1", v3(-18.0, 0.4, -4.0), v3(18.0, 13.0, 10.0), 620),
        ("fair-air-2", v3(-18.0, 0.4, -18.5), v3(18.0, 15.0, -4.0), 620),
        ("fair-air-3", v3(-14.0, 3.9, -53.5), v3(14.0, 15.0, -34.0), 520),
    ].into_iter().enumerate() {
        let m = wood::aloft(lie, lo, hi, n, 2520 + i as u64, &clear);
        seen(w, area, id, Iso::ID, m, Motion::Slide(v3(-3.0, lo.y - hi.y - 2.0, -3.0)), Drive::Flag("evening"), 0.18, Noise::None);
    }
}
