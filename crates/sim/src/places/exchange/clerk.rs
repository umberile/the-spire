//! The tide clerk: the one person left in the Exchange with an office to sit
//! in, and near enough to be looked in the eye. What is cut from cloth is laid
//! as sheets, with seams and hems where a tailor would put them; what is flesh
//! is sculpted.

use super::super::figures::ball;
use crate::geo::*;
use crate::rng::{Rng, fbm3, mix, noise3, smooth};
use crate::sdf::*;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

pub(crate) const SKIN: [f32; 3] = [0.385, 0.225, 0.150];
const OILSKIN: [f32; 3] = [0.265, 0.180, 0.058];
const LINING: [f32; 3] = [0.085, 0.105, 0.100];
const WOOL: [f32; 3] = [0.175, 0.045, 0.036];
const JERSEY: [f32; 3] = [0.060, 0.080, 0.105];
const HAIR: [f32; 3] = [0.46, 0.45, 0.43];
const THREAD: [f32; 3] = [0.300, 0.235, 0.130];
/// Where the head turns, above the clerk's feet.
pub const NECK: Vec3 = Vec3::new(0.0, 1.375, 0.03);

/// A fold of heavy cloth: broad on top, narrow but never sharp in the valley.
/// 0 to 1, once round for every 1 of `t`.
pub(crate) fn fold(t: f32) -> f32 {
    let c = (t * PI).sin();
    ((c * c + 0.045).sqrt() - 0.212) / 0.81
}

/// How far the point is tucked into something, 0 to 1.
pub(crate) fn hollow(f: &dyn Fn(Vec3) -> f32, p: Vec3, n: Vec3) -> f32 {
    let near = |d: f32| (f(p + n * d) / d).clamp(0.0, 1.0);
    1.0 - (0.45 * near(0.012) + 0.55 * near(0.05))
}

pub(crate) fn paint(v: &mut Vertex, c: [f32; 3]) {
    for k in 0..3 {
        v.color[k] = (c[k].clamp(0.0, 1.0) * 255.0) as u8;
    }
}

pub(crate) fn blend(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|k| mix(a[k], b[k], t))
}

/// A cut piece of cloth: `f` places it for u and v from 0 to 1. The front is on
/// the side `out` points to; it is `thick` through, with a lining.
fn piece(g: &mut Geo, nu: usize, nv: usize, thick: f32, lining: Option<[f32; 3]>, out: impl Fn(Vec3) -> Vec3, f: impl Fn(f32, f32) -> Vec3) {
    let e = 1e-3;
    let face = |u: f32, v: f32| {
        let p = f(u, v);
        let du = f((u + e).min(1.0), v) - f((u - e).max(0.0), v);
        let dv = f(u, (v + e).min(1.0)) - f(u, (v - e).max(0.0));
        let n = du.cross(dv).normalize_or(Vec3::Y);
        (p, if n.dot(out(p)) < 0.0 { -n } else { n })
    };
    let (ku, kv) = (1.0 / nu as f32, 1.0 / nv as f32);
    // How long it is each way, for the weave to lie evenly.
    let lu = (0..nu).map(|i| f(i as f32 * ku, 0.7).distance(f((i + 1) as f32 * ku, 0.7))).sum::<f32>();
    let lv = (0..nv).map(|j| f(0.2, j as f32 * kv).distance(f(0.2, (j + 1) as f32 * kv))).sum::<f32>();
    let uv = |u: f32, v: f32| v2(u * lu, v * lv);
    g.sheet(nu, nv, |i, j| {
        let (u, v) = (i as f32 * ku, j as f32 * kv);
        let (p, n) = face(u, v);
        (p, n, uv(u, v))
    });
    if let Some(c) = lining {
        let (m, t) = (g.mat, g.tint);
        g.mat(Mat::Cloth, c);
        g.sheet(nu, nv, |i, j| {
            let (u, v) = (i as f32 * ku, j as f32 * kv);
            let (p, n) = face(u, v);
            (p - n * thick, -n, uv(u, v))
        });
        g.mat(m, t);
    }
}

/// A row of stitches along `path`, which already lies on the cloth.
fn stitches(g: &mut Geo, path: &[Vec3], lift: impl Fn(Vec3) -> Vec3) {
    g.mat(Mat::Cloth, THREAD);
    let (mut run, step) = (0.0, 0.0085);
    for w in path.windows(2) {
        let l = w[0].distance(w[1]);
        let mut s = (step - run % step) % step;
        while s < l {
            let a = w[0].lerp(w[1], s / l);
            let d = (w[1] - w[0]) / l.max(1e-6);
            let (p, q) = (a + lift(a) * 0.0004, a + d * 0.0050 + lift(a) * 0.0004);
            g.bar(p, q, 0.00075, 0.00075, 4);
            s += step;
        }
        run += l;
    }
}

/// A hair, or a tuft of them: a thin tube that comes to a point.
fn strand(g: &mut Geo, at: [Vec3; 4], r: f32) {
    let point = |t: f32| {
        let s = 1.0 - t;
        at[0] * s * s * s + at[1] * 3.0 * s * s * t + at[2] * 3.0 * s * t * t + at[3] * t * t * t
    };
    const N: usize = 7;
    g.sheet(4, N, |i, j| {
        let t = j as f32 / N as f32;
        let along = (point((t + 0.02).min(1.0)) - point((t - 0.02).max(0.0))).normalize_or(Vec3::Y);
        let x = along.any_orthonormal_vector();
        let y = along.cross(x);
        let a = i as f32 / 4.0 * TAU;
        let n = x * a.cos() + y * a.sin();
        (point(t) + n * r * (1.0 - t * t * 0.94), n, v2(i as f32 * 0.002, t * 0.06))
    });
}

