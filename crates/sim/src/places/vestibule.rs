//! Milestone 2: the Vestibule. A tall sunlit nave with an angel chained up
//! in the middle of it, the ring where flame is learned, and the Warm Gate.
//! Behind one of the hangings, the room where lost things are kept.

use super::gothic::{self, facing, shade, Bay, Tint, Weave};
use super::{angel, figures, props};
use crate::geo::*;
use crate::level::*;
use crate::rng::Rng;
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Bays along the hall, and how long each is.
const N: usize = 5;
const BAY: f32 = 7.0;
pub const LONG: f32 = N as f32 * BAY;
/// Middle of the pier line, and the inside of the outer walls.
const HX: f32 = 5.5;
const AX: f32 = 10.0;
/// Half the thickness of the wall the piers carry.
const T: f32 = 0.55;
/// Where the side arches and the high vault begin.
const LOW: f32 = 4.7;
const HIGH: f32 = 14.0;

/// The doorway in from the porter's hall, and the way out at the far end.
pub const IN: Hole = Hole { x: 0.0, w: 4.4, sill: 0.0, spring: 5.2, rise: 1.55 };
pub const GATE: Hole = Hole { x: 0.0, w: 5.0, sill: 0.0, spring: 5.4, rise: 1.35 };
/// The height of the three suns over the gate.
const SUNS: f32 = 10.20;
const SNUG: Hole = Hole { x: 0.0, w: 1.7, sill: 0.0, spring: 2.15, rise: 0.5 };

const STONE: Tint = [0.93, 0.87, 0.78];

/// The way to the sun. It comes in on the +x side.
fn sun() -> Vec3 {
    v3(0.45, 0.46, 0.60).normalize()
}

pub fn part(w: &mut World, id: &'static str, area: usize, pose: Iso, mesh: Mesh, motion: Motion, by: Drive, speed: f32, noise: Noise) -> usize {
    w.meshes.push(mesh);
    w.parts.push(Part { on: None, id, area, pose, mesh: w.meshes.len() - 1, hull: None, solid: true, motion, by, speed, noise, plumb: false, flies: false });
    w.parts.len() - 1
}

/// One leaf of a pair of tall oak doors, hung at the origin and reaching `w`
/// along +x (or -x for `s` = -1). Alike on both faces.
pub fn oak_leaf(o: Hole, w: f32, s: f32, tint: Tint) -> Mesh {
    let mut g = Geo::default();
    let lap = w - o.w * 0.5;
    let mid = w * s;
    let top = move |x: f32| {
        // Where this point of the leaf is in the doorway.
        let d = (x * s - w).abs().min(o.w * 0.5) / (o.w * 0.5);
        let r = (1.0 + o.rise * o.rise) * 0.5;
        let q = d + r - 1.0;
        o.spring + (r * r - q * q).max(0.0).sqrt() * o.w * 0.5 + lap
    };
    g.mat(Mat::Wood, tint);
    let (x0, x1) = if s > 0.0 { (0.0, mid - 0.006) } else { (mid + 0.006, 0.0) };
    g.uv_scale = 1.0;
    g.wall_top(x0, x1, 0.012, 0.11, &[], &top, 16);
    // A strip over the join, on one leaf only.
    if s > 0.0 {
        g.mat(Mat::Panel, shade(tint, 1.1));
        for z in [-1.0f32, 1.0] {
            g.bevel(v3(mid - 0.05, 0.03, (z * 0.070).min(z * 0.105)), v3(mid + 0.05, top(mid) - 0.02, (z * 0.070).max(z * 0.105)), 0.012);
        }
    }
    for z in [-1.0f32, 1.0] {
        g.with(Affine3A::from_scale(v3(1.0, 1.0, z)), |g| {
            // Rails and stiles, planted on.
            g.mat(Mat::Panel, shade(tint, 1.25));
            for x in [0.10f32, 0.52, 0.94] {
                let x = x0 + (x1 - x0) * x;
                let h = top(x - 0.09).min(top(x + 0.09)) - 0.16;
                g.bevel(v3(x - 0.085, 0.10, 0.045), v3(x + 0.085, h, 0.095), 0.018);
            }
            for y in [0.10f32, 1.55, 2.95, 4.35, o.spring] {
                g.bevel(v3(x0 + 0.05, y, 0.045), v3(x1 - 0.05, y + 0.20, 0.090), 0.018);
            }
            // Straps, forged to a point with a curl either side.
            g.mat(Mat::Iron, [0.22, 0.21, 0.20]);
            for y in [0.95f32, 3.75, 5.0] {
                let l = w * 0.86 * s;
                let bar = [v3(0.0, y, 0.104), v3(l * 0.5, y, 0.104), v3(l, y, 0.104)];
                g.loft(3, Vec3::Y, false, true, 4, |i| bar[i], |i, k| {
                    let h = [0.062, 0.045, 0.012][i];
                    [v2(-0.010, -h), v2(0.012, -h), v2(0.012, h), v2(-0.010, h)][k]
                });
                for (at, dir) in [(0.30f32, 1.0f32), (0.30, -1.0), (0.58, 1.0), (0.58, -1.0)] {
                    let p: Vec<Vec3> = (0..=10)
                        .map(|i| {
                            let t = i as f32 / 10.0;
                            let a = t * 4.4;
                            let r = 0.21 * (1.0 - 0.62 * t);
                            v3(l * at + s * (0.21 * t * 0.4 + r * a.sin()), y + dir * (0.23 - r * a.cos()), 0.106)
                        })
                        .collect();
                    g.sweep(&ngon(6, 0.017, 0.0), &p, Vec3::Z, false, true);
                }
                for k in 0..7 {
                    g.at(v3(l * (0.05 + 0.13 * k as f32), y, 0.114), |g| g.with(Affine3A::from_scale(v3(0.020, 0.020, 0.012)), |g| figures::ball(g, 8)));
                }
            }
            // A ring to pull it by.
            let x = mid - s * 0.30;
            g.at(v3(x, 1.28, 0.10), |g| {
                g.with(Affine3A::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, 0.0), v2(0.075, 0.0), v2(0.065, 0.014), v2(0.030, 0.020), v2(0.022, 0.045), v2(0.0, 0.050)], 16));
                let p: Vec<Vec3> = (0..20).map(|i| { let a = TAU * i as f32 / 20.0; v3(a.cos() * 0.095, a.sin() * 0.095 - 0.095, 0.035) }).collect();
                g.sweep(&ngon(6, 0.011, 0.0), &p, Vec3::Z, true, false);
            });
        });
    }
    g.mesh
}

/// Half of the Warm Gate, middle of its foot at the origin.
fn warm_leaf(s: f32) -> Mesh {
    let mut g = Geo::default();
    let o = GATE;
    let w = o.w * 0.5;
    let bronze: Tint = [0.56, 0.40, 0.26];
    let top = move |x: f32| {
        // Seam at x = -s w / 2, frame at the other edge.
        let d = ((x + s * w * 0.5).abs() / w).min(1.0);
        let r = (1.0 + o.rise * o.rise) * 0.5;
        let q = d + r - 1.0;
        o.spring + (r * r - q * q).max(0.0).sqrt() * w + 0.25
    };
    g.mat(Mat::Bronze, bronze);
    g.wall_top(-w * 0.5 + 0.003, w * 0.5 + 0.12 * (s > 0.0) as i32 as f32, 0.012, 0.26, &[], &top, 14);
    if s < 0.0 {
        g.boxy(v3(-w * 0.5 - 0.12, 0.012, -0.13), v3(-w * 0.5 + 0.004, o.spring + 0.2, 0.13));
    }
    for z in [-1.0f32, 1.0] {
        g.with(Affine3A::from_scale(v3(1.0, 1.0, z)), |g| {
            g.mat(Mat::Bronze, shade(bronze, 1.15));
            for x in [-w * 0.5 + 0.09, w * 0.5 - 0.09] {
                g.bevel(v3(x - 0.09, 0.02, 0.11), v3(x + 0.09, top(x).min(top(x + 0.09)).min(top(x - 0.09)) - 0.30, 0.185), 0.022);
            }
            for k in 0..4 {
                let y = 0.02 + 1.38 * k as f32;
                g.bevel(v3(-w * 0.5 + 0.18, y, 0.11), v3(w * 0.5 - 0.18, y + 0.18, 0.180), 0.022);
                // Flames in relief, taller in the taller panels.
                g.mat(Mat::Gilt, shade(props::BRASS, 0.86));
                for j in 0..3 {
                    let x = (j as f32 - 1.0) * 0.56;
                    let h = if k == 3 { 1.5 } else { 0.92 } * if j == 1 { 1.0 } else { 0.76 };
                    let n = 8;
                    let wave = |t: f32| 0.10 * (t * 5.0 + j as f32 * 1.4 + k as f32).sin() * t;
                    g.loft(n, Vec3::Z, false, true, 5, |i| { let t = i as f32 / (n - 1) as f32; v3(x + wave(t), y + 0.24 + h * t, 0.128) }, |i, q| {
                        let t = i as f32 / (n - 1) as f32;
                        let f = 0.17 * (0.35 + 2.4 * t * (1.0 - t).powf(1.1)).min(1.0) * (1.0 - t * t * 0.96);
                        [v2(-f, -0.02), v2(f, -0.02), v2(f * 0.5, 0.045), v2(0.0, 0.075), v2(-f * 0.5, 0.045)][q]
                    });
                }
                g.mat(Mat::Bronze, shade(bronze, 1.15));
            }
        });
    }
    g.mesh
}

