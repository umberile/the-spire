//! The Custom House: a lobby, and the Long Room, where three of them sit and
//! count. The third bell hangs over their heads and has not been mentioned.
//!
//! As in the store, the front is z = 0 and the street is towards +z.

use super::bell::{self, bell, stock};
use super::street::{self, WALL};
use super::town::*;
use crate::geo::*;
use crate::level::*;
use crate::places::figures::ball;
use crate::places::gothic::{self, shade, Tint};
use crate::places::lodging::fittings::plate_at;
use crate::places::props::{self, BRASS};
use crate::places::vestibule::part;
use crate::rng::Rng;
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const X: f32 = 12.0;
const BACK: f32 = -10.2;
const FRONT: f32 = -WALL;
pub const TOP: f32 = 6.4;
/// The wall between the lobby and the Long Room, and the gap at the top of it.
const PART: f32 = -6.3;
const DOOR: Hole = Hole { x: 0.0, w: 2.2, sill: 0.0, spring: 2.7, rise: 0.0 };
const GAP: (f32, f32) = (-7.4, -3.2);
/// The well in the ceiling, and how far up it goes.
pub const WELL: Vec3 = Vec3::new(8.2, TOP, -5.4);
const WELL_R: f32 = 1.10;
const DEEP: f32 = 1.75;
const MID: f32 = (BACK + FRONT) * 0.5;

const PAINT: Tint = [0.56, 0.60, 0.54];
const OAK: Tint = [0.33, 0.22, 0.13];

