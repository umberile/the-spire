//! Small things for people who read a great deal. None of them matters, and
//! none of them is needed to go on.

use super::gothic::{shade, Tint};
use super::stacks::OAK;
use super::{figures, props};
use crate::geo::*;
use crate::level::*;
use crate::rng::Rng;
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const WATER: Tint = [0.055, 0.075, 0.080];
const STRAW: Tint = [0.56, 0.42, 0.20];
const BLACK: Tint = [0.24, 0.225, 0.215];

fn ball(g: &mut Geo, p: Vec3, r: Vec3, seg: usize) {
    g.with(Affine3A::from_scale_rotation_translation(r, Quat::IDENTITY, p), |g| figures::ball(g, seg));
}

/// A well with half a lid on it, and somebody at home. The open half faces +x.
/// Returns where the water is.
pub fn well(g: &mut Geo) -> Vec3 {
    let (r, out, top, wet) = (0.56f32, 0.86f32, 0.92f32, 0.60f32);
    g.mat(Mat::Ashlar, [0.70, 0.66, 0.60]);
    g.lathe(&[v2(out + 0.05, -0.30), v2(out + 0.02, 0.10), v2(out, top - 0.12)], 28);
    g.lathe(&[v2(r, top - 0.12), v2(r, 0.10)], 28);
    // Coping, in separate stones.
    let mut k = Rng::new(17);
    for i in 0..11 {
        let (a, b) = (TAU * i as f32 / 11.0 + 0.012, TAU * (i + 1) as f32 / 11.0 - 0.012);
        g.mat(Mat::Carved, shade([0.72, 0.68, 0.62], k.range(0.82, 1.05)));
        let y = top + k.s() * 0.008;
        let q: Vec<Vec2> = [(out + 0.07, a), (out + 0.07, (a + b) * 0.5), (out + 0.07, b), (r - 0.03, b), (r - 0.03, (a + b) * 0.5), (r - 0.03, a)].iter().map(|(r, a)| Vec2::from_angle(*a) * *r).collect();
        g.prism(&q, top - 0.13, y);
    }
    g.mat(Mat::Marble, WATER);
    g.lathe(&[v2(r + 0.02, wet - 0.3), v2(r + 0.02, wet), v2(0.0, wet)], 28);
    // Boards over the far half.
    for i in 0..4 {
        let (x0, x1) = (-0.76 + 0.185 * i as f32, -0.76 + 0.185 * (i + 1) as f32 - 0.012);
        let l = (0.80f32.powi(2) - (x0.abs().min(0.75)).powi(2)).sqrt().max(0.30);
        g.mat(Mat::Wood, shade([0.46, 0.38, 0.29], k.range(0.8, 1.1)));
        g.bevel(v3(x0, top - 0.005, -l), v3(x1, top + 0.030 + 0.004 * i as f32, l), 0.006);
    }
    g.mat(Mat::Wood, shade([0.42, 0.34, 0.26], 0.9));
    for z in [-0.34f32, 0.30] {
        g.bevel(v3(-0.70, top + 0.022, z - 0.045), v3(-0.05, top + 0.066, z + 0.045), 0.006);
    }
    // Two posts, a roller and a rope that goes down into it.
    for z in [-0.80f32, 0.80] {
        g.mat(Mat::Wood, [0.40, 0.31, 0.23]);
        g.bevel(v3(-0.06, 0.0, z * 1.14 - 0.055), v3(0.06, 1.95, z * 1.14 + 0.055), 0.012);
    }
    g.mat(Mat::Wood, [0.44, 0.35, 0.26]);
    g.bar(v3(0.0, 1.72, -1.02), v3(0.0, 1.72, 1.02), 0.065, 0.065, 12);
    g.mat(Mat::Iron, BLACK);
    g.sweep(&ngon(8, 0.013, 0.0), &[v3(0.0, 1.72, 1.00), v3(0.0, 1.72, 1.14), v3(0.0, 1.44, 1.14), v3(0.0, 1.44, 1.32)], Vec3::X, false, true);
    g.mat(Mat::Cloth, shade(STRAW, 0.8));
    for i in 0..9 {
        g.place(v3(0.0, 1.72, 0.10 + 0.024 * i as f32), Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.064, -0.012), v2(0.080, 0.0), v2(0.064, 0.012)], 14));
    }
    g.bar(v3(0.076, 1.72, 0.20), v3(0.080, wet - 0.02, 0.21), 0.011, 0.011, 7);
    // Him.
    let at = v3(0.05, wet, 0.17);
    let skin: Tint = [0.33, 0.44, 0.17];
    g.with(Affine3A::from_scale_rotation_translation(Vec3::splat(1.75), Quat::from_rotation_y(1.1), at), |g| {
        g.mat(Mat::Rock, [0.56, 0.54, 0.50]);
        ball(g, v3(0.0, -0.015, 0.0), v3(0.13, 0.045, 0.11), 12);
        g.mat(Mat::Leather, skin);
        ball(g, v3(0.0, 0.055, -0.005), v3(0.036, 0.032, 0.048), 14);
        ball(g, v3(0.0, 0.074, 0.040), v3(0.029, 0.020, 0.026), 12);
        for x in [-1.0f32, 1.0] {
            g.mat(Mat::Leather, shade(skin, 0.85));
            ball(g, v3(x * 0.036, 0.043, -0.018), v3(0.017, 0.019, 0.034), 10);
            g.bar(v3(x * 0.027, 0.055, 0.026), v3(x * 0.034, 0.024, 0.044), 0.008, 0.006, 7);
            ball(g, v3(x * 0.036, 0.025, 0.050), v3(0.012, 0.004, 0.012), 8);
            g.mat(Mat::Gilt, [0.75, 0.58, 0.20]);
            ball(g, v3(x * 0.018, 0.091, 0.044), Vec3::splat(0.0095), 10);
            g.mat(Mat::Ash, [0.03, 0.03, 0.03]);
            ball(g, v3(x * 0.021, 0.093, 0.050), v3(0.005, 0.003, 0.005), 8);
        }
    });
    at + Vec3::Y * 0.06
}

fn bucket(g: &mut Geo) {
    let (r0, r1, h) = (0.130f32, 0.165f32, 0.30f32);
    g.mat(Mat::Wood, [0.50, 0.40, 0.29]);
    g.lathe(&[v2(0.0, 0.0), v2(r0, 0.0), v2(r1, h), v2(r1 - 0.016, h), v2(r1 - 0.020, h - 0.03), v2(0.0, h - 0.03)], 20);
    g.mat(Mat::Marble, WATER);
    g.lathe(&[v2(r1 - 0.015, h - 0.022), v2(0.0, h - 0.022)], 20);
    g.mat(Mat::Iron, BLACK);
    for y in [0.05f32, 0.22] {
        let r = r0 + (r1 - r0) * y / h;
        g.lathe(&[v2(r, y - 0.014), v2(r + 0.009, y - 0.012), v2(r + 0.012, y + 0.012), v2(r, y + 0.014)], 20);
    }
}

