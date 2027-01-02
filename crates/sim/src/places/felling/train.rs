//! The ghost train: a good deal longer inside than the shed it is in. In at
//! the front facing -z, round to +x, and round again to -z.

use super::kit::*;
use crate::geo::*;
use crate::level::*;
use crate::places::exchange::town::cut;
use crate::places::figures::ball;
use crate::places::gothic::{shade, Tint};
use crate::rng::Rng;
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const DOOR: Hole = Hole { x: 0.0, w: 1.9, sill: 0.0, spring: 2.35, rise: 0.0 };
const HALF: f32 = 2.1;
const HIGH: f32 = 2.9;
const BEND: f32 = 5.0;
/// Where it turns, and turns again, and comes out.
const A: f32 = -9.0;
const MID: f32 = A - BEND;
const C: f32 = 27.0;
pub const LAST: Vec2 = Vec2::new(C + BEND, -32.0);
/// The jaws, and the churchyard behind them.
pub const JAWS: f32 = 14.5;
const YARD: (f32, f32) = (14.9, 24.6);
const WIDE: f32 = 3.9;
const TALL: f32 = 4.4;
/// The cars, by how far along the track their middles are: from, to.
pub const ONE: (f32, f32) = (3.4, 23.4);
pub const TWO: (f32, f32) = (31.4, 54.3);
pub const FLOOR: f32 = 0.22;
/// The spider, and the candle.
pub const SPIDER: Vec3 = Vec3::new(13.1, 2.10, MID + 1.35);
pub const CANDLE: Vec3 = Vec3::new(20.6, 1.30, MID - 2.9);
const DROP: f32 = 1.62;
const PAINT: Tint = [0.085, 0.065, 0.120];

/// So far along the track: where that is, and which way it is going.
pub fn track(s: f32) -> (Vec2, Vec2) {
    let arc = BEND * FRAC_PI_2;
    let (l1, l2) = (-A, C - BEND);
    if s < l1 {
        (v2(0.0, -s), v2(0.0, -1.0))
    } else if s < l1 + arc {
        let t = (s - l1) / BEND;
        (v2(BEND - BEND * t.cos(), A - BEND * t.sin()), v2(t.sin(), -t.cos()))
    } else if s < l1 + arc + l2 {
        (v2(BEND + s - l1 - arc, MID), v2(1.0, 0.0))
    } else if s < l1 + 2.0 * arc + l2 {
        let t = (s - l1 - arc - l2) / BEND;
        (v2(C + BEND * t.sin(), MID - BEND + BEND * t.cos()), v2(t.cos(), -t.sin()))
    } else {
        (v2(C + BEND, MID - BEND - (s - l1 - 2.0 * arc - l2)), v2(0.0, -1.0))
    }
}
fn end() -> f32 {
    -A + BEND * PI + C - BEND + (MID - BEND - LAST.y)
}
/// Beside the track: `x` to the right of it, and how high.
pub fn by(s: f32, x: f32, y: f32) -> Vec3 {
    let (p, d) = track(s);
    v3(p.x - d.y * x, y, p.y + d.x * x)
}
/// What stands there, facing whoever is coming.
fn facing(s: f32, x: f32, y: f32, turn: f32) -> Iso {
    let d = track(s).1;
    Iso::yaw(by(s, x, y), (-d.x).atan2(-d.y) + turn)
}

pub fn build(w: &mut World) -> usize {
    let area = w.areas.len();
    w.areas.push(Area { name: "the-ghost-train", ..Default::default() });
    let mut b = AreaBuilder::new("the-ghost-train", "The Ghost Train");
    b.a.env = Env {
        ambient_up: v3(0.030, 0.032, 0.050),
        ambient_down: v3(0.022, 0.020, 0.030),
        mist: v3(0.035, 0.050, 0.060),
        mist_density: 0.018,
        exposure: 1.9,
        echo: 0.45,
        motes: 0.3,
        ..Default::default()
    };
    b.a.spawn = Iso::yaw(v3(0.0, 0.02, -0.9), 0.0);
    b.a.floor = -12.0;
    tunnel(&mut b);
    b.portal("in", Iso::yaw(Vec3::ZERO, PI), DOOR);
    b.portal("out", Iso::yaw(v3(LAST.x, 0.0, LAST.y), 0.0), DOOR);

    for (k, (id, flag, (s0, s1), dye)) in [("first car", "train:one", ONE, [0.52f32, 0.12, 0.10]), ("second car", "train:two", TWO, [0.12, 0.32, 0.22])].into_iter().enumerate() {
        let n = ((s1 - s0) / 1.3).ceil() as usize;
        let pts: Vec<Vec3> = (0..=n).map(|i| { let p = track(s0 + (s1 - s0) * i as f32 / n as f32).0; v3(p.x, 0.0, p.y) }).collect();
        let (m, h) = car(dye);
        let j = both(w, area, id, Iso::ID, m, h, Motion::Along { way: Way::through(&pts), soft: 0.12 }, Drive::Flag(flag), 1.0 / ((s1 - s0) / 2.35), Noise::Iron);
        w.parts[j].flies = true;
        w.stopped.push(Stopped {
            parts: vec![j],
            flag,
            words: ["Let it go on", "Let it go back"],
            lets: if k == 1 { vec![("train:doors", true, "It would go as far as the doors. They have been shut by somebody who took trouble over it.")] } else { vec![] },
            ..Default::default()
        });
    }
    ghosts(w, &mut b, area);
    jaws(w, &mut b, area);
    churchyard(w, &mut b, area);
    last(&mut b);

    b.a.triggers.push(Trigger { id: "train-in", center: v3(0.0, 1.0, -1.6), half: v3(1.8, 1.4, 1.0), text: "It smells of paint, and glue, and of other people having been sixpence frightened.", checkpoint: true });
    b.a.triggers.push(Trigger { id: "train-yard", center: v3(16.6, 1.0, MID), half: v3(1.2, 1.6, 3.0), text: "", checkpoint: true });
    b.a.triggers.push(Trigger { id: "train-out", center: by(end() - 2.4, 0.0, 1.0), half: v3(1.8, 1.4, 1.0), text: "", checkpoint: true });
    b.opening("the way in", &[v3(0.0, 0.0, -0.6), v3(0.0, 0.0, -2.3)]);
    b.opening("the churchyard", &[by(28.6, 0.0, 0.0), by(29.6, 1.6, 0.0)]);
    w.areas[area] = b.finish();
    w.areas[area].name = "the-ghost-train";
    area
}

