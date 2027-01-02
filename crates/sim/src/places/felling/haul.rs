//! The Haul: a hillside in four steps, and how timber was got up and down it
//! on the day it all stopped. -z is uphill, and the way on.

use super::kit::*;
use super::wood::{self, Beech, Lay, Ravine, Stood, Wood};
use crate::geo::*;
use crate::level::*;
use crate::places::gothic::shade;
use crate::places::lodging::fittings::{rose, slate};
use crate::places::props::{boot, coat, open_book};
use crate::rng::{fbm2, mix, noise2, smooth, Rng};
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// How high each of the steps is, and where the bank up to the next one is.
pub const STEPS: [f32; 4] = [0.0, 4.2, 9.0, 12.5];
pub const BANKS: [f32; 3] = [13.9, -13.6, -24.0];
/// The lane in, and where its hurdle is.
pub const HURDLE: f32 = 28.5;
pub const IN: f32 = 41.0;
pub const OUT: f32 = -58.0;

fn split(x: f32) -> f32 {
    -39.8 + 0.5 * (x * 0.15).sin() + 0.004 * x * x
}
pub const SPLIT: Ravine = Ravine { mid: split, edge: 5.9, bed: -9.5, seed: 170 };

fn level(z: f32) -> f32 {
    // Each bank is hidden behind what holds it up.
    (0..3).fold(STEPS[0], |h, i| mix(h, STEPS[i + 1], smooth(BANKS[i] - 0.42, BANKS[i] - 0.95, z)))
}
pub fn outside(p: Vec2) -> f32 {
    let lane = (p.x.abs() - 2.3).max(p.y - IN - 1.0);
    let wide = mix(8.4, 6.4, smooth(-20.0, -30.0, p.y));
    let hill = (p.x.abs() - wide).max(p.y - HURDLE).max(-59.5 - p.y);
    lane.min(hill)
}
pub fn lie(x: f32, z: f32) -> f32 {
    let p = v2(x, z);
    let d = outside(p);
    let bank = 3.6 * smooth(0.0, 2.2, d) + (d - 2.0).clamp(0.0, 40.0) * 0.07 + 1.3 * fbm2(p * 0.055, 141, 3) * smooth(1.5, 8.0, d) + 22.0 * smooth(36.0, 90.0, d);
    let h = level(z) + bank + 0.045 * noise2(p * 0.55, 142) * smooth(0.9, 1.6, BANKS.iter().map(|b| (z - b).abs()).fold(9.0, f32::min));
    let t = (z - split(x)).abs();
    let rough = noise2(p * v2(0.5, 0.35), 143);
    mix(h, SPLIT.bed - 0.9, smooth(SPLIT.edge + 1.02, SPLIT.edge - 0.45, t + 0.10 * rough) * smooth(84.0, 72.0, x.abs()))
}
pub const LAY: Lay = Lay {
    lie,
    outside,
    bare: |p| (p.y - split(p.x)).abs() < SPLIT.edge + 0.9 || BANKS.iter().any(|b| (p.y - b).abs() < 1.3),
    rock: |p, n| (p.y - split(p.x)).abs() < SPLIT.edge && n.y < 0.74,
};
pub fn on(x: f32, z: f32) -> Vec3 {
    LAY.on(x, z)
}

// ---- The carriage ----

/// How high its deck stopped, where its middle was, and how it goes down.
pub const DECK: f32 = 2.44;
pub const CAR: Vec3 = Vec3::new(0.0, DECK, 16.75);
pub const DOWN: Vec3 = Vec3::new(0.0, -2.03, 1.595);

// ---- The two loads ----

pub const LOADS: f32 = -12.5;
pub const LOAD_X: f32 = 2.2;
/// How high each hangs to begin with, and how far it goes.
pub const LOW: f32 = STEPS[1] + 0.16;
pub const RISE: f32 = STEPS[2] + 0.02 - LOW;

// ---- The plank ----

pub const PLANK: Vec3 = Vec3::new(0.0, STEPS[2] + 0.78, -19.5);
pub const TIP: f32 = 0.31;
pub const LONG: f32 = 2.25;

// ---- The jib ----

pub const PIN: Vec3 = Vec3::new(0.0, STEPS[3] + 5.7, -32.3);
pub const HEEL: f32 = -5.15;
pub const HEAD: f32 = 15.2;
pub const SWING: f32 = -1.905;
pub const FACE: f32 = 0.31;
/// Somewhere on the face of it, so far up, before and after.
pub fn jib(a: f32, x: f32) -> Vec3 {
    PIN + Quat::from_rotation_x(SWING * x) * v3(0.0, a, FACE)
}

