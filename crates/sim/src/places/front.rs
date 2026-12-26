//! The great front of the Spire: the doors, the porch round them, and the
//! porter's hall just inside. Outside and inside are built from the same
//! drawing, so the doorway between them always agrees with itself.

use super::{figures, props, tower};
use crate::geo::*;
use crate::level::*;
use crate::rng::Rng;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The opening in the wall. Local coordinates: the middle of the sill is the
/// origin and +z is out of doors.
pub const GREAT: Hole = Hole { x: 0.0, w: 13.0, sill: 0.0, spring: 19.0, rise: 1.5 };
const LEAF_H: f32 = 19.0;
/// The hinge line.
const ZD: f32 = -2.2;
/// How far each leaf stands open.
const AJAR: f32 = 24.0 * PI / 180.0;
const BRONZE: [f32; 3] = [0.46, 0.35, 0.24];

/// Where the two leaves' edges are, and how far apart.
pub fn gap() -> (f32, f32) {
    let w = GREAT.w * 0.5;
    (ZD - w * AJAR.sin(), 2.0 * w * (1.0 - AJAR.cos()))
}

/// The doorway through the gap, for one side or the other.
pub fn gate_pose(origin: Vec3, inside: bool) -> (Iso, Hole) {
    let (z, w) = gap();
    let yaw = if inside { PI } else { 0.0 };
    (Iso::yaw(origin + v3(0.0, 0.0, z), yaw), Hole { x: 0.0, w, sill: 0.0, spring: LEAF_H, rise: 0.0 })
}

/// Height of the pointed arch at x.
fn arch_y(o: &Hole, x: f32) -> f32 {
    let h = o.w * 0.5;
    let top = o.rise * h;
    let r = (h * h + top * top) / (2.0 * h);
    let q = x.abs() + r - h;
    o.spring + (r * r - q * q).max(0.0).sqrt()
}

/// One leaf, lying along +x from its hinge, face towards +z.
fn leaf(g: &mut Geo, back: bool) {
    let w = GREAT.w * 0.5;
    let t = 0.25;
    g.mat(Mat::Bronze, BRONZE);
    g.split = 3.0;
    g.boxy(v3(0.0, 0.03, -t), v3(w, LEAF_H, t));
    g.split = 1e9;
    let sides: &[f32] = if back { &[1.0, -1.0] } else { &[1.0] };
    for &s in sides {
        g.with(Affine3A::from_scale(v3(1.0, 1.0, s)), |g| {
            let z = t;
            // Rails and stiles.
            g.mat(Mat::Bronze, BRONZE.map(|c| c * 1.12));
            let rail = |g: &mut Geo, a: Vec3, b: Vec3| g.bevel(a + v3(0.0, 0.0, z - 0.02), b + v3(0.0, 0.0, z + 0.09), 0.03);
            rail(g, v3(0.0, 0.03, 0.0), v3(0.45, LEAF_H, 0.0));
            rail(g, v3(w - 0.45, 0.03, 0.0), v3(w, LEAF_H, 0.0));
            for y in [0.03, 2.3, 4.6, 15.2, 17.2, LEAF_H - 0.4] {
                rail(g, v3(0.45, y, 0.0), v3(w - 0.45, y + 0.4, 0.0));
            }
            for y in [0.43, 2.7, 15.6, 17.6] {
                let h = if y > 17.0 { LEAF_H - 0.4 - y } else if y < 1.0 { 1.87 } else if y < 3.0 { 1.9 } else { 1.6 };
                for k in 0..3 {
                    let pw = (w - 0.9) / 3.0;
                    let x = 0.45 + pw * k as f32;
                    g.bevel(v3(x + 0.12, y + 0.12, z - 0.02), v3(x + pw - 0.12, y + h - 0.12, z + 0.07), 0.05);
                    g.at(v3(x + pw * 0.5, y + h * 0.5, z + 0.05), |g| g.with(Affine3A::from_scale(v3(0.16, 0.16, 0.10)), |g| figures::ball(g, 10)));
                }
            }
            for k in 0..9 {
                for x in [0.22, w - 0.22] {
                    g.at(v3(x, 1.2 + 2.1 * k as f32, z + 0.08), |g| g.with(Affine3A::from_scale(v3(0.10, 0.10, 0.07)), |g| figures::ball(g, 8)));
                }
            }
            // Half of the sun, cut down the middle where the leaves meet.
            let c = v3(w, 10.0, z);
            let ring = |g: &mut Geo, r: f32, sec: f32| {
                let p: Vec<Vec3> = (0..=20).map(|i| {
                    let a = FRAC_PI_2 + PI * i as f32 / 20.0;
                    c + v3(a.cos() * r, a.sin() * r, 0.05)
                }).collect();
                g.sweep(&ngon(6, sec, 0.0), &p, Vec3::Z, false, true);
            };
            g.mat(Mat::Gilt, props::BRASS.map(|c| c * 0.80));
            ring(g, 4.55, 0.13);
            ring(g, 2.05, 0.11);
            for i in 0..12 {
                let a = FRAC_PI_2 + PI * (i as f32 + 0.5) / 12.0;
                let (len, wd) = if i % 2 == 0 { (4.35, 0.26) } else { (3.6, 0.17) };
                let (d, s) = (v3(a.cos(), a.sin(), 0.0), v3(-a.sin(), a.cos(), 0.0));
                let (b0, b1, tip) = (c + d * 2.1 + s * wd, c + d * 2.1 - s * wd, c + d * len);
                let up = v3(0.0, 0.0, 0.13);
                let ridge = c + d * 2.1 + up;
                g.tri(b1, tip, ridge);
                g.tri(ridge, tip, b0);
                g.tri(b0, b1, ridge);
            }
            // The disc itself, smooth and slightly domed.
            for i in 0..14 {
                let (a0, a1) = (FRAC_PI_2 + PI * i as f32 / 14.0, FRAC_PI_2 + PI * (i + 1) as f32 / 14.0);
                let p = |a: f32, r: f32, h: f32| c + v3(a.cos() * r, a.sin() * r, h);
                g.quad(p(a0, 1.2, 0.14), p(a0, 1.95, 0.02), p(a1, 1.95, 0.02), p(a1, 1.2, 0.14));
                g.tri(c + v3(0.0, 0.0, 0.18), p(a0, 1.2, 0.14), p(a1, 1.2, 0.14));
            }
        });
    }
}

