//! What a library is furnished with: books by the thousand, the cases they
//! stand in, ladders, globes, railings, doors and the odd loose page.

use super::gothic::{self, shade, Tint};
use super::{figures, props};
use crate::geo::*;
use crate::rng::Rng;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const OAK: Tint = [0.47, 0.325, 0.235];

/// Leather and vellum, as they come off a binder's bench.
const BINDINGS: [Tint; 12] = [
    [0.30, 0.17, 0.10], [0.24, 0.13, 0.09], [0.38, 0.23, 0.13], [0.33, 0.09, 0.07], [0.22, 0.07, 0.07], [0.10, 0.13, 0.22],
    [0.09, 0.17, 0.13], [0.15, 0.14, 0.13], [0.55, 0.45, 0.30], [0.46, 0.32, 0.17], [0.19, 0.15, 0.24], [0.62, 0.54, 0.40],
];

/// One book standing with its spine towards +z: foot of the spine's middle at
/// the origin. `plain` leaves off what nobody could see from the floor.
fn book(g: &mut Geo, w: f32, h: f32, d: f32, tint: Tint, plain: bool) {
    let r = (w * 0.22).min(0.008);
    let (a, b) = (w * 0.5, w * 0.28);
    g.mat(Mat::Leather, tint);
    let sp = [v2(-a, -r), v2(-b, 0.0), v2(b, 0.0), v2(a, -r)];
    g.sheet(3, 1, |i, j| {
        let n = [v3(-0.75, 0.0, 0.66), v3(-0.25, 0.0, 0.97), v3(0.25, 0.0, 0.97), v3(0.75, 0.0, 0.66)][i];
        (v3(sp[i].x, h * j as f32, sp[i].y), n, v2(sp[i].x, h * j as f32))
    });
    g.quad(v3(a, 0.0, -r), v3(a, 0.0, -d), v3(a, h, -d), v3(a, h, -r));
    g.quad(v3(-a, 0.0, -d), v3(-a, 0.0, -r), v3(-a, h, -r), v3(-a, h, -d));
    if plain {
        return;
    }
    // The tops of the leaves, a little below the boards.
    g.mat(Mat::Paper, [0.62, 0.55, 0.43]);
    g.quad(v3(-a, h, -r), v3(a, h, -r), v3(a, h, -d), v3(-a, h, -d));
    // Gilt bands.
    g.mat(Mat::Gilt, [0.66, 0.50, 0.26]);
    for y in [0.16f32, 0.80] {
        let y = h * y;
        g.quad(v3(-b, y, 0.0009), v3(b, y, 0.0009), v3(b, y + 0.006, 0.0009), v3(-b, y + 0.006, 0.0009));
    }
}

/// Books along a shelf from x0 to x1, spines at z = 0, up to `h` tall.
fn shelf(g: &mut Geo, r: &mut Rng, x0: f32, x1: f32, h: f32, d: f32, plain: bool) {
    let mut x = x0 + 0.01;
    while x < x1 - 0.05 {
        // Sets, singles, gaps, and piles lying down.
        let kind = r.f();
        if kind < 0.05 {
            x += r.range(0.05, 0.16);
            continue;
        }
        if kind < 0.11 && !plain && x1 - x > 0.34 {
            let mut y = 0.0;
            let l = r.range(0.22, 0.29);
            for _ in 0..2 + r.int(3) {
                let t = r.range(0.028, 0.055);
                if y + t > h - 0.03 {
                    break;
                }
                g.mat(Mat::Leather, shade(BINDINGS[r.int(12)], r.range(0.8, 1.15)));
                g.boxy(v3(x, y, -d + 0.02 + r.f() * 0.02), v3(x + l - r.f() * 0.03, y + t, -r.f() * 0.02));
                y += t;
            }
            x += l + 0.012;
            continue;
        }
        let n = if kind < 0.42 { 3 + r.int(7) } else { 1 };
        let big = if plain { 1.7 } else { 1.0 };
        let (w, bh, bd) = (r.range(0.024, 0.058) * big, r.range(0.62, 0.93) * h, d * r.range(0.72, 0.96));
        let tint = shade(BINDINGS[r.int(12)], r.range(0.75, 1.2));
        for _ in 0..n {
            if x + w > x1 {
                return;
            }
            let back = r.f() * 0.018;
            g.at(v3(x + w * 0.5, 0.0, -back), |g| book(g, w - 0.001, bh * if n > 1 { 1.0 } else { r.range(0.97, 1.03) }, bd, tint, plain));
            x += w;
        }
        // The last of a row leans on its neighbours.
        if n == 1 && !plain && r.chance(0.10) && x + 0.12 < x1 {
            let lean = r.range(0.14, 0.26);
            let (w, bh) = (r.range(0.026, 0.045), r.range(0.6, 0.8) * h);
            g.place(v3(x + bh * lean.sin() + w * 0.6, 0.0, 0.0), Quat::from_rotation_z(lean), |g| book(g, w, bh, bd, shade(BINDINGS[r.int(12)], 1.0), false));
            x += bh * lean.sin() + w * 1.8;
        }
    }
}