fn nave(w: &mut World) -> AreaBuilder {
    let mut b = AreaBuilder::new("vestibule", "The Vestibule");
    b.a.env = Env {
        sun_dir: sun(),
        sun: v3(1.0, 0.81, 0.57) * 13.0,
        sky: true,
        zenith: v3(0.22, 0.32, 0.48) * 1.9,
        horizon: v3(0.66, 0.64, 0.58) * 1.9,
        glow: v3(0.9, 0.66, 0.38) * 0.8,
        ground: v3(0.24, 0.22, 0.18),
        ambient_up: v3(0.10, 0.10, 0.11),
        ambient_down: v3(0.07, 0.06, 0.05),
        mist: v3(0.16, 0.14, 0.11),
        mist_density: 0.0035,
        mist_height: 60.0,
        exposure: 2.5,
        shafts: 0.0044,
        shaft_range: 42.0,
        shadow_range: 46.0,
        wind: 0.10,
        echo: 1.0,
        weather: 0.10,
        motes: 1.0,
        ..Default::default()
    };
    b.a.probes = Some((v3(-AX + 0.3, 0.3, -LONG + 0.3), v3(AX - 0.3, 19.6, -0.3), 1.9));
    // The outside of the doors, which only the porter's hall ever sees.
    b.a.zones.push(Zone { name: "porch", center: v3(0.0, 3.4, 0.55), half: v3(3.0, 4.5, 0.62), yaw: 0.0, sky: 0.0, echo: 1.0, fill: v3(0.026, 0.025, 0.026), soft: 0.1, hush: 0.0 });
    let trim = shade(STONE, 1.04);
    let mid = |k: usize| -BAY * (k as f32 + 0.5);

    // ---- Floor ----
    b.solid("vestibule floor", Support::Shell, |g| {
        g.split = 6.0;
        g.mat(Mat::Slate, [0.30, 0.29, 0.29]);
        g.boxy(v3(-AX - 1.0, -0.6, -LONG - 1.6), v3(AX + 1.0, -0.004, 1.0));
        g.split = 1e9;
        let slab = |g: &mut Geo, x0: f32, x1: f32, z0: f32, z1: f32, y: f32| {
            let e = 0.0025;
            g.quad(v3(x0 + e, y, z1 - e), v3(x1 - e, y, z1 - e), v3(x1 - e, y, z0 + e), v3(x0 + e, y, z0 + e));
        };
        let mut r = Rng::new(21);
        // Marble squares down the middle, turned on their points inside a border.
        let (hw, q) = (HX - 1.1, 1.1);
        let nx = 8;
        let nz = (LONG / q).round() as usize;
        let (dx, dz) = (hw * 2.0 / nx as f32, LONG / nz as f32);
        for i in 0..nx {
            for j in 0..nz {
                let k = r.range(0.92, 1.04);
                g.mat(Mat::Marble, if (i + j) % 2 == 0 { shade([0.84, 0.79, 0.71], k) } else { shade([0.17, 0.165, 0.175], k) });
                g.uv_scale = 1.0;
                let (x, z) = (-hw + dx * i as f32, -LONG + dz * j as f32);
                slab(g, x, x + dx, z, z + dz, 0.0);
            }
        }
        for s in [-1.0f32, 1.0] {
            let (a, c) = (s * hw, s * (HX + 0.9));
            let (x0, x1) = (a.min(c), a.max(c));
            for j in 0..N * 4 {
                g.mat(Mat::Marble, shade([0.46, 0.20, 0.15], r.range(0.9, 1.1)));
                slab(g, x0, x1, -BAY * 0.25 * (j + 1) as f32, -BAY * 0.25 * j as f32, 0.0);
            }
            g.mat(Mat::Tile, [0.74, 0.66, 0.57]);
            let (a, c) = (s * (HX + 0.9), s * (AX + 0.4));
            slab(g, a.min(c), a.max(c), -LONG, 0.0, 0.0);
        }
        g.mat(Mat::Marble, [0.30, 0.27, 0.26]);
        slab(g, -IN.w * 0.5 - 0.1, IN.w * 0.5 + 0.1, 0.0, 1.0, 0.0);
        slab(g, -GATE.w * 0.5 - 0.1, GATE.w * 0.5 + 0.1, -LONG - 1.6, -LONG, 0.0);
    });

    // ---- The walls the piers carry ----
    let high = |k: usize, s: f32| Hole { x: s * mid(k), w: 3.4, sill: 12.7, spring: 16.2, rise: 1.45 };
    b.solid("vestibule walls", Support::Shell, |g| {
        g.split = 5.0;
        for s in [-1.0f32, 1.0] {
            let at = facing(v3(s * HX, 0.0, 0.0), v3(-s, 0.0, 0.0));
            // Along this wall, x runs one way on one side and back on the other.
            let (x0, x1) = if s > 0.0 { (-LONG, 0.0) } else { (0.0, LONG) };
            g.place(at.p, at.q, |g| {
                g.mat(Mat::Ashlar, STONE);
                let arch = |k: usize| Hole { x: s * mid(k), w: 5.3, sill: LOW, spring: LOW, rise: 1.3 };
                let arches: Vec<Hole> = (0..N).map(arch).collect();
                g.wall(x0, x1, LOW, 9.6, T * 2.0, &arches);
                let small: Vec<Hole> = (0..N * 4).map(|i| Hole { x: s * (mid(i / 4) + (i % 4) as f32 * 1.32 - 1.98), w: 0.98, sill: 10.0, spring: 11.15, rise: 1.5 }).collect();
                g.wall(x0, x1, 9.6, 12.4, T * 2.0, &small);
                let tall: Vec<Hole> = (0..N).map(|k| high(k, s)).collect();
                g.wall(x0, x1, 12.4, 21.0, T * 2.0, &tall);
                // The passage behind the small arches.
                g.mat(Mat::Ashlar, shade(STONE, 0.62));
                g.boxy(v3(x0, 9.4, -2.2), v3(x1, 12.4, -1.9));
                g.boxy(v3(x0, 9.4, -1.9), v3(x1, 9.995, -T));
                g.boxy(v3(x0, 12.38, -2.2), v3(x1, 12.6, -T));
            });
        }
        // The outer walls.
        for s in [-1.0f32, 1.0] {
            let at = facing(v3(s * (AX + 0.5), 0.0, 0.0), v3(-s, 0.0, 0.0));
            let (x0, x1) = if s > 0.0 { (-LONG, 0.0) } else { (0.0, LONG) };
            g.place(at.p, at.q, |g| {
                g.mat(Mat::Ashlar, STONE);
                let holes: Vec<Hole> = if s > 0.0 { (0..N).map(|k| aisle(k)).collect() } else { vec![Hole { x: -mid(3), ..SNUG }] };
                g.wall(x0, x1, 0.0, 8.9, 1.0, &holes);
            });
        }
        // The two ends.
        g.mat(Mat::Ashlar, STONE);
        for s in [-1.0f32, 1.0] {
            for (z, t) in [(0.5f32, 1.0f32), (-LONG - 0.8, 1.6)] {
                let (a, c) = (s * (HX + T), s * (AX + 1.0));
                g.at(v3(0.0, 0.0, z), |g| g.wall(a.min(c), a.max(c), 0.0, 8.9, t, &[]));
            }
        }
        g.at(v3(0.0, 0.0, 0.5), |g| {
            g.wall(-HX - T, HX + T, 0.0, 9.4, 1.0, &[IN]);
            g.wall(-HX - T, HX + T, 9.4, 21.0, 1.0, &[west()]);
        });
        g.at(v3(0.0, 0.0, -LONG - 0.8), |g| {
            g.wall(-HX - T, HX + T, 0.0, 9.4, 1.6, &[GATE]);
            g.wall(-HX - T, HX + T, 9.4, 21.0, 1.6, &[Hole { x: 0.0, w: ROSE.1 * 2.0, sill: ROSE.0 - ROSE.1, spring: ROSE.0 + ROSE.1, rise: 0.0 }]);
        });
        // Lids, to keep the weather out, and the sun out of the doorways.
        g.mat(Mat::Slate, [0.3; 3]);
        g.boxy(v3(-3.0, -0.6, 1.0), v3(3.0, 9.0, 1.3));
        g.boxy(v3(-3.2, -0.6, -LONG - 1.95), v3(3.2, 9.4, -LONG - 1.62));
        g.boxy(v3(-AX - 1.35, -0.6, mid(3) - 1.5), v3(-AX - 1.02, 3.5, mid(3) + 1.5));
        g.boxy(v3(-HX - T, 20.9, -LONG - 1.6), v3(HX + T, 21.3, 1.0));
        for s in [-1.0f32, 1.0] {
            let (a, c) = (s * (HX + 0.4), s * (AX + 1.0));
            g.boxy(v3(a.min(c), 8.8, -LONG - 1.6), v3(a.max(c), 9.1, 1.0));
        }
    });

    b.solid("vestibule vault", Support::Shell, |g| {
        let web = (Mat::Ashlar, shade(STONE, 1.03));
        for k in 0..N {
            let (z1, z0) = (-BAY * k as f32, -BAY * (k + 1) as f32);
            let bay = Bay { lo: v2(-HX + T, z0), hi: v2(HX - T, z1), spring: HIGH, rise: 6.2, web, rib: (Mat::Carved, trim), w: 0.26 };
            bay.build(g);
            bay.boss(g, 0.46, props::BRASS);
            for s in [-1.0f32, 1.0] {
                let (a, c) = (s * (HX + T), s * AX);
                let side = Bay { lo: v2(a.min(c), z0), hi: v2(a.max(c), z1), spring: LOW, rise: 3.75, web, rib: (Mat::Carved, trim), w: 0.17 };
                side.build(g);
                side.boss(g, 0.24, shade(props::BRASS, 0.9));
            }
        }
        g.mat(Mat::Carved, trim);
        for k in 0..=N {
            let z = -BAY * k as f32;
            gothic::rib(g, v3(-HX + T, HIGH, z), v3(HX - T, HIGH, z), 6.2, 0.55, 0.50);
            for s in [-1.0f32, 1.0] {
                gothic::rib(g, v3(s * (HX + T), LOW, z), v3(s * AX, LOW, z), 3.75, 0.40, 0.34);
            }
        }
    });

    b.solid("vestibule piers", Support::Shell, |g| {
        let mut one = Geo::default();
        gothic::pier(&mut one, 0.66, LOW, 8, trim);
        for k in 0..=N {
            for s in [-1.0f32, 1.0] {
                g.at(v3(s * HX, 0.0, -BAY * k as f32), |g| g.add(&one.mesh));
                let up = facing(v3(s * (HX - T), 0.0, -BAY * k as f32), v3(-s, 0.0, 0.0));
                g.place(up.p, up.q, |g| gothic::respond(g, LOW - 0.02, HIGH, 0.15, trim));
                let low = facing(v3(s * AX, 0.0, -BAY * k as f32), v3(-s, 0.0, 0.0));
                g.place(low.p, low.q, |g| gothic::respond(g, 0.0, LOW, 0.12, trim));
            }
        }
    });

    b.solid("vestibule mouldings", Support::Fixed, |g| {
        for s in [-1.0f32, 1.0] {
            let at = facing(v3(s * HX, 0.0, 0.0), v3(-s, 0.0, 0.0));
            let (x0, x1) = if s > 0.0 { (-LONG, 0.0) } else { (0.0, LONG) };
            g.place(at.p, at.q, |g| {
                for k in 0..N {
                    let o = Hole { x: s * mid(k), w: 5.3, sill: LOW, spring: LOW, rise: 1.3 };
                    g.mat(Mat::Carved, trim);
                    gothic::archivolt(g, o, T, 0.52, 0.20, 26);
                    g.with(Affine3A::from_rotation_y(PI), |g| gothic::archivolt(g, Hole { x: -o.x, ..o }, T, 0.52, 0.20, 26));
                    for j in 0..4 {
                        let o = Hole { x: s * (mid(k) + j as f32 * 1.32 - 1.98), w: 0.98, sill: 10.0, spring: 11.15, rise: 1.5 };
                        gothic::archivolt(g, o, T, 0.15, 0.10, 12);
                    }
                    for j in 0..5 {
                        let x = s * (mid(k) + j as f32 * 1.32 - 2.64);
                        g.at(v3(x, 10.0, T + 0.02), |g| {
                            g.lathe(&[v2(0.0, 0.0), v2(0.10, 0.0), v2(0.10, 0.05), v2(0.055, 0.09), v2(0.050, 0.90), v2(0.0, 0.90)], 10);
                            g.at(v3(0.0, 0.88, 0.0), |g| gothic::capital(g, 0.052, 0.095, 0.24, 6, trim));
                            g.mat(Mat::Carved, trim);
                        });
                    }
                    let o = high(k, s);
                    gothic::archivolt(g, o, T, 0.34, 0.16, 26);
                    g.at(v3(o.x, 0.0, 0.05), |g| gothic::tracery(g, Hole { x: 0.0, ..o }, 2, 0.13, 0.24, trim));
                }
                g.mat(Mat::Carved, trim);
                for y in [9.45f32, 12.30] {
                    g.sweep(&[v2(0.0, -0.10), v2(0.14, -0.04), v2(0.20, 0.03), v2(0.20, 0.10), v2(0.0, 0.16)].map(|p| v2(-p.x, p.y)).into_iter().rev().collect::<Vec<_>>(), &[v3(x1, y, T), v3(x0, y, T)], Vec3::Y, false, true);
                }
                g.mat(Mat::Frieze, trim);
                g.frieze(v3(x0, 9.02, T + 0.012), v3(x1, 9.02, T + 0.012), Vec3::Y, 0.36, 1);
            });
        }
        // Windows of the side aisle.
        let at = facing(v3(AX + 0.5, 0.0, 0.0), v3(-1.0, 0.0, 0.0));
        g.place(at.p, at.q, |g| {
            for k in 0..N {
                let o = aisle(k);
                g.mat(Mat::Carved, trim);
                gothic::archivolt(g, o, 0.5, 0.30, 0.14, 26);
                g.at(v3(o.x, 0.0, -0.05), |g| gothic::tracery(g, Hole { x: 0.0, ..o }, 2, 0.12, 0.22, trim));
                g.mat(Mat::Carved, trim);
                g.bevel(v3(o.x - 1.75, o.sill - 0.16, 0.40), v3(o.x + 1.75, o.sill, 0.66), 0.03);
            }
        });
        // Blind arches along the other side.
        let at = facing(v3(-AX, 0.0, 0.0), v3(1.0, 0.0, 0.0));
        g.place(at.p, at.q, |g| {
            for k in [0usize, 2] {
                for j in 0..3 {
                    let o = Hole { x: -mid(k) + (j as f32 - 1.0) * 1.75, w: 1.36, sill: 0.62, spring: 2.9, rise: 1.45 };
                    g.mat(Mat::Carved, trim);
                    gothic::archivolt(g, o, 0.0, 0.17, 0.16, 16);
                    for e in [-1.0f32, 1.0] {
                        g.at(v3(o.x + e * 0.77, 0.60, 0.07), |g| {
                            g.mat(Mat::Carved, trim);
                            g.lathe(&[v2(0.0, 0.0), v2(0.11, 0.0), v2(0.11, 0.06), v2(0.06, 0.12), v2(0.055, 2.05), v2(0.0, 2.05)], 10);
                            g.at(v3(0.0, 2.02, 0.0), |g| gothic::capital(g, 0.056, 0.10, 0.28, 6, trim));
                        });
                    }
                }
                g.mat(Mat::Carved, trim);
                g.bevel(v3(-mid(k) - 2.85, 0.0, -0.02), v3(-mid(k) + 2.85, 0.60, 0.26), 0.05);
            }
        });
        // West window, door, gate and wheel.
        g.at(v3(0.0, 0.0, 0.5), |g| g.turn(PI, |g| {
            g.mat(Mat::Carved, trim);
            gothic::archivolt(g, IN, 0.5, 0.62, 0.26, 26);
            gothic::archivolt(g, west(), 0.5, 0.40, 0.18, 26);
            g.at(v3(0.0, 0.0, -0.05), |g| gothic::tracery(g, west(), 3, 0.15, 0.28, trim));
        }));
        g.at(v3(0.0, 0.0, -LONG), |g| {
            g.mat(Mat::Carved, trim);
            for (k, wd) in [0.0f32, 0.42].into_iter().enumerate() {
                let o = Hole { x: 0.0, w: GATE.w + wd * 2.0, sill: 0.0, spring: GATE.spring, rise: GATE.rise * GATE.w / (GATE.w + wd * 2.0) + 2.0 * wd / (GATE.w + 2.0 * wd) };
                gothic::archivolt(g, o, 0.0, 0.44, 0.24 + 0.16 * k as f32, 26);
            }
            g.at(v3(0.0, ROSE.0, -0.55), |g| gothic::rose(g, ROSE.1, 0.7, STONE));
        });
    });

    // ---- Glass ----
    let panes = [
        (Pane { pose: facing(v3(HX + 0.02, 15.5, -LONG * 0.5), v3(-1.0, 0.0, 0.0)), half: v2(LONG * 0.5, 4.0) }, (0..N).map(|k| high(k, 1.0)).map(|o| (o.x + LONG * 0.5, o)).collect::<Vec<_>>()),
        (Pane { pose: facing(v3(AX + 0.55, 4.5, -LONG * 0.5), v3(-1.0, 0.0, 0.0)), half: v2(LONG * 0.5, 4.0) }, (0..N).map(aisle).map(|o| (o.x + LONG * 0.5, o)).collect()),
        (Pane { pose: facing(v3(0.0, 14.8, 0.55), v3(0.0, 0.0, -1.0)), half: v2(4.0, 5.0) }, vec![(0.0, west())]),
    ];
    b.solid("vestibule glass", Support::Fixed, |g| {
        for (p, holes) in &panes {
            let set: Vec<(Vec2, Hole)> = holes.iter().map(|(x, o)| (v2(*x, -p.pose.p.y), *o)).collect();
            gothic::glaze(g, p, &set);
        }
        // The shaded side, and the wheel: no sun comes through these.
        let p = Pane { pose: facing(v3(-HX - 0.02, 15.5, -LONG * 0.5), v3(1.0, 0.0, 0.0)), half: v2(LONG * 0.5, 4.0) };
        let set: Vec<(Vec2, Hole)> = (0..N).map(|k| high(k, -1.0)).map(|o| (v2(o.x - LONG * 0.5, -15.5), o)).collect();
        gothic::glaze(g, &p, &set);
        let p = Pane { pose: facing(v3(0.0, ROSE.0, -LONG - 0.62), v3(0.0, 0.0, 1.0)), half: Vec2::splat(ROSE.1) };
        gothic::glaze(g, &p, &[(Vec2::ZERO, Hole { x: 0.0, w: ROSE.1 * 2.0, sill: -0.001, spring: 0.0, rise: 1.0 })]);
        g.with(Affine3A::from_translation(p.pose.p) * Affine3A::from_rotation_z(PI) * Affine3A::from_translation(-p.pose.p), |g| {
            gothic::glaze(g, &p, &[(Vec2::ZERO, Hole { x: 0.0, w: ROSE.1 * 2.0, sill: -0.001, spring: 0.0, rise: 1.0 })])
        });
    });
    b.a.panes = panes.into_iter().map(|p| p.0).collect();

    statue(&mut b);
    shutters(&mut b);
    corona(&mut b);
    lesson(&mut b);
    furniture(&mut b);

    // ---- Ways in and out ----
    b.portal("porter", Iso::yaw(Vec3::ZERO, PI), IN);
    b.door("vestibule-door-l");
    b.portal("warm gate", Iso::yaw(v3(0.0, 0.0, -LONG - 1.6), 0.0), GATE);
    b.door("warm-gate-l");
    b.portal("cloakroom", Iso::yaw(v3(-AX - 1.0, 0.0, mid(3)), FRAC_PI_2), SNUG);
    b.door("tapestry-4");
    b.opening("doors to the porter's hall", &[v3(0.0, 0.0, -4.0), v3(0.0, 0.0, -0.6), v3(0.0, 0.0, 1.8)]);
    b.opening("past the statue on the left", &[v3(-3.6, 0.0, -9.0), v3(-3.8, 0.0, -26.0)]);
    b.opening("past the statue on the right", &[v3(3.8, 0.0, -14.0), v3(3.8, 0.0, -26.0)]);
    b.opening("shaded aisle", &[v3(-7.9, 0.0, -1.4), v3(-7.9, 0.0, -LONG + 1.4)]);
    b.opening("sunny aisle", &[v3(7.9, 0.0, -1.4), v3(7.9, 0.0, -LONG + 1.4)]);
    b.opening("cloakroom door", &[v3(-7.6, 0.0, mid(3)), v3(-AX - 0.2, 0.0, mid(3)), v3(-AX - 2.4, 0.0, mid(3))]);
    b.opening("the warm gate", &[v3(0.0, 0.0, -31.0), v3(0.0, 0.0, -LONG - 0.8), v3(0.0, 0.0, -LONG - 3.0)]);
    b.a.spawn = Iso::yaw(v3(0.0, 0.0, -3.0), 0.0);
    b.a.floor = -6.0;
    b.a.triggers.push(Trigger {
        id: "vestibule",
        center: v3(0.0, 2.0, -4.0),
        half: v3(5.0, 4.0, 3.0),
        text: "Afternoon, in here. It was dusk on the other side of the door.",
        checkpoint: true,
    });

    // ---- What moves ----
    let ox = IN.w * 0.5 + 0.08;
    for (id, s) in [("vestibule-door-l", -1.0f32), ("vestibule-door-r", 1.0)] {
        let m = oak_leaf(IN, ox, -s, [0.42, 0.29, 0.19]);
        part(w, id, 0, Iso::new(v3(s * ox, 0.0, -0.13), Quat::IDENTITY), m, Motion::Turn { axis: Vec3::Y, angle: -s * 1.85 }, Drive::Flag("vestibule-doors"), 0.36, Noise::Wood);
    }
    for (id, s) in [("warm-gate-l", -1.0f32), ("warm-gate-r", 1.0)] {
        part(w, id, 0, Iso::new(v3(s * GATE.w * 0.25, 0.0, -LONG - 0.8), Quat::IDENTITY), warm_leaf(s), Motion::Slide(v3(s * 2.62, 0.0, 0.0)), Drive::Flag("warm-gate"), 0.16, Noise::Stone);
    }
    for (id, k, weave) in [
        ("tapestry-2", 1usize, Weave { mat: Mat::Brocade, tint: [0.62, 0.20, 0.16], trim: props::BRASS }),
        ("tapestry-4", 3, Weave { mat: Mat::Brocade, tint: [0.22, 0.34, 0.62], trim: props::BRASS }),
        ("tapestry-5", 4, Weave { mat: Mat::Brocade, tint: [0.26, 0.42, 0.24], trim: props::BRASS }),
    ] {
        let half = v2(1.75, 2.28);
        w.meshes.push(gothic::hanging_hull(half.x, half.y));
        let hull = w.meshes.len() - 1;
        let at = facing(v3(-AX + 0.16, half.y + 0.05, mid(k)), v3(1.0, 0.0, 0.0));
        let i = part(w, id, 0, at, gothic::hanging(half.x, half.y, 5.0 + k as f32, weave), Motion::Burn { half }, Drive::Heat, 0.16, Noise::None);
        w.parts[i].hull = Some(hull);
        b.solid("tapestry pole", Support::Fixed, |g| g.place(at.p + v3(0.0, half.y + 0.03, 0.0), at.q, |g| gothic::pole(g, half.x, 0.16)));
    }

    // ---- Fires ----
    let by_gate = v3(3.55, 0.0, -31.8);
    let mut top = 0.0;
    b.solid("standing brazier", Support::Rests, |g| g.at(by_gate, |g| top = props::brazier(g, 0.52, 1.18)));
    w.wicks.push(WickDef { part: None, id: "warm-near".into(), area: 0, pos: by_gate + Vec3::Y * top, body: None, fuel: Fuel::Brazier, lit: false, shadow: true, mesh: None });
    cord(w, &mut b);
    for (i, (id, flag)) in [("warm-near", "warm:near"), ("warm-high", "warm:high"), ("warm-dark", "warm:dark")].into_iter().enumerate() {
        w.rules.push(Rule { flag, when: vec![When::Lit(id)], text: "", keeps: false });
        b.a.beacons.push(Beacon { flag, pos: v3((i as f32 - 1.0) * 1.7, SUNS, -LONG + 0.24), size: 1.35, color: v3(1.0, 0.42, 0.10) * 0.85, reach: 0.0 });
    }
    w.rules.push(Rule {
        flag: "warm-gate",
        when: vec![When::Lit("warm-near"), When::Lit("warm-high"), When::Lit("warm-dark")],
        text: "The gate ticks, the way a stove does when it warms. Then it goes back into the wall on both sides.",
        keeps: true,
    });
    b
}

