//! The town at the foot of the wood: a square, a clock that says four, and a
//! tree on its way down on to somebody's house. -z is towards the house.

use super::kit::*;
use super::wood::{self, Beech, Lay, Stood, Wood};
use crate::geo::*;
use crate::level::*;
use crate::places::gothic::{shade, Tint};
use crate::places::greenwood::green::board;
use crate::places::greenwood::houses::{self, House, BEAM, LIME, TILE};
use crate::places::props::{crate_box, fire_bowl};
use crate::rng::{fbm2, mix, noise2, smooth, Rng};
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const IN: f32 = 41.0;
/// The town wall, and the walk along the top of it.
pub const WALL: f32 = 20.0;
pub const WALK: f32 = 3.3;
/// The washing: how far to one side it is, and where its lines are.
pub const LINE: Vec3 = Vec3::new(-4.0, 1.16, 28.35);
pub const NEXT: Vec3 = Vec3::new(-4.0, 2.26, 24.95);
pub const LAST: Vec3 = Vec3::new(-4.0, 3.34, 21.02);
/// The balloon's basket, on the ground; and how high the gallery is.
pub const BASKET: Vec3 = Vec3::new(-8.72, 0.30, -4.5);
pub const GALLERY: f32 = 11.2;
/// The clock tower's middle.
pub const TOWER: Vec2 = Vec2::new(-13.6, -4.5);
/// Where the weight hangs, and the eye on it.
pub const WEIGHT: Vec3 = Vec3::new(-11.72, GALLERY + 0.95, -9.15);
pub const HOOK: Vec3 = Vec3::new(-9.5, GALLERY + 1.45, -9.4);
/// The tree: what it turns on, which way it was going, and which way it goes.
pub const ROOT: Vec3 = Vec3::new(10.4, 0.75, -10.5);
const TALL: f32 = 27.0;
const LEAN: f32 = 0.82;
/// The leads over the market hall, and the way in on to them from the house.
pub const LEADS: f32 = 5.0;
pub const WINDOW: Vec3 = Vec3::new(-2.95, LEADS, -26.2);
pub const SASH: Hole = Hole { x: 0.0, w: 1.10, sill: 0.0, spring: 2.05, rise: 0.0 };
/// The waggon, where it stopped and where it was going.
pub const WAGGON: Vec3 = Vec3::new(1.2, 0.03, -16.9);
const ROLLS: Vec3 = Vec3::new(1.6, 0.0, 14.6);

pub fn toward(x: f32) -> Vec3 {
    // The house first, and the leads after.
    Vec3::new(mix(-7.4, -16.9, x), 0.0, mix(-17.0, -11.4, x)).normalize()
}
/// How far up from level it is when it is down.
pub fn lies() -> f32 {
    ((LEADS + 0.28 - ROOT.y) / 18.6).asin()
}
/// Somewhere along it once it is down, on top.
pub fn along(s: f32) -> Vec3 {
    let (a, c) = (toward(0.0), toward(1.0));
    let swing = (a.x * c.z - a.z * c.x).atan2(a.dot(c));
    let down = Quat::from_rotation_y(-swing) * Quat::from_axis_angle(Vec3::Y.cross(a), FRAC_PI_2 - lies());
    let up = (down.inverse() * Vec3::Y).with_y(0.0).normalize();
    ROOT + down * (kind().bole(s).0 + up * flat(s))
}
fn kind() -> Beech {
    Beech { h: TALL, r: 0.66, foot: 16.6, wide: 6.4, limbs: 24, thick: 7.4, long: 1.35, turned: 1, seed: 5301 }
}
/// How high above its middle it was hewn, to walk on.
fn flat(s: f32) -> f32 {
    kind().bole(s).1 * 0.74
}

pub fn outside(p: Vec2) -> f32 {
    let lane = (p.x.abs() - mix(4.4, 8.5, smooth(33.0, 30.0, p.y))).max(p.y - IN - 1.0).max(12.0 - p.y);
    let town = (p.x.abs() - 15.5).max(p.y - 21.0).max(-30.0 - p.y);
    lane.min(town)
}
pub fn lie(x: f32, z: f32) -> f32 {
    let p = v2(x, z);
    let d = outside(p);
    let back = (x.abs() - 23.0).max(-38.0 - z).max(z - 22.0);
    let hill = 3.4 * smooth(0.0, 3.0, d + 0.3 * noise2(p * 0.7, 404)) + (d - 2.0).clamp(0.0, 40.0) * 0.12 + 1.4 * fbm2(p * 0.06, 401, 3) * smooth(1.8, 8.0, d) + 22.0 * smooth(40.0, 95.0, d);
    hill * smooth(-1.0, 3.0, back) + 0.05 * noise2(p * 0.55, 402) * smooth(20.6, 21.6, z)
}
pub const LAY: Lay = Lay { lie, outside, bare: |p| p.y < 21.2 && p.y > -38.0 && p.x.abs() < 22.0, rock: |_, _| false };
pub fn on(x: f32, z: f32) -> Vec3 {
    LAY.on(x, z)
}

pub fn build(w: &mut World, woods: &Wood) -> usize {
    let area = w.areas.len();
    w.areas.push(Area { name: "the-town", ..Default::default() });
    let mut b = AreaBuilder::new("the-town", "The Town");
    under_it(w, &mut b, area, "town", hour);
    b.a.spawn = Iso::yaw(on(0.0, 37.0) + Vec3::Y * 0.02, 0.0);
    b.a.floor = -8.0;
    b.a.deep = -3.0;
    b.a.turned = "Somebody's back garden. You come out again, on tiptoe.";
    for (lo, hi) in [
        (v3(-140.0, -20.0, -160.0), v3(-17.5, 90.0, 130.0)), (v3(17.5, -20.0, -160.0), v3(140.0, 90.0, 130.0)),
        (v3(-17.5, -20.0, 46.0), v3(17.5, 90.0, 130.0)), (v3(-17.5, -20.0, -160.0), v3(17.5, 90.0, -34.0)),
        (v3(-17.5, -20.0, 22.0), v3(-10.5, 90.0, 46.0)), (v3(10.5, -20.0, 22.0), v3(17.5, 90.0, 46.0)),
    ] {
        b.a.beyond.push((lo, hi));
    }
    let clear = |p: Vec2| p.x.abs() < 25.0 && p.y < 23.0 && p.y > -58.0 || outside(p) < 2.0 || p.y < 27.0 && p.x.abs() < 17.0;
    let all = LAY.stand(vec![
        Stood { at: v2(-11.4, 31.0), sort: 1, turn: 2.0, size: 1.0, tone: 0.98 },
        Stood { at: v2(11.6, 27.5), sort: 2, turn: 4.0, size: 1.0, tone: 1.04 },
        Stood { at: v2(7.2, 36.5), sort: 0, turn: 1.0, size: 1.0, tone: 1.0 },
    ], (230, 90), v2(0.0, -2.0), 105.0, 5290, &clear);
    b.solid("ground", Support::Shell, |g| LAY.land(g, &[(-60.0, -24.0, 1.6), (-24.0, -9.0, 1.0), (-9.0, 9.0, 0.6), (9.0, 24.0, 1.0), (24.0, 60.0, 1.6)], &[(-46.0, 20.0, 2.0), (20.0, 46.0, 0.6)], v2(-120.0, -150.0), v2(120.0, 120.0)));
    b.ghost("roots", Support::Fixed, |g| LAY.roots(g, &all));
    b.rough("trunks", Support::Rests, |g| LAY.trunks(g, &all, &|_| 3.6));
    way(&mut b, "back", Iso::yaw(v3(0.0, lie(0.0, IN), IN), PI), true, 7.5, 7.5, 2010);

    square(&mut b);
    streets(w, &mut b, area);
    wall(&mut b);
    washing(w, &mut b, area);
    tower(w, &mut b, area);
    balloon(w, &mut b, area);
    tree(w, &mut b, area);
    waggon(w, &mut b, area);
    market(&mut b);
    about(w, &mut b, area);

    b.a.triggers.push(Trigger { id: "town-in", center: on(0.0, 36.0) + Vec3::Y, half: v3(4.2, 2.0, 1.2), text: "A town, with its gate shut and its washing out.", checkpoint: true });
    b.a.triggers.push(Trigger { id: "town-1", center: v3(0.0, WALK + 1.0, WALL), half: v3(6.0, 1.2, 1.0), text: "", checkpoint: true });
    b.a.triggers.push(Trigger { id: "town-2", center: v3(0.0, 1.0, 11.0), half: v3(10.0, 1.6, 3.0), text: "Every hat in the square is in the air, and there is nobody under any of them.", checkpoint: true });
    b.a.triggers.push(Trigger { id: "town-3", center: v3(-10.6, GALLERY + 1.0, -4.5), half: v3(0.9, 1.4, 3.0), text: "From up here it is quite plain where that tree is going.", checkpoint: true });
    b.a.triggers.push(Trigger { id: "town-4", center: v3(-6.0, LEADS + 1.0, -25.6), half: v3(2.6, 1.4, 2.0), text: "", checkpoint: true });
    for (name, path) in [
        ("lane", vec![on(0.0, 36.0), on(-1.0, 32.5)]),
        ("square", vec![v3(6.0, 0.03, 12.0), v3(0.0, 0.03, 8.0), v3(-5.0, 0.03, -2.0), v3(3.0, 0.03, -12.0)]),
        ("gallery", vec![v3(-10.4, GALLERY, -4.5), v3(-10.4, GALLERY, -7.2)]),
        ("leads", vec![v3(-7.0, LEADS, -24.2), v3(-4.6, LEADS, -26.2)]),
    ] {
        b.opening(name, &path);
    }
    woods.plant(&LAY, w, area, &all);
    for g in &w.areas[area].groves {
        b.a.groves.push(g.clone());
    }
    w.areas[area] = b.finish();
    w.areas[area].name = "the-town";
    LAY.loose(w, area, (v2(-10.0, 21.4), v2(10.0, 44.0)), 4200, &|_| false);
    LAY.bracken(w, area, (v2(-24.0, 22.0), v2(24.0, 50.0)), 2600, &|p| outside(p) > 1.0);
    air(w, area);
    area
}

