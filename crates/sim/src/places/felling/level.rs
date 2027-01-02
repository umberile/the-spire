//! The old level: in at the top of the hill and out at the bottom of it. It
//! is under the Bald Crown, and as dark as you would think.

use super::kit::*;
use crate::geo::*;
use crate::level::*;
use crate::places::gothic::shade;
use crate::places::lodging::fittings::{rose, slate};
use crate::rng::Rng;
use crate::world::World;
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// The shaft: how wide, where it begins and ends, and how far down.
const HALF: f32 = 2.0;
pub const NEAR: f32 = -15.0;
pub const FAR: f32 = -19.0;
pub const DOWN: f32 = -17.0;
pub const WIDE: f32 = 2.3;
pub const HIGH: f32 = 2.45;
pub const OUT: f32 = 6.0;
/// The plug: how high it has got to.
pub const PLUG: f32 = -7.0;
pub const PLATE: Vec3 = Vec3::new(0.0, 1.35, FAR);
/// Where the roof is coming in.
pub const FALL: f32 = -5.0;

pub fn build(w: &mut World) -> usize {
    let area = w.areas.len();
    w.areas.push(Area { name: "the-level", ..Default::default() });
    let mut b = AreaBuilder::new("the-level", "The Old Level");
    b.a.env = Env {
        ambient_up: v3(0.034, 0.035, 0.042),
        ambient_down: v3(0.024, 0.020, 0.018),
        mist: v3(0.10, 0.075, 0.05),
        mist_density: 0.010,
        exposure: 1.9,
        echo: 0.75,
        motes: 0.0,
        ..Default::default()
    };
    b.a.spawn = Iso::yaw(v3(0.0, 0.02, -2.0), 0.0);
    b.a.floor = -40.0;
    b.a.deep = -22.0;
    b.a.turned = "It is a good deal quicker down than it is meant to be.";
    let gap = |y: f32| Hole { x: 0.0, w: WIDE, sill: y, spring: y + HIGH, rise: 0.0 };
    b.solid("the upper level", Support::Shell, |g| drive(g, 0.0, 0.0, -0.15, NEAR + 0.3, WIDE, HIGH, 310));
    b.solid("the lower level", Support::Shell, |g| drive(g, 0.0, DOWN, OUT - 0.15, FALL + 1.9, WIDE, HIGH, 320));
    b.solid("the lower level, beyond", Support::Shell, |g| drive(g, 0.0, DOWN, FALL - 1.9, NEAR + 0.3, WIDE, HIGH, 321));
    // Where the roof is coming in, it is a good deal higher than it was.
    b.solid("the hole in the roof", Support::Shell, |g| {
        let (z0, z1) = (FALL + 1.9, FALL - 1.9);
        let (half, y) = (WIDE * 0.5, DOWN);
        g.mat(Mat::Cliff, [0.60, 0.58, 0.56]);
        let top = |t: f32| y + HIGH + 2.3 * (t * PI).sin().max(0.0).powf(0.6);
        let n = 12;
        for i in 0..n {
            let (a, c) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            let (za, zc) = (z0 + (z1 - z0) * a, z0 + (z1 - z0) * c);
            g.quad(v3(-half, y, za), v3(-half, y, zc), v3(-half, top(c), zc), v3(-half, top(a), za));
            g.quad(v3(half, y, zc), v3(half, y, za), v3(half, top(a), za), v3(half, top(c), zc));
            g.quad(v3(-half, top(a), za), v3(-half, top(c), zc), v3(half, top(c), zc), v3(half, top(a), za));
        }
        g.mat(Mat::Ground, [0.0, 0.75, 0.0]);
        g.quad(v3(-half, y, z0), v3(half, y, z0), v3(half, y, z1), v3(-half, y, z1));
    });
    let ends = |g: &mut Geo, y: f32, z: f32| g.at(v3(0.0, y, z), |g| {
        g.mat(Mat::Wood, shade(OLD, 0.62));
        g.wall(-1.5, 1.5, -0.3, 2.75, 0.30, &[super::crown::ADIT]);
    });
    b.solid("the ends", Support::Shell, |g| {
        ends(g, 0.0, 0.0);
        ends(g, DOWN, OUT);
    });
    b.solid("the shaft", Support::Shell, |g| {
        g.mat(Mat::Cliff, [0.56, 0.54, 0.53]);
        // Cut square, by people who were paid by the yard.
        g.at(v3(0.0, 0.0, NEAR + 0.15), |g| {
            g.front(-HALF - 0.3, HALF + 0.3, -24.0, 4.2, 0.30, &[gap(0.0), gap(DOWN)]);
        });
        g.boxy(v3(-HALF - 0.3, -24.0, FAR - 0.3), v3(HALF + 0.3, 4.2, FAR));
        for s in [-1.0f32, 1.0] {
            let (a, c) = (s * HALF, s * (HALF + 0.3));
            g.boxy(v3(a.min(c), -24.0, FAR), v3(a.max(c), 4.2, NEAR));
        }
        g.boxy(v3(-HALF, 4.2, FAR - 0.3), v3(HALF, 4.5, NEAR + 0.3));
        g.boxy(v3(-HALF, -24.3, FAR), v3(HALF, -24.0, NEAR));
    });
    b.solid("shaft timbers", Support::Fixed, |g| {
        for y in [-3.4f32, -10.6, -14.4] {
            for s in [-1.0f32, 1.0] {
                g.mat(Mat::Wood, shade(OLD, 0.6));
                g.bevel(v3(s * (HALF - 0.09) - 0.09, y - 0.1, FAR), v3(s * (HALF - 0.09) + 0.09, y + 0.1, NEAR), 0.012);
            }
        }
    });
    b.solid("props", Support::Fixed, |g| {
        for (i, z) in [-2.2f32, -5.2, -8.2, -11.2].into_iter().enumerate() {
            prop(g, 0.0, 0.0, z, WIDE, HIGH, 2600 + i as u64);
        }
        for (i, z) in [3.6f32, 0.6, -2.4, -8.6, -12.4].into_iter().enumerate() {
            prop(g, 0.0, DOWN, z, WIDE, HIGH, 2610 + i as u64);
        }
    });
    for (p, k) in [(v3(-1.05, 1.75, -3.0), 1.5f32), (v3(1.05, 1.75, -9.2), 1.5), (v3(-1.05, 1.75, -13.6), 1.7), (v3(1.05, DOWN + 1.75, -11.4), 1.5), (v3(-1.05, DOWN + 1.75, -8.0), 1.6), (v3(1.05, DOWN + 1.75, -0.6), 1.5), (v3(-1.05, DOWN + 1.75, 3.8), 1.4)] {
        lamp(&mut b, p, Vec3::X * -p.x.signum(), k * 2.4);
    }
    lamp(&mut b, v3(-HALF + 0.02, 1.9, -17.0), Vec3::X, 6.0);
    lamp(&mut b, v3(HALF - 0.02, -13.4, -17.0), Vec3::NEG_X, 6.0);
    b.portal("up", Iso::yaw(Vec3::ZERO, PI), super::crown::ADIT);
    b.opening("up", &[v3(0.0, 0.0, -1.8), v3(0.0, 0.0, -0.5)]);
    b.portal("on", Iso::yaw(v3(0.0, DOWN, OUT), PI), super::crown::ADIT);
    b.opening("on", &[v3(0.0, DOWN, OUT - 1.8), v3(0.0, DOWN, OUT - 0.5)]);

    plug(w, &mut b, area);
    fall(w, &mut b, area);
    about(&mut b);
    b.a.triggers.push(Trigger { id: "level-in", center: v3(0.0, 1.0, -2.5), half: v3(1.1, 1.2, 1.0), text: "", checkpoint: true });
    b.a.triggers.push(Trigger { id: "level-down", center: v3(0.0, DOWN + 1.0, -13.0), half: v3(1.1, 1.2, 1.0), text: "", checkpoint: true });
    b.opening("upper level", &[v3(0.0, 0.0, -3.0), v3(0.0, 0.0, -13.6)]);
    b.opening("lower level", &[v3(0.0, DOWN, -14.0), v3(0.0, DOWN, -9.0)]);
    w.areas[area] = b.finish();
    w.areas[area].name = "the-level";
    area
}

