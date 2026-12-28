//! Houses, boats, lamps and weed: what the streets of a merchant port are made
//! of, after a long time under water and a short time out of it.

use super::super::figures::ball;
use super::super::gothic::{shade, Tint};
use super::super::props::BRASS;
use super::fittings::slates;
use crate::geo::*;
use crate::level::*;
use crate::rng::{fbm2, mix, noise2, smooth, Rng};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The bottom, and the underside of the sea.
pub const BED: f32 = -3.4;
pub const SEA: f32 = 34.0;
pub const IRON: Tint = [0.25, 0.30, 0.28];
pub const TIMBER: Tint = [0.34, 0.29, 0.23];
pub const WET: Tint = [0.030, 0.045, 0.048];
/// Wet slate, before the light from above gets to it.
pub const SLATE: Tint = [0.255, 0.290, 0.310];
pub const WEED: Tint = [0.060, 0.090, 0.040];

/// An upright slab cut to an outline, its face on z = `z1`.
pub fn cut(g: &mut Geo, outline: &[Vec2], z0: f32, z1: f32) {
    g.place(Vec3::ZERO, Quat::from_rotation_x(FRAC_PI_2), |g| g.prism(outline, z0, z1));
}

/// Height of the sand. It lies deepest along the walls, and where a boat has
/// stopped it.
pub fn sand(x: f32, z: f32) -> f32 {
    let drift = fbm2(v2(x * 0.11 + 7.0, z * 0.075), 5, 3) - 0.5;
    let ripple = 0.012 * ((x * 0.6 + z * 2.1 + 2.0 * noise2(v2(x * 0.3, z * 0.3), 3)) * 2.6).sin();
    let bank = smooth(6.5, 10.5, x.abs()) * 0.16 + smooth(16.0, 60.0, x.abs()) * 2.5;
    // Kept off the paths that people wore.
    let trod = smooth(4.6, 1.4, (x - 1.2 * (z * 0.09).sin()).abs());
    BED - 0.075 + 0.30 * drift * (1.0 - 0.55 * trod) + ripple - 0.05 * trod + bank
}

/// The street under it: cobbles, higher in the middle.
pub fn street(x: f32) -> f32 {
    BED + 0.015 - 0.0016 * x * x
}

/// What is underfoot at a place on the bottom.
pub fn ground(x: f32, z: f32) -> f32 {
    if x.abs() < 9.6 && (14.0..131.0).contains(&z) { sand(x, z).max(street(x)) } else { sand(x, z) }
}

/// One window in a wall that faces +z: `at` is the middle of its sill, on the
/// face. `back` is how deep it is set.
pub fn window(g: &mut Geo, at: Vec3, w: f32, h: f32, back: f32, bars: (usize, usize), frame: Tint, pane: (Mat, Tint)) {
    g.at(at, |g| {
        g.mat(pane.0, pane.1);
        g.quad(v3(-w * 0.5, 0.0, -back), v3(w * 0.5, 0.0, -back), v3(w * 0.5, h, -back), v3(-w * 0.5, h, -back));
        g.mat(Mat::Wood, frame);
        let z = (-back + 0.004, -back + 0.055);
        for s in [-1.0f32, 1.0] {
            let x = s * (w * 0.5 - 0.035);
            g.boxy(v3(x - 0.036, 0.0, z.0), v3(x + 0.036, h, z.1 + 0.02));
        }
        g.boxy(v3(-w * 0.5, 0.0, z.0), v3(w * 0.5, 0.075, z.1 + 0.03));
        g.boxy(v3(-w * 0.5, h - 0.07, z.0), v3(w * 0.5, h, z.1 + 0.02));
        for i in 1..bars.0 {
            let x = -w * 0.5 + w * i as f32 / bars.0 as f32;
            g.boxy(v3(x - 0.016, 0.0, z.0), v3(x + 0.016, h, z.1 - 0.01));
        }
        for j in 1..bars.1 {
            let y = h * j as f32 / bars.1 as f32;
            g.boxy(v3(-w * 0.5, y - 0.014, z.0), v3(w * 0.5, y + 0.014, z.1 - 0.012));
        }
    });
}

/// A pair of shutters for an opening `w` by `h`, one leaf: hinged on the
/// origin and reaching +x, closed flat against the wall behind it.
pub fn shutter(w: f32, h: f32, paint: Tint) -> Mesh {
    let mut g = Geo::default();
    g.mat(Mat::Wood, paint);
    let w = w - 0.008;
    g.boxy(v3(0.0, 0.0, 0.012), v3(w, h, 0.034));
    for (x0, x1, y0, y1) in [(0.0, 0.07, 0.0, h), (w - 0.07, w, 0.0, h), (0.07, w - 0.07, 0.0, 0.09), (0.07, w - 0.07, h - 0.09, h), (0.07, w - 0.07, h * 0.5 - 0.045, h * 0.5 + 0.045)] {
        g.bevel(v3(x0, y0, 0.006), v3(x1, y1, 0.050), 0.005);
    }
    g.mat(Mat::Wood, shade(paint, 0.8));
    // Louvres.
    for (a, b) in [(0.09, h * 0.5 - 0.045), (h * 0.5 + 0.045, h - 0.09)] {
        let n = ((b - a) / 0.062) as usize;
        for k in 0..n {
            let y = a + (b - a) * (k as f32 + 0.5) / n as f32;
            g.place(v3(w * 0.5, y, 0.036), Quat::from_rotation_x(0.6), |g| g.boxy(v3(-w * 0.5 + 0.068, -0.026, -0.004), v3(w * 0.5 - 0.068, 0.026, 0.004)));
        }
    }
    g.mat(Mat::Iron, IRON);
    for y in [0.16, h - 0.16] {
        g.boxy(v3(-0.012, y - 0.02, 0.048), v3(w * 0.55, y + 0.02, 0.056));
    }
    g.mesh
}

/// Cones of barnacle, thick near the ground.
/// `face` says how far out the wall is there, or that it is not there at all.
pub fn barnacles(g: &mut Geo, r: &mut Rng, x0: f32, x1: f32, y: f32, n: usize, face: &dyn Fn(f32, f32) -> Option<f32>) {
    for _ in 0..n {
        let p = v3(r.range(x0, x1), r.f() * r.f() * y, 0.0);
        let Some(z) = face(p.x, p.y) else { continue };
        let p = p.with_z(z);
        g.mat(Mat::Rock, shade([0.72, 0.70, 0.62], r.range(0.75, 1.1)));
        for _ in 0..r.int(4) + 3 {
            let s = r.range(0.014, 0.036);
            g.place(p + v3(r.s() * 0.09, r.s() * 0.09, -0.004), Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(s, 0.0), v2(s * 0.62, s * 0.9), v2(s * 0.34, s * 0.88), v2(0.0, s * 0.45)], 6));
        }
    }
}

/// Weed that grew on a wall and has hung there since, still moving a little.
/// `at` is on the face it grew on.
pub fn weed(g: &mut Geo, r: &mut Rng, at: Vec3, n: usize) {
    for _ in 0..n {
        let (l, w) = (r.range(0.45, 1.9), r.range(0.022, 0.050));
        let (dx, lean) = (r.s() * 0.22, r.s() * 0.22);
        g.mat(Mat::Leather, shade(WEED, r.range(0.7, 1.5)));
        let bend = r.f() * TAU;
        for s in [-1.0f32, 1.0] {
            let m = 6;
            let first = g.mesh.verts.len();
            g.sheet(1, m, |i, j| {
                let t = j as f32 / m as f32;
                let q = w * (1.0 - 0.75 * t) * (1.0 + 0.35 * (t * 15.0 + bend).sin());
                (at + v3(dx + lean * t * t + (i as f32 * 2.0 - 1.0) * q, -l * t, 0.004 + 0.076 * t + 0.012 * t.min(0.3) * 3.3 * (t * 9.0 + bend).sin() + 0.0002 * s), Vec3::Z * s, v2(i as f32 * 0.1, l * t))
            });
            let k = g.mesh.verts.len() - first;
            for (i, v) in g.mesh.verts[first..].iter_mut().enumerate() {
                let t = (i / 2) as f32 / (k / 2 - 1).max(1) as f32;
                v.normal[3] = (0.30 * t * t * 32767.0) as i16;
            }
        }
    }
}

/// How a house ends, seen from the street.
#[derive(Clone, Copy, PartialEq)]
pub enum Gable {
    Steps,
    Bell,
    Point,
    Flat,
}

pub struct House {
    pub w: f32,
    pub d: f32,
    /// To the eaves, and how high each floor above the first is.
    pub h: f32,
    pub storey: f32,
    pub gable: Gable,
    pub brick: Tint,
    pub trim: Tint,
    pub paint: Tint,
    /// Which windows have somebody behind the shutters: every so many.
    pub home: usize,
}

const PAINTS: [Tint; 5] = [[0.10, 0.17, 0.16], [0.20, 0.07, 0.05], [0.09, 0.12, 0.17], [0.19, 0.17, 0.12], [0.13, 0.17, 0.09]];
const BRICKS: [Tint; 6] = [[0.55, 0.36, 0.29], [0.40, 0.42, 0.42], [0.60, 0.53, 0.42], [0.46, 0.30, 0.27], [0.50, 0.47, 0.38], [0.36, 0.38, 0.35]];

