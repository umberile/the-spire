//! The bonded store. Upstairs, what he brought home and never unpacked;
//! downstairs, the harbour's own bell, for its safety.
//!
//! In here the front of the building is z = 0 and the street is towards +z.

use super::bell;
use super::fittings::{self, bale, roped, sack};
use super::people::hanger;
use super::street::{self, WALL};
use super::town::*;
use crate::geo::*;
use crate::level::*;
use crate::places::figures::ball;
use crate::places::gothic::{shade, Tint};
use crate::places::lodging::fittings::{boards, boots};
use crate::places::props::{self, BRASS};
use crate::places::vestibule::part;
use crate::rng::{noise3, Rng};
use crate::sdf::{ellipsoid, sculpt_into, smin};
use crate::watch::VOICE;
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const X: f32 = 7.06;
const BACK: f32 = -11.6;
const FRONT: f32 = -WALL;
/// The upper floor, the one under it, and the rafters.
pub const LOFT: f32 = 4.4;
const CEIL: f32 = 4.1;
const TOP: f32 = 8.0;
/// Where the stair comes up.
const STAIR: (f32, f32, f32) = (5.55, -10.35, -4.05);
pub const CAGE: Vec3 = Vec3::new(-3.9, 0.0, -8.0);
const RISE: f32 = 2.15;
pub const BOX: Vec3 = Vec3::new(-6.42, 2.55, -5.6);
/// How big the tide bell is, and how far down from its hook its middle comes.
pub const BELL_R: f32 = 0.36;
pub const BELL_HANG: f32 = 0.10 + 0.24;

const PLASTER: Tint = [0.62, 0.60, 0.53];

/// The windows on the street, as they come out in here. The street's front is
/// a step lower than the floor.
const WINDOWS: [(f32, f32, f32); 6] = [(-5.6, 1.15, 2.25), (0.9, 1.15, 2.25), (6.0, 1.15, 2.25), (1.4, 4.85, 6.05), (3.7, 4.85, 6.05), (6.0, 4.85, 6.05)];

/// The harbour's bell as a loose thing: its middle at the origin.
pub fn tide_bell() -> Mesh {
    let mut g = Geo::default();
    g.at(Vec3::Y * 0.24, |g| bell::bell(g, BELL_R, bell::METAL));
    g.mesh
}

pub fn build(w: &mut World) -> AreaBuilder {
    let area = 1;
    let mut b = AreaBuilder::new("bonded-store", "The Bonded Store");
    b.a.env = Env { echo: 0.25, exposure: 1.9, ambient_up: v3(0.030, 0.040, 0.042), ambient_down: v3(0.014, 0.018, 0.018), motes: 0.8, ..Default::default() };
    b.a.probes = Some((v3(-X, 0.0, BACK), v3(X, TOP, FRONT), 1.5));
    let t = WALL * 0.5;
    b.solid("walls", Support::Shell, |g| {
        g.mat(Mat::Plaster, PLASTER);
        let (door, loft) = (street::STORE_DOOR, street::STORE_LOFT);
        let mut holes = vec![Hole { sill: -0.04, ..door }, loft];
        holes.extend(WINDOWS.map(window));
        g.at(v3(0.0, 0.0, FRONT + t * 0.5), |g| g.front(-X - t, X + t, -t, TOP + t, t, &holes));
        g.boxy(v3(-X - t, -t, BACK - t), v3(X + t, TOP + t, BACK));
        for s in [-1.0f32, 1.0] {
            g.boxy(v3((s * X).min(s * (X + t)), -t, BACK), v3((s * X).max(s * (X + t)), TOP + t, FRONT));
        }
        g.mat(Mat::Ashlar, [0.40, 0.41, 0.38]);
        g.boxy(v3(-X, -t, BACK), v3(X, 0.0, FRONT + t));
        g.mat(Mat::Wood, [0.34, 0.29, 0.23]);
        g.boxy(v3(-X, TOP, BACK), v3(X, TOP + t, FRONT));
    });
    // The street's daylight, such as it is, through salt and iron.
    b.solid("barred windows", Support::Fixed, |g| {
        for k in WINDOWS {
            let o = window(k);
            g.place(v3(o.x, 0.0, FRONT), Quat::from_rotation_y(PI), |g| fittings::sea_window(g, o, 0.13, (3, 4), 1.0, [0.30, 0.31, 0.28], if k.1 < LOFT { 5 } else { 0 }));
        }
    });
    for (x, sill, spring) in WINDOWS {
        let deep = if sill < LOFT { 1.0 } else { 0.8 };
        b.a.lights.push(Light { pos: v3(x, (sill + spring) * 0.5 + 0.25, FRONT - deep), color: v3(0.42, 0.78, 0.84) * 0.75, radius: 5.0, shadow: false, flicker: 0.0 });
    }
    let (sx, sz0, sz1) = STAIR;
    b.solid("upper floor", Support::Fixed, |g| {
        g.mat(Mat::Wood, [0.36, 0.30, 0.23]);
        g.boxy(v3(-X, CEIL, BACK), v3(sx, LOFT - 0.012, FRONT));
        g.boxy(v3(sx, CEIL, BACK), v3(X, LOFT - 0.012, sz0));
        g.boxy(v3(sx, CEIL, sz1), v3(X, LOFT - 0.012, FRONT));
        for (lo, hi) in [(v2(-X, BACK), v2(sx, FRONT)), (v2(sx, BACK), v2(X, sz0)), (v2(sx, sz1), v2(X, FRONT))] {
            boards(g, lo, hi, LOFT, [0.46, 0.38, 0.28]);
        }
        g.mat(Mat::Wood, [0.46, 0.38, 0.28]);
        g.quad(v3(sx, LOFT - 0.012, sz0), v3(sx, LOFT - 0.012, sz1), v3(sx, LOFT, sz1), v3(sx, LOFT, sz0));
        // Into the doorway, as far as the middle of the wall.
        let o = street::STORE_LOFT;
        g.quad(v3(o.x - o.w * 0.5, LOFT + 0.001, FRONT + t), v3(o.x + o.w * 0.5, LOFT + 0.001, FRONT + t), v3(o.x + o.w * 0.5, LOFT + 0.001, FRONT - 0.01), v3(o.x - o.w * 0.5, LOFT + 0.001, FRONT - 0.01));
    });
    b.solid("beams", Support::Fixed, |g| {
        g.mat(Mat::Wood, TIMBER);
        for z in [-2.6f32, -5.0, -10.0] {
            g.bevel(v3(-X - 0.02, CEIL - 0.24, z - 0.12), v3(sx - 0.02, CEIL + 0.01, z + 0.12), 0.015);
            g.bevel(v3(-X - 0.02, TOP - 0.24, z - 0.12), v3(X + 0.02, TOP + 0.01, z + 0.12), 0.015);
        }
        for (x, z) in [(0.8f32, -5.0f32), (0.8, -10.0)] {
            g.bevel(v3(x - 0.12, -0.02, z - 0.12), v3(x + 0.12, CEIL - 0.23, z + 0.12), 0.02);
            g.bevel(v3(x - 0.12, LOFT - 0.03, z - 0.12), v3(x + 0.12, TOP - 0.23, z + 0.12), 0.02);
        }
        // Half-posts where the ends come in, each with a knee. Not where a
        // stair or a wardrobe has the place.
        for (x, s, z, up) in [(-X, 1.0f32, -2.6f32, false), (-X, 1.0, -5.0, false), (-X, 1.0, -10.0, false), (5.41, -1.0, -2.6, false), (5.41, -1.0, -5.0, false), (-X, 1.0, -2.6, true), (-X, 1.0, -10.0, true), (X, -1.0, -2.6, true)] {
            let (y0, y1) = if up { (LOFT - 0.03, TOP - 0.23) } else { (-0.02, CEIL - 0.23) };
            let deep = if x > 5.0 && !up { 0.24 } else { 0.14 };
            let (a, c) = if s > 0.0 { (x - 0.02, x + deep) } else { (x - deep + 0.12 * (!up) as u8 as f32, x + 0.12 * (!up) as u8 as f32 + 0.02 * up as u8 as f32) };
            g.bevel(v3(a, y0, z - 0.10), v3(c, y1, z + 0.10), 0.015);
            let foot = if s > 0.0 { c } else { a };
            g.sweep(&[v2(-0.055, -0.05), v2(0.055, -0.05), v2(0.055, 0.05), v2(-0.055, 0.05)], &[v3(foot - s * 0.03, y1 - 0.62, z), v3(foot + s * 0.62, y1 + 0.03, z)], Vec3::Z, false, true);
        }
    });
    b.solid("stair", Support::Rests, |g| {
        let n = 23;
        let run = (sz1 - sz0) / n as f32;
        for k in 0..n {
            let (y, z) = (LOFT * (k + 1) as f32 / (n + 1) as f32, sz0 + run * k as f32);
            g.mat(Mat::Wood, shade([0.44, 0.36, 0.27], 0.90 + 0.06 * (k % 3) as f32));
            g.bevel(v3(sx + 0.07, y - 0.045, z - 0.02), v3(X - 0.07, y, z + run + 0.02), 0.008);
            g.boxy(v3(sx + 0.08, y - LOFT / (n + 1) as f32, z + 0.004), v3(X - 0.08, y - 0.04, z + 0.024));
        }
        g.mat(Mat::Wood, TIMBER);
        for x in [sx + 0.035, X - 0.035] {
            // Strings.
            let (a, c) = (v3(x, 0.10, sz0 - 0.10), v3(x, LOFT - 0.12, sz1 + 0.02));
            g.sweep(&[v2(-0.035, -0.16), v2(0.035, -0.16), v2(0.035, 0.16), v2(-0.035, 0.16)], &[a, c], Vec3::Y, false, true);
        }
        // A rail round the hole.
        for (a, c) in [(v3(sx - 0.06, LOFT, sz1), v3(sx - 0.06, LOFT, sz0 - 0.06)), (v3(sx - 0.06, LOFT, sz0 - 0.06), v3(X - 0.02, LOFT, sz0 - 0.06))] {
            let n = (a.distance(c) / 1.1).ceil() as usize;
            for k in 0..=n {
                let p = a.lerp(c, k as f32 / n as f32);
                g.bar(p - Vec3::Y * 0.02, p + Vec3::Y * 1.0, 0.035, 0.032, 8);
            }
            for y in [0.52f32, 1.0] {
                g.bar(a + Vec3::Y * y, c + Vec3::Y * y, 0.030, 0.030, 8);
            }
        }
    });
    let o = street::STORE_DOOR;
    let back = |o: Hole| Iso::yaw(v3(o.x, o.sill, FRONT + t), PI);
    let hole = |o: Hole| Hole { x: 0.0, sill: 0.0, spring: o.spring - o.sill, ..o };
    b.portal("street", back(o), hole(o));
    b.door("store-leaf");
    b.portal("loading door", back(street::STORE_LOFT), hole(street::STORE_LOFT));

    // The street door from inside, and the bar across it.
    let leaf = street::leaf(o.w, o.spring - 0.01, [0.16, 0.20, 0.19], 3);
    part(w, "store-leaf", area, Iso::new(v3(o.x - o.w * 0.5, 0.0, FRONT + 0.05), Quat::IDENTITY), leaf, Motion::Turn { axis: Vec3::Y, angle: 1.72 }, Drive::Flag("store-swing"), 0.5, Noise::Wood);
    w.rules.push(Rule { flag: "store-swing", when: vec![When::Since("store-open", 0.7)], text: "", keeps: true });
    let mut g = Geo::default();
    g.mat(Mat::Wood, TIMBER);
    g.bevel(v3(-1.05, -0.08, -0.06), v3(1.05, 0.08, 0.06), 0.012);
    g.mat(Mat::Iron, IRON);
    for s in [-0.45f32, 0.45] {
        g.boxy(v3(s - 0.03, -0.084, -0.064), v3(s + 0.03, 0.084, 0.064));
    }
    part(w, "store-bar", area, Iso::new(v3(o.x, 1.16, FRONT - 0.115), Quat::IDENTITY), g.mesh, Motion::Slide(v3(1.75, 0.0, -0.03)), Drive::Flag("store-open"), 1.6, Noise::Wood);
    b.solid("bar brackets", Support::Fixed, |g| {
        g.mat(Mat::Iron, IRON);
        for s in [-0.93f32, 0.93] {
            let x = o.x + s;
            g.boxy(v3(x - 0.03, 1.02, FRONT - 0.19), v3(x + 0.03, 1.072, FRONT + 0.001));
            g.boxy(v3(x - 0.03, 1.02, FRONT - 0.215), v3(x + 0.03, 1.27, FRONT - 0.185));
        }
    });
    b.interact(Interact::new("store-bar", "Lift the bar", Verb::Set("store-open"), v3(o.x, 1.16, FRONT - 0.12), 0.50, 2.3).facing(Vec3::NEG_Z).until("store-open"));
    b.opening("to the street door", &[v3(1.6, 0.0, -3.4), v3(o.x, 0.0, -2.4), v3(o.x, 0.0, -0.9)]);
    b.opening("down the stair", &[v3(6.3, LOFT, -2.6), v3(6.3, LOFT, -3.7)]);

    bell_cage(w, &mut b, area);
    downstairs(w, &mut b, area);
    upstairs(w, &mut b, area);
    b.a.zones.push(Zone { name: "store hush", center: v3(0.0, TOP * 0.5, (BACK + FRONT) * 0.5), half: v3(X + 0.3, TOP * 0.5 + 0.5, (FRONT - BACK) * 0.5 + 0.4), yaw: 0.0, sky: 1.0, echo: 0.25, fill: Vec3::ZERO, soft: 1.0, hush: 1.0 });
    b.a.triggers.push(Trigger { id: "store-loft", center: v3(0.0, LOFT + 1.4, -6.0), half: v3(6.9, 1.6, 5.5), text: "It smells of camphor, and wet dog, and four or five kinds of weather. Nothing up here has a label. He knew what it all was.", checkpoint: true });
    b.a.spawn = Iso::new(v3(0.0, LOFT, -3.0), Quat::IDENTITY);
    b.a.floor = -20.0;
    b
}

