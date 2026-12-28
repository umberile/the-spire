//! From the harbour steps to the doors of the Exchange: everything out of
//! doors, and the fishmarket, which very nearly is.

use super::bell::{self, bell, net, stock};
use super::clerk;
use super::people::{hanger, onlooker};
use super::fittings::slates;
use super::town::*;
use crate::geo::*;
use crate::level::*;
use crate::places::figures::ball;
use crate::places::gothic::{shade, Tint};
use crate::places::lodging::fittings::{plate_at, stopped_clock};
use crate::places::props::{self, BRASS};
use crate::places::vestibule::part;
use crate::rng::Rng;
use crate::watch::VOICE;
use crate::words;
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The top of the quay, and where the steps go down from it.
pub const QUAY: f32 = -0.15;
pub const EDGE: f32 = 9.4;
/// Three buildings that can be gone into: the middle of the foot of each front.
pub const STORE: Vec3 = Vec3::new(-10.4, BED, 87.0);
pub const CUSTOM: Vec3 = Vec3::new(10.4, BED, 110.0);
pub const HALL: Vec3 = Vec3::new(0.0, BED, 132.0);
/// How far their floors are above the street, and how thick their walls are.
pub const UP: f32 = 0.35;
pub const HALL_UP: f32 = 0.85;
pub const WALL: f32 = 0.36;
/// Doorways, by where they are along the front of each.
pub const STORE_DOOR: Hole = Hole { x: 3.6, w: 1.5, sill: 0.0, spring: 2.5, rise: 0.0 };
pub const STORE_LOFT: Hole = Hole { x: -2.0, w: 1.8, sill: 4.4, spring: 6.7, rise: 0.0 };
pub const CUSTOM_DOOR: Hole = Hole { x: -9.2, w: 1.5, sill: 0.0, spring: 2.6, rise: 0.0 };
pub const HALL_DOOR: Hole = Hole { x: 0.0, w: 2.6, sill: 0.0, spring: 3.4, rise: 0.0 };

pub fn store_front() -> Iso {
    Iso::yaw(STORE, FRAC_PI_2)
}
pub fn custom_front() -> Iso {
    Iso::yaw(CUSTOM, -FRAC_PI_2)
}
pub fn hall_front() -> Iso {
    Iso::yaw(HALL, PI)
}

const STONE: Tint = [0.60, 0.60, 0.54];
/// The bell in the market hangs from here.
pub const MARKET: Vec3 = Vec3::new(15.0, BED + 6.05, 67.0);
/// And the frame by the harbour that has nothing in it.
pub const TIDE: Vec3 = Vec3::new(-5.7, QUAY + 2.62, 6.9);

/// Where the tide bell can be got at from the ground: on the quay, in the
/// porch behind it, in the street or in the market, and not on top of anything.
pub fn in_reach(p: Vec3) -> bool {
    let street = p.x.abs() < 12.4 && (3.3..133.0).contains(&p.z);
    let market = (8.0..22.4).contains(&p.x) && (56.8..77.2).contains(&p.z);
    let porch = p.x.abs() < 1.7 && (0.0..3.4).contains(&p.z) && p.y < 2.8;
    p.y < 3.0 && (street || market || porch)
}

/// One side of a double door, hinged at the origin.
pub fn leaf(w: f32, h: f32, paint: Tint, rows: usize) -> Mesh {
    let mut g = Geo::default();
    g.mat(Mat::Wood, paint);
    g.boxy(v3(0.004, 0.012, -0.030), v3(w - 0.004, h - 0.006, 0.030));
    for s in [-1.0f32, 1.0] {
        let z = |a: f32, b: f32| if s > 0.0 { (a, b) } else { (-b, -a) };
        let (z0, z1) = z(0.026, 0.050);
        for (x0, x1, y0, y1) in [(0.004, 0.13, 0.012, h - 0.006), (w - 0.13, w - 0.004, 0.012, h - 0.006)] {
            g.bevel(v3(x0, y0, z0), v3(x1, y1, z1), 0.006);
        }
        for k in 0..=rows {
            let y = 0.012 + (h - 0.018 - 0.16) * k as f32 / rows as f32;
            g.bevel(v3(0.13, y, z0), v3(w - 0.13, y + 0.16, z1), 0.006);
            if k < rows {
                let y1 = 0.012 + (h - 0.018 - 0.16) * (k + 1) as f32 / rows as f32;
                let (z0, z1) = z(0.024, 0.042);
                g.bevel(v3(0.18, y + 0.21, z0), v3(w - 0.18, y1 - 0.05, z1), 0.016);
            }
        }
    }
    g.mat(Mat::Iron, IRON);
    for y in [0.30, h - 0.42] {
        g.boxy(v3(0.0, y, -0.056), v3(w * 0.72, y + 0.07, 0.056));
    }
    g.mesh
}