/// Middle height and half-width of the wheel over the gate.
const ROSE: (f32, f32) = (14.75, 3.55);
fn west() -> Hole {
    Hole { x: 0.0, w: 5.2, sill: 10.6, spring: 15.0, rise: 1.4 }
}
/// Windows of the side aisle, along their wall.
fn aisle(k: usize) -> Hole {
    Hole { x: -BAY * (k as f32 + 0.5), w: 3.1, sill: 1.9, spring: 5.5, rise: 1.3 }
}

const SX: f32 = 5.6;
const PLINTH: f32 = 1.15;
/// How far forward the plinth goes.
const PZ: f32 = 3.80;
fn statue(b: &mut AreaBuilder) {
    let at = v3(0.0, 0.0, -18.2);
    b.solid("statue plinth", Support::Rests, |g| g.at(at, |g| {
        // Long enough for its robe behind and the foot it has got down in front.
        let slab = |g: &mut Geo, e: f32, y0: f32, y1: f32, b: f32| g.bevel(v3(-2.85 - e, y0, -3.95 - e), v3(2.85 + e, y1, PZ + e), b);
        g.mat(Mat::Marble, [0.30, 0.27, 0.28]);
        slab(g, 0.24, 0.0, 0.20, 0.04);
        slab(g, 0.08, 0.20, 0.38, 0.04);
        g.mat(Mat::Marble, [0.55, 0.50, 0.46]);
        slab(g, -0.10, 0.38, 0.98, 0.02);
        g.mat(Mat::Marble, [0.30, 0.27, 0.28]);
        slab(g, 0.0, 0.98, PLINTH, 0.05);
        g.mat(Mat::Frieze, [0.80, 0.74, 0.66]);
        let (x, z0, z1) = (2.85 - 0.088, -3.95 + 0.088, PZ - 0.088);
        for (a, b) in [(v2(-x, z1), v2(x, z1)), (v2(x, z1), v2(x, z0)), (v2(x, z0), v2(-x, z0)), (v2(-x, z0), v2(-x, z1))] {
            g.frieze(v3(a.x, 0.42, a.y), v3(b.x, 0.42, b.y), Vec3::Y, 0.16, 2);
        }
        // Name plate, on the side you come to first.
        g.mat(Mat::Gilt, shade(props::BRASS, 0.8));
        g.bevel(v3(-0.62, 0.645, PZ - 0.12), v3(0.62, 0.95, PZ - 0.075), 0.012);
    }));
    b.a.signs.push(Sign { text: "AN ANGEL, FROM THE LIFE", pose: Iso::new(at + v3(0.0, 0.797, PZ - 0.073), Quat::IDENTITY), w: 1.16, h: 0.2, size: 0.078, ink: [0.10, 0.07, 0.05], ..Default::default() });
    b.interact(Interact::new("statue", "Read the card", Verb::Read("statue"), at + v3(0.0, 0.80, PZ - 0.07), 0.5, 3.0));
    let up = at + Vec3::Y * (PLINTH - 0.04);
    let body = angel::angel(0.0115);
    b.solid("chained statue", Support::Rests, |g| g.at(up, |g| {
        g.with(Affine3A::from_scale(Vec3::splat(SX)), |g| {
            g.add(&body);
        });
    }));
    // Irons on whatever could be got at, and chains away to the piers and floor.
    b.solid("statue's chains", Support::Fixed, |g| {
        let iron = [0.30, 0.27, 0.25];
        // A cuff of radius `r` round a limb, and where a chain leaves it for `to`.
        let cuff = |g: &mut Geo, (at, along): (Vec3, Vec3), r: f32| {
            g.mat(Mat::Iron, iron);
            g.place(up + at * SX, Quat::from_rotation_arc(Vec3::Y, along.normalize()), |g| {
                g.lathe(&[v2(r * 0.74, -0.17), v2(r, -0.18), v2(r + 0.03, -0.10), v2(r, -0.04), v2(r, 0.04), v2(r + 0.03, 0.10), v2(r, 0.18), v2(r * 0.74, 0.17)], 28);
                for k in 0..6 {
                    let a = TAU * k as f32 / 6.0;
                    g.at(v3(a.cos() * r, 0.0, a.sin() * r), |g| g.with(Affine3A::from_scale(Vec3::splat(0.032)), |g| figures::ball(g, 8)));
                }
            });
        };
        let leave = |(at, along): (Vec3, Vec3), r: f32, to: Vec3| {
            let (c, n) = (up + at * SX, along.normalize());
            let d = to - c;
            c + (d - n * d.dot(n)).normalize() * (r - 0.02)
        };
        cuff(g, angel::WRIST, 0.235);
        cuff(g, angel::HAND, 0.225);
        cuff(g, angel::WING, 0.400);
        cuff(g, angel::LAME, 0.360);
        // An iron plate bolted to each pier, with a staple.
        for (s, z, y) in [(-1.0f32, 4.2f32, 9.1f32), (-1.0, -2.8, 8.7), (1.0, 4.2, 9.1)] {
            let ring = v3(s * (HX - T - 0.12), y, at.z + z);
            let (c, r) = if s > 0.0 { (angel::WING, 0.400) } else { (angel::WRIST, 0.235) };
            gothic::chain(g, leave(c, r, ring), ring, 0.35, 0.44);
            if z < 0.0 {
                gothic::chain(g, leave(angel::LAME, 0.360, ring), ring, 0.30, 0.36);
            }
            g.mat(Mat::Iron, iron);
            let p = facing(v3(s * (HX - T), y, at.z + z), v3(-s, 0.0, 0.0));
            g.place(p.p, p.q, |g| {
                g.bevel(v3(-0.75, -0.24, -0.02), v3(0.75, 0.24, 0.40), 0.03);
                for (x, yy) in [(-0.64f32, -0.15f32), (0.64, -0.15), (-0.64, 0.15), (0.64, 0.15)] {
                    g.at(v3(x, yy, 0.40), |g| g.with(Affine3A::from_scale(v3(0.05, 0.05, 0.03)), |g| figures::ball(g, 8)));
                }
            });
        }
        // The collar, with one short chain to keep the head down, and another
        // from the free hand to the plinth.
        let neck = up + angel::NECK * SX;
        g.mat(Mat::Iron, iron);
        g.place(neck, Quat::from_rotation_x(0.42), |g| g.lathe(&[v2(0.36, -0.15), v2(0.52, -0.17), v2(0.57, -0.08), v2(0.52, 0.0), v2(0.57, 0.08), v2(0.52, 0.17), v2(0.36, 0.15)], 36));
        let floor = |x: f32, z: f32| v3(at.x + x, PLINTH, at.z + z);
        let (low, side) = (floor(-0.72, 3.38), floor(2.45, 2.55));
        for (from, to) in [(neck + v3(-0.06, -0.24, 0.50), low), (leave(angel::HAND, 0.225, side), side)] {
            gothic::chain(g, from, to + Vec3::Y * 0.10, 0.12, 0.30);
            g.mat(Mat::Iron, iron);
            g.at(to, |g| g.lathe(&[v2(0.0, -0.02), v2(0.20, 0.0), v2(0.20, 0.05), v2(0.10, 0.09), v2(0.07, 0.16), v2(0.0, 0.17)], 14));
        }
    });
}

