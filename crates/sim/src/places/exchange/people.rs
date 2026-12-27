//! The Auditors, and the one person left with an office to sit in.

use super::super::emblem;
use super::super::figures::{ball, pleats};
use super::super::gothic::chain;
use super::super::props::{self, BRASS};
use crate::geo::*;
use crate::rng::{fbm3, mix, noise3, smooth};
use crate::sdf::*;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// What the sea did to bronze, before it was asked to leave: brown where hands
/// and skirts have rubbed it, green in the folds and wherever wet ran down.
fn patina(m: &mut Mesh, first: usize, deep: &dyn Fn(Vec3, Vec3) -> f32) {
    for v in &mut m.verts[first..] {
        let (p, n) = (v.p(), v.n());
        let k = deep(p, n);
        let run = fbm3(v3(p.x * 9.0, p.y * 1.1, p.z * 9.0), 3);
        let green = (0.95 * k + 1.0 * smooth(0.40, 0.64, run) + 0.40 * smooth(1.1, 0.0, p.y) - 0.10).clamp(0.0, 1.0);
        let worn = [0.62, 0.43, 0.23];
        let old = [0.36, 0.92, 0.78];
        let dirt = 1.0 - 0.45 * k;
        v.mat |= DULL;
        for c in 0..3 {
            v.color[c] = (mix(worn[c], old[c], green) * dirt * 255.0) as u8;
        }
    }
}

/// How far the point is tucked into something, 0 to 1.
fn hollow(f: &dyn Fn(Vec3) -> f32, p: Vec3, n: Vec3) -> f32 {
    let near = |d: f32| (f(p + n * d) / d).clamp(0.0, 1.0);
    1.0 - (0.5 * near(0.03) + 0.5 * near(0.09))
}