impl House {
    pub fn any(r: &mut Rng, w: f32) -> House {
        let gable = [Gable::Steps, Gable::Bell, Gable::Point, Gable::Steps, Gable::Flat][r.int(5)];
        let storey = r.range(2.75, 3.15);
        let brick = BRICKS[r.int(6)];
        House { w, d: 9.0, h: 3.5 + storey * (1 + r.int(4)) as f32, storey, gable, brick, trim: shade([0.72, 0.70, 0.62], r.range(0.75, 1.0)), paint: PAINTS[r.int(5)], home: 5 }
    }
}

/// A shuttered window that will open: the middle of its sill on the face of
/// the wall, and its size.
pub struct Waking {
    pub at: Iso,
    pub w: f32,
    pub h: f32,
    pub paint: Tint,
}

/// A knob on its plate, with a keyhole under it, on a door's face at `at`,
/// looking along +z. It goes on the upright that is away from the hinges.
pub fn knob(g: &mut Geo, at: Vec3) {
    g.at(at, |g| {
        g.mat(Mat::Gilt, shade(BRASS, 0.6));
        g.bevel(v3(-0.032, -0.135, -0.004), v3(0.032, 0.065, 0.007), 0.004);
        g.bar(v3(0.0, 0.0, 0.004), v3(0.0, 0.0, 0.050), 0.013, 0.011, 8);
        g.at(v3(0.0, 0.0, 0.058), |g| g.with(Affine3A::from_scale(v3(0.031, 0.031, 0.022)), |g| ball(g, 12)));
        g.mat(Mat::Ash, [0.02; 3]);
        g.quad(v3(-0.007, -0.105, 0.0075), v3(0.007, -0.105, 0.0075), v3(0.004, -0.070, 0.0075), v3(-0.004, -0.070, 0.0075));
    });
}

