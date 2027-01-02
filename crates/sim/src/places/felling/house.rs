//! Mrs Aske's, from the landing window down and out at the back. +x is in,
//! the street is towards +z, and the garden is towards -z.

use super::kit::*;
use super::rooms::{self, cot, hearth, rug, shelves, WALLS};
use super::wood::{self, Lay, Stood, Wood};
use crate::geo::*;
use crate::level::*;
use crate::places::ascent::chair;
use crate::places::exchange::town::basket;
use crate::places::gothic::{shade, Tint};
use crate::places::greenwood::green::{teacup, teapot};
use crate::places::greenwood::houses::{casement, gable, roof, timbered, BEAM, LIME, TILE};
use crate::places::lodging::fittings::{self, SMOOTH};
use crate::places::props::{self, BRASS};
use crate::rng::{fbm2, mix, noise2, smooth, Rng};
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const UP: f32 = 3.0;
const X0: f32 = 1.9;
const X1: f32 = 11.0;
const ZS: f32 = 3.3;
const ZG: f32 = -3.7;
const ROOF: f32 = UP + 2.5;
/// The stairs: where they start down from, where they get to, and their near side.
pub const HEAD: f32 = 3.5;
pub const FOOT: f32 = 7.1;
pub const STAIR: f32 = 2.1;
const T: f32 = 0.12;
const IN: Hole = Hole { x: 0.0, w: 1.0, sill: 0.0, spring: 2.05, rise: 0.0 };
/// The back door, and how far along the wall.
pub const BACK: f32 = 7.6;
const LOOK: Hole = Hole { x: 9.1, w: 1.30, sill: UP + 0.75, spring: UP + 1.95, rise: 0.0 };
const SINK: Hole = Hole { x: 9.7, w: 1.20, sill: 1.05, spring: 2.05, rise: 0.0 };
const PARLOUR: Hole = Hole { x: 3.25, w: 1.50, sill: 0.80, spring: 2.05, rise: 0.0 };
/// The wardrobe where it is, and where it lives.
pub const BIG: Vec3 = Vec3::new(7.50, 0.005, 2.70);
pub const HOME: Vec3 = Vec3::new(2.20, UP + 0.008, 1.52);
/// The fire, and the key on its way into it.
const FIRE: Vec3 = Vec3::new(X1, 0.0, -0.9);
pub const KEY: Vec3 = Vec3::new(8.95, 1.62, -0.62);
pub const LAND: Vec3 = Vec3::new(9.72, 0.024, -0.86);
pub const GUARD: Vec3 = Vec3::new(10.02, 0.016, -0.9);
pub const OUT: f32 = -24.0;
const WALL: f32 = -17.0;

pub fn outside(p: Vec2) -> f32 {
    let yard = (p.x - 6.5).abs() - 7.6;
    let yard = yard.max(WALL - p.y).max(p.y - 5.0);
    let lane = ((p.x - BACK).abs() - 2.4).max(OUT - 1.0 - p.y).max(p.y + 10.0);
    yard.min(lane)
}
pub fn lie(x: f32, z: f32) -> f32 {
    let p = v2(x, z);
    let d = outside(p);
    let back = smooth(ZG - 0.3, ZG - 1.4, z);
    let hill = 2.4 * smooth(0.4, 3.2, d + 0.3 * noise2(p * 0.7, 504)) + (d - 2.0).clamp(0.0, 40.0) * 0.11 + 1.2 * fbm2(p * 0.06, 501, 3) * smooth(1.8, 8.0, d) + 20.0 * smooth(36.0, 90.0, d);
    hill * back - 0.16 + back * (0.04 * noise2(p * 0.5, 502) + 0.02)
}
pub const LAY: Lay = Lay { lie, outside, bare: |p| p.y > ZG - 0.4, rock: |_, _| false };
pub fn on(x: f32, z: f32) -> Vec3 {
    LAY.on(x, z)
}

/// A wall on the floor plan from `a` to `b`, with holes measured from `a`.
fn from_to(g: &mut Geo, a: Vec2, b: Vec2, y0: f32, y1: f32, holes: &[Hole]) {
    let d = b - a;
    g.place(v3(a.x, 0.0, a.y), Quat::from_rotation_y((-d.y).atan2(d.x)), |g| g.wall(0.0, d.length(), y0, y1, T, holes));
}

/// What goes round a doorway whose middle is the origin, on both sides of it.
fn round_door(g: &mut Geo, o: Hole) {
    g.mat(Mat::Wood, shade(BEAM, 1.2));
    let h = o.w * 0.5;
    for s in [-1.0f32, 1.0] {
        g.bevel(v3(s * (h + 0.045) - 0.055, o.sill, -T * 0.5 - 0.022), v3(s * (h + 0.045) + 0.055, o.spring + 0.02, T * 0.5 + 0.022), 0.008);
    }
    g.bevel(v3(-h - 0.13, o.spring - 0.010, -T * 0.5 - 0.027), v3(h + 0.13, o.spring + 0.12, T * 0.5 + 0.027), 0.008);
}

/// A window one can see out of: a frame and bars, and no glass to speak of.
fn bars(g: &mut Geo, o: Hole) {
    let h = o.w * 0.5;
    g.mat(Mat::Wood, [0.80, 0.76, 0.66]);
    for s in [-1.0f32, 1.0] {
        g.bevel(v3(o.x + s * (h - 0.025) - 0.03, o.sill, -0.03), v3(o.x + s * (h - 0.025) + 0.03, o.spring, 0.03), 0.006);
    }
    g.bevel(v3(o.x - 0.022, o.sill, -0.025), v3(o.x + 0.022, o.spring, 0.025), 0.006);
    for y in [o.sill, (o.sill + o.spring) * 0.5 - 0.02, o.spring - 0.05] {
        g.bevel(v3(o.x - h, y, -0.022), v3(o.x + h, y + 0.045, 0.022), 0.006);
    }
    g.mat(Mat::Wood, shade(BEAM, 1.2));
    g.bevel(v3(o.x - h - 0.10, o.sill - 0.07, 0.02), v3(o.x + h + 0.10, o.sill + 0.006, 0.24), 0.010);
}