/// A pair of leaves for a doorway standing at `at`, facing +z and opening that
/// way.
#[allow(clippy::too_many_arguments)]
pub fn pair(w: &mut World, area: usize, at: Iso, o: Hole, ids: [&'static str; 2], by: &'static str, paint: Tint, out: f32) {
    let m = leaf(o.w * 0.5, o.spring - o.sill, paint, 3);
    for (k, s) in [(0usize, -1.0f32), (1, 1.0)] {
        let q = if s < 0.0 { Quat::IDENTITY } else { Quat::from_rotation_y(PI) };
        let pose = Iso::new(at.point(v3(o.x + s * o.w * 0.5, o.sill, 0.0)), at.q * q);
        part(w, ids[k], area, pose, m.clone(), Motion::Turn { axis: Vec3::Y, angle: s * out * 1.62 }, Drive::Flag(by), 0.42, Noise::Wood);
    }
}

pub(super) fn sign(b: &mut AreaBuilder, name: &str, at: Iso, w: f32, h: f32, size: f32, text: &'static str) {
    b.solid(name, Support::Fixed, |g| g.place(at.p, at.q, |g| {
        g.mat(Mat::Wood, [0.70, 0.70, 0.62]);
        g.bevel(v3(-w * 0.5 - 0.05, -h * 0.5 - 0.05, -0.012), v3(w * 0.5 + 0.05, h * 0.5 + 0.05, 0.028), 0.008);
    }));
    b.a.signs.push(Sign { text, pose: at.then_z(0.0292), w, h, size, ink: [0.08, 0.12, 0.13], ..Default::default() });
}

trait Along {
    fn then_z(&self, z: f32) -> Iso;
}
impl Along for Iso {
    fn then_z(&self, z: f32) -> Iso {
        Iso::new(self.point(Vec3::Z * z), self.q)
    }
}

pub fn build(w: &mut World, b: &mut AreaBuilder) {
    bottom(b);
    harbour(w, b);
    houses(w, b);
    wreck(w, b);
    market(w, b);
    store(w, b);
    custom(w, b);
    exchange(w, b);
    super::edges::build(b);
    living(w, b);
}

fn bottom(b: &mut AreaBuilder) {
    b.ghost("sea bed", Support::Shell, |g| {
        let (nx, nz) = (76usize, 190usize);
        let x = |i: usize| { let u = i as f32 / nx as f32 * 2.0 - 1.0; 19.0 * u + 130.0 * u.powi(5) };
        let z = |j: usize| { let u = j as f32 / nz as f32; 3.44 + 155.56 * u + 130.0 * u.powi(8) };
        g.mat(Mat::Earth, [0.80, 0.78, 0.64]);
        g.sheet(nx, nz, |i, j| {
            let (x, z) = (x(i), z(nz - j));
            let e = 0.25;
            let n = v3(sand(x - e, z) - sand(x + e, z), 2.0 * e, sand(x, z - e) - sand(x, z + e)).normalize();
            (v3(x, sand(x, z), z), n, v2(x, z))
        });
    })
    .solid = true;
    b.solid("cobbles", Support::Shell, |g| {
        g.mat(Mat::Cobble, [0.60, 0.61, 0.55]);
        g.sheet(12, 78, |i, j| {
            let (x, z) = (-9.6 + 1.6 * i as f32, 131.0 - 1.5 * j as f32);
            (v3(x, street(x), z), v3(0.0032 * x, 1.0, 0.0).normalize(), v2(x, z))
        });
    });
    let sea = b.ghost("the sea", Support::Floats, |g| {
        g.mat(Mat::Glow, [1.0; 3]);
        g.sheet(44, 44, |i, j| {
            let (x, z) = ((i as f32 - 22.0) * 9.0, j as f32 * 9.0 - 110.0);
            (v3(x, SEA, z), Vec3::NEG_Y, v2(x, z))
        });
        for v in &mut g.mesh.verts {
            v.mat |= OVERHEAD;
        }
    });
    sea.shadowless = true;
    b.ghost("kelp", Support::Rests, |g| {
        let mut r = Rng::new(404);
        for k in 0..150 {
            // Along the walls, in the harbour, and thick past the last houses.
            let (x, z) = match k {
                0..=17 => (r.s() * 8.0, r.range(10.6, 14.0)),
                18..=69 => (if k % 2 == 0 { -1.0 } else { 1.0 } * r.range(8.2, 10.0), r.range(16.0, 126.0)),
                _ => (if k % 2 == 0 { -1.0 } else { 1.0 } * r.range(26.0, 48.0), r.range(6.0, 150.0)),
            };
            if (x.abs() < 2.6 && z < 16.0) || (x > 7.5 && (55.0..78.0).contains(&z)) || ((x + 10.4).abs() < 3.0 && (81.0..93.0).contains(&z)) || (x > 7.0 && (99.0..103.5).contains(&z)) {
                continue;
            }
            let h = if k < 70 { r.range(1.4, 4.2) } else { r.range(6.0, 15.0) };
            for q in 0..if k < 70 { 3 } else { 2 } {
                let (x, z) = (x + 0.32 * (q as f32 * 2.3 + k as f32).sin(), z + 0.32 * (q as f32 * 2.1 + k as f32).cos());
                let h = h * (1.0 - 0.22 * q as f32);
                g.at(v3(x, ground(x, z) - 0.25, z), |g| kelp(g, &mut r, h, k < 70));
            }
        }
    });
    b.ghost("shells", Support::Rests, |g| {
        let mut r = Rng::new(31);
        for _ in 0..260 {
            let (x, z) = (r.s() * 9.0, r.range(14.6, 128.0));
            let s = r.range(0.022, 0.060);
            let y = ground(x, z);
            g.place(v3(x, y - s * 0.1, z), Quat::from_rotation_y(r.f() * TAU) * Quat::from_rotation_x(r.s() * 0.5), |g| {
                if r.chance(0.16) {
                    // A starfish.
                    g.mat(Mat::Leather, shade([0.46, 0.20, 0.10], r.range(0.7, 1.2)));
                    let s = s * 1.7;
                    for k in 0..5 {
                        let a = TAU * k as f32 / 5.0;
                        let (d, e) = (v3(a.cos(), 0.0, a.sin()), v3(-a.sin(), 0.0, a.cos()));
                        g.tri(e * s * 0.32 + Vec3::Y * s * 0.05, d * s + Vec3::Y * s * 0.05, Vec3::Y * s * 0.28);
                        g.tri(d * s + Vec3::Y * s * 0.05, -e * s * 0.32 + Vec3::Y * s * 0.05, Vec3::Y * s * 0.28);
                    }
                } else {
                    g.mat(Mat::Marble, shade([0.74, 0.68, 0.58], r.range(0.7, 1.1)));
                    g.with(Affine3A::from_scale(v3(s, s * 0.42, s * 0.82)), |g| ball(g, 7));
                }
            });
        }
    });
}

fn harbour(w: &mut World, b: &mut AreaBuilder) {
    // The wall the door is in, with the tide marked on it.
    b.solid("sea wall", Support::Fixed, |g| {
        let z = crate::places::lodging::porch::FACE;
        g.mat(Mat::Carved, [0.60, 0.60, 0.53]);
        g.bevel(v3(-13.03, 7.32, z - 0.5), v3(13.03, 7.62, z + 0.30), 0.03);
        g.bevel(v3(-13.0, 5.60, z - 0.02), v3(13.0, 5.72, z + 0.07), 0.015);
        for x in [-12.6f32, -8.6, 8.9, 12.6] {
            g.bevel(v3(x - 0.4, QUAY - 0.05, z - 0.02), v3(x + 0.4, 5.60, z + 0.20), 0.03);
            g.bevel(v3(x - 0.5, QUAY - 0.05, z - 0.02), v3(x + 0.5, 0.55, z + 0.32), 0.04);
        }
        for k in 0..12 {
            let x = -11.0 + 2.0 * k as f32;
            g.bevel(v3(x - 0.62, 5.95, z - 0.02), v3(x + 0.62, 7.05, z + 0.05), 0.02);
        }
    });
    let z = crate::places::lodging::porch::FACE;
    // The same wall going on, to either side, until there is too much water to see it through.
    b.ghost("harbour wall", Support::Shell, |g| {
        for s in [-1.0f32, 1.0] {
            g.mat(Mat::Rubble, [0.36, 0.39, 0.36]);
            let (a, c) = ((s * 12.9).min(s * 149.0), (s * 12.9).max(s * 149.0));
            g.boxy(v3(a, BED - 1.0, z - 0.8), v3(c, 5.2, z - 0.25));
            g.mat(Mat::Carved, [0.50, 0.51, 0.45]);
            g.boxy(v3(a, 5.2, z - 0.95), v3(c, 5.45, z - 0.10));
        }
    })
    .solid = true;
    sign(b, "high water board", Iso::new(v3(0.0, 4.62, z + 0.02), Quat::IDENTITY), 3.4, 0.86, 0.20, "HIGH WATER\nevery day for nine hundred years");

    b.solid("quay", Support::Rests, |g| {
        // The front of it, with the steps cut back into the middle.
        g.mat(Mat::Ashlar, [0.50, 0.53, 0.48]);
        let t = QUAY - 0.16;
        g.boxy(v3(-13.0, BED - 0.6, 5.6), v3(-1.7, t, EDGE));
        g.boxy(v3(1.7, BED - 0.6, 5.6), v3(13.0, t, EDGE));
        g.boxy(v3(-1.7, BED - 0.6, 5.6), v3(1.7, t, EDGE - 0.02));
        g.mat(Mat::Carved, [0.58, 0.60, 0.54]);
        // Coping stones.
        let mut r = Rng::new(3);
        for (x0, x1) in [(-13.0f32, -1.7f32), (1.7, 13.0)] {
            let n = 7;
            for k in 0..n {
                let (a, c) = (x0 + (x1 - x0) * k as f32 / n as f32, x0 + (x1 - x0) * (k + 1) as f32 / n as f32);
                g.mat(Mat::Carved, shade([0.58, 0.60, 0.54], r.range(0.85, 1.08)));
                g.bevel(v3(a + 0.004, t, EDGE - 0.75), v3(c - 0.004, QUAY, EDGE + 0.09), 0.02);
            }
        }
        g.mat(Mat::Cobble, [0.56, 0.58, 0.52]);
        for (x0, x1, z0, z1) in [(-13.0f32, -1.76f32, 3.30f32, 4.44f32), (1.76, 13.0, 3.30, 4.44), (-13.0, 13.0, 4.44, 5.62), (-13.0, 13.0, 5.62, EDGE - 0.75), (-1.7, 1.7, EDGE - 0.75, EDGE)] {
            g.quad(v3(x0, QUAY - 0.012, z1), v3(x1, QUAY - 0.012, z1), v3(x1, QUAY - 0.012, z0), v3(x0, QUAY - 0.012, z0));
        }
        // Rings, and a ladder nobody can need.
        g.mat(Mat::Iron, IRON);
        for x in [-10.5f32, -7.2, 4.4, 10.6] {
            let ring: Vec<Vec3> = (0..18).map(|i| { let a = TAU * i as f32 / 18.0; v3(x + 0.13 * a.cos(), -1.25 + 0.13 * a.sin(), EDGE + 0.05) }).collect();
            g.sweep(&ngon(7, 0.018, 0.0), &ring, Vec3::Z, true, false);
            g.bar(v3(x, -1.12, EDGE - 0.05), v3(x, -1.12, EDGE + 0.09), 0.022, 0.022, 7);
        }
        for s in [-0.2f32, 0.2] {
            g.bar(v3(8.6 + s, BED - 0.3, EDGE + 0.14), v3(8.6 + s, QUAY + 0.05, EDGE + 0.14), 0.026, 0.026, 7);
        }
        for k in 0..11 {
            let y = BED + 0.1 + 0.29 * k as f32;
            g.bar(v3(8.4, y, EDGE + 0.14), v3(8.8, y, EDGE + 0.14), 0.016, 0.016, 6);
        }
    });
    b.ghost("quay weed", Support::Fixed, |g| {
        let mut r = Rng::new(8);
        for _ in 0..42 {
            let x = r.s() * 12.5;
            if x.abs() < 2.1 {
                continue;
            }
            let at = v3(x, QUAY - r.range(0.2, 1.4), EDGE);
            let n = 2 + r.int(4);
            weed(g, &mut r, at, n);
        }
        g.at(v3(0.0, BED, EDGE + 0.005), |g| {
            barnacles(g, &mut r, -12.8, -2.1, 2.6, 60, &|_, _| Some(0.0));
            barnacles(g, &mut r, 2.1, 12.8, 2.6, 60, &|_, _| Some(0.0));
        });
    });
    b.solid("harbour steps", Support::Rests, |g| {
        let n = 18;
        let rise = (QUAY - BED + 0.02) / n as f32;
        for k in 0..n {
            g.mat(Mat::Carved, shade([0.56, 0.58, 0.52], 0.92 + 0.05 * ((k * 7 % 5) as f32 - 2.0) * 0.6));
            let (y, z) = (QUAY - 0.012 - rise * k as f32, EDGE + 0.30 * k as f32);
            g.bevel(v3(-1.66, y - rise - 0.10, z - 0.04), v3(1.66, y - rise * 1.0 + 0.0, z + 0.30), 0.012);
        }
        g.mat(Mat::Ashlar, [0.50, 0.53, 0.48]);
        for s in [-1.0f32, 1.0] {
            // Cheeks, stepping down beside it.
            for k in 0..3 {
                let (z0, z1) = (EDGE + 1.85 * k as f32, EDGE + 1.85 * (k + 1) as f32);
                let y = QUAY - 0.012 - 1.08 * k as f32;
                g.boxy(v3((s * 1.66).min(s * 2.02), BED - 0.6, z0), v3((s * 1.66).max(s * 2.02), y, z1));
            }
        }
    });
    b.solid("bollards", Support::Rests, |g| {
        for x in [-9.6f32, -3.0, 3.0, 9.8] {
            g.at(v3(x, QUAY - 0.012, 8.35), bollard);
        }
        g.at(v3(-3.0, QUAY - 0.012, 8.35), |g| coil(g, 0.30, 8));
        g.at(v3(-8.1, QUAY - 0.012, 8.1), |g| coil(g, 0.42, 11));
    });
    // The frame, and nothing hanging in it.
    b.solid("tide bell frame", Support::Rests, |g| {
        let p = TIDE;
        g.mat(Mat::Wood, TIMBER);
        for s in [-1.0f32, 1.0] {
            let x = p.x + s * 0.92;
            g.bevel(v3(x - 0.09, QUAY - 0.03, p.z - 0.09), v3(x + 0.09, p.y + 0.42, p.z + 0.09), 0.015);
            for e in [-1.0f32, 1.0] {
                g.bar(v3(x, QUAY + 0.03, p.z + e * 0.80), v3(x, p.y - 0.55, p.z), 0.062, 0.055, 7);
            }
            g.bevel(v3(x - 0.13, QUAY - 0.02, p.z - 1.0), v3(x + 0.13, QUAY + 0.10, p.z + 1.0), 0.015);
        }
        g.bevel(v3(p.x - 1.25, p.y + 0.40, p.z - 0.10), v3(p.x + 1.25, p.y + 0.60, p.z + 0.10), 0.02);
        g.mat(Mat::Slate, [0.40, 0.44, 0.46]);
        for e in [-1.0f32, 1.0] {
            let q = [v3(p.x - 1.45, p.y + 1.10, p.z), v3(p.x + 1.45, p.y + 1.10, p.z), v3(p.x + 1.45, p.y + 0.62, p.z + e * 0.72), v3(p.x - 1.45, p.y + 0.62, p.z + e * 0.72)];
            if e > 0.0 { g.quad(q[3], q[2], q[1], q[0]) } else { g.quad(q[0], q[1], q[2], q[3]) }
            let d = Vec3::NEG_Y * 0.05;
            if e > 0.0 { g.quad(q[0] + d, q[1] + d, q[2] + d, q[3] + d) } else { g.quad(q[3] + d, q[2] + d, q[1] + d, q[0] + d) }
        }
        g.mat(Mat::Wood, shade(TIMBER, 0.9));
        for s in [-1.0f32, 1.0] {
            g.bevel(v3(p.x + s * 1.1 - 0.05, p.y + 0.58, p.z - 0.62), v3(p.x + s * 1.1 + 0.05, p.y + 0.66, p.z + 0.62), 0.01);
            g.bevel(v3(p.x + s * 1.1 - 0.05, p.y + 0.62, p.z - 0.05), v3(p.x + s * 1.1 + 0.05, p.y + 1.06, p.z + 0.05), 0.01);
        }
    });
    let mut g = Geo::default();
    stock(&mut g, 0.80, 0.16);
    g.mat(Mat::Iron, IRON);
    g.bar(v3(0.0, -0.02, 0.0), v3(0.0, -0.10, 0.0), 0.03, 0.03, 8);
    w.meshes.push(g.mesh);
    w.nodes.push(Node { name: "tide bell", area: 0, pose: Iso::new(TIDE, Quat::IDENTITY), axis: Vec3::X, mesh: w.meshes.len() - 1, every: 0.0, note: 392.0, ring: "bell-2", when: "tide-hung", ..Default::default() });
    let board = Iso::yaw(v3(TIDE.x + 0.92, QUAY + 1.32, TIDE.z), FRAC_PI_2).then_z(0.095);
    sign(b, "tide bell board", board, 0.34, 0.42, 0.040, "TIDE BELL\n\nremoved for\nits own\nsafety\n\nC.V.");
    b.interact(Interact::new("tide-ring", "Ring the bell", Verb::Ring { node: 0, note: 392.0 }, TIDE - Vec3::Y * 0.65, 0.42, 2.6).after("tide-hung").until("bell-2"));

    office(w, b);
}

/// Where the clerk sits, and which way.
pub const CLERK: Vec3 = Vec3::new(5.35, QUAY, 5.75);

fn office(w: &mut World, b: &mut AreaBuilder) {
    let (x0, x1, z0, z1, top) = (4.1f32, 7.7f32, 4.0f32, 7.5f32, QUAY + 2.65);
    let y = QUAY - 0.012;
    let paint = [0.17, 0.26, 0.25];
    b.solid("tide office", Support::Rests, |g| {
        let mut r = Rng::new(55);
        // Boards on three sides, a floor and a roof.
        let plank = |g: &mut Geo, r: &mut Rng, a: Vec3, along: Vec3, len: f32, up: f32, face: Vec3| {
            let n = (up / 0.19).round() as usize;
            for k in 0..n {
                let (h0, h1) = (up * k as f32 / n as f32, up * (k + 1) as f32 / n as f32 + 0.012);
                g.mat(Mat::Wood, shade(paint, r.range(0.8, 1.15)));
                let q = [a + Vec3::Y * h0 + face * 0.030, a + along * len + Vec3::Y * h0 + face * 0.030, a + along * len + Vec3::Y * h1 + face * 0.006, a + Vec3::Y * h1 + face * 0.006];
                if along.cross(Vec3::Y).dot(face) > 0.0 { g.quad(q[0], q[1], q[2], q[3]) } else { g.quad(q[1], q[0], q[3], q[2]) }
            }
        };
        g.mat(Mat::Wood, shade(paint, 0.9));
        g.boxy(v3(x0, y, z0 - 0.06), v3(x1, top, z0));
        g.boxy(v3(x0, y, z1), v3(x1, top, z1 + 0.06));
        g.boxy(v3(x1, y, z0 - 0.06), v3(x1 + 0.06, top, z1 + 0.06));
        plank(g, &mut r, v3(x0, y, z1 + 0.06), Vec3::X, x1 - x0, 2.65, Vec3::Z);
        plank(g, &mut r, v3(x0, y, z0 - 0.06), Vec3::X, x1 - x0, 2.65, Vec3::NEG_Z);
        plank(g, &mut r, v3(x1 + 0.06, y, z0 - 0.06), Vec3::Z, z1 - z0 + 0.12, 2.65, Vec3::X);
        g.mat(Mat::Wood, [0.40, 0.35, 0.28]);
        for k in 0..18 {
            let a = z0 + (z1 - z0) * k as f32 / 18.0;
            g.mat(Mat::Wood, shade([0.44, 0.38, 0.30], r.range(0.8, 1.1)));
            g.quad(v3(x0 - 0.08, y + 0.045, a + 0.194), v3(x1, y + 0.045, a + 0.194), v3(x1, y + 0.045, a), v3(x0 - 0.08, y + 0.045, a));
        }
        g.boxy(v3(x0 - 0.08, y, z0), v3(x0 - 0.04, y + 0.038, z1));
        // Corner posts, a beam over the counter, a tarred roof.
        g.mat(Mat::Wood, shade(paint, 0.7));
        for z in [z0 + 0.02, z1 - 0.02] {
            g.bevel(v3(x0 - 0.10, y, z - 0.09), v3(x0 + 0.06, top, z + 0.09), 0.012);
        }
        g.bevel(v3(x0 - 0.10, top - 0.26, z0 - 0.07), v3(x0 + 0.06, top, z1 + 0.07), 0.012);
        g.mat(Mat::Wood, [0.10, 0.11, 0.11]);
        g.boxy(v3(x0 - 0.02, top, z0 - 0.08), v3(x1 + 0.08, top + 0.05, z1 + 0.08));
        g.mat(Mat::Slate, [0.32, 0.36, 0.38]);
        let ridge = v3(0.0, top + 0.95, (z0 + z1) * 0.5);
        for (s, z) in [(-1.0f32, z0 - 0.32), (1.0, z1 + 0.32)] {
            let q = [v3(x0 - 0.55, top - 0.02, z), v3(x1 + 0.2, top - 0.02, z), v3(x1 + 0.2, ridge.y, ridge.z), v3(x0 - 0.55, ridge.y, ridge.z)];
            if s > 0.0 { g.quad(q[0], q[1], q[2], q[3]) } else { g.quad(q[1], q[0], q[3], q[2]) }
            let d = Vec3::NEG_Y * 0.05;
            if s > 0.0 { g.quad(q[1] + d, q[0] + d, q[3] + d, q[2] + d) } else { g.quad(q[0] + d, q[1] + d, q[2] + d, q[3] + d) }
        }
        g.mat(Mat::Wood, shade(paint, 1.1));
        for x in [x0 - 0.012, x1 + 0.05] {
            let q = [v3(x, top + 0.04, z0 - 0.08), v3(x, top + 0.04, z1 + 0.08), v3(x, ridge.y - 0.04, ridge.z)];
            g.tri(q[0], q[1], q[2]);
            g.tri(q[1], q[0], q[2]);
        }
        // A stovepipe, and the stove.
        g.mat(Mat::Iron, IRON);
        g.at(v3(x1 - 0.42, y + 0.045, z0 + 0.45), |g| {
            g.lathe(&[v2(0.0, 0.0), v2(0.25, 0.0), v2(0.25, 0.05), v2(0.20, 0.10), v2(0.23, 0.35), v2(0.20, 0.62), v2(0.27, 0.66), v2(0.27, 0.70), v2(0.0, 0.71)], 18);
            g.bar(v3(0.08, 0.70, -0.08), v3(0.08, 4.0, -0.08), 0.055, 0.055, 12);
            g.at(v3(0.08, 4.0, -0.08), |g| g.lathe(&[v2(0.055, 0.0), v2(0.13, 0.06), v2(0.0, 0.17)], 12));
            // A kettle on it, turned so that its spout shows from the counter.
            g.mat(Mat::Gilt, [0.40, 0.22, 0.12]);
            g.place(v3(-0.08, 0.705, 0.06), Quat::from_rotation_y(FRAC_PI_2), |g| {
                g.lathe(&[v2(0.0, 0.0), v2(0.105, 0.0), v2(0.115, 0.04), v2(0.095, 0.11), v2(0.045, 0.145), v2(0.012, 0.15), v2(0.018, 0.175), v2(0.0, 0.18)], 18);
                g.bar(v3(-0.09, 0.05, 0.0), v3(-0.19, 0.125, 0.0), 0.018, 0.010, 8);
                let h: Vec<Vec3> = (0..=8).map(|i| { let a = PI * i as f32 / 8.0; v3(0.085 * a.cos(), 0.11 + 0.11 * a.sin(), 0.0) }).collect();
                g.sweep(&ngon(6, 0.007, 0.0), &h, Vec3::Z, false, true);
            });
        });
    });
    let counter = v3(x0 + 0.27, y + 0.045, 0.0);
    b.solid("counter", Support::Rests, |g| {
        g.mat(Mat::Panel, [0.34, 0.24, 0.15]);
        g.bevel(v3(counter.x - 0.02, counter.y + 0.95, z0 + 0.95), v3(counter.x + 0.66, counter.y + 1.0, z1 - 0.10), 0.012);
        g.boxy(v3(counter.x + 0.04, counter.y, z0 + 1.0), v3(counter.x + 0.10, counter.y + 0.95, z1 - 0.12));
        for k in 0..5 {
            let z = z0 + 1.06 + 0.46 * k as f32;
            g.bevel(v3(counter.x + 0.015, counter.y + 0.10, z), v3(counter.x + 0.05, counter.y + 0.86, z + 0.38), 0.012);
        }
        // Her stool.
        g.at(v3(CLERK.x + 0.05, counter.y, CLERK.z), |g| {
            g.mat(Mat::Wood, [0.38, 0.29, 0.19]);
            g.lathe(&[v2(0.0, 0.615), v2(0.19, 0.615), v2(0.19, 0.655), v2(0.0, 0.66)], 18);
            for k in 0..4 {
                let a = TAU * k as f32 / 4.0 + 0.78;
                g.bar(v3(0.22 * a.cos(), 0.0, 0.22 * a.sin()), v3(0.13 * a.cos(), 0.62, 0.13 * a.sin()), 0.018, 0.016, 7);
            }
            for k in 0..4 {
                let (a, c) = (TAU * k as f32 / 4.0 + 0.78, TAU * (k + 1) as f32 / 4.0 + 0.78);
                g.bar(v3(0.195 * a.cos(), 0.12, 0.195 * a.sin()), v3(0.195 * c.cos(), 0.12, 0.195 * c.sin()), 0.012, 0.012, 6);
            }
        });
    });
    let top_y = counter.y + 1.0;
    // Forty years of tide tables, along the back wall.
    b.solid("tide books", Support::Fixed, |g| {
        let mut r = Rng::new(140);
        for y in [1.05f32, 1.52, 1.98] {
            g.mat(Mat::Wood, [0.42, 0.34, 0.24]);
            g.bevel(v3(x1 - 0.27, counter.y + y - 0.03, z0 + 0.95), v3(x1, counter.y + y, z1 - 0.05), 0.004);
            let mut z = z0 + 1.0;
            while z < z1 - 0.14 {
                let (t, h) = (r.range(0.028, 0.055), r.range(0.24, 0.33));
                g.mat(Mat::Leather, shade([[0.16, 0.07, 0.05], [0.08, 0.13, 0.12], [0.20, 0.16, 0.09]][r.int(3)], r.range(0.8, 1.3)));
                g.bevel(v3(x1 - 0.22, counter.y + y + 0.001, z), v3(x1 - 0.01, counter.y + y + h, z + t), 0.004);
                z += t + 0.002;
            }
        }
        // The gauge: a brass column, standing at nothing.
        g.mat(Mat::Panel, [0.30, 0.20, 0.12]);
        g.bevel(v3(6.30, counter.y + 0.85, z1 - 0.045), v3(6.62, counter.y + 2.25, z1 - 0.001), 0.01);
        g.mat(Mat::Gilt, BRASS);
        g.bar(v3(6.40, counter.y + 0.95, z1 - 0.065), v3(6.40, counter.y + 2.15, z1 - 0.065), 0.018, 0.018, 10);
        for k in 0..13 {
            g.boxy(v3(6.44, counter.y + 0.97 + 0.095 * k as f32, z1 - 0.052), v3(6.44 + if k % 3 == 0 { 0.13 } else { 0.07 }, counter.y + 0.976 + 0.095 * k as f32, z1 - 0.044));
        }
    });
    let (m0, m1) = (clerk::body(), clerk::head());
    w.meshes.extend([m0, m1]);
    let n = w.meshes.len();
    // Half a million triangles of wool and oilskin, for whoever is at the
    // counter. Nobody else can tell.
    // Her face is what people walk towards, so it is let go of last.
    w.plain(n - 2, 0.0095, 12.0);
    w.plain(n - 1, 0.0050, 14.0);
    for m in [n - 2, n - 1] {
        w.plain(m, 0.030, 30.0);
    }
    w.people.push(Person { area: 0, pose: Iso::yaw(CLERK + Vec3::Y * 0.033, -FRAC_PI_2), body: n - 2, head: n - 1, neck: clerk::NECK, near: 6.0 });
    b.rough("clerk", Support::Rests, |g| g.at(v3(CLERK.x, counter.y, CLERK.z), |g| g.cylinder(Vec3::ZERO, 0.24, 1.5, 8)));
    // The slate she talks with.
    let slate = Iso::new(v3(counter.x + 0.13, top_y + 0.175, 6.62), Quat::from_rotation_y(-FRAC_PI_2) * Quat::from_rotation_x(-0.20));
    b.solid("her slate", Support::Rests, |g| {
        g.place(slate.p, slate.q, |g| {
            g.mat(Mat::Wood, [0.50, 0.38, 0.24]);
            for (a, c, d, e) in [(-0.33, 0.33, -0.18, -0.152), (-0.33, 0.33, 0.152, 0.18), (-0.33, -0.302, -0.152, 0.152), (0.302, 0.33, -0.152, 0.152)] {
                g.bevel(v3(a, d, -0.012), v3(c, e, 0.010), 0.004);
            }
            g.mat(Mat::Slate, [0.20, 0.22, 0.23]);
            g.boxy(v3(-0.305, -0.155, -0.006), v3(0.305, 0.155, 0.002));
        });
        g.mat(Mat::Wood, [0.40, 0.30, 0.19]);
        g.bevel(v3(slate.p.x + 0.02, top_y - 0.001, slate.p.z - 0.12), v3(slate.p.x + 0.16, top_y + 0.06, slate.p.z + 0.12), 0.01);
    });
    // What she has to say goes by which bells have been heard, in whatever order
    // that was, and the first line here that is so is the only one. Each has a
    // flag for the slate, and one for herself, who has to be spoken to first.
    let (one, two, three) = (When::Flag("bell-1"), When::Flag("bell-2"), When::Flag("bell-3"));
    let she_says: [(&str, &str, Vec<When>, &str, &str, &[&str]); 11] = [
        ("slate:voice", "clerk:voice", vec![When::Flag(VOICE)], "HIGH WATER\n(I heard that)", "clerk-4", words::CLERK_FIVE),
        ("slate:open", "clerk:open", vec![When::Flag("vault-open")], "Read it ALL.\nHe writes small.", "clerk-3", words::CLERK_FOUR),
        ("slate:hung", "clerk:hung", vec![When::Flag("tide-hung"), When::Not("bell-2")], "THERE she is.\nGo on. Ring it.", "clerk-hung", words::CLERK_HUNG),
        ("slate:three", "clerk:three", vec![one, two, three], "THREE.\nGo and see what\nhe signed.", "clerk-3", words::CLERK_FOUR),
        ("slate:12", "clerk:12", vec![one, two], TWO, "clerk-2", words::CLERK_THREE),
        ("slate:13", "clerk:13", vec![one, three], TWO, "clerk-2-ours", words::CLERK_OURS_LEFT),
        ("slate:23", "clerk:23", vec![two, three], TWO, "clerk-2-market", words::CLERK_MARKET_LEFT),
        ("slate:1", "clerk:1", vec![one], ONE, "clerk-1", words::CLERK_TWO),
        ("slate:2", "clerk:2", vec![two], ONE, "clerk-1-ours", words::CLERK_OURS_FIRST),
        ("slate:3", "clerk:3", vec![three], ONE, "clerk-1-custom", words::CLERK_CUSTOM_FIRST),
        ("slate:none", "clerk:none", vec![When::Flag("met-clerk")], "3 bells.\nNet on the 1st.\nIt drips.", "clerk-0", words::CLERK_ONE),
    ];
    const ONE: &str = "I felt that in\nthe counter.\nThat's ONE.";
    const TWO: &str = "TWO. My cup\nwalked off the\nshelf.";
    let her = CLERK + v3(-0.02, 1.52, 0.0);
    let mut chalk = |text, when| b.a.signs.push(Sign { text, pose: slate.then_z(0.0032), w: 0.56, h: 0.27, size: 0.058, ink: [4.2, 4.2, 4.0], when, ..Default::default() });
    // Once everybody can be heard she does not wait for a good morning.
    w.rules.push(Rule { flag: "met-clerk", when: vec![When::Flag(VOICE)], text: "", keeps: true });
    let mut earlier = vec![];
    for (slate, says, so, text, ..) in &she_says {
        let so: Vec<When> = so.iter().chain(&earlier).copied().collect();
        w.rules.push(Rule { flag: says, when: so.iter().copied().chain([When::Flag("met-clerk")]).collect(), text: "", keeps: false });
        w.rules.push(Rule { flag: slate, when: so, text: "", keeps: false });
        earlier.push(When::Not(slate));
        chalk(text, *slate);
    }
    w.rules.push(Rule { flag: "slate:new", when: earlier, text: "", keeps: false });
    chalk("TIDES\nenquire within", "slate:new");
    b.interact(Interact::new("clerk-hello", "Say good morning", Verb::Set("met-clerk"), her, 0.34, 3.2).until("met-clerk"));
    for (_, says, _, _, id, lines) in she_says {
        b.interact(Interact::new(id, "Ask the clerk", Verb::Listen(lines), her, 0.34, 3.2).after(says));
    }
    w.rules.push(Rule { flag: "clerk-waves", when: vec![When::Flag("met-clerk"), When::Not(VOICE)], text: "Your mouth moves and nothing comes of it. The clerk nods as if you had said something sensible, and reaches for a slate.", keeps: true });
    // Her book, on the counter, turned round for whoever is asking.
    let book = v3(counter.x + 0.30, top_y, 7.08);
    b.solid("tide book", Support::Rests, |g| g.place(book, Quat::from_rotation_y(-FRAC_PI_2 - 0.12), |g| props::open_book(g, 0.40, [0.08, 0.13, 0.12], 14)));
    b.interact(Interact::new("tide-book", "Read the tide book", Verb::Read("tide-book"), book + Vec3::Y * 0.04, 0.20, 2.3));
    let lamp = v3(4.34, counter.y + 2.02, 6.35);
    b.solid("office lamp", Support::Hangs, |g| {
        g.mat(Mat::Gilt, BRASS);
        hanger(g, v3(lamp.x, top, lamp.z), v3(lamp.x, lamp.y + 0.24, lamp.z));
        g.at(lamp, |g| {
            g.lathe(&[v2(0.0, -0.10), v2(0.034, -0.10), v2(0.046, -0.06), v2(0.034, -0.015), v2(0.020, -0.005), v2(0.0, -0.005)], 14);
            g.lathe(&[v2(0.062, 0.20), v2(0.030, 0.24), v2(0.0, 0.245)], 14);
            g.lathe(&[v2(0.0, 0.205), v2(0.062, 0.20)], 14);
            for s in [-1.0f32, 1.0] {
                g.bar(v3(s * 0.044, -0.06, 0.0), v3(s * 0.058, 0.205, 0.0), 0.0035, 0.0035, 5);
            }
        });
    }).shadowless = true;
    w.wicks.push(WickDef { part: None, id: "office-lamp".into(), area: 0, pos: lamp, body: None, fuel: Fuel::Lamp, lit: true, shadow: true, mesh: None });
    b.a.zones.push(Zone { name: "tide office", center: v3((x0 + x1) * 0.5, y + 1.3, (z0 + z1) * 0.5), half: v3((x1 - x0) * 0.5, 1.35, (z1 - z0) * 0.5), yaw: 0.0, sky: 0.30, echo: 0.05, fill: v3(0.075, 0.062, 0.045), soft: 0.6, hush: 0.0 });
    // What anybody coming in by sea was given to read.
    let post = v3(2.55, QUAY - 0.012, 7.55);
    b.solid("harbour notice post", Support::Rests, |g| {
        g.mat(Mat::Wood, TIMBER);
        g.bevel(post + v3(-0.05, -0.005, -0.05), post + v3(0.05, 1.75, 0.05), 0.01);
    });
    let at = Iso::yaw(post + Vec3::Y * 1.38, PI + 0.25).then_z(0.068);
    sign(b, "harbour notice", at, 0.62, 0.52, 0.050, "TO ALL MASTERS\n\nThe harbour is\nclosed. It has\nbeen moved.\n\nLook up.");
    b.interact(Interact::new("harbour-notice", "Read the small print", Verb::Read("harbour-notice"), at.p, 0.36, 2.4));
}

fn houses(w: &mut World, b: &mut AreaBuilder) {
    let mut r = Rng::new(1212);
    let mut wake = vec![];
    // Which stretches of each side are something else.
    let taken = |s: f32| -> &'static [(f32, f32)] { if s > 0.0 { &[(56.6, 77.4), (97.6, 122.4)] } else { &[(79.6, 94.4)] } };
    for s in [-1.0f32, 1.0] {
        let mut z = 15.0;
        let mut k = 0;
        let ends: Vec<f32> = [15.0].into_iter().chain(taken(s).iter().map(|t| t.1)).collect();
        while z < 127.0 {
            if let Some(t) = taken(s).iter().find(|t| z >= t.0 - 0.1 && z < t.1) {
                z = t.1;
                continue;
            }
            let stop = taken(s).iter().map(|t| t.0).filter(|t| *t > z).fold(if s > 0.0 { 129.5f32 } else { 130.0 }, f32::min);
            let mut wide = r.range(5.4, 8.2).min(stop - z);
            if stop - z - wide < 4.6 {
                wide = stop - z;
            }
            if wide > 9.0 {
                wide *= 0.5;
            }
            let back = if s < 0.0 { r.range(11.2, 12.6) } else { r.range(10.4, 11.8) };
            let q = Quat::from_rotation_y(-s * FRAC_PI_2);
            let to = Iso::new(v3(s * back, BED, z + wide * 0.5), q);
            let mut h = House::any(&mut r, wide - 0.06);
            h.home = 4;
            b.solid(&format!("house {}{k}", if s < 0.0 { "west " } else { "east " }), Support::Rests, |g| g.place(to.p, to.q, |g| {
                house(g, &mut r, &h, &to, &mut wake);
                // At the ends of a row there is a whole side to look at.
                let mut own = Rng::new(900 + k as u64 + (s > 0.0) as u64 * 50);
                if ends.iter().any(|e| (e - z).abs() < 0.01) {
                    blind_side(g, &mut own, &h, -s);
                }
                if (stop - z - wide).abs() < 0.01 {
                    blind_side(g, &mut own, &h, s);
                }
            }));
            z += wide;
            k += 1;
        }
        // Streets behind, for the skyline.
        let far = b.ghost(if s < 0.0 { "west roofs" } else { "east roofs" }, Support::Rests, |g| {
            let mut z = 4.0;
            while z < 170.0 {
                let wide = r.range(7.0, 13.0);
                let (h, x) = (r.range(9.0, 19.0), r.range(25.0, 31.0));
                // Clear of the net loft, and of the wall behind the market.
                let by = |z0: f32, z1: f32| z < z1 && z + wide > z0;
                let x = s * x.max(if by(0.0, 16.0) { 26.2 } else if s > 0.0 && by(56.0, 78.5) { 27.3 } else { 0.0 });
                g.mat(Mat::Rubble, shade([0.40, 0.40, 0.37], r.range(0.7, 1.1)));
                let (a, c, t) = (wide * 0.5 - 0.2, 5.0f32, h + r.range(2.5, 5.0));
                g.at(v3(x, BED - 1.0, z + wide * 0.5), |g| {
                    g.boxy(v3(-c, 0.0, -a), v3(c, h, a));
                    let floors = ((h - 2.0) / 2.9) as usize;
                    for f in 0..floors {
                        let y = 2.6 + 2.9 * f as f32;
                        for (e, half) in [(0usize, a), (1, a), (2, c), (3, c)] {
                            let n = (half * 2.0 / 2.0) as usize;
                            for k in 0..n {
                                let u = -half + (k as f32 + 0.5) * half * 2.0 / n as f32;
                                let q = Quat::from_rotation_y([FRAC_PI_2, -FRAC_PI_2, 0.0, PI][e]);
                                let off = if e < 2 { c } else { a };
                                g.place(q * v3(u, y, off), q, |g| {
                                    g.mat(Mat::Carved, [0.44, 0.45, 0.41]);
                                    g.boxy(v3(-0.62, -0.12, -0.02), v3(0.62, 0.0, 0.10));
                                    g.boxy(v3(-0.62, 1.6, -0.02), v3(0.62, 1.76, 0.07));
                                    g.mat(Mat::Marble, [0.045, 0.060, 0.064]);
                                    g.boxy(v3(-0.48, 0.0, -0.02), v3(0.48, 1.6, 0.015));
                                });
                            }
                        }
                    }
                    for e in [-1.0f32, 1.0] {
                        let q = [v3(e * c, h, -a), v3(e * c, h, a), v3(e * c, t, 0.0)];
                        if e < 0.0 { g.tri(q[0], q[1], q[2]) } else { g.tri(q[1], q[0], q[2]) }
                    }
                    g.mat(Mat::Slate, [0.34, 0.38, 0.40]);
                    g.quad(v3(-c, h, a), v3(c, h, a), v3(c, t, 0.0), v3(-c, t, 0.0));
                    g.quad(v3(c, h, -a), v3(-c, h, -a), v3(-c, t, 0.0), v3(c, t, 0.0));
                    g.mat(Mat::Rubble, [0.34, 0.33, 0.30]);
                    g.boxy(v3(-0.5, h, -0.4), v3(0.5, t + 1.6, 0.4));
                });
                z += wide;
            }
        });
        far.shadowless = true;
    }
    // Shutters: some will open. The rest have learned better.
    let mut n = 0;
    let paints: Vec<Mesh> = (0..4).map(|k| onlooker(0.6 + 1.3 * k as f32)).collect();
    let mut leaves: Vec<(Tint, u32, usize)> = vec![];
    wake.sort_by(|a, b| a.at.p.y.total_cmp(&b.at.p.y));
    for (i, k) in wake.iter().enumerate() {
        let moves = i < 26;
        let mesh = shutter(k.w * 0.5, k.h, k.paint);
        for s in [-1.0f32, 1.0] {
            let local = if s < 0.0 { Iso::new(v3(-k.w * 0.5, 0.0, 0.004), Quat::IDENTITY) } else { Iso::new(v3(k.w * 0.5, 0.0, 0.066), Quat::from_rotation_y(PI)) };
            let pose = local.then(&k.at);
            if moves {
                let key = (k.paint, (k.w * 1000.0) as u32 * 10000 + (k.h * 1000.0) as u32);
                let m = leaves.iter().find(|l| l.0 == key.0 && l.1 == key.1).map(|l| l.2).unwrap_or_else(|| {
                    w.meshes.push(mesh.clone());
                    leaves.push((key.0, key.1, w.meshes.len() - 1));
                    w.meshes.len() - 1
                });
                const WAKE: [&str; 6] = ["wake-0", "wake-1", "wake-2", "wake-3", "wake-4", "wake-5"];
                w.parts.push(Part { on: None, id: "shutter", area: 0, pose, mesh: m, hull: None, solid: true, motion: Motion::Turn { axis: Vec3::Y, angle: s * 2.75 }, by: Drive::Flag(WAKE[i * 5 % 6]), speed: 0.55, noise: Noise::Wood, plumb: false, flies: false });
            } else {
                b.solid(&format!("shutter {i} {s}"), Support::Fixed, |g| g.place(pose.p, pose.q, |g| g.add(&mesh)));
            }
        }
        if moves && i % 3 != 2 {
            n += 1;
            let at = k.at.point(v3(0.06 * ((i % 5) as f32 - 2.0), -0.22, -0.55));
            b.ghost(&format!("onlooker {i}"), Support::Fixed, |g| g.place(at, k.at.q, |g| g.add_dyed(&paints[n % 4])));
        }
    }
    for (k, f) in ["wake-0", "wake-1", "wake-2", "wake-3", "wake-4", "wake-5"].into_iter().enumerate() {
        w.rules.push(Rule { flag: f, when: vec![When::Since(VOICE, 5.0 + 3.1 * k as f32)], text: "", keeps: true });
    }
    b.solid("street lamps", Support::Rests, |g| {
        for (x, z) in lamps() {
            g.at(v3(x, ground(x, z), z), |g| { lamp_post(g); });
        }
    });
    for (x, z) in lamps() {
        b.a.lights.push(Light { pos: v3(x, ground(x, z) + 4.12, z), color: v3(1.0, 0.68, 0.32) * 1.25, radius: 9.0, shadow: false, flicker: 0.0 });
    }
}

fn lamps() -> Vec<(f32, f32)> {
    (0..9).map(|k| (if k % 2 == 0 { -7.4 } else { 7.4 }, 18.5 + 12.4 * k as f32)).collect()
}

/// A lantern with a cage round it, and the chain it is on: from `hook`, down to
/// where its light is.
fn lantern(g: &mut Geo, hook: Vec3, at: Vec3) {
    hanger(g, hook, at + Vec3::Y * 0.33);
    g.at(at, |g| {
        g.mat(Mat::Iron, IRON);
        g.lathe(&[v2(0.0, -0.25), v2(0.06, -0.25), v2(0.15, -0.21), v2(0.15, -0.17), v2(0.0, -0.17)], 14);
        g.lathe(&[v2(0.0, 0.18), v2(0.17, 0.18), v2(0.16, 0.21), v2(0.06, 0.29), v2(0.05, 0.33), v2(0.0, 0.34)], 14);
        for k in 0..6 {
            let q = Vec2::from_angle(TAU * k as f32 / 6.0) * 0.138;
            g.bar(v3(q.x, -0.18, q.y), v3(q.x, 0.19, q.y), 0.008, 0.008, 5);
        }
        g.mat(Mat::Glow, [0.150, 0.098, 0.040]);
        g.with(Affine3A::from_scale(v3(0.105, 0.155, 0.105)), |g| ball(g, 12));
    });
}

fn wreck(w: &mut World, b: &mut AreaBuilder) {
    let lies = Iso::new(v3(-1.7, BED - 0.55, 38.5), Quat::from_rotation_y(1.36) * Quat::from_rotation_x(0.40));
    b.solid("ship in the street", Support::Rests, |g| g.place(lies.p, lies.q, ship));
    b.ghost("ship's weed", Support::Rests, |g| g.place(lies.p, lies.q, |g| fouling(g, 0.40)));
    // The master's lamps, bow and stern. She lies over, and they hang straight.
    let ends = [1.0f32, -1.0].map(|e| {
        let (post, out) = (lies.point(v3(e * 11.10, 4.95, 0.0)), lies.dir(Vec3::X * e).with_y(0.0).normalize());
        (post, post + Vec3::Y * 0.62 + out * 0.62)
    });
    b.solid("ship's lamps", Support::Hangs, |g| {
        for (post, hook) in ends {
            g.mat(Mat::Iron, IRON);
            let bend = post.with_y(hook.y - 0.04) + (hook - post).with_y(0.0) * 0.25;
            g.sweep(&ngon(7, 0.024, 0.0), &[post - Vec3::Y * 0.10, post.lerp(bend, 0.7), bend, hook], Vec3::X, false, true);
            lantern(g, hook, hook - Vec3::Y * 0.62);
        }
    }).shadowless = true;
    for (_, hook) in ends {
        b.a.lights.push(Light { pos: hook - Vec3::Y * 0.62, color: v3(1.0, 0.68, 0.32) * 1.25, radius: 9.0, shadow: false, flicker: 0.0 });
    }
    // Props under her: somebody meant to do something about it.
    b.solid("ship's shores", Support::Rests, |g| {
        g.mat(Mat::Wood, TIMBER);
        // Each to where her side is at that height, and a little way into the planks.
        for (z, x) in [(33.5f32, -2.24f32), (37.5, -3.42), (42.0, -4.23)] {
            let foot = x - 2.7;
            g.bar(v3(foot, ground(foot, z) - 0.1, z), v3(x, BED + 2.0, z), 0.10, 0.09, 8);
        }
    });
    b.solid("boats", Support::Rests, |g| {
        for (x, z, a, t, l, c) in [(5.2f32, 18.6f32, 0.5f32, 0.42f32, 4.6f32, [0.36f32, 0.42, 0.40]), (-6.0, 60.0, 2.0, -0.38, 5.0, [0.44, 0.34, 0.24]), (4.6, 82.0, 1.3, 0.30, 4.2, [0.30, 0.38, 0.44])] {
            g.place(v3(x, ground(x, z) - 0.16, z), Quat::from_rotation_y(a) * Quat::from_rotation_x(t), |g| boat(g, l, c));
        }
    });
    b.solid("anchors", Support::Rests, |g| {
        for (x, z, a, h) in [(7.7f32, 34.0f32, 0.9f32, 2.1f32), (-6.4, 104.0, 0.3, 2.6)] {
            g.place(v3(x, ground(x, z) - 0.20, z), Quat::from_rotation_y(a) * Quat::from_rotation_x(0.24) * Quat::from_rotation_z(0.12), |g| anchor(g, h));
        }
    });
    b.solid("goods", Support::Rests, |g| {
        let box_ = props::crate_box(0.9);
        let mut r = Rng::new(21);
        for (x, z) in [(6.6f32, 53.2f32), (-7.6, 72.2), (4.0, 98.6), (-5.4, 114.8)] {
            for (dx, dz, h) in [(0.0f32, 0.0f32, 0usize), (1.02, 0.12, 0), (0.42, 0.05, 1)] {
                let (px, pz) = (x + dx, z + dz);
                let y = ground(x + 0.5, z) - 0.05 + 0.9 * h as f32;
                g.place(v3(px, y + 0.45, pz), Quat::from_rotation_y(r.s() * 0.14), |g| g.add(&box_));
            }
            for k in 0..3 {
                let (px, pz) = (x + 0.1 + 0.72 * k as f32, z + 1.05 + 0.08 * (k as f32 * 3.0).sin());
                g.at(v3(px, ground(px, pz) - 0.04, pz), |g| cask(g, 0.31, 0.86, false));
            }
        }
        for (x, z) in [(3.9f32, 27.0f32), (-7.9, 22.8), (6.9, 91.0)] {
            for k in 0..3 {
                let (px, pz) = (x + 0.62 * k as f32, z + 0.12 * k as f32);
                g.place(v3(px, ground(px, pz) - 0.02, pz), Quat::from_rotation_y(FRAC_PI_2 + r.s() * 0.2), pot);
            }
            g.at(v3(x + 0.6, ground(x + 0.6, z + 0.9) - 0.01, z + 0.9), |g| coil(g, 0.34, 9));
        }
    });
    // The master's log, still in the drawer that fell out of her.
    let at = v3(4.0, ground(4.0, 40.5) - 0.02, 40.5);
    b.solid("chart table", Support::Rests, |g| g.at(at, |g| {
        g.place(Vec3::ZERO, Quat::from_rotation_y(-FRAC_PI_2), |g| props::table(g, 1.1, 0.62, 0.78));
    }));
    b.solid("ship's log", Support::Rests, |g| g.place(at + v3(0.0, 0.781, 0.0), Quat::from_rotation_y(FRAC_PI_2 + 0.15), |g| props::open_book(g, 0.40, [0.17, 0.07, 0.05], 12)));
    b.interact(Interact::new("ships-log", "Read the ship's log", Verb::Read("ships-log"), at + Vec3::Y * 0.84, 0.22, 2.3));
    let _ = w;
}

fn market(w: &mut World, b: &mut AreaBuilder) {
    let xs = [9.0f32, 13.0, 17.0, 21.0];
    let zs = [58.0f32, 64.0, 70.0, 76.0];
    let eaves = BED + 4.7;
    let floor = BED + 0.10;
    let c = [0.62, 0.60, 0.52];
    b.solid("market floor", Support::Rests, |g| {
        g.mat(Mat::Ashlar, [0.52, 0.54, 0.50]);
        g.bevel(v3(8.2, BED - 0.6, 57.0), v3(21.9, floor, 77.0), 0.04);
    });
    b.solid("market piers", Support::Rests, |g| {
        for x in xs {
            for z in zs {
                g.at(v3(x, floor, z), |g| {
                    g.mat(Mat::Carved, c);
                    g.bevel(v3(-0.40, 0.0, -0.40), v3(0.40, 0.36, 0.40), 0.04);
                    g.lathe(&[v2(0.34, 0.36), v2(0.36, 0.42), v2(0.30, 0.50), v2(0.265, 0.55), v2(0.250, 2.45), v2(0.29, 2.50), v2(0.29, 2.56), v2(0.27, 2.60), v2(0.36, 2.80), v2(0.36, 2.84)], 18);
                    g.bevel(v3(-0.39, 2.82, -0.39), v3(0.39, 3.0, 0.39), 0.03);
                });
            }
        }
        // Arches from pier to pier, both ways, and the wall over them.
        g.mat(Mat::Ashlar, c);
        let h = eaves - floor - 3.0;
        for z in zs {
            for k in 0..3 {
                g.at(v3(xs[k] + 2.0, floor + 3.0, z), |g| g.wall(-2.0, 2.0, 0.0, h, 0.44, &[Hole { x: 0.0, w: 3.3, sill: -0.01, spring: 0.02, rise: 0.62 }]));
            }
        }
        for x in xs {
            for k in 0..3 {
                g.place(v3(x, floor + 3.0, zs[k] + 3.0), Quat::from_rotation_y(FRAC_PI_2), |g| g.wall(-3.0, 3.0, 0.0, h, 0.43, &[Hole { x: 0.0, w: 5.2, sill: -0.01, spring: 0.02, rise: 0.50 }]));
            }
        }
        g.mat(Mat::Carved, shade(c, 1.1));
        for (y, o, t) in [(eaves, 0.36f32, 0.12f32), (eaves + 0.12, 0.50, 0.12)] {
            // A cornice all round, left open in the middle for the roof.
            for (a, d) in [(v3(8.7 - o, y, 57.7 - o), v3(21.3 + o, y + t, 58.2)), (v3(8.7 - o, y, 75.8), v3(21.3 + o, y + t, 76.3 + o)), (v3(8.7 - o, y, 58.2), v3(9.2, y + t, 75.8)), (v3(20.8, y, 58.2), v3(21.3 + o, y + t, 75.8))] {
                g.bevel(a, d, 0.02);
            }
        }
    });
    // Rafters and slates, up to a lantern in the middle.
    let (ex0, ex1, ez0, ez1) = (8.1f32, 21.9f32, 57.1f32, 76.9f32);
    let (tx, tz) = (1.15f32, 1.15f32);
    let (y0, y1) = (eaves + 0.24, eaves + 3.7);
    b.solid("market roof", Support::Fixed, |g| {
        let m = MARKET;
        let low = [v3(ex0, y0, ez0), v3(ex1, y0, ez0), v3(ex1, y0, ez1), v3(ex0, y0, ez1)];
        let high = [v3(m.x - tx, y1, m.z - tz), v3(m.x + tx, y1, m.z - tz), v3(m.x + tx, y1, m.z + tz), v3(m.x - tx, y1, m.z + tz)];
        let mut r = Rng::new(765);
        for k in 0..4 {
            let j = (k + 1) % 4;
            slates(g, &mut r, low[j], low[k], high[j], high[k], 0.36, 0.44, SLATE);
            // Lead down each corner, over the ends of both lots.
            g.mat(Mat::Iron, [0.30, 0.33, 0.34]);
            g.bar(low[k] + Vec3::Y * 0.012, high[k] + Vec3::Y * 0.012, 0.062, 0.055, 7);
            g.mat(Mat::Wood, [0.36, 0.31, 0.25]);
            let d = Vec3::NEG_Y * 0.12;
            g.quad(low[k] + d, low[j] + d, high[j] + d, high[k] + d);
            g.quad(low[k] + d, low[k], low[j], low[j] + d);
            g.bar(low[k] + d * 1.4, high[k] + d * 1.4, 0.10, 0.10, 6);
            for i in 1..8 {
                let t = i as f32 / 8.0;
                g.bar(low[k].lerp(low[j], t) + d * 1.3, high[k].lerp(high[j], t) + d * 1.3, 0.065, 0.065, 5);
            }
        }
        // Ties, and the beams the bell hangs between.
        g.mat(Mat::Wood, TIMBER);
        for s in [-1.0f32, 1.0] {
            let x = m.x + s * 1.05;
            g.bevel(v3(x - 0.10, eaves - 0.02, 63.8), v3(x + 0.10, eaves + 0.20, 70.2), 0.02);
            g.bevel(v3(x - 0.08, eaves + 0.18, m.z - 0.10), v3(x + 0.08, m.y + 0.14, m.z + 0.10), 0.015);
        }
        // The lantern: four posts and a cap with a hole in it.
        let (l0, l1) = (y1 - 0.14, y1 + 1.7);
        for (a, d) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            g.bevel(v3(m.x + a * tx - 0.09, l0, m.z + d * tz - 0.09), v3(m.x + a * tx + 0.09, l1 + 0.21, m.z + d * tz + 0.09), 0.015);
        }
        for (a, d) in [(v3(-tx, 0.0, -tz - 0.07), v3(tx, 0.18, -tz + 0.07)), (v3(-tx, 0.0, tz - 0.07), v3(tx, 0.18, tz + 0.07)), (v3(-tx - 0.07, 0.0, -tz + 0.07), v3(-tx + 0.07, 0.18, tz - 0.07)), (v3(tx - 0.07, 0.0, -tz + 0.07), v3(tx + 0.07, 0.18, tz - 0.07))] {
            for y in [l0, l1 - 0.18] {
                g.boxy(v3(m.x, y, m.z) + a, v3(m.x, y, m.z) + d);
            }
        }
        g.mat(Mat::Slate, [0.36, 0.41, 0.43]);
        let (o, q) = (tx + 0.3, 0.34f32);
        let lo = [v2(-o, -o), v2(o, -o), v2(o, o), v2(-o, o)];
        for k in 0..4 {
            let (a, d) = (lo[k], lo[(k + 1) % 4]);
            let (p, s) = (a * q / o, d * q / o);
            let f = |v: Vec2, y: f32| v3(m.x + v.x, y, m.z + v.y);
            slates(g, &mut r, f(d, l1), f(a, l1), f(s, l1 + 1.2), f(p, l1 + 1.2), 0.24, 0.30, SLATE);
            g.mat(Mat::Slate, SLATE);
            g.quad(f(a, l1 - 0.03), f(d, l1 - 0.03), f(s, l1 + 1.14), f(p, l1 + 1.14));
        }
    });
    // Lamps on the ties, one to either side of the bell. The porter says how hot they are.
    let lamps = [(1.0f32, -2.1f32), (-1.0, 2.1)].map(|(x, z)| v3(MARKET.x + x * 1.05, BED + 3.42, MARKET.z + z));
    b.solid("market lamps", Support::Hangs, |g| {
        for at in lamps {
            g.mat(Mat::Iron, IRON);
            hanger(g, at.with_y(eaves), at + Vec3::Y * 0.30);
            g.at(at, |g| {
                // A tin shade, white inside, and the globe under it.
                g.mat(Mat::Wood, [0.10, 0.18, 0.16]);
                g.lathe(&[v2(0.36, 0.0), v2(0.30, 0.07), v2(0.10, 0.20), v2(0.07, 0.30), v2(0.0, 0.31)], 22);
                g.mat(Mat::Plaster, [0.70, 0.68, 0.60]);
                g.lathe(&[v2(0.0, 0.17), v2(0.09, 0.17), v2(0.29, 0.055), v2(0.352, -0.004), v2(0.36, 0.0)], 22);
                g.mat(Mat::Glow, [0.190, 0.124, 0.052]);
                g.at(Vec3::Y * 0.045, |g| g.with(Affine3A::from_scale(v3(0.095, 0.12, 0.095)), |g| ball(g, 12)));
            });
        }
    }).shadowless = true;
    for at in lamps {
        b.a.lights.push(Light { pos: at - Vec3::Y * 0.05, color: v3(1.0, 0.70, 0.36) * 1.7, radius: 9.0, shadow: false, flicker: 0.0 });
    }
    let throat = y1 + 1.7 + 1.2;
    // Where the sea gets in.
    let mut drip = |id: &'static str, y0: f32, y1: f32, by: Drive, motion: Motion| {
        let mut g = Geo::default();
        g.mat(Mat::Wax, [0.62, 0.86, 0.88]);
        let n = ((y1 - y0) / 0.35) as usize;
        let pts: Vec<Vec3> = (0..=n).map(|i| { let y = y0 + (y1 - y0) * i as f32 / n as f32; v3(0.030 * (y * 1.7).sin(), y - y0, 0.030 * (y * 1.4).cos()) }).collect();
        g.loft(pts.len(), Vec3::X, false, true, 9, |i| pts[i], |i, k| {
            let a = TAU * k as f32 / 9.0 + i as f32 * 0.35;
            Vec2::from_angle(a) * (0.034 + 0.013 * (a * 2.0 + i as f32).sin() + 0.010 * (i as f32 * 1.9).sin())
        });
        for v in &mut g.mesh.verts {
            v.mat |= CLEAR;
        }
        let k = part(w, id, 0, Iso::new(v3(MARKET.x, y0, MARKET.z), Quat::IDENTITY), g.mesh, motion, by, 1.0, Noise::None);
        w.parts[k].solid = false;
    };
    drip("leak-above", throat - 0.02, SEA + 0.1, Drive::While("", "never"), Motion::Spin { axis: Vec3::Y, rate: 7.0 });
    drip("leak", floor + 0.43, throat - 0.02, Drive::While("", "louvre-shut"), Motion::Here);
    for s in [-1.0f32, 1.0] {
        let mut g = Geo::default();
        g.mat(Mat::Iron, IRON);
        g.boxy(v3(0.0, -0.012, -0.33), v3(0.335, 0.012, 0.33));
        g.bar(v3(0.0, 0.0, -0.36), v3(0.0, 0.0, 0.36), 0.022, 0.022, 7);
        let pose = Iso::new(v3(MARKET.x - s * 0.34, throat - 0.10, MARKET.z), if s > 0.0 { Quat::IDENTITY } else { Quat::from_rotation_y(PI) });
        let open = Iso::new(pose.p, pose.q * Quat::from_rotation_z(-1.35));
        part(w, if s > 0.0 { "louvre" } else { "louvre-2" }, 0, open, g.mesh, Motion::Turn { axis: Vec3::Z, angle: 1.35 }, Drive::Flag("louvre-shut"), 1.4, Noise::Iron);
    }
    w.tuned.push(Tuned { id: "louvre", area: 0, pos: v3(MARKET.x, throat - 0.1, MARKET.z), note: 523.25, flag: "louvre-shut", toggles: false, when: "", deaf: "", within: 15.0, faint: "Up in the roof of the market something answers, faintly.", astride: None });
    w.rules.push(Rule { flag: "net-dry", when: vec![When::Since("louvre-shut", 3.5), When::Flag("louvre-shut")], text: "Up in the lantern a flap has shut on the water. The net stops dripping, and begins to look like string.", keeps: false });
    w.damp.push(Damp { part: "net", dry: "net-dry", text: "It hisses, or would. The net is soaked through, and more is coming down on it all the time." });
    // The bell, under its net.
    let mut g = Geo::default();
    stock(&mut g, 0.86, 0.20);
    g.at(v3(0.0, -0.16, 0.0), |g| bell(g, 0.55, bell::METAL));
    w.meshes.push(g.mesh);
    w.nodes.push(Node { name: "market bell", area: 0, pose: Iso::new(MARKET, Quat::IDENTITY), axis: Vec3::X, mesh: w.meshes.len() - 1, every: 0.0, note: 523.25, ring: "bell-1", when: "burnt:net", sung: "It hears you, and leans, and settles. It wants a shove." });
    let mut g = Geo::default();
    g.at(Vec3::Y * 0.80, |g| net(g, 0.86, 1.40, 77));
    let k = part(w, "net", 0, Iso::new(MARKET - Vec3::Y * 0.68, Quat::IDENTITY), g.mesh, Motion::Burn { half: v2(0.95, 0.85) }, Drive::Heat, 0.30, Noise::None);
    w.parts[k].solid = false;
    w.rules.push(Rule { flag: "net-gone", when: vec![When::Flag("burnt:net")], text: "The last of the net goes in a line of sparks, and there is a bell. It is a long way up, and has no rope.", keeps: true });
    // A basin, for whatever came through the roof even then.
    b.solid("wash basin", Support::Rests, |g| g.at(v3(MARKET.x, floor, MARKET.z), |g| {
        g.mat(Mat::Carved, c);
        let oct = |r: f32| ngon(8, r, PI / 8.0);
        let ring = |g: &mut Geo, r0: f32, r1: f32, y0: f32, y1: f32| {
            let (a, d) = (oct(r0), oct(r1));
            for k in 0..8 {
                let j = (k + 1) % 8;
                g.prism(&[a[k], a[j], d[j], d[k]], y0, y1);
            }
        };
        ring(g, 1.25, 0.98, 0.0, 0.50);
        ring(g, 1.34, 0.94, 0.50, 0.60);
        ring(g, 1.40, 1.25, 0.0, 0.12);
        g.mat(Mat::Gilt, [0.12, 0.19, 0.20]);
        g.prism(&oct(1.0), 0.01, 0.44);
    }));
    // Slabs, with what they were selling the day it stopped.
    b.solid("fish slabs", Support::Rests, |g| {
        let mut r = Rng::new(66);
        for (x, z, turn) in [(19.9f32, 61.0f32, true), (19.9, 67.0, true), (19.9, 73.0, true), (11.0, 58.6, false), (15.0, 75.3, false), (11.0, 75.3, false), (15.0, 58.6, false)] {
            g.place(v3(x, floor, z), if turn { Quat::from_rotation_y(FRAC_PI_2) } else { Quat::IDENTITY }, |g| {
                g.mat(Mat::Wood, TIMBER);
                for e in [-1.0f32, 1.0] {
                    g.bevel(v3(e * 1.05 - 0.06, 0.0, -0.34), v3(e * 1.05 + 0.06, 0.76, -0.22), 0.01);
                    g.bevel(v3(e * 1.05 - 0.06, 0.0, 0.22), v3(e * 1.05 + 0.06, 0.76, 0.34), 0.01);
                }
                g.boxy(v3(-1.0, 0.22, -0.28), v3(1.0, 0.26, 0.28));
                g.mat(Mat::Marble, [0.62, 0.64, 0.62]);
                g.bevel(v3(-1.3, 0.76, -0.46), v3(1.3, 0.84, 0.46), 0.015);
                let f = r.f();
                if f < 0.45 {
                    for q in 0..2 {
                        g.at(v3(-0.75 + 0.75 * q as f32, 0.841, 0.05 * r.s()), |g| basket(g, 0.25, 0.20));
                    }
                } else {
                    // Scales, still weighing something that has swum off.
                    g.at(v3(0.55, 0.84, 0.0), |g| {
                        g.mat(Mat::Gilt, shade(BRASS, 0.8));
                        g.lathe(&[v2(0.0, 0.0), v2(0.11, 0.0), v2(0.10, 0.03), v2(0.02, 0.06), v2(0.014, 0.44), v2(0.0, 0.46)], 14);
                        g.bar(v3(-0.24, 0.47, 0.0), v3(0.24, 0.39, 0.0), 0.009, 0.009, 6);
                        for (a, y) in [(-0.24f32, 0.47f32), (0.24, 0.39)] {
                            for k in 0..3 {
                                let q = Vec2::from_angle(TAU * k as f32 / 3.0) * 0.095;
                                g.bar(v3(a, y, 0.0), v3(a + q.x, y - 0.26, q.y), 0.0025, 0.0025, 4);
                            }
                            g.at(v3(a, y - 0.285, 0.0), |g| g.lathe(&[v2(0.0, 0.0), v2(0.07, 0.008), v2(0.10, 0.030), v2(0.0, 0.020)], 16));
                        }
                    });
                }
            });
        }
        for (x, z) in [(20.8f32, 64.0f32), (12.0, 57.7), (14.0, 76.4)] {
            g.at(v3(x, floor, z), |g| cask(g, 0.30, 0.80, false));
        }
    });
    // Prices, chalked up, and the porter's book.
    let board = Iso::yaw(v3(13.0, floor + 1.72, 64.0), -FRAC_PI_2).then_z(0.31);
    b.solid("price board", Support::Fixed, |g| g.place(board.p, board.q, |g| {
        g.mat(Mat::Wood, [0.36, 0.27, 0.17]);
        g.bevel(v3(-0.44, -0.44, -0.06), v3(0.44, 0.44, 0.0), 0.01);
        g.mat(Mat::Slate, [0.20, 0.22, 0.23]);
        g.boxy(v3(-0.40, -0.40, -0.02), v3(0.40, 0.40, 0.004));
    }));
    b.a.signs.push(Sign { text: "TODAY\n\nCOD .... 4\nHERRING .... 1\nSILENCE .... all\n\nNo credit", pose: board.then_z(0.0052), w: 0.74, h: 0.74, size: 0.070, ink: [4.2, 4.2, 4.0], ..Default::default() });
    let note = Iso::yaw(v3(13.0, floor + 1.55, 70.0), -FRAC_PI_2).then_z(0.27);
    sign(b, "louvre notice", note, 0.52, 0.40, 0.044, "PORTERS\nThe roof flap is\nworked by calling\nup to it. Any note.\nIt sticks.");
    let slab = v3(11.0, floor + 0.841, 75.30);
    b.solid("porter's book", Support::Rests, |g| g.place(slab, Quat::from_rotation_y(PI + 0.1), |g| props::open_book(g, 0.38, [0.12, 0.10, 0.07], 13)));
    b.interact(Interact::new("market-book", "Read the porters' book", Verb::Read("market-book"), slab + Vec3::Y * 0.04, 0.22, 2.3));
    b.a.zones.push(Zone { name: "fishmarket", center: v3(15.0, floor + 2.6, 67.0), half: v3(6.6, 3.0, 9.6), yaw: 0.0, sky: 0.80, echo: 0.4, fill: Vec3::ZERO, soft: 1.6, hush: 0.0 });
    b.opening("through the market", &[v3(6.0, floor, 61.0), v3(11.0, floor, 61.0), v3(18.0, floor, 64.0)]);
}

