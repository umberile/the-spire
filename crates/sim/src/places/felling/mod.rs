//! One clearing of the Felling, to be tried before the rest of it is built: a
//! beech wood in the middle of a gale that has stopped. Everything was half-way
//! through something. Touch it and it finishes; touch it again and it goes back.
//! `docs/FLOOR_IDEAS.md` says what the floor is for.
//!
//! -z is the way the sun is, and the way everybody is going.

pub mod folly;
pub mod haul;
pub mod crown;
pub mod fair;
pub mod house;
pub mod kit;
pub mod level;
pub mod mill;
pub mod rooms;
pub mod slip;
pub mod town;
pub mod well;
pub mod tree;
pub mod wood;

use crate::geo::*;
use crate::level::*;
use crate::places::gothic::shade;
use crate::places::greenwood::green::board;
use crate::places::vestibule::part;
use crate::rng::Rng;
use crate::world::World;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};
use wood::{lane, lie, WALL};

/// A late afternoon that was told to wait.
pub fn sky() -> Env {
    Env {
        sky: true,
        sun_dir: v3(-0.76, 0.235, -0.66).normalize(),
        sun: v3(1.0, 0.62, 0.30) * 5.4,
        zenith: v3(0.150, 0.255, 0.440),
        horizon: v3(0.86, 0.60, 0.35),
        glow: v3(0.86, 0.43, 0.15),
        ground: v3(0.34, 0.22, 0.12),
        cloud_lit: v3(1.0, 0.78, 0.55),
        cloud_dark: v3(0.44, 0.37, 0.40),
        cloud_cover: 0.42,
        ambient_up: v3(0.380, 0.400, 0.460),
        ambient_down: v3(0.300, 0.205, 0.125),
        mist: v3(0.74, 0.54, 0.36),
        mist_density: 0.0010,
        mist_height: 50.0,
        mist_base: 0.0,
        air: 7000.0,
        air_pow: 1.3,
        shafts: 0.0046,
        shaft_range: 60.0,
        exposure: 1.42,
        shadow_range: 80.0,
        // Not a breath.
        wind: 0.0,
        echo: 0.06,
        motes: 0.0,
        weather: 0.35,
        ..Default::default()
    }
}

/// A part that is only looked at.
#[allow(clippy::too_many_arguments)]
fn seen(w: &mut World, id: &'static str, pose: Iso, mesh: Mesh, motion: Motion, by: Drive, speed: f32, noise: Noise) -> usize {
    kit::seen(w, 0, id, pose, mesh, motion, by, speed, noise)
}

/// And one that is only walked into.
fn felt(w: &mut World, id: &'static str, pose: Iso, hull: Mesh, motion: Motion, by: Drive, speed: f32) -> usize {
    kit::felt(w, 0, id, pose, hull, motion, by, speed)
}
/// The whole floor, without the tower it is in.
pub fn build() -> World {
    let mut w = World { name: "felling", known: Art::ALL.to_vec(), ..Default::default() };
    let woods = clearing(&mut w);
    let haul = haul::build(&mut w, &woods);
    let slip = slip::build(&mut w, &woods);
    w.link((0, "on"), (haul, "back"));
    w.link((haul, "on"), (slip, "back"));
    let crown = crown::build(&mut w, &woods);
    let level = level::build(&mut w);
    w.link((slip, "on"), (crown, "back"));
    w.link((crown, "down"), (level, "up"));
    let mill = mill::build(&mut w, &woods);
    w.link((level, "on"), (mill, "back"));
    let town = town::build(&mut w, &woods);
    w.link((mill, "on"), (town, "back"));
    let house = house::build(&mut w, &woods);
    w.link((town, "window"), (house, "window"));
    let fair = fair::build(&mut w, &woods);
    w.link((house, "on"), (fair, "back"));
    let street = well::street(&mut w);
    w.link((fair, "well"), (street, "green"));
    w
}

