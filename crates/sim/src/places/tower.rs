//! The Spire from outside. Seventeen kilometres of it, and no top.
//!
//! Each tier is a ring of identical bays, turned a little from the one below
//! and plainer with height. Up to a kilometre and a half it narrows as towers
//! do. Above that it slowly widens again, by just enough that it never draws
//! to a point: the eye expects an end and is not given one.

use crate::geo::*;
use crate::rng::Rng;
use glam::Vec3;
use std::f32::consts::TAU;

pub const HEIGHT: f32 = 17_000.0;
pub const BASE_R: f32 = 104.0;
const STONE: [f32; 3] = [0.80, 0.76, 0.70];
const DARK: [f32; 3] = [0.050, 0.052, 0.060];

/// Radius of the stonework at a height.
pub fn radius(h: f32) -> f32 {
    if h < 1500.0 {
        let t = h / 1500.0;
        BASE_R + (66.0 - BASE_R) * t.powf(0.55)
    } else {
        66.0 + (h - 1500.0) * 0.040
    }
}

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
        v.push(Tier { y0: y, y1: y + h, r: radius(y + h * 0.4), turn, bays: if y < 1500.0 { 16 } else { 12 } });
        y += h;
        h *= rng.range(1.08, 1.22);
        turn += TAU / 16.0 * rng.range(0.16, 0.30);
    }
    v
}

/// One tier, centred on the origin. Tiers below `skip_front` leave out the
/// bays facing +z, where the great door's own front is built instead.
pub fn tier(g: &mut Geo, t: &Tier, i: usize, skip_front: bool) {
    let h = t.y1 - t.y0;
    let a = TAU / t.bays as f32;
    // Half-width of a flat side whose corners sit on the radius.
    let apo = t.r * (a * 0.5).cos();
    let half = t.r * (a * 0.5).sin();
    let mut rng = Rng::new(9000 + i as u64);
    let detail = if t.y0 < 420.0 { 0 } else if t.y0 < 2600.0 { 1 } else { 2 };
    for b in 0..t.bays {
        let ang = t.turn + a * b as f32;
        let front = (ang.sin().abs() < 0.30) && ang.cos() > 0.0;
        if skip_front && front {
            continue;
        }
        let shade = 0.88 + 0.12 * rng.f();
        let stone = STONE.map(|c| c * shade);
        g.turn(ang, |g| g.at(v3(0.0, t.y0, apo), |g| bay(g, half, h, detail, stone, &mut rng)));
    }
    // The shelf each tier leaves, and the one above stands on.
    let ring = ngon(t.bays, t.r + if detail == 2 { t.r * 0.045 } else { 3.2 }, a * 0.5 + std::f32::consts::FRAC_PI_2 - t.turn);
    let ring: Vec<_> = ring.iter().map(|p| v2(p.x, p.y)).collect();
    g.mat(Mat::Carved, STONE.map(|c| c * 0.92));
    let lip = if detail == 2 { h * 0.012 } else { 2.2 };
    g.at(v3(0.0, t.y1, 0.0), |g| g.prism(&ring, -lip, 0.0));
}