/// A ring of candles on a long chain, between the door and the statue: the
/// light its face is seen by.
fn corona(b: &mut AreaBuilder) {
    let at = v3(0.0, 8.5, -BAY);
    const R: f32 = 1.25;
    let iron = [0.20, 0.17, 0.15];
    b.solid("ring of candles", Support::Hangs, |g| g.at(at, |g| {
        g.mat(Mat::Iron, iron);
        g.lathe(&[v2(R - 0.02, -0.09), v2(R + 0.03, -0.10), v2(R + 0.045, -0.06), v2(R + 0.03, 0.0), v2(R + 0.045, 0.06), v2(R + 0.03, 0.10), v2(R - 0.02, 0.09), v2(R - 0.02, -0.09)], 48);
        for i in 0..12 {
            let a = TAU * i as f32 / 12.0;
            let d = v3(a.sin(), 0.0, a.cos());
            g.mat(Mat::Iron, iron);
            // A point like the crown's between each two candles, and a cup under each.
            let e = a + TAU / 24.0;
            g.at(v3(e.sin(), 0.0, e.cos()) * (R + 0.02) + Vec3::Y * 0.08, |g| g.lathe(&[v2(0.0, 0.0), v2(0.035, 0.0), v2(0.022, 0.05), v2(0.045, 0.09), v2(0.010, 0.17), v2(0.0, 0.24)], 8));
            g.at(d * (R + 0.02) + Vec3::Y * 0.08, |g| {
                g.lathe(&[v2(0.0, 0.0), v2(0.03, 0.0), v2(0.03, 0.03), v2(0.10, 0.05), v2(0.105, 0.075), v2(0.0, 0.065)], 14);
                let h = 0.20 + 0.05 * ((i * 7) % 5) as f32;
                g.at(Vec3::Y * 0.06, |g| { props::candle(g, 0.036, h); });
                g.mat(Mat::Glow, [1.0, 0.66, 0.26]);
                g.at(Vec3::Y * (0.06 + h + 0.055), |g| g.with(Affine3A::from_scale(v3(0.020, 0.052, 0.020)), |g| figures::ball(g, 10)));
            });
        }
        // Four chains to a ring, and one up to the vault.
        g.mat(Mat::Iron, iron);
        for i in 0..4 {
            let a = TAU * (i as f32 + 0.5) / 4.0;
            gothic::chain(g, v3(a.sin() * R, 0.09, a.cos() * R), v3(a.sin() * 0.07, 1.62, a.cos() * 0.07), 0.0, 0.13);
        }
        g.at(Vec3::Y * 1.60, |g| g.lathe(&[v2(0.0, 0.0), v2(0.10, 0.02), v2(0.12, 0.06), v2(0.05, 0.12), v2(0.0, 0.14)], 14));
        gothic::chain(g, v3(0.0, 1.70, 0.0), v3(0.0, HIGH + 6.05 - at.y, 0.0), 0.0, 0.19);
    }));
    b.a.lights.push(Light { pos: at - Vec3::Y * 1.2, color: v3(1.0, 0.70, 0.38) * 6.0, radius: 22.0, shadow: false, flicker: 0.10 });
}