/// One turn of a ribbed woollen scarf: `line(a)` is its middle, once round for
/// a from 0 to 1, with half its height and half its thickness.
fn wrap(g: &mut Geo, seed: f32, line: impl Fn(f32) -> (Vec3, f32, f32)) {
    const RIBS: f32 = 13.0;
    let at = |a: f32, b: f32| {
        let (c, tall, thick) = line(a);
        let out = v3(c.x, 0.0, c.z).normalize_or(Vec3::Z);
        let (s, k) = (b * TAU).sin_cos();
        // Slack creases, that run along it and die away.
        let q = b * 3.0 + 0.55 * (a * TAU * 2.0 + seed).sin() + 0.30 * (a * TAU * 3.0 - seed * 1.7).sin();
        let slack = (0.55 + 0.45 * (a * TAU * 2.0 + seed * 3.0 + b * TAU).sin()) * 0.0105;
        let body = 1.0 - (1.0 - fold(q)) * slack / thick;
        let rib = 0.0011 * (b * TAU * RIBS + 1.1 * (a * TAU * 2.0 + seed).sin()).cos();
        // A flattened tube, fuller below than above.
        let round = v2(k.signum() * k.abs().powf(0.85) * thick, s.signum() * s.abs().powf(0.80) * tall);
        let r = round * body;
        let push = round.normalize_or(Vec2::X) * rib;
        c + out * (r.x + push.x) + Vec3::Y * (r.y + push.y)
    };
    let mid = |p: Vec3| {
        let a = p.x.atan2(p.z) / TAU;
        let (c, ..) = line(a - a.floor());
        p - c
    };
    piece(g, 132, 118, 0.0, None, mid, at);
}

