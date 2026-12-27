//! Bells, by Tobiah Crane, and what was put over one of them.

use super::super::figures::ball;
use super::super::gothic::{shade, Tint};
use super::town::*;
use crate::geo::*;
use crate::rng::{noise3, smooth, Rng};
use glam::{Affine3A, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

pub const METAL: Tint = [0.52, 0.38, 0.17];

/// A bell, mouth down, `r` wide at the lip, its crown at the origin. It hangs
/// `1.52 r` below it. The clapper is part of it.
pub fn bell(g: &mut Geo, r: f32, metal: Tint) {
    let h = 1.52 * r;
    let out = [(1.0f32, 0.0f32), (0.985, 0.035), (0.90, 0.13), (0.80, 0.26), (0.725, 0.42), (0.675, 0.60), (0.645, 0.77), (0.60, 0.875), (0.50, 0.945), (0.34, 0.985), (0.0, 1.0)];
    let inn = [(0.0f32, 0.93f32), (0.44, 0.90), (0.54, 0.83), (0.585, 0.70), (0.62, 0.50), (0.68, 0.32), (0.76, 0.18), (0.87, 0.06), (0.95, 0.0)];
    let first = g.mesh.verts.len();
    g.at(v3(0.0, -h, 0.0), |g| {
        g.mat(Mat::Gilt, metal);
        let curve = |p: &[(f32, f32)], up: bool| -> Vec<Vec2> {
            let mut v = vec![];
            for w in 0..p.len() - 1 {
                for k in 0..4 {
                    let t = k as f32 / 4.0;
                    let at = |i: i32| p[(w as i32 + i).clamp(0, p.len() as i32 - 1) as usize];
                    let (a, b, c, d) = (at(-1), at(0), at(1), at(2));
                    let f = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
                    v.push(v2((f(a.0, b.0, c.0, d.0)).max(0.0) * r, f(a.1, b.1, c.1, d.1) * h));
                }
            }
            v.push(v2(p[p.len() - 1].0 * r, p[p.len() - 1].1 * h));
            let _ = up;
            v
        };
        g.lathe(&curve(&out, true), 44);
        g.lathe(&curve(&inn, false), 44);
        g.lathe(&[v2(0.95 * r, 0.0), v2(1.0 * r, 0.0)], 44);
        // Raised lines, and a band of small leaves between two of them.
        for (y, q, w) in [(0.115f32, 0.915f32, 0.018f32), (0.145, 0.890, 0.010), (0.69, 0.662, 0.011), (0.83, 0.628, 0.014), (0.855, 0.615, 0.009)] {
            g.at(v3(0.0, y * h, 0.0), |g| {
                let ring: Vec<Vec3> = (0..44).map(|i| { let a = TAU * i as f32 / 44.0; v3(a.cos() * q * r, 0.0, a.sin() * q * r) }).collect();
                g.sweep(&ngon(6, w * r, 0.0), &ring, Vec3::Y, true, false);
            });
        }
        for i in 0..22 {
            let a = TAU * i as f32 / 22.0;
            let q = 0.652 * r;
            g.place(v3(a.sin() * q, 0.758 * h, a.cos() * q), glam::Quat::from_rotation_y(a), |g| g.with(Affine3A::from_scale(v3(0.030 * r, 0.055 * r, 0.012 * r)), |g| ball(g, 7)));
        }
        // Crown: six loops.
        for i in 0..6 {
            let a = PI * i as f32 / 3.0;
            let d = v3(a.cos(), 0.0, a.sin());
            let loop_: Vec<Vec3> = (0..=8).map(|k| { let t = PI * k as f32 / 8.0; d * r * (0.06 + 0.17 * (1.0 - t.cos()) * 0.5) + Vec3::Y * (h * 0.985 + 0.20 * r * t.sin()) }).collect();
            g.sweep(&ngon(6, 0.035 * r, 0.0), &loop_, d.cross(Vec3::Y), false, true);
        }
        g.lathe(&[v2(0.07 * r, h * 0.98), v2(0.07 * r, h * 0.98 + 0.24 * r), v2(0.0, h * 0.98 + 0.24 * r)], 10);
        g.mat(Mat::Iron, IRON);
        g.bar(v3(0.0, 0.92 * h, 0.0), v3(0.06 * r, 0.10 * h, 0.0), 0.035 * r, 0.05 * r, 8);
        g.at(v3(0.065 * r, 0.075 * h, 0.0), |g| g.with(Affine3A::from_scale(Vec3::splat(0.135 * r)), |g| ball(g, 12)));
    });
    // Green where water stood on it.
    for v in &mut g.mesh.verts[first..] {
        if v.mat == Mat::Gilt as u32 {
            let p = v.p();
            let k = (smooth(0.42, 0.72, noise3(p * v3(5.0, 1.6, 5.0) / r + 3.0)) * 0.75).clamp(0.0, 1.0);
            for c in 0..3 {
                v.color[c] = ((metal[c] * (1.0 - k) + [0.14, 0.27, 0.22][c] * k) * 255.0) as u8;
            }
        }
    }
}

/// The beam a bell swings from, its middle at the origin, along x.
pub fn stock(g: &mut Geo, half: f32, thick: f32) {
    g.mat(Mat::Wood, TIMBER);
    g.bevel(v3(-half, -thick * 0.2, -thick * 0.5), v3(half, thick * 1.2, thick * 0.5), thick * 0.12);
    g.mat(Mat::Iron, IRON);
    for s in [-1.0f32, 1.0] {
        g.bar(v3(s * half, thick * 0.3, 0.0), v3(s * (half + 0.14), thick * 0.3, 0.0), 0.028, 0.028, 10);
        g.boxy(v3(s * half * 0.35 - 0.025, -thick * 0.25, -thick * 0.55), v3(s * half * 0.35 + 0.025, thick * 1.26, thick * 0.55));
    }
}

/// A net gathered at the top, over something `r` wide and `h` deep, hanging
/// from the origin: knotted twine, corks, and what was still in it.
pub fn net(g: &mut Geo, r: f32, h: f32, seed: u64) {
    let mut rng = Rng::new(seed);
    let (nu, nv) = (30usize, 17usize);
    let at = |i: f32, j: f32| {
        let (a, t) = (TAU * i / nu as f32, j / nv as f32);
        let wide = 0.10 + (r - 0.10) * smooth(0.0, 0.34, t).powf(0.8) + 0.10 * t;
        let q = wide * (1.0 + 0.055 * (a * 3.0 + t * 5.0).sin() + 0.04 * (a * 7.0 - t * 9.0).sin());
        let sag = 0.05 * h * (a * 2.0 + 1.0).sin() * t * t;
        v3(q * a.cos(), -h * 1.10 * t + sag, q * a.sin())
    };
    g.mat(Mat::Bark, [0.36, 0.31, 0.22]);
    for j in 0..nv {
        for i in 0..nu {
            // Diamonds: each knot joins the two below it.
            let shift = |j: usize| (j % 2) as f32 * 0.5;
            let a = at(i as f32 + shift(j), j as f32);
            for d in [-0.5f32, 0.5] {
                let b = at(i as f32 + shift(j) + d, j as f32 + 1.0);
                let m = a.lerp(b, 0.5) - Vec3::Y * 0.012;
                g.sweep(&ngon(3, 0.0068, 0.0), &[a, m, b], v3(0.3, 1.0, 0.2).normalize(), false, false);
            }
        }
    }
    let head: Vec<Vec3> = (0..nu * 2).map(|i| at(i as f32 * 0.5, nv as f32) + Vec3::Y * 0.010).collect();
    g.sweep(&ngon(5, 0.013, 0.0), &head, Vec3::Y, true, false);
    for i in 0..10 {
        let p = at(i as f32 * 3.0 + 0.4, nv as f32);
        g.mat(Mat::Bark, [0.52, 0.38, 0.22]);
        g.at(p, |g| g.with(Affine3A::from_scale(v3(0.062, 0.045, 0.062)), |g| ball(g, 8)));
    }
    g.mat(Mat::Bark, [0.30, 0.25, 0.17]);
    for k in 0..4 {
        let ring: Vec<Vec3> = (0..12).map(|i| { let a = TAU * i as f32 / 12.0; v3(0.105 * a.cos(), -0.04 - 0.030 * k as f32, 0.105 * a.sin()) }).collect();
        g.sweep(&ngon(5, 0.018, 0.0), &ring, Vec3::Y, true, false);
    }
    // Weed that came up with it.
    for _ in 0..26 {
        let (i, j) = (rng.f() * nu as f32, rng.range(3.0, nv as f32));
        let p = at(i, j) * v3(1.03, 1.0, 1.03);
        let l = rng.range(0.10, 0.42);
        g.mat(Mat::Leather, shade(WEED, rng.range(0.8, 1.7)));
        let side = v3(-p.z, 0.0, p.x).normalize_or(Vec3::X) * rng.range(0.015, 0.035);
        for s in [-1.0f32, 1.0] {
            let out = v3(p.x, 0.0, p.z).normalize_or(Vec3::Z) * s;
            g.sheet(1, 3, |u, v| {
                let t = v as f32 / 3.0;
                (p - Vec3::Y * l * t + side * (u as f32 * 2.0 - 1.0) * (1.0 - 0.7 * t) + out * 0.002, out, v2(u as f32 * 0.1, t))
            });
        }
    }
}