fn tunnel(b: &mut AreaBuilder) {
    // Boards painted black, or as near as the paint went.
    let stretch = |g: &mut Geo, s0: f32, s1: f32, half: f32, high: f32, seed: u64| {
        let mut r = Rng::new(seed);
        let n = ((s1 - s0) / 0.42).ceil() as usize;
        for i in 0..n {
            let (a, c) = (s0 + (s1 - s0) * i as f32 / n as f32, s0 + (s1 - s0) * (i + 1) as f32 / n as f32);
            let q = |s: f32, x: f32, y: f32| by(s, x, y);
            g.mat(Mat::Wood, shade(PAINT, r.range(0.8, 1.15)));
            g.quad(q(a, -half, high), q(a, -half, 0.0), q(c, -half, 0.0), q(c, -half, high));
            g.quad(q(c, half, high), q(c, half, 0.0), q(a, half, 0.0), q(a, half, high));
            g.mat(Mat::Cloth, shade([0.05, 0.05, 0.075], r.range(0.8, 1.1)));
            g.quad(q(c, -half, high), q(c, half, high), q(a, half, high), q(a, -half, high));
            g.mat(Mat::Wood, shade([0.30, 0.25, 0.21], r.range(0.85, 1.1)));
            g.quad(q(a, -half, 0.0), q(a, half, 0.0), q(c, half, 0.0), q(c, -half, 0.0));
        }
    };
    let yard = (A.abs() + BEND * FRAC_PI_2 + YARD.0 - BEND, A.abs() + BEND * FRAC_PI_2 + YARD.1 - BEND);
    b.solid("tunnel", Support::Shell, |g| {
        stretch(g, 0.15, yard.0 - 0.15, HALF, HIGH, 7601);
        stretch(g, yard.0, yard.1, WIDE, TALL, 7602);
        stretch(g, yard.1 + 0.15, end() - 0.15, HALF, HIGH, 7603);
        g.mat(Mat::Wood, shade(PAINT, 0.9));
        g.wall(-HALF - 0.1, HALF + 0.1, -0.1, HIGH + 0.1, 0.30, &[DOOR]);
        g.at(v3(LAST.x, 0.0, LAST.y), |g| g.wall(-HALF - 0.1, HALF + 0.1, -0.1, HIGH + 0.1, 0.30, &[DOOR]));
        for x in [YARD.0 - 0.075, YARD.1 + 0.075] {
            g.place(v3(x, 0.0, MID), Quat::from_rotation_y(FRAC_PI_2), |g| g.wall(-WIDE - 0.1, WIDE + 0.1, -0.1, TALL + 0.1, 0.150, &[if x < 20.0 { MOUTH } else { GATE }]));
        }
    });
    b.solid("rails", Support::Rests, |g| {
        let total = end() - 2.2;
        for x in [-0.36f32, 0.36] {
            let n = (total / 0.4) as usize;
            let line: Vec<Vec3> = (0..=n).map(|i| by(1.9 + (total - 1.9) * i as f32 / n as f32, x, 0.018)).collect();
            g.mat(Mat::Iron, [0.42, 0.40, 0.40]);
            g.sweep(&[v2(-0.016, -0.02), v2(0.016, -0.02), v2(0.016, 0.020), v2(-0.016, 0.020)], &line, Vec3::Y, false, true);
        }
    });
}
const MOUTH: Hole = Hole { x: 0.0, w: 2.5, sill: 0.0, spring: 2.62, rise: 0.0 };
const GATE: Hole = Hole { x: 0.0, w: 2.1, sill: 0.0, spring: 2.45, rise: 0.0 };

/// Something to sit in with a skull on the front of it. It faces -z, and is
/// got into from behind.
fn car(dye: Tint) -> (Mesh, Mesh) {
    let mut g = Geo::default();
    g.mat(Mat::Wood, [0.50, 0.38, 0.25]);
    g.bevel(v3(-0.58, FLOOR - 0.06, -0.80), v3(0.58, FLOOR, 0.78), 0.010);
    for s in [-1.0f32, 1.0] {
        // Sides that go up towards the front, in a curl.
        let side: Vec<Vec2> = [(0.78f32, 0.0f32), (0.78, 0.34), (0.45, 0.42), (0.05, 0.60), (-0.35, 0.78), (-0.62, 0.90), (-0.86, 0.92), (-0.98, 0.80), (-0.92, 0.66), (-0.84, 0.50), (-0.82, 0.0)].into_iter().map(|(z, y)| v2(z, y)).collect();
        g.place(v3(s * 0.60, FLOOR - 0.06, 0.0), Quat::from_rotation_y(-FRAC_PI_2), |g| {
            g.mat(Mat::Wax, dye);
            let o: Vec<Vec2> = side.iter().map(|p| v2(p.x, p.y)).collect();
            cut(g, &o, -0.022, 0.022);
        });
        g.mat(Mat::Wax, [0.78, 0.54, 0.17]);
        let rim: Vec<Vec3> = side[1..9].iter().map(|p| v3(s * 0.60, FLOOR - 0.06 + p.y, p.x)).collect();
        g.sweep(&ngon(6, 0.020, 0.0), &rim, Vec3::X, false, true);
        g.mat(Mat::Iron, BLACK);
        for z in [-0.5f32, 0.48] {
            g.place(v3(s * 0.36, 0.115, z), Quat::from_rotation_z(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.03), v2(0.085, -0.03), v2(0.085, 0.03), v2(0.0, 0.03)], 14));
        }
    }
    g.mat(Mat::Wax, shade(dye, 0.85));
    g.bevel(v3(-0.59, FLOOR - 0.02, -0.84), v3(0.59, FLOOR + 0.74, -0.79), 0.010);
    // The skull.
    g.at(v3(0.0, FLOOR + 0.46, -0.96), |g| {
        let o = |g: &mut Geo, p: Vec3, h: Vec3, d: Tint| { g.mat(Mat::Wax, d); g.with(Affine3A::from_scale_rotation_translation(h, Quat::IDENTITY, p), |g| ball(g, 14)) };
        o(g, v3(0.0, 0.04, 0.0), v3(0.20, 0.19, 0.11), [0.86, 0.82, 0.70]);
        o(g, v3(0.0, -0.13, -0.01), v3(0.115, 0.09, 0.085), [0.82, 0.78, 0.66]);
        for s in [-1.0f32, 1.0] {
            o(g, v3(s * 0.078, 0.02, -0.085), v3(0.052, 0.056, 0.030), [0.05, 0.03, 0.03]);
        }
        o(g, v3(0.0, -0.055, -0.10), v3(0.016, 0.028, 0.014), [0.05, 0.03, 0.03]);
        g.mat(Mat::Wax, [0.05, 0.03, 0.03]);
        for k in 0..5 {
            g.boxy(v3(-0.064 + 0.032 * k as f32 - 0.003, -0.165, -0.100), v3(-0.064 + 0.032 * k as f32 + 0.003, -0.115, -0.085));
        }
    });
    let h = boxes(&[(v3(-0.60, FLOOR - 0.12, -0.84), v3(0.60, FLOOR, 0.78)), (v3(-0.64, FLOOR, -0.84), v3(-0.57, FLOOR + 1.1, 0.78)), (v3(0.57, FLOOR, -0.84), v3(0.64, FLOOR + 1.1, 0.78)), (v3(-0.60, FLOOR, -0.92), v3(0.60, FLOOR + 1.1, -0.79))]);
    (own(g.mesh), h)
}

