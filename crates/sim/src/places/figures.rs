//! People, statues, trees and stones: anything a box would spoil.

use super::props::BRASS;
use crate::geo::*;
use crate::rng::{fbm3, noise3, smooth, Rng};
use crate::sdf::*;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Cloth hanging in `n` rounded folds with sharp valleys between them, as a
/// carver cuts it. 0 in the valleys, 1 on the crowns. `a` goes once round.
fn pleats(a: f32, y: f32, n: f32, seed: f32) -> f32 {
    let w = a + 0.20 * (a * 2.0 + seed).sin() + 0.09 * (a * 5.0 + seed * 2.3 + y * 0.5).sin();
    let t = w * n / TAU + 0.16 * (y * 0.9 + seed).sin();
    let c = 2.0 * (t - t.floor()) - 1.0;
    // No two folds are equally deep.
    let deep = 0.62 + 0.38 * (t.floor().rem_euclid(n) * 2.4 + seed).sin();
    (1.0 - 0.97 * c * c).sqrt() * deep
}

/// A standing hooded figure ten units tall, feet at the origin, facing +z.
/// Hands meet in front at about half its height. Built once, used at any size.
pub fn hooded(cell: f32) -> Mesh {
    hooded_part(cell, -1.0, 11.0)
}

/// The part of it between two heights, broken off roughly at each.
pub fn hooded_part(cell: f32, y0: f32, y1: f32) -> Mesh {
    let tip = Quat::from_rotation_x(0.16).inverse();
    let hollow = move |p: Vec3| {
        let q = tip * (p - v3(0.0, 8.45, 0.05));
        // Tall, narrow, and pointed at the top like a window.
        let w = 0.56 * smooth(1.25, 0.1, q.y) + 0.02;
        ellipsoid(q, v3(0.0, -0.05, 1.05), v3(w.max(0.05), 1.12, 1.02))
    };
    let f = move |p: Vec3| {
        let a = p.x.atan2(p.z);
        let low = smooth(7.0, 0.2, p.y);
        let folds = pleats(a, p.y * 0.5, 15.0, 1.7) * (0.05 + 0.27 * low) + pleats(a, p.y * 0.7, 31.0, 4.1) * 0.07 * smooth(4.5, 0.0, p.y) - 0.10 * low;
        let mut d = robe(p, 0.0, 7.6, v2(2.05, 1.75), v2(1.20, 0.80)) - folds;
        // A bordered hem.
        d -= 0.045 * smooth(0.06, 0.0, (p.y - 0.42).abs() - 0.20);
        // A stole down the front, with a tassel at each end.
        for s in [-1.0f32, 1.0] {
            let front = robe(p, 0.0, 7.6, v2(2.05, 1.75), v2(1.20, 0.80)) - 0.235 * (0.45 + 0.55 * low);
            let edge = (p.x - s * 0.36).abs() - 0.225 + 0.02 * (p.y * 0.9).sin();
            let rib = 0.03 * smooth(0.03, 0.0, (edge + 0.07).abs() - 0.012);
            let cut = 0.03 * smooth(0.02, 0.0, ((p.y * 0.9).fract() - 0.5).abs() - 0.06) * smooth(-0.09, -0.14, edge);
            let strip = smax(smax(front - rib - cut, edge, 0.03), (1.05 - p.y).max(p.y - 5.0), 0.03).max(-p.z);
            let fringe = smax(front - 0.03 * (p.x * 62.0).sin(), edge, 0.02).max((0.72 - p.y).max(p.y - 1.06)).max(-p.z);
            d = d.min(strip).min(fringe);
        }
        // Sleeves, meeting in front and hanging open.
        for s in [-1.0f32, 1.0] {
            let (el, ha) = (v3(s * 1.52, 5.25, 0.55), v3(s * 0.34, 5.50, 1.82));
            let crease = -pleats(p.x * s * 1.6 + p.y * 1.1 + p.z * 0.6, p.y, 6.0, 2.0) * 0.10 + 0.05;
            let sleeve = limb(p, v3(s * 1.35, 6.4, 0.1), el, 0.55, 0.55).min(limb(p, el, ha, 0.55, 0.50));
            let hang = limb(p, v3(s * 0.88, 5.05, 1.25), v3(s * 1.02, 2.75, 1.22), 0.44, 0.10);
            d = smin(d, smin(sleeve, hang, 0.35) + crease, 0.16);
        }
        d = d.min(limb(p, v3(0.0, 4.95, 2.12), v3(0.0, 5.85, 2.12), 0.36, 0.33) + (p.y * 13.0).sin() * 0.035);
        // A mantle over the shoulders, its hem standing clear of the robe.
        let hem = 5.75 + 0.10 * (a * 5.0).cos();
        let fall = smooth(8.0, 6.0, p.y);
        let trim = 0.035 * smooth(0.04, 0.0, (p.y - hem - 0.22).abs() - 0.07);
        let cape = robe(p, hem, 8.15, v2(1.94, 1.38), v2(0.72, 0.62)) - (pleats(a, p.y, 19.0, 3.3) * 0.13 - 0.03) * fall - trim;
        d = smin(d, cape, 0.06);
        // Cowl and hood, drawn up to a point.
        d = smin(d, ellipsoid(p, v3(0.0, 7.72, 0.16), v3(1.12, 0.40, 1.02)), 0.22);
        let q = tip * (p - v3(0.0, 8.45, 0.05));
        let mut hood = limb(q, v3(0.0, -0.25, 0.05), v3(0.0, 0.62, 0.02), 1.00, 0.70);
        hood = smin(hood, limb(q, v3(0.0, 0.85, -0.05), v3(0.0, 1.95, -0.40), 0.50, 0.05), 0.55);
        hood += (q.y * 2.6 + q.z * 2.0).sin() * 0.025 - 0.045 * (0.5 + 0.5 * (q.y * 5.0 - q.z * 6.0 + (q.x * 2.0).sin()).sin()).powi(3);
        d = smin(d, hood, 0.18);
        d = smax(d, -hollow(p), 0.10);
        d += noise3(p * 3.1) * 0.018;
        let rough = fbm3(p * 1.3, 3) * 0.55;
        d.max(-p.y).max(y0 + rough - p.y).max(p.y - y1 - rough)
    };
    let mut m = sculpt(v3(-2.7, y0.max(0.0) - 0.7, -2.4), v3(2.7, y1.min(10.2) + 0.7, 2.9), cell, Mat::Carved, [1.0; 3], &f);
    // Nothing looks back out of the hood.
    for v in &mut m.verts {
        let k = smooth(0.02, 0.16, hollow(v.p()));
        let depth = smooth(1.05, 0.45, v.pos[2] - 0.05);
        let c = (255.0 * (1.0 - (1.0 - k) * (0.55 + 0.43 * depth))) as u8;
        v.color = [c, c, c, (255.0 * (0.15 + 0.85 * k)) as u8];
    }
    m
}