/// Everything up to the neck, on a high stool (its seat at 0.70), one hand flat
/// on the counter and a slate pencil in the other. Faces +z; the counter's top
/// is at 1.02 and its near edge at z = 0.30.
pub fn body() -> Mesh {
    let (hand_l, hand_r) = (v3(-0.20, 1.05, 0.42), v3(0.20, 1.075, 0.40));
    let arm = move |s: f32| {
        let ha = if s < 0.0 { hand_l } else { hand_r };
        let (sh, el) = (v3(s * 0.172, 1.292, 0.005), v3(s * 0.258, 1.070, 0.120));
        (sh, el, el.lerp(ha, 0.74))
    };
    // Oilskin has been folded the same way for forty years and keeps the marks.
    let crumple = |p: Vec3| {
        let q = p * 9.0 + Vec3::splat(3.0) + 0.8 * v3(noise3(p * 7.0), noise3(p * 7.0 + 9.0), noise3(p * 7.0 + 17.0));
        0.0022 * (fold(noise3(q) * 1.6) - 0.7)
    };
    let sleeve = move |p: Vec3, s: f32| {
        let (sh, el, wrist) = arm(s);
        let up = limb(p, sh, el, 0.064, 0.058);
        let fore = limb(p, el, wrist, 0.060, 0.053);
        let d = smin(up, fore, 0.030);
        // Cloth bunches where an arm bends, and slides down towards the hand.
        let along = if up < fore { (p - sh).dot((el - sh).normalize()) - el.distance(sh) } else { (p - el).dot((wrist - el).normalize()) };
        let turn = (p - el).dot(v3(0.0, 0.7, 0.7));
        let near = smooth(0.120, 0.015, along.abs());
        let hand = smooth(0.09, 0.0, (p - wrist).length() - 0.05);
        let t = along * 30.0 + 0.55 * (turn * 26.0 + s).sin() + 0.7 * noise3(p * 7.0 + s * 4.0);
        d + 0.0095 * (1.0 - fold(t)) * near.max(0.55 * hand)
    };
    let coat = move |p: Vec3| {
        let a = p.x.atan2(p.z);
        // Skirts over the stool, body, shoulders that have carried things.
        let skirt = smooth(0.95, 0.55, p.y);
        let hang = a * 11.0 / TAU + 0.35 * (a * 2.0 + 0.7).sin() + 0.5 * noise3(v3(a * 1.2, p.y * 3.0, 4.0));
        let mut d = robe(p, 0.36, 1.04, v2(0.300, 0.285), v2(0.170, 0.138)) + 0.040 * (1.0 - fold(hang)) * skirt;
        d = smin(d, limb(p, v3(0.0, 0.92, -0.015), v3(0.0, 1.20, 0.005), 0.150, 0.146), 0.09);
        d = smin(d, ellipsoid(p, v3(0.0, 1.290, 0.0), v3(0.182, 0.078, 0.106)), 0.075);
        // Sitting down pushes it into rolls above the lap.
        let roll = p.y * 15.0 + 0.8 * noise3(v3(p.x * 6.0, 0.0, p.z * 6.0)) + 0.35 * (a * 3.0).sin();
        d += 0.0120 * (1.0 - fold(roll)) * smooth(0.16, 0.05, (p.y - 0.93).abs()) * (0.4 + 0.6 * noise3(p * 5.0 + 2.0));
        for s in [-1.0f32, 1.0] {
            // Pulled from under the arm towards the front.
            let q = p - v3(s * 0.150, 1.20, 0.07);
            let pull = (q.y * 0.80 - q.x * s * 0.60) * 24.0 + 0.5 * noise3(p * 6.0);
            d += 0.0065 * (1.0 - fold(pull)) * smooth(0.115, 0.02, q.length());
            d = smin(d, sleeve(p, s), 0.022);
        }
        for s in [-1.0f32, 1.0] {
            d = smin(d, limb(p, v3(s * 0.10, 0.72, 0.05), v3(s * 0.13, 0.66, 0.24), 0.105, 0.085), 0.05);
            d = d.min(limb(p, v3(s * 0.13, 0.64, 0.24), v3(s * 0.12, 0.33, 0.20), 0.070, 0.062));
        }
        // The flap down the front stands a little proud.
        let flap = (p.x - 0.040).abs() - 0.052;
        d - crumple(p) - 0.0065 * smooth(0.007, -0.007, flap.max(0.05 - p.z).max(p.y - 1.33))
    };
    let mut g = Geo::default();
    g.uv_scale = 0.5;
    g.mat(Mat::Leather, OILSKIN);
    sculpt_into(&mut g, v3(-0.42, 0.24, -0.40), v3(0.42, 1.42, 0.50), 0.0078, &coat);
    // The sleeves are open at the end, and the cuffs hide where they stop.
    let shut = |p: Vec3| [-1.0f32, 1.0].into_iter().any(|s| {
        let (_, el, wrist) = arm(s);
        (p - wrist).length() < 0.080 && (p - wrist).dot((wrist - el).normalize()) > -0.004
    });
    let m = &mut g.mesh;
    m.idx = m.idx.chunks_exact(3).filter(|t| !t.iter().all(|i| shut(m.verts[*i as usize].p()))).flatten().copied().collect();
    let first = g.mesh.verts.len();

    // On to the coat from somewhere outside it.
    let onto = |mut p: Vec3, dir: Vec3| {
        for _ in 0..40 {
            p += dir * coat(p).clamp(-0.02, 0.05) * 0.8;
        }
        p
    };
    // A short cape over the shoulders, to turn the rain, hanging clear of them.
    let cape = |u: f32, v: f32| {
        let a = (u - 0.5) * (TAU - 0.30) + PI;
        let (s, c) = a.sin_cos();
        let y0 = 1.352;
        // Down over the shoulder, as far as the top of the arm.
        let far = v3(0.262 * s.signum() * s.abs().powf(0.80), 0.0, 0.158 * c.signum() * c.abs().powf(0.90) + 0.012);
        let near = v3(0.092 * s, 0.0, 0.088 * c + 0.010);
        let drop = 0.165 + 0.026 * c.abs();
        let k = (v * 1.5).sin() / 1.5f32.sin();
        let mut p = near.lerp(far, k) + Vec3::Y * (y0 - drop * v.powf(1.55));
        let wave = (a * 7.0 / TAU + 0.25 * (a * 3.0).sin() + 0.2).fract();
        p += v3(s * 0.8, 0.0, c) * 0.034 * v.powf(1.4) * (fold(wave) - 0.45);
        p
    };
    let lift = |p: Vec3| {
        // Whatever is under it shows, and never comes through.
        let out = v3(p.x * 0.8, 0.10, p.z).normalize_or(Vec3::Y);
        let mut q = p;
        for _ in 0..12 {
            let d = coat(q);
            if d < 0.009 {
                q += out * (0.009 - d);
            }
        }
        q
    };
    let hung = |u: f32, v: f32| lift(cape(u, v)) + Vec3::Y * crumple(cape(u, v) * 1.3);
    let away = |p: Vec3| v3(p.x, 0.12, p.z);
    g.mat(Mat::Leather, OILSKIN);
    piece(&mut g, 150, 34, 0.0030, Some(LINING), away, hung);
    let hem: Vec<Vec3> = (0..=150).map(|i| hung(i as f32 / 150.0, 1.0) - Vec3::Y * 0.001).collect();
    g.mat(Mat::Leather, OILSKIN.map(|c| c * 0.70));
    g.sweep(&ngon(6, 0.0034, 0.0), &hem, Vec3::Y, false, true);
    for u in [0.0f32, 1.0] {
        let edge: Vec<Vec3> = (0..=30).map(|j| hung(u, j as f32 / 30.0)).collect();
        g.sweep(&ngon(6, 0.0032, 0.0), &edge, Vec3::X, false, true);
    }
    let row: Vec<Vec3> = (0..=150).map(|i| hung(0.004 + 0.992 * i as f32 / 150.0, 0.90)).collect();
    stitches(&mut g, &row, |p| away(p).normalize());

    // The flap is sewn down both edges, and shut with wooden toggles.
    for x in [-0.004f32, 0.084] {
        let row: Vec<Vec3> = (0..44).map(|i| onto(v3(x, 0.78 + 0.009 * i as f32, 0.40), Vec3::NEG_Z)).collect();
        stitches(&mut g, &row, |_| Vec3::Z);
    }
    for k in 0..4 {
        let y = 0.835 + 0.105 * k as f32;
        let c = onto(v3(0.040, y, 0.40), Vec3::NEG_Z);
        for s in [-1.0f32, 1.0] {
            let end = onto(v3(0.040 + s * 0.058, y + 0.001, 0.40), Vec3::NEG_Z);
            // A leather patch with a loop of cord let into it.
            g.mat(Mat::Leather, [0.105, 0.070, 0.045]);
            g.at(end, |g| g.with(Affine3A::from_scale(v3(0.0145, 0.0125, 0.0028)), |g| ball(g, 14)));
            g.mat(Mat::Cloth, [0.33, 0.28, 0.20]);
            for t in [-1.0f32, 1.0] {
                g.sweep(&ngon(6, 0.0019, 0.0), &[end + v3(0.0, t * 0.0035, 0.002), end.lerp(c, 0.5) + v3(0.0, t * 0.0052, 0.007), c + v3(s * 0.007, t * 0.0040, 0.0085)], Vec3::Z, false, true);
            }
        }
        g.mat(Mat::Panel, [0.23, 0.135, 0.070]);
        g.place(c + Vec3::Z * 0.0100, Quat::from_rotation_z(0.12 * (k as f32 * 2.3).sin()) * Quat::from_rotation_z(PI * 0.5), |g| {
            g.lathe(&[v2(0.0, -0.0235), v2(0.0040, -0.0215), v2(0.0062, -0.012), v2(0.0050, 0.0), v2(0.0062, 0.012), v2(0.0040, 0.0215), v2(0.0, 0.0235)], 12);
        });
    }

    // Cuffs turned back, and the jersey that shows in them.
    for s in [-1.0f32, 1.0] {
        let (_, el, wrist) = arm(s);
        let d = (wrist - el).normalize();
        g.place(wrist, Quat::from_rotation_arc(Vec3::Y, d), |g| {
            let ring = |r: f32, a: f32, y: f32| v3(a.cos() * r, y, a.sin() * r);
            let cuff = |u: f32, v: f32| {
                let a = u * TAU;
                let wide = 0.0635 - 0.004 * v + 0.0022 * (a * 3.0 + s).sin() + 0.0012 * (a * 7.0).sin();
                let round = 0.0060 * (1.0 - (2.0 * v - 1.0).powi(4));
                ring(wide - 0.006 + round, a, -0.028 + 0.062 * v + 0.0015 * (a * 2.0).sin())
            };
            g.mat(Mat::Leather, OILSKIN.map(|c| c * 0.86));
            piece(g, 48, 14, 0.0045, Some(LINING), |p| v3(p.x, 0.0, p.z), cuff);
            let rim: Vec<Vec3> = (0..48).map(|i| cuff(i as f32 / 48.0, 1.0)).collect();
            g.sweep(&ngon(6, 0.0030, 0.0), &rim, Vec3::Y, true, false);
            let row: Vec<Vec3> = (0..=48).map(|i| cuff(i as f32 / 48.0, 0.78)).collect();
            stitches(g, &row, |p| v3(p.x, 0.0, p.z).normalize());
            g.mat(Mat::Cloth, JERSEY);
            let knit = |u: f32, v: f32| {
                let a = u * TAU;
                // The arm that writes is pushed further into its cuff.
                let snug = if s > 0.0 { 0.0110 - 0.0060 * v } else { 0.0 };
                ring(0.0455 + snug - 0.0135 * v * v + 0.0013 * (a * 26.0).cos(), a, 0.064 - 0.078 * (1.0 - v))
            };
            piece(g, 208, 6, 0.0, None, |p| v3(p.x, 0.0, p.z), knit);
        });
    }

    for (i, v) in g.mesh.verts.iter_mut().enumerate() {
        if v.mat != Mat::Leather as u32 || (i >= first && v.color[1] < 30) {
            continue;
        }
        // Salt where it dried, black where hands go, pale where it has rubbed.
        let (p, n) = (v.p(), v.n());
        let c = [0, 1, 2].map(|k| v.color[k] as f32 / 255.0);
        let salt = smooth(0.50, 0.70, fbm3(p * 8.0, 4)) * 0.42 + 0.25 * smooth(0.55, 0.36, p.y);
        let grime = smooth(0.48, 0.70, fbm3(p * 5.0 + 11.0, 4)) * 0.62;
        let sunk = if i < first { hollow(&coat, p, n) } else { 0.0 };
        let c = blend(blend(c, [0.40, 0.36, 0.27], salt), [0.115, 0.085, 0.045], grime);
        paint(v, c.map(|c| c * (1.0 - 0.62 * sunk)));
        v.mat |= DULL;
    }


    // Two turns of scarf that stay where they are, and the end of it.
    g.mat(Mat::Cloth, WOOL);
    for (y, r, tall, thick, seed) in [(0.028f32, 0.0930f32, 0.0300f32, 0.0210f32, 2.1f32), (0.066, 0.0830, 0.0290, 0.0205, 4.0)] {
        wrap(&mut g, seed, |a| {
            let (s, c) = (a * TAU).sin_cos();
            let sag = 0.012 * c + 0.006 * (a * TAU * 2.0 + seed).sin();
            (NECK + v3(s * (r + 0.004), y - sag, c * r * 0.98 - 0.002), tall, thick)
        });
    }
    // It lies on the cape, not in it.
    let over: Vec<Vec3> = (0..150 * 34).map(|i| hung((i % 150) as f32 / 149.0, (i / 150) as f32 / 33.0)).filter(|p| p.z > 0.0 && p.x < 0.03).collect();
    let above = |x: f32, y: f32| over.iter().map(|p| p.z - 7.0 * (v2(p.x - x, p.y - y).length() - 0.014).max(0.0)).fold(0.0f32, f32::max);
    let tail = |u: f32, v: f32| {
        let x = (u - 0.5) * (0.094 + 0.014 * v);
        let c = v3(-0.052 - 0.020 * v, 1.392 - 0.235 * v, 0.0);
        let p = onto(c + v3(x, 0.10 * x, 0.40), Vec3::NEG_Z);
        let lay = fold(u * 2.0 + 0.30 + 0.25 * (v * 5.0).sin());
        let p = p.with_z(p.z.max(above(p.x, p.y)));
        p + Vec3::Z * (0.0115 + 0.018 * smooth(0.25, 0.0, v) + 0.0075 * lay * (1.0 - 0.3 * v) + 0.0010 * (u * TAU * 12.0).cos())
    };
    g.mat(Mat::Cloth, WOOL);
    piece(&mut g, 96, 34, 0.006, Some(WOOL), |_| Vec3::Z, tail);
    let mut r = Rng::new(31);
    for i in 0..22 {
        let u = (i as f32 + 0.5) / 22.0;
        let a = tail(u, 1.0) - Vec3::Z * 0.003;
        let d = |r: &mut Rng, y: f32| v3(r.range(-0.004, 0.004), -y, r.range(-0.001, 0.003));
        let (b, c, e) = (a + d(&mut r, 0.012), a + d(&mut r, 0.026), a + d(&mut r, 0.040));
        strand(&mut g, [a, b, c, e], 0.0021);
    }
    legs_and_hands(&mut g, hand_l, hand_r);
    g.mesh
}