/// Rows of windows on a plain warehouse or counting-house front.
fn rows(g: &mut Geo, holes: &[Hole], back: f32, trim: Tint, barred: bool) {
    for h in holes {
        g.mat(Mat::Carved, trim);
        g.bevel(v3(h.x - h.w * 0.5 - 0.12, h.sill - 0.13, -0.03), v3(h.x + h.w * 0.5 + 0.12, h.sill + 0.012, 0.12), 0.018);
        g.arch_trim(*h, 0.0, &trim_section(0.0, 0.16, 0.045), 8);
        window(g, v3(h.x, h.sill, 0.0), h.w, h.top() - h.sill, back, (2, 3), [0.30, 0.34, 0.32], (Mat::Marble, WET));
        if barred {
            g.mat(Mat::Iron, IRON);
            for k in 0..4 {
                let x = h.x - h.w * 0.5 + h.w * (k as f32 + 0.5) / 4.0;
                g.bar(v3(x, h.sill, -0.06), v3(x, h.top(), -0.06), 0.013, 0.013, 6);
            }
        }
    }
}

fn portal_hole(o: Hole) -> Hole {
    Hole { x: 0.0, sill: 0.0, spring: o.spring - o.sill, ..o }
}

/// The portal for a doorway in one of the fronts, in the middle of its wall.
fn way(b: &mut AreaBuilder, name: &str, front: Iso, up: f32, o: Hole) {
    let pose = Iso::new(front.point(v3(o.x, up + o.sill, -WALL * 0.5)), front.q);
    b.portal(name, pose, portal_hole(o));
}

