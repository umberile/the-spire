//! What the big houses of the Exchange are furnished with: windows with the
//! sea behind them, goods, account books, and courses of slates.

use super::town::IRON;
use crate::geo::*;
use crate::places::gothic::{shade, Tint};
use crate::places::props;
use crate::rng::{hash01, mix, noise3, smooth, Rng};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const ROPE: Tint = [0.40, 0.33, 0.22];

/// A window seen from the room, which is on the +z side of a wall whose face is
/// z = 0: panes too salted to see through, set `back`, with the sea's light
/// behind them, their frame, and a sill. `o.x` is ignored. `irons` upright bars
/// stand in front of the glass.
pub fn sea_window(g: &mut Geo, o: Hole, back: f32, panes: (usize, usize), light: f32, frame: Tint, irons: usize) {
    let (h, top) = (o.w * 0.5, o.top());
    let head = |x: f32| {
        if o.rise <= 0.0 {
            return o.spring;
        }
        let p = arch_points(o.w, o.spring, o.rise, 24);
        let x = x.clamp(-h, h);
        p.windows(2).find(|w| x >= w[0].x - 1e-4 && x <= w[1].x + 1e-4 && w[1].x > w[0].x).map_or(o.spring, |w| mix(w[0].y, w[1].y, (x - w[0].x) / (w[1].x - w[0].x)))
    };
    // Half the glass's width at a height.
    let half = |y: f32| {
        let (mut a, mut b) = (0.0, h);
        if y <= o.spring {
            return h;
        }
        for _ in 0..16 {
            let m = (a + b) * 0.5;
            if head(m) > y { a = m } else { b = m }
        }
        a
    };
    let lines = |j: usize| o.sill + (top - o.sill) * j as f32 / panes.1 as f32;
    for j in 0..panes.1 {
        for i in 0..panes.0 {
            // Every pane has been salted by itself, and takes the light its own way.
            let own = 0.72 + 0.50 * hash01(i as i32, j as i32, (o.w * 70.0 + o.sill * 31.0) as i32);
            let (x0, x1) = (-h + o.w * i as f32 / panes.0 as f32, -h + o.w * (i + 1) as f32 / panes.0 as f32);
            const N: usize = 4;
            let mut at = [[0u32; N + 1]; N + 1];
            for (v, row) in at.iter_mut().enumerate() {
                for (u, c) in row.iter_mut().enumerate() {
                    let (s, t) = (u as f32 / N as f32, v as f32 / N as f32);
                    let x = mix(x0, x1, s);
                    let y = mix(lines(j), lines(j + 1), t).min(head(x));
                    // Clearer in the middle of a pane than in its corners, and
                    // brighter high up, where the light comes from.
                    let mid = 1.0 - 0.45 * ((s - 0.5).abs().max((t - 0.5).abs()) * 2.0).powi(3);
                    let up = mix(0.55, 1.25, ((y - o.sill) / (top - o.sill)).powf(0.8));
                    let k = light * own * mid * up * (1.0 + 0.16 * noise3(v3(x * 9.0, y * 9.0, o.w)));
                    g.mat(Mat::Glow, [0.036, 0.078, 0.083].map(|c| c * k));
                    *c = g.vert(v3(x, y, -back), Vec3::Z, v2(x, -y));
                }
            }
            for v in 0..N {
                for u in 0..N {
                    g.index3(at[v][u], at[v][u + 1], at[v + 1][u + 1]);
                    g.index3(at[v][u], at[v + 1][u + 1], at[v + 1][u]);
                }
            }
        }
    }
    g.mat(Mat::Wood, frame);
    let (z0, z1) = (-back - 0.004, -back + 0.040);
    for i in 1..panes.0 {
        let x = -h + o.w * i as f32 / panes.0 as f32;
        g.boxy(v3(x - 0.015, o.sill, z0), v3(x + 0.015, head(x) - 0.004, z1 - 0.006));
    }
    for j in 1..panes.1 {
        let a = half(lines(j)) - 0.004;
        if a > 0.05 {
            g.boxy(v3(-a, lines(j) - 0.014, z0), v3(a, lines(j) + 0.014, z1 - 0.009));
        }
    }
    let frame_at = Hole { x: 0.0, ..o };
    g.arch_trim(frame_at, -back, &[v2(-0.006, -0.004), v2(0.055, -0.004), v2(0.055, 0.040), v2(0.040, 0.055), v2(-0.006, 0.055)], 14);
    g.boxy(v3(-h, o.sill, z0), v3(h, o.sill + 0.060, z1 + 0.018));
    g.bevel(v3(-h - 0.07, o.sill - 0.055, -back), v3(h + 0.07, o.sill + 0.004, 0.075), 0.010);
    if irons > 0 {
        g.mat(Mat::Iron, IRON);
        let z = -back * 0.40;
        for k in 0..irons {
            let x = -h + o.w * (k as f32 + 0.5) / irons as f32;
            g.bar(v3(x, o.sill - 0.01, z), v3(x, head(x) + 0.01, z), 0.011, 0.011, 7);
        }
        for t in [0.28f32, 0.72] {
            let y = mix(o.sill, o.spring, t);
            g.boxy(v3(-h, y - 0.014, z - 0.016), v3(h, y + 0.014, z + 0.016));
        }
    }
}