/// The high window that would otherwise shine on the angel's face, shuttered
/// to the spring of its arch at the sculptor's asking.
fn shutters(b: &mut AreaBuilder) {
    let at = facing(v3(HX - T + 0.10, 12.70, -BAY * 1.5), v3(-1.0, 0.0, 0.0));
    b.solid("window shutters", Support::Fixed, |g| g.place(at.p, at.q, |g| {
        for s in [-1.0f32, 1.0] {
            for k in 0..6 {
                let (x0, x1) = (0.001 + 0.281 * k as f32, 0.280 + 0.281 * k as f32);
                let tone = 0.80 + 0.05 * ((k * 5 + 2 * (s > 0.0) as usize) % 4) as f32;
                g.mat(Mat::Wood, [0.33 * tone, 0.24 * tone, 0.17 * tone]);
                g.bevel(v3((s * x0).min(s * x1), 0.02, -0.03), v3((s * x0).max(s * x1), 3.12 - 0.012 * (k % 3) as f32, 0.02), 0.008);
            }
            g.mat(Mat::Wood, [0.27, 0.19, 0.13]);
            for y in [0.36f32, 1.52, 2.68] {
                g.bevel(v3((s * 0.05).min(s * 1.66), y, 0.018), v3((s * 0.05).max(s * 1.66), y + 0.17, 0.055), 0.01);
                g.mat(Mat::Iron, [0.30, 0.27, 0.25]);
                g.bevel(v3((s * 0.95).min(s * 1.68), y + 0.055, 0.054), v3((s * 0.95).max(s * 1.68), y + 0.115, 0.066), 0.004);
                g.mat(Mat::Wood, [0.27, 0.19, 0.13]);
            }
        }
        // The bar across, padlocked.
        g.mat(Mat::Iron, [0.30, 0.27, 0.25]);
        g.bevel(v3(-1.60, 1.02, 0.056), v3(1.60, 1.12, 0.090), 0.008);
        for x in [-0.62f32, 0.62] {
            g.bevel(v3(x - 0.05, 0.96, 0.016), v3(x + 0.05, 1.18, 0.105), 0.01);
        }
        g.bevel(v3(-0.10, 0.80, 0.066), v3(0.10, 1.05, 0.135), 0.02);
    }));
}