/// How deep a case is, front to back.
pub const DEEP: f32 = 0.42;

/// A run of bookcases with its back to z = 0, facing +z, from x0 to x1 and `h`
/// high. Wood goes into `g`, books into `lib`, both under the same pose.
/// `high` is how far the foot stands above whoever looks at it.
pub fn cases(g: &mut Geo, lib: &mut Geo, x0: f32, x1: f32, h: f32, high: f32, seed: u64) {
    let mut r = Rng::new(seed);
    let n = ((x1 - x0) / 1.30).round().max(1.0) as usize;
    let w = (x1 - x0) / n as f32;
    let (foot, head) = (0.34, 0.30);
    g.mat(Mat::Panel, shade(OAK, 0.62));
    g.boxy(v3(x0 + 0.004, 0.0, 0.0), v3(x1 - 0.004, h - 0.02, 0.05));
    g.mat(Mat::Panel, OAK);
    g.bevel(v3(x0, 0.0, 0.0), v3(x1, foot, DEEP + 0.05), 0.012);
    // Cornice.
    g.bevel(v3(x0, h - head, 0.0), v3(x1, h - 0.10, DEEP + 0.005), 0.008);
    g.bevel(v3(x0, h - 0.12, 0.0), v3(x1, h - 0.05, DEEP + 0.07), 0.018);
    g.bevel(v3(x0, h - 0.06, 0.0), v3(x1, h, DEEP + 0.12), 0.014);
    g.mat(Mat::Frieze, [0.60, 0.45, 0.24]);
    g.frieze(v3(x0 + 0.012, h - head + 0.03, DEEP + 0.007), v3(x1 - 0.012, h - head + 0.03, DEEP + 0.007), Vec3::Y, 0.13, 1);
    let rows = ((h - foot - head) / 0.375).floor().max(1.0) as usize;
    let pitch = (h - foot - head) / rows as f32;
    for i in 0..=n {
        let x = x0 + w * i as f32;
        g.mat(Mat::Panel, shade(OAK, 1.12));
        let e = 0.040;
        g.bevel(v3((x - e).max(x0 + 0.002), foot - 0.01, 0.0), v3((x + e).min(x1 - 0.002), h - head + 0.01, DEEP + 0.018), 0.010);
    }
    for i in 0..n {
        let (a, b) = (x0 + w * i as f32 + 0.04, x0 + w * (i + 1) as f32 - 0.04);
        g.mat(Mat::Panel, shade(OAK, 1.1));
        g.bevel(v3(a + 0.10, 0.07, DEEP + 0.04), v3(b - 0.10, foot - 0.07, DEEP + 0.062), 0.010);
        for k in 0..rows {
            let y = foot + pitch * k as f32;
            if k > 0 {
                g.mat(Mat::Panel, shade(OAK, 0.94));
                g.boxy(v3(a, y - 0.026, 0.05), v3(b, y, DEEP - 0.012));
            }
            let up = high + y;
            lib.at(v3(0.0, y, DEEP - 0.045), |g| shelf(g, &mut r, a, b, pitch - 0.05, DEEP - 0.11, up > 2.9));
        }
    }
}

