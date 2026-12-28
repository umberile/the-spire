//! The Exchange itself: the floor where the city was sold, the vault with the
//! paper in it, and the shaft with the great bell.
//!
//! The front is z = 0 and the street is towards +z.

use super::bell::{self, bell, stock};
use super::street::{self, WALL};
use super::town::*;
use crate::geo::*;
use crate::level::*;
use crate::places::figures::ball;
use crate::places::gothic::{shade, Tint};
use crate::places::lodging::fittings::plate_at;
use crate::places::props::{self, BRASS};
use crate::places::vestibule::part;
use crate::rng::Rng;
use crate::watch::VOICE;
use crate::world::World;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const X: f32 = 9.0;
const BACK: f32 = -17.64;
const FRONT: f32 = -WALL;
pub const TOP: f32 = 12.0;
/// The bell shaft: its middle, half its width, its ceiling and its gallery.
pub const SHAFT: Vec3 = Vec3::new(0.0, TOP, -7.5);
const R: f32 = 2.5;
pub const ROOF: f32 = 38.4;
pub const GALLERY: f32 = 35.30;
const LEDGE: f32 = 1.80;
pub const UPDOOR: Hole = Hole { x: 0.0, w: 1.0, sill: 0.0, spring: 2.05, rise: 0.0 };
const VAULT: f32 = -14.0;
const VDOOR: Hole = Hole { x: 0.0, w: 2.2, sill: 0.0, spring: 1.35, rise: 1.0 };
const VX: f32 = 3.2;
const VTOP: f32 = 3.3;
const STONE: Tint = [0.60, 0.59, 0.52];