/// The dark inside a hood of `hooded`.
pub fn hood_shade(g: &mut Geo) {
    g.mat(Mat::Wax, [0.012, 0.012, 0.014]);
    g.place(v3(0.0, 8.42, 0.30), Quat::from_rotation_x(0.16), |g| {
        g.with(Affine3A::from_scale(v3(0.62, 0.95, 0.30)), |g| ball(g, 12));
    });
}

pub fn ball(g: &mut Geo, seg: usize) {
    let n = seg / 2;
    let prof: Vec<_> = (0..=n)
        .map(|i| {
            let a = PI * i as f32 / n as f32 - FRAC_PI_2;
            v2(a.cos().max(0.0), a.sin())
        })
        .collect();
    g.lathe(&prof, seg);
}

/// Someone kneeling, about a metre tall, facing +z. `bow` tips the head.
pub fn kneeler(bow: f32, seed: f32, robe_tint: [f32; 3]) -> Mesh {
    let f = move |p: Vec3| {
        let a = p.x.atan2(p.z + 0.1);
        let fold = (pleats(a, p.y * 3.0, 13.0, seed) * 0.034 - 0.012) * smooth(0.80, 0.02, p.y) + pleats(p.y * 5.0 + a * 0.8, a * 2.0, 7.0, seed) * 0.007;
        let lean = |y: f32| 0.02 + bow * 0.16 * y;
        let mut d = ellipsoid(p, v3(0.0, 0.15, -0.10), v3(0.31, 0.24, 0.44)) - fold;
        d = smin(d, limb(p, v3(0.0, 0.25, -0.06), v3(0.0, 0.74, lean(0.74)), 0.235, 0.165) - fold, 0.12);
        d = smin(d, ellipsoid(p, v3(0.0, 0.74, lean(0.74)), v3(0.225, 0.10, 0.135)), 0.10);
        for s in [-1.0f32, 1.0] {
            let (sh, el, ha) = (v3(s * 0.19, 0.72, lean(0.72)), v3(s * 0.215, 0.50, 0.10 + lean(0.5)), v3(s * 0.035, 0.60, 0.27 + lean(0.6)));
            d = smin(d, limb(p, sh, el, 0.075, 0.075).min(limb(p, el, ha, 0.072, 0.060)), 0.05);
            d = smin(d, limb(p, ha + v3(0.0, -0.02, -0.03), ha + v3(s * 0.05, -0.17, -0.08), 0.055, 0.025), 0.05);
        }
        let c = v3(0.0, 0.93, 0.03 + lean(0.93));
        let q = Quat::from_rotation_x(0.15 + bow * 0.8).inverse() * (p - c);
        let mut hood = ellipsoid(q, Vec3::ZERO, v3(0.125, 0.155, 0.145));
        hood = smin(hood, limb(q, v3(0.0, 0.08, -0.02), v3(0.0, 0.17, -0.07), 0.07, 0.02), 0.06);
        d = smin(d, hood, 0.05);
        let hollow = ellipsoid(q, v3(0.0, -0.015, 0.12), v3(0.075, 0.105, 0.115));
        d = smax(d, -hollow, 0.015);
        d.max(-p.y - 0.06) + noise3(p * 22.0) * 0.003
    };
    let mut g = Geo::default();
    g.uv_scale = 0.6;
    g.mat(Mat::Cloth, robe_tint);
    sculpt_into(&mut g, v3(-0.42, -0.07, -0.62), v3(0.42, 1.20, 0.66), 0.0175, &f);
    hands(&mut g, v3(0.0, 0.655, 0.315 + bow * 0.16 * 0.6));
    face(&mut g, v3(0.0, 0.915, 0.075 + 0.02 + bow * 0.16 * 0.93), 0.15 + bow * 0.8, 0.072, [0.42, 0.32, 0.26]);
    g.mesh
}