fn window((x, sill, spring): (f32, f32, f32)) -> Hole {
    Hole { x, w: 1.0, sill, spring, rise: 0.4 }
}

/// The bell in its cage, the weight that would lift it, and the box somebody
/// put round the one thing holding the weight.
fn bell_cage(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let (h, r) = (1.35f32, 0.62f32);
    b.solid("bell pallet", Support::Rests, |g| g.at(CAGE, |g| {
        g.mat(Mat::Wood, [0.40, 0.33, 0.24]);
        for k in 0..5 {
            let x = -0.70 + 0.30 * k as f32;
            g.bevel(v3(x, 0.07, -0.72), v3(x + 0.26, 0.11, 0.72), 0.006);
        }
        for z in [-0.6f32, 0.0, 0.6] {
            g.boxy(v3(-0.70, -0.01, z - 0.05), v3(0.76, 0.075, z + 0.05));
        }
    }));
    let mut g = Geo::default();
    g.mat(Mat::Iron, IRON);
    for y in [0.02f32, 0.66, h] {
        for k in 0..4 {
            let q = Quat::from_rotation_y(FRAC_PI_2 * k as f32);
            g.place(Vec3::ZERO, q, |g| g.boxy(v3(-r - 0.02, y - 0.02, r - 0.02), v3(r + 0.02, y + 0.02, r + 0.02)));
        }
    }
    for k in 0..4 {
        g.place(Vec3::ZERO, Quat::from_rotation_y(FRAC_PI_2 * k as f32), |g| {
            for i in 0..7 {
                let x = -r + 2.0 * r * i as f32 / 7.0;
                g.bar(v3(x, 0.0, r), v3(x, h, r), 0.012, 0.012, 6);
            }
            g.bar(v3(-r, h, r), v3(0.0, h + 0.34, 0.0), 0.016, 0.016, 6);
        });
    }
    g.bar(v3(0.0, h + 0.30, 0.0), v3(0.0, h + 0.42 + RISE + 0.3, 0.0), 0.022, 0.022, 8);
    part(w, "bell-cage", area, Iso::new(CAGE + Vec3::Y * 0.112, Quat::IDENTITY), g.mesh, Motion::Climb { by: Vec3::Y * RISE, soft: 0.2 }, Drive::Flag("cage-up"), 0.42, Noise::Iron);
    // It goes up inside this, which goes up through the floor.
    b.solid("hoist", Support::Fixed, |g| g.at(CAGE, |g| {
        g.mat(Mat::Wood, TIMBER);
        for (x0, x1, z0, z1) in [(-0.30f32, 0.30f32, -0.30f32, -0.24f32), (-0.30, 0.30, 0.24, 0.30), (-0.30, -0.24, -0.24, 0.24), (0.24, 0.30, -0.24, 0.24)] {
            g.boxy(v3(x0, CEIL - 0.34, z0), v3(x1, CEIL + 0.01, z1));
        }
        g.boxy(v3(-0.5, LOFT - 0.01, -0.5), v3(0.5, LOFT + 1.5, 0.5));
        g.mat(Mat::Iron, IRON);
        for y in [0.2f32, 1.2] {
            g.boxy(v3(-0.51, LOFT + y, -0.51), v3(0.51, LOFT + y + 0.06, 0.51));
        }
        // An axle, and a wheel on each side of the box.
        for s in [-1.0f32, 1.0] {
            g.place(v3(0.0, LOFT + 1.05, s * 0.55), Quat::from_rotation_x(FRAC_PI_2), |g| {
                g.lathe(&[v2(0.0, -0.05), v2(0.10, -0.05), v2(0.10, -0.02), v2(0.36, -0.02), v2(0.40, -0.045), v2(0.40, 0.045), v2(0.36, 0.02), v2(0.10, 0.02), v2(0.10, 0.05), v2(0.0, 0.05)], 26);
            });
        }
    }));
    // The weight's own shaft, against the wall.
    b.solid("weight shaft", Support::Rests, |g| {
        g.mat(Mat::Wood, shade(TIMBER, 1.15));
        let (z0, z1) = (BOX.z - 0.30, BOX.z + 0.30);
        g.boxy(v3(-X, 0.0, z0), v3(BOX.x - 0.16, CEIL - 0.001, z0 + 0.05));
        g.boxy(v3(-X, 0.0, z1 - 0.05), v3(BOX.x - 0.16, CEIL - 0.001, z1));
        for (y0, y1) in [(0.0f32, 0.70f32), (0.78, 1.40), (1.48, 2.30), (2.80, CEIL - 0.001)] {
            g.boxy(v3(BOX.x - 0.21, y0, z0 + 0.05), v3(BOX.x - 0.16, y1, z1 - 0.05));
        }
        for (a, c) in [(z0 + 0.05, BOX.z - 0.19), (BOX.z + 0.19, z1 - 0.05)] {
            g.boxy(v3(BOX.x - 0.205, 2.295, a), v3(BOX.x - 0.165, 2.805, c));
        }
        // The chain across to the hoist, boxed in too.
        g.boxy(v3(-X, CEIL - 0.20, BOX.z - 2.55), v3(BOX.x - 0.10, CEIL - 0.001, z0));
        g.boxy(v3(BOX.x - 0.10, CEIL - 0.20, BOX.z - 2.55), v3(CAGE.x - 0.30, CEIL - 0.001, BOX.z - 2.25));
        g.mat(Mat::Iron, IRON);
        g.bar(v3(BOX.x + 0.02, BOX.y - 0.30, BOX.z), v3(BOX.x - 0.20, BOX.y - 0.30, BOX.z), 0.022, 0.022, 8);
        g.bar(v3(BOX.x + 0.02, BOX.y + 0.31, BOX.z), v3(BOX.x - 0.20, BOX.y + 0.31, BOX.z), 0.022, 0.022, 8);
    });
    let mut g = Geo::default();
    g.mat(Mat::Bark, [0.30, 0.21, 0.13]);
    let twist: Vec<Vec3> = (0..=16).map(|i| v3(0.0, -0.31 + 0.62 * i as f32 / 16.0, 0.0)).collect();
    g.loft(17, Vec3::X, false, true, 8, |i| twist[i], |i, k| {
        let a = TAU * k as f32 / 8.0 + i as f32 * 0.55;
        Vec2::from_angle(a) * (0.024 + 0.008 * (a * 3.0 - i as f32 * 1.65).cos())
    });
    w.meshes.push(g.mesh);
    w.wicks.push(WickDef { part: None, id: "weight-cord".into(), area, pos: BOX, body: None, fuel: Fuel::Cord, lit: false, shadow: false, mesh: Some((w.meshes.len() - 1, Iso::new(BOX, Quat::IDENTITY))) });
    w.damp.push(Damp { part: "weight-cord", dry: "tin-open", text: "The lid of the tin gets warm, and smells of hot dust. Whatever is inside goes on not being on fire." });
    // A tin box round the cord, with a lid that listens.
    b.solid("tin box", Support::Fixed, |g| g.at(BOX, |g| {
        g.mat(Mat::Iron, [0.42, 0.45, 0.44]);
        for (lo, hi) in [(v3(-0.16, -0.26, -0.20), v3(0.12, -0.24, 0.20)), (v3(-0.16, 0.24, -0.20), v3(0.12, 0.26, 0.20)), (v3(-0.16, -0.24, -0.20), v3(0.12, 0.24, -0.18)), (v3(-0.16, -0.24, 0.18), v3(0.12, 0.24, 0.20)), (v3(-0.16, -0.24, -0.18), v3(-0.14, 0.24, 0.18))] {
            g.boxy(lo, hi);
        }
    }));
    let mut g = Geo::default();
    g.mat(Mat::Iron, [0.42, 0.45, 0.44]);
    g.boxy(v3(0.0, -0.51, -0.205), v3(0.018, 0.0, 0.205));
    g.mat(Mat::Gilt, BRASS);
    g.place(v3(0.018, -0.25, 0.0), Quat::from_rotation_z(-FRAC_PI_2), |g| g.lathe(&[v2(0.10, 0.0), v2(0.11, 0.012), v2(0.085, 0.020), v2(0.05, 0.006), v2(0.0, 0.004)], 22));
    part(w, "tin-lid", area, Iso::new(BOX + v3(0.121, 0.255, 0.0), Quat::IDENTITY), g.mesh, Motion::Turn { axis: Vec3::Z, angle: 1.9 }, Drive::Flag("tin-open"), 1.4, Noise::Iron);
    w.tuned.push(Tuned { id: "tin", area, pos: BOX, note: 392.0, flag: "tin-open", toggles: true, when: "", deaf: "", within: 7.0, faint: "Somewhere in the store something made of tin answers, faintly.", astride: None });
    w.rules.push(Rule { flag: "weight-lit", when: vec![When::Lit("weight-cord")], text: "", keeps: true });
    w.rules.push(Rule { flag: "cage-up", when: vec![When::Since("weight-lit", 1.4)], text: "The cord parts. Something very heavy goes down inside the wall without a sound, and the cage goes up.", keeps: true });
    let mesh = w.meshes.len();
    w.meshes.push(tide_bell());
    let body = w.bodies.len();
    w.bodies.push(BodyDef { id: "tide-bell", name: "tide bell", area, pose: Iso::yaw(CAGE + Vec3::Y * (0.112 + 0.311), 0.5), half: v3(0.31, 0.309, 0.31), mass: 38.0, mesh, sound: Mat::Gilt });
    // Not between the bars, nor from under them while they are still going by.
    w.rules.push(Rule { flag: "cage-clear", when: vec![When::At("bell-cage", 1.0)], text: "", keeps: false });
    w.penned.push(Penned { body, until: "cage-clear", text: "It comes as far as the bars, which are closer together than it is wide." });
    b.interact(Interact::new("cage-try", "Reach through the bars", Verb::Listen(&[
        "Your arm goes in, and the bell does not come out. Somebody measured both.",
        "There is no door in it anywhere. It is a cage that goes up, and there is a rod from the top of it to something on the floor above.",
    ]), CAGE + v3(0.5, 0.66, 0.5), 0.9, 2.5).until("cage-up"));
    let node = w.nodes.iter().position(|n| n.name == "tide bell").unwrap();
    w.cradles.push(Cradle { body, node, at: Vec3::NEG_Y * BELL_HANG, near: 1.4, flag: "tide-hung", text: "It goes up on to its hook as if you had only been holding the door for it.", keep: super::street::in_reach, among: &["bonded-store", "custom-house", "exchange-hall", "above-the-exchange"] });
    b.solid("cage tag stand", Support::Rests, |g| {
        let p = v3(CAGE.x + 1.05, 0.0, CAGE.z + 0.75);
        g.mat(Mat::Iron, IRON);
        g.at(p, |g| {
            g.lathe(&[v2(0.0, 0.0), v2(0.16, 0.0), v2(0.15, 0.02), v2(0.02, 0.05), v2(0.014, 1.02), v2(0.0, 1.03)], 14);
            g.place(v3(0.0, 1.06, 0.0), Quat::from_rotation_x(-0.5), |g| {
                g.boxy(v3(-0.20, -0.14, -0.012), v3(0.20, 0.14, 0.0));
                g.mat(Mat::Paper, [0.72, 0.68, 0.56]);
                g.boxy(v3(-0.18, -0.12, -0.002), v3(0.18, 0.12, 0.003));
            });
        });
    });
    let p = v3(CAGE.x + 1.05, 1.06, CAGE.z + 0.75);
    b.a.signs.push(Sign { text: "ONE (1) BELL\nTo be kept quiet", pose: Iso::new(p + Quat::from_rotation_x(-0.5) * (Vec3::Z * 0.0042), Quat::from_rotation_x(-0.5)), w: 0.34, h: 0.20, size: 0.036, ink: [0.08, 0.07, 0.06], ..Default::default() });
}