/// Wall, arch, tympanum and the two leaves standing ajar.
pub fn doors(g: &mut Geo, half: f32, top: f32, back: bool, stone: [f32; 3]) {
    g.mat(Mat::Ashlar, stone);
    let mut holes = vec![GREAT];
    if !back {
        for s in [-1.0f32, 1.0] {
            holes.push(Hole { x: s * 18.4, w: 4.6, sill: 5.0, spring: 40.0, rise: 1.7 });
        }
    }
    g.split = 6.0;
    g.at(v3(0.0, 0.0, -3.0), |g| g.wall(-half, half, 0.0, top, 4.0, &holes));
    g.split = 1e9;
    // Tympanum over the leaves.
    g.mat(Mat::Carved, stone.map(|c| c * 0.92));
    g.at(v3(0.0, 0.0, -3.45), |g| g.wall_top(-6.5, 6.5, LEAF_H + 0.02, 3.1, &[], &|x| arch_y(&GREAT, x) + 0.02, 18));
    g.quad(v3(-6.5, LEAF_H + 0.02, -5.0), v3(6.5, LEAF_H + 0.02, -5.0), v3(6.5, LEAF_H + 0.02, -1.9), v3(-6.5, LEAF_H + 0.02, -1.9));
    for s in [-1.0f32, 1.0] {
        g.place(v3(s * 6.5, 0.0, ZD), Quat::from_rotation_y(-s * AJAR), |g| {
            g.with(Affine3A::from_scale(v3(-s, 1.0, 1.0)), |g| leaf(g, back))
        });
    }
}