/// Two hands pressed together, fingers up.
fn hands(g: &mut Geo, at: Vec3) {
    let f = |p: Vec3| {
        let mut d = f32::MAX;
        for s in [-1.0f32, 1.0] {
            d = d.min(boxd(p, v3(s * 0.011, -0.018, 0.0), v3(0.0095, 0.036, 0.034), 0.008));
            for i in 0..4 {
                let z = -0.024 + 0.0162 * i as f32;
                let l = [0.040, 0.054, 0.058, 0.048][i];
                d = smin(d, limb(p, v3(s * 0.010, 0.012, z), v3(s * 0.0085, 0.018 + l, z * 0.8), 0.0085, 0.0062), 0.004);
            }
            d = smin(d, limb(p, v3(s * 0.013, -0.02, -0.03), v3(s * 0.008, 0.025, -0.046), 0.010, 0.007), 0.006);
        }
        d
    };
    let (m, t) = (g.mat, g.tint);
    g.mat(Mat::Wax, [0.42, 0.32, 0.26]);
    g.place(at, Quat::from_rotation_x(0.22), |g| sculpt_into(g, v3(-0.035, -0.07, -0.07), v3(0.035, 0.10, 0.05), 0.0052, &f));
    g.mat(m, t);
}

/// A shadowed face just inside a hood.
fn face(g: &mut Geo, at: Vec3, tip: f32, r: f32, skin: [f32; 3]) {
    let f = move |p: Vec3| {
        let mut d = ellipsoid(p, Vec3::ZERO, v3(0.92, 1.30, 0.80));
        d = smin(d, limb(p, v3(0.0, 0.30, 0.74), v3(0.0, -0.12, 0.98), 0.09, 0.16), 0.15);
        d = smin(d, ellipsoid(p, v3(0.0, 0.42, 0.62), v3(0.62, 0.12, 0.22)), 0.12);
        for s in [-1.0f32, 1.0] {
            d = smax(d, -ellipsoid(p, v3(s * 0.33, 0.20, 0.86), v3(0.20, 0.13, 0.20)), 0.08);
        }
        smax(d, -ellipsoid(p, v3(0.0, -0.52, 0.90), v3(0.30, 0.045, 0.14)), 0.05)
    };
    g.mat(Mat::Wax, skin);
    g.place(at, Quat::from_rotation_x(tip), |g| {
        g.with(Affine3A::from_scale(Vec3::splat(r)), |g| sculpt_into(g, Vec3::splat(-1.5), Vec3::splat(1.5), 0.13, &f))
    });
}