// ---- What is in the dark ----

/// Cut out of board, painted on the one side, and leaning out of the wall on a
/// stick. Its face is +z.
pub fn board_ghost(g: &mut Geo, k: f32, sad: bool) {
    let mut o: Vec<Vec2> = vec![v2(-0.34, 0.10), v2(-0.20, 0.0), v2(-0.08, 0.12), v2(0.06, -0.02), v2(0.20, 0.11), v2(0.36, 0.02)];
    o.extend([(0.40f32, 0.60f32), (0.62, 1.02), (0.66, 1.18), (0.56, 1.20), (0.38, 1.04), (0.32, 1.30), (0.20, 1.50), (0.0, 1.58), (-0.20, 1.50), (-0.32, 1.30), (-0.38, 1.04), (-0.58, 1.26), (-0.68, 1.22), (-0.62, 1.04), (-0.42, 0.62)].map(|(x, y)| v2(x, y)));
    let o: Vec<Vec2> = o.into_iter().map(|p| p * k).collect();
    flat(g, &o, [0.74, 0.80, 0.78], 0.0);
    g.mat(Mat::Wax, [0.02, 0.02, 0.03]);
    for s in [-1.0f32, 1.0] {
        spot(g, v2(s * 0.115, 1.27) * k, v2(0.055, 0.085) * k);
    }
    spot(g, v2(0.0, if sad { 1.05 } else { 1.06 }) * k, v2(0.07, if sad { 0.05 } else { 0.11 }) * k);
}
/// Any outline that is not too foolish, as a board: it is cut into slices.
fn flat(g: &mut Geo, o: &[Vec2], dye: Tint, z: f32) {
    let c = o.iter().copied().sum::<Vec2>() / o.len() as f32;
    let area = |a: Vec2, b: Vec2, c: Vec2| (b - a).perp_dot(c - a);
    // Ears off, one at a time.
    let mut v: Vec<Vec2> = o.to_vec();
    if v.iter().zip(v.iter().cycle().skip(1)).map(|(a, b)| a.perp_dot(*b)).sum::<f32>() < 0.0 {
        v.reverse();
    }
    let rim = v.clone();
    let _ = c;
    g.mat(Mat::Wax, dye);
    while v.len() > 2 {
        let n = v.len();
        let Some(i) = (0..n).find(|&i| {
            let (a, b, c) = (v[(i + n - 1) % n], v[i], v[(i + 1) % n]);
            area(a, b, c) > 1e-7 && !v.iter().any(|p| *p != a && *p != b && *p != c && area(a, b, *p) > 0.0 && area(b, c, *p) > 0.0 && area(c, a, *p) > 0.0)
        }) else { break };
        let (a, b, c) = (v[(i + n - 1) % n], v[i], v[(i + 1) % n]);
        g.tri(a.extend(z), b.extend(z), c.extend(z));
        g.tri(c.extend(z - 0.018), b.extend(z - 0.018), a.extend(z - 0.018));
        v.remove(i);
    }
    g.mat(Mat::Wood, [0.50, 0.40, 0.28]);
    for i in 0..rim.len() {
        let (a, b) = (rim[i], rim[(i + 1) % rim.len()]);
        g.quad(a.extend(z - 0.018), b.extend(z - 0.018), b.extend(z), a.extend(z));
    }
}
fn spot(g: &mut Geo, c: Vec2, r: Vec2) {
    let p = |i: usize| { let t = TAU * i as f32 / 20.0; (c + v2(t.cos(), t.sin()) * r).extend(0.004) };
    (0..20).for_each(|i| g.tri(c.extend(0.004), p(i), p(i + 1)));
}
/// What holds a thing out from the wall behind it: a bent iron rod.
fn arm(g: &mut Geo, from: Vec3, to: Vec3) {
    g.mat(Mat::Iron, BLACK);
    let m = (from + to) * 0.5 + Vec3::Y * 0.08;
    g.bar(from, m, 0.016, 0.014, 7);
    g.bar(m, to, 0.014, 0.014, 7);
}
fn glow(b: &mut AreaBuilder, pos: Vec3, color: Vec3, radius: f32) {
    b.a.lights.push(Light { pos, color, radius, shadow: false, flicker: 0.0 });
}

