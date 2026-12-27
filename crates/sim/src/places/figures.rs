//! People, statues, trees and stones: anything a box would spoil.

use crate::geo::*;
use crate::rng::{fbm3, noise3, smooth, Rng};
use crate::sdf::*;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Cloth hanging in `n` rounded folds with sharp valleys between them, as a
/// carver cuts it. 0 in the valleys, 1 on the crowns. `a` goes once round.
pub fn pleats(a: f32, y: f32, n: f32, seed: f32) -> f32 {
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

/// Where a block has parted: flat chips at all angles, each with its own
/// height, as stone breaks and nothing else does.
pub fn chipped(p: Vec2, size: f32, seed: f32) -> f32 {
    let q = p / size;
    let c = q.floor();
    let any = |i: Vec2, k: f32| noise3(v3(i.x * 1.37 + 0.41, i.y * 1.61 + 0.23, seed + k * 3.7)) * 1.6;
    let mut best = (f32::MAX, 0.0);
    for j in -1..=1 {
        for i in -1..=1 {
            let at = c + v2(i as f32, j as f32);
            let mid = at + 0.5 + 0.45 * v2(any(at, 1.0), any(at, 2.0));
            let d = (q - mid).length_squared();
            if d < best.0 {
                best = (d, 0.34 * any(at, 3.0) + (q - mid).dot(v2(any(at, 4.0), any(at, 5.0))) * 0.75);
            }
        }
    }
    best.1 * size
}

/// How far above the break a point is, in a figure broken off at `y`.
fn parted(p: Vec3, y: f32) -> f32 {
    let q = v2(p.x, p.z);
    let d = p.y - (y + 0.16 * p.x - 0.12 * p.z);
    // The chips are dear, and make no odds away from it.
    if d.abs() > 0.75 { d } else { d - chipped(q, 1.10, y) * 0.50 - chipped(q, 0.45, y + 5.0) * 0.30 }
}

/// The part of it between two heights, broken off at each. What was inside
/// the stone comes out as `Mat::Rock`: put it in place with `set`.
pub fn hooded_part(cell: f32, y0: f32, y1: f32) -> Mesh {
    part(cell, y0, y1, false)
}

/// The head of the one that fell. Somebody had begun on a face in there, and
/// left the chisel marks, and most of one side has since come away.
pub fn fallen_head(cell: f32) -> Mesh {
    part(cell, 7.40, 11.0, true)
}

/// A face as far as the first carver takes it: planes, and no likeness.
fn blocked_out(p: Vec3) -> f32 {
    let q = Quat::from_rotation_x(0.10).inverse() * (p - v3(0.0, 8.36, 0.36));
    if q.length() > 1.4 {
        return q.length() - 1.0;
    }
    let s = v3(q.x.abs(), q.y, q.z);
    let mut d = ellipsoid(q, v3(0.0, 0.02, -0.02), v3(0.47, 0.80, 0.50));
    // The front of it is flat to either side of the nose.
    d = smax(d, s.dot(v3(0.42, 0.0, 0.908)) - 0.475, 0.07);
    d = smax(d, q.dot(v3(0.0, 0.42, 0.908)) - 0.55, 0.05);
    // Brow, nose, cheek, mouth and chin.
    d = smin(d, limb(s, v3(0.03, 0.215, 0.475), v3(0.31, 0.190, 0.330), 0.060, 0.050), 0.05);
    d = smin(d, limb(q, v3(0.0, 0.20, 0.475), v3(0.0, -0.130, 0.615), 0.045, 0.085), 0.045);
    d = smin(d, sphere(s, v3(0.075, -0.150, 0.520), 0.060), 0.03);
    d = smax(d, -ellipsoid(s, v3(0.190, 0.085, 0.500), v3(0.120, 0.075, 0.120)), 0.05);
    d = smin(d, ellipsoid(s, v3(0.185, 0.075, 0.365), v3(0.095, 0.058, 0.072)), 0.02);
    d = smin(d, limb(s, v3(0.0, -0.315, 0.475), v3(0.115, -0.325, 0.410), 0.042, 0.022), 0.03);
    d = smin(d, limb(s, v3(0.0, -0.405, 0.465), v3(0.090, -0.395, 0.410), 0.046, 0.028), 0.03);
    d = smax(d, -limb(s, v3(0.0, -0.360, 0.530), v3(0.130, -0.355, 0.450), 0.020, 0.012), 0.012);
    d = smin(d, sphere(q, v3(0.0, -0.585, 0.400), 0.105), 0.10);
    // The lids are down: that much was agreed.
    d = d.max(-(limb(s, v3(0.105, 0.048, 0.470), v3(0.270, 0.050, 0.395), 0.012, 0.010)));
    d
}

/// Set a broken figure in place, dyed as `add_dyed` would, except that where
/// it is broken it is rough.
pub fn set(g: &mut Geo, m: &Mesh, rough: [f32; 3]) {
    let first = g.mesh.verts.len();
    g.add_dyed(m);
    for (v, o) in g.mesh.verts[first..].iter_mut().zip(&m.verts) {
        if o.mat & 0xff == Mat::Rock as u32 {
            v.mat = Mat::Rock as u32 | FROM_SIDES;
            for c in 0..3 {
                v.color[c] = (o.color[c] as f32 * rough[c]) as u8;
            }
        }
    }
}

fn part(cell: f32, y0: f32, y1: f32, faced: bool) -> Mesh {
    let tip = Quat::from_rotation_x(0.16).inverse();
    let hollow = move |p: Vec3| {
        let q = tip * (p - v3(0.0, 8.45, 0.05));
        // Tall, narrow, and pointed at the top like a window.
        let w = 0.56 * smooth(1.25, 0.1, q.y) + 0.02;
        ellipsoid(q, v3(0.0, -0.05, 1.05), v3(w.max(0.05), 1.12, 1.02))
    };
    // Below the neck there is no hood to be hollow.
    let hooded = y1 > 8.0;
    // How far outside the part that is wanted.
    let beyond = move |p: Vec3| {
        let under = if y0 > 0.0 { -parted(p, y0) } else { -9.0 };
        under.max(if y1 < 10.0 { parted(p, y1) } else { -9.0 }) * 0.75
    };
    let face = move |p: Vec3| {
        let q = v2(p.y - 8.10, p.z);
        // A piece has come off it, from over one eye to the corner of the jaw.
        let gone = p.dot(v3(-0.80, -0.36, 0.48)) - 8.36 * -0.36 - 0.52 + chipped(q, 0.30, 2.0) * 0.55;
        (blocked_out(p), gone * 0.8)
    };
    // Seen from below, on its back, the gap under a mantle is only a nuisance.
    let lined = if y0 > 0.0 && !hooded { 0.42 } else { 0.06 };
    let body = move |p: Vec3| {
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
        let (deep, edge) = if lined > 0.1 { (0.05, 0.0) } else { (0.13, 0.035) };
        let trim = edge * smooth(0.04, 0.0, (p.y - hem - 0.22).abs() - 0.07);
        let cape = robe(p, hem, 8.15, v2(1.94, 1.38), v2(0.72, 0.62)) - (pleats(a, p.y, 19.0, 3.3) * deep - 0.03) * fall - trim;
        d = smin(d, cape, lined);
        if lined > 0.1 {
            d = smin(d, robe(p, hem - 1.1, hem + 0.5, v2(1.45, 1.05), v2(1.96, 1.40)), 0.25);
        }
        // Cowl and hood, drawn up to a point.
        d = smin(d, ellipsoid(p, v3(0.0, 7.72, 0.16), v3(1.12, 0.40, 1.02)), 0.22);
        let q = tip * (p - v3(0.0, 8.45, 0.05));
        let mut hood = limb(q, v3(0.0, -0.25, 0.05), v3(0.0, 0.62, 0.02), 1.00, 0.70);
        hood = smin(hood, limb(q, v3(0.0, 0.85, -0.05), v3(0.0, 1.95, -0.40), 0.50, 0.05), 0.55);
        hood += (q.y * 2.6 + q.z * 2.0).sin() * 0.025 - 0.045 * (0.5 + 0.5 * (q.y * 5.0 - q.z * 6.0 + (q.x * 2.0).sin()).sin()).powi(3);
        d = smin(d, hood, 0.18);
        if hooded {
            let hollow = hollow(p);
            d = smax(d, -hollow, 0.10);
            // Turned back at the edge, a good thick roll of it.
            d = smin(d, v2(hood, hollow).length() - 0.075, 0.07);
        }
        d += noise3(p * 3.1) * 0.018;
        if faced {
            let (face, gone) = face(p);
            d = smin(d, face.max(gone), 0.03);
        }
        d.max(-p.y)
    };
    let f = move |p: Vec3| {
        let cut = beyond(p);
        if cut > 0.10 { cut } else { body(p).max(cut) }
    };
    let (lo, hi) = (v3(-2.7, y0.max(0.0) - 0.7, -2.4), v3(2.7, y1.min(10.2) + 0.7, 2.9));
    let (lo, hi) = if y0 > 7.0 { (lo.with_x(-1.7).with_z(-1.7), hi.with_x(1.7).with_z(1.8)) } else { (lo, hi) };
    let mut m = sculpt_near(lo, hi, cell, 1.5, Mat::Carved, [1.0; 3], &f);
    if lined > 0.1 {
        agree(&mut m);
    }
    inlay(&mut m, Mat::Rock, |p, _| {
        let fresh = (-0.8 - beyond(p)).max(body(p) - cell * (0.4 * noise3(p * 5.0) - 0.5));
        let (at, gone) = if faced { face(p) } else { (9.0, -9.0) };
        fresh.min((gone.abs() - 0.6 * cell).max(at))
    });
    for v in &mut m.verts {
        let (p, n) = (v.p(), v.n());
        let in_face = if faced { face(p) } else { (9.0, -9.0) };
        let broken = v.mat == Mat::Rock as u32;
        // Rain has not been at the inside of the stone for as long.
        let mut c = if broken { 0.86 + 0.24 * noise3(p * 4.0) } else { 1.0 };
        let mut sky = 1.0;
        if hooded {
            // Nothing looks back out of the hood.
            let k = smooth(0.02, 0.16, hollow(p));
            let depth = smooth(1.05, 0.45, p.z - 0.05);
            c *= 1.0 - (1.0 - k) * if faced { 0.12 + 0.62 * depth } else { 0.55 + 0.43 * depth };
            sky = 0.15 + 0.85 * k;
            if faced && in_face.0.abs() < 0.10 {
                // Tooth of the chisel, all one way.
                c = c.max(0.42) * (0.90 + 0.10 * ((p.y * 1.6 + p.x * 0.7) * 38.0 + 2.0 * noise3(p * 3.0)).sin());
                sky = sky.max(0.40);
            }
        }
        // The creases hold what the crowns have lost.
        let e = 3.0 * cell;
        c *= 1.0 - if lined > 0.1 { 0.20 } else { 0.55 } * (1.0 - f(p + n * e) / e).clamp(0.0, 1.0).powi(2);
        let c = (c * 255.0).min(255.0) as u8;
        v.color = [c, c, c, (255.0 * sky) as u8];
        // Laid on from the sides, wherever it ends up.
        v.mat |= FROM_SIDES;
    }
    thin(&mut m, cell * 0.07);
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
                // Hemmed, or there is a slot to look into between the two.
                let mut hem = |a: Vec3, b: Vec3, out: Vec3| {
                    let (a, b) = if (b - a).cross(down).dot(out) < 0.0 { (a, b) } else { (b, a) };
                    g.quad(b, a, a + down, b + down);
                };
                if i == 0 {
                    hem(a, d, Vec3::NEG_Z);
                }
                if i == n - 1 {
                    hem(b, c, Vec3::Z);
                }
                if j == 3 {
                    hem(a, b, v3(s, -1.0, 0.0));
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

/// A piece of something carved, about one unit across and square once: folds
/// on the side that was seen, broken everywhere else.
pub fn shard(seed: u64) -> Mesh {
    let mut rng = Rng::new(seed);
    let k = seed as f32;
    let e = v3(rng.range(0.38, 0.52), rng.range(0.26, 0.36), rng.range(0.30, 0.46));
    let cuts: Vec<(Vec3, f32)> = (0..5)
        .map(|i| (v3(rng.s(), 0.7 * rng.s(), if i < 3 { -rng.f() } else { rng.s() }).normalize_or(Vec3::NEG_Z), rng.range(0.20, 0.34)))
        .collect();
    let folded = rng.chance(0.65);
    let worked = move |p: Vec3| {
        let folds = if folded { 0.085 * (1.0 - pleats(p.x * 2.6, p.y * 2.0, 17.0, k)) } else { 0.02 * smooth(0.014, 0.004, (p.y - 0.05).abs()) };
        boxd(p, Vec3::ZERO, e, 0.015) + if p.z > 0.0 { folds * smooth(e.z - 0.20, e.z - 0.05, p.z) } else { 0.0 }
    };
    let broken = move |p: Vec3| {
        let mut d = f32::MIN;
        for (i, (n, r)) in cuts.iter().enumerate() {
            let mut e = p.dot(*n) - r;
            if e.abs() < 0.16 {
                let u = n.any_orthonormal_vector();
                e -= chipped(v2(p.dot(u), p.dot(n.cross(u))), 0.26, k + i as f32) * 0.5;
            }
            d = d.max(e);
        }
        d * 0.8
    };
    let f = |p: Vec3| worked(p).max(broken(p));
    let mut m = sculpt_near(Vec3::splat(-0.68), Vec3::splat(0.68), 0.040, 1.5, Mat::Carved, [1.0; 3], &f);
    for v in &mut m.verts {
        let p = v.p();
        let c = if broken(p) > worked(p) {
            v.mat = Mat::Rock as u32;
            0.86 + 0.24 * noise3(p * 9.0)
        } else {
            1.0
        };
        v.color[..3].fill((255.0 * c.min(1.0)) as u8);
        v.mat |= FROM_SIDES;
    }
    thin(&mut m, 0.003);
    m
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
