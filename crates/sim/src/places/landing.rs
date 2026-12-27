//! Milestone 4, last part: up through cloud to the First Landing, and one
//! ordinary door.

use super::ascent::{carpet, chair, papered};
use super::lodging::fittings;
use super::chamber::{hatch, pen, pen_gate, rails, sill, C, HATCH, SH, TOP};
use super::gothic::{shade, Tint};
use super::stacks::{self, OAK};
use super::{figures, props, tower};
use crate::geo::*;
use crate::level::*;
use crate::rng::Rng;
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const STONE: Tint = [0.88, 0.84, 0.77];
const BLACK: Tint = [0.24, 0.225, 0.215];
/// The terrace is an oval round here, this far across each way.
const MID: Vec3 = Vec3::new(0.0, TOP, -1.5);
const RX: f32 = 9.6;
const RZ: f32 = 14.6;
/// Foot of the wall with the door in it. The door faces the lift.
pub const DOOR: Vec3 = Vec3::new(0.0, TOP, 7.4);
/// Half the hole the car comes up through: a shade less than the shaft, so that
/// the railing round it has something to stand on.
const PIT: f32 = SH - 0.05;
/// How far up the cloud comes.
const CLOUD: f32 = 324.0;

fn oval(a: f32, k: f32) -> Vec3 {
    MID + v3(a.sin() * RX * k, 0.0, a.cos() * RZ * k)
}
fn within(p: Vec2, k: f32) -> bool {
    let d = p - v2(MID.x, MID.z);
    (d.x / (RX * k)).powi(2) + (d.y / (RZ * k)).powi(2) < 1.0
}