/// A tall narrow house, its face on z = 0 looking +z. `to` is where it stands,
/// so that shuttered windows can be found again.
pub fn house(g: &mut Geo, r: &mut Rng, k: &House, to: &Iso, wake: &mut Vec<Waking>) {
    let x = k.w * 0.5;
    const T: f32 = 0.36;
    let floors = ((k.h - 3.5) / k.storey).round() as usize;
    let cols = ((k.w - 0.7) / 1.75).floor().max(2.0) as usize;
    let cx = |i: usize| -x + 0.55 + (k.w - 1.1) * (i as f32 + 0.5) / cols as f32;
    let door = r.int(cols);
    let (ww, wh) = (r.range(0.90, 1.05), r.range(1.55, 1.80));
    let arched = r.chance(0.35);
    let mut holes = vec![];
    for i in 0..cols {
        if i == door {
            holes.push(Hole { x: cx(i), w: 1.16, sill: 0.34, spring: 2.45, rise: 0.0 });
        } else {
            holes.push(Hole { x: cx(i), w: ww.max(1.15), sill: 1.05, spring: 2.55, rise: if arched { 0.55 } else { 0.0 } });
        }
        for f in 0..floors {
            holes.push(Hole { x: cx(i), w: ww, sill: 3.9 + k.storey * f as f32, spring: 3.9 + k.storey * f as f32 + wh, rise: if arched { 0.35 } else { 0.0 } });
        }
    }
    g.mat(Mat::Rubble, k.brick);
    g.at(v3(0.0, 0.0, -T * 0.5), |g| g.front(-x, x, -0.5, k.h, T, &holes));
    g.boxy(v3(-x, -0.5, -k.d), v3(-x + 0.3, k.h, -T + 0.01));
    g.boxy(v3(x - 0.3, -0.5, -k.d), v3(x, k.h, -T + 0.01));
    g.boxy(v3(-x + 0.3, -0.5, -k.d), v3(x - 0.3, k.h, -k.d + 0.3));
    // Dark inside.
    g.mat(Mat::Ash, [0.02, 0.025, 0.028]);
    g.quad(v3(-x, -0.5, -T - 0.55), v3(x, -0.5, -T - 0.55), v3(x, k.h, -T - 0.55), v3(-x, k.h, -T - 0.55));

    // The gable, and the roof behind it.
    let rise = match k.gable { Gable::Flat => 0.0, _ => k.w * r.range(0.52, 0.66) };
    let top = k.h + rise;
    let loft = Hole { x: 0.0, w: 0.95, sill: k.h + 0.45, spring: k.h + 1.75, rise: 0.0 };
    let lofty = rise > 3.4;
    let lofts: &[Hole] = if lofty { std::slice::from_ref(&loft) } else { &[] };
    match k.gable {
        Gable::Steps => {
            let n = (rise / 0.72).round().max(3.0) as usize;
            let (sy, sx) = (rise / n as f32, (x - 0.55) / n as f32);
            for j in 0..n {
                let (a, y) = (x - sx * j as f32, k.h + sy * j as f32);
                g.mat(Mat::Rubble, k.brick);
                let cut: Vec<Hole> = lofts.iter().filter(|h| h.top() > y && h.sill < y + sy).map(|h| Hole { sill: h.sill.max(y) - 0.001 * (h.sill <= y) as u8 as f32, spring: h.spring.min(y + sy), ..*h }).collect();
                if cut.is_empty() {
                    g.boxy(v3(-a, y, -T), v3(a, y + sy, 0.0));
                } else {
                    for s in [-1.0f32, 1.0] {
                        let (p, q) = (s * a, s * loft.w * 0.5);
                        g.boxy(v3(p.min(q), y, -T), v3(p.max(q), y + sy, 0.0));
                    }
                    let c = cut[0];
                    if c.sill > y + 0.01 {
                        g.boxy(v3(-loft.w * 0.5, y, -T), v3(loft.w * 0.5, c.sill, 0.0));
                    }
                    if c.spring < y + sy - 0.01 {
                        g.boxy(v3(-loft.w * 0.5, c.spring, -T), v3(loft.w * 0.5, y + sy, 0.0));
                    }
                }
                g.mat(Mat::Carved, k.trim);
                for s in [-1.0f32, 1.0] {
                    let (p, q) = (s * (a + 0.05), s * (a - sx - 0.02));
                    let (p, q) = if j == n - 1 { (-(a + 0.05), a + 0.05) } else { (p.min(q), p.max(q)) };
                    if j < n - 1 || s > 0.0 {
                        g.bevel(v3(p, y + sy, -T - 0.05), v3(q, y + sy + 0.11, 0.07), 0.02);
                    }
                }
            }
            g.mat(Mat::Carved, k.trim);
            g.at(v3(0.0, top + 0.10, -T * 0.5), |g| g.lathe(&[v2(0.14, 0.0), v2(0.10, 0.10), v2(0.06, 0.16), v2(0.15, 0.32), v2(0.12, 0.46), v2(0.0, 0.54)], 14));
        }
        Gable::Bell | Gable::Point => {
            let bell = k.gable == Gable::Bell;
            let edge = move |t: f32| if bell { mix(x, 0.62, smooth(0.0, 0.78, t).powf(0.62)) * if t > 0.86 { ((1.0 - t) / 0.14).max(0.0).sqrt().max(0.02) } else { 1.0 } } else { mix(x, 0.12, t) };
            let n = 26;
            let mut line: Vec<Vec2> = (0..=n).map(|i| { let t = i as f32 / n as f32; v2(edge(t), k.h + rise * t) }).collect();
            let left: Vec<Vec2> = line.iter().rev().map(|p| v2(-p.x, p.y)).collect();
            line.extend(left);
            // In strips, so that a window can be left out of it.
            g.mat(Mat::Rubble, k.brick);
            for i in 0..n {
                let (a, b) = (line[i], line[i + 1]);
                let mid = (a.y + b.y) * 0.5;
                let gap = if lofty && mid > loft.sill && mid < loft.spring { loft.w * 0.5 } else { 0.0 };
                for (zz, nn) in [(0.0f32, 1.0f32), (-T, -1.0)] {
                    for s in [-1.0f32, 1.0] {
                        let q = [v3(s * gap, a.y, zz), v3(s * a.x, a.y, zz), v3(s * b.x, b.y, zz), v3(s * gap, b.y, zz)];
                        if s * nn > 0.0 { g.quad(q[0], q[1], q[2], q[3]) } else { g.quad(q[1], q[0], q[3], q[2]) }
                    }
                }
            }
            if lofty {
                let (a, b) = (loft.w * 0.5, loft.w * 0.5);
                g.quad(v3(-a, loft.sill, 0.0), v3(b, loft.sill, 0.0), v3(b, loft.sill, -T), v3(-a, loft.sill, -T));
                g.quad(v3(-a, loft.sill, -T), v3(-a, loft.spring, -T), v3(-a, loft.spring, 0.0), v3(-a, loft.sill, 0.0));
                g.quad(v3(b, loft.sill, 0.0), v3(b, loft.spring, 0.0), v3(b, loft.spring, -T), v3(b, loft.sill, -T));
            }
            g.mat(Mat::Carved, k.trim);
            let path: Vec<Vec3> = line.iter().map(|p| v3(p.x, p.y, -T * 0.5)).collect();
            g.sweep(&[v2(-0.27, -0.05), v2(0.27, -0.05), v2(0.27, 0.07), v2(0.19, 0.12), v2(-0.19, 0.12), v2(-0.27, 0.07)], &path, Vec3::X, false, true);
        }
        Gable::Flat => {
            g.mat(Mat::Carved, k.trim);
            for (y, out, t) in [(0.0f32, 0.10f32, 0.16f32), (0.16, 0.20, 0.10), (0.26, 0.30, 0.16)] {
                g.bevel(v3(-x - out * 0.3, k.h + y, -T), v3(x + out * 0.3, k.h + y + t, out), 0.02);
            }
            for i in 0..(k.w / 0.6) as usize {
                let a = -x + 0.35 + 0.6 * i as f32;
                g.bevel(v3(a - 0.07, k.h - 0.20, 0.0), v3(a + 0.07, k.h, 0.16), 0.015);
            }
        }
    }
    // Its own luck with slates, so that nothing else about the street changes.
    let mut tiler = Rng::new((k.w * 1000.0) as u64 + (k.h * 77.0) as u64);
    if k.gable == Gable::Flat {
        slates(g, &mut tiler, v3(-x, k.h + 0.4, -T + 0.02), v3(x, k.h + 0.4, -T + 0.02), v3(-x, k.h + 2.8, -k.d * 0.5), v3(x, k.h + 2.8, -k.d * 0.5), 0.40, 1.9, SLATE);
        slates(g, &mut tiler, v3(x, k.h + 0.4, -k.d), v3(-x, k.h + 0.4, -k.d), v3(x, k.h + 2.8, -k.d * 0.5), v3(-x, k.h + 2.8, -k.d * 0.5), 0.40, 1.9, SLATE);
        g.mat(Mat::Slate, SLATE);
        for s in [-1.0f32, 1.0] {
            let q = [v3(s * x, k.h + 0.4, -T), v3(s * x, k.h + 0.4, -k.d), v3(s * x, k.h + 2.8, -k.d * 0.5)];
            if s > 0.0 { g.tri(q[0], q[1], q[2]) } else { g.tri(q[1], q[0], q[2]) }
            g.quad(v3(-x, k.h, -T), v3(-x, k.h, -T), v3(-x, k.h + 0.4, -T), v3(-x, k.h + 0.4, -T));
        }
        g.boxy(v3(-x + 0.01, k.h - 0.1, -k.d + 0.01), v3(x - 0.01, k.h + 0.4, -T + 0.02));
    } else {
        let t = k.h + rise * 0.90;
        slates(g, &mut tiler, v3(-x, k.h, -k.d), v3(-x, k.h, -T + 0.02), v3(0.0, t, -k.d), v3(0.0, t, -T + 0.02), 0.40, 1.9, SLATE);
        slates(g, &mut tiler, v3(x, k.h, -T + 0.02), v3(x, k.h, -k.d), v3(0.0, t, -T + 0.02), v3(0.0, t, -k.d), 0.40, 1.9, SLATE);
        g.mat(Mat::Rubble, k.brick);
        g.tri(v3(x, k.h, -k.d), v3(-x, k.h, -k.d), v3(0.0, t, -k.d));
    }
    // A chimney, or what is left of one.
    if r.chance(0.8) {
        let (cx, cz) = (r.s() * x * 0.5, -k.d * r.range(0.5, 0.75));
        let y = k.h + rise * 0.90 * (1.0 - cx.abs() / x) + if k.gable == Gable::Flat { 1.6 } else { 0.0 };
        g.mat(Mat::Rubble, shade(k.brick, 0.85));
        g.boxy(v3(cx - 0.38, y - 1.2, cz - 0.30), v3(cx + 0.38, y + 1.3, cz + 0.30));
        g.mat(Mat::Carved, shade(k.trim, 0.8));
        g.bevel(v3(cx - 0.46, y + 1.3, cz - 0.38), v3(cx + 0.46, y + 1.44, cz + 0.38), 0.02);
    }

    // Plinth, string courses, corners.
    g.mat(Mat::Carved, k.trim);
    let (dx0, dx1) = (cx(door) - 0.58, cx(door) + 0.58);
    for (a, b) in [(-x - 0.03, dx0 - 0.02), (dx1 + 0.02, x + 0.03)] {
        if b > a + 0.05 {
            g.bevel(v3(a, -0.5, -0.02), v3(b, 0.72, 0.085), 0.025);
        }
    }
    for f in 0..floors {
        let y = 3.36 + k.storey * f as f32;
        g.bevel(v3(-x - 0.02, y, -0.02), v3(x + 0.02, y + 0.13, 0.075), 0.02);
    }
    let mut y = 0.76;
    let mut n = 0;
    while y < k.h - 0.4 {
        let l = if n % 2 == 0 { 0.42 } else { 0.26 };
        for s in [-1.0f32, 1.0] {
            let (a, b) = (s * (x + 0.012), s * (x - l));
            if !(0..floors).any(|f| (3.36 + k.storey * f as f32 - y - 0.13).abs() < 0.24) {
                g.bevel(v3(a.min(b), y, -0.02), v3(a.max(b), y + 0.27, 0.032), 0.012);
            }
        }
        (y, n) = (y + 0.31, n + 1);
    }
    // Windows.
    for h in &holes {
        let is_door = h.sill < 0.5;
        g.mat(Mat::Carved, k.trim);
        if is_door {
            // Two steps, posts, a hood, and the door.
            g.bevel(v3(h.x - 0.85, -0.5, 0.0), v3(h.x + 0.85, 0.17, 0.80), 0.02);
            g.bevel(v3(h.x - 0.70, 0.17, -0.02), v3(h.x + 0.70, 0.35, 0.45), 0.02);
            g.quad(v3(h.x - 0.58, 0.352, 0.0), v3(h.x + 0.58, 0.352, 0.0), v3(h.x + 0.58, 0.352, -T), v3(h.x - 0.58, 0.352, -T));
            for s in [-1.0f32, 1.0] {
                g.bevel(v3(h.x + s * 0.68 - 0.10, 0.35, -0.02), v3(h.x + s * 0.68 + 0.10, 2.50, 0.10), 0.02);
            }
            g.bevel(v3(h.x - 0.92, 2.50, -0.02), v3(h.x + 0.92, 2.66, 0.18), 0.02);
            g.bevel(v3(h.x - 1.02, 2.66, -0.02), v3(h.x + 1.02, 2.76, 0.30), 0.02);
            g.mat(Mat::Wood, k.paint);
            g.boxy(v3(h.x - 0.58, 0.35, -T + 0.08), v3(h.x + 0.58, 2.45, -T + 0.12));
            for (a, b, c, d) in [(-0.40, -0.04, 0.54, 1.15), (0.04, 0.40, 0.54, 1.15), (-0.40, -0.04, 1.28, 2.30), (0.04, 0.40, 1.28, 2.30)] {
                g.bevel(v3(h.x + a, c, -T + 0.10), v3(h.x + b, d, -T + 0.145), 0.018);
            }
            // Some are hung on the left and some on the right.
            let lock = if (door + cols) % 2 == 0 { 0.465 } else { -0.465 };
            knob(g, v3(h.x + lock, 1.36, -T + 0.12));
            continue;
        }
        g.bevel(v3(h.x - h.w * 0.5 - 0.12, h.sill - 0.11, -0.03), v3(h.x + h.w * 0.5 + 0.12, h.sill + 0.012, 0.13), 0.018);
        if h.rise == 0.0 {
            g.bevel(v3(h.x - h.w * 0.5 - 0.10, h.spring - 0.008, -0.02), v3(h.x + h.w * 0.5 + 0.10, h.spring + 0.20, 0.055), 0.016);
            g.bevel(v3(h.x - 0.09, h.spring - 0.01, -0.02), v3(h.x + 0.09, h.spring + 0.25, 0.085), 0.016);
        } else {
            g.arch_trim(*h, 0.0, &trim_section(0.0, 0.13, 0.045), 8);
        }
        let up = h.sill > 3.0;
        let square = h.rise == 0.0;
        if up && square && r.int(k.home) == 0 {
            // Somebody in. The light is there already, behind the shutters.
            wake.push(Waking { at: Iso::new(v3(h.x, h.sill, 0.0), Quat::IDENTITY).then(to), w: h.w, h: h.spring - h.sill, paint: k.paint });
            g.mat(Mat::Glow, [0.200, 0.108, 0.036]);
            let (a, b, z) = (h.w * 0.5, h.spring, -T - 0.42);
            g.quad(v3(h.x - a, h.sill, z), v3(h.x + a, h.sill, z), v3(h.x + a, b, z), v3(h.x - a, b, z));
            g.mat(Mat::Plaster, [0.36, 0.28, 0.19]);
            for s in [-1.0f32, 1.0] {
                g.boxy(v3(h.x + s * (a + 0.03) - 0.03, h.sill - 0.05, z), v3(h.x + s * (a + 0.03) + 0.03, b + 0.05, -T));
            }
            g.boxy(v3(h.x - a, h.sill - 0.06, z), v3(h.x + a, h.sill, -T));
            g.boxy(v3(h.x - a, b, z), v3(h.x + a, b + 0.06, -T));
            continue;
        }
        let high = if square { h.spring - h.sill } else { h.top() - h.sill };
        window(g, v3(h.x, h.sill, 0.0), h.w, high, 0.20, (if h.w > 1.1 { 3 } else { 2 }, if up { 4 } else { 3 }), shade([0.58, 0.58, 0.52], 0.8), if up && r.chance(0.07) { (Mat::Glow, [0.105, 0.060, 0.022]) } else { (Mat::Marble, WET) });
        // Most have their shutters folded back; a few have only one.
        if up && square && r.chance(0.6) {
            for s in [-1.0f32, 1.0] {
                if r.chance(0.12) {
                    continue;
                }
                let m = shutter(h.w * 0.5, high, k.paint);
                g.place(v3(h.x + s * (h.w * 0.5 + 0.012), h.sill, 0.012), if s > 0.0 { Quat::IDENTITY } else { Quat::from_rotation_y(PI) }, |g| {
                    g.at(v3(0.0, 0.0, if s > 0.0 { 0.0 } else { -0.062 }), |g| g.add(&m));
                });
            }
        }
    }
    if lofty {
        // A door to the loft, and the beam they hauled everything up by.
        g.mat(Mat::Wood, k.paint);
        g.boxy(v3(-loft.w * 0.5, loft.sill, -0.16), v3(loft.w * 0.5, loft.spring, -0.12));
        g.boxy(v3(-0.02, loft.sill, -0.13), v3(0.02, loft.spring, -0.09));
        for y in [loft.sill + 0.2, loft.spring - 0.2] {
            g.boxy(v3(-loft.w * 0.5, y - 0.05, -0.13), v3(loft.w * 0.5, y + 0.05, -0.095));
        }
    }
    if k.gable != Gable::Flat {
        let y = if lofty { loft.spring + 0.34 } else { k.h + 0.55 };
        g.mat(Mat::Wood, TIMBER);
        g.bevel(v3(-0.10, y, -0.2), v3(0.10, y + 0.22, 1.15), 0.02);
        g.mat(Mat::Iron, IRON);
        g.place(v3(0.0, y - 0.17, 0.95), Quat::from_rotation_z(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.04), v2(0.12, -0.04), v2(0.09, -0.012), v2(0.09, 0.012), v2(0.12, 0.04), v2(0.0, 0.04)], 14));
        g.boxy(v3(-0.055, y - 0.19, 0.93), v3(-0.045, y + 0.02, 0.97));
        g.boxy(v3(0.045, y - 0.19, 0.93), v3(0.055, y + 0.02, 0.97));
        let drop = r.range(0.8, 2.6);
        g.mat(Mat::Bark, [0.34, 0.28, 0.20]);
        g.bar(v3(0.0, y - 0.17, 1.045), v3(0.0, y - 0.17 - drop, 1.045), 0.017, 0.017, 6);
        g.mat(Mat::Iron, IRON);
        let hook: Vec<Vec3> = (0..=9).map(|i| { let a = 0.5 + 4.2 * i as f32 / 9.0; v3(0.055 * a.sin(), y - 0.23 - drop + 0.06 * a.cos(), 1.045) }).collect();
        g.sweep(&ngon(6, 0.012, 0.0), &hook, Vec3::Z, false, true);
    }
    if r.chance(0.6) && cols > 1 {
        let i = (door + 1) % cols;
        sign(g, r, v3((cx(door) + cx(i)) * 0.5, 3.0, 0.0));
    }
    let face = |px: f32, py: f32| {
        if holes.iter().any(|h| (px - h.x).abs() < h.w * 0.5 + 0.18 && py > h.sill.min(0.9) - 0.16) {
            None
        } else if py < 0.60 {
            Some(0.085)
        } else {
            (py > 0.90 && px.abs() < x - 0.46).then_some(0.0)
        }
    };
    barnacles(g, r, -x + 0.05, dx0 - 0.3, 1.6, 14, &face);
    barnacles(g, r, dx1 + 0.3, x - 0.05, 1.6, 14, &face);
    for _ in 0..(k.w * 1.1) as usize {
        let f = r.int(floors + 1);
        let y = if f == floors { k.h } else { 3.42 + k.storey * f as f32 };
        let n = 1 + r.int(4);
        // From the string course, or from under the eaves.
        let at = v3(r.range(-x + 0.28, x - 0.28), y - r.f() * 0.04, if f == floors { 0.0 } else { 0.075 });
        weed(g, r, at, n);
    }
}