fn ghosts(w: &mut World, b: &mut AreaBuilder, area: usize) {
    notice(b, "train-rules", "Read the rules", "train-rules", facing(1.7, 1.45, 0.0, -0.5));
    // By the door, a row of bulbs; then not.
    b.solid("bulbs", Support::Fixed, |g| {
        for k in 0..6 {
            let p = by(0.5 + 0.5 * k as f32, 0.0, HIGH - 0.05);
            g.mat(Mat::Iron, BLACK);
            g.bar(p + Vec3::Y * 0.06, p - Vec3::Y * 0.03, 0.016, 0.022, 7);
            g.mat(Mat::Glow, [2.2, 1.35, 0.55]);
            g.at(p - Vec3::Y * 0.055, |g| g.lathe(&[v2(0.0, -0.035), v2(0.026, -0.015), v2(0.022, 0.02), v2(0.0, 0.03)], 8));
        }
    });
    glow(b, by(1.8, 0.0, 2.4), v3(1.0, 0.62, 0.28) * 2.6, 6.0);
    // Three of them coming out of the left-hand wall at once.
    b.solid("ghosts", Support::Fixed, |g| {
        for (i, (s, x, y, k, turn, lean)) in [(8.2f32, -1.28f32, 0.75f32, 1.0f32, 0.55f32, 0.30f32), (9.6, -1.45, 0.35, 0.82, 0.75, 0.18), (11.3, -1.20, 0.95, 0.95, 0.85, 0.38)].into_iter().enumerate() {
            let p = facing(s, x, y, turn);
            g.place(p.p, p.q * Quat::from_rotation_x(lean), |g| board_ghost(g, k, i == 1));
            let back = p.p + p.q * Quat::from_rotation_x(lean) * v3(0.0, 0.8 * k, -0.02);
            arm(g, by(s - 0.1, -HALF - 0.02, back.y + 0.1), back);
        }
    });
    glow(b, by(7.6, -0.9, 0.35), v3(0.34, 0.95, 0.62) * 2.1, 6.0);
    glow(b, by(11.0, -0.4, 0.35), v3(0.34, 0.95, 0.62) * 1.6, 5.0);
    // Bats, which hang on threads that one is asked not to notice.
    b.ghost("bats", Support::Hangs, |g| {
        let mut r = Rng::new(7611);
        for k in 0..13 {
            let s = 12.6 + 0.45 * k as f32;
            let p = by(s, 1.5 * r.s(), r.range(1.95, 2.55));
            g.mat(Mat::Cloth, HEMP);
            g.bar(p, v3(p.x, HIGH + 0.01, p.z), 0.002, 0.002, 4);
            let size = r.range(0.7, 1.2);
            let q = facing(s, 0.0, 0.0, r.s() * 0.7).q * Quat::from_rotation_x(r.range(-0.6, 0.3));
            g.place(p, q, |g| {
                g.mat(Mat::Leather, [0.10, 0.07, 0.09]);
                g.with(Affine3A::from_scale(v3(0.035, 0.05, 0.03) * size), |g| ball(g, 8));
                for s in [-1.0f32, 1.0] {
                    let w = [v3(0.02, 0.03, 0.0), v3(0.15, 0.10, 0.03), v3(0.30, 0.02, 0.0), v3(0.22, -0.01, 0.0), v3(0.17, -0.06, 0.01), v3(0.11, -0.015, 0.0), v3(0.06, -0.05, 0.0), v3(0.02, -0.02, 0.0)].map(|p| v3(p.x * s, p.y, p.z) * size);
                    for i in 1..7 {
                        g.tri(w[0], w[i], w[i + 1]);
                        g.tri(w[0], w[i + 1], w[i]);
                    }
                }
            });
        }
    });
    // Somebody at the piano, who has been nothing but bones for some time and
    // has a good deal of music in front of him.
    b.solid("piano", Support::Rests, |g| {
        let p = facing(18.6, 1.42, 0.0, -FRAC_PI_2);
        g.place(p.p, p.q, |g| {
            g.mat(Mat::Wood, [0.20, 0.12, 0.08]);
            g.bevel(v3(-0.75, -0.02, -0.62), v3(0.75, 1.18, -0.36), 0.014);
            g.bevel(v3(-0.75, 0.62, -0.38), v3(0.75, 0.70, -0.02), 0.010);
            g.bevel(v3(-0.80, 1.17, -0.64), v3(0.80, 1.21, -0.33), 0.010);
            for s in [-0.70f32, 0.70] {
                g.bevel(v3(s - 0.04, -0.02, -0.10), v3(s + 0.04, 0.63, -0.03), 0.01);
            }
            for k in 0..29 {
                let x = -0.66 + 0.0471 * k as f32;
                g.mat(Mat::Wax, [0.84, 0.80, 0.68]);
                g.boxy(v3(x - 0.022, 0.69, -0.22), v3(x + 0.022, 0.712, -0.045));
                if k % 7 != 2 && k % 7 != 6 && k < 28 {
                    g.mat(Mat::Wax, [0.04; 3]);
                    g.boxy(v3(x + 0.012, 0.705, -0.22), v3(x + 0.035, 0.728, -0.115));
                }
            }
            g.mat(Mat::Paper, [0.80, 0.74, 0.60]);
            for x in [-0.16f32, 0.16] {
                g.place(v3(x, 0.98, -0.325), Quat::from_rotation_x(-0.16), |g| g.boxy(v3(-0.145, -0.19, 0.0), v3(0.145, 0.19, 0.006)));
            }
            // The stool, and him on it, with his back to the customers.
            g.mat(Mat::Wood, [0.34, 0.20, 0.12]);
            g.at(v3(0.0, 0.0, 0.42), |g| g.lathe(&[v2(0.20, -0.02), v2(0.18, 0.03), v2(0.04, 0.07), v2(0.035, 0.42), v2(0.19, 0.46), v2(0.19, 0.50), v2(0.0, 0.50)], 16));
            bones(g, v3(0.0, 0.50, 0.42));
        });
    });
    glow(b, by(17.7, 0.2, 2.35), v3(1.0, 0.22, 0.10) * 2.0, 5.5);
    b.interact(Interact::new("piano", "Look at the music", Verb::Listen(&["\"Nocturne, for both hands and whatever else you have left.\" He has got to the bottom of the second page, and has nobody to turn it."]), facing(18.6, 1.42, 0.0, -FRAC_PI_2).point(v3(0.0, 1.0, -0.25)), 0.55, 2.8));
    let _ = (w, area);
}