pub fn build(w: &mut World, woods: &Wood) -> usize {
    let area = w.areas.len();
    w.areas.push(Area { name: "the-house", ..Default::default() });
    let mut b = AreaBuilder::new("the-house", "Mrs Aske's");
    under_it(w, &mut b, area, "house", hour);
    b.a.spawn = Iso::yaw(v3(1.0, UP + 0.02, 0.0), -FRAC_PI_2);
    b.a.floor = -8.0;
    b.a.deep = -3.0;
    b.a.turned = "The neighbours' beans. You come back round by the gate.";
    for (lo, hi) in [
        (v3(-120.0, -20.0, -140.0), v3(-4.5, 90.0, 90.0)), (v3(17.5, -20.0, -140.0), v3(140.0, 90.0, 90.0)),
        (v3(-4.5, -20.0, -140.0), v3(17.5, 90.0, -32.0)), (v3(-4.5, -20.0, -32.0), v3(3.2, 90.0, -19.5)), (v3(12.0, -20.0, -32.0), v3(17.5, 90.0, -19.5)),
    ] {
        b.a.beyond.push((lo, hi));
    }
    let clear = |p: Vec2| outside(p) < 1.6 || p.y > -6.0 && p.y < 60.0 && (p.x - 6.0).abs() < 26.0 || p.y > 30.0;
    let all = LAY.stand(vec![
        Stood { at: v2(12.6, -21.5), sort: 1, turn: 2.0, size: 1.0, tone: 1.02 },
        Stood { at: v2(1.9, -23.0), sort: 2, turn: 4.0, size: 1.0, tone: 0.97 },
    ], (120, 60), v2(6.0, -30.0), 80.0, 5390, &clear);
    b.solid("ground", Support::Shell, |g| LAY.land(g, &[(-60.0, -6.0, 1.6), (-6.0, 20.0, 0.6), (20.0, 70.0, 1.6)], &[(-28.0, 6.0, 0.6)], v2(-90.0, -110.0), v2(110.0, 60.0)));
    b.ghost("roots", Support::Fixed, |g| LAY.roots(g, &all));
    b.rough("trunks", Support::Rests, |g| LAY.trunks(g, &all, &|_| 3.6));
    let far = Iso::yaw(v3(BACK, lie(BACK, OUT), OUT), 0.0);
    way(&mut b, "on", far, false, 7.5, 7.5, 2210);

    shell(&mut b);
    outsides(&mut b);
    stairs(w, &mut b, area);
    windows(w, &mut b, area);
    landing(&mut b);
    bedroom(&mut b);
    kitchen(w, &mut b, area);
    parlour(&mut b);
    garden(w, &mut b, area);

    b.portal("window", Iso::yaw(v3(0.0, UP, 0.0), FRAC_PI_2), super::town::SASH);
    for (name, c, h) in [
        ("house, upstairs", v3((X0 + X1) * 0.5, UP + 1.25, (ZS + ZG) * 0.5), v3((X1 - X0) * 0.5 + 0.05, 1.30, (ZS - ZG) * 0.5 + 0.05)),
        ("house, downstairs", v3((X0 + X1) * 0.5, UP * 0.5 - 0.08, (ZS + ZG) * 0.5), v3((X1 - X0) * 0.5 + 0.05, UP * 0.5 + 0.05, (ZS - ZG) * 0.5 + 0.05)),
        ("house, by the window", v3(X0 * 0.5, UP + 1.2, 0.0), v3(X0 * 0.5, 1.3, 1.0)),
    ] {
        b.a.zones.push(Zone { name, center: c, half: h, yaw: 0.0, sky: 0.20, echo: 0.10, fill: v3(0.022, 0.016, 0.010), soft: 0.4, hush: 0.0 });
    }
    w.rules.push(Rule { flag: "house-day", when: vec![When::Not("evening")], text: "", keeps: false });

    b.a.triggers.push(Trigger { id: "house-in", center: v3(2.6, UP + 1.0, 0.0), half: v3(0.9, 1.3, 1.0), text: "Somebody's landing. It smells of starch, and of toast.", checkpoint: true });
    b.a.triggers.push(Trigger { id: "house-down", center: v3(8.0, 1.0, 1.0), half: v3(1.4, 1.3, 2.0), text: "The table is laid for two, and nobody has sat down to it.", checkpoint: true });
    b.a.triggers.push(Trigger { id: "house-out", center: v3(BACK, 0.9, -6.0), half: v3(2.0, 1.6, 1.0), text: "", checkpoint: true });
    for (name, path) in [
        ("landing", vec![v3(0.4, UP + 0.01, 0.0), v3(2.9, UP + 0.01, 0.2), v3(5.0, UP + 0.01, 0.5), v3(8.0, UP + 0.01, 0.5)]),
        ("kitchen", vec![v3(8.3, 0.01, 1.0), v3(6.4, 0.01, -0.6), v3(5.2, 0.01, -0.6), v3(3.9, 0.01, -0.6)]),
        ("garden", vec![on(BACK, -5.0), on(BACK, -10.0), on(BACK, -16.0), on(BACK, -19.0)]),
    ] {
        b.opening(name, &path);
    }
    woods.plant(&LAY, w, area, &all);
    for g in &w.areas[area].groves {
        b.a.groves.push(g.clone());
    }
    w.areas[area] = b.finish();
    w.areas[area].name = "the-house";
    LAY.loose(w, area, (v2(-1.0, OUT), v2(14.0, -4.4)), 2200, &|p| (p.x - BACK).abs() < 0.7 && p.y > WALL);
    LAY.bracken(w, area, (v2(-8.0, -34.0), v2(22.0, WALL - 0.8)), 1500, &|p| outside(p) > 0.9);
    let m = wood::aloft(lie, v3(0.0, 0.4, -16.0), v3(13.5, 9.0, -5.0), 420, 2230, &|p: Vec3| p.z < -4.9);
    seen(w, area, "house-air", Iso::ID, m, Motion::Slide(v3(-2.0, -10.0, -2.0)), Drive::Flag("evening"), 0.18, Noise::None);
    area
}

fn shell(b: &mut AreaBuilder) {
    b.solid("walls", Support::Shell, |g| {
        g.mat(SMOOTH, WALLS);
        let zg = ZG - 0.06;
        // Downstairs, and then up.
        let x = X0 - T * 0.5;
        let x1 = X1 + T * 0.5;
        let rel = |o: Hole| Hole { x: o.x - x, ..o };
        from_to(g, v2(x, zg), v2(x1, zg), -0.2, UP - 0.12, &[rel(PARLOUR), rel(Hole { x: BACK, ..IN }), rel(SINK)]);
        from_to(g, v2(x, zg), v2(x1, zg), UP - 0.12, ROOF + 0.1, &[rel(LOOK)]);
        from_to(g, v2(x, ZS + 0.06), v2(x1, ZS + 0.06), -0.2, ROOF + 0.1, &[]);
        from_to(g, v2(x1, zg), v2(x1, ZS + 0.06), -0.2, ROOF + 0.1, &[]);
        from_to(g, v2(x, zg), v2(x, ZS + 0.06), -0.2, UP - 0.12, &[]);
        from_to(g, v2(x, zg), v2(x, ZS + 0.06), UP - 0.12, ROOF + 0.1, &[Hole { x: -zg, w: 1.5, sill: UP - 0.12, spring: UP + 2.25, rise: 0.0 }]);
        // Her room, and his.
        from_to(g, v2(X0, -0.95), v2(7.2, -0.95), UP - 0.1, ROOF + 0.05, &[Hole { x: 3.6, sill: UP, spring: UP + 2.05, ..IN }]);
        from_to(g, v2(7.2, ZG), v2(7.2, ZS), UP - 0.1, ROOF + 0.05, &[Hole { x: 0.5 - ZG, sill: UP, spring: UP + 2.05, ..IN }]);
        // The parlour, and the side of the stairs.
        from_to(g, v2(4.6, ZG), v2(4.6, STAIR), -0.1, UP - 0.2, &[Hole { x: -0.6 - ZG, ..IN }]);
        from_to(g, v2(X0, STAIR - 0.06), v2(FOOT, STAIR - 0.06), -0.1, UP - 0.2, &[]);
        // Round the landing window.
        for s in [-1.0f32, 1.0] {
            g.boxy(v3(0.10, UP - 0.3, (s * 0.90).min(s * 0.80)), v3(X0 - T, UP + 2.4, (s * 0.90).max(s * 0.80)));
        }
        g.boxy(v3(0.10, UP + 2.25, -0.85), v3(X0 - T, UP + 2.4, 0.85));
        for (z0, z1, y0, y1) in [(-0.9f32, -0.55f32, UP - 0.3, UP + 2.4), (0.55, 0.9, UP - 0.3, UP + 2.4), (-0.56, 0.56, UP + 2.05, UP + 2.4)] {
            g.boxy(v3(0.0, y0, z0), v3(0.11, y1, z1));
        }
        // What is overhead.
        g.boxy(v3(X0 - 0.02, ROOF, ZG - 0.02), v3(X1 + 0.02, ROOF + 0.12, ZS + 0.02));
        for (a, c, z) in [(X0, HEAD, ZS), (HEAD, FOOT, STAIR - 0.12), (FOOT, X1, ZS)] {
            g.boxy(v3(a - if a == X0 { 0.02 } else { 0.0 }, UP - 0.20, ZG - 0.02), v3(c, UP - 0.03, z + if z == ZS { 0.02 } else { 0.0 }));
        }
        g.boxy(v3(0.0, UP - 0.20, -0.85), v3(X0, UP - 0.03, 0.85));
        g.boxy(v3(X0 - 0.1, -0.5, ZG - 0.1), v3(X1 + 0.1, -0.03, ZS + 0.1));
    });
    b.solid("floors", Support::Rests, |g| {
        fittings::boards(g, v2(X0, ZG), v2(X1, ZS), 0.004, [0.50, 0.38, 0.25]);
        let dye = [0.56, 0.42, 0.27];
        fittings::boards(g, v2(0.0, -0.80), v2(X0, 0.80), UP + 0.004, dye);
        fittings::boards(g, v2(X0, ZG), v2(HEAD, ZS), UP + 0.004, dye);
        fittings::boards(g, v2(HEAD, ZG), v2(FOOT, STAIR - 0.06), UP + 0.004, dye);
        fittings::boards(g, v2(FOOT, ZG), v2(X1, ZS), UP + 0.004, dye);
    });
    b.solid("timbers", Support::Fixed, |g| {
        let mut r = Rng::new(2201);
        for x in [5.9f32, 7.7, 9.5] {
            g.mat(Mat::Wood, shade(BEAM, r.range(0.95, 1.2)));
            let z = if x < FOOT { STAIR - 0.11 } else { ZS + 0.03 };
            g.bevel(v3(x - 0.09, UP - 0.36, ZG - 0.03), v3(x + 0.09, UP - 0.19, z), 0.02);
        }
        for x in [3.1f32] {
            g.bevel(v3(x - 0.09, UP - 0.36, ZG - 0.03), v3(x + 0.09, UP - 0.19, STAIR - 0.11), 0.02);
        }
        for x in [3.4f32, 5.6, 9.1] {
            g.mat(Mat::Wood, shade(BEAM, r.range(0.95, 1.2)));
            let (a, c) = if x < 7.0 { (-0.90, ZS + 0.03) } else { (ZG - 0.03, ZS + 0.03) };
            g.bevel(v3(x - 0.08, ROOF - 0.15, a), v3(x + 0.08, ROOF + 0.01, c), 0.02);
        }
        // Posts in the walls, and a rail for cups and coats.
        for (x, z, y0, y1) in [(5.9f32, ZG, 0.0f32, UP), (11.0, 1.15, 0.0, UP), (11.0, 3.2, 0.0, UP), (7.45, ZS, 0.0, UP), (4.75, ZG, 0.0, UP), (3.4, ZS, UP, ROOF), (3.4, -0.89, UP, ROOF), (5.6 + 1.2, -0.89, UP, ROOF), (9.95, ZG, UP, ROOF), (8.15, ZG, UP, ROOF), (8.15, ZS, UP, ROOF), (11.0, 0.55, UP, ROOF), (11.0, -2.3, UP, ROOF), (1.9, -1.9, 0.0, UP)] {
            g.mat(Mat::Wood, shade(BEAM, r.range(0.95, 1.25)));
            let side = (z - ZG).abs() < 0.01 || (z - ZS).abs() < 0.01 || (z + 0.89).abs() < 0.01;
            let e = if side { v3(0.085, 0.0, 0.03) } else { v3(0.03, 0.0, 0.085) };
            g.bevel(v3(x, y0, z) - e, v3(x, y1 - 0.02, z) + e, 0.010);
        }
        g.mat(Mat::Wood, shade(BEAM, 1.15));
        // Skirting, where it would be missed.
        for (a, c, z, y) in [(FOOT + 0.02, X1, ZS, 0.0f32), (X0, 4.54, STAIR - 0.12, 0.0), (X0, BACK - 0.62, ZG, 0.0), (BACK + 0.62, X1, ZG, 0.0), (7.26, X1, ZS, UP), (7.26, X1, ZG, UP), (X0, 4.96, -0.89, UP), (6.04, 7.14, -0.89, UP)] {
            let s = if z > 0.0 { -1.0f32 } else { 1.0 };
            g.bevel(v3(a, y, (z - 0.01 * s).min(z + 0.022 * s)), v3(c, y + 0.13, (z - 0.01 * s).max(z + 0.022 * s)), 0.006);
        }
        for (p, turn, y) in [(v2(5.5, -0.95), 0.0f32, UP), (v2(7.2, 0.5), FRAC_PI_2, UP), (v2(4.6, -0.6), FRAC_PI_2, 0.0), (v2(BACK, ZG - 0.06), 0.0, 0.0)] {
            g.place(v3(p.x, y, p.y), Quat::from_rotation_y(turn), |g| round_door(g, IN));
        }
        // And round the window.
        g.bevel(v3(-0.02, UP - 0.02, -0.66), v3(0.16, UP + 2.13, -0.53), 0.01);
        g.bevel(v3(-0.02, UP - 0.02, 0.53), v3(0.16, UP + 2.13, 0.66), 0.01);
        g.bevel(v3(-0.03, UP + 2.045, -0.72), v3(0.17, UP + 2.16, 0.72), 0.01);
    });
}