pub fn build(w: &mut World, (body, head, dark): (usize, usize, usize)) -> AreaBuilder {
    let area = 3;
    let mut b = AreaBuilder::new("exchange-hall", "The Exchange");
    b.a.env = Env { echo: 0.9, exposure: 1.9, ambient_up: v3(0.045, 0.075, 0.080), ambient_down: v3(0.020, 0.030, 0.030), motes: 0.9, ..Default::default() };
    b.a.probes = Some((v3(-X, 0.0, BACK), v3(X, TOP, FRONT), 2.0));
    let t = WALL * 0.5;
    let wins = [-3.9f32, -7.5, -11.1].map(|z| Hole { x: z, w: 1.7, sill: 3.6, spring: 7.6, rise: 1.0 });
    b.solid("walls", Support::Shell, |g| {
        g.mat(Mat::Ashlar, STONE);
        g.at(v3(0.0, 0.0, FRONT + t * 0.5), |g| g.front(-X - t, X + t, -t, TOP + t, t, &[Hole { sill: -0.04, ..street::HALL_DOOR }]));
        g.boxy(v3(-X - t, -t, BACK - t), v3(X + t, TOP + t, BACK));
        for s in [-1.0f32, 1.0] {
            // Windows on nothing but the sea.
            let q = Quat::from_rotation_y(-s * FRAC_PI_2);
            let holes = wins.map(|h| Hole { x: s * h.x, ..h });
            let (a, c) = (s * (BACK - t), s * (FRONT + t));
            g.place(v3(s * (X + t * 0.5), 0.0, 0.0), q, |g| g.front(a.min(c), a.max(c), -t, TOP + t, t, &holes));
            g.mat(Mat::Glow, [0.030, 0.062, 0.066]);
            for h in wins {
                g.boxy(v3((s * (X + t)).min(s * (X + t + 0.04)), h.sill - 0.1, h.x - h.w * 0.5 - 0.1), v3((s * (X + t)).max(s * (X + t + 0.04)), h.top() + 0.1, h.x + h.w * 0.5 + 0.1));
            }
            g.mat(Mat::Ashlar, STONE);
        }
        // The ceiling, with the shaft through it.
        g.mat(Mat::Plaster, [0.62, 0.62, 0.55]);
        let (z0, z1) = (SHAFT.z - R, SHAFT.z + R);
        g.boxy(v3(-X, TOP, BACK), v3(X, TOP + t, z0));
        g.boxy(v3(-X, TOP, z1), v3(X, TOP + t, FRONT));
        g.boxy(v3(-X, TOP, z0), v3(-R, TOP + t, z1));
        g.boxy(v3(R, TOP, z0), v3(X, TOP + t, z1));
        g.mat(Mat::Marble, [0.42, 0.44, 0.42]);
        g.boxy(v3(-X, -t, BACK), v3(X, 0.0, FRONT + t));
    });
    b.solid("window bars", Support::Fixed, |g| {
        g.mat(Mat::Iron, IRON);
        for s in [-1.0f32, 1.0] {
            for h in wins {
                let x = s * (X + 0.09);
                for k in 1..4 {
                    let z = h.x - h.w * 0.5 + h.w * k as f32 / 4.0;
                    g.bar(v3(x, h.sill - 0.01, z), v3(x, h.top() - 0.04, z), 0.018, 0.018, 6);
                }
                for k in 0..5 {
                    let y = h.sill + 0.8 * k as f32 + 0.6;
                    g.bar(v3(x, y, h.x - h.w * 0.5 - 0.01), v3(x, y, h.x + h.w * 0.5 + 0.01), 0.018, 0.018, 6);
                }
            }
        }
        g.mat(Mat::Carved, shade(STONE, 1.12));
        for s in [-1.0f32, 1.0] {
            for h in wins {
                g.place(v3(s * X, 0.0, h.x), Quat::from_rotation_y(-s * FRAC_PI_2), |g| {
                    g.arch_trim(Hole { x: 0.0, ..h }, 0.0, &trim_section(0.0, 0.22, 0.08), 16);
                    g.bevel(v3(-h.w * 0.5 - 0.3, h.sill - 0.2, -0.02), v3(h.w * 0.5 + 0.3, h.sill, 0.18), 0.02);
                });
            }
        }
    });
    for s in [-1.0f32, 1.0] {
        for h in wins {
            b.a.lights.push(Light { pos: v3(s * (X - 0.9), 6.2, h.x), color: v3(0.42, 0.78, 0.84) * 3.0, radius: 9.0, shadow: false, flicker: 0.0 });
        }
    }
    b.solid("columns", Support::Rests, |g| {
        g.mat(Mat::Carved, shade(STONE, 1.1));
        for x in [-5.7f32, 5.7] {
            for z in [-2.3f32, -5.6, -9.4, -12.7] {
                g.at(v3(x, 0.0, z), |g| {
                    g.bevel(v3(-0.56, 0.0, -0.56), v3(0.56, 0.28, 0.56), 0.03);
                    g.lathe(&[v2(0.52, 0.28), v2(0.55, 0.36), v2(0.47, 0.44), v2(0.46, 0.50), v2(0.50, 0.56), v2(0.43, 0.64), v2(0.41, 9.6), v2(0.45, 9.64), v2(0.45, 9.72), v2(0.42, 9.76), v2(0.62, 10.25), v2(0.62, 10.32)], 26);
                    g.bevel(v3(-0.66, 10.30, -0.66), v3(0.66, 10.50, 0.66), 0.03);
                });
            }
            g.bevel(v3(x - 0.45, 10.48, VAULT), v3(x + 0.45, TOP + 0.01, FRONT + 0.01), 0.03);
        }
        for z in [-2.3f32, -12.7] {
            g.bevel(v3(-5.3, 10.9, z - 0.35), v3(5.3, TOP + 0.01, z + 0.35), 0.03);
        }
        // Round the mouth of the shaft.
        for k in 0..4 {
            g.place(SHAFT, Quat::from_rotation_y(FRAC_PI_2 * k as f32), |g| g.bevel(v3(-R - 0.35, -0.30, R), v3(R, 0.02, R + 0.35), 0.04));
        }
    });
    let o = street::HALL_DOOR;
    b.portal("street", Iso::yaw(v3(o.x, 0.0, FRONT + t), PI), Hole { x: 0.0, ..o });
    b.door("hall-in");
    street::pair(w, area, Iso::new(v3(0.0, 0.0, FRONT + t + 0.05), Quat::IDENTITY), o, ["hall-in", "hall-in-2"], "hall-open", [0.13, 0.20, 0.17], -1.0);
    b.opening("in from the street", &[v3(0.0, 0.0, -0.8), v3(0.0, 0.0, -3.4)]);

    floor(w, &mut b, area);
    vault(w, &mut b, area);
    shaft(w, &mut b, area);
    let on = |x: f32, z: f32, rest: f32| (v3(x, 0.0, z), rest);
    // Up one side and down the other, past the vault, and never across the door:
    // whoever comes in has the length of the room to see it in.
    w.auditors.push(Auditor { id: "hall", area, round: vec![on(-3.9, -5.0, 2.5), on(-3.9, -12.2, 2.0), on(3.9, -12.2, 2.0), on(3.9, -5.0, 2.5)], ring: false, face: Vec3::Z, leash: (v3(-8.3, 0.0, VAULT + 0.8), v3(8.3, 0.0, FRONT - 0.9)), keen: 13.0, done: SHAFT.with_y(0.0), body, head, dark });
    b.a.zones.push(Zone { name: "hall hush", center: v3(0.0, 18.0, -9.0), half: v3(X, 24.0, 9.6), yaw: 0.0, sky: 1.0, echo: 0.9, fill: Vec3::ZERO, soft: 1.0, hush: 1.0 });
    b.a.zones.push(Zone { name: "vault", center: v3(0.0, VTOP * 0.5, (VAULT + BACK) * 0.5 - 0.15), half: v3(VX, VTOP * 0.5, (VAULT - BACK) * 0.5 - 0.15), yaw: 0.0, sky: 0.25, echo: 0.2, fill: Vec3::ZERO, soft: 0.4, hush: 0.0 });
    b.a.triggers.push(Trigger { id: "exchange-hall", center: v3(0.0, 1.5, -2.6), half: v3(6.0, 1.8, 1.6), text: "They kept the floor swept, right up to the day. You can still see where everybody stood.", checkpoint: true });
    b.a.spawn = Iso::new(v3(0.0, 0.0, -2.0), Quat::IDENTITY);
    b.a.floor = -20.0;
    b
}

