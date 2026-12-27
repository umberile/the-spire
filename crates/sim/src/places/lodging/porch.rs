//! The other side of the first city's door: a wet porch, a chained gate, and
//! what can be seen through it.

use super::fittings::*;
use crate::geo::*;
use crate::level::*;
use crate::places::gothic::{self, shade, Tint};
use crate::places::{figures, props};
use crate::rng::Rng;
use crate::world::World;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::{PI, TAU};

const LO: Vec3 = Vec3::new(-1.7, 0.0, DEEP);
const HI: Vec3 = Vec3::new(1.7, 2.8, 4.3);
/// The ground outside, a flight of steps below, and the sea above it.
const BED: f32 = -3.4;
const SEA: f32 = 34.0;
const DAMP: Tint = [0.42, 0.44, 0.40];

fn house(g: &mut Geo, r: &mut Rng, w: f32, d: f32, h: f32) {
    let c = [[0.52f32, 0.42, 0.36], [0.40, 0.44, 0.44], [0.58, 0.54, 0.44], [0.46, 0.34, 0.32]][(r.f() * 3.99) as usize];
    let x = w * 0.5;
    g.mat(Mat::Rubble, c);
    g.boxy(v3(-x, 0.0, -d), v3(x, h, 0.0));
    // A stepped gable, towards the street.
    let n = 5;
    for k in 0..n {
        let (a, y) = (x * (1.0 - k as f32 / n as f32), h + 0.75 * k as f32);
        g.boxy(v3(-a, y, -0.45), v3(a, y + 0.75, 0.0));
    }
    g.mat(Mat::Slate, [0.40, 0.44, 0.46]);
    let top = h + 0.75 * n as f32 - 0.4;
    g.quad(v3(-x - 0.2, h, -0.4), v3(0.0, top, -0.4), v3(0.0, top, -d), v3(-x - 0.2, h, -d));
    g.quad(v3(0.0, top, -0.4), v3(x + 0.2, h, -0.4), v3(x + 0.2, h, -d), v3(0.0, top, -d));
    // Windows in rows, a door, and a hoist in the gable.
    let floors = ((h - 3.0) / 2.7) as usize;
    let cols = (w / 1.5) as usize;
    for j in 0..=floors {
        for i in 0..cols {
            let cx = -x + w * (i as f32 + 0.5) / cols as f32;
            let y = if j == 0 { 0.9 } else { 3.2 + 2.7 * (j - 1) as f32 };
            if j == 0 && i == 0 {
                g.mat(Mat::Wood, [0.20, 0.26, 0.25]);
                g.boxy(v3(cx - 0.55, 0.0, 0.0), v3(cx + 0.55, 2.3, 0.05));
                continue;
            }
            g.mat(Mat::Carved, shade(c, 1.35));
            g.boxy(v3(cx - 0.52, y - 0.12, 0.0), v3(cx + 0.52, y, 0.12));
            g.boxy(v3(cx - 0.50, y + 1.55, 0.0), v3(cx + 0.50, y + 1.70, 0.08));
            let lit = r.chance(0.16);
            g.mat(if lit { Mat::Glow } else { Mat::Ash }, if lit { [0.70, 0.46, 0.18] } else { [0.05, 0.07, 0.08] });
            g.quad(v3(cx - 0.42, y, 0.02), v3(cx + 0.42, y, 0.02), v3(cx + 0.42, y + 1.55, 0.02), v3(cx - 0.42, y + 1.55, 0.02));
            g.mat(Mat::Wood, [0.62, 0.62, 0.56]);
            g.boxy(v3(cx - 0.02, y, 0.02), v3(cx + 0.02, y + 1.55, 0.05));
            g.boxy(v3(cx - 0.42, y + 0.75, 0.02), v3(cx + 0.42, y + 0.79, 0.05));
        }
    }
    g.mat(Mat::Wood, [0.30, 0.24, 0.18]);
    g.boxy(v3(-0.09, h + 2.2, 0.0), v3(0.09, h + 2.4, 1.3));
    // Weed, as far up as the tide used to come.
    g.mat(Mat::Cloth, [0.045, 0.075, 0.040]);
    for _ in 0..34 {
        let (a, y) = (r.range(-x, x), r.range(0.0, 1.0));
        let l = r.range(0.7, 2.6);
        let q = r.range(0.05, 0.13);
        let y = 0.6 + (h - 1.0) * y;
        // Three strands from one root.
        for (k, e) in [(-1.0f32, 0.7f32), (0.1, 1.0), (1.1, 0.8)] {
            g.tri(v3(a + k * q * 2.0, y - l * e, 0.10), v3(a + (k + 0.7) * q, y, 0.012), v3(a + (k - 0.7) * q, y, 0.012));
        }
    }
}

