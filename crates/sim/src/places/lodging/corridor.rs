//! The seventh floor: two corridors and a bit, joined so that two turns to
//! the right bring you back to where you began.

use super::fittings::*;
use crate::geo::*;
use crate::level::*;
use crate::places::gothic::{shade, Tint};
use crate::places::stacks::OAK;
use crate::places::{ascent, props};
use crate::rng::Rng;
use crate::world::World;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Half as wide as it is.
const H: f32 = 1.5;
const HIGH: f32 = 3.0;
/// The straight your room is on runs along +x from the join; the short way is
/// at the far end of it, `FAR` along; the way back is `BACK` over.
const FAR: f32 = 20.0;
const BACK: f32 = 19.5;
/// How far the join reaches into the walls, floor and ceiling all round it, so
/// that light from beyond is never cut off by its edge.
const OVER: f32 = 0.12;
/// Where along the short way a lamp is missing.
pub const GAP: f32 = 9.75;
const JIB: Hole = Hole { x: GAP, w: 1.0, sill: 0.0, spring: 2.18, rise: 0.0 };
const WAYS: [&str; 5] = ["ways:1", "ways:2", "ways:3", "ways:4", "ways:5"];

/// Its walls, each looked at from in front, and how far along each runs. The
/// outer three first.
fn walls() -> [(Iso, f32, f32); 6] {
    let (o, i, z0, z1) = (FAR + H, FAR - H, BACK - H, BACK + H);
    [
        (Iso::yaw(v3(0.0, 0.0, -H), 0.0), 0.0, o),
        (Iso::yaw(v3(o, 0.0, 0.0), -FRAC_PI_2), -H, z1),
        (Iso::yaw(v3(0.0, 0.0, z1), PI), -o, 0.0),
        (Iso::yaw(v3(0.0, 0.0, H), PI), -i, 0.0),
        (Iso::yaw(v3(i, 0.0, 0.0), FRAC_PI_2), -z0, -H),
        (Iso::yaw(v3(0.0, 0.0, z0), 0.0), 0.0, i),
    ]
}
/// Doors: which wall, where along it, and the number.
const DOORS: [(usize, f32, &str); 13] = [
    (0, 4.0, "712"), (3, -7.0, "713"), (0, 10.0, "714"), (3, -13.0, "715"), (0, 16.0, "716"),
    (1, 6.75, "717"), (4, -GAP, "718"), (1, 12.75, "719"),
    (2, -16.0, "720"), (5, 13.0, "721"), (2, -10.0, "722"), (5, 7.0, "723"), (2, -4.0, "724"),
];
const LAMPS: [(usize, f32); 10] = [(0, 1.0), (0, 7.0), (0, 13.0), (0, 19.0), (1, 3.75), (1, 15.75), (2, -19.0), (2, -13.0), (2, -7.0), (2, -1.0)];

fn along(wall: usize, x: f32, y: f32) -> Iso {
    let w = walls()[wall].0;
    Iso::new(w.point(v3(x, y, 0.0)), w.q)
}

/// A piece of the corridor's own wall that is a door, hung on its left.
fn jib() -> Mesh {
    let mut g = Geo::default();
    let hinge = v3(GAP - 0.5, 0.0, 0.052);
    let (a, b, h) = (GAP - 0.4965, GAP + 0.4965, 2.177);
    g.at(-hinge, |g| {
        g.mat(Mat::Panel, shade(OAK, 0.30));
        g.boxy(v3(a, 0.006, -0.055), v3(b, h, 0.0));
        // As `papered` has it on either side, to the hair.
        g.mat(Mat::Panel, shade(OAK, 0.42));
        g.boxy(v3(a, 0.006, -0.02), v3(b, 1.06, 0.016));
        g.bevel(v3(a, 0.006, 0.0), v3(b, 0.17, 0.034), 0.008);
        g.bevel(v3(a, 1.02, 0.0), v3(b, 1.10, 0.045), 0.012);
        for k in 0..2 {
            let (p, q) = (GAP - 0.5 + 0.5 * k as f32, GAP + 0.5 * k as f32);
            g.mat(Mat::Panel, shade(OAK, 0.50));
            g.bevel(v3(p + 0.07, 0.26, 0.0), v3(q - 0.07, 0.93, 0.030), 0.014);
        }
        g.mat(Mat::Brocade, ascent::PAPER);
        g.quad(v3(a, 1.05, 0.004), v3(b, 1.05, 0.004), v3(b, h, 0.004), v3(a, h, 0.004));
        // Where a lamp was: the plate, a stopped pipe, and paper the smoke
        // never got at.
        g.at(v3(GAP, 1.95, 0.0), |g| {
            g.mat(Mat::Brocade, shade(ascent::PAPER, 1.45));
            let n = 28;
            for k in 0..n {
                let p = |k: usize| { let t = TAU * k as f32 / n as f32; v3(0.135 * t.sin(), 0.02 + 0.20 * t.cos(), 0.0046) };
                g.tri(v3(0.0, 0.02, 0.0046), p(k + 1), p(k));
            }
            g.mat(Mat::Gilt, shade(props::BRASS, 0.8));
            g.place(Vec3::ZERO, Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, 0.0), v2(0.075, 0.0), v2(0.075, 0.012), v2(0.050, 0.022), v2(0.020, 0.026), v2(0.016, 0.050), v2(0.019, 0.052), v2(0.019, 0.066), v2(0.0, 0.068)], 20));
        });
    });
    g.mesh
}