fn clearing(w: &mut World) -> wood::Wood {
    let mut b = AreaBuilder::new("the-felling", "The Felling");
    kit::under_it(w, &mut b, 0, "glade", kit::hour);
    b.a.spawn = Iso::yaw(v3(lane(41.0), lie(lane(41.0), 41.0) + 0.02, 41.0), 0.0);
    b.a.floor = -24.0;
    b.a.deep = -8.0;
    b.a.turned = "The bank is steeper than it looked.";
    for (lo, hi) in [(v3(-130.0, -30.0, -160.0), v3(-15.5, 60.0, 130.0)), (v3(15.5, -30.0, -160.0), v3(130.0, 60.0, 130.0)), (v3(-15.5, -30.0, -160.0), v3(15.5, 60.0, -44.0)), (v3(-15.5, -30.0, 48.0), v3(15.5, 60.0, 130.0)), (v3(-15.5, 2.6, 24.0), v3(-6.0, 60.0, 48.0)), (v3(6.0, 2.6, 24.0), v3(15.5, 60.0, 48.0))] {
        b.a.beyond.push((lo, hi));
    }

    let all = wood::stand();
    b.solid("ground", Support::Shell, wood::land);
    b.solid("valley", Support::Shell, wood::beyond).far = true;
    b.solid("the cut", Support::Shell, wood::sides);
    b.ghost("stream", Support::Rests, wood::stream);
    b.ghost("roots", Support::Fixed, |g| wood::GLADE.roots(g, &all));
    b.rough("trunks", Support::Rests, |g| wood::GLADE.trunks(g, &all, &|i| if i == 0 { 8.4 } else { 3.4 }));
    b.solid("stumps", Support::Rests, |g| {
        let mut r = Rng::new(61);
        for (i, p) in [v2(-3.6, 9.2), v2(-9.4, 10.6), v2(3.9, 18.6), v2(-6.6, -21.4), v2(-8.8, -30.0), v2(8.6, -33.4), v2(-9.6, -36.4)].into_iter().enumerate() {
            wood::stump(g, v3(p.x, lie(p.x, p.y), p.y), [0.52, 0.46, 0.58, 0.55, 0.62, 0.50, 0.60][i], [0.52, 0.42, 0.50, 0.72, 0.46, 0.50, 0.44][i], 600 + i as u64);
        }
        // What stood in the view.
        for i in 0..60 {
            let n = r.range(5.0, 78.0);
            let p = v2(2.0 + r.s() * (10.0 + 0.3 * n), -40.0 - n);
            if p.y < -47.0 {
                wood::stump(g, v3(p.x, lie(p.x, p.y) - 0.05, p.y), r.range(0.42, 0.70), r.range(0.38, 0.6), 700 + i);
            }
        }
    });
    b.solid("cordwood", Support::Rests, |g| {
        let low = |x: f32| lie(x, WALL).min(lie(x, WALL + 0.5));
        wood::cordwood(g, -12.6, -1.78, WALL, 0.95, 3.45, &low, 62);
        wood::cordwood(g, 1.78, 12.6, WALL, 0.95, 3.45, &low, 63);
        g.mat(Mat::Beech, [0.85, 0.85, 0.80]);
        for x in [-1.80f32, 1.80] {
            for z in [WALL - 0.34, WALL, WALL + 0.34] {
                g.bar(v3(x, -1.5, z), v3(x * 1.02, 3.80, z), 0.075, 0.055, 9);
            }
        }
    });
    kit::way(&mut b, "on", Iso::yaw(ON, 0.0), false, 8.5, 9.0, 1800);
    gate(&mut b);
    bits(&mut b);
    camp(&mut b);

    w.areas.push(b.a);
    let woods = wood::wood(w);
    woods.plant(&wood::GLADE, w, 0, &all);
    wood::GLADE.loose(w, 0, (v2(-17.0, -44.0), v2(17.0, 45.0)), 13000, &|p| (p.y - wood::cut(p.x)).abs() < 6.6 || (p.y - WALL).abs() < 0.7);
    wood::bracken(w, 0, &|p| !wood::view(p) || p.y > -52.0);

    let mut b = AreaBuilder { a: std::mem::take(&mut w.areas[0]) };
    w.areas[0].name = "the-felling";
    bough(w, &mut b);
    hat(w);
    tree::build(w, &mut b);
    folly::build(w, &mut b);
    wait_for_him(w, &mut b);
    air(w);
    let me = v3(0.0, 0.0, 12.0);
    b.a.triggers.push(Trigger { id: "stopped", center: v3(0.0, 1.0, 36.0), half: v3(6.0, 3.0, 1.0), text: "Not a breath of wind, and every leaf in the lane is in the air.", checkpoint: false });
    b.a.triggers.push(Trigger { id: "glade", center: me + Vec3::Y, half: v3(12.0, 3.0, 9.0), text: "There was a gale. Nobody has told it that it may go on.", checkpoint: true });
    b.a.triggers.push(Trigger { id: "court", center: v3(0.0, 0.2, -21.0), half: v3(11.0, 2.0, 3.0), text: "", checkpoint: true });
    for (name, path) in [
        ("lane", vec![v3(lane(41.0), 0.0, 41.0), v3(lane(34.0), 0.0, 34.0), v3(lane(28.4), 0.0, 28.4)]),
        ("glade", vec![v3(lane(24.0), 0.0, 24.0), v3(0.0, 0.0, 17.0), v3(-3.0, 0.0, 12.0)]),
        ("court", vec![v3(-3.0, 0.0, -18.6), v3(-4.0, 0.0, -27.0), v3(-3.6, 0.0, -34.0)]),
    ] {
        b.opening(name, &path.into_iter().map(|p| v3(p.x, lie(p.x, p.z), p.z)).collect::<Vec<_>>());
    }
    w.areas[0] = b.finish();
    woods
}