pub fn build(w: &mut World, woods: &Wood) -> usize {
    let area = w.areas.len();
    w.areas.push(Area { name: "the-haul", ..Default::default() });
    let mut b = AreaBuilder::new("the-haul", "The Haul");
    under_it(w, &mut b, area, "haul", hour);
    b.a.spawn = Iso::yaw(on(0.0, 38.0) + Vec3::Y * 0.02, 0.0);
    b.a.floor = -24.0;
    b.a.deep = -5.0;
    b.a.turned = "The bank is steeper than it looked.";
    b.a.edged = true;
    for (lo, hi) in [(v3(-130.0, -30.0, -160.0), v3(-13.5, 90.0, 130.0)), (v3(13.5, -30.0, -160.0), v3(130.0, 90.0, 130.0)), (v3(-13.5, -30.0, -160.0), v3(13.5, 90.0, -63.0)), (v3(-13.5, -30.0, 45.0), v3(13.5, 90.0, 130.0)), (v3(-13.5, 2.6, 27.0), v3(-4.6, 60.0, 45.0)), (v3(4.6, 2.6, 27.0), v3(13.5, 60.0, 45.0))] {
        b.a.beyond.push((lo, hi));
    }

    let all = LAY.stand(vec![
        // The one the loads hang in, and its neighbours.
        Stood { at: v2(0.4, -16.9), sort: 2, turn: 1.1, size: 1.06, tone: 1.0 },
        Stood { at: v2(-6.6, 5.0), sort: 0, turn: 2.0, size: 1.0, tone: 1.04 },
        Stood { at: v2(6.9, -2.0), sort: 1, turn: 4.4, size: 1.05, tone: 0.94 },
    ], (170, 60), v2(0.0, -8.0), 92.0, 5160, &|p| (p.y - split(p.x)).abs() < 8.0);
    b.solid("ground", Support::Shell, |g| LAY.land(g, &[(-70.0, -36.0, 1.5), (-36.0, -12.0, 1.0), (-12.0, 12.0, 0.66), (12.0, 36.0, 1.0), (36.0, 70.0, 1.5)], &[(-64.0, -47.6, 0.8), (-47.6, -33.2, 0.40), (-33.2, -25.2, 0.8), (-25.2, -24.2, 0.25), (-24.2, -14.8, 0.8), (-14.8, -13.8, 0.25), (-13.8, 12.7, 0.9), (12.7, 13.7, 0.25), (13.7, 46.0, 0.8)], v2(-120.0, -140.0), v2(120.0, 120.0)));
    b.solid("the split", Support::Shell, |g| wood::banks(g, &SPLIT, lie));
    b.ghost("stream", Support::Rests, |g| wood::brook(g, &SPLIT));
    b.ghost("roots", Support::Fixed, |g| LAY.roots(g, &all));
    b.rough("trunks", Support::Rests, |g| LAY.trunks(g, &all, &|i| if i < 3 { 9.0 } else { 3.6 }));
    for (i, z) in BANKS.into_iter().enumerate() {
        b.solid(&format!("bank {i}"), Support::Shell, |g| revet(g, -10.6, 10.6, z, STEPS[i], STEPS[i + 1], 1.05, 1700 + i as u64));
    }
    b.solid("stumps", Support::Rests, |g| {
        for (i, (x, z, r, h)) in [(-5.6f32, 21.0f32, 0.5f32, 0.44f32), (5.2, 24.6, 0.42, 0.5), (-6.4, -4.8, 0.55, 0.5), (4.6, 8.6, 0.5, 0.42), (-5.4, -20.8, 0.46, 0.5), (5.8, -29.4, 0.52, 0.46), (-4.4, -51.0, 0.5, 0.5)].into_iter().enumerate() {
            wood::stump(g, on(x, z), r, h, 1750 + i as u64);
        }
    });

    way(&mut b, "back", Iso::yaw(v3(0.0, 0.0, IN), PI), true, 7.0, 8.0, 1801);
    way(&mut b, "on", Iso::yaw(v3(0.0, STEPS[3], OUT), 0.0), false, 8.0, 7.0, 1802);

    carriage(w, &mut b, area);
    loads(w, &mut b, area);
    plank(w, &mut b, area);
    crane(w, &mut b, area);
    about(&mut b);

    b.a.triggers.push(Trigger { id: "haul-in", center: v3(0.0, 1.0, 37.0), half: v3(2.6, 2.0, 1.0), text: "", checkpoint: true });
    b.a.triggers.push(Trigger { id: "haul-1", center: v3(0.0, STEPS[1] + 1.0, 10.0), half: v3(8.0, 2.0, 2.4), text: "Two loads, going opposite ways, and neither of them going.", checkpoint: true });
    b.a.triggers.push(Trigger { id: "haul-2", center: v3(0.0, STEPS[2] + 1.0, -15.4), half: v3(8.0, 2.0, 1.2), text: "", checkpoint: true });
    b.a.triggers.push(Trigger { id: "haul-3", center: v3(0.0, STEPS[3] + 1.0, -28.0), half: v3(6.0, 2.0, 3.0), text: "", checkpoint: true });
    b.a.triggers.push(Trigger { id: "haul-4", center: v3(0.0, STEPS[3] + 1.0, -50.5), half: v3(6.0, 2.0, 2.5), text: "", checkpoint: true });
    for (name, path) in [
        ("yard", vec![v2(3.5, 26.0), v2(4.5, 20.0), v2(-4.0, 20.0)]),
        ("first step", vec![v2(4.0, 12.0), v2(3.0, 2.0), v2(3.4, -9.5)]),
        ("second step", vec![v2(-3.0, -15.5), v2(-3.0, -22.0)]),
        ("third step", vec![v2(0.3, -30.0), v2(-3.2, -29.6)]),
        ("far side", vec![v2(0.0, -49.0), v2(0.0, -54.0)]),
    ] {
        b.opening(name, &path.into_iter().map(|p| on(p.x, p.y)).collect::<Vec<_>>());
    }
    woods.plant(&LAY, w, area, &all);
    for g in &w.areas[area].groves {
        b.a.groves.push(g.clone());
    }
    w.areas[area] = b.finish();
    w.areas[area].name = "the-haul";
    LAY.loose(w, area, (v2(-9.0, -62.0), v2(9.0, 42.0)), 11000, &|p| (p.y - split(p.x)).abs() < 6.6 || BANKS.iter().any(|b| (p.y - b).abs() < 1.3));
    LAY.bracken(w, area, (v2(-30.0, -72.0), v2(30.0, 56.0)), 5600, &|_| true);
    air(w, area);
    area
}

