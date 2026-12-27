//! An angel in marble, chained, one knee down and trying to get up. One wing
//! still pulls. The other is broken and lies where it fell. Carved in a
//! person's own metres, facing +z, feet at the origin, for use much larger.

use crate::geo::*;
use crate::rng::{mix, noise3, smooth, Rng};
use crate::sdf::*;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::FRAC_PI_2;

/// Where the irons go, and which way each limb runs through its own.
pub const WRIST: (Vec3, Vec3) = (v(-0.690, 1.385, -0.050), v(-0.72, 0.70, -0.05));
pub const HAND: (Vec3, Vec3) = (v(0.258, 0.782, 0.282), v(-0.45, -0.55, 0.70));
pub const WING: (Vec3, Vec3) = (v(0.334, 1.715, -0.228), v(0.09, 1.0, 0.08));
pub const LAME: (Vec3, Vec3) = (v(-0.395, 1.045, -0.303), v(-0.38, -0.90, -0.18));
pub const NECK: Vec3 = v(0.004, 1.195, 0.030);
const HEAD: Vec3 = v(0.010, 1.372, 0.108);
/// Chin to hairline.
const FACE: f32 = 0.192;

const STONE: [f32; 3] = [0.98, 0.95, 0.90];

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn bowed() -> Quat {
    Quat::from_rotation_y(0.13) * Quat::from_rotation_x(0.42) * Quat::from_rotation_z(-0.10)
}