/// The way on, at the far end of the court.
pub const ON: Vec3 = Vec3::new(-4.0, wood::COURT, -40.3);

/// A log in front of it, which has been told to lie still until he is ready.
fn wait_for_him(w: &mut World, b: &mut AreaBuilder) {
    let (r, long) = (0.80f32, 5.6f32);
    let pin = v3(ON.x - 3.0, lie(ON.x, -37.4) + r - 0.05, -37.3);
    let mut g = Geo::default();
    g.turn(PI * 0.5, |g| wood::billet(g, r, 0.0, long, 1805));
    let mut h = Geo::new(Mat::Beech);
    h.turn(PI * 0.5, |h| h.loft(2, Vec3::Y, false, true, 8, |i| Vec3::Z * long * i as f32, |_, k| Vec2::from_angle(TAU * (k as f32 + 0.5) / 8.0) * r));
    let k = kit::both(w, 0, "slewed log", Iso::new(pin, Quat::IDENTITY), g.mesh, h.mesh, Motion::Turn { axis: Vec3::Y, angle: -1.42 }, Drive::Flag("seated"), 0.7, Noise::Tree);
    w.stopped.push(Stopped { parts: vec![k], flag: "slewed", words: ["Let it roll", "Let it roll"], held: ("seated", "It rocks, and stays. There is a notice beside it that seems to be meant for it."), until: "seated", ..Default::default() });
    kit::notice(b, "wait", "Read the notice", "felling-wait", Iso::yaw(v3(-0.3, lie(-0.3, -36.6), -36.6), 0.15));
}

/// The way one came in by, shut.
fn gate(b: &mut AreaBuilder) {
    let at = Iso::yaw(v3(lane(44.2), lie(lane(44.2), 44.2), 44.2), 0.0);
    b.solid("field gate", Support::Rests, |g| g.place(at.p, at.q, |g| {
        g.mat(Mat::Wood, [0.66, 0.62, 0.54]);
        for x in [-2.3f32, 2.3] {
            g.bevel(v3(x - 0.10, -0.6, -0.10), v3(x + 0.10, 1.52, 0.10), 0.014);
        }
        for (i, y) in [0.22f32, 0.50, 0.78, 1.08].into_iter().enumerate() {
            g.bevel(v3(-2.22, y, -0.022), v3(2.22, y + 0.10 + 0.02 * (i == 3) as u8 as f32, 0.022), 0.006);
        }
        g.bar(v3(-2.1, 0.26, 0.045), v3(2.1, 1.14, 0.045), 0.034, 0.034, 6);
        g.mat(Mat::Iron, [0.25, 0.23, 0.22]);
        for y in [0.55f32, 1.14] {
            g.bevel(v3(-2.30, y - 0.022, 0.024), v3(-1.66, y + 0.022, 0.034), 0.004);
        }
    }));
    b.solid("gate stop", Support::Fixed, |g| g.boxy(at.p + v3(-3.6, 0.0, 0.35), at.p + v3(3.6, 4.0, 0.5))).unseen = true;
}