/// Two buckets, a yoke across them, and the tag. Returns where the tag hangs.
pub fn yoke(g: &mut Geo) -> Vec3 {
    for x in [-0.56f32, 0.56] {
        g.at(v3(x, 0.0, 0.0), bucket);
    }
    g.mat(Mat::Wood, [0.47, 0.35, 0.23]);
    let p: Vec<Vec3> = (0..=14).map(|i| { let t = i as f32 / 7.0 - 1.0; v3(t * 0.80, 0.318 + 0.05 * (1.0 - t * t).powi(2), 0.05 + 0.02 * t) }).collect();
    g.sweep(&[v2(-0.032, -0.018), v2(0.032, -0.018), v2(0.036, 0.004), v2(0.020, 0.020), v2(-0.020, 0.020), v2(-0.036, 0.004)], &p, Vec3::Y, false, true);
    g.mat(Mat::Cloth, STRAW);
    g.bar(v3(0.10, 0.40, 0.06), v3(0.115, 0.335, 0.100), 0.004, 0.004, 5);
    g.mat(Mat::Paper, [0.86, 0.80, 0.65]);
    g.place(v3(0.115, 0.270, 0.106), Quat::from_rotation_z(0.10) * Quat::from_rotation_x(-0.10), |g| {
        g.bevel(v3(-0.062, -0.075, -0.002), v3(0.062, 0.070, 0.002), 0.001);
        g.mat(Mat::Ash, [0.14, 0.11, 0.10]);
        for k in 0..4 {
            let y = 0.038 - 0.026 * k as f32;
            g.quad(v3(-0.046, y - 0.003, 0.0025), v3(0.010 + 0.011 * k as f32, y - 0.003, 0.0025), v3(0.010 + 0.011 * k as f32, y + 0.003, 0.0025), v3(-0.046, y + 0.003, 0.0025));
        }
    });
    // Three years of chalk, in fives, along the flank of one bucket.
    g.mat(Mat::Plaster, [0.92, 0.92, 0.90]);
    for row in 0..4 {
        for k in 0..18 {
            let (a, y) = (-0.85 + 0.095 * k as f32 + 0.012 * ((k * 7 + row) % 3) as f32, 0.082 + 0.033 * row as f32);
            let r = 0.130 + 0.035 * y / 0.30 + 0.0015;
            let at = |a: f32, y: f32| v3(-0.56 + a.sin() * r, y, a.cos() * r);
            g.quad(at(a - 0.010, y - 0.011), at(a + 0.010, y - 0.011), at(a + 0.014, y + 0.011), at(a - 0.006, y + 0.011));
        }
    }
    v3(0.115, 0.27, 0.11)
}

/// A cushion somebody has sat on for longer than was good for it.
pub fn cushion(g: &mut Geo) {
    g.mat(Mat::Cloth, STRAW);
    let ring = |c: f32, y: f32, r: f32| -> Vec<Vec2> { (0..=8).map(|i| { let a = TAU * i as f32 / 8.0 - FRAC_PI_2; v2(c + a.cos() * r, y + a.sin() * r) }).collect() };
    for (k, (c, y)) in [(0.300f32, 0.045f32), (0.235, 0.050), (0.170, 0.044), (0.105, 0.038)].into_iter().enumerate() {
        g.mat(Mat::Cloth, shade(STRAW, 1.0 - 0.08 * k as f32));
        g.lathe(&ring(c, y, 0.046), 26);
    }
    g.lathe(&[v2(0.11, 0.045), v2(0.0, 0.050)], 20);
}

/// An iron-bound box with its lid back and nothing in it but a turnip.
/// Returns the inside of the lid, facing whoever has opened it.
pub fn box_of_nothing(g: &mut Geo) -> Iso {
    let (x, z, h, t) = (0.27f32, 0.17f32, 0.24f32, 0.022f32);
    g.mat(Mat::Panel, shade(OAK, 0.75));
    g.boxy(v3(-x, 0.0, -z), v3(x, t, z));
    for s in [-1.0f32, 1.0] {
        g.boxy(v3((s * x).min(s * (x - t)), t, -z), v3((s * x).max(s * (x - t)), h, z));
        g.boxy(v3(-x + t, t, (s * z).min(s * (z - t))), v3(x - t, h, (s * z).max(s * (z - t))));
    }
    g.mat(Mat::Iron, shade(BLACK, 1.2));
    for s in [-0.17f32, 0.17] {
        g.boxy(v3(s - 0.018, 0.0, z), v3(s + 0.018, h, z + 0.006));
        g.boxy(v3(s - 0.018, 0.0, -z - 0.006), v3(s + 0.018, h, -z));
    }
    g.boxy(v3(-0.045, h - 0.10, z), v3(0.045, h - 0.01, z + 0.010));
    let lid = Iso::new(v3(0.0, h - 0.004, -z + 0.004), Quat::from_rotation_x(-0.32));
    g.place(lid.p, lid.q, |g| {
        g.mat(Mat::Panel, shade(OAK, 0.8));
        g.boxy(v3(-x, 0.0, -0.030), v3(x, 0.34, -0.008));
        g.mat(Mat::Iron, shade(BLACK, 1.2));
        for s in [-0.17f32, 0.17] {
            g.boxy(v3(s - 0.018, -0.01, -0.036), v3(s + 0.018, 0.34, -0.030));
        }
        g.mat(Mat::Paper, [0.88, 0.82, 0.66]);
        g.boxy(v3(-0.125, 0.045, -0.008), v3(0.125, 0.305, -0.005));
        g.mat(Mat::Ash, [0.14, 0.11, 0.10]);
        for k in 0..10 {
            let (y, l) = (0.280 - 0.022 * k as f32, [0.20f32, 0.17, 0.21, 0.13][k % 4]);
            g.quad(v3(-0.105, y - 0.003, -0.0045), v3(-0.105 + l, y - 0.003, -0.0045), v3(-0.105 + l, y + 0.003, -0.0045), v3(-0.105, y + 0.003, -0.0045));
        }
    });
    g.mat(Mat::Wax, [0.86, 0.80, 0.74]);
    ball(g, v3(0.10, 0.072, 0.02), v3(0.055, 0.050, 0.055), 14);
    g.mat(Mat::Wax, [0.52, 0.24, 0.42]);
    ball(g, v3(0.10, 0.092, 0.02), v3(0.047, 0.034, 0.047), 14);
    g.mat(Mat::Leather, [0.36, 0.44, 0.17]);
    for k in 0..5 {
        let a = 1.26 * k as f32;
        g.bar(v3(0.10, 0.118, 0.02), v3(0.10 + a.cos() * 0.035, 0.175, 0.02 + a.sin() * 0.035), 0.006, 0.003, 5);
    }
    Iso::new(lid.point(v3(0.0, 0.175, 0.0)), lid.q)
}