/// What the house looks like from the garden.
fn outsides(b: &mut AreaBuilder) {
    let mid = (X0 + X1) * 0.5;
    let half = (X1 - X0) * 0.5 + 0.28;
    b.solid("outside", Support::Shell, |g| {
        let t = 0.10;
        let turn = |o: Hole| Hole { x: mid - o.x, w: o.w + 0.02, sill: o.sill - 0.01, spring: o.spring + 0.01, rise: 0.0 };
        g.place(v3(mid, 0.0, ZG - 0.21), Quat::from_rotation_y(PI), |g| {
            timbered(g, -half, half, -0.25, UP - 0.10, t, &[turn(SINK), turn(Hole { x: BACK, spring: 2.05, ..IN }), turn(PARLOUR)], shade(LIME, 1.02), 2202);
            timbered(g, -half, half, UP - 0.10, ROOF + 0.10, t, &[turn(LOOK), Hole { x: mid - 4.6, w: 1.2, sill: UP + 0.75, spring: UP + 1.90, rise: 0.0 }], shade(LIME, 0.98), 2203);
            casement(g, Hole { x: mid - 4.6, w: 1.2, sill: UP + 0.75, spring: UP + 1.90, rise: 0.0 }, t, None);
        });
        g.place(v3(X1 + 0.24, 0.0, 0.0), Quat::from_rotation_y(FRAC_PI_2), |g| timbered(g, -ZS - 0.25, -ZG + 0.19, -0.25, ROOF + 0.10, t, &[], shade(LIME, 0.94), 2204));
        g.place(v3(X0 - 0.24, 0.0, 0.0), Quat::from_rotation_y(-FRAC_PI_2), |g| timbered(g, ZG - 0.19, ZS + 0.25, UP + 2.45, ROOF + 0.10, t, &[], shade(LIME, 0.94), 2205));
        let (z0, z1) = (ZG - 0.21, ZS + 0.25);
        for s in [-1.0f32, 1.0] {
            g.place(v3(if s > 0.0 { X1 + 0.24 } else { X0 - 0.24 }, 0.0, (z0 + z1) * 0.5), Quat::from_rotation_y(s * FRAC_PI_2), |g| gable(g, z1 - z0, ROOF + 0.10, 3.5, shade(LIME, 0.96)));
        }
        roof(g, X0 - 0.24, X1 + 0.24, z0, z1, ROOF + 0.10, 3.5, 0.36, TILE, 2206);
        g.mat(Mat::Brick, [1.0, 0.95, 0.90]);
        g.boxy(v3(10.15, ROOF + 0.2, -1.5), v3(10.85, ROOF + 4.6, -0.6));
        g.mat(Mat::Carved, [0.80, 0.74, 0.62]);
        g.bevel(v3(BACK - 0.75, -0.4, ZG - 0.75), v3(BACK + 0.75, -0.012, ZG - 0.12), 0.015);
        // The back of the market, and next door's.
        g.mat(Mat::Rubble, [0.80, 0.74, 0.64]);
        g.boxy(v3(-9.0, -0.4, ZG - 0.05), v3(X0 - 0.30, 7.4, ZG + 0.4));
        g.boxy(v3(X1 + 0.30, -0.4, ZG - 0.05), v3(22.0, 3.0, ZG + 0.4));
    });
}

