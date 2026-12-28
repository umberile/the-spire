//! The orchard. Somebody borrowed the blade of its dial to cut a cake, so it is
//! no time at all in here: the peaches have stopped half-way down.

use super::green::board;
use super::kit::*;
use super::trees::Kinds;
use super::{dial, sky, FOUR};
use crate::geo::*;
use crate::harbour::{Drone, Droning};
use crate::level::*;
use crate::places::exchange::town::IRON;
use crate::places::figures::ball;
use crate::places::gothic::shade;
use crate::places::props;
use crate::places::vestibule::part;
use crate::rng::{smooth, Rng};
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const X: f32 = 16.0;
const Z: f32 = 14.0;
const H: f32 = 3.3;
const DIAL: Vec3 = Vec3::new(-4.0, 0.0, 0.0);
/// What the bean comes up out of, and how far it comes.
pub const BEAN: Vec3 = Vec3::new(8.60, 0.0, 5.70);
const TALL: f32 = 5.08;
const GROWS: &[(f32, f32)] = &[(0.0, 1.0), (4.0, 1.0), (5.6, 0.0), (19.8, 0.0), (22.2, 1.0)];
/// The boy's lookout: its floor, and its corners.
const DECK: f32 = 5.20;
const LO: Vec2 = Vec2::new(9.70, 4.20);
const HI: Vec2 = Vec2::new(12.70, 7.20);
/// The yard the bees keep, the way into it, and the hook.
const YARD: (Vec2, Vec2) = (Vec2::new(-3.10, -9.60), Vec2::new(2.40, -3.90));
const WAY: (f32, f32) = (-7.55, -6.35);
pub const HOOK: Vec3 = Vec3::new(-0.46, 2.75, -5.56);
/// The middle of the blade, from where it is let into the plate.
const BLADE: Vec3 = Vec3::new(0.0, 0.0905, -0.021);

fn peach(g: &mut Geo, at: Vec3, tone: f32, bitten: bool) {
    g.mat(Mat::Plaster, [1.0 * tone, 0.50 * tone, 0.17 * tone]);
    // Lopsided, as they are, with the seam down one side.
    let q = Quat::from_rotation_y(tone * 40.0) * Quat::from_rotation_z(0.30 * (tone * 91.0).sin());
    let first = g.mesh.verts.len();
    g.with(Affine3A::from_scale_rotation_translation(v3(0.056, 0.053, 0.055), q, at), |g| ball(g, 14));
    // Redder on the side the sun had.
    for v in &mut g.mesh.verts[first..] {
        let red = smooth(-0.2, 1.0, ((v.p() - at) / 0.055).dot(q * v3(0.75, 0.5, 0.4)));
        v.color[1] = (v.color[1] as f32 * (1.0 - 0.52 * red)) as u8;
        v.color[2] = (v.color[2] as f32 * (1.0 - 0.25 * red)) as u8;
    }
    g.mat(Mat::Wood, [0.26, 0.19, 0.10]);
    g.bar(at + q * v3(0.0, 0.050, 0.0), at + q * v3(0.004, 0.068, 0.003), 0.0032, 0.0022, 5);
    g.mat(Mat::Grass, [0.170, 0.250, 0.060]);
    crate::places::ascent::leaf(g, at + q * v3(0.002, 0.060, 0.0), q * Vec3::Y, q * v3(0.92, 0.38, 0.0).normalize(), 0.085);
    if bitten {
        g.mat(Mat::Plaster, [0.97, 0.80, 0.42]);
        g.with(Affine3A::from_scale_rotation_translation(v3(0.032, 0.032, 0.024), Quat::from_rotation_y(tone * 40.0), at + Quat::from_rotation_y(tone * 40.0) * v3(0.0, 0.007, 0.038)), |g| ball(g, 12));
    }
}

/// So many bees in a round cloud, each about the size of a bee.
fn swarm(seed: u64, n: usize, r0: Vec3) -> Mesh {
    let mut g = Geo::default();
    let mut r = Rng::new(seed);
    for _ in 0..n {
        let p = v3(r.s(), r.s(), r.s()).normalize_or(Vec3::Y) * r0 * r.f().powf(0.4);
        let a = r.f() * TAU;
        g.place(p, Quat::from_rotation_y(a) * Quat::from_rotation_x(r.s() * 0.4), |g| {
            g.mat(Mat::Leather, if r.chance(0.5) { [0.10, 0.07, 0.03] } else { [0.62, 0.40, 0.07] });
            g.with(Affine3A::from_scale(v3(0.0055, 0.0055, 0.010)), |g| ball(g, 5));
            g.mat(Mat::Glass, [0.75, 0.78, 0.80]);
            for s in [-1.0f32, 1.0] {
                let (a, b, c) = (v3(0.0, 0.004, 0.002), v3(s * 0.014, 0.012, -0.004), v3(s * 0.010, 0.010, 0.007));
                g.tri(a, b, c);
                g.tri(a, c, b);
            }
        });
    }
    g.mesh
}

/// A blackbird, getting out of the way.
fn bird(g: &mut Geo) {
    let ink = [0.045, 0.042, 0.045];
    g.mat(Mat::Leather, ink);
    g.with(Affine3A::from_scale_rotation_translation(v3(0.040, 0.038, 0.085), Quat::IDENTITY, Vec3::ZERO), |g| ball(g, 9));
    g.with(Affine3A::from_scale_rotation_translation(Vec3::splat(0.030), Quat::IDENTITY, v3(0.0, 0.030, 0.082)), |g| ball(g, 8));
    g.mat(Mat::Leather, [0.80, 0.42, 0.06]);
    g.bar(v3(0.0, 0.028, 0.105), v3(0.0, 0.020, 0.138), 0.007, 0.001, 5);
    g.mat(Mat::Leather, shade(ink, 1.5));
    let two = |g: &mut Geo, a: Vec3, b: Vec3, c: Vec3, d: Vec3| {
        g.quad(a, b, c, d);
        g.quad(d, c, b, a);
    };
    for s in [-1.0f32, 1.0] {
        let y = |x: f32| 0.02 + 0.9 * x;
        for k in 0..5 {
            let (u, v) = (k as f32 / 5.0, (k + 1) as f32 / 5.0);
            let at = |t: f32, back: f32| { let x = 0.03 + 0.175 * t; v3(s * x, y(x) - 0.55 * x * x, 0.055 - 0.05 * t * t - back * (0.115 - 0.055 * t)) };
            two(g, at(u, 0.0), at(v, 0.0), at(v, 1.0), at(u, 1.0));
        }
    }
    two(g, v3(-0.022, 0.0, -0.075), v3(0.022, 0.0, -0.075), v3(0.036, 0.004, -0.175), v3(-0.036, 0.004, -0.175));
}