fn legs_and_hands(g: &mut Geo, hand_l: Vec3, hand_r: Vec3) {
    // Boots, on the rail of the stool.
    g.mat(Mat::Leather, [0.075, 0.062, 0.052]);
    let boots = |p: Vec3| {
        let mut d = f32::MAX;
        for s in [-1.0f32, 1.0] {
            d = d.min(smin(limb(p, v3(s * 0.12, 0.40, 0.20), v3(s * 0.12, 0.20, 0.19), 0.060, 0.050), ellipsoid(p, v3(s * 0.125, 0.170, 0.255), v3(0.048, 0.044, 0.120)), 0.03));
        }
        smax(d, 0.130 - p.y, 0.008)
    };
    sculpt_into(g, v3(-0.22, 0.10, 0.08), v3(0.22, 0.48, 0.42), 0.0125, &boots);
    // Bent as each finger is bent: at the knuckle, the middle and the end.
    let flat = [[0.02f32, 0.24, 0.18], [0.0, 0.25, 0.18], [0.03, 0.26, 0.18], [0.10, 0.22, 0.14]];
    let grip = [[0.42f32, 0.62, 0.30], [0.55, 0.85, 0.40], [0.78, 1.45, 0.85], [0.80, 1.40, 0.85]];
    let writes = hand_r + v3(-0.005, 0.004, 0.022);
    hand(g, hand_l + v3(0.0, -0.012, 0.03), Quat::from_rotation_y(0.32), 1.0, flat, None);
    // The pencil lies along the first finger and in the crook of the thumb.
    hand(g, writes, Quat::from_rotation_y(-0.45) * Quat::from_rotation_z(-0.30), -1.0, grip, Some(1.021));
}