/// Everything up to the neck of something three metres and a quarter tall: a
/// robe that reaches the ground, a chain of office, a ledger and a pen.
pub fn auditor_body() -> Mesh {
    let (book, pen) = (v3(-0.10, 1.63, 0.50), v3(0.20, 1.76, 0.44));
    let arms = move |p: Vec3| {
        let mut d = f32::MAX;
        for (s, el, ha) in [(-1.0f32, v3(-0.44, 1.60, 0.08), v3(-0.24, 1.52, 0.46)), (1.0, v3(0.45, 1.62, 0.08), v3(0.27, 1.70, 0.40))] {
            let sh = v3(s * 0.315, 2.03, -0.02);
            let up = limb(p, sh, el, 0.092, 0.085);
            let fore = limb(p, el, ha, 0.085, 0.120);
            // The sleeve hangs a long way below the wrist, and is open there.
            let q = p - el.lerp(ha, 0.78);
            let drop = ellipsoid(q, v3(0.0, -0.20, 0.0), v3(0.070, 0.50, 0.150));
            let mut a = smin(up, fore, 0.10);
            a = smin(a, drop, 0.14);
            a -= 0.030 * pleats(q.z * 6.0 + q.y * 2.0, p.y, 6.0, s * 2.0 + 4.0);
            let mouth = limb(p, ha + v3(0.0, -0.01, 0.075), ha + v3(0.0, -0.34, 0.060), 0.088, 0.040);
            d = d.min(smax(a, -mouth, 0.03));
        }
        d
    };
    let robe_f = move |p: Vec3| {
        let a = p.x.atan2(p.z);
        let long = smooth(2.05, 0.3, p.y);
        let fold = pleats(a, p.y * 0.8, 17.0, 2.3) * (0.022 + 0.115 * long) - 0.020;
        let mut d = robe(p, 0.02, 2.10, v2(0.63, 0.60), v2(0.265, 0.190)) - fold;
        d = smin(d, ellipsoid(p, v3(0.0, 2.06, -0.02), v3(0.375, 0.135, 0.195)), 0.14);
        // A mantle over the shoulders, with an edge to it.
        let cape = ellipsoid(p, v3(0.0, 1.90, -0.02), v3(0.435, 0.40, 0.275)) - 0.026 * pleats(a, p.y, 13.0, 0.4);
        let cape = smax(cape, 1.70 + 0.10 * (a * 2.0).cos() - p.y, 0.02);
        d = smin(d, cape, 0.012);
        // The stole down the front.
        let stole = (p.x.abs() - 0.105 - 0.02 * long).max(p.y - 2.0).max(0.10 - p.z);
        d - 0.016 * smooth(0.012, -0.012, stole)
    };
    let f = move |p: Vec3| {
        robe_f(p).min(limb(p, v3(0.0, 2.0, 0.0), v3(0.0, 2.50, 0.0), 0.12, 0.105))
    };
    let mut g = Geo::default();
    g.uv_scale = 0.8;
    g.mat(Mat::Bronze, [0.3, 0.2, 0.1]);
    sculpt_into(&mut g, v3(-0.86, -0.02, -0.80), v3(0.86, 2.56, 0.86), 0.034, &f);
    // The sleeves are thinner stuff, and are carved finer.
    g.mat(Mat::Bronze, [0.3, 0.2, 0.1]);
    sculpt_into(&mut g, v3(-0.70, 0.75, -0.24), v3(0.72, 2.24, 0.80), 0.019, &arms);
    patina(&mut g.mesh, 0, &|p, n| hollow(&|q| f(q).min(arms(q)), p, n));
    // A standing collar, open at the throat and higher behind.
    let first = g.mesh.verts.len();
    g.mat(Mat::Bronze, [0.3, 0.2, 0.1]);
    let gap = 0.42;
    let rim = |u: f32, t: f32, out: f32| {
        let a = gap + (TAU - 2.0 * gap) * u;
        let back = 0.5 - 0.5 * a.cos();
        let r = 0.172 + 0.055 * t + out;
        v3(a.sin() * r, mix(2.08, 2.30 + 0.15 * back, t), a.cos() * r * 0.92 - 0.01)
    };
    for (out, s) in [(0.011f32, 1.0f32), (-0.011, -1.0)] {
        g.sheet(48, 6, |i, j| {
            let (u, t) = (i as f32 / 48.0, j as f32 / 6.0);
            let p = rim(u, t, out);
            (p, v3(p.x, -0.05, p.z + 0.01).normalize() * s, v2(u * 1.3, t * 0.3))
        });
    }
    patina(&mut g.mesh, first, &|p, _| 0.55 * smooth(2.24, 2.12, p.y));
    g.mat(Mat::Gilt, [0.30, 0.235, 0.12]);
    let mut lip: Vec<Vec3> = (0..=6).map(|j| rim(0.0, j as f32 / 6.0, 0.0)).collect();
    lip.extend((1..=48).map(|i| rim(i as f32 / 48.0, 1.0, 0.0)));
    lip.extend((0..6).rev().map(|j| rim(1.0, j as f32 / 6.0, 0.0)));
    g.sweep(&ngon(6, 0.014, 0.0), &lip, Vec3::Y, false, true);
    // A hem, chased, and the same down the edges of the stole.
    g.mat(Mat::Gilt, [0.30, 0.235, 0.12]);
    for (y, r) in [(0.10f32, 0.013f32), (0.155, 0.007)] {
        let ring: Vec<Vec3> = (0..96).map(|i| {
            let a = TAU * i as f32 / 96.0;
            let out = v3(a.sin(), 0.0, a.cos());
            let mut l = 0.9;
            for _ in 0..24 {
                l -= f(out * l + Vec3::Y * y).max(-0.05) * 0.8;
            }
            out * (l + 0.004) + Vec3::Y * y
        }).collect();
        g.sweep(&ngon(6, r, 0.0), &ring, Vec3::Y, true, false);
    }
    // Chain of office, and the seal he gave them.
    let front = |x: f32, y: f32| {
        let mut z = 0.9;
        for _ in 0..24 {
            z -= f(v3(x, y, z)).max(-0.05) * 0.8;
        }
        v3(x, y, z)
    };
    g.mat(Mat::Gilt, BRASS);
    for i in 0..=22 {
        let t = i as f32 / 11.0 - 1.0;
        let p = front(0.30 * t, 1.70 + 0.44 * t.abs().powf(1.7));
        g.place(p, Quat::from_rotation_z(-1.2 * t * (1.0 - 0.3 * t.abs())), |g| g.with(Affine3A::from_scale(v3(0.021, 0.013, 0.009)), |g| ball(g, 8)));
    }
    g.place(front(0.0, 1.63) + v3(0.0, 0.0, 0.006), Quat::from_rotation_x(PI * 0.5), |g| {
        g.lathe(&[v2(0.0, -0.01), v2(0.078, -0.01), v2(0.082, 0.004), v2(0.070, 0.016), v2(0.062, 0.010), v2(0.0, 0.010)], 24);
        g.mat(Mat::Wax, [0.24, 0.03, 0.02]);
        g.lathe(&[v2(0.046, 0.009), v2(0.040, 0.017), v2(0.0, 0.019)], 18);
    });
    // Hands: long bronze fingers.
    let hand = |p: Vec3, s: f32, grip: f32| {
        let mut d = ellipsoid(p, Vec3::ZERO, v3(0.046, 0.026, 0.060));
        for i in 0..4 {
            let x = (i as f32 - 1.5) * 0.023;
            let l = [0.060, 0.074, 0.070, 0.052][i];
            let k = v3(x, 0.010, 0.045 + l * 0.8);
            d = smin(d, limb(p, v3(x * 0.8, 0.0, 0.035), k, 0.0135, 0.0115), 0.010);
            d = smin(d, limb(p, k, k + v3(0.0, -0.05 * grip, 0.045 * (1.0 - grip * 0.6)), 0.0115, 0.0085), 0.006);
        }
        smin(d, limb(p, v3(s * 0.035, 0.0, 0.0), v3(s * 0.055, 0.02, 0.075), 0.0155, 0.0105), 0.014)
    };
    g.mat(Mat::Bronze, [0.33, 0.22, 0.12]);
    let q = Quat::from_rotation_y(0.55) * Quat::from_rotation_z(PI);
    g.place(v3(-0.20, 1.565, 0.50), q, |g| sculpt_into(g, v3(-0.09, -0.09, -0.09), v3(0.09, 0.07, 0.19), 0.011, &|p| hand(p, 1.0, 0.1)));
    let q = Quat::from_rotation_y(-0.75) * Quat::from_rotation_x(0.55);
    g.place(v3(0.255, 1.745, 0.43), q, |g| sculpt_into(g, v3(-0.09, -0.09, -0.09), v3(0.09, 0.07, 0.19), 0.011, &|p| hand(p, -1.0, 1.0)));
    // The ledger, open and always being written up; the pen is a feather.
    g.place(book, Quat::from_rotation_y(0.10) * Quat::from_rotation_x(0.42), |g| props::open_book(g, 0.46, [0.10, 0.045, 0.030], 13));
    g.place(pen, Quat::from_rotation_z(-0.42) * Quat::from_rotation_x(0.50), |g| {
        g.mat(Mat::Gilt, [0.34, 0.27, 0.13]);
        g.bar(v3(0.0, -0.11, 0.0), v3(0.0, 0.10, 0.0), 0.003, 0.006, 6);
        g.bar(v3(0.0, 0.10, 0.0), v3(0.035, 0.44, -0.03), 0.006, 0.002, 6);
        g.mat(Mat::Paper, [0.68, 0.66, 0.58]);
        for s in [-1.0f32, 1.0] {
            g.sheet(3, 14, |i, j| {
                let (u, t) = (i as f32 / 3.0, j as f32 / 14.0);
                let w = 0.045 * (PI * (0.12 + 0.88 * t)).sin().max(0.0).powf(0.6) * (1.0 - 0.25 * t);
                let on = v3(0.0, 0.10, 0.0).lerp(v3(0.035, 0.44, -0.03), t);
                (on + v3((u * 2.0 - 1.0) * w, 0.02 * (u * 2.0 - 1.0).abs(), 0.0015 * s), Vec3::Z * s, v2(u, t * 5.0))
            });
        }
    });
    g.mesh
}