/// Things put down, and things that never got there.
fn bits(b: &mut AreaBuilder) {
    // The foreman's post.
    let post = v3(2.75, lie(2.75, 15.6), 15.6);
    let face = Iso::yaw(post + Vec3::Y * 1.42, 0.35);
    b.solid("notice post", Support::Rests, |g| {
        g.mat(Mat::Wood, [0.62, 0.54, 0.44]);
        g.place(post, face.q, |g| g.bevel(v3(-0.06, -0.5, -0.131), v3(0.06, 1.95, -0.011), 0.010));
    });
    board(b, "foreman's board", Iso::new(face.p, face.q), (0.62, 0.74), 0.056, "FOREMAN'S ORDERS\n\nKEEP YOUR HANDS\nOFF ANYTHING THAT\nHAS STOPPED\n\nTHAT MEANS FORCE\nAS WELL, PASCO", [0.86, 0.80, 0.68], [0.16, 0.10, 0.08]);
    b.interact(Interact::new("orders", "Read the orders", Verb::Read("felling-orders"), face.p, 0.40, 2.6).facing(face.q * Vec3::Z));
    // The day book, on the stump where he had his dinner.
    let at = v3(-6.6, lie(-6.6, -21.4) + 0.72 + 0.011, -21.4);
    b.solid("day book", Support::Rests, |g| g.place(at, Quat::from_rotation_y(0.9), |g| g.with(glam::Affine3A::from_scale(Vec3::splat(0.72)), |g| crate::places::props::open_book(g, 0.52, [0.34, 0.20, 0.12], 15))));
    b.interact(Interact::new("day-book", "Read the day book", Verb::Read("felling-book"), at + Vec3::Y * 0.05, 0.30, 2.4));
    // Two-man saw, half-way through a log, and nobody on either end of it.
    let (x, z) = (-9.0, 3.4);
    let y = lie(x, z);
    b.solid("sawn log", Support::Rests, |g| g.place(v3(x, y, z), Quat::from_rotation_y(0.5), |g| {
        g.mat(Mat::Beech, [0.95; 3]);
        for s in [-1.0f32, 1.0] {
            g.bevel(v3(s * 1.1 - 0.13, -0.25, -0.34), v3(s * 1.1 + 0.13, 0.22, 0.34), 0.03);
        }
        g.place(v3(0.0, 0.55, 0.0), Quat::from_rotation_y(PI * 0.5), |g| wood::billet(g, 0.34, -1.7, 1.7, 64));
    }));
    b.ghost("saw", Support::Floats, |g| g.place(v3(x, y + 0.78, z), Quat::from_rotation_y(0.5), |g| {
        g.mat(Mat::Iron, [0.62, 0.62, 0.64]);
        g.boxy(v3(-0.0022, -0.11, -0.95), v3(0.0022, 0.075, 0.70));
        for i in 0..40 {
            let z = -0.94 + i as f32 * 0.041;
            g.tri(v3(0.0024, -0.108, z), v3(0.0024, -0.140, z + 0.014), v3(0.0024, -0.108, z + 0.028));
            g.tri(v3(-0.0024, -0.108, z + 0.028), v3(-0.0024, -0.140, z + 0.014), v3(-0.0024, -0.108, z));
        }
        g.mat(Mat::Wood, [0.70, 0.52, 0.34]);
        for z in [-0.97f32, 0.72] {
            g.bar(v3(0.0, -0.16, z), v3(0.0, 0.24, z), 0.019, 0.017, 9);
        }
        // Dust, on its way down.
        g.mat(Mat::Wood, [1.15, 0.92, 0.62]);
        let mut r = Rng::new(65);
        for _ in 0..170 {
            let p = v3(0.05 * r.s(), -0.14 - r.f().powf(0.7) * 0.60, 0.50 + 0.22 * r.s());
            let s = r.range(0.003, 0.007);
            g.boxy(p - s, p + s);
        }
    }));
    // An axe in the air over a block, with the whole swing behind it.
    let (x, z) = (-4.9, 17.8);
    let y = lie(x, z);
    b.solid("chopping block", Support::Rests, |g| wood::stump(g, v3(x, y, z), 0.34, 0.44, 66));
    b.ghost("axe", Support::Floats, |g| g.place(v3(x + 0.05, y + 1.28, z + 0.52), Quat::from_rotation_y(0.2) * Quat::from_rotation_x(-0.62), |g| {
        g.mat(Mat::Wood, [0.74, 0.56, 0.36]);
        g.sweep(&ngon(8, 0.017, 0.0), &[v3(0.0, -0.02, 0.44), v3(0.0, 0.01, 0.20), v3(0.0, 0.0, -0.10), v3(0.0, 0.015, -0.40)], Vec3::Y, false, true);
        g.mat(Mat::Iron, [0.50, 0.50, 0.52]);
        g.place(v3(0.0, -0.01, -0.36), Quat::IDENTITY, |g| g.loft(4, Vec3::X, false, true, 4, |i| Vec3::NEG_Y * [-0.06f32, 0.02, 0.10, 0.17][i], |i, k| {
            let (a, b) = ([0.022f32, 0.020, 0.010, 0.0015][i], [0.035f32, 0.036, 0.055, 0.075][i]);
            [v2(-a, -b), v2(a, -b), v2(a, b), v2(-a, b)][k]
        }));
    }));
    b.solid("split logs", Support::Rests, |g| {
        let mut r = Rng::new(67);
        for i in 0..16 {
            let (px, pz) = (x + 1.3 + 0.20 * (i % 6) as f32 + 0.1 * (i / 6) as f32, z + 0.4);
            let p = v3(px, lie(px, pz) + 0.08 + 0.155 * (i / 6) as f32, pz);
            let _ = r.f();
            g.at(p, |g| wood::billet(g, 0.085, -0.26, 0.26, i));
        }
    });
}