/// A skeleton sitting down at the origin and playing something at -z.
fn bones(g: &mut Geo, at: Vec3) {
    let bone: Tint = [0.84, 0.80, 0.68];
    g.at(at, |g| {
        let lump = |g: &mut Geo, p: Vec3, h: Vec3| g.with(Affine3A::from_scale_rotation_translation(h, Quat::IDENTITY, p), |g| ball(g, 10));
        let stick = |g: &mut Geo, a: Vec3, b: Vec3, r: f32| {
            g.bar(a, b, r, r, 7);
            lump(g, a, Vec3::splat(r * 1.6));
            lump(g, b, Vec3::splat(r * 1.6));
        };
        g.mat(Mat::Wax, bone);
        lump(g, v3(0.0, 0.05, 0.0), v3(0.14, 0.06, 0.08));
        let spine: Vec<Vec3> = (0..8).map(|k| { let t = k as f32 / 7.0; v3(0.0, 0.06 + 0.50 * t, 0.02 + 0.05 * (t * PI).sin() - 0.05 * t) }).collect();
        for p in &spine {
            lump(g, *p, v3(0.026, 0.030, 0.026));
        }
        for k in 0..6 {
            let y = 0.28 + 0.042 * k as f32;
            let r = [0.105f32, 0.125, 0.135, 0.130, 0.115, 0.09][k];
            let ring: Vec<Vec3> = (0..=12).map(|i| { let a = -0.30 * PI + 1.6 * PI * i as f32 / 12.0; v3(r * a.cos(), y - 0.02 * a.sin(), -0.02 + 0.75 * r * a.sin()) }).collect();
            g.sweep(&ngon(5, 0.008, 0.0), &ring, Vec3::Y, false, true);
        }
        for s in [-1.0f32, 1.0] {
            stick(g, v3(0.0, 0.53, -0.02), v3(s * 0.17, 0.535, -0.01), 0.011);
            stick(g, v3(s * 0.17, 0.53, -0.01), v3(s * 0.22, 0.28, -0.12), 0.014);
            stick(g, v3(s * 0.22, 0.28, -0.12), v3(s * 0.20, 0.255, -0.42), 0.011);
            for f in 0..4 {
                let x = s * 0.20 + 0.018 * (f as f32 - 1.5);
                g.bar(v3(s * 0.20, 0.26, -0.42), v3(x, 0.265, -0.48), 0.005, 0.005, 5);
                g.bar(v3(x, 0.265, -0.48), v3(x * 1.02, 0.222, -0.52), 0.005, 0.003, 5);
            }
            stick(g, v3(s * 0.09, 0.03, -0.02), v3(s * 0.12, 0.04, -0.34), 0.018);
            stick(g, v3(s * 0.12, 0.04, -0.34), v3(s * 0.12, -0.44, -0.28), 0.014);
            lump(g, v3(s * 0.12, -0.475, -0.34), v3(0.030, 0.020, 0.085));
        }
        // His head on one side, listening to it.
        g.place(v3(0.02, 0.69, -0.05), Quat::from_rotation_z(-0.22) * Quat::from_rotation_x(-0.25), |g| {
            g.mat(Mat::Wax, bone);
            lump(g, v3(0.0, 0.02, 0.0), v3(0.082, 0.092, 0.102));
            lump(g, v3(0.0, -0.065, -0.045), v3(0.052, 0.040, 0.052));
            g.mat(Mat::Wax, [0.03, 0.02, 0.02]);
            for s in [-1.0f32, 1.0] {
                lump(g, v3(s * 0.034, 0.01, -0.085), v3(0.022, 0.024, 0.016));
            }
        });
    });
}