pub fn build(w: &mut World, faces: (usize, usize, usize)) -> AreaBuilder {
    let area = 2;
    let mut b = AreaBuilder::new("custom-house", "The Custom House");
    b.a.env = Env { echo: 0.6, exposure: 1.9, ambient_up: v3(0.045, 0.062, 0.062), ambient_down: v3(0.020, 0.027, 0.026), motes: 0.8, ..Default::default() };
    b.a.probes = Some((v3(-X, 0.0, BACK), v3(X, TOP, FRONT), 1.6));
    let t = WALL * 0.5;
    b.solid("walls", Support::Shell, |g| {
        g.mat(Mat::Plaster, PAINT);
        g.at(v3(0.0, 0.0, FRONT + t * 0.5), |g| g.front(-X - t, X + t, -t, TOP + t, t, &[Hole { sill: -0.04, ..street::CUSTOM_DOOR }]));
        g.boxy(v3(-X - t, -t, BACK - t), v3(X + t, TOP + t, BACK));
        for s in [-1.0f32, 1.0] {
            g.boxy(v3((s * X).min(s * (X + t)), -t, BACK), v3((s * X).max(s * (X + t)), TOP + t, FRONT));
        }
        g.mat(Mat::Marble, [0.42, 0.45, 0.43]);
        g.boxy(v3(-X, -t, BACK), v3(X, 0.0, FRONT + t));
        // Ceiling, with a square hole in it.
        g.mat(Mat::Plaster, [0.66, 0.66, 0.60]);
        let (a, c, d, e) = (WELL.x - WELL_R, WELL.x + WELL_R, WELL.z - WELL_R, WELL.z + WELL_R);
        g.boxy(v3(-X, TOP, BACK), v3(a, TOP + t, FRONT));
        g.boxy(v3(c, TOP, BACK), v3(X, TOP + t, FRONT));
        g.boxy(v3(a, TOP, BACK), v3(c, TOP + t, d));
        g.boxy(v3(a, TOP, e), v3(c, TOP + t, FRONT));
        let y = TOP + DEEP;
        g.boxy(v3(a - 0.1, TOP + t, d - 0.1), v3(a, y, e + 0.1));
        g.boxy(v3(c, TOP + t, d - 0.1), v3(c + 0.1, y, e + 0.1));
        g.boxy(v3(a, TOP + t, d - 0.1), v3(c, y, d));
        g.boxy(v3(a, TOP + t, e), v3(c, y, e + 0.1));
        g.boxy(v3(a - 0.1, y, d - 0.1), v3(c + 0.1, y + 0.1, e + 0.1));
    });
    b.solid("partition", Support::Rests, |g| {
        g.mat(Mat::Plaster, PAINT);
        let half = (FRONT - BACK) * 0.5;
        g.place(v3(PART, 0.0, MID), Quat::from_rotation_y(FRAC_PI_2), |g| {
            // Local x runs towards -z.
            let gap = Hole { x: -((GAP.0 + GAP.1) * 0.5 - MID), w: GAP.1 - GAP.0, sill: 3.9, spring: TOP + 0.02, rise: 0.0 };
            g.front(-half, half, -0.05, TOP + 0.02, 0.24, &[Hole { x: -(-5.3 - MID), sill: -0.04, ..DOOR }, gap]);
            g.mat(Mat::Panel, OAK);
            for s in [-1.0f32, 1.0] {
                let (o, x) = (DOOR, -(-5.3 - MID));
                for e in [-1.0f32, 1.0] {
                    g.bevel(v3(x + e * (o.w * 0.5 + 0.07) - 0.09, 0.0, s * 0.13 - 0.03), v3(x + e * (o.w * 0.5 + 0.07) + 0.09, o.spring + 0.02, s * 0.13 + 0.03), 0.010);
                }
                g.bevel(v3(x - o.w * 0.5 - 0.24, o.spring, s * 0.13 - 0.04), v3(x + o.w * 0.5 + 0.24, o.spring + 0.22, s * 0.13 + 0.04), 0.012);
            }
        });
    });
    b.solid("panelling", Support::Rests, |g| {
        // A dado all round, a cornice, and ribs across the ceiling to step over.
        let run = |g: &mut Geo, a: Vec3, c: Vec3, inward: Vec3| {
            let d = (c - a).normalize();
            let l = a.distance(c);
            let q = Quat::from_mat3(&glam::Mat3::from_cols(d, Vec3::Y, d.cross(Vec3::Y)));
            let s = if (q * Vec3::Z).dot(inward) > 0.0 { 1.0 } else { -1.0 };
            g.place(a, q, |g| {
                let z = |a: f32, b: f32| if s > 0.0 { (a, b) } else { (-b, -a) };
                g.mat(Mat::Panel, OAK);
                let (z0, z1) = z(-0.01, 0.03);
                g.boxy(v3(0.0, 0.0, z0), v3(l, 1.10, z1));
                let (z0, z1) = z(-0.01, 0.055);
                g.bevel(v3(0.0, 0.0, z0), v3(l, 0.18, z1), 0.010);
                g.bevel(v3(0.0, 1.06, z0), v3(l, 1.15, z1), 0.012);
                let n = (l / 0.95).round().max(1.0) as usize;
                let (z0, z1) = z(0.02, 0.046);
                for k in 0..n {
                    let (x0, x1) = (l * k as f32 / n as f32, l * (k + 1) as f32 / n as f32);
                    g.bevel(v3(x0 + 0.09, 0.27, z0), v3(x1 - 0.09, 0.97, z1), 0.014);
                }
            });
        };
        let o = street::CUSTOM_DOOR;
        run(g, v3(-X, 0.0, FRONT), v3(o.x - o.w * 0.5 - 0.02, 0.0, FRONT), Vec3::NEG_Z);
        run(g, v3(o.x + o.w * 0.5 + 0.02, 0.0, FRONT), v3(PART - 0.12, 0.0, FRONT), Vec3::NEG_Z);
        run(g, v3(PART + 0.12, 0.0, FRONT), v3(X, 0.0, FRONT), Vec3::NEG_Z);
        run(g, v3(-X, 0.0, BACK), v3(PART - 0.12, 0.0, BACK), Vec3::Z);
        run(g, v3(PART + 0.12, 0.0, BACK), v3(X, 0.0, BACK), Vec3::Z);
        run(g, v3(X, 0.0, BACK), v3(X, 0.0, FRONT), Vec3::NEG_X);
        run(g, v3(-X, 0.0, BACK), v3(-X, 0.0, FRONT), Vec3::X);
        g.mat(Mat::Plaster, [0.70, 0.70, 0.63]);
        for x in [-2.6f32, 1.2, 5.0, 10.4] {
            g.bevel(v3(x - 0.16, TOP - 0.20, BACK - 0.02), v3(x + 0.16, TOP + 0.02, FRONT + 0.02), 0.03);
        }
        // A frame round the well.
        for k in 0..4 {
            let q = Quat::from_rotation_y(FRAC_PI_2 * k as f32);
            g.place(WELL, q, |g| g.bevel(v3(-WELL_R - 0.16, -0.12, WELL_R), v3(WELL_R + 0.0, 0.02, WELL_R + 0.16), 0.02));
        }
    });
    let o = street::CUSTOM_DOOR;
    b.portal("street", Iso::yaw(v3(o.x, 0.0, FRONT + t), PI), Hole { x: 0.0, ..o });
    b.door("custom-in");
    street::pair(w, area, Iso::new(v3(0.0, 0.0, FRONT + t + 0.05), Quat::IDENTITY), o, ["custom-in", "custom-in-2"], "custom-open", [0.09, 0.12, 0.17], -1.0);
    b.opening("in from the street", &[v3(o.x, 0.0, -0.9), v3(o.x, 0.0, -3.0), v3(-8.4, 0.0, -5.3)]);
    b.opening("into the long room", &[v3(-7.4, 0.0, -5.3), v3(-5.0, 0.0, -5.3)]);

    lights(w, &mut b, area);
    lobby(w, &mut b, area);
    long_room(w, &mut b, area, faces);
    third_bell(w, &mut b, area);
    b.a.zones.push(Zone { name: "custom hush", center: v3(0.0, 4.0, MID), half: v3(X, 5.0, 6.0), yaw: 0.0, sky: 1.0, echo: 0.5, fill: Vec3::ZERO, soft: 1.0, hush: 1.0 });
    b.a.triggers.push(Trigger { id: "custom-lobby", center: v3(-9.2, 1.4, -4.0), half: v3(2.6, 1.6, 3.0), text: "Pens. You can see them going, through the doorway. Not one of them scratches.", checkpoint: true });
    b.a.spawn = Iso::new(v3(-9.2, 0.0, -2.0), Quat::IDENTITY);
    b.a.floor = -20.0;
    b
}