/// The bean: a leaf broad enough to stand on, on as much stalk as it needs,
/// with its top at the origin.
fn bean(bare: bool) -> Mesh {
    let mut g = Geo::default();
    let green = [0.150, 0.265, 0.070];
    let n = 28;
    let r = 0.98;
    g.mat(Mat::Grass, green);
    if bare {
        g.lathe(&[v2(0.0, -0.10), v2(r, -0.06), v2(r, 0.0), v2(0.0, 0.0)], 24);
        g.lathe(&[v2(0.0, -TALL - 0.4), v2(0.10, -TALL - 0.4), v2(0.10, -0.08), v2(0.0, -0.08)], 8);
        return g.mesh;
    }
    let ring = |i: usize, t: f32| {
        let a = TAU * i as f32 / n as f32;
        // Heart-shaped, more or less, with its lip turned up.
        let w = r * (1.0 + 0.05 * (a * 5.0).sin() - 0.10 * (1.0 - (a / PI - 1.0).abs()).max(0.0).powi(6));
        let lip = if t > 1.0 { 0.055 + 0.035 * (a * 7.0).sin() } else { 0.0 };
        v3(a.cos() * w * t, lip + 0.004 * (a * 9.0).sin() * t, a.sin() * w * t)
    };
    for i in 0..n {
        for (t, u, k) in [(0.0f32, 0.55f32, 1.05f32), (0.55, 1.0, 0.92), (1.0, 1.13, 1.30)] {
            g.tint = shade(green, k * if i % 2 == 0 { 1.0 } else { 0.94 });
            let (a, b, c, d) = (ring(i, t), ring(i + 1, t), ring(i + 1, u), ring(i, u));
            if t == 0.0 { g.tri(a, c, d) } else { g.quad(a, b, c, d) }
            g.tint = shade(green, 0.62);
            let y = Vec3::Y * 0.018;
            if t == 0.0 { g.tri(a - y, d - y, c - y) } else { g.quad(d - y, c - y, b - y, a - y) }
        }
        let (c, d) = (ring(i + 1, 1.13), ring(i, 1.13));
        g.quad(d, c, c - Vec3::Y * 0.018, d - Vec3::Y * 0.018);
    }
    g.tint = shade(green, 1.7);
    for k in 0..9 {
        let a = TAU * (k as f32 + 0.5) / 9.0;
        let d = v3(a.cos(), 0.0, a.sin());
        g.bar(Vec3::Y * 0.001, d * r * 0.93 + Vec3::Y * 0.001, 0.016, 0.004, 5);
    }
    // Stalk and a half, wound round each other.
    for (amp, rad, ph) in [(0.055f32, 0.062f32, 0.0f32), (0.085, 0.030, 2.4)] {
        g.tint = shade(green, if ph == 0.0 { 0.85 } else { 1.15 });
        let line: Vec<Vec3> = (0..=64).map(|i| { let y = -(TALL + 0.4) * i as f32 / 64.0; let a = y * 3.4 + ph; let k = (-y * 3.0).min(1.0); v3(a.cos() * amp * k, y - 0.02, a.sin() * amp * k) }).collect();
        g.sweep(&ngon(9, rad, 0.0), &line, Vec3::X, false, true);
    }
    let mut q = Rng::new(6100);
    for k in 0..15 {
        let y = -0.30 - 0.32 * k as f32;
        let a = k as f32 * 2.4;
        let out = v3(a.cos(), 0.30, a.sin()).normalize();
        g.mat(Mat::Grass, shade(green, q.range(0.85, 1.3)));
        let from = v3(a.cos() * 0.05, y, a.sin() * 0.05);
        g.bar(from, from + out * 0.13, 0.012, 0.008, 5);
        for s in [-1.0f32, 0.0, 1.0] {
            let d = Quat::from_rotation_y(s * 0.9) * out;
            crate::places::ascent::leaf(&mut g, from + out * 0.12, Vec3::Y, d, q.range(0.20, 0.28));
        }
    }
    // Flowers, at the top where they can be seen.
    for k in 0..5 {
        let a = 0.6 + TAU * k as f32 / 5.0;
        let p = v3(a.cos() * 0.93, 0.10, a.sin() * 0.93);
        g.mat(Mat::Grass, [0.92, 0.90, 0.95]);
        for i in 0..5 {
            let t = TAU * i as f32 / 5.0;
            crate::places::ascent::leaf(&mut g, p, v3(a.cos() * 0.4, 1.0, a.sin() * 0.4).normalize(), v3(t.cos(), 0.7, t.sin()).normalize(), 0.055);
        }
    }
    g.mesh
}

/// A tree with something on it, and a trunk one can walk into.
#[allow(clippy::too_many_arguments)]
fn fruiting(w: &World, kinds: &Kinds, b: &mut AreaBuilder, later: &mut Vec<(Vec3, f32, f32)>, at: Vec3, k: usize, bitten: bool) -> Vec<Vec3> {
    let mut r = Rng::new(6000 + k as u64);
    let size = r.range(0.62, 0.72);
    let turn = r.f() * TAU;
    later.push((at, turn, size));
    b.rough(&format!("trunk {k}"), Support::Rests, |g| {
        g.mat(Mat::Bark, [0.33, 0.27, 0.21]);
        g.at(at, |g| g.cylinder(Vec3::Y * -0.1, 0.17, 2.6, 8));
    });
    // Each of them at the end of a bough, wherever there is one to reach.
    let stalks: Vec<Vec3> = kinds.stalks(w, 3, at - Vec3::Y * 0.05, turn, size).into_iter().filter(|p| {
        let d = v2(p.x - at.x, p.z - at.z).length();
        (1.78..3.1).contains(&p.y) && (0.6..2.4).contains(&d)
    }).collect();
    let mut hung: Vec<Vec3> = vec![];
    b.ghost(&format!("fruit {k}"), Support::Hangs, |g| {
        let want = if bitten { 30 } else { 26 };
        for _ in 0..want * 12 {
            let p = stalks[r.int(stalks.len())];
            if hung.len() < want && hung.iter().all(|q| q.distance(p) > 0.20) {
                peach(g, p, r.range(0.85, 1.12), bitten);
                hung.push(p);
            }
        }
    });
    hung
}

