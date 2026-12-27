//! His emblem: a tall gilt crown over a smooth mask with dark eye slits, a
//! green veil on either side, and rust running down from the eyes.
//!
//! The face is a real one, drawn long and emptied of expression, the way a
//! death mask is. Anything that smiles, points or bulges makes it a toy.

use super::figures::ball;
use super::props::BRASS;
use crate::geo::*;
use crate::rng::{mix, noise3, smooth};
use crate::sdf::*;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::PI;

/// Chin to hairline of the face, when the whole emblem is one unit tall.
const FACE: f32 = 0.50;
const CHIN: f32 = 0.085;

/// How open an eye is at `x` along it, from -1 to 1.
fn lens(x: f32) -> f32 {
    (1.0 - x * x).max(0.0)
}

/// Below 0 inside an eye slit, looking straight at the face. Long, level and
/// nearly shut; the outer corner a shade lower than the inner.
fn slit(p: Vec3) -> f32 {
    let q = v2(p.x.abs() - 0.142, p.y - 0.578);
    let t = q.x / 0.094;
    let y = q.y + 0.003 * t + 0.003 * t * t;
    (y.abs() - 0.0150 * lens(t)).max(q.x.abs() - 0.094)
}

/// The face, chin at the origin and hairline at y = 1, facing +z.
fn face(p: Vec3) -> f32 {
    let q = v3(p.x.abs(), p.y, p.z);
    // Skull, jaw and chin.
    let mut d = ellipsoid(q, v3(0.0, 0.660, -0.020), v3(0.335, 0.430, 0.300));
    d = smin(d, ellipsoid(q, v3(0.0, 0.345, -0.010), v3(0.250, 0.338, 0.262)), 0.14);
    d = smin(d, ellipsoid(q, v3(0.0, 0.072, 0.140), v3(0.080, 0.056, 0.062)), 0.13);
    // Eye sockets under a straight brow, and the closed balls of the eyes.
    d = smax(d, -ellipsoid(q, v3(0.140, 0.588, 0.345), v3(0.125, 0.066, 0.104)), 0.06);
    d = smin(d, limb(q, v3(0.034, 0.652, 0.252), v3(0.250, 0.690, 0.138), 0.026, 0.013), 0.050);
    d = smin(d, ellipsoid(q, v3(0.142, 0.576, 0.180), v3(0.102, 0.056, 0.064)), 0.030);
    // Nose: long, narrow and straight.
    d = smin(d, limb(q, v3(0.0, 0.650, 0.258), v3(0.0, 0.400, 0.322), 0.018, 0.022), 0.060);
    d = smin(d, ellipsoid(q, v3(0.0, 0.392, 0.326), v3(0.019, 0.017, 0.024)), 0.024);
    d = smin(d, ellipsoid(q, v3(0.031, 0.386, 0.284), v3(0.015, 0.017, 0.032)), 0.024);
    // Cheekbones, with the face gone hollow beneath them.
    d = smin(d, ellipsoid(q, v3(0.200, 0.482, 0.120), v3(0.090, 0.055, 0.100)), 0.12);
    d = smax(d, -ellipsoid(q, v3(0.268, 0.285, 0.232), v3(0.095, 0.160, 0.092)), 0.17);
    // A mouth, shut, and level from one end to the other.
    d = smin(d, ellipsoid(q, v3(0.0, 0.232, 0.222), v3(0.086, 0.018, 0.036)), 0.040);
    d = smin(d, ellipsoid(q, v3(0.0, 0.196, 0.220), v3(0.062, 0.020, 0.036)), 0.040);
    let shut = v2(p.y - 0.2150 + 0.25 * q.x * q.x, (p.z - 0.254 + 2.2 * q.x * q.x).min(0.0)).length() - 0.0042;
    d = smax(d, -shut.max(q.x - 0.092), 0.007);
    smax(d, -smax(slit(p), 0.10 - p.z, 0.01), 0.006)
}