fn lift(o: Hole, up: f32) -> Hole {
    Hole { sill: o.sill + up, spring: o.spring + up, ..o }
}

fn store(w: &mut World, b: &mut AreaBuilder) {
    let at = store_front();
    let (half, high) = (7.36f32, 11.6f32);
    let brick = [0.47, 0.34, 0.28];
    let trim = [0.62, 0.60, 0.52];
    let (door, loft) = (lift(STORE_DOOR, UP), lift(STORE_LOFT, UP));
    let mut wins = vec![];
    for x in [-5.6f32, 0.9, 6.0] {
        wins.push(Hole { x, w: 1.0, sill: 1.5, spring: 2.6, rise: 0.4 });
    }
    for x in [1.4f32, 3.7, 6.0] {
        wins.push(Hole { x, w: 1.0, sill: 5.2, spring: 6.4, rise: 0.4 });
    }
    for x in [-5.6f32, -2.0, 1.4, 3.7, 6.0] {
        wins.push(Hole { x, w: 1.0, sill: 8.8, spring: 9.9, rise: 0.4 });
    }
    b.solid("bonded store", Support::Rests, |g| g.place(at.p, at.q, |g| {
        let mut holes = wins.clone();
        holes.extend([door, loft]);
        g.mat(Mat::Rubble, brick);
        g.at(v3(0.0, 0.0, -WALL * 0.5), |g| g.front(-half, half, -0.6, high, WALL, &holes));
        for s in [-1.0f32, 1.0] {
            g.boxy(v3((s * half).min(s * (half - 0.3)), -0.6, -11.6), v3((s * half).max(s * (half - 0.3)), high, -WALL));
        }
        g.boxy(v3(-half, -0.6, -11.9), v3(half, high, -11.6));
        // Roof: a long slope to the street, with a parapet.
        g.mat(Mat::Carved, trim);
        g.bevel(v3(-half - 0.12, high, -WALL - 0.1), v3(half + 0.12, high + 0.22, 0.22), 0.03);
        g.bevel(v3(-half - 0.02, high + 0.22, -WALL), v3(half + 0.02, high + 0.95, 0.02), 0.03);
        g.bevel(v3(-half - 0.08, high + 0.95, -WALL - 0.06), v3(half + 0.08, high + 1.08, 0.10), 0.03);
        let mut r = Rng::new(611);
        slates(g, &mut r, v3(-half, high + 0.2, -WALL), v3(half, high + 0.2, -WALL), v3(-half, high + 3.4, -6.0), v3(half, high + 3.4, -6.0), 0.40, 1.9, SLATE);
        slates(g, &mut r, v3(half, high + 0.2, -11.9), v3(-half, high + 0.2, -11.9), v3(half, high + 3.4, -6.0), v3(-half, high + 3.4, -6.0), 0.40, 1.9, SLATE);
        g.mat(Mat::Rubble, brick);
        for s in [-1.0f32, 1.0] {
            let q = [v3(s * half, high, -WALL), v3(s * half, high, -11.9), v3(s * half, high + 3.38, -6.0)];
            g.tri(q[0], q[1], q[2]);
            g.tri(q[1], q[0], q[2]);
        }
        g.mat(Mat::Carved, trim);
        for (a, c) in [(-half - 0.03, STORE_DOOR.x - 1.05), (STORE_DOOR.x + 1.05, half + 0.03)] {
            g.bevel(v3(a, -0.6, -0.02), v3(c, 0.95, 0.10), 0.025);
        }
        for y in [4.05f32, 8.0] {
            g.bevel(v3(-half - 0.02, y, -0.02), v3(half + 0.02, y + 0.12, 0.06), 0.02);
        }
        rows(g, &wins, 0.20, trim, true);
        // Steps, posts and a lintel to each door.
        g.bevel(v3(door.x - 1.25, -0.6, 0.0), v3(door.x + 1.25, 0.17, 0.95), 0.02);
        g.bevel(v3(door.x - 1.05, 0.10, 0.0), v3(door.x + 1.05, UP, 0.55), 0.02);
        for o in [door, loft] {
            for s in [-1.0f32, 1.0] {
                g.bevel(v3(o.x + s * (o.w * 0.5 + 0.13) - 0.13, o.sill, -0.02), v3(o.x + s * (o.w * 0.5 + 0.13) + 0.13, o.spring + 0.02, 0.07), 0.02);
            }
            g.bevel(v3(o.x - o.w * 0.5 - 0.32, o.spring, -0.02), v3(o.x + o.w * 0.5 + 0.32, o.spring + 0.30, 0.10), 0.02);
            g.quad(v3(o.x - o.w * 0.5, o.sill + 0.001, 0.0), v3(o.x + o.w * 0.5, o.sill + 0.001, 0.0), v3(o.x + o.w * 0.5, o.sill + 0.001, -WALL), v3(o.x - o.w * 0.5, o.sill + 0.001, -WALL));
        }
        g.bevel(v3(loft.x - 1.15, loft.sill - 0.16, -0.02), v3(loft.x + 1.15, loft.sill - 0.004, 0.14), 0.02);
        // The hoist.
        g.mat(Mat::Wood, TIMBER);
        g.bevel(v3(loft.x - 0.13, loft.spring + 0.62, -0.2), v3(loft.x + 0.13, loft.spring + 0.90, 1.7), 0.02);
        g.bar(v3(loft.x, loft.spring + 0.34, 0.02), v3(loft.x, loft.spring + 0.70, 0.9), 0.07, 0.07, 7);
        g.mat(Mat::Iron, IRON);
        g.place(v3(loft.x, loft.spring + 0.42, 1.45), Quat::from_rotation_z(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.05), v2(0.17, -0.05), v2(0.13, -0.015), v2(0.13, 0.015), v2(0.17, 0.05), v2(0.0, 0.05)], 16));
        for s in [-0.07f32, 0.07] {
            g.boxy(v3(loft.x + s - 0.008, loft.spring + 0.40, 1.42), v3(loft.x + s + 0.008, loft.spring + 0.66, 1.48));
        }
    }));
    b.ghost("store weed", Support::Fixed, |g| g.place(at.p, at.q, |g| {
        let mut r = Rng::new(17);
        for _ in 0..16 {
            let (x, y) = (r.s() * (half - 0.3), [4.05f32, 8.0, 11.5][r.int(3)]);
            if y == 4.05 && (x - loft.x).abs() < 3.6 || y == 8.0 && (x - loft.x).abs() < 3.4 {
                continue;
            }
            weed(g, &mut r, v3(x, if y > 11.0 { high + 0.1 } else { y + 0.02 }, if y > 11.0 { 0.21 } else { 0.06 }), 3);
        }
        barnacles(g, &mut r, -half + 0.1, 2.2, 1.5, 40, &|x, y| {
            if y < 0.92 {
                Some(0.10)
            } else {
                (y > 1.0 && !wins.iter().any(|o| (x - o.x).abs() < o.w * 0.5 + 0.28 && y > o.sill - 0.22 && y < o.top() + 0.3)).then_some(0.0)
            }
        });
    }));
    way(b, "store", at, UP, STORE_DOOR);
    b.door("store-shut");
    way(b, "loading door", at, UP, STORE_LOFT);
    // Shut from inside, and going to stay so until somebody inside thinks better.
    let m = leaf(STORE_DOOR.w, STORE_DOOR.spring, [0.12, 0.17, 0.16], 3);
    let pose = Iso::new(at.point(v3(STORE_DOOR.x - STORE_DOOR.w * 0.5, UP, -0.075)), at.q);
    part(w, "store-shut", 0, pose, m, Motion::Here, Drive::While("", "store-open"), 1.0, Noise::Wood);
    let on = Iso::new(at.point(v3(STORE_DOOR.x, UP, -0.02)), at.q);
    b.interact(Interact::on_door("store-try", "Try the door", Verb::Listen(crate::words::STORE_SHUT), &on).until("store-open"));
    sign(b, "store board", Iso::new(at.point(v3(-1.5, 2.55 + UP, 0.02)), at.q), 1.70, 0.46, 0.125, "BONDED STORE\nKeep upright");
    plate_at(w, b, 0, "loading plate", Iso::new(at.point(v3(-4.75, UP + 5.35, 0.0)), at.q), 0.62);
}

