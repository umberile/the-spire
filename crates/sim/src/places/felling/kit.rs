//! What every place in the Felling has some of: ways through a fallen trunk,
//! banks held up with logs, ropes, rough carpentry, and the sky.

use super::wood;
use crate::dials::Dial;
use crate::geo::*;
use crate::level::*;
use crate::places::gothic::{shade, Tint};
use crate::places::vestibule::part;
use crate::rng::{smooth, mix, noise2, Rng};
use crate::world::World;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const DEAL: Tint = [0.92, 0.74, 0.52];
pub const OLD: Tint = [0.62, 0.54, 0.44];
pub const BLACK: Tint = [0.27, 0.25, 0.24];
pub const HEMP: Tint = [0.40, 0.30, 0.19];

/// What the clocks go by: four, until somebody lets it be later.
pub const REST: &[(&str, f32)] = &[("", FOUR), ("evening", 18.4)];
/// The hour it has been since it was told to wait.
pub const FOUR: f32 = 16.0;

/// What keeps the hour of a place, which nothing but the evening moves.
pub fn clock(id: &'static str, area: usize, pace: f32) -> Dial {
    Dial { id, area, pose: Iso::ID, reach: 0.0, blade: "", rest: REST, pace, deaf: "evening" }
}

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
    w.dials.push(clock(id, area, 0.5));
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
    // How far out the skin is at a height, in front and behind.
    let side = |x: f32, y: f32, back: bool| {
        let turn = |a: f32| if back { PI - a } else { a };
        let (mut lo, mut hi) = (-FRAC_PI_2, FRAC_PI_2);
        for _ in 0..24 {
            let m = (lo + hi) * 0.5;
            if at(x, turn(m)).y < y { lo = m } else { hi = m }
        }
        at(x, turn(lo)).z + if back { -0.01 } else { 0.01 }
    };
    for s in [-1.0f32, 1.0] {
        let n = 8;
        for i in 0..n {
            let (y0, y1) = (mix(-0.4, WAY.spring, i as f32 / n as f32), mix(-0.4, WAY.spring, (i + 1) as f32 / n as f32));
            let (w0, w1, v0, v1) = (side(s * half, y0, false), side(s * half, y1, false), side(s * half, y0, true), side(s * half, y1, true));
            g.mat(Mat::Wood, pale(y0));
            let p = |y: f32, z: f32| v3(s * half, y, z);
            if s > 0.0 { g.quad(p(y0, v0), p(y0, w0), p(y1, w1), p(y1, v1)) } else { g.quad(p(y0, w0), p(y0, v0), p(y1, v1), p(y1, w1)) }
        }
    }
    for x in over.windows(2) {
        let (y0, y1) = (high(x[0]), high(x[1]));
        let (w0, w1, v0, v1) = (side(x[0], y0, false), side(x[1], y1, false), side(x[0], y0, true), side(x[1], y1, true));
        g.mat(Mat::Wood, shade(pale(2.0), 0.9));
        g.quad(v3(x[0], y0, v0), v3(x[1], y1, v1), v3(x[1], y1, w1), v3(x[0], y0, w0));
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

// ---- Stone ----

/// A mass of rock in beds, standing on the four corners `poly`: left to right
/// along the side that faces +z, and on round. Its top is ground, and level.
pub fn mass(g: &mut Geo, poly: &[Vec2; 4], foot: f32, top: f32, rough: f32, seed: i32) {
    rock(g, poly, foot, top, rough, 0.0, seed)
}
/// The same, with a top that has been out in all weathers.
pub fn crag(g: &mut Geo, poly: &[Vec2; 4], foot: f32, top: f32, rough: f32, seed: i32) {
    rock(g, poly, foot, top, rough, 1.0, seed)
}
fn rock(g: &mut Geo, poly: &[Vec2; 4], foot: f32, top: f32, rough: f32, wild: f32, seed: i32) {
    let rows = ((top - foot) / 0.34).ceil() as usize;
    let count = |i: usize| (poly[i].distance(poly[(i + 1) % 4]).max(poly[(i + 2) % 4].distance(poly[(i + 3) % 4])) / 0.36).ceil().max(1.0) as usize;
    // It goes up and down in beds, as the sides of it do.
    let high = |p: Vec2| {
        let h = 1.5 * noise2(p * 0.21, seed + 50) + 0.7 * noise2(p * 0.7, seed + 51);
        let s = h / 0.55;
        top + wild * (0.55 * (s.floor() + smooth(0.35, 0.65, s - s.floor())) + 0.14 * noise2(p * 1.9, seed + 52)).max(-1.6)
    };
    for i in 0..4 {
        let (a, b) = (poly[i], poly[(i + 1) % 4]);
        let long = a.distance(b);
        let d = (b - a) / long;
        let out = v2(-d.y, d.x);
        let m = count(i);
        let at = |i: usize, j: usize| {
            let u = long * i as f32 / m as f32;
            let p = a + d * u;
            let y = mix(foot, high(p), j as f32 / rows as f32);
            // Nothing at the corners, so that the sides meet there.
            let ends = (u / 0.5).min((long - u) / 0.5).clamp(0.0, 1.0);
            let lip = (rows - j) as f32 / 1.5;
            let o = crate::places::cliff::stand_out(v3(p.x, y, p.y) * 1.8, (u + p.x + p.y) * 1.8, 0.0, seed) * 0.5;
            // And whole blocks that were never squared off, or that fell out.
            let (bx, by) = ((u / 1.3 + 0.5 * (y / 0.95).floor()).floor() as i32, (y / 0.95).floor() as i32);
            let o = o + 0.75 * (crate::rng::hash01(bx, by, seed + 40) - 0.35);
            let q = p + out * (o * rough).max(-0.16) * ends * lip.min(1.0);
            v3(q.x, y, q.y)
        };
        for i in 0..m {
            for j in 0..rows {
                let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                let nn = (q[1] - q[0]).cross(q[3] - q[0]).normalize_or(v3(out.x, 0.0, out.y));
                let v = q.map(|p| {
                    let k = 1.0 + 0.28 * noise2(v2(p.x * 0.5 + p.z * 0.5, p.y * 1.5), 250);
                    g.mat(Mat::Cliff, [k, k * 0.97, k * 0.93]);
                    g.vert(p, nn, v2(p.x + p.z, p.y))
                });
                v.iter().for_each(|&i| g.mesh.verts[i as usize].mat |= FROM_SIDES);
                g.index3(v[0], v[1], v[2]);
                g.index3(v[0], v[2], v[3]);
            }
        }
    }
    let (m, n) = (count(0), count(1));
    let at = |i: usize, j: usize| {
        let (s, t) = (i as f32 / m as f32, j as f32 / n as f32);
        let p = poly[0].lerp(poly[1], s).lerp(poly[3].lerp(poly[2], s), t);
        v3(p.x, high(p), p.y)
    };
    for i in 0..m {
        for j in 0..n {
            let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            let steep = (q[1] - q[0]).cross(q[3] - q[0]).normalize_or(Vec3::Y).y < 0.72;
            let first = g.mesh.verts.len();
            if steep { g.mat(Mat::Cliff, [0.95; 3]) } else { g.mat(Mat::Litter, [1.25, 1.22, 1.14]) };
            g.quad(q[0], q[1], q[2], q[3]);
            if steep { g.mesh.verts[first..].iter_mut().for_each(|v| v.mat |= FROM_SIDES) }
        }
    }
}

/// A piece of a bed of rock: flat on top, broken all round, `w` by `d`, and
/// its top at 0. To look at, and to walk on.
pub fn flagstone(w: f32, d: f32, h: f32, seed: u64) -> [Mesh; 2] {
    let mut r = Rng::new(seed);
    let n = 11;
    let rim: Vec<Vec2> = (0..n).map(|k| {
        let a = TAU * (k as f32 + 0.30 * r.s()) / n as f32;
        let e = Vec2::from_angle(a);
        // Squarer than round.
        let f = 1.0 / (e.x.abs().powi(4) + e.y.abs().powi(4)).powf(0.25);
        e * f * v2(w, d) * 0.5 * r.range(0.90, 1.04)
    }).collect();
    let low: Vec<(f32, f32)> = (0..n).map(|_| (r.range(0.35, 0.65), r.range(0.75, 1.0))).collect();
    let mut g = Geo::default();
    let ring = |i: usize, k: usize| {
        let k = k % n;
        let (s, y) = match i { 0 => (low[k].0, -h * low[k].1), 1 => (0.90, -h * 0.55), 2 => (1.02, -h * 0.20), 3 => (1.0, -0.02), _ => (0.95, 0.0) };
        v3(rim[k].x * s, y, rim[k].y * s)
    };
    for k in 0..n {
        for i in 0..4 {
            let c = r.range(0.80, 1.12);
            g.mat(Mat::Cliff, [1.05 * c, 1.0 * c, 0.93 * c]);
            let first = g.mesh.verts.len();
            g.quad(ring(i, k + 1), ring(i, k), ring(i + 1, k), ring(i + 1, k + 1));
            g.mesh.verts[first..].iter_mut().for_each(|v| v.mat |= FROM_SIDES);
        }
        g.mat(Mat::Rock, [0.86, 0.82, 0.74]);
        g.tri(Vec3::ZERO, ring(4, k + 1), ring(4, k));
        g.mat(Mat::Cliff, [0.7, 0.66, 0.6]);
        g.tri(v3(0.0, -h * 0.9, 0.0), ring(0, k), ring(0, k + 1));
    }
    let mut hull = Geo::new(Mat::Rock);
    let flat: Vec<Vec2> = rim.iter().map(|p| v2(p.x, -p.y) * 0.97).rev().collect();
    hull.prism(&flat, -h * 0.7, 0.0);
    [own(g.mesh), hull.mesh]
}

/// For things that move: texture laid on from three sides stays where it is
/// in the world, so here it is made the thing's own.
pub fn own(mut m: Mesh) -> Mesh {
    for v in &mut m.verts {
        if v.mat & FROM_SIDES != 0 {
            let [x, y, z] = v.pos;
            let n = [v.normal[0], v.normal[1], v.normal[2]].map(|c| (c as i32).abs());
            v.uv = if n[1] >= n[0] && n[1] >= n[2] { [x, z] } else if n[0] >= n[2] { [z, y] } else { [x, y] };
            v.mat &= !FROM_SIDES;
        }
    }
    m
}

/// Smoke or dust that has got as far as this, and no further.
pub fn billow(g: &mut Geo, at: Vec3, s: f32, dye: Tint, seed: u64) {
    use crate::sdf::*;
    static SHAPES: std::sync::OnceLock<Vec<Mesh>> = std::sync::OnceLock::new();
    let all = SHAPES.get_or_init(|| (0..5u64).map(|k| {
        let mut r = Rng::new(7300 + k);
        // Lumps upon lumps, all the way round: nothing flat about it.
        let big: Vec<(Vec3, f32)> = (0..7).map(|_| (super::wood::about(&mut r) * r.range(0.25, 0.55), r.range(0.34, 0.52))).collect();
        let small: Vec<(Vec3, f32)> = (0..30).map(|_| {
            let (c, k) = big[(r.f() * 6.99) as usize];
            (c + super::wood::about(&mut r).normalize_or(Vec3::Y) * k * 0.92, r.range(0.12, 0.25))
        }).collect();
        let f = move |p: Vec3| {
            let d = big.iter().fold(9.0f32, |d, (c, k)| smin(d, p.distance(*c) - k, 0.07));
            let d = small.iter().fold(d, |d, (c, k)| smin(d, p.distance(*c) - k, 0.035));
            d + 0.045 * crate::rng::fbm3(p * 5.0 + k as f32 * 7.0, 2)
        };
        let mut m = sculpt(Vec3::splat(-1.35), Vec3::splat(1.35), 0.085, Mat::Plaster, [1.0; 3], &f);
        // Dark in the folds and below, paler where it has rolled out.
        for v in &mut m.verts {
            let q = Vec3::from(v.pos);
            let c = (0.42 + 0.50 * ((q.length() - 0.45) / 0.65).clamp(0.0, 1.0) + 0.12 * q.y).clamp(0.3, 1.0);
            (0..3).for_each(|i| v.color[i] = (v.color[i] as f32 * c) as u8);
        }
        m
    }).collect());
    let mut m = all[seed as usize % all.len()].clone();
    m.verts.iter_mut().for_each(|v| (0..3).for_each(|i| v.color[i] = (v.color[i] as f32 * dye[i]).min(255.0) as u8));
    let turn = Quat::from_rotation_y(seed as f32 * 1.7 + at.x * 3.0 + at.y * 2.0);
    g.place(at, turn, |g| g.with(glam::Affine3A::from_scale(Vec3::splat(s)), |g| g.add(&m)));
}

/// A tongue of fire, `h` high, standing at `at` and leaning by `lean`. It has
/// got as far as this as well.
pub fn lick(g: &mut Geo, at: Vec3, h: f32, lean: Vec3, r: &mut Rng) {
    let (a, b) = (r.f() * TAU, r.f() * TAU);
    let wide = h * r.range(0.075, 0.14);
    let n = 8;
    let line = |t: f32| at + lean * h * t * t + Vec3::Y * (h * t - 0.10) + v3((t * 5.0 + a).sin(), 0.0, (t * 4.3 + b).cos()) * 0.13 * h * t;
    for k in 0..n {
        let (t0, t1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
        let fat = |t: f32| wide * (1.0 - t).powf(0.8) * (0.35 + 2.6 * t * (1.0 - t) * (1.2 - t));
        // Yellow at the foot, and red where it goes out.
        let hot = (1.0 - t0).powf(1.3);
        g.mat(Mat::Glow, [0.24 + 0.62 * hot, 0.035 + 0.27 * hot * hot, 0.004 + 0.045 * hot.powi(3)]);
        let ring = |t: f32, j: usize| { let c = TAU * j as f32 / 6.0 + t * 1.3; line(t) + v3(c.cos(), 0.0, c.sin() * 0.7) * fat(t) };
        for j in 0..6 {
            g.quad(ring(t0, j + 1), ring(t0, j), ring(t1, j), ring(t1, j + 1));
        }
    }
}

/// A working driven through rock along -z, from `z0` back to `z1`, its floor at
/// `y`: square at the ends, and anyhow in between.
pub fn drive(g: &mut Geo, x: f32, y: f32, z0: f32, z1: f32, w: f32, h: f32, seed: i32) {
    let n = ((z0 - z1) / 0.42).ceil() as usize;
    let half = w * 0.5;
    // Up the left, over, and down the right.
    let mut rim = vec![];
    for i in 0..=6 { rim.push((v2(-half, h * i as f32 / 6.0), v2(-1.0, 0.0))) }
    for i in 1..6 { rim.push((v2(-half + w * i as f32 / 6.0, h), v2(0.0, 1.0))) }
    for i in 0..=6 { rim.push((v2(half, h * (1.0 - i as f32 / 6.0)), v2(1.0, 0.0))) }
    let at = |i: usize, k: usize| {
        let z = mix(z0, z1, i as f32 / n as f32);
        let (p, o) = rim[k];
        let ends = ((i.min(n - i)) as f32 / 1.5).min(1.0);
        let foot = if p.y < 0.01 { 0.4 } else { 1.0 };
        let d = (0.16 + 0.24 * noise2(v2(z * 0.9, k as f32 * 0.55), seed) + 0.12 * noise2(v2(z * 2.3, k as f32 * 1.4), seed + 1)).max(0.0) * ends * foot;
        let o = if k == 6 || k == 11 { (o + v2(0.0, 1.0)).normalize_or(o) } else { o };
        v3(x + p.x + o.x * d, y + p.y + o.y.max(0.0) * d, z)
    };
    for i in 0..n {
        for k in 0..rim.len() - 1 {
            let c = 1.0 + 0.3 * noise2(v2(i as f32 * 0.5, k as f32 * 0.7), seed + 2);
            g.mat(Mat::Cliff, [0.62 * c, 0.60 * c, 0.58 * c]);
            let first = g.mesh.verts.len();
            g.quad(at(i, k + 1), at(i, k), at(i + 1, k), at(i + 1, k + 1));
            g.mesh.verts[first..].iter_mut().for_each(|v| v.mat |= FROM_SIDES);
        }
        g.mat(Mat::Ground, [0.0, 0.75, 0.0]);
        let last = rim.len() - 1;
        g.quad(at(i, 0), at(i, last), at(i + 1, last), at(i + 1, 0));
    }
}

/// Two posts and a cap, for holding up a hill.
pub fn prop(g: &mut Geo, x: f32, y: f32, z: f32, w: f32, h: f32, seed: u64) {
    let mut r = Rng::new(seed);
    for s in [-1.0f32, 1.0] {
        pole(g, v3(x + s * (w * 0.5 - 0.11), y - 0.15, z + r.s() * 0.04), v3(x + s * (w * 0.5 - 0.15), y + h - 0.20, z), 0.085, 0.080);
    }
    pole(g, v3(x - w * 0.5 - 0.1, y + h - 0.12, z), v3(x + w * 0.5 + 0.1, y + h - 0.12, z + r.s() * 0.03), 0.095, 0.090);
}

/// A lamp on a nail, and the light of it.
pub fn lamp(b: &mut AreaBuilder, at: Vec3, out: Vec3, bright: f32) {
    let p = at + out * 0.15;
    b.solid("lamps", Support::Fixed, |g| {
        g.mat(Mat::Iron, BLACK);
        g.bar(at - out * 0.62 + Vec3::Y * 0.17, p + Vec3::Y * 0.17, 0.010, 0.008, 6);
        g.at(p, |g| {
            g.lathe(&[v2(0.0, -0.12), v2(0.055, -0.12), v2(0.060, -0.09), v2(0.050, -0.085), v2(0.0, -0.085)], 12);
            g.lathe(&[v2(0.0, 0.06), v2(0.062, 0.06), v2(0.040, 0.11), v2(0.015, 0.125), v2(0.0, 0.125)], 12);
            for k in 0..4 {
                let a = TAU * (k as f32 + 0.5) / 4.0;
                g.bar(v3(a.cos(), 0.0, a.sin()) * 0.050 - Vec3::Y * 0.09, v3(a.cos(), 0.0, a.sin()) * 0.050 + Vec3::Y * 0.065, 0.004, 0.004, 5);
            }
            let ring: Vec<Vec3> = (0..10).map(|i| { let a = TAU * i as f32 / 10.0; v3(0.0, 0.145 + 0.025 * a.sin(), 0.025 * a.cos()) }).collect();
            g.sweep(&ngon(5, 0.004, 0.0), &ring, Vec3::X, true, false);
            g.mat(Mat::Glow, [2.4, 1.25, 0.36]);
            g.lathe(&[v2(0.0, -0.075), v2(0.014, -0.055), v2(0.010, -0.02), v2(0.0, 0.015)], 8);
        });
    });
    b.a.lights.push(Light { pos: p, color: v3(1.0, 0.56, 0.22) * bright, radius: 9.0, shadow: false, flicker: 0.0 });
}

/// Words on a board fixed to something, a finger thick.
pub fn board(b: &mut AreaBuilder, name: &str, at: Iso, (w, h): (f32, f32), size: f32, text: &'static str, paint: Tint, ink: Tint) {
    b.solid(name, Support::Fixed, |g| g.place(at.p, at.q, |g| {
        g.mat(Mat::Wood, paint);
        g.bevel(v3(-w * 0.5 - 0.03, -h * 0.5 - 0.03, -0.012), v3(w * 0.5 + 0.03, h * 0.5 + 0.03, 0.022), 0.006);
    }));
    b.a.signs.push(Sign { text, pose: Iso::new(at.point(Vec3::Z * 0.0226), at.q), w, h, size, ink, ..Default::default() });
}