/// A ladder from `foot` to `head`, both the middles of its ends.
pub fn ladder(g: &mut Geo, foot: Vec3, head: Vec3, w: f32) {
    let up = (head - foot).normalize();
    let side = Vec3::Y.cross(head - foot).normalize_or(Vec3::X);
    g.mat(Mat::Panel, shade(OAK, 1.35));
    let out = side.cross(up);
    for s in [-1.0f32, 1.0] {
        let sec = [v2(-0.02, -0.035), v2(0.02, -0.035), v2(0.02, 0.035), v2(-0.02, 0.035)];
        g.sweep(&sec, &[foot + side * s * w * 0.5, head + side * s * w * 0.42], out, false, true);
    }
    let n = (foot.distance(head) / 0.29) as usize;
    for k in 1..n {
        let t = k as f32 / n as f32;
        let (c, h) = (foot.lerp(head, t), w * (0.5 - 0.08 * t));
        g.bar(c - side * h, c + side * h, 0.015, 0.015, 7);
    }
    g.mat(Mat::Gilt, props::BRASS);
    for s in [-1.0f32, 1.0] {
        g.at(head + side * s * w * 0.42, |g| g.with(Affine3A::from_scale(Vec3::splat(0.032)), |g| figures::ball(g, 10)));
    }
}

/// Railing along a line of posts, standing on it.
pub fn railing(g: &mut Geo, at: &[Vec3], closed: bool) {
    let h = 1.02;
    let mut spindle = Geo::default();
    spindle.mat(Mat::Gilt, shade(props::BRASS, 0.72));
    spindle.lathe(&[v2(0.016, 0.09), v2(0.010, 0.16), v2(0.020, 0.30), v2(0.024, 0.38), v2(0.012, 0.50), v2(0.010, 0.74), v2(0.017, 0.80), v2(0.010, 0.85), v2(0.012, h - 0.06)], 7);
    let mut post = Geo::default();
    post.mat(Mat::Panel, shade(OAK, 1.1));
    post.bevel(v3(-0.065, -0.02, -0.065), v3(0.065, h + 0.02, 0.065), 0.014);
    post.bevel(v3(-0.085, h + 0.02, -0.085), v3(0.085, h + 0.06, 0.085), 0.016);
    post.mat(Mat::Gilt, props::BRASS);
    post.at(v3(0.0, h + 0.115, 0.0), |g| g.with(Affine3A::from_scale(Vec3::splat(0.060)), |g| figures::ball(g, 12)));
    let n = at.len();
    let m = if closed { n } else { n - 1 };
    for p in at {
        g.at(*p, |g| g.add(&post.mesh));
    }
    for i in 0..m {
        let (a, b) = (at[i], at[(i + 1) % n]);
        let l = a.distance(b);
        g.mat(Mat::Panel, shade(OAK, 1.2));
        let up = Vec3::Y;
        let hand = [v2(-0.045, -0.045), v2(0.045, -0.045), v2(0.052, 0.0), v2(0.035, 0.035), v2(0.0, 0.045), v2(-0.035, 0.035), v2(-0.052, 0.0)];
        g.sweep(&hand, &[a + up * (h - 0.03), b + up * (h - 0.03)], up, false, false);
        g.sweep(&[v2(-0.04, 0.02), v2(0.04, 0.02), v2(0.04, 0.09), v2(-0.04, 0.09)], &[a, b], up, false, false);
        let k = (l / 0.165).round().max(1.0) as usize;
        for j in 1..k {
            g.at(a.lerp(b, j as f32 / k as f32), |g| g.add(&spindle.mesh));
        }
    }
}

/// A turned oak post with a square foot and a carved head, `h` high.
pub fn post(g: &mut Geo, r: f32, h: f32) {
    g.mat(Mat::Panel, shade(OAK, 0.95));
    g.bevel(v3(-r * 1.7, 0.0, -r * 1.7), v3(r * 1.7, 0.42, r * 1.7), 0.02);
    g.bevel(v3(-r * 1.9, 0.0, -r * 1.9), v3(r * 1.9, 0.14, r * 1.9), 0.02);
    g.lathe(
        &[
            v2(r * 1.55, 0.42), v2(r * 1.6, 0.47), v2(r * 1.3, 0.52), v2(r * 1.1, 0.56), v2(r * 1.25, 0.62), v2(r * 0.98, 0.70), v2(r * 1.12, 1.05), v2(r * 1.05, 1.18),
            v2(r * 1.25, 1.22), v2(r * 1.25, 1.27), v2(r * 0.95, 1.32), v2(r * 0.82, h - r * 3.4), v2(r * 1.0, h - r * 3.2), v2(r * 0.85, h - r * 3.0),
        ],
        18,
    );
    g.at(v3(0.0, h - r * 3.05, 0.0), |g| gothic::capital(g, r * 0.86, r * 1.75, r * 2.9, 8, [0.60, 0.44, 0.30]));
    g.mat(Mat::Panel, shade(OAK, 1.05));
    g.bevel(v3(-r * 1.9, h - r * 0.6, -r * 1.9), v3(r * 1.9, h, r * 1.9), 0.02);
}