/// Its head: his face and his crown in bronze and ivory, and a cowl behind.
/// It turns about the origin, which is the top of the neck.
pub fn auditor_head(lit: bool) -> Mesh {
    let mut g = Geo::default();
    let (up, size) = (v3(0.0, -0.160, 0.055), 1.38f32);
    let within = if lit { (Mat::Glow, [0.110, 0.040, 0.007]) } else { (Mat::Wax, [0.008, 0.007, 0.008]) };
    g.at(up, |g| g.with(Affine3A::from_scale(Vec3::splat(size)), |g| emblem::mask(g, 0.0062, false, within)));
    let f = |p: Vec3| {
        let a = p.x.atan2(-p.z);
        let skull = ellipsoid(p, v3(0.0, 0.33, -0.045), v3(0.285, 0.45, 0.275));
        let fall = limb(p, v3(0.0, 0.20, -0.13), v3(0.0, -0.16, -0.14), 0.235, 0.262);
        let mut d = smin(skull, fall, 0.08) - 0.030 * pleats(a, p.y * 2.0, 11.0, 1.1);
        // Hollow, and open at the front and below.
        let inside = smin(ellipsoid(p, v3(0.0, 0.33, -0.03), v3(0.255, 0.42, 0.240)), limb(p, v3(0.0, 0.15, -0.10), v3(0.0, -0.40, -0.10), 0.195, 0.23), 0.08);
        d = smax(d, -inside, 0.02);
        smax(smax(d, p.z - 0.075 - 0.05 * p.y, 0.012), -0.20 - 0.10 * (p.z * 3.0).abs() - p.y, 0.012)
    };
    let first = g.mesh.verts.len();
    g.uv_scale = 0.8;
    g.mat(Mat::Bronze, [0.3, 0.2, 0.1]);
    sculpt_into(&mut g, v3(-0.40, -0.40, -0.52), v3(0.40, 0.86, 0.16), 0.022, &f);
    patina(&mut g.mesh, first, &|p, n| hollow(&f, p, n) * 0.8);
    g.mesh
}