/// Everything round the doors that is seen from the valley.
pub fn porch(g: &mut Geo, stone: [f32; 3]) {
    // Orders of the arch, stepping out towards you.
    for k in 0..4 {
        let kf = k as f32;
        g.mat(Mat::Carved, stone.map(|c| c * (0.90 + 0.04 * kf)));
        g.arch_trim(GREAT, -1.0, &trim_section(kf * 1.3, 1.32, 0.9 + kf), 22);
        // A shaft in each angle.
        for s in [-1.0f32, 1.0] {
            let (x, z) = (s * (6.5 + 1.3 * (kf + 1.0) - 0.32), 0.05 + kf);
            g.at(v3(x, 0.0, z), |g| {
                g.lathe(&[v2(0.0, 0.0), v2(0.46, 0.0), v2(0.46, 0.5), v2(0.30, 0.8), v2(0.26, 1.0), v2(0.26, 17.4), v2(0.34, 17.6), v2(0.32, 17.9), v2(0.52, 18.9), v2(0.52, 19.2), v2(0.0, 19.2)], 10)
            });
        }
    }
    // Gable.
    let gable = Hole { x: 0.0, w: 22.6, sill: 0.0, spring: 19.0, rise: 1.34 };
    let line = |x: f32| 60.0 - 2.45 * x.abs();
    g.mat(Mat::Ashlar, stone);
    g.split = 5.0;
    g.at(v3(0.0, 0.0, 0.7), |g| g.wall_top(-13.6, 13.6, 0.0, 3.4, &[gable], &line, 22));
    g.split = 1e9;
    g.mat(Mat::Carved, stone);
    for s in [-1.0f32, 1.0] {
        // Raking cornice with crockets.
        let (a, b) = (v3(s * 14.6, line(14.6), 0.9), v3(0.0, 61.2, 0.9));
        let sec = [v2(-0.7, -2.3), v2(0.5, -2.3), v2(0.5, 2.3), v2(-0.7, 2.3)];
        g.sweep(&sec, &[a, b], Vec3::Z, false, true);
        for i in 1..9 {
            let p = a.lerp(b, i as f32 / 9.0) + v3(s * 0.7, 0.4, 0.8);
            g.place(p, Quat::from_rotation_z(-s * 0.9), |g| g.with(Affine3A::from_scale(v3(0.55, 1.15, 0.55)), |g| figures::ball(g, 7)));
        }
        // Buttress shafts either side, with pinnacles.
        g.at(v3(s * 14.6, 0.0, 1.0), |g| {
            let q = |r: f32| [v2(-r, -r), v2(r, -r), v2(r, r), v2(-r, r)];
            g.prism(&q(1.45), 0.0, 26.0);
            g.at(v3(0.0, 26.0, 0.0), |g| g.taper(&q(1.7), 0.0, 1.0, 0.72, v2(0.0, 0.0)));
            g.prism(&q(1.05), 26.0, 40.0);
            g.at(v3(0.0, 40.0, 0.0), |g| g.taper(&q(1.45), 0.0, 13.0, 0.03, v2(0.0, 0.0)));
            for y in [3.0f32, 14.0] {
                g.mat(Mat::Wax, [0.05, 0.05, 0.055]);
                g.boxy(v3(-0.72, y, 1.40), v3(0.72, y + 7.0, 1.47));
                g.mat(Mat::Carved, stone.map(|c| c * 0.95));
                g.at(v3(0.0, y, 1.9), |g| g.lathe(&[v2(0.55, -0.9), v2(0.55, 0.0), v2(0.45, 2.4), v2(0.50, 4.2), v2(0.25, 4.8), v2(0.30, 5.5), v2(0.0, 6.4)], 8));
                g.at(v3(0.0, y - 0.9, 1.6), |g| g.taper(&q(0.5), -1.6, 0.0, 1.7, v2(0.0, 0.0)));
            }
            g.mat(Mat::Carved, stone);
        });
    }
    // A blind wheel in the gable.
    let c = v3(0.0, 42.5, 2.42);
    let ring = |g: &mut Geo, r: f32, s: f32| {
        let p: Vec<Vec3> = (0..28).map(|i| {
            let a = TAU * i as f32 / 28.0;
            c + v3(a.cos() * r, a.sin() * r, 0.0)
        }).collect();
        g.sweep(&ngon(6, s, 0.0), &p, Vec3::Z, true, false);
    };
    g.mat(Mat::Wax, tower::DARK);
    for i in 0..28 {
        let (a, b) = (TAU * i as f32 / 28.0, TAU * (i + 1) as f32 / 28.0);
        g.tri(c, c + v3(a.cos(), a.sin(), 0.0) * 4.6 + v3(0.0, 0.0, 0.02), c + v3(b.cos(), b.sin(), 0.0) * 4.6 + v3(0.0, 0.0, 0.02));
    }
    g.mat(Mat::Carved, stone);
    ring(g, 4.7, 0.42);
    ring(g, 1.5, 0.26);
    for i in 0..12 {
        let a = TAU * i as f32 / 12.0;
        let d = v3(a.cos(), a.sin(), 0.0);
        g.bar(c + d * 1.5, c + d * 4.6, 0.20, 0.20, 6);
    }
    // His face over the door.
    g.at(v3(0.0, LEAF_H - 0.1, -1.92), |g| g.with(Affine3A::from_scale(v3(9.0, 9.0, 9.0)), |g| figures::emblem(g, [0.80, 0.76, 0.68])));
    g.mat(Mat::Carved, stone);
    g.bevel(v3(-6.5, LEAF_H - 0.55, -1.95), v3(6.5, LEAF_H + 0.15, -1.05), 0.12);
    // Dark glass and mullions in the tall side lights.
    for s in [-1.0f32, 1.0] {
        let (x, w) = (s * 18.4, 4.6);
        g.mat(Mat::Wax, tower::DARK);
        g.quad(v3(x - w * 0.5, 5.0, -4.6), v3(x + w * 0.5, 5.0, -4.6), v3(x + w * 0.5, 44.2, -4.6), v3(x - w * 0.5, 44.2, -4.6));
        g.mat(Mat::Carved, stone);
        for k in [-1.0f32, 0.0, 1.0] {
            g.boxy(v3(x + k * 1.15 - 0.16, 5.0, -4.5), v3(x + k * 1.15 + 0.16, 41.0 + 1.6 * (1.0 - k.abs()), -3.9));
        }
        for y in [12.0, 19.0, 26.0, 33.0, 40.0] {
            g.boxy(v3(x - 2.3, y, -4.5), v3(x + 2.3, y + 0.35, -4.0));
        }
        g.arch_trim(Hole { x, w, sill: 5.0, spring: 40.0, rise: 1.7 }, -1.0, &trim_section(0.0, 0.55, 0.6), 12);
        g.bevel(v3(x - 3.0, 4.3, -1.1), v3(x + 3.0, 5.0, -0.1), 0.1);
    }
}