/// A counting-house lamp: a brass stem and two green glasses.
fn lights(w: &mut World, b: &mut AreaBuilder, area: usize) {
    for (k, (x, z)) in [(-9.2f32, -7.2f32), (-0.7, -5.3), (3.1, -5.3), (6.6, -2.4)].into_iter().enumerate() {
        let at = v3(x, 4.35, z);
        b.solid(&format!("pendant {k}"), Support::Hangs, |g| {
            g.mat(Mat::Gilt, shade(BRASS, 0.8));
            g.bar(v3(x, at.y + 0.30, z), v3(x, TOP + 0.005, z), 0.014, 0.014, 8);
            g.at(v3(x, TOP - 0.045, z), |g| g.lathe(&[v2(0.0, 0.0), v2(0.05, 0.0), v2(0.10, 0.03), v2(0.10, 0.05), v2(0.0, 0.05)], 18));
            g.at(at, |g| {
                g.lathe(&[v2(0.0, -0.10), v2(0.034, -0.10), v2(0.046, -0.06), v2(0.034, -0.015), v2(0.020, -0.005), v2(0.0, -0.005)], 14);
                g.lathe(&[v2(0.0, 0.29), v2(0.05, 0.28), v2(0.045, 0.32), v2(0.0, 0.33)], 14);
                for s in 0..3 {
                    let q = Vec2::from_angle(TAU * s as f32 / 3.0);
                    g.bar(v3(q.x * 0.044, -0.06, q.y * 0.044), v3(q.x * 0.045, 0.29, q.y * 0.045), 0.003, 0.003, 5);
                }
                g.mat(Mat::Wax, [0.10, 0.30, 0.17]);
                g.lathe(&[v2(0.24, 0.13), v2(0.15, 0.24), v2(0.05, 0.285), v2(0.05, 0.280), v2(0.147, 0.234), v2(0.236, 0.126), v2(0.24, 0.13)], 28);
            });
        }).shadowless = true;
        const ID: [&str; 4] = ["custom-lamp-0", "custom-lamp-1", "custom-lamp-2", "custom-lamp-3"];
        w.wicks.push(WickDef { part: None, id: ID[k].into(), area, pos: at, body: None, fuel: Fuel::Lamp, lit: true, shadow: k < 2, mesh: None });
    }
}