/// A hand, palm down and pointing along z, its thumb on the side `s` of x.
pub(crate) fn hand(g: &mut Geo, at: Vec3, q: Quat, s: f32, bend: [[f32; 3]; 4], pencil: Option<f32>) {
    // First finger to last: where it springs from, how long, how thick.
    let root = [v3(0.0290, 0.0050, 0.0400), v3(0.0098, 0.0075, 0.0440), v3(-0.0095, 0.0062, 0.0410), v3(-0.0275, 0.0025, 0.0335)];
    let long = [0.94f32, 1.04, 0.97, 0.76];
    let thick = [0.0089f32, 0.0092, 0.0087, 0.0077];
    let fingers: [[Vec3; 4]; 4] = [0, 1, 2, 3].map(|i| {
        let mut p = [v3(root[i].x * s, root[i].y, root[i].z); 4];
        let splay = s * [0.10f32, 0.01, -0.07, -0.19][i] * if pencil.is_some() { -0.6 } else { 1.0 };
        let mut a = 0.0;
        for k in 0..3 {
            a += bend[i][k];
            p[k + 1] = p[k] + v3(splay.sin() * a.cos(), -a.sin(), splay.cos() * a.cos()) * [0.0370f32, 0.0235, 0.0170][k] * long[i];
        }
        p
    });
    let tip = fingers[0][3];
    let thumb = if pencil.is_some() {
        [v3(s * 0.020, -0.006, -0.030), v3(s * 0.041, -0.014, 0.004), v3(s * 0.045, -0.021, 0.034), tip + v3(s * 0.0125, 0.0030, -0.0130)]
    } else {
        [v3(s * 0.020, -0.004, -0.030), v3(s * 0.042, -0.005, -0.004), v3(s * 0.058, -0.007, 0.021), v3(s * 0.064, -0.009, 0.044)]
    };
    let f = move |p: Vec3| {
        // The back of the hand is four bones and what lies between them.
        let mut d = f32::MAX;
        for r in &fingers {
            let wrist = v3(r[0].x * 0.55, 0.0015, -0.040);
            d = smin(d, limb(p, wrist, r[0] - v3(0.0, 0.0035, 0.004), 0.0125, 0.0108), 0.012);
        }
        d = smin(d, ellipsoid(p, v3(s * 0.002, -0.0055, 0.002), v3(0.034, 0.0125, 0.040)), 0.012);
        d = smin(d, limb(p, v3(0.0, 0.0, -0.035), v3(0.0, 0.004, -0.115), 0.0215, 0.0245), 0.018);
        // The ball of the thumb, and the web to the first finger.
        d = smin(d, limb(p, thumb[0], thumb[1], 0.0135, 0.0118), 0.012);
        d = smin(d, limb(p, thumb[1], thumb[2], 0.0112, 0.0098), 0.006);
        d = smin(d, limb(p, thumb[2], thumb[3], 0.0098, 0.0082), 0.004);
        for (i, r) in fingers.iter().enumerate() {
            let t = thick[i];
            let mut e = limb(p, r[0], r[1], t * 1.08, t * 0.94);
            e = smin(e, limb(p, r[1], r[2], t * 0.96, t * 0.88), 0.003);
            e = smin(e, limb(p, r[2], r[3], t * 0.88, t * 0.76), 0.003);
            // Knuckles, old ones.
            e = smin(e, sphere(p, r[1] + Vec3::Y * 0.0006, t * 1.07), 0.004);
            e = smin(e, sphere(p, r[2] + Vec3::Y * 0.0004, t * 0.97), 0.003);
            d = smin(d, e, 0.0045);
            d = smin(d, sphere(p, r[0] + Vec3::Y * 0.0022, t * 0.92), 0.008);
        }
        d
    };
    let mut m = sculpt(v3(-0.085, -0.080, -0.125), v3(0.085, 0.040, 0.140), 0.0025, Mat::Wax, SKIN, &f);
    for v in &mut m.verts {
        let (p, n) = (v.p(), v.n());
        let joint = fingers.iter().flat_map(|r| &r[..3]).chain(&thumb[1..3]).map(|c| smooth(0.017, 0.006, p.distance(*c))).fold(0.0, f32::max);
        let ends = fingers.iter().map(|r| r[3]).chain([thumb[3]]).map(|c| smooth(0.018, 0.005, p.distance(c))).fold(0.0, f32::max);
        let spots = smooth(0.60, 0.70, noise3(p * 170.0)) * smooth(0.42, 0.60, fbm3(p * 38.0, 2)) * 0.5;
        let mut c = blend(SKIN, [0.450, 0.170, 0.115], 0.55 * joint.max(ends));
        c = blend(c, [0.215, 0.115, 0.070], spots * smooth(0.0, 0.5, n.y));
        let tone = (0.86 + 0.28 * fbm3(p * 60.0, 3)) * (1.0 - 0.55 * hollow(&f, p, n));
        paint(v, c.map(|c| c * tone));
        v.mat |= DULL;
    }
    let nail = |g: &mut Geo, a: Vec3, b: Vec3, up: Vec3, r: f32| {
        let z = (b - a).normalize();
        let x = up.cross(z).normalize();
        let y = z.cross(x);
        let mut c = b - z * 0.0005 + y * 0.03;
        for _ in 0..24 {
            c -= y * f(c).clamp(-0.01, 0.03) * 0.8;
        }
        g.mat(Mat::Wax, [0.42, 0.245, 0.175]);
        let turn = Quat::from_mat3(&glam::Mat3::from_cols(x, y, z));
        g.place(c - y * 0.0010, turn, |g| g.with(Affine3A::from_scale(v3(r * 0.70, 0.0017, r * 0.92)), |g| ball(g, 14)));
    };
    g.place(at, q, |g| {
        g.add(&m);
        for (i, r) in fingers.iter().enumerate() {
            let along = (r[3] - r[2]).normalize();
            nail(g, r[2], r[3], v3(0.0, along.z, -along.y), thick[i]);
        }
        nail(g, thumb[2], thumb[3], v3(s * 0.75, 0.65, 0.0), 0.0092);
        if let Some(table) = pencil {
            let held = tip.lerp(thumb[3], 0.42) + v3(0.0, 0.0010, -0.0035);
            let crook = v3(s * 0.0400, 0.0165, 0.0180);
            let d = (held - crook).normalize();
            // As far down as the counter, whatever way the hand is turned.
            let (h, dw) = (at + q * held, q * d);
            let down = ((h.y - table) / -dw.y).clamp(0.01, 0.06);
            g.mat(Mat::Slate, [0.62, 0.64, 0.64]);
            g.bar(held + d * (down - 0.008), held - d * 0.105, 0.0040, 0.0040, 8);
            g.bar(held + d * down, held + d * (down - 0.008), 0.0008, 0.0040, 8);
        }
    });
}

