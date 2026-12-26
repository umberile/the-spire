//! The Provost in marble, chained, one knee down and trying to get up. Carved
//! in a person's own metres, facing +z, feet at the origin, for use much larger.

use super::figures::ball;
use super::props;
use crate::geo::*;
use crate::rng::{noise3, smooth};
use crate::sdf::*;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

/// Where the irons go; the other wrist is its mirror image.
pub const WRIST: Vec3 = Vec3::new(0.690, 1.385, -0.050);
pub const NECK: Vec3 = Vec3::new(0.0, 1.215, 0.055);
const HEAD: Vec3 = Vec3::new(0.0, 1.385, 0.120);
const NOD: f32 = 0.20;

/// Folds in hanging cloth, one to each whole step of `t`: rounded crowns with
/// sharp valleys, no two alike. 0 in the valleys, up to 1 on the crowns.
fn folds(t: f32, seed: f32) -> f32 {
    let w = t + 0.34 * (t * 0.93 + seed).sin() + 0.22 * (t * 0.41 + seed * 2.1).sin();
    let k = w.floor();
    let c = 2.0 * (w - k) - 1.0;
    let deep = 0.60 + 0.40 * (k * 2.4 + seed).sin();
    (1.0 - 0.98 * c * c).sqrt() * deep
}

/// Cloth laid over a bar from `a` to `b` and hanging straight down from it,
/// spreading by `flare`. Also gives how far below the bar this is, and how far
/// round the cloth, both in metres.
fn drape(p: Vec3, a: Vec3, b: Vec3, ra: f32, rb: f32, flare: f32) -> (f32, f32, f32) {
    let flat = |v: Vec3| v2(v.x, v.z);
    let (q, d) = (flat(p - a), flat(b - a));
    let len = d.length();
    let along = q.dot(d) / len;
    let h = (along / len).clamp(0.0, 1.0);
    let c = a.lerp(b, h);
    let r = ra + (rb - ra) * h;
    let side = d.perp_dot(q) / len;
    let round = if along > len {
        r * side.atan2(along - len)
    } else {
        side.signum() * ((len - along.max(-r)) + r * FRAC_PI_2)
    };
    let drop = c.y - p.y;
    if drop <= 0.0 { ((p - c).length() - r, 0.0, round) } else { (flat(p - c).length() - r - flare * drop, drop, round) }
}