/// A sign on a bracket, for a trade that needed no words.
fn sign(g: &mut Geo, r: &mut Rng, at: Vec3) {
    g.at(at, |g| {
        g.mat(Mat::Iron, IRON);
        g.bar(v3(0.0, 0.45, -0.02), v3(0.0, 0.45, 0.95), 0.016, 0.012, 7);
        let curl: Vec<Vec3> = (0..=16).map(|i| { let t = i as f32 / 16.0; let a = t * 5.2; let q = 0.17 * (1.0 - 0.75 * t); v3(0.0, 0.26 - q * a.cos(), 0.20 + q * a.sin() + 0.25 * t) }).collect();
        g.sweep(&ngon(5, 0.011, 0.0), &curl, Vec3::X, false, true);
        for z in [0.42f32, 0.86] {
            g.bar(v3(0.0, 0.45, z), v3(0.0, 0.33, z), 0.006, 0.006, 5);
        }
        g.place(v3(0.0, 0.0, 0.64), Quat::from_rotation_y(FRAC_PI_2), |g| {
            // What it hangs from.
            g.bar(v3(-0.25, 0.33, 0.0), v3(0.25, 0.33, 0.0), 0.008, 0.008, 6);
            let which = r.int(5);
            let drops: &[(f32, f32)] = [&[(0.04, 0.27), (0.14, 0.26)][..], &[(-0.16, 0.28), (0.20, 0.19)], &[(-0.13, 0.30), (0.13, 0.30), (0.0, 0.10)], &[], &[]][which];
            for (a, y) in drops {
                g.bar(v3(*a, 0.33, 0.0), v3(*a, *y, 0.0), 0.006, 0.006, 5);
            }
            g.mat(Mat::Gilt, shade(BRASS, 0.75));
            match which {
                0 => {
                    // A fish.
                    let p: Vec<Vec2> = (0..=20).map(|i| { let t = i as f32 / 20.0; v2(0.34 - 0.60 * t, 0.12 * (PI * t.powf(0.7)).sin()) }).chain((1..20).rev().map(|i| { let t = i as f32 / 20.0; v2(0.34 - 0.60 * t, -0.12 * (PI * t.powf(0.7)).sin()) })).collect();
                    g.at(v3(0.0, 0.18, 0.0), |g| { cut(g, &p, -0.02, 0.02); cut(g, &[v2(-0.20, 0.0), v2(-0.38, 0.13), v2(-0.33, 0.0), v2(-0.38, -0.13)], -0.017, 0.017) });
                }
                1 => {
                    // A key.
                    g.at(v3(-0.16, 0.18, 0.0), |g| g.sweep(&ngon(8, 0.022, 0.0), &(0..18).map(|i| { let a = TAU * i as f32 / 18.0; v3(0.095 * a.cos(), 0.095 * a.sin(), 0.0) }).collect::<Vec<_>>(), Vec3::Z, true, false));
                    g.bar(v3(-0.07, 0.18, 0.0), v3(0.32, 0.18, 0.0), 0.022, 0.020, 8);
                    g.boxy(v3(0.19, 0.07, -0.014), v3(0.23, 0.18, 0.014));
                    g.boxy(v3(0.27, 0.05, -0.014), v3(0.31, 0.18, 0.014));
                }
                2 => g.at(v3(0.0, 0.17, 0.0), |g| {
                    // Three gilt balls. Somebody was always short.
                    for (a, b) in [(-0.13f32, 0.07f32), (0.13, 0.07), (0.0, -0.12)] {
                        g.at(v3(a, b, 0.0), |g| g.with(Affine3A::from_scale(Vec3::splat(0.085)), |g| ball(g, 14)));
                    }
                }),
                3 => {
                    // A pair of scales.
                    g.bar(v3(0.0, 0.33, 0.0), v3(0.0, 0.02, 0.0), 0.012, 0.018, 7);
                    g.bar(v3(-0.26, 0.31, 0.0), v3(0.26, 0.24, 0.0), 0.012, 0.012, 7);
                    for (a, b) in [(-0.26f32, 0.31f32), (0.26, 0.24)] {
                        for k in 0..3 {
                            let q = Vec2::from_angle(TAU * k as f32 / 3.0) * 0.085;
                            g.bar(v3(a, b, 0.0), v3(a + q.x, b - 0.20, q.y), 0.003, 0.003, 4);
                        }
                        g.at(v3(a, b - 0.23, 0.0), |g| g.lathe(&[v2(0.0, 0.0), v2(0.06, 0.01), v2(0.09, 0.035), v2(0.0, 0.030)], 14));
                    }
                }
                _ => {
                    // A plain board, painted out.
                    g.mat(Mat::Wood, [0.16, 0.19, 0.18]);
                    g.bevel(v3(-0.32, 0.02, -0.018), v3(0.32, 0.33, 0.018), 0.008);
                }
            }
        });
    });
}

/// A street lamp: `y` is where its light is.
pub fn lamp_post(g: &mut Geo) -> f32 {
    g.mat(Mat::Iron, IRON);
    g.lathe(&[v2(0.24, -0.5), v2(0.24, 0.16), v2(0.18, 0.22), v2(0.16, 0.50), v2(0.11, 0.58), v2(0.075, 0.66), v2(0.055, 1.6), v2(0.085, 1.66), v2(0.085, 1.72), v2(0.05, 1.78), v2(0.040, 3.55), v2(0.075, 3.62), v2(0.045, 3.70), v2(0.045, 3.86), v2(0.12, 3.95), v2(0.13, 4.01), v2(0.09, 4.045), v2(0.0, 4.045)], 12);
    g.bar(v3(-0.36, 3.40, 0.0), v3(0.36, 3.40, 0.0), 0.016, 0.016, 7);
    // A fishing float for a globe: green glass, once.
    let y = 4.22;
    g.mat(Mat::Glow, [0.150, 0.098, 0.040]);
    g.at(v3(0.0, y, 0.0), |g| g.with(Affine3A::from_scale(Vec3::splat(0.185)), |g| ball(g, 16)));
    g.mat(Mat::Iron, IRON);
    for k in 0..4 {
        let a = TAU * k as f32 / 4.0 + 0.4;
        let rib: Vec<Vec3> = (0..=8).map(|i| { let t = PI * (0.06 + 0.88 * i as f32 / 8.0); v3(0.205 * t.sin() * a.cos(), y - 0.215 * t.cos(), 0.205 * t.sin() * a.sin()) }).collect();
        g.sweep(&ngon(5, 0.009, 0.0), &rib, v3(-a.sin(), 0.0, a.cos()), false, true);
    }
    g.at(v3(0.0, y + 0.19, 0.0), |g| g.lathe(&[v2(0.0, 0.0), v2(0.16, 0.0), v2(0.13, 0.05), v2(0.05, 0.11), v2(0.03, 0.18), v2(0.05, 0.22), v2(0.0, 0.27)], 12));
    y
}