fn floor(w: &mut World, b: &mut AreaBuilder, area: usize) {
    b.solid("the ring", Support::Rests, |g| {
        // A brass rail round the place where the dealing was done.
        g.mat(Mat::Gilt, shade(BRASS, 0.8));
        for q in 0..4 {
            let (a0, a1) = (FRAC_PI_2 * q as f32 + 0.32, FRAC_PI_2 * (q + 1) as f32 - 0.32);
            let arc = |y: f32| -> Vec<Vec3> { (0..=14).map(|k| { let a = a0 + (a1 - a0) * k as f32 / 14.0; SHAFT.with_y(y) + v3(a.sin(), 0.0, a.cos()) * 3.0 }).collect() };
            g.sweep(&ngon(8, 0.028, 0.0), &arc(0.98), Vec3::Y, false, true);
            g.sweep(&ngon(6, 0.014, 0.0), &arc(0.55), Vec3::Y, false, true);
            for k in 0..5 {
                let a = a0 + (a1 - a0) * k as f32 / 4.0;
                g.at(SHAFT.with_y(0.0) + v3(a.sin(), 0.0, a.cos()) * 3.0, |g| g.lathe(&[v2(0.0, 0.0), v2(0.10, 0.0), v2(0.09, 0.03), v2(0.03, 0.07), v2(0.022, 0.92), v2(0.045, 0.97), v2(0.045, 1.00), v2(0.0, 1.03)], 12));
            }
        }
    });
    b.solid("ring inlay", Support::Rests, |g| {
        let y = 0.003;
        let ring = |g: &mut Geo, r0: f32, r1: f32| {
            for k in 0..64 {
                let (a, c) = (TAU * k as f32 / 64.0, TAU * (k + 1) as f32 / 64.0);
                let p = |r: f32, a: f32| SHAFT.with_y(y) + v3(r * a.cos(), 0.0, r * a.sin());
                g.quad(p(r0, a), p(r0, c), p(r1, c), p(r1, a));
            }
        };
        g.mat(Mat::Marble, [0.10, 0.17, 0.16]);
        ring(g, 2.45, 2.80);
        ring(g, 1.10, 1.30);
        g.mat(Mat::Gilt, shade(BRASS, 0.6));
        for k in 0..16 {
            // A compass, for a harbour.
            let a = TAU * k as f32 / 16.0;
            let l = if k % 4 == 0 { 2.35 } else if k % 2 == 0 { 1.95 } else { 1.65 };
            let (d, e) = (v3(a.sin(), 0.0, a.cos()), v3(a.cos(), 0.0, -a.sin()));
            let c = SHAFT.with_y(y);
            g.tri(c + d * 1.32 - e * 0.10, c + d * l, c + d * 1.32 + e * 0.10);
        }
    });
    // Boards, with what things fetched on the last day.
    let boards: [(f32, &'static str); 2] = [
        (-3.35, "CLOSING PRICES\n\nFog, per bank ....... 8\nTides (spring) ..... 35\nTides (neap) ....... 12\nGulls, assorted ..... 0\nHarbour, one ...... 640\nLighthouse, w. light 210"),
        (3.35, "LAST LOT\n\nVoice, one city's,\ncomplete: bells, cries,\nshutters, rain on slates,\nchildren, and Sundays.\n\nSOLD"),
    ];
    for (x, text) in boards {
        b.solid(if x < 0.0 { "west board" } else { "east board" }, Support::Fixed, |g| {
            g.mat(Mat::Panel, [0.30, 0.20, 0.12]);
            g.bevel(v3(x - 1.75, 2.35, VAULT - 0.02), v3(x + 1.75, 5.75, VAULT + 0.07), 0.02);
            g.mat(Mat::Slate, [0.16, 0.18, 0.19]);
            g.boxy(v3(x - 1.63, 2.47, VAULT + 0.05), v3(x + 1.63, 5.63, VAULT + 0.080));
        });
        b.a.signs.push(Sign { text, pose: Iso::new(v3(x, 4.05, VAULT + 0.0812), Quat::IDENTITY), w: 3.1, h: 3.0, size: 0.27, ink: [3.6, 3.6, 3.4], ..Default::default() });
    }
    let d = v3(7.3, 0.0, -3.4);
    b.solid("quay's desk", Support::Rests, |g| g.place(d, Quat::from_rotation_y(-FRAC_PI_2), |g| {
        props::table(g, 1.6, 0.8, 0.80);
        g.at(v3(0.0, 0.80, 0.05), |g| props::papers(g, 0.21, 0.30, 5));
        g.mat(Mat::Slate, [0.08, 0.08, 0.10]);
        g.at(v3(0.42, 0.80, -0.18), |g| g.lathe(&[v2(0.0, 0.0), v2(0.055, 0.0), v2(0.05, 0.05), v2(0.025, 0.06), v2(0.028, 0.075), v2(0.0, 0.07)], 14));
        // A conch. He used to hold it to his ear.
        g.mat(Mat::Marble, [0.70, 0.52, 0.44]);
        for k in 0..16 {
            let t = k as f32 / 15.0;
            let a = t * 9.0;
            let r = 0.055 * (1.0 - t) + 0.006;
            g.at(v3(-0.48 + 0.13 * t + 0.03 * (1.0 - t) * a.cos(), 0.80 + r + 0.02 * (1.0 - t) * (1.0 + a.sin()), -0.10), |g| g.with(Affine3A::from_scale(Vec3::splat(r)), |g| ball(g, 9)));
        }
    }));
    b.interact(Interact::new("quay-letter", "Read the letter", Verb::Read("quay-letter"), d + v3(-0.05, 0.83, 0.0), 0.18, 2.3));
    for (k, (x, z)) in [(-7.4f32, -1.3f32), (7.4, -1.3), (-7.4, -13.0), (7.4, -13.0)].into_iter().enumerate() {
        let at = v3(x, 1.95, z);
        b.solid(&format!("standard lamp {k}"), Support::Rests, |g| g.at(v3(x, 0.0, z), |g| {
            g.mat(Mat::Gilt, shade(BRASS, 0.7));
            g.lathe(&[v2(0.0, 0.0), v2(0.19, 0.0), v2(0.18, 0.04), v2(0.05, 0.10), v2(0.028, 0.18), v2(0.024, 1.70), v2(0.05, 1.76), v2(0.052, 1.86), v2(0.02, 1.94), v2(0.0, 1.944)], 18);
        })).shadowless = true;
        const ID: [&str; 4] = ["hall-lamp-0", "hall-lamp-1", "hall-lamp-2", "hall-lamp-3"];
        w.wicks.push(WickDef { part: None, id: ID[k].into(), area, pos: at, body: None, fuel: Fuel::Lamp, lit: true, shadow: k >= 2, mesh: None });
    }
}

fn vault(w: &mut World, b: &mut AreaBuilder, area: usize) {
    b.solid("vault wall", Support::Rests, |g| {
        g.mat(Mat::Ashlar, STONE);
        g.at(v3(0.0, 0.0, VAULT - 0.15), |g| g.front(-X, X, -0.05, TOP, 0.30, &[Hole { sill: -0.04, ..VDOOR }]));
        // The room behind it, plated.
        g.mat(Mat::Iron, [0.30, 0.32, 0.31]);
        let z = VAULT - 0.30;
        for s in [-1.0f32, 1.0] {
            g.boxy(v3((s * VX).min(s * (VX + 0.2)), 0.0, BACK), v3((s * VX).max(s * (VX + 0.2)), VTOP, z));
        }
        g.boxy(v3(-VX - 0.2, VTOP, BACK), v3(VX + 0.2, VTOP + 0.2, z));
        g.boxy(v3(-VX, 0.0, BACK), v3(VX, VTOP, BACK + 0.08));
        for (a, c) in [(-VX, -VDOOR.w * 0.5 - 0.02), (VDOOR.w * 0.5 + 0.02, VX)] {
            g.boxy(v3(a, 0.0, z - 0.05), v3(c, VTOP, z + 0.001));
        }
        g.boxy(v3(-VDOOR.w * 0.5 - 0.02, VDOOR.top() + 0.02, z - 0.05), v3(VDOOR.w * 0.5 + 0.02, VTOP, z + 0.001));
        g.mat(Mat::Carved, shade(STONE, 1.2));
        g.arch_trim(VDOOR, VAULT, &trim_section(0.0, 0.30, 0.07), 24);
    });
    // The door: a plug of iron, hinged on the left, too thick to argue with.
    let mut g = Geo::default();
    let half = VDOOR.w * 0.5 - 0.012;
    let mut plain = Mesh::default();
    g.at(v3(half + 0.012, 0.0, 0.0), |g| {
        let plug = |g: &mut Geo, k: f32, z0: f32, z1: f32| {
            let r = half * k;
            let y = VDOOR.spring;
            let mut p = vec![v2(-r, 0.015 + (1.0 - k) * half), v2(r, 0.015 + (1.0 - k) * half)];
            p.extend((0..=20).map(|i| { let a = PI * i as f32 / 20.0; v2(r * a.cos(), y + r * a.sin()) }));
            cut(g, &p, z0, z1);
        };
        g.mat(Mat::Iron, [0.62, 0.64, 0.62]);
        plug(g, 1.0, -0.16, 0.0);
        g.mat(Mat::Iron, [0.50, 0.52, 0.51]);
        plug(g, 0.86, -0.02, 0.04);
        g.mat(Mat::Gilt, shade(BRASS, 0.75));
        for i in 0..18 {
            let a = PI * i as f32 / 17.0;
            g.at(v3(half * 0.93 * a.cos(), VDOOR.spring + half * 0.93 * a.sin(), 0.002), |g| g.with(Affine3A::from_scale(v3(0.028, 0.028, 0.016)), |g| ball(g, 7)));
        }
        // A wheel, and his face on the boss of it.
        for i in 0..6 {
            let a = PI * i as f32 / 3.0;
            g.bar(v3(0.0, VDOOR.spring, 0.12), v3(0.46 * a.cos(), VDOOR.spring + 0.46 * a.sin(), 0.12), 0.022, 0.018, 8);
        }
        let ring: Vec<Vec3> = (0..40).map(|i| { let a = TAU * i as f32 / 40.0; v3(0.46 * a.cos(), VDOOR.spring + 0.46 * a.sin(), 0.12) }).collect();
        g.sweep(&ngon(8, 0.028, 0.0), &ring, Vec3::Z, true, false);
        g.place(v3(0.0, VDOOR.spring, 0.03), Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, 0.0), v2(0.20, 0.0), v2(0.17, 0.05), v2(0.15, 0.13), v2(0.0, 0.15)], 26));
        // What there is to bump into has no face: forty thousand triangles of
        // it, tried at every step and glance, made the room stutter.
        plain = g.mesh.clone();
        g.place(v3(0.0, VDOOR.spring - 0.10, 0.17), Quat::IDENTITY, |g| g.with(Affine3A::from_scale(Vec3::splat(0.5)), |g| crate::places::emblem::emblem(g, 0.014)));
    });
    // It swings, so nothing on it may take its grain from the room.
    g.mesh.verts.iter_mut().for_each(|v| v.mat &= !FROM_SIDES);
    let k = part(w, "vault-door", area, Iso::new(v3(-VDOOR.w * 0.5, 0.0, VAULT + 0.02), Quat::IDENTITY), g.mesh, Motion::Turn { axis: Vec3::Y, angle: -1.75 }, Drive::Flag("vault-open"), 0.16, Noise::Iron);
    w.meshes.push(plain);
    w.parts[k].hull = Some(w.meshes.len() - 1);
    let l = v3(0.0, 3.25, VAULT + 1.15);
    b.solid("door lamp", Support::Fixed, |g| {
        g.mat(Mat::Gilt, shade(BRASS, 0.7));
        let p: Vec<Vec3> = (0..=10).map(|i| { let a = PI * i as f32 / 10.0; v3(0.0, l.y - 0.06 - 0.16 * a.sin(), VAULT + 1.15 * (i as f32 / 10.0)) }).collect();
        g.sweep(&ngon(8, 0.014, 0.0), &p, Vec3::X, false, true);
        g.place(v3(0.0, l.y - 0.06, VAULT), Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, 0.0), v2(0.075, 0.0), v2(0.06, 0.025), v2(0.0, 0.03)], 16));
        g.at(l, |g| g.lathe(&[v2(0.0, -0.08), v2(0.030, -0.075), v2(0.042, -0.04), v2(0.030, -0.012), v2(0.0, -0.005)], 14));
    }).shadowless = true;
    w.wicks.push(WickDef { part: None, id: "vault-door-lamp".into(), area, pos: l, body: None, fuel: Fuel::Lamp, lit: true, shadow: false, mesh: None });
    // One bolt to a bell.
    b.solid("bolt keeps", Support::Fixed, |g| {
        for k in 0..3 {
            let y = 0.52 + 0.62 * k as f32;
            g.mat(Mat::Iron, IRON);
            for x in [1.52f32, 2.62] {
                g.bevel(v3(x - 0.06, y - 0.12, VAULT - 0.01), v3(x + 0.06, y - 0.062, VAULT + 0.24), 0.008);
                g.bevel(v3(x - 0.06, y + 0.062, VAULT - 0.01), v3(x + 0.06, y + 0.12, VAULT + 0.24), 0.008);
                g.bevel(v3(x - 0.06, y - 0.12, VAULT + 0.185), v3(x + 0.06, y + 0.12, VAULT + 0.24), 0.008);
            }
        }
    });
    for (k, (id, flag, text)) in [("bolt-1", "bell-1", "MARKET"), ("bolt-2", "bell-2", "TIDE"), ("bolt-3", "bell-3", "CLEARANCE")].into_iter().enumerate() {
        let y = 0.52 + 0.62 * k as f32;
        let mut g = Geo::default();
        g.mat(Mat::Iron, [0.46, 0.48, 0.47]);
        g.bar(v3(-0.95, 0.0, 0.0), v3(0.95, 0.0, 0.0), 0.052, 0.052, 14);
        g.mat(Mat::Gilt, shade(BRASS, 0.8));
        g.at(v3(0.55, 0.0, 0.0), |g| g.place(Vec3::ZERO, Quat::from_rotation_z(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.03), v2(0.057, -0.03), v2(0.057, 0.03), v2(0.0, 0.03)], 14)));
        part(w, id, area, Iso::new(v3(1.55, y, VAULT + 0.120), Quat::IDENTITY), g.mesh, Motion::Slide(v3(0.92, 0.0, 0.0)), Drive::Flag(flag), 0.5, Noise::Iron);
        b.solid(&format!("bolt label {k}"), Support::Fixed, |g| {
            g.mat(Mat::Gilt, shade(BRASS, 0.6));
            g.bevel(v3(2.80, y - 0.07, VAULT - 0.01), v3(3.62, y + 0.07, VAULT + 0.015), 0.004);
        });
        b.a.signs.push(Sign { text, pose: Iso::new(v3(3.21, y, VAULT + 0.0162), Quat::IDENTITY), w: 0.78, h: 0.12, size: 0.085, ink: [0.06, 0.05, 0.04], ..Default::default() });
    }
    w.rules.push(Rule { flag: "vault-ready", when: vec![When::Flag("bell-1"), When::Flag("bell-2"), When::Flag("bell-3")], text: "", keeps: true });
    w.rules.push(Rule { flag: "vault-open", when: vec![When::Since("vault-ready", 3.0)], text: "Three bells, and three bolts drawn. Somewhere at the far end of the street a very thick door has started to open.", keeps: true });
    b.interact(Interact::new("vault-try", "Try the vault", Verb::Listen(crate::words::VAULT_SHUT), v3(0.0, VDOOR.spring, VAULT + 0.16), 0.55, 2.4).until("vault-ready"));
    b.opening("into the vault", &[v3(0.0, 0.0, VAULT + 2.2), v3(0.0, 0.0, VAULT - 1.3)]);

    // What he bought, bottled.
    let mut jar = Geo::default();
    jar.mat(Mat::Wax, [0.24, 0.36, 0.34]);
    jar.lathe(&[v2(0.0, 0.0), v2(0.062, 0.0), v2(0.068, 0.02), v2(0.068, 0.16), v2(0.030, 0.205), v2(0.030, 0.235), v2(0.0, 0.235)], 12);
    jar.mat(Mat::Bark, [0.44, 0.33, 0.20]);
    jar.lathe(&[v2(0.024, 0.234), v2(0.027, 0.27), v2(0.0, 0.272)], 9);
    jar.mat(Mat::Paper, [0.72, 0.67, 0.54]);
    jar.lathe(&[v2(0.0690, 0.05), v2(0.0690, 0.12)], 12);
    b.solid("jars", Support::Rests, |g| {
        let mut r = Rng::new(610);
        for s in [-1.0f32, 1.0] {
            g.mat(Mat::Panel, [0.26, 0.18, 0.11]);
            let (z0, z1) = (BACK + 0.10, VAULT - 0.45);
            for k in 0..6 {
                let y = 0.10 + 0.48 * k as f32;
                g.bevel(v3((s * (VX - 0.42)).min(s * VX), y, z0), v3((s * (VX - 0.42)).max(s * VX), y + 0.035, z1), 0.005);
            }
            for z in [z0 + 0.02, (z0 + z1) * 0.5, z1 - 0.02] {
                g.boxy(v3((s * (VX - 0.42)).min(s * VX), 0.0, z - 0.018), v3((s * (VX - 0.42)).max(s * VX), 2.54, z + 0.018));
            }
            for k in 0..5 {
                for i in 0..17 {
                    for d in 0..2 {
                        if r.chance(0.10) {
                            continue;
                        }
                        let z = z0 + 0.13 + 0.170 * i as f32;
                        if (z - (z0 + z1) * 0.5).abs() < 0.10 || z > z1 - 0.10 {
                            continue;
                        }
                        g.place(v3(s * (VX - 0.32 + 0.20 * d as f32), 0.1345 + 0.48 * k as f32, z), Quat::from_rotation_y(r.f() * 6.0), |g| g.add(&jar.mesh));
                    }
                }
            }
        }
    });
    let one = v3(-VX + 0.21, 1.21, VAULT - 0.95);
    b.interact(Interact::new("jars", "Read the labels", Verb::Read("jar-labels"), one, 0.34, 2.2));
    let desk = Iso::yaw(v3(0.0, 0.0, BACK + 1.0), 0.0);
    let tip = Quat::from_rotation_x(props::LECTERN_TIP);
    let at = |v: Vec3| desk.point(props::LECTERN_TOP + tip * v);
    b.solid("vault lectern", Support::Rests, |g| g.place(desk.p, desk.q, props::lectern));
    b.solid("charter", Support::Rests, |g| g.place(at(v3(0.0, 0.0, 0.0)), desk.q * tip, |g| {
        g.mat(Mat::Paper, [0.80, 0.74, 0.58]);
        g.bevel(v3(-0.30, 0.0, -0.25), v3(0.30, 0.008, 0.25), 0.003);
        g.mat(Mat::Ash, [0.10, 0.08, 0.06]);
        for k in 0..13 {
            let z = -0.19 + 0.026 * k as f32;
            g.boxy(v3(-0.25, 0.0078, z), v3(0.25 - 0.06 * ((k * 5 % 4) as f32) * 0.5, 0.0088, z + 0.006));
        }
        g.mat(Mat::Wax, [0.34, 0.03, 0.03]);
        g.at(v3(0.20, 0.008, 0.20), |g| g.lathe(&[v2(0.0, 0.0), v2(0.042, 0.0), v2(0.046, 0.008), v2(0.034, 0.013), v2(0.030, 0.009), v2(0.0, 0.010)], 18));
        g.at(v3(-0.18, 0.008, 0.21), |g| g.lathe(&[v2(0.0, 0.0), v2(0.026, 0.0), v2(0.028, 0.006), v2(0.0, 0.009)], 14));
    }));
    b.interact(Interact::new("charter", "Read the Charter of Sale", Verb::Read("charter"), at(v3(0.0, 0.03, 0.0)), 0.34, 2.4));
    let lamp = v3(0.0, 2.45, BACK + 1.7);
    b.solid("vault lamp", Support::Hangs, |g| {
        g.mat(Mat::Gilt, shade(BRASS, 0.8));
        super::people::hanger(g, v3(lamp.x, VTOP, lamp.z), lamp + Vec3::Y * 0.24);
        g.at(lamp, |g| {
            g.lathe(&[v2(0.0, -0.10), v2(0.034, -0.10), v2(0.046, -0.06), v2(0.034, -0.015), v2(0.020, -0.005), v2(0.0, -0.005)], 14);
            g.lathe(&[v2(0.062, 0.20), v2(0.030, 0.24), v2(0.0, 0.245)], 14);
            g.lathe(&[v2(0.0, 0.205), v2(0.062, 0.20)], 14);
            for s in [-1.0f32, 1.0] {
                g.bar(v3(s * 0.044, -0.06, 0.0), v3(s * 0.058, 0.205, 0.0), 0.0035, 0.0035, 5);
            }
        });
    }).shadowless = true;
    w.wicks.push(WickDef { part: None, id: "vault-lamp".into(), area, pos: lamp, body: None, fuel: Fuel::Lamp, lit: true, shadow: true, mesh: None });
    w.rules.push(Rule { flag: "charter-read", when: vec![When::Read("charter")], text: "", keeps: true });
    w.rules.push(Rule { flag: VOICE, when: vec![When::Since("charter-read", 2.2)], text: "Three times in a day. You did that, coming in. And now nobody at all is ringing the great bell, and it is ringing.", keeps: true });
}