fn body(p: Vec3) -> f32 {
    let a = p.x.atan2(p.z + 0.03);
    // Trunk: pulled tight, creased from the shoulders to the girdle.
    let mut d = limb(p, v3(0.0, 0.62, -0.06), v3(0.0, 1.05, 0.02), 0.170, 0.165);
    let cross = folds(p.x.abs() * 13.0 + p.y * 9.0, 1.3) * smooth(0.60, 0.72, p.y) * smooth(1.08, 0.95, p.y);
    d -= (cross - 0.4) * 0.022;
    // Raised leg.
    let (up, drop, round) = drape(p, v3(0.08, 0.60, 0.00), v3(0.175, 0.605, 0.40), 0.135, 0.108, 0.13);
    d = smin(d, up - (folds(round * 11.0 + drop * 0.6, 4.0) - 0.45) * 0.058 * smooth(0.02, 0.30, drop), 0.05);
    // The leg that is down, and its shin along the ground.
    let (down, drop, round) = drape(p, v3(-0.07, 0.58, -0.04), v3(-0.185, 0.145, 0.20), 0.140, 0.118, 0.16);
    d = smin(d, down - (folds(round * 10.0 + p.y * 1.4, 7.7) - 0.45) * 0.048 * smooth(0.0, 0.14, drop + 0.02), 0.05);
    // The robe slung from one knee to the other.
    let (lap, drop, round) = drape(p, v3(0.150, 0.55, 0.33), v3(-0.16, 0.20, 0.19), 0.060, 0.060, 0.20);
    d = smin(d, lap - (folds(round * 12.0 - p.y * 5.0, 2.2) - 0.45) * 0.052 * smooth(0.0, 0.16, drop), 0.035);
    // Hem, spreading where it meets the floor.
    let foot = p - v3(0.02, 0.0, 0.10);
    let out = v2(foot.x / 0.40, foot.z / 0.46).length();
    let hem = (out - 1.0) * 0.40 + smooth(0.0, 0.16, p.y) * 0.22 + (p.y - 0.13).max(0.0) * 0.8 - folds(foot.x.atan2(foot.z) * 4.6, 0.4) * 0.075;
    d = smin(d, hem, 0.05);
    // Shoe.
    d = smin(d, limb(p, v3(0.185, 0.045, 0.44), v3(0.200, 0.034, 0.615), 0.055, 0.040), 0.012);
    // Girdle, with its ends hanging.
    let at = v2(p.x / 0.182, (p.z + 0.055) / 0.182).length();
    let cord = v2((at - 1.0) * 0.182, (p.y - 0.665 + 0.02 * p.x) * 0.72).length() - 0.021 - 0.004 * (a * 34.0 + p.y * 150.0).sin();
    d = smin(d, cord, 0.006);

    // Cloak: off the shoulders, down the back and over the heel.
    let c = p - v3(0.0, 0.0, -0.15);
    let b = c.x.atan2(-c.z);
    let spread = v2(0.50, 0.40).lerp(v2(0.235, 0.10), smooth(0.0, 1.12, p.y));
    let shell = (v2(c.x, c.z) / spread).length();
    let cloak = (shell - 1.0) * spread.min_element() * 0.8 - (folds(b * 5.6 + 0.3 * (p.y * 3.0).sin(), 5.2) - 0.4) * 0.085 * smooth(1.16, 0.40, p.y);
    let cloak = smax(cloak, p.y - 1.17, 0.05);
    d = smin(d, smax(cloak, p.z - 0.045 + 0.12 * p.y, 0.03), 0.030);

    for s in [-1.0f32, 1.0] {
        let q = v3(p.x * s, p.y, p.z);
        let (sh, el, wr) = (v3(0.19, 1.105, 0.02), v3(0.455, 1.215, -0.030), WRIST);
        // The arm itself, corded with the strain.
        let mut arm = limb(q, sh, el, 0.070, 0.052).min(limb(q, el, wr, 0.050, 0.034));
        arm -= 0.004 * ((q.y - q.x * 0.72) * 130.0).sin() * smooth(0.52, 0.60, q.x);
        // A wide sleeve fallen back along it, and hanging.
        let (ca, cb) = (v3(0.185, 1.105, 0.015), v3(0.575, 1.300, -0.040));
        let h = ((q - ca).dot(cb - ca) / (cb - ca).length_squared()).clamp(0.0, 1.0);
        let c = ca.lerp(cb, h);
        let drop = (c.y - q.y).max(0.0);
        let long = 0.09 + 0.36 * h.powf(1.6);
        let hang = (drop / long).min(1.4);
        let sway = 0.034 * (h * 19.0 + s * 1.3 + drop * 5.0).sin() * smooth(0.2, 1.0, hang);
        let r = 0.082 + 0.008 * h;
        let wide = r * (1.0 - 0.52 * smooth(0.0, 1.0, hang));
        let on = (q - ca).dot((cb - ca).normalize());
        let along = (on - (cb - ca).length()).max(-on).max(0.0);
        let flat = v2((q.z - c.z + sway).abs(), (q.y - c.y).max(0.0)).length().hypot(along);
        let crease = folds(h * 6.5 - drop * 9.0 + s, 3.1) * 0.026 * smooth(0.1, 0.7, hang) + folds(h * 9.0 + (q.z - c.z) * 7.0, 6.0) * 0.010;
        let sleeve = smax(flat - wide - crease + 0.008, drop - long, 0.02);
        // Hollow at the cuff.
        let mouth = smax(flat - wide + 0.020, 0.49 - q.x + 0.25 * drop, 0.02);
        d = smin(d, smax(sleeve, -mouth, 0.01), 0.030);
        d = smin(d, arm, 0.012);
        // Fists.
        let hand = Quat::from_rotation_z(0.80).inverse() * (q - v3(0.758, 1.455, -0.054));
        let mut fist = ellipsoid(hand, Vec3::ZERO, v3(0.050, 0.043, 0.043));
        for k in 0..4 {
            let z = -0.032 + 0.0205 * k as f32;
            fist = smin(fist, limb(hand, v3(0.040, 0.030, z), v3(0.050, -0.018, z), 0.0135, 0.0125), 0.006);
            fist = smin(fist, limb(hand, v3(0.050, -0.018, z), v3(0.012, -0.040, z), 0.0125, 0.0115), 0.006);
        }
        fist = smin(fist, limb(hand, v3(-0.015, -0.020, 0.040), v3(0.050, -0.030, 0.030), 0.015, 0.012), 0.006);
        d = smin(d, fist, 0.012);
    }

    // The short cape of his office, lifted by the arms.
    let lift = 0.955 + 0.42 * (p.x.abs() - 0.10).max(0.0) - 0.05 * smooth(0.12, 0.0, p.x.abs()) * (p.z > 0.0) as u32 as f32;
    let r = v2(0.335, 0.225).lerp(v2(0.085, 0.080), smooth(0.90, 1.235, p.y).powf(0.8));
    let q = v2(p.x, p.z - 0.01);
    let cape = ((q / r).length() - 1.0) * r.min_element() * 0.85 - (folds(a * 4.2, 8.8) - 0.4) * 0.024 * smooth(1.20, 1.0, p.y);
    let cape = smax(smax(cape, lift - p.y, 0.012), p.y - 1.26, 0.02);
    let edge = smax(cape - 0.010, p.y - lift - 0.030, 0.006);
    d = smin(d.min(edge), cape, 0.010);
    // Two bands of a stole, down the front.
    let front = smax(limb(p, v3(0.0, 0.62, -0.06), v3(0.0, 1.05, 0.02), 0.170, 0.165) - 0.030, -p.z, 0.01);
    for s in [-1.0f32, 1.0] {
        let x = (p.x * s - 0.072 - 0.05 * (1.0 - p.y) * 0.4).abs();
        let band = smax(smax(front, x - 0.036, 0.006), (0.70 - p.y).max(p.y - 1.0), 0.006);
        d = d.min(smax(band, -smax(x - 0.026, 0.72 - p.y, 0.003).max(-(front + 0.007)), 0.003));
    }
    (d + noise3(p * 23.0) * 0.0016).max(-p.y)
}