pub const SKIN: [f32; 3] = [0.50, 0.335, 0.250];
const OILSKIN: [f32; 3] = [0.40, 0.29, 0.085];
const WOOL: [f32; 3] = [0.30, 0.085, 0.060];

/// The tide clerk, at her desk: in oilskins, on a high stool (its seat at
/// 0.70), one hand flat on the counter and a slate pencil in the other.
/// Faces +z; the counter's top is at 1.02 and its near edge at z = 0.30.
pub fn clerk_body() -> Mesh {
    let hand_l = v3(-0.20, 1.05, 0.42);
    let hand_r = v3(0.20, 1.075, 0.40);
    let f = move |p: Vec3| {
        let a = p.x.atan2(p.z);
        let crease = 0.010 * pleats(p.y * 7.0 + a * 1.5, a, 6.0, 1.7) - 0.004;
        // Skirts of the coat over the stool, body, shoulders.
        let mut d = robe(p, 0.36, 1.02, v2(0.31, 0.29), v2(0.185, 0.150)) - 0.028 * pleats(a, p.y * 2.0, 9.0, 0.7);
        d = smin(d, limb(p, v3(0.0, 0.92, -0.02), v3(0.0, 1.24, 0.02), 0.168, 0.162), 0.09);
        d = smin(d, ellipsoid(p, v3(0.0, 1.315, 0.015), v3(0.205, 0.085, 0.115)), 0.07);
        for (s, ha) in [(-1.0f32, hand_l), (1.0, hand_r)] {
            let (sh, el) = (v3(s * 0.178, 1.305, 0.015), v3(s * 0.262, 1.075, 0.135));
            let wrist = el.lerp(ha, 0.80);
            d = smin(d, limb(p, sh, el, 0.070, 0.064).min(limb(p, el, wrist, 0.064, 0.056)), 0.035);
            // A turned-back cuff.
            d = d.min(limb(p, el.lerp(ha, 0.64), wrist, 0.064, 0.062) - 0.002);
        }
        for s in [-1.0f32, 1.0] {
            d = smin(d, limb(p, v3(s * 0.10, 0.72, 0.05), v3(s * 0.13, 0.66, 0.24), 0.105, 0.085), 0.05);
            d = d.min(limb(p, v3(s * 0.13, 0.64, 0.24), v3(s * 0.12, 0.33, 0.20), 0.070, 0.062));
        }
        d = d - crease;
        // Buttoned down the front, the flap standing a little proud.
        let flap = (p.x - 0.045).abs() - 0.055;
        d - 0.006 * smooth(0.008, -0.008, flap.max(0.06 - p.z).max(p.y - 1.30))
    };
    let mut g = Geo::default();
    g.uv_scale = 0.5;
    g.mat(Mat::Leather, OILSKIN);
    sculpt_into(&mut g, v3(-0.42, 0.24, -0.40), v3(0.42, 1.46, 0.50), 0.0095, &f);
    for v in &mut g.mesh.verts {
        // Salt, where it dried.
        let (p, n) = (v.p(), v.n());
        let k = smooth(0.52, 0.75, fbm3(p * 7.0, 3)) * 0.35 + 0.30 * smooth(0.55, 0.36, p.y);
        let dark = 1.0 - 0.55 * hollow(&f, p, n);
        for c in 0..3 {
            v.color[c] = (mix(OILSKIN[c], [0.52, 0.49, 0.40][c], k.min(0.6)) * dark * 255.0) as u8;
        }
    }
    g.mat(Mat::Gilt, BRASS);
    for i in 0..5 {
        let y = 0.80 + 0.105 * i as f32;
        let mut z = 0.5;
        for _ in 0..24 {
            z -= f(v3(0.085, y, z)).max(-0.05) * 0.8;
        }
        g.at(v3(0.085, y, z), |g| g.with(Affine3A::from_scale(v3(0.0115, 0.0115, 0.006)), |g| ball(g, 9)));
    }
    // Boots, on the rail of the stool.
    g.mat(Mat::Leather, [0.075, 0.062, 0.052]);
    let boots = |p: Vec3| {
        let mut d = f32::MAX;
        for s in [-1.0f32, 1.0] {
            d = d.min(smin(limb(p, v3(s * 0.12, 0.40, 0.20), v3(s * 0.12, 0.20, 0.19), 0.060, 0.050), ellipsoid(p, v3(s * 0.125, 0.170, 0.255), v3(0.048, 0.044, 0.120)), 0.03));
        }
        smax(d, 0.130 - p.y, 0.008)
    };
    sculpt_into(&mut g, v3(-0.22, 0.10, 0.08), v3(0.22, 0.48, 0.42), 0.0125, &boots);
    // Hands.
    let fingers = |p: Vec3, s: f32, curl: f32| {
        let mut d = ellipsoid(p, v3(0.0, 0.0, 0.0), v3(0.036, 0.0155, 0.043));
        d = smin(d, limb(p, v3(0.0, 0.004, -0.03), v3(0.0, 0.016, -0.10), 0.023, 0.027), 0.02);
        for i in 0..4 {
            let x = (i as f32 - 1.5) * 0.0172;
            let l = [0.030, 0.037, 0.035, 0.026][i];
            let k = v3(x * 1.1, 0.006 + 0.010 * curl, 0.036 + l);
            let e = k + v3(0.0, -0.012 - 0.022 * curl, 0.032 * (1.0 - 0.8 * curl));
            d = smin(d, limb(p, v3(x * 0.85, 0.0, 0.028), k, 0.0098, 0.0088), 0.006);
            d = smin(d, limb(p, k, e, 0.0088, 0.0070), 0.003);
        }
        smin(d, limb(p, v3(s * 0.024, -0.002, -0.004), v3(s * 0.044, -0.004 - 0.006 * curl, 0.046), 0.0125, 0.0082), 0.012)
    };
    g.mat(Mat::Wax, SKIN);
    g.place(hand_l + v3(0.0, -0.012, 0.03), Quat::from_rotation_y(0.32), |g| sculpt_into(g, v3(-0.07, -0.05, -0.12), v3(0.07, 0.06, 0.13), 0.0062, &|p| fingers(p, 1.0, 0.05)));
    g.place(hand_r + v3(-0.005, -0.012, 0.03), Quat::from_rotation_y(-0.45) * Quat::from_rotation_z(0.35), |g| sculpt_into(g, v3(-0.07, -0.05, -0.12), v3(0.07, 0.06, 0.13), 0.0062, &|p| fingers(p, -1.0, 0.95)));
    g.mat(Mat::Slate, [0.62, 0.64, 0.64]);
    g.bar(hand_r + v3(-0.055, -0.030, 0.075), hand_r + v3(0.035, 0.085, 0.030), 0.0025, 0.0045, 7);
    g.mesh
}