/// Where they had their dinner, or were about to.
fn camp(b: &mut AreaBuilder) {
    use crate::places::props::{boot, coat};
    let c = v2(-5.0, -26.2);
    let on = |x: f32, z: f32| v3(x, lie(x, z), z);
    b.solid("log seats", Support::Rests, |g| {
        for (i, a) in [0.5f32, 1.75, 2.9, 4.3].into_iter().enumerate() {
            let p = on(c.x + a.cos() * 1.75, c.y + a.sin() * 1.75);
            let l = 0.62 + 0.1 * i as f32;
            g.place(p + Vec3::Y * 0.20, Quat::from_rotation_y(-a), |g| wood::billet(g, 0.23, -l, l, 93 + i as u64));
        }
    });
    b.solid("the hearth", Support::Rests, |g| {
        let mut r = Rng::new(91);
        for i in 0..11 {
            let a = TAU * i as f32 / 11.0;
            let p = on(c.x + a.cos() * 0.52, c.y + a.sin() * 0.52);
            let m = crate::places::figures::boulder(920 + i % 4);
            g.place(p + Vec3::Y * 0.05, Quat::from_rotation_y(r.f() * TAU), |g| g.with(glam::Affine3A::from_scale(Vec3::splat(r.range(0.24, 0.32))), |g| g.add(&m)));
        }
        g.mat(Mat::Ash, [0.55, 0.53, 0.51]);
        g.at(on(c.x, c.y), |g| g.lathe(&[v2(0.46, -0.03), v2(0.36, 0.045), v2(0.0, 0.09)], 18));
        g.mat(Mat::Bark, [0.10, 0.09, 0.09]);
        for i in 0..5 {
            let a = 1.2 * i as f32;
            let p = on(c.x, c.y) + Vec3::Y * 0.10;
            g.bar(p + v3(a.cos(), 0.0, a.sin()) * 0.36, p + v3(-a.cos() * 0.06, 0.14, -a.sin() * 0.06), 0.036, 0.028, 7);
        }
    });
    // Tea for one of them, which has got as far as the mug.
    let mug = on(-6.75, -24.4) + Vec3::Y * 0.40;
    b.solid("mug block", Support::Rests, |g| wood::stump(g, on(-6.75, -24.4), 0.26, 0.392, 92));
    b.solid("mug", Support::Rests, |g| g.at(mug, |g| {
        g.mat(Mat::Iron, [0.80, 0.82, 0.84]);
        g.lathe(&[v2(0.0, 0.0), v2(0.042, 0.0), v2(0.046, 0.006), v2(0.046, 0.088), v2(0.042, 0.088), v2(0.042, 0.050), v2(0.0, 0.050)], 20);
        g.sweep(&ngon(7, 0.006, 0.0), &[v3(0.045, 0.072, 0.0), v3(0.075, 0.064, 0.0), v3(0.078, 0.034, 0.0), v3(0.045, 0.020, 0.0)], Vec3::Z, false, false);
    }));
    b.ghost("kettle", Support::Floats, |g| {
        let spout = mug + v3(-0.005, 0.40, 0.0);
        g.place(spout + v3(-0.27, 0.13, 0.0), Quat::from_rotation_z(-0.70), |g| {
            g.mat(Mat::Iron, [0.17, 0.17, 0.18]);
            g.lathe(&[v2(0.0, -0.10), v2(0.115, -0.10), v2(0.140, -0.07), v2(0.135, 0.02), v2(0.095, 0.085), v2(0.05, 0.10), v2(0.05, 0.11), v2(0.0, 0.122)], 26);
            g.at(Vec3::Y * 0.12, |g| g.lathe(&[v2(0.0, 0.0), v2(0.014, 0.0), v2(0.018, 0.018), v2(0.0, 0.03)], 10));
            g.bar(v3(0.11, -0.03, 0.0), v3(0.235, 0.085, 0.0), 0.030, 0.015, 9);
            let hoop: Vec<Vec3> = (0..=12).map(|i| { let a = PI * i as f32 / 12.0; v3(0.115 * a.cos(), 0.06 + 0.17 * a.sin(), 0.0) }).collect();
            g.sweep(&ngon(7, 0.007, 0.0), &hoop, Vec3::Z, false, true);
        });
        // What is coming out of it, and the steam over the mug.
        g.mat(Mat::Wax, [0.34, 0.15, 0.05]);
        g.bar(spout + v3(0.0, 0.01, 0.0), mug + v3(0.004, 0.05, 0.0), 0.0065, 0.0035, 8);
    });
    // Coats on the posts of the gap, and boots under one of them.
    for (i, (x, seed)) in [(-1.80f32, 3.0f32), (1.80, 8.0)].into_iter().enumerate() {
        let m = coat(seed, 1.02);
        b.ghost(if i == 0 { "a coat" } else { "another coat" }, Support::Fixed, |g| g.place(v3(x, 1.18, WALL - 0.47), Quat::from_rotation_y(PI), |g| {
            g.mat(Mat::Cloth, if i == 0 { [0.16, 0.18, 0.13] } else { [0.26, 0.15, 0.09] });
            g.add_dyed(&m);
        }));
    }
    let pair = boot();
    for s in [-1.0f32, 1.0] {
        let p = on(-2.35 + 0.085 * s, -18.0) - Vec3::Y * 0.01;
        b.solid("boots", Support::Rests, |g| g.place(p, Quat::from_rotation_y(PI + 0.12 * s), |g| {
            g.mat(Mat::Leather, [0.16, 0.10, 0.065]);
            g.add_dyed(&pair);
        }));
    }
}

