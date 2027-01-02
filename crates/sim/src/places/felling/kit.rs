//! What every place in the Felling has some of: ways through a fallen trunk,
//! banks held up with logs, ropes, rough carpentry, and the sky.

use super::wood;
use crate::geo::*;
use crate::level::*;
use crate::places::gothic::{shade, Tint};
use crate::places::greenwood::dial;
use crate::places::vestibule::part;
use crate::rng::{mix, noise2, Rng};
use crate::world::World;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const DEAL: Tint = [0.92, 0.74, 0.52];
pub const OLD: Tint = [0.62, 0.54, 0.44];
pub const BLACK: Tint = [0.27, 0.25, 0.24];
pub const HEMP: Tint = [0.40, 0.30, 0.19];

/// What the clocks go by: four, until somebody lets it be later.
pub const REST: &[(&str, f32)] = &[("", 16.0), ("evening", 18.4)];

/// The sky of the whole floor: the afternoon that stopped, and after it.
pub fn hour(h: f32) -> Env {
    let a = super::sky();
    let t = ((h - 16.0) / 2.4).clamp(0.0, 1.0);
    if t == 0.0 {
        return a;
    }
    let m = |a: Vec3, b: [f32; 3]| a.lerp(Vec3::from(b), t);
    Env {
        sun_dir: a.sun_dir.lerp(v3(-0.70, 0.075, -0.71), t).normalize(),
        sun: m(a.sun, [2.5, 0.86, 0.26]),
        zenith: m(a.zenith, [0.075, 0.105, 0.245]),
        horizon: m(a.horizon, [0.66, 0.31, 0.20]),
        glow: m(a.glow, [0.86, 0.29, 0.09]),
        ground: m(a.ground, [0.16, 0.10, 0.08]),
        cloud_lit: m(a.cloud_lit, [1.0, 0.46, 0.30]),
        cloud_dark: m(a.cloud_dark, [0.20, 0.16, 0.24]),
        ambient_up: m(a.ambient_up, [0.165, 0.170, 0.275]),
        ambient_down: m(a.ambient_down, [0.110, 0.082, 0.070]),
        mist: m(a.mist, [0.42, 0.23, 0.18]),
        exposure: mix(a.exposure, 1.72, t),
        wind: 0.55 * t,
        motes: 0.3 * t,
        ..a
    }
}

/// Give a place that sky, and the hour everybody else has.
pub fn under_it(w: &mut World, b: &mut AreaBuilder, area: usize, id: &'static str, sky: fn(f32) -> Env) {
    b.a.open_sky = true;
    b.a.day = Some((id, sky));
    b.a.env = sky(16.0);
    let mut d = dial(id, area, v3(0.0, -60.0, 0.0), 0.0, "", REST);
    d.pace = 0.5;
    w.dials.push(d);
}

/// A part that is only looked at.
#[allow(clippy::too_many_arguments)]
pub fn seen(w: &mut World, area: usize, id: &'static str, pose: Iso, mesh: Mesh, motion: Motion, by: Drive, speed: f32, noise: Noise) -> usize {
    let k = part(w, id, area, pose, mesh, motion, by, speed, noise);
    w.parts[k].solid = false;
    k
}

/// And one that is only walked into.
#[allow(clippy::too_many_arguments)]
pub fn felt(w: &mut World, area: usize, id: &'static str, pose: Iso, hull: Mesh, motion: Motion, by: Drive, speed: f32) -> usize {
    let k = part(w, id, area, pose, Mesh::default(), motion, by, speed, Noise::None);
    w.meshes.push(hull);
    w.parts[k].hull = Some(w.meshes.len() - 1);
    k
}

/// A part with a plainer shape to walk into.
#[allow(clippy::too_many_arguments)]
pub fn both(w: &mut World, area: usize, id: &'static str, pose: Iso, mesh: Mesh, hull: Mesh, motion: Motion, by: Drive, speed: f32, noise: Noise) -> usize {
    let k = part(w, id, area, pose, mesh, motion, by, speed, noise);
    w.meshes.push(hull);
    w.parts[k].hull = Some(w.meshes.len() - 1);
    k
}