/// Someone on their feet, 1.72 m, wrapped against the wind, facing +z.
pub fn stander(seed: f32, coat: [f32; 3], ash: [f32; 3], arms: f32) -> Mesh {
    let f = move |p: Vec3| {
        let a = p.x.atan2(p.z);
        let fold = (pleats(a, p.y * 1.7, 12.0, seed) * 0.036 - 0.010) * smooth(1.35, 0.1, p.y) + pleats(p.y * 4.0 + a, a * 2.0, 8.0, seed) * 0.005;
        let mut d = robe(p, 0.06, 1.42, v2(0.27, 0.23), v2(0.205, 0.135)) - fold;
        d = smin(d, ellipsoid(p, v3(0.0, 1.36, -0.01), v3(0.245, 0.11, 0.145)), 0.10);
        for s in [-1.0f32, 1.0] {
            let (sh, el) = (v3(s * 0.215, 1.32, 0.0), v3(s * (0.27 - 0.03 * arms), 1.04, 0.04 + 0.05 * arms));
            let ha = v3(s * (0.24 - 0.17 * arms), 0.86 + 0.18 * arms, 0.08 + 0.15 * arms);
            d = smin(d, limb(p, sh, el, 0.075, 0.068).min(limb(p, el, ha, 0.068, 0.056)), 0.05);
            d = d.min(ellipsoid(p, v3(s * 0.10, 0.035, 0.09), v3(0.055, 0.05, 0.13)));
        }
        // Scarf, then hood.
        d = smin(d, ellipsoid(p, v3(0.0, 1.44, 0.03), v3(0.135, 0.075, 0.135)), 0.03);
        let q = p - v3(0.0, 1.60, 0.01);
        let mut hood = ellipsoid(q, Vec3::ZERO, v3(0.122, 0.150, 0.140));
        hood = smin(hood, limb(q, v3(0.0, 0.05, -0.05), v3(0.0, 0.02, -0.17), 0.08, 0.03), 0.06);
        let hollow = ellipsoid(q, v3(0.0, -0.01, 0.115), v3(0.082, 0.112, 0.10));
        d = smin(d, smax(hood, -hollow, 0.015), 0.02);
        d + noise3(p * 20.0) * 0.003
    };
    let mut g = Geo::default();
    g.uv_scale = 0.6;
    g.mat(Mat::Cloth, coat);
    sculpt_into(&mut g, v3(-0.40, -0.03, -0.36), v3(0.40, 1.82, 0.40), 0.019, &f);
    // Ash rubbed into the shoulders and the brow.
    for v in &mut g.mesh.verts {
        let k = smooth(0.95, 1.5, v.pos[1]) * (0.55 + 0.45 * noise3(v.p() * 11.0)).clamp(0.0, 1.0);
        for c in 0..3 {
            v.color[c] = ((v.color[c] as f32) * (1.0 - k) + ash[c] * 255.0 * k) as u8;
        }
    }
    face(&mut g, v3(0.0, 1.595, 0.058), 0.0, 0.078, [0.50, 0.47, 0.45]);
    g.mesh
}