fn lobby(w: &mut World, b: &mut AreaBuilder, area: usize) {
    // A counter with a grille on it, nobody behind it, and a bell-push.
    b.solid("lobby counter", Support::Rests, |g| {
        g.mat(Mat::Panel, OAK);
        g.bevel(v3(-X + 0.05, 1.02, -8.35), v3(-7.9, 1.08, -7.65), 0.012);
        g.boxy(v3(-X + 0.05, 0.0, -8.25), v3(-8.0, 1.02, -7.75));
        for k in 0..4 {
            let x = -X + 0.15 + 0.96 * k as f32;
            g.bevel(v3(x, 0.14, -7.76), v3(x + 0.86, 0.92, -7.725), 0.014);
        }
        g.mat(Mat::Gilt, shade(BRASS, 0.8));
        for k in 0..38 {
            let x = -X + 0.10 + 0.108 * k as f32;
            if (x + 9.6).abs() < 0.34 {
                continue;
            }
            g.bar(v3(x, 1.07, -8.05), v3(x, 1.92, -8.05), 0.008, 0.008, 6);
        }
        g.bevel(v3(-X + 0.05, 1.90, -8.08), v3(-7.92, 1.95, -8.02), 0.008);
        for s in [-0.36f32, 0.36] {
            g.bevel(v3(-9.6 + s - 0.02, 1.07, -8.07), v3(-9.6 + s + 0.02, 1.92, -8.03), 0.006);
        }
    });
    let book = v3(-9.6, 1.081, -7.84);
    b.solid("declarations", Support::Rests, |g| g.at(book, |g| props::open_book(g, 0.40, [0.06, 0.09, 0.15], 14)));
    b.interact(Interact::new("declarations", "Read the declarations", Verb::Read("declarations"), book + Vec3::Y * 0.04, 0.22, 2.3));
    // Two benches, and what was left on one of them.
    b.solid("benches", Support::Rests, |g| {
        for z in [-2.2f32, -4.6] {
            g.place(v3(-X + 0.34, 0.0, z), Quat::from_rotation_y(FRAC_PI_2), |g| props::settle(g, 1.7));
        }
    });
    let letter = v3(-X + 0.42, 0.0, -4.3);
    b.solid("handed in", Support::Rests, |g| {
        // Things people had to give up before going any further.
        g.mat(Mat::Panel, [0.42, 0.31, 0.20]);
        g.bevel(v3(PART - 1.10, 0.0, -9.9), v3(PART - 0.20, 0.06, -8.5), 0.01);
        for y in [0.62f32, 1.22, 1.82] {
            g.bevel(v3(PART - 0.62, y, -9.9), v3(PART - 0.125, y + 0.035, -8.5), 0.006);
        }
        for z in [-9.88f32, -8.54] {
            g.bevel(v3(PART - 0.62, 0.0, z - 0.02), v3(PART - 0.125, 2.0, z + 0.04), 0.006);
        }
        g.mat(Mat::Gilt, [0.40, 0.33, 0.16]);
        // An ear trumpet, a horn, a hand-bell without its tongue, a whistle.
        g.place(v3(PART - 0.38, 0.7035, -8.9), Quat::from_rotation_z(1.384), |g| g.lathe(&[v2(0.012, -0.20), v2(0.014, 0.05), v2(0.035, 0.16), v2(0.095, 0.24), v2(0.088, 0.24), v2(0.030, 0.16), v2(0.010, 0.05)], 18));
        g.at(v3(PART - 0.38, 1.255, -9.3), |g| g.lathe(&[v2(0.0, 0.0), v2(0.07, 0.0), v2(0.052, 0.05), v2(0.040, 0.11), v2(0.012, 0.13), v2(0.010, 0.22), v2(0.0, 0.225)], 18));
        g.at(v3(PART - 0.36, 1.255, -8.85), |g| g.lathe(&[v2(0.0, 0.0), v2(0.05, 0.0), v2(0.038, 0.035), v2(0.030, 0.08), v2(0.010, 0.095), v2(0.008, 0.16), v2(0.0, 0.165)], 16));
        g.mat(Mat::Bark, [0.50, 0.36, 0.20]);
        g.place(v3(PART - 0.36, 0.6665, -9.5), Quat::from_rotation_y(0.7) * Quat::from_rotation_z(1.571), |g| g.lathe(&[v2(0.0, -0.18), v2(0.012, -0.18), v2(0.012, 0.18), v2(0.0, 0.18)], 10));
    });
    let form = letter + v3(0.02, 0.0, 0.0);
    b.solid("waiting ticket", Support::Rests, |g| g.place(form.with_y(0.452), Quat::from_rotation_y(1.2), |g| {
        g.mat(Mat::Paper, [0.74, 0.70, 0.60]);
        g.bevel(v3(-0.10, 0.0, -0.14), v3(0.10, 0.006, 0.14), 0.002);
    }));
    b.interact(Interact::new("waiting-ticket", "Read what was left here", Verb::Read("waiting-ticket"), form.with_y(0.47), 0.20, 2.3));
    let at = Iso::yaw(v3(PART - 0.125, 1.75, -3.0), -FRAC_PI_2);
    b.solid("lobby notice", Support::Fixed, |g| g.place(at.p, at.q, |g| {
        g.mat(Mat::Panel, OAK);
        g.bevel(v3(-0.46, -0.36, 0.0), v3(0.46, 0.36, 0.02), 0.008);
        g.mat(Mat::Paper, [0.74, 0.71, 0.62]);
        g.boxy(v3(-0.42, -0.32, 0.015), v3(0.42, 0.32, 0.022));
    }));
    b.a.signs.push(Sign { text: "Persons entering\nthe LONG ROOM\nwill be counted.\n\nThe ceiling is\nnot in use.", pose: Iso::new(at.point(Vec3::Z * 0.0232), at.q), w: 0.80, h: 0.60, size: 0.075, ink: [0.08, 0.07, 0.06], ..Default::default() });
    plate_at(w, b, area, "lobby plate", Iso::new(v3(-9.2, TOP, -4.4), Quat::from_rotation_x(FRAC_PI_2)), 0.60);

    // A dust sheet across the gap at the top of the wall.
    let half = v2((GAP.1 - GAP.0) * 0.5 + 0.12, (TOP - 3.9) * 0.5 + 0.10);
    let at = Iso::yaw(v3(PART - 0.20, TOP - half.y - 0.02, (GAP.0 + GAP.1) * 0.5), -FRAC_PI_2);
    let mesh = gothic::hanging(half.x, half.y, 7.0, gothic::Weave { mat: Mat::Cloth, tint: [0.50, 0.47, 0.40], trim: [0.30, 0.26, 0.18] });
    let k = part(w, "gap-sheet", area, at, mesh, Motion::Burn { half }, Drive::Heat, 0.30, Noise::None);
    w.meshes.push(gothic::hanging_hull(half.x, half.y));
    w.parts[k].hull = Some(w.meshes.len() - 1);
    w.rules.push(Rule { flag: "gap-open", when: vec![When::Flag("burnt:gap-sheet")], text: "The sheet goes up like paper. There was never a wall behind it, only a view of the next ceiling.", keeps: true });
}

