//! Milestone 4, first part: the Ascension Chamber. Three fires, three stones
//! and one voice, and in the middle of it the car.
//!
//! The chamber, the shaft, the place with the stars in it and the landing are
//! one tall column in one set of coordinates, cut across by doorways that lie
//! flat. Each has its own copy of the car, and all the copies move as one.

use super::gothic::{self, facing, shade, Tint};
use super::library::GREAT_DOOR;
use super::stacks::{self, OAK};
use super::{ascent, figures, landing, props};
use crate::geo::*;
use crate::level::*;
use crate::rng::Rng;
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The middle of the room, and of everything above it.
pub const C: Vec3 = Vec3::new(0.0, 0.0, -12.0);
/// Half the width of the shaft.
pub const SH: f32 = 2.2;
/// Heights at which one place ends and the next begins.
pub const NECK: f32 = 16.0;
pub const VOID: f32 = 192.0;
pub const HATCH: f32 = 262.0;
pub const TOP: f32 = 340.0;
/// Seconds from the bottom to the top.
pub const RIDE: f32 = 70.0;
/// Where the guide rails stand.
pub const RAIL: f32 = 2.03;
/// How far the car's floor stands above whatever it has stopped at.
pub const DECK: f32 = 0.12;

const SIDES: usize = 12;
/// From the middle to a wall, and to where the walls end.
const A: f32 = 11.0;
const HIGH: f32 = 10.4;
const HALF: f32 = 3.3;
/// The ring gear.
const GEAR_Y: f32 = 5.95;
const GEAR_R: f32 = 9.95;

pub const STONE: Tint = [0.80, 0.78, 0.74];
const BRONZE: Tint = [0.62, 0.45, 0.30];
const BLACK: Tint = [0.24, 0.225, 0.215];

const NICHE: Hole = Hole { x: 0.0, w: 4.0, sill: 0.0, spring: 2.3, rise: 0.95 };
const CELL: Hole = Hole { x: 0.0, w: 2.0, sill: 0.45, spring: 2.4, rise: 1.0 };
const LEDGE: Hole = Hole { x: 0.0, w: 2.2, sill: 2.4, spring: 3.7, rise: 0.95 };
const LIGHT: Hole = Hole { x: 0.0, w: 1.6, sill: 7.1, spring: 8.85, rise: 1.0 };

/// Side `k` of twelve, counted from the door towards +x. Out through the wall
/// is +z.
fn side(k: usize) -> Iso {
    Iso::new(C, Quat::from_rotation_y(TAU * k as f32 / SIDES as f32))
}
/// A point on the floor of a side, this far from the middle, facing in.
fn inward(k: f32, r: f32, y: f32) -> Iso {
    let q = Quat::from_rotation_y(TAU * k / SIDES as f32);
    Iso::new(C + q * v3(0.0, y, r), q * Quat::from_rotation_y(PI))
}

/// The three plates, and where the three stones begin.
pub const PLATE_IDS: [&str; 3] = ["steady-1", "steady-2", "steady-3"];
pub const STONE_IDS: [&str; 3] = ["stone-1", "stone-2", "stone-3"];
pub fn plate_at(i: usize) -> Vec3 {
    [inward(1.0, 7.3, 0.0).p, inward(4.0, A + 0.52, LEDGE.sill).p, inward(11.0, 7.3, 0.0).p][i]
}
pub fn stone_at(i: usize) -> Vec3 {
    [inward(1.45, 9.4, 0.0).p, inward(4.9, 8.6, 0.0).p, inward(10.0, A + 0.52, LEDGE.sill).p][i]
}
/// The three fires: by its wheel, behind bars, and up out of reach.
pub const FIRE_IDS: [&str; 3] = ["engine-fire-1", "engine-fire-2", "engine-fire-3"];

fn shell(b: &mut AreaBuilder) {
    b.solid("chamber shell", Support::Shell, |g| {
        g.split = 4.0;
        g.mat(Mat::Slate, [0.26, 0.255, 0.26]);
        g.boxy(v3(-13.6, -0.6, -25.6), v3(13.6, -0.010, 0.0));
        // The threshold, level with the sill and cut to fit round the paving.
        g.mat(Mat::Carved, shade(STONE, 0.62));
        let (w, r) = (GREAT_DOOR.w * 0.5, 11.47);
        let mut edge: Vec<Vec2> = (0..=12).map(|i| { let x = w * (1.0 - i as f32 / 6.0); v2(x, -C.z - (r * r - x * x).sqrt()) }).collect();
        edge.extend([v2(-w, 0.0), v2(w, 0.0)]);
        g.prism(&edge, -0.6, 0.0);
        g.mat(Mat::Ashlar, STONE);
        for k in 0..SIDES {
            let s = side(k);
            g.place(s.p, s.q, |g| g.at(v3(0.0, 0.0, A + 0.5), |g| {
                let low: &[Hole] = match k {
                    0 => &[GREAT_DOOR],
                    3 | 6 | 9 => &[NICHE],
                    2 => &[CELL],
                    4 | 10 => &[LEDGE],
                    _ => &[],
                };
                g.wall(-HALF, HALF, 0.0, 5.6, 1.0, low);
                let high: &[Hole] = if matches!(k, 2..=4 | 8..=10) { &[LIGHT] } else { &[] };
                g.wall(-HALF, HALF, 5.6, HIGH, 1.0, high);
                if k != 0 {
                    // What closes the niches off behind.
                    g.mat(Mat::Ashlar, shade(STONE, 0.75));
                    g.boxy(v3(-HALF - 0.1, -0.1, 0.5), v3(HALF + 0.1, 5.6, 0.8));
                    g.mat(Mat::Ashlar, STONE);
                }
            }));
        }
        g.split = 1e9;
        // The dome, drawn from the top down so that it faces in.
        g.mat(Mat::Bronze, [0.40, 0.345, 0.29]);
        let p: Vec<Vec2> = (0..=16).rev().map(|i| { let a = FRAC_PI_2 * i as f32 / 16.0; dome(a) }).collect();
        g.at(C, |g| g.lathe(&p, 72));
        // The stone ring at the head of it, with a square way through.
        g.mat(Mat::Ashlar, shade(STONE, 0.9));
        let o = 5.0;
        for (lo, hi) in [(v2(-o, -o), v2(o, -SH)), (v2(-o, SH), v2(o, o)), (v2(-o, -SH), v2(-SH, SH)), (v2(SH, -SH), v2(o, SH))] {
            g.boxy(C + v3(lo.x, NECK - 0.95, lo.y), C + v3(hi.x, NECK, hi.y));
        }
    });
    b.solid("chamber paving", Support::Rests, |g| g.at(C, |g| {
        let mut r = Rng::new(3307);
        let rings = [2.62f32, 3.5, 4.55, 5.75, 7.1, 8.6, 10.2, 11.45];
        for (i, w) in rings.windows(2).enumerate() {
            let n = 20 + 6 * i;
            for k in 0..n {
                let (a, c) = (TAU * k as f32 / n as f32 + 0.004, TAU * (k + 1) as f32 / n as f32 - 0.004);
                let tint = if i % 3 == 1 { [0.50, 0.40, 0.33] } else { [0.60, 0.585, 0.56] };
                g.mat(Mat::Marble, shade(tint, r.range(0.72, 1.12)));
                let q = |r: f32, a: f32| v3(a.sin() * r, 0.0, a.cos() * r);
                g.quad(q(w[1] - 0.008, a), q(w[1] - 0.008, c), q(w[0] + 0.008, c), q(w[0] + 0.008, a));
            }
        }
        for (i, r) in rings[1..7].iter().enumerate() {
            if i % 2 == 0 {
                g.mat(Mat::Gilt, shade(props::BRASS, 0.75));
                g.lathe(&[v2(r + 0.024, -0.01), v2(r + 0.020, 0.0035), v2(r - 0.020, 0.0035), v2(r - 0.024, -0.01)], 96);
            }
        }
    }));
    b.solid("chamber ribs", Support::Fixed, |g| {
        let trim = shade(STONE, 1.12);
        for k in 0..SIDES {
            // Shafts in the corners, and a rib from each to the ring.
            let at = inward(k as f32 + 0.5, A / (PI / SIDES as f32).cos() - 0.03, 0.0);
            g.place(at.p, at.q, |g| gothic::respond(g, 0.55, HIGH, 0.15, trim));
            g.place(at.p, at.q, |g| {
                g.mat(Mat::Carved, trim);
                g.bevel(v3(-0.62, 0.0, -0.3), v3(0.62, 0.40, 0.52), 0.03);
                g.bevel(v3(-0.55, 0.40, -0.3), v3(0.55, 0.56, 0.45), 0.05);
            });
            let q = Quat::from_rotation_y(TAU * (k as f32 + 0.5) / SIDES as f32);
            let d = q * Vec3::Z;
            let path: Vec<Vec3> = (0..=14).map(|i| { let p = dome(FRAC_PI_2 * (0.02 + 0.93 * i as f32 / 14.0)); C + d * p.x + Vec3::Y * p.y }).collect();
            g.mat(Mat::Gilt, shade(props::BRASS, 0.62));
            g.sweep(&gothic::rib_section(0.30, 0.30), &path, q * Vec3::X, false, true);
        }
        g.at(C, |g| {
            g.mat(Mat::Carved, trim);
            let e = A - 0.02;
            // From the top down, so that it faces in.
            g.lathe(&[v2(e + 1.3, HIGH + 0.14), v2(e + 0.5, HIGH + 0.14), v2(e + 0.10, HIGH + 0.10), v2(e + 0.02, HIGH), v2(e + 0.10, HIGH - 0.12), v2(e + 0.36, HIGH - 0.22), v2(e + 0.42, HIGH - 0.35), v2(e + 1.3, HIGH - 0.35)], 96);
            // Hoops round the dome.
            g.mat(Mat::Gilt, shade(props::BRASS, 0.55));
            for a in [0.42f32, 0.80, 1.12] {
                let p = dome(a);
                let sec: Vec<Vec2> = (0..=8).map(|i| { let t = PI * 2.0 * i as f32 / 8.0; v2(p.x - 0.02 + t.cos() * 0.085, p.y - 0.03 + t.sin() * 0.085) }).collect();
                g.lathe(&sec, 72);
            }
        });
        for k in 0..SIDES {
            let s = side(k);
            g.place(s.p, s.q * Quat::from_rotation_y(PI), |g| g.at(v3(0.0, 0.0, -A), |g| {
                g.mat(Mat::Carved, trim);
                match k {
                    0 => gothic::archivolt(g, GREAT_DOOR, 0.0, 0.46, 0.22, 26),
                    3 | 6 | 9 => gothic::archivolt(g, NICHE, 0.0, 0.42, 0.20, 26),
                    2 => gothic::archivolt(g, CELL, 0.0, 0.30, 0.15, 20),
                    4 | 10 => {
                        gothic::archivolt(g, LEDGE, 0.0, 0.32, 0.16, 20);
                        g.bevel(v3(-1.55, LEDGE.sill - 0.22, -0.1), v3(1.55, LEDGE.sill + 0.004, 0.22), 0.05);
                        for x in [-1.1f32, 1.1] {
                            g.bevel(v3(x - 0.14, LEDGE.sill - 0.62, -0.1), v3(x + 0.14, LEDGE.sill - 0.20, 0.16), 0.05);
                        }
                    }
                    _ => {
                        // Two blind lancets.
                        for x in [-1.02f32, 1.02] {
                            let o = Hole { x, w: 1.5, sill: 0.62, spring: 2.7, rise: 1.15 };
                            g.mat(Mat::Carved, trim);
                            gothic::archivolt(g, o, 0.0, 0.17, 0.12, 18);
                        }
                        g.bevel(v3(-2.1, 0.44, -0.1), v3(2.1, 0.624, 0.12), 0.03);
                    }
                }
                if matches!(k, 2..=4 | 8..=10) {
                    g.mat(Mat::Carved, trim);
                    gothic::archivolt(g, LIGHT, 0.0, 0.24, 0.12, 20);
                    g.at(v3(0.0, 0.0, -0.5), |g| gothic::tracery(g, LIGHT, 2, 0.09, 0.18, trim));
                    g.mat(Mat::Carved, trim);
                    g.bevel(v3(-1.05, LIGHT.sill - 0.16, -0.1), v3(1.05, LIGHT.sill + 0.004, 0.14), 0.03);
                }
            }));
        }
    });
    b.solid("chamber glass", Support::Fixed, |g| {
        for k in [2usize, 3, 4, 8, 9, 10] {
            let s = side(k);
            let p = Pane { pose: Iso::new(s.point(v3(0.0, 0.0, A + 0.55)), s.q * Quat::from_rotation_y(PI)), half: v2(1.0, 2.0) };
            gothic::glaze(g, &p, &[(Vec2::ZERO, LIGHT)]);
        }
    });
}