/// A great globe in a four-legged cradle. `r` is the ball's.
pub fn globe(g: &mut Geo, r: f32, sky: bool) {
    let c = v3(0.0, r * 1.55, 0.0);
    g.place(c, Quat::from_rotation_z(0.41), |g| {
        g.with(Affine3A::from_scale(Vec3::splat(r)), |g| {
            if sky { g.mat(Mat::Firmament, [0.9, 0.95, 1.1]) } else { g.mat(Mat::Leather, [0.55, 0.46, 0.33]) };
            figures::ball(g, 40);
        });
        if !sky {
            // Land, in darker leather, raised a hair.
            let mut n = Rng::new(9);
            for _ in 0..15 {
                let d = v3(n.s(), n.s() * 0.8, n.s()).normalize();
                let q = Quat::from_rotation_arc(Vec3::Y, d);
                let (k, sz) = (7 + n.int(5), n.range(0.16, 0.42));
                g.mat(Mat::Leather, [[0.30, 0.24, 0.14], [0.36, 0.22, 0.12], [0.20, 0.24, 0.15]][n.int(3)]);
                let rim: Vec<Vec3> = (0..k * 2).map(|i| {
                    let a = TAU * i as f32 / (k * 2) as f32;
                    let s = sz * n.range(0.55, 1.1);
                    (q * v3(a.cos() * s, 1.0, a.sin() * s)).normalize() * r * 1.004
                }).collect();
                for i in 0..rim.len() {
                    let (a, b) = (rim[i], rim[(i + 1) % rim.len()]);
                    let m = d * r * 1.004;
                    let (am, bm) = (((a + m) * 0.5).normalize() * r * 1.004, ((b + m) * 0.5).normalize() * r * 1.004);
                    g.tri(m, bm, am);
                    g.quad(am, bm, b, a);
                }
            }
        }
        // Meridian and axle.
        g.mat(Mat::Gilt, props::BRASS);
        let ring: Vec<Vec3> = (0..48).map(|i| { let a = TAU * i as f32 / 48.0; v3(a.cos(), a.sin(), 0.0) * r * 1.09 }).collect();
        g.sweep(&[v2(-0.012, -0.03), v2(0.012, -0.03), v2(0.012, 0.03), v2(-0.012, 0.03)], &ring, Vec3::Z, true, false);
        for s in [-1.0f32, 1.0] {
            g.bar(v3(0.0, s * r * 0.98, 0.0), v3(0.0, s * r * 1.16, 0.0), 0.02, 0.014, 8);
        }
    });
    // Horizon ring, legs and a stretcher.
    g.mat(Mat::Panel, shade(OAK, 1.15));
    g.at(v3(0.0, c.y, 0.0), |g| g.lathe(&[v2(r * 1.13, -0.035), v2(r * 1.38, -0.035), v2(r * 1.42, 0.0), v2(r * 1.38, 0.035), v2(r * 1.13, 0.035), v2(r * 1.13, -0.035)], 40));
    for k in 0..4 {
        let a = TAU * (k as f32 + 0.5) / 4.0;
        let o = v3(a.cos(), 0.0, a.sin()) * r * 1.26;
        g.at(o, |g| g.lathe(&[v2(0.0, 0.0), v2(0.05, 0.0), v2(0.06, 0.05), v2(0.035, 0.12), v2(0.05, 0.30), v2(0.055, c.y * 0.55), v2(0.032, c.y * 0.62), v2(0.05, c.y * 0.72), v2(0.045, c.y - 0.03)], 12));
        g.bar(o + Vec3::Y * 0.22, v3(0.0, 0.22, 0.0), 0.024, 0.024, 8);
    }
    g.at(v3(0.0, 0.0, 0.0), |g| g.lathe(&[v2(0.0, 0.16), v2(0.07, 0.17), v2(0.09, 0.23), v2(0.05, 0.30), v2(0.03, c.y - r * 1.12), v2(0.0, c.y - r * 1.10)], 14));
}