fn lamp(w: &mut World, b: &mut AreaBuilder, area: usize, id: &'static str, at: Vec3, from: f32, fuel: Fuel, shadow: bool) {
    b.solid(&format!("lamp {id}"), Support::Hangs, |g| {
        g.mat(Mat::Gilt, shade(BRASS, 0.8));
        hanger(g, at.with_y(from), at + Vec3::Y * 0.24);
        g.at(at, |g| {
            g.lathe(&[v2(0.0, -0.10), v2(0.034, -0.10), v2(0.046, -0.06), v2(0.034, -0.015), v2(0.020, -0.005), v2(0.0, -0.005)], 14);
            g.lathe(&[v2(0.062, 0.20), v2(0.030, 0.24), v2(0.0, 0.245)], 14);
            g.lathe(&[v2(0.0, 0.205), v2(0.062, 0.20)], 14);
            for s in [-1.0f32, 1.0] {
                g.bar(v3(s * 0.044, -0.06, 0.0), v3(s * 0.058, 0.205, 0.0), 0.0035, 0.0035, 5);
            }
        });
    }).shadowless = true;
    w.wicks.push(WickDef { part: None, id: id.into(), area, pos: at, body: None, fuel, lit: true, shadow, mesh: None });
}

fn downstairs(w: &mut World, b: &mut AreaBuilder, area: usize) {
    lamp(w, b, area, "store-lamp", v3(-1.0, 2.55, -4.1), CEIL, Fuel::Lamp, true);
    lamp(w, b, area, "store-lamp-2", v3(-2.6, 2.65, -10.0), CEIL - 0.24, Fuel::Lamp, true);
    // A stub, by the foot of the stair, so that nobody walks past it.
    lamp(w, b, area, "store-stub", v3(5.05, 2.45, -8.95), CEIL, Fuel::Candle, false);
    // Racks of what other people had deposited.
    b.solid("racks", Support::Rests, |g| {
        let mut r = Rng::new(90);
        let put = |g: &mut Geo, r: &mut Rng, p: Vec3| {
            let dye = shade([0.42, 0.36, 0.26], r.range(0.75, 1.1));
            // The neck to one side or the other of the shelf's front.
            let turn = r.f() * 6.0;
            g.place(p, Quat::from_rotation_y(if turn < 3.0 { 0.25 } else { PI - 0.25 } + 0.14 * (turn - 3.0)), |g| sack(g, dye, turn));
        };
        for (x0, x1, z) in [(-0.4f32, 4.6f32, -11.2f32), (2.1, 4.7, -7.4)] {
            g.mat(Mat::Wood, TIMBER);
            let n = ((x1 - x0) / 1.6).round() as usize;
            for k in 0..=n {
                let x = x0 + (x1 - x0) * k as f32 / n as f32;
                for s in [-0.34f32, 0.34] {
                    g.bevel(v3(x - 0.045, -0.01, z + s - 0.045), v3(x + 0.045, 3.0, z + s + 0.045), 0.008);
                }
            }
            for y in [0.22f32, 1.14, 2.06, 2.92] {
                g.bevel(v3(x0 - 0.04, y, z - 0.38), v3(x1 + 0.04, y + 0.05, z + 0.38), 0.006);
            }
            for y in [0.27f32, 1.19, 2.11] {
                let mut x = x0 + 0.42;
                while x < x1 - 0.35 {
                    match r.int(4) {
                        0 => { cask_at(g, &mut r, v3(x, y, z)); x += 0.62 }
                        1 => { put(g, &mut r, v3(x, y, z)); if r.chance(0.6) { put(g, &mut r, v3(x + 0.03, y + 0.21, z)); } x += 0.68 }
                        2 => {
                            let s = r.range(0.42, 0.58);
                            let c = props::crate_box(s);
                            g.place(v3(x, y + s * 0.5, z), Quat::from_rotation_y(r.s() * 0.12), |g| g.add(&c));
                            x += 0.72;
                        }
                        _ => { g.at(v3(x, y, z), |g| basket(g, 0.25, 0.26)); x += 0.62 }
                    }
                }
            }
        }
    });
    goods(b);
    let desk = v3(0.3, 0.0, -2.2);
    b.solid("store desk", Support::Rests, |g| g.at(desk, |g| {
        props::table(g, 1.5, 0.75, 0.80);
        g.at(v3(-0.45, 0.80, -0.1), |g| props::papers(g, 0.21, 0.30, 7));
        g.mat(Mat::Slate, [0.08, 0.08, 0.10]);
        g.at(v3(0.60, 0.80, -0.22), |g| g.lathe(&[v2(0.0, 0.0), v2(0.055, 0.0), v2(0.05, 0.05), v2(0.025, 0.06), v2(0.028, 0.075), v2(0.0, 0.07)], 14));
    }));
    let book = desk + v3(0.12, 0.801, 0.04);
    b.solid("bond book", Support::Rests, |g| g.place(book, Quat::from_rotation_y(0.08), |g| props::open_book(g, 0.44, [0.13, 0.05, 0.04], 15)));
    b.interact(Interact::new("bond-book", "Read the bond book", Verb::Read("bond-book"), book + Vec3::Y * 0.04, 0.24, 2.3));
    let note = v3(-0.47, 0.0, 0.0) + desk + v3(0.0, 0.822, -0.1);
    b.interact(Interact::new("box-memo", "Read the memorandum", Verb::Read("box-memo"), note, 0.14, 2.1));
}