/// Fish, nose along +x, one unit long, with a back, a belly and fins.
pub fn fish(deep: f32, top: Tint, belly: Tint) -> Mesh {
    let mut g = Geo::default();
    let n = 12;
    let half = |t: f32| (t.powf(0.62) * (1.0 - t).max(0.0).powf(0.95) * 2.35 + 0.045 * smooth(0.6, 1.0, t)).max(0.0);
    let m = 9;
    let first = g.mesh.verts.len();
    g.mat(Mat::Gilt, top);
    g.sheet(m, n, |i, j| {
        let t = j as f32 / n as f32;
        let a = TAU * i as f32 / m as f32;
        let (h, w) = (half(t) * deep * 0.5, half(t) * deep * 0.24);
        let p = v3(0.46 - 0.80 * t, h * a.cos(), w * a.sin());
        (p, v3(0.35 * (0.35 - t), a.cos() * 0.45, a.sin()).normalize(), v2(t * 2.0, a))
    });
    for v in &mut g.mesh.verts[first..] {
        let k = smooth(0.25, -0.25, v.pos[1] / (deep * 0.5));
        for c in 0..3 {
            v.color[c] = (mix(top[c], belly[c], k) * 255.0) as u8;
        }
    }
    g.mat(Mat::Leather, shade(top, 0.8));
    let d = deep * 0.5;
    for s in [-1.0f32, 1.0] {
        let z = 0.001 * s;
        let mut fin = |a: Vec3, b: Vec3, c: Vec3| {
            let (a, b, c) = (a + Vec3::Z * z, b + Vec3::Z * z, c + Vec3::Z * z);
            if (b - a).cross(c - a).z * s > 0.0 { g.tri(a, b, c) } else { g.tri(a, c, b) }
        };
        fin(v3(-0.31, 0.0, 0.0), v3(-0.54, d * 1.0, 0.0), v3(-0.45, 0.0, 0.0));
        fin(v3(-0.31, 0.0, 0.0), v3(-0.54, -d * 1.0, 0.0), v3(-0.45, 0.0, 0.0));
        fin(v3(0.18, d * 0.85, 0.0), v3(-0.10, d * 1.45, 0.0), v3(-0.14, d * 0.62, 0.0));
        fin(v3(0.02, -d * 0.80, 0.0), v3(-0.14, -d * 1.25, 0.0), v3(-0.16, -d * 0.55, 0.0));
        let out = 0.10 * deep;
        fin(v3(0.16, -d * 0.2, s * out), v3(0.0, -d * 0.62, s * out * 2.2), v3(0.05, -d * 0.12, s * out));
    }
    for v in &mut g.mesh.verts {
        v.mat |= SWIM;
    }
    g.mesh
}

/// The side of a house that has nothing built against it any more, or never
/// had: `s` is which. What was once a window has been bricked up, a flue runs
/// up it, and irons hold the floors in.
pub fn blind_side(g: &mut Geo, r: &mut Rng, k: &House, s: f32) {
    let (half, floors) = (k.d * 0.5, ((k.h - 3.5) / k.storey).round() as usize);
    g.place(v3(s * k.w * 0.5, 0.0, -half), Quat::from_rotation_y(s * FRAC_PI_2), |g| {
        let trim = shade(k.trim, 0.92);
        g.mat(Mat::Carved, trim);
        g.bevel(v3(-half, -0.5, -0.02), v3(half, 0.66, 0.070), 0.025);
        for f in 0..floors {
            let y = 3.40 + k.storey * f as f32;
            g.bevel(v3(-half, y, -0.02), v3(half, y + 0.13, 0.055), 0.02);
        }
        g.bevel(v3(-half, k.h - 0.20, -0.02), v3(half, k.h - 0.02, 0.09), 0.02);
        // The flue, a little off the middle, thinner above the first floor.
        let c = half * 0.10 * r.s();
        g.mat(Mat::Rubble, shade(k.brick, 0.80));
        g.boxy(v3(c - 0.62, -0.5, -0.02), v3(c + 0.62, 3.05, 0.26));
        g.boxy(v3(c - 0.42, 3.05, -0.02), v3(c + 0.42, k.h + 0.9, 0.20));
        g.mat(Mat::Carved, trim);
        g.sweep(&[v2(0.0, 0.0), v2(0.30, 0.0), v2(0.22, 0.20), v2(0.0, 0.26)], &[v3(c - 0.66, 3.03, -0.01), v3(c + 0.66, 3.03, -0.01)], Vec3::Y, false, true);
        g.bevel(v3(c - 0.50, k.h + 0.90, -0.10), v3(c + 0.50, k.h + 1.04, 0.28), 0.02);
        for f in 0..=floors {
            let (sill, high) = if f == 0 { (1.15, 1.55) } else { (3.95 + k.storey * (f - 1) as f32, 1.45) };
            for e in [-1.0f32, 1.0] {
                if r.chance(0.22) {
                    continue;
                }
                let (x, w) = (e * half * 0.56 + 0.12 * r.s(), 0.92f32);
                // Filled in with whatever there was, by somebody in a hurry.
                let mut y = sill;
                let mut j = 0;
                while y < sill + high - 0.02 {
                    let h = r.range(0.17, 0.24).min(sill + high - y);
                    let mut a = -w * 0.5;
                    while a < w * 0.5 - 0.02 {
                        let b = (a + r.range(0.22, 0.40)).min(w * 0.5);
                        let b = if w * 0.5 - b < 0.10 { w * 0.5 } else { b };
                        g.mat(Mat::Ashlar, shade([0.44, 0.42, 0.37], r.range(0.62, 1.10)));
                        g.boxy(v3(x + a + 0.004, y + 0.004, -0.02), v3(x + b - 0.004, y + h - 0.004, 0.012 + 0.012 * r.f()));
                        a = b;
                    }
                    y += h;
                    j += 1;
                    if j > 14 {
                        break;
                    }
                }
                g.mat(Mat::Carved, trim);
                g.bevel(v3(x - w * 0.5 - 0.16, sill - 0.13, -0.02), v3(x + w * 0.5 + 0.16, sill, 0.115), 0.018);
                g.bevel(v3(x - w * 0.5 - 0.17, sill + high, -0.02), v3(x + w * 0.5 + 0.17, sill + high + 0.24, 0.060), 0.016);
                for q in [-1.0f32, 1.0] {
                    let a = x + q * (w * 0.5 + 0.055);
                    g.bevel(v3(a - 0.055, sill, -0.02), v3(a + 0.055, sill + high, 0.045), 0.012);
                }
                if r.chance(0.6) {
                    let x = x + 0.3 * r.s();
                    weed(g, r, v3(x, sill - 0.10, 0.118), 3);
                }
            }
            // The ends of the rods that go right through.
            if f > 0 {
                let y = 3.40 + k.storey * (f - 1) as f32 + 0.065;
                for e in [-0.86f32, 0.30, 0.86] {
                    g.mat(Mat::Iron, [0.20, 0.135, 0.095]);
                    g.place(v3(e * half, y, 0.05), Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.02), v2(0.17, -0.02), v2(0.18, 0.012), v2(0.13, 0.028), v2(0.05, 0.022), v2(0.045, 0.055), v2(0.0, 0.060)], 14));
                }
            }
        }
        barnacles(g, r, -half, half, 1.7, 20, &|x, y| Some(if y < 0.66 { 0.070 } else if (x - c).abs() < 0.62 { 0.26 } else { 0.0 }));
        for _ in 0..7 {
            let x = half * 0.95 * r.s();
            weed(g, r, v3(x, 0.60, 0.072), 2);
        }
    });
}