/// A level deck on a wedge, half-way down its rails, and what shot off it.
fn carriage(w: &mut World, b: &mut AreaBuilder, area: usize) {
    // The rails: from the yard up to the edge of the bank.
    let (foot, top) = (v3(0.0, 0.0, 18.55), v3(0.0, STEPS[1] - 0.02, BANKS[0] + 0.36));
    let up = top - foot;
    b.solid("rails", Support::Rests, |g| {
        let along = Quat::from_rotation_x(-(up.y / -up.z).atan());
        let l = up.length();
        // Greased boards between them, which nobody gets up.
        g.place(foot, along, |g| {
            g.mat(Mat::Wood, shade(OLD, 0.55));
            for i in 0..5 {
                let x = -0.96 + 0.385 * i as f32;
                g.bevel(v3(x, -0.10, -l), v3(x + 0.375, -0.02, 0.30), 0.006);
            }
            for s in [-1.0f32, 1.0] {
                g.mat(Mat::Wood, shade(DEAL, 0.72));
                g.bevel(v3(s * 0.78 - 0.07, -0.02, -l), v3(s * 0.78 + 0.07, 0.10, 0.42), 0.012);
                g.mat(Mat::Iron, [0.45, 0.43, 0.42]);
                g.bevel(v3(s * 0.78 - 0.03, 0.099, -l), v3(s * 0.78 + 0.03, 0.125, 0.40), 0.004);
            }
        });
        // And what holds them off the ground.
        for i in 1..5 {
            let p = foot + up * (i as f32 / 5.0);
            for s in [-1.0f32, 1.0] {
                pole(g, v3(s * 0.80, -0.5, p.z + 0.03), v3(s * 0.80, p.y - 0.10, p.z), 0.075, 0.07);
            }
        }
    });
    // The deck, the wedge under it, and a wheel at each corner.
    let mut g = Geo::default();
    decking(&mut g, v3(-1.08, -0.07, -0.90), v3(1.08, 0.0, 0.90), 0.24, DEAL, 1710);
    let slope = up.y / -up.z;
    g.mat(Mat::Wood, shade(OLD, 0.9));
    for s in [-1.0f32, 1.0] {
        g.bevel(v3(s * 0.78 - 0.06, -0.19, -0.88), v3(s * 0.78 + 0.06, -0.07, 0.88), 0.010);
        let (a, c) = (v3(s * 0.78, -0.27, -0.80), v3(s * 0.78, -0.27 - 1.58 * slope, 0.78));
        g.mat(Mat::Wood, shade(OLD, 0.8));
        g.bar(a, c, 0.055, 0.055, 6);
        g.bar(v3(s * 0.78, -0.15, 0.78), c, 0.055, 0.055, 6);
        g.bar(v3(s * 0.78, -0.15, 0.05), a.lerp(c, 0.54), 0.045, 0.045, 6);
        g.mat(Mat::Iron, BLACK);
        for p in [a.lerp(c, 0.07), a.lerp(c, 0.93)] {
            g.place(p + v3(s * 0.085, -0.075, 0.0), Quat::from_rotation_z(-FRAC_PI_2 * s), |g| g.lathe(&[v2(0.0, -0.03), v2(0.15, -0.03), v2(0.15, 0.025), v2(0.05, 0.03), v2(0.03, 0.055), v2(0.0, 0.055)], 18));
        }
    }
    g.mat(Mat::Wood, shade(DEAL, 0.9));
    for z in [-0.62f32, 0.62] {
        g.bevel(v3(-1.0, -0.16, z - 0.05), v3(1.0, -0.075, z + 0.05), 0.008);
    }
    let c = both(w, area, "carriage", Iso::new(CAR, Quat::IDENTITY), g.mesh, boxes(&[(v3(-1.08, -0.30, -0.90), v3(1.08, 0.0, 0.90))]), Motion::Climb { by: DOWN, soft: 0.25 }, Drive::Flag("carriage"), 1.15, Noise::Engine);
    // The rope that should have been holding it.
    let mut g = Geo::default();
    let mut line = vec![v3(0.0, 0.12, -0.92)];
    let mut r = Rng::new(1711);
    for i in 1..16 {
        let t = i as f32 / 15.0;
        line.push(v3(0.25 * (t * 9.0).sin() * t, 0.12 + 1.5 * t + 0.35 * (t * 7.0).sin(), -0.92 - 1.9 * t + r.s() * 0.03));
    }
    g.mat(Mat::Cloth, HEMP);
    g.sweep(&ngon(7, 0.026, 0.0), &line, Vec3::X, false, true);
    for _ in 0..7 {
        let e = *line.last().unwrap();
        g.bar(e, e + v3(r.s() * 0.10, 0.06 + r.f() * 0.12, r.s() * 0.10), 0.009, 0.003, 4);
    }
    seen(w, area, "parted rope", Iso::new(CAR, Quat::IDENTITY), g.mesh, Motion::Climb { by: DOWN, soft: 0.25 }, Drive::Flag("carriage"), 1.15, Noise::None);
    // What it was carrying had already left.
    let mut g = Geo::default();
    wood::billet(&mut g, 0.30, -1.45, 1.45, 1712);
    let from = Iso::new(CAR + v3(0.05, 0.62, 0.95), Quat::from_rotation_y(0.05) * Quat::from_rotation_x(-0.16));
    let to = v3(-1.88, lie(-1.88, 31.0) + 0.27, 31.0);
    let log = part_hull_log(w, area, "shot log", from, g.mesh, 0.28, 1.45, Motion::Slide(to - from.p), Drive::Flag("carriage"), 1.25);
    // It goes out by the hurdle, and so does the hurdle.
    let mut leaves = vec![];
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        let mut g = Geo::default();
        let wide = 2.05;
        for k in 0..9 {
            let x = -s * (0.10 + (wide - 0.15) * k as f32 / 8.0);
            pole(&mut g, v3(x, 0.02, 0.0), v3(x + 0.01, 1.50 + 0.07 * ((k * 5) % 3) as f32, 0.0), 0.028, 0.022);
        }
        for j in 0..11 {
            let y = 0.14 + 0.118 * j as f32;
            let line: Vec<Vec3> = (0..=32).map(|i| { let t = i as f32 / 32.0; v3(-s * (0.06 + (wide - 0.08) * t), y + 0.008 * (t * 21.0).sin(), 0.036 * (t * 8.0 * PI + PI * (j % 2) as f32 + 0.3).sin()) }).collect();
            g.mat(Mat::Beech, shade([0.86, 0.74, 0.60], 0.75 + 0.05 * ((j * 3) % 5) as f32));
            g.sweep(&ngon(5, 0.019, 0.0), &line, Vec3::Y, false, true);
        }
        let post = on(s * 2.12, HURDLE);
        let m = boxes(&[(v3(if s < 0.0 { 0.0 } else { -wide }, -0.1, -0.06), v3(if s < 0.0 { wide } else { 0.0 }, 2.6, 0.06))]);
        leaves.push(both(w, area, ["hurdle-left", "hurdle-right"][i], Iso::new(post + Vec3::Y * 0.02, Quat::IDENTITY), g.mesh, m, Motion::Turn { axis: Vec3::Y, angle: -s * 1.75 * if i == 0 { -1.0 } else { -1.0 } * -1.0 }, Drive::Flag("carriage"), 1.7, Noise::Wood));
    }
    b.solid("hurdle posts", Support::Rests, |g| {
        for s in [-1.0f32, 1.0] {
            let p = on(s * 2.18, HURDLE);
            pole(g, p - Vec3::Y * 0.6, p + Vec3::Y * 1.75, 0.085, 0.075);
        }
    });
    let _ = leaves;
    w.stopped.push(Stopped {
        parts: vec![c, log],
        flag: "carriage",
        words: ["Let it go", "Send it back up"],
        under: vec![(v3(-2.3, -1.0, 24.5), v3(2.3, 3.0, 33.6)), (v3(-1.3, -1.0, 16.6), v3(1.3, 1.8, 24.5))],
        mind: "Not while you are standing where it is going.",
        ..Default::default()
    });
    // Where it used to stop on purpose: a landing beside the rails, and steps.
    b.solid("landing", Support::Rests, |g| {
        decking(g, v3(1.16, DECK - 0.07, 15.86), v3(3.0, DECK, 17.66), 0.23, OLD, 1713);
        g.mat(Mat::Wood, shade(OLD, 0.8));
        for z in [16.05f32, 17.45] {
            g.bevel(v3(1.18, DECK - 0.19, z - 0.05), v3(2.98, DECK - 0.07, z + 0.05), 0.01);
            for x in [1.28f32, 2.88] {
                pole(g, v3(x, -0.5, z), v3(x, DECK - 0.12, z), 0.085, 0.08);
            }
        }
        g.mat(Mat::Wood, shade(OLD, 0.7));
        g.bar(v3(1.28, 0.25, 17.45), v3(2.88, DECK - 0.3, 17.45), 0.045, 0.045, 6);
        g.bar(v3(2.88, 0.25, 16.05), v3(2.88, DECK - 0.3, 17.45), 0.045, 0.045, 6);
        steps(g, 1.18, 2.98, 15.86, DECK, STEPS[1], 0.32, -0.4, 1714);
    });
    b.solid("landing rail", Support::Fixed, |g| {
        for (x, z) in [(2.96f32, 17.58f32), (2.96, 15.95)] {
            pole(g, v3(x, DECK - 0.1, z), v3(x, DECK + 1.0, z), 0.035, 0.03);
        }
        pole(g, v3(2.96, DECK + 0.95, 17.66), v3(2.96, DECK + 0.95, 15.85), 0.03, 0.028);
        pole(g, v3(2.96, DECK + 0.5, 17.66), v3(2.96, DECK + 0.5, 15.85), 0.026, 0.024);
    });
}