fn custom(w: &mut World, b: &mut AreaBuilder) {
    let at = custom_front();
    let (half, high) = (12.36f32, 9.4f32);
    let stone = [0.60, 0.58, 0.50];
    let trim = [0.70, 0.68, 0.59];
    let door = lift(CUSTOM_DOOR, UP);
    let mut wins = vec![];
    for k in 0..7 {
        let x = -6.2 + 2.75 * k as f32;
        wins.push(Hole { x, w: 1.25, sill: 1.9, spring: 4.0, rise: 1.0 });
        wins.push(Hole { x, w: 1.05, sill: 6.2, spring: 7.4, rise: 0.0 });
    }
    b.solid("custom house", Support::Rests, |g| g.place(at.p, at.q, |g| {
        let mut holes = wins.clone();
        holes.push(door);
        g.mat(Mat::Ashlar, stone);
        g.at(v3(0.0, 0.0, -WALL * 0.5), |g| g.front(-half, half, -0.6, high, WALL, &holes));
        for s in [-1.0f32, 1.0] {
            g.boxy(v3((s * half).min(s * (half - 0.3)), -0.6, -10.6), v3((s * half).max(s * (half - 0.3)), high, -WALL));
        }
        g.boxy(v3(-half, -0.6, -10.9), v3(half, high, -10.6));
        g.mat(Mat::Carved, trim);
        for (y, o, t) in [(high, 0.14f32, 0.16f32), (high + 0.16, 0.34, 0.14), (high + 0.30, 0.52, 0.18)] {
            g.bevel(v3(-half - o * 0.4, y, -WALL - 0.1), v3(half + o * 0.4, y + t, o), 0.025);
        }
        // Pilasters between the windows, and their capitals.
        for k in 0..8 {
            let x = -7.58 + 2.75 * k as f32;
            g.bevel(v3(x - 0.24, 0.95, -0.02), v3(x + 0.24, high - 0.45, 0.11), 0.02);
            g.bevel(v3(x - 0.33, high - 0.45, -0.02), v3(x + 0.33, high - 0.30, 0.19), 0.02);
            g.bevel(v3(x - 0.29, high - 0.30, -0.02), v3(x + 0.29, high, 0.15), 0.02);
            g.bevel(v3(x - 0.31, 0.72, -0.02), v3(x + 0.31, 0.95, 0.17), 0.02);
        }
        g.bevel(v3(door.x + 1.10, -0.6, -0.02), v3(half + 0.04, 0.72, 0.13), 0.03);
        g.bevel(v3(-half - 0.04, -0.6, -0.02), v3(door.x - 1.10, 0.72, 0.13), 0.03);
        g.bevel(v3(-half - 0.02, 5.45, -0.02), v3(half + 0.02, 5.63, 0.09), 0.02);
        let t = high + 0.48;
        let mut r = Rng::new(612);
        let (l0, l1) = (v3(-half - 0.3, t, 0.2), v3(half + 0.3, t, 0.2));
        let (b0, b1) = (v3(-half - 0.3, t, -11.0), v3(half + 0.3, t, -11.0));
        let (r0, r1) = (v3(-half + 3.0, t + 3.2, -5.4), v3(half - 3.0, t + 3.2, -5.4));
        for (a, b, c, d) in [(l0, l1, r0, r1), (b1, b0, r1, r0), (b0, l0, r0, r0), (l1, b1, r1, r1)] {
            slates(g, &mut r, a, b, c, d, 0.40, 1.9, SLATE);
        }
        // A cupola where the third bell must be, going by the rest of them.
        g.at(v3(8.2, t + 2.2, -5.4), |g| {
            g.mat(Mat::Carved, trim);
            g.prism(&ngon(8, 1.35, PI / 8.0), 0.0, 1.5);
            for k in 0..8 {
                let a = TAU * k as f32 / 8.0;
                g.bar(v3(1.10 * a.cos(), 1.5, 1.10 * a.sin()), v3(1.10 * a.cos(), 3.2, 1.10 * a.sin()), 0.13, 0.13, 8);
            }
            g.prism(&ngon(8, 1.45, PI / 8.0), 3.2, 3.45);
            g.mat(Mat::Gilt, [0.20, 0.34, 0.29]);
            g.at(Vec3::Y * 3.45, |g| g.lathe(&(0..=12).map(|i| { let a = FRAC_PI_2 * i as f32 / 12.0; v2(1.35 * a.cos(), 1.25 * a.sin()) }).collect::<Vec<_>>(), 24));
            g.at(Vec3::Y * 4.65, |g| g.lathe(&[v2(0.12, 0.0), v2(0.05, 0.3), v2(0.16, 0.5), v2(0.05, 0.7), v2(0.0, 1.6)], 10));
        });
        rows(g, &wins, 0.20, trim, false);
        g.mat(Mat::Carved, trim);
        g.bevel(v3(door.x - 1.35, -0.6, 0.0), v3(door.x + 1.35, 0.17, 1.0), 0.02);
        g.bevel(v3(door.x - 1.12, 0.10, 0.0), v3(door.x + 1.12, UP, 0.60), 0.02);
        g.quad(v3(door.x - door.w * 0.5, UP + 0.001, 0.0), v3(door.x + door.w * 0.5, UP + 0.001, 0.0), v3(door.x + door.w * 0.5, UP + 0.001, -WALL), v3(door.x - door.w * 0.5, UP + 0.001, -WALL));
        for s in [-1.0f32, 1.0] {
            g.bevel(v3(door.x + s * 0.95 - 0.18, UP, -0.02), v3(door.x + s * 0.95 + 0.18, door.spring + 0.04, 0.13), 0.02);
        }
        g.bevel(v3(door.x - 1.25, door.spring + 0.03, -0.02), v3(door.x + 1.25, door.spring + 0.34, 0.20), 0.02);
        g.bevel(v3(door.x - 1.40, door.spring + 0.34, -0.02), v3(door.x + 1.40, door.spring + 0.46, 0.34), 0.02);
        // Two battens for the notice.
        for x in [1.40f32, 1.84] {
            g.bevel(v3(door.x + x - 0.05, 1.86, -0.02), v3(door.x + x + 0.05, 2.44, 0.122), 0.008);
        }
        // His face over the door, small, as if he had been embarrassed about it.
        g.place(v3(door.x, door.spring + 0.52, 0.02), Quat::IDENTITY, |g| g.with(Affine3A::from_scale(Vec3::splat(1.35)), |g| crate::places::emblem::emblem(g, 0.012)));
    }));
    way(b, "custom", at, UP, CUSTOM_DOOR);
    b.door("custom-leaf");
    pair(w, 0, Iso::new(at.point(v3(0.0, UP, -0.07)), at.q), CUSTOM_DOOR, ["custom-leaf", "custom-leaf-2"], "custom-open", [0.09, 0.12, 0.17], 1.0);
    let on = Iso::new(at.point(v3(CUSTOM_DOOR.x, UP, 0.0)), at.q);
    b.interact(Interact::on_door("custom-door", "Open the door", Verb::Set("custom-open"), &on).until("custom-open"));
    sign(b, "custom board", Iso::new(at.point(v3(door.x + 1.62, 2.15, 0.13)), at.q), 0.62, 0.62, 0.062, "CUSTOM HOUSE\n\nAll Weights &\nMeasures, and\nSundry Moons\n\nPlease wait");
}