/// Scraps of good silk, caught on the way down. `twigs` are places on the tree.
pub fn silks(g: &mut Geo, twigs: &[Vec3]) {
    let dyes: [Tint; 5] = [[0.72, 0.08, 0.07], [0.80, 0.58, 0.16], [0.11, 0.22, 0.52], [0.80, 0.78, 0.72], [0.12, 0.38, 0.30]];
    for (i, p) in twigs.iter().enumerate() {
        let (wide, long, a) = (0.13 + 0.03 * (i % 3) as f32, 0.62 + 0.22 * (i % 4) as f32, 0.9 * i as f32);
        g.mat(Mat::Cloth, dyes[i % 5]);
        let d = v3(a.sin(), 0.0, a.cos());
        let n = v3(d.z, 0.0, -d.x);
        for side in [1.0f32, -1.0] {
            g.sheet(3, 8, |u, v| {
                let (s, t) = ((u as f32 / 3.0 - 0.5) * side, v as f32 / 8.0);
                // Torn towards the end, and never hanging quite straight.
                let w = wide * (1.0 + 0.5 * t) * if v == 8 { 0.55 + 0.45 * ((u * 5 + i) % 3) as f32 } else { 1.0 };
                let q = *p + Vec3::Y * (0.02 - long * t) + d * (s * 2.0 * w) + n * (0.09 * (t * 5.0 + i as f32).sin() * t + side * 0.002);
                (q, n * side, v2(s, t * long))
            });
        }
    }
}

/// Rope enough for the cliff, coiled by somebody tidy, and the list he worked
/// from lying on it. Returns where the list is.
pub fn rope(g: &mut Geo) -> Vec3 {
    let thick = 0.017;
    for k in 0..5 {
        let (r, y) = (0.215 - 0.004 * ((k * 3) % 5) as f32, thick + 0.031 * k as f32);
        let ring: Vec<Vec3> = (0..=30).map(|i| { let a = TAU * i as f32 / 30.0; v3(a.cos() * r, y + 0.004 * (a * 2.0 + k as f32).sin(), a.sin() * r) }).collect();
        g.mat(Mat::Cloth, shade([0.60, 0.48, 0.30], 0.92 + 0.04 * (k % 3) as f32));
        g.sweep(&ngon(9, thick, 0.0), &ring, Vec3::Y, false, false);
    }
    let y = 0.163;
    g.place(v3(-0.03, y, 0.06), Quat::from_rotation_y(0.32), |g| {
        g.mat(Mat::Paper, [0.88, 0.82, 0.68]);
        g.boxy(v3(-0.115, 0.0, -0.155), v3(0.115, 0.004, 0.155));
        g.mat(Mat::Ash, [0.14, 0.11, 0.10]);
        for k in 0..4 {
            let (z, l) = (-0.115 + 0.050 * k as f32, [0.10f32, 0.08, 0.06, 0.14][k]);
            g.quad(v3(-0.055, 0.0045, z + 0.004), v3(-0.055 + l, 0.0045, z + 0.004), v3(-0.055 + l, 0.0045, z - 0.004), v3(-0.055, 0.0045, z - 0.004));
            // Three of them ticked.
            if k < 3 {
                g.quad(v3(-0.094, 0.0045, z), v3(-0.084, 0.0045, z + 0.012), v3(-0.080, 0.0045, z + 0.008), v3(-0.089, 0.0045, z - 0.004));
                g.quad(v3(-0.086, 0.0045, z + 0.012), v3(-0.080, 0.0045, z + 0.012), v3(-0.064, 0.0045, z - 0.014), v3(-0.069, 0.0045, z - 0.016));
            }
        }
    });
    v3(-0.03, y, 0.06)
}

/// It has hold of something upright: head up, back towards +z, and a wing for
/// each end of the year.
pub fn cicada(g: &mut Geo) {
    g.mat(Mat::Leather, [0.16, 0.12, 0.08]);
    ball(g, v3(0.0, 0.0, 0.013), v3(0.016, 0.036, 0.013), 16);
    ball(g, v3(0.0, 0.030, 0.014), v3(0.019, 0.012, 0.013), 14);
    g.mat(Mat::Wax, [0.45, 0.10, 0.06]);
    for s in [-1.0f32, 1.0] {
        ball(g, v3(s * 0.017, 0.036, 0.017), Vec3::splat(0.0055), 10);
    }
    for (s, tint) in [(-1.0f32, [0.15, 0.29, 0.10]), (1.0, [0.42, 0.24, 0.10])] {
        let (root, out, tip, inn) = (v3(s * 0.007, 0.026, 0.026), v3(s * 0.031, 0.002, 0.012), v3(s * 0.026, -0.066, 0.008), v3(s * 0.003, -0.040, 0.024));
        for (d, back) in [(0.0f32, false), (-0.0008, true)] {
            let q = [root, inn, tip, out].map(|p| p + Vec3::Z * d);
            g.mat(Mat::Paper, tint);
            if (s > 0.0) != back { g.quad(q[0], q[1], q[2], q[3]) } else { g.quad(q[3], q[2], q[1], q[0]) }
        }
        g.mat(Mat::Leather, shade(tint, 0.45));
        for (a, c) in [(root, tip), (root, out), (out, tip), (root.lerp(out, 0.5), tip)] {
            g.bar(a + Vec3::Z * 0.0008, c + Vec3::Z * 0.0008, 0.0011, 0.0006, 5);
        }
    }
}

/// On the clerk's table: a pile of handbills, all the same.
pub fn handbills(b: &mut AreaBuilder, at: Vec3) {
    let turn = |k: usize| 0.20 + 0.05 * (k as f32 * 2.1).sin();
    b.solid("handbills", Support::Rests, |g| g.at(at, |g| {
        for k in 0..9 {
            g.mat(Mat::Paper, shade([0.86, 0.80, 0.62], 0.94 + 0.03 * (k % 3) as f32));
            g.place(Vec3::Y * 0.0032 * k as f32, Quat::from_rotation_y(turn(k)), |g| g.boxy(v3(-0.080, 0.0, -0.115), v3(0.080, 0.0028, 0.115)));
        }
        g.place(Vec3::Y * 0.0289, Quat::from_rotation_y(turn(8)), |g| {
            g.mat(Mat::Ash, [0.16, 0.10, 0.09]);
            for k in 0..8 {
                let (z, l) = (-0.022 + 0.015 * k as f32, [0.100f32, 0.112, 0.085, 0.118][k % 4]);
                g.quad(v3(-0.060, 0.0, z + 0.002), v3(-0.060 + l, 0.0, z + 0.002), v3(-0.060 + l, 0.0, z - 0.002), v3(-0.060, 0.0, z - 0.002));
            }
        });
    }));
    let flat = Iso::new(at + Quat::from_rotation_y(turn(8)) * v3(0.0, 0.0292, -0.070), Quat::from_rotation_y(turn(8)) * Quat::from_rotation_x(-FRAC_PI_2));
    b.a.signs.push(Sign { text: "ARE YOU AS GOOD\nAS YOU COULD BE?", pose: flat, w: 0.145, h: 0.046, size: 0.0145, ink: [0.16, 0.10, 0.09], ..Default::default() });
    b.interact(Interact::new("improve", "Read a handbill", Verb::Read("improve"), at + Vec3::Y * 0.03, 0.15, 2.4).dark());
}