/// What would not go on the racks. Chest high at most, and heaped so that there
/// is a way between the street door, the cage, the box and the stair.
fn goods(b: &mut AreaBuilder) {
    const JUTE: Tint = [0.45, 0.38, 0.26];
    const FELT: Tint = [0.27, 0.30, 0.26];
    const MADDER: Tint = [0.36, 0.17, 0.12];
    let mut r = Rng::new(31);
    // Bales along the west wall.
    b.solid("bales", Support::Rests, |g| {
        for (k, (x, y, z, a, dye)) in [
            (-6.50f32, 0.0f32, -4.42f32, 0.03f32, JUTE), (-6.48, 0.0, -3.76, -0.02, MADDER), (-6.50, 0.0, -3.09, 0.01, JUTE), (-6.47, 0.0, -2.08, 0.02, FELT),
            (-6.50, 0.56, -4.10, 0.04, FELT), (-6.49, 0.56, -3.40, -0.05, JUTE), (-5.42, 0.0, -3.48, 1.50, FELT),
        ].into_iter().enumerate() {
            g.place(v3(x, y, z), Quat::from_rotation_y(a), |g| bale(g, v3(1.02, 0.56, 0.62), shade(dye, r.range(0.88, 1.10)), k as f32 * 3.1));
        }
        g.place(v3(-6.50, 1.115, -3.62), Quat::from_rotation_y(0.5), |g| sack(g, shade(JUTE, 1.1), 2.0));
    });
    // Casks: three on end under the window, three in a heap in the far corner.
    b.solid("casks", Support::Rests, |g| {
        for (x, z, r) in [(-6.62f32, -0.86f32, 0.30f32), (-5.94, -0.90, 0.28), (-5.30, -0.84, 0.29)] {
            g.at(v3(x, 0.0, z), |g| cask(g, r, 0.86, false));
        }
        g.at(v3(-6.60, 0.861, -0.88), |g| coil(g, 0.20, 7));
        for (x, y) in [(-6.68f32, 0.0f32), (-5.98, 0.0), (-6.33, 0.595)] {
            g.place(v3(x, y, -11.10), Quat::from_rotation_y(FRAC_PI_2), |g| cask(g, 0.345, 0.92, true));
        }
        // Something to stop them rolling.
        g.mat(Mat::Wood, TIMBER);
        for z in [-11.36f32, -10.84] {
            g.bevel(v3(-5.72, -0.002, z - 0.06), v3(-5.57, 0.10, z + 0.06), 0.01);
        }
    });
    // What is wanted for shifting it all, on pegs.
    b.solid("pegs", Support::Fixed, |g| {
        for (k, z) in [-7.1f32, -7.75, -9.05].into_iter().enumerate() {
            g.mat(Mat::Wood, TIMBER);
            g.bar(v3(-X - 0.02, 1.80, z), v3(-X + 0.13, 1.84, z), 0.018, 0.015, 7);
            let long = [0.52f32, 0.44, 0.60][k];
            for j in 0..4 {
                // A hank of rope over the peg.
                g.mat(Mat::Bark, shade([0.40, 0.33, 0.22], 0.86 + 0.09 * j as f32));
                let out = -X + 0.030 + 0.024 * j as f32;
                let loop_: Vec<Vec3> = (0..20).map(|i| {
                    let a = TAU * i as f32 / 20.0;
                    let (w, h) = (0.075 + 0.055 * (1.0 - a.sin()) * 0.5 + 0.008 * j as f32, long * 0.5);
                    v3(out + 0.006 * (a * 2.0).cos(), 1.86 - h + h * a.sin() - 0.012 * j as f32, z + w * a.cos())
                }).collect();
                g.sweep(&ngon(5, 0.0125, 0.0), &loop_, Vec3::X, true, false);
            }
        }
    });
    // Sacks against the back wall, laid like bricks.
    b.solid("sacks", Support::Rests, |g| {
        for (row, n) in [(0usize, 4usize), (1, 3), (2, 2)] {
            for k in 0..n {
                let x = -4.45 + 0.70 * k as f32 + 0.35 * row as f32;
                let a = if (k + row) % 2 == 0 { 0.0 } else { PI } + r.s() * 0.10;
                g.place(v3(x, 0.205 * row as f32, -11.28 + 0.02 * r.s()), Quat::from_rotation_y(a), |g| sack(g, shade(JUTE, r.range(0.78, 1.12)), (row * 7 + k) as f32));
            }
        }
        g.place(v3(-3.0, 0.0, -10.78), Quat::from_rotation_y(-0.9), |g| sack(g, shade(JUTE, 0.95), 11.0));
    });
    // Crates, by the wall between the window and the desk, and one pile out on
    // the floor beside the nearer rack.
    b.solid("roped crates", Support::Rests, |g| {
        for (x, y, z, s, a) in [
            (-3.95f32, 0.0f32, -0.86f32, 0.78f32, PI + 0.04f32), (-3.10, 0.0, -0.80, 0.66, PI - 0.06), (-3.88, 0.788, -0.84, 0.52, PI + 0.16), (-2.38, 0.0, -0.84, 0.58, PI + 0.03),
            (1.50, 0.0, -7.05, 0.84, FRAC_PI_2 * 3.0 - 0.05), (1.46, 0.0, -7.88, 0.62, FRAC_PI_2 * 3.0 + 0.06), (1.52, 0.848, -7.08, 0.50, FRAC_PI_2 * 3.0 + 0.22),
        ] {
            g.place(v3(x, y, z), Quat::from_rotation_y(a), |g| roped(g, s));
        }
    });
    // And in the corner beyond the door, and under the stair where it is high
    // enough: whatever came last.
    b.solid("late arrivals", Support::Rests, |g| {
        g.place(v3(6.42, 0.0, -2.05), Quat::from_rotation_y(FRAC_PI_2 * 3.0 + 0.05), |g| roped(g, 0.86));
        g.place(v3(6.45, 0.0, -2.98), Quat::from_rotation_y(FRAC_PI_2 * 3.0 - 0.04), |g| roped(g, 0.74));
        g.place(v3(6.40, 0.868, -2.08), Quat::from_rotation_y(0.32), |g| basket(g, 0.25, 0.26));
        for (x, z, r) in [(6.30f32, -4.95f32, 0.29f32), (6.62, -5.62, 0.30), (5.98, -5.60, 0.28)] {
            g.at(v3(x, 0.0, z), |g| cask(g, r, 0.84, false));
        }
        g.place(v3(6.32, 0.0, -6.62), Quat::from_rotation_y(FRAC_PI_2 + 0.03), |g| bale(g, v3(0.96, 0.54, 0.64), FELT, 40.0));
    });
}