/// One side of a tier: buttress, wall, tall windows, band and pinnacle.
/// Stands at the middle of its wall, facing +z.
fn bay(g: &mut Geo, half: f32, h: f32, detail: u8, stone: [f32; 3], rng: &mut Rng) {
    let deep = half * 0.10;
    match detail {
        0 => {
            g.mat(Mat::Ashlar, stone);
            let bw = half * 0.17;
            let n = 3;
            let w = (half - bw) * 2.0 / n as f32;
            // Wall set back, pierced by tall blind lancets with dark behind.
            let rows = ((h / 40.0).round() as usize).max(1);
            let rh = (h - 6.0) / rows as f32;
            for r in 0..rows {
                let y = r as f32 * rh;
                let holes: Vec<Hole> = (0..n)
                    .map(|k| Hole {
                        x: (k as f32 - (n - 1) as f32 * 0.5) * w,
                        w: w * 0.52,
                        sill: y + rh * 0.16,
                        spring: y + rh * 0.66,
                        rise: 1.9,
                    })
                    .collect();
                g.mat(Mat::Ashlar, stone);
                g.at(v3(0.0, 0.0, -deep * 0.5), |g| g.wall(-half, half, y, y + rh, deep, &holes));
                for o in &holes {
                    g.mat(Mat::Wax, DARK);
                    g.quad(
                        v3(o.x - o.w * 0.5, o.sill, -deep * 0.9),
                        v3(o.x + o.w * 0.5, o.sill, -deep * 0.9),
                        v3(o.x + o.w * 0.5, o.top(), -deep * 0.9),
                        v3(o.x - o.w * 0.5, o.top(), -deep * 0.9),
                    );
                    g.mat(Mat::Carved, stone);
                    g.arch_trim(*o, 0.0, &trim_section(0.0, w * 0.07, deep * 0.35), 10);
                    let mw = o.w * 0.07;
                    g.boxy(v3(o.x - mw, o.sill, -deep * 0.8), v3(o.x + mw, o.spring + o.w * 0.35, -deep * 0.35));
                    g.boxy(v3(o.x - o.w * 0.5, o.sill + (o.spring - o.sill) * 0.55, -deep * 0.8), v3(o.x + o.w * 0.5, o.sill + (o.spring - o.sill) * 0.55 + mw * 1.6, -deep * 0.4));
                }
                // String course.
                g.mat(Mat::Carved, stone.map(|c| c * 0.95));
                g.boxy(v3(-half, y + rh - 1.0, -deep * 0.2), v3(half, y + rh, deep * 0.35));
            }
            g.mat(Mat::Ashlar, stone);
            g.boxy(v3(-half, rows as f32 * rh, -deep), v3(half, h, 0.0));
            // Corbel table under the shelf.
            g.mat(Mat::Carved, stone);
            for k in 0..9 {
                let x = -half + (k as f32 + 0.5) * half * 2.0 / 9.0;
                g.boxy(v3(x - 0.55, h - 4.6, 0.0), v3(x + 0.55, h - 2.2, deep * 0.5));
            }
            buttress(g, -half, bw, h, deep, stone);
            buttress(g, half, bw, h, deep, stone);
            // Parapet and gablet over the middle window.
            g.mat(Mat::Carved, stone);
            g.boxy(v3(-half, h, deep * 0.10), v3(half, h + 2.4, deep * 0.30));
            let gw = w * 0.62;
            g.at(v3(0.0, h, deep * 0.2), |g| {
                g.taper(&[v2(-gw, -0.8), v2(gw, -0.8), v2(gw, 0.8), v2(-gw, 0.8)], 0.0, gw * 1.9, 0.02, v2(0.0, 0.0))
            });
            if rng.chance(0.55) {
                // A figure or a turret on the shelf: something with a head.
                let x = if rng.chance(0.5) { -w } else { w };
                g.at(v3(x, h, deep * 0.25), |g| {
                    g.lathe(&[v2(2.2, 0.0), v2(1.9, 5.0), v2(1.3, 8.0), v2(0.7, 9.0), v2(1.0, 10.2), v2(0.0, 11.6)], 8)
                });
            }
        }
        1 => {
            g.mat(Mat::Ashlar, stone);
            g.boxy(v3(-half, 0.0, -deep * 2.0), v3(half, h, -deep));
            let bw = half * 0.17;
            let n = 3;
            let w = (half - bw) * 2.0 / n as f32;
            let rows = ((h / 90.0).round() as usize).clamp(1, 3);
            for r in 0..rows {
                let (y0, y1) = (h * (r as f32 + 0.10) / rows as f32, h * (r as f32 + 0.86) / rows as f32);
                for k in 0..n {
                    let x = (k as f32 - 1.0) * w;
                    g.mat(Mat::Wax, DARK);
                    let e = w * 0.24;
                    let z = -deep * 0.98;
                    g.quad(v3(x - e, y0, z), v3(x + e, y0, z), v3(x + e, y1 - e * 1.6, z), v3(x - e, y1 - e * 1.6, z));
                    g.tri(v3(x - e, y1 - e * 1.6, z), v3(x + e, y1 - e * 1.6, z), v3(x, y1, z));
                }
                for k in 0..=n {
                    let x = (k as f32 - 1.5) * w;
                    g.mat(Mat::Carved, stone);
                    g.boxy(v3(x - w * 0.13, y0 - 2.0, -deep), v3(x + w * 0.13, y1 + 2.0, -deep * 0.35));
                }
                g.boxy(v3(-half, y1 + h * 0.02, -deep), v3(half, y1 + h * 0.05, -deep * 0.1));
            }
            buttress(g, -half, bw, h, deep, stone);
            g.mat(Mat::Carved, stone);
            g.boxy(v3(-half, h, -deep * 0.2), v3(half, h + 3.0, 0.0));
        }
        _ => {
            g.mat(Mat::Ashlar, stone);
            g.quad(v3(-half, 0.0, -deep), v3(half, 0.0, -deep), v3(half, h, -deep), v3(-half, h, -deep));
            g.mat(Mat::Wax, DARK.map(|c| c * 1.6));
            let rows = ((h / 420.0).round() as usize).clamp(1, 4);
            for r in 0..rows {
                let (y0, y1) = (h * (r as f32 + 0.12) / rows as f32, h * (r as f32 + 0.84) / rows as f32);
                for k in 0..3 {
                    let x = (k as f32 - 1.0) * half * 0.55;
                    let e = half * 0.13;
                    let z = -deep * 0.96;
                    g.quad(v3(x - e, y0, z), v3(x + e, y0, z), v3(x + e, y1 - e * 2.0, z), v3(x - e, y1 - e * 2.0, z));
                    g.tri(v3(x - e, y1 - e * 2.0, z), v3(x + e, y1 - e * 2.0, z), v3(x, y1, z));
                }
            }
            g.mat(Mat::Carved, stone);
            let b = half * 0.16;
            g.boxy(v3(-half - b, 0.0, -deep), v3(-half + b, h * 0.93, deep * 0.9));
            g.boxy(v3(-half, h * 0.94, -deep), v3(half, h * 0.96, deep * 0.4));
        }
    }
}