/// A great mouth across the track, and what is holding it half open.
fn jaws(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let x = YARD.0 - 0.075;
    let q = Quat::from_rotation_y(-FRAC_PI_2);
    // Painted round the hole: a face, looking at whoever is coming.
    b.solid("the face", Support::Fixed, |g| g.place(v3(x - 0.08, 0.0, MID), q, |g| {
        let (w2, h) = (MOUTH.w * 0.5, MOUTH.spring);
        g.mat(Mat::Wax, [0.40, 0.11, 0.08]);
        for s in [-1.0f32, 1.0] {
            g.bevel(v3((s * w2).min(s * (HALF - 0.01)), 0.0, 0.0), v3((s * w2).max(s * (HALF - 0.01)), HIGH - 0.01, 0.06), 0.02);
            // Lower teeth.
            for k in 0..3 {
                let t = 0.24 + 0.22 * k as f32;
                g.mat(Mat::Wax, [0.88, 0.84, 0.70]);
                g.bar(v3(s * (w2 - 0.10 - 0.16 * k as f32), 0.0, 0.10), v3(s * (w2 - 0.13 - 0.16 * k as f32), 0.34 - 0.09 * k as f32, 0.10), 0.075 - 0.012 * k as f32, 0.010, 8);
                let _ = t;
            }
            g.mat(Mat::Wax, [0.40, 0.11, 0.08]);
        }
        g.bevel(v3(-w2 - 0.01, h, 0.0), v3(w2 + 0.01, HIGH - 0.01, 0.06), 0.02);
        for s in [-1.0f32, 1.0] {
            g.at(v3(s * 1.66, 2.34, 0.05), |g| {
                g.mat(Mat::Wax, [0.90, 0.84, 0.50]);
                g.with(Affine3A::from_scale(v3(0.27, 0.30, 0.12)), |g| ball(g, 18));
                g.mat(Mat::Glow, [1.5, 0.55, 0.10]);
                g.at(v3(-s * 0.05, -0.04, 0.095), |g| g.with(Affine3A::from_scale(v3(0.10, 0.12, 0.05)), |g| ball(g, 12)));
                g.mat(Mat::Wax, [0.24, 0.05, 0.04]);
                g.place(v3(0.0, 0.22, 0.06), Quat::from_rotation_z(s * 0.35), |g| g.bevel(v3(-0.34, -0.05, -0.05), v3(0.34, 0.09, 0.09), 0.02));
            });
        }
    }));
    glow(b, v3(12.9, 1.2, MID - 0.6), v3(1.0, 0.34, 0.12) * 2.0, 5.5);
    // The upper jaw, which goes up behind the face.
    let mut g = Geo::default();
    let w2 = MOUTH.w * 0.5;
    g.place(Vec3::ZERO, q, |g| {
        g.mat(Mat::Wax, [0.46, 0.13, 0.09]);
        g.bevel(v3(-w2 + 0.01, 0.0, -0.06), v3(w2 - 0.01, 1.72, 0.045), 0.02);
        g.mat(Mat::Wax, [0.70, 0.30, 0.26]);
        g.bevel(v3(-w2 + 0.02, 0.0, -0.07), v3(w2 - 0.02, 0.16, 0.085), 0.03);
        for k in 0..9 {
            let x = -w2 + 0.155 + (2.0 * w2 - 0.31) * k as f32 / 8.0;
            let l = if k == 1 || k == 7 { 0.46 } else { 0.24 + 0.03 * (k % 2) as f32 };
            g.mat(Mat::Wax, [0.88, 0.84, 0.70]);
            g.bar(v3(x, 0.05, 0.02), v3(x, -l, 0.03), 0.085, 0.010, 9);
        }
    });
    let low = v3(x, 1.10, MID);
    let hull = boxes(&[(v3(-0.12, -0.46, -w2 + 0.01), v3(0.12, 1.72, w2 - 0.01))]);
    let k = both(w, area, "upper jaw", Iso::new(low, Quat::IDENTITY), own(g.mesh), hull, Motion::Slide(Vec3::Y * DROP), Drive::Flag("train:spider"), 1.1, Noise::Wood);
    w.parts[k].flies = true;
    b.interact(Interact::new("jaws", "Look at the jaws", Verb::Listen(&["Lath and plaster, with a hundredweight of iron across the back. It does not lift. There is a cord from the top of it that goes up over a pulley, along, and down to something with a good many legs."]), low + v3(-0.1, 0.25, 0.0), 0.75, 2.6).until("train:spider"));
    // The spider, half-way down its thread.
    let mut g = Geo::default();
    g.mat(Mat::Cloth, [0.060, 0.050, 0.055]);
    let lump = |g: &mut Geo, p: Vec3, h: Vec3| g.with(Affine3A::from_scale_rotation_translation(h, Quat::IDENTITY, p), |g| ball(g, 16));
    lump(&mut g, v3(0.0, 0.10, 0.10), v3(0.25, 0.24, 0.30));
    lump(&mut g, v3(0.0, -0.06, -0.22), v3(0.15, 0.13, 0.15));
    for s in [-1.0f32, 1.0] {
        for i in 0..4 {
            let z = -0.28 + 0.10 * i as f32;
            let f = (i as f32 - 1.5) * 0.34;
            let (a, k, e) = (v3(s * 0.10, -0.06, z), v3(s * 0.42, 0.26 - 0.03 * i as f32, z + f), v3(s * 0.66, -0.30, z + f * 1.9));
            g.mat(Mat::Cloth, [0.060, 0.050, 0.055]);
            g.bar(a, k, 0.030, 0.022, 8);
            g.bar(k, e, 0.022, 0.008, 8);
            lump(&mut g, k, Vec3::splat(0.032));
        }
    }
    g.mat(Mat::Glow, [1.9, 0.25, 0.10]);
    for (x, y, r) in [(-0.05f32, -0.02f32, 0.026f32), (0.05, -0.02, 0.026), (-0.095, 0.015, 0.016), (0.095, 0.015, 0.016), (-0.03, 0.035, 0.012), (0.03, 0.035, 0.012)] {
        lump(&mut g, v3(x, y, -0.355 + 0.25 * x.abs()), Vec3::splat(r));
    }
    // Its thread, as far as the ceiling and, for later, beyond.
    g.mat(Mat::Cloth, HEMP);
    g.bar(v3(0.0, 0.32, 0.08), v3(0.0, HIGH - SPIDER.y - 0.06, 0.08), 0.010, 0.010, 6);
    let hull = boxes(&[(v3(-0.50, -0.30, -0.45), v3(0.50, 0.36, 0.45))]);
    let k = both(w, area, "spider", Iso::new(SPIDER, Quat::from_rotation_y(FRAC_PI_2)), g.mesh, hull, Motion::Slide(Vec3::NEG_Y * (DROP + 0.02)), Drive::Flag("train:spider"), 1.1, Noise::None);
    w.parts[k].flies = true;
    w.thin.push(k);
    w.stopped.push(Stopped { parts: vec![k], flag: "train:spider", words: ["Let it come down", "Send it back up"], ..Default::default() });
    // What shows of the thread when it is all the way down.
    let mut g = Geo::default();
    g.mat(Mat::Cloth, HEMP);
    g.bar(v3(0.0, 0.0, 0.0), v3(0.0, DROP, 0.0), 0.0095, 0.0095, 6);
    let top = v3(SPIDER.x + 0.08, HIGH - 0.06, SPIDER.z);
    let k = seen(w, area, "more thread", Iso::new(top - Vec3::Y * 0.02, Quat::IDENTITY), g.mesh, Motion::Slide(Vec3::NEG_Y * (DROP - 0.02)), Drive::Flag("train:spider"), 1.1, Noise::None);
    w.parts[k].flies = true;
    b.solid("pulleys", Support::Fixed, |g| {
        let far = v3(x - 0.24, HIGH - 0.10, MID + 0.4);
        g.mat(Mat::Cloth, HEMP);
        g.bar(top + Vec3::Y * 0.02, far + Vec3::Y * 0.06, 0.010, 0.010, 6);
        g.mat(Mat::Iron, [0.30, 0.28, 0.27]);
        for p in [top - Vec3::Y * 0.01, far] {
            g.place(p, Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.03), v2(0.075, -0.03), v2(0.055, 0.0), v2(0.075, 0.03), v2(0.0, 0.03)], 16));
            g.bevel(p + v3(-0.02, 0.0, -0.05), p + v3(0.02, 0.10, 0.05), 0.005);
        }
    });
}