/// A log that goes somewhere, with an eight-sided one inside it to bump into.
#[allow(clippy::too_many_arguments)]
fn part_hull_log(w: &mut World, area: usize, id: &'static str, at: Iso, mesh: Mesh, r: f32, half: f32, motion: Motion, by: Drive, speed: f32) -> usize {
    let mut h = Geo::new(Mat::Beech);
    h.loft(2, Vec3::Y, false, true, 8, |i| Vec3::Z * half * [-1.0f32, 1.0][i], |_, k| Vec2::from_angle(TAU * (k as f32 + 0.5) / 8.0) * r);
    both(w, area, id, at, mesh, h.mesh, motion, by, speed, Noise::Wood)
}

/// Two loads on the two ends of one rope, which goes up into a tree and comes
/// down again; and a birch that has views about which of them gets past it.
fn loads(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let hang = |g: &mut Geo| {
        let ring = v3(0.0, 2.55, 0.0);
        for (x, z) in [(-0.86f32, -0.86f32), (0.86, -0.86), (0.86, 0.86), (-0.86, 0.86)] {
            rope(g, v3(x, 0.02, z), ring, 0.0, 0.016);
            lashing(g, v3(x, 0.03, z), Vec3::Y, 0.020, 3);
        }
        g.mat(Mat::Iron, BLACK);
        let hoop: Vec<Vec3> = (0..16).map(|i| { let a = TAU * i as f32 / 16.0; ring + v3(0.075 * a.cos(), 0.06 + 0.075 * a.sin(), 0.0) }).collect();
        g.sweep(&ngon(7, 0.014, 0.0), &hoop, Vec3::Z, true, false);
        rope(g, ring + Vec3::Y * 0.13, v3(0.0, 24.0, 0.0), 0.0, 0.024);
    };
    let floor = |g: &mut Geo, seed: u64| {
        decking(g, v3(-0.94, -0.06, -0.94), v3(0.94, 0.0, 0.94), 0.21, DEAL, seed);
        g.mat(Mat::Wood, shade(OLD, 0.85));
        for z in [-0.78f32, 0.0, 0.78] {
            g.bevel(v3(-0.92, -0.14, z - 0.05), v3(0.92, -0.06, z + 0.05), 0.01);
        }
    };
    let slab = || boxes(&[(v3(-0.94, -0.14, -0.94), v3(0.94, 0.0, 0.94))]);
    // The one that is for people, if it is for anybody.
    let mut g = Geo::default();
    floor(&mut g, 1720);
    hang(&mut g);
    let up = both(w, area, "up-load", Iso::new(v3(LOAD_X, LOW, LOADS), Quat::IDENTITY), g.mesh, slab(), Motion::Climb { by: Vec3::Y * RISE, soft: 0.2 }, Drive::Flag("up-load"), 0.62, Noise::Wood);
    // And the one with the planks on.
    let mut g = Geo::default();
    floor(&mut g, 1721);
    let mut r = Rng::new(1722);
    for j in 0..6 {
        for i in 0..4 {
            g.mat(Mat::Wood, shade([1.0, 0.80, 0.56], r.range(0.8, 1.05)));
            let x = -0.60 + 0.40 * i as f32 + r.s() * 0.02;
            g.bevel(v3(x - 0.19, 0.005 + 0.062 * j as f32, -0.80 + r.s() * 0.06), v3(x + 0.19, 0.062 + 0.062 * j as f32, 0.80 + r.s() * 0.06), 0.004);
        }
    }
    hang(&mut g);
    let h = boxes(&[(v3(-0.94, -0.14, -0.94), v3(0.94, 0.0, 0.94)), (v3(-0.80, 0.0, -0.84), v3(0.80, 0.375, 0.84))]);
    let down = both(w, area, "down-load", Iso::new(v3(-LOAD_X, LOW + RISE - 0.12, LOADS), Quat::IDENTITY), g.mesh, h, Motion::Climb { by: Vec3::Y * -(RISE - 0.10), soft: 0.2 }, Drive::Flag("down-load"), 0.62, Noise::Wood);
    const EVEN: &str = "It gives a hand's breadth and comes back. There is another load on the other end of the rope, and that has been stopped as well. They would both have to hear of it at once.";
    w.stopped.push(Stopped {
        parts: vec![up],
        flag: "up-load",
        words: ["Send it up", "Send it down"],
        lets: vec![("birch", false, "The load stops under the birch, which has come down right across the top of it.")],
        with: ("down-load", EVEN),
        hears: true,
        ..Default::default()
    });
    w.stopped.push(Stopped {
        parts: vec![down],
        flag: "down-load",
        words: ["Let it down", "Send it back up"],
        under: vec![(v3(-LOAD_X - 1.0, STEPS[1] - 0.5, LOADS - 1.0), v3(-LOAD_X + 1.0, STEPS[1] + 2.2, LOADS + 1.0))],
        mind: "There is a ton of planks over your head. Not from here.",
        with: ("up-load", EVEN),
        hears: true,
        ..Default::default()
    });
    // The birch, which is a beech like all the others; they called it that.
    let kind = Beech { h: 14.5, r: 0.17, foot: 5.0, wide: 2.9, limbs: 14, thick: 7.0, long: 0.95, turned: 3, seed: 5310 };
    let at = on(-6.4, -17.2);
    let way = v3(10.4, 0.0, 6.0).normalize();
    let axis = Vec3::Y.cross(way).normalize();
    let pin = Iso::new(at + Vec3::Y * 0.42, Quat::from_axis_angle(axis, 0.34));
    let to = FRAC_PI_2 - 0.34 - 0.035;
    let k = wood::going(w, b, area, "birch", &kind, pin, Motion::Fall { axis, angle: to }, Drive::Flag("birch"), 0.85, &|p| {
        let q = Quat::from_axis_angle(axis, 0.34 + to) * p + pin.p;
        q.y > lie(q.x, q.z) + 0.05 || q.z > BANKS[1] - 1.2
    });
    b.solid("birch stump", Support::Rests, |g| wood::stump(g, at - way * 0.05, 0.23, 0.36, 1723));
    w.stopped.push(Stopped {
        parts: vec![k],
        flag: "birch",
        words: ["Let it fall", "Send it back up"],
        under: vec![(v3(-7.0, STEPS[2] - 0.5, -18.5), v3(1.5, STEPS[2] + 1.6, -13.0))],
        mind: "Not while you are standing where it would land.",
        hears: true,
        ..Default::default()
    });
}