/// The dome's outline: how far out and how high, from its foot (0) to its head.
fn dome(a: f32) -> Vec2 {
    v2(2.9 + 8.85 * a.cos(), HIGH - 0.25 + 5.45 * a.sin())
}

/// A ring with its teeth on the inside, lying flat, `r` to their tips.
fn ring_gear(r: f32, teeth: usize, w: f32, t: f32) -> Mesh {
    let mut g = Geo::default();
    g.mat(Mat::Bronze, BRONZE);
    let (root, out) = (r + 0.20, r + 0.20 + w);
    g.lathe(&[v2(root, -t), v2(out, -t), v2(out, t), v2(root, t), v2(root, -t)], teeth);
    for i in 0..teeth {
        g.turn(TAU * i as f32 / teeth as f32, |g| {
            let (a, b) = (0.125, 0.062);
            g.prism(&[v2(-a, -root - 0.02), v2(a, -root - 0.02), v2(b, -r), v2(-b, -r)], -t * 0.92, t * 0.92);
        });
    }
    g.mat(Mat::Gilt, shade(props::BRASS, 0.8));
    for i in 0..24 {
        let a = TAU * i as f32 / 24.0;
        let m = (root + out) * 0.5;
        g.at(v3(a.sin() * m, t, a.cos() * m), |g| g.lathe(&[v2(0.075, -0.01), v2(0.07, 0.025), v2(0.0, 0.035)], 10));
        g.at(v3(a.sin() * m, -t, a.cos() * m), |g| g.lathe(&[v2(0.0, -0.035), v2(0.07, -0.025), v2(0.075, 0.01)], 10));
    }
    g.mesh
}

/// A flywheel with a heavy rim, facing +z.
fn flywheel(r: f32) -> Mesh {
    let mut g = Geo::default();
    g.with(Affine3A::from_rotation_x(FRAC_PI_2), |g| {
        g.mat(Mat::Iron, [0.30, 0.285, 0.28]);
        g.lathe(&[v2(r * 0.82, -0.16), v2(r * 0.98, -0.16), v2(r, -0.12), v2(r, 0.12), v2(r * 0.98, 0.16), v2(r * 0.82, 0.16), v2(r * 0.80, 0.10), v2(r * 0.80, -0.10), v2(r * 0.82, -0.16)], 64);
        g.mat(Mat::Gilt, shade(props::BRASS, 0.9));
        g.lathe(&[v2(r * 0.93, 0.158), v2(r * 0.925, 0.172), v2(r * 0.875, 0.172), v2(r * 0.87, 0.158)], 64);
        g.mat(Mat::Bronze, BRONZE);
        g.lathe(&[v2(0.0, -0.28), v2(0.20, -0.28), v2(0.24, -0.20), v2(0.24, 0.20), v2(0.20, 0.28), v2(0.10, 0.34), v2(0.0, 0.34)], 28);
    });
    for k in 0..6 {
        g.place(Vec3::ZERO, Quat::from_rotation_z(TAU * k as f32 / 6.0), |g| {
            // Curved, as cast spokes are, so that they do not crack in cooling.
            let p: Vec<Vec3> = (0..=8).map(|i| { let t = i as f32 / 8.0; v3((PI * t).sin() * r * 0.10, r * (0.10 + 0.73 * t), 0.0) }).collect();
            g.mat(Mat::Iron, [0.32, 0.30, 0.29]);
            g.sweep(&[v2(-0.045, -0.085), v2(0.045, -0.085), v2(0.045, 0.085), v2(-0.045, 0.085)], &p, Vec3::Z, false, true);
        });
    }
    g.mesh
}

fn spin(w: &mut World, id: &'static str, area: usize, pose: Iso, mesh: Mesh, axis: Vec3, rate: f32, by: &'static str) {
    w.meshes.push(mesh);
    let mesh = w.meshes.len() - 1;
    w.parts.push(Part { on: None, id, area, pose, mesh, hull: None, solid: false, motion: Motion::Spin { axis, rate }, by: Drive::Flag(by), speed: 0.22, noise: Noise::None, plumb: false, flies: false });
}