/// Someone sitting on something 0.44 m high, facing +z.
pub fn sitter(coat: [f32; 3], ash: [f32; 3]) -> Mesh {
    let f = move |p: Vec3| {
        let fold = pleats(p.x * 9.0 + p.y * 4.0 - p.z * 5.0, p.z * 4.0, 5.0, 1.0) * 0.014 - 0.005;
        let mut d = ellipsoid(p, v3(0.0, 0.52, -0.04), v3(0.23, 0.14, 0.22));
        d = smin(d, limb(p, v3(0.0, 0.55, -0.05), v3(0.0, 0.98, 0.04), 0.20, 0.155), 0.10);
        for s in [-1.0f32, 1.0] {
            let (hip, knee, foot) = (v3(s * 0.10, 0.53, 0.02), v3(s * 0.135, 0.52, 0.40), v3(s * 0.12, 0.08, 0.40));
            d = smin(d, limb(p, hip, knee, 0.10, 0.085).min(limb(p, knee, foot, 0.095, 0.10)) - fold, 0.06);
            d = d.min(ellipsoid(p, v3(s * 0.12, 0.035, 0.47), v3(0.055, 0.05, 0.13)));
            let (sh, el, ha) = (v3(s * 0.205, 0.96, 0.03), v3(s * 0.235, 0.72, 0.16), v3(s * 0.06, 0.63, 0.40));
            d = smin(d, limb(p, sh, el, 0.075, 0.07).min(limb(p, el, ha, 0.068, 0.05)), 0.05);
        }
        d = smin(d, ellipsoid(p, v3(0.0, 1.01, 0.03), v3(0.235, 0.10, 0.145)), 0.08);
        let q = Quat::from_rotation_x(0.35).inverse() * (p - v3(0.0, 1.22, 0.09));
        let mut hood = ellipsoid(q, Vec3::ZERO, v3(0.122, 0.150, 0.140));
        hood = smin(hood, limb(q, v3(0.0, 0.05, -0.05), v3(0.0, 0.0, -0.17), 0.08, 0.03), 0.06);
        d = smin(d, smax(hood, -ellipsoid(q, v3(0.0, -0.01, 0.115), v3(0.082, 0.112, 0.10)), 0.015), 0.04);
        d + noise3(p * 20.0) * 0.003
    };
    let mut g = Geo::default();
    g.uv_scale = 0.6;
    g.mat(Mat::Cloth, coat);
    sculpt_into(&mut g, v3(-0.40, -0.03, -0.34), v3(0.40, 1.46, 0.66), 0.019, &f);
    for v in &mut g.mesh.verts {
        let k = smooth(0.75, 1.15, v.pos[1]) * (0.5 + 0.5 * noise3(v.p() * 11.0)).clamp(0.0, 1.0);
        for c in 0..3 {
            v.color[c] = ((v.color[c] as f32) * (1.0 - k) + ash[c] * 255.0 * k) as u8;
        }
    }
    face(&mut g, v3(0.0, 1.205, 0.140), 0.35, 0.078, [0.50, 0.47, 0.45]);
    g.mesh
}