/// What has run down from the eyes: 0 clean, 1 all rust.
fn rust(p: Vec3) -> f32 {
    let mut r = 0.0f32;
    // Where each starts along the eye, how far it got, and how wide it is.
    for (x, l, w) in [(-0.052f32, 0.17f32, 0.0065f32), (-0.022, 0.52, 0.0125), (0.020, 0.30, 0.0085), (0.044, 0.40, 0.0100), (0.070, 0.13, 0.0060)] {
        for s in [-1.0f32, 1.0] {
            // No two alike, on one side or the other.
            let l = l * (1.0 + 0.22 * s * (x * 90.0).sin());
            let t = (0.566 - p.y) / l;
            if !(0.0..1.0).contains(&t) {
                continue;
            }
            let wander = 0.012 * (noise3(v3(x * 40.0, p.y * 7.0, s * 3.0)) - 0.5);
            let wide = w * (1.0 - 0.75 * t.powf(1.6)) * (0.75 + 0.5 * noise3(v3(p.y * 26.0, x * 50.0, s)));
            let off = (p.x - s * (0.142 + x * (1.0 - 0.20 * t)) - wander).abs();
            r = r.max(smooth(wide * 1.9, wide * 0.7, off) * (1.0 - 0.45 * t));
        }
    }
    // Gathered along the lower lid.
    let q = v2(p.x.abs() - 0.142, p.y - 0.560);
    r.max(0.8 * smooth(0.024, 0.0, q.y.abs()) * lens(q.x / 0.088)) * smooth(0.10, 0.16, p.z)
}

/// Heavy cloth down one side, gathered under the crown and falling past the
/// chin in a few broad pleats, each lapped over the next. `u` goes across it
/// from the face outwards, `t` from top to bottom, for the side where x > 0.
fn veil(u: f32, t: f32, s: f32) -> Vec3 {
    let inner = mix(0.215, 0.262, smooth(0.0, 0.40, t)) - 0.115 * smooth(0.45, 1.0, t);
    let outer = mix(0.318, 0.600, t.powf(0.80)) + 0.012 * (t * 6.0 + s).sin();
    let w = u * 3.4 + 0.20 * (u * 5.0 + s * 1.3).sin() + 0.10 * (t * 3.0 + s * 2.0).sin() * u;
    let (k, c) = (w.floor(), w - w.floor());
    // Out slowly across the pleat, then sharply back under its own edge.
    let lap = smooth(0.0, 0.30, c) * (0.72 + 0.28 * c) * smooth(1.0, 0.84, c);
    let deep = mix(0.030, 0.095, smooth(0.0, 0.8, t)) * (0.80 + 0.20 * (k * 2.3 + s * 1.7).sin());
    let ends = smooth(0.0, 0.05, u) * smooth(1.0, 0.93, u);
    let hem = -0.215 + 0.050 * u + 0.050 * (1.0 - c) * smooth(0.0, 0.1, c) + 0.022 * (k * 1.9 + s).sin();
    v3(
        s * (mix(inner, outer, u) + 0.018 * t * smooth(0.55, 0.9, c) * smooth(1.0, 0.9, c)),
        mix(0.98, hem, t),
        0.040 + 0.045 * smooth(0.0, 0.5, t) * (1.0 - u * u) + lap * deep * ends,
    )
}

fn hang(g: &mut Geo, s: f32) {
    let (nu, nv) = (72, 36);
    let at = |i: f32, j: f32| veil(i / nu as f32, j / nv as f32, s);
    let facing = |i: usize, j: usize| {
        let (i, j) = (i as f32, j as f32);
        let n = (at((i + 0.12).min(nu as f32), j) - at((i - 0.12).max(0.0), j)).cross(at(i, (j - 0.5).max(0.0)) - at(i, (j + 0.5).min(nv as f32)));
        (n * s).normalize_or(Vec3::Z)
    };
    let thick = v3(0.0, 0.0, -0.016);
    let first = g.mesh.verts.len();
    g.sheet(nu, nv, |i, j| (at(i as f32, j as f32), facing(i, j), v2(i as f32 * 0.05, j as f32 * 0.2)));
    g.sheet(nu, nv, |i, j| (at(i as f32, j as f32) + thick, -facing(i, j), v2(i as f32 * 0.05, j as f32 * 0.2)));
    // A gilt border along the bottom, woven in.
    for (k, v) in g.mesh.verts[first..].iter_mut().enumerate() {
        let j = (k / (nu + 1)) % (nv + 1);
        if j == nv - 1 || j == nv - 2 {
            for (c, t) in v.color.iter_mut().zip([0.27f32, 0.185, 0.065]) {
                *c = (t * 255.0) as u8;
            }
        }
    }
    let edge = |g: &mut Geo, n: usize, p: &dyn Fn(f32) -> Vec3, out: Vec3| {
        for k in 0..n {
            let (a, b) = (p(k as f32), p(k as f32 + 1.0));
            if (b - a).cross(thick).dot(out) > 0.0 { g.quad(a, b, b + thick, a + thick) } else { g.quad(b, a, a + thick, b + thick) }
        }
    };
    edge(g, nu, &|k| at(k, nv as f32), Vec3::NEG_Y);
    edge(g, nv, &|k| at(0.0, k), Vec3::NEG_X * s);
    edge(g, nv, &|k| at(nu as f32, k), Vec3::X * s);
}