/// Where the ring is let into the floor, in the light.
pub const RING: Vec3 = Vec3::new(3.75, 0.0, -11.7);

fn lesson(b: &mut AreaBuilder) {
    b.solid("ring of flame", Support::Fixed, |g| g.at(RING, |g| gothic::learning_ring(g, 1.05)));
    b.a.signs.push(Sign { text: "IGNIS", pose: Iso::new(RING + v3(0.0, 0.004, 0.84), Quat::from_rotation_x(-FRAC_PI_2)), w: 0.62, h: 0.14, size: 0.105, ink: [0.55, 0.40, 0.18], ..Default::default() });
    let desk = Iso::yaw(v3(2.0, 0.0, -9.9), -0.25);
    let tip = Quat::from_rotation_x(props::LECTERN_TIP);
    b.solid("lectern", Support::Rests, |g| g.place(desk.p, desk.q, props::lectern));
    let on = |v: Vec3| desk.point(props::LECTERN_TOP + tip * v);
    b.solid("primer", Support::Rests, |g| g.place(on(v3(0.0, 0.0, 0.03)), desk.q * tip, |g| props::open_book(g, 0.60, [0.34, 0.10, 0.07], 15)));
    b.interact(Interact::new("primer-ignis", "Read the primer", Verb::Read("primer-ignis"), on(v3(0.0, 0.05, 0.03)), 0.36, 2.5));
    b.interact(Interact::new("ring-ignis", "Sit in the ring", Verb::Sit("ring-ignis"), RING + Vec3::Y * 0.02, 0.62, 3.0));
}

fn furniture(b: &mut AreaBuilder) {
    for (i, (x, z, yaw)) in [(8.85f32, -5.2f32, -FRAC_PI_2), (8.85, -19.2, -FRAC_PI_2), (8.85, -26.0, -FRAC_PI_2), (-9.35, -3.5, FRAC_PI_2), (-9.35, -17.5, FRAC_PI_2)].into_iter().enumerate() {
        b.solid("settle", Support::Rests, |g| g.place(v3(x + if i < 3 { 0.75 } else { 0.0 }, 0.0, z), Quat::from_rotation_y(yaw), |g| props::settle(g, 2.6)));
    }
    b.interact(Interact::new("settle", "Look at the bench", Verb::Listen(&["Petitioners' bench. Every seat has a number cut in it, and they are all forty-one."]), v3(9.55, 0.62, -5.2), 0.7, 2.6));
    // Tall candlesticks, burnt out long ago.
    for (x, z) in [(-3.6f32, -3.0f32), (3.9, -3.0), (-3.6, -LONG + 3.2)] {
        b.solid("tall candlestick", Support::Rests, |g| g.at(v3(x, 0.0, z), |g| {
            g.mat(Mat::Iron, [0.23, 0.215, 0.205]);
            g.prism(&ngon(6, 0.27, 0.0), 0.0, 0.045);
            g.lathe(&[v2(0.16, 0.045), v2(0.10, 0.09), v2(0.045, 0.16), v2(0.028, 0.30), v2(0.050, 0.62), v2(0.028, 0.70), v2(0.024, 1.18), v2(0.050, 1.24), v2(0.024, 1.30), v2(0.022, 1.62), v2(0.13, 1.72), v2(0.14, 1.75), v2(0.0, 1.75)], 14);
            g.at(v3(0.0, 1.75, 0.0), |g| { props::candle(g, 0.045, 0.10); });
        }));
    }
    // The gate's three cold suns, on a dark panel over the arch, and what is
    // written about them.
    b.solid("three cold suns", Support::Fixed, |g| g.at(v3(0.0, SUNS, -LONG), |g| {
        g.mat(Mat::Marble, [0.13, 0.125, 0.135]);
        g.bevel(v3(-2.75, -0.48, -0.02), v3(2.75, 0.86, 0.09), 0.02);
        g.mat(Mat::Gilt, shade(props::BRASS, 0.95));
        g.bevel(v3(-2.58, 0.46, 0.07), v3(2.58, 0.80, 0.115), 0.012);
        for k in 0..3 {
            g.place(v3((k as f32 - 1.0) * 1.7, 0.0, 0.09), Quat::from_rotation_x(FRAC_PI_2), |g| {
                g.mat(Mat::Gilt, shade(props::BRASS, 0.8));
                g.lathe(&[v2(0.40, -0.01), v2(0.41, 0.05), v2(0.37, 0.075), v2(0.33, 0.05), v2(0.20, 0.018), v2(0.0, 0.012)], 32);
            });
            for j in 0..16 {
                let a = TAU * j as f32 / 16.0;
                g.place(v3((k as f32 - 1.0) * 1.7, 0.0, 0.10), Quat::from_rotation_z(a), |g| g.taper(&[v2(0.20, -0.028), v2(0.33, 0.0), v2(0.20, 0.028), v2(0.17, 0.0)], 0.0, 0.0, 1.0, Vec2::ZERO));
            }
        }
    }));
    b.a.signs.push(Sign { text: "IT WILL NOT OPEN COLD", pose: Iso::new(v3(0.0, SUNS + 0.63, -LONG + 0.1155), Quat::IDENTITY), w: 4.8, h: 0.34, size: 0.27, ink: [0.10, 0.06, 0.03], ..Default::default() });
    b.interact(Interact::new("warm-gate", "Put a hand on the gate", Verb::Listen(&[
        "Bronze, and so cold it takes the print of your hand. Over the arch there are three brass suns, and it is waiting for all of them.",
        "Three suns, and somewhere in the hall three things that would burn.",
    ]), v3(0.0, 1.5, -LONG - 0.62), 0.9, 2.8).until("warm-gate"));
    for (id, k) in [("tapestry-2", 1usize), ("tapestry-4", 3), ("tapestry-5", 4)] {
        let lines: &'static [&'static str] = match k {
            3 => &["Nailed down along both sides, with new nails. A draught comes through it that smells of wet coats."],
            1 => &["Seven people at a table. The faces have been darned over, very neatly, in the same grey thread."],
            _ => &["A hunt, in wool. The hounds have caught up with nothing, and look pleased about it."],
        };
        let burnt: &'static str = match k { 1 => "burnt:tapestry-2", 3 => "burnt:tapestry-4", _ => "burnt:tapestry-5" };
        b.interact(Interact::new(id, "Look at the hanging", Verb::Listen(lines), v3(-AX + 0.2, 1.7, -BAY * (k as f32 + 0.5)), 0.9, 2.6).until(burnt));
    }
    b.interact(Interact::new("bare-wall-2", "Look at the wall", Verb::Listen(&["Bare stone, a shade cleaner than the rest. You have burnt a good carpet's worth of wool to find that out."]), v3(-AX + 0.2, 1.6, -BAY * 1.5), 0.8, 2.6).after("burnt:tapestry-2"));
}