/// In the porter's lost property: a ring on a saucer.
pub fn ring_on_saucer(b: &mut AreaBuilder, at: Vec3) {
    b.solid("a ring on a saucer", Support::Rests, |g| g.at(at, |g| {
        g.mat(Mat::Plaster, [0.90, 0.88, 0.83]);
        g.lathe(&[v2(0.0, 0.0), v2(0.034, 0.0), v2(0.040, 0.006), v2(0.074, 0.016), v2(0.073, 0.020), v2(0.040, 0.011), v2(0.0, 0.010)], 26);
        g.mat(Mat::Iron, [0.10, 0.10, 0.12]);
        let sec: Vec<Vec2> = (0..=8).map(|i| { let a = TAU * i as f32 / 8.0; v2(0.0125 + a.cos() * 0.0028, 0.0128 + a.sin() * 0.0032) }).collect();
        g.lathe(&sec, 24);
        g.mat(Mat::Slate, [0.10, 0.17, 0.15]);
        ball(g, v3(0.0, 0.0165, 0.0135), v3(0.0055, 0.0040, 0.0050), 10);
        g.mat(Mat::Paper, [0.88, 0.82, 0.66]);
        g.place(v3(0.012, 0.0005, 0.095), Quat::from_rotation_y(0.2), |g| g.boxy(v3(-0.038, 0.0, -0.016), v3(0.038, 0.001, 0.016)));
    }));
    b.interact(Interact::new("saucer", "Look at the ring", Verb::Listen(&[
        "A black ring on a saucer. The ticket under it says OCCUPIED.",
        "You hold it up to your ear. Somebody elderly is asleep in there.",
        "\"Not you,\" it says, quite kindly. \"I'm waiting for a boy with no prospects.\"",
    ]), at + v3(0.0, 0.03, 0.02), 0.13, 2.2).dark());
}

/// By the library gate: a trolley of books that have come back.
pub fn returns(w: &mut World, b: &mut AreaBuilder, at: Iso) {
    let mut r = Rng::new(212);
    b.solid("returns trolley", Support::Rests, |g| g.place(at.p, at.q, |g| {
        let (x, z) = (0.50f32, 0.24f32);
        for y in [0.24f32, 0.72] {
            g.mat(Mat::Panel, shade(OAK, 0.85));
            g.bevel(v3(-x, y, -z), v3(x, y + 0.025, z), 0.006);
            for s in [-1.0f32, 1.0] {
                g.bevel(v3(-x, y + 0.02, s * z - 0.010), v3(x, y + 0.075, s * z + 0.010), 0.004);
            }
        }
        for s in [-1.0f32, 1.0] {
            for t in [-1.0f32, 1.0] {
                g.mat(Mat::Panel, shade(OAK, 0.75));
                g.bevel(v3(s * x - 0.02, 0.10, t * z - 0.02), v3(s * x + 0.02, 0.98, t * z + 0.02), 0.006);
                g.mat(Mat::Gilt, props::BRASS);
                g.place(v3(s * x, 0.052, t * z), Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.016), v2(0.044, -0.016), v2(0.052, -0.008), v2(0.052, 0.008), v2(0.044, 0.016), v2(0.0, 0.016)], 18));
                g.boxy(v3(s * x - 0.010, 0.050, t * z - 0.020), v3(s * x + 0.010, 0.12, t * z + 0.020));
            }
            g.mat(Mat::Gilt, props::BRASS);
            g.bar(v3(s * x, 0.95, -z), v3(s * x, 0.95, z), 0.012, 0.012, 10);
        }
        // One long run in a single green binding, along both shelves, and a
        // gap at the end of it.
        for (y, row) in [(0.265f32, 0), (0.745, 1)] {
            let mut q = -x + 0.035;
            for i in 0..40 {
                let same = row == 0 || i < 14;
                let t = if same { 0.030 } else { r.range(0.022, 0.050) };
                if q + t > x - if row == 0 { 0.10 } else { 0.26 } {
                    break;
                }
                let (h, d) = if same { (0.225, 0.160) } else { (r.range(0.18, 0.26), r.range(0.13, 0.17)) };
                let dye: Tint = if same { [0.11, 0.24, 0.17] } else { [[0.34, 0.12, 0.09], [0.14, 0.17, 0.28], [0.40, 0.28, 0.15], [0.13, 0.12, 0.12], [0.55, 0.47, 0.33]][r.int(5)] };
                let cover = shade(dye, r.range(0.9, 1.1));
                let (x0, x1) = (q, q + t - 0.0015);
                g.mat(Mat::Leather, cover);
                g.boxy(v3(x0, y, 0.17 - d), v3(x0 + 0.003, y + h, 0.17));
                g.boxy(v3(x1 - 0.003, y, 0.17 - d), v3(x1, y + h, 0.17));
                g.boxy(v3(x0, y, 0.17), v3(x1, y + h, 0.176));
                g.mat(Mat::Paper, [0.86, 0.80, 0.66]);
                g.boxy(v3(x0 + 0.003, y + 0.004, 0.176 - d), v3(x1 - 0.003, y + h - 0.006, 0.17));
                g.mat(Mat::Gilt, props::BRASS);
                for k in if same { vec![0.16f32, 0.74, 0.80] } else { vec![0.2, 0.84] } {
                    g.boxy(v3(x0 + 0.002, y + h * k, 0.176), v3(x1 - 0.002, y + h * k + 0.0035, 0.1768));
                }
                q += t;
            }
        }
        g.mat(Mat::Paper, [0.90, 0.84, 0.68]);
        g.place(v3(0.36, 0.747, 0.06), Quat::from_rotation_y(-0.25), |g| {
            g.boxy(v3(-0.085, 0.0, -0.12), v3(0.085, 0.004, 0.12));
            g.mat(Mat::Ash, [0.14, 0.11, 0.10]);
            for k in 0..8 {
                let (z, l) = (-0.095 + 0.024 * k as f32, [0.12f32, 0.09, 0.14, 0.11][k % 4]);
                g.quad(v3(-0.070, 0.0045, z + 0.003), v3(-0.070 + l, 0.0045, z + 0.003), v3(-0.070 + l, 0.0045, z - 0.003), v3(-0.070, 0.0045, z - 0.003));
            }
        });
    }));
    // A stub of candle, for whoever is meant to be putting them back.
    let mut top = 0.0;
    let stub = at.point(v3(0.42, 0.747, -0.13));
    b.solid("trolley candle", Support::Rests, |g| g.at(stub, |g| {
        g.mat(Mat::Gilt, props::BRASS);
        g.lathe(&[v2(0.0, 0.0), v2(0.055, 0.0), v2(0.062, 0.012), v2(0.024, 0.014), v2(0.022, 0.05), v2(0.0, 0.05)], 18);
        g.at(v3(0.0, 0.05, 0.0), |g| top = props::candle(g, 0.015, 0.13));
    }));
    w.wicks.push(WickDef { part: None, id: "trolley-candle".into(), area: 0, pos: stub + Vec3::Y * (0.05 + top + 0.012), body: None, fuel: Fuel::Candle, lit: true, shadow: true, mesh: None });
    b.interact(Interact::new("returns", "Read the list", Verb::Read("returns"), at.point(v3(0.30, 0.80, 0.06)), 0.34, 2.6));
}