fn stairs(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let n = 12;
    b.solid("stairs", Support::Fixed, |g| {
        for i in 1..n {
            let (y, x) = (UP - 0.25 * i as f32, HEAD + 0.3 * i as f32);
            g.mat(Mat::Wood, shade([0.52, 0.40, 0.26], 0.92 + 0.05 * (i % 3) as f32));
            g.boxy(v3(x - 0.32, y - 0.27, STAIR), v3(x, y - 0.03, ZS));
            g.bevel(v3(x - 0.33, y - 0.035, STAIR), v3(x + 0.025, y, ZS), 0.008);
            g.mat(Mat::Cloth, [0.46, 0.16, 0.13]);
            g.boxy(v3(x - 0.30, y - 0.002, STAIR + 0.24), v3(x + 0.032, y + 0.006, ZS - 0.24));
            g.boxy(v3(x + 0.018, y - 0.24, STAIR + 0.24), v3(x + 0.032, y + 0.006, ZS - 0.24));
        }
        g.mat(Mat::Wood, [0.52, 0.40, 0.26]);
        g.boxy(v3(HEAD - 0.04, UP - 0.27, STAIR), v3(HEAD + 0.001, UP - 0.002, ZS));
        g.bevel(v3(FOOT - 0.10, UP - 0.22, STAIR - 0.06), v3(FOOT + 0.02, UP + 0.001, ZS), 0.008);
    });
    b.solid("banister", Support::Fixed, |g| {
        let z = STAIR - 0.07;
        g.mat(Mat::Wood, shade(BEAM, 1.5));
        for x in [HEAD + 0.04, 5.3, 7.10] {
            g.bevel(v3(x - 0.045, UP - 0.1, z - 0.045), v3(x + 0.045, UP + 1.02, z + 0.045), 0.010);
        }
        g.bevel(v3(HEAD - 0.04, UP + 0.90, z - 0.035), v3(7.15, UP + 0.96, z + 0.035), 0.012);
        for k in 0..23 {
            let x = HEAD + 0.19 + 0.152 * k as f32;
            if (x - 5.3).abs() > 0.07 {
                g.bar(v3(x, UP - 0.02, z), v3(x, UP + 0.91, z), 0.014, 0.014, 7);
            }
        }
    });
    // Her wardrobe, which has come down before anybody asked it to.
    let (hx, hz, high) = (0.27f32, 0.52f32, 1.86f32);
    let mut g = Geo::default();
    let wood: Tint = [0.44, 0.27, 0.15];
    g.mat(Mat::Panel, wood);
    g.bevel(v3(-hx, 0.08, -hz), v3(hx, high - 0.06, hz), 0.012);
    g.mat(Mat::Panel, shade(wood, 0.8));
    g.bevel(v3(-hx - 0.02, 0.0, -hz - 0.01), v3(hx + 0.03, 0.10, hz + 0.01), 0.012);
    g.bevel(v3(-hx - 0.02, high - 0.08, -hz - 0.02), v3(hx + 0.05, high, hz + 0.02), 0.018);
    for s in [-1.0f32, 1.0] {
        g.mat(Mat::Panel, shade(wood, 1.15));
        g.bevel(v3(hx - 0.004, 0.14, (s * 0.01).min(s * 0.49)), v3(hx + 0.018, high - 0.12, (s * 0.01).max(s * 0.49)), 0.006);
        g.mat(Mat::Panel, shade(wood, 1.4));
        for (y0, y1) in [(0.24f32, 0.86f32), (0.96, 1.64)] {
            g.bevel(v3(hx + 0.010, y0, (s * 0.09).min(s * 0.41)), v3(hx + 0.030, y1, (s * 0.09).max(s * 0.41)), 0.012);
        }
        g.mat(Mat::Bronze, BRASS);
        g.place(v3(hx + 0.016, 0.92, s * 0.045), Quat::from_rotation_z(-FRAC_PI_2), |g| g.lathe(&[v2(0.008, 0.0), v2(0.008, 0.018), v2(0.017, 0.026), v2(0.014, 0.038), v2(0.0, 0.042)], 12));
    }
    let hull = boxes(&[(v3(-hx - 0.01, 0.0, -hz), v3(hx + 0.03, high, hz))]);
    let road = Way::carried(&[BIG, BIG + v3(-0.5, 0.52, 0.0), v3(HEAD + 1.4, UP * 0.66 + 0.2, BIG.z), v3(2.55, UP + 0.18, BIG.z - 0.05), v3(2.22, UP + 0.15, 2.1), HOME]);
    let k = both(w, area, "wardrobe", Iso::ID, g.mesh, hull, Motion::Along { way: road, soft: 0.12 }, Drive::Flag("wardrobe"), 0.62, Noise::Wood);
    w.parts[k].solid = true;
    w.stopped.push(Stopped {
        parts: vec![k],
        flag: "wardrobe",
        words: ["Send it back up", "Let it come down"],
        under: vec![(v3(X0, UP - 0.2, 1.0), v3(HEAD, UP + 2.0, ZS)), (v3(HEAD, -0.1, STAIR), v3(FOOT, UP + 2.0, ZS)), (v3(FOOT, -0.1, STAIR - 0.1), v3(8.0, 2.2, ZS))],
        mind: "It would want to come up through where you are standing.",
        ..Default::default()
    });
    // Something came in with the coats, once.
    b.ghost("wet on the boards", Support::Rests, |g| {
        let mut r = Rng::new(2209);
        for i in 0..11 {
            g.mat(Mat::Plaster, [0.94, 0.96, 1.0]);
            let (x, z, s) = (HOME.x + 0.36 + r.range(0.0, 0.20), HOME.z + r.range(-0.42, 0.42), r.range(0.015, 0.045));
            g.at(v3(x, UP + 0.006, z), |g| g.lathe(&[v2(s, 0.0), v2(s * 0.7, s * 0.25), v2(0.0, s * 0.36)], 9));
            if i % 3 == 0 {
                g.mat(Mat::Grass, [0.12, 0.26, 0.14]);
                g.bar(v3(x, UP + 0.010, z + 0.05), v3(x + 0.045, UP + 0.012, z + 0.075), 0.0022, 0.001, 4);
            }
        }
    });
    b.interact(Interact::new("snow", "Look at the floor", Verb::Listen(&["Snow, and a few needles off a fir tree, trodden out from where the wardrobe stood. It has not melted. It has been four o'clock."]), v3(HOME.x + 0.46, UP + 0.05, HOME.z), 0.40, 2.3));
}

fn windows(w: &mut World, b: &mut AreaBuilder, area: usize) {
    // On the street: only the light of it.
    let mut panes = Geo::default();
    let front = [Hole { x: 5.3, w: 1.4, sill: UP + 0.55, spring: UP + 1.80, rise: 0.0 }, Hole { x: 9.4, w: 1.9, sill: 0.95, spring: 2.10, rise: 0.0 }, Hole { x: 9.1, w: 1.2, sill: UP + 0.75, spring: UP + 1.90, rise: 0.0 }];
    b.solid("street windows", Support::Fixed, |g| {
        for o in front {
            g.place(v3(o.x, 0.0, ZS - 0.02), Quat::from_rotation_y(PI), |g| {
                let c = Hole { x: 0.0, ..o };
                casement(g, c, 0.05, None);
                g.mat(Mat::Wood, shade(BEAM, 1.2));
                let h = o.w * 0.5;
                for s in [-1.0f32, 1.0] {
                    g.bevel(v3(s * (h + 0.05) - 0.055, o.sill - 0.05, -0.05), v3(s * (h + 0.05) + 0.055, o.spring + 0.06, 0.03), 0.008);
                }
                g.bevel(v3(-h - 0.11, o.spring, -0.05), v3(h + 0.11, o.spring + 0.11, 0.035), 0.008);
                g.bevel(v3(-h - 0.14, o.sill - 0.07, -0.05), v3(h + 0.14, o.sill, 0.13), 0.010);
            });
        }
    });
    for o in front {
        panes.mat(Mat::Glow, [0.80, 0.66, 0.46]);
        let (h, z) = (o.w * 0.5, ZS + 0.004);
        panes.quad(v3(o.x + h, o.sill, z), v3(o.x - h, o.sill, z), v3(o.x - h, o.spring, z), v3(o.x + h, o.spring, z));
        b.a.beacons.push(Beacon { flag: "house-day", pos: v3(o.x, (o.sill + o.spring) * 0.5, ZS - 1.1), size: 0.0, color: v3(1.0, 0.80, 0.55) * 0.34, reach: 7.5 });
    }
    seen(w, area, "day in the windows", Iso::ID, panes.mesh, Motion::Here, Drive::While("", "evening"), 1.0, Noise::None);
    b.a.beacons.push(Beacon { flag: "house-day", pos: v3(0.7, UP + 1.6, 0.0), size: 0.0, color: v3(1.0, 0.82, 0.58) * 0.30, reach: 6.5 });
    b.a.beacons.push(Beacon { flag: "house-day", pos: v3(PARLOUR.x, 1.5, ZG + 0.9), size: 0.0, color: v3(0.94, 0.86, 0.70) * 0.30, reach: 5.5 });
    // On the garden: the garden.
    b.solid("garden windows", Support::Fixed, |g| g.at(v3(0.0, 0.0, ZG - 0.07), |g| {
        bars(g, SINK);
        bars(g, PARLOUR);
        // His is open. It is hinged at the top of the apple tree side.
        let h = LOOK.w * 0.5;
        g.mat(Mat::Wood, shade(BEAM, 1.2));
        g.bevel(v3(LOOK.x - h - 0.10, LOOK.sill - 0.07, -0.18), v3(LOOK.x + h + 0.10, LOOK.sill + 0.006, 0.20), 0.010);
        for s in [-1.0f32, 1.0] {
            g.place(v3(LOOK.x + s * (h - 0.02), 0.0, -0.13), Quat::from_rotation_y(s * 1.9), |g| {
                let o = Hole { x: -s * h * 0.5, w: h, sill: LOOK.sill + 0.02, spring: LOOK.spring - 0.02, rise: 0.0 };
                g.mat(Mat::Wood, [0.80, 0.76, 0.66]);
                for x in [o.x - h * 0.5 + 0.025, o.x + h * 0.5 - 0.025] {
                    g.bevel(v3(x - 0.025, o.sill, -0.018), v3(x + 0.025, o.spring, 0.018), 0.005);
                }
                for y in [o.sill, (o.sill + o.spring) * 0.5, o.spring - 0.045] {
                    g.bevel(v3(o.x - h * 0.5, y, -0.016), v3(o.x + h * 0.5, y + 0.045, 0.016), 0.005);
                }
            });
        }
    }));
    b.rough("window stops", Support::Fixed, |g| {
        for o in [SINK, PARLOUR, LOOK] {
            g.boxy(v3(o.x - o.w * 0.5, o.sill, ZG - 0.10), v3(o.x + o.w * 0.5, o.spring, ZG - 0.04));
        }
    });
}