/// The first thing in the way: a bough, torn off and half-way to the ground.
fn bough(w: &mut World, b: &mut AreaBuilder) {
    let z = 26.2;
    let (x, y) = (lane(z), lie(lane(z), z));
    let limb = [v3(-2.7, 0.55, 0.3), v3(-1.1, 0.12, 0.0), v3(0.7, 0.0, 0.1), v3(2.5, 0.38, -0.3)];
    let mut g = Geo::new(Mat::Beech);
    g.loft(4, Vec3::Y, false, true, 10, |i| limb[i], |i, k| Vec2::from_angle(TAU * k as f32 / 10.0) * [0.17f32, 0.145, 0.11, 0.05][i]);
    g.mat(Mat::Wood, [1.1, 0.88, 0.60]);
    let mut r = Rng::new(68);
    for _ in 0..12 {
        let p = limb[0] + v3(0.02, r.s() * 0.11, r.s() * 0.11);
        g.bar(p, p + v3(-r.range(0.10, 0.34), r.s() * 0.07, r.s() * 0.07), 0.026, 0.004, 4);
    }
    g.mat(Mat::Beech, [1.0; 3]);
    let mut f = Foliage::default();
    for i in 0..26 {
        let t = 0.12 + 0.88 * (i as f32 + r.f()) / 26.0;
        let k = (t * 3.0).min(2.999);
        let p = limb[k as usize].lerp(limb[k as usize + 1], k.fract());
        let d = (v3(0.45, r.range(-0.25, 1.0), r.s() * 1.4)).normalize() * r.range(0.7, 1.45);
        g.bar(p, p + d, 0.030, 0.006, 5);
        let c = r.range(0.75, 1.15);
        let turned = wood::TURNED[i % 3];
        for j in 0..16 {
            f.tint = shade(turned, c * r.range(0.8, 1.15));
            f.open = r.range(0.5, 0.9);
            let q = p + d * (0.25 + 0.75 * j as f32 / 16.0);
            f.hang(q, (d.normalize() + wood::about(&mut r) * 0.8).normalize(), wood::about(&mut r), (Vec3::Y + d * 0.5).normalize(), r.range(0.42, 0.72), 0.06, Leaf::BOUGH + i % 2);
        }
    }
    let hung = Iso::new(v3(x, y + 1.28, z), Quat::from_rotation_y(0.16) * Quat::from_rotation_z(0.20));
    let k = seen(w, "bough", hung, g.mesh, Motion::Slide(v3(-0.25, -1.30, -0.1)), Drive::Flag("bough"), 2.4, Noise::Leaves);
    let (first, n) = w.grow(f, 69);
    b.a.groves.push(Grove { name: "bough", wood: None, bare: 40.0, leaves: (first, n), reach: 18.0, inst: vec![(Iso::ID, 1.0, 1.0)], on: Some(k) });
    let mut g = Geo::new(Mat::Beech);
    g.boxy(v3(-3.2, -0.9, -0.42), v3(3.2, 1.9, 0.42));
    let hull = felt(w, "bough-stop", hung, g.mesh, Motion::Slide(Vec3::NEG_Y * 5.0), Drive::Flag("bough"), 3.0);
    w.stopped.push(Stopped { parts: vec![hull], flag: "bough", words: ["Let it fall", "Send it back up"], held: ("", ""), under: vec![], mind: "", until: "seated", ..Default::default() });
    w.parts[k].solid = false;
}