/// A full sack lying down along x, its neck tied at the +x end and the side it
/// lies on gone flat. About 0.62 long; it rests at y = 0.
pub fn sack(g: &mut Geo, cloth: Tint, seed: f32) {
    let (l, r) = (0.27f32, v2(0.155, 0.205));
    let at = |a: f32, t: f32| {
        // t: 0 at the sewn end, 1 at the neck.
        let body = (1.0 - (2.0 * t - 0.92).abs().powf(2.6)).max(0.0).powf(0.42);
        let neck = smooth(0.80, 1.0, t);
        let k = mix(body, 0.17, neck);
        // It is gathered in towards the string, and sags between.
        let pleat = 1.0 + 0.10 * smooth(0.55, 0.95, t) * (a * 9.0 + seed).sin() + 0.035 * noise3(v3(a.cos() * 2.0 + seed, a.sin() * 2.0, t * 4.0));
        let sew = 1.0 + 0.5 * smooth(0.10, 0.0, t);
        // The bottom is a flat seam, and the sack fills out from it.
        let full = mix(0.07, 1.0, smooth(0.0, 0.17, t).sqrt());
        let p = v3(mix(-l, l, t), r.x * k * full * pleat * a.sin() + 0.030 * neck, r.y * k * pleat * sew * a.cos());
        let low = -r.x * 0.62;
        p.with_y(if p.y < low { low - (low - p.y) * 0.10 } else { p.y } - low + r.x * 0.036)
    };
    g.mat(Mat::Cloth, cloth);
    skin(g, 26, 14, |i, j| at(TAU * i as f32 / 26.0, j as f32 / 14.0));
    let sewn = at(0.0, 0.0).lerp(at(PI, 0.0), 0.5);
    for i in 0..26 {
        let q = |i: usize| at(TAU * (i % 26) as f32 / 26.0, 0.0);
        g.tri(sewn - Vec3::X * 0.004, q(i), q(i + 1));
    }
    // What sticks out past the string.
    let c = (at(0.0, 1.0) + at(PI, 1.0)) * 0.5;
    let ear = |a: f32, t: f32| {
        let q = mix(0.030, 0.082, t.powf(0.7)) * (1.0 + 0.22 * t * (a * 5.0 + seed).sin());
        c + v3(-0.004 + 0.080 * t, q * a.sin() - 0.020 * t * t, q * a.cos() * 1.15)
    };
    skin(g, 20, 4, |i, j| ear(TAU * i as f32 / 20.0, j as f32 / 4.0));
    for i in 0..20 {
        let q = |i: usize| ear(TAU * (i % 20) as f32 / 20.0, 1.0);
        g.tri(c + Vec3::X * 0.02, q(i + 1), q(i));
    }
    g.mat(Mat::Bark, ROPE);
    let tie: Vec<Vec3> = (0..12).map(|i| { let a = TAU * i as f32 / 12.0; c + v3(-0.004, 0.032 * a.sin(), 0.042 * a.cos()) }).collect();
    g.sweep(&ngon(5, 0.009, 0.0), &tie, Vec3::X, true, false);
}