fn lookout(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let (tar, plank) = ([0.36, 0.29, 0.20], [0.50, 0.41, 0.28]);
    let mid = (LO + HI) * 0.5;
    b.solid("lookout legs", Support::Rests, |g| {
        g.mat(Mat::Wood, tar);
        let foot = |x: f32, z: f32| { let p = v2(x, z); p + (p - mid) * 0.20 };
        let c = [v2(LO.x, LO.y), v2(HI.x, LO.y), v2(HI.x, HI.y), v2(LO.x, HI.y)];
        for (i, p) in c.iter().enumerate() {
            let f = foot(p.x, p.y);
            g.bar(v3(f.x, -0.15, f.y), v3(p.x, DECK - 0.05, p.y), 0.105, 0.085, 8);
            let q = c[(i + 1) % 4];
            let e = foot(q.x, q.y);
            let at = |a: Vec2, b: Vec2, t: f32, y: f32| { let p = a.lerp(b, t); v3(p.x, y, p.y) };
            let (y0, y1) = (1.9, 4.6);
            let (t0, t1) = (y0 / DECK, y1 / DECK);
            // Braces, clear of anybody walking underneath.
            g.bar(at(f, *p, t0, y0), at(e, q, t1, y1), 0.045, 0.045, 6);
            g.bar(at(e, q, t0, y0), at(f, *p, t1, y1), 0.045, 0.045, 6);
            g.bar(at(f, *p, t0, y0 - 0.02), at(e, q, t0, y0 - 0.02), 0.050, 0.050, 6);
        }
    });
    b.solid("lookout floor", Support::Fixed, |g| {
        let mut r = Rng::new(6200);
        let n = 15;
        for k in 0..n {
            g.mat(Mat::Wood, shade(plank, r.range(0.82, 1.14)));
            let (a, c) = (LO.y - 0.08 + (HI.y - LO.y + 0.16) * k as f32 / n as f32, LO.y - 0.08 + (HI.y - LO.y + 0.16) * (k + 1) as f32 / n as f32);
            g.bevel(v3(LO.x - 0.10, DECK - 0.045, a + 0.002), v3(HI.x + 0.08, DECK, c - 0.002), 0.005);
        }
        g.mat(Mat::Wood, tar);
        for x in [LO.x, mid.x, HI.x] {
            g.bevel(v3(x - 0.06, DECK - 0.20, LO.y - 0.12), v3(x + 0.06, DECK - 0.04, HI.y + 0.12), 0.01);
        }
    });
    let (l, h) = (HI.x - LO.x, 2.10);
    let runs = [
        (v2(LO.x, HI.y), v2(LO.x, LO.y), vec![Hole { x: l * 0.5, w: 1.0, sill: 0.0, spring: h * 10.0 / 11.0, rise: 0.0 }]),
        (v2(LO.x, LO.y), v2(HI.x, LO.y), vec![Hole { x: 1.5, w: 0.8, sill: h * 5.0 / 11.0, spring: h * 9.0 / 11.0, rise: 0.0 }]),
        (v2(HI.x, LO.y), v2(HI.x, HI.y), vec![]),
        (v2(HI.x, HI.y), v2(LO.x, HI.y), vec![Hole { x: 1.5, w: 0.8, sill: h * 5.0 / 11.0, spring: h * 9.0 / 11.0, rise: 0.0 }]),
    ];
    b.solid("lookout walls", Support::Rests, |g| {
        for (i, (a, c, holes)) in runs.iter().enumerate() {
            let (at, l) = run(*a, *c);
            g.place(at.p + Vec3::Y * DECK, at.q, |g| {
                // Boards off a good many other things.
                let mut r = Rng::new(6210 + i as u64);
                let n = (h / 0.19) as usize;
                for k in 0..n {
                    let (y0, y1) = (h * k as f32 / n as f32, h * (k + 1) as f32 / n as f32);
                    let dye = [plank, [0.30, 0.40, 0.36], [0.52, 0.27, 0.19], plank, [0.62, 0.58, 0.46]][(r.f() * 4.99) as usize];
                    g.mat(Mat::Wood, shade(dye, r.range(0.8, 1.1)));
                    let mut x = 0.0;
                    let mut cut: Vec<(f32, f32)> = holes.iter().filter(|o| o.sill < y1 - 0.02 && o.spring > y0 + 0.02).map(|o| (o.x - o.w * 0.5, o.x + o.w * 0.5)).collect();
                    cut.push((l, l));
                    for (p, q) in cut {
                        if p > x + 0.01 {
                            g.bevel(v3(x, y0 + 0.003, -0.022), v3(p, y1 - 0.003, 0.022), 0.005);
                        }
                        x = q;
                    }
                }
                g.mat(Mat::Wood, tar);
                for o in holes {
                    for x in [o.x - o.w * 0.5, o.x + o.w * 0.5] {
                        g.bevel(v3(x - 0.035, o.sill - 0.03, -0.045), v3(x + 0.035, o.spring + 0.04, 0.045), 0.006);
                    }
                    g.bevel(v3(o.x - o.w * 0.5 - 0.06, o.spring, -0.045), v3(o.x + o.w * 0.5 + 0.06, o.spring + 0.07, 0.045), 0.006);
                    if o.sill > 0.1 {
                        g.bevel(v3(o.x - o.w * 0.5 - 0.06, o.sill - 0.06, -0.06), v3(o.x + o.w * 0.5 + 0.06, o.sill, 0.08), 0.006);
                    }
                }
                g.bevel(v3(-0.05, -0.02, -0.05), v3(0.05, h + 0.03, 0.05), 0.008);
                g.bevel(v3(-0.05, h - 0.05, -0.045), v3(l + 0.05, h + 0.05, 0.045), 0.008);
            });
        }
    });
    // Four slopes to a roof, and the top of it left off on purpose.
    b.solid("lookout roof", Support::Fixed, |g| {
        let y0 = DECK + h - 0.02;
        for i in 0..4 {
            g.place(v3(mid.x, 0.0, mid.y), Quat::from_rotation_y(FRAC_PI_2 * i as f32), |g| {
                let e = l * 0.5 + 0.28;
                let top = 0.42;
                let rise = 1.05;
                let n = 7;
                for k in 0..n {
                    let (u, v) = (k as f32 / n as f32, (k + 1) as f32 / n as f32 + 0.04);
                    let at = |t: f32, s: f32, up: f32| { let x = e + (top - e) * t; v3(s * x, y0 - 0.13 + rise * t + up, x) };
                    g.mat(Mat::Wood, shade([0.38, 0.33, 0.26], 0.86 + 0.07 * ((k * 3 + i) % 4) as f32));
                    let (a, b, c, d) = (at(u, -1.0, 0.045), at(u, 1.0, 0.045), at(v, 1.0, 0.02), at(v, -1.0, 0.02));
                    g.quad(a, b, c, d);
                    let y = Vec3::Y * 0.04;
                    g.quad(d - y, c - y, b - y, a - y);
                    g.quad(a - y, b - y, b, a);
                }
            });
        }
        g.mat(Mat::Wood, tar);
        for i in 0..4 {
            g.place(v3(mid.x, 0.0, mid.y), Quat::from_rotation_y(FRAC_PI_2 * i as f32), |g| {
                g.bevel(v3(-0.48, y0 + 0.86, 0.40), v3(0.48, y0 + 0.98, 0.47), 0.008);
                g.bar(v3(-(l * 0.5 + 0.28), y0 - 0.13, l * 0.5 + 0.28), v3(-0.44, y0 + 0.92, 0.44), 0.035, 0.035, 6);
            });
        }
    });
    // His things.
    b.solid("spyglass", Support::Rests, |g| {
        let p = v3(mid.x + 0.25, DECK, mid.y + 0.15);
        g.mat(Mat::Wood, [0.42, 0.28, 0.17]);
        let head = p + Vec3::Y * 1.05;
        for k in 0..3 {
            let a = 0.4 + TAU * k as f32 / 3.0;
            g.bar(p + v3(a.cos() * 0.36, 0.0, a.sin() * 0.36), head - Vec3::Y * 0.02, 0.017, 0.015, 6);
        }
        let q = Quat::from_rotation_y(0.5) * Quat::from_rotation_x(0.36);
        g.place(head + Vec3::Y * 0.06, q, |g| {
            g.mat(Mat::Bronze, [0.72, 0.54, 0.26]);
            g.lathe(&[v2(0.0, -0.42), v2(0.022, -0.42), v2(0.022, -0.36), v2(0.028, -0.35), v2(0.028, -0.06), v2(0.036, -0.05), v2(0.036, 0.28), v2(0.046, 0.30), v2(0.046, 0.52), v2(0.052, 0.53), v2(0.052, 0.57), v2(0.040, 0.57), v2(0.040, 0.54), v2(0.0, 0.54)], 20);
            g.mat(Mat::Leather, [0.36, 0.20, 0.12]);
            g.lathe(&[v2(0.0375, -0.03), v2(0.0385, 0.0), v2(0.0385, 0.24), v2(0.0375, 0.27)], 20);
        });
        // A box for a seat, and a cushion that came from somewhere better.
        g.mat(Mat::Wood, [0.55, 0.44, 0.28]);
        g.place(v3(LO.x + 0.55, DECK, HI.y - 0.45), Quat::from_rotation_y(0.2), |g| {
            g.bevel(v3(-0.24, 0.0, -0.19), v3(0.24, 0.34, 0.19), 0.008);
            g.mat(Mat::Cloth, [0.52, 0.12, 0.10]);
            g.bevel(v3(-0.22, 0.34, -0.18), v3(0.22, 0.42, 0.18), 0.035);
        });
    });
    // Marks on the wall, in fives, to somewhere near the floor.
    b.ghost("tally", Support::Fixed, |g| {
        g.mat(Mat::Paper, [0.86, 0.85, 0.80]);
        let mut r = Rng::new(6230);
        for row in 0..9 {
            for five in 0..9 {
                let (y, z) = (DECK + 1.72 - 0.17 * row as f32, LO.y + 0.34 + 0.27 * five as f32);
                let x = HI.x - 0.0235;
                for i in 0..4 {
                    let a = v3(x, y + r.s() * 0.006, z + 0.036 * i as f32);
                    g.bar(a, a - v3(0.0, 0.095 + r.s() * 0.010, r.s() * 0.006), 0.0035, 0.0030, 4);
                }
                g.bar(v3(x, y - 0.015, z - 0.022), v3(x, y - 0.080, z + 0.130), 0.0035, 0.0030, 4);
            }
        }
    });
    b.interact(Interact::new("tally", "Look at the marks", Verb::Listen(&["Fives and fives and fives, in chalk, for teas. He gave up at about four hundred, or the chalk did."]), v3(HI.x - 0.05, DECK + 1.1, mid.y), 0.8, 2.3));
    let sheet = Iso::new(v3(mid.x + 0.72, DECK + 1.42, LO.y + 0.026), Quat::IDENTITY);
    b.solid("list", Support::Fixed, |g| g.place(sheet.p, sheet.q, |g| {
        g.mat(Mat::Paper, [0.86, 0.82, 0.70]);
        g.boxy(v3(-0.13, -0.19, 0.0), v3(0.13, 0.19, 0.0025));
        g.mat(Mat::Ash, [0.16, 0.14, 0.20]);
        for k in 0..9 {
            let y = 0.12 - 0.034 * k as f32;
            g.boxy(v3(-0.10, y, 0.0026), v3(-0.10 + 0.10 + 0.09 * ((k * 5 % 4) as f32 / 3.0), y + 0.006, 0.0029));
        }
    }));
    b.interact(Interact::new("corin-list", "Read the list", Verb::Read("corin-list"), sheet.point(Vec3::Z * 0.01), 0.22, 2.2));
    let p = Iso::new(v3(LO.x - 0.052, DECK + 1.62, HI.y - 0.46), Quat::from_rotation_y(-FRAC_PI_2));
    board(b, "no grown-ups", p, (0.66, 0.26), 0.070, "NO GROWN UPS\nexcept with cake", [0.70, 0.66, 0.52], [0.36, 0.08, 0.06]);
    b.a.triggers.push(Trigger { id: "lookout", center: v3(mid.x, DECK + 1.0, mid.y), half: v3(1.4, 1.2, 1.4), text: "A spyglass, a cushion, and a hole left in the roof for when there is something to look at.", checkpoint: true });
    b.a.zones.push(Zone { name: "lookout", center: v3(mid.x, DECK + 1.1, mid.y), half: v3(1.48, 1.10, 1.48), yaw: 0.0, sky: 0.55, echo: 0.08, fill: v3(0.012, 0.012, 0.010), soft: 0.3, hush: 0.0 });

    // The bean at the foot of it.
    w.meshes.push(bean(true));
    let bare = w.meshes.len() - 1;
    let me = part(w, "night-bean", area, Iso::new(BEAN + Vec3::Y * (DECK + 0.02 - TALL), Quat::IDENTITY), bean(false), Motion::Slide(Vec3::Y * TALL), Drive::Hours("orchard", GROWS), 0.24, Noise::None);
    w.parts[me].hull = Some(bare);
    b.solid("bean bed", Support::Rests, |g| {
        g.mat(Mat::Earth, [0.30, 0.22, 0.15]);
        let mut r = Rng::new(6240);
        for k in 0..18 {
            let a = TAU * k as f32 / 18.0;
            let c = BEAN + v3(a.cos() * 1.28, 0.0, a.sin() * 1.28);
            g.mat(Mat::Carved, shade(COPING, r.range(0.6, 0.9)));
            g.with(Affine3A::from_scale_rotation_translation(v3(0.17, 0.09, 0.12), Quat::from_rotation_y(-a + r.s() * 0.3), c), |g| ball(g, 7));
        }
        g.mat(Mat::Earth, [0.30, 0.22, 0.15]);
        g.at(BEAN, |g| g.lathe(&[v2(1.24, -0.05), v2(1.20, 0.045), v2(0.6, 0.075), v2(0.16, 0.085)], 26));
    });
}