/// A cloud so wide: flat underneath, and heaped up on top.
fn cloud(s: f32, seed: u64) -> Mesh {
    use crate::sdf::*;
    let mut r = Rng::new(seed);
    let lobes: Vec<(Vec3, Vec3)> = (0..11).map(|i| {
        let a = TAU * i as f32 / 7.0 + r.s() * 0.3;
        let (out, up, k) = if i < 7 { (r.range(0.62, 1.0), r.range(0.0, 0.16), r.range(0.34, 0.50)) } else { (r.range(0.10, 0.42), r.range(0.34, 0.56), r.range(0.36, 0.48)) };
        (v3(a.cos() * out * 1.15, up, a.sin() * out * 0.62) * s, v3(1.0, 0.88, 0.95) * k * s)
    }).collect();
    let f = move |p: Vec3| {
        let body = ellipsoid(p, v3(0.0, 0.10, 0.0) * s, v3(0.95, 0.42, 0.55) * s);
        let d = lobes.iter().fold(body, |d, (c, k)| smin(d, ellipsoid(p, *c, *k), 0.10 * s));
        smax(d, -(p.y + 0.16 * s), 0.16 * s)
    };
    sculpt(v3(-1.8, -0.4, -1.3) * s, v3(1.8, 1.3, 1.3) * s, 0.095 * s, Mat::Plaster, [0.93, 0.92, 0.94], &f)
}

/// On its way off somebody's head, with a little weather still in it.
fn hat(w: &mut World) {
    let mut g = Geo::new(Mat::Cloth);
    g.mat(Mat::Cloth, [0.045, 0.042, 0.050]);
    let out = [v2(0.115, 0.0), v2(0.20, 0.012), v2(0.232, 0.034), v2(0.20, 0.022), v2(0.126, 0.018), v2(0.118, 0.06), v2(0.122, 0.20), v2(0.140, 0.335), v2(0.132, 0.345), v2(0.0, 0.348)];
    g.lathe(&out, 30);
    g.lathe(&[v2(0.0, 0.325), v2(0.126, 0.322), v2(0.110, 0.19), v2(0.106, 0.05), v2(0.115, 0.0)], 30);
    g.mat(Mat::Brocade, [0.30, 0.10, 0.12]);
    g.lathe(&[v2(0.1215, 0.024), v2(0.1235, 0.03), v2(0.1235, 0.074), v2(0.1215, 0.08)], 30);
    // Round an unseen pin beside the stump, so that it comes down brim first.
    let top = v3(-3.6, lie(-3.6, 9.2) + 0.535, 9.2);
    let arm = 1.55;
    let mut m = g.mesh;
    m.verts.iter_mut().for_each(|v| v.pos[0] -= arm);
    let over = -0.95f32;
    let pin = Iso::new(top + Vec3::X * arm, Quat::from_rotation_z(over));
    let k = part(w, "hat", 0, pin, m, Motion::Turn { axis: Vec3::Z, angle: -over }, Drive::Flag("hat"), 1.7, Noise::None);
    w.parts[k].flies = true;
    // Small clouds, of the sort one could sit on, falling out of it.
    let mouth = pin.point(v3(-arm, 0.0, 0.0));
    let mut g = Geo::new(Mat::Plaster);
    for (i, (at, s)) in [(v3(-0.10, -0.08, 0.01), 0.085), (v3(-0.36, -0.26, 0.10), 0.115), (v3(-0.70, -0.60, 0.26), 0.16)].into_iter().enumerate() {
        g.mat(Mat::Plaster, [1.0; 3]);
        let m = cloud(s, 71 + i as u64);
        g.at(mouth + at, |g| g.add(&m));
    }
    let c = seen(w, "hat-clouds", Iso::ID, g.mesh, Motion::Slide(v3(-0.25, -0.62, 0.62)), Drive::Flag("hat"), 0.9, Noise::None);
    w.stopped.push(Stopped { parts: vec![k, c], flag: "hat", words: ["Let it land", "Send it back up"], held: ("", ""), under: vec![], mind: "", until: "seated", ..Default::default() });
}