fn landing(b: &mut AreaBuilder) {
    let paint = [0.42, 0.46, 0.38];
    b.solid("her door", Support::Fixed, |g| g.place(v3(5.0, UP, -0.95), Quat::IDENTITY, |g| g.with(Affine3A::from_scale(v3(1.0 / 1.12, 2.045 / 2.08, 1.0)), |g| g.add(&rooms::leaf(paint)))));
    b.interact(Interact::on_door("her-room", "Try the door", Verb::Listen(&["Her room. It is not locked. You find that you have shut it again."]), &Iso::new(v3(5.5, UP, -0.89), Quat::IDENTITY)));
    b.solid("his door", Support::Fixed, |g| g.place(v3(7.27, UP + 0.008, -0.02), Quat::from_rotation_y(-0.12), |g| g.with(Affine3A::from_scale(v3(0.9, 0.97, 1.0)), |g| g.add(&rooms::leaf([0.30, 0.40, 0.48])))));
    b.ghost("card on his door", Support::Fixed, |g| {
        g.mat(Mat::Paper, [0.86, 0.80, 0.64]);
        g.boxy(v3(7.1335, UP + 1.50, -0.60), v3(7.139, UP + 1.74, -0.14));
    });
    b.a.signs.push(Sign { text: "NO GROWN UPS\nknock", pose: Iso::new(v3(7.132, UP + 1.62, -0.37), Quat::from_rotation_y(-FRAC_PI_2)), w: 0.44, h: 0.22, size: 0.058, ink: [0.20, 0.14, 0.12], ..Default::default() });
    // A runner, and a chest with a candle and everybody's ironing on it.
    b.ghost("landing runner", Support::Rests, |g| fittings::runner(g, v3(2.3, UP + 0.006, -0.1), v3(6.7, UP + 0.006, 0.3), 0.34));
    b.solid("linen", Support::Rests, |g| g.place(v3(3.7, UP + 0.005, -0.60), Quat::IDENTITY, |g| {
        g.mat(Mat::Panel, [0.40, 0.27, 0.16]);
        g.bevel(v3(-0.55, 0.0, -0.26), v3(0.55, 0.52, 0.24), 0.014);
        g.mat(Mat::Panel, [0.46, 0.31, 0.19]);
        g.bevel(v3(-0.58, 0.51, -0.27), v3(0.58, 0.57, 0.27), 0.014);
        let mut r = Rng::new(2214);
        for k in 0..7 {
            g.mat(fittings::LINEN, shade([0.92, 0.90, 0.84], r.range(0.92, 1.05)));
            let y = 0.57 + 0.045 * k as f32;
            g.bevel(v3(-0.44 + 0.01 * r.s(), y, -0.19), v3(-0.06 + 0.01 * r.s(), y + 0.044, 0.16), 0.014);
        }
        g.mat(Mat::Iron, [0.16, 0.16, 0.17]);
        g.at(v3(0.25, 0.57, 0.0), |g| { g.bevel(v3(-0.11, 0.0, -0.055), v3(0.11, 0.05, 0.055), 0.015); g.bar(v3(-0.07, 0.11, 0.0), v3(0.07, 0.11, 0.0), 0.014, 0.014, 8); g.bar(v3(-0.06, 0.04, 0.0), v3(-0.06, 0.11, 0.0), 0.007, 0.007, 6); g.bar(v3(0.06, 0.04, 0.0), v3(0.06, 0.11, 0.0), 0.007, 0.007, 6); });
    }));
    b.interact(Interact::new("ironing", "Look at the ironing", Verb::Listen(&["Sheets, ironed until they ring when you knock on them. There is one missing."]), v3(3.5, UP + 0.72, -0.55), 0.34, 2.3));
}

fn bedroom(b: &mut AreaBuilder) {
    let bed = Iso::new(v3(X1 - 0.52, UP + 0.005, 1.75), Quat::IDENTITY);
    b.solid("his bed", Support::Rests, |g| g.place(bed.p, bed.q, |g| cot(g, 0.42, 0.86, [0.34, 0.24, 0.20])));
    b.interact(Interact::new("his-bed", "Look at the bed", Verb::Listen(&["It has been made up with a bolster in it, in a boy's coat, with a turnip for the head. The turnip has been given a parting."]), bed.p + v3(0.0, 0.7, 0.4), 0.45, 2.6));
    b.solid("in the bed", Support::Rests, |g| g.place(bed.p, bed.q, |g| {
        g.mat(Mat::Cloth, [0.24, 0.30, 0.42]);
        g.with(Affine3A::from_scale_rotation_translation(v3(0.17, 0.09, 0.48), Quat::IDENTITY, v3(0.0, 0.58, -0.05)), |g| crate::places::figures::ball(g, 14));
        g.mat(Mat::Plaster, [0.90, 0.86, 0.80]);
        g.with(Affine3A::from_scale_rotation_translation(v3(0.095, 0.085, 0.10), Quat::IDENTITY, v3(0.0, 0.69, 0.60)), |g| crate::places::figures::ball(g, 14));
        g.mat(Mat::Cloth, [0.52, 0.24, 0.40]);
        g.with(Affine3A::from_scale_rotation_translation(v3(0.080, 0.070, 0.060), Quat::IDENTITY, v3(0.0, 0.70, 0.655)), |g| crate::places::figures::ball(g, 12));
    }));
    // Sums, under the window, and how he went.
    b.solid("his table", Support::Rests, |g| {
        g.at(v3(8.35, UP + 0.005, ZG + 0.38), |g| {
            props::table(g, 0.95, 0.56, 0.68);
            g.place(v3(0.16, 0.68, 0.02), Quat::from_rotation_y(0.15), |g| props::open_book(g, 0.24, [0.20, 0.26, 0.22], 13));
            g.at(v3(-0.28, 0.68, -0.10), |g| basket(g, 0.07, 0.10));
        });
        g.place(v3(9.35, UP + 0.005, ZG + 0.44), Quat::from_rotation_y(2.6), chair);
    });
    b.solid("sheets, knotted", Support::Hangs, |g| {
        g.mat(fittings::LINEN, [0.90, 0.88, 0.82]);
        let foot = on(LOOK.x - 0.1, ZG - 0.75);
        let line = [bed.p + v3(-0.42, 0.34, -0.80), v3(10.0, UP + 0.06, 0.2), v3(9.7, UP + 0.05, -1.6), v3(9.35, UP + 0.30, ZG + 0.12), v3(9.2, LOOK.sill + 0.05, ZG - 0.02), v3(9.2, LOOK.sill - 0.02, ZG - 0.34), v3(9.15, 2.0, ZG - 0.36), v3(9.10, 0.9, ZG - 0.37), foot + Vec3::Y * 0.05];
        g.sweep(&ngon(8, 0.052, 0.0), &line, v3(1.0, 0.1, 0.0).normalize(), false, true);
        for p in [v3(9.7, UP + 0.07, -1.6), v3(9.16, 2.55, ZG - 0.36), v3(9.12, 1.25, ZG - 0.37)] {
            g.with(Affine3A::from_scale_rotation_translation(v3(0.075, 0.06, 0.075), Quat::IDENTITY, p), |g| crate::places::figures::ball(g, 12));
        }
    });
    b.interact(Interact::new("house-sums", "Read the exercise book", Verb::Read("house-sums"), v3(8.51, UP + 0.75, ZG + 0.40), 0.26, 2.4));
    b.interact(Interact::new("his-window", "Look out", Verb::Listen(&["A sheet, and another sheet, and a third, all the way down to the beans. There are footprints in the beans, going away. They are quite small."]), v3(LOOK.x, UP + 1.3, ZG - 0.05), 0.5, 2.6));
    b.solid("his shelf", Support::Fixed, |g| {
        g.place(v3(X1 - 0.005, UP + 0.005, -1.1), Quat::from_rotation_y(-FRAC_PI_2), |g| shelves(g, 1.1, 1.25, 3, 0.6, 2216));
        // A ship in a bottle; a sword of two laths.
        g.at(v3(X1 - 0.13, UP + 1.226, -1.25), |g| {
            g.mat(Mat::Wood, [0.50, 0.34, 0.20]);
            g.bevel(v3(-0.06, 0.0, -0.16), v3(0.06, 0.02, 0.16), 0.004);
            g.place(v3(0.0, 0.065, -0.15), Quat::from_rotation_x(FRAC_PI_2), |g| { g.mat(Mat::Marble, [0.50, 0.62, 0.58]); g.lathe(&[v2(0.0, 0.0), v2(0.05, 0.0), v2(0.05, 0.20), v2(0.016, 0.25), v2(0.016, 0.31), v2(0.0, 0.31)], 16) });
        });
        g.mat(Mat::Wood, [0.76, 0.60, 0.38]);
        g.place(v3(X1 + 0.001, UP + 1.95, -1.1), Quat::from_rotation_x(1.05), |g| {
            g.bevel(v3(-0.022, -0.40, -0.028), v3(0.0, 0.36, 0.028), 0.006);
            g.bevel(v3(-0.034, -0.22, -0.12), v3(0.004, -0.17, 0.12), 0.006);
        });
    });
    // Whoever lives behind the skirting, and has furnished.
    b.ghost("behind the skirting", Support::Fixed, |g| g.place(v3(7.75, UP, ZS - 0.024), Quat::from_rotation_y(PI), |g| {
        g.mat(Mat::Slate, [0.05, 0.04, 0.035]);
        g.boxy(v3(-0.035, 0.0, -0.002), v3(0.035, 0.085, 0.0015));
        g.mat(Mat::Wood, [0.72, 0.56, 0.36]);
        g.place(v3(0.036, 0.0, 0.001), Quat::from_rotation_y(-1.9), |g| g.boxy(v3(-0.066, 0.002, -0.002), v3(0.0, 0.082, 0.002)));
        // A hairpin to go up by, a cotton reel to sit on, and a picture of a queen.
        g.mat(Mat::Iron, [0.42, 0.42, 0.45]);
        for s in [-1.0f32, 1.0] {
            g.bar(v3(-0.10 + s * 0.006, 0.003, 0.040), v3(-0.10 + s * 0.006, 0.135, 0.004), 0.0013, 0.0013, 5);
        }
        for k in 0..6 {
            let t = (k as f32 + 0.5) / 6.5;
            let p = v3(-0.10, 0.003, 0.040).lerp(v3(-0.10, 0.135, 0.004), t);
            g.bar(p - Vec3::X * 0.007, p + Vec3::X * 0.007, 0.0008, 0.0008, 4);
        }
        g.at(v3(0.115, 0.003, 0.035), |g| { g.mat(Mat::Wood, [0.80, 0.66, 0.44]); g.lathe(&[v2(0.0, 0.0), v2(0.014, 0.0), v2(0.014, 0.004), v2(0.009, 0.005), v2(0.009, 0.021), v2(0.014, 0.022), v2(0.014, 0.026), v2(0.0, 0.026)], 14); g.mat(Mat::Cloth, [0.60, 0.14, 0.12]); g.lathe(&[v2(0.012, 0.0052), v2(0.0125, 0.013), v2(0.012, 0.0208)], 14) });
        g.mat(Mat::Paper, [0.94, 0.90, 0.80]);
        g.boxy(v3(0.072, 0.075, 0.0), v3(0.094, 0.101, 0.0022));
        g.mat(Mat::Paper, [0.55, 0.16, 0.16]);
        g.boxy(v3(0.075, 0.078, 0.001), v3(0.091, 0.098, 0.0026));
    }));
    b.interact(Interact::new("small-door", "Look at the skirting", Verb::Listen(&["A door about as high as your finger, left open, and a hairpin with rungs on it. They have hung a postage stamp. Nobody is at home. There is a cotton reel pulled up to where the window would be."]), v3(7.76, UP + 0.07, ZS - 0.06), 0.24, 2.3));
}