pub fn boxes(all: &[(Vec3, Vec3)]) -> Mesh {
    let mut g = Geo::new(Mat::Wood);
    all.iter().for_each(|(a, b)| g.boxy(*a, *b));
    g.mesh
}

// ---- Ways through ----

/// The way sawn through a trunk that fell across the path.
pub const WAY: Hole = Hole { x: 0.0, w: 2.5, sill: 0.0, spring: 1.35, rise: 1.0 };
const THICK: f32 = 2.05;
const MID: f32 = 1.42;

/// A beech that came down across the path long before all this, and the way
/// sawn through it for carts. The path is along z, and the floor of it at 0.
pub fn trunk(g: &mut Geo, left: f32, right: f32, seed: u64) {
    let half = WAY.w * 0.5;
    let fat = |x: f32| THICK * mix(1.06, 0.90, (x + left) / (left + right));
    let at = |x: f32, a: f32| {
        let n = 1.0 + 0.030 * (a * 3.0 + x * 0.5 + seed as f32).sin() + 0.018 * (a * 7.0 - x * 1.3).sin();
        v3(x, MID + a.sin() * fat(x) * n, a.cos() * fat(x) * n)
    };
    // The arch: how high the way is, so far across.
    let high = |x: f32| WAY.spring + (half * half - x * x).max(0.0).sqrt() * WAY.rise;
    let from = |x: f32| {
        // Where round the trunk its side meets the top of the way.
        let (mut lo, mut hi) = (-FRAC_PI_2 * 0.5, FRAC_PI_2);
        for _ in 0..24 {
            let m = (lo + hi) * 0.5;
            if at(x, m).y < high(x) { lo = m } else { hi = m }
        }
        lo
    };
    let skin = |g: &mut Geo, xs: &[f32], arc: &dyn Fn(f32) -> (f32, f32)| {
        let m = 30;
        let ang = |x: f32, k: usize| { let (a, b) = arc(x); mix(a, b, k as f32 / m as f32) };
        g.mat(Mat::Beech, [0.92, 0.92, 0.88]);
        for x in xs.windows(2) {
            for k in 0..m {
                let q = [(x[0], k), (x[1], k), (x[1], k + 1), (x[0], k + 1)].map(|(x, k)| {
                    let a = ang(x, k);
                    let n = (at(x, a + 0.05) - at(x, a - 0.05)).cross(Vec3::X).normalize();
                    let p = at(x, a);
                    // Leaves have lain on it, and it is greener underneath.
                    let c = mix(0.66, 1.0, ((a.sin() + 1.0) * 0.7).min(1.0));
                    g.mat(Mat::Beech, [0.92 * c, 0.94 * c, 0.84 * c]);
                    g.vert(p, if n.dot(v3(0.0, a.sin(), a.cos())) < 0.0 { -n } else { n }, v2(p.x, a * THICK))
                });
                g.index3(q[0], q[1], q[2]);
                g.index3(q[0], q[2], q[3]);
            }
        }
    };
    let run = |a: f32, b: f32| -> Vec<f32> { let n = ((b - a) / 0.45).ceil() as usize; (0..=n).map(|i| mix(a, b, i as f32 / n as f32)).collect() };
    let first = g.mesh.idx.len();
    skin(g, &run(-left, -half), &|_| (-FRAC_PI_2, TAU - FRAC_PI_2));
    skin(g, &run(half, right), &|_| (-FRAC_PI_2, TAU - FRAC_PI_2));
    let over: Vec<f32> = (0..=14).map(|i| -half * (PI * i as f32 / 14.0).cos()).collect();
    skin(g, &over, &|x| (from(x), PI - from(x)));
    // Whichever way round those came out, they face out.
    let Mesh { verts, idx, .. } = &mut g.mesh;
    for t in idx[first..].chunks_exact_mut(3) {
        let p = |i: u32| Vec3::from(verts[i as usize].pos);
        if (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0])).dot(verts[t[0] as usize].n()) < 0.0 {
            t.swap(1, 2);
        }
    }
    // Sawn faces, on either side of the way and over it.
    let pale = |y: f32| shade([1.02, 0.80, 0.55], mix(0.62, 1.0, (y / 1.6).clamp(0.0, 1.0)));
    let side = |x: f32, y: f32| { let a = ((y - MID) / fat(x)).clamp(-1.0, 1.0).asin(); at(x, a).z.min(-at(x, PI - a).z) };
    for s in [-1.0f32, 1.0] {
        let n = 8;
        for i in 0..n {
            let (y0, y1) = (mix(-0.4, WAY.spring, i as f32 / n as f32), mix(-0.4, WAY.spring, (i + 1) as f32 / n as f32));
            let (w0, w1) = (side(s * half, y0), side(s * half, y1));
            g.mat(Mat::Wood, pale(y0));
            let p = |y: f32, z: f32| v3(s * half, y, z);
            if s > 0.0 { g.quad(p(y0, -w0), p(y0, w0), p(y1, w1), p(y1, -w1)) } else { g.quad(p(y0, w0), p(y0, -w0), p(y1, -w1), p(y1, w1)) }
        }
    }
    for x in over.windows(2) {
        let (y0, y1) = (high(x[0]), high(x[1]));
        let (w0, w1) = (side(x[0], y0), side(x[1], y1));
        g.mat(Mat::Wood, shade(pale(2.0), 0.9));
        g.quad(v3(x[0], y0, -w0), v3(x[1], y1, -w1), v3(x[1], y1, w1), v3(x[0], y0, w0));
    }
    // Its ends: one sawn, and the other where it came out of the ground.
    for (x, s) in [(-left, -1.0f32), (right, 1.0)] {
        let m = 30;
        let ring: Vec<Vec3> = (0..m).map(|k| at(x, -s * TAU * k as f32 / m as f32)).collect();
        wood::sawn(g, v3(x, MID, 0.0), &ring, seed + (s > 0.0) as u64);
    }
    // What the floor of it is.
    g.mat(Mat::Litter, [0.80, 0.78, 0.74]);
    g.boxy(v3(-half, -0.5, -THICK), v3(half, 0.0, THICK));
}