/// Smooth bumps, repeatable, about -1..1.
fn bumps(p: Vec3, seed: f32) -> f32 {
    let mut s = 0.0;
    let mut k = 1.0;
    let mut a = 0.55;
    for i in 0..4 {
        let o = seed + 1.7 * i as f32;
        s += a * ((p.x * k + o).sin() * (p.y * k * 1.3 + o * 2.1).cos() + (p.z * k * 1.1 - o).sin() * (p.x * k * 0.7 + o * 0.6).cos()) * 0.8;
        k *= 2.03;
        a *= 0.55;
    }
    s
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A piece of somewhere, hanging in the air: grass on top, and under it rock
/// that comes to a point. `at` is the middle of the top.
fn island(g: &mut Geo, at: Vec3, r: Vec2, deep: f32, seed: f32, fine: usize) {
    let rim = |a: f32| 1.0 + 0.16 * (a * 2.0 + seed).sin() + 0.09 * (a * 5.0 - seed * 1.3).sin() + 0.05 * (a * 9.0 + seed * 2.0).cos();
    let put = |t: f32, a: f32| {
        // t runs from the middle of the top (0), over the rim (1), to the point (2).
        let dir = v3(a.sin() * r.x, 0.0, a.cos() * r.y) * rim(a);
        let m = r.min_element();
        if t <= 1.0 {
            let q = dir * t;
            q + Vec3::Y * (m * 0.05 * (1.0 - t * t) + m * 0.022 * bumps(q / m * 3.0, seed) * (1.0 - t).min(0.35) - m * 0.10 * t.powi(12))
        } else {
            let d = t - 1.0;
            let w = (1.0 - d.powf(0.80)).max(0.0) + 0.10 * (d * PI).sin();
            let q = dir * w;
            let y = -m * 0.10 - deep * d;
            // Ribs and hollows that deepen on the way down, and ledges where
            // the harder beds stick out.
            let rib = |k: f32, o: f32| 1.0 - (a * k + seed * o + 0.8 * (y / m * 2.0 + seed).sin()).sin().abs() * 1.6;
            let ribs = 0.20 * rib(2.5, 1.0) + 0.13 * rib(5.5, 2.3) + 0.07 * rib(11.5, 0.7);
            let bed = (y / m * 2.6 + 0.25 * (a * 2.0 + seed).sin()).rem_euclid(1.0);
            let ledge = 0.10 * smooth((bed - 0.55) / 0.12) * (1.0 - smooth((bed - 0.86) / 0.14)) + 0.05 * (y / m * 9.0 + seed).sin();
            let b = bumps(v3(dir.x * 2.6, y * 1.7, dir.z * 2.6) / m, seed);
            let on = (d * 6.0).min(1.0);
            q * (1.0 + on * (ribs + ledge + 0.16 * b)) + Vec3::Y * (y + deep * 0.16 * ribs * d * (1.0 - d) * 4.0 + m * 0.06 * b * on)
        }
    };
    let (nu, nv) = (fine, fine * 2);
    g.at(at, |g| {
        for part in 0..2 {
            if part == 0 { g.mat(Mat::Ground, [0.95, 0.05, 0.0]) } else { g.mat(Mat::Rock, [0.86, 0.80, 0.72]) };
            let n = if part == 0 { nu / 2 } else { nu };
            g.sheet(n, nv, |i, j| {
                let t = if part == 0 { i as f32 / n as f32 } else { 1.0 + i as f32 / n as f32 };
                let a = TAU * j as f32 / nv as f32;
                let e = 0.012;
                let (t0, t1) = if part == 0 { ((t - e).max(0.02), (t + e).min(1.0)) } else { ((t - e).max(1.0), (t + e).min(1.985)) };
                let tt = t.clamp(0.02, 1.985);
                let n = (put(tt, a + e) - put(tt, a - e)).cross(put(t1, a) - put(t0, a));
                let n = -n.normalize_or(if part == 0 { Vec3::NEG_Y } else { Vec3::Y });
                let p = put(t, a);
                (p, n, v2(p.x + p.y * 0.3, p.z + p.y))
            });
        }
        let m = r.min_element();
        let mut k = Rng::new((seed * 1000.0) as u64);
        // Smaller points hanging beside the main one.
        for i in 0..9 {
            let a = i as f32 * 2.399 + seed;
            let t = 1.0 + k.range(0.12, 0.62);
            let from = put(t, a) * v3(0.82, 1.0, 0.82) + Vec3::Y * m * 0.12;
            let (wide, long) = (m * k.range(0.10, 0.20), deep * k.range(0.22, 0.42));
            let o = k.f() * 9.0;
            let (rows, cols) = (fine / 4, fine / 3);
            g.mat(Mat::Rock, shade([0.86, 0.80, 0.72], k.range(0.85, 1.05)));
            g.loft(rows + 1, Vec3::X, false, false, cols, |i| from - Vec3::Y * long * i as f32 / rows as f32 + v3((i as f32 * 0.7 + o).sin(), 0.0, (i as f32 * 0.9 + o).cos()) * wide * 0.08, |i, j| {
                let (t, b) = (i as f32 / rows as f32, TAU * j as f32 / cols as f32);
                let w = (1.0 - t.powf(1.15)) * (1.0 + 0.22 * (b * 3.0 + o + t * 2.0).sin() + 0.12 * (b * 7.0 - o).sin() + 0.10 * (t * 17.0 + o).sin());
                Vec2::from_angle(b) * wide * w.max(0.0)
            });
        }
        // Turf hanging over the edge, and roots below it.
        let n = if fine > 40 { 900 } else { 260 };
        for _ in 0..n {
            let a = k.f() * TAU;
            let p = put(0.985, a);
            let out = v3(a.sin(), 0.0, a.cos());
            let side = v3(out.z, 0.0, -out.x);
            let l = k.range(0.25, 1.0) * (m * 0.075).max(0.35);
            let w = l * 0.16;
            g.mat(Mat::Grass, shade([0.24, 0.25, 0.10], k.range(0.5, 1.2)));
            let tip = p + out * l * 0.30 - Vec3::Y * l + side * k.s() * l * 0.3;
            let i = [p - side * w - out * 0.05, p + side * w - out * 0.05, tip].map(|q| g.vert(q, (out + Vec3::Y * 0.5).normalize(), Vec2::ZERO));
            g.index3(i[0], i[1], i[2]);
        }
        for _ in 0..if fine > 40 { 40 } else { 14 } {
            let a = k.f() * TAU;
            let from = put(1.0 + k.range(0.06, 0.40), a);
            let l = deep * k.range(0.08, 0.26);
            let o = k.f() * 9.0;
            let p: Vec<Vec3> = (0..=7).map(|i| { let t = i as f32 / 7.0; from + v3((o + t * 5.0).sin() * 0.10, -t, (o * 1.7 + t * 4.0).cos() * 0.10) * l }).collect();
            g.mat(Mat::Bark, [0.24, 0.19, 0.15]);
            g.sweep(&ngon(5, (m * 0.006).max(0.018), 0.0), &p, Vec3::X, false, false);
        }
    });
}

/// A round-headed tree seen from a long way off.
fn far_tree(g: &mut Geo, r: &mut Rng, at: Vec3, h: f32) {
    g.mat(Mat::Bark, [0.30, 0.25, 0.20]);
    g.bar(at - Vec3::Y * h * 0.06, at + Vec3::Y * h * 0.55, h * 0.035, h * 0.018, 6);
    let tone = r.range(0.7, 1.2);
    for k in 0..5 {
        let a = 2.4 * k as f32 + r.f();
        let c = at + v3(a.cos() * h * 0.17, h * (0.52 + 0.10 * k as f32), a.sin() * h * 0.17);
        let s = h * r.range(0.17, 0.26);
        let n = 60;
        for _ in 0..n {
            let d = v3(r.s(), r.s() * 0.8, r.s()).normalize_or(Vec3::Y);
            let q = c + d * s * r.range(0.8, 1.05);
            let e = d.any_orthonormal_vector();
            let e = Quat::from_axis_angle(d, r.f() * TAU) * e;
            let f = d.cross(e);
            let l = h * 0.055;
            g.mat(Mat::Grass, [0.17 * tone, 0.24 * tone, 0.07 * tone]);
            g.open = 0.5 + 0.5 * (0.5 + 0.5 * d.y);
            let i = [q - e * l, q - f * l * 0.7, q + e * l, q + f * l * 0.7].map(|p| g.vert(p, d, Vec2::ZERO));
            g.index3(i[0], i[1], i[2]);
            g.index3(i[0], i[2], i[3]);
        }
    }
    g.open = 1.0;
}

/// The other islands, and the things people left on them.
fn archipelago(b: &mut AreaBuilder) {
    let mut r = Rng::new(1712);
    let list: [(Vec3, f32, usize); 10] = [
        (v3(-30.0, 333.0, -44.0), 7.5, 0),
        (v3(38.0, 336.5, -62.0), 11.0, 1),
        (v3(-86.0, 347.0, -118.0), 19.0, 2),
        (v3(17.0, 330.0, -128.0), 9.0, 3),
        (v3(118.0, 362.0, -176.0), 25.0, 4),
        (v3(-205.0, 339.0, -330.0), 52.0, 5),
        (v3(300.0, 342.0, -430.0), 66.0, 6),
        (v3(-62.0, 338.0, 52.0), 14.0, 1),
        (v3(74.0, 346.0, 88.0), 21.0, 2),
        (v3(14.0, 335.0, 96.0), 8.0, 3),
    ];
    for (k, (at, m, what)) in list.into_iter().enumerate() {
        let name = ["island with a house", "island with arches", "island with a chapel", "island with a stair", "island with a wood", "island with a village", "island with nothing", "island behind", "chapel behind", "stair behind"][k];
        b.ghost(name, Support::Floats, |g| {
            let seed = 3.1 * k as f32 + 0.7;
            island(g, at, v2(m, m * r.range(0.75, 1.1)), m * r.range(1.0, 1.5), seed, if k < 4 { 40 } else { 32 });
            let top = at + Vec3::Y * m * 0.035;
            let trees = [3usize, 5, 6, 1, 22, 26, 14, 5, 6, 1][k];
            for _ in 0..trees {
                let (a, d) = (r.f() * TAU, m * r.range(0.30, 0.78));
                let tall = (m * 0.42).clamp(3.0, 9.0) * r.range(0.7, 1.2);
                far_tree(g, &mut r, top + v3(a.cos() * d, -m * 0.02, a.sin() * d), tall);
            }
            let glow = |g: &mut Geo| { g.mat(Mat::Glow, [1.0, 0.62, 0.26]); };
            let house = |g: &mut Geo, p: Vec3, yaw: f32, s: f32, lit: bool| g.place(p, Quat::from_rotation_y(yaw), |g| g.with(Affine3A::from_scale(Vec3::splat(s)), |g| {
                g.mat(Mat::Plaster, [0.86, 0.81, 0.71]);
                g.boxy(v3(-1.9, -0.5, -1.4), v3(1.9, 2.3, 1.4));
                for e in [-1.0f32, 1.0] {
                    g.tri(v3(e * 1.9, 2.3, e * 1.4), v3(e * 1.9, 2.3, -e * 1.4), v3(e * 1.9, 3.7, 0.0));
                }
                g.mat(Mat::Slate, [0.48, 0.42, 0.40]);
                for e in [-1.0f32, 1.0] {
                    let (a, c) = (v3(2.15, 2.12, e * 1.62), v3(2.15, 3.76, 0.0));
                    let (l, m) = (v3(-2.15, a.y, a.z), v3(-2.15, c.y, 0.0));
                    if e > 0.0 { g.quad(l, a, c, m) } else { g.quad(a, l, m, c) };
                }
                g.mat(Mat::Rubble, [0.7, 0.62, 0.55]);
                g.boxy(v3(1.0, 2.8, -0.3), v3(1.5, 4.4, 0.3));
                if lit { glow(g) } else { g.mat(Mat::Ash, [0.06, 0.05, 0.06]); }
                for (x, y) in [(-1.1f32, 0.9f32), (1.1, 0.9)] {
                    g.boxy(v3(x - 0.27, y, 1.39), v3(x + 0.27, y + 0.75, 1.42));
                    g.boxy(v3(x - 0.27, y, -1.42), v3(x + 0.27, y + 0.75, -1.39));
                }
                g.mat(Mat::Panel, shade(OAK, 0.8));
                g.boxy(v3(-0.4, -0.2, 1.38), v3(0.4, 1.75, 1.43));
            }));
            match what {
                0 => {
                    house(g, top + v3(0.4, 0.05, 0.0), 0.7, 1.0, true);
                    // Washing on a line.
                    g.mat(Mat::Wood, shade(OAK, 1.0));
                    let (p, q) = (top + v3(-4.4, 0.0, 2.4), top + v3(-1.6, 0.0, 4.3));
                    for e in [p, q] {
                        g.bar(e - Vec3::Y * 0.4, e + Vec3::Y * 1.9, 0.05, 0.04, 6);
                    }
                    for i in 0..5 {
                        let (s, t) = ((i as f32 + 0.15) / 5.0, (i as f32 + 0.85) / 5.0);
                        let (a, c) = (p.lerp(q, s) + Vec3::Y * 1.8, p.lerp(q, t) + Vec3::Y * 1.8);
                        let drop = Vec3::Y * [0.9, 0.6, 1.1, 0.5, 0.8][i];
                        g.mat(Mat::Cloth, [[0.92, 0.90, 0.85], [0.35, 0.45, 0.62], [0.92, 0.90, 0.85], [0.60, 0.20, 0.17], [0.88, 0.82, 0.62]][i]);
                        g.quad(a - drop, c - drop, c, a);
                        g.quad(c - drop, a - drop, a, c);
                    }
                }
                1 => g.at(top - Vec3::Y * 0.3, |g| {
                    // Five arches of an aqueduct that went somewhere.
                    g.place(v3(0.0, 0.0, 0.0), Quat::from_rotation_y(0.5), |g| {
                        g.mat(Mat::Rubble, [0.86, 0.80, 0.70]);
                        let s = m / 11.0;
                        let holes: Vec<Hole> = (0..4).map(|i| Hole { x: (-6.0 + 4.0 * i as f32) * s, w: 2.9 * s, sill: 0.0, spring: 4.0 * s, rise: 1.0 }).collect();
                        let ruin = |x: f32| (6.6 - ((x / s - 5.0).max(0.0)) * 0.9 - 0.25 * (x * 2.3).sin()) * s;
                        g.wall_top(-8.2 * s, 7.9 * s, 0.0, 1.3 * s, &holes, &ruin, 30);
                    });
                }),
                2 => g.place(top - Vec3::Y * 0.4, Quat::from_rotation_y(2.4), |g| g.with(Affine3A::from_scale(Vec3::splat(m / 16.0)), |g| {
                    g.mat(Mat::Ashlar, STONE);
                    g.boxy(v3(-2.4, 0.0, -5.0), v3(2.4, 5.2, 4.0));
                    g.boxy(v3(-1.7, 0.0, 4.0), v3(1.7, 9.5, 7.4));
                    g.mat(Mat::Slate, [0.42, 0.40, 0.44]);
                    for e in [-1.0f32, 1.0] {
                        let (a, c) = (v3(e * 2.8, 4.9, 4.0), v3(0.0, 9.0, 4.0));
                        let (l, n) = (v3(a.x, a.y, -5.2), v3(0.0, 9.0, -5.2));
                        if e > 0.0 { g.quad(a, l, n, c) } else { g.quad(l, a, c, n) };
                    }
                    g.mat(Mat::Ashlar, STONE);
                    g.tri(v3(2.4, 5.2, -5.0), v3(-2.4, 5.2, -5.0), v3(0.0, 8.9, -5.0));
                    g.mat(Mat::Slate, [0.42, 0.40, 0.44]);
                    g.at(v3(0.0, 9.5, 5.7), |g| g.taper(&[v2(-2.0, -2.0), v2(2.0, -2.0), v2(2.0, 2.0), v2(-2.0, 2.0)], 0.0, 9.0, 0.01, Vec2::ZERO));
                    g.mat(Mat::Ash, [0.05, 0.045, 0.05]);
                    for e in [-1.0f32, 1.0] {
                        for k in 0..3 {
                            let z = -3.6 + 2.6 * k as f32;
                            g.boxy(v3(e * 2.42 - 0.02, 1.6, z - 0.35), v3(e * 2.42 + 0.02, 4.0, z + 0.35));
                        }
                    }
                    g.boxy(v3(-0.5, 6.6, 7.39), v3(0.5, 8.6, 7.43));
                })),
                3 => g.place(top - Vec3::Y * 0.3, Quat::from_rotation_y(0.4), |g| {
                    // A stone stair that goes up and out over the edge, and stops.
                    let s = m / 9.0;
                    for k in 0..26 {
                        let (y, z) = (0.30 * k as f32 * s, (3.0 - 0.42 * k as f32) * s);
                        g.mat(Mat::Carved, shade(STONE, if k % 2 == 0 { 1.0 } else { 0.92 }));
                        g.boxy(v3(-1.1 * s, y - 0.55 * s, z - 0.46 * s), v3(1.1 * s, y + 0.30 * s, z));
                    }
                    g.mat(Mat::Rubble, STONE);
                    g.boxy(v3(-0.9 * s, -0.5, -4.0 * s), v3(0.9 * s, 4.1 * s, -2.6 * s));
                }),
                5 => {
                    for k in 0..15 {
                        let (a, d) = (2.4 * k as f32, m * 0.10 * (k as f32).sqrt() * 1.35);
                        house(g, top + v3(a.cos() * d, -0.2, a.sin() * d), r.f() * TAU, r.range(1.3, 1.9), k % 3 != 1);
                    }
                }
                _ => {}
            }
        }).far = k >= 2;
    }
}

/// The other spire. Nobody says what it is.
fn other(b: &mut AreaBuilder) {
    let tip = v3(640.0, 452.0, 1900.0);
    b.ghost("the other spire", Support::Floats, |g| g.place(tip, Quat::from_rotation_x(PI), |g| {
        // Upside down, so that here "up" is towards the point of it, at 0.
        let mut r = Rng::new(217);
        let (mut y, mut h, mut turn) = (-46.0f32, 42.0f32, 0.0f32);
        g.mat(Mat::Carved, shade(tower::STONE, 0.9));
        g.at(v3(0.0, -46.0, 0.0), |g| g.taper(&ngon(10, 7.0, 0.0), 0.0, 60.0, 0.02, Vec2::ZERO));
        for i in 0..13 {
            let wide = 9.0 + 0.150 * (-(y - h) - 46.0);
            let near = y > -1500.0;
            let base = if near { 400.0 } else { 2400.0 };
            g.at(v3(0.0, y - h - base, 0.0), |g| tower::tier(g, &tower::Tier { y0: base, y1: base + h, r: wide, turn, bays: 10 }, 40 + i, false));
            y -= h;
            h *= r.range(1.22, 1.38);
            turn += TAU / 10.0 * r.range(0.14, 0.30);
        }
    })).far = true;
}

fn terrace(w: &mut World, b: &mut AreaBuilder) {
    // Most of the landing stands on an island of its own. The lift comes up
    // beside it, inside a stone shelf.
    b.solid("the landing's island", Support::Floats, |g| {
        island(g, v3(0.0, TOP - 0.62, 3.4), v2(9.4, 9.8), 15.0, 2.2, 72);
    });
    b.solid("terrace", Support::Shell, |g| {
        g.split = 3.0;
        // From the square the car comes up through, out to the oval.
        let n = 96;
        let square = |a: f32| { let d = v2(a.sin(), a.cos()); let k = PIT / d.abs().max_element(); v3(C.x + d.x * k, TOP, C.z + d.y * k) };
        // The oval as seen from the lift, so that lines across the shelf never cross.
        let edge = |a: f32| {
            let d = v2(a.sin() / RX, a.cos() / RZ);
            let o = v2((C.x - MID.x) / RX, (C.z - MID.z) / RZ);
            let (p, q, s) = (d.length_squared(), o.dot(d), o.length_squared() - 1.0);
            let t = (-q + (q * q - p * s).sqrt()) / p;
            v3(C.x + a.sin() * t, TOP, C.z + a.cos() * t)
        };
        // Denser towards the lift's corners, whose angles must be hit exactly.
        for (y, up) in [(-0.012f32, true), (-0.62, false)] {
            g.mat(Mat::Slate, [0.46, 0.44, 0.42]);
            for k in 0..n {
                let (a, c) = (TAU * k as f32 / n as f32, TAU * (k + 1) as f32 / n as f32);
                for i in 0..8 {
                    let (s, t) = ((i as f32 / 8.0).powi(2), ((i + 1) as f32 / 8.0).powi(2));
                    let o = Vec3::Y * y;
                    let q = [square(a).lerp(edge(a), s) + o, square(a).lerp(edge(a), t) + o, square(c).lerp(edge(c), t) + o, square(c).lerp(edge(c), s) + o];
                    if up { g.quad(q[0], q[1], q[2], q[3]) } else { g.quad(q[3], q[2], q[1], q[0]) };
                }
            }
        }
        // Inside of the hole.
        for k in 0..4 {
            g.place(C, Quat::from_rotation_y(FRAC_PI_2 * k as f32), |g| g.quad(v3(PIT, TOP - 0.62, PIT), v3(-PIT, TOP - 0.62, PIT), v3(-PIT, TOP, PIT), v3(PIT, TOP, PIT)));
        }
        g.split = 1e9;
    });
    b.solid("terrace edge", Support::Fixed, |g| {
        let p: Vec<Vec3> = (0..120).map(|i| oval(-TAU * i as f32 / 120.0, 1.0)).collect();
        g.mat(Mat::Carved, STONE);
        // x is outwards going this way round.
        g.sweep(&[v2(-0.75, -0.30), v2(0.05, -0.64), v2(0.14, -0.60), v2(0.20, -0.42), v2(0.12, -0.34), v2(0.26, -0.20), v2(0.30, -0.10), v2(0.28, 0.0), v2(-0.75, 0.004)].map(|q| v2(-q.x, q.y)).iter().rev().copied().collect::<Vec<_>>(), &p, Vec3::Y, true, false);
    });
    b.solid("terrace flags", Support::Rests, |g| {
        let mut r = Rng::new(80);
        let mut z = MID.z - RZ;
        while z < MID.z + RZ {
            let d = r.range(0.70, 1.0);
            let mut x = -RX - r.f();
            while x < RX {
                let l = r.range(0.8, 1.5);
                let q = [v2(x, z), v2(x + l, z), v2(x + l, z + d), v2(x, z + d)];
                let hole = x + l > C.x - SH - 0.25 && x < C.x + SH + 0.25 && z + d > C.z - SH - 0.25 && z < C.z + SH + 0.25;
                if !hole && q.iter().all(|p| within(*p, 0.955)) {
                    g.mat(if r.chance(0.25) { Mat::Marble } else { Mat::Slate }, shade([0.80, 0.76, 0.69], r.range(0.70, 1.10)));
                    let (e, y) = (0.007, TOP - 0.004 * r.f());
                    g.quad(v3(x + e, y, z + d - e), v3(x + l - e, y, z + d - e), v3(x + l - e, y, z + e), v3(x + e, y, z + e));
                }
                x += l;
            }
            z += d;
        }
    });
    // Brackets under the shelf.
    b.solid("brackets", Support::Fixed, |g| {
        g.mat(Mat::Carved, shade(STONE, 0.9));
        for x in [-3.1f32, 3.1] {
            let q: Vec<Vec3> = (0..=12).map(|i| { let a = FRAC_PI_2 * i as f32 / 12.0; v3(x, TOP - 0.55 - 6.0 * (1.0 - a.cos()), -15.4 + 9.8 * a.sin()) }).collect();
            g.sweep(&[v2(-0.30, -0.42), v2(0.30, -0.42), v2(0.30, 0.42), v2(-0.30, 0.42)], &q, Vec3::Y, false, true);
        }
    });
    // Balustrade.
    let k = 0.955;
    let mut one = Geo::default();
    one.mat(Mat::Carved, shade(STONE, 1.05));
    one.lathe(&[v2(0.085, 0.14), v2(0.085, 0.18), v2(0.055, 0.21), v2(0.050, 0.25), v2(0.090, 0.38), v2(0.095, 0.46), v2(0.060, 0.64), v2(0.045, 0.76), v2(0.060, 0.80), v2(0.080, 0.83), v2(0.080, 0.90)], 12);
    b.ghost("balustrade", Support::Rests, |g| {
        let ring = |y: f32| -> Vec<Vec3> { (0..120).map(|i| oval(-TAU * i as f32 / 120.0, k) + Vec3::Y * y).collect() };
        g.mat(Mat::Carved, shade(STONE, 1.02));
        g.sweep(&[v2(-0.15, 0.0), v2(0.15, 0.0), v2(0.15, 0.12), v2(0.12, 0.15), v2(-0.12, 0.15), v2(-0.15, 0.12)], &ring(-0.01), Vec3::Y, true, false);
        g.sweep(&[v2(-0.13, 0.0), v2(0.13, 0.0), v2(0.18, 0.05), v2(0.18, 0.11), v2(0.12, 0.16), v2(-0.12, 0.16), v2(-0.18, 0.11), v2(-0.18, 0.05)], &ring(0.89), Vec3::Y, true, false);
        // Balusters at even steps along the oval.
        let mut at = 0.0f32;
        let mut n = 0;
        while at < TAU - 0.015 {
            let p = oval(at, k);
            let next = v2(at.cos() * RX, at.sin() * RZ).length() * k;
            if n % 9 == 0 {
                let q = Quat::from_rotation_y((at.sin() / RX).atan2(at.cos() / RZ));
                g.place(p, q, |g| {
                    g.mat(Mat::Carved, shade(STONE, 1.05));
                    g.bevel(v3(-0.21, 0.0, -0.21), v3(0.21, 1.10, 0.21), 0.025);
                    g.bevel(v3(-0.26, 1.09, -0.26), v3(0.26, 1.18, 0.26), 0.03);
                    g.lathe(&[v2(0.16, 1.18), v2(0.08, 1.23), v2(0.07, 1.27)], 16);
                    g.at(v3(0.0, 1.42, 0.0), |g| g.with(Affine3A::from_scale(Vec3::splat(0.165)), |g| figures::ball(g, 20)));
                });
            } else {
                g.at(p, |g| g.add(&one.mesh));
            }
            n += 1;
            at += 0.36 / next;
        }
    }).shadowless = false;
    b.rough("balustrade, roughly", Support::Rests, |g| {
        let p: Vec<Vec3> = (0..80).map(|i| oval(-TAU * i as f32 / 80.0, k)).collect();
        g.mat(Mat::Carved, STONE);
        g.sweep(&[v2(-0.18, -0.02), v2(0.18, -0.02), v2(0.18, 1.12), v2(-0.18, 1.12)], &p, Vec3::Y, true, false);
    });

    // ---- The lift's end ----
    b.solid("landing rails", Support::Fixed, |g| {
        rails(g, HATCH, TOP + 4.5);
        // Shoes that hold them to the edge of the terrace.
        g.mat(Mat::Iron, BLACK);
        for k in 0..4 {
            g.at(C, |g| g.turn(TAU * (k as f32 + 0.5) / 4.0, |g| g.bevel(v3(-0.16, TOP - 0.50, 2.95), v3(0.16, TOP - 0.12, 3.25), 0.02)));
        }
    });
    b.solid("landing railing", Support::Rests, |g| pen(g, TOP));
    sill(b, TOP);
    pen_gate(w, "landing-gate", 4, TOP, "car-top");
    b.solid("wheelhead", Support::Fixed, |g| g.at(C + Vec3::Y * TOP, |g| {
        let r = 2.03;
        g.mat(Mat::Iron, BLACK);
        for k in 0..4 {
            g.turn(FRAC_PI_2 * k as f32, |g| {
                g.bevel(v3(-r - 0.10, 4.42, r - 0.02), v3(r + 0.10, 4.62, r + 0.14), 0.02);
                let p: Vec<Vec3> = (0..=10).map(|i| { let t = FRAC_PI_2 * i as f32 / 10.0; v3((r + 0.05) * t.cos(), 4.6 + 1.5 * t.sin(), (r + 0.05) * t.cos()) }).collect();
                g.sweep(&[v2(-0.045, -0.045), v2(0.045, -0.045), v2(0.045, 0.045), v2(-0.045, 0.045)], &p, v3(1.0, 0.0, -1.0).normalize(), false, true);
            });
        }
        g.mat(Mat::Gilt, props::BRASS);
        g.lathe(&[v2(0.0, 5.95), v2(0.16, 6.0), v2(0.22, 6.10), v2(0.12, 6.22), v2(0.05, 6.30), v2(0.05, 6.55), v2(0.12, 6.62), v2(0.05, 6.70), v2(0.03, 7.4), v2(0.0, 7.5)], 20);
        for k in 0..8 {
            g.turn(TAU * k as f32 / 8.0, |g| g.place(v3(0.0, 6.62, 0.10), Quat::from_rotation_x(0.35), |g| g.taper(&[v2(-0.05, -0.012), v2(0.05, -0.012), v2(0.05, 0.012), v2(-0.05, 0.012)], 0.0, 0.42, 0.1, Vec2::ZERO)));
        }
    }));
}

fn seven_twelve(w: &mut World, b: &mut AreaBuilder) {
    let at = Iso::yaw(DOOR, PI);
    let (half, high) = (1.75, 2.85);
    b.solid("a piece of wall", Support::Rests, |g| g.place(at.p, at.q, |g| {
        papered(g, -half, half, high, &[(-0.61, 0.61)]);
        // Its edges and back: studs, laths, and plaster squeezed between them.
        g.mat(Mat::Plaster, [0.66, 0.63, 0.57]);
        g.boxy(v3(-half + 0.01, 2.105, -0.13), v3(half - 0.01, high, 0.001));
        for s in [-1.0f32, 1.0] {
            g.boxy(v3((s * 0.50).min(s * (half - 0.01)), 0.0, -0.13), v3((s * 0.50).max(s * (half - 0.01)), 2.14, 0.001));
        }
        g.mat(Mat::Wood, [0.62, 0.50, 0.36]);
        let mut r = Rng::new(712);
        for k in 0..58 {
            let y = 0.03 + 0.048 * k as f32;
            let (l, m) = (half + 0.02 * r.s(), half + 0.02 * r.s());
            g.boxy(v3(-l, y, -0.140), v3(m, y + 0.034, -0.128));
        }
        for k in 0..6 {
            let x = -half + 0.05 + (2.0 * half - 0.10) * k as f32 / 5.0;
            g.boxy(v3(x - 0.045, 0.0, -0.235), v3(x + 0.045, high, -0.138));
        }
        for y in [0.0f32, high - 0.05] {
            g.boxy(v3(-half, y, -0.236), v3(half, y + 0.05, -0.02));
        }
    }));
    b.solid("frame of 712", Support::Fixed, |g| g.place(at.p, at.q, |g| fittings::casing(g, fittings::CREAM)));
    // The door itself hangs on the other side of the wall, where there is a room.
    b.portal("712", at, fittings::DOORWAY);
    b.solid("a piece of floor", Support::Rests, |g| g.place(at.p, at.q, |g| {
        g.mat(Mat::Panel, shade(OAK, 0.55));
        for k in 0..14 {
            let x = -half + 2.0 * half * k as f32 / 14.0;
            g.bevel(v3(x + 0.003, -0.01, 0.02), v3(x + 2.0 * half / 14.0 - 0.003, 0.028, 2.15 + 0.14 * ((k * 5) % 7) as f32 / 6.0), 0.004);
        }
        carpet(g, v2(-1.28, 0.72), v2(1.28, 2.10), 0.033, None);
        g.mat(Mat::Cloth, [0.42, 0.33, 0.20]);
        g.bevel(v3(-0.40, 0.02, 0.20), v3(0.40, 0.050, 0.66), 0.010);
    }));
    b.solid("slippers", Support::Rests, |g| g.place(at.p, at.q, |g| {
        for e in [-1.0f32, 1.0] {
            g.at(v3(0.58 + e * 0.062, 0.028, 0.42), |g| {
                g.mat(Mat::Leather, [0.24, 0.16, 0.12]);
                g.with(Affine3A::from_scale(v3(0.048, 0.010, 0.130)), |g| g.at(v3(0.0, 1.0, 0.0), |g| figures::ball(g, 14)));
                g.mat(Mat::Cloth, [0.50, 0.13, 0.12]);
                g.with(Affine3A::from_scale(v3(0.046, 0.052, 0.072)), |g| g.at(v3(0.0, 0.6, -0.70), |g| figures::ball(g, 14)));
            });
        }
    }));
    let mut flame = Vec3::ZERO;
    b.solid("lamp by the door", Support::Fixed, |g| {
        let s = Iso::new(at.point(v3(-1.18, 1.88, 0.004)), at.q);
        g.place(s.p, s.q, |g| {
            flame = s.point(stacks::sconce(g));
            g.at(v3(0.0, 0.10, 0.26), |g| {
                g.mat(Mat::Wax, [0.98, 0.90, 0.74]);
                g.lathe(&[v2(0.050, 0.0), v2(0.075, 0.03), v2(0.085, 0.10), v2(0.075, 0.16), v2(0.100, 0.21)], 18);
                g.lathe(&[v2(0.096, 0.21), v2(0.071, 0.16), v2(0.081, 0.10), v2(0.071, 0.03), v2(0.046, 0.0)], 18);
            });
        });
    })
    .shadowless = true;
    w.wicks.push(WickDef { part: None, id: "landing-lamp".into(), area: 4, pos: flame, body: None, fuel: Fuel::Candle, lit: true, shadow: true, mesh: None });
    b.interact(Interact::on_door("seven-twelve", "Try the handle", Verb::Read("seven-twelve"), &at).until("room-ready"));
    w.rules.push(Rule { flag: "room-ready", when: vec![When::Read("seven-twelve")], text: "The steps go round the bed once more, and stop. Somebody says \"There.\" The card has been turned over.", keeps: true });
    b.interact(Interact::on_door("open-712", "Open the door", Verb::Set("door-712"), &at).after("room-ready").until("door-712"));
    w.rules.push(Rule { flag: "came-in", when: vec![When::Flag("door-712")], text: "There is nobody in there. The bed has been turned down, and the soup is hot.", keeps: true });
    b.interact(Interact::new("back-of-door", "Look at the back of it", Verb::Listen(&["Lath and plaster. Low down there is a line of pencil, in a hand you have read before: \"I looked round here first too. O.\""]), at.point(v3(0.0, 1.4, -0.24)), 0.7, 2.6).facing(at.dir(Vec3::NEG_Z)));
    b.interact(Interact::new("slippers", "Look at the slippers", Verb::Listen(&["Set side by side, heels to the wall, so that you could step straight into them. They are your size."]), at.point(v3(0.58, 0.08, 0.42)), 0.20, 2.3));

    // A table with a card on it, a chair, and a pot with something alive in it.
    let table = v3(-2.75, TOP, 5.6);
    b.solid("landing table", Support::Rests, |g| g.at(table, |g| {
        g.mat(Mat::Panel, shade(OAK, 0.85));
        g.lathe(&[v2(0.0, 0.70), v2(0.33, 0.70), v2(0.345, 0.715), v2(0.335, 0.735), v2(0.0, 0.738)], 40);
        g.lathe(&[v2(0.05, 0.12), v2(0.034, 0.20), v2(0.052, 0.34), v2(0.030, 0.48), v2(0.045, 0.62), v2(0.10, 0.70)], 18);
        for k in 0..3 {
            g.turn(TAU * k as f32 / 3.0, |g| g.sweep(&[v2(-0.018, -0.020), v2(0.018, -0.020), v2(0.018, 0.020), v2(-0.018, 0.020)], &[v3(0.0, 0.17, 0.02), v3(0.0, 0.15, 0.13), v3(0.0, 0.05, 0.24), v3(0.0, 0.018, 0.30)], Vec3::Y, false, true));
        }
    }));
    b.solid("the card", Support::Rests, |g| g.place(table + v3(0.03, 0.738, -0.05), Quat::from_rotation_y(2.7), |g| {
        g.mat(Mat::Paper, [0.95, 0.93, 0.86]);
        g.bevel(v3(-0.105, 0.0, -0.075), v3(0.105, 0.004, 0.075), 0.0015);
    }));
    b.interact(Interact::new("landing-card", "Read the card", Verb::Read("landing-card"), table + v3(0.03, 0.76, -0.05), 0.26, 2.4));
    b.solid("landing chair", Support::Rests, |g| g.place(table + v3(-0.72, 0.0, 0.25), Quat::from_rotation_y(2.5), chair));
    b.solid("geranium", Support::Rests, |g| g.at(v3(1.95, TOP, 6.55), |g| {
        g.mat(Mat::Rubble, [0.72, 0.38, 0.26]);
        g.lathe(&[v2(0.0, 0.0), v2(0.115, 0.0), v2(0.155, 0.22), v2(0.175, 0.22), v2(0.18, 0.28), v2(0.155, 0.28), v2(0.150, 0.24), v2(0.0, 0.24)], 26);
        let mut r = Rng::new(6);
        for _ in 0..60 {
            let (a, d) = (r.f() * TAU, 0.20 * r.f().sqrt());
            let p = v3(a.cos() * d, 0.30 + 0.16 * r.f(), a.sin() * d);
            g.mat(Mat::Leather, shade([0.20, 0.36, 0.13], r.range(0.7, 1.3)));
            g.place(p, Quat::from_euler(glam::EulerRot::XYZ, r.s() * 0.6, r.f(), r.s() * 0.6), |g| g.lathe(&[v2(0.0, -0.002), v2(0.02, -0.004), v2(0.046, 0.004), v2(0.046, 0.006), v2(0.02, -0.002), v2(0.0, 0.0)], 9));
        }
        for k in 0..5 {
            let a = 1.3 * k as f32;
            let p = v3(a.cos() * 0.11, 0.52 + 0.05 * (k % 3) as f32, a.sin() * 0.11);
            g.mat(Mat::Leather, [0.22, 0.34, 0.14]);
            g.bar(v3(p.x * 0.4, 0.25, p.z * 0.4), p, 0.004, 0.003, 5);
            for _ in 0..12 {
                g.mat(Mat::Cloth, [0.80, 0.13, 0.12]);
                let o = v3(r.s(), r.s(), r.s()).normalize_or(Vec3::Y) * 0.030;
                g.at(p + o, |g| g.with(Affine3A::from_scale(Vec3::splat(0.016)), |g| figures::ball(g, 6)));
            }
        }
    }));
    luggage(b);
    telescope(b);
    // The plate on a post, for people getting out.
    let post = v3(2.55, TOP, -8.3);
    let tip = Quat::from_rotation_y(-0.35) * Quat::from_rotation_y(PI) * Quat::from_rotation_x(-0.55);
    b.solid("landing notice", Support::Rests, |g| g.at(post, |g| {
        g.mat(Mat::Gilt, shade(props::BRASS, 0.8));
        g.lathe(&[v2(0.0, 0.0), v2(0.19, 0.0), v2(0.19, 0.03), v2(0.06, 0.07), v2(0.026, 0.13), v2(0.026, 0.60), v2(0.042, 0.64), v2(0.026, 0.68), v2(0.026, 1.02), v2(0.0, 1.02)], 18);
        g.place(v3(0.0, 1.06, 0.0), tip, |g| {
            g.mat(Mat::Gilt, shade(props::BRASS, 0.9));
            g.bevel(v3(-0.40, -0.18, -0.012), v3(0.40, 0.18, 0.012), 0.006);
        });
    }));
    for (text, y, size) in [("FIRST LANDING", 0.075f32, 0.080f32), ("GUESTS ARE ASKED NOT", -0.015, 0.048), ("TO LOOK FOR THE GROUND", -0.085, 0.048)] {
        b.a.signs.push(Sign { text, pose: Iso::new(post + v3(0.0, 1.06, 0.0) + tip * v3(0.0, y, 0.0135), tip), w: 0.76, h: 0.11, size, ink: [0.10, 0.07, 0.05], ..Default::default() });
    }
}

/// The hotel's brass trolley, with somebody's things on it.
fn luggage(b: &mut AreaBuilder) {
    let at = Iso::new(v3(4.1, TOP, 3.4), Quat::from_rotation_y(-0.75));
    b.solid("luggage trolley", Support::Rests, |g| g.place(at.p, at.q, |g| {
        let brass = shade(props::BRASS, 0.95);
        let (x, z) = (0.56f32, 0.31f32);
        g.mat(Mat::Panel, shade(OAK, 0.6));
        g.bevel(v3(-x, 0.20, -z), v3(x, 0.255, z), 0.012);
        carpet(g, v2(-x + 0.02, -z + 0.02), v2(x - 0.02, z - 0.02), 0.257, None);
        g.mat(Mat::Gilt, brass);
        g.sweep(&ngon(8, 0.021, 0.0), &[v3(-x, 0.235, -z), v3(x, 0.235, -z), v3(x, 0.235, z), v3(-x, 0.235, z)], Vec3::Y, true, false);
        for s in [-1.0f32, 1.0] {
            // A hoop at each end, and one bar from hoop to hoop.
            let p: Vec<Vec3> = (0..=16).map(|i| { let a = PI * i as f32 / 16.0; v3(s * (x - 0.02), 1.42 + 0.30 * a.sin(), -z * a.cos()) }).collect();
            let mut q = vec![v3(s * (x - 0.02), 0.22, -z)];
            q.extend(p);
            q.push(v3(s * (x - 0.02), 0.22, z));
            g.sweep(&ngon(10, 0.017, 0.0), &q, Vec3::X, false, true);
            g.at(v3(s * (x - 0.02), 1.76, 0.0), |g| g.with(Affine3A::from_scale(Vec3::splat(0.036)), |g| figures::ball(g, 12)));
            for t in [-1.0f32, 1.0] {
                g.mat(Mat::Leather, [0.10, 0.09, 0.09]);
                g.place(v3(s * (x - 0.09), 0.098, t * (z - 0.05)), Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.022), v2(0.085, -0.022), v2(0.098, -0.012), v2(0.098, 0.012), v2(0.085, 0.022), v2(0.0, 0.022)], 22));
                g.mat(Mat::Gilt, brass);
                g.place(v3(s * (x - 0.09), 0.098, t * (z - 0.05)), Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.030), v2(0.030, -0.028), v2(0.030, 0.028), v2(0.0, 0.030)], 14));
                g.bar(v3(s * (x - 0.09), 0.098, t * (z - 0.05)), v3(s * (x - 0.09), 0.215, t * (z - 0.05)), 0.014, 0.014, 8);
            }
        }
        g.bar(v3(-x + 0.02, 1.72, 0.0), v3(x - 0.02, 1.72, 0.0), 0.017, 0.017, 10);
        // A trunk, a case, a round box for a hat, and an umbrella.
        let case = |g: &mut Geo, c: Vec3, yaw: f32, h: Vec3, t: Tint, strap: Tint| g.place(c, Quat::from_rotation_y(yaw), |g| {
            g.mat(Mat::Leather, t);
            g.bevel(v3(-h.x, 0.0, -h.z), v3(h.x, h.y, h.z), 0.022);
            g.mat(Mat::Leather, strap);
            for s in [-0.52f32, 0.52] {
                g.bevel(v3(s * h.x - 0.022, -0.001, -h.z - 0.006), v3(s * h.x + 0.022, h.y + 0.006, h.z + 0.006), 0.004);
            }
            g.mat(Mat::Gilt, shade(brass, 0.8));
            for s in [-1.0f32, 1.0] {
                for t in [-1.0f32, 1.0] {
                    for y in [0.022f32, h.y - 0.022] {
                        g.at(v3(s * (h.x - 0.014), y, t * (h.z - 0.014)), |g| g.with(Affine3A::from_scale(Vec3::splat(0.028)), |g| figures::ball(g, 8)));
                    }
                }
                g.bevel(v3(s * 0.52 * h.x - 0.028, h.y * 0.62, h.z), v3(s * 0.52 * h.x + 0.028, h.y * 0.62 + 0.05, h.z + 0.012), 0.004);
            }
            g.bevel(v3(-0.035, h.y * 0.60, h.z - 0.004), v3(0.035, h.y * 0.60 + 0.06, h.z + 0.008), 0.004);
        });
        case(g, v3(-0.03, 0.258, 0.0), 0.03, v3(0.42, 0.36, 0.23), [0.30, 0.16, 0.09], [0.14, 0.08, 0.05]);
        case(g, v3(-0.08, 0.624, -0.02), -0.10, v3(0.31, 0.19, 0.19), [0.17, 0.23, 0.20], [0.42, 0.27, 0.14]);
        g.at(v3(-0.10, 0.820, -0.01), |g| {
            g.mat(Mat::Cloth, [0.78, 0.70, 0.58]);
            g.lathe(&[v2(0.0, 0.0), v2(0.165, 0.0), v2(0.165, 0.16), v2(0.0, 0.16)], 34);
            g.mat(Mat::Cloth, [0.42, 0.07, 0.07]);
            g.lathe(&[v2(0.172, 0.155), v2(0.172, 0.205), v2(0.165, 0.212), v2(0.0, 0.214)], 34);
        });
        g.mat(Mat::Cloth, [0.07, 0.07, 0.10]);
        g.bar(v3(0.47, 0.262, 0.16), v3(0.505, 1.00, 0.04), 0.012, 0.034, 10);
        g.mat(Mat::Panel, shade(OAK, 0.7));
        g.bar(v3(0.505, 0.99, 0.04), v3(0.507, 1.04, 0.033), 0.012, 0.011, 8);
        let k: Vec<Vec3> = (0..=8).map(|i| { let a = PI * i as f32 / 8.0; v3(0.507, 1.03 + 0.045 * a.sin(), -0.012 + 0.045 * a.cos()) }).collect();
        g.sweep(&ngon(8, 0.011, 0.0), &k, Vec3::X, false, true);
        // The label.
        g.mat(Mat::Paper, [0.92, 0.86, 0.72]);
        g.place(v3(0.20, 0.50, 0.248), Quat::from_rotation_z(-0.2), |g| g.bevel(v3(-0.055, -0.035, 0.0), v3(0.055, 0.035, 0.003), 0.001));
    }));
    b.interact(Interact::new("luggage", "Look at the label", Verb::Listen(&["Three pieces, for 712. You didn't bring any luggage.", "The hat would fit."]), at.point(v3(0.15, 0.55, 0.24)), 0.42, 2.5));
}