fn square(b: &mut AreaBuilder) {
    b.solid("cobbles", Support::Shell, |g| {
        g.mat(Mat::Cobble, [0.62, 0.58, 0.52]);
        g.boxy(v3(-16.0, -0.4, -30.0), v3(16.0, 0.03, WALL + 0.9));
        // Kerbs, and a strip of better paving where people used to walk.
        g.mat(Mat::Carved, [0.68, 0.64, 0.56]);
        for s in [-1.0f32, 1.0] {
            let mut z = 19.0f32;
            while z > -20.0 {
                g.bevel(v3((s * 11.4).min(s * 11.65), -0.1, z - 1.24), v3((s * 11.4).max(s * 11.65), 0.13, z), 0.014);
                z -= 1.25;
            }
        }
        g.mat(Mat::Ashlar, [0.60, 0.57, 0.50]);
        for s in [-1.0f32, 1.0] {
            g.boxy(v3((s * 11.64).min(s * 13.3), -0.1, -20.0), v3((s * 11.64).max(s * 13.3), 0.115, 19.0));
        }
    });
    // A pump, with a drop on the end of it.
    b.solid("pump", Support::Rests, |g| {
        g.mat(Mat::Ashlar, [0.64, 0.60, 0.53]);
        g.at(v3(-1.0, 0.02, 2.0), |g| {
            g.lathe(&[v2(1.55, 0.0), v2(1.55, 0.16), v2(1.45, 0.18), v2(0.0, 0.18)], 8);
            g.lathe(&[v2(1.10, 0.17), v2(1.16, 0.70), v2(1.20, 0.76), v2(0.98, 0.76), v2(0.94, 0.40), v2(0.0, 0.40)], 24);
            g.mat(Mat::Carved, [0.66, 0.61, 0.52]);
            g.lathe(&[v2(0.30, 0.38), v2(0.26, 0.70), v2(0.20, 0.80), v2(0.18, 1.70), v2(0.25, 1.78), v2(0.25, 1.90), v2(0.12, 2.0), v2(0.0, 2.25)], 8);
            g.mat(Mat::Iron, BLACK);
            g.sweep(&ngon(8, 0.035, 0.0), &[v3(0.12, 1.45, 0.0), v3(0.48, 1.47, 0.0), v3(0.62, 1.40, 0.0), v3(0.64, 1.25, 0.0)], Vec3::Z, false, true);
        });
    });
    b.ghost("water in the trough", Support::Rests, |g| {
        g.mat(Mat::Slate, [0.10, 0.13, 0.12]);
        g.at(v3(-1.0, 0.62, 2.0), |g| g.lathe(&[v2(0.96, 0.0), v2(0.0, 0.001)], 24));
    });
    b.ghost("a drop", Support::Floats, |g| {
        g.mat(Mat::Wax, [0.72, 0.78, 0.82]);
        for (y, r) in [(1.10f32, 0.018f32), (0.92, 0.012), (0.74, 0.016)] {
            g.at(v3(-0.36, y, 2.0), |g| g.lathe(&[v2(0.0, -r), v2(r * 0.8, -r * 0.5), v2(r, 0.0), v2(r * 0.5, r), v2(0.0, r * 2.2)], 9));
        }
    });
}

/// Who lives round it. Places, widths, and whether their gables are to the street.
fn rows() -> Vec<(Iso, House)> {
    let paints: [Tint; 5] = [[0.22, 0.34, 0.30], [0.50, 0.17, 0.12], [0.20, 0.26, 0.40], [0.56, 0.42, 0.18], [0.30, 0.20, 0.14]];
    let mut v = vec![];
    for (i, (s, z, wide, gabled, shop)) in [(-1.0f32, 15.6f32, 6.6f32, true, true), (-1.0, 8.6, 7.2, false, true), (-1.0, -14.6, 6.8, true, false), (1.0, 15.4, 7.0, false, true), (1.0, 8.5, 6.6, true, true), (1.0, 1.4, 7.4, false, false), (1.0, -5.4, 6.0, true, true)].into_iter().enumerate() {
        let at = Iso::new(v3(s * 13.25, 0.1, z), Quat::from_rotation_y(-s * FRAC_PI_2));
        v.push((at, House { w: wide, d: 6.8, gabled, shop, door: if i % 2 == 0 { -wide * 0.5 + 1.4 } else { wide * 0.5 - 1.4 }, paint: paints[i % 5], lime: shade(LIME, [1.0, 0.92, 1.05, 0.96, 1.02][i % 5]), tile: shade(TILE, [1.0, 0.85, 1.12, 0.94][i % 4]), seed: 2020 + 7 * i as u64, open: false }));
    }
    v.push((Iso::new(v3(3.4, 0.03, -22.8), Quat::IDENTITY), House { w: 9.4, d: 7.2, gabled: false, shop: false, door: -2.6, paint: [0.16, 0.28, 0.24], lime: shade(LIME, 1.06), tile: TILE, seed: 2080, open: false }));
    v
}

fn streets(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let all = rows();
    let mut lit = Geo::default();
    let mut r = Rng::new(2081);
    for (i, (at, h)) in all.iter().enumerate() {
        b.solid(["house 0", "house 1", "house 2", "house 3", "house 4", "house 5", "house 6", "Mrs Aske's"][i], Support::Rests, |g| g.place(at.p, at.q, |g| {
            h.build(g);
            if h.gabled {
                // Boards up the edge of the roof, to keep the weather and the curious out.
                let (half, up) = (h.w * 0.5, h.ridge());
                for s in [-1.0f32, 1.0] {
                    let (a, c) = (v3(s * (half + 0.40), houses::HIGH - 0.40 * up / half, houses::JETTY + 0.37), v3(0.0, houses::HIGH + up, houses::JETTY + 0.37));
                    g.mat(Mat::Wood, BEAM);
                    g.place(a, Quat::from_rotation_arc(Vec3::Y, (c - a).normalize()), |g| g.bevel(v3((s * -0.14).min(s * 0.035), 0.0, -0.012), v3((s * -0.14).max(s * 0.035), a.distance(c) + 0.03, 0.035), 0.006));
                }
            }
        }));
        lit.place(at.p, at.q, |g| h.lights(g, &mut r));
    }
    seen(w, area, "windows lit", Iso::ID, lit.mesh, Motion::Here, Drive::Flag("evening"), 1.0, Noise::None);
    // What is between them, and behind everything.
    b.solid("yard walls", Support::Rests, |g| {
        g.mat(Mat::Rubble, [0.80, 0.74, 0.64]);
        for (x0, x1, z0, z1, h) in [
            (-14.4f32, -14.0f32, -11.3f32, -7.1f32, 2.9f32), (-14.4, -14.0, -1.9, 5.0, 2.9), (-14.0, -13.6, -28.0, -17.9, 5.6),
            (13.9, 14.3, -21.0, -8.3, 2.9), (8.0, 14.3, -21.4, -21.0, 2.9), (13.9, 14.3, -2.5, -2.2, 2.9), (13.3, 13.7, -30.0, -21.2, 2.9),
            (-14.0, -1.2, -29.0, -28.6, 7.6), (8.0, 14.3, -29.0, -28.6, 2.9), (13.9, 14.3, 18.8, 20.0, 2.9), (-14.3, -13.9, 18.8, 20.0, 2.9), (-14.0, -13.3, 12.1, 12.4, 2.9), (13.3, 14.0, 11.8, 12.0, 2.9), (13.3, 14.0, 5.0, 5.3, 2.9),
        ] {
            g.boxy(v3(x0, -0.3, z0), v3(x1, h, z1));
        }
    });
    b.interact(Interact::on_door("aske-front", "Try the door", Verb::Listen(&["Bolted top and bottom. There is a note pushed half-way under it: \"Mrs Aske. Come out of there. D. Orrick.\" It is one of nine."]), &Iso::new(all[7].0.point(v3(-2.6, 0.16, 0.05)), Quat::IDENTITY)));
}

fn wall(b: &mut AreaBuilder) {
    let (z0, z1) = (WALL - 0.9, WALL + 0.9);
    let gate = Hole { x: 2.6, w: 2.7, sill: 0.0, spring: 2.0, rise: 0.5 };
    b.solid("town wall", Support::Shell, |g| {
        g.mat(Mat::Rubble, [0.78, 0.73, 0.64]);
        g.at(v3(0.0, 0.0, WALL), |g| g.wall(-16.5, 16.5, -0.6, WALK - 0.02, 1.8, &[gate]));
        g.mat(Mat::Ashlar, [0.66, 0.62, 0.55]);
        g.boxy(v3(-16.54, WALK - 0.06, z0 - 0.04), v3(16.54, WALK, z1 + 0.04));
        // Breast-high on the outside, with a piece of it gone.
        g.mat(Mat::Rubble, [0.78, 0.73, 0.64]);
        for (a, c) in [(-16.5f32, LINE.x - 1.15), (LINE.x + 1.15, 16.5)] {
            g.boxy(v3(a, WALK - 0.01, z1 - 0.34), v3(c, WALK + 0.95, z1));
            g.mat(Mat::Carved, [0.70, 0.66, 0.57]);
            g.bevel(v3(a, WALK + 0.94, z1 - 0.40), v3(c, WALK + 1.05, z1 + 0.06), 0.015);
            g.mat(Mat::Rubble, [0.78, 0.73, 0.64]);
        }
        for s in [-1.0f32, 1.0] {
            g.boxy(v3((s * 11.9).min(s * 12.3), WALK - 0.01, z0), v3((s * 11.9).max(s * 12.3), WALK + 2.4, z1));
        }
    });
    b.solid("town gate", Support::Fixed, |g| {
        g.mat(Mat::Wood, shade(OLD, 0.85));
        let n = 11;
        for i in 0..n {
            let (a, c) = (gate.x - 1.34 + 2.68 * i as f32 / n as f32, gate.x - 1.34 + 2.68 * (i + 1) as f32 / n as f32);
            g.mat(Mat::Wood, shade(OLD, 0.75 + 0.1 * (i % 3) as f32));
            g.bevel(v3(a + 0.003, 0.02, WALL + 0.10), v3(c - 0.003, 2.62, WALL + 0.20), 0.008);
        }
        g.mat(Mat::Iron, BLACK);
        for y in [0.5f32, 1.9] {
            g.bevel(v3(gate.x - 1.32, y, WALL + 0.19), v3(gate.x + 1.32, y + 0.09, WALL + 0.225), 0.005);
        }
    });
    board(b, "gate board", Iso::yaw(v3(gate.x, 1.42, WALL + 0.24), 0.0), (1.1, 0.5), 0.105, "GATE SHUTS AT FOUR", [0.84, 0.78, 0.64], [0.14, 0.09, 0.07]);
    // Down the inside.
    b.solid("wall steps", Support::Rests, |g| {
        let n = 11;
        g.mat(Mat::Ashlar, [0.66, 0.62, 0.55]);
        g.boxy(v3(3.4, -0.1, z0 - 1.3), v3(4.6, WALK, z0 - 0.03));
        for i in 0..n {
            let y = WALK - 0.30 * i as f32;
            g.mat(Mat::Ashlar, shade([0.66, 0.62, 0.55], 0.92 + 0.05 * (i % 3) as f32));
            let x = 4.6 + 0.42 * i as f32;
            g.boxy(v3(x, -0.1, z0 - 1.3), v3(x + 0.42, y, z0 - 0.03));
        }
    });
    b.solid("walk rail", Support::Fixed, |g| {
        let z = z0 + 0.08;
        for (a, c) in [(-11.8f32, 3.45f32), (9.3, 11.8)] {
            let n = ((c - a) / 1.9).round() as usize;
            for i in 0..=n {
                let x = mix(a, c, i as f32 / n as f32);
                pole(g, v3(x, WALK - 0.05, z), v3(x, WALK + 0.98, z), 0.045, 0.04);
            }
            for h in [0.5f32, 0.95] {
                pole(g, v3(a - 0.1, WALK + h, z), v3(c + 0.1, WALK + h, z), 0.035, 0.033);
            }
        }
    });
    b.solid("landing rail", Support::Fixed, |g| {
        let (x, z) = (3.48, z0 - 1.22);
        for p in [v3(x, WALK, z), v3(4.5, WALK, z), v3(x, WALK, z0 - 0.1)] {
            pole(g, p - Vec3::Y * 0.05, p + Vec3::Y * 0.98, 0.045, 0.04);
        }
        for h in [0.5f32, 0.95] {
            pole(g, v3(x - 0.05, WALK + h, z), v3(4.55, WALK + h, z), 0.035, 0.033);
            pole(g, v3(x, WALK + h, z - 0.05), v3(x, WALK + h, z0 + 0.12), 0.035, 0.033);
        }
    });
    b.opening("down the steps", &[v3(4.0, WALK, WALL - 0.3), v3(5.0, WALK - 0.3, WALL - 1.6)]);
}