/// The head, in a sou'wester. It turns about the base of the neck; from chin
/// to crown it is about 0.225, with the eyes level at y = 0.170.
pub fn head() -> Mesh {
    let mut g = Geo::default();
    let eye = |s: f32| v3(s * 0.0315, 0.1690, 0.0700);
    // The opening of an eye, looked at from in front: how far outside it.
    let slit = |e: Vec3| {
        let x = (e.x / 0.0140).clamp(-1.0, 1.0);
        let k = 1.0 - x * x;
        let (hi, lo) = (0.0042 * k.powf(0.70), -0.0036 * k.powf(0.85));
        (e.y - hi).max(lo - e.y).max(e.x.abs() - 0.0140)
    };
    let face = move |p: Vec3| {
        let q = v3(p.x.abs(), p.y, p.z);
        let mut d = ellipsoid(q, v3(0.0, 0.195, -0.005), v3(0.0735, 0.098, 0.0915));
        d = smin(d, ellipsoid(q, v3(0.0, 0.112, 0.022), v3(0.050, 0.060, 0.062)), 0.034);
        d = smin(d, limb(q, v3(0.0, 0.10, -0.02), v3(0.0, 0.02, -0.02), 0.050, 0.054), 0.02);
        // Temples gone in a little, and the sockets.
        d = smax(d, -ellipsoid(q, v3(0.090, 0.190, 0.045), v3(0.022, 0.034, 0.036)), 0.020);
        d = smax(d, -ellipsoid(q, v3(0.0325, 0.1685, 0.1010), v3(0.0230, 0.0165, 0.0230)), 0.016);
        // Brow, heavier at the outside; cheekbones; what has slid off them.
        d = smin(d, limb(q, v3(0.010, 0.1885, 0.0820), v3(0.046, 0.1890, 0.0650), 0.0072, 0.0062), 0.013);
        d = smin(d, ellipsoid(q, v3(0.0455, 0.1465, 0.0530), v3(0.0200, 0.0125, 0.0200)), 0.018);
        d = smin(d, ellipsoid(q, v3(0.0350, 0.1180, 0.0560), v3(0.0170, 0.0240, 0.0190)), 0.020);
        // A nose with some weather behind it.
        d = smin(d, limb(q, v3(0.0, 0.1790, 0.0850), v3(0.0, 0.1590, 0.0960), 0.0070, 0.0075), 0.012);
        d = smin(d, limb(q, v3(0.0, 0.1590, 0.0960), v3(0.0, 0.1395, 0.1040), 0.0072, 0.0098), 0.008);
        d = smin(d, ellipsoid(q, v3(0.0112, 0.1355, 0.0935), v3(0.0068, 0.0062, 0.0095)), 0.007);
        d = smax(d, -ellipsoid(q, v3(0.0066, 0.1285, 0.0985), v3(0.0034, 0.0038, 0.0052)), 0.003);
        // From the nose to the corner of the mouth.
        let line = limb(q, v3(0.0165, 0.1370, 0.0880), v3(0.0290, 0.1080, 0.0790), 0.0016, 0.0012);
        d = smax(d, -line, 0.008);
        d = smin(d, ellipsoid(q, v3(0.0, 0.103, 0.076), v3(0.022, 0.012, 0.016)), 0.016);
        // Bags, and the crease above the lid.
        let e = p - eye(if p.x < 0.0 { -1.0 } else { 1.0 });
        let e = v3(e.x.abs().copysign(e.x * p.x), e.y, e.z);
        d = smin(d, ellipsoid(e, v3(0.001, -0.0125, 0.0068), v3(0.0130, 0.0040, 0.0050)), 0.011);
        let lid = smax(sphere(e, Vec3::ZERO, 0.0150), -slit(e).max(-e.z), 0.0012);
        d = smin(d, lid, 0.0032);
        let over = (v2(e.x / 0.0165, (e.y - 0.0015) / 0.0085).length() - 1.0) * 0.0085;
        d += 0.0011 * smooth(0.0016, 0.0, over.abs()) * smooth(0.0, 0.004, e.y) * smooth(0.0, 0.006, e.z);
        // Forty years of looking into the light.
        let (r, a) = (v2(e.x - 0.0150, e.y).length(), e.y.atan2(e.x - 0.0150));
        d += 0.00095 * smooth(0.6, 1.0, (a * 6.5).cos()) * smooth(0.0, 0.004, r) * smooth(0.024, 0.012, r) * smooth(1.25, 0.95, a.abs());
        let brow = p.y + 0.0020 * (p.x * 70.0).sin() + 0.12 * p.x * p.x;
        d += 0.00090 * smooth(0.45, 1.0, (brow * TAU / 0.0078).cos()) * smooth(0.202, 0.207, p.y) * smooth(0.055, 0.035, q.x);
        d -= 0.0007 * (fbm3(p * 120.0, 2) - 0.5);
        d
    };
    let mut m = sculpt(v3(-0.082, 0.055, -0.060), v3(0.082, 0.262, 0.120), 0.0019, Mat::Wax, SKIN, &face);
    for v in &mut m.verts {
        let (p, n) = (v.p(), v.n());
        let e = p - eye(if p.x < 0.0 { -1.0 } else { 1.0 });
        let near = |c: Vec3, r: f32| smooth(r, r * 0.25, v3(p.x.abs(), p.y, p.z).distance(c));
        let blood = (0.75 * near(v3(0.043, 0.143, 0.071), 0.034)).max(0.95 * near(v3(0.0, 0.141, 0.110), 0.024)).max(0.5 * near(v3(0.060, 0.17, 0.02), 0.03));
        let spots = smooth(0.62, 0.70, noise3(p * 190.0)) * smooth(0.45, 0.62, fbm3(p * 40.0, 2)) * 0.35;
        let mut c = blend(SKIN, [0.470, 0.165, 0.115], blood * (0.55 + 0.7 * fbm3(p * 55.0, 3)));
        c = blend(c, [0.235, 0.125, 0.078], spots);
        // Thin skin round the eyes; the wet edge, and the lashes on it.
        let ring = smooth(0.0230, 0.0140, e.length());
        c = blend(c, [0.275, 0.145, 0.115], 0.55 * ring);
        if e.z > 0.0 {
            let edge = slit(e);
            c = blend(c, [0.380, 0.150, 0.120], 0.8 * smooth(0.0016, 0.0004, edge));
            if e.y > 0.0 {
                c = blend(c, [0.055, 0.042, 0.036], 0.85 * smooth(0.0022, 0.0010, edge));
            }
        }
        let tone = (0.90 + 0.20 * fbm3(p * 70.0, 3)) * (1.0 - 0.55 * hollow(&face, p, n));
        paint(v, c.map(|c| c * tone));
        v.mat |= DULL;
    }
    g.add(&m);
    for s in [-1.0f32, 1.0] {
        g.at(eye(s), |g| {
            // The white is never white, and the lid throws a shadow on it.
            g.mat(Mat::Wax, [1.0; 3]);
            let first = g.mesh.verts.len();
            let look = Quat::from_rotation_y(-0.02 * s);
            g.place(Vec3::ZERO, look * Quat::from_rotation_x(PI * 0.5), |g| {
                let ring: Vec<Vec2> = (0..=44).map(|i| {
                    let a = i as f32 / 44.0 * 1.65;
                    // The clear part stands out in front of the iris.
                    let r = 0.0131 + 0.0007 * smooth(0.55, 0.0, a);
                    v2(a.sin() * r, a.cos() * r)
                }).rev().collect();
                g.lathe(&ring, 40);
            });
            let c = eye(s);
            for v in &mut g.mesh.verts[first..] {
                let p = v.p() - c;
                let r = v2(p.x, p.y).length();
                let a = p.y.atan2(p.x);
                let white = blend([0.47, 0.435, 0.390], [0.44, 0.27, 0.22], smooth(0.008, 0.013, p.x.abs()) * 0.8);
                let rays = 0.72 + 0.55 * noise3(v3(a.cos() * 9.0, a.sin() * 9.0, r * 260.0));
                let iris = blend([0.115, 0.165, 0.165], [0.215, 0.200, 0.120], smooth(0.0042, 0.0024, r)).map(|c| c * rays);
                let mut k = blend(iris, white, smooth(0.0056, 0.0064, r));
                k = blend(k, [0.030, 0.040, 0.044], 0.85 * smooth(0.0013, 0.0, (r - 0.0057).abs()));
                k = blend([0.004, 0.004, 0.005], k, smooth(0.0021, 0.0027, r));
                let shade = 1.0 - 0.62 * smooth(-0.0005, 0.0048, p.y) - 0.20 * smooth(-0.0020, -0.0046, p.y);
                paint(v, k.map(|c| c * shade));
            }
        });
    }
    let mut r = Rng::new(9);
    let skin = |mut p: Vec3, dir: Vec3| {
        for _ in 0..24 {
            p += dir * face(p).clamp(-0.02, 0.03) * 0.8;
        }
        p
    };
    // Eyebrows, hair by hair, and gone their own way at the ends.
    for i in 0..260 {
        let s = if i % 2 == 0 { 1.0f32 } else { -1.0 };
        let t = r.f();
        let x = 0.0105 + 0.0390 * t;
        let mid = 0.1895 + 0.0060 * (t * 2.4).sin() - 0.0050 * t * t;
        let root = skin(v3(s * x, mid + r.range(-0.0030, 0.0030) * (1.15 - 0.7 * t), 0.115), Vec3::NEG_Z);
        let l = r.range(0.008, 0.0145) * (1.0 - 0.25 * t);
        let dir = v3(s * (0.45 + 0.75 * t), 0.75 - 1.05 * t + r.range(-0.22, 0.22), 0.36 - 0.50 * t).normalize();
        let end = root + dir * l;
        let c = r.range(0.60, 1.10);
        g.mat(Mat::Cloth, HAIR.map(|h| h * c * 0.80));
        strand(&mut g, [root - Vec3::Z * 0.001, root + v3(0.0, 0.0008, 0.0022), root.lerp(end, 0.6) + Vec3::Z * 0.0016, end], 0.00042);
    }
    // What hair there is comes out from under the hat in front of the ears,
    // and is long at the back.
    for i in 0..780 {
        let s = if i % 2 == 0 { 1.0f32 } else { -1.0 };
        // Locks: a dozen hairs keep together.
        let lock = (i / 26) as f32;
        let mut q = Rng::new(100 + i as u64 / 26 * 2 + (i % 2) as u64);
        let a = 1.12 + 1.75 * q.f() + r.range(-0.05, 0.05);
        let (sx, cz) = a.sin_cos();
        let root = v3(s * sx * 0.0765, 0.222 + r.range(-0.004, 0.004), cz * 0.0930 - 0.004);
        let out = v3(s * sx, 0.0, cz);
        let l = q.range(0.075, 0.125) * r.range(0.80, 1.08);
        let bend = q.range(-0.018, 0.018);
        let side = v3(-out.z, 0.0, out.x);
        let fuzz = |r: &mut Rng, k: f32| v3(r.range(-k, k), r.range(-k, k), r.range(-k, k));
        let b = root + out * 0.0080 - Vec3::Y * l * 0.33 + side * bend * 0.5 + fuzz(&mut r, 0.0018);
        let c = root + out * (0.0100 + 0.005 * (lock * 1.9).sin()) - Vec3::Y * l * 0.70 + side * bend + fuzz(&mut r, 0.0030);
        let e = root + out * 0.0070 - Vec3::Y * l + side * bend * 0.4 + fuzz(&mut r, 0.0050);
        let tone = r.range(0.62, 1.12) * q.range(0.80, 1.05);
        g.mat(Mat::Cloth, HAIR.map(|h| h * tone));
        strand(&mut g, [root, b, c, e], 0.00105);
    }
    hat(&mut g);
    // The top turn of the scarf goes round with the chin.
    g.mat(Mat::Cloth, WOOL);
    wrap(&mut g, 0.6, |a| {
        let (s, c) = (a * TAU).sin_cos();
        let y = 0.0985 - 0.006 * c + 0.0050 * (a * TAU * 2.0 + 1.0).sin();
        (v3(s * 0.0760, y, c * 0.0800 + 0.012), 0.0265, 0.0190)
    });
    g.mesh
}