fn bees(w: &mut World, b: &mut AreaBuilder, yews: &mut Hedges, area: usize) {
    let (lo, hi) = YARD;
    b.solid("bee hedges", Support::Rests, |g| {
        let (w, h) = (0.72, 1.55);
        yews.run(g, v2(lo.x, hi.y - 0.4), v2(hi.x, hi.y - 0.4), w, h, 6300);
        yews.run(g, v2(lo.x, lo.y + 0.4), v2(hi.x, lo.y + 0.4), w, h, 6310);
        yews.run(g, v2(lo.x + 0.4, lo.y + 0.7), v2(lo.x + 0.4, hi.y - 0.7), w, h, 6320);
        yews.run(g, v2(hi.x - 0.4, lo.y + 0.7), v2(hi.x - 0.4, WAY.0), w, h, 6330);
        yews.run(g, v2(hi.x - 0.4, WAY.1), v2(hi.x - 0.4, hi.y - 0.7), w, h, 6340);
    });
    let hives = [v3(-1.75, 0.0, -8.45), v3(-0.45, 0.0, -8.50), v3(0.85, 0.0, -8.45)];
    b.solid("skeps", Support::Rests, |g| {
        for (k, p) in hives.iter().enumerate() {
            g.place(*p, Quat::from_rotation_y([0.12, -0.05, -0.16][k]), skep);
        }
    });
    // The hook, on something like a shepherd's crook.
    b.solid("crook", Support::Rests, |g| {
        g.mat(Mat::Iron, IRON);
        let foot = v3(HOOK.x, 0.0, HOOK.z - 0.62);
        let mut line = vec![foot - Vec3::Y * 0.2, foot + Vec3::Y * 2.55];
        for k in 1..=12 {
            let a = PI * k as f32 / 12.0;
            line.push(foot + v3(0.0, 2.55 + 0.33 * a.sin(), 0.31 - 0.31 * a.cos()));
        }
        line.push(HOOK - v3(0.0, 0.235, 0.0) + v3(0.0, 0.20, 0.0));
        g.sweep(&ngon(8, 0.018, 0.0), &line, Vec3::X, false, true);
        g.at(foot, |g| g.lathe(&[v2(0.10, -0.05), v2(0.10, 0.02), v2(0.05, 0.05), v2(0.022, 0.12)], 12));
    });
    let mut g = Geo::default();
    g.mat(Mat::Iron, IRON);
    let hook: Vec<Vec3> = (0..=9).map(|i| { let a = -0.5 + 4.0 * i as f32 / 9.0; v3(0.0, -0.022 - 0.026 * a.cos(), 0.026 * a.sin()) }).collect();
    g.sweep(&ngon(6, 0.005, 0.0), &hook, Vec3::X, false, true);
    w.meshes.push(g.mesh);
    w.nodes.push(Node { name: "bee yard hook", area, pose: Iso::yaw(HOOK, 0.3), axis: Vec3::X, mesh: w.meshes.len() - 1, ..Default::default() });
    let hook = w.nodes.len() - 1;

    // The lantern, which is the boy's until it is wanted.
    let mut g = Geo::default();
    let half = 0.19;
    g.at(Vec3::Y * half, lantern);
    w.meshes.push(g.mesh);
    let mesh = w.meshes.len() - 1;
    w.bodies.push(BodyDef { id: "orchard-lantern", name: "lantern", area, pose: Iso::yaw(v3(HI.x - 0.42, DECK + half + 0.003, LO.y + 0.42), 0.6), half: v3(0.085, half, 0.085), mass: 2.2, mesh, sound: Mat::Iron });
    let body = w.bodies.len() - 1;
    w.wicks.push(WickDef { id: "orchard-lantern".into(), area, pos: Vec3::Y * half + LANTERN, body: Some(body), part: None, fuel: Fuel::Candle, lit: false, shadow: true, mesh: None });
    w.cradles.push(Cradle { body, node: hook, at: Vec3::NEG_Y * (half + 0.045), near: 1.15, flag: "lantern-hung", text: "Up it goes. The hook has been held out for it since about four.", keep: within, among: &["the-green"] });

    // The bees. They hang where they are until there is a time for them to fly in.
    let door = v3(hi.x - 0.4, 0.0, (WAY.0 + WAY.1) * 0.5);
    let mut stands = vec![];
    for (id, p) in [("bees-way", door + Vec3::Y * 1.05), ("bees-home", v3(-0.45, 1.35, -8.0))] {
        let me = part(w, id, area, Iso::new(p, Quat::IDENTITY), Mesh::default(), Motion::Slide(Vec3::NEG_Y * 3.4), Drive::Flag("orchard:sleep"), 0.7, Noise::None);
        w.parts[me].solid = false;
        stands.push((me, p));
        w.drones.push(Droning { area, pos: p, drone: Drone::Bees, near: 2.2, when: &["orchard:bees"], until: "" });
    }
    for (k, (on, p)) in stands.into_iter().enumerate() {
        for (j, (id, axis, rate, n)) in [(["bees-0", "bees-3"][k], v3(0.2, 1.0, 0.1), 2.3f32, 34usize), (["bees-1", "bees-4"][k], v3(-0.5, 1.0, 0.6), -3.1, 26), (["bees-2", "bees-5"][k], v3(1.0, 0.3, 0.2), 1.9, 20)].into_iter().enumerate() {
            let size = if k == 0 { v3(0.55, 0.80, 0.55) } else { v3(1.5, 0.55, 0.5) };
            let size = if j == 2 { Vec3::splat(size.min_element()) } else { size };
            let me = part(w, id, area, Iso::new(p, Quat::IDENTITY), swarm(6350 + 7 * k as u64 + j as u64, n, size), Motion::Spin { axis: axis.normalize(), rate }, Drive::Flag("orchard:bees"), 6.0, Noise::None);
            w.parts[me].solid = false;
            w.parts[me].on = Some(on);
            w.parts[me].flies = true;
        }
    }
    let mut g = Geo::default();
    g.boxy(v3(-0.22, 0.0, -0.64), v3(0.22, 2.6, 0.64));
    w.meshes.push(g.mesh);
    let bar = w.meshes.len() - 1;
    let me = part(w, "bee-line", area, Iso::new(door, Quat::IDENTITY), Mesh::default(), Motion::Here, Drive::While("", "orchard:sleep"), 1.0, Noise::None);
    w.parts[me].hull = Some(bar);
    b.interact(Interact::new("bees", "Hold out a hand to the bees", Verb::Listen(&["They look you over, all of them at once. It is not your yard, and they say so, by humming on one note until you take your hand back.", "The same note. They could keep this up all day, and it is always day."]), door + v3(0.0, 1.15, 0.0), 0.6, 2.4).after("orchard:bees"));
    b.interact(Interact::new("bees-still", "Look at the bees", Verb::Listen(&["Eighty bees or so, hanging in the gap at about the height of your face. You could walk through them. You find that you are not going to."]), door + v3(0.0, 1.15, 0.0), 0.6, 2.4).until("orchard-blade"));
    let post = v3(hi.x + 0.32, 0.0, WAY.1 + 0.62);
    b.solid("bee post", Support::Rests, |g| {
        g.mat(Mat::Wood, [0.38, 0.30, 0.20]);
        g.bevel(v3(post.x - 0.10, -0.1, post.z - 0.04), v3(post.x - 0.012, 1.42, post.z + 0.04), 0.006);
    });
    board(b, "bee board", Iso::new(post + Vec3::Y * 1.24, Quat::from_rotation_y(FRAC_PI_2)), (0.80, 0.36), 0.060, "BEES\nUp at six, abed by eight.\nNobody comes in while they\nare about. Not even me.", [0.78, 0.73, 0.58], [0.12, 0.10, 0.07]);
}