/// A sheet `long` by `wide`, pegged along x at the origin and blown away from
/// there along -z: what one sees, and what one stands on.
fn sheet(long: f32, wide: f32, dye: Tint, seed: u64) -> [Mesh; 2] {
    let mut g = Geo::default();
    let (n, m) = (26usize, 16usize);
    let s = seed as f32;
    let at = |i: usize, j: usize| {
        let (u, v) = (i as f32 / n as f32, j as f32 / m as f32);
        let free = smooth(0.0, 0.25, u);
        v3((v - 0.5) * wide, free * 0.045 * ((u * 13.0 + s).sin() + 0.6 * (v * 9.0 + u * 5.0 - s).sin()) - 0.05, -u * long)
    };
    for i in 0..n {
        for j in 0..m {
            let hem = i == 0 || i == n - 1 || j == 0 || j == m - 1;
            g.mat(Mat::Cloth, shade(dye, if hem { 0.86 } else { 1.0 }));
            let q = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)];
            g.quad(q[0], q[1], q[2], q[3]);
            let d = Vec3::Y * 0.006;
            g.quad(q[3] - d, q[2] - d, q[1] - d, q[0] - d);
        }
    }
    // Pegs.
    g.mat(Mat::Wood, [0.80, 0.62, 0.40]);
    for k in 0..5 {
        let x = (k as f32 / 4.0 - 0.5) * (wide - 0.12);
        g.bevel(v3(x - 0.011, -0.075, -0.018), v3(x + 0.011, 0.045, 0.018), 0.003);
    }
    [own(g.mesh), boxes(&[(v3(-wide * 0.5, -0.09, -long), v3(wide * 0.5, 0.0, 0.0))])]
}

fn washing(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let wide = 2.1;
    let tilt = |a: Vec3, c: Vec3| (a.distance(c), ((c.y - a.y) / a.distance(c)).asin());
    // The first was ironed on to the day it was hung out.
    let foot = on(LINE.x, 31.55) + Vec3::Y * 0.06;
    let (l, t) = tilt(LINE, foot);
    let back = Quat::from_rotation_y(PI);
    let [m, h] = sheet(l, wide, [0.90, 0.88, 0.82], 1);
    let k = both(w, area, "sheet one", Iso::new(LINE, back * Quat::from_rotation_x(t)), m, h, Motion::Here, Drive::While("", ""), 1.0, Noise::None);
    w.stopped.push(Stopped { parts: vec![k], flag: "sheet-one", words: ["Let it go", "Let it go"], held: ("no-starch", "It stays where it is. This one is not stopped. This one is starched."), ..Default::default() });
    // The second has come down.
    let (l, t) = tilt(LINE, NEXT);
    let low = on(LINE.x, 25.2) + Vec3::Y * 0.10;
    let (_, d) = tilt(LINE, low);
    let [m, h] = sheet(l - 0.03, wide, [0.78, 0.44, 0.34], 2);
    let k = both(w, area, "sheet two", Iso::new(LINE - Vec3::Z * 0.03, Quat::from_rotation_x(d)), m, h, Motion::Turn { axis: Vec3::X, angle: t - d }, Drive::Flag("sheet-two"), 1.9, Noise::None);
    w.stopped.push(Stopped { parts: vec![k], flag: "sheet-two", words: ["Send it back up", "Let it settle"], ..Default::default() });
    // And the third has not.
    let (l, t) = tilt(LAST, NEXT);
    let [m, h] = sheet(l - 0.03, wide, [0.50, 0.58, 0.66], 3);
    let hang = -1.02;
    let k = both(w, area, "sheet three", Iso::new(LAST, back * Quat::from_rotation_x(t)), m, h, Motion::Turn { axis: Vec3::X, angle: hang - t }, Drive::Flag("sheet-three"), 1.7, Noise::None);
    w.stopped.push(Stopped { parts: vec![k], flag: "sheet-three", words: ["Let it settle", "Send it back up"], ..Default::default() });
    b.solid("washing posts", Support::Rests, |g| {
        for (z, h) in [(LINE.z, LINE.y), (NEXT.z + 0.1, NEXT.y + 0.0)] {
            for s in [-1.0f32, 1.0] {
                let x = LINE.x + s * (wide * 0.5 + 0.22);
                pole(g, on(x, z) - Vec3::Y * 0.4, v3(x, h + 0.14, z), 0.052, 0.046);
            }
        }
        for s in [-1.0f32, 1.0] {
            g.mat(Mat::Iron, BLACK);
            let x = LAST.x + s * (wide * 0.5 + 0.05);
            g.bevel(v3(x - 0.02, LAST.y - 0.06, WALL + 0.9), v3(x + 0.02, LAST.y - 0.02, LAST.z + 0.05), 0.004);
        }
    });
    b.ghost("lines", Support::Hangs, |g| {
        for (y, z) in [(LINE.y, LINE.z), (NEXT.y - 0.02, NEXT.z + 0.1)] {
            rope(g, v3(LINE.x - wide * 0.5 - 0.25, y, z), v3(LINE.x + wide * 0.5 + 0.25, y, z), 0.0, 0.010);
        }
        rope(g, v3(LAST.x - wide * 0.5 - 0.08, LAST.y - 0.02, LAST.z + 0.02), v3(LAST.x + wide * 0.5 + 0.08, LAST.y - 0.02, LAST.z + 0.02), 0.0, 0.010);
    });
    // More of it, on lines out of reach.
    for (i, (x, z, l)) in [(4.9f32, 29.0f32, 1.5f32), (4.9, 27.2, 1.1), (4.9, 25.4, 1.6)].into_iter().enumerate() {
        let y = lie(x, z) + 2.3;
        let [m, _] = sheet(l, 1.1, [[0.86, 0.84, 0.78], [0.44, 0.52, 0.40], [0.84, 0.70, 0.44]][i], 5 + i as u64);
        seen(w, area, ["shirt", "cloth", "apron"][i], Iso::new(v3(x, y, z), Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x(-0.25 + 0.3 * i as f32)), m, Motion::Turn { axis: Vec3::X, angle: -1.3 - 0.3 * i as f32 }, Drive::Flag("evening"), 0.6, Noise::None);
    }
    b.solid("drying posts", Support::Rests, |g| {
        for z in [30.1f32, 24.4] {
            pole(g, on(4.9, z) - Vec3::Y * 0.4, on(4.9, z) + Vec3::Y * 2.45, 0.06, 0.05);
        }
    });
    b.ghost("drying line", Support::Hangs, |g| rope(g, on(4.9, 30.1) + Vec3::Y * 2.33, on(4.9, 24.4) + Vec3::Y * 2.33, 0.03, 0.010));
}