fn engine(w: &mut World, b: &mut AreaBuilder) {
    // The great ring, on rollers.
    spin(w, "ring", 0, Iso::new(C + Vec3::Y * GEAR_Y, Quat::IDENTITY), ring_gear(GEAR_R, 132, 0.34, 0.12), Vec3::Y, 0.07, "engine");
    b.solid("rollers", Support::Fixed, |g| {
        for k in 0..SIDES {
            let at = inward(k as f32 + 0.5, A / (PI / SIDES as f32).cos() - 0.42, GEAR_Y - 0.12);
            g.place(at.p, at.q, |g| {
                g.mat(Mat::Iron, BLACK);
                g.bevel(v3(-0.20, -0.34, -0.42), v3(0.20, -0.19, 0.98), 0.02);
                g.bar(v3(0.0, -0.95, -0.35), v3(0.0, -0.30, 0.55), 0.045, 0.045, 8);
                for z in [0.42f32, 0.92] {
                    g.bevel(v3(-0.13, -0.22, z - 0.045), v3(0.13, -0.04, z + 0.045), 0.015);
                }
                g.mat(Mat::Gilt, shade(props::BRASS, 0.8));
                g.place(v3(0.0, -0.095, 0.44), Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, 0.0), v2(0.09, 0.0), v2(0.093, 0.02), v2(0.093, 0.42), v2(0.09, 0.44), v2(0.0, 0.44)], 18));
            });
        }
    });
    // Three wheels, each with a gearbox and a shaft up to the ring.
    let hub = 2.05;
    for (i, (k, wheel, shaft, fire)) in [(9usize, "wheel-1", "shaft-1", "fire-1"), (3, "wheel-2", "shaft-2", "fire-2"), (6, "wheel-3", "shaft-3", "fire-3")].into_iter().enumerate() {
        let s = side(k);
        let q = s.q * Quat::from_rotation_y(PI);
        spin(w, wheel, 0, Iso::new(s.point(v3(0.0, hub, A + 0.48)), q), flywheel(1.78), Vec3::Z, if i == 1 { -1.5 } else { 1.5 }, fire);
        b.solid(["gearbox one", "gearbox two", "gearbox three"][i], Support::Rests, |g| g.place(s.p, s.q, |g| {
            let z = GEAR_R - 0.44;
            g.mat(Mat::Carved, shade(STONE, 1.0));
            g.bevel(v3(-0.42, 0.0, z - 0.42), v3(0.42, 0.30, z + 0.42), 0.03);
            g.mat(Mat::Bronze, BRONZE);
            g.at(v3(0.0, 0.0, z), |g| g.lathe(&[v2(0.0, 0.29), v2(0.30, 0.29), v2(0.31, 0.36), v2(0.16, 0.46), v2(0.13, 0.62), v2(0.13, hub - 0.62), v2(0.17, hub - 0.52), v2(0.30, hub - 0.42), v2(0.36, hub - 0.25), v2(0.38, hub), v2(0.36, hub + 0.22), v2(0.26, hub + 0.36), v2(0.12, hub + 0.42), v2(0.09, hub + 0.54), v2(0.0, hub + 0.54)], 28));
            // The axle, out to the wheel and into the wall behind it.
            g.mat(Mat::Iron, [0.42, 0.40, 0.385]);
            g.bar(v3(0.0, hub, z), v3(0.0, hub, A + 1.02), 0.075, 0.075, 16);
            g.mat(Mat::Gilt, shade(props::BRASS, 0.9));
            g.place(v3(0.0, hub, z - 0.36), Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.05), v2(0.16, -0.04), v2(0.20, 0.0), v2(0.20, 0.06), v2(0.0, 0.06)], 24));
            // The bracket the shaft's head runs in.
            g.mat(Mat::Iron, BLACK);
            g.bevel(v3(-0.09, GEAR_Y + 0.62, z - 0.14), v3(0.09, GEAR_Y + 0.74, A + 0.05), 0.015);
            g.bevel(v3(-0.16, GEAR_Y + 0.42, A - 0.06), v3(0.16, GEAR_Y + 0.98, A + 0.04), 0.02);
        }));
        let mut g = Geo::default();
        g.mat(Mat::Iron, [0.42, 0.40, 0.385]);
        g.bar(v3(0.0, hub + 0.45 - GEAR_Y, 0.0), v3(0.0, 0.70, 0.0), 0.050, 0.050, 14);
        g.mat(Mat::Bronze, BRONZE);
        g.with(Affine3A::from_rotation_x(-FRAC_PI_2), |g| super::library::gear(g, v3(0.0, 0.0, -0.11), 0.52, 14, 0.22));
        for y in [-1.6f32, 0.42] {
            g.at(v3(0.0, y, 0.0), |g| g.lathe(&[v2(0.05, -0.07), v2(0.085, -0.06), v2(0.085, 0.06), v2(0.05, 0.07)], 16));
        }
        spin(w, shaft, 0, Iso::new(s.point(v3(0.0, GEAR_Y, GEAR_R - 0.44)), s.q), g.mesh, Vec3::Y, 1.36, "engine");
    }

    // ---- Fires ----
    let mut fires = vec![];
    b.solid("near brazier", Support::Rests, |g| {
        let at = inward(8.35, 8.3, 0.0);
        g.at(at.p, |g| { let y = props::brazier(g, 0.50, 1.05); fires.push(at.p + Vec3::Y * y); });
    });
    b.solid("brazier behind bars", Support::Rests, |g| {
        let at = inward(2.0, A + 0.52, CELL.sill);
        g.at(at.p, |g| { let y = props::brazier(g, 0.40, 0.92); fires.push(at.p + Vec3::Y * y); });
    });
    b.solid("bars", Support::Fixed, |g| {
        let s = side(2);
        g.place(s.point(v3(0.0, 0.0, A + 0.05)), s.q, |g| {
            g.mat(Mat::Iron, BLACK);
            let h = CELL.w * 0.5;
            for k in 0..9 {
                let x = -h + CELL.w * (k as f32 + 0.5) / 9.0;
                g.bar(v3(x, CELL.sill - 0.02, 0.0), v3(x, CELL.spring + h * (1.0 - (x / h).powi(2)).max(0.0).sqrt() + 0.05, 0.0), 0.017, 0.017, 7);
            }
            for y in [CELL.sill + 0.16, 1.45, CELL.spring] {
                g.bevel(v3(-h - 0.02, y - 0.030, -0.018), v3(h + 0.02, y + 0.030, 0.018), 0.005);
            }
        });
    });
    let up = inward(5.25, 6.6, 6.5);
    b.solid("hanging bowl", Support::Hangs, |g| g.at(up.p, |g| {
        let y = props::fire_bowl(g, 0.72, 0.42);
        fires.push(up.p + Vec3::Y * y);
        g.mat(Mat::Iron, BLACK);
        let head = v3(0.0, 2.5, 0.0);
        for k in 0..3 {
            let a = TAU * k as f32 / 3.0 + 0.4;
            gothic::chain(g, v3(a.cos() * 0.735, 0.40, a.sin() * 0.735), head, 0.0, 0.16);
        }
        g.with(Affine3A::from_scale(Vec3::splat(0.10)), |g| g.at(head * 10.0, |g| figures::ball(g, 12)));
        // Up to where the dome is, over this place.
        let r = (up.p - C).with_y(0.0).length();
        let a = ((r - 2.9) / 8.85).acos();
        gothic::chain(g, head, v3(0.0, dome(a).y - up.p.y + 0.05, 0.0), 0.0, 0.24);
    }));
    let near = fires.remove(0);
    let caged = fires.remove(0);
    let high = fires.remove(0);
    for (i, (p, shadow)) in [(near, true), (caged, true), (high, true)].into_iter().enumerate() {
        w.wicks.push(WickDef { part: None, id: FIRE_IDS[i].into(), area: 0, pos: p, body: None, fuel: Fuel::Brazier, lit: false, shadow, mesh: None });
    }
    b.interact(Interact::new("bars", "Look behind the bars", Verb::Listen(&["Bars, let into the stone at both ends, with a cold brazier behind them. There is no lock. Whoever built this did not mean to come and light it by hand."]), side(2).point(v3(0.0, 1.35, A)), 0.55, 2.8).until("fire-2"));
    for (flag, id, text) in [
        ("fire-1", FIRE_IDS[0], "The big wheel in the wall gives a quarter turn, sulks, and then goes on."),
        ("fire-2", FIRE_IDS[1], "Behind the wall something draws breath. A second wheel starts to turn."),
        ("fire-3", FIRE_IDS[2], "Dust comes down from the hanging bowl. The far wheel shakes off its own weight in rust and turns."),
    ] {
        w.rules.push(Rule { flag, when: vec![When::Lit(id)], text, keeps: true });
    }

    // ---- Stones ----
    w.meshes.push(standing_stone());
    let mesh = w.meshes.len() - 1;
    for (i, id) in STONE_IDS.into_iter().enumerate() {
        w.bodies.push(BodyDef { id, name: "steadying stone", area: 0, pose: Iso::yaw(stone_at(i) + Vec3::Y * (0.44 + 0.004), 0.3 + i as f32), half: v3(0.21, 0.44, 0.21), mass: 90.0, mesh, sound: Mat::Ashlar });
    }
    for (i, id) in PLATE_IDS.into_iter().enumerate() {
        let k = [1.0f32, 4.0, 11.0][i];
        let at = Iso::new(plate_at(i), inward(k, 0.0, 0.0).q);
        let e = 0.42;
        let mut g = Geo::default();
        g.mat(Mat::Bronze, BRONZE);
        g.bevel(v3(-e, -0.09, -e), v3(e, 0.070, e), 0.018);
        g.mat(Mat::Gilt, shade(props::BRASS, 0.85));
        g.at(v3(0.0, 0.070, 0.0), |g| g.lathe(&[v2(0.345, -0.01), v2(0.34, 0.006), v2(0.305, 0.006), v2(0.30, -0.01)], 40));
        w.meshes.push(g.mesh);
        let mesh = w.meshes.len() - 1;
        w.parts.push(Part { on: None, id: ["plate-1", "plate-2", "plate-3"][i], area: 0, pose: at, mesh, hull: None, solid: true, motion: Motion::Slide(v3(0.0, -0.060, 0.0)), by: Drive::Plate(id), speed: 1.2, noise: Noise::Stone, plumb: false, flies: false });
        b.solid(["plate one's frame", "plate two's frame", "plate three's frame"][i], Support::Fixed, |g| g.place(at.p, at.q, |g| {
            g.mat(Mat::Iron, BLACK);
            let (o, n) = (e + 0.075, e + 0.012);
            for (a, c) in [(v2(-o, -o), v2(o, -n)), (v2(-o, n), v2(o, o)), (v2(-o, -n), v2(-n, n)), (v2(n, -n), v2(o, n))] {
                g.bevel(v3(a.x, -0.02, a.y), v3(c.x, 0.012, c.y), 0.004);
            }
        }));
        w.plates.push(Plate { id, area: 0, lo: at.p - v3(e, 0.1, e), hi: at.p + v3(e, 2.0, e), need: 85.0, flag: id });
        // A weight between two rods, that goes up as the plate goes down.
        let post = match i {
            1 => inward(4.86, A - 0.42, 0.0),
            0 => inward(1.0, 9.9, 0.0),
            _ => inward(11.0, 9.9, 0.0),
        };
        b.solid(["gauge one", "gauge two", "gauge three"][i], Support::Rests, |g| g.place(post.p, post.q, |g| {
            g.mat(Mat::Carved, shade(STONE, 1.0));
            g.bevel(v3(-0.34, 0.0, -0.22), v3(0.34, 0.16, 0.22), 0.02);
            g.mat(Mat::Gilt, shade(props::BRASS, 0.85));
            for x in [-0.20f32, 0.20] {
                g.bar(v3(x, 0.14, 0.0), v3(x, 2.92, 0.0), 0.016, 0.016, 10);
            }
            g.bevel(v3(-0.30, 2.90, -0.06), v3(0.30, 3.00, 0.06), 0.02);
            for k in 1..8 {
                let y = 0.38 + 0.31 * k as f32;
                g.boxy(v3(0.20, y - 0.006, -0.004), v3(if k % 2 == 0 { 0.30 } else { 0.265 }, y + 0.006, 0.004));
            }
        }));
        let mut g = Geo::default();
        g.mat(Mat::Iron, [0.34, 0.31, 0.29]);
        g.bevel(v3(-0.245, 0.0, -0.075), v3(0.245, 0.30, 0.075), 0.02);
        g.mat(Mat::Gilt, props::BRASS);
        g.place(v3(0.0, 0.15, 0.074), Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.085, -0.01), v2(0.08, 0.008), v2(0.0, 0.010)], 24));
        w.meshes.push(g.mesh);
        let mesh = w.meshes.len() - 1;
        w.parts.push(Part { on: None, id: ["gauge-1", "gauge-2", "gauge-3"][i], area: 0, pose: Iso::new(post.p + Vec3::Y * 0.17, post.q), mesh, hull: None, solid: false, motion: Motion::Slide(v3(0.0, 2.34, 0.0)), by: Drive::Plate(id), speed: 0.7, noise: Noise::Iron, plumb: false, flies: false });
    }
    w.rules.push(Rule { flag: "one-steady", when: vec![When::Flag("steady-1")], text: "The plate goes down under it and stays down. By the wall a weight climbs to the top of its rods.", keeps: true });
    w.rules.push(Rule {
        flag: "engine",
        when: ["fire-1", "fire-2", "fire-3", "steady-1", "steady-2", "steady-3"].map(When::Flag).to_vec(),
        text: "All of it moves at once. The great ring goes round overhead, a tooth at a time, and the car settles on its rails like somebody sitting up straight.",
        keeps: true,
    });
}