/// It had been let go of at the top, and was going to be the bottom.
fn plug(w: &mut World, b: &mut AreaBuilder, area: usize) {
    b.solid("plumb plate", Support::Fixed, |g| g.at(PLATE - Vec3::Z * 0.012, |g| {
        slate(g, 0.62);
        rose(g, 0.62);
    }));
    b.a.pieces.last_mut().unwrap().plumb = true;
    w.roses.push(Rose { area, part: None, pose: Iso::new(PLATE + Vec3::Z * 0.030, Quat::IDENTITY), r: 0.62 });
    let wide = HALF - 0.05;
    let mut g = Geo::default();
    g.mat(Mat::Ashlar, [0.60, 0.58, 0.55]);
    g.bevel(v3(-wide, -1.3, -wide), v3(wide, 0.0, wide), 0.05);
    g.mat(Mat::Iron, BLACK);
    for s in [-1.0f32, 1.0] {
        g.bevel(v3(s * 1.3 - 0.06, -1.32, -wide - 0.004), v3(s * 1.3 + 0.06, 0.012, wide + 0.004), 0.004);
    }
    // The ring it was let down by, and the end of a chain that is not any more.
    let ring: Vec<Vec3> = (0..16).map(|i| { let a = TAU * i as f32 / 16.0; v3(0.16 * a.cos(), 0.15 + 0.16 * a.sin(), 0.0) }).collect();
    g.sweep(&ngon(7, 0.025, 0.0), &ring, Vec3::Z, true, false);
    let k = both(w, area, "the plug", Iso::new(v3(0.0, PLUG, (NEAR + FAR) * 0.5), Quat::IDENTITY), g.mesh, boxes(&[(v3(-wide, -1.3, -wide), v3(wide, 0.0, wide))]), Motion::Climb { by: Vec3::Y * (DOWN - PLUG), soft: 0.15 }, Drive::Flag("plug"), 0.95, Noise::Stone);
    w.stopped.push(Stopped {
        parts: vec![k],
        flag: "plug",
        words: ["Let it fall", "Send it back up"],
        bears: "It knows that you are there. It would have you off against the side of the shaft before you had gone a yard. Not with you on it.",
        behind: vec![(v3(-2.0, DOWN - 1.0, FAR), v3(2.0, DOWN + 2.0, NEAR))],
        under: vec![(v3(-2.0, DOWN - 8.0, FAR), v3(2.0, PLUG - 1.0, NEAR))],
        mind: "You are standing where it goes.",
        ..Default::default()
    });
}