/// A plank over a log, and something heavy on its way down to one end of it.
fn plank(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let y = STEPS[2];
    b.solid("rolling log", Support::Rests, |g| g.place(v3(0.0, y + 0.35, PLANK.z), Quat::from_rotation_y(FRAC_PI_2), |g| wood::billet(g, 0.34, -1.0, 1.0, 1730)));
    let mut g = Geo::default();
    g.mat(Mat::Wood, DEAL);
    for (i, s) in [-1.0f32, 0.0, 1.0].into_iter().enumerate() {
        g.mat(Mat::Wood, shade(DEAL, [0.92, 1.0, 0.86][i]));
        g.bevel(v3(s * 0.315 - 0.153, -0.055, -LONG), v3(s * 0.315 + 0.153, 0.0, LONG), 0.008);
    }
    g.mat(Mat::Wood, shade(OLD, 0.8));
    for z in [-1.9f32, -0.55, 0.55, 1.9] {
        g.bevel(v3(-0.46, -0.10, z - 0.06), v3(0.46, -0.055, z + 0.06), 0.006);
    }
    // Somebody has marked the place.
    g.mat(Mat::Wax, [0.80, 0.78, 0.72]);
    for s in [-1.0f32, 1.0] {
        g.place(v3(0.14 * s, 0.0, -LONG + 0.42), Quat::from_rotation_y(0.10 * s), |g| {
            g.boxy(v3(-0.048, 0.0, -0.155), v3(0.048, 0.0025, 0.055));
            g.boxy(v3(-0.040, 0.0, 0.075), v3(0.040, 0.0025, 0.135));
        });
    }
    let hull = boxes(&[(v3(-0.47, -0.07, -LONG), v3(0.47, 0.0, LONG))]);
    let see = both(w, area, "plank", Iso::new(PLANK, Quat::from_rotation_x(-TIP)), g.mesh, hull, Motion::Turn { axis: Vec3::X, angle: 2.0 * TIP }, Drive::Flag("butt"), 3.1, Noise::Wood);
    w.throws.push(Throw { part: see, lo: v3(-0.7, -0.3, -LONG - 0.3), hi: v3(0.7, 0.8, -0.9), vel: v3(0.0, 10.6, -3.75) });
    // The butt of a tree, just out of the tongs.
    let hung = v3(0.0, y + 3.5, PLANK.z + LONG - 0.42);
    let mut g = Geo::default();
    wood::billet(&mut g, 0.42, -0.48, 0.48, 1731);
    let low = PLANK.y - (LONG - 0.42) * TIP.sin() + 0.50;
    let butt = part_hull_log(w, area, "butt", Iso::new(hung, Quat::from_rotation_x(FRAC_PI_2 + 0.05)), g.mesh, 0.40, 0.48, Motion::Slide(v3(0.0, low - hung.y, 0.10)), Drive::Flag("butt"), 2.5);
    w.stopped.push(Stopped {
        parts: vec![butt],
        flag: "butt",
        words: ["Let it drop", "Send it back up"],
        under: vec![(v3(-0.75, y - 0.5, hung.z - 0.7), v3(0.75, y + 2.2, hung.z + 0.8))],
        mind: "You are standing under it.",
        hears: true,
        ..Default::default()
    });
    // Three poles, and the tongs on a chain between them.
    b.solid("sheers", Support::Rests, |g| {
        let top = v3(hung.x, y + 5.7, hung.z);
        for a in [1.57f32, 3.55, 5.87] {
            let p = on(hung.x + 2.3 * a.cos(), hung.z + 2.3 * a.sin() * 0.95);
            pole(g, p - Vec3::Y * 0.4, top + (top - p).normalize() * 0.5, 0.105, 0.075);
        }
        lashing(g, top, v3(0.2, 1.0, 0.1), 0.17, 6);
    });
    b.ghost("tongs", Support::Hangs, |g| {
        let top = v3(hung.x, y + 5.55, hung.z);
        g.mat(Mat::Iron, BLACK);
        for i in 0..9 {
            let c = top - Vec3::Y * 0.088 * i as f32;
            let q = Quat::from_rotation_y(FRAC_PI_2 * (i % 2) as f32);
            let link: Vec<Vec3> = (0..10).map(|k| { let a = TAU * k as f32 / 10.0; c + q * v3(0.026 * a.cos(), 0.058 * a.sin(), 0.0) }).collect();
            g.sweep(&ngon(5, 0.010, 0.0), &link, q * Vec3::Z, true, false);
        }
        let c = top - Vec3::Y * 0.84;
        // Open, which is the whole trouble.
        for s in [-1.0f32, 1.0] {
            let arm: Vec<Vec3> = [(0.0f32, 0.05f32), (0.20, -0.10), (0.48, -0.30), (0.60, -0.55), (0.50, -0.74), (0.43, -0.76)].into_iter().map(|(x, y)| c + v3(s * x, y, 0.012 * s)).collect();
            g.sweep(&ngon(7, 0.020, 0.0), &arm, Vec3::Z, false, true);
        }
    });
    // Leaves, raked up where the last one came down.
    let (lo, hi) = (v2(-2.9, -30.6), v2(2.9, -25.2));
    let low = STEPS[3];
    let m = wood::heap(lo, hi, (30, 28), &|p| {
        let q = (p - v2(0.0, -27.7)) / v2(2.5, 2.3);
        low - 0.10 + 0.72 * (1.0 - q.length_squared()).max(0.0).powf(0.7) + 0.05 * noise2(p * 1.4, 171) * (1.0 - q.length()).max(0.0)
    }, 1732);
    b.solid("leaf heap", Support::Rests, |g| g.add(&m));
}