/// The porter's hall: very tall, very plain, and swept.
pub fn threshold() -> (AreaBuilder, Vec<WickDef>) {
    let mut b = AreaBuilder::new("threshold", "The Porter's Hall");
    let stone = [0.70, 0.66, 0.60];
    let (hx, z0, z1, h) = (9.0f32, -5.0f32, -21.0f32, 26.0f32);
    b.a.env = Env {
        exposure: 2.0,
        ambient_up: v3(0.050, 0.056, 0.070),
        ambient_down: v3(0.036, 0.031, 0.026),
        mist: v3(0.020, 0.019, 0.018),
        mist_density: 0.010,
        mist_height: 30.0,
        shafts: 0.05,
        shaft_range: 22.0,
        echo: 0.85,
        weather: 0.05,
        motes: 1.0,
        shadow_range: 40.0,
        ..Default::default()
    };
    // What daylight finds its way in by the crack.
    b.a.zones.push(Zone { name: "hall", center: v3(0.0, h * 0.5, (z0 + z1) * 0.5), half: v3(hx + 1.0, h, 9.0), yaw: 0.0, sky: 0.0, echo: 0.85, fill: v3(0.020, 0.021, 0.026), soft: 0.5 });
    b.a.probes = Some((v3(-hx + 0.3, 0.25, z1 + 0.3), v3(hx - 0.3, h - 0.5, z0 - 0.3), 1.7));
    b.solid("hall doors", Support::Shell, |g| doors(g, hx + 1.0, h, true, stone));
    b.solid("hall floor", Support::Shell, |g| {
        g.split = 3.0;
        g.mat(Mat::Tile, [0.52, 0.49, 0.46]);
        g.boxy(v3(-hx - 1.0, -0.6, z1 - 1.0), v3(hx + 1.0, 0.0, -1.0));
    });
    b.solid("hall walls", Support::Shell, |g| {
        g.split = 4.0;
        g.mat(Mat::Ashlar, stone);
        g.boxy(v3(-hx - 1.0, 0.0, z1 - 1.0), v3(-hx, h, z0));
        g.boxy(v3(hx, 0.0, z1 - 1.0), v3(hx + 1.0, h, z0));
        let inner = Hole { x: 0.0, w: 4.4, sill: 0.0, spring: 5.2, rise: 1.55 };
        g.at(v3(0.0, 0.0, z1 - 0.5), |g| g.wall(-hx, hx, 0.0, h, 1.0, &[inner]));
        g.mat(Mat::Carved, stone);
        g.arch_trim(inner, z1, &trim_section(0.0, 0.5, 0.35), 16);
        // Ribs up the walls and across the ceiling.
        for z in [-8.4f32, -13.0, -17.6] {
            for s in [-1.0f32, 1.0] {
                g.bevel(v3(s * hx - 0.45, 0.0, z - 0.35), v3(s * hx + 0.45, h - 2.0, z + 0.35), 0.08);
            }
            g.at(v3(0.0, 0.0, z), |g| {
                let p: Vec<Vec3> = arch_points(hx * 2.0 - 0.4, h - 10.0, 1.05, 18).into_iter().map(|p| p.extend(0.0)).collect();
                g.sweep(&[v2(-0.35, -0.3), v2(0.35, -0.3), v2(0.35, 0.3), v2(-0.35, 0.3)], &p, Vec3::Z, false, true);
            });
        }
        g.boxy(v3(-hx - 1.0, h, z1 - 1.0), v3(hx + 1.0, h + 0.8, -1.0));
    });
    b.solid("inner doors", Support::Fixed, |g| {
        for s in [-1.0f32, 1.0] {
            g.mat(Mat::Wood, [0.34, 0.23, 0.15]);
            g.boxy(v3(s * 0.015, 0.01, z1 - 0.62), v3(s * 2.2, 5.2, z1 - 0.42));
            for k in 0..4 {
                g.bevel(v3(s * 0.2, 0.25 + 1.25 * k as f32, z1 - 0.45), v3(s * 2.0, 1.3 + 1.25 * k as f32, z1 - 0.36), 0.03);
            }
            g.mat(Mat::Iron, [0.3, 0.29, 0.28]);
            g.bevel(v3(s * 0.1, 1.35, z1 - 0.42), v3(s * 0.28, 1.75, z1 - 0.30), 0.02);
        }
        g.mat(Mat::Wood, [0.30, 0.20, 0.13]);
        g.at(v3(0.0, 0.0, z1 - 0.52), |g| {
            let o = Hole { x: 0.0, w: 4.4, sill: 0.0, spring: 5.2, rise: 1.55 };
            g.wall_top(-2.2, 2.2, 5.2, 0.2, &[], &|x| arch_y(&o, x), 14)
        });
    });
    b.a.interacts.push(Interact {
        id: "inner-doors",
        verb: Verb::Listen(&["Locked. On the far side somebody has hung a coat over the keyhole."]),
        prompt: "Try the door",
        pos: v3(0.2, 1.5, z1 - 0.36),
        size: 0.45,
        reach: 2.4,
        dark: false,
        when: "",
        until: "",
    });

    // The porter's corner.
    let desk = v3(4.9, 0.0, -11.4);
    b.solid("porter's desk", Support::Rests, |g| g.place(desk, Quat::from_rotation_y(-0.35), |g| {
        g.mat(Mat::Wood, props::OAK);
        g.bevel(v3(-1.1, 0.98, -0.45), v3(1.1, 1.05, 0.45), 0.015);
        g.mat(Mat::Wood, props::OAK.map(|c| c * 0.75));
        g.boxy(v3(-1.02, 0.0, -0.38), v3(1.02, 0.98, 0.38));
        for k in 0..3 {
            let x = -0.68 + 0.68 * k as f32;
            g.bevel(v3(x - 0.29, 0.12, 0.36), v3(x + 0.29, 0.86, 0.405), 0.015);
        }
    }));
    let on = |p: Vec3| desk + Quat::from_rotation_y(-0.35) * p;
    b.solid("register", Support::Rests, |g| g.place(on(v3(-0.15, 1.05, 0.0)), Quat::from_rotation_y(-0.35), |g| {
        g.mat(Mat::Cloth, [0.22, 0.10, 0.08]);
        g.boxy(v3(-0.42, 0.0, -0.29), v3(0.42, 0.012, 0.29));
        g.mat(Mat::Paper, [0.88, 0.83, 0.70]);
        for s in [-1.0f32, 1.0] {
            g.quad(v3(if s < 0.0 { -0.40 } else { 0.0 }, if s < 0.0 { 0.022 } else { 0.045 }, 0.27), v3(if s < 0.0 { 0.0 } else { 0.40 }, if s < 0.0 { 0.045 } else { 0.022 }, 0.27), v3(if s < 0.0 { 0.0 } else { 0.40 }, if s < 0.0 { 0.045 } else { 0.022 }, -0.27), v3(if s < 0.0 { -0.40 } else { 0.0 }, if s < 0.0 { 0.022 } else { 0.045 }, -0.27));
            g.boxy(v3(if s < 0.0 { -0.40 } else { 0.0 }, 0.012, -0.27), v3(if s < 0.0 { 0.0 } else { 0.40 }, 0.021, 0.27));
        }
        // Ruled lines.
        g.mat(Mat::Ash, [0.18, 0.15, 0.14]);
        for s in [-1.0f32, 1.0] {
            for i in 0..11 {
                let zz = -0.22 + 0.040 * i as f32;
                if s > 0.0 && i > 4 {
                    break;
                }
                let (xa, xb) = (s * 0.05, s * (0.20 + 0.15 * ((i * 7 % 5) as f32 / 5.0)));
                let y = |x: f32| 0.0465 - 0.0575 * x.abs();
                let (l, r) = (xa.min(xb), xa.max(xb));
                g.quad(v3(l, y(l), zz + 0.007), v3(r, y(r), zz + 0.007), v3(r, y(r), zz), v3(l, y(l), zz));
            }
        }
    }));
    b.a.interacts.push(Interact {
        id: "register",
        verb: Verb::Finish("register"),
        prompt: "Read the register",
        pos: on(v3(-0.15, 1.08, 0.0)),
        size: 0.36,
        reach: 2.4,
        dark: false,
        when: "",
        until: "",
    });
    let lamp = on(v3(0.72, 1.05, -0.12));
    b.solid("desk candle", Support::Rests, |g| g.at(lamp, |g| {
        g.mat(Mat::Gilt, props::BRASS);
        g.lathe(&[v2(0.0, 0.0), v2(0.075, 0.0), v2(0.08, 0.015), v2(0.02, 0.03), v2(0.018, 0.14), v2(0.045, 0.16), v2(0.0, 0.16)], 16);
        g.at(v3(0.0, 0.16, 0.0), |g| { props::candle(g, 0.022, 0.16); });
    }));
    b.solid("inkwell", Support::Rests, |g| g.at(on(v3(0.40, 1.05, -0.22)), |g| {
        g.mat(Mat::Gilt, props::BRASS.map(|c| c * 0.7));
        g.lathe(&[v2(0.0, 0.0), v2(0.045, 0.0), v2(0.045, 0.045), v2(0.02, 0.06), v2(0.02, 0.07), v2(0.0, 0.07)], 12);
        g.mat(Mat::Paper, [0.80, 0.78, 0.74]);
        g.bar(v3(0.0, 0.05, 0.0), v3(0.09, 0.26, 0.05), 0.004, 0.010, 5);
    }));
    // The clock, stopped where they all stop.
    let clock = v3(hx - 0.02, 3.2, -11.0);
    b.solid("clock", Support::Fixed, |g| g.place(clock, Quat::from_rotation_y(-FRAC_PI_2), |g| {
        g.mat(Mat::Wood, props::OAK.map(|c| c * 0.7));
        g.bevel(v3(-0.55, -1.0, -0.02), v3(0.55, 0.62, 0.20), 0.03);
        g.at(v3(0.0, 0.62, 0.09), |g| g.taper(&[v2(-0.62, -0.12), v2(0.62, -0.12), v2(0.62, 0.12), v2(-0.62, 0.12)], 0.0, 0.34, 0.05, v2(0.0, 0.0)));
        let disc = |g: &mut Geo, r: f32, z: f32, y: f32| {
            for i in 0..28 {
                let (a, b) = (TAU * i as f32 / 28.0, TAU * (i + 1) as f32 / 28.0);
                g.tri(v3(0.0, y, z), v3(a.cos() * r, y + a.sin() * r, z), v3(b.cos() * r, y + b.sin() * r, z));
            }
        };
        g.mat(Mat::Gilt, props::BRASS);
        disc(g, 0.44, 0.205, 0.12);
        g.mat(Mat::Paper, [0.90, 0.86, 0.74]);
        disc(g, 0.40, 0.210, 0.12);
        g.mat(Mat::Ash, [0.06, 0.06, 0.07]);
        for i in 0..12 {
            g.place(v3(0.0, 0.12, 0.212), Quat::from_rotation_z(-TAU * i as f32 / 12.0), |g| {
                let w = if i % 3 == 0 { 0.016 } else { 0.008 };
                g.boxy(v3(-w, 0.30, 0.0), v3(w, 0.37, 0.004));
            });
        }
        // Twelve minutes past seven.
        for (turn, len, w) in [(TAU * (7.0 + 12.0 / 60.0) / 12.0, 0.21, 0.016), (TAU * 12.0 / 60.0, 0.32, 0.010)] {
            g.place(v3(0.0, 0.12, 0.214), Quat::from_rotation_z(-turn), |g| g.boxy(v3(-w, -0.05, 0.0), v3(w, len, 0.008)));
        }
        g.mat(Mat::Gilt, props::BRASS);
        g.at(v3(0.0, -0.62, 0.205), |g| g.with(Affine3A::from_scale(v3(0.15, 0.15, 0.03)), |g| figures::ball(g, 14)));
        g.bar(v3(0.0, -0.30, 0.21), v3(0.0, -0.5, 0.21), 0.008, 0.008, 5);
    }));
    b.a.interacts.push(Interact {
        id: "clock",
        verb: Verb::Listen(&["Twelve minutes past seven. The pendulum is warm, as if somebody had just let go of it."]),
        prompt: "Look at the clock",
        pos: v3(hx - 0.22, 3.2, -11.0),
        size: 0.7,
        reach: 3.8,
        dark: false,
        when: "",
        until: "",
    });
    // A bed, made up.
    b.solid("bed", Support::Rests, |g| g.at(v3(7.3, 0.0, -16.2), |g| {
        g.mat(Mat::Wood, props::OAK.map(|c| c * 0.8));
        g.bevel(v3(-0.60, 0.0, -1.1), v3(0.60, 1.25, -1.0), 0.02);
        g.bevel(v3(-0.60, 0.0, 1.0), v3(0.60, 0.75, 1.1), 0.02);
        g.boxy(v3(-0.55, 0.22, -1.0), v3(0.55, 0.36, 1.0));
        g.mat(Mat::Cloth, [0.88, 0.86, 0.80]);
        g.bevel(v3(-0.53, 0.36, -0.98), v3(0.53, 0.56, 0.98), 0.06);
        g.bevel(v3(-0.36, 0.55, -0.94), v3(0.36, 0.68, -0.54), 0.055);
        g.mat(Mat::Cloth, [0.18, 0.28, 0.42]);
        g.bevel(v3(-0.58, 0.34, -0.16), v3(0.58, 0.60, 1.0), 0.05);
        // The corner turned down.
        g.mat(Mat::Cloth, [0.90, 0.88, 0.82]);
        g.bevel(v3(-0.585, 0.40, -0.40), v3(0.585, 0.605, -0.12), 0.04);
    }));
    b.a.interacts.push(Interact {
        id: "bed",
        verb: Verb::Listen(&["Clean sheets, the corner turned down. There is a hot brick in it."]),
        prompt: "Look at the bed",
        pos: v3(7.3, 0.6, -16.4),
        size: 0.6,
        reach: 2.8,
        dark: false,
        when: "",
        until: "",
    });
    // A bell board and a row of empty hooks.
    b.solid("key board", Support::Fixed, |g| g.place(v3(hx - 0.02, 1.75, -14.0), Quat::from_rotation_y(-FRAC_PI_2), |g| {
        g.mat(Mat::Wood, props::OAK.map(|c| c * 0.6));
        g.bevel(v3(-0.9, -0.45, -0.02), v3(0.9, 0.45, 0.04), 0.012);
        g.mat(Mat::Gilt, props::BRASS);
        for r in 0..3 {
            for c in 0..8 {
                let (x, y) = (-0.77 + 0.22 * c as f32, 0.28 - 0.29 * r as f32);
                g.bar(v3(x, y, 0.03), v3(x, y - 0.01, 0.075), 0.005, 0.005, 5);
                if (r * 8 + c) != 13 {
                    g.boxy(v3(x - 0.012, y - 0.15, 0.052), v3(x + 0.012, y, 0.058));
                    g.boxy(v3(x - 0.028, y - 0.20, 0.052), v3(x + 0.028, y - 0.15, 0.058));
                }
            }
        }
    }));
    b.a.interacts.push(Interact {
        id: "keys",
        verb: Verb::Listen(&["Twenty-four hooks, twenty-three keys. The wood behind the empty one is a paler brown."]),
        prompt: "Look at the keys",
        pos: v3(hx - 0.08, 1.75, -14.0),
        size: 0.6,
        reach: 2.8,
        dark: false,
        when: "",
        until: "",
    });
    b.solid("broom", Support::Rests, |g| {
        g.mat(Mat::Wood, props::OAK);
        g.bar(v3(-8.55, 0.10, -9.6), v3(-8.88, 1.62, -9.6), 0.014, 0.014, 6);
        g.mat(Mat::Grass, [0.75, 0.62, 0.38]);
        g.place(v3(-8.52, 0.0, -9.6), Quat::from_rotation_z(0.21), |g| g.lathe(&[v2(0.0, 0.0), v2(0.16, 0.0), v2(0.05, 0.30), v2(0.0, 0.32)], 9));
    });
    // Sconces, one either side of the inner doors.
    let mut wicks = vec![WickDef { id: "desk".into(), area: 1, pos: lamp + v3(0.0, 0.34, 0.0), body: None, fuel: Fuel::Candle, lit: true, shadow: true, mesh: None }];
    for (i, s) in [-1.0f32, 1.0].iter().enumerate() {
        let at = v3(s * 3.4, 2.3, z1 + 0.22);
        b.solid("sconce", Support::Fixed, |g| {
            g.mat(Mat::Iron, [0.28, 0.26, 0.25]);
            g.bar(v3(at.x, 2.1, z1 - 0.02), v3(at.x, 2.24, z1 + 0.22), 0.018, 0.018, 6);
            g.at(at, |g| {
                g.lathe(&[v2(0.0, -0.06), v2(0.03, -0.05), v2(0.09, 0.0), v2(0.0, 0.0)], 12);
                props::candle(g, 0.032, 0.20);
            });
        });
        wicks.push(WickDef { id: format!("sconce-{i}"), area: 1, pos: at + v3(0.0, 0.228, 0.0), body: None, fuel: Fuel::Candle, lit: true, shadow: false, mesh: None });
    }
    let (pose, o) = gate_pose(Vec3::ZERO, true);
    b.portal("door", pose, o);
    b.opening("great door, inside", &[pose.point(v3(0.0, 0.0, 2.0)), pose.point(v3(0.0, 0.0, -1.6))]);
    b.a.triggers.push(Trigger {
        id: "inside",
        center: v3(0.0, 2.0, -10.0),
        half: v3(9.0, 4.0, 3.2),
        text: "The noises of the valley stop at the sill. In here somebody has swept.",
        checkpoint: true,
    });
    b.a.spawn = Iso::yaw(v3(0.0, 0.0, -9.0), 0.0);
    b.a.floor = -6.0;
    (b, wicks)
}

/// Loose stones of the porch, scorched and fallen, for the terrace.
pub fn fallen_blocks(g: &mut Geo, seed: u64, n: usize, spread: f32, stone: [f32; 3]) {
    let mut r = Rng::new(seed);
    for _ in 0..n {
        let (w, h, d) = (r.range(0.5, 1.5), r.range(0.4, 0.8), r.range(0.5, 1.0));
        let p = v3(r.s() * spread, 0.0, r.s() * spread * 0.6);
        g.mat(Mat::Ashlar, stone.map(|c| c * r.range(0.8, 1.0)));
        g.place(p + v3(0.0, h * 0.42, 0.0), Quat::from_rotation_y(r.f() * TAU) * Quat::from_rotation_x(r.s() * 0.10), |g| g.bevel(v3(-w, -h, -d) * 0.5, v3(w, h, d) * 0.5, 0.05));
    }
}