/// Cardboard, under a cardboard moon.
fn churchyard(w: &mut World, b: &mut AreaBuilder, area: usize) {
    b.solid("the moon", Support::Fixed, |g| {
        // On the far wall, over the doors, where everybody would look at it.
        g.place(v3(YARD.1 - 0.004, 3.45, MID + 1.9), Quat::from_rotation_y(-FRAC_PI_2), |g| {
            let p = |i: usize, r: f32, z: f32| { let t = TAU * i as f32 / 36.0; v3(t.cos() * r, t.sin() * r, z) };
            g.mat(Mat::Glow, [0.17, 0.19, 0.21]);
            (0..36).for_each(|i| g.tri(Vec3::Z * 0.03, p(i, 0.62, 0.03), p(i + 1, 0.62, 0.03)));
            g.mat(Mat::Wax, [0.60, 0.62, 0.60]);
            (0..36).for_each(|i| { g.quad(p(i, 0.62, 0.0), p(i + 1, 0.62, 0.0), p(i + 1, 0.62, 0.03), p(i, 0.62, 0.03)) });
            g.mat(Mat::Glow, [0.11, 0.125, 0.145]);
            for (c, r) in [(v2(-0.18, 0.20), 0.11f32), (v2(0.22, 0.05), 0.15), (v2(-0.10, -0.25), 0.09), (v2(0.15, 0.36), 0.06)] {
                let p = |i: usize| { let t = TAU * i as f32 / 16.0; v3(c.x + t.cos() * r, c.y + t.sin() * r, 0.033) };
                (0..16).for_each(|i| g.tri(c.extend(0.033), p(i), p(i + 1)));
            }
        });
    });
    glow(b, v3(YARD.1 - 1.1, 3.2, MID + 1.6), v3(0.42, 0.58, 0.95) * 4.2, 11.0);
    // Stones, in rows, with jokes on them.
    const SAID: [&str; 7] = ["HERE LIES\nA MAN WHO\nSTOOD UP", "TALLER\nTHAN HE\nLOOKED", "ONLY\nRESTING", "SHE TOLD\nTHEM IT\nWAS LOADED", "GONE\nTO SEE\nABOUT IT", "NO\nREFUNDS", "AND\nHIS\nDOG"];
    let at = [(16.4f32, 2.6f32, 0.30f32), (18.0, 2.9, -0.15), (19.7, 2.5, 0.10), (21.6, 2.9, -0.20), (16.9, -2.7, 0.2), (18.5, -3.0, -0.1), (23.2, -2.6, 0.15)];
    b.solid("stones", Support::Rests, |g| {
        for (i, (x, z, t)) in at.into_iter().enumerate() {
            let q = Quat::from_rotation_y(if z > 0.0 { PI } else { 0.0 } + t) * Quat::from_rotation_z(0.06 * (i as f32 * 2.3).sin());
            g.place(v3(x, 0.0, MID + z), q, |g| {
                let k = 1.0 + 0.14 * (i as f32 * 1.7).sin();
                let o: Vec<Vec2> = [v2(-0.33, -0.05), v2(0.33, -0.05), v2(0.33, 0.62)].into_iter().chain((0..=12).map(|j| { let a = PI * j as f32 / 12.0; v2(0.33 * a.cos(), 0.62 + 0.30 * a.sin()) })).chain([v2(-0.33, 0.62)]).map(|p| v2(p.x, p.y * k)).collect();
                flat(g, &o, [0.44, 0.47, 0.50], 0.03);
            });
        }
        // A dead tree, sawn out of one board.
        for (x, z, t) in [(22.6f32, 3.2f32, PI - 0.3), (20.0, -3.5, 0.2)] {
            g.place(v3(x, 0.0, MID + z), Quat::from_rotation_y(t), |g| {
                flat(g, &[(-0.16f32, -0.05f32), (0.16, -0.05), (0.10, 0.9), (0.34, 1.5), (0.72, 1.8), (0.66, 1.88), (0.30, 1.68), (0.36, 2.3), (0.28, 2.3), (0.14, 1.75), (0.02, 1.5), (-0.10, 2.1), (-0.38, 2.5), (-0.44, 2.44), (-0.22, 2.0), (-0.16, 1.5), (-0.55, 1.35), (-0.60, 1.26), (-0.14, 1.16)].map(|(x, y)| v2(x, y)), [0.10, 0.09, 0.10], 0.0);
            });
        }
    });
    for (i, (x, z, t)) in at.into_iter().enumerate() {
        let q = Quat::from_rotation_y(if z > 0.0 { PI } else { 0.0 } + t) * Quat::from_rotation_z(0.06 * (i as f32 * 2.3).sin());
        b.a.signs.push(Sign { text: SAID[i], pose: Iso::new(v3(x, 0.0, MID + z) + q * v3(0.0, 0.50, 0.0315), q), w: 0.56, h: 0.52, size: 0.085, ink: [0.06, 0.06, 0.08], ..Default::default() });
    }
    // The doors, with a cord across them, which goes past a candle.
    let x = YARD.1 + 0.075;
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        let mut g = Geo::default();
        let wide = GATE.w * 0.5 - 0.012;
        g.mat(Mat::Wood, [0.22, 0.13, 0.10]);
        for k in 0..5 {
            let (a, c) = (wide * k as f32 / 5.0, wide * (k + 1) as f32 / 5.0);
            g.bevel(v3(-0.03, 0.03, (-s * a).min(-s * c) + 0.003), v3(0.03, GATE.spring - 0.03, (-s * a).max(-s * c) - 0.003), 0.006);
        }
        g.mat(Mat::Iron, BLACK);
        for y in [0.45f32, 1.95] {
            g.bevel(v3(-0.045, y - 0.05, (-s * 0.02).min(-s * (wide - 0.06))), v3(-0.028, y + 0.05, (-s * 0.02).max(-s * (wide - 0.06))), 0.004);
        }
        let hinge = v3(x, 0.0, MID + s * GATE.w * 0.5);
        part_of(w, area, ["left door", "right door"][i], hinge, own(g.mesh), Motion::Turn { axis: Vec3::Y, angle: -s * 1.48 }, "train:doors");
    }
    let (c, hook) = (CANDLE, v3(YARD.1 - 0.05, 1.62, MID - 0.25));
    let up = v3(c.x, 2.02, c.z);
    let mut g = Geo::default();
    rope(&mut g, hook, hook.with_z(MID + 0.25), 0.05, 0.010);
    rope(&mut g, hook, v3(YARD.1 - 0.05, 2.02, MID - 1.5), 0.0, 0.010);
    rope(&mut g, v3(YARD.1 - 0.05, 2.02, MID - 1.5), up + v3(0.3, 0.0, 0.0), 0.10, 0.010);
    g.bar(up + v3(0.32, 0.0, 0.0), v3(c.x - 0.02, c.y + 0.14, c.z), 0.010, 0.010, 6);
    g.bar(v3(c.x - 0.02, c.y + 0.14, c.z), v3(c.x - 0.02, 0.26, c.z - 0.25), 0.010, 0.010, 6);
    let k = seen(w, area, "fire cord", Iso::ID, g.mesh, Motion::Here, Drive::While("", "train:doors"), 1.0, Noise::None);
    w.parts[k].flies = true;
    b.solid("candle stand", Support::Rests, |g| {
        g.mat(Mat::Iron, BLACK);
        g.at(v3(c.x, 0.0, c.z), |g| g.lathe(&[v2(0.20, -0.02), v2(0.18, 0.03), v2(0.03, 0.08), v2(0.022, 0.60), v2(0.045, 0.64), v2(0.022, 0.68), v2(0.020, 1.06), v2(0.085, 1.10), v2(0.085, 1.12), v2(0.0, 1.12)], 16));
        g.mat(Mat::Wax, [0.90, 0.86, 0.74]);
        g.at(v3(c.x, 1.115, c.z), |g| g.lathe(&[v2(0.0, 0.0), v2(0.032, 0.0), v2(0.029, 0.14), v2(0.022, 0.15), v2(0.0, 0.145)], 14));
        // A weight on the end of the cord, and the ring it goes through.
        g.mat(Mat::Iron, [0.20, 0.19, 0.19]);
        g.at(v3(c.x - 0.02, 0.0, c.z - 0.25), |g| g.lathe(&[v2(0.0, 0.0), v2(0.11, 0.0), v2(0.12, 0.03), v2(0.12, 0.19), v2(0.05, 0.24), v2(0.0, 0.25)], 16));
        g.bar(v3(c.x + 0.32, 2.02, c.z), v3(c.x + 0.32, 2.02, MID - WIDE), 0.014, 0.014, 7);
        g.bar(v3(YARD.1 + 0.01, 2.02, MID - 1.5), v3(YARD.1 - 0.06, 2.02, MID - 1.5), 0.016, 0.016, 7);
    });
    w.wicks.push(WickDef { part: None, id: "fire-candle".into(), area, pos: CANDLE, body: None, fuel: Fuel::Candle, lit: false, shadow: false, mesh: None });
    w.rules.push(Rule { flag: "train:doors", when: vec![When::Lit("fire-candle")], text: "The cord goes through, the weight comes down, and the doors open by themselves, as promised.", keeps: true });
    notice(b, "train-fire", "Read the notice", "train-fire", Iso::yaw(v3(CANDLE.x - 1.25, 0.0, MID - 2.55), 0.1));
}