/// One unit tall and standing on y = 0. `cell` is how fine the carving is.
pub fn emblem(g: &mut Geo, cell: f32) {
    mask(g, cell, true, (Mat::Wax, [0.008, 0.007, 0.008]));
}

/// The same, with or without its veils, and with something behind the eyes.
pub fn mask(g: &mut Geo, cell: f32, veiled: bool, within: (Mat, [f32; 3])) {
    g.place(v3(0.0, CHIN, 0.0), Quat::IDENTITY, |g| {
        g.with(Affine3A::from_scale(Vec3::splat(FACE)), |g| {
            let cell = cell / FACE;
            // The mask is a shell: a gilt edge all round, and nothing behind.
            let mask = |p: Vec3| smax(face(p), 0.030 - p.z, 0.010);
            let mut m = sculpt(v3(-0.40, -0.06, -0.02), v3(0.40, 1.12, 0.42), cell, Mat::Marble, [1.0; 3], &mask);
            for v in &mut m.verts {
                let p = v.p();
                let r = rust(p);
                let dark = smooth(0.004, -0.004, slit(p)) * smooth(0.0, -0.012, face(v3(p.x, 0.548, p.z)).min(p.z - 0.225));
                // Old ivory, dirty in the hollows where no one wipes it.
                let near = |d: f32| (face(p + v.n() * d) / d).clamp(0.0, 1.0);
                let ivory = (0.90 + 0.10 * noise3(p * 6.0)) * mix(0.30, 1.0, near(0.045) * near(0.12)).min(1.0);
                for (c, (a, b)) in v.color.iter_mut().zip([(0.60 * ivory, 0.20), (0.545 * ivory, 0.050), (0.45 * ivory, 0.024)]) {
                    *c = (mix(mix(a, b, r), 0.012, dark) * 255.0) as u8;
                }
                if veiled {
                    v.mat |= FROM_SIDES;
                } else {
                    // Out in all weathers, and never wiped.
                    v.mat |= DULL;
                    v.color = [0, 1, 2, 3].map(|k| if k < 3 { (v.color[k] as f32 * [0.60, 0.62, 0.62][k]) as u8 } else { v.color[k] });
                }
            }
            g.add(&m);
            g.mat(within.0, within.1);
            g.boxy(v3(-0.25, 0.545, 0.06), v3(0.25, 0.62, 0.115));
            g.mat(Mat::Gilt, BRASS);
            let rim = |p: Vec3| {
                let side = v2(face(v3(p.x, p.y, 0.030)) + 0.004, p.z - 0.022).length() - 0.013;
                side.max(p.y - 0.96)
            };
            sculpt_into(g, v3(-0.40, -0.06, -0.02), v3(0.40, 1.0, 0.06), cell * 1.15, &rim);
            g.mat(Mat::Cloth, [0.045, 0.120, 0.082]);
            for s in [-1.0f32, 1.0].into_iter().filter(|_| veiled) {
                hang(g, s);
            }
            crown(g);
        });
    });
}

/// How the crown runs: a little more than half way round the brow. `a` is the
/// angle from the front.
fn round(a: f32, out: f32) -> Vec3 {
    v3(a.sin() * (0.322 + out), 0.0, a.cos() * (0.300 + out) - 0.010)
}