/// A closed door leaf, panelled on both faces, hinged at the origin and
/// reaching along +x (or -x for `s` = -1), for half of the opening `o`.
pub fn leaf(o: Hole, s: f32, tint: Tint) -> Mesh {
    let mut g = Geo::default();
    let w = o.w * 0.5 + 0.05;
    let top = move |x: f32| {
        let u = ((x * s - w).abs() / (o.w * 0.5)).min(1.0);
        let r = (1.0 + o.rise * o.rise) * 0.5;
        let q = u + r - 1.0;
        let y = if o.rise > 1.0 { (r * r - q * q).max(0.0).sqrt() } else { o.rise * (1.0 - u * u).max(0.0).sqrt() };
        o.spring + y * o.w * 0.5 + 0.04
    };
    let (x0, x1) = if s > 0.0 { (0.0, w - 0.003) } else { (-w + 0.003, 0.0) };
    g.mat(Mat::Panel, shade(tint, 0.85));
    g.wall_top(x0, x1, 0.012, 0.07, &[], &top, 12);
    if s > 0.0 {
        g.mat(Mat::Panel, tint);
        for z in [-1.0f32, 1.0] {
            g.bevel(v3(w - 0.035, 0.02, (z * 0.045).min(z * 0.07)), v3(w + 0.035, top(w) - 0.02, (z * 0.045).max(z * 0.07)), 0.008);
        }
    }
    for z in [-1.0f32, 1.0] {
        g.with(Affine3A::from_scale(v3(1.0, 1.0, z)), |g| {
            g.mat(Mat::Panel, shade(tint, 1.15));
            for x in [x0 + 0.07, x1 - 0.07] {
                let h = top(x - 0.06).min(top(x + 0.06)) - 0.08;
                g.bevel(v3(x - 0.06, 0.03, 0.025), v3(x + 0.06, h, 0.055), 0.010);
            }
            let rows = ((o.spring + 0.1) / 0.72).round() as usize;
            for k in 0..=rows {
                let y = 0.03 + (o.spring - 0.10) * k as f32 / rows as f32;
                g.bevel(v3(x0 + 0.12, y, 0.025), v3(x1 - 0.12, y + 0.12, 0.052), 0.010);
                if k < rows {
                    let y1 = 0.03 + (o.spring - 0.10) * (k + 1) as f32 / rows as f32;
                    g.bevel(v3(x0 + 0.19, y + 0.18, 0.02), v3(x1 - 0.19, y1 - 0.06, 0.047), 0.014);
                }
            }
            g.mat(Mat::Gilt, props::BRASS);
            g.at(v3(s * (w - 0.10), 1.06, 0.055), |g| g.with(Affine3A::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, 0.0), v2(0.034, 0.0), v2(0.030, 0.008), v2(0.012, 0.014), v2(0.012, 0.030), v2(0.030, 0.044), v2(0.028, 0.062), v2(0.0, 0.070)], 14)));
        });
    }
    g.mesh
}

/// Loose leaves on the floor or a table, never quite flat, `n` of them within
/// `lo..hi` where `ok` says there is room.
pub fn litter(g: &mut Geo, seed: u64, n: usize, lo: Vec2, hi: Vec2, y: f32, ok: &dyn Fn(Vec2) -> bool) {
    let mut r = Rng::new(seed);
    let mut k = 0;
    for _ in 0..n * 8 {
        let p = v2(r.range(lo.x, hi.x), r.range(lo.y, hi.y));
        if !ok(p) {
            continue;
        }
        let (w, l) = (r.range(0.095, 0.12), r.range(0.14, 0.17));
        let curl = r.range(0.004, 0.022);
        g.mat(Mat::Paper, shade([0.86, 0.80, 0.66], r.range(0.85, 1.1)));
        g.place(v3(p.x, y + 0.002 + 0.0007 * (k % 5) as f32, p.y), Quat::from_rotation_y(r.f() * TAU), |g| {
            g.sheet(4, 1, |i, j| {
                let t = i as f32 / 4.0 * 2.0 - 1.0;
                (v3(t * w, curl * t.abs().powi(3), if j == 0 { l } else { -l }), v3(-0.25 * t * curl * 40.0, 1.0, 0.0).normalize(), v2(t * w, j as f32 * l * 2.0))
            });
            g.mat(Mat::Ash, [0.16, 0.14, 0.14]);
            for q in 0..7 {
                let z = -l * 0.7 + l * 0.22 * q as f32;
                let e = w * (0.55 + 0.2 * ((q * 5 + k) % 4) as f32 / 4.0);
                g.quad(v3(-w * 0.72, 0.0022, z + 0.002), v3(e, 0.0022, z + 0.002), v3(e, 0.0022, z - 0.002), v3(-w * 0.72, 0.0022, z - 0.002));
            }
        });
        k += 1;
        if k == n {
            return;
        }
    }
}