/// On a desk in one of the alcoves: a book of a different kind.
pub fn slip(b: &mut AreaBuilder, at: Vec3) {
    b.solid("green slip", Support::Rests, |g| g.place(at, Quat::from_rotation_y(0.35), |g| {
        g.mat(Mat::Marble, [0.20, 0.52, 0.36]);
        g.bevel(v3(-0.026, 0.0, -0.085), v3(0.026, 0.014, 0.085), 0.005);
        g.mat(Mat::Gilt, props::BRASS);
        g.boxy(v3(-0.0265, 0.003, 0.055), v3(0.0265, 0.0146, 0.060));
        g.mat(Mat::Cloth, [0.62, 0.10, 0.08]);
        g.bar(v3(0.0, 0.008, 0.083), v3(0.012, 0.004, 0.125), 0.0035, 0.0035, 6);
        g.bar(v3(0.012, 0.005, 0.122), v3(0.022, 0.006, 0.175), 0.005, 0.011, 7);
    }));
    b.interact(Interact::new("slip", "Look at the slip", Verb::Listen(&[
        "A slip of green stone with the library's stamp on it, and no writing at all. One end has been polished by a great many foreheads.",
        "You try it. \"Nineteen days late,\" it says, somewhere behind your eyes. \"Fourpence.\"",
    ]), at + Vec3::Y * 0.02, 0.16, 2.3));
}

/// At the quiet end of the gallery: a jar of wine, and who it is for.
pub fn wine(w: &mut World, b: &mut AreaBuilder, at: Vec3) {
    b.solid("a jar of wine", Support::Rests, |g| g.at(at, |g| {
        let green: Tint = [0.15, 0.27, 0.17];
        g.mat(Mat::Marble, green);
        g.lathe(&[v2(0.0, 0.0), v2(0.062, 0.0), v2(0.088, 0.045), v2(0.098, 0.105), v2(0.082, 0.165), v2(0.046, 0.200), v2(0.040, 0.222), v2(0.050, 0.236), v2(0.038, 0.236), v2(0.032, 0.215), v2(0.0, 0.205)], 32);
        g.mat(Mat::Cloth, [0.55, 0.10, 0.07]);
        g.lathe(&[v2(0.0415, 0.204), v2(0.0465, 0.207), v2(0.0465, 0.214), v2(0.0405, 0.217)], 24);
        // A label, hung on the same string.
        g.place(v3(0.0, 0.118, 0.0985), Quat::from_rotation_x(-0.10), |g| {
            g.mat(Mat::Paper, [0.90, 0.84, 0.68]);
            g.boxy(v3(-0.028, -0.032, 0.0), v3(0.028, 0.040, 0.0016));
            g.mat(Mat::Ash, [0.14, 0.11, 0.10]);
            for k in 0..4 {
                let y = 0.024 - 0.013 * k as f32;
                g.quad(v3(-0.019, y - 0.0016, 0.002), v3([0.018, 0.010, 0.016, 0.004][k], y - 0.0016, 0.002), v3([0.018, 0.010, 0.016, 0.004][k], y + 0.0016, 0.002), v3(-0.019, y + 0.0016, 0.002));
            }
        });
    }));
    let cup = at + v3(0.21, 0.0, 0.07);
    b.solid("a cup with somebody in it", Support::Rests, |g| g.at(cup, |g| {
        g.mat(Mat::Plaster, [0.84, 0.86, 0.84]);
        g.lathe(&[v2(0.0, 0.0), v2(0.026, 0.0), v2(0.028, 0.006), v2(0.046, 0.022), v2(0.054, 0.046), v2(0.051, 0.046), v2(0.043, 0.025), v2(0.0, 0.012)], 28);
        g.mat(Mat::Marble, [0.42, 0.44, 0.16]);
        g.lathe(&[v2(0.0455, 0.0290), v2(0.0, 0.0290)], 24);
        // Curled up on its side, with its chin on the edge.
        for k in 0..8 {
            let a = 0.6 + 0.62 * k as f32;
            let r = [0.0105f32, 0.0125, 0.0135, 0.0140, 0.0135, 0.0125, 0.0110, 0.0085][k];
            g.mat(Mat::Wax, [0.93, 0.90, 0.84]);
            ball(g, v3(a.cos() * 0.024, 0.0325, a.sin() * 0.024), v3(r, r * 0.92, r), 14);
        }
        g.mat(Mat::Wax, [0.30, 0.20, 0.12]);
        ball(g, v3(0.6f32.cos() * 0.031, 0.036, 0.6f32.sin() * 0.031 - 0.004), Vec3::splat(0.0036), 8);
    }));
    let mut top = 0.0;
    let stub = at + v3(0.40, 0.0, -0.05);
    b.solid("candle by the wine", Support::Rests, |g| g.at(stub, |g| {
        g.mat(Mat::Gilt, props::BRASS);
        g.lathe(&[v2(0.0, 0.0), v2(0.055, 0.0), v2(0.062, 0.012), v2(0.024, 0.014), v2(0.022, 0.05), v2(0.0, 0.05)], 18);
        g.at(v3(0.0, 0.05, 0.0), |g| top = props::candle(g, 0.015, 0.09));
    }));
    w.wicks.push(WickDef { part: None, id: "wine-candle".into(), area: 0, pos: stub + Vec3::Y * (0.05 + top + 0.012), body: None, fuel: Fuel::Candle, lit: true, shadow: false, mesh: None });
    b.interact(Interact::new("wine", "Look at the jar", Verb::Listen(&[
        "Green bamboo wine, a good year, and most of it gone. The label says NOT FOR DRINKING. FOR FOLLOWING.",
        "There is a fat white grub in the cup, the colour of a pearl, and extremely drunk.",
        "Somebody has poured a little on the floor and got down on hands and knees to see which crack it went for. You can still see the knees.",
    ]), at + v3(0.10, 0.10, 0.04), 0.24, 2.6));
}