/// Where the telescope stands, and what it is trained on.
fn telescope(b: &mut AreaBuilder) {
    let foot = oval(0.66, 0.80);
    let way = (v3(640.0, 452.0 + 260.0, 1900.0) - (foot + Vec3::Y * 1.5)).normalize();
    let head = foot + Vec3::Y * 1.45;
    b.solid("telescope", Support::Rests, |g| {
        let brass = shade(props::BRASS, 0.95);
        g.at(foot, |g| {
            g.mat(Mat::Iron, BLACK);
            g.lathe(&[v2(0.0, 0.0), v2(0.24, 0.0), v2(0.25, 0.03), v2(0.10, 0.09), v2(0.055, 0.18), v2(0.050, 0.86), v2(0.085, 0.90), v2(0.085, 0.95), v2(0.045, 1.0), v2(0.045, 1.24), v2(0.0, 1.24)], 22);
            g.mat(Mat::Gilt, brass);
            g.lathe(&[v2(0.0, 1.22), v2(0.075, 1.22), v2(0.09, 1.26), v2(0.05, 1.32), v2(0.035, 1.42), v2(0.0, 1.45)], 20);
        });
        g.place(head, Quat::from_rotation_arc(Vec3::Y, way), |g| {
            g.mat(Mat::Leather, [0.15, 0.08, 0.05]);
            g.lathe(&[v2(0.052, -0.18), v2(0.062, 0.52)], 26);
            g.mat(Mat::Gilt, brass);
            g.lathe(&[v2(0.0, -0.46), v2(0.030, -0.46), v2(0.036, -0.44), v2(0.022, -0.40), v2(0.026, -0.36), v2(0.026, -0.27), v2(0.038, -0.26), v2(0.038, -0.18), v2(0.057, -0.18), v2(0.057, -0.13), v2(0.050, -0.12)], 26);
            g.lathe(&[v2(0.058, 0.47), v2(0.070, 0.48), v2(0.070, 0.53), v2(0.066, 0.54), v2(0.066, 0.66), v2(0.075, 0.665), v2(0.075, 0.70), v2(0.062, 0.70), v2(0.060, 0.66)], 26);
            g.lathe(&[v2(0.0, 0.10), v2(0.068, 0.10), v2(0.074, 0.13), v2(0.068, 0.16), v2(0.0, 0.16)], 26);
            g.mat(Mat::Ash, [0.02, 0.02, 0.03]);
            g.lathe(&[v2(0.060, 0.67), v2(0.0, 0.672)], 24);
        });
    });
    b.interact(Interact::new("telescope", "Look through it", Verb::Listen(&["Rows of windows, the wrong way up, and all of them dark. You look for a good while.", "In one of the windows something flashes, small and bright, as brass does when somebody moves it. Then it doesn't."]), head - way * 0.36, 0.22, 2.2));
}