/// Four faces, all of which say the same.
fn tower(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let (c, h) = (v3(TOWER.x, 0.0, TOWER.y), 2.35f32);
    let y = GALLERY;
    let edge = BASKET.x - 0.90;
    b.solid("clock tower", Support::Shell, |g| {
        g.mat(Mat::Ashlar, [0.68, 0.63, 0.54]);
        g.boxy(c + v3(-h, -0.4, -h), c + v3(h, y - 0.3, h));
        g.mat(Mat::Carved, [0.72, 0.67, 0.57]);
        g.bevel(c + v3(-h - 0.14, -0.3, -h - 0.14), c + v3(h + 0.14, 0.75, h + 0.14), 0.03);
        for q in [5.2f32] {
            g.bevel(c + v3(-h - 0.08, q, -h - 0.08), c + v3(h + 0.08, q + 0.22, h + 0.08), 0.03);
        }
        for s in [-1.0f32, 1.0] {
            for t in [-1.0f32, 1.0] {
                g.mat(Mat::Carved, [0.70, 0.65, 0.55]);
                g.bevel(c + v3(s * h - 0.22, 0.7, t * h - 0.22), c + v3(s * h + 0.22, y - 0.32, t * h + 0.22), 0.03);
                // What carries the roof.
                g.mat(Mat::Ashlar, [0.68, 0.63, 0.54]);
                g.boxy(c + v3(s * (h - 0.35) - 0.35, y - 0.02, t * (h - 0.35) - 0.35), c + v3(s * (h - 0.35) + 0.35, y + 3.6, t * (h - 0.35) + 0.35));
            }
        }
        g.mat(Mat::Carved, [0.72, 0.67, 0.57]);
        g.bevel(c + v3(-h - 0.12, y + 3.5, -h - 0.12), c + v3(h + 0.12, y + 3.85, h + 0.12), 0.03);
        g.mat(Mat::Slate, [0.42, 0.45, 0.50]);
        g.at(c + Vec3::Y * (y + 3.84), |g| g.place(Vec3::ZERO, Quat::from_rotation_y(PI * 0.25), |g| g.lathe(&[v2(0.0, 0.0), v2((h + 0.35) * 2f32.sqrt(), 0.0), v2(1.9, 1.3), v2(0.9, 3.6), v2(0.10, 6.6), v2(0.0, 6.7)], 4)));
        g.mat(Mat::Bronze, [0.90, 0.72, 0.36]);
        g.at(c + Vec3::Y * (y + 10.5), |g| g.lathe(&[v2(0.0, -0.1), v2(0.16, 0.0), v2(0.20, 0.16), v2(0.14, 0.30), v2(0.02, 0.36), v2(0.015, 1.1), v2(0.0, 1.12)], 14));
    });
    b.solid("gallery", Support::Shell, |g| {
        g.mat(Mat::Carved, [0.70, 0.65, 0.55]);
        let (lo, hi) = (v3(c.x - h - 1.0, y - 0.28, c.z - h - 1.45), v3(edge, y - 0.001, c.z + h + 1.0));
        g.bevel(lo, hi, 0.02);
        for (x, z, dx, dz) in [(1.0f32, 0.55f32, 1.0f32, 0.0f32), (1.0, -0.55, 1.0, 0.0), (0.55, -1.0, 0.0, -1.0), (-0.55, -1.0, 0.0, -1.0)] {
            for k in 0..4 {
                let (o, t) = (0.34 * (k + 1) as f32, 0.28 + 0.17 * (3 - k) as f32);
                let m = c + v3(x * if dx > 0.0 { h } else { 1.5 }, 0.0, z * if dz < 0.0 { h } else { 2.6 });
                let (a, e) = (m + v3(-0.16 * dz.abs(), y - 0.28 - t, -0.16 * dx), m + v3(dx * o + 0.16 * dz.abs(), y - 0.27, dz * o + 0.16 * dx));
                g.boxy(a.min(e), a.max(e));
            }
        }
    });
    b.solid("gallery rail", Support::Fixed, |g| {
        let (x0, x1, z0, z1) = (c.x - h - 0.9, edge - 0.10, c.z - h - 1.35, c.z + h + 0.9);
        let gap = [BASKET.z - 0.62, BASKET.z + 0.62];
        g.mat(Mat::Iron, BLACK);
        let run = |g: &mut Geo, a: Vec2, e: Vec2| {
            let n = (a.distance(e) / 0.16).round().max(1.0) as usize;
            for i in 0..=n {
                let p = a.lerp(e, i as f32 / n as f32);
                let big = i == 0 || i == n;
                g.bar(v3(p.x, y - 0.02, p.y), v3(p.x, y + 0.98, p.y), if big { 0.026 } else { 0.011 }, if big { 0.026 } else { 0.011 }, if big { 8 } else { 5 });
            }
            g.bar(v3(a.x, y + 0.98, a.y), v3(e.x, y + 0.98, e.y), 0.028, 0.028, 8);
            g.bar(v3(a.x, y + 0.12, a.y), v3(e.x, y + 0.12, e.y), 0.014, 0.014, 6);
        };
        run(g, v2(x1, gap[0]), v2(x1, z0));
        run(g, v2(x1, gap[1]), v2(x1, z1));
        run(g, v2(x0, z0), v2(x1, z0));
        run(g, v2(x0, z1), v2(x1, z1));
        run(g, v2(x0, z0), v2(x0, z1));
    });
    b.rough("rail stop", Support::Fixed, |g| {
        let x = edge - 0.10;
        for (a, e) in [(c.z - h - 1.35, BASKET.z - 0.62), (BASKET.z + 0.62, c.z + h + 0.9)] {
            g.boxy(v3(x - 0.02, y, a), v3(x + 0.02, y + 1.0, e));
        }
    });
    // The clock.
    for (k, turn) in [FRAC_PI_2, 0.0, PI].into_iter().enumerate() {
        let at = Iso::new(c + v3(0.0, y - 2.35, 0.0) + Quat::from_rotation_y(turn) * v3(0.0, 0.0, h), Quat::from_rotation_y(turn));
        b.ghost(["clock", "clock, south", "clock, north"][k], Support::Fixed, |g| g.place(at.p, at.q, |g| {
            let disc = |g: &mut Geo, r: f32, z: f32, e: f32| {
                let n = 48;
                let p = |i: usize| { let t = TAU * i as f32 / n as f32; v3(t.cos() * r, t.sin() * r, z) };
                (0..n).for_each(|i| { g.tri(v3(0.0, 0.0, z), p(i), p(i + 1)); g.quad(p(i + 1), p(i), p(i) - Vec3::Z * e, p(i + 1) - Vec3::Z * e) });
            };
            g.mat(Mat::Carved, [0.66, 0.60, 0.50]);
            disc(g, 1.62, 0.10, 0.12);
            g.mat(Mat::Plaster, [0.90, 0.87, 0.78]);
            disc(g, 1.42, 0.13, 0.05);
            g.mat(Mat::Iron, BLACK);
            for i in 0..60 {
                let t = TAU * i as f32 / 60.0;
                let (r0, e) = if i % 5 == 0 { (1.10, 0.034) } else { (1.30, 0.012) };
                g.place(Vec3::ZERO, Quat::from_rotation_z(t), |g| g.boxy(v3(-e, r0, 0.128), v3(e, 1.36, 0.138)));
            }
            for (t, l, e) in [(TAU * 4.01 / 12.0, 0.78f32, 0.052f32), (TAU * 0.4 / 60.0, 1.20, 0.034)] {
                g.place(Vec3::ZERO, Quat::from_rotation_z(-t), |g| g.bevel(v3(-e, -0.22, 0.14 + 0.02 * (l > 1.0) as u8 as f32), v3(e, l, 0.155 + 0.02 * (l > 1.0) as u8 as f32), 0.004));
            }
            g.at(v3(0.0, 0.0, 0.18), |g| g.place(Vec3::ZERO, Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.10, -0.02), v2(0.10, 0.01), v2(0.0, 0.03)], 14)));
        }));
    }
    // A bell, and its beam.
    b.solid("town bell", Support::Hangs, |g| {
        g.mat(Mat::Wood, shade(OLD, 0.7));
        g.bevel(c + v3(-h + 0.1, y + 3.29, -0.10), c + v3(h - 0.1, y + 3.52, 0.10), 0.014);
        g.mat(Mat::Bronze, [0.62, 0.50, 0.28]);
        g.place(c + v3(0.0, y + 3.31, 0.0), Quat::from_rotation_x(0.7), |g| {
            g.lathe(&[v2(0.62, -1.06), v2(0.66, -1.0), v2(0.50, -0.78), v2(0.40, -0.40), v2(0.32, -0.14), v2(0.14, -0.04), v2(0.0, 0.0)], 30);
            g.lathe(&[v2(0.0, -0.10), v2(0.30, -0.20), v2(0.37, -0.42), v2(0.46, -0.78), v2(0.62, -1.06)], 30);
            g.mat(Mat::Iron, BLACK);
            g.bar(v3(0.0, -0.1, 0.0), v3(0.0, -1.0, 0.25), 0.02, 0.03, 8);
        });
    });
    b.interact(Interact::new("town-bell", "Look at the bell", Verb::Listen(&["The fourth stroke of four. It has got as far as the top of its swing. If you put your hand flat on it you can feel the other three."]), c + v3(0.0, y + 2.4, 0.0), 0.7, 3.4));

    // The weight, and where it is going.
    b.solid("weight beam", Support::Fixed, |g| {
        g.mat(Mat::Wood, shade(OLD, 0.75));
        let z = WEIGHT.z;
        g.bevel(v3(WEIGHT.x - 0.09, y + 3.0, c.z - h + 0.2), v3(WEIGHT.x + 0.09, y + 3.2, z - 0.35), 0.014);
        g.bar(v3(WEIGHT.x, y + 1.9, c.z - h + 0.05), v3(WEIGHT.x, y + 3.02, z + 0.55), 0.055, 0.05, 7);
        g.mat(Mat::Iron, BLACK);
        g.place(v3(WEIGHT.x, y + 2.86, z), Quat::from_rotation_z(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.05), v2(0.15, -0.05), v2(0.11, 0.0), v2(0.15, 0.05), v2(0.0, 0.05)], 20));
        g.bar(v3(WEIGHT.x - 0.075, y + 2.86, z), v3(WEIGHT.x + 0.075, y + 2.86, z), 0.022, 0.022, 8);
        g.bevel(v3(WEIGHT.x - 0.08, y + 2.80, z - 0.03), v3(WEIGHT.x - 0.06, y + 3.05, z + 0.03), 0.004);
        g.bevel(v3(WEIGHT.x + 0.06, y + 2.80, z - 0.03), v3(WEIGHT.x + 0.08, y + 3.05, z + 0.03), 0.004);
    });
    let mut g = Geo::default();
    g.mat(Mat::Iron, [0.30, 0.29, 0.29]);
    g.lathe(&[v2(0.0, -0.62), v2(0.30, -0.62), v2(0.34, -0.56), v2(0.34, 0.30), v2(0.30, 0.36), v2(0.10, 0.44), v2(0.0, 0.46)], 26);
    g.mat(Mat::Bronze, [0.72, 0.58, 0.30]);
    g.lathe(&[v2(0.345, -0.30), v2(0.352, -0.28), v2(0.352, -0.12), v2(0.345, -0.10)], 26);
    g.mat(Mat::Iron, BLACK);
    let ring: Vec<Vec3> = (0..16).map(|i| { let t = TAU * i as f32 / 16.0; v3(t.cos() * 0.09, 0.53 + t.sin() * 0.09, 0.0) }).collect();
    g.sweep(&ngon(6, 0.016, 0.0), &ring, Vec3::Z, true, false);
    let drop = y + 0.95 - 0.66;
    let m = Motion::Slide(Vec3::Y * -drop);
    let k = both(w, area, "clock weight", Iso::new(WEIGHT, Quat::IDENTITY), g.mesh, boxes(&[(v3(-0.33, -0.62, -0.33), v3(0.33, 0.62, 0.33))]), m, Drive::Flag("weight"), 0.55, Noise::Engine);
    let mut g = Geo::default();
    rope(&mut g, v3(0.0, 0.60, 0.0), v3(0.0, y + 2.74 - WEIGHT.y, 0.0), 0.0, 0.016);
    let up = Iso::new(WEIGHT, Quat::IDENTITY);
    seen(w, area, "weight cord", up, g.mesh, Motion::Here, Drive::While("", "weight"), 1.0, Noise::None);
    let mut g = Geo::default();
    rope(&mut g, v3(0.0, 0.60 - drop, 0.0), v3(0.0, y + 2.74 - WEIGHT.y, 0.0), 0.0, 0.016);
    seen(w, area, "weight cord, down", up, g.mesh, Motion::Here, Drive::Flag("weight"), 1.0, Noise::None);
    w.stopped.push(Stopped {
        parts: vec![k],
        flag: "weight",
        words: ["Let it drop", "Wind it back up"],
        lets: vec![("hitched", true, "Half a ton, and it would come down on nothing but the yard. The other end of that rope ought to be on it first.")],
        under: vec![(v3(WEIGHT.x - 0.9, -0.5, WEIGHT.z - 0.9), v3(WEIGHT.x + 0.9, 2.4, WEIGHT.z + 0.9))],
        mind: "You would be under it.",
        until: "tree-down",
        ..Default::default()
    });
}