/// Folds in hanging cloth, one to each whole step of `t`: rounded crowns with
/// sharp valleys, no two alike. 0 in the valleys, up to 1 on the crowns.
fn folds(t: f32, seed: f32) -> f32 {
    let w = t + 0.34 * (t * 0.93 + seed).sin() + 0.22 * (t * 0.41 + seed * 2.1).sin();
    let k = w.floor();
    let c = 2.0 * (w - k) - 1.0;
    let deep = 0.60 + 0.40 * (k * 2.4 + seed).sin();
    (1.0 - c.abs().powf(2.6)) * deep
}
/// The same with smaller folds riding on the large ones.
fn cloth(t: f32, seed: f32) -> f32 {
    folds(t, seed) + 0.28 * folds(t * 2.3 + 0.7, seed + 3.0)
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

/// A limb with some muscle on it, thickest a third of the way along.
fn flesh(p: Vec3, a: Vec3, b: Vec3, ra: f32, rb: f32, swell: f32) -> f32 {
    let (pa, ba) = (p - a, b - a);
    let h = (pa.dot(ba) / ba.length_squared()).clamp(0.0, 1.0);
    (pa - ba * h).length() - mix(ra, rb, h) - swell * (h * (1.0 - h) * (1.6 - h) * 2.6)
}

fn body(p: Vec3) -> f32 {
    let q = v(p.x.abs(), p.y, p.z);
    let a = p.x.atan2(p.z + 0.03);

    // Skin: ribs, breast, collarbones, shoulder blades, neck.
    let mut skin = limb(p, v(0.0, 0.66, -0.055), v(0.0, 1.03, 0.0), 0.130, 0.136);
    skin = smin(skin, limb(q, v(0.0, 1.085, -0.012), v(0.150, 1.105, -0.004), 0.092, 0.066), 0.07);
    skin = smin(skin, ellipsoid(q, v(0.072, 1.010, 0.088), v(0.078, 0.066, 0.058)), 0.05);
    skin = smin(skin, ellipsoid(q, v(0.092, 1.050, -0.100), v(0.062, 0.090, 0.048)), 0.05);
    skin = smin(skin, limb(q, v(0.020, 1.132, 0.082), v(0.158, 1.158, 0.026), 0.0085, 0.0095), 0.020);
    skin = smin(skin, limb(p, v(0.0, 1.10, -0.020), HEAD + v(0.0, -0.045, -0.035), 0.058, 0.050), 0.045);
    // The cords of the neck, standing out.
    skin = smin(skin, limb(q, v(0.014, 1.140, 0.070), v(0.056, 1.290, 0.052), 0.010, 0.013), 0.020);
    skin = smax(skin, -sphere(p, v(0.0, 1.150, 0.096), 0.016), 0.016);

    // The robe over it, pinned at the shoulders and pulled to the girdle.
    let mut d = limb(p, v(0.0, 0.62, -0.06), v(0.0, 1.04, 0.0), 0.152, 0.150);
    d = smin(d, ellipsoid(q, v(0.072, 1.010, 0.092), v(0.088, 0.074, 0.064)), 0.05);
    d = smin(d, limb(q, v(0.105, 1.06, 0.005), v(0.132, 1.150, 0.004), 0.082, 0.046), 0.05);
    let pin = v(0.128, 1.185, 0.022);
    let fan = (q.x - pin.x).atan2(pin.y - p.y);
    let up = smooth(0.80, 0.98, p.y);
    let pull = mix(cloth(a * 3.6 + (p.y * 9.0).sin() * 0.35, 1.3), folds(fan * 5.2 + 2.0, 3.7), up);
    d -= (pull - 0.45) * mix(0.026, 0.016, up) * smooth(0.64, 0.74, p.y);
    // Bloused out where it is gathered in.
    d -= 0.020 * smooth(0.075, 0.0, (p.y - 0.735).abs());
    // Cut in a loose fall across the breast, and low behind, clear of the wings.
    let neck = if p.z > 0.0 { 1.035 + 0.20 * smooth(0.040, 0.112, q.x) } else { 0.95 + 0.28 * smooth(0.060, 0.120, q.x) };
    let above = p.y - neck;
    d = smax(d, above * 0.8, 0.012);
    let lip = v2(d.max(-0.02) - 0.002, above * 0.8).length() - 0.0085;
    d = smin(d, lip, 0.008);
    d = d.min(skin);
    // The pins.
    d = d.min(ellipsoid(q, v(0.128, 1.172, 0.048), v(0.016, 0.016, 0.011)));

    // Raised thigh, the knee pushing at the cloth, which falls away either side
    // and has ridden up off the shin.
    let (hip, knee, ankle) = (v(0.085, 0.600, -0.02), v(0.176, 0.606, 0.395), v(0.180, 0.110, 0.425));
    let shin = flesh(p, knee, ankle, 0.056, 0.036, 0.012);
    let wrinkle = |a: Vec3, b: Vec3| folds((p - a).dot((b - a).normalize()) * 10.0 + p.x * 9.0 - p.y * 7.0, 6.1) * 0.009;
    d = smin(d, limb(p, hip, knee, 0.114, 0.090) - wrinkle(hip, knee) + 0.004, 0.05);
    let (up, drop, round) = drape(p, hip, knee, 0.105, 0.076, 0.10);
    let up = up - (cloth(round * 12.0 + drop * 0.7, 4.0) - 0.40) * 0.062 * smooth(0.0, 0.16, drop);
    let ridden = 0.20 * smooth(0.30, 0.46, p.z) + 0.10 * smooth(0.10, 0.30, p.x) * smooth(0.1, 0.4, p.z);
    d = smin(d, smax(up, ridden - p.y, 0.02), 0.045);
    // The leg that is down, and its shin along the ground.
    let (seat, low) = (v(-0.075, 0.57, -0.04), v(-0.185, 0.130, 0.235));
    d = smin(d, limb(p, seat, low, 0.120, 0.082) - wrinkle(seat, low) * 1.2 + 0.004, 0.06);
    let (down, drop, round) = drape(p, v(-0.07, 0.57, -0.04), v(-0.185, 0.145, 0.20), 0.120, 0.088, 0.17);
    d = smin(d, down - (cloth(round * 11.0 + p.y * 1.4, 7.7) - 0.40) * 0.056 * smooth(0.0, 0.10, drop + 0.02), 0.045);
    // The robe slung from one knee to the other, in loops.
    let (from, to) = (v(0.150, 0.560, 0.330), v(-0.155, 0.225, 0.215));
    let h = ((p - from).dot(to - from) / (to - from).length_squared()).clamp(0.0, 1.0);
    let sag = 0.13 * h * (1.0 - h) * 4.0;
    let (lap, drop, round) = drape(p + v(0.0, sag * 0.55, 0.0), from, to, 0.046, 0.046, 0.16);
    let loops = folds((p.y + sag * 1.5 + 0.55 * h) * 15.0, 2.2) * 0.75 + folds(round * 9.0 - p.y * 4.0, 1.1) * 0.5;
    d = smin(d, lap - (loops - 0.40) * 0.046 * smooth(-0.01, 0.10, drop), 0.030);
    // Falling behind, over the heel.
    let (tail, drop, round) = drape(p, v(-0.10, 0.52, -0.13), v(0.08, 0.52, -0.13), 0.105, 0.105, 0.36);
    d = smin(d, tail - (cloth(round * 10.0 + drop, 5.2) - 0.40) * 0.072 * smooth(0.0, 0.14, drop), 0.05);
    // Hem, spreading where it meets the floor.
    let foot = p - v(0.0, 0.0, -0.06);
    let out = v2(foot.x / 0.38, foot.z / 0.47).length();
    let hem = (out - 1.0) * 0.38 + smooth(0.0, 0.15, p.y) * 0.24 + (p.y - 0.11).max(0.0) * 0.9 - cloth(foot.x.atan2(foot.z) * 4.8, 0.4) * 0.070;
    let hem = smax(hem, 0.055 - v2(p.x - 0.185, (p.z - 0.62).min(0.0)).length(), 0.03);
    d = smin(d, hem, 0.045);
    d = d.min(shin);
    // Girdle, with its ends hanging.
    let at = v2(p.x / 0.168, (p.z + 0.055) / 0.164).length();
    let cord = v2((at - 1.0) * 0.165, (p.y - 0.665 + 0.02 * p.x) * 0.72).length() - 0.021 - 0.004 * (a * 34.0 + p.y * 150.0).sin();
    d = smin(d, cord, 0.006);
    for (x, y) in [(-0.052f32, 0.400f32), (-0.088, 0.455)] {
        let end = limb(p, v(-0.045, 0.660, 0.128), v(x, y, 0.215), 0.0105, 0.0105) - 0.0022 * (p.y * 190.0 + p.x * 90.0).sin();
        d = smin(d, end.min(ellipsoid(p, v(x, y - 0.016, 0.220), v(0.017, 0.026, 0.017))), 0.004);
    }

    // A bare foot, come forward and set down to push with.
    let heel = v(0.180, 0.040, 0.440);
    d = smin(d, limb(p, v(0.178, 0.120, 0.425), heel, 0.044, 0.042), 0.012);
    d = smin(d, limb(p, heel + v(0.0, 0.028, 0.03), v(0.196, 0.030, 0.575), 0.044, 0.031), 0.025);
    d = smin(d, limb(p, v(0.170, 0.024, 0.560), v(0.222, 0.020, 0.548), 0.026, 0.022), 0.022);
    for k in 0..5 {
        let f = k as f32;
        let (x, z) = (0.168 + 0.0165 * f, 0.578 - 0.0035 * f * f);
        let r = if k == 0 { 0.0150 } else { 0.0108 - 0.0006 * f };
        let (from, to) = (v(x, 0.026, z), v(x + 0.002 * f - 0.002, 0.012, z + 0.046 - 0.004 * f));
        d = smin(d, limb(p, from, to, r, r * 0.95), 0.006);
    }

    arms(p, d)
}

fn arms(p: Vec3, mut d: f32) -> f32 {
    // One dragged up and out by its chain, every cord of it showing.
    let (sh, el, wr) = (v(-0.186, 1.110, 0.000), v(-0.452, 1.222, -0.030), WRIST.0);
    let mut arm = ellipsoid(p, v(-0.196, 1.118, 0.0), v(0.072, 0.070, 0.066));
    arm = smin(arm, flesh(p, sh, el, 0.050, 0.037, 0.021), 0.03);
    arm = smin(arm, flesh(p, el, wr, 0.038, 0.026, 0.019), 0.018);
    arm = smin(arm, limb(p, v(-0.30, 1.132, 0.022), v(-0.40, 1.176, 0.004), 0.026, 0.018), 0.020);
    arm = smin(arm, sphere(p, el + v(-0.006, -0.014, -0.022), 0.022), 0.02);
    arm = smin(arm, limb(p, v(-0.560, 1.290, -0.012), WRIST.0 + v(0.02, -0.012, 0.024), 0.008, 0.006), 0.010);
    d = smin(d, arm, 0.016);
    let hand = Quat::from_rotation_z(0.80).inverse() * (v(-p.x, p.y, p.z) - v(0.742, 1.439, -0.053));
    let mut fist = ellipsoid(hand, Vec3::ZERO, v(0.048, 0.041, 0.041));
    fist = smin(fist, limb(p, WRIST.0, v(-0.735, 1.430, -0.053), 0.026, 0.030), 0.014);
    for k in 0..4 {
        let z = -0.032 + 0.0205 * k as f32;
        fist = smin(fist, limb(hand, v(0.040, 0.030, z), v(0.050, -0.018, z), 0.0130, 0.0120), 0.004);
        fist = smin(fist, limb(hand, v(0.050, -0.018, z), v(0.012, -0.040, z), 0.0120, 0.0110), 0.004);
    }
    fist = smin(fist, limb(hand, v(-0.015, -0.020, 0.040), v(0.050, -0.030, 0.030), 0.014, 0.0115), 0.005);
    d = smin(d, fist, 0.014);

    // The other bearing down on the raised knee.
    let (sh, el, wr) = (v(0.186, 1.106, 0.004), v(0.386, 0.932, 0.090), HAND.0);
    let mut arm = ellipsoid(p, v(0.200, 1.108, 0.004), v(0.070, 0.074, 0.068));
    arm = smin(arm, flesh(p, sh, el, 0.050, 0.038, 0.021), 0.03);
    arm = smin(arm, flesh(p, el, wr, 0.040, 0.026, 0.020), 0.018);
    arm = smin(arm, sphere(p, el + v(0.016, -0.014, -0.016), 0.024), 0.02);
    d = smin(d, arm, 0.016);
    let p = p + v(0.0, 0.012, 0.0);
    let palm = v(0.214, 0.733, 0.352);
    let mut hand = limb(p, wr, palm, 0.027, 0.030);
    hand = smin(hand, limb(p, v(0.180, 0.736, 0.372), v(0.250, 0.728, 0.372), 0.021, 0.019), 0.020);
    for k in 0..4 {
        let x = 0.171 + 0.0265 * k as f32;
        let far = 0.004 * (k as f32 - 1.3).powi(2);
        let (a, b, c) = (v(x, 0.744, 0.384), v(x - 0.003, 0.733 - far, 0.440 - far), v(x - 0.004, 0.692, 0.486 - 2.0 * far));
        hand = smin(hand, limb(p, a, b, 0.0145, 0.0125), 0.006);
        hand = smin(hand, limb(p, b, c, 0.0128, 0.0095), 0.004);
    }
    hand = smin(hand, limb(p, v(0.186, 0.742, 0.330), v(0.136, 0.728, 0.366), 0.017, 0.013), 0.010);
    hand = smin(hand, limb(p, v(0.136, 0.728, 0.366), v(0.114, 0.704, 0.398), 0.013, 0.010), 0.004);
    d = smin(d, hand, 0.007);
    let p = p - v(0.0, 0.012, 0.0);
    (d + noise3(p * 23.0) * 0.0014).max(-p.y)
}

/// The angel's own face, eyes shut. Chin at the origin, hairline at y = 1.
fn face(p: Vec3) -> f32 {
    let q = v(p.x.abs(), p.y, p.z);
    let mut d = ellipsoid(q, v(0.0, 0.690, -0.090), v(0.352, 0.440, 0.400));
    d = smin(d, ellipsoid(q, v(0.0, 0.350, 0.010), v(0.272, 0.320, 0.262)), 0.15);
    d = smin(d, ellipsoid(q, v(0.0, 0.075, 0.170), v(0.080, 0.062, 0.068)), 0.12);
    d = smin(d, ellipsoid(q, v(0.0, 0.900, 0.110), v(0.240, 0.150, 0.150)), 0.12);
    // Sockets, brows drawn up in the middle, and lids closed over the eyes.
    d = smax(d, -ellipsoid(q, v(0.142, 0.575, 0.392), v(0.112, 0.068, 0.106)), 0.07);
    d = smin(d, limb(q, v(0.040, 0.690, 0.292), v(0.225, 0.662, 0.196), 0.021, 0.013), 0.050);
    d = smin(d, ellipsoid(q, v(0.142, 0.556, 0.222), v(0.086, 0.062, 0.066)), 0.024);
    let t = (q.x - 0.142) / 0.088;
    let lash = v2(p.y - 0.534 - 0.020 * t * t, (p.z - 0.268 + 0.052 * t * t).min(0.0)).length() - 0.0055;
    d = smax(d, -lash.max(t.abs() * 0.088 - 0.086), 0.007);
    // Nose.
    d = smin(d, limb(q, v(0.0, 0.650, 0.290), v(0.0, 0.405, 0.372), 0.020, 0.026), 0.050);
    d = smin(d, ellipsoid(q, v(0.032, 0.388, 0.336), v(0.021, 0.021, 0.034)), 0.026);
    d = smax(d, -ellipsoid(q, v(0.018, 0.366, 0.362), v(0.010, 0.012, 0.016)), 0.010);
    d = smin(d, ellipsoid(q, v(0.196, 0.448, 0.150), v(0.094, 0.070, 0.098)), 0.11);
    // Lips a little apart, turned down at the ends.
    d = smin(d, ellipsoid(q, v(0.0, 0.262, 0.262), v(0.076, 0.024, 0.040)), 0.030);
    d = smin(d, ellipsoid(q, v(0.0, 0.208, 0.254), v(0.058, 0.027, 0.042)), 0.030);
    let bow = p.y - 0.236 + 1.9 * q.x * q.x;
    let shut = v2(bow, (p.z - 0.278 + 3.0 * q.x * q.x).min(0.0)).length() - 0.0080 * smooth(0.095, 0.02, q.x);
    d = smax(d, -shut.max(q.x - 0.084), 0.008);
    d
}

/// Long hair, parted in the middle: cap, face-framing locks, and the fall of it
/// behind. In the body's own space.
fn hair(p: Vec3) -> f32 {
    let q = bowed().inverse() * (p - HEAD) / FACE + v(0.0, 0.5, 0.0);
    let ax = q.x.abs();
    // Swept from the parting down over the temples in ropes.
    let side = q.z * 8.5 + 1.5 * (q.y * 3.1 + 0.6).sin() + 1.3 * ax;
    let run = mix(q.x * 9.0 + 0.5 * (q.y * 4.0).sin() - 5.0, side, smooth(-0.42, -0.12, q.z));
    let rope = folds(run, 1.0) * 0.040 + folds(run * 3.1 + 0.4, 2.2) * 0.016;
    let mut cap = ellipsoid(q, v(0.0, 0.735, -0.120), v(0.435, 0.500, 0.475)) - rope + 0.020;
    cap = smax(cap, (0.016 - ax * 0.7 - (-0.30 - q.z).max(0.0) * 0.3).min(cap + 0.045), 0.015);
    cap = smax(cap, -ellipsoid(q, v(0.0, 0.440, 0.420), v(0.318, 0.555, 0.480)), 0.05);
    let mut d = cap * FACE;
    // Locks, hanging straight down whichever way the head is held.
    let root = |x: f32, y: f32, z: f32| HEAD + bowed() * ((v(x, y, z) - v(0.0, 0.5, 0.0)) * FACE);
    const LOCKS: [(f32, f32, f32, f32, f32, f32); 11] = [
        (-0.355, 0.60, 0.16, 0.30, 0.021, 0.0), (-0.400, 0.52, 0.02, 0.36, 0.024, 1.3), (-0.400, 0.50, -0.14, 0.26, 0.025, 2.1), (-0.350, 0.45, -0.30, 0.31, 0.027, 0.7),
        (0.355, 0.60, 0.16, 0.24, 0.020, 2.6), (0.400, 0.52, 0.02, 0.33, 0.024, 0.4), (0.400, 0.50, -0.14, 0.28, 0.025, 1.7), (0.350, 0.45, -0.30, 0.33, 0.027, 2.9),
        (-0.18, 0.40, -0.44, 0.36, 0.034, 1.1), (0.0, 0.40, -0.48, 0.40, 0.036, 0.2), (0.18, 0.40, -0.44, 0.34, 0.034, 2.4),
    ];
    for (x, y, z, long, r, seed) in LOCKS {
        let top = root(x, y, z);
        let t = ((top.y - p.y) / long).clamp(0.0, 1.0);
        // Out over the shoulder or down the back, waving as it goes.
        let back = z < -0.4;
        let give = smooth(0.15, 0.75, t);
        let lie = if back { v(0.10 * x, 0.0, -0.105) } else { v(x.signum() * 0.012, 0.0, 0.055 + 0.10 * z) };
        let sway = v((t * 8.5 + seed).sin(), 0.0, (t * 7.3 + seed * 1.7).cos()) * 0.011 * smooth(0.0, 0.3, t);
        let c = v(top.x, p.y.clamp(top.y - long, top.y), top.z) + lie * give + sway;
        let w = r * (1.0 - 0.80 * t.powf(1.7)) * (0.75 + 0.25 * smooth(0.0, 0.2, t));
        let e = p - c;
        let twist = e.z.atan2(e.x) * 3.0 + p.y * 62.0 + seed;
        d = smin(d, (e.length() - w * (1.0 + 0.16 * twist.sin())) * 0.8, 0.008);
    }
    d
}

/// A curved surface through a grid of points, `w` to a row, solid from `out`.
fn skin(g: &mut Geo, w: usize, at: &[Vec3], out: f32) {
    let h = at.len() / w;
    g.sheet(w - 1, h - 1, |i, j| {
        let k = |i: usize, j: usize| at[j * w + i];
        let across = k((i + 1).min(w - 1), j) - k(i.saturating_sub(1), j);
        let along = k(i, (j + 1).min(h - 1)) - k(i, j.saturating_sub(1));
        (k(i, j), (across.cross(along) * out).normalize_or(Vec3::Y), v2(0.0, 0.0))
    });
}

/// One feather, how it lies and what has happened to it.
#[derive(Clone, Copy)]
struct Feather {
    root: Vec3,
    dir: Vec3,
    /// The way its face is turned.
    out: Vec3,
    long: f32,
    wide: f32,
    /// Bends back from its face, or forward if negative, over its length.
    curl: f32,
    /// Snapped this far along.
    snap: Option<f32>,
    /// Rows and columns of facets.
    fine: (usize, usize),
}

/// Carved as a carver would: a raised quill, two vanes with the barbs cut in,
/// a split or two where they have parted. Lies down on `floor` if it gets there.
fn feather(g: &mut Geo, f: Feather, floor: f32, rng: &mut Rng) {
    let (n, half) = f.fine;
    let cols = half * 2 + 1;
    let mut p = f.root;
    let mut d = f.dir.normalize();
    let mut o = (f.out - d * f.out.dot(d)).normalize();
    let splits: Vec<(f32, f32, f32)> = (0..if n > 16 { 3 } else { 1 }).map(|_| (rng.range(0.25, 0.9), if rng.f() < 0.35 { -1.0 } else { 1.0 }, rng.range(0.12, 0.45))).collect();
    let (mut front, mut back) = (vec![], vec![]);
    for j in 0..=n {
        let t = j as f32 / n as f32;
        // Quill, then vanes, then a blunt tip.
        let body = smooth(0.0, 0.16, t).powf(0.7) * mix(0.86, 1.0, smooth(0.1, 0.6, t));
        let tip = if t > 0.72 { (1.0 - ((t - 0.72) / 0.28).powi(2)).max(0.0).sqrt() } else { 1.0 };
        let side = d.cross(o);
        for i in 0..cols {
            let u = i as f32 / half as f32 - 1.0;
            let mut w = f.wide * if u < 0.0 { 0.42 } else { 0.58 };
            w = w * body * tip + 0.0016;
            for &(at, s, deep) in &splits {
                let k = (t - at) / 0.075;
                if s * u > 0.0 && (0.0..1.0).contains(&k) {
                    w *= 1.0 - deep * (1.0 - k);
                }
            }
            let quill = 0.055 * f.wide * (-(u * 5.5).powi(2)).exp() * (1.0 - 0.7 * t);
            let barbs = 0.010 * f.wide * ((t * f.long / f.wide * 7.0 + u.abs() * 2.2) * 6.283).sin() * (u.abs() * 3.0).min(1.0) * (n > 16) as u32 as f32;
            let flat = (1.0 - u * u).max(0.0);
            // The vanes droop a little to either side of the quill.
            let droop = -0.10 * f.wide * u * u * body;
            let c = p + side * (u * w);
            front.push(c + o * (droop + flat.sqrt() * 0.030 * f.wide + quill + barbs * flat.sqrt()));
            back.push(c + o * (droop - flat.sqrt() * 0.030 * f.wide - quill * 0.6));
        }
        let mut turn = f.curl / n as f32 * (0.4 + 1.2 * t);
        if f.snap.is_some_and(|s| t <= s && t + 1.0 / n as f32 > s) {
            turn += 0.62;
        }
        let r = Quat::from_axis_angle(side, -turn);
        (d, o) = (r * d, r * o);
        // Down on the stone: slide along it.
        let lift = floor + 0.014 + 0.05 * f.wide;
        if p.y + d.y * f.long / n as f32 <= lift && d.y < 0.0 {
            let along = v(d.x, 0.0, d.z).normalize_or(v(0.0, 0.0, -1.0));
            let k = Quat::from_rotation_arc(d, d.lerp(along, 0.75).normalize());
            (d, o) = (k * d, k * o);
        }
        p += d * f.long / n as f32;
        p.y = p.y.max(lift);
    }
    skin(g, cols, &front, 1.0);
    // The small ones lie on others: a plain back will do.
    if n > 16 {
        skin(g, cols, &back, -1.0);
    } else {
        let plain: Vec<Vec3> = back.chunks(cols).flat_map(|r| [r[0], r[half], r[cols - 1]]).collect();
        skin(g, 3, &plain, -1.0);
    }
}

/// A wing laid out along its bones: shoulder, elbow, wrist and the end of the hand.
struct Wing {
    bones: [Vec3; 4],
    /// The way it faces.
    out: Vec3,
}

impl Wing {
    /// `k` runs from 0 at the shoulder to 3 at the end of the hand.
    fn along(&self, k: f32) -> Vec3 {
        let i = (k as usize).min(2);
        self.bones[i].lerp(self.bones[i + 1], k - i as f32)
    }

    /// The arm of it, bare bone and muscle under the feathers.
    fn arm(&self, g: &mut Geo, cell: f32) {
        let b = self.bones;
        let (lo, hi) = b.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
        let f = |p: Vec3| {
            let d = smin(limb(p, b[0], b[1], 0.058, 0.040), limb(p, b[1], b[2], 0.040, 0.032), 0.03);
            smin(d, limb(p, b[2], b[3], 0.032, 0.012), 0.03)
        };
        sculpt_into(g, lo - 0.08, hi + 0.08, cell, &f);
    }

    /// Small feathers over the arm and the roots of the great ones, laid like
    /// slates, on both faces and round the leading edge.
    fn coverts(&self, g: &mut Geo, way: &dyn Fn(f32) -> Vec3, floor: f32, rng: &mut Rng) {
        // From the lowest course up, each lapping the one below: how far out
        // from the bone, how far proud of it, how far round it, long and wide.
        const COURSES: [(f32, f32, f32, f32, f32); 7] = [
            (0.050, 0.020, 0.0, 0.175, 0.052), (0.034, 0.031, 0.0, 0.125, 0.044), (0.016, 0.040, 0.0, 0.094, 0.037), (0.0, 0.046, 0.10, 0.078, 0.034), (0.0, 0.046, 0.55, 0.070, 0.031), (0.0, 0.046, 1.00, 0.064, 0.029),
            (0.0, 0.046, 1.45, 0.060, 0.028),
        ];
        let reach: f32 = (0..3).map(|i| self.bones[i].distance(self.bones[i + 1])).sum();
        for face in [1.0f32, -1.0] {
            for (row, (off, lift, round, long, wide)) in COURSES.into_iter().enumerate() {
                let n = (reach / (wide * 0.60)) as usize;
                for i in 0..n {
                    let k = 0.10 + 2.88 * (i as f32 + 0.5 * (row % 2) as f32) / n as f32;
                    let thick = if k < 1.0 { mix(1.32, 0.95, k) } else { mix(0.95, 0.42, smooth(1.6, 3.0, k)) };
                    // Away from the bone, square to it, on the great feathers' side.
                    let bone = (self.along((k + 0.3).min(3.0)) - self.along((k - 0.3).max(0.0))).normalize();
                    let way = way(k);
                    let trail = (way - bone * way.dot(bone)).normalize();
                    let out = self.out * face * round.cos() - trail * round.sin();
                    let dir = way + v(rng.range(-0.06, 0.06), rng.range(-0.06, 0.06), 0.0);
                    let dir = dir - out * dir.dot(out) - out * 0.10;
                    let root = self.along(k) + trail * off * thick + out * lift * thick;
                    let f = Feather { root, dir, out, long: long * rng.range(0.92, 1.10), wide, curl: 0.10, snap: None, fine: (8, 2) };
                    feather(g, f, floor, rng);
                }
            }
        }
    }
}

/// Everything at unit size.
pub fn angel(cell: f32) -> Mesh {
    let mut g = Geo::default();
    g.mat(Mat::Marble, STONE);
    // Finer above the girdle, where there is skin to see.
    const WAIST: f32 = 0.660;
    sculpt_into(&mut g, v(-0.50, -0.05, -0.62), v(0.52, WAIST + 0.03, 0.70), cell, &|p| body(p).max(p.y - WAIST - 0.006));
    sculpt_into(&mut g, v(-0.86, WAIST - 0.03, -0.30), v(0.48, 1.56, 0.56), cell * 0.62, &|p| body(p).max(WAIST - 0.006 - p.y));
    g.place(HEAD, bowed(), |g| {
        g.with(Affine3A::from_scale(Vec3::splat(FACE)) * Affine3A::from_translation(v(0.0, -0.5, 0.0)), |g| {
            let front = |p: Vec3| face(p).max(-0.25 - p.z);
            sculpt_into(g, v(-0.42, -0.06, -0.30), v(0.42, 1.18, 0.46), cell * 1.35, &front);
        });
    });
    sculpt_into(&mut g, v(-0.17, 0.90, -0.24), v(0.17, 1.56, 0.30), cell * 0.52, &hair);

    let first = g.mesh.verts.len();
    let mut rng = Rng::new(0xA17);
    raised(&mut g, cell, &mut rng);
    broken(&mut g, cell, &mut rng);
    fallen(&mut g, &mut rng);
    for v in &mut g.mesh.verts[first..] {
        v.mat |= FROM_SIDES;
    }
    // With a polish on it the robe looks like melting wax by candlelight.
    for v in &mut g.mesh.verts {
        v.mat |= DULL;
    }
    g.mesh
}

const GREAT: (usize, usize) = (40, 5);

/// The wing that still pulls, hauled up against its iron.
fn raised(g: &mut Geo, cell: f32, rng: &mut Rng) {
    let away = v(0.86, 0.0, -0.51);
    let w = Wing { bones: [v(0.092, 1.085, -0.110), v(0.292, 1.365, -0.255), WING.0, v(0.378, 1.985, -0.205)], out: v(0.51, 0.0, 0.86) };
    // Straight up is 0; quarter turn is straight out.
    let at = |deg: f32| (Vec3::Y * deg.to_radians().cos() + away * deg.to_radians().sin()).normalize();
    w.arm(g, cell * 0.7);
    for i in 0..12 {
        let t = i as f32 / 11.0;
        if i == 7 {
            continue; // gone
        }
        let deg = mix(-7.0, 74.0, t.powf(0.92)) + rng.range(-1.5, 1.5);
        let f = Feather {
            root: w.along(3.0 - 0.92 * t) + w.out * (0.0035 * (i as f32 - 6.0) - 0.010),
            dir: at(deg),
            out: Quat::from_axis_angle(at(deg), 0.16) * w.out,
            long: mix(0.60, 0.43, t),
            wide: 0.074,
            curl: mix(0.42, 0.22, t),
            snap: (i == 3).then_some(0.58),
            fine: GREAT,
        };
        feather(g, f, -9.0, rng);
    }
    for i in 0..13 {
        let t = i as f32 / 12.0;
        if i == 8 {
            continue;
        }
        let deg = mix(80.0, 132.0, t) + rng.range(-2.0, 2.0);
        let f = Feather {
            root: w.along(2.06 - 1.12 * t) + w.out * (0.0035 * (i as f32 - 6.0) - 0.012),
            dir: at(deg),
            out: Quat::from_axis_angle(at(deg), 0.14) * w.out,
            long: mix(0.42, 0.37, t),
            wide: 0.070,
            curl: 0.26,
            snap: None,
            fine: GREAT,
        };
        feather(g, f, -9.0, rng);
    }
    for i in 0..6 {
        let t = i as f32 / 5.0;
        let deg = mix(136.0, 166.0, t);
        let f = Feather { root: w.along(0.92 - 0.72 * t) + w.out * (0.003 * i as f32 - 0.014), dir: at(deg), out: w.out, long: mix(0.36, 0.28, t), wide: 0.062, curl: 0.12, snap: None, fine: GREAT };
        feather(g, f, -9.0, rng);
    }
    let way = |k: f32| at(if k > 2.0 { mix(62.0, 14.0, k - 2.0) } else { mix(150.0, 66.0, k * 0.5) });
    w.coverts(g, &way, -9.0, rng);
}

/// The other, broken below the elbow and hanging by what is left.
fn broken(g: &mut Geo, cell: f32, rng: &mut Rng) {
    let away = v(-0.72, 0.0, -0.69);
    let w = Wing { bones: [v(-0.092, 1.085, -0.110), v(-0.345, 1.175, -0.270), v(-0.455, 0.860, -0.345), v(-0.400, 0.680, -0.420)], out: v(-0.69, 0.0, 0.72) };
    // Straight down is 0.
    let at = |deg: f32| (Vec3::NEG_Y * deg.to_radians().cos() + away * deg.to_radians().sin()).normalize();
    w.arm(g, cell * 0.7);
    for i in 0..10 {
        let t = i as f32 / 9.0;
        if i == 2 || i == 7 {
            continue;
        }
        let deg = mix(-17.0, 15.0, t) + rng.range(-6.0, 6.0);
        let f = Feather {
            root: w.along(3.0 - 0.95 * t) + w.out * (0.004 * (i as f32 - 5.0) - 0.008),
            dir: at(deg) + v(0.0, 0.0, rng.range(-0.10, 0.06)),
            out: Quat::from_axis_angle(at(deg), rng.range(-0.25, 0.35)) * w.out,
            long: mix(0.58, 0.46, t),
            wide: 0.074,
            curl: rng.range(-0.15, 0.35),
            snap: (i == 8).then_some(0.60),
            fine: GREAT,
        };
        feather(g, f, 0.0, rng);
    }
    for i in 0..12 {
        let t = i as f32 / 11.0;
        if i == 4 || i == 5 {
            continue; // torn out, where it broke
        }
        let deg = mix(16.0, 4.0, t) + rng.range(-5.0, 5.0);
        let f = Feather {
            root: w.along(2.0 - 1.1 * t) + w.out * (0.0035 * (i as f32 - 6.0) - 0.010),
            dir: at(deg),
            out: Quat::from_axis_angle(at(deg), rng.range(-0.12, 0.22)) * w.out,
            long: mix(0.42, 0.40, t),
            wide: 0.070,
            curl: rng.range(0.05, 0.30),
            snap: (i == 9).then_some(0.55),
            fine: GREAT,
        };
        feather(g, f, 0.0, rng);
    }
    for i in 0..6 {
        let t = i as f32 / 5.0;
        let f = Feather { root: w.along(0.88 - 0.7 * t) + w.out * (0.003 * i as f32 - 0.012), dir: at(mix(2.0, -10.0, t)), out: w.out, long: mix(0.38, 0.30, t), wide: 0.062, curl: 0.10, snap: None, fine: GREAT };
        feather(g, f, 0.0, rng);
    }
    let way = |k: f32| at(mix(-6.0, 12.0, (k / 2.0).min(1.0)) - 18.0 * (k - 2.0).max(0.0));
    w.coverts(g, &way, 0.0, rng);
}

/// What has come out of it, lying about its knees.
fn fallen(g: &mut Geo, rng: &mut Rng) {
    for (x, z, yaw, long) in [(-0.36f32, 0.36f32, 0.5f32, 0.30f32), (-0.22, 0.52, 2.2, 0.24), (0.02, 0.60, 1.2, 0.33), (0.38, 0.20, 3.6, 0.27), (0.36, -0.38, 5.2, 0.31), (0.05, -0.56, 1.9, 0.26), (-0.44, 0.10, 0.1, 0.22)] {
        let dir = v(yaw.sin(), 0.02, yaw.cos());
        let f = Feather { root: v(x, 0.012, z) - dir * long * 0.5, dir, out: v(0.0, 1.0, rng.range(-0.15, 0.15)), long, wide: 0.064, curl: rng.range(-0.30, 0.10), snap: None, fine: GREAT };
        feather(g, f, -0.004, rng);
    }
}
