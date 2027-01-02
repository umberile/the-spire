//! The big beech, and the rope on it. It was half-way down when everything
//! stopped. Down, it is a bridge, and its great fork fills the gap in the wall;
//! back up, it leans over the court with its crown in front of the view.

use super::wood::{self, lie, Beech};
use crate::geo::*;
use crate::level::*;
use crate::places::gothic::shade;
use crate::rng::{mix, smooth, Rng};
use crate::world::World;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

/// What it turns on, over its stump.
pub const HINGE: Vec3 = Vec3::new(0.0, 1.45, 3.5);
/// How far up it leans, and how far below level it lies.
pub const LEAN: f32 = 0.400;
pub const LIES: f32 = -0.032;
/// Where along it the fork is, and how much of it can be walked on.
pub const FORK: f32 = 18.3;
pub const CLEAR: f32 = 26.6;
const LONG: f32 = 43.0;

/// How thick it is, and how high above its middle the flat of it has been hewn.
pub fn thick(a: f32) -> f32 {
    if a < 27.0 { 1.22 - 0.0165 * a } else { mix(0.775, 0.10, ((a - 27.0) / (LONG - 27.0)).powf(0.8)) }
}
pub fn flat(a: f32) -> f32 {
    0.80 - 0.0125 * a
}
pub fn pose(x: f32) -> Iso {
    Iso::new(HINGE, Quat::from_rotation_x(mix(LEAN, LIES, x)))
}
/// Somewhere on the hewn side, so far along: leaning at 0, lying at 1.
pub fn on(a: f32, x: f32) -> Vec3 {
    pose(x).point(v3(0.0, flat(a), -a))
}

fn bole() -> Mesh {
    let mut g = Geo::new(Mat::Beech);
    let n = 46;
    let at = |i: usize| -0.12 + (LONG - 0.4) * (i as f32 / n as f32).powf(1.12);
    let seg = 30;
    g.loft(n + 1, Vec3::Y, false, false, seg, |i| { let a = at(i); v3(0.30 * ((a - 27.0).max(0.0) * 0.20).sin() - 0.05 * (a * 0.31).sin() * smooth(3.0, 9.0, a), 0.0, -a) }, |i, k| {
        let (a, t) = (at(i), TAU * k as f32 / seg as f32);
        let butt = (-(a.max(0.0)) / 1.3).exp() * 0.26 * (0.5 + 0.5 * (t * 5.0).cos());
        let r = (thick(a) + butt) * (1.0 + 0.030 * (t * 3.0 + a * 0.45).sin());
        let p = Vec2::from_angle(t) * r;
        // The upper side has been taken off level, as far as anybody need walk.
        let top = mix(flat(a), 9.0, smooth(CLEAR + 0.7, CLEAR + 1.5, a));
        v2(p.x, p.y.min(top))
    });
    // The hewn face: one long chip after another, taken off along the grain.
    let mut r = Rng::new(301);
    let half = |a: f32| (thick(a).powi(2) - flat(a).powi(2)).max(0.05).sqrt() * 0.985;
    let n = 6;
    for j in 0..n {
        let (u, v) = (mix(-1.0, 1.0, j as f32 / n as f32), mix(-1.0, 1.0, (j + 1) as f32 / n as f32));
        let mut a = -0.05 - 0.3 * r.f();
        while a < CLEAR + 0.8 {
            let b = (a + r.range(0.5, 1.5)).min(CLEAR + 0.9);
            let (deep, tip) = (r.range(0.001, 0.005), r.range(0.0, 0.002));
            let k = r.range(0.90, 1.05);
            let p = |u: f32, a: f32, y: f32| v3(u * half(a.max(0.0)), flat(a) + 0.014 - y, -a.max(-0.05));
            let m = (a + b) * 0.5 + 0.1;
            let rows = [(a, tip), (m, deep + 0.002), (b, 0.006)];
            for q in rows.windows(2) {
                let c = [p(u, q[0].0, q[0].1), p(v, q[0].0, q[0].1), p(v, q[1].0, q[1].1), p(u, q[1].0, q[1].1)];
                let nn = (c[1] - c[0]).cross(c[3] - c[0]).normalize_or(Vec3::Y);
                let rim = if j == 0 || j == n - 1 { 0.86 } else { 1.0 };
                g.mat(Mat::Wood, shade([1.06, 0.84, 0.57], k * rim));
                let i = c.map(|c| g.vert(c, nn, v2(-c.z, c.x * 0.55 + 0.31)));
                g.index3(i[0], i[1], i[2]);
                g.index3(i[0], i[2], i[3]);
            }
            g.quad(p(u, b, 0.006), p(v, b, 0.006), p(v, b, -0.002), p(u, b, -0.002));
            a = b;
        }
    }
    // Where it was cut through: pale, with a beard of splinters.
    g.mat(Mat::Wood, [1.10, 0.90, 0.63]);
    let ring: Vec<Vec3> = (0..seg).map(|k| { let t = TAU * k as f32 / seg as f32; let p = Vec2::from_angle(t) * 1.25; v3(p.x, p.y.min(flat(0.0)), 0.125) }).collect();
    for k in 0..seg {
        g.tri(v3(0.0, 0.0, 0.15), ring[k], ring[(k + 1) % seg]);
    }
    for i in 0..30 {
        let p = v3(mix(-1.0, 1.0, (i as f32 + r.f()) / 30.0), -0.55 + r.s() * 0.16, 0.10);
        g.bar(p, p + v3(r.s() * 0.05, r.s() * 0.06, r.range(0.10, 0.46)), 0.040, 0.004, 4);
    }
    // The fork: two limbs as thick as trees, and everything that grew on them.
    g.mat(Mat::Beech, [1.0; 3]);
    for l in fork() {
        g.loft(9, Vec3::Z, false, true, 12, |i| at3(&l.0, i as f32 / 8.0), |i, k| Vec2::from_angle(TAU * k as f32 / 12.0) * mix(l.1, l.2, i as f32 / 8.0));
    }
    g.mesh
}