/// Across from the readers' board: what people here will give one another, and for what.
/// `wall` is the middle of the board, facing the room.
pub fn exchanges(b: &mut AreaBuilder, wall: Iso) {
    let mut r = Rng::new(61);
    b.solid("exchange board", Support::Fixed, |g| g.place(wall.p, wall.q, |g| {
        g.mat(Mat::Panel, shade(OAK, 0.75));
        g.bevel(v3(-0.50, -0.40, -0.03), v3(0.50, 0.46, 0.030), 0.012);
        g.mat(Mat::Paper, [0.88, 0.82, 0.68]);
        g.boxy(v3(-0.30, 0.325, 0.0), v3(0.30, 0.43, 0.034));
        g.mat(Mat::Cloth, [0.17, 0.20, 0.13]);
        g.boxy(v3(-0.46, -0.36, 0.0), v3(0.46, 0.30, 0.034));
        for (k, (x, y, w, h)) in [(-0.29f32, 0.14f32, 0.12f32, 0.10f32), (0.02, 0.16, 0.13, 0.085), (0.31, 0.12, 0.11, 0.12), (-0.24, -0.17, 0.14, 0.12), (0.14, -0.15, 0.15, 0.13)].into_iter().enumerate() {
            g.place(v3(x, y, 0.034 + 0.0006 * k as f32), Quat::from_rotation_z(r.s() * 0.09), |g| {
                g.mat(Mat::Paper, shade([[0.90, 0.84, 0.68], [0.84, 0.78, 0.60], [0.88, 0.85, 0.76]][k % 3], r.range(0.94, 1.04)));
                g.boxy(v3(-w, -h, 0.0), v3(w, h, 0.0025));
                g.mat(Mat::Ash, [0.13, 0.11, 0.12]);
                for i in 0..((h * 2.0 - 0.05) / 0.026) as usize {
                    let (y, l) = (h - 0.045 - 0.026 * i as f32, r.range(0.9, 1.65) * w);
                    g.quad(v3(-w * 0.8, y - 0.0028, 0.003), v3(l - w * 0.8, y - 0.0028, 0.003), v3(l - w * 0.8, y + 0.0028, 0.003), v3(-w * 0.8, y + 0.0028, 0.003));
                }
                g.mat(Mat::Gilt, props::BRASS);
                ball(g, v3(0.0, h - 0.014, 0.005), Vec3::splat(0.007), 9);
            });
        }
    }));
    b.a.signs.push(Sign { text: "EXCHANGES", pose: Iso::new(wall.point(v3(0.0, 0.3775, 0.0350)), wall.q), w: 0.56, h: 0.09, size: 0.064, ink: [0.12, 0.09, 0.08], ..Default::default() });
    b.interact(Interact::new("exchanges", "Read the board", Verb::Read("exchanges"), wall.point(v3(0.0, 0.0, 0.06)), 0.48, 2.8));
}

/// In the laboratory: a three-legged pot, what came out of it, the pocket book
/// of somebody getting on in the world, and what they left on the warm pipe.
pub fn pot(b: &mut AreaBuilder, at: Vec3) {
    b.solid("three-legged pot", Support::Rests, |g| g.place(at, Quat::from_rotation_y(0.5), |g| {
        let green: Tint = [0.40, 0.44, 0.34];
        g.mat(Mat::Bronze, green);
        g.lathe(&[v2(0.0, 0.30), v2(0.16, 0.315), v2(0.27, 0.39), v2(0.315, 0.50), v2(0.300, 0.60), v2(0.270, 0.655), v2(0.300, 0.680), v2(0.305, 0.705), v2(0.262, 0.705), v2(0.262, 0.64), v2(0.28, 0.50), v2(0.0, 0.36)], 36);
        for (y, r) in [(0.505f32, 0.314f32), (0.585, 0.304)] {
            g.mat(Mat::Bronze, shade(green, 1.25));
            g.lathe(&[v2(r, y - 0.010), v2(r + 0.010, y - 0.006), v2(r + 0.010, y + 0.006), v2(r - 0.002, y + 0.010)], 36);
        }
        for k in 0..3 {
            g.turn(TAU * k as f32 / 3.0, |g| {
                g.mat(Mat::Bronze, shade(green, 0.92));
                let p = [v3(0.0, 0.42, 0.235), v3(0.0, 0.31, 0.265), v3(0.0, 0.17, 0.255), v3(0.0, 0.05, 0.275), v3(0.0, 0.0, 0.300)];
                g.sweep(&ngon(10, 0.038, 0.0), &p, Vec3::X, false, true);
                g.at(v3(0.0, 0.012, 0.298), |g| g.with(Affine3A::from_scale(v3(0.055, 0.020, 0.062)), |g| figures::ball(g, 12)));
            });
        }
        g.mat(Mat::Bronze, green);
        for s in [-1.0f32, 1.0] {
            let p: Vec<Vec3> = (0..=10).map(|i| { let a = PI * i as f32 / 10.0; v3(s * 0.284, 0.700 + 0.105 * a.sin(), 0.075 * a.cos()) }).collect();
            g.sweep(&[v2(-0.014, -0.016), v2(0.014, -0.016), v2(0.014, 0.016), v2(-0.014, 0.016)], &p, Vec3::X, false, true);
        }
        // The lid, not quite home.
        g.place(v3(0.02, 0.712, 0.03), Quat::from_rotation_x(0.05), |g| {
            g.mat(Mat::Bronze, shade(green, 1.1));
            g.lathe(&[v2(0.0, -0.004), v2(0.262, -0.004), v2(0.268, 0.010), v2(0.225, 0.040), v2(0.13, 0.070), v2(0.045, 0.080), v2(0.028, 0.100), v2(0.045, 0.125), v2(0.030, 0.150), v2(0.0, 0.156)], 32);
        });
    }));
    // A stool beside it with a dish and a small book on it.
    let seat = at + v3(0.72, 0.0, -0.10);
    b.solid("stool", Support::Rests, |g| g.place(seat, Quat::from_rotation_y(0.3), |g| {
        g.mat(Mat::Panel, shade(OAK, 0.9));
        g.lathe(&[v2(0.0, 0.50), v2(0.205, 0.50), v2(0.215, 0.512), v2(0.210, 0.535), v2(0.0, 0.538)], 30);
        for k in 0..3 {
            let a = TAU * k as f32 / 3.0;
            g.bar(v3(a.cos() * 0.19, 0.0, a.sin() * 0.19), v3(a.cos() * 0.12, 0.505, a.sin() * 0.12), 0.017, 0.022, 9);
        }
    }));
    let dish = seat + v3(0.095, 0.538, 0.06);
    b.solid("a dish of pills", Support::Rests, |g| g.at(dish, |g| {
        g.mat(Mat::Plaster, [0.84, 0.86, 0.84]);
        g.lathe(&[v2(0.0, 0.0), v2(0.055, 0.0), v2(0.072, 0.014), v2(0.070, 0.017), v2(0.054, 0.006), v2(0.0, 0.006)], 26);
        g.mat(Mat::Wax, [0.055, 0.045, 0.045]);
        for k in 0..7 {
            let (x, z) = ((k % 3) as f32 - 1.0, (k / 3) as f32 - 1.0);
            ball(g, v3(x * 0.026, 0.0145, z * 0.026), Vec3::splat(0.0088), 10);
        }
    }));
    let book = seat + v3(-0.07, 0.538, -0.03);
    b.solid("pocket book", Support::Rests, |g| g.at(book, |g| g.turn(0.55, |g| props::open_book(g, 0.215, [0.22, 0.07, 0.07], 9))));
    b.interact(Interact::new("pills", "Look at the pills", Verb::Listen(&[
        "Seven black pills in a dish, laid out in rows for nine. The ticket says ONE, AND THEN NOTHING FOR A YEAR.",
        "They smell of thunderstorms and liquorice.",
    ]), dish + Vec3::Y * 0.02, 0.105, 2.4));
    b.interact(Interact::new("reckoning", "Read the pocket book", Verb::Read("reckoning"), book + v3(0.0, 0.02, 0.0), 0.125, 2.4));
}