fn desk(g: &mut Geo, seed: u64) {
    let mut r = Rng::new(seed);
    g.mat(Mat::Panel, OAK);
    // Made for somebody three metres tall.
    g.bevel(v3(-1.15, 1.46, -0.48), v3(1.15, 1.53, 0.48), 0.015);
    for s in [-1.0f32, 1.0] {
        g.boxy(v3((s * 0.55).min(s * 1.05), 0.0, -0.40), v3((s * 0.55).max(s * 1.05), 1.46, 0.40));
        for k in 0..4 {
            let y = 0.12 + 0.33 * k as f32;
            g.bevel(v3((s * 0.60).min(s * 1.0), y, 0.39), v3((s * 0.60).max(s * 1.0), y + 0.28, 0.425), 0.010);
        }
    }
    g.boxy(v3(-0.56, 0.55, 0.30), v3(0.56, 1.46, 0.36));
    g.mat(Mat::Gilt, shade(BRASS, 0.7));
    for s in [-1.0f32, 1.0] {
        for k in 0..4 {
            g.at(v3(s * 0.80, 0.26 + 0.33 * k as f32, 0.435), |g| g.with(Affine3A::from_scale(Vec3::splat(0.022)), |g| ball(g, 7)));
        }
    }
    for x in [-0.86f32, 0.80] {
        let mut y = 1.53;
        for _ in 0..3 + r.int(4) {
            let h = r.range(0.04, 0.09);
            g.mat(Mat::Leather, shade([[0.17, 0.07, 0.05], [0.07, 0.11, 0.14], [0.19, 0.15, 0.08]][r.int(3)], r.range(0.8, 1.2)));
            g.place(v3(x, y, -0.06), Quat::from_rotation_y(r.s() * 0.16), |g| g.bevel(v3(-0.18, 0.0, -0.25), v3(0.18, h, 0.25), 0.008));
            y += h;
        }
    }
    g.at(v3(0.28, 1.53, -0.20), |g| props::papers(g, 0.24, 0.32, 6));
}