/// A way out of a place through such a trunk, or a way into one. `at` stands
/// in the middle of it, looking back at whoever is coming.
pub fn way(b: &mut AreaBuilder, name: &str, at: Iso, far_side: bool, left: f32, right: f32, seed: u64) {
    b.solid(&format!("trunk, {name}"), Support::Rests, |g| g.place(at.p, at.q, |g| g.turn(if far_side { PI } else { 0.0 }, |g| trunk(g, left, right, seed))));
    b.portal(name, at, WAY);
    b.opening(name, &[at.point(v3(0.0, 0.0, 3.6)), at.point(v3(0.0, 0.0, 0.5))]);
}

// ---- Carpentry ----

/// A bank held up with logs laid one on another, from `a` to `b` along x,
/// facing +z, and a boarded edge along the top of it that goes back `deep`.
pub fn revet(g: &mut Geo, a: f32, b: f32, z: f32, foot: f32, top: f32, deep: f32, seed: u64) {
    let mut r = Rng::new(seed);
    let rad = 0.165;
    let rows = ((top - foot + 0.5) / (rad * 1.86)).ceil() as usize;
    for j in 0..rows {
        let y = top - 0.10 - rad - j as f32 * rad * 1.86;
        let mut x = a - r.f() * 2.0;
        while x < b {
            let e = (x + r.range(3.4, 6.2)).min(b);
            let s = x.max(a);
            let k = r.range(0.70, 1.02);
            let bow = r.s() * 0.012;
            g.mat(Mat::Beech, [0.92 * k, 0.90 * k, 0.84 * k]);
            let n = 4;
            g.loft(n + 1, Vec3::Y, false, false, 9, |i| v3(mix(s, e, i as f32 / n as f32), y + bow * (i as f32 * PI / n as f32).sin(), z - 0.02), |i, k| {
                Vec2::from_angle(TAU * k as f32 / 9.0) * rad * (1.0 + 0.04 * ((i * 3 + k * 2) as f32).sin())
            });
            g.mat(Mat::Wood, [0.72 * k, 0.58 * k, 0.40 * k]);
            for (x, s) in [(s, -1.0f32), (e, 1.0)] {
                let ring: Vec<Vec3> = (0..9).map(|k| v3(x, y, z - 0.02) + v3(0.0, (s * TAU * k as f32 / 9.0).sin(), (s * TAU * k as f32 / 9.0).cos()) * rad * 0.98).collect();
                for k in 0..9 {
                    g.tri(v3(x + s * 0.004, y, z - 0.02), ring[(k + 1) % 9], ring[k]);
                }
            }
            x = e + 0.03;
        }
    }
    g.mat(Mat::Earth, [0.16, 0.12, 0.09]);
    g.boxy(v3(a, foot - 1.0, z - 0.62), v3(b, top - 0.12, z - 0.10));
    // Posts driven in along the front of it.
    let n = ((b - a) / 2.6).round().max(1.0) as usize;
    for i in 0..=n {
        let x = mix(a + 0.15, b - 0.15, i as f32 / n as f32);
        g.mat(Mat::Beech, shade([0.86, 0.85, 0.80], r.range(0.8, 1.05)));
        g.bar(v3(x, foot - 0.9, z + 0.27), v3(x + r.s() * 0.03, top - 0.14, z + 0.21), 0.115, 0.095, 9);
    }
    // And boards, so that nobody goes down between the logs and the earth.
    let m = ((b - a) / 0.30).round() as usize;
    for i in 0..m {
        let (x0, x1) = (mix(a, b, i as f32 / m as f32), mix(a, b, (i + 1) as f32 / m as f32));
        g.mat(Mat::Wood, shade(OLD, r.range(0.80, 1.12)));
        g.bevel(v3(x0 + 0.005, top - 0.075, z - deep + r.s() * 0.05), v3(x1 - 0.005, top + 0.003 * r.int(3) as f32, z + 0.34 + r.s() * 0.03), 0.007);
    }
}