/// His emblem, one unit tall and standing on y = 0, facing +z: a tall gilt
/// crown over a smooth mask, green veils, and rust running from the eyes.
pub fn emblem(g: &mut Geo, mask_tint: [f32; 3]) {
    // Mask: a smooth oval, pointed at the chin.
    let f = |p: Vec3| {
        let w = 0.185 * (1.0 - 0.45 * smooth(0.30, 0.02, p.y));
        let d = ellipsoid(p, v3(0.0, 0.32, 0.0), v3(w.max(0.05), 0.285, 0.135));
        let brow = ellipsoid(p, v3(0.0, 0.42, 0.10), v3(0.14, 0.02, 0.045));
        let nose = limb(p, v3(0.0, 0.41, 0.125), v3(0.0, 0.27, 0.150), 0.010, 0.022);
        let mut d = smin(smin(d, brow, 0.05), nose, 0.03);
        for s in [-1.0f32, 1.0] {
            let q = Quat::from_rotation_z(s * 0.16).inverse() * (p - v3(s * 0.078, 0.372, 0.13));
            d = smax(d, -ellipsoid(q, Vec3::ZERO, v3(0.056, 0.016, 0.07)), 0.006);
        }
        d.max(-p.z - 0.01)
    };
    g.mat(Mat::Wax, mask_tint);
    sculpt_into(g, v3(-0.24, 0.0, -0.04), v3(0.24, 0.64, 0.20), 0.011, &f);
    g.mat(Mat::Wax, [0.01, 0.01, 0.012]);
    g.boxy(v3(-0.145, 0.345, 0.03), v3(0.145, 0.40, 0.072));
    // Tears.
    g.mat(Mat::Iron, [0.42, 0.13, 0.07]);
    for s in [-1.0f32, 1.0] {
        for (x, y1, l, w) in [(0.062, 0.352, 0.20, 0.0075), (0.088, 0.356, 0.30, 0.010), (0.112, 0.362, 0.13, 0.006)] {
            let pts: Vec<Vec3> = (0..7)
                .map(|i| {
                    let y = y1 - l * i as f32 / 6.0;
                    // Follow the mask's face down.
                    let wx = 0.185 * (1.0 - 0.45 * smooth(0.30, 0.02, y));
                    let r = 1.0 - (x / wx).powi(2) - ((y - 0.32) / 0.285).powi(2);
                    v3(s * x * (1.0 - 0.10 * i as f32 / 6.0), y, 0.135 * r.max(0.0).sqrt() + 0.004)
                })
                .collect();
            g.sweep(&[v2(-w, -0.003), v2(w, -0.003), v2(w, 0.003), v2(-w, 0.003)], &pts, Vec3::Z, false, true);
        }
    }
    // Crown: a band and nine tall points, the middle one tallest.
    g.mat(Mat::Gilt, BRASS);
    let n = 9;
    let at = |t: f32, r: f32| v3((t * 1.25).sin() * r, 0.0, (t * 1.25).cos() * r * 0.72);
    let band: Vec<Vec3> = (0..=16).map(|i| at(i as f32 / 8.0 - 1.0, 0.192) + v3(0.0, 0.565, -0.01)).collect();
    g.sweep(&[v2(-0.010, -0.026), v2(0.010, -0.026), v2(0.010, 0.026), v2(-0.010, 0.026)], &band, Vec3::Y, false, true);
    for i in 0..n {
        let t = (i as f32 / (n - 1) as f32) * 2.0 - 1.0;
        let h = 0.40 * (1.0 - 0.42 * t.abs().powf(1.3)) * if i % 2 == 0 { 1.0 } else { 0.72 };
        let p = at(t, 0.192) + v3(0.0, 0.588, -0.01);
        g.place(p, Quat::from_rotation_y(t * 1.25), |g| {
            g.with(Affine3A::from_scale(v3(1.0, 1.0, 0.45)), |g| g.taper(&[v2(-0.021, -0.014), v2(0.021, -0.014), v2(0.021, 0.014), v2(-0.021, 0.014)], 0.0, h, 0.12, v2(0.0, 0.0)));
            if i % 2 == 0 {
                g.at(v3(0.0, h, 0.0), |g| g.with(Affine3A::from_scale(Vec3::splat(0.013)), |g| ball(g, 8)));
            }
        });
    }
    // Veils.
    g.mat(Mat::Cloth, [0.12, 0.27, 0.19]);
    for s in [-1.0f32, 1.0] {
        let m = 10;
        let row = |k: usize| {
            let t = k as f32 / m as f32;
            let y = 0.60 - 0.62 * t;
            let x = 0.175 + 0.10 * smooth(0.0, 0.5, t) + 0.015 * (t * 9.0).sin();
            (x, y, 0.085 + 0.02 * t)
        };
        for k in 0..m {
            let ((xa, ya, wa), (xb, yb, wb)) = (row(k), row(k + 1));
            for strip in 0..4 {
                let (u0, u1) = (strip as f32 / 4.0, (strip + 1) as f32 / 4.0);
                let z = |u: f32, y: f32| 0.022 + 0.020 * (u * 9.4 + y * 4.0).sin() - 0.03 * u;
                let p = |x: f32, w: f32, y: f32, u: f32| v3(s * (x + w * (u - 0.3) * 1.3), y, z(u, y));
                let (a, b, c, d) = (p(xb, wb, yb, u0), p(xb, wb, yb, u1), p(xa, wa, ya, u1), p(xa, wa, ya, u0));
                let back = v3(0.0, 0.0, -0.008);
                if s > 0.0 {
                    g.quad(a, b, c, d);
                    g.quad(b + back, a + back, d + back, c + back);
                } else {
                    g.quad(b, a, d, c);
                    g.quad(a + back, b + back, c + back, d + back);
                }
            }
        }
    }
}