/// This corridor, painted on the spot, with whoever was in it at the time.
fn painting(g: &mut Geo, stage: usize) {
    let (w, h) = (0.96f32, 0.66f32);
    frame(g, w, h);
    let z = |k: usize| 0.004 + 0.0011 * k as f32;
    let q = |g: &mut Geo, k: usize, p: [(f32, f32); 4]| g.quad(v3(p[0].0, p[0].1, z(k)), v3(p[1].0, p[1].1, z(k)), v3(p[2].0, p[2].1, z(k)), v3(p[3].0, p[3].1, z(k)));
    let paint = |g: &mut Geo, t: Tint| { g.mat(Mat::Paper, t); };
    // Everything runs away to one point, a little left of the middle.
    let (cx, cy) = (-0.03f32, 0.02f32);
    let at = |x: f32, y: f32, d: f32| (cx + (x - cx) * d, cy + (y - cy) * d);
    let (x0, x1, y0, y1) = (-w * 0.5, w * 0.5, -h * 0.5, h * 0.5);
    let far = 0.17;
    paint(g, [0.72, 0.62, 0.45]);
    q(g, 0, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]);
    paint(g, [0.62, 0.40, 0.17]);
    for s in [x0, x1] {
        let (a, b, c, d) = (at(s, y0, 1.0), at(s, y0, far), at(s, y1, far), at(s, y1, 1.0));
        q(g, 1, if s < 0.0 { [a, b, c, d] } else { [b, a, d, c] });
        // Panelling, up to the elbow.
        let m = y0 + h * 0.36;
        let (a, b, c, d) = (at(s, y0, 1.0), at(s, y0, far), at(s, m, far), at(s, m, 1.0));
        paint(g, [0.24, 0.14, 0.09]);
        q(g, 2, if s < 0.0 { [a, b, c, d] } else { [b, a, d, c] });
        paint(g, [0.62, 0.40, 0.17]);
    }
    paint(g, [0.36, 0.05, 0.045]);
    q(g, 1, [at(x0, y0, 1.0), at(x1, y0, 1.0), at(x1, y0, far), at(x0, y0, far)]);
    paint(g, [0.70, 0.46, 0.20]);
    for s in [-0.30f32, 0.30] {
        q(g, 2, [at(s - 0.008, y0, 1.0), at(s + 0.008, y0, 1.0), at(s + 0.008, y0, far), at(s - 0.008, y0, far)]);
    }
    paint(g, [0.50, 0.33, 0.15]);
    q(g, 2, [at(x0, y0, far), at(x1, y0, far), at(x1, y1, far), at(x0, y1, far)]);
    // Doors down the right, lamps down the left. The middle lamp is not there.
    for d in [0.72f32, 0.42, 0.26] {
        paint(g, [0.33, 0.44, 0.38]);
        let e = d * 0.80;
        q(g, 3, [at(x1, y0, e), at(x1, y0, d), at(x1, y0 + h * 0.70, d), at(x1, y0 + h * 0.70, e)]);
    }
    for (k, d) in [0.80f32, 0.45, 0.28].into_iter().enumerate() {
        let (x, y) = at(x0, y0 + h * 0.72, d);
        let r = 0.050 * d;
        if k == 1 {
            // Dark there.
            paint(g, [0.36, 0.22, 0.10]);
            q(g, 3, [at(x0, y0 + h * 0.36, 0.60), at(x0, y0 + h * 0.36, 0.35), at(x0, y1, 0.35), at(x0, y1, 0.60)]);
        } else {
            for (r, t) in [(r * 2.6, [0.78, 0.56, 0.27]), (r * 1.7, [0.92, 0.74, 0.40]), (r, [1.0, 0.95, 0.76])] {
                paint(g, t);
                let j = if r > 0.05 * d { 3 } else { 4 };
                for i in 0..10 {
                    let p = |i: usize| { let a = TAU * i as f32 / 10.0; v3(x + r * 0.8 + r * a.cos() * 0.8, y + r * a.sin(), z(j) + 0.0002 * (0.1 / r)) };
                    g.tri(v3(x + r * 0.8, y, z(j) + 0.0002 * (0.1 / r)), p(i), p(i + 1));
                }
            }
        }
    }
    // The door in the wall, and the maid.
    if stage >= 2 {
        paint(g, [0.95, 0.80, 0.48]);
        q(g, 4, [at(x0, y0, 0.52), at(x0, y0, 0.42), at(x0, y0 + h * 0.70, 0.42), at(x0, y0 + h * 0.70, 0.52)]);
        paint(g, [0.46, 0.28, 0.12]);
        let (a, b) = (at(x0, y0, 0.52), at(x0, y0 + h * 0.70, 0.52));
        q(g, 5, [a, (a.0 + 0.052, a.1 - 0.012), (b.0 + 0.052, b.1 + 0.010), b]);
    }
    let maid = match stage { 1 => Some((-0.045f32, 0.24f32)), 2 => Some((-0.165, 0.40)), _ => None };
    if let Some((x, d)) = maid {
        let (_, y) = at(0.0, y0, d);
        let s = d * 0.62;
        let b = |g: &mut Geo, k: usize, t: Tint, p: [(f32, f32); 4]| {
            g.mat(Mat::Paper, t);
            g.quad(v3(x + p[0].0 * s, y + p[0].1 * s, z(k)), v3(x + p[1].0 * s, y + p[1].1 * s, z(k)), v3(x + p[2].0 * s, y + p[2].1 * s, z(k)), v3(x + p[3].0 * s, y + p[3].1 * s, z(k)));
        };
        b(g, 6, [0.07, 0.06, 0.07], [(-0.09, 0.0), (0.09, 0.0), (0.045, 0.34), (-0.045, 0.34)]);
        b(g, 7, [0.92, 0.90, 0.84], [(-0.045, 0.03), (0.045, 0.03), (0.026, 0.27), (-0.026, 0.27)]);
        b(g, 7, [0.80, 0.60, 0.46], [(-0.026, 0.34), (0.026, 0.34), (0.026, 0.40), (-0.026, 0.40)]);
        b(g, 8, [0.95, 0.93, 0.88], [(-0.034, 0.385), (0.034, 0.385), (0.028, 0.425), (-0.028, 0.425)]);
        // Carrying a lamp.
        b(g, 8, [1.0, 0.93, 0.66], [(0.075, 0.20), (0.115, 0.20), (0.115, 0.255), (0.075, 0.255)]);
        b(g, 6, [0.07, 0.06, 0.07], [(0.02, 0.27), (0.08, 0.215), (0.09, 0.235), (0.03, 0.31)]);
    }
}