pub fn landing(w: &mut World) -> AreaBuilder {
    let mut b = AreaBuilder::new("landing", "The First Landing");
    b.a.env = Env {
        sun_dir: v3(-0.62, 0.23, -0.75).normalize(),
        sun: v3(1.0, 0.72, 0.44) * 4.6,
        sky: true,
        zenith: v3(0.055, 0.115, 0.27),
        horizon: v3(0.50, 0.47, 0.50),
        glow: v3(1.0, 0.58, 0.28) * 0.95,
        ground: v3(0.30, 0.29, 0.33),
        cloud_lit: v3(1.05, 0.84, 0.66),
        cloud_dark: v3(0.24, 0.26, 0.37),
        cloud_cover: 0.36,
        ambient_up: v3(0.21, 0.26, 0.38),
        ambient_down: v3(0.20, 0.18, 0.19),
        mist: v3(0.52, 0.49, 0.52),
        mist_density: 0.005,
        mist_height: 3.6,
        mist_base: CLOUD - 1.0,
        air: 3400.0,
        air_pow: 2.1,
        exposure: 1.75,
        shadow_range: 90.0,
        wind: 0.7,
        echo: 0.02,
        weather: 0.35,
        motes: 0.15,
        sea: Some(CLOUD),
        ..Default::default()
    };
    b.a.open_sky = true;
    terrace(w, &mut b);
    seven_twelve(w, &mut b);
    let rail = oval(FRAC_PI_2, 0.955) + v3(-0.18, 1.0, 0.0);
    super::nods::sword(w, &mut b, 4, v3(rail.x - 0.38, TOP, rail.z), rail - v3(0.012, 0.0, 0.0));
    archipelago(&mut b);
    other(&mut b);
    hatch(&mut b, "down", HATCH, false);
    // The gate itself moves, so walking through it is left to the playthrough.
    b.opening("from the lift", &[v3(0.0, TOP, -9.1), v3(0.0, TOP, -6.0)]);
    b.opening("to the door", &[v3(0.0, TOP, -6.0), v3(0.0, TOP, 6.4)]);
    b.opening("behind the door", &[v3(0.0, TOP, 5.0), v3(3.2, TOP, 6.0), v3(3.2, TOP, 8.4), v3(0.4, TOP, 9.2)]);
    b.a.spawn = Iso::yaw(v3(0.0, TOP, -8.6), PI);
    b.a.floor = HATCH - 30.0;
    b.a.triggers.push(Trigger { id: "landing", center: v3(0.0, TOP + 1.0, -8.3), half: v3(3.0, 2.0, 1.2), text: "Cold clean air, and no sound at all. You look for the tower that all of this must be inside.", checkpoint: true });
    b
}