/// A closed book lying on its side.
pub fn lying(g: &mut Geo, w: f32, l: f32, t: f32, tint: Tint) {
    g.mat(Mat::Leather, tint);
    g.bevel(v3(-w * 0.5, 0.0, -l * 0.5), v3(w * 0.5, 0.007, l * 0.5), 0.002);
    g.bevel(v3(-w * 0.5, t - 0.007, -l * 0.5), v3(w * 0.5, t, l * 0.5), 0.002);
    g.boxy(v3(-w * 0.5, 0.004, -l * 0.5), v3(-w * 0.5 + 0.008, t - 0.004, l * 0.5));
    g.mat(Mat::Paper, [0.80, 0.72, 0.57]);
    g.boxy(v3(-w * 0.5 + 0.008, 0.006, -l * 0.5 + 0.006), v3(w * 0.5 - 0.008, t - 0.006, l * 0.5 - 0.006));
}

/// A book to pick up, about its own middle.
pub fn loose_book(tint: Tint) -> (Mesh, Vec3) {
    let mut g = Geo::default();
    let (w, l, t) = (0.18, 0.25, 0.05);
    g.at(v3(0.0, -t * 0.5, 0.0), |g| lying(g, w, l, t, tint));
    (g.mesh, v3(w, t, l) * 0.5)
}

/// An iron weight with a ring in the top, about its own middle, `r` across.
pub fn weight(r: f32, h: f32) -> Mesh {
    let mut g = Geo::default();
    g.at(v3(0.0, -h * 0.5, 0.0), |g| {
        g.mat(Mat::Iron, [0.27, 0.25, 0.24]);
        g.lathe(&[v2(0.0, 0.0), v2(r * 0.94, 0.0), v2(r, h * 0.05), v2(r, h * 0.62), v2(r * 0.94, h * 0.68), v2(r * 0.55, h * 0.74), v2(r * 0.42, h * 0.80), v2(0.0, h * 0.82)], 24);
        let ring: Vec<Vec3> = (0..18).map(|i| { let a = TAU * i as f32 / 18.0; v3(a.cos() * r * 0.34, h * 0.88 + a.sin() * h * 0.12, 0.0) }).collect();
        g.sweep(&ngon(8, r * 0.085, 0.0), &ring, Vec3::Z, true, false);
        g.mat(Mat::Gilt, shade(props::BRASS, 0.8));
        g.lathe(&[v2(r * 1.001, h * 0.28), v2(r * 1.02, h * 0.29), v2(r * 1.02, h * 0.42), v2(r * 1.001, h * 0.43)], 24);
    });
    g.mesh
}

/// A tall brass lamp stand with a glass-less burner. Returns the flame's height.
pub fn lamp(g: &mut Geo, h: f32) -> f32 {
    let brass = shade(props::BRASS, 0.92);
    g.mat(Mat::Gilt, brass);
    for k in 0..3 {
        g.turn(TAU * k as f32 / 3.0, |g| {
            let p = [v3(0.0, 0.16, 0.0), v3(0.0, 0.20, 0.09), v3(0.0, 0.10, 0.17), v3(0.0, 0.025, 0.21)];
            g.sweep(&ngon(8, 0.018, 0.0), &p, Vec3::X, false, true);
            g.at(v3(0.0, 0.025, 0.215), |g| g.with(Affine3A::from_scale(Vec3::splat(0.027)), |g| figures::ball(g, 8)));
        });
    }
    g.lathe(
        &[
            v2(0.0, 0.10), v2(0.035, 0.12), v2(0.045, 0.18), v2(0.020, 0.25), v2(0.017, h * 0.44), v2(0.034, h * 0.47), v2(0.034, h * 0.50), v2(0.017, h * 0.53), v2(0.015, h - 0.22),
            v2(0.045, h - 0.17), v2(0.115, h - 0.13), v2(0.125, h - 0.09), v2(0.100, h - 0.06), v2(0.030, h - 0.045), v2(0.024, h), v2(0.012, h + 0.004), v2(0.0, h),
        ],
        20,
    );
    // Three wires that would carry a shade.
    for k in 0..3 {
        let a = TAU * k as f32 / 3.0;
        let d = v3(a.cos(), 0.0, a.sin());
        g.sweep(&ngon(5, 0.004, 0.0), &[d * 0.10 + Vec3::Y * (h - 0.07), d * 0.125 + Vec3::Y * (h + 0.06), d * 0.10 + Vec3::Y * (h + 0.20)], d.cross(Vec3::Y), false, true);
    }
    let ring: Vec<Vec3> = (0..20).map(|i| { let a = TAU * i as f32 / 20.0; v3(a.cos() * 0.10, h + 0.20, a.sin() * 0.10) }).collect();
    g.sweep(&ngon(6, 0.006, 0.0), &ring, Vec3::Y, true, false);
    h + 0.055
}