fn balloon(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let mut g = Geo::default();
    let (hw, high) = (0.86f32, 0.98f32);
    decking(&mut g, v3(-hw, -0.07, -hw), v3(hw, 0.0, hw), 0.215, DEAL, 2040);
    // Wicker, on two sides of four.
    for s in [-1.0f32, 1.0] {
        let m = 13;
        for i in 0..m {
            let x = mix(-hw + 0.03, hw - 0.03, i as f32 / (m - 1) as f32);
            g.mat(Mat::Wood, [0.70, 0.52, 0.30]);
            g.bar(v3(x, -0.02, s * (hw - 0.03)), v3(x, high, s * (hw - 0.03)), 0.014, 0.012, 5);
        }
        for j in 0..19 {
            let y = 0.03 + high * j as f32 / 19.0;
            g.mat(Mat::Wood, shade([0.78, 0.58, 0.34], 0.85 + 0.08 * (j % 3) as f32));
            let line: Vec<Vec3> = (0..=(m - 1) * 2).map(|i| v3(mix(-hw, hw, i as f32 / ((m - 1) * 2) as f32), y, s * (hw - 0.03) + 0.018 * if (i / 2 + j) % 2 == 0 { 1.0 } else { -1.0 })).collect();
            g.sweep(&ngon(5, 0.022, 0.0), &line, Vec3::Y, false, true);
        }
        g.mat(Mat::Leather, [0.42, 0.25, 0.14]);
        g.bar(v3(-hw, high + 0.01, s * (hw - 0.03)), v3(hw, high + 0.01, s * (hw - 0.03)), 0.036, 0.036, 8);
        for t in [-1.0f32, 1.0] {
            g.mat(Mat::Wood, [0.62, 0.45, 0.27]);
            g.bar(v3(t * (hw - 0.03), -0.05, s * (hw - 0.03)), v3(t * (hw - 0.03), high + 0.05, s * (hw - 0.03)), 0.030, 0.030, 7);
        }
    }
    // The fire-pan, and the ropes.
    let pan = 2.35;
    g.at(Vec3::Y * (pan - 0.20), |g| { fire_bowl(g, 0.24, 0.16); });
    let (mid, rad, mouth) = (pan + 4.05, 2.28f32, pan + 1.35);
    for s in [-1.0f32, 1.0] {
        for t in [-1.0f32, 1.0] {
            let p = v3(s * (hw - 0.03), high, t * (hw - 0.03));
            g.mat(Mat::Iron, BLACK);
            g.bar(v3(s * 0.20, pan - 0.10, t * 0.06), p.with_y(pan + 0.10) * v3(0.72, 1.0, 0.72), 0.010, 0.010, 5);
            rope(&mut g, p, v3(s * 0.45, mouth, t * 0.45), 0.0, 0.014);
        }
    }
    rope(&mut g, v3(0.0, 1.50, -0.30), v3(0.10, mouth + 0.6, -0.45), 0.0, 0.010);
    g.mat(Mat::Wood, [0.62, 0.20, 0.14]);
    g.bar(v3(-0.06, 1.50, -0.30), v3(0.06, 1.50, -0.30), 0.016, 0.016, 8);
    let ring: Vec<Vec3> = (0..20).map(|i| { let t = TAU * i as f32 / 20.0; v3(t.cos() * 0.64, mouth, t.sin() * 0.64) }).collect();
    g.mat(Mat::Wood, [0.62, 0.45, 0.27]);
    g.sweep(&ngon(6, 0.022, 0.0), &ring, Vec3::Y, true, false);
    let prof = |k: usize| { let a = mix(-1.28, FRAC_PI_2, k as f32 / 20.0); v2((a.cos() * rad).max(if k == 20 { 0.0 } else { 0.05 }), mid + a.sin() * rad * 1.06) };
    let gores = 16;
    for i in 0..gores * 3 {
        let red = (i / 3) % 2 == 0;
        for k in 0..20 {
            let band = k == 10 || k == 11;
            g.mat(Mat::Cloth, if band { [0.84, 0.66, 0.26] } else if red { [0.62, 0.15, 0.10] } else { [0.88, 0.80, 0.62] });
            let p = |i: usize, k: usize| {
                let t = TAU * i as f32 / (gores * 3) as f32;
                let q = prof(k);
                // A little fuller between the seams.
                let r = q.x * (1.0 + 0.022 * (PI * (i % 3) as f32 / 3.0).sin() * 1.2);
                v3(t.cos() * r, q.y, t.sin() * r)
            };
            g.quad(p(i + 1, k), p(i, k), p(i, k + 1), p(i + 1, k + 1));
            g.quad(p(i, k) * 0.998, p(i + 1, k) * 0.998, p(i + 1, k + 1) * 0.998, p(i, k + 1) * 0.998);
        }
    }
    g.mat(Mat::Cloth, [0.62, 0.15, 0.10]);
    let (q, m) = (prof(0), 24);
    for i in 0..m {
        let p = |i: usize, r: f32, y: f32| { let t = TAU * i as f32 / m as f32; v3(t.cos() * r, y, t.sin() * r) };
        g.quad(p(i + 1, 0.62, mouth), p(i, 0.62, mouth), p(i, q.x, q.y), p(i + 1, q.x, q.y));
        g.quad(p(i, 0.61, mouth), p(i + 1, 0.61, mouth), p(i + 1, q.x, q.y), p(i, q.x, q.y));
    }
    let hull = boxes(&[(v3(-hw, -0.07, -hw), v3(hw, 0.0, hw)), (v3(-hw, 0.0, -hw), v3(hw, high, -hw + 0.07)), (v3(-hw, 0.0, hw - 0.07), v3(hw, high, hw))]);
    let k = both(w, area, "balloon", Iso::new(BASKET, Quat::IDENTITY), own(g.mesh), hull, Motion::Climb { by: Vec3::Y * (GALLERY - BASKET.y), soft: 0.28 }, Drive::Any(&["aloft", "aloft-stays"]), 0.125, Noise::None);
    w.wicks.push(WickDef { part: Some(k), id: "burner".into(), area, pos: v3(0.0, pan - 0.02, 0.0), body: None, fuel: Fuel::Brazier, lit: false, shadow: false, mesh: None });
    // What it is tied down with.
    let (from, to) = (BASKET + v3(hw + 0.02, 0.02, 0.55), v3(BASKET.x + 1.75, 0.08, BASKET.z + 1.1));
    let n = 5;
    let mut g = Geo::default();
    let l = from.distance(to) / n as f32;
    g.mat(Mat::Cloth, HEMP);
    g.bar(Vec3::ZERO, Vec3::Y * l, 0.022, 0.022, 7);
    w.meshes.push(g.mesh);
    let mesh = w.meshes.len() - 1;
    let d = (to - from).normalize();
    for i in 0..n {
        let p = from + d * l * i as f32;
        w.wicks.push(WickDef { part: None, id: "tether".into(), area, pos: p + d * l * 0.5, body: None, fuel: Fuel::Cord, lit: false, shadow: false, mesh: Some((mesh, Iso::new(p, Quat::from_rotation_arc(Vec3::Y, d)))) });
    }
    b.solid("mooring", Support::Rests, |g| {
        g.mat(Mat::Iron, BLACK);
        g.bevel(to + v3(-0.10, -0.08, -0.10), to + v3(0.10, -0.03, 0.10), 0.006);
        let ring: Vec<Vec3> = (0..14).map(|i| { let t = TAU * i as f32 / 14.0; to + v3(t.cos() * 0.06, 0.01 + t.sin() * 0.06, 0.0) }).collect();
        g.sweep(&ngon(6, 0.013, 0.0), &ring, Vec3::Z, true, false);
    });
    b.solid("balloon stage", Support::Rests, |g| {
        g.mat(Mat::Wood, shade(OLD, 0.9));
        g.bevel(v3(BASKET.x - 1.0, 0.02, BASKET.z - 1.0), v3(BASKET.x + 1.0, BASKET.y - 0.075, BASKET.z + 1.0), 0.015);
        g.bevel(v3(BASKET.x + 0.99, 0.02, BASKET.z - 0.7), v3(BASKET.x + 1.35, 0.16, BASKET.z + 0.55), 0.015);
    });
    w.rules.push(Rule { flag: "cast-off", when: vec![When::Lit("tether")], text: "", keeps: true });
    w.rules.push(Rule { flag: "aloft", when: vec![When::Lit("burner"), When::Flag("cast-off"), When::Aboard("balloon"), When::Not("vent")], text: "", keeps: false });
    // Once it is up it waits, till somebody lets the heat out.
    w.rules.push(Rule { flag: "aloft-stays", when: vec![When::At("balloon", 1.0), When::Lit("burner"), When::Not("vent")], text: "", keeps: false });
    let pull = v3(BASKET.x - 1.45, 0.0, BASKET.z + 1.9);
    b.ghost("a long cord", Support::Hangs, |g| {
        rope(g, pull.with_y(GALLERY - 0.27), pull.with_y(1.25), 0.0, 0.010);
        g.mat(Mat::Wood, [0.62, 0.20, 0.14]);
        g.bar(pull.with_y(1.10), pull.with_y(1.26), 0.022, 0.016, 9);
    });
    b.interact(Interact::new("vent-below", "Call it down", Verb::Hail { flag: "vent", note: 0.0 }, pull.with_y(1.2), 0.30, 2.6).after("aloft-stays"));
    // The cord that lets the heat out of the top of it.
    b.interact(Interact::new("vent", "Pull the cord", Verb::Hail { flag: "vent", note: 0.0 }, BASKET.with_y(GALLERY) + v3(0.0, 1.62, -0.30), 0.34, 2.0).until("vent"));
    b.interact(Interact::new("vent-shut", "Let go of the cord", Verb::Hail { flag: "vent", note: 0.0 }, BASKET + v3(0.0, 1.62, -0.30), 0.34, 2.0).after("vent"));
}