/// A block about as heavy as a grown man, with a ring to lift it by.
fn standing_stone() -> Mesh {
    let mut g = Geo::default();
    let h = 0.44;
    g.mat(Mat::Carved, [0.72, 0.70, 0.66]);
    g.bevel(v3(-0.21, -h, -0.21), v3(0.21, -h + 0.12, 0.21), 0.018);
    g.at(v3(0.0, -h + 0.11, 0.0), |g| g.taper(&[v2(-0.185, -0.185), v2(0.185, -0.185), v2(0.185, 0.185), v2(-0.185, 0.185)], 0.0, 0.52, 0.84, Vec2::ZERO));
    g.bevel(v3(-0.19, 0.185, -0.19), v3(0.19, 0.27, 0.19), 0.02);
    g.mat(Mat::Gilt, shade(props::BRASS, 0.8));
    g.bevel(v3(-0.192, -0.17, -0.192), v3(0.192, -0.11, 0.192), 0.012);
    g.mat(Mat::Iron, BLACK);
    let ring: Vec<Vec3> = (0..16).map(|i| { let a = TAU * i as f32 / 16.0; v3(a.cos() * 0.085, 0.345 + a.sin() * 0.085, 0.0) }).collect();
    g.sweep(&ngon(8, 0.014, 0.0), &ring, Vec3::Z, true, false);
    g.mesh
}

// ---- The car ----

/// Inside of the cage.
const CAGE: f32 = 1.72;
/// Half the angle the way in takes up.
const GAP: f32 = 0.40;
const CROWN: f32 = 2.55;

fn rung(r: f32, a: f32, y: f32) -> Vec3 {
    v3(a.sin() * r, y, a.cos() * r)
}