/// Something that is only there between one time round and another.
#[allow(clippy::too_many_arguments)]
fn passing(w: &mut World, id: &'static str, pose: Iso, solid: bool, when: &'static str, until: &'static str, f: impl FnOnce(&mut Geo)) {
    let mut g = Geo::default();
    f(&mut g);
    w.meshes.push(g.mesh);
    w.parts.push(Part { on: None, id, area: 0, pose, mesh: w.meshes.len() - 1, hull: None, solid, motion: Motion::Here, by: Drive::While(when, until), speed: 1.0, noise: Noise::None, plumb: false, flies: false });
}

pub fn palm(g: &mut Geo) {
    g.mat(Mat::Gilt, shade(props::BRASS, 0.7));
    g.lathe(&[v2(0.0, 0.0), v2(0.17, 0.0), v2(0.21, 0.05), v2(0.23, 0.30), v2(0.25, 0.36), v2(0.225, 0.36), v2(0.20, 0.30), v2(0.0, 0.29)], 30);
    let mut r = Rng::new(8);
    g.mat(Mat::Bark, [0.55, 0.42, 0.28]);
    g.bar(v3(0.0, 0.28, 0.0), v3(0.02, 0.78, 0.01), 0.055, 0.040, 11);
    for k in 0..15 {
        let a = 2.4 * k as f32;
        let (l, rise) = (r.range(0.48, 0.66), r.range(0.62, 1.10) * if k < 6 { 1.15 } else { 0.8 });
        let dir = v3(a.cos(), 0.0, a.sin());
        let rib = move |t: f32| v3(0.02, 0.76, 0.01) + dir * l * t + Vec3::Y * (rise * t - 0.75 * t * t);
        g.mat(Mat::Leather, [0.20, 0.33, 0.13]);
        let p: Vec<Vec3> = (0..=8).map(|i| rib(i as f32 / 8.0)).collect();
        g.sweep(&ngon(5, 0.006, 0.0), &p, Vec3::Y, false, false);
        let side = Vec3::Y.cross(dir);
        for i in 0..17 {
            let t = 0.18 + 0.80 * i as f32 / 16.0;
            let o = rib(t);
            let fwd = (rib((t + 0.02).min(1.0)) - rib(t - 0.02)).normalize();
            let len = 0.24 * (PI * (0.12 + 0.86 * t)).sin().powf(0.7);
            for s in [-1.0f32, 1.0] {
                let out = (side * s + fwd * 0.75 - Vec3::Y * 0.28).normalize();
                let tip = o + out * len - Vec3::Y * 0.05;
                let wide = fwd * 0.011;
                g.mat(Mat::Leather, shade([0.20, 0.36, 0.14], r.range(0.75, 1.25)));
                let mid = o.lerp(tip, 0.45) + Vec3::Y * 0.012;
                for f in [1.0f32, -1.0] {
                    let e = wide * f;
                    g.quad(o - e, o + e, mid + e * 1.2, mid - e * 1.2);
                    g.tri(mid - e * 1.2, mid + e * 1.2, tip);
                }
            }
        }
    }
}