/// The crane. Its jib was on its way down over the split when it stopped
/// being on its way anywhere, and it is standing straight up on end.
fn crane(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let y = STEPS[3];
    b.solid("crane", Support::Rests, |g| {
        for s in [-1.0f32, 1.0] {
            let x = s * 1.12;
            for z in [-1.25f32, 1.45] {
                let p = on(x, PIN.z + z);
                pole(g, p - Vec3::Y * 0.6, v3(x, PIN.y + 0.35, PIN.z - 0.04 * z.signum()), 0.150, 0.120);
            }
            lashing(g, v3(x, PIN.y + 0.02, PIN.z), Vec3::Y, 0.20, 5);
            g.mat(Mat::Wood, shade(OLD, 0.8));
            for h in [1.5f32, 3.4] {
                let k = 1.0 - h / 5.9;
                g.bevel(v3(x + s * 0.10, y + h - 0.07, PIN.z - 1.25 * k - 0.15), v3(x + s * 0.17, y + h + 0.07, PIN.z + 1.45 * k + 0.15), 0.008);
            }
        }
        g.mat(Mat::Iron, BLACK);
        g.bar(PIN - Vec3::X * 1.36, PIN + Vec3::X * 1.36, 0.075, 0.075, 12);
    });
    // Where its head comes down, on the far side.
    let head = PIN + Quat::from_rotation_x(SWING) * v3(0.0, HEAD - 0.55, -FACE);
    b.solid("trestle", Support::Rests, |g| {
        let p = head;
        g.mat(Mat::Wood, shade(OLD, 0.9));
        g.bevel(v3(-0.95, p.y - 0.24, p.z - 0.11), v3(0.95, p.y - 0.045, p.z + 0.13), 0.012);
        for s in [-1.0f32, 1.0] {
            for z in [-0.25f32, 0.25] {
                let f = on(s * 0.85, p.z + z * 1.4);
                pole(g, f - Vec3::Y * 0.5, v3(s * 0.78, p.y - 0.13, p.z + z * 0.2), 0.065, 0.055);
            }
        }
    });
    let wide = 0.60;
    let mut g = Geo::default();
    // Three long timbers bolted side by side, with a kerb up either edge.
    for (i, x) in [-0.40f32, 0.0, 0.40].into_iter().enumerate() {
        g.mat(Mat::Wood, shade([0.84, 0.68, 0.48], [0.90, 1.0, 0.95][i]));
        g.bevel(v3(x - 0.198, HEEL + 0.1 * (i % 2) as f32, -FACE), v3(x + 0.198, HEAD - 0.12 * (i % 2) as f32, FACE), 0.014);
    }
    for s in [-1.0f32, 1.0] {
        g.mat(Mat::Wood, shade(OLD, 0.95));
        g.bevel(v3(s * (wide + 0.06) - 0.06, HEEL + 0.15, -0.20), v3(s * (wide + 0.06) + 0.06, HEAD - 0.1, FACE + 0.15), 0.012);
    }
    g.mat(Mat::Iron, BLACK);
    for k in 0..9 {
        let a = mix(HEEL + 0.35, HEAD - 0.4, k as f32 / 8.0);
        g.bevel(v3(-wide - 0.14, a - 0.05, -FACE - 0.014), v3(wide + 0.14, a + 0.05, -FACE + 0.002), 0.004);
        for s in [-1.0f32, 1.0] {
            g.bevel(v3(s * (wide + 0.128) - 0.010, a - 0.05, -FACE - 0.014), v3(s * (wide + 0.128) + 0.010, a + 0.05, FACE + 0.155), 0.003);
        }
    }
    let plate = v3(0.0, HEEL + 1.45, FACE - 0.012);
    g.at(plate, |g| slate(g, 0.50));
    g.at(plate, |g| rose(g, 0.50));
    // The sheave in its head, and a length of chain that did not stop in time.
    g.mat(Mat::Iron, [0.34, 0.31, 0.29]);
    g.place(v3(0.0, HEAD - 0.5, -FACE - 0.22), Quat::from_rotation_z(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.05), v2(0.22, -0.05), v2(0.18, 0.0), v2(0.22, 0.05), v2(0.0, 0.05)], 20));
    let mut hull = Geo::new(Mat::Wood);
    hull.at(plate, |g| slate(g, 0.50));
    hull.add(&boxes(&[
        (v3(-wide, HEEL, -FACE), v3(wide, HEAD, FACE)),
        (v3(-wide - 0.12, HEEL + 0.15, -0.20), v3(-wide, HEAD - 0.1, FACE + 0.15)),
        (v3(wide, HEEL + 0.15, -0.20), v3(wide + 0.12, HEAD - 0.1, FACE + 0.15)),
    ]));
    let me = both(w, area, "jib", Iso::new(PIN, Quat::IDENTITY), g.mesh, hull.mesh, Motion::Fall { axis: Vec3::X, angle: SWING }, Drive::Flag("jib"), 0.55, Noise::Tree);
    w.parts[me].plumb = true;
    w.roses.push(Rose { area, part: Some(me), pose: Iso::new(plate + Vec3::Z * 0.042, Quat::IDENTITY), r: 0.50 });
    w.stopped.push(Stopped {
        parts: vec![me],
        flag: "jib",
        words: ["Let it down", "Send it back up"],
        under: vec![(v3(-1.2, y - 0.5, PIN.z - 3.0), v3(1.2, y + 2.6, PIN.z + 2.6)), (v3(-1.5, y - 0.5, head.z - 1.5), v3(1.5, y + 2.0, head.z + 2.5))],
        mind: "Not from there. The heel of it would take your head off.",
        ..Default::default()
    });
}