/// A closed tube of cloth: `f(i, j)` goes round with i and along with j, and
/// the way each corner faces is worked out from its neighbours.
pub fn skin(g: &mut Geo, nu: usize, nv: usize, f: impl Fn(usize, usize) -> Vec3) {
    let p: Vec<Vec<Vec3>> = (0..=nv).map(|j| (0..nu).map(|i| f(i, j)).collect()).collect();
    let face = |i: usize, j: usize| {
        let du = p[j][(i + 1) % nu] - p[j][(i + nu - 1) % nu];
        let dv = p[(j + 1).min(nv)][i] - p[j.saturating_sub(1)][i];
        du.cross(dv).normalize_or_zero()
    };
    // Out is out all over, so it is settled once, by most of them.
    let out: f32 = (0..=nv)
        .map(|j| {
            let mid = p[j].iter().sum::<Vec3>() / nu as f32;
            (0..nu).map(|i| face(i, j).dot(p[j][i] - mid)).sum::<f32>()
        })
        .sum();
    let at: Vec<Vec<u32>> = (0..=nv).map(|j| (0..=nu).map(|i| g.vert(p[j][i % nu], face(i % nu, j) * out.signum(), v2(i as f32 * 0.05, j as f32 * 0.06))).collect()).collect();
    for j in 0..nv {
        for i in 0..nu {
            let (a, b, c, d) = (at[j][i], at[j][i + 1], at[j + 1][i + 1], at[j + 1][i]);
            for t in [[a, b, c], [a, c, d]] {
                if out > 0.0 { g.index3(t[0], t[1], t[2]) } else { g.index3(t[0], t[2], t[1]) }
            }
        }
    }
}

/// A pressed bale, `s` in size, standing on y = 0 with its middle over the
/// origin, corded across its length and swelling between the cords.
pub fn bale(g: &mut Geo, s: Vec3, cloth: Tint, seed: f32) {
    let h = s * 0.5;
    let cords = [-0.30f32, 0.30];
    let round = |a: f32| {
        let (c, q) = (a.cos(), a.sin());
        let k = 1.0 / (c.abs().powi(7) + q.abs().powi(7)).powf(1.0 / 7.0);
        v2(c * k, q * k)
    };
    let at = |a: f32, x: f32| {
        let nip = cords.iter().map(|c| (-((x - c) / 0.050).powi(2)).exp()).fold(0.0, f32::max);
        let end = 1.0 - 0.55 * smooth(0.86, 1.0, x.abs()).powi(3);
        let q = round(a);
        let k = end * (1.0 - 0.045 * nip) * (1.0 + 0.018 * noise3(v3(q.x * 2.0 + seed, q.y * 2.0, x * 5.0)));
        let p = v3(x * h.x, q.y * h.y * k, q.x * h.z * k);
        // What it stands on has pressed it flat.
        v3(p.x, p.y.max(-h.y * 0.955) + h.y * 0.955, p.z)
    };
    const N: usize = 32;
    let xs: Vec<f32> = vec![-1.0, -0.985, -0.94, -0.86, -0.62, -0.42, -0.35, -0.30, -0.25, -0.18, 0.0, 0.18, 0.25, 0.30, 0.35, 0.42, 0.62, 0.86, 0.94, 0.985, 1.0];
    g.mat(Mat::Cloth, cloth);
    skin(g, N, xs.len() - 1, |i, j| at(TAU * i as f32 / N as f32, xs[j]));
    for e in [-1.0f32, 1.0] {
        let rim = |i: usize| at(TAU * (i % N) as f32 / N as f32, e);
        let c = v3(e * (h.x + 0.004), h.y, 0.0);
        for i in 0..N {
            if e > 0.0 { g.tri(c, rim(i + 1), rim(i)) } else { g.tri(c, rim(i), rim(i + 1)) }
        }
    }
    g.mat(Mat::Bark, ROPE);
    for x in cords {
        let ring: Vec<Vec3> = (0..N).map(|i| { let p = at(TAU * i as f32 / N as f32, x); let m = v3(p.x, h.y, 0.0); m + (p - m) * 1.012 }).map(|p| p.with_y(p.y.max(0.006))).collect();
        g.sweep(&ngon(6, 0.012, 0.0), &ring, Vec3::X, true, false);
    }
}