fn exchange(w: &mut World, b: &mut AreaBuilder) {
    let at = hall_front();
    let door = lift(HALL_DOOR, HALL_UP);
    let c = STONE;
    b.solid("the exchange", Support::Rests, |g| g.place(at.p, at.q, |g| {
        g.mat(Mat::Ashlar, c);
        let mut holes = vec![door];
        let mut wins = vec![];
        for x in [-7.1f32, -4.4, 4.4, 7.1] {
            wins.push(Hole { x, w: 1.3, sill: 2.4, spring: 5.0, rise: 1.0 });
            wins.push(Hole { x, w: 1.3, sill: 7.0, spring: 8.4, rise: 0.0 });
        }
        holes.extend(wins.iter().copied());
        g.at(v3(0.0, 0.0, -WALL * 0.5), |g| g.front(-9.36, 9.36, -0.6, 13.0, WALL, &holes));
        for s in [-1.0f32, 1.0] {
            g.boxy(v3((s * 9.36).min(s * 9.0), -0.6, -18.0), v3((s * 9.36).max(s * 9.0), 13.0, -WALL));
        }
        g.boxy(v3(-9.36, -0.6, -18.4), v3(9.36, 13.0, -18.0));
        rows(g, &wins, 0.20, shade(c, 1.15), false);
        // Portico: six columns, fluted, on a flight of steps.
        for k in 0..5 {
            g.mat(Mat::Carved, shade(c, 0.95 + 0.03 * (k % 2) as f32));
            let (y, z) = (HALL_UP - 0.17 * k as f32, 3.0 + 0.34 * k as f32);
            g.bevel(v3(-9.4 - 0.34 * k as f32, -0.6, 0.0 - 0.01 * k as f32), v3(9.4 + 0.34 * k as f32, y, z), 0.02);
        }
        g.mat(Mat::Ashlar, c);
        g.quad(v3(-1.3, HALL_UP + 0.001, 0.0), v3(1.3, HALL_UP + 0.001, 0.0), v3(1.3, HALL_UP + 0.001, -WALL), v3(-1.3, HALL_UP + 0.001, -WALL));
        g.mat(Mat::Carved, shade(c, 1.12));
        for k in 0..6 {
            let x = -7.75 + 3.1 * k as f32;
            g.at(v3(x, HALL_UP, 2.2), |g| {
                g.bevel(v3(-0.66, 0.0, -0.66), v3(0.66, 0.20, 0.66), 0.03);
                g.lathe(&[v2(0.60, 0.20), v2(0.64, 0.28), v2(0.55, 0.36), v2(0.53, 0.42), v2(0.58, 0.48), v2(0.52, 0.56)], 28);
                // Fluted, and a little fuller below the middle.
                let n = 20;
                g.loft(9, Vec3::X, false, false, n * 2, |i| Vec3::Y * (0.56 + 7.24 * i as f32 / 8.0), |i, k| {
                    let t = i as f32 / 8.0;
                    let r = (0.50 - 0.075 * t.powf(1.6)) * if k % 2 == 0 { 1.0 } else { 0.925 };
                    Vec2::from_angle(TAU * k as f32 / (n * 2) as f32) * r
                });
                g.lathe(&[v2(0.42, 7.78), v2(0.47, 7.84), v2(0.43, 7.92), v2(0.44, 8.02), v2(0.60, 8.16), v2(0.62, 8.20)], 28);
                g.bevel(v3(-0.64, 8.18, -0.64), v3(0.64, 8.36, 0.64), 0.03);
                for s in [-1.0f32, 1.0] {
                    // Scrolls.
                    for e in [-1.0f32, 1.0] {
                        g.place(v3(s * 0.50, 8.02, e * 0.44), Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.10), v2(0.17, -0.10), v2(0.17, 0.10), v2(0.0, 0.10)], 14));
                    }
                }
            });
        }
        let top = HALL_UP + 8.36;
        g.bevel(v3(-8.8, top, -0.02), v3(8.8, top + 0.55, 2.86), 0.03);
        g.bevel(v3(-8.75, top + 0.55, -0.02), v3(8.75, top + 1.25, 2.78), 0.03);
        g.bevel(v3(-9.2, top + 1.25, -0.02), v3(9.2, top + 1.50, 3.25), 0.03);
        g.frieze(v3(-8.7, top + 0.60, 2.79), v3(8.7, top + 0.60, 2.79), Vec3::Y, 0.58, 1);
        // Pediment.
        g.mat(Mat::Ashlar, c);
        let (y0, y1) = (top + 1.50, top + 4.1);
        cut(g, &[v2(-8.6, y0), v2(8.6, y0), v2(0.0, y1)], 0.0, 2.55);
        g.mat(Mat::Carved, shade(c, 1.12));
        for s in [-1.0f32, 1.0] {
            let p = [v3(s * 9.4, y0 - 0.02, 1.5), v3(0.0, y1 + 0.24, 1.5)];
            g.sweep(&[v2(-1.65, -0.16), v2(1.65, -0.16), v2(1.72, 0.10), v2(-1.72, 0.10)], &if s > 0.0 { [p[0], p[1]] } else { [p[1], p[0]] }, Vec3::Y, false, true);
        }
        // In the pediment, two parties shaking hands over a third.
        g.mat(Mat::Gilt, [0.24, 0.36, 0.30]);
        g.at(v3(0.0, y0 + 1.02, 2.56), |g| g.with(Affine3A::from_scale(Vec3::splat(0.92)), |g| crate::places::emblem::mask(g, 0.02, false, (Mat::Wax, [0.01, 0.01, 0.01]))));
        // Doors, their case, and the tower behind.
        g.mat(Mat::Carved, shade(c, 1.2));
        for s in [-1.0f32, 1.0] {
            g.bevel(v3(s * 1.55 - 0.25, HALL_UP, -0.02), v3(s * 1.55 + 0.25, door.spring + 0.02, 0.16), 0.025);
        }
        g.bevel(v3(-1.95, door.spring, -0.02), v3(1.95, door.spring + 0.42, 0.22), 0.025);
        g.bevel(v3(-2.15, door.spring + 0.42, -0.02), v3(2.15, door.spring + 0.58, 0.40), 0.025);
        g.mat(Mat::Carved, shade(c, 1.12));
        for (y, o, t) in [(13.0f32, 0.12f32, 0.18f32), (13.18, 0.30, 0.20)] {
            g.bevel(v3(-9.36 - o, y, -18.4 - o), v3(9.36 + o, y + t, o), 0.03);
        }
    }));
    // The tower, which goes up out of the roof and into the sea.
    b.solid("bell tower", Support::Rests, |g| g.place(at.p, at.q, |g| {
        g.mat(Mat::Ashlar, c);
        let r = 3.1;
        let z = -7.5;
        let y0 = 13.2;
        let arch = Hole { x: 0.0, w: 2.6, sill: 24.0, spring: 27.4, rise: 1.0 };
        for k in 0..4 {
            let q = Quat::from_rotation_y(FRAC_PI_2 * k as f32);
            g.place(v3(0.0, 0.0, z) + q * v3(0.0, 0.0, r), q, |g| {
                g.mat(Mat::Ashlar, c);
                g.at(v3(0.0, 0.0, -0.3), |g| g.wall(-r + 0.0, r, y0, 40.0, 0.6, &[arch]));
                g.mat(Mat::Carved, shade(c, 1.12));
                g.arch_trim(arch, 0.0, &trim_section(0.0, 0.26, 0.09), 16);
                for (y, o, t) in [(21.6f32, 0.14f32, 0.16f32), (21.76, 0.28, 0.16), (30.2, 0.16, 0.18), (30.38, 0.34, 0.20)] {
                    g.bevel(v3(-r - o, y, -0.02), v3(r + o, y + t, o), 0.02);
                }
                for s in [-1.0f32, 1.0] {
                    g.bevel(v3(s * (r - 0.36) - 0.36, y0, -0.02), v3(s * (r - 0.36) + 0.36, 21.6, 0.12), 0.02);
                    g.bevel(v3(s * (r - 0.36) - 0.36, 21.95, -0.02), v3(s * (r - 0.36) + 0.36, 30.2, 0.12), 0.02);
                }
            });
        }
        g.place(v3(0.0, 17.6, z + r + 0.02), Quat::IDENTITY, |g| g.with(Affine3A::from_scale(Vec3::splat(8.2)), |g| stopped_clock(g, 0.22)));
    }));
    way(b, "exchange hall", at, HALL_UP, HALL_DOOR);
    b.door("hall-leaf");
    pair(w, 0, Iso::new(at.point(v3(0.0, HALL_UP, -0.07)), at.q), HALL_DOOR, ["hall-leaf", "hall-leaf-2"], "hall-open", [0.13, 0.20, 0.17], 1.0);
    let on = Iso::new(at.point(v3(0.0, HALL_UP, 0.0)), at.q);
    b.interact(Interact::on_door("hall-door", "Push the doors", Verb::Set("hall-open"), &on).until("hall-open"));
    let sg = Iso::new(at.point(v3(2.75, HALL_UP + 1.55, 0.0)), at.q);
    sign(b, "exchange board", sg, 0.62, 0.52, 0.058, "THE EXCHANGE\n\nHours of business:\nthe one. It has\nbeen done.");
    b.solid("portico lamp", Support::Hangs, |g| g.place(at.p, at.q, |g| {
        let top = HALL_UP + 8.36;
        g.mat(Mat::Iron, IRON);
        g.bar(v3(0.0, HALL_UP + 5.75, 1.4), v3(0.0, top + 0.01, 1.4), 0.018, 0.018, 7);
        g.at(v3(0.0, HALL_UP + 5.4, 1.4), |g| {
            for y in [-0.30f32, 0.34] {
                g.lathe(&[v2(0.0, y), v2(0.20, y), v2(0.17, y + 0.06), v2(0.0, y + 0.07)], 16);
            }
            for k in 0..8 {
                let q = Vec2::from_angle(TAU * k as f32 / 8.0) * 0.185;
                g.bar(v3(q.x, -0.27, q.y), v3(q.x, 0.36, q.y), 0.010, 0.010, 5);
            }
            g.mat(Mat::Glow, [0.17, 0.105, 0.042]);
            g.with(Affine3A::from_scale(v3(0.15, 0.24, 0.15)), |g| ball(g, 12));
        });
    })).shadowless = true;
    b.a.lights.push(Light { pos: at.point(v3(0.0, HALL_UP + 5.4, 1.4)), color: v3(1.0, 0.68, 0.32) * 1.0, radius: 8.0, shadow: false, flicker: 0.0 });
}