/// A two-masted ship, on her side as she settled. Keel along x.
fn ship(g: &mut Geo) {
    let l = 11.0;
    let n = 26;
    g.mat(Mat::Wood, [0.34, 0.27, 0.20]);
    let half = |t: f32| 2.9 * (1.0 - (2.0 * t - 1.0).abs().powf(2.6)).max(0.0).powf(0.62);
    for side in [1.0f32, -1.0] {
    g.sheet(n, 20, |i, j| {
        let (t, v) = (i as f32 / n as f32, j as f32 / 20.0 * 2.0 - 1.0);
        let f = |t: f32, v: f32| {
            let w = half(t);
            let sheer = 1.0 * (2.0 * t - 1.0).powi(2);
            let a = v * 1.85;
            v3((t - 0.5) * 2.0 * l, 3.4 + sheer - (3.4 + sheer) * a.cos().max(-0.25), w * a.sin().signum() * a.sin().abs().powf(0.75))
        };
        let n = (f(t, v + 0.02) - f(t, v - 0.02)).cross(f((t + 0.01).min(1.0), v) - f((t - 0.01).max(0.0), v));
        (f(t, v), n.normalize_or(Vec3::NEG_Y) * side, v2(t * 12.0, v * 4.0))
    });
    }
    g.sheet(n, 4, |i, j| {
        let (t, v) = (i as f32 / n as f32, j as f32 / 4.0 * 2.0 - 1.0);
        let sheer = 1.0 * (2.0 * t - 1.0).powi(2);
        (v3((t - 0.5) * 2.0 * l, 3.5 + sheer, -v * half(t) * 0.98), Vec3::Y, v2(t * 12.0, v * 3.0))
    });
    for (x, h) in [(-3.6f32, 14.0f32), (3.0, 16.5)] {
        g.mat(Mat::Wood, [0.45, 0.36, 0.26]);
        g.bar(v3(x, 3.0, 0.0), v3(x + 0.4, 3.0 + h, 0.0), 0.22, 0.10, 9);
        for (k, s) in [(0.42f32, 3.6f32), (0.68, 2.8), (0.88, 1.8)] {
            g.bar(v3(x + 0.4 * k, 3.0 + h * k, -s), v3(x + 0.4 * k, 3.0 + h * k, s), 0.08, 0.05, 6);
        }
        g.mat(Mat::Cloth, [0.52, 0.50, 0.43]);
        for s in [-1.0f32, 1.0] {
            g.bar(v3(x + 0.35, 3.0 + h * 0.86, 0.0), v3(x, 3.6, s * 2.6), 0.018, 0.018, 4);
        }
        // What is left of a sail.
        for side in [1.0f32, -1.0] {
            g.sheet(12, 8, |i, j| {
                let (u, v) = (i as f32 / 12.0 * 2.0 - 1.0, j as f32 / 8.0);
                let e = 0.25 * (u * 9.0).sin() + 0.3 * (u * 4.0 + x).cos();
                (v3(x + 0.35 + 0.5 * (PI * v).sin() + 0.01 * side, 3.0 + h * 0.68 - (2.6 + e) * v, u * 2.7), Vec3::X * side, v2(u * 2.0, v * 2.0))
            });
        }
    }
}

fn fish(g: &mut Geo, l: f32) {
    // Nose along +x.
    g.with(Affine3A::from_scale(v3(l, l * 0.34, l * 0.15)), |g| figures::ball(g, 9));
    for s in [-1.0f32, 1.0] {
        g.tri(v3(-l * 0.85, 0.0, s * 0.002), v3(-l * 1.45, l * 0.34 * s, s * 0.002), v3(-l * 1.45, -l * 0.34 * s, s * 0.002));
    }
}