/// A brass arm on a wall that faces +z, with a small oil lamp on the end of it.
/// Returns where the flame is.
pub fn sconce(g: &mut Geo) -> Vec3 {
    g.mat(Mat::Gilt, shade(props::BRASS, 0.9));
    g.place(Vec3::ZERO, Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.02), v2(0.075, -0.02), v2(0.075, 0.008), v2(0.050, 0.020), v2(0.020, 0.035), v2(0.0, 0.040)], 20));
    let p: Vec<Vec3> = (0..=10).map(|i| { let t = i as f32 / 10.0; v3(0.0, -0.10 * (PI * t).sin() + 0.04 * t, 0.02 + 0.24 * t) }).collect();
    g.sweep(&ngon(8, 0.012, 0.0), &p, Vec3::X, false, true);
    g.at(v3(0.0, 0.04, 0.26), |g| g.lathe(&[v2(0.0, -0.03), v2(0.030, -0.02), v2(0.060, 0.0), v2(0.066, 0.03), v2(0.050, 0.055), v2(0.022, 0.065), v2(0.018, 0.095), v2(0.0, 0.095)], 18));
    let ring: Vec<Vec3> = (0..16).map(|i| { let a = TAU * i as f32 / 16.0; v3(a.cos() * 0.055, 0.105, 0.26 + a.sin() * 0.055) }).collect();
    g.sweep(&ngon(6, 0.005, 0.0), &ring, Vec3::Y, true, false);
    v3(0.0, 0.19, 0.26)
}

/// A bench without a back, `w` long.
pub fn bench(g: &mut Geo, w: f32) {
    g.mat(Mat::Panel, shade(OAK, 1.1));
    g.bevel(v3(-w * 0.5, 0.41, -0.16), v3(w * 0.5, 0.46, 0.16), 0.012);
    for s in [-1.0f32, 1.0] {
        let x = s * (w * 0.5 - 0.20);
        g.bevel(v3(x - 0.03, 0.0, -0.13), v3(x + 0.03, 0.41, 0.13), 0.010);
        g.bevel(v3(x - 0.035, 0.0, -0.17), v3(x + 0.035, 0.05, 0.17), 0.010);
    }
    g.bar(v3(-w * 0.5 + 0.20, 0.16, 0.0), v3(w * 0.5 - 0.20, 0.16, 0.0), 0.022, 0.022, 8);
}

/// A reading table, `w` long by `d`, with turned legs and a brass gallery.
pub fn reading_table(g: &mut Geo, w: f32, d: f32) {
    let h = 0.78;
    g.mat(Mat::Panel, shade(OAK, 1.12));
    g.bevel(v3(-w * 0.5, h - 0.05, -d * 0.5), v3(w * 0.5, h, d * 0.5), 0.014);
    g.bevel(v3(-w * 0.5 + 0.07, h - 0.17, -d * 0.5 + 0.07), v3(w * 0.5 - 0.07, h - 0.05, d * 0.5 - 0.07), 0.008);
    let n = if w > 2.4 { 3 } else { 2 };
    for i in 0..n {
        for s in [-1.0f32, 1.0] {
            let x = -w * 0.5 + 0.14 + (w - 0.28) * i as f32 / (n - 1) as f32;
            g.at(v3(x, 0.0, s * (d * 0.5 - 0.14)), |g| {
                g.lathe(&[v2(0.0, 0.0), v2(0.035, 0.0), v2(0.052, 0.045), v2(0.030, 0.09), v2(0.045, 0.16), v2(0.062, 0.34), v2(0.034, 0.44), v2(0.052, 0.48), v2(0.034, 0.53), v2(0.050, 0.60), v2(0.0, 0.62)], 12);
                g.bevel(v3(-0.055, 0.59, -0.055), v3(0.055, h - 0.05, 0.055), 0.008);
            });
        }
    }
    g.bar(v3(-w * 0.5 + 0.14, 0.13, 0.0), v3(w * 0.5 - 0.14, 0.13, 0.0), 0.028, 0.028, 8);
    for i in 0..n {
        let x = -w * 0.5 + 0.14 + (w - 0.28) * i as f32 / (n - 1) as f32;
        g.bar(v3(x, 0.13, -d * 0.5 + 0.14), v3(x, 0.13, d * 0.5 - 0.14), 0.024, 0.024, 8);
    }
    // Leather let into the top.
    g.mat(Mat::Leather, [0.10, 0.17, 0.13]);
    g.boxy(v3(-w * 0.5 + 0.10, h - 0.01, -d * 0.5 + 0.10), v3(w * 0.5 - 0.10, h + 0.0015, d * 0.5 - 0.10));
}