fn at3(p: &[Vec3; 3], t: f32) -> Vec3 {
    p[0] * (1.0 - t) * (1.0 - t) + p[1] * 2.0 * t * (1.0 - t) + p[2] * t * t
}

/// The limbs of the fork: where each goes, and how thick it is at either end.
fn fork() -> Vec<([Vec3; 3], f32, f32)> {
    let z = -FORK;
    let mut v = vec![
        ([v3(-0.30, 0.1, z + 0.5), v3(-0.75, 1.5, z + 0.1), v3(-1.15, 4.6, z - 0.9)], 0.46, 0.20),
        ([v3(0.32, 0.1, z + 0.4), v3(0.70, 1.4, z - 0.1), v3(1.20, 4.9, z - 0.6)], 0.42, 0.18),
        ([v3(-0.05, 0.4, z + 0.3), v3(0.05, 1.8, z + 0.2), v3(-0.15, 5.4, z - 1.3)], 0.34, 0.14),
        ([v3(-0.7, -0.1, z + 0.3), v3(-1.3, 0.1, z), v3(-1.62, 2.3, z - 0.3)], 0.22, 0.08),
        ([v3(0.7, -0.1, z + 0.2), v3(1.3, 0.1, z), v3(1.62, 2.4, z - 0.2)], 0.21, 0.08),
    ];
    let mut r = Rng::new(302);
    for i in 0..14 {
        let l = v[i % 3].0;
        let t = r.range(0.22, 0.85);
        let p = at3(&l, t);
        let to = v3(r.s() * 1.55, p.y + r.range(-0.3, 1.2), z + r.s() * 0.5);
        v.push(([p, p.lerp(to, 0.5) + Vec3::Y * 0.15, to], 0.085, 0.025));
    }
    v
}