fn car_mesh() -> Mesh {
    let mut g = Geo::default();
    let brass = shade(props::BRASS, 0.95);
    g.mat(Mat::Iron, BLACK);
    g.lathe(&[v2(0.0, 0.01), v2(1.70, 0.01), v2(1.76, 0.04), v2(1.76, 0.085)], 56);
    g.mat(Mat::Panel, shade(OAK, 1.05));
    g.lathe(&[v2(1.76, 0.085), v2(1.74, DECK), v2(1.22, DECK)], 56);
    g.mat(Mat::Gilt, brass);
    g.lathe(&[v2(1.24, DECK - 0.01), v2(1.23, DECK + 0.004), v2(1.17, DECK + 0.004), v2(1.16, DECK - 0.01)], 56);
    // A round of red carpet with a gold lattice.
    super::ascent::carpet(&mut g, Vec2::splat(-1.18), Vec2::splat(1.18), DECK + 0.002, Some(1.18));
    // The cage.
    let arc = |r: f32, y: f32, from: f32| -> Vec<Vec3> { (0..=40).map(|i| rung(r, from + (TAU - 2.0 * from) * i as f32 / 40.0, y)).collect() };
    g.mat(Mat::Gilt, brass);
    for (y, s) in [(DECK + 0.05, 0.030f32), (1.10, 0.026), (CROWN - 0.30, 0.022)] {
        g.sweep(&[v2(-s, -s), v2(s, -s), v2(s, s), v2(-s, s)], &arc(CAGE, y, GAP), Vec3::Y, false, true);
    }
    for (k, a) in bars() {
        let thick = if k % 4 == 0 { 0.022 } else { 0.0095 };
        g.bar(rung(CAGE, a, DECK), rung(CAGE, a, CROWN), thick, thick, 8);
        if k % 4 == 0 {
            for y in [0.62f32, 1.55] {
                g.at(rung(CAGE, a, y), |g| g.with(Affine3A::from_scale(Vec3::splat(0.040)), |g| figures::ball(g, 10)));
            }
        }
    }
    // Between the two lower rails, crossed bars and small roses.
    let list = bars();
    for w in list.windows(2) {
        let (a, b) = (w[0].1, w[1].1);
        g.bar(rung(CAGE, a, DECK + 0.10), rung(CAGE, b, 0.60), 0.006, 0.006, 5);
        g.bar(rung(CAGE, b, DECK + 0.10), rung(CAGE, a, 0.60), 0.006, 0.006, 5);
    }
    for s in [-1.0f32, 1.0] {
        g.bar(rung(CAGE, s * GAP, DECK), rung(CAGE, s * GAP, CROWN), 0.034, 0.034, 12);
        g.at(rung(CAGE, s * GAP, 1.10), |g| g.with(Affine3A::from_scale(Vec3::splat(0.060)), |g| figures::ball(g, 12)));
    }
    // The ring over it, and the points of a crown.
    g.lathe(&[v2(CAGE - 0.05, CROWN - 0.10), v2(CAGE + 0.05, CROWN - 0.10), v2(CAGE + 0.09, CROWN - 0.05), v2(CAGE + 0.05, CROWN), v2(CAGE + 0.05, CROWN + 0.10), v2(CAGE + 0.10, CROWN + 0.15), v2(CAGE + 0.04, CROWN + 0.19), v2(CAGE - 0.05, CROWN + 0.17)], 64);
    // Lined with wood, so that the lantern doesn't glare in it.
    g.mat(Mat::Panel, shade(OAK, 0.6));
    g.lathe(&[v2(CAGE - 0.05, CROWN + 0.17), v2(CAGE - 0.05, CROWN - 0.10)], 64);
    g.mat(Mat::Gilt, brass);
    for k in 0..16 {
        let a = TAU * k as f32 / 16.0;
        let tall = if k % 2 == 0 { 0.78 } else { 0.44 };
        g.turn(a, |g| g.place(v3(0.0, CROWN + 0.14, CAGE), Quat::from_rotation_x(0.16), |g| {
            let w = if k % 2 == 0 { 0.17 } else { 0.11 };
            // A leaf-shaped blade.
            let pts = [v2(-w * 0.55, 0.0), v2(w * 0.55, 0.0), v2(w, tall * 0.34), v2(w * 0.55, tall * 0.62), v2(0.0, tall), v2(-w * 0.55, tall * 0.62), v2(-w, tall * 0.34)];
            let c = v2(0.0, tall * 0.36);
            for i in 0..pts.len() {
                let (p, q) = (pts[i], pts[(i + 1) % pts.len()]);
                g.tri(c.extend(0.035), p.extend(0.006), q.extend(0.006));
                g.tri(c.extend(-0.035), q.extend(-0.006), p.extend(-0.006));
                g.quad(p.extend(-0.006), q.extend(-0.006), q.extend(0.006), p.extend(0.006));
            }
            g.at(v3(0.0, tall + 0.02, 0.0), |g| g.with(Affine3A::from_scale(Vec3::splat(if k % 2 == 0 { 0.036 } else { 0.024 })), |g| figures::ball(g, 8)));
        }));
    }
    // Ribs meeting over the middle, with a lantern under them.
    let apex = v3(0.0, 3.62, 0.0);
    for k in 0..8 {
        let a = TAU * k as f32 / 8.0;
        let p: Vec<Vec3> = (0..=10).map(|i| { let t = FRAC_PI_2 * i as f32 / 10.0; rung(CAGE * t.cos(), a, CROWN + 0.1 + (apex.y - CROWN - 0.1) * t.sin()) }).collect();
        g.sweep(&ngon(6, 0.016, 0.0), &p, rung(1.0, a + FRAC_PI_2, 0.0), false, true);
    }
    g.at(apex, |g| g.lathe(&[v2(0.0, -0.18), v2(0.03, -0.17), v2(0.05, -0.06), v2(0.11, 0.0), v2(0.09, 0.07), v2(0.03, 0.12), v2(0.045, 0.20), v2(0.0, 0.30)], 16));
    g.bar(apex, v3(0.0, 3.26, 0.0), 0.007, 0.007, 6);
    g.at(v3(0.0, 2.88, 0.0), |g| {
        g.lathe(&[v2(0.0, -0.04), v2(0.06, -0.03), v2(0.115, 0.0), v2(0.12, 0.03), v2(0.0, 0.035)], 16);
        g.lathe(&[v2(0.12, 0.27), v2(0.125, 0.30), v2(0.05, 0.38), v2(0.02, 0.40), v2(0.0, 0.42)], 16);
        for k in 0..6 {
            let a = TAU * k as f32 / 6.0;
            g.bar(rung(0.112, a, 0.02), rung(0.112, a, 0.28), 0.0055, 0.0055, 5);
        }
        g.mat(Mat::Wax, [0.92, 0.86, 0.72]);
        g.cylinder(v3(0.0, 0.03, 0.0), 0.022, 0.07, 10);
    });
    // Arms out to the rails, and the wheels that run on them.
    for k in 0..4 {
        let a = TAU * (k as f32 + 0.5) / 4.0;
        g.turn(a, |g| {
            let far = RAIL * std::f32::consts::SQRT_2 - 0.17;
            for y in [0.16f32, CROWN + 0.02] {
                g.mat(Mat::Iron, BLACK);
                g.bevel(v3(-0.055, y - 0.045, CAGE - 0.02), v3(0.055, y + 0.045, far - 0.02), 0.012);
                g.bar(v3(0.0, y - 0.03 + if y < 1.0 { 0.42 } else { -0.42 }, CAGE), v3(0.0, y, far - 0.10), 0.022, 0.022, 8);
                g.mat(Mat::Gilt, brass);
                g.place(v3(0.0, y, far), Quat::from_rotation_z(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.05), v2(0.13, -0.05), v2(0.14, -0.03), v2(0.12, 0.0), v2(0.14, 0.03), v2(0.13, 0.05), v2(0.0, 0.05)], 20));
            }
        });
    }
    // The horn it is spoken to by.
    g.at(v3(0.0, DECK, -1.30), |g| {
        g.mat(Mat::Gilt, brass);
        g.lathe(&[v2(0.0, 0.0), v2(0.17, 0.0), v2(0.18, 0.03), v2(0.09, 0.07), v2(0.045, 0.14), v2(0.040, 0.52), v2(0.060, 0.55), v2(0.040, 0.58), v2(0.034, 0.92), v2(0.055, 0.96), v2(0.030, 1.0)], 20);
        let p: Vec<Vec3> = (0..=12).map(|i| { let t = i as f32 / 12.0; let a = 1.15 * t; v3(0.0, 0.98 + 0.34 * a.sin(), 0.34 * (1.0 - a.cos())) }).collect();
        g.loft(13, Vec3::X, false, true, 20, |i| p[i], |i, k| { let t = i as f32 / 12.0; Vec2::from_angle(TAU * k as f32 / 20.0) * (0.026 + 0.17 * t.powi(4)) });
        g.mat(Mat::Ash, [0.05, 0.04, 0.04]);
        let d = v3(0.0, (1.15f32).cos(), (1.15f32).sin());
        g.place(p[12] + d * 0.002, Quat::from_rotation_arc(Vec3::Y, d), |g| g.lathe(&[v2(0.165, 0.0), v2(0.05, -0.0), v2(0.0, 0.0)], 20));
    });
    // The dial over the horn: nine marks, and then a great deal of nothing.
    g.place(v3(0.0, 1.98, -CAGE + 0.10), Quat::from_rotation_x(0.10), |g| {
        g.mat(Mat::Gilt, brass);
        g.with(Affine3A::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.03), v2(0.31, -0.03), v2(0.33, 0.0), v2(0.32, 0.03), v2(0.29, 0.03), v2(0.285, 0.012)], 40));
        g.mat(Mat::Plaster, [0.93, 0.90, 0.80]);
        g.with(Affine3A::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.288, 0.012), v2(0.0, 0.013)], 40));
        g.mat(Mat::Ash, [0.08, 0.06, 0.06]);
        for k in 0..9 {
            g.place(v3(0.0, 0.0, 0.0145), Quat::from_rotation_z(2.35 - 0.155 * k as f32), |g| {
                let l = if k == 0 || k == 8 { 0.17 } else { 0.21 };
                g.quad(v3(-0.006, l, 0.0), v3(0.006, l, 0.0), v3(0.006, 0.265, 0.0), v3(-0.006, 0.265, 0.0));
            });
        }
    });
    g.mesh
}