/// The high bowl by the gate, and the tarred cord that runs up to it.
fn cord(w: &mut World, b: &mut AreaBuilder) {
    let bowl = v3(0.0, 8.2, -BAY * 3.9);
    let mut flame = 0.0;
    b.solid("hanging bowl", Support::Hangs, |g| {
        g.at(bowl, |g| {
            // Deep in the lip, so nothing gets in from below.
            let deep = 1.30;
            flame = 0.92;
            g.mat(Mat::Iron, [0.24, 0.225, 0.215]);
            g.lathe(&[v2(0.0, -0.26), v2(0.06, -0.22), v2(0.10, -0.12), v2(0.05, -0.05), v2(0.30, 0.0), v2(0.74, 0.20), v2(0.98, 0.56), v2(1.08, 1.02), v2(1.10, 1.12), v2(1.17, 1.16), v2(1.19, 1.25), v2(1.13, deep), v2(1.03, 1.27), v2(1.00, 1.10), v2(0.95, 0.76), v2(0.0, 0.70)], 40);
            for k in 0..18 {
                let a = TAU * k as f32 / 18.0;
                g.at(v3(a.cos() * 1.075, 0.92, a.sin() * 1.075), |g| g.with(Affine3A::from_scale(Vec3::splat(0.045)), |g| figures::ball(g, 8)));
            }
            let mut r = Rng::new(5);
            for k in 0..30 {
                let (a, q) = (2.4 * k as f32, 0.66 * (k as f32 / 30.0).sqrt());
                let s = r.range(0.08, 0.13);
                g.mat(Mat::Ash, [0.13, 0.10, 0.09]);
                g.place(v3(a.cos() * q * 1.15, 0.77 + 0.08 * (1.0 - q), a.sin() * q * 1.15), Quat::from_euler(glam::EulerRot::XYZ, r.f() * 3.0, r.f() * 3.0, 0.0), |g| g.bevel(Vec3::splat(-s), Vec3::splat(s), s * 0.35));
            }
        });
        g.mat(Mat::Iron, [0.24, 0.225, 0.215]);
        let eye = bowl + v3(0.0, 3.0, 0.0);
        for k in 0..3 {
            let a = TAU * (k as f32 + 0.25) / 3.0;
            gothic::chain(g, bowl + v3(a.cos() * 1.15, 1.24, a.sin() * 1.15), eye, 0.0, 0.20);
        }
        let ring: Vec<Vec3> = (0..16).map(|i| eye + v3((TAU * i as f32 / 16.0).cos() * 0.10, 0.08 + (TAU * i as f32 / 16.0).sin() * 0.10, 0.0)).collect();
        g.sweep(&ngon(6, 0.03, 0.0), &ring, Vec3::Z, true, false);
        // Up to a beam across from wall to wall.
        gothic::chain(g, eye + Vec3::Y * 0.12, v3(bowl.x, 13.2, bowl.z), 0.0, 0.24);
        g.bar(v3(-HX + T - 0.05, 13.3, bowl.z), v3(HX - T + 0.05, 13.3, bowl.z), 0.075, 0.075, 12);
    });
    w.wicks.push(WickDef { part: None, id: "warm-high".into(), area: 0, pos: bowl + Vec3::Y * flame, body: None, fuel: Fuel::Brazier, lit: false, shadow: true, mesh: None });

    // From a cleat by the shaded aisle, up the pier, across, and down inside.
    let foot = v3(-HX + T + 0.55, 1.25, -BAY * 4.0 + 1.35);
    let post = v3(-HX + T + 0.12, 9.9, -BAY * 4.0 + 0.62);
    let over = bowl + v3(-0.10, 3.25, 0.0);
    let keys = [foot, foot + v3(0.02, 0.9, -0.05), post - v3(0.0, 2.0, 0.0), post, post.lerp(over, 0.5) - Vec3::Y * 0.75, over, bowl + v3(-0.06, 1.02, 0.0)];
    let mut pts = vec![keys[0]];
    for k in 0..keys.len() - 1 {
        let q = |j: isize| keys[(k as isize + j).clamp(0, keys.len() as isize - 1) as usize];
        for i in 1..=24 {
            let f = i as f32 / 24.0;
            let (a, b, c, d) = (q(-1), q(0), q(1), q(2));
            pts.push(0.5 * (2.0 * b + (c - a) * f + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f + (3.0 * b - a - 3.0 * c + d) * f * f * f));
        }
    }
    let step = 0.30;
    let mut at = vec![pts[0]];
    for p in pts {
        while at.last().unwrap().distance(p) >= step {
            let l = *at.last().unwrap();
            at.push(l + (p - l).normalize() * step);
        }
    }
    let mut g = Geo::default();
    g.mat(Mat::Bark, [0.30, 0.21, 0.13]);
    let twist: Vec<Vec3> = (0..=5).map(|i| v3(0.0, step * 1.04 * i as f32 / 5.0 - step * 0.02, 0.0)).collect();
    g.loft(6, Vec3::X, false, true, 8, |i| twist[i], |i, k| {
        let a = TAU * k as f32 / 8.0 + i as f32 * 0.55;
        Vec2::from_angle(a) * (0.021 + 0.007 * (a * 3.0 - i as f32 * 1.65).cos())
    });
    w.meshes.push(g.mesh);
    let mesh = w.meshes.len() - 1;
    for (i, p) in at.windows(2).enumerate() {
        let q = Quat::from_rotation_arc(Vec3::Y, (p[1] - p[0]).normalize());
        w.wicks.push(WickDef { part: None, id: format!("cord-{i}"), area: 0, pos: (p[0] + p[1]) * 0.5, body: None, fuel: Fuel::Cord, lit: false, shadow: false, mesh: Some((mesh, Iso::new(p[0], q))) });
    }
    b.solid("cord fittings", Support::Fixed, |g| {
        g.mat(Mat::Iron, [0.26, 0.24, 0.23]);
        // A cleat on a post, and a pulley up on the wall.
        g.at(v3(foot.x, 0.0, foot.z), |g| {
            g.lathe(&[v2(0.0, 0.0), v2(0.20, 0.0), v2(0.20, 0.04), v2(0.06, 0.09), v2(0.032, 0.14), v2(0.032, 1.12), v2(0.05, 1.15), v2(0.05, 1.19), v2(0.0, 1.21)], 14);
            g.bar(v3(-0.16, 1.16, 0.0), v3(0.16, 1.16, 0.0), 0.020, 0.020, 8);
        });
        g.mat(Mat::Bark, [0.30, 0.21, 0.13]);
        g.at(v3(foot.x, 1.17, foot.z), |g| {
            for k in 0..4 {
                let ring: Vec<Vec3> = (0..14).map(|i| { let a = TAU * i as f32 / 14.0; v3(a.cos() * 0.062, 0.036 * k as f32 - 0.05 + 0.010 * a.sin(), a.sin() * 0.062) }).collect();
                g.sweep(&ngon(6, 0.019, 0.0), &ring, Vec3::Y, true, false);
            }
        });
        g.mat(Mat::Iron, [0.26, 0.24, 0.23]);
        g.bar(v3(-HX + T - 0.02, post.y + 0.02, post.z), v3(post.x + 0.10, post.y + 0.02, post.z), 0.022, 0.022, 8);
        g.place(v3(post.x + 0.02, post.y + 0.02, post.z), Quat::from_rotation_z(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.045), v2(0.12, -0.045), v2(0.085, -0.015), v2(0.085, 0.015), v2(0.12, 0.045), v2(0.0, 0.045)], 18));
    });
}