fn kitchen(w: &mut World, b: &mut AreaBuilder, area: usize) {
    b.solid("hearth", Support::Rests, |g| g.place(FIRE, Quat::from_rotation_y(FRAC_PI_2), |g| hearth(g, UP - 0.20)));
    for (k, (p, fuel)) in [(v3(-0.04, 0.24, -0.30), Fuel::Torch), (v3(-0.19, 0.19, -0.27), Fuel::Candle), (v3(0.13, 0.19, -0.33), Fuel::Candle)].into_iter().enumerate() {
        w.wicks.push(WickDef { id: format!("house-fire-{k}"), area, pos: FIRE + Quat::from_rotation_y(FRAC_PI_2) * p, body: None, part: None, fuel, lit: true, shadow: false, mesh: None });
    }
    // The guard, on its face.
    let mut g = Geo::default();
    let (hw, hh) = (0.52f32, 0.72f32);
    g.mat(Mat::Bronze, shade(BRASS, 0.9));
    for (a, c) in [(v3(0.0, 0.015, -hw), v3(0.0, hh, -hw)), (v3(0.0, 0.015, hw), v3(0.0, hh, hw)), (v3(0.0, hh, -hw), v3(0.0, hh, hw)), (v3(0.0, 0.05, -hw), v3(0.0, 0.05, hw))] {
        g.bar(a, c, 0.014, 0.014, 8);
    }
    for s in [-1.0f32, 1.0] {
        g.bar(v3(-0.13, 0.012, s * hw), v3(0.13, 0.012, s * hw), 0.012, 0.012, 7);
    }
    g.mat(Mat::Iron, [0.24, 0.22, 0.20]);
    for k in 1..26 {
        let z = mix(-hw, hw, k as f32 / 26.0);
        g.bar(v3(0.0, 0.05, z), v3(0.0, hh, z), 0.0024, 0.0024, 4);
    }
    for k in 1..17 {
        let y = mix(0.05, hh, k as f32 / 17.0);
        g.bar(v3(0.0, y, -hw), v3(0.0, y, hw), 0.0024, 0.0024, 4);
    }
    let k = both(w, area, "fireguard", Iso::new(GUARD, Quat::from_rotation_z(FRAC_PI_2)), g.mesh, boxes(&[(v3(-0.03, 0.0, -hw - 0.02), v3(0.03, hh + 0.02, hw + 0.02))]), Motion::Turn { axis: Vec3::Z, angle: -FRAC_PI_2 }, Drive::Flag("guard"), 1.6, Noise::Iron);
    w.stopped.push(Stopped { parts: vec![k], flag: "guard", words: ["Stand it up again", "Let it fall"], until: "key", ..Default::default() });
    // A key that was thrown, and not caught.
    let arc = Way::carried(&[KEY, v3(9.45, 1.46, -0.74), v3(9.93, 0.86, -0.84), v3(9.94, 0.42, -0.85), v3(9.82, 0.10, -0.86), LAND]);
    w.meshes.push(Mesh::default());
    let fly = w.parts.len();
    w.parts.push(Part { on: None, id: "key, thrown", area, pose: Iso::new(KEY, Quat::IDENTITY), mesh: w.meshes.len() - 1, hull: None, solid: false, motion: Motion::Along { way: arc, soft: 0.04 }, by: Drive::Flag("key"), speed: 1.7, noise: Noise::None, plumb: false, flies: true });
    let mut g = Geo::default();
    g.mat(Mat::Iron, [0.34, 0.31, 0.28]);
    g.place(Vec3::ZERO, Quat::from_rotation_y(0.7), |g| {
        g.bar(v3(-0.055, 0.0, 0.0), v3(0.085, 0.0, 0.0), 0.0085, 0.0075, 9);
        g.bevel(v3(0.045, -0.004, 0.0), v3(0.060, 0.004, 0.036), 0.001);
        g.bevel(v3(0.066, -0.004, 0.0), v3(0.080, 0.004, 0.042), 0.001);
        let bow: Vec<Vec3> = (0..18).map(|i| { let t = TAU * i as f32 / 18.0; v3(-0.088 + 0.034 * t.cos(), 0.0, 0.030 * t.sin()) }).collect();
        g.sweep(&ngon(7, 0.0072, 0.0), &bow, Vec3::Y, true, false);
    });
    let k = both(w, area, "key", Iso::new(KEY, Quat::IDENTITY), g.mesh, boxes(&[(v3(-0.13, -0.02, -0.07), v3(0.10, 0.02, 0.09))]), Motion::Here, Drive::While("", "has-key"), 1.0, Noise::None);
    w.parts[k].on = Some(fly);
    w.parts[k].flies = true;
    w.thin.push(k);
    w.stopped.push(Stopped { parts: vec![k, fly], flag: "key", words: ["Let it land", "Throw it back"], lets: vec![("guard", true, "It is on its way into the fire. She never could throw.")], until: "key", ..Default::default() });
    b.interact(Interact::new("take-key", "Pick up the key", Verb::Hail { flag: "has-key", note: 0.0 }, LAND + Vec3::Y * 0.03, 0.30, 2.6).after("key").until("has-key"));
    // The table, laid.
    let t = Iso::yaw(v3(6.35, 0.005, 0.85), 0.0);
    b.solid("tea", Support::Rests, |g| {
        g.place(t.p, t.q, |g| {
            props::table(g, 1.5, 0.84, 0.76);
            for s in [-1.0f32, 1.0] {
                g.at(v3(s * 0.44, 0.76, 0.04), |g| { fittings::plate(g, 0.115); });
            }
            g.at(v3(0.44, 0.772, 0.04), |g| {
                g.mat(Mat::Plaster, [0.72, 0.48, 0.24]);
                g.bevel(v3(-0.05, 0.0, -0.045), v3(0.05, 0.022, 0.045), 0.008);
                g.mat(Mat::Wax, [0.62, 0.12, 0.10]);
                g.bevel(v3(-0.045, 0.020, -0.040), v3(0.045, 0.027, 0.040), 0.004);
            });
            g.at(v3(0.02, 0.76, -0.14), |g| teapot(g, [0.36, 0.22, 0.16]));
            g.at(v3(0.58, 0.76, 0.22), |g| teacup(g, true));
            g.at(v3(-0.20, 0.76, 0.18), |g| {
                g.mat(Mat::Plaster, [0.88, 0.88, 0.84]);
                g.lathe(&[v2(0.0, 0.0), v2(0.036, 0.0), v2(0.050, 0.04), v2(0.034, 0.085), v2(0.040, 0.105), v2(0.034, 0.105), v2(0.0, 0.07)], 16);
            });
        });
        g.place(v3(5.45, 0.005, 1.05), Quat::from_rotation_y(FRAC_PI_2 + 0.1), chair);
        g.place(v3(7.30, 0.005, 0.60), Quat::from_rotation_y(-FRAC_PI_2 - 0.5), chair);
    });
    paper(b, "house-tea", "Read the note", "house-tea", Iso::new(t.p + v3(-0.06, 0.766, 0.22), Quat::from_rotation_y(0.2) * Quat::from_rotation_x(-FRAC_PI_2)), v2(0.15, 0.20));
    // Sink, dresser, and the clock.
    b.solid("sink", Support::Rests, |g| g.at(v3(SINK.x, 0.005, ZG + 0.30), |g| {
        g.mat(Mat::Brick, [0.92, 0.84, 0.76]);
        for s in [-1.0f32, 1.0] {
            g.boxy(v3(s * 0.50 - 0.10, 0.0, -0.28), v3(s * 0.50 + 0.10, 0.66, 0.24));
        }
        g.mat(Mat::Plaster, [0.84, 0.83, 0.78]);
        g.bevel(v3(-0.64, 0.655, -0.29), v3(0.64, 0.70, 0.29), 0.012);
        for (a, c) in [(v3(-0.64, 0.69, 0.23), v3(0.64, 0.86, 0.29)), (v3(-0.64, 0.69, -0.29), v3(0.64, 0.86, -0.23)), (v3(-0.64, 0.69, -0.29), v3(-0.58, 0.86, 0.29)), (v3(0.58, 0.69, -0.29), v3(0.64, 0.86, 0.29))] {
            g.bevel(a, c, 0.012);
        }
    }));
    b.solid("dresser", Support::Rests, |g| g.place(v3(8.9, 0.005, ZS - 0.005), Quat::from_rotation_y(PI), |g| {
        g.at(v3(-0.9, 0.0, 0.0), |_| {});
        g.mat(Mat::Panel, [0.42, 0.30, 0.18]);
        g.bevel(v3(-1.0, 0.0, 0.0), v3(0.6, 0.80, 0.42), 0.012);
        g.mat(Mat::Panel, [0.50, 0.36, 0.22]);
        g.bevel(v3(-1.03, 0.79, 0.0), v3(0.63, 0.83, 0.45), 0.008);
        for k in 0..3 {
            g.bevel(v3(-0.97 + 0.52 * k as f32, 0.10, 0.415), v3(-0.49 + 0.52 * k as f32, 0.70, 0.435), 0.010);
        }
        for k in 0..5 {
            g.at(v3(-0.80 + 0.30 * k as f32, 0.83, 0.20), |g| if k % 2 == 0 { teacup(g, true) } else { for j in 0..4 { g.at(Vec3::Y * 0.012 * j as f32, |g| { fittings::plate(g, 0.095); }) } });
        }
    }));
    b.solid("kitchen clock", Support::Fixed, |g| g.place(v3(5.55, 1.85, STAIR - 0.12), Quat::from_rotation_y(PI), |g| fittings::stopped_clock(g, 0.17)));
    let p = v3(4.664, 1.55, 0.75);
    b.solid("kitchen slate", Support::Fixed, |g| g.place(p, Quat::from_rotation_y(FRAC_PI_2), |g| {
        g.mat(Mat::Wood, [0.62, 0.46, 0.28]);
        g.bevel(v3(-0.26, -0.34, -0.012), v3(0.26, 0.34, 0.010), 0.006);
        g.mat(Mat::Slate, [0.16, 0.17, 0.18]);
        g.boxy(v3(-0.22, -0.30, 0.0), v3(0.22, 0.30, 0.0125));
    }));
    b.a.signs.push(Sign { text: "flour\nbuttons\nstring\n\nHome by FIVE.\nI mean it.", pose: Iso::new(p + Vec3::X * 0.0135, Quat::from_rotation_y(FRAC_PI_2)), w: 0.42, h: 0.56, size: 0.062, ink: [0.90, 0.90, 0.86], ..Default::default() });
    // How tall he has been, on the door-post.
    b.ghost("marks on the door-post", Support::Fixed, |g| {
        g.mat(Mat::Paper, [0.88, 0.80, 0.62]);
        let x = 4.6 + T * 0.5 + 0.0236;
        for k in 0..9 {
            let y = 0.78 + 0.062 * k as f32;
            g.boxy(v3(x - 0.002, y, -0.085), v3(x, y + 0.005, -0.02 - 0.02 * (k % 2) as f32));
        }
    });
    b.interact(Interact::new("door-post", "Look at the door-post", Verb::Listen(&["Nine lines with a knife, one for each year. The top one has been gone over so many times that it is more of a groove. It has not got any higher. She kept looking."]), v3(4.72, 1.05, -0.06), 0.34, 2.2));
    // The way out.
    let hinge = v3(BACK - 0.495, 0.006, ZG - 0.06);
    let mut g = Geo::default();
    g.with(Affine3A::from_scale(v3(0.99 / 1.108, 2.035 / 2.07, 1.0)), |g| g.add(&rooms::leaf([0.20, 0.34, 0.28])));
    let k = both(w, area, "back door", Iso::new(hinge, Quat::IDENTITY), g.mesh, boxes(&[(v3(0.0, 0.0, -0.05), v3(0.99, 2.03, 0.035))]), Motion::Turn { axis: Vec3::Y, angle: 1.75 }, Drive::Flag("back-door"), 1.1, Noise::Wood);
    w.parts[k].solid = true;
    let d = Iso::new(v3(BACK, 0.0, ZG), Quat::IDENTITY);
    b.interact(Interact::on_door("back-locked", "Try the door", Verb::Listen(&["Locked, and no key in it. There is a thread of smoke-coloured wool on the nail, where the key would hang."]), &d).until("has-key"));
    b.interact(Interact::on_door("back-unlock", "Unlock the door", Verb::Hail { flag: "back-door", note: 0.0 }, &d).after("has-key").until("back-door"));
    // Pans, biggest first, and a shelf of jars.
    b.solid("pans", Support::Fixed, |g| {
        g.mat(Mat::Wood, shade(BEAM, 1.3));
        g.bevel(v3(X1 - 0.03, 1.86, 1.40), v3(X1 + 0.01, 1.94, 3.00), 0.006);
        for k in 0..5 {
            let (z, s) = (1.60 + 0.30 * k as f32, 0.145 - 0.018 * k as f32);
            g.mat(Mat::Iron, BLACK);
            g.bar(v3(X1 - 0.02, 1.90, z), v3(X1 - 0.075, 1.915, z), 0.007, 0.006, 6);
            g.bevel(v3(X1 - 0.062, 1.50, z - 0.012), v3(X1 - 0.050, 1.925, z + 0.012), 0.003);
            g.mat(Mat::Bronze, [0.86, 0.44, 0.24]);
            g.place(v3(X1 - 0.03, 1.50 - s + 0.02, z), Quat::from_rotation_z(FRAC_PI_2), |g| g.lathe(&[v2(0.0, 0.0), v2(s * 0.92, 0.0), v2(s, 0.012), v2(s, 0.075), v2(s + 0.006, 0.080), v2(s - 0.008, 0.080), v2(s - 0.010, 0.014), v2(0.0, 0.012)], 24));
        }
    });
    b.ghost("rag rug", Support::Rests, |g| g.at(v3(8.5, 0.005, 1.1), |g| rug(g, 0.60, 1.3, 2217)));
}