/// Boards laid across from `a` to `b` along x, with their tops at `b.y`.
pub fn decking(g: &mut Geo, a: Vec3, b: Vec3, wide: f32, dye: Tint, seed: u64) {
    let mut r = Rng::new(seed);
    let n = ((b.x - a.x) / wide).round().max(1.0) as usize;
    for i in 0..n {
        let (x0, x1) = (mix(a.x, b.x, i as f32 / n as f32), mix(a.x, b.x, (i + 1) as f32 / n as f32));
        g.mat(Mat::Wood, shade(dye, r.range(0.84, 1.10)));
        g.bevel(v3(x0 + 0.004, a.y, a.z + r.f() * 0.03), v3(x1 - 0.004, b.y - 0.002 * r.int(3) as f32, b.z - r.f() * 0.03), 0.006);
    }
}

/// Steps straight up towards -z, each one a length of split log on a stack.
pub fn steps(g: &mut Geo, x0: f32, x1: f32, z: f32, from: f32, to: f32, go: f32, low: f32, seed: u64) {
    let n = ((to - from) / 0.36).ceil() as usize;
    let mut r = Rng::new(seed);
    for i in 0..n {
        let y = mix(from, to, (i + 1) as f32 / n as f32);
        let (za, zb) = (z - go * (i + 1) as f32, z - go * i as f32);
        g.mat(Mat::Wood, shade(OLD, r.range(0.70, 0.85)));
        g.boxy(v3(x0 + 0.05, low, za + 0.004), v3(x1 - 0.05, y - 0.07, zb - 0.03));
        g.mat(Mat::Wood, shade(DEAL, r.range(0.80, 1.0)));
        g.bevel(v3(x0, y - 0.075, za + 0.002), v3(x1, y, zb + 0.02), 0.012);
    }
}