/// A crate `s` across with a rope round it both ways and a label tied on,
/// standing on y = 0. The label is on the +z side.
pub fn roped(g: &mut Geo, s: f32) {
    g.at(Vec3::Y * s * 0.5, |g| {
        g.add(&props::crate_box(s));
        let (e, r) = (s * 0.5 + 0.007, 0.011);
        g.mat(Mat::Bark, ROPE);
        for turn in [0.0f32, FRAC_PI_2] {
            g.turn(turn, |g| {
                // Up one side, over, and down the other. It is not seen underneath.
                let p = [v3(0.0, -s * 0.5, e), v3(0.0, e - 0.02, e), v3(0.0, e, e - 0.02), v3(0.0, e, -e + 0.02), v3(0.0, e - 0.02, -e), v3(0.0, -s * 0.5, -e)];
                g.sweep(&ngon(6, r, 0.0), &p, Vec3::X, false, true);
            });
        }
        g.at(v3(0.0, e + 0.008, 0.0), |g| g.with(Affine3A::from_scale(v3(0.030, 0.020, 0.030)), |g| crate::places::figures::ball(g, 10)));
        g.place(v3(0.035, s * 0.16, e + 0.010), Quat::from_rotation_z(-0.16), |g| tag(g));
    });
}

/// A label on a string, hanging down from the origin against something at -z.
pub fn tag(g: &mut Geo) {
    g.mat(Mat::Bark, ROPE);
    g.bar(v3(-0.030, 0.045, 0.004), v3(0.0, -0.010, 0.002), 0.0025, 0.0025, 4);
    g.mat(Mat::Paper, [0.70, 0.63, 0.47]);
    let p = [v2(-0.034, -0.125), v2(0.034, -0.125), v2(0.034, -0.022), v2(0.018, 0.0), v2(-0.018, 0.0), v2(-0.034, -0.022)];
    super::town::cut(g, &p, -0.001, 0.0015);
    g.mat(Mat::Paper, [0.10, 0.09, 0.09]);
    for (y, x) in [(-0.045f32, 0.024f32), (-0.062, 0.018), (-0.095, 0.022)] {
        g.boxy(v3(-0.024, y - 0.002, 0.0012), v3(x, y + 0.002, 0.0021));
    }
}

/// An account book lying on y = 0: boards, a spine along -x, and pages set in a
/// little on the other three sides. `s` is its size.
pub fn ledger(g: &mut Geo, s: Vec3, dye: Tint) {
    let (h, b) = (s * 0.5, 0.006f32);
    let h = v3(h.x, s.y, h.z);
    g.mat(Mat::Leather, dye);
    for y in [0.0, h.y - b] {
        g.bevel(v3(-h.x + 0.004, y, -h.z), v3(h.x, y + b, h.z), 0.002);
    }
    // The spine: rounded, with raised bands.
    let spine = |k: f32| -> Vec<Vec2> {
        let mut p = vec![v2(0.012, 0.0), v2(0.012, h.y)];
        p.extend((0..=8).map(|i| { let a = PI * i as f32 / 8.0; v2(-(0.013 + k) * a.sin(), h.y * 0.5 + (h.y * 0.5 + k * 0.3) * a.cos()) }));
        p
    };
    let run = |g: &mut Geo, z0: f32, z1: f32, k: f32| {
        g.place(v3(-h.x + 0.012, 0.0, 0.0), Quat::IDENTITY, |g| super::town::cut(g, &spine(k), z0, z1));
    };
    run(g, -h.z, h.z, 0.0);
    g.mat(Mat::Leather, shade(dye, 0.80));
    for t in [-0.62f32, -0.22, 0.22, 0.62] {
        run(g, h.z * t - 0.007, h.z * t + 0.007, 0.004);
    }
    // Pages, in a few gatherings that do not quite agree.
    let n = ((h.y - 2.0 * b) / 0.012).round().max(2.0) as usize;
    for k in 0..n {
        let (y0, y1) = (b + (h.y - 2.0 * b) * k as f32 / n as f32, b + (h.y - 2.0 * b) * (k + 1) as f32 / n as f32);
        let j = hash01(k as i32, (s.y * 1e4) as i32, 3) * 0.004;
        g.mat(Mat::Paper, shade([0.76, 0.71, 0.58], 0.90 + 25.0 * j));
        g.boxy(v3(-h.x + 0.012, y0, -h.z + 0.009 + j), v3(h.x - 0.009 - j, y1 + 0.0004, h.z - 0.012 + j));
    }
    // A label pasted on the front.
    g.mat(Mat::Paper, [0.72, 0.66, 0.50]);
    g.boxy(v3(-0.05, h.y - 0.001, -h.z * 0.56), v3(0.07, h.y + 0.0009, -h.z * 0.18));
}