fn crown(g: &mut Geo) {
    const SPAN: f32 = 1.72;
    g.place(v3(0.0, 0.895, 0.0), Quat::from_rotation_x(-0.06), |g| {
        let run = |y: f32, out: f32| -> Vec<Vec3> { (0..=40).map(|i| round((i as f32 / 20.0 - 1.0) * SPAN, out) + Vec3::Y * y).collect() };
        // The lining, seen between the points.
        g.mat(Mat::Cloth, [0.045, 0.120, 0.082]);
        g.with(Affine3A::from_translation(v3(0.0, 0.10, 0.10)) * Affine3A::from_scale(v3(0.300, 0.150, 0.135)), |g| ball(g, 28));
        g.mat(Mat::Gilt, BRASS);
        g.sweep(&[v2(-0.030, 0.0), v2(0.004, 0.0), v2(0.004, 0.128), v2(-0.030, 0.128)].map(|p| v2(p.x, p.y)), &run(0.0, 0.0), Vec3::Y, false, true);
        for (y, r) in [(0.004f32, 0.019f32), (0.126, 0.019), (0.034, 0.007), (0.096, 0.007)] {
            g.sweep(&ngon(10, r, 0.0), &run(y, 0.004), Vec3::Y, false, true);
        }
        // Tall points and short ones, turn about, the middle one tallest.
        let n = 13;
        for i in 0..n {
            let t = i as f32 / (n - 1) as f32 * 2.0 - 1.0;
            let a = t * (SPAN - 0.06);
            let tall = i % 2 == 0;
            let h = if tall { mix(0.775, 0.40, t.abs().powf(0.90)) } else { mix(0.30, 0.19, t.abs()) };
            let w = if tall { 0.092 } else { 0.058 };
            let n = v3(a.sin() / 0.322, 0.0, a.cos() / 0.300).normalize();
            let lean = Quat::from_rotation_y(n.x.atan2(n.z)) * Quat::from_rotation_x(0.045);
            g.place(round(a, -0.010) + v3(0.0, 0.125, 0.0), lean, |g| {
                blade(g, w, h);
                if tall {
                    // Leaves curling off its edges, as on a spire.
                    for (up, long) in [(0.40f32, 0.105f32), (0.62, 0.070)] {
                        for s in [-1.0f32, 1.0] {
                            g.place(v3(s * 0.010, h * up - long * 0.45, 0.0), Quat::from_rotation_z(-s * 0.62), |g| blade(g, long * 0.36, long));
                        }
                    }
                    // A stone at the foot of each, in a raised setting.
                    g.at(v3(0.0, -0.061, 0.020), |g| {
                        g.with(Affine3A::from_scale(v3(0.027, 0.034, 0.012)), |g| ball(g, 14));
                        g.mat(Mat::Wax, [0.20, 0.018, 0.014]);
                        g.with(Affine3A::from_translation(v3(0.0, 0.0, 0.004)) * Affine3A::from_scale(v3(0.019, 0.026, 0.015)), |g| ball(g, 14));
                        g.mat(Mat::Gilt, BRASS);
                    });
                }
            });
        }
        // Little arches carrying the points, foot to foot.
        for i in 0..n - 1 {
            let at = |k: f32| ((k / (n - 1) as f32) * 2.0 - 1.0) * (SPAN - 0.06);
            let pts: Vec<Vec3> = (0..=10)
                .map(|k| {
                    let u = k as f32 / 10.0;
                    round(at(i as f32 + u), 0.0) + Vec3::Y * (0.128 + 0.085 * (1.0 - (2.0 * u - 1.0).abs().powf(1.7)))
                })
                .collect();
            g.sweep(&ngon(7, 0.0075, 0.0), &pts, Vec3::Z, false, true);
        }
    });
}

/// A gilt blade with a sharp ridge down the front, narrow at the foot, broad a
/// quarter of the way up, and drawn out to a point.
fn blade(g: &mut Geo, w: f32, h: f32) {
    let wide = |t: f32| w * if t < 0.24 { mix(0.42, 1.0, (t / 0.24 * PI * 0.5).sin()) } else { mix(1.0, 0.06, ((t - 0.24) / 0.76).powf(0.80)) };
    let n = 14;
    let row = |i: usize| -> [Vec3; 4] {
        let t = i as f32 / n as f32;
        let (x, y) = (wide(t) * 0.5, h * t);
        let z = 0.30 * x + 0.006;
        [v3(-x, y, 0.0), v3(0.0, y, z), v3(x, y, 0.0), v3(0.0, y, -z)]
    };
    for i in 0..n {
        let (a, b) = (row(i), row(i + 1));
        for k in 0..4 {
            let j = (k + 1) % 4;
            g.quad(a[k], a[j], b[j], b[k]);
        }
    }
}