/// The roof, on its way to being the floor.
fn fall(w: &mut World, b: &mut AreaBuilder, area: usize) {
    const IDS: [&str; 14] = ["fall-0", "fall-1", "fall-2", "fall-3", "fall-4", "fall-5", "fall-6", "fall-7", "fall-8", "fall-9", "fall-10", "fall-11", "fall-12", "fall-13"];
    let mut r = Rng::new(2620);
    let mut parts = vec![];
    for (i, id) in IDS.into_iter().enumerate() {
        // Four high and three across; and two over, for luck.
        let (col, row) = (i % 3, i / 3);
        let from = v3((col as f32 - 1.0) * 0.72 + r.s() * 0.05, DOWN + 0.42 + 0.62 * row as f32 + r.s() * 0.04, FALL + r.s() * 0.40);
        let [big, deep] = [r.range(0.78, 0.94), r.range(0.7, 0.95)];
        let h = r.range(0.26, 0.38);
        let to = v3((col as f32 - 1.0) * 0.70 + r.s() * 0.06, DOWN + h + [0.0, 0.0, 0.0, 0.16, 0.16][row], FALL + [-1.35f32, 1.35, -0.45, 0.45, 0.0][row] + r.s() * 0.06);
        let [mesh, hull] = flagstone(big, deep, h, 2630 + i as u64);
        let mut mesh = mesh;
        mesh.verts.iter_mut().for_each(|v| (0..3).for_each(|c| v.color[c] = (v.color[c] as f32 * 0.72) as u8));
        parts.push(both(w, area, id, Iso::new(from, Quat::IDENTITY), mesh, hull, Motion::Climb { by: to - from, soft: 0.2 }, Drive::Flag("roof"), 2.0 + 0.15 * (i % 4) as f32, Noise::Stone));
    }
    // Nobody squeezes between them.
    parts.push(felt(w, area, "fall stop", Iso::new(v3(0.0, DOWN, FALL), Quat::IDENTITY), boxes(&[(v3(-1.14, 0.0, -0.25), v3(1.14, 3.4, 0.25))]), Motion::Here, Drive::While("", "roof"), 1.0));
    parts.rotate_right(1);
    let mut g = Geo::default();
    for _ in 0..70 {
        let p = v3(r.s() * 1.05, r.range(0.2, 4.0), r.s() * 1.2);
        g.mat(Mat::Rock, [0.45, 0.43, 0.41]);
        g.place(p, Quat::from_axis_angle(super::wood::about(&mut r), r.f() * 3.0), |g| { let k = r.range(0.012, 0.055); g.boxy(Vec3::splat(-k), v3(k, k * 0.7, k * 1.2)) });
    }
    seen(w, area, "fall grit", Iso::new(v3(0.0, DOWN, FALL), Quat::IDENTITY), g.mesh, Motion::Slide(Vec3::Y * -4.2), Drive::Flag("roof"), 2.2, Noise::None);
    w.stopped.push(Stopped {
        parts,
        flag: "roof",
        words: ["Let it come in", "Send it back up"],
        under: vec![(v3(-1.3, DOWN - 0.5, FALL - 1.6), v3(1.3, DOWN + 2.6, FALL + 1.6))],
        behind: vec![(v3(-1.3, DOWN - 0.5, FALL - 1.9), v3(1.3, DOWN + 2.6, FALL + 1.9))],
        mind: "It is the roof. Stand somewhere else.",
        ..Default::default()
    });
    let _ = b;
}