/// One slope of slates, laid in courses from the eaves up: `a` to `b` along the
/// eaves and `c` to `d` along the top, both left to right seen from outside.
/// Each course laps the one below it, so its lower edge stands proud. Only the
/// outside is made. `r` decides which have slipped, and which have gone.
#[allow(clippy::too_many_arguments)]
pub fn slates(g: &mut Geo, r: &mut Rng, a: Vec3, b: Vec3, c: Vec3, d: Vec3, course: f32, wide: f32, tint: Tint) {
    let up = (c - a + d - b) * 0.5;
    let up = up - (b - a) * (up.dot(b - a) / (b - a).length_squared());
    let n = (up.length() / course).round().max(1.0) as usize;
    let out = (b - a).cross(up).normalize();
    let (thick, along) = (0.026f32, (b - a).normalize());
    // The boards they are nailed to, which show where one is missing.
    g.mat(Mat::Wood, [0.065, 0.060, 0.052]);
    g.tri(a, b, d);
    g.tri(a, d, c);
    for j in 0..n {
        let (t0, t1) = (j as f32 / n as f32, (j + 1) as f32 / n as f32);
        let (l0, r0, l1, r1) = (a.lerp(c, t0), b.lerp(d, t0), a.lerp(c, t1), b.lerp(d, t1));
        let m = ((l0.distance(r0) / wide).round() as usize).max(1);
        // Weed and sand keep to the lower part, where it is shallowest washed.
        let low = smooth(0.42, 0.0, t0);
        // Every other course begins with a half.
        let shift = (j % 2) as f32 * 0.5;
        for k in 0..m + j % 2 {
            let (s0, s1) = (((k as f32 - shift) / m as f32).max(0.0), ((k as f32 + 1.0 - shift) / m as f32).min(1.0));
            let own = r.range(0.84, 1.14);
            let green = low * r.f() * r.f();
            let dye = [mix(tint[0], 0.17, green), mix(tint[1], 0.25, green), mix(tint[2], 0.18, green)].map(|c| c * own);
            let slip = if j > 0 && r.chance(0.018) { r.range(0.05, 0.15) * course } else { 0.0 };
            let gone = j > 0 && j + 1 < n && slip == 0.0 && r.chance(0.008);
            let down = (l0 - l1).normalize() * slip;
            let lift = |p: Vec3, h: f32| p + out * h + down;
            let gap = along * 0.004;
            let (p, q) = (lift(l0.lerp(r0, s0), thick) + gap, lift(l0.lerp(r0, s1), thick) - gap);
            let (u, v) = (lift(l1.lerp(r1, s0), 0.004), lift(l1.lerp(r1, s1), 0.004));
            if gone {
                continue;
            }
            g.mat(Mat::Slate, dye);
            g.quad(p, q, v, u);
            g.mat(Mat::Slate, dye.map(|c| c * 0.42));
            g.quad(p - out * (thick - 0.001), q - out * (thick - 0.001), q, p);
        }
    }
}
