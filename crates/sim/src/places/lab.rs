//! The test room: every hard thing the engine must do, in one place.

use super::{props, tower};
use crate::geo::*;
use crate::level::*;
use crate::rng::Rng;
use crate::world::World;
use glam::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};

pub const HX: f32 = 7.0;
pub const HZ: f32 = 5.0;
pub const H: f32 = 7.0;
/// Radius of the bend where floor becomes wall and wall becomes ceiling.
pub const BEND: f32 = 2.7;
pub const STRIP_W: f32 = 2.6;
pub const STRIP_Z: f32 = -2.4;
const T: f32 = 0.6;
const ARCH: Hole = Hole { x: 0.0, w: 1.7, sill: 0.0, spring: 1.9, rise: 1.3 };

pub fn build() -> World {
    let mut b = AreaBuilder::new("lab", "The Plumb Room");
    let stone = [0.74, 0.70, 0.64];

    b.a.env = Env {
        sun_dir: v3(0.62, 0.36, 0.74).normalize(),
        sun: v3(1.0, 0.62, 0.33) * 6.0,
        sky: true,
        zenith: v3(0.10, 0.13, 0.19),
        horizon: v3(0.30, 0.29, 0.30),
        glow: v3(1.0, 0.52, 0.22) * 0.45,
        ground: v3(0.09, 0.08, 0.075),
        cloud_lit: v3(0.80, 0.52, 0.36),
        cloud_dark: v3(0.11, 0.12, 0.15),
        cloud_cover: 0.35,
        ambient_up: v3(0.34, 0.38, 0.46),
        ambient_down: v3(0.20, 0.17, 0.14),
        mist: v3(0.27, 0.25, 0.25),
        mist_density: 0.0012,
        mist_height: 90.0,
        mist_base: -60.0,
        air: 3600.0,
        air_pow: 1.55,
        shafts: 0.012,
        shaft_range: 16.0,
        exposure: 1.25,
        shadow_range: 40.0,
        wind: 0.4,
        water: 0.0,
        echo: 0.6,
        weather: 0.35,
        motes: 1.0,
        night: 0.0,
        stars: 0.0,
        sea: None,
        under: None,
    };
    b.a.zones.push(Zone {
        name: "hall",
        center: v3(0.0, H * 0.5, 0.0),
        half: v3(HX + 0.3, H * 0.5 + 0.3, HZ + 0.3),
        yaw: 0.0,
        sky: 0.30,
        echo: 0.6,
        fill: v3(0.012, 0.011, 0.010),
        soft: 0.6,
        hush: 0.0,
    });
    b.a.zones.push(Zone {
        name: "cell",
        center: v3(-1.5, 1.5, HZ + T + 1.6),
        half: v3(1.6, 1.6, 1.75),
        yaw: 0.0,
        sky: 0.0,
        echo: 0.3,
        fill: v3(0.004, 0.004, 0.005),
        soft: 0.4,
        hush: 0.0,
    });

    // Shell. The floor and ceiling run on under and over the walls.
    b.solid("floor", Support::Shell, |g| {
        g.split = 2.5;
        g.mat(Mat::Tile, [0.62, 0.58, 0.54]);
        g.boxy(v3(-HX - T, -0.5, -HZ - T), v3(HX + T, 0.0, HZ + T));
    });
    b.solid("ceiling", Support::Shell, |g| {
        g.split = 2.5;
        g.mat(Mat::Carved, stone);
        g.boxy(v3(-HX - T, H, -HZ - T), v3(HX + T, H + 0.5, HZ + T));
    });
    let window = Hole { x: -0.6, w: 3.4, sill: 1.0, spring: 3.6, rise: 1.45 };
    b.solid("east wall", Support::Shell, |g| {
        g.mat(Mat::Ashlar, stone);
        g.split = 2.0;
        // Wall coordinates run along z; its front faces into the room.
        g.place(v3(HX + T * 0.5, 0.0, 0.0), Quat::from_rotation_y(-FRAC_PI_2), |g| {
            g.wall(-HZ - T, HZ + T, 0.0, H, T, &[window]);
            g.mat(Mat::Carved, stone);
            g.arch_trim(window, T * 0.5, &trim_section(0.0, 0.22, 0.12), 20);
            g.boxy(v3(window.x - 2.0, window.sill - 0.14, T * 0.5), v3(window.x + 2.0, window.sill, T * 0.5 + 0.22));
            for k in [-1.0f32, 1.0] {
                let x = window.x + k * window.w / 6.0;
                g.bar(v3(x, window.sill, 0.0), v3(x, window.spring + 2.05, 0.0), 0.055, 0.045, 10);
            }
            g.boxy(v3(window.x - 1.7, window.spring - 0.06, -0.05), v3(window.x + 1.7, window.spring + 0.06, 0.05));
        });
    });
    b.solid("west wall", Support::Shell, |g| {
        g.mat(Mat::Ashlar, stone);
        g.split = 2.0;
        g.place(v3(-HX - T * 0.5, 0.0, 0.0), Quat::from_rotation_y(FRAC_PI_2), |g| g.wall(-HZ - T, HZ + T, 0.0, H, T, &[]));
    });
    b.solid("north wall", Support::Shell, |g| {
        g.mat(Mat::Ashlar, stone);
        g.split = 2.0;
        g.at(v3(0.0, 0.0, -HZ - T * 0.5), |g| g.wall(-HX, HX, 0.0, H, T, &[]));
    });
    let cell_door = Hole { x: 1.5, w: 1.3, sill: 0.0, spring: 1.75, rise: 1.3 };
    b.solid("south wall", Support::Shell, |g| {
        g.mat(Mat::Ashlar, stone);
        g.split = 2.0;
        g.place(v3(0.0, 0.0, HZ + T * 0.5), Quat::from_rotation_y(PI), |g| {
            g.wall(-HX, HX, 0.0, H, T, &[cell_door]);
            g.mat(Mat::Carved, stone);
            g.arch_trim(cell_door, T * 0.5, &trim_section(0.0, 0.18, 0.10), 14);
        });
    });
    b.opening("cell door", &[v3(-1.5, 0.0, HZ - 1.5), v3(-1.5, 0.0, HZ + T + 1.6)]);

    // The cell: too dark to read in without a flame.
    b.solid("cell", Support::Shell, |g| {
        let (x0, x1, z0, z1) = (-3.1, 0.1, HZ + T, HZ + T + 3.3);
        g.mat(Mat::Tile, [0.45, 0.43, 0.42]);
        g.boxy(v3(x0 - 0.4, -0.5, z0), v3(x1 + 0.4, 0.0, z1 + 0.4));
        g.mat(Mat::Rubble, [0.52, 0.50, 0.47]);
        g.boxy(v3(x0 - 0.4, 0.0, z0), v3(x0, 3.1, z1 + 0.4));
        g.boxy(v3(x1, 0.0, z0), v3(x1 + 0.4, 3.1, z1 + 0.4));
        g.boxy(v3(x0, 0.0, z1), v3(x1, 3.1, z1 + 0.4));
        g.boxy(v3(x0 - 0.4, 3.1, z0), v3(x1 + 0.4, 3.5, z1 + 0.4));
    });
    b.solid("cell shelf", Support::Fixed, |g| {
        g.mat(Mat::Carved, stone);
        g.bevel(v3(-2.3, 0.95, HZ + T + 3.0), v3(-0.7, 1.05, HZ + T + 3.3), 0.012);
        for x in [-2.1f32, -0.9] {
            g.boxy(v3(x - 0.05, 0.70, HZ + T + 3.1), v3(x + 0.05, 0.95, HZ + T + 3.3));
        }
    });
    b.solid("cell plaque", Support::Fixed, |g| {
        g.mat(Mat::Slate, [0.34, 0.35, 0.38]);
        g.bevel(v3(-2.3, 1.45, HZ + T + 3.26), v3(-0.7, 2.05, HZ + T + 3.32), 0.012);
    });
    b.a.signs.push(Sign {
        text: "WHAT IS READ BY\nBORROWED LIGHT\nIS STILL READ",
        pose: Iso::yaw(v3(-1.5, 1.75, HZ + T + 3.256), PI),
        w: 1.5,
        h: 0.52,
        size: 0.115,
        ink: [0.74, 0.62, 0.36],
        ..Default::default()
    });
    b.a.interacts.push(Interact {
        id: "cell-plaque",
        verb: Verb::Read("lab-plaque"),
        prompt: "Read the slate",
        pos: v3(-1.5, 1.75, HZ + T + 3.25),
        size: 0.55,
        reach: 2.6,
        dark: true,
        when: "",
        until: "",
        side: Vec3::ZERO,
    });

    // The plumb strip: floor, bend, wall, bend, ceiling, in one ribbon.
    let strip = strip_profile();
    let p = b.solid("plumb strip", Support::Fixed, |g| {
        let (z0, z1) = (STRIP_Z - STRIP_W * 0.5, STRIP_Z + STRIP_W * 0.5);
        for w in strip.windows(2) {
            let (a, c) = (w[0], w[1]);
            let lane = |g: &mut Geo, z0: f32, z1: f32, m: Mat, t: [f32; 3]| {
                g.mat(m, t);
                g.quad(v3(a.x, a.y, z1), v3(a.x, a.y, z0), v3(c.x, c.y, z0), v3(c.x, c.y, z1));
            };
            let s = [0.30, 0.31, 0.34];
            lane(g, z0, z0 + 0.10, Mat::Gilt, props::BRASS);
            lane(g, z0 + 0.10, STRIP_Z - 0.06, Mat::Slate, s);
            lane(g, STRIP_Z - 0.06, STRIP_Z + 0.06, Mat::Gilt, props::BRASS);
            lane(g, STRIP_Z + 0.06, z1 - 0.10, Mat::Slate, s);
            lane(g, z1 - 0.10, z1, Mat::Gilt, props::BRASS);
        }
    });
    p.plumb = true;
    // The masonry that fills behind the ribbon, so its bends are not hollow.
    b.solid("strip haunches", Support::Fixed, |g| {
        g.mat(Mat::Carved, stone);
        for (z, s) in [(STRIP_Z - STRIP_W * 0.5, -1.0f32), (STRIP_Z + STRIP_W * 0.5, 1.0)] {
            for w in strip.windows(2) {
                let (a, c) = (v3(w[0].x, w[0].y, z), v3(w[1].x, w[1].y, z));
                for corner in [v3(-HX, 0.0, z), v3(-HX, H, z)] {
                    if (a.y + c.y) * 0.5 < H * 0.5 && corner.y > 0.0 || (a.y + c.y) * 0.5 >= H * 0.5 && corner.y == 0.0 {
                        continue;
                    }
                    if s > 0.0 {
                        g.tri(corner, a, c);
                    } else {
                        g.tri(corner, c, a);
                    }
                }
            }
        }
    });

    // A quiet corner on the ceiling.
    b.solid("ceiling table", Support::Hangs, |g| {
        g.place(v3(2.4, H, 2.6), Quat::from_rotation_x(PI), |g| {
            props::table(g, 1.3, 0.7, 0.76);
            g.at(v3(0.35, 0.76, 0.0), |g| {
                props::candle(g, 0.03, 0.16);
            });
            g.at(v3(-0.25, 0.76, 0.05), |g| props::papers(g, 0.22, 0.30, 4));
        });
    });
    b.a.interacts.push(Interact {
        id: "ceiling-note",
        verb: Verb::Read("lab-ceiling"),
        prompt: "Read the note",
        pos: v3(2.15, H - 0.78, 2.55),
        size: 0.24,
        reach: 2.6,
        dark: false,
        when: "",
        until: "",
        side: Vec3::ZERO,
    });

    // The freestanding doorway. From behind it is only a doorway.
    let arch_at = Iso::yaw(v3(1.0, 0.0, -1.2), 0.35);
    b.solid("arch", Support::Rests, |g| {
        g.place(arch_at.p, arch_at.q, |g| props::stone_arch(g, ARCH, 0.42, 0.5, [0.80, 0.76, 0.68]))
    });
    b.portal("arch", arch_at, ARCH);
    b.opening("arch", &[arch_at.point(v3(0.0, 0.0, 2.0)), arch_at.point(v3(0.0, 0.0, -2.0))]);

    // Furniture on the floor.
    b.solid("bench", Support::Rests, |g| g.at(v3(4.6, 0.0, 3.4), |g| props::table(g, 1.8, 0.8, 0.82)));
    b.solid("bench papers", Support::Rests, |g| g.at(v3(4.2, 0.82, 3.5), |g| props::papers(g, 0.22, 0.30, 5)));
    b.a.interacts.push(Interact {
        id: "bench-note",
        verb: Verb::Read("lab-bench"),
        prompt: "Read the page",
        pos: v3(4.2, 0.84, 3.5),
        size: 0.22,
        reach: 2.6,
        dark: false,
        when: "",
        until: "",
        side: Vec3::ZERO,
    });
    // A tall candle stand by the cell, unlit.
    let stand = v3(-3.8, 0.0, 4.2);
    b.solid("candle stand", Support::Rests, |g| {
        g.at(stand, |g| {
            g.mat(Mat::Iron, [0.30, 0.29, 0.28]);
            g.lathe(&[v2(0.0, 0.0), v2(0.20, 0.0), v2(0.19, 0.03), v2(0.03, 0.06), v2(0.022, 1.16), v2(0.09, 1.20), v2(0.09, 1.22), v2(0.0, 1.22)], 16);
            g.at(v3(0.0, 1.22, 0.0), |g| {
                props::candle(g, 0.035, 0.22);
            });
        });
    });

    // The tower, seen through the window: seventeen kilometres of it.
    let t = b.ghost("the spire", Support::Floats, |g| tower::build(g, v3(760.0, -70.0, -40.0), 46.0, false));
    t.far = true;
    let land = b.ghost("far ground", Support::Shell, |g| {
        g.mat(Mat::Earth, [0.36, 0.33, 0.30]);
        let mut r = Rng::new(3);
        let n = 40;
        for i in 0..n {
            for j in 0..n {
                let f = |i: usize, j: usize| {
                    let (x, z) = ((i as f32 / n as f32 - 0.35) * 7000.0, (j as f32 / n as f32 - 0.5) * 7000.0);
                    let far = (x * x + z * z).sqrt();
                    let hill = crate::rng::fbm2(v2(x, z) / 900.0, 5, 4) * 260.0 * crate::rng::smooth(700.0, 2600.0, far);
                    v3(x, -72.0 + hill.max(-20.0), z)
                };
                g.tint = [0.34 + 0.05 * r.f(), 0.32, 0.29];
                g.quad(f(i, j + 1), f(i + 1, j + 1), f(i + 1, j), f(i, j));
            }
        }
    });
    land.far = true;
    // The crag the room stands on.
    b.solid("crag", Support::Shell, |g| {
        g.mat(Mat::Rock, [0.5, 0.47, 0.44]);
        g.taper(&ngon(9, 26.0, 0.3), -74.0, -0.5, 0.42, v2(0.0, 0.0));
    });

    b.a.spawn = Iso::yaw(v3(-0.4, 0.0, 3.9), 0.0);
    b.a.floor = -8.0;
    b.a.triggers.push(Trigger {
        id: "lab-ceiling-reached",
        center: v3(0.0, H - 1.0, 0.0),
        half: v3(HX, 0.6, HZ),
        text: "The room has not turned over. You have.",
        checkpoint: true,
    });

    let court = court();
    let mut w = World { name: "lab", areas: vec![b.finish(), court.finish()], known: Art::ALL.to_vec(), ..Default::default() };
    w.link((0, "arch"), (1, "gate"));

    w.meshes.push(props::crate_box(0.62));
    w.meshes.push(props::chamberstick());
    let small = Vec3::splat(0.31);
    for (id, at, a) in [
        ("crate-1", v3(3.0, 0.31, 1.2), 0.3),
        ("crate-2", v3(3.9, 0.31, 0.7), -0.2),
        ("crate-3", v3(3.45, 0.93, 0.95), 0.1),
    ] {
        w.bodies.push(BodyDef { id, name: "crate", area: 0, pose: Iso::yaw(at, a), half: small, mass: 14.0, mesh: 0, sound: Mat::Wood });
    }
    w.bodies.push(BodyDef {
        id: "candle",
        name: "candle",
        area: 0,
        pose: Iso::yaw(v3(5.0, 0.82 + 0.10, 3.3), 0.6),
        half: v3(0.075, 0.10, 0.075),
        mass: 0.7,
        mesh: 1,
        sound: Mat::Gilt,
    });
    w.wicks.push(WickDef { part: None, id: "candle".into(), area: 0, pos: props::STICK_WICK, body: Some(3), fuel: Fuel::Candle, lit: true, shadow: true, mesh: None });
    w.wicks.push(WickDef { part: None, id: "stand".into(), area: 0, pos: stand + v3(0.0, 1.22 + 0.25, 0.0), body: None, fuel: Fuel::Candle, lit: false, shadow: false, mesh: None });
    w.wicks.push(WickDef { part: None, id: "ceiling".into(), area: 0, pos: v3(2.75, H - 0.76 - 0.187, 2.6), body: None, fuel: Fuel::Candle, lit: true, shadow: false, mesh: None });
    for (i, x) in [-2.0f32, -1.0].iter().enumerate() {
        w.wicks.push(WickDef { part: None, id: format!("cell-{i}"), area: 0, pos: v3(*x, 1.05 + 0.147, HZ + T + 3.12), body: None, fuel: Fuel::Candle, lit: false, shadow: false, mesh: None });
    }
    w.wicks.push(WickDef { part: None, id: "court".into(), area: 1, pos: v3(-2.6, 1.25, -5.0), body: None, fuel: Fuel::Brazier, lit: false, shadow: false, mesh: None });
    w
}

