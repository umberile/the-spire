//! The porter's garden, inside the wall: the lesson. The town gate is open from
//! sunrise until three, and it has been gone three for some time.

use super::houses::{self, gatehouse, GATE};
use super::kit::*;
use super::trees::Kinds;
use super::{dial, sky, FOUR};
use crate::geo::*;
use crate::level::*;
use crate::places::ascent::chair;
use crate::places::gothic::shade;
use crate::places::props;
use crate::places::vestibule::part;
use crate::world::World;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};

const X: f32 = 10.5;
const Z: f32 = 11.5;
const H: f32 = 3.3;

pub fn build(w: &mut World, kinds: &Kinds, sown: &Sown) -> usize {
    let area = w.areas.len();
    let mut b = AreaBuilder::new("porters-garden", "The Porter's Garden");
    b.a.open_sky = true;
    b.a.day = Some(("porter", sky));
    b.a.env = sky(FOUR);
    w.dials.push(dial("porter", area, v3(0.0, 0.15 + PLATE, 0.0), 2.6, "", super::REST));
    spans(w, "porter", &[("porter:open", 5.6, 15.0), ("porter:five", 16.5, 18.2), ("porter:night", 20.0, 5.0)]);

    let ground = lie(26.0);
    b.solid("ground", Support::Shell, |g| land(g, 110.0, &ground, None));
    b.solid("garden wall", Support::Shell, |g| {
        let c = [v2(-X, Z), v2(X, Z), v2(X, -Z), v2(-X, -Z)];
        wall(g, c[1], c[0], H, &[Hole { x: X - ARCH.x, ..ARCH }]);
        wall(g, c[2], c[1], H, &[]);
        wall(g, c[0], c[3], H, &[]);
        // Broken for the gatehouse.
        wall(g, c[3], v2(-1.62, -Z), H, &[]);
        wall(g, v2(1.62, -Z), c[2], H, &[]);
        surround(g, &Iso::yaw(v3(0.0, 0.0, Z), 0.0), ARCH, THICK);
    });
    b.solid("gatehouse", Support::Shell, |g| g.at(v3(0.0, 0.0, -Z), |g| gatehouse(g, None)));
    b.solid("paths", Support::Rests, |g| {
        for (lo, hi) in [(v2(-1.25, 1.95), v2(1.25, Z + 0.3)), (v2(-1.25, -Z - 1.3), v2(1.25, -1.95)), (v2(-X + 1.9, -0.75), v2(-1.95, 0.75)), (v2(1.95, -0.75), v2(X - 1.9, 0.75))] {
            path(g, lo, hi);
        }
        g.mat(Mat::Cobble, shade(PATH, 0.96));
        g.at(Vec3::Y * -0.10, |g| g.cylinder(Vec3::ZERO, 2.05, 0.120, 40));
        g.mat(Mat::Carved, COPING);
        g.lathe(&[v2(0.98, 0.0), v2(0.98, 0.075), v2(0.95, 0.085), v2(0.62, 0.085), v2(0.62, 0.145), v2(0.60, 0.15), v2(0.0, 0.15)], 40);
    });
    sundial(w, &mut b, area, "porter", "porter-shadow", v3(0.0, 0.15, 0.0), true);

    // The lamp on its arm: nine o'clock, to read by, and an easy push from
    // there to anything else.
    let foot = v3(0.0, 0.15, 0.0);
    let mut g = Geo::default();
    g.mat(Mat::Iron, crate::places::exchange::town::IRON);
    g.lathe(&[v2(0.150, 0.335), v2(0.178, 0.335), v2(0.178, 0.395), v2(0.150, 0.395)], 20);
    let sweep: Vec<Vec3> = (0..=14).map(|i| { let t = i as f32 / 14.0; v3(0.165 + 0.80 * (1.0 - (1.0 - t).powi(2)), 0.365 + 1.45 * t.powf(2.2), 0.0) }).collect();
    g.sweep(&ngon(7, 0.013, 0.0), &sweep, Vec3::Z, false, true);
    let hang = v3(0.86, 1.700, 0.0);
    g.sweep(&ngon(6, 0.009, 0.0), &[v3(0.965, 1.812, 0.0), v3(0.93, 1.845, 0.0), v3(0.885, 1.835, 0.0), v3(0.862, 1.79, 0.0), v3(0.86, 1.699, 0.0)], Vec3::Z, false, true);
    g.at(hang, lantern);
    let d = w.dials.last().unwrap().way(21.0);
    let turn = Quat::from_rotation_arc(Vec3::X, d);
    let arm = part(w, "porter-arm", area, Iso::new(foot, turn), g.mesh, Motion::Step { axis: Vec3::Y, step: PI / 6.0 }, Drive::Hand, 1.4, Noise::Iron);
    let mut plain = Geo::default();
    plain.boxy(v3(0.74, 1.30, -0.12), v3(0.98, 1.72, 0.12));
    plain.boxy(v3(0.55, 0.40, -0.03), v3(0.97, 1.32, 0.03));
    w.meshes.push(plain.mesh);
    w.parts[arm].hull = Some(w.meshes.len() - 1);
    w.wicks.push(WickDef { id: "porter-lamp".into(), area, pos: hang + LANTERN, body: None, part: Some(arm), fuel: Fuel::Candle, lit: false, shadow: true, mesh: None });

    // The town gate, which keeps its hours.
    let paint = [0.20, 0.30, 0.22];
    let leafy = gate_leaf(GATE.w * 0.5 - 0.004, 2.98, paint);
    for (k, id) in ["town-gate-l", "town-gate-r"].into_iter().enumerate() {
        let s = if k == 0 { -1.0f32 } else { 1.0 };
        let q = Quat::from_rotation_y(if k == 0 { 0.0 } else { PI });
        part(w, id, area, Iso::new(v3(s * GATE.w * 0.5, 0.022, -Z + 0.30), q), leafy.clone(), Motion::Turn { axis: Vec3::Y, angle: -s * -1.72 }, Drive::Any(&["porter:open", "porter-wedge"]), 0.55, Noise::Wood);
    }
    let mut g = Geo::default();
    super::green::wedge(&mut g);
    let me = part(w, "wedged", area, Iso::yaw(v3(1.52, 0.002, -Z + 1.42), 1.4), g.mesh, Motion::Here, Drive::Flag("porter-wedge"), 1.0, Noise::None);
    w.parts[me].solid = false;
    b.portal("green", Iso::new(v3(0.0, 0.022, -Z), Quat::IDENTITY), GATE);
    b.door("town-gate-l");
    b.portal("ride", Iso::new(v3(0.0, 0.022, Z), Quat::from_rotation_y(PI)), ARCH);
    b.opening("in from the ride", &[v3(0.0, 0.03, Z - 0.1), v3(0.0, 0.03, 3.2), v3(-2.4, 0.03, 1.8), v3(-2.4, 0.03, -1.8), v3(0.0, 0.03, -3.0), v3(0.0, 0.03, -Z + 2.2)]);

    let board = Iso::yaw(v3(2.62, 1.78, -Z + THICK * 0.5 + 0.012), 0.0);
    b.solid("gate board", Support::Fixed, |g| g.place(board.p, board.q, |g| {
        g.mat(Mat::Wood, [0.78, 0.73, 0.58]);
        g.bevel(v3(-0.52, -0.36, -0.02), v3(0.52, 0.36, 0.022), 0.008);
    }));
    b.a.signs.push(Sign { text: "THE TOWN GATE\n\nis open from sunrise\nuntil three.\n\nIf it is shut,\nit is gone three.", pose: Iso::new(board.point(v3(0.0, 0.0, 0.0226)), board.q), w: 0.98, h: 0.66, size: 0.068, ink: [0.08, 0.13, 0.08], ..Default::default() });

    // Beds along the walls, box edging, and pears trained flat against the brick.
    let mut yews = Hedges::default();
    b.solid("beds", Support::Rests, |g| {
        g.mat(Mat::Earth, [0.36, 0.26, 0.19]);
        for (lo, hi) in [(v2(-X + 0.21, -Z + 0.21), v2(-X + 1.55, Z - 0.21)), (v2(X - 1.55, -Z + 0.21), v2(X - 0.21, Z - 0.21)), (v2(-X + 1.55, Z - 1.45), v2(-1.55, Z - 0.21)), (v2(1.55, Z - 1.45), v2(X - 1.55, Z - 0.21)), (v2(3.6, -Z + 0.21), v2(X - 1.55, -Z + 1.45))] {
            g.boxy(v3(lo.x, -0.1, lo.y), v3(hi.x, 0.055, hi.y));
        }
    });
    b.ghost("pears", Support::Fixed, |g| {
        for s in [-1.0f32, 1.0] {
            for k in 0..4 {
                let z = -8.1 + 5.2 * k as f32 + if k > 1 { 0.6 } else { 0.0 };
                let x = s * (X - 0.21 - 0.07);
                g.mat(Mat::Bark, [0.32, 0.27, 0.21]);
                g.bar(v3(x, -0.05, z), v3(x, 2.75, z), 0.045, 0.018, 7);
                for q in 0..5 {
                    let y = 0.62 + 0.50 * q as f32;
                    for e in [-1.0f32, 1.0] {
                        let l = 1.95 - 0.08 * q as f32;
                        g.bar(v3(x, y - 0.10, z), v3(x, y, z + e * 0.25), 0.020, 0.018, 5);
                        g.bar(v3(x, y, z + e * 0.24), v3(x, y + 0.02, z + e * l), 0.018, 0.007, 5);
                        let row: Vec<Vec3> = (0..9).map(|i| v3(x - s * 0.02, y + 0.03, z + e * l * (0.10 + 0.88 * i as f32 / 8.0))).collect();
                        yews.trained(&row, v3(-s, 0.0, 0.0), 0.075, 0.26, 3, 1, [0.150, 0.225, 0.060], (k * 40 + q * 2) as u64 + (s > 0.0) as u64 * 500 + (e > 0.0) as u64);
                    }
                }
            }
        }
    });
    b.solid("yews", Support::Rests, |g| {
        for (i, (x, z)) in [(-3.1f32, 3.1f32), (3.1, 3.1), (-3.1, -3.1), (3.1, -3.1)].into_iter().enumerate() {
            yews.boxed(g, v3(x - 0.55, 0.0, z - 0.55), v3(x + 0.55, 1.05, z + 0.55), 80 + i as u64);
            yews.boxed(g, v3(x - 0.34, 1.0, z - 0.34), v3(x + 0.34, 1.62, z + 0.34), 90 + i as u64);
            stems(g, &Iso::ID, &[vec![v3(x, 0.6, z), v3(x, 1.2, z)]]);
        }
    });

    // Where the porter sits: a chair, a table, a book, and something hot.
    let seat = v3(4.7, 0.0, -Z + 2.55);
    b.solid("porters chair", Support::Rests, |g| g.place(seat, Quat::from_rotation_y(0.35), chair));
    let t = seat + v3(1.0, 0.0, 0.25);
    b.solid("porters table", Support::Rests, |g| g.at(t, |g| {
        g.mat(Mat::Panel, shade(props::OAK, 0.95));
        g.at(Vec3::Y * 0.70, |g| g.lathe(&[v2(0.0, -0.03), v2(0.40, -0.03), v2(0.42, -0.015), v2(0.41, 0.0), v2(0.0, 0.0)], 28));
        g.bar(v3(0.0, 0.05, 0.0), v3(0.0, 0.68, 0.0), 0.035, 0.028, 9);
        for k in 0..3 {
            let a = FRAC_PI_2 + PI * 2.0 * k as f32 / 3.0;
            g.bar(v3(0.0, 0.16, 0.0), v3(0.27 * a.cos(), 0.0, 0.27 * a.sin()), 0.025, 0.020, 7);
        }
    }));
    b.solid("gate book", Support::Rests, |g| g.place(t + v3(-0.08, 0.701, 0.05), Quat::from_rotation_y(0.25), |g| props::open_book(g, 0.34, [0.15, 0.20, 0.13], 13)));
    b.solid("mug", Support::Rests, |g| g.at(t + v3(0.24, 0.70, -0.14), mug));
    b.a.steam.push(Steam { pos: t + v3(0.24, 0.80, -0.14), size: 0.05, when: "", until: "" });
    b.interact(Interact::new("gate-book", "Read the gate book", Verb::Read("gate-book"), t + v3(-0.08, 0.74, 0.05), 0.24, 2.3));
    // Tied to the lamp's arm would be the place for it, but that goes round.
    let label = v3(-1.02, 0.0, 1.38);
    let face = Quat::from_rotation_y(-0.35);
    b.solid("label", Support::Rests, |g| g.place(label, face, |g| {
        g.mat(Mat::Wood, [0.46, 0.40, 0.30]);
        g.bevel(v3(-0.022, -0.08, -0.018), v3(0.022, 0.66, 0.010), 0.004);
        g.place(v3(0.0, 0.66, 0.02), Quat::from_rotation_x(-0.55), |g| {
            g.mat(Mat::Slate, [0.20, 0.22, 0.23]);
            g.bevel(v3(-0.21, -0.13, -0.012), v3(0.21, 0.14, 0.006), 0.004);
        });
    }));
    let slate = Iso::new(label + face * v3(0.0, 0.66, 0.02), face * Quat::from_rotation_x(-0.55));
    b.a.signs.push(Sign { text: "Whoever has the lamp:\nDO NOT stand it by the dial.\nIt takes it to heart.\nJ. Tansley, Porter", pose: Iso::new(slate.point(v3(0.0, 0.005, 0.0066)), slate.q), w: 0.40, h: 0.24, size: 0.030, ink: [3.4, 3.4, 3.2], ..Default::default() });

    b.a.zones.push(Zone { name: "under the gatehouse", center: v3(0.0, 1.6, -Z), half: v3(1.5, 1.7, 1.1), yaw: 0.0, sky: 0.55, echo: 0.25, fill: Vec3::ZERO, soft: 0.8, hush: 0.0 });
    b.a.triggers.push(Trigger { id: "porters-garden", center: v3(0.0, 1.5, Z - 2.0), half: v3(2.0, 2.0, 1.6), text: "Lavender, warm brick, and a mug of tea that somebody has just put down.", checkpoint: true });
    b.a.spawn = Iso::yaw(v3(0.0, 0.03, Z - 1.4), 0.0);
    b.a.floor = -8.0;
    b.a.beyond = vec![(v3(-200.0, 2.4, -200.0), v3(200.0, 60.0, -Z + 0.3)), (v3(-200.0, 2.4, Z - 0.3), v3(200.0, 60.0, 200.0)), (v3(-200.0, 2.4, -200.0), v3(-X + 0.3, 60.0, 200.0)), (v3(X - 0.3, 2.4, -200.0), v3(200.0, 60.0, 200.0))];
    b.a.turned = "You are not the sort of person who climbs walls. It has been a long day.";
    w.areas.push(b.finish());
    yews.plant(w, area);

    let inside = |p: Vec2| p.x.abs() < X - 1.6 && p.y.abs() < Z - 1.6 && p.x.abs() > 1.35 && (p.y.abs() > 0.85 || p.x.abs() > X - 1.9) && p.length() > 2.15;
    let flat = |_: f32, _: f32| 0.0;
    let all = (v2(-X, -Z), v2(X, Z));
    sown.sow(w, area, LAWN, 300, all, 24.0, &flat, &inside);
    sown.sow(w, area, DAISY, 301, all, 0.9, &flat, &inside);
    let edge = |p: Vec2| p.x.abs() > 1.42 && p.x.abs() < 1.78 && p.y.abs() > 2.6 && p.y.abs() < Z - 1.6;
    sown.sow(w, area, LAVENDER, 302, (v2(-1.8, -Z), v2(1.8, Z)), 9.0, &flat, &edge);
    let bed = |p: Vec2| (p.x.abs() > X - 1.4 && p.x.abs() < X - 0.5 || p.y > Z - 1.3 && p.x.abs() > 1.8 && p.x.abs() < X - 0.5) && p.y.abs() < Z - 0.4;
    sown.sow(w, area, FOXGLOVE, 303, all, 1.7, &|_, _| 0.055, &bed);
    sown.sow(w, area, LAVENDER, 304, all, 1.2, &|_, _| 0.055, &bed);
    let away = |p: Vec2| p.x.abs() > X + 4.0 || p.y.abs() > Z + 4.5;
    kinds.wood(w, area, 310, 120, 95.0, &ground, &|p| away(p) && !(p.x.abs() < 6.0 && p.y > Z));
    sown.sow(w, area, LONG, 305, (v2(-40.0, -40.0), v2(40.0, 40.0)), 1.1, &ground, &|p| p.x.abs() > X + 0.5 || p.y.abs() > Z + 0.5);
    let _ = houses::LIME;
    area
}

/// An earthenware mug, stood on its foot, with tea in it.
pub fn mug(g: &mut Geo) {
    g.mat(Mat::Marble, [0.62, 0.50, 0.36]);
    g.lathe(&[v2(0.0, 0.0), v2(0.036, 0.0), v2(0.042, 0.010), v2(0.043, 0.070), v2(0.041, 0.095), v2(0.037, 0.095), v2(0.036, 0.080), v2(0.0, 0.080)], 20);
    let ear: Vec<Vec3> = (0..=8).map(|i| { let a = -1.3 + 2.6 * i as f32 / 8.0; v3(0.040 + 0.028 * a.cos(), 0.050 + 0.028 * a.sin(), 0.0) }).collect();
    g.sweep(&ngon(6, 0.006, 0.0), &ear, Vec3::Z, false, true);
    g.mat(Mat::Leather, [0.34, 0.16, 0.06]);
    g.at(Vec3::Y * 0.0805, |g| g.lathe(&[v2(0.0355, 0.0), v2(0.0, 0.0)], 16));
}