/// Kelp, standing up as it did in the water and leaning as it did in the tide.
/// `close` is for what somebody may walk up to; the rest only has to stand
/// there.
pub fn kelp(g: &mut Geo, r: &mut Rng, h: f32, close: bool) {
    let n = (h / if close { 0.27 } else { 0.72 }) as usize;
    let lean = v3(r.s() * 0.16, 0.0, r.s() * 0.16);
    let a0 = r.f() * TAU;
    let at = |t: f32| v3(lean.x * h * t * t + 0.10 * (t * h * 1.3 + a0).sin(), h * t, lean.z * h * t * t + 0.10 * (t * h * 1.1 + a0).cos());
    g.mat(Mat::Leather, shade(WEED, 0.9));
    let stem: Vec<Vec3> = (0..=n).map(|i| at(i as f32 / n as f32)).collect();
    let (first, foot) = (g.mesh.verts.len(), g.xf().transform_point3(Vec3::ZERO).y);
    g.sweep(&ngon(if close { 6 } else { 4 }, if close { 0.013 } else { 0.018 }, 0.0), &stem, Vec3::X, false, true);
    // One long blade: it lifts, turns over and trails, and its edges ruffle
    // more the further out they are.
    let blade = |g: &mut Geo, from: Vec3, a: f32, l: f32, w: f32, (nu, nv): (usize, usize)| {
        let out = v3(a.cos(), 0.0, a.sin());
        let side = v3(-out.z, 0.0, out.x);
        let drift = 0.22 * (a * 3.0).sin();
        let f = |u: f32, q: f32| {
            let wide = w * (PI * (0.06 + 0.92 * q.powf(0.75))).sin().max(0.04);
            let ruffle = u.abs() * (0.010 + 0.030 * q) * (q * l * 21.0 + a * 5.0 + u.signum() * 1.3).sin();
            from + (out + side * drift * q) * l * (q - 0.16 * q * q) + Vec3::Y * ((0.34 * q - 0.74 * q * q) * l + ruffle - 0.012 * (1.0 - u * u)) + side * u * wide
        };
        for s in [-1.0f32, 1.0] {
            g.sheet(nu, nv, |i, j| {
                let (u, q) = (i as f32 / nu as f32 * 2.0 - 1.0, j as f32 / nv as f32);
                let e = 0.02;
                let n = (f(u, (q + e).min(1.0)) - f(u, (q - e).max(0.0))).cross(f(u + e, q) - f(u - e, q)).normalize_or(Vec3::Y);
                let n = if n.y < 0.0 { -n } else { n };
                (f(u, q) + n * s * 0.0004, n * s, v2(u * w, q * l))
            });
        }
    };
    for i in 1..=n {
        let t = i as f32 / n as f32;
        let a = a0 + i as f32 * 2.4;
        let l = r.range(0.65, 1.20) * (1.15 - 0.45 * t);
        let dye = shade([0.085, 0.105, 0.038], r.range(0.7, 1.35));
        if !close {
            g.mat(Mat::Leather, dye);
            blade(g, at(t), a, l * 1.45, 0.115, (1, 4));
            continue;
        }
        // Each blade has a float where it joins, which is what held it up.
        let d = v3(a.cos(), 0.55, a.sin()).normalize();
        g.mat(Mat::Leather, shade(dye, 1.25));
        g.place(at(t) + d * 0.045, Quat::from_rotation_arc(Vec3::Y, d), |g| g.lathe(&[v2(0.004, -0.045), v2(0.016, -0.012), v2(0.016, 0.016), v2(0.003, 0.040)], 5));
        g.mat(Mat::Leather, shade(dye, 1.1));
        blade(g, at(t) + d * 0.075, a, l * 1.15, 0.050, (2, 17));
    }
    for v in &mut g.mesh.verts[first..] {
        let t = ((v.pos[1] - foot) / h).clamp(0.0, 1.0);
        v.normal[3] = (if close { 0.34 } else { 0.75 } * t * t * 32767.0) as i16;
    }
}

/// Where a hull's skin is, and the way it faces there: `t` runs from stem to
/// stern, `v` from the keel to the gunwale, and `s` is the side. Keel along x.
pub fn hull_at(l: f32, beam: f32, deep: f32, t: f32, v: f32, s: f32) -> (Vec3, Vec3) {
    // Half-breadth and rise of the keel, stem to stern.
    let half = |t: f32| beam * (1.0 - (2.0 * t - 1.0).abs().powf(2.5)).max(0.0).powf(0.58) * if t < 0.5 { 1.0 } else { mix(1.0, 0.86, (t - 0.5) * 2.0) };
    let sheer = |t: f32| deep * (1.0 + 0.30 * (2.0 * t - 1.0).powi(2));
    let keel = |t: f32| deep * 0.34 * (2.0 * t - 1.0).abs().powf(5.0);
    let at = |t: f32, v: f32| {
        let a = v * FRAC_PI_2;
        v3((t - 0.5) * l, mix(keel(t), sheer(t), 1.0 - a.cos().max(0.0).powf(0.85)), s * half(t) * a.sin().max(0.0).powf(0.72))
    };
    // Not quite as far as the stem or the keel, where every line runs together.
    let (tt, vv, e) = (t.clamp(0.006, 0.994), v.clamp(0.02, 0.985), 0.004);
    let n = (at(tt + e, vv) - at(tt - e, vv)).cross(at(tt, vv + e) - at(tt, vv - e)).normalize_or(Vec3::Y);
    (at(t, v), if n.z * s < 0.0 { -n } else { n })
}

/// The hull of a boat, keel along x, `l` long: a clinker skin with ribs in it.
/// Returns nothing; it is broken open amidships on the side `hole`, if any.
pub fn hull(g: &mut Geo, l: f32, beam: f32, deep: f32, hole: Option<f32>, wood: Tint) {
    // Anything that size has more and narrower planks, and has been in long
    // enough to be foul below.
    let great = l > 10.0;
    let (n, m) = if great { (64usize, 17usize) } else { (30, 11) };
    // Pieces are shorter towards the ends, where it turns.
    let along = |i: usize| { let u = i as f32 / n as f32; u - 0.115 * (u * TAU).sin() };
    let at = |t: f32, v: f32, s: f32| hull_at(l, beam, deep, t, v, s).0;
    let keel = |t: f32| at(t, 0.0, 1.0).y;
    let gone = |t: f32, v: f32, s: f32| hole.is_some_and(|h| h == s && {
        let d = v2((t - 0.47) * 6.0, (v - 0.60) * 2.6);
        d.length() + 0.22 * noise2(v2(t * 46.0, v * 11.0), 8) < 0.72
    });
    let mut r = Rng::new(5);
    for s in [-1.0f32, 1.0] {
        for j in 0..m {
            // One plank, lapped a little over the next one down.
            let (v0, v1) = (j as f32 / m as f32, (j as f32 + 1.0) / m as f32 + 0.012);
            let mut tone = r.range(0.75, 1.15);
            // Nobody has trees that long: where one length stops and the next
            // begins.
            let butt = [r.int(n / 3) + n / 9, n / 2 + r.int(n / 3)];
            for i in 0..n {
                let (t0, t1) = (along(i), along(i + 1));
                if great && butt.contains(&i) {
                    tone = (tone * r.range(0.82, 1.22)).clamp(0.72, 1.18);
                }
                if gone((t0 + t1) * 0.5, (v0 + v1) * 0.5, s) {
                    continue;
                }
                let lap = if great { 0.034 } else { 0.030 };
                let c = |t: f32, v: f32, out: f32| {
                    let (p, n) = hull_at(l, beam, deep, t, v, s);
                    p + n * out
                };
                // The outside is as smooth as the shape it is bent to. Only the
                // laps are steps.
                let dye = |t: f32, v: f32| {
                    let own = shade(wood, tone);
                    if !great {
                        return own;
                    }
                    let q = (v - 0.47 - 0.05 * noise2(v2(t * 26.0, v * 9.0), 12) - 0.03 * noise2(v2(t * 90.0, 2.0), 3)) / 0.055;
                    let foul = 1.0 - smooth(0.0, 1.0, q);
                    let spot = smooth(0.15, 0.6, noise2(v2(t * 70.0, v * 24.0), 4));
                    let grown = [mix(0.085, 0.21, spot), mix(0.105, 0.215, spot), mix(0.055, 0.165, spot)];
                    // Wet above that, then sun and salt.
                    let dry = mix(0.62, 1.08, smooth(0.5, 3.0, q));
                    [0, 1, 2].map(|k| mix(own[k] * dry, grown[k] * mix(0.8, 1.1, tone - 0.3), foul))
                };
                let put = |g: &mut Geo, t: f32, v: f32, out: f32| {
                    let (p, nn) = hull_at(l, beam, deep, t, v, s);
                    g.mat(Mat::Wood, dye(t, v));
                    g.vert(p + nn * out, nn, v2(p.x, -v * deep * 1.28 + 0.37 * j as f32))
                };
                let q = [put(g, t0, v0, lap), put(g, t1, v0, lap), put(g, t1, v1, 0.0), put(g, t0, v1, 0.0)];
                let q = if s > 0.0 { q } else { [q[1], q[0], q[3], q[2]] };
                g.index3(q[0], q[1], q[2]);
                g.index3(q[0], q[2], q[3]);
                g.mat(Mat::Wood, shade(wood, tone));
                let (a, b, e, f) = (c(t0, v0, -0.06), c(t1, v0, -0.06), c(t1, v1, -0.06), c(t0, v1, -0.06));
                if s > 0.0 { g.quad(b, a, f, e) } else { g.quad(a, b, e, f) }
                // Where the next one is gone, the thickness of the wood shows.
                let edge = |g: &mut Geo, (t, v): (f32, f32), (u, w): (f32, f32)| {
                    let out = |v: f32| if v == v0 { lap } else { 0.0 };
                    let q = [c(t, v, out(v)), c(u, w, out(w)), c(u, w, -0.06), c(t, v, -0.06)];
                    g.quad(q[0], q[1], q[2], q[3]);
                    g.quad(q[1], q[0], q[3], q[2]);
                };
                let mid = |i: usize| (along(i) + along(i + 1)) * 0.5;
                let (dv, mt, mv) = (1.0 / m as f32, mid(i), (v0 + v1) * 0.5);
                if i > 0 && gone(mid(i - 1), mv, s) { edge(g, (t0, v0), (t0, v1)) }
                if i + 1 < n && gone(mid(i + 1), mv, s) { edge(g, (t1, v0), (t1, v1)) }
                // And under every lap.
                g.mat(Mat::Wood, dye(mt, v0).map(|c| c * 0.55));
                edge(g, (t0, v0), (t1, v0));
                if j + 1 < m && gone(mt, mv + dv, s) { edge(g, (t0, v1), (t1, v1)) }
            }
        }
        // The gunwale and a rubbing strake.
        g.mat(Mat::Wood, shade(wood, 1.25));
        for (v, q) in [(1.0f32, 0.075f32), (0.80, 0.045)] {
            let p: Vec<Vec3> = (1..n).map(|i| at(along(i), v, s) + v3(0.0, 0.0, s * 0.04)).collect();
            g.sweep(&[v2(-q, -q), v2(q, -q), v2(q, q), v2(-q, q)], &p, Vec3::Y, false, true);
        }
        g.mat(Mat::Wood, shade(wood, 0.7));
        for i in 0..(l / 0.62) as usize {
            let t = 0.06 + 0.88 * (i as f32 + 0.5) / (l / 0.62);
            let p: Vec<Vec3> = (0..=9).map(|j| {
                // Far enough in that no corner of it comes through where she
                // narrows.
                let (p, n) = hull_at(l, beam, deep, t, j as f32 / 9.0 * 0.98, s);
                p - n * (0.065 + 0.055 * n.x.abs())
            }).collect();
            g.sweep(&[v2(-0.045, -0.05), v2(0.045, -0.05), v2(0.045, 0.05), v2(-0.045, 0.05)], &p, Vec3::X, false, true);
        }
    }
    g.mat(Mat::Wood, shade(wood, 0.8));
    let k: Vec<Vec3> = (0..=30).map(|i| { let t = i as f32 / 30.0; v3((t - 0.5) * (l + 0.12), keel(t) - 0.07, 0.0) }).collect();
    g.sweep(&[v2(-0.09, -0.16), v2(0.09, -0.16), v2(0.09, 0.10), v2(-0.09, 0.10)], &k, Vec3::Y, false, true);
    for (t, e) in [(0.0f32, -1.0f32), (1.0, 1.0)] {
        let (a, b) = (at(t, 0.0, 1.0), at(t, 1.0, 1.0));
        g.bar(v3(a.x, a.y - 0.2, 0.0), v3(b.x + e * 0.12, b.y + 0.35, 0.0), 0.13, 0.10, 8);
    }
}