/// A rope from one place to another, sagging by `sag`.
pub fn rope(g: &mut Geo, a: Vec3, b: Vec3, sag: f32, r: f32) {
    let n = ((a.distance(b) / 0.6).ceil() as usize).clamp(2, 60);
    let up = if (b - a).normalize_or(Vec3::Y).y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
    g.mat(Mat::Cloth, HEMP);
    g.loft(n + 1, up, false, true, 7, |i| { let t = i as f32 / n as f32; a.lerp(b, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t) }, |i, k| {
        let a = TAU * k as f32 / 7.0 + i as f32 * 0.9;
        Vec2::from_angle(a) * r * (1.0 + 0.16 * (a * 3.0 - i as f32 * 2.7).cos())
    });
}

/// A turn or two of it round something lying along `d`.
pub fn lashing(g: &mut Geo, at: Vec3, d: Vec3, r: f32, turns: usize) {
    g.mat(Mat::Cloth, shade(HEMP, 0.9));
    let d = d.normalize();
    let u = d.any_orthonormal_vector();
    let v = d.cross(u);
    for k in 0..turns {
        let ring: Vec<Vec3> = (0..14).map(|i| { let a = TAU * i as f32 / 14.0; at + d * 0.036 * (k as f32 - turns as f32 * 0.5 + 0.5) + (u * a.cos() + v * a.sin()) * (r + 0.010) }).collect();
        g.sweep(&ngon(5, 0.017, 0.0), &ring, d, true, false);
    }
}

/// A pole with its bark on.
pub fn pole(g: &mut Geo, a: Vec3, b: Vec3, r0: f32, r1: f32) {
    g.mat(Mat::Beech, [0.88, 0.87, 0.82]);
    g.bar(a, b, r0, r1, 9);
}

/// A paper nailed up, facing along its own z.
pub fn paper(b: &mut AreaBuilder, id: &'static str, prompt: &'static str, doc: &'static str, at: Iso, size: Vec2) {
    b.solid(&format!("paper {id}"), Support::Fixed, |g| g.place(at.p, at.q, |g| {
        g.mat(Mat::Paper, [0.95, 0.91, 0.81]);
        g.boxy(v3(-size.x * 0.5, -size.y * 0.5, 0.0), v3(size.x * 0.5, size.y * 0.5, 0.007));
        g.mat(Mat::Iron, BLACK);
        g.at(v3(0.0, size.y * 0.5 - 0.018, 0.007), |g| g.boxy(Vec3::splat(-0.006), Vec3::splat(0.006)));
        // Lines of it, for anybody too far off to read them.
        g.mat(Mat::Cloth, [0.30, 0.26, 0.22]);
        let n = (size.y / 0.034) as usize;
        for i in 2..n {
            let y = size.y * 0.5 - 0.034 * i as f32;
            let w = size.x * (0.5 - 0.06 - 0.12 * noise2(v2(i as f32 * 1.7, size.y), 8).abs());
            g.boxy(v3(-size.x * 0.44, y - 0.003, 0.0068), v3(w - size.x * 0.06, y + 0.003, 0.0076));
        }
    }));
    b.interact(Interact::new(id, prompt, Verb::Read(doc), at.point(Vec3::Z * 0.01), size.max_element() * 0.6 + 0.08, 2.6).facing(at.dir(Vec3::Z)));
}

/// A post with a paper on it, standing at `at` and facing its own +z.
pub fn notice(b: &mut AreaBuilder, id: &'static str, prompt: &'static str, doc: &'static str, at: Iso) {
    b.solid(&format!("post for {id}"), Support::Rests, |g| g.place(at.p, at.q, |g| {
        g.mat(Mat::Wood, OLD);
        g.bevel(v3(-0.055, -0.5, -0.11), v3(0.055, 1.80, -0.012), 0.010);
        g.mat(Mat::Wood, shade(DEAL, 0.86));
        g.bevel(v3(-0.21, 1.14, -0.018), v3(0.21, 1.72, -0.002), 0.005);
    }));
    paper(b, id, prompt, doc, Iso::new(at.point(Vec3::Y * 1.43), at.q), v2(0.30, 0.42));
}