fn tree(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let kind = kind();
    let (a, c) = (toward(0.0), toward(1.0));
    let swing = (a.x * c.z - a.z * c.x).atan2(a.dot(c));
    // Turned aside by the weight: a pin it stands on.
    let aside = w.parts.len();
    w.meshes.push(Mesh::default());
    w.parts.push(Part { on: None, id: "tree, aside", area, pose: Iso::new(ROOT, Quat::IDENTITY), mesh: w.meshes.len() - 1, hull: None, solid: false, motion: Motion::Turn { axis: Vec3::Y, angle: -swing }, by: Drive::Flag("weight"), speed: 0.55, noise: Noise::Tree, plumb: false, flies: false });
    let axis = Vec3::Y.cross(a);
    let (down, full) = (Quat::from_rotation_y(-swing) * Quat::from_axis_angle(axis, FRAC_PI_2 - lies()), FRAC_PI_2 - lies() - LEAN);
    let pin = Iso::new(ROOT, Quat::from_axis_angle(axis, LEAN));
    let stood = pin.q;
    // Nothing of it in the roof now, nor in anybody's way after.
    let keep = move |p: Vec3| {
        let q = down * p + ROOT;
        let hall = q.x > -9.6 && q.z < -20.0 && q.y < LEADS + 2.5 && q.x < 0.0;
        let house = { let s = stood * p + ROOT; s.z < -21.6 && s.x > -3.4 && s.x < 9.0 && s.y < 10.6 - 0.9 * (s.z + 26.2).abs() };
        q.y > 0.3 && !hall && !house && !(q.y < LEADS && q.z < -21.0)
    };
    let k = wood::going(w, b, area, "the tree", &kind, pin, Motion::Fall { axis, angle: full }, Drive::Flag("tree-down"), 0.72, &keep);
    w.parts[k].on = Some(aside);
    // Hewn along what will be the top, as it was being when it went.
    let t = (down.inverse() * Vec3::Y).with_y(0.0).normalize();
    let side = Vec3::Y.cross(t).normalize();
    let long = 20.0f32;
    let n = 12;
    let side_at = |s: f32| (kind.bole(s).1 * 0.68).max(0.20);
    let mut g = Geo::new(Mat::Beech);
    g.loft(n + 1, Vec3::X, false, true, 10, |i| kind.bole(long * i as f32 / n as f32).0, |i, k| {
        Vec2::from_angle(TAU * k as f32 / 10.0) * kind.bole(long * i as f32 / n as f32).1 * 0.72
    });
    let at = |s: f32, x: f32, up: f32| kind.bole(s).0 + side * x + t * up;
    let strip = |geo: &mut Geo, s0: f32, s1: f32, x0: f32, x1: f32, u: f32| {
        let c = [at(s0, x0 * side_at(s0), flat(s0) + u), at(s0, x1 * side_at(s0), flat(s0) + u), at(s1, x1 * side_at(s1), flat(s1) + u), at(s1, x0 * side_at(s1), flat(s1) + u)];
        if (c[1] - c[0]).cross(c[3] - c[0]).dot(t) > 0.0 { geo.quad(c[1], c[2], c[3], c[0]) } else { geo.quad(c[0], c[3], c[2], c[1]) }
    };
    for i in 0..n {
        let (s0, s1) = (long * i as f32 / n as f32, long * (i + 1) as f32 / n as f32);
        strip(&mut g, s0, s1, -1.2, 1.2, 0.0);
    }
    // Chips, one after another along the grain.
    let mut f = Geo::new(Mat::Wood);
    let mut r = Rng::new(5302);
    for j in 0..5 {
        let (x0, x1) = (mix(-1.0, 1.0, j as f32 / 5.0), mix(-1.0, 1.0, (j + 1) as f32 / 5.0));
        let mut s = 0.15;
        while s < long - 0.4 {
            let e = (s + r.range(0.5, 1.3)).min(long - 0.3);
            f.mat(Mat::Wood, shade([1.0, 0.80, 0.54], r.range(0.84, 1.06)));
            strip(&mut f, s, e, x0, x1, 0.012 + r.range(0.0, 0.004));
            s = e;
        }
    }
    // Where it was cut, on the stump it still leans on.
    f.mat(Mat::Wood, [0.94, 0.74, 0.48]);
    f.lathe(&[v2(0.0, -0.04), v2(0.52, -0.04), v2(0.52, 0.02), v2(0.0, 0.02)], 18);
    // And the bark of it taken down to the same.
    let grove = b.a.groves.last().unwrap().wood.unwrap();
    for m in grove {
        for v in w.meshes[m].verts.iter_mut() {
            let p = Vec3::from(v.pos);
            let s = p.y.clamp(0.0, long);
            let (c, rad) = kind.bole(s);
            let q = p - c;
            let over = q.dot(t) - flat(s);
            if p.y < long && over > 0.0 && q.with_y(0.0).length() < rad * if s < 4.0 { 4.0 } else { 1.5 } {
                v.pos = (p - t * over).into();
            }
        }
    }
    let hull = w.parts[k].hull.unwrap();
    w.meshes[hull] = g.mesh;
    w.meshes[w.parts[k].mesh] = own(f.mesh);
    b.solid("the stump", Support::Rests, |g| wood::stump(g, v3(ROOT.x, 0.0, ROOT.z), 0.80, 0.74, 5303));
    b.solid("what was round it", Support::Rests, |g| {
        // A seat all the way round the tree, except where it was sawn to get at it.
        g.mat(Mat::Wood, shade(OLD, 0.95));
        for i in 0..11 {
            if (4..7).contains(&i) {
                continue;
            }
            let t = TAU * i as f32 / 11.0 + 0.4;
            g.place(v3(ROOT.x, 0.03, ROOT.z) + v3(t.cos(), 0.0, -t.sin()) * 1.72, Quat::from_rotation_y(t + FRAC_PI_2), |g| {
                g.bevel(v3(-0.52, 0.40, -0.20), v3(0.52, 0.45, 0.20), 0.008);
                for x in [-0.42f32, 0.42] {
                    g.bevel(v3(x - 0.04, -0.02, -0.14), v3(x + 0.04, 0.405, 0.14), 0.008);
                }
            });
        }
    });
    // Steps to get on a horse by.
    let s = 2.6;
    let n = { let d = toward(1.0); v3(-d.z, 0.0, d.x) * if -d.z * 0.0 + d.x < 0.0 { -1.0 } else { 1.0 } };
    let foot = along(s).with_y(0.03) + n * (0.52 + 0.36 * 5.0);
    b.solid("mounting block", Support::Rests, |g| g.place(foot, Quat::from_rotation_y(n.x.atan2(n.z)), |g| {
        for i in 0..5 {
            g.mat(Mat::Ashlar, shade([0.68, 0.64, 0.56], 0.95 + 0.04 * (i % 2) as f32));
            let top = (along(s).y - 0.06) * (i + 1) as f32 / 5.0;
            g.bevel(v3(-0.62, -0.1, -0.36 * (i + 1) as f32), v3(0.62, top, -0.36 * i as f32 + 0.004), 0.012);
        }
    }));
    w.rules.push(Rule { flag: "tree-aside", when: vec![When::At("tree, aside", 1.0)], text: "", keeps: false });
    w.stopped.push(Stopped {
        parts: vec![k],
        flag: "tree-down",
        words: ["Let it fall", "Send it back up"],
        needs: vec![
            ("tree-aside", true, "It leans on the air, over somebody's roof. There is a light on in there. It would have to be got to fall some other way."),
            ("waggon", true, "It would miss the house now, and land on a waggon that has nearly got out of the way."),
        ],
        under: (0..7).map(|i| { let p = along(2.0 + 2.9 * i as f32); (v3(p.x - 1.9, -0.5, p.z - 1.9), v3(p.x + 1.9, p.y + 1.0, p.z + 1.9)) }).collect(),
        mind: "Not while you are standing where it would land.",
        ..Default::default()
    });
    // The rope on it, in the three ways it can be.
    let held = Vec3::Y * 12.5;
    let (p0, p1) = (pin.point(held), Quat::from_rotation_y(-swing) * (pin.q * held) + ROOT);
    let eye = v3(WEIGHT.x, WEIGHT.y + 0.55, WEIGHT.z);
    let line = |a: Vec3, c: Vec3, sag: f32| { let mut g = Geo::default(); rope(&mut g, a, c, sag, 0.024); own(g.mesh) };
    seen(w, area, "guy rope, loose", Iso::ID, line(p0, HOOK, 1.5), Motion::Here, Drive::While("", "hitched"), 1.0, Noise::None);
    seen(w, area, "guy rope, on", Iso::ID, line(p0, eye, 0.5), Motion::Here, Drive::While("hitched", "weight"), 1.0, Noise::None);
    let loose = w.parts.len() - 2;
    let pulley = v3(WEIGHT.x + 0.12, GALLERY + 2.86, WEIGHT.z);
    seen(w, area, "guy rope, tight", Iso::ID, line(p1, pulley, 0.05), Motion::Here, Drive::While("weight", "tree-down"), 1.0, Noise::None);
    for k in [loose, loose + 2] {
        w.parts[k].flies = true;
    }
    let mut g = Geo::default();
    g.mat(Mat::Iron, BLACK);
    let bend: Vec<Vec3> = [(0.16f32, 0.0f32), (0.05, 0.0), (-0.04, 0.03), (-0.10, 0.0), (-0.09, -0.07), (-0.02, -0.10), (0.03, -0.06)].map(|(x, y)| v3(x, y, 0.0)).to_vec();
    g.sweep(&ngon(7, 0.016, 0.0), &bend, Vec3::Z, false, true);
    let hook = both(w, area, "hook", Iso::new(HOOK, Quat::IDENTITY), g.mesh, boxes(&[(v3(-0.22, -0.22, -0.16), v3(0.26, 0.16, 0.16))]), Motion::Climb { by: eye - HOOK, soft: 0.1 }, Drive::Flag("hitched"), 2.2, Noise::None);
    w.thin.push(hook);
    w.parts[hook].flies = true;
    w.stopped.push(Stopped { parts: vec![hook], flag: "hitched", words: ["Let it arrive", "Unhook it"], until: "weight", ..Default::default() });
}