pub fn build(w: &mut World, b: &mut AreaBuilder) {
    // ---- What it came off ----
    b.solid("the stump", Support::Rests, |g| {
        let at = v3(0.0, lie(0.0, 3.6), 3.75);
        g.mat(Mat::Beech, [0.96, 0.96, 0.93]);
        let ys = [-0.7f32, 0.0, 0.12, 0.32, 0.60];
        g.loft(5, Vec3::X, false, false, 34, |i| at + Vec3::Y * ys[i], |i, k| {
            let a = TAU * k as f32 / 34.0;
            let foot = (-ys[i].max(0.0) / 0.42).exp() * (0.15 + 0.62 * (0.5 + 0.5 * (a * 7.0).cos()).powi(2));
            Vec2::from_angle(a) * 1.28 * (1.0 + foot)
        });
        g.mat(Mat::Wood, [1.08, 0.88, 0.61]);
        let rim = |k: usize| { let a = TAU * (k % 34) as f32 / 34.0; at + v3(a.cos(), 0.0, -a.sin()) * 1.28 * (1.0 + (-0.60f32 / 0.42).exp() * (0.15 + 0.62 * (0.5 + 0.5 * (a * 7.0).cos()).powi(2))) + Vec3::Y * 0.60 };
        wood::sawn(g, at + Vec3::Y * 0.61, &(0..34).map(rim).collect::<Vec<_>>(), 303);
        let mut r = Rng::new(303);
        for i in 0..26 {
            let p = at + v3(mix(-0.85, 0.85, (i as f32 + 0.5) / 26.0), 0.58, -0.55 + r.s() * 0.18);
            g.bar(p, p + v3(r.s() * 0.03, r.range(0.08, 0.42), r.s() * 0.05), 0.045, 0.004, 4);
        }
    });
    platform(b);

    // ---- The tree ----
    let hull = {
        let mut g = Geo::new(Mat::Wood);
        let n = 21;
        let a = |i: usize| -0.10 + (LONG - 2.0) * i as f32 / n as f32;
        g.loft(n + 1, Vec3::Y, false, true, 12, |i| v3(0.0, 0.0, -a(i)), |i, k| {
            let p = Vec2::from_angle(TAU * (k as f32 + 0.5) / 12.0) * thick(a(i));
            v2(p.x, p.y.min(if a(i) < CLEAR + 1.0 { flat(a(i)) + 0.01 } else { 9.0 }))
        });
        g.boxy(v3(-1.66, -1.9, -FORK - 0.55), v3(1.66, 4.6, -FORK + 0.55));
        g.mesh
    };
    w.meshes.push(hull);
    let hull = w.meshes.len() - 1;
    let k = crate::places::vestibule::part(w, "beech", 0, pose(0.0), bole(), Motion::Fall { axis: Vec3::X, angle: LIES - LEAN }, Drive::Flag("tree"), 0.62, Noise::Tree);
    w.parts[k].hull = Some(hull);
    w.stopped.push(Stopped {
        parts: vec![k],
        flag: "tree",
        words: ["Let it fall", "Send it back up"],
        held: ("rope-gone", "It strains, and gets nowhere. Somebody has roped it back to a tree in the glade."),
        under: vec![(v3(-2.3, -2.0, -40.0), v3(2.3, 3.0, -9.0))],
        mind: "Not while you are standing where it would land.",
        until: "seated",
        ..Default::default()
    });

    // Its crown, made as if it stood and then laid along it.
    let crown = Beech { h: LONG, r: 1.22, foot: 28.2, wide: 8.0, limbs: 25, thick: 7.4, long: 1.45, turned: 1, seed: 5201 };
    let lay = wood::laid();
    let keep = |p: Vec3| {
        let q = lay.transform_point3(p);
        // Not in the folly, whichever way it is, and not under the ground.
        let (a, b) = (pose(0.0).point(q), pose(1.0).point(q));
        let folly = |p: Vec3| p.x > 1.0 && p.x < 9.4 && p.z > -27.4 && p.z < -18.0;
        !folly(a) && !folly(b) && b.y > wood::COURT - 0.6 && q.y.abs() < 9.5
    };
    let mut leaves = crown.leaves(&keep);
    // And what there is on the fork.
    let mut r = Rng::new(304);
    let back = lay.inverse();
    for l in fork() {
        let n = if l.1 > 0.3 { 130 } else { 60 };
        for i in 0..n {
            let t = mix(0.25, 1.02, (i as f32 + r.f()) / n as f32);
            let p = at3(&l.0, t) + v3(r.s() * 0.55, r.s() * 0.4, r.s() * 0.65);
            if p.x.abs() > 1.75 && p.y < 3.6 {
                continue;
            }
            let way = (wood::about(&mut r) + v3(0.0, 0.5, -0.5)).normalize();
            let c = r.range(0.72, 1.15);
            leaves.tint = shade(wood::TURNED[[1, 2, 1][i % 3]], c);
            leaves.open = r.range(0.45, 0.9);
            let v = |v: Vec3| back.transform_vector3(v);
            leaves.hang(back.transform_point3(p), v(way), v(wood::about(&mut r)), v((Vec3::Y + way * 0.5).normalize()), r.range(0.55, 0.95), 0.05, Leaf::BOUGH + i % 2);
        }
    }
    let (first, n) = w.grow(leaves, 5202);
    let mut wood = [0; 2];
    for (i, fine) in [true, false].into_iter().enumerate() {
        let mut g = Geo::default();
        crown.wood(&mut g, fine, false, &keep);
        w.meshes.push(g.mesh);
        wood[i] = w.meshes.len() - 1;
    }
    b.a.groves.push(Grove { name: "the big beech", wood: Some(wood), bare: 50.0, leaves: (first, n), reach: 30.0, inst: vec![(Iso::new(Vec3::ZERO, Quat::from_rotation_x(-FRAC_PI_2)), 1.0, 1.0)], on: Some(k) });

    rope(w, b);
}