fn shaft(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let c = SHAFT;
    let t = 0.18f32;
    let door = Hole { sill: GALLERY, spring: GALLERY + UPDOOR.spring, ..UPDOOR };
    b.solid("bell shaft", Support::Shell, |g| {
        for k in 0..4 {
            let q = Quat::from_rotation_y(FRAC_PI_2 * k as f32);
            g.mat(Mat::Ashlar, STONE);
            // Each faces the middle. The first is the back.
            g.place(c.with_y(0.0) + q * v3(0.0, 0.0, -R - t * 0.5), q, |g| {
                let hole = [door];
                g.front(-R - t, R + t, TOP + 0.18, ROOF + t, t, if k == 0 { &hole } else { &[] });
                g.mat(Mat::Carved, shade(STONE, 1.1));
                for y in [16.0f32, 21.8, 28.6, 33.6] {
                    g.bevel(v3(-R, y, t * 0.5 - 0.02), v3(R, y + 0.18, t * 0.5 + 0.12), 0.02);
                }
                // Louvres, which the sea shows through.
                let o = Hole { x: 0.0, w: 2.4, sill: 23.2, spring: 26.2, rise: 1.0 };
                g.arch_trim(o, t * 0.5, &trim_section(0.0, 0.20, 0.10), 18);
                g.mat(Mat::Glow, [0.030, 0.062, 0.066]);
                let mut p = vec![v2(-1.2, o.sill), v2(1.2, o.sill)];
                p.extend((0..=16).map(|i| { let a = PI * i as f32 / 16.0; v2(1.2 * a.cos(), o.spring + 1.2 * a.sin()) }));
                cut(g, &p, t * 0.5 - 0.01, t * 0.5 + 0.006);
                g.mat(Mat::Slate, [0.32, 0.37, 0.38]);
                for i in 0..13 {
                    let y = o.sill + 0.16 + 0.31 * i as f32;
                    let half = if y < o.spring { 1.2 } else { (1.44 - (y - o.spring).powi(2)).max(0.0).sqrt() };
                    if half > 0.15 {
                        g.place(v3(0.0, y, t * 0.5 + 0.06), Quat::from_rotation_x(0.75), |g| g.boxy(v3(-half, -0.012, -0.075), v3(half, 0.012, 0.075)));
                    }
                }
            });
        }
        g.mat(Mat::Ashlar, STONE);
        g.boxy(v3(-R, ROOF, c.z - R), v3(R, ROOF + t, c.z + R));
    });
    for y in [25.0f32, 34.0] {
        b.a.lights.push(Light { pos: v3(0.0, y, c.z + if y > 30.0 { 0.0 } else { 1.7 }), color: v3(0.42, 0.78, 0.84) * 2.2, radius: 9.0, shadow: false, flicker: 0.0 });
    }
    b.solid("gallery", Support::Fixed, |g| {
        let z = c.z - R;
        g.mat(Mat::Wood, [0.42, 0.35, 0.27]);
        for k in 0..6 {
            let a = z + LEDGE * k as f32 / 6.0;
            g.bevel(v3(-R, GALLERY - 0.07, a + 0.002), v3(R, GALLERY, a + LEDGE / 6.0 - 0.002), 0.006);
        }
        g.mat(Mat::Wood, TIMBER);
        for x in [-2.2f32, -0.8, 0.8, 2.2] {
            g.bevel(v3(x - 0.07, GALLERY - 0.24, z - 0.02), v3(x + 0.07, GALLERY - 0.068, z + LEDGE), 0.01);
        }
        for k in 0..=5 {
            let x = -R + 0.05 + (2.0 * R - 0.10) * k as f32 / 5.0;
            g.bevel(v3(x - 0.04, GALLERY - 0.02, z + LEDGE - 0.10), v3(x + 0.04, GALLERY + 0.98, z + LEDGE - 0.02), 0.008);
        }
        for y in [0.50f32, 0.98] {
            g.bevel(v3(-R - 0.01, GALLERY + y - 0.035, z + LEDGE - 0.105), v3(R + 0.01, GALLERY + y + 0.035, z + LEDGE - 0.015), 0.01);
        }
    });
    let back = Iso::new(v3(0.0, GALLERY, c.z - R - t), Quat::IDENTITY);
    b.portal("belfry door", back, UPDOOR);
    b.opening("out of the belfry", &[v3(0.0, GALLERY, c.z - R + 0.7), v3(0.0, GALLERY, c.z - R - 0.1)]);
    // The bell.
    let at = v3(0.0, 27.0, c.z);
    b.solid("bell frame", Support::Fixed, |g| {
        g.mat(Mat::Wood, TIMBER);
        for s in [-1.0f32, 1.0] {
            g.bevel(v3(s * 1.55 - 0.14, at.y - 0.12, c.z - R - 0.02), v3(s * 1.55 + 0.14, at.y + 0.12, c.z + R + 0.02), 0.02);
        }
    });
    let mut g = Geo::default();
    stock(&mut g, 1.40, 0.30);
    g.at(v3(0.0, -0.28, 0.0), |g| bell(g, 1.18, shade(bell::METAL, 0.9)));
    w.meshes.push(g.mesh);
    let mesh = w.meshes.len() - 1;
    w.nodes.push(Node { name: "great bell", area, pose: Iso::new(at, Quat::IDENTITY), axis: Vec3::X, mesh, every: 0.0, note: 98.0, ring: "", when: "", ..Default::default() });
    w.great.push(w.nodes.len() - 1);
    // Something plain to bump into, on the way up.
    b.solid("great bell, felt", Support::Fixed, |g| g.at(at - Vec3::Y * 0.28, |g| {
        g.mat(Mat::Gilt, bell::METAL);
        g.lathe(&[v2(0.0, -1.79), v2(1.18, -1.79), v2(0.90, -1.20), v2(0.70, -0.50), v2(0.45, -0.10), v2(0.0, 0.0)], 16);
        g.boxy(v3(-1.43, 0.0, -0.15), v3(1.43, 0.42, 0.15));
    })).unseen = true;
    // The same bell as the street sees it.
    let out = street::hall_front();
    w.nodes.push(Node { name: "great bell from below", area: 0, pose: Iso::new(out.point(at + Vec3::Y * street::HALL_UP), out.q), axis: Vec3::X, mesh, every: 0.0, note: 98.0, ring: "", when: "", ..Default::default() });
    w.great.push(w.nodes.len() - 1);
    // A grille across the foot of the shaft: two leaves that lift.
    for s in [-1.0f32, 1.0] {
        let mut g = Geo::default();
        g.mat(Mat::Iron, IRON);
        let x = |k: f32| -s * k;
        for k in 0..=7 {
            let a = x(0.03 + (R - 0.05) * k as f32 / 7.0);
            g.boxy(v3(a - 0.018, -0.025, -R + 0.02), v3(a + 0.018, 0.025, R - 0.02));
        }
        for k in 0..=14 {
            let z = -R + 0.04 + (2.0 * R - 0.08) * k as f32 / 14.0;
            g.boxy(v3(x(0.01).min(x(R - 0.01)), -0.014, z - 0.014), v3(x(0.01).max(x(R - 0.01)), 0.014, z + 0.014));
        }
        part(w, if s < 0.0 { "belfry-grille" } else { "belfry-grille-2" }, area, Iso::new(v3(s * R, TOP + 0.10, c.z), Quat::IDENTITY), g.mesh, Motion::Turn { axis: Vec3::Z, angle: -s * 1.52 }, Drive::Flag("belfry-open"), 0.35, Noise::Iron);
    }
    w.rules.push(Rule { flag: "belfry-open", when: vec![When::Since(VOICE, 9.0)], text: "Over the ring, the grille lifts itself out of the way of the noise. There is a plate, right at the top. He must have liked the view.", keeps: true });
    plate_at(w, b, area, "belfry plate", Iso::new(v3(0.0, ROOF, c.z + 1.55), Quat::from_rotation_x(FRAC_PI_2)), 0.62);
}