/// What they left, and what they wrote.
fn about(b: &mut AreaBuilder) {
    notice(b, "haul-orders", "Read the notice", "haul-orders", Iso::yaw(on(3.4, 25.4), 0.1));
    notice(b, "haul-loads", "Read the notice", "haul-loads", Iso::yaw(on(4.7, -10.6), -0.25));
    notice(b, "haul-plank", "Read the notice", "haul-plank", Iso::yaw(on(1.95, -17.4), 0.35));
    notice(b, "haul-jib", "Read the notice", "haul-jib", Iso::yaw(on(2.35, -30.2), 0.15));
    // The foreman's hut: three sides, a roof and a shelf.
    let at = Iso::yaw(on(-5.0, 1.6), 0.95);
    b.solid("foreman's hut", Support::Rests, |g| g.place(at.p, at.q, |g| {
        let (w, d, h) = (1.5f32, 1.05f32, 2.15f32);
        let mut r = Rng::new(1740);
        let low = -0.35;
        for i in 0..16 {
            // The back, a slab at a time.
            let x = mix(-w, w, i as f32 / 16.0);
            g.mat(Mat::Wood, shade(OLD, r.range(0.70, 1.0)));
            g.bevel(v3(x + 0.004, low, -d - 0.03 - r.f() * 0.015), v3(x + w / 8.0 - 0.004, h - 0.16, -d), 0.006);
        }
        for s in [-1.0f32, 1.0] {
            for i in 0..11 {
                let z = mix(-d, d, i as f32 / 11.0);
                let top = mix(h - 0.16, h + 0.26, i as f32 / 11.0);
                g.mat(Mat::Wood, shade(OLD, r.range(0.70, 1.0)));
                let (a, c) = (s * w, s * (w + 0.03 + r.f() * 0.012));
                g.bevel(v3(a.min(c), low, z + 0.004), v3(a.max(c), top, z + 2.0 * d / 11.0 - 0.004), 0.006);
            }
            pole(g, v3(s * (w - 0.06), low, d - 0.08), v3(s * (w - 0.06), h + 0.24, d - 0.08), 0.055, 0.05);
        }
        // A roof of bark, lid down at the back.
        for (y, z) in [(h - 0.10, -d + 0.02), (h + 0.31, d + 0.06)] {
            pole(g, v3(-w - 0.16, y, z), v3(w + 0.16, y, z), 0.050, 0.045);
        }
        g.place(v3(0.0, h + 0.145, 0.0), Quat::from_rotation_x(-0.20), |g| {
            for i in 0..9 {
                let x = mix(-w - 0.22, w + 0.22, i as f32 / 9.0);
                g.mat(Mat::Bark, shade([0.50, 0.46, 0.40], r.range(0.8, 1.1)));
                g.bevel(v3(x - 0.02, 0.0 + 0.016 * (i % 2) as f32, -d - 0.32), v3(x + 0.40, 0.028 + 0.016 * (i % 2) as f32, d + 0.36), 0.008);
            }
        });
        // A bench along the back, which is the table as well.
        g.mat(Mat::Wood, shade(DEAL, 0.9));
        g.bevel(v3(-w + 0.01, 0.70, -d + 0.01), v3(w - 0.01, 0.75, -d + 0.58), 0.008);
        for x in [-1.1f32, 1.1] {
            pole(g, v3(x, low, -d + 0.48), v3(x, 0.71, -d + 0.48), 0.05, 0.045);
        }
    }));
    let bench = |x: f32, z: f32| at.point(v3(x, 0.752, -1.05 + z));
    b.solid("log book", Support::Rests, |g| g.place(bench(-0.35, 0.28), at.q, |g| g.with(Affine3A::from_scale(Vec3::splat(0.74)), |g| open_book(g, 0.50, [0.20, 0.24, 0.16], 14))));
    b.interact(Interact::new("haul-book", "Read the tally book", Verb::Read("haul-book"), bench(-0.35, 0.28) + Vec3::Y * 0.05, 0.28, 2.4));
    paper(b, "haul-letter", "Read the letter", "haul-letter", Iso::new(at.point(v3(0.62, 1.36, -1.044)), at.q), v2(0.24, 0.33));
    // His lamp, a tin plate with a heel of bread on it, and a knife.
    b.solid("dinner", Support::Rests, |g| g.place(bench(0.45, 0.26), at.q, |g| {
        g.mat(Mat::Iron, [0.72, 0.74, 0.76]);
        g.lathe(&[v2(0.0, 0.0), v2(0.09, 0.0), v2(0.125, 0.018), v2(0.120, 0.020), v2(0.088, 0.005), v2(0.0, 0.005)], 26);
        g.mat(Mat::Wood, [0.86, 0.60, 0.32]);
        g.at(v3(-0.02, 0.005, 0.01), |g| g.lathe(&[v2(0.058, 0.0), v2(0.066, 0.02), v2(0.060, 0.05), v2(0.030, 0.066), v2(0.0, 0.070)], 14));
        g.mat(Mat::Iron, [0.70, 0.70, 0.72]);
        g.place(v3(0.17, 0.004, 0.0), Quat::from_rotation_y(0.3), |g| g.boxy(v3(-0.011, 0.0, -0.01), v3(0.011, 0.002, 0.13)));
        g.mat(Mat::Wood, [0.34, 0.20, 0.12]);
        g.place(v3(0.17, 0.004, 0.0), Quat::from_rotation_y(0.3), |g| g.bevel(v3(-0.013, 0.0, -0.11), v3(0.013, 0.018, -0.008), 0.005));
    }));
    let m = coat(5.0, 1.04);
    b.ghost("foreman's coat", Support::Fixed, |g| g.place(at.point(v3(-1.02, 1.28, -1.02)), at.q, |g| {
        g.mat(Mat::Cloth, [0.20, 0.17, 0.11]);
        g.add_dyed(&m);
    }));
    let pair = boot();
    for s in [-1.0f32, 1.0] {
        b.solid("foreman's boots", Support::Rests, |g| {
            let p = at.point(v3(-1.0 + 0.085 * s, 0.0, -0.40));
            g.place(p.with_y(lie(p.x, p.z) - 0.005), at.q * Quat::from_rotation_y(0.10 * s), |g| {
                g.mat(Mat::Leather, [0.15, 0.10, 0.065]);
                g.add_dyed(&pair);
            });
        });
    }
    // Timber, sorted and stacked.
    b.solid("stacks", Support::Rests, |g| {
        for (i, (x, z, turn, n)) in [(-5.9f32, 24.5f32, 0.10f32, 4usize), (6.3, 17.0, 0.02, 3), (5.9, 2.2, -0.12, 4), (-5.4, -9.4, 0.14, 3), (5.9, -20.6, 0.05, 2)].into_iter().enumerate() {
            let mut k = 0;
            for row in 0..n {
                for j in 0..n - row {
                    let r = 0.30;
                    let p = v3(x, lie(x, z), z) + Quat::from_rotation_y(turn) * v3((j as f32 - (n - row - 1) as f32 * 0.5) * 2.0 * r, r * (0.96 + 1.72 * row as f32), 0.0);
                    g.place(p, Quat::from_rotation_y(turn), |g| wood::billet(g, r * 0.985, -1.9 - 0.1 * (k % 3) as f32, 1.9 + 0.12 * (k % 2) as f32, (1760 + i * 20 + k) as u64));
                    k += 1;
                }
            }
        }
    });
    // Somebody's very large sword, used to split kindling, and too heavy to
    // take home.
    let p = on(4.1, 7.0);
    b.solid("slab of iron", Support::Rests, |g| g.place(p + v3(0.5, 0.41, 1.6), Quat::from_rotation_y(0.35), |g| {
        let q = Quat::from_rotation_z(0.08) * Quat::from_rotation_x(0.62);
        g.place(v3(0.0, 0.02, 0.0), q, |g| {
            let blade = [v2(-0.155, 0.0), v2(0.155, 0.0), v2(0.155, 1.62), v2(-0.155, 1.90)];
            g.mat(Mat::Iron, [0.30, 0.30, 0.33]);
            g.with(Affine3A::from_rotation_x(FRAC_PI_2), |g| g.prism(&blade.map(|p| v2(p.x, -p.y)), -0.017, 0.017));
            g.mat(Mat::Iron, [0.56, 0.56, 0.60]);
            g.with(Affine3A::from_rotation_x(FRAC_PI_2), |g| g.prism(&[v2(-0.168, 0.0), v2(-0.155, 0.0), v2(-0.155, -1.90), v2(-0.168, -1.88)], -0.004, 0.004));
            g.mat(Mat::Iron, BLACK);
            g.bevel(v3(-0.21, -0.07, -0.035), v3(0.21, 0.0, 0.035), 0.012);
            g.mat(Mat::Leather, [0.22, 0.14, 0.09]);
            g.bar(v3(0.0, -0.07, 0.0), v3(0.0, -0.50, 0.0), 0.024, 0.022, 10);
            g.mat(Mat::Iron, BLACK);
            g.at(v3(0.0, -0.54, 0.0), |g| g.lathe(&[v2(0.0, -0.04), v2(0.035, -0.03), v2(0.045, 0.0), v2(0.035, 0.035), v2(0.0, 0.045)], 12));
        });
    }));
    b.solid("kindling", Support::Rests, |g| {
        let mut r = Rng::new(1745);
        for i in 0..26 {
            let (x, z) = (p.x + 1.05 + 0.5 * r.s(), p.z + 2.2 + 0.45 * r.s());
            g.place(v3(x, lie(x, z) + 0.02 + 0.03 * (i % 3) as f32, z), Quat::from_rotation_y(r.f() * TAU), |g| {
                g.mat(Mat::Wood, shade(DEAL, r.range(0.8, 1.15)));
                g.bevel(v3(-0.02, -0.02, -0.17), v3(0.02, 0.02, 0.17), 0.004);
            });
        }
    });
    b.interact(Interact::new("slab", "Look at the sword", Verb::Listen(&[
        "It is a sword in the sense that it has a handle. They have been splitting kindling with it. Two of them, by the marks, and not for long.",
        "It is taller than you are, and thick as a door. Whoever swung it on purpose must have been very angry, for years.",
    ]), p + v3(0.55, 0.75, 1.9), 0.55, 2.6));
}