fn about(b: &mut AreaBuilder) {
    paper(b, "level-orders", "Read the paper", "level-orders", Iso::new(v3(1.085, 1.50, -4.1), Quat::from_rotation_y(-PI * 0.5)), glam::Vec2::new(0.26, 0.34));
    paper(b, "level-roof", "Read the paper", "level-roof", Iso::new(v3(-1.085, DOWN + 1.50, -10.6), Quat::from_rotation_y(PI * 0.5)), glam::Vec2::new(0.26, 0.34));
    b.solid("boards", Support::Fixed, |g| {
        for (x, y, z) in [(1.105f32, 1.50f32, -4.1f32), (-1.105, DOWN + 1.50, -10.6)] {
            g.mat(Mat::Wood, shade(OLD, 0.9));
            g.bevel(v3(x.min(x + 0.3 * x.signum()), y - 0.24, z - 0.20), v3(x.max(x + 0.3 * x.signum()), y + 0.24, z + 0.20), 0.006);
        }
    });
    // Seven hooks, at the height of anybody else's knee.
    b.solid("seven hooks", Support::Fixed, |g| {
        g.mat(Mat::Wood, shade(OLD, 0.9));
        g.bevel(v3(-1.40, 0.66, -7.9), v3(-1.09, 0.76, -5.7), 0.008);
        for i in 0..7 {
            let p = v3(-1.10, 0.71, -7.65 + 0.28 * i as f32);
            g.mat(Mat::Iron, BLACK);
            g.bar(p, p + v3(0.07, 0.0, 0.0), 0.007, 0.007, 6);
            g.bar(p + v3(0.07, 0.0, 0.0), p + v3(0.085, 0.035, 0.0), 0.007, 0.005, 6);
            if i != 3 {
                // Six of them have a cap on.
                g.mat(Mat::Cloth, [[0.46, 0.12, 0.10], [0.16, 0.26, 0.14], [0.18, 0.22, 0.36]][i % 3]);
                let cap: Vec<Vec3> = (0..=8).map(|k| { let t = k as f32 / 8.0; p + v3(0.085 + 0.02 * (t * 3.0).sin(), 0.03 - 0.30 * t, 0.02 * (t * 5.0 + i as f32).sin()) }).collect();
                g.loft(9, Vec3::Z, false, true, 9, |k| cap[k], |k, j| glam::Vec2::from_angle(TAU * j as f32 / 9.0) * (0.018 + 0.050 * (k as f32 / 8.0).powf(0.8)));
            }
        }
    });
    b.interact(Interact::new("hooks", "Look at the hooks", Verb::Listen(&[
        "Seven hooks in a row, all of them about as high as your knee. There is a cap on every one but the middle one.",
        "Somebody has gone home ahead of the others. To see to the visitor, perhaps.",
    ]), v3(-1.02, 0.62, -6.8), 0.55, 2.6));
}