/// Her head, in a sou'wester, with a good deal of scarf. It turns about the
/// base of the neck.
pub fn clerk_head() -> Mesh {
    let mut g = Geo::default();
    // Head about 0.225 from chin to crown; the eyes are level with y = 0.170.
    let eye = |s: f32| v3(s * 0.0315, 0.170, 0.0705);
    let skin = move |p: Vec3| {
        let q = v3(p.x.abs(), p.y, p.z);
        let mut d = ellipsoid(q, v3(0.0, 0.195, -0.005), v3(0.0745, 0.098, 0.0935));
        d = smin(d, ellipsoid(q, v3(0.0, 0.118, 0.025), v3(0.054, 0.062, 0.062)), 0.030);
        d = smin(d, limb(q, v3(0.0, 0.10, -0.02), v3(0.0, -0.05, -0.02), 0.050, 0.056), 0.02);
        // Sockets, brow, cheeks.
        d = smax(d, -ellipsoid(q, v3(0.033, 0.169, 0.104), v3(0.024, 0.0145, 0.026)), 0.014);
        d = smin(d, limb(q, v3(0.012, 0.1870, 0.0845), v3(0.050, 0.1885, 0.0640), 0.0070, 0.0050), 0.012);
        d = smin(d, ellipsoid(q, v3(0.040, 0.142, 0.0600), v3(0.022, 0.016, 0.018)), 0.018);
        // Nose.
        d = smin(d, limb(q, v3(0.0, 0.178, 0.0870), v3(0.0, 0.140, 0.1070), 0.0062, 0.0092), 0.014);
        d = smin(d, ellipsoid(q, v3(0.0100, 0.1350, 0.0950), v3(0.0066, 0.0060, 0.0090)), 0.006);
        // Lids, over eyes that have looked at a great many horizons.
        let e = p - eye(p.x.signum());
        let lid = smax(sphere(e, Vec3::ZERO, 0.0148), -(boxd(e, v3(0.0, -0.0012, 0.012), v3(0.0120, 0.0034 + 0.0016 * (1.0 - (e.x / 0.012).powi(2)).max(0.0), 0.02), 0.002)), 0.0015);
        d = smin(d, lid, 0.004);
        smin(d, ellipsoid(q, v3(0.0, 0.103, 0.076), v3(0.022, 0.012, 0.016)), 0.016)
    };
    g.uv_scale = 0.4;
    let m = sculpt(v3(-0.10, -0.04, -0.12), v3(0.10, 0.30, 0.13), 0.0042, Mat::Wax, SKIN, &skin);
    let first = g.mesh.verts.len();
    g.add(&m);
    for v in &mut g.mesh.verts[first..] {
        let p = v.p();
        // Weather on the cheeks and the nose; brows; shadow round the eyes.
        let red = smooth(0.040, 0.0, (p - v3(p.x.signum() * 0.042, 0.142, 0.075)).length()).max(smooth(0.028, 0.0, (p - v3(0.0, 0.140, 0.105)).length()));
        let brow = smooth(0.0060, 0.0030, (p.y - 0.1905 + 0.10 * (p.x.abs() - 0.030).abs()).abs()) * smooth(0.056, 0.050, p.x.abs()) * smooth(0.008, 0.012, p.x.abs()) * smooth(0.05, 0.06, p.z);
        let rim = 0.40 * smooth(0.021, 0.013, (p - eye(p.x.signum())).length());
        let tone = 0.93 + 0.14 * noise3(p * 90.0);
        for (c, (r, b)) in v.color.iter_mut().zip([(0.60, 0.16), (0.30, 0.14), (0.215, 0.13)]) {
            let s = mix(mix(*c as f32 / 255.0, r, 0.55 * red), b, brow * 0.85) * tone * (1.0 - rim);
            *c = (s * 255.0) as u8;
        }
    }
    for s in [-1.0f32, 1.0] {
        g.at(eye(s), |g| {
            g.mat(Mat::Wax, [0.60, 0.58, 0.54]);
            g.with(Affine3A::from_scale(Vec3::splat(0.0132)), |g| ball(g, 18));
            g.place(v3(0.0, -0.0006, 0.0), Quat::from_rotation_x(PI * 0.5), |g| {
                g.mat(Mat::Wax, [0.12, 0.19, 0.20]);
                g.lathe(&[v2(0.0064, 0.0116), v2(0.0056, 0.0126), v2(0.0, 0.0134)], 18);
                g.mat(Mat::Marble, [0.004, 0.004, 0.005]);
                g.lathe(&[v2(0.0029, 0.0130), v2(0.0, 0.0137)], 12);
            });
        });
    }
    // Grey hair, escaping.
    g.mat(Mat::Bark, [0.36, 0.34, 0.32]);
    let mut r = crate::rng::Rng::new(9);
    for k in 0..46 {
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        let a = v3(s * r.range(0.052, 0.074), r.range(0.195, 0.222), r.range(-0.015, 0.058));
        let b = a + v3(s * r.range(0.004, 0.018), -r.range(0.045, 0.105), r.range(-0.012, 0.012));
        let c = b + v3(s * r.range(-0.012, 0.010), -0.018, 0.004);
        g.sweep(&ngon(4, 0.0016, 0.0), &[a, a.lerp(b, 0.5) + v3(s * 0.007, 0.0, 0.0), b, c], Vec3::Z, false, true);
    }
    // The hat: round crown, brim short in front and long behind.
    g.uv_scale = 0.5;
    g.mat(Mat::Leather, OILSKIN.map(|c| c * 0.92));
    let hat = |p: Vec3| {
        let q = Quat::from_rotation_x(-0.17).inverse() * (p - v3(0.0, 0.228, -0.012));
        let crown = smax(ellipsoid(q, Vec3::ZERO, v3(0.094, 0.100, 0.112)).abs() - 0.0060, -q.y, 0.004);
        let r = v2(q.x, q.z * 0.86).length();
        let wide = mix(0.142, 0.205, smooth(0.05, -0.10, q.z));
        let brim = ((q.y + 0.42 * (r - 0.088).max(0.0) + 0.012 * (q.x * 34.0).sin() * smooth(0.10, 0.16, r)).abs() - 0.0060);
        let brim = smax(brim, r - wide, 0.012).max(0.086 - r);
        smin(crown, brim, 0.012)
    };
    sculpt_into(&mut g, v3(-0.23, 0.09, -0.26), v3(0.23, 0.38, 0.19), 0.0058, &hat);
    // The scarf, up to the nose.
    g.mat(Mat::Cloth, WOOL);
    let scarf = |p: Vec3| {
        let a = p.x.atan2(p.z);
        let mut d = f32::MAX;
        for (k, (y, r, t)) in [(0.092f32, 0.0760f32, 0.0230f32), (0.055, 0.0900, 0.0270), (0.016, 0.1010, 0.0270)].into_iter().enumerate() {
            let s = k as f32 * 2.1;
            let q = v3(p.x, p.y - y - 0.010 * (a * 2.0 + s).sin() + 0.012 * p.z * 6.0 * 0.4, p.z - 0.008);
            let l = v2(v2(q.x, q.z * 0.92).length() - r, q.y * 0.80).length() - t;
            d = smin(d, l - 0.0045 * pleats(a * 1.0 + q.y * 22.0, a, 22.0, s), 0.006);
        }
        // The end of it, tucked down the front.
        d.min(boxd(Quat::from_rotation_z(0.18) * (p - v3(-0.045, -0.070, 0.118)), Vec3::ZERO, v3(0.036, 0.085, 0.010), 0.008))
    };
    sculpt_into(&mut g, v3(-0.15, -0.18, -0.14), v3(0.15, 0.13, 0.16), 0.0050, &scarf);
    g.mesh
}