/// A dust sheet over something `x` by `z` half-wide and `h` high, stopping
/// `off` short of the floor.
fn sheet_over(g: &mut Geo, x: f32, z: f32, h: f32, off: f32) {
    g.mat(Mat::Cloth, [0.60, 0.58, 0.52]);
    let n = 72;
    let long = h - off;
    let edge = |k: usize, t: f32| {
        let a = TAU * k as f32 / n as f32;
        let (c, s) = (a.cos(), a.sin());
        let sq = 1.0 / (c.abs().powi(6) + s.abs().powi(6)).powf(1.0 / 6.0);
        let fold = 1.0 + (0.05 + 0.10 * t) * t * (a * 11.0 + 0.6 * (a * 3.0).sin()).sin();
        v3(c * sq * x * fold, h - long * t - 0.03 * t * (1.0 + (a * 5.0).cos()) * (off > 0.05) as u8 as f32, s * sq * z * (fold + 0.10 * t))
    };
    g.sheet(n, 10, |i, j| {
        let t = j as f32 / 10.0;
        let (p, q, d) = (edge(i % n, t), edge((i + 1) % n, t), edge(i % n, t + 0.05));
        let nn = (d - p).cross(q - p).normalize_or(Vec3::Y);
        let nn = if nn.dot(v3(p.x, 0.0, p.z)) < 0.0 { -nn } else { nn };
        (p, nn, v2(i as f32 * 0.05, t))
    });
    g.sheet(n, 6, |i, j| {
        let t = j as f32 / 6.0;
        let p = edge(i % n, 0.0);
        (v3(p.x * t, h + 0.07 * (1.0 - t * t), p.z * t), Vec3::Y, v2(p.x * t, p.z * t))
    });
}

fn cask_at(g: &mut Geo, r: &mut Rng, p: Vec3) {
    g.place(p, Quat::from_rotation_y(FRAC_PI_2 + r.s() * 0.05), |g| cask(g, 0.24, 0.62, true));
}