fn buttress(g: &mut Geo, x: f32, w: f32, h: f32, d: f32, stone: [f32; 3]) {
    g.mat(Mat::Ashlar, stone.map(|c| c * 0.97));
    // Three stages, each stepping back, then a pinnacle.
    for (y0, y1, k) in [(0.0, 0.42, 1.0f32), (0.42, 0.74, 0.78), (0.74, 0.96, 0.58)] {
        let (ww, dd) = (w * (0.75 + 0.25 * k), d * 1.5 * k);
        g.boxy(v3(x - ww, h * y0, -d), v3(x + ww, h * y1, dd));
        let s = d * 0.5;
        g.quad(
            v3(x - ww, h * y1, dd),
            v3(x + ww, h * y1, dd),
            v3(x + ww, h * y1 + s, dd - s * 0.6),
            v3(x - ww, h * y1 + s, dd - s * 0.6),
        );
    }
    g.mat(Mat::Carved, stone);
    let p = w * 0.62;
    let sq = [v2(-p, -p), v2(p, -p), v2(p, p), v2(-p, p)];
    g.at(v3(x, h * 0.96, d * 0.3), |g| {
        g.prism(&sq, 0.0, h * 0.04 + p * 2.2);
        g.at(v3(0.0, h * 0.04 + p * 2.2, 0.0), |g| g.taper(&sq.map(|q| q * 1.15), 0.0, p * 6.5, 0.02, v2(0.0, 0.0)));
    });
}

/// The whole tower as distant scenery, centred on `at`.
pub fn build(g: &mut Geo, at: Vec3, first: f32, skip_front: bool) {
    g.at(at, |g| {
        for (i, t) in tiers(first).iter().enumerate() {
            tier(g, t, i, skip_front && i == 0);
        }
    });
}