/// The ship that came down in the street, with what is left of her rigging.
/// Keel along x; she carried twenty-two metres of it.
pub fn ship(g: &mut Geo) {
    let wood = [0.40, 0.33, 0.25];
    hull(g, 22.0, 3.0, 3.7, Some(1.0), wood);
    // Deck, in planks, over the after half; the rest fell in.
    let mut r = Rng::new(77);
    let half = |t: f32| 3.0 * (1.0 - (2.0 * t - 1.0).abs().powf(2.5)).max(0.0).powf(0.58);
    for k in 0..26 {
        let z = -2.6 + 0.2 * k as f32;
        let fits = |t: f32| half(t) > z.abs() + 0.22;
        let (mut a, mut b) = (0.50 + r.f() * 0.06, 0.96f32);
        while !fits(a) && a < b { a += 0.01 }
        while !fits(b) && b > a { b -= 0.01 }
        if b - a < 0.05 {
            continue;
        }
        g.mat(Mat::Wood, shade(wood, r.range(0.8, 1.15)));
        let y = |t: f32| 3.42 + 1.0 * (2.0 * t - 1.0).powi(2);
        for q in 0..5 {
            let (t0, t1) = (mix(a, b, q as f32 / 5.0), mix(a, b, (q + 1) as f32 / 5.0));
            let p = [v3((t0 - 0.5) * 22.0, y(t0), z), v3((t1 - 0.5) * 22.0, y(t1), z)];
            g.quad(p[0] + Vec3::Z * 0.095, p[1] + Vec3::Z * 0.095, p[1] - Vec3::Z * 0.095, p[0] - Vec3::Z * 0.095);
            let d = Vec3::NEG_Y * 0.06;
            g.quad(p[0] - Vec3::Z * 0.095 + d, p[1] - Vec3::Z * 0.095 + d, p[1] + Vec3::Z * 0.095 + d, p[0] + Vec3::Z * 0.095 + d);
            for e in [-1.0f32, 1.0] {
                let z = Vec3::Z * 0.095 * e;
                let f = [p[0] + z, p[0] + z + d, p[1] + z + d, p[1] + z];
                if e > 0.0 { g.quad(f[0], f[1], f[2], f[3]) } else { g.quad(f[3], f[2], f[1], f[0]) }
            }
            if q == 0 {
                let (s, t) = (p[0] - Vec3::Z * 0.095, p[0] + Vec3::Z * 0.095);
                g.quad(s + d, t + d, t, s);
            }
        }
    }
    for i in 0..7 {
        let t = 0.10 + 0.40 * i as f32 / 7.0;
        g.bar(v3((t - 0.5) * 22.0, 3.3, -half(t) * 0.97), v3((t - 0.5) * 22.0, 3.3, half(t) * 0.97), 0.09, 0.09, 6);
    }
    // Wheel-house, hatch and capstan.
    g.mat(Mat::Wood, shade(wood, 1.1));
    g.bevel(v3(1.0, 3.3, -0.8), v3(2.6, 3.85, 0.8), 0.03);
    g.at(v3(6.8, 3.8, 0.0), |g| {
        g.mat(Mat::Wood, shade(wood, 0.9));
        g.lathe(&[v2(0.30, 0.0), v2(0.18, 0.25), v2(0.16, 0.70), v2(0.30, 0.85), v2(0.28, 1.0), v2(0.0, 1.05)], 12);
    });
    for (x, h) in [(-3.6f32, 14.0f32), (3.0, 16.5)] {
        g.mat(Mat::Wood, [0.45, 0.37, 0.28]);
        let lean = 0.4;
        let top = |k: f32| v3(x + lean * k, 0.7 + h * k * 1.16, 0.0);
        g.bar(top(0.0), top(0.72), 0.23, 0.17, 12);
        g.bar(top(0.66) + v3(0.24, 0.0, 0.0), top(1.0) + v3(0.24, 0.0, 0.0), 0.13, 0.07, 9);
        let yard = |k: f32| if k > 0.7 { 0.08 } else { -0.28 };
        // A top, for somebody to look out from.
        g.at(top(0.66), |g| {
            g.lathe(&[v2(0.25, -0.14), v2(0.78, 0.0), v2(0.78, 0.07), v2(0.0, 0.07)], 14);
        });
        for (k, s, tilt) in [(0.42f32, 3.7f32, 0.16f32), (0.64, 2.9, -0.10), (0.88, 1.9, 0.05)] {
            let c = top(k) + v3(yard(k), 0.0, 0.0);
            g.bar(c, c + v3(0.0, s * tilt, s), 0.095, 0.05, 8);
            g.bar(c, c - v3(0.0, s * tilt, s), 0.095, 0.05, 8);
        }
        // Shrouds with their ratlines, and stays.
        g.mat(Mat::Bark, [0.26, 0.22, 0.17]);
        for s in [-1.0f32, 1.0] {
            let feet: Vec<Vec3> = (0..5).map(|i| v3(x - 0.9 + 0.55 * i as f32, 3.9, s * 2.75)).collect();
            let head = top(0.65);
            for f in &feet {
                g.bar(*f, head, 0.022, 0.016, 5);
            }
            for q in 1..13 {
                let t = q as f32 / 14.0;
                if (q * 7 + (s as i32 + 2) as usize * 3) % 5 == 0 {
                    continue;
                }
                g.bar(feet[0].lerp(head, t), feet[4].lerp(head, t), 0.010, 0.010, 4);
            }
        }
        // What is left of a sail, in strips, still filling now and then.
        for (yk, wide, drop, tilt) in [(0.64f32, 2.5f32, 3.3f32, -0.10f32), (0.88, 1.6, 2.4, 0.05)] {
            for q in 0..5 {
                let u0 = -1.0 + 0.4 * q as f32;
                let long = drop * r.range(0.45, 1.0);
                let a = r.f() * TAU;
                g.mat(Mat::Cloth, shade([0.50, 0.48, 0.40], r.range(0.8, 1.1)));
                for side in [1.0f32, -1.0] {
                    let first = g.mesh.verts.len();
                    g.sheet(4, 10, |i, j| {
                        let (u, v) = (u0 + 0.40 * i as f32 / 4.0, j as f32 / 10.0);
                        let taper = 1.0 - 0.45 * v * v;
                        let c = top(yk);
                        let z = (u0 + 0.2 + (u - u0 - 0.2) * taper) * wide;
                        let p = v3(c.x + yard(yk) + 0.42 * (PI * v * 0.8).sin() + 0.08 * v.min(0.2) * 5.0 * (v * 7.0 + a).sin() + 0.0003 * side, c.y - 0.05 + z * tilt - long * v, z);
                        (p, v3(side, 0.12, 0.0), v2(u * 2.0, v * 3.0))
                    });
                    for (i, v) in g.mesh.verts[first..].iter_mut().enumerate() {
                        let t = (i / 5) as f32 / 10.0;
                        v.normal[3] = (0.42 * t * t * 32767.0) as i16;
                    }
                }
            }
        }
        g.mat(Mat::Bark, [0.26, 0.22, 0.17]);
    }
    g.mat(Mat::Wood, [0.45, 0.37, 0.28]);
    g.bar(v3(-9.6, 4.7, 0.0), v3(-14.2, 6.6, 0.0), 0.16, 0.07, 9);
    g.mat(Mat::Bark, [0.26, 0.22, 0.17]);
    g.bar(v3(-14.0, 6.5, 0.0), v3(-3.3, 13.0, 0.0), 0.02, 0.02, 5);
    g.bar(v3(-3.3, 12.8, 0.0), v3(3.2, 15.0, 0.0), 0.02, 0.02, 5);
    g.bar(v3(3.2, 15.0, 0.0), v3(10.6, 4.8, 0.0), 0.02, 0.02, 5);
}