/// Somewhere in here that one can get at.
fn within(p: Vec3) -> bool {
    p.x.abs() < X - 0.3 && p.z.abs() < Z - 0.3 && p.y < 8.0
}

pub fn build(w: &mut World, kinds: &Kinds, sown: &Sown) -> usize {
    let area = w.areas.len();
    let mut b = AreaBuilder::new("orchard", "The Orchard");
    b.a.open_sky = true;
    b.a.day = Some(("orchard", sky));
    b.a.env = sky(FOUR);
    w.dials.push(dial("orchard", area, DIAL + Vec3::Y * (0.15 + PLATE), 8.0, "orchard-blade", super::REST));
    spans(w, "orchard", &[("orchard:bees", 6.0, 20.0), ("orchard:sleep", 20.0, 6.0), ("orchard:five", 16.5, 18.2)]);

    let ground = lie(32.0);
    b.solid("ground", Support::Shell, |g| land(g, 115.0, &ground, None));
    let c = [v2(-X, -Z), v2(X, -Z), v2(X, Z), v2(-X, Z)];
    b.solid("walls", Support::Shell, |g| yard(g, &c, H, &[(3, Z)]));
    way(&mut b, "green", c[3], c[0], Z);
    b.solid("paths", Support::Rests, |g| {
        path(g, v2(-X - 0.3, -1.25), v2(DIAL.x - 1.55, 1.25));
        path(g, v2(DIAL.x + 1.90, -0.65), v2(BEAN.x - 1.0, 0.65));
        path(g, v2(BEAN.x - 1.0, -0.65), v2(BEAN.x + 0.3, BEAN.z - 1.45));
        path(g, v2(3.0, WAY.0), v2(4.3, -0.65));
        path(g, v2(1.6, WAY.0), v2(3.0, WAY.1));
        g.at(DIAL, |g| {
            plaza(g, Vec3::ZERO, 2.05);
            g.mat(Mat::Carved, COPING);
            g.lathe(&[v2(0.98, 0.0), v2(0.98, 0.075), v2(0.95, 0.085), v2(0.62, 0.085), v2(0.62, 0.145), v2(0.60, 0.15), v2(0.0, 0.15)], 40);
        });
    });
    let top = sundial(w, &mut b, area, "orchard", "orchard-shadow", DIAL + Vec3::Y * 0.15, false);

    // The blade, and where it goes.
    let mut g = Geo::default();
    g.mat(Mat::Bronze, [0.30, 0.25, 0.16]);
    for s in [-1.0f32, 1.0] {
        g.bevel(v3(s * 0.028 - 0.005, -0.006, -0.10), v3(s * 0.028 + 0.005, 0.010, 0.06), 0.002);
    }
    w.meshes.push(g.mesh);
    w.nodes.push(Node { name: "orchard plate", area, pose: Iso::yaw(top, super::NORTH), axis: Vec3::X, mesh: w.meshes.len() - 1, ..Default::default() });
    let node = w.nodes.len() - 1;
    let mut g = Geo::default();
    g.at(-BLADE, gnomon);
    // Not wiped.
    g.mat(Mat::Plaster, [0.46, 0.04, 0.05]);
    // Jam, along the edge that did the cutting, and crumbs in it.
    let edge = |t: f32| v3(0.0, 0.030 + 0.135 * t, 0.043 - 0.142 * t);
    let mut q = Rng::new(612);
    for k in 0..16 {
        let t = 0.16 + 0.70 * k as f32 / 15.0;
        let p = edge(t) + v3(0.0, -0.006 - 0.010 * q.f(), -0.006 - 0.008 * q.f());
        g.mat(Mat::Plaster, [0.42 + 0.10 * q.f(), 0.03, 0.04]);
        g.with(Affine3A::from_scale_rotation_translation(v3(0.0068, 0.005 + 0.007 * q.f(), 0.010), Quat::from_rotation_x(-0.81), p - BLADE), |g| ball(g, 7));
        if k % 3 == 1 {
            g.mat(Mat::Plaster, [0.80, 0.60, 0.32]);
            g.with(Affine3A::from_scale_rotation_translation(v3(0.0088, 0.0040, 0.0045), Quat::IDENTITY, p - BLADE + Vec3::Y * 0.004), |g| ball(g, 6));
        }
    }
    w.meshes.push(g.mesh);
    let mesh = w.meshes.len() - 1;
    let (at, on) = super::green::beside_the_cake();
    w.bodies.push(BodyDef { id: "cake-knife", name: "cake knife", area: on, pose: Iso::new(at + Vec3::Y * 0.026, Quat::from_rotation_y(1.1) * Quat::from_rotation_z(FRAC_PI_2)), half: v3(0.022, 0.095, 0.107), mass: 1.2, mesh, sound: Mat::Bronze });
    w.cradles.push(Cradle { body: w.bodies.len() - 1, node, at: BLADE, near: 0.55, flag: "orchard-blade", text: "It was never a cake knife. It goes home with a click, jam and all, and behind you a great many peaches finish falling.", keep: within, among: &["the-green"] });
    b.interact(Interact::new("bare-dial", "Look at the dial", Verb::Listen(&["A slot, and nothing in it. Without a blade there is no shadow, and without a shadow nobody in here has been told what time it is."]), top, 0.40, 2.2).until("orchard-blade"));

    let mut yews = Hedges::default();
    lookout(w, &mut b, area);
    bees(w, &mut b, &mut yews, area);

    // Trees, in rows, or they were.
    let mut later = vec![];
    let rows = [(-11.2f32, -10.6f32), (-6.6, -11.4), (4.9, -11.3), (9.4, -11.2), (13.3, -9.4), (6.6, -6.9), (11.2, -5.4), (-9.6, 6.0), (-5.0, 7.4), (-0.6, 6.6), (3.6, 7.8), (-2.6, 11.2), (2.0, 11.6), (6.6, 11.4), (13.0, 0.4), (13.2, 11.2)];
    let mut borne: Vec<Vec3> = vec![];
    for (k, (x, z)) in rows.iter().enumerate() {
        borne.extend(fruiting(w, kinds, &mut b, &mut later, v3(*x, 0.0, *z), k, false));
    }
    // One of them behind bars, and somebody has been.
    let old = v3(-11.4, 0.0, 10.4);
    let bitten = fruiting(w, kinds, &mut b, &mut later, old, 30, true);
    b.solid("peach fence", Support::Rests, |g| {
        g.mat(Mat::Iron, [0.34, 0.27, 0.16]);
        let n = 28;
        let r0 = 1.55;
        for k in 0..n {
            let a = TAU * k as f32 / n as f32;
            let p = old + v3(a.cos() * r0, 0.0, a.sin() * r0);
            g.bar(p - Vec3::Y * 0.1, p + Vec3::Y * 1.32, 0.011, 0.011, 6);
            g.bar(p + Vec3::Y * 1.31, p + Vec3::Y * 1.45, 0.020, 0.001, 6);
        }
        for y in [0.18f32, 1.20] {
            let ring: Vec<Vec3> = (0..36).map(|i| { let a = TAU * i as f32 / 36.0; old + v3(a.cos() * r0, y, a.sin() * r0) }).collect();
            g.sweep(&ngon(6, 0.014, 0.0), &ring, Vec3::Y, true, false);
        }
        // A tuft of something, caught on a spike.
        g.mat(Mat::Grass, [0.86, 0.58, 0.14]);
        let a = -TAU * 3.0 / 28.0;
        let p = old + v3(a.cos() * r0, 1.42, a.sin() * r0);
        let mut r = Rng::new(6410);
        for _ in 0..16 {
            g.bar(p, p + v3(r.s() * 0.05, 0.02 + r.f() * 0.05, r.s() * 0.05), 0.0022, 0.0006, 4);
        }
        // Stones, spat with great accuracy.
        g.mat(Mat::Wood, [0.36, 0.20, 0.12]);
        for _ in 0..40 {
            let (a, d) = (r.f() * TAU, r.range(0.3, 1.35));
            g.with(Affine3A::from_scale_rotation_translation(v3(0.016, 0.013, 0.012), Quat::from_rotation_y(a * 3.0), old + v3(a.cos() * d, 0.012, a.sin() * d)), |g| ball(g, 6));
        }
    });
    let q = Quat::from_rotation_y(FRAC_PI_2 + 0.785);
    b.ghost("peach board's irons", Support::Fixed, |g| {
        g.mat(Mat::Iron, [0.34, 0.27, 0.16]);
        for x in [-0.32f32, 0.32] {
            let on = |y: f32, z: f32| old + q * v3(x, y, z);
            g.bar(on(0.92, 1.578), on(1.20, (1.55f32 * 1.55 - x * x).sqrt()), 0.007, 0.007, 5);
        }
    });
    board(&mut b, "peach board", Iso::new(old + q * v3(0.0, 0.80, 1.585), q), (0.86, 0.38), 0.060, "DO NOT PICK\nBears once in three thousand\nyears. Expected this afternoon.", [0.78, 0.73, 0.58], [0.42, 0.10, 0.07]);
    b.interact(Interact::new("peaches", "Look at the tree", Verb::Listen(&["It has borne. There is one bite out of every peach on it, and a tuft of short gold hair on the railings."]), bitten.iter().copied().min_by(|p, q| { let d = |p: &Vec3| p.distance(old + v3(0.9, 1.9, -0.9)); d(p).total_cmp(&d(q)) }).unwrap(), 0.8, 3.0));

    // Half-way down, so many at each height.
    let mut r = Rng::new(6420);
    for (k, drop) in [0.42f32, 0.86, 1.22, 1.55, 1.90, 2.15].into_iter().enumerate() {
        let mut g = Geo::default();
        // Straight down from where they grew, and what came away with them.
        for _ in 0..20 {
            let p = borne[r.int(borne.len())];
            peach(&mut g, v3(p.x + 0.06 * r.s(), 0.050 + drop, p.z + 0.06 * r.s()), r.range(0.85, 1.12), false);
        }
        for _ in 0..60 {
            let p = borne[r.int(borne.len())];
            let a = r.f() * TAU;
            g.mat(Mat::Grass, shade([0.180, 0.250, 0.065], r.range(0.7, 1.5)));
            crate::places::ascent::leaf(&mut g, v3(p.x + 0.5 * r.s(), 0.016 + drop, p.z + 0.5 * r.s()), v3(r.s() * 0.6, 1.0, r.s() * 0.6).normalize(), v3(a.cos(), r.s() * 0.5, a.sin()).normalize(), r.range(0.06, 0.10));
        }
        let me = part(w, ["peaches-0", "peaches-1", "peaches-2", "peaches-3", "peaches-4", "peaches-5"][k], area, Iso::ID, g.mesh, Motion::Slide(Vec3::NEG_Y * drop), Drive::Flag("orchard-blade"), 1.6 / drop.sqrt(), if k % 2 == 0 { Noise::Wood } else { Noise::None });
        w.parts[me].solid = false;
    }
    for (k, (p, t)) in [(v3(-7.3, 1.15, 2.3), 2.0f32), (v3(1.6, 1.75, 2.9), -0.8)].into_iter().enumerate() {
        let mut g = Geo::default();
        g.turn(0.25, bird);
        let me = part(w, ["bird-0", "bird-1"][k], area, Iso::new(p, Quat::from_rotation_y(t) * Quat::from_rotation_x(-0.35)), g.mesh, Motion::Here, Drive::While("", "orchard-blade"), 1.0, Noise::None);
        w.parts[me].solid = false;
        w.parts[me].flies = true;
    }
    b.interact(Interact::new("bird", "Look at the blackbird", Verb::Listen(&["It was on its way somewhere. You could count the feathers. One black eye is on you, and it is the only thing about it that looks impatient."]), v3(-7.3, 1.15, 2.3), 0.22, 2.4).until("orchard-blade"));

    // A house has stood here, though not for long.
    let lawn = (v2(-14.6, -7.9), v2(-9.6, -4.3));
    b.ghost("flattened", Support::Rests, |g| {
        g.mat(Mat::Grass, [0.40, 0.40, 0.17]);
        g.quad(v3(lawn.0.x, 0.006, lawn.1.y), v3(lawn.1.x, 0.006, lawn.1.y), v3(lawn.1.x, 0.006, lawn.0.y), v3(lawn.0.x, 0.006, lawn.0.y));
        g.mat(Mat::Earth, [0.26, 0.19, 0.12]);
        for (x, z, t) in [(-8.7f32, -5.6f32, 1.2f32), (-7.9, -7.2, 1.35), (-6.7, -8.3, 1.1)] {
            for (d, l) in [(0.0f32, 0.52f32), (0.62, 0.44), (-0.62, 0.44), (PI, 0.20)] {
                let q = Quat::from_rotation_y(t + d);
                let at = v3(x, 0.008, z);
                let (f, s) = (q * Vec3::NEG_Z, q * Vec3::X);
                g.quad(at - s * 0.05, at + s * 0.05, at + s * 0.035 + f * l, at - s * 0.035 + f * l);
                g.tri(at + s * 0.035 + f * l, at + f * (l + 0.12), at - s * 0.035 + f * l);
            }
        }
    });
    b.interact(Interact::new("flattened", "Look at the grass", Verb::Listen(&["Pressed quite flat, in the shape of a small cottage. The tracks going away from it are a hen's. Each toe is as long as your arm."]), v3(-10.4, 0.1, -5.8), 0.9, 2.8));

    // A trestle by the way in, with her book on it.
    let t = v3(-13.2, 0.0, 2.35);
    b.solid("trestle", Support::Rests, |g| g.at(t, |g| {
        g.mat(Mat::Wood, [0.46, 0.37, 0.25]);
        g.bevel(v3(-0.75, 0.70, -0.30), v3(0.75, 0.74, 0.30), 0.006);
        for x in [-0.58f32, 0.58] {
            for s in [-1.0f32, 1.0] {
                g.bar(v3(x, 0.0, s * 0.28), v3(x, 0.71, s * 0.10), 0.024, 0.022, 6);
            }
            g.bar(v3(x, 0.30, -0.20), v3(x, 0.30, 0.20), 0.016, 0.016, 6);
        }
        g.at(v3(0.42, 0.74, 0.02), |g| {
            basket(g);
            for k in 0..9 {
                let a = TAU * k as f32 / 6.0;
                peach(g, if k < 6 { v3(a.cos() * 0.10, 0.135, a.sin() * 0.10) } else { v3(a.cos() * 0.045, 0.185, a.sin() * 0.045) }, 0.9 + 0.03 * k as f32, false);
            }
        });
    }));
    b.solid("orchard book", Support::Rests, |g| g.place(t + v3(-0.28, 0.741, 0.02), Quat::from_rotation_y(0.12), |g| props::open_book(g, 0.34, [0.22, 0.26, 0.14], 15)));
    b.interact(Interact::new("orchard-book", "Read the orchard book", Verb::Read("orchard-book"), t + v3(-0.28, 0.79, 0.02), 0.25, 2.3));

    b.a.triggers.push(Trigger { id: "orchard", center: v3(-X + 1.7, 1.5, 0.0), half: v3(1.3, 2.0, 2.0), text: "Not a sound. Not a leaf. All along the rows there are peaches in the air, on their way down, and not getting there.", checkpoint: true });
    b.opening("in from the green", &[v3(-X + 0.1, 0.03, 0.0), v3(-6.5, 0.03, 0.0), v3(-4.0, 0.03, 1.55), v3(-1.5, 0.03, 0.0), v3(6.4, 0.03, 0.0)]);
    b.a.spawn = Iso::yaw(v3(-X + 1.5, 0.03, 0.0), -FRAC_PI_2);
    b.a.floor = -8.0;
    let far = 200.0;
    b.a.beyond = vec![(v3(-far, 2.4, -far), v3(far, 60.0, -Z + 0.3)), (v3(-far, 2.4, Z - 0.3), v3(far, 60.0, far)), (v3(-far, 2.4, -far), v3(-X + 0.3, 60.0, far)), (v3(X - 0.3, 2.4, -far), v3(far, 60.0, far))];
    b.a.turned = "You are not the sort of person who climbs walls. It has been a long day.";
    w.areas.push(b.finish());
    yews.plant(w, area);
    for (p, t, s) in later {
        kinds.plant_sized(w, area, 3, p - Vec3::Y * 0.05, t, s, 1.05);
    }
    // Shade over the lookout, from well behind it.
    kinds.plant_sized(w, area, 0, v3(X + 5.0, -0.05, 9.5), 0.7, 0.9, 1.0);

    let flat = |_: f32, _: f32| 0.0;
    let on_path = |p: Vec2| {
        let r = |lo: Vec2, hi: Vec2| p.cmpgt(lo - 0.12).all() && p.cmplt(hi + 0.12).all();
        r(v2(-X, -1.25), v2(DIAL.x, 1.25)) || r(v2(DIAL.x, -0.65), v2(BEAN.x + 0.3, 0.65)) || r(v2(BEAN.x - 1.0, -0.65), v2(BEAN.x + 0.3, BEAN.z)) || r(v2(3.0, WAY.0), v2(4.3, 0.0)) || r(v2(1.0, WAY.0), v2(3.0, WAY.1)) || (p - v2(DIAL.x, DIAL.z)).length() < 2.2 || (p - v2(BEAN.x, BEAN.z)).length() < 1.5
    };
    let grass = |p: Vec2| {
        let hedge = p.x > YARD.0.x - 0.1 && p.x < YARD.1.x + 0.1 && p.y > YARD.0.y - 0.1 && p.y < YARD.1.y + 0.1 && !(p.x > YARD.0.x + 0.9 && p.x < YARD.1.x - 0.9 && p.y > YARD.0.y + 0.9 && p.y < YARD.1.y - 0.9);
        p.x.abs() < X - 0.3 && p.y.abs() < Z - 0.3 && !on_path(p) && !hedge && !(p.cmpgt(lawn.0).all() && p.cmplt(lawn.1).all())
    };
    let all = (v2(-X, -Z), v2(X, Z));
    sown.sow(w, area, LAWN, 600, all, 17.0, &flat, &grass);
    sown.sow(w, area, DAISY, 601, all, 1.6, &flat, &grass);
    sown.sow(w, area, LONG, 602, all, 2.4, &flat, &|p| grass(p) && (p.x.abs() > 5.0 || p.y.abs() > 3.0) && rows.iter().any(|r| (p - v2(r.0, r.1)).length() < 1.3));
    // It stands up again all round where the walls were.
    sown.sow(w, area, LONG, 603, (lawn.0 - 0.5, lawn.1 + 0.5), 16.0, &flat, &|p| !(p.cmpgt(lawn.0 + 0.04).all() && p.cmplt(lawn.1 - 0.04).all()) && p.x > -X + 0.5);
    let away = |p: Vec2| p.x.abs() > X + 5.0 || p.y.abs() > Z + 5.0;
    kinds.wood(w, area, 610, 120, 100.0, &ground, &away);
    area
}

/// A round basket, open at the top.
fn basket(g: &mut Geo) {
    g.mat(Mat::Wood, [0.62, 0.48, 0.28]);
    for k in 0..7 {
        let y = 0.012 + 0.022 * k as f32;
        let r = 0.150 + 0.006 * k as f32;
        let ring: Vec<Vec3> = (0..24).map(|i| { let a = TAU * i as f32 / 24.0; let w = r + if (i + k) % 2 == 0 { 0.004 } else { -0.004 }; v3(a.cos() * w, y, a.sin() * w) }).collect();
        g.sweep(&ngon(5, 0.0125, 0.0), &ring, Vec3::Y, true, false);
    }
    g.lathe(&[v2(0.0, 0.004), v2(0.152, 0.004), v2(0.152, 0.014), v2(0.0, 0.014)], 20);
}