fn long_room(w: &mut World, b: &mut AreaBuilder, area: usize, (body, head, dark): (usize, usize, usize)) {
    let desks = [v3(-1.6, 0.0, -8.9), v3(2.6, 0.0, -8.9)];
    b.solid("their desks", Support::Rests, |g| {
        for (k, d) in desks.iter().enumerate() {
            g.at(*d + Vec3::Z * 0.95, |g| desk(g, 5 + k as u64));
        }
    });
    b.solid("pigeonholes", Support::Rests, |g| {
        let mut r = Rng::new(41);
        // Along the front wall: everything the harbour ever owed him.
        let (x0, x1, h) = (-5.6f32, 4.6f32, 3.0f32);
        let z = FRONT - 0.03;
        g.mat(Mat::Panel, OAK);
        g.boxy(v3(x0, 0.0, z - 0.05), v3(x1, h, z));
        let (nx, ny) = (24usize, 8usize);
        for i in 0..=nx {
            let x = x0 + (x1 - x0) * i as f32 / nx as f32;
            g.boxy(v3(x - 0.014, 0.0, z - 0.40), v3(x + 0.014, h, z - 0.04));
        }
        for j in 0..=ny {
            let y = 0.12 + (h - 0.14) * j as f32 / ny as f32;
            g.boxy(v3(x0, y - 0.012, z - 0.405), v3(x1, y + 0.012, z - 0.04));
        }
        g.bevel(v3(x0 - 0.06, h, z - 0.46), v3(x1 + 0.06, h + 0.09, z), 0.015);
        for i in 0..nx {
            for j in 0..ny {
                if r.chance(0.2) {
                    continue;
                }
                let (x, y) = (x0 + (x1 - x0) * (i as f32 + 0.5) / nx as f32, 0.133 + (h - 0.14) * j as f32 / ny as f32);
                g.mat(Mat::Paper, shade([0.70, 0.65, 0.53], r.range(0.7, 1.05)));
                let t = r.range(0.06, 0.24);
                g.boxy(v3(x - 0.17, y, z - r.range(0.34, 0.39)), v3(x + 0.17, y + t, z - 0.06));
            }
        }
    });
    // The scales: a sack on one side, and on the other a small moon.
    let s = v3(6.6, 0.0, -8.6);
    b.solid("scales", Support::Rests, |g| g.at(s, |g| {
        g.mat(Mat::Marble, [0.50, 0.51, 0.48]);
        g.bevel(v3(-0.7, 0.0, -0.45), v3(0.7, 0.55, 0.45), 0.03);
        g.mat(Mat::Gilt, shade(BRASS, 0.85));
        g.at(Vec3::Y * 0.55, |g| g.lathe(&[v2(0.0, 0.0), v2(0.22, 0.0), v2(0.20, 0.05), v2(0.06, 0.10), v2(0.045, 1.5), v2(0.08, 1.55), v2(0.03, 1.62), v2(0.0, 1.70)], 18));
        let beam = [v3(-0.95, 2.18, 0.0), v3(0.0, 2.06, 0.0), v3(0.95, 1.94, 0.0)];
        g.sweep(&[v2(-0.018, -0.045), v2(0.018, -0.045), v2(0.018, 0.045), v2(-0.018, 0.045)], &beam, Vec3::Y, false, true);
        for (p, drop) in [(beam[0], 0.95f32), (beam[2], 0.95)] {
            for k in 0..3 {
                let q = Vec2::from_angle(TAU * k as f32 / 3.0 + 0.5) * 0.32;
                g.bar(p, p + v3(q.x, -drop, q.y), 0.005, 0.005, 5);
            }
            g.at(p - Vec3::Y * (drop + 0.05), |g| g.lathe(&[v2(0.0, 0.0), v2(0.24, 0.02), v2(0.34, 0.07), v2(0.33, 0.07), v2(0.23, 0.032), v2(0.0, 0.012)], 26));
        }
        g.mat(Mat::Cloth, [0.40, 0.34, 0.24]);
        g.at(beam[2] - v3(0.0, 0.80, 0.0), |g| g.with(Affine3A::from_scale(v3(0.21, 0.19, 0.20)), |g| ball(g, 12)));
    }));
    // It is not quite touching the pan.
    b.solid("small moon", Support::Floats, |g| g.at(s, |g| {
        g.mat(Mat::Glow, [0.090, 0.092, 0.082]);
        g.at(v3(-0.95, 1.48, 0.0), |g| {
            let first = g.mesh.verts.len();
            g.with(Affine3A::from_scale(Vec3::splat(0.175)), |g| ball(g, 26));
            for v in &mut g.mesh.verts[first..] {
                let p = v.p() * 9.0;
                let k = 0.55 + 0.45 * crate::rng::smooth(0.38, 0.62, crate::rng::noise3(p + 4.0));
                for c in 0..3 {
                    v.color[c] = (v.color[c] as f32 * k) as u8;
                }
            }
        });
    }));
    b.a.lights.push(Light { pos: s + v3(-0.95, 1.50, 0.45), color: v3(0.70, 0.80, 0.86) * 0.7, radius: 4.0, shadow: false, flicker: 0.0 });
    // More of them, in a cabinet, waiting their turn.
    b.solid("moons", Support::Rests, |g| {
        let (x, z) = (X - 0.32, -7.6f32);
        g.mat(Mat::Panel, OAK);
        for y in [0.0f32, 0.7, 1.4, 2.1] {
            g.bevel(v3(x - 0.24, y, z - 1.0), v3(X, y + 0.05, z + 1.0), 0.008);
        }
        for e in [-1.0f32, 1.0] {
            g.bevel(v3(x - 0.24, 0.0, z + e - 0.03), v3(X, 2.15, z + e + 0.03), 0.006);
        }
        for (k, (y, dz, r)) in [(0.75f32, -0.55f32, 0.17f32), (0.75, 0.10, 0.11), (1.45, -0.15, 0.20), (1.45, 0.60, 0.09), (0.05, 0.35, 0.22)].into_iter().enumerate() {
            g.mat(Mat::Marble, shade([[0.62, 0.60, 0.54], [0.55, 0.30, 0.20], [0.40, 0.50, 0.54], [0.70, 0.66, 0.42], [0.46, 0.46, 0.46]][k], 1.0));
            g.at(v3(x - 0.02, y + r - 0.004, z + dz), |g| g.with(Affine3A::from_scale(Vec3::splat(r)), |g| ball(g, 18)));
        }
    });
    let ledger = v3(4.9, 0.0, -2.4);
    b.solid("moon ledger", Support::Rests, |g| {
        g.at(ledger, props::lectern);
    });
    let at = Vec3::new(ledger.x, 1.12, ledger.z);
    b.interact(Interact::new("moon-ledger", "Read the weights and measures", Verb::Read("moon-ledger"), at, 0.30, 2.3));
    let on = |x: f32, z: f32, rest: f32| (v3(x, 0.0, z), rest);
    let leash = (v3(PART + 0.7, 0.0, BACK + 0.6), v3(X - 0.6, 0.0, FRONT - 0.6));
    for (id, round, keen) in [
        ("desk-1", vec![(desks[0] + v3(0.0, 0.0, -0.15), 1e9)], 11.0),
        ("desk-2", vec![(desks[1] + v3(0.0, 0.0, -0.15), 1e9)], 11.0),
        ("aisle", vec![on(9.6, -4.6, 3.0), on(-4.6, -4.6, 3.0)], 12.0),
    ] {
        w.auditors.push(Auditor { id, area, round, ring: false, face: Vec3::Z, leash, keen, done: v3(8.2, 0.0, -5.4), body, head, dark });
    }
}