/// Six yards of it, over the pipe at `at`, running along z.
pub fn cast_skin(b: &mut AreaBuilder, at: Vec3) {
    let (near, far) = (3.55f32, 2.35f32);
    b.solid("cast skin", Support::Hangs, |g| g.at(at, |g| {
        // Up one side of the pipe and down the other, a ring every few inches.
        let bend = 0.105;
        let whole = near + far;
        let mut path: Vec<(Vec3, f32)> = vec![];
        for i in 0..=62 {
            let t = i as f32 / 62.0;
            path.push((v3(bend + 0.05 * (t * 9.0).sin() * (1.0 - t), -near * (1.0 - t), 0.09 * (t * 5.0).sin() * (1.0 - t)), t * near));
        }
        for i in 1..8 {
            let a = PI * i as f32 / 8.0;
            path.push((v3(bend * a.cos(), bend * 0.45 * a.sin(), 0.0), near));
        }
        for i in 0..=41 {
            let t = i as f32 / 41.0;
            path.push((v3(-bend, -far * t, 0.12 * (t * 4.0).sin() * t), near + far * t));
        }
        let n = path.len() - 1;
        let seg = 16;
        let ring = |v: usize| -> Vec<(Vec3, Vec3)> {
            let (p, d) = path[v];
            let along = (path[(v + 1).min(n)].0 - path[v.max(1) - 1].0).normalize_or(Vec3::Y);
            let out = Vec3::Z.cross(along).normalize_or(Vec3::X);
            // A blunt head, a neck, the thick of it, and a long tail.
            let head = 0.115 * (1.0 - ((d - 0.17) / 0.175).powi(2)).max(0.0).sqrt();
            let body = 0.080 + 0.075 * ((d - 0.30) / 1.1).clamp(0.0, 1.0);
            let tail = (1.0 - (d / whole).powi(3)).max(0.0).sqrt();
            let w = if d < 0.30 { head.max(0.079 * ((d - 0.16) / 0.10).clamp(0.0, 1.0)) } else { body * tail }.max(0.004);
            // Puckered between the ribs.
            let w = w * (1.0 + 0.05 * (v % 2) as f32);
            (0..seg).map(|u| {
                let (s, c) = (TAU * u as f32 / seg as f32).sin_cos();
                (p + Vec3::Z * c * w + out * s * w.min(0.14) * 0.42, (Vec3::Z * c * 0.42 + out * s).normalize())
            }).collect()
        };
        for v in 0..n {
            let (a, c) = (ring(v), ring(v + 1));
            for u in 0..seg {
                let k = (u + 1) % seg;
                // Dark saddles down the back, which hangs outwards.
                let across = (u as f32 + 0.5) - seg as f32 * 0.75;
                let down = ((v % 9) as f32 - 4.0).abs();
                let saddle = across.abs() * 1.1 + down < 4.2;
                let t = if saddle { [0.40, 0.33, 0.20] } else { [0.80, 0.75, 0.58] };
                g.mat(Mat::Paper, shade(t, if (u + v) % 2 == 0 { 1.0 } else { 0.80 }));
                g.quad(a[k].0, a[u].0, c[u].0, c[k].0);
            }
        }
    }));
    b.interact(Interact::new("skin", "Look at it", Verb::Listen(&["A cast skin, six yards of it, hung over the warm pipe to dry. Somebody has sewn a name tape into the neck."]), at + v3(0.32, 0.45 - near, 0.0), 0.34, 2.7));
}

/// In the chamber: one of a pair of blind arches, bricked up from behind.
/// `wall` stands on the floor at the foot of the wall, facing the room.
pub fn seclusion(b: &mut AreaBuilder, wall: Iso, o: Hole) {
    let slot = 1.62f32;
    let half = move |y: f32| -> f32 {
        // As wide as the arch is at this height, a little inside its moulding.
        let h = o.w * 0.5;
        let k = ((y - o.spring) / (o.top() - o.spring)).clamp(0.0, 1.0);
        let r = h * (o.rise * o.rise + 1.0) * 0.5;
        ((r * r - (k * h * o.rise).powi(2)).max(0.0).sqrt() - (r - h)).max(0.0) - 0.004
    };
    b.solid("bricked-up arch", Support::Fixed, |g| g.place(wall.p, wall.q, |g| {
        let mut r = Rng::new(300);
        let (h, l) = (0.082f32, 0.235f32);
        // Mortar behind, then bricks, laid by somebody working from the far side.
        g.mat(Mat::Plaster, [0.55, 0.52, 0.47]);
        let mut y = o.sill;
        let mut row = 0;
        while y + h < o.top() - 0.06 {
            let w = half(y + h);
            g.boxy(v3(o.x - w - 0.004, y, -0.02), v3(o.x + w + 0.004, y + h, 0.016));
            y += h;
        }
        y = o.sill;
        while y + h < o.top() - 0.06 {
            let w = half(y + h);
            let mut x = -w - if row % 2 == 0 { 0.0 } else { l * 0.5 };
            while x < w {
                let (a, c) = (x.max(-w), (x + l - 0.011).min(w));
                let gap = (slot - (y + h * 0.5)).abs() < h * 0.5 && a < 0.16 && c > -0.16;
                if c - a > 0.03 && !gap {
                    g.mat(Mat::Carved, shade([0.62, 0.30, 0.22], r.range(0.74, 1.12)));
                    g.bevel(v3(o.x + a, y + 0.005, -0.01), v3(o.x + c, y + h - 0.006, 0.034 + r.f() * 0.007), 0.004);
                }
                x += l;
            }
            y += h;
            row += 1;
        }
        g.mat(Mat::Wax, [0.01, 0.01, 0.012]);
        g.boxy(v3(o.x - 0.15, slot - 0.036, 0.0), v3(o.x + 0.15, slot + 0.036, 0.018));
        g.mat(Mat::Paper, [0.92, 0.88, 0.76]);
        g.boxy(v3(o.x - 0.155, slot - 0.215, 0.030), v3(o.x + 0.155, slot - 0.030, 0.0455));
    }));
    let card = Iso::new(wall.point(v3(o.x, slot - 0.122, 0.0465)), wall.q);
    b.a.signs.push(Sign { text: "IN SECLUSION\nBACK IN 300 YEARS", pose: card, w: 0.27, h: 0.13, size: 0.030, ink: [0.12, 0.09, 0.08], ..Default::default() });
    b.solid("milk bottles", Support::Rests, |g| g.place(wall.p, wall.q, |g| {
        for (x, z) in [(0.30f32, 0.080f32), (0.40, 0.080), (0.505, 0.080), (0.70, 0.080)] {
            g.at(v3(o.x + x - 0.62, 0.62, z), |g| {
                g.mat(Mat::Marble, [0.62, 0.70, 0.68]);
                g.lathe(&[v2(0.0, 0.0), v2(0.036, 0.0), v2(0.039, 0.008), v2(0.039, 0.135), v2(0.020, 0.182), v2(0.019, 0.208), v2(0.024, 0.212), v2(0.024, 0.226), v2(0.0, 0.226)], 18);
            });
        }
    }));
    b.interact(Interact::new("seclusion", "Knock", Verb::Listen(&[
        "Bricked up, very neatly, from the inside. There are four milk bottles on the ledge, empty and washed.",
        "You knock.",
        "\"Two hundred and eighty-one,\" says somebody, not cross about it.",
    ]), wall.point(v3(o.x, slot - 0.20, 0.10)), 0.42, 2.7));
}