fn waggon(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let turn = Quat::from_rotation_y(0.14);
    let mut g = Geo::default();
    let (hw, hl, bed) = (0.92f32, 1.75f32, 0.86f32);
    decking(&mut g, v3(-hw, bed - 0.05, -hl), v3(hw, bed, hl), 0.23, OLD, 2050);
    g.mat(Mat::Wood, [0.24, 0.36, 0.30]);
    for s in [-1.0f32, 1.0] {
        g.bevel(v3(s * hw - 0.03, bed - 0.10, -hl), v3(s * hw + 0.03, bed + 0.42, hl), 0.008);
        g.bevel(v3(-hw, bed - 0.10, s * hl - 0.03), v3(hw, bed + 0.42, s * hl + 0.03), 0.008);
        g.bevel(v3(s * 0.5 - 0.05, bed - 0.20, -hl), v3(s * 0.5 + 0.05, bed - 0.05, hl), 0.008);
    }
    let (wr, wz) = (0.58f32, 1.12f32);
    for z in [-wz, wz] {
        g.mat(Mat::Wood, shade(OLD, 0.7));
        g.bar(v3(-1.12, wr, z), v3(1.12, wr, z), 0.05, 0.05, 8);
        g.bevel(v3(-0.62, wr, z - 0.07), v3(0.62, bed - 0.10, z + 0.07), 0.01);
        for s in [-1.0f32, 1.0] {
            g.at(v3(s * 1.06, wr, z), |g| {
                let rim: Vec<Vec3> = (0..28).map(|i| { let t = TAU * i as f32 / 28.0; v3(0.0, t.sin(), t.cos()) * (wr - 0.04) }).collect();
                g.mat(Mat::Wood, [0.50, 0.20, 0.13]);
                g.sweep(&[v2(-0.04, -0.035), v2(0.04, -0.035), v2(0.04, 0.035), v2(-0.04, 0.035)], &rim, Vec3::X, true, false);
                for i in 0..10 {
                    let t = TAU * i as f32 / 10.0;
                    g.bar(Vec3::ZERO, v3(0.0, t.sin(), t.cos()) * (wr - 0.06), 0.024, 0.018, 5);
                }
                g.place(Vec3::ZERO, Quat::from_rotation_z(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.09), v2(0.09, -0.09), v2(0.10, 0.0), v2(0.09, 0.09), v2(0.0, 0.09)], 12));
                g.mat(Mat::Iron, BLACK);
                let tyre: Vec<Vec3> = rim.iter().map(|p| *p * (wr / (wr - 0.04))).collect();
                g.sweep(&[v2(-0.006, -0.036), v2(0.006, -0.036), v2(0.006, 0.036), v2(-0.006, 0.036)], &tyre, Vec3::X, true, false);
            });
        }
    }
    g.mat(Mat::Wood, shade(OLD, 0.9));
    g.bar(v3(0.0, 0.62, hl), v3(0.0, 0.50, hl + 1.5), 0.045, 0.035, 8);
    // All of it addressed to the same person.
    for (i, (x, z, s, y)) in [(-0.45f32, -1.15f32, 0.78f32, 0.0f32), (0.42, -1.1, 0.72, 0.0), (-0.40, -0.25, 0.80, 0.0), (0.45, -0.2, 0.66, 0.0), (-0.1, -0.75, 0.62, 0.78)].into_iter().enumerate() {
        let m = crate_box(s);
        g.place(v3(x, bed + s * 0.5 + y, z), Quat::from_rotation_y(0.08 * (i as f32 - 2.0)), |g| g.add(&m));
    }
    // A picture of him, in its frame, with a sheet half off it.
    g.place(v3(0.0, bed + 0.005, 1.12), Quat::from_rotation_x(-0.10), |g| {
        g.mat(Mat::Bronze, [0.95, 0.76, 0.38]);
        for s in [-1.0f32, 1.0] {
            g.bevel(v3(s * 0.62 - 0.06, 0.0, -0.04), v3(s * 0.62 + 0.06, 1.62, 0.04), 0.015);
        }
        g.bevel(v3(-0.62, 0.0, -0.04), v3(0.62, 0.12, 0.04), 0.015);
        g.bevel(v3(-0.62, 1.50, -0.04), v3(0.62, 1.62, 0.04), 0.015);
        g.mat(Mat::Slate, [0.10, 0.07, 0.06]);
        g.boxy(v3(-0.58, 0.1, -0.02), v3(0.58, 1.52, 0.005));
    });
    let mut h = vec![(v3(-hw - 0.2, 0.05, -hl), v3(hw + 0.2, bed + 0.42, hl)), (v3(-0.66, bed, 1.0), v3(0.66, bed + 1.6, 1.24)), (v3(-0.9, bed, -1.6), v3(0.86, bed + 0.80, 0.18))];
    h.push((v3(-0.42, bed + 0.78, -1.08), v3(0.22, bed + 1.4, -0.42)));
    let k = both(w, area, "waggon", Iso::new(WAGGON, turn), own(g.mesh), boxes(&h), Motion::Climb { by: ROLLS, soft: 0.35 }, Drive::Flag("waggon"), 0.33, Noise::Wood);
    w.stopped.push(Stopped {
        parts: vec![k],
        flag: "waggon",
        words: ["Let it roll", "Send it back"],
        under: (1..6).map(|i| { let p = WAGGON + ROLLS * i as f32 / 5.0; (p - v3(1.4, 0.4, 1.9), p + v3(1.4, 2.0, 2.2)) }).collect(),
        mind: "You are standing in the road.",
        until: "tree-down",
        ..Default::default()
    });
    b.interact(Interact::new("town-picture", "Look at the picture", Verb::Listen(&["There is a label on the frame. \"Himself, deciding where to hang this.\" It has not been painted yet."]), WAGGON + turn * v3(0.0, bed + 0.85, 1.12), 0.62, 2.8).until("waggon"));
}

/// Open underneath, and flat on top, and up against her wall.
fn market(b: &mut AreaBuilder) {
    let (x0, x1, z0, z1) = (-13.7f32, -1.0f32, -28.7f32, -21.2f32);
    b.solid("market hall", Support::Shell, |g| {
        g.mat(Mat::Ashlar, [0.66, 0.61, 0.53]);
        let n = 4;
        for i in 0..=n {
            let x = mix(x0 + 0.35, x1 - 0.5, i as f32 / n as f32);
            for z in [z1 - 0.35, (z0 + z1) * 0.5] {
                g.boxy(v3(x - 0.24, -0.2, z - 0.24), v3(x + 0.24, LEADS - 1.0, z + 0.24));
                g.mat(Mat::Carved, [0.72, 0.67, 0.57]);
                g.bevel(v3(x - 0.33, -0.1, z - 0.33), v3(x + 0.33, 0.45, z + 0.33), 0.02);
                g.bevel(v3(x - 0.32, LEADS - 1.12, z - 0.32), v3(x + 0.32, LEADS - 0.92, z + 0.32), 0.02);
                g.mat(Mat::Ashlar, [0.66, 0.61, 0.53]);
            }
        }
        g.mat(Mat::Wood, shade(BEAM, 1.2));
        for z in [z1 - 0.35, (z0 + z1) * 0.5] {
            g.bevel(v3(x0, LEADS - 0.93, z - 0.16), v3(x1, LEADS - 0.55, z + 0.16), 0.015);
        }
        let m = 16;
        for i in 0..=m {
            let x = mix(x0 + 0.2, x1 - 0.2, i as f32 / m as f32);
            g.bevel(v3(x - 0.07, LEADS - 0.56, z0), v3(x + 0.07, LEADS - 0.30, z1 + 0.25), 0.010);
        }
        g.mat(Mat::Wood, shade(OLD, 0.8));
        g.boxy(v3(x0, LEADS - 0.31, z0), v3(x1, LEADS - 0.11, z1 + 0.18));
        // Lead, with rolls at the joints.
        g.mat(Mat::Slate, [0.40, 0.42, 0.45]);
        g.boxy(v3(x0, LEADS - 0.11, z0), v3(x1, LEADS, z1 + 0.22));
        for i in 0..=12 {
            let x = mix(x0 + 0.3, x1 - 0.1, i as f32 / 12.0);
            g.bar(v3(x, LEADS - 0.006, z0 + 0.1), v3(x, LEADS - 0.006, z1 + 0.2), 0.020, 0.020, 7);
        }
    });
    // Her landing window, which looks out on the leads.
    b.solid("bay", Support::Shell, |g| {
        let (x, z, hw) = (WINDOW.x, WINDOW.z, 0.95);
        let t = 0.16;
        g.place(v3(x, LEADS - 0.03, z), Quat::from_rotation_y(-FRAC_PI_2), |g| {
            // Its front is z = 0, and looks at +z.
            g.at(Vec3::ZERO, |g| houses::timbered(g, -hw, hw, 0.0, 2.62, t, &[Hole { spring: SASH.spring + 0.03, ..SASH }], shade(LIME, 1.02), 2061));
            for s in [-1.0f32, 1.0] {
                g.place(v3(s * hw, 0.0, 0.0), Quat::from_rotation_y(s * FRAC_PI_2), |g| {
                    let (a, c) = if s > 0.0 { (0.0, 1.9) } else { (-1.9, 0.0) };
                    houses::timbered(g, a, c, 0.0, 2.62, t, &[], shade(LIME, 0.98), 2062);
                });
            }
            g.at(Vec3::ZERO, |g| houses::gable(g, 2.0 * hw, 2.62, 0.80, shade(LIME, 1.02)));
            g.with(Affine3A::from_rotation_y(FRAC_PI_2), |g| houses::roof(g, 0.0, 1.9, -hw, hw, 2.62, 0.80, 0.16, TILE, 2063));
        });
    });
    b.portal("window", Iso::yaw(WINDOW, -FRAC_PI_2), SASH);
    b.opening("window", &[WINDOW - Vec3::X * 2.0, WINDOW - Vec3::X * 0.5]);
}