/// What the wind had hold of.
fn air(w: &mut World, area: usize) {
    let clear = |p: Vec3| !(p.x.abs() < 1.4 && (p.z > 14.0 && p.z < 32.0 && p.y < 4.0 || (p.z + 32.3).abs() < 1.2));
    for (i, (id, lo, hi, n)) in [
        ("haul-air-0", v3(-4.0, 0.0, 28.0), v3(4.0, 9.0, 42.0), 420usize),
        ("haul-air-1", v3(-10.0, 0.0, 14.0), v3(10.0, 13.0, 28.0), 800),
        ("haul-air-2", v3(-10.0, 4.0, 0.0), v3(10.0, 17.0, 14.0), 800),
        ("haul-air-3", v3(-10.0, 4.0, -13.0), v3(10.0, 18.0, 0.0), 800),
        ("haul-air-4", v3(-10.0, 9.0, -24.0), v3(10.0, 24.0, -13.0), 800),
        ("haul-air-5", v3(-9.0, 12.0, -34.0), v3(9.0, 28.0, -24.0), 800),
        ("haul-air-6", v3(-13.0, -4.0, -46.0), v3(13.0, 30.0, -34.0), 1000),
        ("haul-air-7", v3(-9.0, 12.0, -60.0), v3(9.0, 26.0, -46.0), 700),
    ].into_iter().enumerate() {
        let m = wood::aloft(lie, lo, hi, n, 1780 + i as u64, &clear);
        seen(w, area, id, Iso::ID, m, Motion::Slide(v3(-4.0, lo.y - hi.y - 1.5, -5.0)), Drive::Flag("evening"), 0.17 - 0.01 * (i % 4) as f32, Noise::None);
    }
}