/// Points of the ribbon from the floor, up the west wall, to the ceiling.
fn strip_profile() -> Vec<glam::Vec2> {
    let lift = 0.012;
    let (x0, y1) = (-HX + lift, H - lift);
    let mut v = vec![v2(-2.2, lift), v2(x0 + BEND, lift)];
    let n = 18;
    for i in 1..=n {
        let a = FRAC_PI_2 * i as f32 / n as f32;
        v.push(v2(x0 + BEND - a.sin() * BEND, lift + BEND - a.cos() * BEND));
    }
    for i in 0..=n {
        let a = FRAC_PI_2 * i as f32 / n as f32;
        v.push(v2(x0 + BEND - a.cos() * BEND, y1 - BEND + a.sin() * BEND));
    }
    v.push(v2(-2.2, y1));
    v
}

/// Somewhere else: a small walled court at noon.
fn court() -> AreaBuilder {
    let mut b = AreaBuilder::new("court", "Noon");
    let pale = [0.93, 0.89, 0.80];
    b.a.open_sky = true;
    b.a.env = Env {
        sun_dir: v3(-0.35, 0.86, 0.30).normalize(),
        sun: v3(1.0, 0.95, 0.84) * 8.0,
        sky: true,
        zenith: v3(0.16, 0.36, 0.78),
        horizon: v3(0.66, 0.78, 0.92),
        glow: v3(1.0, 0.9, 0.7) * 0.8,
        ground: v3(0.30, 0.28, 0.22),
        cloud_lit: v3(1.2, 1.18, 1.12),
        cloud_dark: v3(0.62, 0.68, 0.78),
        cloud_cover: 0.25,
        ambient_up: v3(0.62, 0.74, 0.95),
        ambient_down: v3(0.42, 0.38, 0.28),
        mist: v3(0.8, 0.86, 0.95),
        mist_density: 0.0004,
        mist_height: 60.0,
        air: 9000.0,
        air_pow: 1.2,
        exposure: 0.62,
        shadow_range: 45.0,
        echo: 0.15,
        ..Default::default()
    };
    let (hx, hz, h) = (7.0f32, 9.0f32, 3.6f32);
    b.solid("court floor", Support::Shell, |g| {
        g.split = 3.0;
        g.mat(Mat::Cobble, [0.86, 0.80, 0.68]);
        g.boxy(v3(-hx - 0.6, -0.5, -hz - 0.6), v3(hx + 0.6, 0.0, hz + 0.6));
    });
    b.solid("court walls", Support::Shell, |g| {
        g.split = 2.5;
        g.mat(Mat::Plaster, pale);
        g.boxy(v3(-hx - 0.6, 0.0, -hz - 0.6), v3(-hx, h, hz + 0.6));
        g.boxy(v3(hx, 0.0, -hz - 0.6), v3(hx + 0.6, h, hz + 0.6));
        g.boxy(v3(-hx, 0.0, -hz - 0.6), v3(hx, h, -hz));
        g.boxy(v3(-hx, 0.0, hz), v3(hx, h, hz + 0.6));
        g.mat(Mat::Slate, [0.62, 0.36, 0.27]);
        for (a, c) in [(v3(-hx - 0.75, h, -hz - 0.75), v3(-hx + 0.15, h + 0.14, hz + 0.75)), (v3(hx - 0.15, h, -hz - 0.75), v3(hx + 0.75, h + 0.14, hz + 0.75))] {
            g.boxy(a, c);
        }
        g.boxy(v3(-hx + 0.15, h, -hz - 0.75), v3(hx - 0.15, h + 0.14, -hz + 0.15));
        g.boxy(v3(-hx + 0.15, h, hz - 0.15), v3(hx - 0.15, h + 0.14, hz + 0.75));
    });
    let gate = Iso::yaw(v3(0.0, 0.0, 6.4), PI);
    b.solid("gate", Support::Rests, |g| {
        g.place(gate.p, gate.q, |g| props::stone_arch(g, ARCH, 0.42, 0.5, pale))
    });
    b.portal("gate", gate, ARCH);
    b.opening("gate", &[gate.point(v3(0.0, 0.0, 2.0)), gate.point(v3(0.0, 0.0, -1.8))]);
    b.solid("brazier", Support::Rests, |g| {
        g.at(v3(-2.6, 0.0, -5.0), |g| {
            g.mat(Mat::Iron, [0.30, 0.28, 0.26]);
            g.lathe(&[v2(0.0, 0.0), v2(0.30, 0.0), v2(0.28, 0.06), v2(0.06, 0.12), v2(0.05, 0.85), v2(0.34, 1.0), v2(0.42, 1.22), v2(0.38, 1.22), v2(0.30, 1.06), v2(0.0, 1.02)], 20);
            g.mat(Mat::Ash, [0.10, 0.09, 0.08]);
            g.lathe(&[v2(0.33, 1.10), v2(0.2, 1.20), v2(0.0, 1.24)], 12);
        });
    });
    b.solid("pool", Support::Rests, |g| {
        g.at(v3(2.6, 0.0, -4.4), |g| {
            g.mat(Mat::Carved, pale);
            g.lathe(&[v2(1.5, 0.0), v2(1.5, 0.42), v2(1.25, 0.42), v2(1.25, 0.20), v2(0.0, 0.20)], 28);
        });
    });
    b.a.spawn = Iso::yaw(v3(0.0, 0.0, 3.0), 0.0);
    b
}