/// What has grown on her: shells below the line she floated at, and weed along
/// it that hangs straight down, whichever way she is leaning. `roll` is how far.
pub fn fouling(g: &mut Geo, roll: f32) {
    let mut r = Rng::new(616);
    let skin = |t: f32, v: f32, s: f32| hull_at(22.0, 3.0, 3.7, t, v, s);
    for s in [-1.0f32, 1.0] {
        for _ in 0..90 {
            let (t, v) = (r.range(0.05, 0.95), 0.50 - 0.34 * r.f() * r.f());
            let v = v + 0.02 * r.s();
            if s > 0.0 && v2((t - 0.47) * 6.0, (v - 0.60) * 2.6).length() < 0.95 {
                continue;
            }
            for _ in 0..r.int(4) + 3 {
                let (p, n) = skin(t + r.s() * 0.006, v + r.s() * 0.020, s);
                let k = r.range(0.016, 0.040);
                g.mat(Mat::Rock, shade([0.66, 0.65, 0.57], r.range(0.70, 1.1)));
                g.place(p + n * 0.010, Quat::from_rotation_arc(Vec3::Y, n), |g| g.lathe(&[v2(k, 0.0), v2(k * 0.55, k * 0.9), v2(k * 0.30, k * 0.86), v2(0.0, k * 0.5)], 5));
            }
        }
    }
    // Only the side she leans to has room for it to hang.
    for i in 0..44 {
        let t = 0.24 + 0.66 * (i as f32 + r.f()) / 44.0;
        let v = 0.50 + 0.05 * r.s();
        if v2((t - 0.47) * 6.0, (v - 0.60) * 2.6).length() < 0.80 {
            continue;
        }
        let (p, n) = skin(t, v, 1.0);
        g.place(p, Quat::from_rotation_x(-roll) * Quat::from_rotation_y(n.x.atan2(n.z)), |g| weed(g, &mut r, Vec3::ZERO, 2));
    }
}

/// A small open boat with thwarts, `l` long.
pub fn boat(g: &mut Geo, l: f32, paint: Tint) {
    hull(g, l, l * 0.17, l * 0.13, None, paint);
    g.mat(Mat::Wood, shade(paint, 1.3));
    for t in [0.28f32, 0.5, 0.72] {
        let w = l * 0.17 * (1.0 - (2.0 * t - 1.0).abs().powf(2.5)).max(0.0).powf(0.58) * 0.95;
        g.bevel(v3((t - 0.5) * l - 0.13, l * 0.088, -w), v3((t - 0.5) * l + 0.13, l * 0.088 + 0.04, w), 0.008);
    }
}

/// An anchor somebody would have been fined for leaving there. Ring uppermost.
pub fn anchor(g: &mut Geo, h: f32) {
    g.with(Affine3A::from_scale(Vec3::splat(h)), |g| {
        g.mat(Mat::Iron, IRON);
        g.bar(v3(0.0, 0.03, 0.0), v3(0.0, 0.90, 0.0), 0.042, 0.030, 10);
        g.bar(v3(0.0, 0.80, -0.34), v3(0.0, 0.80, 0.34), 0.026, 0.026, 8);
        for s in [-1.0f32, 1.0] {
            g.at(v3(0.0, 0.80, s * 0.34), |g| g.with(Affine3A::from_scale(Vec3::splat(0.045)), |g| ball(g, 8)));
        }
        let ring: Vec<Vec3> = (0..16).map(|i| { let a = TAU * i as f32 / 16.0; v3(0.075 * a.cos(), 0.965 + 0.075 * a.sin(), 0.0) }).collect();
        g.sweep(&ngon(7, 0.014, 0.0), &ring, Vec3::Z, true, false);
        let arm: Vec<Vec3> = (0..=20).map(|i| { let a = PI * (1.13 + 0.74 * i as f32 / 20.0); v3(0.42 * a.cos(), 0.42 + 0.42 * a.sin(), 0.0) }).collect();
        g.sweep(&ngon(8, 0.036, 0.0), &arm, Vec3::Z, false, true);
        for s in [-1.0f32, 1.0] {
            g.place(v3(s * 0.385, 0.265, 0.0), Quat::from_rotation_z(-s * 0.55), |g| cut(g, &[v2(-0.085, -0.02), v2(0.085, -0.02), v2(0.0, 0.17)], -0.016, 0.016));
        }
    });
}

/// An oyster basket, a coil, and something to tie up to.
pub fn bollard(g: &mut Geo) {
    g.mat(Mat::Iron, IRON);
    g.lathe(&[v2(0.24, -0.02), v2(0.24, 0.05), v2(0.15, 0.11), v2(0.13, 0.42), v2(0.20, 0.50), v2(0.20, 0.57), v2(0.10, 0.63), v2(0.0, 0.64)], 14);
}

pub fn coil(g: &mut Geo, r0: f32, turns: usize) {
    g.mat(Mat::Bark, [0.38, 0.31, 0.22]);
    let p: Vec<Vec3> = (0..=turns * 18).map(|i| {
        let a = TAU * i as f32 / 18.0;
        let k = (i / 18) as f32;
        let q = r0 * (1.0 - 0.10 * (k % 3.0)) + 0.012 * (a * 3.0).sin();
        v3(q * a.cos(), 0.022 + 0.036 * (k / 3.0).floor() + 0.006 * (a * 2.0).sin(), q * a.sin())
    }).collect();
    g.sweep(&ngon(6, 0.020, 0.0), &p, Vec3::Y, false, true);
}

pub fn basket(g: &mut Geo, r: f32, h: f32) {
    g.mat(Mat::Bark, [0.42, 0.33, 0.21]);
    let n = 14;
    for i in 0..n {
        let a = TAU * i as f32 / n as f32;
        let q = v3(a.cos(), 0.0, a.sin());
        g.bar(q * r * 0.78, q * r + Vec3::Y * h, 0.010, 0.010, 4);
    }
    let rows = (h / 0.030) as usize;
    for j in 0..=rows {
        let t = j as f32 / rows as f32;
        let q = r * mix(0.78, 1.0, t);
        let ring: Vec<Vec3> = (0..28).map(|i| { let a = TAU * i as f32 / 28.0; let o = q + 0.010 * if (i / 1 + j) % 2 == 0 { 1.0 } else { -1.0 }; v3(o * a.cos(), h * t, o * a.sin()) }).collect();
        g.sweep(&ngon(4, if j == rows { 0.018 } else { 0.0135 }, 0.0), &ring, Vec3::Y, true, false);
    }
    g.lathe(&[v2(r * 0.76, 0.012), v2(0.0, 0.012)], 14);
}

/// A pot for lobsters, lying on its flat side, along x.
pub fn pot(g: &mut Geo) {
    g.mat(Mat::Wood, TIMBER);
    g.boxy(v3(-0.36, 0.0, -0.24), v3(0.36, 0.03, 0.24));
    g.mat(Mat::Bark, [0.30, 0.25, 0.18]);
    for x in [-0.34f32, 0.0, 0.34] {
        let hoop: Vec<Vec3> = (0..=12).map(|i| { let a = PI * i as f32 / 12.0; v3(x, 0.02 + 0.34 * a.sin(), 0.23 * a.cos()) }).collect();
        g.sweep(&ngon(5, 0.013, 0.0), &hoop, Vec3::X, false, true);
    }
    for i in 0..=10 {
        let a = PI * i as f32 / 10.0;
        let q = v3(0.0, 0.02 + 0.345 * a.sin(), 0.235 * a.cos());
        g.bar(q - Vec3::X * 0.36, q + Vec3::X * 0.36, 0.006, 0.006, 4);
    }
    for i in 0..=12 {
        let x = -0.34 + 0.68 * i as f32 / 12.0;
        let hoop: Vec<Vec3> = (0..=10).map(|k| { let a = PI * k as f32 / 10.0; v3(x, 0.02 + 0.345 * a.sin(), 0.235 * a.cos()) }).collect();
        g.sweep(&ngon(4, 0.0045, 0.0), &hoop, Vec3::X, false, true);
    }
}

/// A cask on its end, or on its side along x.
pub fn cask(g: &mut Geo, r: f32, h: f32, down: bool) {
    let q = if down { Quat::from_rotation_z(-FRAC_PI_2) } else { Quat::IDENTITY };
    let p = if down { v3(-h * 0.5, r, 0.0) } else { Vec3::ZERO };
    g.place(p, q, |g| {
        let at = |t: f32| r * (0.80 + 0.20 * (PI * t).sin().max(0.0).powf(0.8));
        let n = 16;
        g.mat(Mat::Wood, [0.38, 0.29, 0.20]);
        let line: Vec<Vec2> = (0..=10).map(|i| v2(at(i as f32 / 10.0), h * i as f32 / 10.0)).collect();
        g.lathe(&line, n);
        g.lathe(&[v2(at(1.0), h), v2(at(1.0) - 0.022, h), v2(at(1.0) - 0.030, h - 0.03), v2(0.0, h - 0.03)], n);
        g.lathe(&[v2(0.0, 0.03), v2(at(0.0) - 0.030, 0.03), v2(at(0.0) - 0.022, 0.0), v2(at(0.0), 0.0)], n);
        g.mat(Mat::Iron, IRON);
        for t in [0.07f32, 0.27, 0.73, 0.93] {
            g.lathe(&[v2(at(t - 0.03) + 0.001, h * (t - 0.035)), v2(at(t) + 0.008, h * (t - 0.03)), v2(at(t) + 0.008, h * (t + 0.03)), v2(at(t + 0.03) + 0.001, h * (t + 0.035))], n);
        }
    });
}
