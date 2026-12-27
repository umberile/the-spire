//! The Spire from outside. Seventeen kilometres of it, and no top.
//!
//! Each tier is a ring of bays between great piers, turned a little from the
//! one below and plainer with height. Up to a kilometre and a half it narrows
//! as towers do. Above that it slowly widens again, by just enough that it
//! never draws to a point: the eye expects an end and is not given one.

use crate::geo::*;
use crate::rng::Rng;
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, TAU};

pub const HEIGHT: f32 = 17_000.0;
pub const BASE_R: f32 = 104.0;
pub const STONE: [f32; 3] = [0.80, 0.755, 0.69];
pub const DARK: [f32; 3] = [0.030, 0.031, 0.036];

/// Radius of the stonework at a height.
pub fn radius(h: f32) -> f32 {
    if h < 1500.0 {
        let t = h / 1500.0;
        BASE_R + (62.0 - BASE_R) * t.powf(0.62)
    } else {
        62.0 + (h - 1500.0) * 0.041
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Tier {
    pub y0: f32,
    pub y1: f32,
    pub r: f32,
    pub turn: f32,
    pub bays: usize,
}

pub fn tiers(first: f32) -> Vec<Tier> {
    let mut rng = Rng::new(712);
    let mut v = vec![];
    let (mut y, mut h, mut turn) = (0.0, first, 0.0);
    while y < HEIGHT {
        v.push(Tier { y0: y, y1: y + h, r: radius(y + h * 0.35), turn, bays: if y < 900.0 { 12 } else { 10 } });
        y += h;
        h *= rng.range(1.06, 1.20);
        turn += TAU / 12.0 * rng.range(0.14, 0.30);
    }
    v
}

fn times(c: [f32; 3], k: f32) -> [f32; 3] {
    c.map(|v| v * k)
}

/// One tier, centred on the origin. `skip` leaves out bays facing +z, where
/// the great front is built instead.
pub fn tier(g: &mut Geo, t: &Tier, i: usize, skip: bool) {
    let h = t.y1 - t.y0;
    let a = TAU / t.bays as f32;
    let apo = t.r * (a * 0.5).cos();
    let half = t.r * (a * 0.5).sin();
    let mut rng = Rng::new(9000 + i as u64);
    // The lowest is seen from its foot, so somebody better stands in it there.
    let saint = skip.then(|| super::figures::hooded(0.15));
    let detail = if t.y0 < 330.0 { 0 } else if t.y0 < 2300.0 { 1 } else { 2 };
    for b in 0..t.bays {
        let ang = t.turn + a * b as f32;
        let shade = 0.86 + 0.14 * rng.f();
        let stone = times(STONE, shade);
        let hidden = skip && ang.cos() > 0.95;
        g.turn(ang, |g| {
            g.at(v3(0.0, t.y0, apo), |g| {
                if !hidden {
                    wall(g, half, h, detail, stone, &mut rng);
                }
            });
        });
        if !(skip && (ang + a * 0.5).cos() > 0.97) {
            g.turn(ang + a * 0.5, |g| g.at(v3(0.0, t.y0, t.r), |g| pier(g, half, h, detail, stone, saint.as_ref().filter(|_| (ang + a * 0.5).cos() > 0.6), &mut rng)));
        }
    }
    // Gallery at the head of the tier: a deep shelf on a sloping underside.
    let out = if detail == 2 { t.r * 0.05 } else { 3.6 };
    let ph = a * 0.5 + FRAC_PI_2 - t.turn;
    g.mat(Mat::Carved, times(STONE, 0.95));
    let (ra, rb) = (t.r * 0.985, t.r + out);
    let lip = if detail == 2 { h * 0.010 } else { 1.8 };
    g.at(v3(0.0, t.y1 - lip, 0.0), |g| g.prism(&ngon(t.bays, rb, ph), 0.0, lip + 0.03));
    g.open = 0.55;
    g.at(v3(0.0, t.y1 - lip - out * 0.9, 0.0), |g| g.taper(&ngon(t.bays, ra, ph), 0.0, out * 0.9, rb / ra, v2(0.0, 0.0)));
    g.open = 1.0;
    if detail < 2 {
        // Parapet.
        for b in 0..t.bays {
            let ang = t.turn + a * b as f32;
            g.turn(ang, |g| {
                let (z, w) = (rb * (a * 0.5).cos(), rb * (a * 0.5).sin());
                g.boxy(v3(-w, t.y1, z - 0.9), v3(w, t.y1 + 2.0, z - 0.2));
                if detail == 0 {
                    for k in 0..7 {
                        let x = w * ((k as f32 + 0.5) / 3.5 - 1.0);
                        g.boxy(v3(x - 1.1, t.y1 + 2.0, z - 0.95), v3(x + 1.1, t.y1 + 3.5, z - 0.15));
                    }
                }
            });
        }
    }
    // Turrets clinging to a few corners, each with its own small roof.
    if detail < 2 {
        for _ in 0..3 {
            let b = rng.int(t.bays) as f32;
            let ang = t.turn + a * (b + 0.5);
            let (r, y) = (rng.range(3.4, 6.0) * (1.0 + detail as f32 * 0.6), t.y0 + h * rng.range(0.30, 0.62));
            let tall = h * rng.range(0.45, 0.8);
            if skip && ang.cos() > 0.80 {
                continue;
            }
            g.turn(ang, |g| {
                g.at(v3(0.0, y, t.r + r * 0.25), |g| {
                    g.mat(Mat::Ashlar, times(STONE, 0.9));
                    g.lathe(&[v2(0.0, -r * 2.6), v2(r * 0.35, -r * 2.0), v2(r, 0.0), v2(r, tall), v2(r * 1.16, tall + 0.4), v2(r * 1.16, tall + 1.8)], 10);
                    g.mat(Mat::Slate, [0.26, 0.27, 0.30]);
                    g.lathe(&[v2(r * 0.9, tall + 1.2), v2(r * 1.3, tall + 1.2), v2(r * 0.55, tall + r * 2.6), v2(0.0, tall + r * 5.6)], 10);
                    g.mat(Mat::Wax, DARK);
                    for k in 0..3 {
                        let q = tall * (0.2 + 0.27 * k as f32);
                        g.boxy(v3(-0.45, q, r * 0.93), v3(0.45, q + 3.4, r * 1.01));
                    }
                })
            });
        }
    }
}

/// The wall between two piers. Middle of the wall, facing +z.
fn wall(g: &mut Geo, half: f32, h: f32, detail: u8, stone: [f32; 3], rng: &mut Rng) {
    match detail {
        0 => {
            let n = 3;
            let edge = half * 0.16;
            let w = (half - edge) * 2.0 / n as f32;
            let rows = ((h / 34.0).round() as usize).clamp(1, 4);
            let rh = (h - 5.0) / rows as f32;
            let deep = 2.6;
            for r in 0..rows {
                let y = r as f32 * rh;
                let holes: Vec<Hole> = (0..n)
                    .map(|k| Hole { x: (k as f32 - 1.0) * w, w: w * 0.60, sill: y + rh * 0.13, spring: y + rh * 0.62, rise: 1.8 })
                    .collect();
                g.mat(Mat::Ashlar, stone);
                g.at(v3(0.0, 0.0, -deep * 0.5), |g| g.wall(-half, half, y, y + rh, deep, &holes));
                for o in &holes {
                    // Dark glass, mullions and a trefoil's worth of tracery.
                    g.mat(Mat::Wax, DARK);
                    let z = -deep * 0.92;
                    g.quad(v3(o.x - o.w * 0.5, o.sill, z), v3(o.x + o.w * 0.5, o.sill, z), v3(o.x + o.w * 0.5, o.top(), z), v3(o.x - o.w * 0.5, o.top(), z));
                    g.mat(Mat::Carved, times(stone, 0.92));
                    g.open = 0.7;
                    let m = o.w * 0.045;
                    for k in [-1.0f32, 0.0, 1.0] {
                        let x = o.x + k * o.w * 0.25;
                        g.boxy(v3(x - m, o.sill, z + 0.1), v3(x + m, o.spring + o.w * (0.5 - 0.2 * k.abs()), z + 0.8));
                    }
                    for q in [0.30f32, 0.62] {
                        let y = o.sill + (o.spring - o.sill) * q;
                        g.boxy(v3(o.x - o.w * 0.5, y, z + 0.1), v3(o.x + o.w * 0.5, y + m * 2.0, z + 0.7));
                    }
                    let ring: Vec<Vec3> = (0..10).map(|i| {
                        let a = TAU * i as f32 / 10.0;
                        v3(o.x + a.cos() * o.w * 0.17, o.spring + o.w * 0.42 + a.sin() * o.w * 0.17, z + 0.5)
                    }).collect();
                    g.sweep(&ngon(4, m * 1.3, 0.6), &ring, Vec3::Z, true, false);
                    g.open = 1.0;
                    g.mat(Mat::Carved, stone);
                    g.arch_trim(*o, 0.0, &trim_section(0.0, w * 0.09, 1.1), 10);
                }
                g.boxy(v3(-half, y + rh - 1.3, -0.3), v3(half, y + rh, 0.9));
            }
            g.mat(Mat::Ashlar, stone);
            g.boxy(v3(-half, rows as f32 * rh, -deep), v3(half, h, 0.0));
        }
        1 => {
            let rows = ((h / 80.0).round() as usize).clamp(1, 3);
            g.mat(Mat::Ashlar, stone);
            g.open = 0.75;
            g.quad(v3(-half, 0.0, -2.4), v3(half, 0.0, -2.4), v3(half, h, -2.4), v3(-half, h, -2.4));
            g.open = 1.0;
            let w = half * 0.56;
            for r in 0..rows {
                let (y0, y1) = (h * (r as f32 + 0.10) / rows as f32, h * (r as f32 + 0.88) / rows as f32);
                for k in -1..=1 {
                    let x = k as f32 * w;
                    let e = w * 0.27;
                    g.mat(Mat::Wax, DARK);
                    g.quad(v3(x - e, y0, -2.3), v3(x + e, y0, -2.3), v3(x + e, y1 - e * 2.0, -2.3), v3(x - e, y1 - e * 2.0, -2.3));
                    g.tri(v3(x - e, y1 - e * 2.0, -2.3), v3(x + e, y1 - e * 2.0, -2.3), v3(x, y1, -2.3));
                }
                g.mat(Mat::Carved, stone);
                for k in 0..4 {
                    let x = (k as f32 - 1.5) * w;
                    g.boxy(v3(x - w * 0.17, y0 - 2.0, -2.4), v3(x + w * 0.17, y1 + 3.0, -0.4));
                }
                g.boxy(v3(-half, y1 + h * 0.02, -2.4), v3(half, y1 + h * 0.045, 0.6));
            }
        }
        _ => {
            g.mat(Mat::Ashlar, stone);
            g.quad(v3(-half, 0.0, 0.0), v3(half, 0.0, 0.0), v3(half, h, 0.0), v3(-half, h, 0.0));
            g.mat(Mat::Wax, times(DARK, 1.5));
            let rows = ((h / 380.0).round() as usize).clamp(1, 4);
            for r in 0..rows {
                if rng.chance(0.06) {
                    continue;
                }
                let (y0, y1) = (h * (r as f32 + 0.12) / rows as f32, h * (r as f32 + 0.86) / rows as f32);
                for k in -1..=1 {
                    let x = k as f32 * half * 0.55;
                    let (e, z) = (half * 0.13, 1.0);
                    g.quad(v3(x - e, y0, z), v3(x + e, y0, z), v3(x + e, y1 - e * 2.0, z), v3(x - e, y1 - e * 2.0, z));
                    g.tri(v3(x - e, y1 - e * 2.0, z), v3(x + e, y1 - e * 2.0, z), v3(x, y1, z));
                }
            }
        }
    }
}

/// The great pier at a corner: steps back as it climbs, then a pinnacle that
/// stands free above the gallery, with a flying buttress to the tier above.
fn pier(g: &mut Geo, half: f32, h: f32, detail: u8, stone: [f32; 3], saint: Option<&Mesh>, rng: &mut Rng) {
    let (w, d) = match detail {
        0 => (half * 0.17, half * 0.42),
        1 => (half * 0.18, half * 0.36),
        _ => (half * 0.17, half * 0.22),
    };
    g.mat(Mat::Ashlar, times(stone, 0.97));
    let stages: &[(f32, f32, f32)] = if detail == 2 { &[(0.0, 0.94, 0.9)] } else { &[(0.0, 0.40, 1.0), (0.40, 0.74, 0.74), (0.74, 1.0, 0.5)] };
    for &(a, b, k) in stages {
        let (ww, dd) = (w * (0.70 + 0.30 * k), d * k);
        let saint = saint.filter(|_| k > 0.6);
        // A niche on each stage's face, with someone in it.
        let (n, y) = (ww * 0.52, h * (a + (b - a) * 0.30));
        let tall = ((b - a) * h * 0.42).min(11.0);
        if saint.is_some() {
            const DEEP: f32 = 1.7;
            g.boxy(v3(-ww, h * a, -d), v3(ww, h * b, dd - DEEP));
            let o = Hole { x: 0.0, w: n * 1.9, sill: y, spring: y + tall * 0.72, rise: 1.5 };
            g.at(v3(0.0, 0.0, dd - DEEP * 0.5), |g| g.wall(-ww, ww, h * a, h * b, DEEP, &[o]));
        } else {
            g.boxy(v3(-ww, h * a, -d), v3(ww, h * b, dd));
        }
        if detail < 2 {
            g.mat(Mat::Carved, stone);
            let (y, s) = (h * b, d * 0.30);
            let t = y + s * 1.6;
            g.quad(v3(-ww, y, dd), v3(ww, y, dd), v3(ww, t, dd - s), v3(-ww, t, dd - s));
            g.quad(v3(ww, y, dd - s), v3(-ww, y, dd - s), v3(-ww, t, dd - s), v3(ww, t, dd - s));
            g.tri(v3(ww, y, dd), v3(ww, y, dd - s), v3(ww, t, dd - s));
            g.tri(v3(-ww, y, dd - s), v3(-ww, y, dd), v3(-ww, t, dd - s));
            g.boxy(v3(-ww - 0.5, y - 1.2, dd - 2.0), v3(ww + 0.5, y, dd + 0.5));
            g.mat(Mat::Ashlar, times(stone, 0.97));
        }
        if let Some(m) = saint {
            niche(g, n, y, tall, dd, stone, m);
        } else if detail == 0 {
            // From this far off, a shape on a bracket will do.
            g.mat(Mat::Wax, times(DARK, 1.6));
            g.quad(v3(-n, y, dd + 0.05), v3(n, y, dd + 0.05), v3(n, y + tall, dd + 0.05), v3(-n, y + tall, dd + 0.05));
            g.mat(Mat::Carved, times(stone, 0.9));
            g.at(v3(0.0, y, dd + 0.1), |g| g.lathe(&[v2(0.0, -n * 2.0), v2(n * 0.45, -n * 1.1), v2(n * 1.02, -0.7), v2(n * 1.02, 0.0), v2(n * 0.8, 0.0), v2(n * 0.7, 0.3), v2(n * 0.55, tall * 0.35), v2(n * 0.62, tall * 0.62), v2(n * 0.30, tall * 0.70), v2(n * 0.36, tall * 0.80), v2(0.0, tall * 0.92)], 7));
            g.at(v3(0.0, y + tall, dd + 0.4), |g| g.taper(&[v2(-n * 1.3, -0.9), v2(n * 1.3, -0.9), v2(n * 1.3, 0.6), v2(-n * 1.3, 0.6)], 0.0, n * 2.6, 0.03, v2(0.0, 0.0)));
        }
        g.mat(Mat::Ashlar, times(stone, 0.97));
    }
    if detail == 2 {
        return;
    }
    // Pinnacle.
    let p = w * 0.72;
    let tall = h * rng.range(0.16, 0.26);
    let broken = rng.chance(0.12);
    g.mat(Mat::Carved, stone);
    let sq = [v2(-p, -p), v2(p, -p), v2(p, p), v2(-p, p)];
    g.at(v3(0.0, h, d * 0.10), |g| {
        g.prism(&sq, -2.0, tall * 0.42);
        if !broken {
            g.at(v3(0.0, tall * 0.42, 0.0), |g| g.taper(&sq.map(|q| q * 1.22), 0.0, tall * 0.90, 0.02, v2(0.0, 0.0)));
            for s in 0..4 {
                g.turn(s as f32 * FRAC_PI_2, |g| g.at(v3(p * 0.98, tall * 0.42, p * 0.98), |g| g.taper(&sq.map(|q| q * 0.26), -tall * 0.1, tall * 0.26, 0.05, v2(0.0, 0.0))));
            }
        }
    });
    // Flyer: an arc from the pinnacle up to the wall above.
    if detail == 0 || rng.chance(0.7) {
        let path: Vec<Vec3> = (0..7)
            .map(|i| {
                let t = i as f32 / 6.0;
                v3(0.0, h + tall * 0.20 + (t * FRAC_PI_2).sin() * h * 0.20, d * 0.10 - p * 0.5 - t * (d * 0.10 + 9.0))
            })
            .collect();
        let s = w * 0.30;
        g.sweep(&[v2(-s, -s * 1.6), v2(s, -s * 1.6), v2(s, s), v2(-s, s)], &path, Vec3::Y, false, true);
    }
}

/// Somebody carved, half in the wall and half out, on a corbel that grows from
/// it, with a gabled hood over them. `n` is half the width of the opening.
pub(super) fn niche(g: &mut Geo, n: f32, y: f32, tall: f32, z: f32, stone: [f32; 3], saint: &Mesh) {
    use super::figures;
    let pale = times(stone, 0.95);
    let k = tall * 0.86 / 10.0;
    g.mat(Mat::Carved, pale);
    let stand = z - 0.15;
    g.at(v3(0.0, y, stand), |g| {
        g.lathe(&[v2(0.0, -n * 2.3), v2(n * 0.20, -n * 2.2), v2(n * 0.26, -n * 1.95), v2(n * 0.16, -n * 1.85), v2(n * 0.42, -n * 1.30), v2(n * 0.80, -n * 0.70), v2(n * 0.74, -n * 0.58), v2(n * 1.00, -n * 0.34), v2(n * 1.10, -n * 0.30), v2(n * 1.10, -n * 0.04), v2(n * 1.02, 0.02), v2(0.0, 0.02)], 16);
        g.with(glam::Affine3A::from_scale(Vec3::splat(k)), |g| {
            figures::set(g, saint, [0.8; 3]);
            figures::hood_shade(g);
        });
    });
    // The hood: a little house front, open underneath.
    g.mat(Mat::Carved, pale);
    let (w, spring) = (n * 1.32, y + tall * 0.74);
    let (eaves, apex) = (spring + n * 0.42, spring + n * 2.75);
    let front = stand + n * 1.15;
    let slope = move |x: f32| apex + (eaves - apex) * x.abs() / w;
    g.at(v3(0.0, 0.0, front - 0.22), |g| g.wall_top(-w, w, spring, 0.44, &[Hole { x: 0.0, w: n * 2.05, sill: spring, spring: spring + 0.01, rise: 1.4 }], &slope, 16));
    for s in [-1.0f32, 1.0] {
        let (p, q) = (s * w, s * (w - 0.40));
        g.boxy(v3(p.min(q), spring, z - 0.3), v3(p.max(q), eaves + 0.1, front - 0.40));
        // What it hangs its corners from, and a drop at each.
        g.at(v3(s * (w - 0.20), spring, front - 0.22), |g| g.lathe(&[v2(0.0, -n * 0.50), v2(0.16, -n * 0.36), v2(0.10, -n * 0.28), v2(0.30, -n * 0.06), v2(0.30, 0.02)], 8));
        // The slope of the roof, a slab lying on the gable.
        let (a, b) = (v3(0.0, apex, 0.0), v3(s * (w + 0.28), eaves - 0.28 * (apex - eaves) / w, 0.0));
        let up = v3(s * (apex - eaves), w, 0.0).normalize() * 0.26;
        let (z0, z1) = (z - 0.3, front + 0.16);
        let at = |p: Vec3, z: f32| v3(p.x, p.y, z);
        let mut face = |a: Vec3, b: Vec3, c: Vec3, d: Vec3, out: Vec3| {
            if (b - a).cross(c - a).dot(out) > 0.0 { g.quad(a, b, c, d) } else { g.quad(b, a, d, c) }
        };
        face(at(a + up, z1), at(b + up, z1), at(b + up, z0), at(a + up, z0), up);
        face(at(a, z1), at(b, z1), at(b, z0), at(a, z0), -up);
        face(at(a, z1), at(b, z1), at(b + up, z1), at(a + up, z1), Vec3::Z);
        face(at(b, z1), at(b, z0), at(b + up, z0), at(b + up, z1), b - a);
    }
    g.at(v3(0.0, apex + 0.05, front - 0.1), |g| g.lathe(&[v2(0.0, -0.3), v2(0.24, -0.1), v2(0.16, n * 0.35), v2(0.42, n * 0.48), v2(0.18, n * 0.62), v2(0.0, n * 1.0)], 8));
}

/// The whole tower as distant scenery, centred on `at`.
pub fn build(g: &mut Geo, at: Vec3, first: f32, skip_front: bool) {
    g.at(at, |g| {
        for (i, t) in tiers(first).iter().enumerate() {
            tier(g, t, i, skip_front && i == 0);
        }
    });
}