/// Where the upright bars of the cage are.
fn bars() -> Vec<(usize, f32)> {
    let n = 24;
    (1..n).map(|k| (k, GAP + (TAU - 2.0 * GAP) * k as f32 / n as f32)).collect()
}

/// The same with nothing finer than a hand can feel.
fn car_hull() -> Mesh {
    let mut g = Geo::new(Mat::Iron);
    g.lathe(&[v2(0.0, 0.01), v2(1.76, 0.01), v2(1.76, 0.085)], 28);
    g.mat(Mat::Rug, [1.0; 3]);
    g.lathe(&[v2(1.76, 0.085), v2(1.74, DECK), v2(0.0, DECK)], 28);
    g.mat(Mat::Iron, [1.0; 3]);
    for (_, a) in bars() {
        g.bar(rung(CAGE, a, DECK), rung(CAGE, a, CROWN), 0.02, 0.02, 4);
    }
    for s in [-1.0f32, 1.0] {
        g.bar(rung(CAGE, s * GAP, DECK), rung(CAGE, s * GAP, CROWN), 0.034, 0.034, 5);
    }
    for (y, s) in [(1.10f32, 0.026f32), (DECK + 0.05, 0.03)] {
        let p: Vec<Vec3> = (0..=24).map(|i| rung(CAGE, GAP + (TAU - 2.0 * GAP) * i as f32 / 24.0, y)).collect();
        g.sweep(&[v2(-s, -s), v2(s, -s), v2(s, s), v2(-s, s)], &p, Vec3::Y, false, true);
    }
    g.lathe(&[v2(CAGE - 0.05, CROWN - 0.10), v2(CAGE + 0.09, CROWN - 0.10), v2(CAGE + 0.09, CROWN + 0.15), v2(CAGE - 0.05, CROWN + 0.17), v2(CAGE - 0.05, CROWN - 0.10)], 24);
    for k in 0..4 {
        g.turn(TAU * (k as f32 + 0.5) / 4.0, |g| g.boxy(v3(-0.055, 0.11, CAGE), v3(0.055, 0.21, RAIL * std::f32::consts::SQRT_2 - 0.17)));
    }
    g.at(v3(0.0, DECK, -1.30), |g| g.lathe(&[v2(0.10, 0.0), v2(0.05, 0.14), v2(0.05, 1.0), v2(0.16, 1.25), v2(0.0, 1.30)], 8));
    g.mesh
}

/// The gate slides round inside the cage. Shut, it stands across the way in.
fn car_gate() -> Mesh {
    let mut g = Geo::default();
    g.mat(Mat::Gilt, shade(props::BRASS, 0.80));
    let r = CAGE - 0.075;
    let e = GAP + 0.035;
    let line = |y: f32| -> Vec<Vec3> { (0..=8).map(|i| rung(r, -e + 2.0 * e * i as f32 / 8.0, y)).collect() };
    for y in [DECK + 0.07, 1.10, 2.12] {
        g.sweep(&[v2(-0.014, -0.018), v2(0.014, -0.018), v2(0.014, 0.018), v2(-0.014, 0.018)], &line(y), Vec3::Y, false, true);
    }
    for k in 0..=6 {
        let a = -e + 2.0 * e * k as f32 / 6.0;
        g.bar(rung(r, a, DECK + 0.05), rung(r, a, 2.14), 0.011, 0.011, 6);
    }
    for k in 0..6 {
        let (a, b) = (-e + 2.0 * e * k as f32 / 6.0, -e + 2.0 * e * (k + 1) as f32 / 6.0);
        g.bar(rung(r, a, 1.10), rung(r, b, 2.12), 0.005, 0.005, 4);
        g.bar(rung(r, b, 1.10), rung(r, a, 2.12), 0.005, 0.005, 4);
    }
    g.mesh
}

/// One car, its gate, its dial and its lantern, in every place it goes through.
fn cars(w: &mut World) {
    let first = w.meshes.len();
    w.meshes.extend([car_mesh(), car_hull(), car_gate()]);
    let mut g = Geo::default();
    g.mat(Mat::Iron, [0.12, 0.10, 0.10]);
    g.taper(&[v2(-0.012, -0.05), v2(0.012, -0.05), v2(0.004, 0.25), v2(-0.004, 0.25)].map(|p| v2(p.x, -p.y)), 0.0, 0.006, 1.0, Vec2::ZERO);
    g.mat(Mat::Gilt, props::BRASS);
    g.lathe(&[v2(0.026, 0.0), v2(0.024, 0.012), v2(0.0, 0.014)], 14);
    let mut hand = Geo::default();
    hand.with(Affine3A::from_rotation_x(FRAC_PI_2), |h| h.add(&g.mesh));
    w.meshes.push(hand.mesh);
    for (i, area) in [0usize, 1, 3, 4].into_iter().enumerate() {
        let pose = Iso::new(C, Quat::IDENTITY);
        let me = w.parts.len();
        let ids = [["car-0", "car-1", "car-2", "car-3"][i], ["car-gate-0", "car-gate-1", "car-gate-2", "car-gate-3"][i], ["dial-0", "dial-1", "dial-2", "dial-3"][i]];
        let noise = Noise::Engine;
        w.parts.push(Part { on: None, id: ids[0], area, pose, mesh: first, hull: Some(first + 1), solid: true, motion: Motion::Climb { by: Vec3::Y * TOP, soft: 0.12 }, by: Drive::Flag("ascend"), speed: 1.0 / RIDE, noise, plumb: false, flies: false });
        let shut = GAP * 2.0 + 0.12;
        let at = Iso::new(C, Quat::from_rotation_y(shut));
        w.parts.push(Part { on: Some(me), id: ids[1], area, pose: at, mesh: first + 2, hull: None, solid: true, motion: Motion::Turn { axis: Vec3::Y, angle: -shut }, by: Drive::Flag("car-moves"), speed: 0.9, noise: Noise::Iron, plumb: false, flies: false });
        let face = Iso::new(C + v3(0.0, 1.98, -CAGE + 0.10) + v3(0.0, -0.002, 0.018), Quat::from_rotation_x(0.10) * Quat::from_rotation_z(2.35));
        w.parts.push(Part { on: Some(me), id: ids[2], area, pose: face, mesh: first + 3, hull: None, solid: false, motion: Motion::Turn { axis: Vec3::Z, angle: -4.7 }, by: Drive::Flag("ascend"), speed: 1.0 / RIDE, noise: Noise::None, plumb: false, flies: false });
        w.wicks.push(WickDef { id: format!("car-lantern-{i}"), area, pos: v3(0.0, 3.01, 0.0), body: None, part: Some(me), fuel: Fuel::Candle, lit: true, shadow: false, mesh: None });
    }
    w.rules.push(Rule { flag: "car-moves", when: vec![When::Moves("car-0")], text: "", keeps: false });
    w.rules.push(Rule { flag: "car-home", when: vec![When::At("car-0", 0.0)], text: "", keeps: false });
    w.rules.push(Rule { flag: "car-top", when: vec![When::At("car-0", 1.0)], text: "", keeps: false });
    for (id, area, y) in [("horn", 0usize, 0.0f32), ("horn-top", 4, TOP)] {
        w.tuned.push(Tuned {
            id,
            area,
            pos: C + v3(0.0, y + 1.3, -1.0),
            note: 146.83,
            flag: "ascend",
            toggles: true,
            when: "engine",
            deaf: "The horn gives you your own note back, politely. Nothing behind it is awake.",
            // Anywhere in front of its own gate, shut or not.
            within: 4.2,
            faint: "The horn in the car answers, faintly. It is used to being spoken into.",
            // Past its own gate and not yet past the railing's: the car would go
            // from under them, and the floor is a long way off.
            astride: Some(((C + v3(-1.2, y, 1.45), C + v3(1.2, y + 2.2, SH + 0.35)), "The horn waits for you to make up your mind. In, or out.")),
        });
    }
}