/// Whatever is still moving.
fn living(w: &mut World, b: &mut AreaBuilder) {
    let kinds = [fish(0.34, [0.42, 0.56, 0.58], [0.86, 0.90, 0.86]), fish(0.42, [0.62, 0.30, 0.14], [0.86, 0.70, 0.48]), fish(0.30, [0.16, 0.24, 0.29], [0.60, 0.66, 0.66]), fish(0.36, [0.055, 0.080, 0.090], [0.16, 0.20, 0.20])];
    let n = w.meshes.len();
    w.meshes.extend(kinds);
    let up = |p: &[(f32, f32, f32)]| p.iter().map(|p| v3(p.0, BED + p.1, p.2)).collect::<Vec<_>>();
    let mut shoal = |mesh, path: &[(f32, f32, f32)], pace, count, long, wide, size, seed| w.shoals.push(Shoal { area: 0, mesh: n + mesh, path: up(path), pace, count, long, wide, size, seed });
    // Down the street and back, round the masts.
    shoal(0, &[(6.4, 2.2, 24.0), (6.8, 3.0, 38.0), (5.0, 5.0, 52.0), (-3.0, 7.0, 57.0), (-7.6, 6.0, 48.0), (-8.0, 4.5, 34.0), (-5.0, 3.0, 22.0), (1.5, 2.6, 18.5)], 0.95, 170, 9.0, 0.95, 0.24, 1.0);
    // In at one arch of the market and out at another.
    shoal(1, &[(11.0, 2.3, 60.5), (11.0, 2.1, 67.0), (11.0, 2.4, 73.0), (6.0, 2.8, 73.4), (3.4, 3.2, 67.0), (5.6, 2.8, 60.8)], 0.42, 46, 5.0, 0.55, 0.20, 2.0);
    // Over the roofs.
    shoal(2, &[(-6.0, 19.0, 60.0), (8.0, 21.0, 78.0), (6.0, 20.0, 104.0), (-9.0, 19.0, 118.0), (-17.0, 21.0, 92.0)], 1.5, 130, 16.0, 2.6, 0.62, 3.0);
    shoal(0, &[(4.0, 3.4, 100.0), (6.5, 4.2, 114.0), (-2.0, 5.0, 122.0), (-7.0, 4.0, 110.0), (-6.5, 3.2, 92.0), (-1.0, 3.0, 88.0)], 0.7, 120, 7.0, 0.8, 0.19, 4.0);
    shoal(2, &[(-3.0, 1.3, 15.8), (4.0, 1.5, 15.6), (7.0, 2.4, 20.0), (0.0, 2.2, 23.0), (-6.0, 1.8, 20.0)], 0.35, 22, 4.0, 0.5, 0.32, 5.0);
    // Something large, which has been going over since before the houses.
    shoal(3, &[(-85.0, 29.0, 40.0), (-20.0, 30.5, 66.0), (40.0, 30.5, 84.0), (95.0, 29.0, 60.0), (70.0, 29.5, 10.0), (0.0, 30.5, 26.0), (-60.0, 29.5, 10.0)], 1.7, 1, 0.1, 0.01, 11.0, 6.0);
    for (i, z) in [46.0f32, 88.0, 120.0].into_iter().enumerate() {
        b.a.veils.push(Veil { center: v3(0.0, SEA - 6.0 - 3.0 * i as f32, z), round: v3(-500.0, 0.0, 0.0), size: v2(90.0, 14.0), yaw: 0.2 * i as f32, density: 0.24, seed: 3.0 + i as f32 });
    }
    b.a.zones.insert(0, Zone { name: "no sound", center: v3(0.0, 14.0, 124.6), half: v3(160.0, 40.0, 120.0), yaw: 0.0, sky: 1.0, echo: 0.35, fill: Vec3::ZERO, soft: 1.0, hush: 1.0 });
    for (f, p) in [("bell-1", MARKET), ("bell-2", TIDE), ("bell-3", custom_front().point(v3(8.2, 0.0, -5.4))), (VOICE, v3(0.0, 0.0, 139.5))] {
        w.tolls.push(Toll { flag: f, over: p.with_y(SEA) });
    }
    let (body, head, dark) = (w.meshes.len(), w.meshes.len() + 1, w.meshes.len() + 2);
    w.meshes.extend([super::people::auditor_body(), super::people::auditor_head(true), super::people::auditor_head(false)]);
    for m in [body, head, dark] {
        w.plain(m, 0.027, 18.0);
        w.plain(m, 0.042, 46.0);
    }
    let on = |x: f32, z: f32, rest: f32| (v3(x, if x > 8.2 && (57.0..77.0).contains(&z) { BED + 0.10 } else { ground(x, z) }, z), rest);
    for (id, round, ring, leash, keen) in [
        ("ship", vec![on(-8.4, 27.0, 2.0), on(-8.6, 47.0, 1.0), on(-8.2, 50.3, 0.0), on(2.5, 50.3, 0.0), on(5.6, 47.5, 2.5), on(5.8, 26.0, 1.0)], true, (v3(-9.8, 0.0, 19.5), v3(9.0, 0.0, 51.0)), 13.0),
        ("market", vec![on(18.2, 73.0, 1.5), on(11.0, 73.0, 1.0), on(11.0, 61.0, 1.5), on(18.2, 61.0, 1.0)], true, (v3(8.9, 0.0, 57.6), v3(19.0, 0.0, 76.4)), 11.0),
        ("street", vec![on(-2.6, 85.0, 3.0), on(1.4, 100.0, 1.5), on(-2.0, 118.0, 3.5)], false, (v3(-9.4, 0.0, 78.0), v3(7.6, 0.0, 126.0)), 14.0),
    ] {
        w.auditors.push(Auditor { id, area: 0, round, ring, face: Vec3::NEG_Z, leash, keen, done: v3(0.0, 0.0, 139.5), body, head, dark });
    }
    w.harbour = Some((0, Iso::yaw(v3(0.6, QUAY, 7.2), PI)));
    w.courtesies = crate::words::COURTESIES;
    w.slip = Some("escort-slip");
}