/// What he brought home.
fn upstairs(w: &mut World, b: &mut AreaBuilder, area: usize) {
    lamp(w, b, area, "loft-lamp", v3(2.2, LOFT + 2.35, -5.0), TOP - 0.24, Fuel::Lamp, true);
    lamp(w, b, area, "loft-lamp-2", v3(-5.6, LOFT + 2.45, -10.0), TOP - 0.24, Fuel::Lamp, true);
    // Two stubs, low down, for the corners those do not reach. They cast no
    // shadows: four lamps that do are as many as there can be.
    lamp(w, b, area, "loft-stub", v3(2.95, LOFT + 2.10, -10.35), TOP, Fuel::Candle, false);
    lamp(w, b, area, "loft-stub-2", v3(-5.6, LOFT + 2.10, -3.7), TOP, Fuel::Candle, false);
    let f = LOFT;
    // A slab of iron, leaning, with a coat on it.
    b.solid("slab of iron", Support::Rests, |g| {
        let lean = Quat::from_rotation_y(0.72) * Quat::from_rotation_x(-0.13);
        g.place(v3(-6.12, f, -10.94), lean, |g| g.with(Affine3A::from_scale(Vec3::splat(1.16)), |g| {
            g.mat(Mat::Iron, [0.21, 0.20, 0.20]);
            // As wide as a man and thick as a doorstep; hacked at, along one side.
            let mut p = vec![v2(-0.23, 0.0), v2(0.25, 0.36)];
            let mut r = Rng::new(9);
            for k in 0..14 {
                let y = 0.42 + 0.115 * k as f32;
                p.push(v2(0.25 - if k % 3 == 1 { r.range(0.006, 0.020) } else { 0.0 }, y));
            }
            p.extend([v2(0.25, 2.02), v2(-0.23, 2.02)]);
            cut(g, &p, -0.032, 0.032);
            for z in [-0.034f32, 0.034] {
                g.mat(Mat::Iron, [0.16, 0.12, 0.10]);
                for y in [1.80f32, 1.92] {
                    for x in [-0.13f32, 0.0, 0.13] {
                        g.at(v3(x, y, z), |g| g.with(Affine3A::from_scale(v3(0.016, 0.016, 0.008)), |g| ball(g, 6)));
                    }
                }
            }
            g.mat(Mat::Iron, [0.17, 0.16, 0.16]);
            g.bevel(v3(-0.30, 2.00, -0.055), v3(0.32, 2.10, 0.055), 0.012);
            g.mat(Mat::Leather, [0.16, 0.12, 0.09]);
            for k in 0..13 {
                let y = 2.10 + 0.036 * k as f32;
                g.bar(v3(0.0, y, 0.0), v3(0.0, y + 0.037, 0.0), 0.030, 0.026, 9);
            }
            g.mat(Mat::Iron, [0.17, 0.16, 0.16]);
            g.at(v3(0.0, 2.60, 0.0), |g| g.with(Affine3A::from_scale(v3(0.045, 0.038, 0.045)), |g| ball(g, 9)));
        }));
        let coat = props::coat(2.0, 1.15);
        g.place(v3(-6.12, f, -10.94) + lean * v3(0.30, 2.40, 0.12), lean * Quat::from_rotation_x(0.06) * Quat::from_rotation_y(0.5), |g| {
            g.mat(Mat::Cloth, [0.14, 0.17, 0.13]);
            g.add_dyed(&coat);
        });
    });
    // A wardrobe, not quite shut.
    let ward = Iso::yaw(v3(-X + 0.02, f, -5.7), FRAC_PI_2);
    b.solid("wardrobe", Support::Rests, |g| g.place(ward.p, ward.q, |g| {
        let wood = [0.40, 0.27, 0.15];
        let (h, x, d) = (2.35f32, 0.78f32, 0.66f32);
        g.mat(Mat::Panel, wood);
        g.bevel(v3(-x, 0.0, 0.0), v3(-x + 0.05, h, d), 0.006);
        g.bevel(v3(x - 0.05, 0.0, 0.0), v3(x, h, d), 0.006);
        g.bevel(v3(-x, 0.0, 0.0), v3(x, 0.20, d + 0.02), 0.01);
        g.bevel(v3(-x, h - 0.12, 0.0), v3(x, h, d), 0.006);
        g.bevel(v3(-x - 0.07, h, -0.0), v3(x + 0.07, h + 0.07, d + 0.08), 0.02);
        g.bevel(v3(-x - 0.03, h + 0.07, 0.02), v3(x + 0.03, h + 0.17, d + 0.03), 0.02);
        g.mat(Mat::Ash, [0.010, 0.012, 0.016]);
        g.boxy(v3(-x + 0.04, 0.19, 0.0), v3(x - 0.04, h - 0.11, 0.02));
        // Doors: one shut with a glass in it, one ajar.
        let door = |g: &mut Geo, m: f32| {
            g.mat(Mat::Panel, wood);
            g.bevel(v3(0.0, 0.20, 0.0), v3(m * 0.72, h - 0.12, 0.035), 0.008);
            g.bevel(v3(m * 0.10, 0.32, 0.03), v3(m * 0.62, h - 0.24, 0.05), 0.012);
            g.mat(Mat::Gilt, BRASS);
            g.at(v3(m * 0.67, 1.10, 0.052), |g| g.with(Affine3A::from_scale(Vec3::splat(0.022)), |g| ball(g, 8)));
        };
        g.at(v3(x - 0.05, 0.0, d - 0.035), |g| door(g, -1.0));
        g.place(v3(-x + 0.05, 0.0, d - 0.035), Quat::from_rotation_y(-0.62), |g| door(g, 1.0));
        // Fur coats, a great many, going a long way back.
        for k in 0..5 {
            let c = props::coat(k as f32 * 1.7, 1.45);
            g.mat(Mat::Cloth, shade([0.26, 0.19, 0.13], 0.6 + 0.16 * k as f32));
            g.place(v3(-0.56 + 0.22 * k as f32, h - 0.20, 0.30), Quat::from_rotation_y(FRAC_PI_2 + 0.2 * (k as f32).sin()), |g| g.add_dyed(&c));
        }
    }));
    b.ghost("needles", Support::Rests, |g| {
        // Pine needles, and what is left of some snow.
        let mut r = Rng::new(12);
        for _ in 0..240 {
            let (u, d) = (r.s() * r.f() * 0.9, r.f() * r.f() * 1.3);
            let p = ward.point(v3(-0.35 + u, 0.003, 0.72 + d));
            let a = r.f() * TAU;
            let q = v3(a.cos(), 0.0, a.sin()) * 0.022;
            g.mat(Mat::Bark, shade([0.10, 0.20, 0.09], r.range(0.7, 1.4)));
            g.bar(p - q, p + q + Vec3::Y * 0.004, 0.0016, 0.0010, 3);
        }
        g.mat(Mat::Marble, [0.86, 0.90, 0.93]);
        for (x, z, s) in [(-0.42f32, 0.72f32, 0.20f32), (-0.18, 0.80, 0.12), (-0.60, 0.92, 0.09)] {
            g.at(ward.point(v3(x, 0.0, z)), |g| g.with(Affine3A::from_scale(v3(s, s * 0.22, s * 0.8)), |g| ball(g, 22)));
        }
    });
    b.interact(Interact::new("wardrobe", "Look inside", Verb::Listen(crate::words::WARDROBE), ward.point(v3(-0.30, 1.25, 0.60)), 0.42, 2.3));
    // A crate with three holes in it.
    let c = v3(-5.6, f, -8.6);
    b.solid("crate with holes", Support::Rests, |g| g.place(c + Vec3::Y * 0.36, Quat::from_rotation_y(0.32), |g| {
        g.add(&props::crate_box(0.72));
        g.mat(Mat::Ash, [0.006, 0.006, 0.006]);
        for k in 0..3 {
            g.place(v3(-0.17 + 0.17 * k as f32, 0.06, 0.352), Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.01), v2(0.036, -0.01), v2(0.036, 0.0135), v2(0.0, 0.0135)], 16));
        }
        g.mat(Mat::Bark, [0.30, 0.42, 0.14]);
        for k in 0..9 {
            // A handful of grass, left where it could be reached.
            let a = -0.1 + 0.025 * k as f32;
            g.bar(v3(a, -0.355, 0.50), v3(a + 0.05 * (k as f32 * 2.0).sin(), -0.345, 0.62), 0.004, 0.002, 4);
        }
    }));
    b.interact(Interact::new("crate-holes", "Look through a hole", Verb::Listen(crate::words::CRATE), c + v3(0.11, 0.42, 0.34), 0.30, 2.2).until(VOICE));
    b.interact(Interact::new("crate-chewing", "Look through a hole", Verb::Listen(crate::words::CRATE_HEARD), c + v3(0.11, 0.42, 0.34), 0.30, 2.2).after(VOICE));
    // A trunk under a sheet that does not come down quite far enough.
    b.solid("trunk", Support::Rests, |g| g.place(v3(2.0, f, -10.85), Quat::from_rotation_y(-0.18), |g| {
        sheet_over(g, 0.62, 0.36, 0.80, 0.18);
        // The trunk itself, and what it stands on.
        g.mat(Mat::Panel, [0.34, 0.20, 0.11]);
        g.bevel(v3(-0.56, 0.12, -0.31), v3(0.56, 0.66, 0.31), 0.03);
        for k in 0..14 {
            let s = if k % 2 == 0 { 1.0f32 } else { -1.0 };
            let p = v3(-0.48 + 0.16 * (k / 2) as f32, 0.0, s * 0.27);
            g.mat(Mat::Wax, [0.62, 0.42, 0.32]);
            g.bar(p + Vec3::Y * 0.14, p + Vec3::Y * 0.02, 0.026, 0.021, 7);
            g.at(p + v3(0.0, 0.017, s * 0.030), |g| g.with(Affine3A::from_scale(v3(0.026, 0.018, 0.052)), |g| ball(g, 8)));
            for q in 0..4 {
                g.at(p + v3(-0.017 + 0.0115 * q as f32, 0.010, s * 0.080), |g| g.with(Affine3A::from_scale(Vec3::splat(0.0085)), |g| ball(g, 5)));
            }
        }
    }));
    b.interact(Interact::new("trunk", "Lift the edge of the sheet", Verb::Listen(crate::words::TRUNK), v3(2.0, f + 0.45, -10.4), 0.42, 2.2));
    // A tall black hat, upside down on a chair.
    b.solid("hat on a chair", Support::Rests, |g| g.place(v3(3.7, f, -10.7), Quat::from_rotation_y(0.4), |g| {
        g.mat(Mat::Panel, [0.36, 0.25, 0.15]);
        for (x, z) in [(-0.19f32, -0.19f32), (0.19, -0.19), (0.19, 0.19), (-0.19, 0.19)] {
            g.bar(v3(x, 0.0, z), v3(x, if z < 0.0 { 1.02 } else { 0.46 }, z * if z < 0.0 { 1.12 } else { 1.0 }), 0.020, 0.018, 8);
        }
        g.bevel(v3(-0.23, 0.44, -0.23), v3(0.23, 0.475, 0.23), 0.012);
        for y in [0.70f32, 0.92] {
            g.bevel(v3(-0.20, y, -0.225), v3(0.20, y + 0.08, -0.200), 0.006);
        }
        g.mat(Mat::Cloth, [0.022, 0.022, 0.028]);
        g.at(v3(0.0, 0.475, 0.02), |g| {
            g.lathe(&[v2(0.0, 0.0), v2(0.105, 0.0), v2(0.108, 0.008), v2(0.098, 0.12), v2(0.100, 0.225), v2(0.175, 0.232), v2(0.180, 0.240), v2(0.172, 0.243), v2(0.096, 0.234), v2(0.090, 0.12), v2(0.098, 0.016), v2(0.0, 0.012)], 32);
        });
        // Something has come out of it that is nearly a cloud.
        g.mat(Mat::Cloth, [0.80, 0.78, 0.82]);
        let puffs = [(0.0f32, 0.755f32, 0.02f32, 0.088f32), (0.075, 0.800, 0.045, 0.066), (-0.070, 0.805, 0.0, 0.070), (0.012, 0.868, 0.030, 0.062), (-0.020, 0.790, 0.085, 0.052), (0.050, 0.842, -0.030, 0.050), (-0.052, 0.856, 0.036, 0.046), (0.0, 0.700, 0.02, 0.080)];
        sculpt_into(g, v3(-0.17, 0.60, -0.12), v3(0.17, 0.95, 0.17), 0.0105, &|p| {
            let d = puffs.iter().fold(9.0f32, |d, (x, y, z, s)| smin(d, ellipsoid(p, v3(*x, *y, *z), v3(*s, s * 0.84, *s)), 0.026));
            d + 0.0045 * noise3(p * 34.0)
        });
    }));
    // A mortar large enough to sit in, its pestle, and a broom.
    b.solid("mortar", Support::Rests, |g| {
        g.at(v3(4.2, f, -2.1), |g| {
            g.mat(Mat::Rubble, [0.50, 0.48, 0.45]);
            g.lathe(&[v2(0.0, 0.0), v2(0.40, 0.0), v2(0.42, 0.06), v2(0.34, 0.12), v2(0.40, 0.22), v2(0.56, 0.52), v2(0.62, 0.86), v2(0.66, 0.90), v2(0.65, 0.95), v2(0.56, 0.95), v2(0.52, 0.86), v2(0.44, 0.50), v2(0.24, 0.28), v2(0.0, 0.24)], 30);
            g.bar(v3(0.10, 0.27, 0.02), v3(-0.42, 1.42, -0.30), 0.12, 0.062, 12);
            g.at(v3(-0.42, 1.42, -0.30), |g| g.with(Affine3A::from_scale(Vec3::splat(0.095)), |g| ball(g, 10)));
        });
        // The broom leans in it, and has mud on it from very high up.
        g.mat(Mat::Wood, [0.36, 0.28, 0.19]);
        let (a, c) = (v3(4.92, f + 0.52, -1.55), v3(4.55, f + 1.75, -1.72));
        g.bar(a, c, 0.017, 0.015, 8);
        g.mat(Mat::Bark, [0.44, 0.33, 0.18]);
        let d = (a - c).normalize();
        let mut r = Rng::new(4);
        for _ in 0..46 {
            let q = v3(r.s(), r.s() * 0.3, r.s());
            g.bar(a + q * 0.030, a + d * r.range(0.44, 0.555) + q * 0.115, 0.0055, 0.003, 4);
        }
        g.bar(a - d * 0.05, a + d * 0.07, 0.040, 0.050, 9);
    });
    // A door, by itself, with a knob that has four colours on it.
    let door = Iso::new(v3(1.9, f, FRONT - 0.42), Quat::from_rotation_y(PI) * Quat::from_rotation_x(-0.135));
    b.solid("spare door", Support::Rests, |g| g.place(door.p, door.q, |g| {
        g.mat(Mat::Panel, [0.30, 0.22, 0.15]);
        g.bevel(v3(-0.42, 0.0, -0.028), v3(0.42, 2.02, 0.028), 0.008);
        for (x0, x1, y0, y1) in [(-0.34f32, -0.04f32, 0.16f32, 0.86f32), (0.04, 0.34, 0.16, 0.86), (-0.34, -0.04, 1.06, 1.88), (0.04, 0.34, 1.06, 1.88)] {
            g.bevel(v3(x0, y0, 0.02), v3(x1, y1, 0.042), 0.012);
        }
        g.place(v3(0.36, 0.97, 0.028), Quat::from_rotation_x(FRAC_PI_2), |g| {
            g.mat(Mat::Gilt, BRASS);
            g.lathe(&[v2(0.0, 0.0), v2(0.060, 0.0), v2(0.062, 0.010), v2(0.02, 0.016), v2(0.018, 0.05), v2(0.034, 0.066), v2(0.030, 0.090), v2(0.0, 0.096)], 20);
            for (k, c) in [[0.10f32, 0.20, 0.42], [0.42, 0.10, 0.07], [0.44, 0.36, 0.08], [0.02, 0.02, 0.02]].into_iter().enumerate() {
                g.mat(Mat::Wax, c);
                let a = |t: f32| Vec2::from_angle(FRAC_PI_2 * (k as f32 + t)) * 0.054;
                for i in 0..6 {
                    let (p, q) = (a(i as f32 / 6.0), a((i + 1) as f32 / 6.0));
                    let up = |v: Vec2| v3(v.x, 0.0125, v.y);
                    g.tri(up(q), up(p), up(p) * v3(0.42, 1.0, 0.42) + Vec3::Y * 0.002);
                    g.tri(up(q), up(p) * v3(0.42, 1.0, 0.42) + Vec3::Y * 0.002, up(q) * v3(0.42, 1.0, 0.42) + Vec3::Y * 0.002);
                }
            }
        });
    }));
    b.interact(Interact::new("spare-door", "Turn the knob", Verb::Listen(crate::words::SPARE_DOOR), door.point(v3(0.36, 0.97, 0.08)), 0.20, 2.0));
    // A boulder with a slot in it, and a bucket, because of the roof.
    b.solid("stone", Support::Rests, |g| {
        let at = v3(2.5, f, -3.0);
        g.mat(Mat::Rubble, [0.46, 0.47, 0.45]);
        let shape = |a: f32, t: f32| {
            let r = (0.62 - 0.20 * t * t) * (1.0 + 0.10 * (a * 2.0 + 1.0).sin() + 0.06 * (a * 5.0).sin());
            v3(r * a.cos(), 0.62 * t, r * 0.82 * a.sin())
        };
        g.at(at, |g| {
            g.sheet(26, 6, |i, j| {
                let (a, t) = (TAU * i as f32 / 26.0, j as f32 / 6.0);
                let p = shape(a, t);
                (p, v3(a.cos(), 0.35, a.sin()).normalize(), v2(a, t))
            });
            g.sheet(26, 3, |i, j| {
                let (a, t) = (TAU * i as f32 / 26.0, j as f32 / 3.0);
                let p = shape(a, 1.0);
                (v3(p.x * t, 0.62 + 0.03 * (1.0 - t), p.z * t), Vec3::Y, v2(p.x * t, p.z * t))
            });
            g.mat(Mat::Ash, [0.004, 0.004, 0.005]);
            g.boxy(v3(-0.058, 0.60, -0.011), v3(0.058, 0.654, 0.011));
        });
        g.at(v3(3.25, f, -3.4), |g| {
            g.mat(Mat::Iron, [0.42, 0.45, 0.46]);
            g.lathe(&[v2(0.0, 0.02), v2(0.115, 0.02), v2(0.118, 0.0), v2(0.155, 0.27), v2(0.162, 0.275), v2(0.150, 0.275), v2(0.140, 0.19), v2(0.0, 0.19)], 20);
        });
    });
    // A carpet, tied down at the corners. It would rather not be.
    let m = v3(3.2, f + 0.62, -7.7);
    b.solid("carpet", Support::Floats, |g| {
        let wave = |u: f32, v: f32| 0.045 * (u * 5.0 + v * 2.0).sin() + 0.035 * (v * 7.0 - u).cos() - 0.16 * (u.abs() * v.abs()).powf(1.5);
        for s in [1.0f32, -1.0] {
            g.mat(Mat::Rug, [1.0; 3]);
            g.sheet(24, 34, |i, j| {
                let (u, v) = (i as f32 / 12.0 - 1.0, j as f32 / 17.0 - 1.0);
                let p = |u: f32, v: f32| m + v3(u * 0.72, wave(u, v) + 0.006 * s, v * 1.15);
                let n = (p(u, v + 0.02) - p(u, v)).cross(p(u + 0.02, v) - p(u, v)).normalize() * s;
                (p(u, v), n, v2(u * 0.5 + 0.5, v * 0.5 + 0.5))
            });
        }
    });
    b.solid("carpet ropes", Support::Rests, |g| {
        for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let top = m + v3(x * 0.70, 0.045 * (x * 5.0 + z * 2.0).sin() + 0.035 * (z * 7.0 - x).cos() - 0.16, z * 1.12);
            let foot = v3(m.x + x * 0.84, f, m.z + z * 1.32);
            g.mat(Mat::Iron, IRON);
            g.at(foot, |g| {
                g.lathe(&[v2(0.0, 0.0), v2(0.05, 0.0), v2(0.045, 0.012), v2(0.0, 0.014)], 12);
                let ring: Vec<Vec3> = (0..12).map(|i| { let a = TAU * i as f32 / 12.0; v3(0.030 * a.cos(), 0.035 + 0.030 * a.sin(), 0.0) }).collect();
                g.sweep(&ngon(6, 0.007, 0.0), &ring, Vec3::Z, true, false);
            });
            g.mat(Mat::Bark, [0.44, 0.36, 0.24]);
            g.bar(foot + Vec3::Y * 0.055, top, 0.010, 0.010, 6);
        }
    });
    // A needle, in a very small box, on a table that has gone through the floor.
    let t = v3(-5.6, f, -2.3);
    b.solid("needle table", Support::Rests, |g| {
        g.place(t, Quat::from_rotation_z(0.035), |g| {
            g.mat(Mat::Panel, [0.33, 0.24, 0.15]);
            g.bevel(v3(-0.42, 0.40, -0.32), v3(0.42, 0.47, 0.32), 0.012);
            for (x, z) in [(-0.35f32, -0.25f32), (0.35, -0.25), (0.35, 0.25), (-0.35, 0.25)] {
                g.bar(v3(x, -0.10, z), v3(x, 0.42, z), 0.050, 0.055, 9);
            }
            g.mat(Mat::Cloth, [0.30, 0.035, 0.04]);
            g.bevel(v3(-0.10, 0.468, -0.055), v3(0.10, 0.492, 0.055), 0.006);
            g.mat(Mat::Gilt, BRASS);
            g.bar(v3(-0.062, 0.4945, 0.0), v3(-0.045, 0.4945, 0.0), 0.0030, 0.0030, 7);
            g.bar(v3(0.045, 0.4945, 0.0), v3(0.062, 0.4945, 0.0), 0.0030, 0.0030, 7);
            g.mat(Mat::Iron, [0.10, 0.10, 0.11]);
            g.bar(v3(-0.045, 0.4945, 0.0), v3(0.045, 0.4945, 0.0), 0.0024, 0.0024, 7);
        });
        // Splinters.
        let mut r = Rng::new(33);
        g.mat(Mat::Wood, [0.52, 0.42, 0.28]);
        for (x, z) in [(-0.35f32, -0.25f32), (0.35, -0.25), (0.35, 0.25), (-0.35, 0.25)] {
            for _ in 0..9 {
                let a = r.f() * TAU;
                let d = v3(a.cos(), 0.0, a.sin());
                g.bar(t + v3(x, -0.005, z) + d * 0.06, t + v3(x, r.range(0.02, 0.07), z) + d * r.range(0.10, 0.16), 0.008, 0.002, 4);
            }
        }
    });
    b.interact(Interact::new("needle", "Pick up the needle", Verb::Listen(crate::words::NEEDLE), t + v3(-0.02, 0.50, 0.0), 0.14, 2.0));
    // His own list, which gives nothing away.
    let stand = Iso::yaw(v3(-0.1, f, -8.4), 0.0);
    b.solid("loft lectern", Support::Rests, |g| g.place(stand.p, stand.q, |g| {
        props::table(g, 0.72, 0.50, 0.86);
    }));
    let book = stand.p + v3(0.0, 0.861, 0.0);
    b.solid("his list", Support::Rests, |g| g.at(book, |g| props::open_book(g, 0.40, [0.05, 0.11, 0.08], 12)));
    b.interact(Interact::new("store-list", "Read the list", Verb::Read("store-list"), book + Vec3::Y * 0.04, 0.22, 2.3));
    // Everything else, which he has forgotten about.
    b.solid("under sheets", Support::Rests, |g| {
        for (x, z, a, hx, hz, h) in [(0.25f32, -1.35f32, 0.2f32, 0.34f32, 0.30f32, 1.75f32), (4.55, -9.75, -0.5, 0.44, 0.42, 1.02), (-6.45, -7.35, 0.05, 0.42, 0.52, 1.25), (1.35, -9.0, 0.7, 0.55, 0.24, 1.55)] {
            g.place(v3(x, f, z), Quat::from_rotation_y(a), |g| {
                sheet_over(g, hx, hz, h, 0.01);
                g.mat(Mat::Wood, TIMBER);
                g.boxy(v3(-hx * 0.8, 0.0, -hz * 0.8), v3(hx * 0.8, h - 0.02, hz * 0.8));
            });
        }
    });
    b.solid("loft crates", Support::Rests, |g| {
        for (x, z, s, up, a) in [(6.45f32, -0.95f32, 0.80f32, 0.0f32, 0.05f32), (5.55, -0.92, 0.70, 0.0, -0.10), (6.35, -0.98, 0.62, 0.80, 0.18), (-0.35, -11.1, 0.62, 0.0, 0.10), (-0.32, -11.1, 0.50, 0.62, -0.12), (5.0, -11.05, 0.72, 0.0, 0.08)] {
            let c = props::crate_box(s);
            g.place(v3(x, f + up + s * 0.5, z), Quat::from_rotation_y(a), |g| g.add(&c));
        }
    });
    b.solid("pictures", Support::Rests, |g| {
        // With their faces to the wall. He knows who they are of.
        for (k, (z, w, h)) in [(-3.55f32, 0.95f32, 1.25f32), (-4.05, 0.70, 0.95), (-3.35, 0.60, 0.72)].into_iter().enumerate() {
            g.place(v3(-X + 0.16 + 0.055 * k as f32 + h * 0.12, f, z), Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x(-0.13), |g| {
                g.mat(Mat::Wood, [0.50, 0.42, 0.31]);
                for (x0, x1, y0, y1) in [(-w * 0.5, w * 0.5, 0.0, 0.05), (-w * 0.5, w * 0.5, h - 0.05, h), (-w * 0.5, -w * 0.5 + 0.05, 0.05, h - 0.05), (w * 0.5 - 0.05, w * 0.5, 0.05, h - 0.05), (-0.025, 0.025, 0.05, h - 0.05)] {
                    g.boxy(v3(x0, y0, -0.015), v3(x1, y1, 0.018));
                }
                g.mat(Mat::Cloth, [0.42, 0.37, 0.27]);
                g.boxy(v3(-w * 0.5 + 0.02, 0.02, -0.02), v3(w * 0.5 - 0.02, h - 0.02, 0.004));
            });
        }
    });
    let boot = props::boot();
    b.solid("seven boots", Support::Rests, |g| {
        // Boots that are much too big, caked with seven different soils.
        g.place(v3(0.32, f, -11.1), Quat::from_rotation_y(0.3), |g| g.with(Affine3A::from_scale(Vec3::splat(1.9)), |g| boots(g, &boot, [0.20, 0.12, 0.07])));
    });
}