fn part_of(w: &mut World, area: usize, id: &'static str, at: Vec3, mesh: Mesh, motion: Motion, flag: &'static str) {
    crate::places::vestibule::part(w, id, area, Iso::new(at, Quat::IDENTITY), mesh, motion, Drive::Flag(flag), 0.9, Noise::Wood);
}

/// The worst thing in it, kept for the end.
fn last(b: &mut AreaBuilder) {
    // Eyes, in pairs, at no particular height.
    b.solid("eyes", Support::Fixed, |g| {
        let mut r = Rng::new(7631);
        for k in 0..16 {
            let s = 39.5 + 0.62 * k as f32;
            let side = if k % 3 == 1 { -1.0f32 } else { 1.0 };
            let (y, e) = (r.range(0.35, 2.5), r.range(0.03, 0.055));
            g.mat(Mat::Glow, [[1.3, 1.0, 0.20], [0.35, 1.2, 0.40], [1.4, 0.35, 0.12]][k % 3]);
            for t in [-1.0f32, 1.0] {
                let p = by(s + t * e * 1.5, side * (HALF - 0.004), y);
                g.with(Affine3A::from_scale_rotation_translation(Vec3::splat(e), Quat::IDENTITY, p), |g| ball(g, 9));
            }
        }
    });
    glow(b, by(40.0, 0.0, 2.4), v3(0.25, 0.30, 0.60) * 1.5, 8.0);
    glow(b, by(45.5, 0.0, 2.4), v3(0.25, 0.30, 0.60) * 1.3, 8.0);
    // A gentleman in a very good coat, with his arms out, and a hole where his
    // face should go, for having one's likeness taken.
    let p = facing(52.2, -1.25, 0.0, 0.55);
    b.solid("the gentleman", Support::Rests, |g| g.place(p.p, p.q, |g| {
        let coat: Tint = [0.055, 0.060, 0.11];
        let half = [(0.0f32, -0.02f32), (0.26, -0.02), (0.30, 0.55), (0.24, 1.02), (0.30, 1.28), (0.62, 1.16), (0.84, 1.30), (0.80, 1.44), (0.60, 1.38), (0.28, 1.56), (0.09, 1.60)];
        let mut o: Vec<Vec2> = half.iter().map(|(x, y)| v2(*x, *y)).collect();
        o.extend(half.iter().rev().take(10).map(|(x, y)| v2(-x, *y)));
        flat(g, &o, coat, 0.0);
        // The head is a ring.
        let n = 28;
        let ring = |i: usize, r: Vec2, z: f32| { let t = TAU * i as f32 / n as f32; v3(r.x * t.cos(), 1.78 + r.y * t.sin(), z + 0.004) };
        let (r0, r1) = (v2(0.125, 0.165), v2(0.185, 0.225));
        for i in 0..n {
            let high = ring(i, r1, 0.0).y > 1.80;
            g.mat(Mat::Wax, if high { [0.10, 0.07, 0.05] } else { [0.72, 0.56, 0.46] });
            g.quad(ring(i, r0, 0.0), ring(i, r1, 0.0), ring(i + 1, r1, 0.0), ring(i + 1, r0, 0.0));
            g.quad(ring(i + 1, r0, -0.018), ring(i + 1, r1, -0.018), ring(i, r1, -0.018), ring(i, r0, -0.018));
            g.mat(Mat::Wood, [0.50, 0.40, 0.28]);
            g.quad(ring(i, r1, -0.018), ring(i + 1, r1, -0.018), ring(i + 1, r1, 0.0), ring(i, r1, 0.0));
            g.quad(ring(i, r0, 0.0), ring(i + 1, r0, 0.0), ring(i + 1, r0, -0.018), ring(i, r0, -0.018));
        }
        // Gilt down the front, a white stock, a ring on every finger.
        g.mat(Mat::Wax, [0.88, 0.86, 0.80]);
        spot(g, v2(0.0, 1.50), v2(0.075, 0.10));
        g.mat(Mat::Wax, [0.80, 0.56, 0.18]);
        for k in 0..7 {
            for s in [-1.0f32, 1.0] {
                spot(g, v2(s * 0.075, 1.30 - 0.14 * k as f32), v2(0.020, 0.020));
            }
        }
        for s in [-1.0f32, 1.0] {
            g.mat(Mat::Wax, [0.72, 0.56, 0.46]);
            spot(g, v2(s * 0.86, 1.39), v2(0.085, 0.075));
            g.mat(Mat::Wax, [0.80, 0.56, 0.18]);
            for k in 0..4 {
                spot(g, v2(s * (0.90 + 0.01 * k as f32), 1.34 + 0.032 * k as f32), v2(0.014, 0.011));
            }
        }
        g.mat(Mat::Wood, [0.50, 0.40, 0.28]);
        g.bar(v3(0.0, 1.0, -0.02), v3(0.0, 0.02, -0.55), 0.022, 0.022, 7);
        g.bevel(v3(-0.5, -0.02, -0.60), v3(0.5, 0.04, 0.10), 0.01);
    }));
    glow(b, by(50.6, -0.3, 0.4), v3(0.95, 0.80, 0.55) * 2.6, 6.0);
    b.interact(Interact::new("gentleman", "Look at the gentleman", Verb::Listen(&[
        "A gentleman in a very good coat, sawn out of board, with his arms wide. There is a hole where his face should be, for you to put yours in.",
        "On the back, in chalk: \"He came round twice. Said it was not frightening enough. Said to take the face out and let them see who it was.\"",
    ]), p.point(v3(0.0, 1.5, 0.05)), 0.62, 3.0));
    glow(b, by(end() - 1.6, 0.0, 2.2), v3(1.0, 0.72, 0.42) * 1.8, 5.0);
}