/// A dead tree: its trunk and great limbs, and separately its thin crown.
pub fn dead_tree(seed: u64, h: f32) -> (Mesh, Mesh) {
    let mut rng = Rng::new(seed);
    let (mut trunk, mut crown) = (Geo::new(Mat::Bark), Geo::new(Mat::Bark));
    let bark = [0.40, 0.35, 0.31];
    trunk.mat(Mat::Bark, bark);
    crown.mat(Mat::Bark, bark.map(|c| c * 0.85));
    // Root flare.
    for i in 0..5 {
        let a = TAU * i as f32 / 5.0 + rng.f() * 0.6;
        let out = v3(a.cos(), 0.0, a.sin());
        let r = h * 0.030;
        trunk.sweep(&ngon(6, r, 0.0), &[v3(0.0, h * 0.07, 0.0) + out * r * 0.5, out * h * 0.05 + v3(0.0, h * 0.02, 0.0), out * h * 0.11 - v3(0.0, h * 0.035, 0.0)], Vec3::Y, false, true);
    }
    grow(&mut trunk, &mut crown, &mut rng, v3(0.0, -h * 0.03, 0.0), v3(0.08, 1.0, 0.04).normalize(), h * 0.36, h * 0.036, 0);
    (trunk.mesh, crown.mesh)
}

#[allow(clippy::too_many_arguments)]
fn grow(tr: &mut Geo, cr: &mut Geo, rng: &mut Rng, from: Vec3, dir: Vec3, len: f32, r: f32, depth: usize) {
    if depth > 4 || r < 0.004 {
        return;
    }
    let n = if depth < 2 { 5 } else { 3 };
    let mut path = vec![from];
    let mut d = dir;
    for _ in 0..n {
        d = (d + v3(rng.s(), rng.s() * 0.5 + 0.06, rng.s()) * 0.26).normalize();
        path.push(*path.last().unwrap() + d * len / n as f32);
    }
    let seg = [9, 7, 5, 4, 3, 3][depth];
    let g = if depth < 2 { &mut *tr } else { &mut *cr };
    let taper = 0.52;
    g.loft(path.len(), Vec3::X, false, depth < 2, seg, |i| path[i], |i, k| {
        let rr = r * (1.0 - (1.0 - taper) * i as f32 / n as f32);
        let a = TAU * k as f32 / seg as f32;
        v2(a.cos() * rr, a.sin() * rr)
    });
    let end = *path.last().unwrap();
    let kids = if depth == 0 { 4 } else { 2 + rng.int(2) };
    for k in 0..kids {
        let side = v3(rng.s(), 0.0, rng.s()).normalize_or(Vec3::X);
        let spread = rng.range(0.45, 0.95);
        let nd = (d + side * spread + v3(0.0, 0.10 - 0.05 * depth as f32, 0.0)).normalize();
        let at = if k == 0 { end } else { path[n - rng.int(2).min(n - 1)] };
        let (l, w) = (len * rng.range(0.55, 0.80), r * taper * rng.range(0.72, 0.98));
        grow(tr, cr, rng, at, nd, l, w, depth + 1);
    }
}