fn third_bell(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let at = WELL + Vec3::Y * (DEEP - 0.42);
    b.solid("well beams", Support::Fixed, |g| {
        g.mat(Mat::Wood, TIMBER);
        for s in [-1.0f32, 1.0] {
            g.bevel(v3(WELL.x + s * 0.72 - 0.07, at.y - 0.06, WELL.z - WELL_R - 0.02), v3(WELL.x + s * 0.72 + 0.07, at.y + 0.10, WELL.z + WELL_R + 0.02), 0.012);
        }
    });
    let mut g = Geo::default();
    stock(&mut g, 0.52, 0.14);
    g.at(v3(0.0, -0.12, 0.0), |g| bell(g, 0.42, bell::METAL));
    w.meshes.push(g.mesh);
    w.nodes.push(Node { name: "clearance bell", area, pose: Iso::new(at, Quat::IDENTITY), axis: Vec3::X, mesh: w.meshes.len() - 1, every: 0.0, note: 659.25, ring: "bell-3", when: "slats-open", ..Default::default() });
    let node = w.nodes.len() - 1;
    b.interact(Interact::new("slats-look", "Look between the slats", Verb::Listen(crate::words::SLATS), v3(WELL.x, TOP + 0.09, WELL.z), 0.80, 3.0).until("slats-open"));
    // Slats over the mouth of it, which answer to a note.
    let n = 6;
    for k in 0..n {
        let wide = 2.0 * WELL_R / n as f32;
        let mut g = Geo::default();
        g.mat(Mat::Panel, shade(OAK, 1.2));
        g.bevel(v3(-WELL_R + 0.012, -0.012, -wide * 0.5 - 0.012), v3(WELL_R - 0.012, 0.012, wide * 0.5 + 0.012), 0.005);
        g.mat(Mat::Gilt, shade(BRASS, 0.7));
        g.bar(v3(-WELL_R + 0.001, 0.0, 0.0), v3(WELL_R - 0.001, 0.0, 0.0), 0.016, 0.016, 7);
        const ID: [&str; 6] = ["slat-0", "slat-1", "slat-2", "slat-3", "slat-4", "slat-5"];
        let z = WELL.z - WELL_R + wide * (k as f32 + 0.5);
        part(w, ID[k], area, Iso::new(v3(WELL.x, TOP + 0.10 + 0.014 * (k % 2) as f32, z), Quat::IDENTITY), g.mesh, Motion::Turn { axis: Vec3::X, angle: 1.45 }, Drive::Flag("slats-open"), 1.1, if k == 2 { Noise::Wood } else { Noise::None });
    }
    // From up there, and not from the floor: a jump right under them comes to 3.9.
    w.tuned.push(Tuned { id: "slats", area, pos: WELL + Vec3::Y * 0.1, note: 659.25, flag: "slats-open", toggles: false, when: "", deaf: "", within: 3.5, faint: "Something shut answers from the ceiling, faintly. It would have to hear you from nearer than this." });
    b.interact(Interact::new("third-bell", "Ring the bell", Verb::Ring { node, note: 659.25 }, at - Vec3::Y * 0.50, 0.90, 3.0).after("slats-open").until("bell-3"));
    b.opening_up("over the lobby", Vec3::NEG_Y, &[v3(-9.2, TOP, -4.4), v3(-7.2, TOP, -5.3)]);
}