pub fn longcase(g: &mut Geo) {
    let c = shade(OAK, 0.62);
    g.mat(Mat::Panel, c);
    g.bevel(v3(-0.26, 0.0, -0.15), v3(0.26, 0.10, 0.17), 0.014);
    g.bevel(v3(-0.24, 0.08, -0.14), v3(0.24, 0.52, 0.15), 0.016);
    g.bevel(v3(-0.18, 0.50, -0.13), v3(0.18, 1.52, 0.12), 0.012);
    g.bevel(v3(-0.25, 1.50, -0.15), v3(0.25, 2.06, 0.16), 0.016);
    g.bevel(v3(-0.29, 2.04, -0.17), v3(0.29, 2.12, 0.20), 0.020);
    g.taper(&[v2(-0.24, -0.16), v2(0.24, -0.16), v2(0.24, 0.14), v2(-0.24, 0.14)], 2.10, 2.26, 0.55, glam::Vec2::ZERO);
    g.mat(Mat::Ash, [0.045, 0.038, 0.035]);
    g.bevel(v3(-0.105, 0.60, 0.10), v3(0.105, 1.42, 0.126), 0.006);
    g.mat(Mat::Gilt, props::BRASS);
    g.bar(v3(0.0, 1.38, 0.130), v3(0.028, 0.80, 0.130), 0.005, 0.005, 6);
    g.place(v3(0.030, 0.76, 0.132), Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.008), v2(0.062, 0.0), v2(0.0, 0.012)], 22));
    g.at(v3(0.0, 1.79, 0.165), |g| stopped_clock(g, 0.185));
}