/// The four rails the car climbs, toothed, over a stretch of the way.
pub fn rails(g: &mut Geo, y0: f32, y1: f32) {
    for k in 0..4 {
        g.at(C, |g| g.turn(TAU * (k as f32 + 0.5) / 4.0, |g| {
            let r = RAIL * std::f32::consts::SQRT_2;
            g.mat(Mat::Iron, [0.30, 0.285, 0.275]);
            g.boxy(v3(-0.035, y0, r), v3(0.035, y1, r + 0.10));
            g.boxy(v3(-0.085, y0, r + 0.08), v3(0.085, y1, r + 0.11));
            g.mat(Mat::Bronze, BRONZE);
            let n = ((y1 - y0) / 0.42) as usize;
            for i in 0..n {
                let y = y0 + 0.2 + 0.42 * i as f32;
                let t = v3(0.0, y, r - 0.055);
                let (a, b) = (v3(-0.03, y - 0.10, r + 0.001), v3(0.03, y - 0.10, r + 0.001));
                let (c, d) = (v3(-0.03, y + 0.10, r + 0.001), v3(0.03, y + 0.10, r + 0.001));
                let (l, m) = (t - Vec3::X * 0.03, t + Vec3::X * 0.03);
                g.quad(b, a, l, m);
                g.quad(m, l, c, d);
                g.tri(a, c, l);
                g.tri(b, m, d);
            }
        }));
    }
}

/// Half as wide as the way through the railing.
const WAY_IN: f32 = 0.74;

/// The sill of it, bolted to the edge of the floor: without one a foot fits
/// between that and the rim of the car.
pub fn sill(b: &mut AreaBuilder, y: f32) {
    b.solid("sill", Support::Fixed, |g| {
        g.mat(Mat::Iron, BLACK);
        g.at(C + Vec3::Y * y, |g| g.bevel(v3(-WAY_IN, -0.06, CAGE + 0.12), v3(WAY_IN, 0.004, SH + 0.10), 0.004));
    });
}

/// The square railing the car stops inside, with a way in facing +z.
pub fn pen(g: &mut Geo, y: f32) {
    let e = SH + 0.10;
    let brass = shade(props::BRASS, 0.8);
    let gap = WAY_IN;
    for k in 0..4 {
        g.at(C + Vec3::Y * y, |g| g.turn(FRAC_PI_2 * k as f32, |g| {
            let runs: &[(f32, f32)] = if k == 0 { &[(-e, -gap), (gap, e)] } else { &[(-e, e)] };
            for &(a, b) in runs {
                g.mat(Mat::Carved, shade(STONE, 1.05));
                g.bevel(v3(a - 0.10, -0.01, e - 0.10), v3(b + 0.10, 0.14, e + 0.12), 0.02);
                g.mat(Mat::Iron, BLACK);
                for y in [0.24f32, 1.22] {
                    g.bevel(v3(a, y - 0.022, e - 0.022), v3(b, y + 0.022, e + 0.022), 0.006);
                }
                let n = ((b - a) / 0.165).round() as usize;
                for i in 0..=n {
                    let x = a + (b - a) * i as f32 / n as f32;
                    g.bar(v3(x, 0.12, e), v3(x, 1.38, e), 0.010, 0.010, 6);
                    g.mat(Mat::Gilt, brass);
                    g.at(v3(x, 1.38, e), |g| g.lathe(&[v2(0.010, 0.0), v2(0.024, 0.03), v2(0.0, 0.13)], 6));
                    g.mat(Mat::Iron, BLACK);
                }
            }
            if k == 0 {
                for s in [-1.0f32, 1.0] {
                    g.mat(Mat::Gilt, brass);
                    g.at(v3(s * gap, 0.0, e), |g| g.lathe(&[v2(0.07, 0.13), v2(0.05, 0.18), v2(0.035, 0.30), v2(0.035, 1.40), v2(0.060, 1.45), v2(0.030, 1.50), v2(0.065, 1.57), v2(0.065, 1.63), v2(0.0, 1.69)], 14));
                }
            }
        }));
    }
}

/// The gate in the railing, that slides back while the car is there.
pub fn pen_gate(w: &mut World, id: &'static str, area: usize, y: f32, by: &'static str) {
    let mut g = Geo::default();
    g.mat(Mat::Iron, BLACK);
    let h = 0.72;
    for y in [0.10f32, 0.66, 1.22] {
        g.bevel(v3(-h, y - 0.020, -0.012), v3(h, y + 0.020, 0.012), 0.005);
    }
    for k in 0..=9 {
        let x = -h + 2.0 * h * k as f32 / 9.0;
        g.bar(v3(x, 0.09, 0.0), v3(x, 1.30, 0.0), 0.009, 0.009, 6);
    }
    w.meshes.push(g.mesh);
    let mesh = w.meshes.len() - 1;
    w.parts.push(Part { on: None, id, area, pose: Iso::new(C + v3(0.0, y, SH + 0.045), Quat::IDENTITY), mesh, hull: None, solid: true, motion: Motion::Slide(v3(1.46, 0.0, 0.0)), by: Drive::Flag(by), speed: 1.1, noise: Noise::Iron, plumb: false, flies: false });
}