/// Everything in the air, until he has sat down.
fn air(w: &mut World) {
    let clear = |p: Vec3| !(p.x > 1.4 && p.x < 8.4 && p.z < -19.0 && p.z > -26.4);
    let boxes: [(&str, Vec3, Vec3, usize); 9] = [
        ("air-lane", v3(-5.0, -1.0, 24.0), v3(5.0, 9.0, 44.0), 620),
        ("air-lane-high", v3(-9.0, 7.0, 18.0), v3(9.0, 19.0, 46.0), 700),
        ("air-west", v3(-12.0, -1.0, 2.0), v3(0.0, 12.0, 23.0), 800),
        ("air-east", v3(0.0, -1.0, 2.0), v3(12.0, 12.0, 23.0), 800),
        ("air-cut-west", v3(-16.0, -9.0, -12.0), v3(0.0, 14.0, 2.0), 800),
        ("air-cut-east", v3(0.0, -9.0, -12.0), v3(16.0, 14.0, 2.0), 800),
        ("air-court-west", v3(-12.0, -2.0, -28.0), v3(0.0, 17.0, -12.0), 900),
        ("air-court-east", v3(0.0, -2.0, -28.0), v3(12.0, 17.0, -12.0), 800),
        ("air-far", v3(-14.0, -2.0, -42.0), v3(12.0, 18.0, -28.0), 800),
    ];
    for (i, (id, lo, hi, n)) in boxes.into_iter().enumerate() {
        let m = wood::aloft(lie, lo, hi, n, 80 + i as u64, &clear);
        let fall = v3(-4.0, -(hi.y - lo.y) - 1.5, -5.0);
        seen(w, id, Iso::ID, m, Motion::Slide(fall), Drive::Flag("seated"), 0.19 - 0.012 * (i % 4) as f32, if i == 6 { Noise::Leaves } else { Noise::None });
    }
    // A flock that had just gone up.
    let mut r = Rng::new(90);
    for (i, id) in ["flock-0", "flock-1", "flock-2", "flock-3"].into_iter().enumerate() {
        let mut g = Geo::new(Mat::Cloth);
        for _ in 0..13 {
            let t = r.f();
            let c = v3(-4.0, 12.0, -3.0) + v3(-13.0, 15.0, -15.0) * t + v3(r.s() * 5.0, r.s() * 2.5, r.s() * 5.0);
            let way = v3(-0.6 + r.s() * 0.3, 0.45 + 0.3 * r.f(), -0.7 + r.s() * 0.3).normalize();
            rook(&mut g, c, way, r.range(-0.9, 1.1), r.range(0.9, 1.15));
        }
        let to = v3(-62.0 - 9.0 * i as f32, 34.0 + 5.0 * i as f32, -74.0);
        let k = seen(w, id, Iso::ID, g.mesh, Motion::Slide(to), Drive::Flag("seated"), 0.16 + 0.015 * i as f32, Noise::None);
        w.parts[k].flies = true;
    }
}

/// A rook, a wing's stroke into going somewhere else.
fn rook(g: &mut Geo, at: Vec3, way: Vec3, beat: f32, size: f32) {
    let side = way.cross(Vec3::Y).normalize();
    let up = side.cross(way);
    let p = |x: f32, y: f32, z: f32| at + (side * x + up * y + way * z) * size;
    g.mat(Mat::Cloth, [0.030, 0.030, 0.038]);
    let body = [(-0.26f32, 0.006f32), (-0.16, 0.045), (0.0, 0.075), (0.13, 0.060), (0.20, 0.040), (0.255, 0.036), (0.30, 0.016), (0.36, 0.003)];
    g.loft(body.len(), up, false, false, 7, |i| p(0.0, if i > 4 { 0.02 } else { 0.0 }, body[i].0), |i, k| Vec2::from_angle(TAU * k as f32 / 7.0) * body[i].1 * size);
    for s in [1.0f32, -1.0] {
        let wing = |u: f32| { let a = beat * u.powf(0.8); (s * 0.44 * u * a.cos().abs().max(0.25), 0.05 + 0.44 * u * a.sin()) };
        let ribs: [(f32, f32, f32); 5] = [(0.06, 0.13, -0.10), (0.35, 0.16, -0.13), (0.62, 0.13, -0.15), (0.85, 0.05, -0.17), (1.0, -0.06, -0.13)];
        for q in ribs.windows(2) {
            let ((x0, y0), (x1, y1)) = (wing(q[0].0), wing(q[1].0));
            let c = [p(x0, y0, q[0].1), p(x1, y1, q[1].1), p(x1, y1 - 0.01, q[1].2), p(x0, y0 - 0.01, q[0].2)];
            g.quad(c[0], c[1], c[2], c[3]);
            g.quad(c[3], c[2], c[1], c[0]);
        }
    }
    let t = [p(-0.03, 0.0, -0.20), p(0.03, 0.0, -0.20), p(0.085, 0.01, -0.40), p(-0.085, 0.01, -0.40)];
    g.quad(t[0], t[1], t[2], t[3]);
    g.quad(t[3], t[2], t[1], t[0]);
}