pub fn build() -> World {
    let mut w = World { name: "corridor", ..Default::default() };
    let mut b = AreaBuilder::new("seventh-floor", "The Seventh Floor");
    b.a.env = Env { ambient_up: v3(0.060, 0.045, 0.031), ambient_down: v3(0.048, 0.029, 0.021), exposure: 2.7, echo: 0.10, motes: 0.15, ..Default::default() };
    // Right up to the join, where one end's light has to match the other's.
    b.a.probes = Some((v3(0.01, 0.3, -H + 0.25), v3(FAR + H - 0.25, HIGH - 0.35, BACK + H - 0.25), 1.55));
    let (o, i, z0, z1) = (FAR + H, FAR - H, BACK - H, BACK + H);
    let t = 0.17;

    b.ghost("corridor shell", Support::Shell, |g| {
        g.mat(Mat::Ash, [0.045; 3]);
        g.boxy(v3(-0.4, -0.3, -H - 0.6), v3(o + 0.6, 0.0, z1 + 0.6));
        // Years of lamps.
        g.mat(SMOOTH, [0.36, 0.30, 0.225]);
        g.boxy(v3(-0.4, HIGH, -H - 0.6), v3(o + 0.6, HIGH + 0.3, z1 + 0.6));
        g.mat(Mat::Ash, [0.045; 3]);
        g.boxy(v3(-0.4, -0.1, -H - 0.6), v3(o + 0.6, HIGH + 0.1, -H - t));
        g.boxy(v3(o + t, -0.1, -H - 0.6), v3(o + 0.6, HIGH + 0.1, z1 + 0.6));
        g.boxy(v3(-0.4, -0.1, z1 + t), v3(o + 0.6, HIGH + 0.1, z1 + 0.6));
        g.boxy(v3(-0.4, -0.1, H + t), v3(i - t, HIGH + 0.1, z0 - t));
        for z in [0.0, BACK] {
            g.boxy(v3(-0.4, -0.1, z - H - t), v3(-0.3, HIGH + 0.1, z + H + t));
        }
    })
    .solid = true;
    let gap = |x: f32| (x - 0.61, x + 0.61);
    b.solid("corridor walls", Support::Fixed, |g| {
        for (k, (at, a, c)) in walls().into_iter().enumerate() {
            let mut gaps: Vec<(f32, f32)> = DOORS.iter().filter(|d| d.0 == k).map(|d| gap(d.1)).collect();
            if k == 1 {
                gaps.push((JIB.x - 0.5, JIB.x + 0.5));
            }
            gaps.sort_by(|p, q| p.0.total_cmp(&q.0));
            // Run on through the join: nothing may look as if it ends there.
            let on = [a, c].map(|x| if x == 0.0 { OVER } else { 0.0 });
            g.place(at.p, at.q, |g| ascent::papered_on(g, a, c, HIGH, &gaps, on));
        }
        // The two corners that stick out, bound in oak.
        for z in [H, z0] {
            g.mat(Mat::Panel, shade(OAK, 0.42));
            let s = if z == H { 1.0f32 } else { -1.0 };
            g.bevel(v3(i - 0.03, 0.0, z + s * 0.03 - 0.075), v3(i + 0.05, HIGH - 0.24, z + s * 0.03 + 0.075), 0.02);
            g.bevel(v3(i - 0.08, 0.0, z - 0.05), v3(i + 0.05, HIGH - 0.24, z + 0.05), 0.02);
        }
        // Round the hole behind the papered door.
        let at = walls()[1].0;
        g.place(at.p, at.q, |g| {
            g.mat(Mat::Panel, shade(OAK, 0.30));
            for s in [-1.0f32, 1.0] {
                let (a, c) = (GAP + s * 0.496, GAP + s * 0.60);
                g.boxy(v3(a.min(c), 0.0, -t), v3(a.max(c), 2.28, 0.0));
            }
            g.boxy(v3(GAP - 0.60, 2.18, -t), v3(GAP + 0.60, 2.28, 0.0));
        });
    });
    b.solid("corridor floor", Support::Rests, |g| {
        g.mat(Mat::Panel, shade(OAK, 0.45));
        g.quad(v3(-0.3, 0.004, H), v3(o, 0.004, H), v3(o, 0.004, -H), v3(-0.3, 0.004, -H));
        g.quad(v3(i, 0.004, z0), v3(o, 0.004, z0), v3(o, 0.004, H), v3(i, 0.004, H));
        g.quad(v3(-0.3, 0.004, z1), v3(o, 0.004, z1), v3(o, 0.004, z0), v3(-0.3, 0.004, z0));
    });
    // Laid so that the lattice runs on across the join.
    let half = 1.06;
    b.solid("corridor carpet", Support::Rests, |g| {
        for z in [0.0, BACK] {
            g.place(v3(10.4, 0.0, z), Quat::from_rotation_y(FRAC_PI_2), |g| ascent::carpet(g, v2(-half, -10.66), v2(half, 10.66), 0.014, None));
        }
        ascent::carpet(g, v2(FAR - half, half), v2(FAR + half, BACK - half), 0.014, None);
    });
    b.solid("corridor ceiling", Support::Hangs, |g| {
        g.mat(SMOOTH, [0.46, 0.39, 0.30]);
        for x in [1.0f32, 4.0, 7.0, 10.0, 13.0, 16.0] {
            for z in [0.0, BACK] {
                g.bevel(v3(x + 1.5 - 0.09, HIGH - 0.09, z - H - 0.01), v3(x + 1.5 + 0.09, HIGH + 0.02, z + H + 0.01), 0.028);
            }
        }
        for k in 0..6 {
            let z = 2.25 + 3.0 * k as f32;
            g.bevel(v3(i - 0.01, HIGH - 0.09, z - 0.09), v3(o + 0.01, HIGH + 0.02, z + 0.09), 0.028);
        }
    });

    // ---- Doors ----
    let green = leaf(GREEN);
    b.solid("corridor doors", Support::Fixed, |g| {
        for (k, x, n) in DOORS {
            let at = along(k, x, 0.0);
            g.place(at.p, at.q, |g| if n == "712" { casing(g, CREAM) } else { shut(g, &green, CREAM) });
        }
    });
    for (k, x, n) in DOORS.into_iter().filter(|d| d.2 != "712") {
        let at = along(k, x, 0.0);
        if matches!(k, 1 | 4) {
            b.a.signs.push(number(n, &at));
        } else {
            // For one time round, every door on the long side is yours.
            b.a.signs.push(Sign { until: WAYS[2], ..number(n, &at) });
            b.a.signs.push(Sign { when: WAYS[2], until: WAYS[4], ..number("712", &at) });
            b.a.signs.push(Sign { when: WAYS[4], ..number(n, &at) });
        }
    }
    b.portal("712", along(0, 4.0, 0.0), DOORWAY);
    // The place is joined to itself here, and must not look it.
    let join = Hole { x: 0.0, w: 2.0 * (H + OVER), sill: 0.0, spring: HIGH + 2.0 * OVER, rise: 0.0 };
    b.portal("on", Iso::yaw(v3(0.0, -OVER, BACK), FRAC_PI_2), join);
    b.portal("round", Iso::yaw(v3(0.0, -OVER, 0.0), FRAC_PI_2), join);
    let listen = |id: &'static str, door: usize, prompt: &'static str, lines: &'static [&'static str]| {
        let (k, x, _) = DOORS[door];
        Interact::on_door(id, prompt, Verb::Listen(lines), &along(k, x, 0.0))
    };
    b.interact(listen("door-716", 4, "Listen at the door", &[
        "A waltz. There is room in there for a hundred couples, by the sound of the feet, and the door is an ordinary door.",
        "You try the handle. The band plays on, and everybody who was dancing stops.",
        "They have begun again. Someone near the door is counting under their breath, and is always one behind.",
    ]));
    b.interact(listen("door-714", 2, "Knock", &["\"Come in,\" says somebody, quite close to the door. It is locked.", "\"Come in,\" they say again, in exactly the same way."]));
    b.interact(listen("door-718", 6, "Listen at the door", &["Someone is packing. The case is shut, and sat on, and the catches go. Then it is opened, and the packing starts."]));
    b.interact(listen("door-721", 9, "Knock", &["You knock twice. After a moment, from the other side, somebody knocks twice."]));
    b.interact(listen("door-724", 12, "Try the handle", &["Not locked. It opens on another door, shut, with the same number on it."]));

    // ---- The one that is not a door ----
    let wall = walls()[1].0;
    let hinge = Iso::new(wall.point(v3(GAP - 0.5, 0.0, 0.052)), wall.q);
    w.meshes.push(jib());
    w.parts.push(Part { on: None, id: "papered-door", area: 0, pose: hinge, mesh: w.meshes.len() - 1, hull: None, solid: true, motion: Motion::Turn { axis: Vec3::Y, angle: -1.95 }, by: Drive::Flag("papered-door"), speed: 0.55, noise: Noise::Wood, plumb: false, flies: false });
    b.portal("service", Iso::new(wall.point(v3(GAP, 0.0, -0.075)), wall.q), Hole { x: 0.0, ..JIB });
    b.door("papered-door");
    let above = wall.point(v3(GAP, 2.285, 0.006));
    b.a.signs.push(Sign { text: "STAFF", pose: Iso::new(above, wall.q), w: 0.80, h: 0.17, size: 0.15, ink: [0.45, 1.0, 0.62], sung: true, ..Default::default() });
    let spot = wall.point(v3(GAP, 1.95, 0.03));
    b.interact(Interact::new("no-lamp", "Look at the wall", Verb::Listen(&[
        "A brass plate and a stopped pipe. There was a lamp here. The paper is brighter round it, where the smoke never got.",
        "You put your hand flat on the paper. There is a draught coming through it, and a smell of starch.",
    ]), spot, 0.30, 2.6).until("papered-door"));
    w.tuned.push(Tuned { id: "papered-door", area: 0, pos: spot, note: 392.0, flag: "papered-door", toggles: false, when: "", deaf: "", within: 4.2, faint: "Something behind the wallpaper answers, faintly, and waits for you to come nearer.", astride: None });
    w.echoes.push(Echo { id: "staff-door", area: 0, pos: spot, lines: &["\"...and mind you shut it after you.\"", "\"They never see it. They look for a handle.\"", "\"I've had the lamp away from here. If anybody comes looking, that's where they'll look.\""] });
    w.rules.push(Rule { flag: "found:service", when: vec![When::Flag("papered-door")], text: "The wall gives a click like a tongue, and a piece of it comes towards you.", keeps: true });

    // ---- Lamps ----
    let mut lit = vec![];
    b.solid("corridor lamps", Support::Fixed, |g| {
        for (k, x) in LAMPS {
            let at = along(k, x, 1.78);
            g.place(at.p, at.q, |g| lit.push(at.point(wall_lamp(g))));
        }
    })
    .shadowless = true;
    for (n, p) in lit.into_iter().enumerate() {
        w.wicks.push(WickDef { part: None, id: format!("seventh-{n}"), area: 0, pos: p, body: None, fuel: Fuel::Lamp, lit: true, shadow: n % 3 == 1, mesh: None });
    }

    // ---- What is different ----
    w.rounds.push(Round { id: "seventh-floor", area: 0, ends: [(v3(4.0, 1.0, BACK * 0.5), v3(5.5, 3.0, 12.5)), (v3(FAR, 1.0, GAP), v3(1.8, 3.0, 3.6))], flags: &WAYS });
    w.rules.push(Rule { flag: "round:1", when: vec![When::Flag(WAYS[1])], text: "Two turns, both the same way and both of them square, and here is your own door again.", keeps: true });
    w.rules.push(Rule { flag: "round:2", when: vec![When::Flag(WAYS[3])], text: "The same two turns. You have been counting lamps: ten lit, and a place for one more.", keeps: true });

    // The picture opposite your door.
    let hook = along(3, -4.0, 1.72);
    let hook = Iso::new(hook.point(v3(0.0, 0.0, 0.004)), hook.q);
    for (n, (id, when, until)) in [("picture-0", "", WAYS[0]), ("picture-1", WAYS[0], WAYS[2]), ("picture-2", WAYS[2], WAYS[4]), ("picture-3", WAYS[4], "")].into_iter().enumerate() {
        passing(&mut w, id, hook, false, when, until, |g| painting(g, n));
        let lines: [&'static [&'static str]; 4] = [
            &["The short end of this corridor, with nobody in it. The painter has left out one of the lamps."],
            &["The short end of this corridor. There is a maid at the far end of it, carrying a lamp. You do not remember her."],
            &["The maid has come half the way. She is going in at a door, in the wall, where the painter left out the lamp."],
            &["The door in the wall is standing open. There is a light on inside, and the maid has gone in."],
        ];
        b.interact(Interact { when, until, ..Interact::new(["pic-0", "pic-1", "pic-2", "pic-3"][n], "Look at the picture", Verb::Listen(lines[n]), hook.point(v3(0.0, 0.0, 0.02)), 0.42, 2.8) });
    }
    // The morning paper.
    let news = along(0, 10.0, 0.0);
    let news = Iso::new(news.point(v3(0.0, 0.016, 0.52)), news.q * Quat::from_rotation_y(0.12));
    b.solid("newspaper", Support::Rests, |g| g.place(news.p, news.q, newspaper));
    let flat = Quat::from_rotation_x(-FRAC_PI_2);
    b.a.signs.push(Sign { text: "THE SEVENTH FLOOR", pose: Iso::new(news.point(v3(0.0, 0.0185, -0.165)), news.q * flat), w: 0.28, h: 0.045, size: 0.026, ink: [0.10, 0.09, 0.08], ..Default::default() });
    for (n, (text, doc, when, until)) in [("GUEST ARRIVES", "paper-1", "", WAYS[0]), ("GUEST GOES OUT", "paper-2", WAYS[0], WAYS[2]), ("GUEST GOES OUT", "paper-3", WAYS[2], WAYS[4]), ("LAMP: A LETTER", "paper-4", WAYS[4], "")].into_iter().enumerate() {
        b.a.signs.push(Sign { text, pose: Iso::new(news.point(v3(0.0, 0.0185, -0.115)), news.q * flat), w: 0.28, h: 0.05, size: 0.032, ink: [0.07, 0.06, 0.06], when, until, ..Default::default() });
        b.interact(Interact { when, until, ..Interact::new(["news-0", "news-1", "news-2", "news-3"][n], "Read the newspaper", Verb::Read(doc), news.point(v3(0.0, 0.03, 0.0)), 0.26, 2.4) });
    }
    // Supper trays go out full and come in empty.
    let tray_at = along(3, -7.0, 0.0);
    let tray_at = Iso::new(tray_at.point(v3(0.05, 0.016, 0.48)), tray_at.q);
    passing(&mut w, "tray-0", tray_at, true, "", WAYS[0], covered);
    passing(&mut w, "tray-1", tray_at, true, WAYS[0], WAYS[2], |g| {
        tray(g);
        g.at(Vec3::Y * 0.013, |g| {
            soup(g, true);
            g.at(v3(0.17, 0.0, 0.0), |g| cutlery(g, 0));
        });
    });
    passing(&mut w, "tray-2", tray_at, true, WAYS[2], "", |g| {
        tray(g);
        g.at(Vec3::Y * 0.013, |g| {
            soup(g, false);
            g.place(v3(0.045, 0.045, 0.02), Quat::from_rotation_x(0.35), |g| cutlery(g, 0));
            g.at(v3(-0.16, 0.0, 0.0), |g| g.turn(0.5, |g| card(g, 0.10, 0.07)));
        });
    });
    b.a.steam.push(Steam { pos: tray_at.point(v3(0.0, 0.09, 0.0)), size: 0.09, when: WAYS[0], until: WAYS[2] });
    for (id, when, until) in [("tray-a", "", WAYS[0]), ("tray-b", WAYS[0], WAYS[2]), ("tray-c", WAYS[2], "")] {
        let lines: &'static [&'static str] = match id { "tray-a" => &["Somebody's supper, covered. The cover is too hot to hold."], "tray-b" => &["The cover has gone, and the soup has not been touched. It is still steaming. You were only round the corner."], _ => &["All gone. There is a card with it: THANK YOU. IF THAT WAS YOU WALKING ABOUT, WE DID NOT MIND."] };
        b.interact(Interact { when, until, ..Interact::new(id, "Look at the tray", Verb::Listen(lines), tray_at.point(v3(0.0, 0.07, 0.0)), 0.26, 2.4) });
    }
    // Boots, put out to be cleaned.
    let boot = props::boot();
    let row = along(2, -10.0, 0.016);
    let dyes: [Tint; 5] = [[0.24, 0.14, 0.09], [0.10, 0.085, 0.08], [0.36, 0.11, 0.09], [0.30, 0.21, 0.13], [0.14, 0.12, 0.17]];
    passing(&mut w, "boots-0", row, false, "", WAYS[0], |g| g.place(v3(0.82, 0.0, 0.30), Quat::from_rotation_y(PI), |g| boots(g, &boot, dyes[0])));
    passing(&mut w, "boots-1", row, false, WAYS[0], WAYS[2], |g| for k in 0..2 {
        g.place(v3(0.82 + 0.34 * k as f32, 0.0, 0.30), Quat::IDENTITY, |g| boots(g, &boot, dyes[k]));
    });
    passing(&mut w, "boots-2", row, false, WAYS[2], WAYS[4], |g| for k in 0..5 {
        g.place(v3(0.80 + 0.33 * k as f32, 0.0, 0.30), Quat::IDENTITY, |g| boots(g, &boot, dyes[k]));
    });
    passing(&mut w, "boots-3", row, false, WAYS[4], "", |g| for k in 0..5 {
        // All setting off the way you have been going.
        g.place(v3(0.85 + 0.42 * k as f32, 0.0, 0.42), Quat::from_rotation_y(FRAC_PI_2), |g| boots(g, &boot, dyes[k]));
    });
    for (n, (when, until)) in [("", WAYS[0]), (WAYS[0], WAYS[2]), (WAYS[2], WAYS[4]), (WAYS[4], "")].into_iter().enumerate() {
        let lines: [&'static [&'static str]; 4] = [
            &["Walking boots, put out to be cleaned. They are clean."],
            &["The boots have been turned to face the corridor, and there is a second pair beside them."],
            &["Five pairs, in a row, toes out. They have all been polished, laces and all."],
            &["The five pairs have been turned to point along the corridor, one behind another. They look as if they had stopped when you came round the corner."],
        ];
        b.interact(Interact { when, until, ..Interact::new(["boots-a", "boots-b", "boots-c", "boots-d"][n], "Look at the boots", Verb::Listen(lines[n]), row.point(v3(if n == 0 { 0.82 } else { 1.2 }, 0.14, 0.34)), 0.42, 2.5) });
    }
    // One pair has gone where it is going.
    let toes = along(1, GAP + 0.18, 0.016);
    passing(&mut w, "boots-4", Iso::new(toes.point(v3(0.0, 0.0, 0.34)), toes.q), false, WAYS[3], "papered-door", |g| g.turn(PI, |g| boots(g, &boot, [0.16, 0.11, 0.08])));
    b.interact(Interact { when: WAYS[3], until: "papered-door", ..Interact::new("boots-e", "Look at the boots", Verb::Listen(&["A pair of flat black working boots, with their toes to the skirting board. It is an odd place to have been standing."]), toes.point(v3(0.0, 0.12, 0.32)), 0.24, 2.4) });
    // Flowers on a table.
    let table = along(4, -5.2, 0.0);
    let table = Iso::new(table.point(v3(0.0, 0.004, 0.27)), table.q);
    b.solid("corridor table", Support::Rests, |g| g.place(table.p, table.q, |g| g.with(Affine3A::from_scale(v3(1.35, 1.2, 1.0)), bedside)));
    let jug = Iso::new(table.point(v3(0.0, 0.762, 0.0)), table.q);
    for (n, (id, when, until)) in [("flowers-0", "", WAYS[1]), ("flowers-1", WAYS[1], WAYS[3]), ("flowers-2", WAYS[3], "")].into_iter().enumerate() {
        passing(&mut w, id, jug, false, when, until, |g| flowers(g, n, 21));
    }

    // ---- Corners ----
    b.solid("palm", Support::Rests, |g| g.at(v3(FAR + H - 0.72, 0.0, BACK + H - 0.72), |g| g.with(Affine3A::from_scale(v3(0.86, 0.95, 0.86)), palm)));
    b.solid("corridor clock", Support::Rests, |g| g.place(v3(FAR + H - 0.42, 0.0, -H + 0.42), Quat::from_rotation_y(-FRAC_PI_2 * 0.5), longcase));
    b.solid("corridor chair", Support::Rests, |g| g.place(along(4, -14.2, 0.0).point(v3(0.0, 0.0, 0.36)), along(4, -14.2, 0.0).q, ascent::chair));
    w.tunes.push(Tune { area: 0, pos: along(0, 16.0, 1.4).point(v3(0.0, 0.0, -1.2)), near: 3.2, wall: 0.42, when: "", until: "" });
    w.echoes.push(Echo { id: "dancers", area: 0, pos: along(0, 16.0, 1.5).point(v3(0.0, 0.0, -0.4)), lines: &["\"...two, three, and there is a step there, mind.\"", "\"There is no step.\"", "\"There was last time.\""] });

    b.opening("along the seventh floor", &[v3(2.0, 0.0, 0.0), v3(FAR, 0.0, 0.2), v3(FAR - 0.3, 0.0, BACK - 0.2), v3(2.0, 0.0, BACK)]);
    b.opening("out of 712", &[v3(4.0, 0.0, 0.6), v3(4.0, 0.0, -H - 1.4)]);
    b.opening("through the wall", &[v3(FAR - 0.4, 0.0, GAP + 1.3), v3(FAR + 0.2, 0.0, GAP + 0.35), v3(FAR + H + 1.4, 0.0, GAP + 0.1)]);
    b.a.triggers.push(Trigger { id: "seventh-floor", center: v3(4.0, 1.5, 0.0), half: v3(2.5, 2.0, 1.5), text: "", checkpoint: true });
    b.a.spawn = Iso::yaw(v3(4.0, 0.02, 0.0), -FRAC_PI_2);
    b.a.floor = -6.0;
    w.areas.push(b.finish());
    w.link((0, "on"), (0, "round"));
    w
}