/// A stall under a striped awning, its front at +z: apples, loaves, pots or
/// cabbages.
pub fn stall(g: &mut Geo, i: usize, r: &mut Rng) {
    g.mat(Mat::Wood, shade(OLD, 0.95));
    g.bevel(v3(-1.2, 0.80, -0.5), v3(1.2, 0.86, 0.5), 0.008);
    for (a, c) in [(-1.1f32, -0.42f32), (1.1, -0.42), (-1.1, 0.42), (1.1, 0.42)] {
        g.bevel(v3(a - 0.04, -0.02, c - 0.04), v3(a + 0.04, if c < 0.0 { 2.35 } else { 2.05 }, c + 0.04), 0.008);
    }
    let dye = [[0.58, 0.20, 0.14], [0.24, 0.36, 0.42], [0.60, 0.48, 0.20], [0.30, 0.40, 0.24]][i];
    for k in 0..10 {
        let (a, c) = (-1.25 + 0.25 * k as f32, -1.0 + 0.25 * k as f32);
        g.mat(Mat::Cloth, if k % 2 == 0 { dye } else { [0.86, 0.80, 0.66] });
        let q = [v3(a, 2.38, -0.5), v3(c, 2.38, -0.5), v3(c, 2.05, 0.62), v3(a, 2.05, 0.62)];
        g.quad(q[3], q[2], q[1], q[0]);
        g.quad(q[0] - Vec3::Y * 0.01, q[1] - Vec3::Y * 0.01, q[2] - Vec3::Y * 0.01, q[3] - Vec3::Y * 0.01);
        g.quad(q[3] - Vec3::Y * 0.24, q[2] - Vec3::Y * 0.24, q[2], q[3]);
        g.quad(q[3], q[2], q[2] - Vec3::Y * 0.24, q[3] - Vec3::Y * 0.24);
    }
    // What they were selling: apples, loaves, pots, cabbages.
    for k in 0..28 {
        let p = v3(-1.05 + 0.155 * (k % 14) as f32 + 0.03 * r.s(), 0.86, -0.22 + 0.34 * (k / 14) as f32 + 0.03 * r.s());
        match i {
            0 => { g.mat(Mat::Wax, shade([0.66, 0.16, 0.08], r.range(0.7, 1.2))); g.at(p, |g| g.lathe(&[v2(0.0, 0.006), v2(0.03, 0.0), v2(0.055, 0.035), v2(0.045, 0.08), v2(0.0, 0.075)], 10)) }
            1 => { g.mat(Mat::Plaster, shade([0.66, 0.42, 0.20], r.range(0.8, 1.15))); g.place(p, Quat::from_rotation_y(r.f() * 0.5), |g| g.with(Affine3A::from_scale(v3(0.9, 0.8, 1.5)), |g| g.lathe(&[v2(0.05, 0.0), v2(0.075, 0.03), v2(0.05, 0.085), v2(0.0, 0.10)], 10))) }
            2 => { g.mat(Mat::Tile, shade([0.62, 0.36, 0.22], r.range(0.7, 1.1))); g.at(p, |g| g.lathe(&[v2(0.0, 0.0), v2(0.045, 0.0), v2(0.07, 0.06), v2(0.05, 0.13), v2(0.06, 0.15), v2(0.045, 0.15), v2(0.0, 0.05)], 12)) }
            _ => { g.mat(Mat::Cloth, shade([0.30, 0.46, 0.20], r.range(0.7, 1.2))); g.at(p, |g| g.lathe(&[v2(0.0, 0.0), v2(0.05, 0.005), v2(0.078, 0.05), v2(0.06, 0.10), v2(0.0, 0.118)], 9)) }
        }
    }
}

fn about(w: &mut World, b: &mut AreaBuilder, area: usize) {
    notice(b, "town-washing", "Read the notice", "town-washing", Iso::yaw(on(-1.9, 32.2), 0.25));
    notice(b, "town-balloon", "Read the bill", "town-balloon", Iso::yaw(v3(-5.2, 0.02, -1.4), 0.5));
    notice(b, "town-tree", "Read the notice", "town-tree", Iso::yaw(v3(6.3, 0.02, -7.4), 0.1));
    // Lying on the gallery, under somebody's dinner.
    let p = v3(-10.45, GALLERY, -6.9);
    b.solid("dinner", Support::Rests, |g| {
        g.place(p + v3(0.0, 0.0, -0.3), Quat::from_rotation_y(0.3), |g| {
            g.mat(Mat::Iron, [0.60, 0.62, 0.66]);
            g.bevel(v3(-0.15, 0.0, -0.10), v3(0.15, 0.16, 0.10), 0.02);
            g.mat(Mat::Wood, [0.60, 0.44, 0.28]);
            g.bar(v3(-0.08, 0.20, 0.0), v3(0.08, 0.20, 0.0), 0.012, 0.012, 7);
        });
        g.mat(Mat::Paper, [0.90, 0.86, 0.74]);
        g.place(p, Quat::from_rotation_y(0.5), |g| g.boxy(v3(-0.13, 0.0, -0.17), v3(0.13, 0.005, 0.17)));
    });
    b.interact(Interact::new("town-weight", "Read the paper", Verb::Read("town-weight"), p + Vec3::Y * 0.05, 0.30, 2.6));
    // The market, as it was left.
    b.solid("stalls", Support::Rests, |g| {
        let mut r = Rng::new(2090);
        for (i, (x, z, turn)) in [(-9.9f32, 1.9f32, 1.45f32), (7.9, 4.6, -1.5), (7.9, 11.2, -1.62), (-8.3, 11.4, 1.5)].into_iter().enumerate() {
            g.place(v3(x, 0.03, z), Quat::from_rotation_y(turn), |g| {
                stall(g, i, &mut r);
            });
        }
    });
    // Hats. They come down when everything does.
    let mut r = Rng::new(2095);
    for i in 0..9 {
        let mut g = Geo::default();
        let dye: Tint = [[0.16, 0.12, 0.10], [0.50, 0.36, 0.20], [0.26, 0.30, 0.36], [0.44, 0.16, 0.12], [0.80, 0.68, 0.40]][i % 5];
        g.mat(Mat::Cloth, dye);
        match i % 3 {
            0 => { g.lathe(&[v2(0.0, 0.002), v2(0.13, 0.0), v2(0.25, 0.018), v2(0.13, 0.016), v2(0.115, 0.10), v2(0.07, 0.125), v2(0.0, 0.11)], 24) }
            1 => { g.lathe(&[v2(0.0, 0.002), v2(0.12, 0.0), v2(0.17, 0.05), v2(0.16, 0.085), v2(0.0, 0.10)], 20) }
            _ => { g.lathe(&[v2(0.0, 0.002), v2(0.12, 0.0), v2(0.19, 0.022), v2(0.12, 0.018), v2(0.118, 0.20), v2(0.0, 0.205)], 24) }
        }
        let p = v3(r.range(-6.0, 6.5), 0.04, r.range(-8.0, 13.0));
        let up = r.range(2.2, 5.4);
        let q = Quat::from_rotation_y(r.f() * TAU) * Quat::from_rotation_z(r.s() * 1.2);
        const HATS: [&str; 9] = ["hat 0", "hat 1", "hat 2", "hat 3", "hat 4", "hat 5", "hat 6", "hat 7", "hat 8"];
        let k = seen(w, area, HATS[i], Iso::new(p + Vec3::Y * up, q), g.mesh, Motion::Slide(v3(-0.8, -up + 0.12, -0.5)), Drive::Flag("evening"), 0.5, Noise::None);
        w.parts[k].flies = true;
    }
    // Lamps, for later.
    for (i, (x, z)) in [(-5.6f32, 7.2f32), (5.4, -2.6), (5.6, 15.4), (-5.4, -12.4)].into_iter().enumerate() {
        b.solid(["lamp-post 0", "lamp-post 1", "lamp-post 2", "lamp-post 3"][i], Support::Rests, |g| g.at(v3(x, 0.03, z), |g| {
            g.mat(Mat::Iron, [0.16, 0.19, 0.18]);
            g.lathe(&[v2(0.17, 0.0), v2(0.17, 0.10), v2(0.10, 0.18), v2(0.08, 0.60), v2(0.05, 0.70), v2(0.038, 2.60), v2(0.07, 2.66), v2(0.07, 2.72), v2(0.0, 2.72)], 14);
            for k in 0..4 {
                let t = TAU * (k as f32 + 0.5) / 4.0;
                g.bar(v3(t.cos() * 0.10, 2.71, t.sin() * 0.10), v3(t.cos() * 0.17, 3.10, t.sin() * 0.17), 0.010, 0.010, 5);
            }
            g.at(Vec3::Y * 3.09, |g| g.lathe(&[v2(0.0, 0.0), v2(0.20, 0.0), v2(0.19, 0.03), v2(0.07, 0.17), v2(0.03, 0.20), v2(0.0, 0.28)], 4));
        }));
        b.a.beacons.push(Beacon { flag: "evening", pos: v3(x, 2.95, z), size: 0.16, color: v3(1.0, 0.66, 0.30) * 1.5, reach: 8.0 });
    }
    // Something on the wall of the market hall.
    b.solid("lost board", Support::Fixed, |g| {
        g.mat(Mat::Wood, shade(OLD, 1.1));
        g.bevel(v3(-8.35, 1.24, -28.62), v3(-6.25, 1.86, -28.575), 0.008);
        g.mat(Mat::Paper, [0.84, 0.80, 0.68]);
        g.boxy(v3(-8.27, 1.30, -28.58), v3(-6.33, 1.80, -28.571));
    });
    b.a.signs.push(Sign { text: "LOST, one afternoon.\nFinder please say when.", pose: Iso::new(v3(-7.3, 1.55, -28.5705), Quat::IDENTITY), w: 1.8, h: 0.44, size: 0.15, ink: [0.14, 0.11, 0.10], ..Default::default() });
}

fn air(w: &mut World, area: usize) {
    let solid = |p: Vec3| p.x.abs() > 11.0 && p.z < 21.5 || p.z < -20.6 && p.y < 11.0 || (p.z - WALL).abs() < 1.1 && p.y < 5.0 || (p.x - BASKET.x).abs() < 2.6 && (p.z - BASKET.z).abs() < 2.6;
    let clear = |p: Vec3| !solid(p);
    for (i, (id, lo, hi, n)) in [
        ("town-air-0", v3(-8.0, 0.2, 22.0), v3(8.0, 10.0, 40.0), 560usize),
        ("town-air-1", v3(-11.0, 0.4, 6.0), v3(11.0, 11.0, 19.0), 420),
        ("town-air-2", v3(-11.0, 0.4, -8.0), v3(11.0, 13.0, 6.0), 420),
        ("town-air-3", v3(-11.0, 0.4, -21.0), v3(11.0, 15.0, -8.0), 620),
    ].into_iter().enumerate() {
        let m = wood::aloft(lie, lo, hi, n, 2120 + i as u64, &clear);
        seen(w, area, id, Iso::ID, m, Motion::Slide(v3(-3.0, lo.y - hi.y - 2.0, -3.0)), Drive::Flag("evening"), 0.18, Noise::None);
    }
}