/// On the landing: a sword left against the balustrade by somebody who came by
/// a different way. It is a thing that rings, and things that ring will answer
/// a voice. `foot` is where its point rests, `rail` the edge it leans on, and
/// it lies down in the air with its point towards the rail.
pub fn sword(w: &mut World, b: &mut AreaBuilder, area: usize, foot: Vec3, rail: Vec3) {
    const LONG: f32 = 1.42;
    let out = ((rail - foot) * v3(1.0, 0.0, 1.0)).normalize();
    let side = Vec3::Y.cross(out);
    let lean = (rail - foot).normalize();
    let tilt = (lean.dot(out)).atan2(lean.y);
    // In the plane it swings in, x is outwards and y is up.
    let turn = tilt + FRAC_PI_2;
    let to = v2(-0.10, 0.33);
    let cot = 1.0 / (turn * 0.5).tan();
    let p = (to + v2(-to.y, to.x) * cot) * 0.5;
    let pin = foot + out * p.x + Vec3::Y * p.y;
    // Local y runs from the point to the pommel, z through the flat of it.
    let mut g = Geo::default();
    let q = Quat::from_mat3(&glam::Mat3::from_cols(side, lean, side.cross(lean)));
    g.place(foot - pin, q, |g| {
        g.mat(Mat::Gilt, [0.74, 0.78, 0.84]);
        let (hw, t) = (0.052f32, 0.009f32);
        // Point, then blade, each a flat lozenge.
        let ring = |y: f32, k: f32| [v3(hw * k, y, 0.0), v3(hw * 0.35 * k, y, t * k.max(0.4)), v3(-hw * 0.35 * k, y, t * k.max(0.4)), v3(-hw * k, y, 0.0), v3(-hw * 0.35 * k, y, -t * k.max(0.4)), v3(hw * 0.35 * k, y, -t * k.max(0.4))];
        let rows = [ring(0.012, 0.0), ring(0.16, 1.0), ring(1.10, 1.12)];
        for r in rows.windows(2) {
            for i in 0..6 {
                let j = (i + 1) % 6;
                g.quad(r[0][j], r[0][i], r[1][i], r[1][j]);
            }
        }
        // Where somebody stands.
        g.mat(Mat::Earth, [0.34, 0.26, 0.19]);
        for (y, k) in [(0.36f32, 1.0f32), (0.80, -1.0)] {
            g.place(v3(0.0, y, -t - 0.0010), Quat::from_rotation_z(0.10 * k), |g| g.quad(v3(-0.016, -0.115, 0.0), v3(-0.016, 0.115, 0.0), v3(0.016, 0.115, 0.0), v3(0.016, -0.115, 0.0)));
        }
        g.mat(Mat::Gilt, props::BRASS);
        g.bevel(v3(-0.115, 1.085, -0.022), v3(0.115, 1.125, 0.022), 0.008);
        g.mat(Mat::Leather, [0.10, 0.09, 0.12]);
        g.bar(v3(0.0, 1.12, 0.0), v3(0.0, 1.36, 0.0), 0.017, 0.015, 12);
        g.mat(Mat::Gilt, props::BRASS);
        ball(g, v3(0.0, 1.385, 0.0), v3(0.028, 0.034, 0.024), 14);
        g.mat(Mat::Cloth, [0.62, 0.10, 0.08]);
        g.bar(v3(0.0, LONG - 0.012, 0.0), v3(0.02, LONG - 0.10, 0.028), 0.0045, 0.0045, 6);
        g.bar(v3(0.02, LONG - 0.10, 0.028), v3(0.028, LONG - 0.24, 0.036), 0.007, 0.017, 8);
    });
    w.meshes.push(g.mesh);
    w.parts.push(Part { on: None, id: "sword", area, pose: Iso::new(pin, Quat::IDENTITY), mesh: w.meshes.len() - 1, hull: None, solid: true, motion: Motion::Turn { axis: side, angle: -turn }, by: Drive::Flag("sword"), speed: 0.55, noise: Noise::None, plumb: false, flies: false });
    let mid = foot + lean * 0.62;
    w.tuned.push(Tuned { id: "sword", area, pos: foot + Vec3::Y * 0.7, note: 523.25, flag: "sword", toggles: false, when: "", deaf: "", within: 2.6, faint: "", astride: None });
    b.interact(Interact::new("sword-leaning", "Look at the sword", Verb::Listen(&[
        "A sword, left leaning on the rail. The flat of it is scuffed in two places, about a stride apart, and there is mud in the scuffs.",
        "You give the blade a flick. It rings for longer than it should, as if it were waiting for you to go on.",
    ]), mid, 0.36, 2.5).until("sword"));
    b.interact(Interact::new("sword-lying", "Look at the sword", Verb::Listen(&[
        "It is lying on the air, at about the height of a step. It dips when you lean on it, and comes up again.",
        "It wants to be told where. You can't think of anywhere.",
    ]), foot + out * (to.x - 0.62) + Vec3::Y * (to.y + 0.02), 0.42, 2.5).after("sword"));
}