fn furniture(w: &mut World, b: &mut AreaBuilder) {
    b.solid("guide rails", Support::Rests, |g| rails(g, 0.0, NECK));
    b.solid("car railing", Support::Rests, |g| pen(g, 0.0));
    sill(b, 0.0);
    pen_gate(w, "pen-gate", 0, 0.0, "car-home");
    // The rhyme, let into the floor where nobody can say they missed it.
    for (text, z) in [("THREE FIRES TO WAKE IT", -4.05f32), ("THREE STONES TO STEADY IT", -4.85), ("ONE VOICE TO TELL IT WHERE", -5.65)] {
        b.a.signs.push(Sign { text, pose: Iso::new(v3(0.0, 0.006, z), Quat::from_rotation_x(-FRAC_PI_2)), w: 6.2, h: 0.62, size: 0.40, ink: [0.62, 0.44, 0.18], ..Default::default() });
    }
    // The attendant's desk, with a stool worn to one shape.
    let desk = inward(7.0, 9.7, 0.0);
    b.solid("attendant's desk", Support::Rests, |g| g.place(desk.p, desk.q * Quat::from_rotation_y(PI), |g| {
        props::table(g, 1.7, 0.85, 0.78);
        g.mat(Mat::Panel, shade(OAK, 0.9));
        g.bevel(v3(-0.80, 0.78, 0.18), v3(0.80, 1.12, 0.40), 0.015);
        g.mat(Mat::Ash, [0.07, 0.05, 0.04]);
        for k in 0..5 {
            g.boxy(v3(-0.76 + 0.31 * k as f32, 0.83, 0.170), v3(-0.49 + 0.31 * k as f32, 1.08, 0.181));
        }
        g.at(v3(0.0, 0.0, -0.80), |g| {
            g.mat(Mat::Panel, shade(OAK, 1.15));
            g.lathe(&[v2(0.0, 0.44), v2(0.17, 0.44), v2(0.19, 0.46), v2(0.19, 0.49), v2(0.15, 0.495), v2(0.0, 0.485)], 24);
            for k in 0..3 {
                let a = TAU * k as f32 / 3.0;
                g.bar(rung(0.12, a, 0.45), rung(0.20, a, 0.0), 0.017, 0.022, 8);
            }
        });
        g.at(v3(0.56, 0.78, -0.10), |g| { let _ = stacks::lamp(g, 0.42); });
    }));
    let top = desk.p + desk.q * v3(0.0, 0.78, 0.14);
    b.solid("attendant's book", Support::Rests, |g| g.place(top, desk.q, |g| props::open_book(g, 0.56, [0.30, 0.10, 0.09], 16)));
    b.interact(Interact::new("ascents", "Read the book", Verb::Read("ascents"), top + Vec3::Y * 0.06, 0.36, 2.5));
    w.wicks.push(WickDef { part: None, id: "desk-lamp".into(), area: 0, pos: desk.p + desk.q * v3(-0.56, 0.78 + 0.42 + 0.055, 0.10), body: None, fuel: Fuel::Candle, lit: true, shadow: true, mesh: None });
    // His cap, and the bell nobody answers.
    b.solid("cap", Support::Rests, |g| g.place(top + desk.q * v3(0.52, 0.0, -0.06), Quat::from_rotation_y(0.7), |g| {
        g.mat(Mat::Cloth, [0.46, 0.10, 0.09]);
        g.lathe(&[v2(0.092, 0.0), v2(0.10, 0.05), v2(0.125, 0.085), v2(0.12, 0.10), v2(0.0, 0.112)], 24);
        g.mat(Mat::Gilt, props::BRASS);
        g.lathe(&[v2(0.0995, 0.012), v2(0.1035, 0.014), v2(0.1045, 0.034), v2(0.1005, 0.036)], 24);
        g.mat(Mat::Leather, [0.10, 0.08, 0.08]);
        g.with(Affine3A::from_translation(v3(0.0, 0.006, 0.085)), |g| g.taper(&[v2(-0.07, 0.0), v2(-0.05, -0.06), v2(0.0, -0.075), v2(0.05, -0.06), v2(0.07, 0.0)], 0.0, 0.007, 0.98, Vec2::ZERO));
    }));
    b.interact(Interact::new("cap", "Look at the cap", Verb::Listen(&["LIFT, it says on the front, in brass. Inside, in ink, the name has been written and crossed out and written again. Five names. The same handwriting."]), top + desk.q * v3(0.52, 0.06, -0.06), 0.18, 2.3));

    // Things for looking after an engine with.
    b.solid("oil cans", Support::Rests, |g| {
        let at = inward(7.62, 9.95, 0.0);
        g.place(at.p, at.q, |g| {
            for (x, z, k, t) in [(-0.62f32, 0.0f32, 1.0f32, [0.50, 0.34, 0.20]), (-0.20, 0.10, 0.75, [0.44, 0.42, 0.40]), (0.15, -0.05, 1.15, [0.42, 0.24, 0.16])] {
                g.at(v3(x, 0.0, z), |g| g.with(Affine3A::from_scale(Vec3::splat(k)), |g| {
                    g.mat(Mat::Bronze, t);
                    g.lathe(&[v2(0.0, 0.0), v2(0.12, 0.0), v2(0.125, 0.02), v2(0.12, 0.22), v2(0.045, 0.32), v2(0.026, 0.36), v2(0.0, 0.36)], 20);
                    g.sweep(&ngon(7, 0.010, 0.0), &[v3(0.0, 0.34, 0.0), v3(0.05, 0.46, 0.0), v3(0.17, 0.56, 0.0)], Vec3::Z, false, true);
                    let h: Vec<Vec3> = (0..=8).map(|i| { let a = -1.2 + 2.4 * i as f32 / 8.0; v3(-0.10 - 0.075 * a.cos(), 0.16 + 0.09 * a.sin(), 0.0) }).collect();
                    g.sweep(&ngon(6, 0.007, 0.0), &h, Vec3::Z, false, true);
                }));
            }
        });
    });
    b.solid("engine wrenches", Support::Fixed, |g| {
        // Inside one of the two blind arches, clear of the moulding round it.
        let s = inward(5.0, A - 0.01, 0.0);
        g.place(s.point(v3(-1.02, 0.0, 0.0)), s.q, |g| {
            g.mat(Mat::Panel, shade(OAK, 0.8));
            g.bevel(v3(-0.60, 1.20, 0.0), v3(0.60, 2.10, 0.05), 0.012);
            for k in 0..6 {
                let x = -0.475 + 0.19 * k as f32;
                let l = 0.42 + 0.06 * (k % 3) as f32;
                g.mat(Mat::Iron, shade([0.36, 0.34, 0.33], 0.8 + 0.08 * k as f32));
                g.bevel(v3(x - 0.022, 1.92 - l, 0.055), v3(x + 0.022, 1.92, 0.075), 0.006);
                g.place(v3(x, 1.90 - l, 0.053), Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.028, 0.0), v2(0.065, 0.0), v2(0.068, 0.012), v2(0.065, 0.026), v2(0.028, 0.026), v2(0.028, 0.0)], 16));
                g.bar(v3(x, 1.94, 0.02), v3(x, 1.94, 0.10), 0.008, 0.006, 6);
            }
        });
    });
    let mut lit = vec![];
    b.solid("chamber sconces", Support::Fixed, |g| {
        for (k, x) in [(0usize, -2.45f32), (0, 2.45), (5, 2.2), (7, -2.2), (1, 0.0), (11, 0.0)] {
            let at = inward(k as f32, A - 0.005, 2.35);
            let at = Iso::new(at.point(v3(x, 0.0, 0.0)), at.q);
            g.place(at.p, at.q, |g| lit.push(at.point(stacks::sconce(g))));
        }
    })
    .shadowless = true;
    for (k, p) in lit.into_iter().enumerate() {
        w.wicks.push(WickDef { part: None, id: format!("chamber-sconce-{k}"), area: 0, pos: p, body: None, fuel: Fuel::Candle, lit: true, shadow: k == 0, mesh: None });
    }
}

/// The square way through between one height and the next: the lower side of it
/// at `y` if `up`, else the upper.
pub fn hatch(b: &mut AreaBuilder, name: &str, y: f32, up: bool) {
    let q = Quat::from_rotation_x(FRAC_PI_2) * Quat::from_rotation_y(if up { 0.0 } else { PI });
    b.portal(name, Iso::new(C + v3(0.0, y, -SH), q), Hole { x: 0.0, w: 2.0 * SH, sill: 0.0, spring: 2.0 * SH, rise: 0.0 });
}

fn room(w: &mut World) -> AreaBuilder {
    let mut b = AreaBuilder::new("chamber", "The Ascension Chamber");
    b.a.env = Env {
        sun_dir: v3(0.74, 0.50, 0.26).normalize(),
        sun: v3(0.88, 0.94, 1.0) * 12.0,
        sky: true,
        zenith: v3(0.30, 0.40, 0.56) * 1.7,
        horizon: v3(0.62, 0.68, 0.76) * 1.7,
        glow: v3(0.7, 0.76, 0.85) * 0.5,
        ground: v3(0.22, 0.23, 0.25),
        ambient_up: v3(0.11, 0.12, 0.14),
        ambient_down: v3(0.085, 0.080, 0.075),
        mist: v3(0.10, 0.11, 0.125),
        mist_density: 0.0025,
        mist_height: 60.0,
        exposure: 3.6,
        shafts: 0.0048,
        shaft_range: 40.0,
        shadow_range: 40.0,
        wind: 0.04,
        echo: 0.9,
        weather: 0.08,
        motes: 1.0,
        ..Default::default()
    };
    b.a.probes = Some((v3(-A + 0.4, 0.3, C.z - A + 0.4), v3(A - 0.4, NECK - 1.6, C.z + A - 0.4), 1.9));
    shell(&mut b);
    engine(w, &mut b);
    furniture(w, &mut b);
    super::nods::seclusion(&mut b, inward(11.0, A, 0.0), Hole { x: 1.02, w: 1.5, sill: 0.62, spring: 2.7, rise: 1.15 });
    b.portal("library", Iso::yaw(Vec3::ZERO, PI), GREAT_DOOR);
    hatch(&mut b, "up", NECK, true);
    b.opening("into the chamber", &[v3(0.0, 0.0, -0.3), v3(0.0, 0.0, -3.0)]);
    // The gate moves, so going through it is left to the playthrough.
    b.opening("up to the gate", &[v3(0.0, 0.0, -6.0), v3(0.0, 0.0, -9.1)]);
    b.opening("round the car, one way", &[v3(3.4, 0.0, -7.7), C + v3(4.3, 0.0, 0.0), C + v3(2.4, 0.0, -4.6), C + v3(0.0, 0.0, -5.2)]);
    b.opening("round the car, the other", &[v3(-3.4, 0.0, -8.0), C + v3(-4.3, 0.0, 0.0), C + v3(-2.4, 0.0, -4.6)]);
    b.a.spawn = Iso::yaw(v3(0.0, 0.0, -1.8), 0.0);
    b.a.floor = -5.0;
    b.a.triggers.push(Trigger { id: "chamber", center: v3(0.0, 1.5, -2.4), half: v3(3.0, 2.5, 1.2), text: "A round room, with an engine built into the walls of it, and in the middle a gilded cage. Nothing here is moving.", checkpoint: true });
    w.echoes.push(Echo { id: "attendant", area: 0, pos: desk_echo(), lines: &[
        "\"Going up, sir.\"",
        "\"No, sir. Only the one direction, now. You had the other one taken off the dial.\"",
        "\"Very good, sir.\"",
    ] });
    b
}

fn desk_echo() -> Vec3 {
    inward(7.0, 8.6, 1.5).p
}

/// Everything from the great door of the library to the First Landing.
pub fn build() -> World {
    let mut w = World { name: "chamber", ..Default::default() };
    let rooms = [room(&mut w), ascent::shaft(&mut w), ascent::forest(&mut w), ascent::stars(&mut w), landing::landing(&mut w)];
    cars(&mut w);
    w.areas.extend(rooms.map(|b| b.finish()));
    w.link((0, "up"), (1, "down"));
    w.link((1, "forest ahead"), (2, "ahead"));
    w.link((1, "forest aside"), (2, "aside"));
    w.link((1, "up"), (3, "down"));
    w.link((3, "up"), (4, "down"));
    w
}

/// Where a wall-hung thing of the chamber goes, for the other files.
pub fn on_wall(p: Vec3, n: Vec3) -> Iso {
    facing(p, n)
}