/// Trestles and planks, up to where it can be stood on.
fn platform(b: &mut AreaBuilder) {
    const TOP: f32 = 1.96;
    let g0 = lie(0.0, 6.0);
    b.solid("fellers' staging", Support::Rests, |g| {
        let plank = [0.92f32, 0.74, 0.52];
        g.mat(Mat::Wood, plank);
        for i in 0..7 {
            let x = -1.33 + 0.38 * i as f32;
            g.mat(Mat::Wood, shade(plank, 0.86 + 0.05 * ((i * 5) % 4) as f32));
            g.bevel(v3(x + 0.006, TOP - 0.06, 3.86 + 0.02 * ((i * 3) % 4) as f32), v3(x + 0.374, TOP, 6.45 + 0.03 * ((i * 7) % 4) as f32), 0.008);
        }
        g.mat(Mat::Beech, [0.9, 0.9, 0.86]);
        for z in [5.15f32, 6.25] {
            g.bar(v3(-1.5, TOP - 0.13, z), v3(1.5, TOP - 0.13, z), 0.075, 0.07, 8);
            for s in [-1.0f32, 1.0] {
                for lean in [-0.22f32, 0.22] {
                    g.bar(v3(s * 1.28, g0 - 0.5, z + lean * 1.4), v3(s * 1.12, TOP - 0.08, z - lean * 0.1), 0.065, 0.055, 7);
                }
            }
        }
        // Steps: lengths of trunk stood on end, each higher than the last.
        for i in 0..5 {
            let y = TOP * (i + 1) as f32 / 6.0;
            let z = 8.85 - 0.46 * i as f32;
            for s in [-1.0f32, 0.0, 1.0] {
                let (x, r) = (s * 0.50 + 0.03 * ((i * 3) % 4) as f32, 0.262);
                let low = lie(x, z);
                g.mat(Mat::Beech, [0.96, 0.96, 0.92]);
                g.cylinder(v3(x, low - 0.3, z), r, y + 0.3 - low, 14);
                let rim: Vec<Vec3> = (0..14).map(|k| { let a = TAU * k as f32 / 14.0; v3(x + a.cos() * r, y, z - a.sin() * r) }).collect();
                wood::sawn(g, v3(x, y + 0.004, z), &rim, (i * 3) as u64 + (s + 1.0) as u64);
            }
        }
    });
    // And on the far side, a stack to get down by.
    b.solid("landing stack", Support::Rests, |g| {
        for (i, (h, z0, z1)) in [(1.16f32, -12.75f32, -11.85f32), (0.78, -13.45, -12.75), (0.39, -14.1, -13.45)].into_iter().enumerate() {
            let low = |_: f32| lie(-1.7, (z0 + z1) * 0.5);
            g.at(v3(0.0, 0.0, 0.0), |g| wood::cordwood(g, -2.5, -0.98, (z0 + z1) * 0.5, z1 - z0, h, &low, 310 + i as u64));
            g.mat(Mat::Wood, [0.90, 0.72, 0.50]);
            g.bevel(v3(-2.5, h - 0.005, z0 + 0.01), v3(-0.99, h + 0.035, z1 - 0.01), 0.008);
        }
    });
    // Pinned where nobody could say they had not seen it.
    let at = Iso::new(v3(1.42, 1.50, 6.62), Quat::from_rotation_y(0.0));
    b.solid("pinned note", Support::Fixed, |g| {
        g.mat(Mat::Wood, [0.80, 0.64, 0.45]);
        g.bevel(v3(1.34, g0 - 0.4, 6.50), v3(1.50, 1.80, 6.58), 0.008);
        g.mat(Mat::Paper, [0.96, 0.92, 0.82]);
        g.place(at.p, at.q, |g| g.boxy(v3(-0.13, -0.17, -0.045), v3(0.13, 0.17, -0.037)));
        g.mat(Mat::Wax, [0.42, 0.05, 0.05]);
        g.place(at.p + v3(0.0, 0.14, -0.037), Quat::from_rotation_x(FRAC_PI_2), |g| g.cylinder(Vec3::ZERO, 0.022, 0.008, 12));
    });
    b.interact(Interact::new("his-note", "Read the note", Verb::Read("felling-note"), at.p, 0.24, 2.4).facing(Vec3::Z));
}