fn parlour(b: &mut AreaBuilder) {
    b.solid("parlour door", Support::Fixed, |g| g.place(v3(4.53, 0.008, -1.12), Quat::from_rotation_y(PI - 0.15), |g| g.with(Affine3A::from_scale(v3(0.9, 0.97, 1.0)), |g| g.add(&rooms::leaf([0.42, 0.46, 0.38])))));
    let desk = v3(2.42, 0.005, -0.3);
    b.solid("her desk", Support::Rests, |g| {
        g.place(desk, Quat::from_rotation_y(FRAC_PI_2), |g| {
            props::table(g, 1.5, 0.76, 0.76);
            g.place(v3(-0.36, 0.76, 0.04), Quat::from_rotation_y(0.12), |g| props::open_book(g, 0.28, [0.30, 0.16, 0.12], 15));
            g.mat(Mat::Paper, [0.94, 0.91, 0.80]);
            g.place(v3(0.16, 0.761, 0.02), Quat::from_rotation_y(-0.10), |g| {
                g.boxy(v3(-0.15, 0.0, -0.22), v3(0.15, 0.003, 0.22));
                g.mat(Mat::Wax, [0.42, 0.05, 0.05]);
                g.at(v3(0.09, 0.003, 0.15), |g| g.lathe(&[v2(0.028, 0.0), v2(0.026, 0.006), v2(0.0, 0.007)], 14));
            });
            // A saucer, and nothing on it.
            g.at(v3(0.50, 0.762, 0.10), |g| { fittings::plate(g, 0.075); });
        });
        g.place(v3(3.15, 0.005, -0.1), Quat::from_rotation_y(-FRAC_PI_2 - 0.9), chair);
    });
    let at = |x: f32, z: f32| desk + Quat::from_rotation_y(FRAC_PI_2) * v3(x, 0.80, z);
    b.interact(Interact::new("house-book", "Read her book", Verb::Read("house-book"), at(-0.36, 0.04), 0.22, 2.3));
    b.interact(Interact::new("house-deed", "Read the agreement", Verb::Read("house-deed"), at(0.16, 0.02), 0.22, 2.3));
    b.interact(Interact::new("saucer", "Look at the saucer", Verb::Listen(&["A saucer, with a ring on it where the cup was. She has taken her tea out with her."]), at(0.50, 0.10), 0.15, 2.3));
    b.solid("parlour shelves", Support::Rests, |g| g.place(v3(3.6, 0.005, STAIR - 0.125), Quat::from_rotation_y(PI), |g| shelves(g, 1.5, 2.0, 5, 0.9, 2218)));
    b.solid("parlour picture", Support::Fixed, |g| g.place(v3(X0 + 0.002, 1.72, -0.30), Quat::from_rotation_y(FRAC_PI_2), |g| {
        fittings::frame(g, 0.62, 0.44);
        g.mat(Mat::Paper, [0.58, 0.62, 0.60]);
        g.boxy(v3(-0.32, -0.23, 0.0), v3(0.32, 0.23, 0.012));
        g.mat(Mat::Paper, [0.52, 0.34, 0.16]);
        g.boxy(v3(-0.32, -0.23, 0.0), v3(0.32, -0.06, 0.014));
        g.mat(Mat::Paper, [0.20, 0.17, 0.14]);
        g.boxy(v3(0.045, -0.07, 0.0), v3(0.060, 0.14, 0.016));
        g.mat(Mat::Paper, [0.68, 0.36, 0.10]);
        g.boxy(v3(-0.01, 0.04, 0.0), v3(0.12, 0.17, 0.018));
    }));
    b.ghost("parlour rug", Support::Rests, |g| g.at(v3(3.3, 0.005, -1.9), |g| rug(g, 0.7, 1.2, 2219)));
}