/// Six panels, a band, and a brim that is short in front and long behind.
fn hat(g: &mut Geo) {
    let tilt = Quat::from_rotation_x(-0.13);
    let at = v3(0.0, 0.2170, -0.0060);
    let set = move |p: Vec3| at + tilt * p;
    // Old oilskin sinks between its seams and never quite comes back up.
    let sunk = |p: Vec3| 0.0065 * (fbm3(p * 17.0 + 5.0, 3) - 0.45);
    let (rx, rz, tall) = (0.0905f32, 0.1085f32, 0.0935f32);
    let crown = move |u: f32, v: f32| {
        let a = u * TAU;
        let k = v * PI * 0.5;
        // Fuller than a ball at the sides, flatter on top.
        let (out, up) = (k.sin().max(0.0).powf(0.86), k.cos().max(0.0).powf(0.92));
        let gore = fold(u * 6.0) * 0.0062 * (v * 2.6).sin().max(0.0) - 0.0036;
        let q = v3(a.sin() * rx * out, up * tall, a.cos() * rz * out);
        let n = v3(a.sin() * out, up, a.cos() * out).normalize_or(Vec3::Y);
        set(q + n * (gore + sunk(q) * smooth(0.05, 0.3, v) * smooth(1.0, 0.75, v)))
    };
    let centre = set(v3(0.0, 0.0, 0.0));
    let from_mid = move |p: Vec3| p - centre;
    g.uv_scale = 0.5;
    let first = g.mesh.verts.len();
    g.mat(Mat::Leather, OILSKIN);
    piece(g, 168, 44, 0.0, None, from_mid, crown);
    // The seams are taped, and stitched both sides of the tape.
    for k in 0..6 {
        let u = k as f32 / 6.0;
        let line = |du: f32| (3..=40).map(|j| j as f32 / 40.0).map(|v| crown((u + du / v.max(0.12)).rem_euclid(1.0), v)).collect::<Vec<_>>();
        g.mat(Mat::Leather, OILSKIN.map(|c| c * 0.74));
        let tape = line(0.0);
        g.sweep(&[v2(-0.0036, 0.0), v2(-0.0026, 0.0011), v2(0.0026, 0.0011), v2(0.0036, 0.0), v2(0.0, -0.001)], &tape, Vec3::Y, false, true);
        for d in [-0.0095f32, 0.0095] {
            stitches(g, &line(d), |p| from_mid(p).normalize());
        }
    }
    g.mat(Mat::Leather, OILSKIN.map(|c| c * 0.74));
    g.place(crown(0.0, 0.0) - tilt * Vec3::Y * 0.001, tilt, |g| g.lathe(&[v2(0.0078, 0.0), v2(0.0066, 0.0030), v2(0.0, 0.0042)], 18));

    let brim = move |u: f32, v: f32| {
        let a = u * TAU;
        let (s, c) = a.sin_cos();
        let back = smooth(0.35, -0.85, c);
        let front = smooth(0.35, 0.95, c);
        let l = 0.050 + 0.060 * back - 0.004 * front;
        // It goes down all round, and the front has been pushed up out of the way.
        let slope = -0.62 - 0.30 * back + 1.02 * front;
        let curl = 0.35 * front - 0.10 * back;
        let drop = l * (slope * v + curl * v * v);
        let limp = 0.0060 * v * v * ((a * 3.0 + 0.9).sin() + 0.6 * (a * 5.0 + 2.0).sin()) * (1.0 - 0.5 * front);
        // Rows of stitching pull it into rings.
        let ring = -0.0009 * smooth(0.55, 1.0, (v * 5.0 * TAU).cos()) * smooth(0.02, 0.1, v);
        let r = 1.0 - 0.10 * back * v;
        set(v3(s * (rx + l * v * r), drop + limp + ring - 0.001, c * (rz + l * v)))
    };
    g.mat(Mat::Leather, OILSKIN);
    piece(g, 192, 44, 0.0030, Some(LINING), |p| tilt * v3(p.x * 0.3, 1.0, p.z * 0.3), brim);
    for k in 1..5 {
        let row: Vec<Vec3> = (0..=192).map(|i| brim(i as f32 / 192.0, k as f32 / 5.0)).collect();
        stitches(g, &row, |_| Vec3::Y);
    }
    // Bound at the edge, and a band where it joins.
    let ring = |v: f32, y: f32| (0..120).map(|i| brim(i as f32 / 120.0, v) + tilt * Vec3::Y * y).collect::<Vec<_>>();
    g.mat(Mat::Leather, OILSKIN.map(|c| c * 0.62));
    g.sweep(&ngon(8, 0.0033, 0.0), &ring(1.0, -0.0014), Vec3::Y, true, false);
    let band = |u: f32, v: f32| {
        let a = u * TAU;
        let r = 0.0032 + 0.0014 * (v * PI).sin();
        let k = v * 0.020;
        let (sx, cz) = (a.sin(), a.cos());
        set(v3(sx * (rx + r - k * 0.10), k, cz * (rz + r - k * 0.10)))
    };
    piece(g, 120, 8, 0.0, None, from_mid, band);
    for v in [0.16f32, 0.84] {
        let row: Vec<Vec3> = (0..=120).map(|i| band(i as f32 / 120.0, v)).collect();
        stitches(g, &row, |p| from_mid(p).normalize());
    }
    // A tape under the chin, tucked into the wool.
    g.mat(Mat::Cloth, [0.30, 0.27, 0.21]);
    for s in [-1.0f32, 1.0] {
        let path = [v3(s * 0.0830, 0.2160, 0.012), v3(s * 0.0800, 0.180, 0.020), v3(s * 0.0745, 0.145, 0.026), v3(s * 0.0700, 0.105, 0.032)];
        g.sweep(&[v2(-0.0005, -0.0042), v2(0.0006, -0.0042), v2(0.0006, 0.0042), v2(-0.0005, 0.0042)], &path, Vec3::X, false, true);
    }
    for v in &mut g.mesh.verts[first..] {
        if v.mat != Mat::Leather as u32 {
            continue;
        }
        let p = v.p();
        let c = [0, 1, 2].map(|k| v.color[k] as f32 / 255.0);
        let q = tilt.inverse() * (p - at);
        let salt = 0.42 * smooth(0.50, 0.70, fbm3(p * 16.0, 4)) + 0.40 * smooth(0.014, 0.0, (q.y - 0.034 - 0.012 * noise3(p * 20.0)).abs()) * smooth(-0.2, 0.2, q.y);
        let grime = 0.55 * smooth(0.46, 0.68, fbm3(p * 11.0 + 7.0, 4)) + 0.35 * smooth(0.022, 0.0, q.y.abs());
        let c = blend(blend(c, [0.42, 0.37, 0.27], salt), [0.110, 0.080, 0.040], grime.min(0.8));
        paint(v, c);
        v.mat |= DULL;
    }
}