/// Back over the glade to the old beech, and down that to a cleat.
fn rope(w: &mut World, b: &mut AreaBuilder) {
    let hold = v3(6.6, 0.0, 13.4);
    let y0 = lie(hold.x, hold.z);
    let round = pose(0.0).point(v3(0.15, thick(13.5) + 0.02, -13.5));
    let out = v3(-0.66, 0.0, -0.32).normalize() * 0.86;
    let high = v3(hold.x + out.x, 7.4, hold.z + out.z);
    let foot = v3(hold.x + out.x * 1.02, y0 + 1.25, hold.z + out.z * 1.02);
    let mut pts = vec![];
    for i in 0..=90 {
        let t = i as f32 / 90.0;
        pts.push(round.lerp(high, t) - Vec3::Y * 0.9 * t * (1.0 - t));
    }
    pts.extend((1..=24).map(|i| high.lerp(foot, i as f32 / 24.0)));
    let step = 0.42;
    let mut at = vec![pts[0]];
    for p in pts {
        while at.last().unwrap().distance(p) >= step {
            let l = *at.last().unwrap();
            at.push(l + (p - l).normalize() * step);
        }
    }
    let mut g = Geo::new(Mat::Cloth);
    g.mat(Mat::Cloth, [0.40, 0.30, 0.19]);
    let n = 8;
    g.loft(n + 1, Vec3::X, false, true, 9, |i| Vec3::Y * step * (1.05 * i as f32 / n as f32 - 0.025), |i, k| {
        let a = TAU * k as f32 / 9.0 + i as f32 * 0.55;
        Vec2::from_angle(a) * (0.026 + 0.008 * (a * 3.0 - i as f32 * 1.65).cos())
    });
    w.meshes.push(g.mesh);
    let mesh = w.meshes.len() - 1;
    for p in at.windows(2) {
        let q = Quat::from_rotation_arc(Vec3::Y, (p[1] - p[0]).normalize());
        w.wicks.push(WickDef { part: None, id: "guy-rope".into(), area: 0, pos: (p[0] + p[1]) * 0.5, body: None, fuel: Fuel::Cord, lit: false, shadow: false, mesh: Some((mesh, Iso::new(p[0], q))) });
    }
    w.rules.push(Rule { flag: "rope-lit", when: vec![When::Lit("guy-rope")], text: "", keeps: true });
    w.rules.push(Rule { flag: "rope-gone", when: vec![When::Since("rope-lit", 1.2)], text: "The rope goes, and a tree that weighs as much as a chapel has nothing holding it but the time of day.", keeps: true });
    b.solid("cleat", Support::Fixed, |g| {
        g.mat(Mat::Iron, [0.27, 0.25, 0.24]);
        g.bar(foot + v3(0.25, 0.0, 0.12), foot - v3(0.05, 0.0, 0.02), 0.022, 0.022, 8);
        g.bar(foot - v3(0.05, 0.16, 0.02), foot + v3(-0.05, 0.16, -0.02), 0.020, 0.020, 8);
        g.bar(high + v3(0.34, 0.03, 0.17), high - v3(0.03, -0.03, 0.0), 0.026, 0.026, 8);
        g.mat(Mat::Cloth, [0.36, 0.27, 0.17]);
        for k in 0..5 {
            let ring: Vec<Vec3> = (0..14).map(|i| { let a = TAU * i as f32 / 14.0; foot + v3(a.cos() * 0.060 - 0.04, 0.050 * (k as f32 - 2.0) + 0.012 * a.sin(), a.sin() * 0.060) }).collect();
            g.sweep(&ngon(6, 0.024, 0.0), &ring, Vec3::Y, true, false);
        }
    });
}