fn garden(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let _ = (w, area);
    b.solid("garden path", Support::Rests, |g| {
        let mut r = Rng::new(2221);
        let mut z = ZG - 0.80;
        while z > WALL + 0.3 {
            let l = r.range(0.50, 0.85);
            g.mat(Mat::Ashlar, shade([0.66, 0.62, 0.54], r.range(0.88, 1.08)));
            let y = lie(BACK, z - l * 0.5).max(lie(BACK - 0.5, z - l * 0.5)).max(lie(BACK + 0.5, z - l * 0.5));
            g.bevel(v3(BACK - 0.55 + 0.05 * r.s(), y - 0.12, z - l), v3(BACK + 0.55 + 0.05 * r.s(), y + 0.035, z - 0.03), 0.014);
            z -= l;
        }
    });
    let gate = Hole { x: BACK, w: 1.5, sill: -0.3, spring: 1.95, rise: 0.45 };
    b.solid("garden wall", Support::Shell, |g| {
        g.mat(Mat::Brick, [0.92, 0.80, 0.70]);
        g.at(v3(0.0, 0.0, WALL), |g| g.wall(-1.4, 14.4, -0.5, 2.75, 0.36, &[gate]));
        for x in [-1.25f32, 14.25] {
            g.boxy(v3(x - 0.18, -0.5, WALL), v3(x + 0.18, 2.75, ZG - 0.04));
        }
        g.mat(Mat::Carved, [0.70, 0.66, 0.57]);
        g.bevel(v3(-1.5, 2.74, WALL - 0.25), v3(14.5, 2.86, WALL + 0.25), 0.02);
        for x in [-1.25f32, 14.25] {
            g.bevel(v3(x - 0.25, 2.745, WALL + 0.24), v3(x + 0.25, 2.855, ZG - 0.05), 0.02);
        }
    });
    // Rows, and a good many footprints.
    b.solid("vegetables", Support::Rests, |g| {
        let mut r = Rng::new(2223);
        for row in 0..5 {
            for k in 0..8 {
                let (x, z) = (0.2 + 0.72 * k as f32 + 0.06 * r.s(), -6.4 - 0.95 * row as f32 + 0.06 * r.s());
                let s = r.range(0.8, 1.15);
                let dye = if row % 2 == 0 { [0.28, 0.44, 0.22] } else { [0.36, 0.30, 0.40] };
                g.place(on(x, z) - Vec3::Y * 0.02, Quat::from_rotation_y(r.f() * TAU), |g| {
                    g.mat(Mat::Cloth, shade(dye, r.range(0.8, 1.15)));
                    g.lathe(&[v2(0.0, 0.0), v2(0.07 * s, 0.01), v2(0.12 * s, 0.08 * s), v2(0.09 * s, 0.17 * s), v2(0.0, 0.20 * s)], 10);
                    for j in 0..13 {
                        let t = TAU * j as f32 * 0.382;
                        let k = j as f32 / 12.0;
                        g.mat(Mat::Cloth, shade(dye, r.range(0.65, 0.95) + 0.25 * k));
                        rooms::frond(g, v3(t.cos() * 0.05, 0.03 + 0.03 * k, t.sin() * 0.05) * s, v3(t.cos(), 0.25 + 1.3 * k, t.sin()), mix(0.33, 0.20, k) * s, mix(0.15, 0.10, k) * s, 0.35);
                    }
                });
            }
        }
        // Beans up poles, in a tent.
        for k in 0..7 {
            let z = -6.6 - 1.05 * k as f32;
            for s in [-1.0f32, 1.0] {
                pole(g, on(11.6 + s * 0.55, z) - Vec3::Y * 0.2, v3(11.6 - s * 0.04, 2.25, z), 0.018, 0.014);
                for j in 0..15 {
                    let t = (j as f32 + 0.6) / 15.5;
                    let p = on(11.6 + s * 0.55, z).lerp(v3(11.6 - s * 0.05, 2.1, z), t);
                    let a = r.f() * TAU;
                    g.mat(Mat::Cloth, shade([0.30, 0.42, 0.18], r.range(0.7, 1.3)));
                    for q in 0..2 {
                        rooms::frond(g, p, v3((a + q as f32 * 2.4).cos(), 0.1, (a + q as f32 * 2.4).sin()), r.range(0.20, 0.30), r.range(0.07, 0.10), -0.45);
                    }
                }
            }
        }
        pole(g, v3(11.6, 2.16, -6.2), v3(11.6, 2.16, -13.3), 0.018, 0.016);
    });
    // Bees, in three hives.
    b.solid("hives", Support::Rests, |g| {
        for (k, z) in [-12.6f32, -13.9, -15.2].into_iter().enumerate() {
            g.at(on(1.2 + 0.2 * k as f32, z), |g| {
                g.mat(Mat::Wood, shade(OLD, 0.9));
                g.bevel(v3(-0.34, -0.1, -0.34), v3(0.34, 0.30, 0.34), 0.012);
                for j in 0..9 {
                    let (a, c) = (j as f32 / 9.0, (j + 1) as f32 / 9.0);
                    let q = |t: f32| (1.0 - t * t).max(0.0).sqrt() * 0.30;
                    g.mat(Mat::Cloth, shade([0.80, 0.62, 0.32], 0.9 + 0.08 * (j % 2) as f32));
                    g.at(Vec3::Y * (0.30 + 0.52 * a), |g| g.lathe(&[v2(q(a), 0.0), v2(q(a) + 0.022, 0.030), v2(q(c), 0.058), v2(0.0, 0.058)], 20));
                }
                g.mat(Mat::Slate, [0.05, 0.04, 0.03]);
                g.boxy(v3(0.20, 0.31, -0.05), v3(0.325, 0.36, 0.05));
            });
        }
    });
    b.interact(Interact::new("hives", "Listen to the hives", Verb::Listen(&["They have been told. Somebody has come down to each of them in turn, as you are supposed to, and said that he is only out."]), on(1.4, -13.9) + v3(0.2, 0.6, 0.0), 0.6, 2.6));
    notice(b, "house-gate", "Read the card", "house-gate", Iso::yaw(on(BACK - 1.55, WALL + 0.9), 0.35));
}