/// Lost property: pegs, coats, boots, and no window.
fn cloakroom(w: &mut World) -> AreaBuilder {
    let mut b = AreaBuilder::new("lost-property", "Lost Property");
    let (hx, long, h) = (4.4f32, 19.0f32, 3.5f32);
    b.a.env = Env { exposure: 1.9, ambient_up: v3(0.060, 0.064, 0.080), ambient_down: v3(0.044, 0.040, 0.036), mist: v3(0.004, 0.004, 0.004), mist_density: 0.012, mist_height: 30.0, echo: 0.12, motes: 0.8, ..Default::default() };
    let plaster: Tint = [0.55, 0.50, 0.42];
    b.solid("cloakroom shell", Support::Shell, |g| {
        g.split = 4.0;
        g.mat(Mat::Wood, [0.40, 0.29, 0.20]);
        g.boxy(v3(-hx - 0.4, -0.4, -long - 0.4), v3(hx + 0.4, 0.0, 0.4));
        g.mat(Mat::Plaster, plaster);
        g.boxy(v3(-hx - 0.4, 0.0, -long - 0.4), v3(-hx, h, 0.4));
        g.boxy(v3(hx, 0.0, -long - 0.4), v3(hx + 0.4, h, 0.4));
        g.boxy(v3(-hx, 0.0, -long - 0.4), v3(hx, h, -long));
        g.at(v3(0.0, 0.0, 0.2), |g| g.wall(-hx, hx, 0.0, h, 0.4, &[SNUG]));
        g.mat(Mat::Wood, [0.30, 0.22, 0.15]);
        g.boxy(v3(-hx - 0.4, h, -long - 0.4), v3(hx + 0.4, h + 0.3, 0.4));
        g.mat(Mat::Wood, [0.36, 0.26, 0.18]);
        for k in 0..8 {
            let z = -1.2 - 2.4 * k as f32;
            g.bevel(v3(-hx, h - 0.24, z - 0.09), v3(hx, h, z + 0.09), 0.02);
        }
        for s in [-1.0f32, 1.0] {
            g.mat(Mat::Panel, [0.42, 0.33, 0.26]);
            g.boxy(v3(s * hx - 0.03, 0.0, -long), v3(s * hx + 0.03, 1.15, 0.0));
            g.bevel(v3(s * hx - 0.06, 1.13, -long), v3(s * hx + 0.06, 1.20, 0.0), 0.012);
        }
    });
    // Rows of pegs across the room, so that you have to go round the ends.
    let coats: Vec<Mesh> = [(1.0f32, 1.12f32), (2.3, 0.98), (4.1, 1.20), (5.6, 0.86)].iter().map(|(s, l)| props::coat(*s, *l)).collect();
    let boot = props::boot();
    let dyes: [Tint; 9] = [[0.20, 0.16, 0.13], [0.11, 0.13, 0.17], [0.25, 0.11, 0.09], [0.15, 0.19, 0.13], [0.30, 0.26, 0.20], [0.09, 0.085, 0.09], [0.36, 0.28, 0.16], [0.17, 0.11, 0.18], [0.24, 0.24, 0.25]];
    let mut r = Rng::new(714);
    // Which side each row leaves open.
    let rows = [(-3.4f32, 1.0f32), (-6.2, -1.0), (-9.0, 1.0), (-11.8, -1.0), (-14.6, 1.0)];
    let (mut hung, mut stout) = (Geo::default(), Geo::default());
    b.solid("coat racks", Support::Rests, |g| {
        for (z, open) in rows {
            let (x0, x1) = if open > 0.0 { (-hx + 0.05, hx - 1.75) } else { (-hx + 1.75, hx - 0.05) };
            let row = v3(0.0, 0.0, z);
            g.at(row, |g| {
                g.mat(Mat::Wood, [0.44, 0.32, 0.22]);
                for x in [x0 + 0.05, (x0 + x1) * 0.5, x1 - 0.05] {
                    g.bevel(v3(x - 0.05, 0.0, -0.05), v3(x + 0.05, 2.20, 0.05), 0.010);
                    g.bevel(v3(x - 0.05, 0.0, -0.36), v3(x + 0.05, 0.09, 0.36), 0.010);
                }
                g.bevel(v3(x0, 1.86, -0.030), v3(x1, 2.00, 0.030), 0.008);
                g.bevel(v3(x0, 2.17, -0.24), v3(x1, 2.21, 0.24), 0.008);
                g.bevel(v3(x0, 0.24, -0.26), v3(x1, 0.27, 0.26), 0.006);
                let n = ((x1 - x0 - 0.4) / 0.42) as usize;
                for side in [-1.0f32, 1.0] {
                    for i in 0..n {
                        let x = x0 + 0.34 + (x1 - x0 - 0.68) * i as f32 / (n - 1) as f32;
                        g.mat(Mat::Iron, [0.25, 0.23, 0.22]);
                        g.bar(v3(x, 1.95, side * 0.02), v3(x, 1.985, side * 0.13), 0.007, 0.007, 6);
                        g.mat(Mat::Paper, [0.80, 0.74, 0.60]);
                        g.boxy(v3(x - 0.030, 2.150, side * 0.243 - 0.004), v3(x + 0.030, 2.205, side * 0.243 + 0.004));
                        if r.chance(0.80) {
                            let g = &mut hung;
                            g.mat(Mat::Cloth, shade(dyes[r.int(9)], r.range(0.8, 1.2)));
                            let c = &coats[r.int(4)];
                            stout.boxy(row + v3(x - 0.23, 0.95, side * 0.155 - 0.09), row + v3(x + 0.23, 1.88, side * 0.155 + 0.09));
                            g.place(row + v3(x, 1.975, side * 0.155), Quat::from_rotation_y(if side > 0.0 { 0.0 } else { PI } + r.s() * 0.16), |g| {
                                let first = g.mesh.verts.len();
                                g.add_dyed(c);
                                for v in &mut g.mesh.verts[first..] {
                                    v.mat = Mat::Cloth as u32;
                                }
                            });
                        }
                        // Boots under, hats over.
                        if r.chance(0.72) {
                            let g = &mut hung;
                            stout.boxy(row + v3(x - 0.11, 0.27, side * 0.10 - 0.10), row + v3(x + 0.11, 0.55, side * 0.10 + 0.10));
                            g.mat(Mat::Leather, shade([[0.24, 0.15, 0.10], [0.12, 0.10, 0.09], [0.32, 0.22, 0.14]][r.int(3)], r.range(0.8, 1.2)));
                            for e in [-1.0f32, 1.0] {
                                g.place(row + v3(x + e * 0.055, 0.27, side * 0.10), Quat::from_rotation_y(if side > 0.0 { 0.0 } else { PI } + e * 0.08 + r.s() * 0.12), |g| g.add_dyed(&boot));
                            }
                        }
                        if r.chance(0.42) {
                            g.mat(Mat::Leather, shade(dyes[r.int(9)], 1.3));
                            let q = r.range(0.115, 0.15);
                            g.at(v3(x, 2.21, side * 0.10), |g| g.lathe(&[v2(0.0, 0.0), v2(q * 1.55, 0.0), v2(q * 1.60, 0.012), v2(q * 0.80, 0.022), v2(q * 0.74, 0.10), v2(q * 0.60, 0.135), v2(0.0, 0.125)], 18));
                        }
                    }
                }
            });
        }
    });
    b.ghost("coats and boots", Support::Rests, |g| *g = hung);
    b.rough("coats, to the touch", Support::Rests, |g| {
        stout.mesh.verts.iter_mut().for_each(|v| v.mat = Mat::Cloth as u32);
        *g = stout;
    });
    b.solid("umbrellas", Support::Rests, |g| g.at(v3(-3.85, 0.0, -0.75), |g| {
        g.mat(Mat::Gilt, shade(props::BRASS, 0.6));
        g.lathe(&[v2(0.0, 0.0), v2(0.19, 0.0), v2(0.17, 0.05), v2(0.18, 0.55), v2(0.20, 0.60), v2(0.17, 0.60), v2(0.16, 0.03), v2(0.0, 0.03)], 20);
        for k in 0..9 {
            let a = 0.7 * k as f32;
            let (p, q) = (v3(a.cos() * 0.09, 0.03, a.sin() * 0.09), v3((a + 0.4).cos() * 0.16, 0.86 + 0.05 * (k % 3) as f32, (a + 0.4).sin() * 0.16));
            g.mat(Mat::Cloth, shade(dyes[k % 9], 0.9));
            g.bar(p, p.lerp(q, 0.80), 0.012, 0.034, 8);
            g.mat(Mat::Wood, [0.36, 0.25, 0.16]);
            g.bar(p.lerp(q, 0.80), q, 0.010, 0.010, 6);
        }
    }));
    // The clerk's end: a table, the book, and the third fire.
    let table = v3(-1.9, 0.0, -long + 1.15);
    b.solid("clerk's table", Support::Rests, |g| g.at(table, |g| props::table(g, 1.7, 0.8, 0.78)));
    b.solid("property book", Support::Rests, |g| g.at(table + v3(0.05, 0.78, 0.05), |g| g.turn(0.10, |g| props::open_book(g, 0.52, [0.10, 0.12, 0.10], 13))));
    b.solid("things on the table", Support::Rests, |g| {
        g.at(table + v3(-0.58, 0.78, -0.12), |g| {
            g.mat(Mat::Leather, [0.20, 0.13, 0.10]);
            for (k, q) in [(0usize, -0.4f32), (1, 0.3)] {
                g.place(v3(0.11 * k as f32, 0.0, 0.02), Quat::from_rotation_y(q), |g| g.bevel(v3(-0.045, 0.0, -0.10), v3(0.045, 0.025, 0.10), 0.010));
            }
        });
        g.at(table + v3(0.62, 0.78, -0.16), |g| {
            g.mat(Mat::Gilt, props::BRASS);
            g.lathe(&[v2(0.0, 0.0), v2(0.055, 0.0), v2(0.055, 0.010), v2(0.045, 0.045), v2(0.012, 0.060), v2(0.012, 0.075), v2(0.0, 0.078)], 18);
        });
    });
    super::nods::handbills(&mut b, table + v3(-0.50, 0.78, 0.20));
    super::nods::ring_on_saucer(&mut b, table + v3(0.46, 0.78, 0.17));
    let fire = v3(1.7, 0.0, -long + 1.55);
    let mut top = 0.0;
    b.solid("cloakroom brazier", Support::Rests, |g| g.at(fire, |g| top = props::brazier(g, 0.44, 0.98)));
    w.wicks.push(WickDef { part: None, id: "warm-dark".into(), area: 1, pos: fire + Vec3::Y * top, body: None, fuel: Fuel::Brazier, lit: false, shadow: true, mesh: None });
    b.solid("small boots", Support::Rests, |g| {
        g.mat(Mat::Leather, [0.42, 0.29, 0.19]);
        for e in [-1.0f32, 1.0] {
            g.place(v3(hx - 0.55 + e * 0.07, 0.0, -long + 0.42), Quat::from_rotation_y(0.05 * e), |g| g.with(Affine3A::from_scale(Vec3::splat(0.86)), |g| g.add_dyed(&boot)));
        }
    });
    b.interact(Interact::new("property-book", "Read the book", Verb::Read("property"), table + v3(0.05, 0.82, 0.05), 0.32, 2.4).dark());
    b.interact(Interact::new("small-boots", "Look at the boots", Verb::Listen(&["A pilgrim's boots, and not old. The mud on them is from the valley road, and still damp."]), v3(hx - 0.55, 0.14, -long + 0.46), 0.26, 2.4).dark());
    b.interact(Interact::new("pegs", "Look at the coats", Verb::Listen(&[
        "The labels have a number, a date and a room. No two of the dates are in the same year.",
        "You try a pocket. Two marks, a pencil, and a list that starts with bread.",
    ]), v3(-2.0, 1.45, -3.2), 0.55, 2.4).dark());
    b.portal("in", Iso::yaw(v3(0.0, 0.0, 0.4), PI), SNUG);
    let mut path = vec![v3(0.0, 0.0, 0.1), v3(0.0, 0.0, -1.7)];
    for (z, open) in rows {
        path.extend([v3(open * (hx - 0.85), 0.0, z + 1.4), v3(open * (hx - 0.85), 0.0, z - 1.4)]);
    }
    path.push(v3(0.0, 0.0, -long + 2.4));
    b.opening("between the coats", &path);
    b.a.triggers.push(Trigger { id: "lost-property", center: v3(0.0, 1.5, -1.5), half: v3(4.4, 2.0, 1.2), text: "Dark, and close, and full of coats. A light of your own would be a help here.", checkpoint: true });
    b.a.spawn = Iso::yaw(v3(0.0, 0.0, -1.4), 0.0);
    b.a.floor = -5.0;
    b.a.second = Some(1.7);
    b
}

pub fn build() -> World {
    let mut w = World { name: "vestibule", ..Default::default() };
    let (a, c) = (nave(&mut w), cloakroom(&mut w));
    w.areas.push(a.finish());
    w.areas.push(c.finish());
    w.link((0, "cloakroom"), (1, "in"));
    w.circles.push(Circle {
        id: "ring-ignis",
        area: 0,
        pos: RING,
        art: Art::Ignis,
        text: "primer-ignis",
        thoughts: &[
            "The brass is warm where the sun has been on it. You are warmer.",
            "Your own heat goes out into the room a little at a time. You have never once noticed.",
            "There is a place in your chest where it collects before it goes.",
            "You hold on to it, for the length of a breath, and then let it go somewhere in particular.",
        ],
    });
    w
}