/// The mask as a shape: middle of the face at the origin.
fn mask(p: Vec3) -> f32 {
    let s = p.x.abs();
    let jaw = 1.0 - 0.36 * smooth(0.02, -0.14, p.y);
    let mut d = ellipsoid(p, v3(0.0, 0.0, 0.0), v3(0.093 * jaw, 0.143, 0.076));
    // Brow, long nose, cheekbones, and a mouth that is pleased with itself.
    d = smin(d, limb(v3(s, p.y, p.z), v3(0.012, 0.040, 0.066), v3(0.066, 0.050, 0.038), 0.010, 0.007), 0.020);
    d = smin(d, limb(p, v3(0.0, 0.045, 0.068), v3(0.0, -0.030, 0.092), 0.0075, 0.0115), 0.014);
    d = smin(d, ellipsoid(v3(s, p.y, p.z), v3(0.011, -0.032, 0.080), v3(0.009, 0.007, 0.010)), 0.006);
    d = smin(d, ellipsoid(v3(s, p.y, p.z), v3(0.050, -0.012, 0.046), v3(0.024, 0.016, 0.018)), 0.026);
    let eye = Quat::from_rotation_z(-0.16) * (v3(s, p.y, p.z) - v3(0.040, 0.022, 0.066));
    d = smax(d, -ellipsoid(eye, Vec3::ZERO, v3(0.026, 0.0085, 0.034)), 0.004);
    let curl = -0.066 + 3.2 * s * s;
    d = smin(d, ellipsoid(p, v3(0.0, curl + 0.0065, 0.066), v3(0.026, 0.0065, 0.014)), 0.007);
    d = smin(d, ellipsoid(p, v3(0.0, curl - 0.0085, 0.065), v3(0.020, 0.0075, 0.014)), 0.007);
    let lips = v2(p.y - curl, (p.z - 0.080).min(0.0)).length() - 0.0022;
    d = smax(d, -smax(lips, s - 0.030, 0.002), 0.002);
    smin(d, ellipsoid(p, v3(0.0, -0.112, 0.048), v3(0.022, 0.018, 0.016)), 0.02)
}

fn hood(p: Vec3) -> f32 {
    let q = p - v3(0.0, 0.010, -0.040);
    let round = v2(q.x / 0.86, q.y).length();
    let mut d = ellipsoid(q, Vec3::ZERO, v3(0.138, 0.190, 0.142));
    d = smin(d, limb(p, v3(0.0, 0.10, -0.12), v3(0.0, -0.09, -0.20), 0.075, 0.045), 0.07);
    d = smin(d, limb(p, v3(0.0, -0.10, -0.04), v3(0.0, -0.20, -0.05), 0.110, 0.125), 0.06);
    // Gathers running back from the face.
    d -= (folds(q.y.atan2(q.x.abs()) * 5.0 + q.z * 6.0, 2.0) - 0.4) * 0.011 * smooth(0.06, -0.06, p.z);
    let face = ellipsoid(p, v3(0.0, -0.004, 0.085), v3(0.107, 0.158, 0.120));
    let d = smax(d, -face, 0.016);
    // A rolled edge.
    let rim = v2(face, (p.z - 0.040 + 0.35 * (round - 0.13).abs()).abs()).length() - 0.012;
    smin(d, rim, 0.012)
}