pub fn build() -> World {
    let mut w = World { name: "porch", ..Default::default() };
    let mut b = AreaBuilder::new("exchange-porch", "The Drowned Exchange");
    b.a.open_sky = true;
    b.a.env = Env {
        sun_dir: v3(0.34, 0.86, 0.36).normalize(),
        sun: v3(0.62, 0.90, 0.92) * 2.6,
        sky: true,
        zenith: v3(0.10, 0.23, 0.26),
        horizon: v3(0.15, 0.30, 0.31),
        glow: v3(0.06, 0.12, 0.12),
        ground: v3(0.05, 0.08, 0.07),
        ambient_up: v3(0.10, 0.19, 0.20),
        ambient_down: v3(0.05, 0.075, 0.07),
        mist: v3(0.13, 0.25, 0.25),
        mist_density: 0.006,
        mist_height: 12.0,
        mist_base: BED,
        air: 150.0,
        air_pow: 1.4,
        exposure: 1.9,
        shadow_range: 90.0,
        shafts: 0.0022,
        shaft_range: 70.0,
        echo: 0.35,
        motes: 1.0,
        weather: 0.9,
        ..Default::default()
    };
    let doorway = Hole { x: 0.0, w: DW + 0.20, sill: 0.0, spring: DH + 0.08, rise: 0.0 };
    let front = Hole { x: 0.0, w: 2.4, sill: 0.0, spring: 2.45, rise: 0.0 };
    b.solid("porch", Support::Rests, |g| {
        g.mat(Mat::Wood, DAMP);
        shell(g, LO, HI, DEEP, [&[doorway], &[], &[front], &[]]);
        // It is built against the end of a quay.
        g.mat(Mat::Rubble, [0.42, 0.45, 0.42]);
        g.boxy(v3(-9.0, BED - 0.5, -3.0), v3(9.0, -DEEP, HI.z + DEEP + 1.4));
        g.boxy(v3(-9.0, -DEEP - 0.1, -3.0), v3(LO.x - DEEP, 7.5, HI.z - 1.0));
        g.boxy(v3(HI.x + DEEP, -DEEP - 0.1, -3.0), v3(9.0, 7.5, HI.z - 1.0));
        g.boxy(v3(LO.x - DEEP, HI.y + DEEP, -3.0), v3(HI.x + DEEP, 7.5, HI.z - 1.0));
        g.boxy(v3(-9.0, -DEEP - 0.1, -3.0), v3(9.0, 7.5, -1.6));
        g.mat(Mat::Wood, shade(DAMP, 0.7));
        for z in [LO.z + 0.06, 2.2, HI.z - 0.06] {
            for s in [-1.0f32, 1.0] {
                g.bevel(v3((s * HI.x).min(s * (HI.x - 0.11)), 0.0, z - 0.07), v3((s * HI.x).max(s * (HI.x - 0.11)), HI.y, z + 0.07), 0.012);
            }
            g.bevel(v3(LO.x, HI.y - 0.14, z - 0.07), v3(HI.x, HI.y, z + 0.07), 0.012);
        }
    });
    b.solid("porch door frame", Support::Fixed, |g| g.at(v3(0.0, 0.0, LO.z), |g| casing(g, (Mat::Wood, shade(DAMP, 0.8)))));
    hung(&mut w, &mut b, 0, Iso::ID, "exchange-leaf", "exchange-door", (SMOOTH, [0.10, 0.22, 0.26]), "");
    b.portal("roof", Iso::ID, DOORWAY);
    b.door("exchange-leaf");
    b.solid("puddles", Support::Rests, |g| {
        let mut r = Rng::new(4);
        g.mat(Mat::Gilt, [0.14, 0.19, 0.20]);
        for (x, z, q) in [(0.3f32, 1.2f32, 0.42f32), (-0.8, 2.5, 0.55), (0.9, 3.2, 0.38), (0.0, 3.7, 0.30)] {
            g.at(v3(x, 0.002, z), |g| {
                let (u, h) = (r.f() * TAU, r.range(0.10, 0.18));
                let p: Vec<Vec3> = (0..32).map(|k| { let a = TAU * k as f32 / 32.0; let l = q * (1.0 + h * (3.0 * a + u).sin() + h * 0.7 * (2.0 * a - u).cos()); v3(a.cos() * l, 0.0, a.sin() * l * 0.7) }).collect();
                for k in 0..32 {
                    g.tri(Vec3::ZERO, p[(k + 1) % 32], p[k]);
                }
            });
        }
    });
    let gate_z = HI.z + DEEP * 0.5;
    b.solid("sea gate", Support::Fixed, |g| {
        g.mat(Mat::Iron, [0.28, 0.33, 0.31]);
        for k in 0..=16 {
            let x = -1.2 + 2.4 * k as f32 / 16.0;
            g.bar(v3(x, 0.0, gate_z), v3(x, 2.45, gate_z), 0.015, 0.015, 7);
        }
        for y in [0.12f32, 1.0, 1.72, 2.36] {
            g.boxy(v3(-1.2, y - 0.025, gate_z - 0.014), v3(1.2, y + 0.025, gate_z + 0.014));
        }
        gothic::chain(g, v3(-0.22, 1.16, gate_z - 0.05), v3(0.26, 1.14, gate_z - 0.05), 0.16, 0.055);
        g.mat(Mat::Gilt, shade(props::BRASS, 0.7));
        g.bevel(v3(-0.055, 0.86, gate_z - 0.095), v3(0.055, 0.98, gate_z - 0.045), 0.012);
    });
    let sign = Iso::yaw(v3(1.7, 1.62, 3.2), -std::f32::consts::FRAC_PI_2);
    b.solid("tide board", Support::Fixed, |g| g.place(sign.p, sign.q, |g| {
        g.mat(SMOOTH, [0.82, 0.84, 0.78]);
        g.bevel(v3(-0.46, -0.30, 0.0), v3(0.46, 0.30, 0.03), 0.008);
    }));
    b.a.signs.push(Sign { text: "NEXT HIGH WATER\nWHEN IT COMES DOWN", pose: Iso::new(sign.point(v3(0.0, 0.05, 0.0312)), sign.q), w: 0.84, h: 0.34, size: 0.072, ink: [0.08, 0.12, 0.13], ..Default::default() });
    b.interact(Interact::new("exchange-gate", "Look through the gate", Verb::Finish("exchange-gate"), v3(0.0, 1.10, gate_z - 0.06), 0.42, 2.4));

    // ---- Out there ----
    b.ghost("sea bed", Support::Shell, |g| {
        let (n, s) = (46, 5.0);
        let h = |x: f32, z: f32| BED - 0.05 + 0.22 * (x * 0.31 + (z * 0.2).sin()).sin() * (z * 0.23).cos() + (x.abs() - 7.0).max(0.0) * 0.02;
        g.mat(Mat::Earth, [0.62, 0.62, 0.52]);
        g.sheet(n, n, |i, j| {
            let (x, z) = ((i as f32 - n as f32 * 0.5) * s, (n - j) as f32 * s - 6.0);
            let e = 0.5;
            let nn = v3(h(x - e, z) - h(x + e, z), 2.0 * e, h(x, z - e) - h(x, z + e)).normalize();
            (v3(x, h(x, z), z), nn, v2(x * 0.5, z * 0.5))
        });
    })
    .solid = true;
    b.solid("exchange street", Support::Rests, |g| {
        let mut r = Rng::new(1212);
        for s in [-1.0f32, 1.0] {
            let mut z = 14.0;
            while z < 150.0 {
                let wide = r.range(5.5, 9.0);
                let (high, back) = (r.range(8.0, 17.0), r.range(9.0, 12.5));
                let q = if s < 0.0 { Quat::from_rotation_y(PI * 0.5) } else { Quat::from_rotation_y(-PI * 0.5) };
                g.place(v3(s * (back + 1.0), BED - 0.3, z + wide * 0.5), q, |g| house(g, &mut r, wide - 0.25, 9.0, high));
                z += wide;
            }
        }
        // The Exchange, at the end, with its clock.
        g.at(v3(0.0, BED - 0.3, 132.0), |g| {
            let c = [0.60, 0.60, 0.54];
            g.mat(Mat::Ashlar, c);
            g.boxy(v3(-9.0, 0.0, 0.0), v3(9.0, 13.0, 14.0));
            g.boxy(v3(-3.0, 13.0, 1.0), v3(3.0, 25.0, 7.0));
            g.mat(Mat::Carved, shade(c, 1.2));
            for k in 0..6 {
                let x = -7.5 + 3.0 * k as f32;
                g.bar(v3(x, 0.0, -1.4), v3(x, 9.4, -1.4), 0.62, 0.50, 14);
            }
            g.boxy(v3(-9.4, 9.4, -2.4), v3(9.4, 10.8, 0.5));
            g.tri(v3(9.4, 10.8, -2.4), v3(-9.4, 10.8, -2.4), v3(0.0, 14.8, -2.4));
            g.mat(Mat::Slate, [0.40, 0.44, 0.46]);
            g.taper(&[v2(-3.4, -7.4), v2(3.4, -7.4), v2(3.4, -0.6), v2(-3.4, -0.6)], 25.0, 33.0, 0.02, glam::Vec2::ZERO);
            g.place(v3(0.0, 21.0, 0.96), Quat::from_rotation_y(PI), |g| g.with(Affine3A::from_scale(Vec3::splat(9.0)), |g| stopped_clock(g, 0.22)));
        });
    });
    b.solid("ship in the street", Support::Rests, |g| {
        g.place(v3(-0.6, BED - 0.15, 38.0), Quat::from_rotation_y(1.16) * Quat::from_rotation_x(0.42), ship);
        // Smaller boats, which came down more gently.
        for (x, z, a, t) in [(4.4f32, 18.0f32, 0.4f32, 0.5f32), (-4.6, 58.0, 2.0, -0.4), (3.8, 72.0, 1.2, 0.35)] {
            g.place(v3(x, BED - 0.32, z), Quat::from_rotation_y(a) * Quat::from_rotation_x(t), |g| g.with(Affine3A::from_scale(Vec3::splat(0.26)), |g| {
                g.mat(Mat::Wood, [0.30, 0.34, 0.32]);
                g.sheet(16, 12, |i, j| {
                    let (t, v) = (i as f32 / 16.0, j as f32 / 12.0 * 2.0 - 1.0);
                    let w = 2.9 * (1.0 - (2.0 * t - 1.0).abs().powf(2.6)).max(0.0).powf(0.62);
                    let a = v * 1.5;
                    let p = v3((t - 0.5) * 18.0, 3.2 - 3.2 * a.cos(), w * a.sin());
                    (p, v3(0.0, -a.cos(), a.sin()), v2(t * 10.0, v * 3.0))
                });
                g.boxy(v3(-8.0, 1.9, -2.3), v3(8.0, 2.1, 2.3));
            }));
        }
        // Lamp-posts, and the anchors people tied up to.
        for k in 0..9 {
            let (x, z) = (if k % 2 == 0 { -6.6f32 } else { 6.6 }, 16.0 + 12.0 * k as f32);
            g.mat(Mat::Iron, [0.25, 0.30, 0.28]);
            g.bar(v3(x, BED - 0.3, z), v3(x, BED + 4.2, z), 0.09, 0.05, 8);
            g.mat(Mat::Glow, [0.95, 0.66, 0.28]);
            g.at(v3(x, BED + 4.40, z), |g| g.with(Affine3A::from_scale(v3(0.16, 0.24, 0.16)), |g| figures::ball(g, 9)));
        }
    });
    let sea = b.ghost("the sea", Support::Floats, |g| {
        // Its underside, with the light coming through.
        let (n, s) = (190usize, 1.6f32);
        let at = |i: usize, j: usize| ((i as f32 - n as f32 * 0.5) * s, j as f32 * s - 90.0);
        // Ripples: a few swells crossing, each bent by the last.
        let f = |x: f32, z: f32| {
            let (mut u, mut v, mut sum) = (x * 0.16, z * 0.16, 0.0);
            for k in 0..4 {
                let c = k as f32;
                sum += (u + (v * 0.8 + c).sin() * 1.3).sin() * (v * 1.1 - (u * 0.7 - c).cos() * 1.2).cos() / (1.0 + c * 0.6);
                (u, v) = (u * 1.31 + v * 0.92 + 1.7, v * 1.31 - u * 0.92 + 0.6);
            }
            sum
        };
        g.mat(Mat::Glow, [1.0; 3]);
        let first = g.mesh.verts.len();
        g.sheet(n, n, |i, j| {
            let (x, z) = at(i, j);
            (v3(x, SEA + 0.7 * f(x, z), z), Vec3::NEG_Y, v2(x, z))
        });
        for v in &mut g.mesh.verts[first..] {
            let p = Vec3::from(v.pos);
            // Bright where they gather the light, and dull towards the edges.
            let k = (1.0 - f(p.x, p.z).abs() * 1.9).max(0.0).powi(2);
            let t = (0.055 + 0.34 * k) * (1.0 - (v2(p.x, p.z - 40.0).length() / 170.0).min(0.85));
            let c = [0.56 * t, 0.86 * t, 0.90 * t].map(|c| (c.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8);
            v.color = [c[0], c[1], c[2], v.color[3]];
        }
    });
    sea.shadowless = true;
    // Fish, in no hurry, going round what they always went round.
    for (k, (id, c, r0, y0, rate, n, size)) in [("shoal-1", v3(0.0, BED + 8.5, 36.0), 7.0f32, 3.0f32, 0.10f32, 90usize, 0.16f32), ("shoal-2", v3(2.0, BED + 14.0, 74.0), 13.0, 5.0, -0.06, 120, 0.24), ("shoal-3", v3(3.6, BED + 3.6, 22.0), 2.6, 0.9, 0.16, 26, 0.09)].into_iter().enumerate() {
        let mut g = Geo::default();
        let mut r = Rng::new(60 + k as u64);
        for _ in 0..n {
            // Bunched, and strung out behind.
            let a = r.f().powi(2) * 2.6 * if rate > 0.0 { 1.0 } else { -1.0 };
            let q = r0 * r.range(0.82, 1.15);
            g.mat(Mat::Iron, shade([0.70, 0.78, 0.76], r.range(0.7, 1.2)));
            let l = size * r.range(0.7, 1.3);
            g.place(v3(q * a.cos(), r.s() * y0 * 0.5, q * a.sin()), Quat::from_rotation_y(-a + if rate > 0.0 { std::f32::consts::FRAC_PI_2 } else { -std::f32::consts::FRAC_PI_2 }), |g| fish(g, l));
        }
        w.meshes.push(g.mesh);
        w.parts.push(Part { on: None, id, area: 0, pose: Iso::new(c, Quat::IDENTITY), mesh: w.meshes.len() - 1, hull: None, solid: false, motion: Motion::Spin { axis: Vec3::Y, rate }, by: Drive::Flag("exchange-door"), speed: 1.0, noise: Noise::None, plumb: false });
    }
    for (i, z) in [46.0f32, 88.0, 120.0].into_iter().enumerate() {
        b.a.veils.push(Veil { center: v3(0.0, SEA - 6.0 - 3.0 * i as f32, z), round: v3(-500.0, 0.0, 0.0), size: v2(90.0, 14.0), yaw: 0.2 * i as f32, density: 0.35, seed: 3.0 + i as f32 });
    }
    b.a.lights.push(Light { pos: v3(0.0, 2.2, 3.4), color: v3(0.50, 0.80, 0.82) * 1.4, radius: 6.0, shadow: false, flicker: 0.0 });

    b.opening("into the porch", &[v3(0.0, 0.0, -1.0), v3(0.1, 0.0, 1.4), v3(-0.3, 0.0, 3.6)]);
    b.a.triggers.push(Trigger { id: "exchange-porch", center: v3(0.0, 1.0, 1.8), half: v3(1.6, 1.4, 1.4), text: "The right way up again, and wet boards. It smells of low tide. Nobody has said anything here for a long time.", checkpoint: true });
    b.a.spawn = Iso::yaw(v3(0.0, 0.02, 1.3), PI);
    b.a.floor = BED - 20.0;
    w.areas.push(b.finish());
    w
}