/// A weathered stone about one unit across.
pub fn boulder(seed: u64) -> Mesh {
    let mut rng = Rng::new(seed);
    let e = v3(rng.range(0.42, 0.55), rng.range(0.30, 0.42), rng.range(0.36, 0.52));
    let o = v3(rng.f(), rng.f(), rng.f()) * 40.0;
    let cuts: Vec<(Vec3, f32)> = (0..7)
        .map(|_| (v3(rng.s(), rng.s() * 0.8, rng.s()).normalize_or(Vec3::Y), rng.range(0.24, 0.40)))
        .collect();
    let f = move |p: Vec3| {
        let mut d = ellipsoid(p, Vec3::ZERO, e);
        for (n, k) in &cuts {
            d = smax(d, p.dot(*n) - k, 0.05);
        }
        d + fbm3(p * 4.5 + o, 3) * 0.055
    };
    sculpt(Vec3::splat(-0.68), Vec3::splat(0.68), 0.105, Mat::Rock, [0.62, 0.59, 0.55], &f)
}

/// A ridge tent with one end open, on two forked poles. Long along z.
pub fn tent(g: &mut Geo, w: f32, h: f32, l: f32, cloth: [f32; 3]) {
    let (hw, hl) = (w * 0.5, l * 0.5);
    g.mat(Mat::Cloth, cloth);
    let t = 0.03;
    let n = 6;
    for s in [-1.0f32, 1.0] {
        // Each side sags between ridge and pegs.
        let p = |u: f32, v: f32| {
            let sag = (v * PI).sin() * 0.10 * h + (u * PI).sin() * 0.05 * h * (1.0 - v * 0.4);
            v3(s * hw * v, (h * (1.0 - v) - sag * (1.0 - v * 0.6)).max(-0.10), -hl + l * u)
        };
        for i in 0..n {
            for j in 0..4 {
                let (u0, u1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
                let (v0, v1) = (j as f32 / 4.0, (j + 1) as f32 / 4.0);
                let (a, b, c, d) = (p(u0, v1), p(u1, v1), p(u1, v0), p(u0, v0));
                let down = v3(-s * t * 0.6, -t, 0.0);
                if s > 0.0 {
                    g.quad(b, a, d, c);
                    g.quad(a + down, b + down, c + down, d + down);
                } else {
                    g.quad(a, b, c, d);
                    g.quad(b + down, a + down, d + down, c + down);
                }
            }
        }
    }
    // Back wall.
    g.tri(v3(hw * 0.97, -0.08, -hl + 0.02), v3(-hw * 0.97, -0.08, -hl + 0.02), v3(0.0, h * 0.97, -hl + 0.02));
    g.tri(v3(-hw * 0.97, -0.08, -hl + 0.05), v3(hw * 0.97, -0.08, -hl + 0.05), v3(0.0, h * 0.97, -hl + 0.05));
    g.mat(Mat::Wood, [0.42, 0.33, 0.25]);
    for z in [-hl - 0.03, hl + 0.03] {
        g.bar(v3(0.0, -0.15, z), v3(0.0, h + 0.18, z), 0.035, 0.028, 7);
    }
    g.bar(v3(0.0, h - 0.015, -hl - 0.12), v3(0.0, h - 0.015, hl + 0.12), 0.026, 0.026, 7);
}

/// A pebble about one unit across, for scattering by the thousand.
pub fn pebble() -> Mesh {
    let mut g = Geo::new(Mat::Rock);
    let p: Vec<Vec3> = (0..8)
        .map(|i| {
            let a = TAU * i as f32 / 8.0;
            let r = 0.46 + 0.07 * (i as f32 * 2.3).sin();
            v3(a.cos() * r, 0.03 * (i as f32 * 1.7).sin(), a.sin() * r * 0.8)
        })
        .collect();
    let mut m = Mesh::default();
    for v in p.iter().copied().chain([v3(0.05, 0.27, -0.03), v3(0.0, -0.27, 0.0)]) {
        g.vert(v, (v * v3(1.0, 2.6, 1.0)).normalize(), v2(v.x, v.z));
    }
    for i in 0..8u32 {
        let j = (i + 1) % 8;
        g.index3(8, j, i);
        g.index3(9, i, j);
    }
    std::mem::swap(&mut m, &mut g.mesh);
    m
}