/// A round clock face of radius `r` in the plane z = 0, facing +z, stopped.
pub fn clock(g: &mut Geo, r: f32, hour: f32, minute: f32) {
    g.with(Affine3A::from_rotation_x(FRAC_PI_2), |g| {
        g.mat(Mat::Panel, shade(OAK, 0.8));
        g.lathe(&[v2(r * 1.02, -0.05), v2(r * 1.16, -0.05), v2(r * 1.18, 0.06), v2(r * 1.10, 0.14), v2(r * 1.03, 0.10), v2(r * 0.99, 0.04)], 72);
        g.mat(Mat::Gilt, props::BRASS);
        g.lathe(&[v2(r * 0.99, 0.02), v2(r * 1.02, 0.09), v2(r * 0.985, 0.12), v2(r * 0.95, 0.06), v2(r * 0.95, 0.02)], 72);
        g.mat(Mat::Firmament, [0.75, 0.85, 1.05]);
        g.lathe(&[v2(r * 0.97, 0.024), v2(0.0, 0.026)], 48);
        g.mat(Mat::Plaster, [0.80, 0.76, 0.66]);
        g.lathe(&[v2(r * 0.95, 0.030), v2(r * 0.93, 0.040), v2(r * 0.68, 0.040), v2(r * 0.66, 0.030)], 72);
    });
    g.mat(Mat::Ash, [0.08, 0.07, 0.07]);
    for k in 0..60 {
        let big = k % 5 == 0;
        g.place(v3(0.0, 0.0, 0.0405), Quat::from_rotation_z(-TAU * k as f32 / 60.0), |g| {
            let (w, a) = if big { (0.014, 0.875) } else { (0.006, 0.900) };
            g.quad(v3(-w * r, a * r, 0.0), v3(w * r, a * r, 0.0), v3(w * r, 0.925 * r, 0.0), v3(-w * r, 0.925 * r, 0.0));
        });
    }
    for (turn, len, w, z) in [(hour / 12.0, 0.58, 0.050, 0.085), (minute / 60.0, 0.86, 0.034, 0.12)] {
        g.mat(Mat::Iron, [0.10, 0.10, 0.11]);
        g.place(v3(0.0, 0.0, z), Quat::from_rotation_z(-TAU * turn), |g| {
            let (l, w) = (len * r, w * r);
            let sec = |k: f32| [v2(-w * k, -0.010), v2(w * k, -0.010), v2(w * k, 0.010), v2(-w * k, 0.010)];
            let at = [-0.24f32, 0.0, 0.62, 0.74, 0.84, 1.0];
            let wide = [0.9f32, 0.55, 0.42, 1.5, 0.9, 0.05];
            g.loft(6, Vec3::Z, false, true, 4, |i| v3(0.0, at[i] * l, 0.0), |i, q| sec(wide[i])[q]);
        });
    }
    g.mat(Mat::Gilt, props::BRASS);
    g.bar(v3(0.0, 0.0, 0.0), v3(0.0, 0.0, 0.13), r * 0.022, r * 0.022, 10);
    g.at(v3(0.0, 0.0, 0.12), |g| g.with(Affine3A::from_scale(v3(r * 0.055, r * 0.055, 0.04)), |g| figures::ball(g, 14)));
}

/// Paints one star with `n` points, flat in the plane z = 0.
pub fn star(g: &mut Geo, r: f32, n: usize) {
    for i in 0..n {
        let a = |k: f32| Vec2::from_angle(FRAC_PI_2 + PI * k / n as f32);
        let i = 2.0 * i as f32;
        let (l, t, q) = (a(i - 1.0) * r * 0.42, a(i) * r, a(i + 1.0) * r * 0.42);
        g.quad(Vec3::ZERO, l.extend(0.0), t.extend(0.0), q.extend(0.0));
    }
}