/// Everything at unit size, dyed marble, with gilding on the crown.
pub fn provost(cell: f32) -> Mesh {
    let mut g = Geo::default();
    g.mat(Mat::Marble, [0.98, 0.95, 0.90]);
    sculpt_into(&mut g, v3(-0.92, -0.05, -0.72), v3(0.92, 1.62, 0.72), cell, &body);
    g.place(HEAD, Quat::from_rotation_x(NOD), |g| {
        g.mat(Mat::Marble, [0.98, 0.95, 0.90]);
        sculpt_into(g, v3(-0.19, -0.24, -0.28), v3(0.19, 0.24, 0.14), cell * 0.55, &hood);
        g.mat(Mat::Marble, [1.0, 0.985, 0.95]);
        sculpt_into(g, v3(-0.12, -0.17, -0.09), v3(0.12, 0.17, 0.13), cell * 0.30, &mask);
        g.mat(Mat::Wax, [0.02, 0.018, 0.018]);
        g.boxy(v3(-0.066, 0.008, 0.012), v3(0.066, 0.036, 0.028));
        // Rust, or something like it, from under the eyes.
        g.mat(Mat::Iron, [0.40, 0.15, 0.08]);
        for s in [-1.0f32, 1.0] {
            for (x, l, w) in [(0.030f32, 0.085f32, 0.0024f32), (0.040, 0.128, 0.0034), (0.050, 0.055, 0.0020)] {
                // Felt for from in front. It ends where there is no more face.
                let pts: Vec<Vec3> = (0..12)
                    .map_while(|i| {
                        let y = 0.014 - l * i as f32 / 11.0;
                        let mut q = v3(s * (x + 0.0018 * (i as f32 * 1.1 + x * 90.0).sin()), y, 0.14);
                        for _ in 0..40 {
                            q.z -= mask(q).max(0.0) * 0.8;
                        }
                        (mask(q) < 0.001).then_some(q)
                    })
                    .collect();
                g.sweep(&ngon(6, w, 0.0), &pts, Vec3::Z, false, true);
            }
        }
        crown(g);
    });
    g.mesh
}

fn crown(g: &mut Geo) {
    g.mat(Mat::Gilt, props::BRASS);
    g.place(v3(0.0, 0.118, -0.034), Quat::from_rotation_x(-0.10), |g| {
        g.with(Affine3A::from_scale(v3(1.0, 1.0, 1.03)), |g| {
            let r = 0.136;
            g.lathe(
                &[
                    v2(r - 0.010, -0.020), v2(r + 0.004, -0.022), v2(r + 0.008, -0.018), v2(r + 0.004, -0.013), v2(r + 0.002, -0.010), v2(r + 0.001, 0.012), v2(r + 0.004, 0.016), v2(r + 0.008, 0.021),
                    v2(r + 0.004, 0.026), v2(r - 0.010, 0.025), v2(r - 0.013, 0.0), v2(r - 0.010, -0.020),
                ],
                64,
            );
            let n = 15;
            for i in 0..n {
                let a = TAU * i as f32 / n as f32;
                let front = a.cos() * 0.5 + 0.5;
                let h = (0.075 + 0.135 * front.powf(1.5)) * if i % 2 == 0 { 1.0 } else { 0.66 };
                g.place(v3(a.sin() * r, 0.022, a.cos() * r), Quat::from_rotation_y(a) * Quat::from_rotation_x(0.10), |g| {
                    g.with(Affine3A::from_scale(v3(1.0, 1.0, 0.55)), |g| {
                        g.lathe(&[v2(0.0, 0.0), v2(0.014, 0.0), v2(0.017, 0.006), v2(0.009, 0.014), v2(0.014, h * 0.22), v2(0.0095, h * 0.34), v2(0.0045, h * 0.8), v2(0.0035, h * 0.95), v2(0.0, h)], 12);
                    });
                    g.at(v3(0.0, h, 0.0), |g| g.with(Affine3A::from_scale(Vec3::splat(if i % 2 == 0 { 0.0075 } else { 0.005 })), |g| ball(g, 10)));
                });
                // Stones between them, cut in the same marble.
                let b = a + TAU * 0.5 / n as f32;
                g.mat(Mat::Marble, [0.42, 0.10, 0.09]);
                g.place(v3(b.sin() * (r + 0.002), 0.001, b.cos() * (r + 0.002)), Quat::from_rotation_y(b), |g| g.with(Affine3A::from_scale(v3(0.0085, 0.0075, 0.006)), |g| ball(g, 10)));
                g.mat(Mat::Gilt, props::BRASS);
            }
        });
    });
}