/// Somebody at a window, a long way up, who has come to see what the noise is.
pub fn onlooker(seed: f32) -> Mesh {
    let f = move |p: Vec3| {
        let mut d = limb(p, v3(0.0, 0.0, 0.0), v3(0.0, 0.42, 0.02), 0.20, 0.155);
        d = smin(d, ellipsoid(p, v3(0.0, 0.46, 0.02), v3(0.215, 0.085, 0.12)), 0.06);
        for s in [-1.0f32, 1.0] {
            let el = v3(s * 0.27, 0.20, 0.10);
            d = smin(d, limb(p, v3(s * 0.19, 0.45, 0.02), el, 0.066, 0.058).min(limb(p, el, v3(s * 0.20, 0.06, 0.30), 0.056, 0.042)), 0.03);
        }
        let h = p - v3(0.02 * seed.sin(), 0.68, 0.05);
        d = smin(d, limb(p, v3(0.0, 0.48, 0.02), v3(0.0, 0.62, 0.04), 0.052, 0.050), 0.03);
        d = smin(d, ellipsoid(h, Vec3::ZERO, v3(0.078, 0.108, 0.096)), 0.02);
        let hair = ellipsoid(h, v3(0.0, 0.035, -0.022), v3(0.090, 0.092, 0.100));
        smin(d, hair, 0.008) - 0.010 * pleats(p.x * 9.0 + p.y * 5.0, p.y, 6.0, seed)
    };
    let coat = [[0.17f32, 0.20, 0.24], [0.26, 0.17, 0.13], [0.22, 0.24, 0.19], [0.30, 0.27, 0.22]][(seed * 1.7) as usize % 4];
    let mut m = sculpt(v3(-0.40, -0.20, -0.28), v3(0.40, 0.86, 0.40), 0.026, Mat::Cloth, coat, &f);
    for v in &mut m.verts {
        let p = v.p() - v3(0.02 * seed.sin(), 0.68, 0.05);
        let c = if p.y > -0.12 && p.z > 0.02 && p.y < 0.075 { Some(SKIN) } else if p.y > -0.13 { Some([0.10, 0.075, 0.055]) } else { None };
        if let Some(c) = c {
            v.mat = Mat::Wax as u32;
            for k in 0..3 {
                v.color[k] = (c[k] * 255.0) as u8;
            }
        }
    }
    m
}

/// Bronze links from a hook to something that hangs from it.
pub fn hanger(g: &mut Geo, a: Vec3, b: Vec3) {
    chain(g, a, b, 0.0, 0.07);
}
