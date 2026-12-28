//! The water garden: a pond that is full at dawn and empty by five, lilies that
//! open by day and will bear a gardener, and across it a mill, whose wheel is
//! the only way up to its loft since the ladder went.

use super::green::board;
use super::houses::{self, gable, roof, timbered, BEAM, LIME};
use super::kit::*;
use super::trees::{self, Kinds};
use super::{dial, sky, FOUR};
use crate::geo::*;
use crate::level::*;
use crate::places::approach::tuft;
use crate::places::ascent::leaf;
use crate::places::exchange::town::{cask, IRON};
use crate::places::gothic::{shade, Tint};
use crate::places::lodging::fittings::{rose, slate};
use crate::places::props;
use crate::places::vestibule::part;
use crate::rng::Rng;
use crate::world::World;
use glam::{Quat, Vec2, Vec3, Vec4};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const X: f32 = 16.0;
const Z0: f32 = -26.0;
const Z1: f32 = 14.0;
const H: f32 = 3.3;
/// The banks of the pond.
const S: f32 = 3.5;
const N: f32 = -7.5;
/// Its top at dawn, how far that has dropped by five, and the mud.
const FULL: f32 = -0.25;
const FALL: f32 = 2.4;
const BED: f32 = -3.1;
const DIAL: Vec3 = Vec3::new(0.0, 0.0, 6.5);
/// Empty at five and filling all night, by the clock and not by the easing.
const LEVEL: &[(f32, f32)] = &[(0.0, 0.4), (3.0, 0.2), (5.0, 0.0), (7.0, 0.2589), (9.0, 0.3870), (11.0, 0.5), (13.0, 0.6130), (15.0, 0.7411), (17.0, 1.0), (19.0, 1.0), (22.0, 0.6130)];
const OPEN: &[(f32, f32)] = &[(6.6, 0.0), (8.0, 1.0), (18.0, 1.0), (19.4, 0.0)];

// The mill, and the stream that turns it.
const MX: (f32, f32) = (8.0, 14.4);
const MZ: (f32, f32) = (-18.1, -10.6);
const LOFT: f32 = 5.55;
const EAVES: f32 = 7.9;
const L: (f32, f32) = (5.7, 7.78);
const AXLE: Vec3 = Vec3::new(6.65, 2.1, -14.4);
const R: f32 = 3.5;
/// How fast it goes round, in radians a second.
const RATE: f32 = 0.16;
/// Where one waits for it.
const STAGE: f32 = 1.2;
/// The miller's lamp, and the step its stand turns by.
pub const LAMP: Vec3 = Vec3::new(11.15, 6.95, -11.6);
const NOTCH: f32 = PI / 12.0;
const LILIES: [(f32, f32, f32); 8] = [(-1.5, 1.0, 0.4), (0.9, -0.55, 1.9), (-1.2, -2.5, 2.7), (0.9, -4.6, 0.9), (4.6, 1.3, 1.2), (5.6, -2.3, 2.2), (-6.4, -1.6, 0.1), (-8.4, -4.9, 1.5)];
const PAD: f32 = 1.15;

/// Half of a lily pad, hinged along z, reaching along +x.
fn half_pad(k: usize) -> Mesh {
    let mut g = Geo::new(Mat::Grass);
    let mut r = Rng::new(5200 + k as u64);
    let n = 16;
    let tone = r.range(0.88, 1.12);
    let (top, under) = ([0.120 * tone, 0.205 * tone, 0.055], [0.17, 0.10, 0.09]);
    let rim = |i: usize| {
        let a = -FRAC_PI_2 + PI * i as f32 / n as f32;
        let d = PAD * (1.0 + 0.018 * (a * 7.0 + k as f32).sin());
        // A nick at one end of the hinge, as they have.
        v3(a.cos() * d, 0.0, a.sin() * if a > 1.45 { d * 0.72 } else { d })
    };
    for i in 0..n {
        let (a, c) = (rim(i), rim(i + 1));
        g.tint = shade(top, if i % 2 == 0 { 1.0 } else { 0.90 });
        let up = Vec3::Y * 0.050;
        g.tri(up, c + up, a + up);
        g.tint = under;
        g.tri(Vec3::ZERO, a, c);
        g.tint = shade(under, 1.3);
        g.quad(a, a + up * 1.7, c + up * 1.7, c);
        g.quad(c + up, c + up * 1.7, a + up * 1.7, a + up);
    }
    // Ribs, paler than the rest.
    g.tint = shade(top, 1.55);
    for i in 0..=8 {
        let a = -FRAC_PI_2 * 0.96 + PI * 0.96 * i as f32 / 8.0;
        let (d, s) = (v3(a.cos(), 0.0, a.sin()), v3(-a.sin(), 0.0, a.cos()));
        let y = Vec3::Y * 0.0515;
        g.tri(d * 0.05 + y - s * 0.012, d * 0.05 + y + s * 0.012, d * PAD * 0.93 + y);
        g.tri(d * 0.05 + y - s * 0.012, d * PAD * 0.93 + y, d * 0.05 + y + s * 0.012);
    }
    g.mesh
}

/// A flower on the water, at the edge of a pad.
fn bloom(g: &mut Geo, at: Vec3, dye: Tint) {
    g.mat(Mat::Grass, dye);
    for (ring, lift, l) in [(9usize, 0.35f32, 0.17f32), (8, 0.85, 0.145), (6, 1.7, 0.11)] {
        for k in 0..ring {
            let a = TAU * (k as f32 + ring as f32 * 0.3) / ring as f32;
            let out = v3(a.cos(), lift, a.sin()).normalize();
            leaf(g, at, v3(-a.cos() * lift, 1.0, -a.sin() * lift).normalize(), out, l);
        }
    }
    g.mat(Mat::Grass, [0.80, 0.56, 0.10]);
    for k in 0..6 {
        let a = TAU * k as f32 / 6.0;
        leaf(g, at + Vec3::Y * 0.01, v3(a.cos(), 0.2, a.sin()).normalize(), v3(a.cos() * 0.4, 1.0, a.sin() * 0.4).normalize(), 0.055);
    }
}

/// How high the top of the water stands at an hour.
fn level(h: f32) -> f32 {
    let x = crate::dials::read(LEVEL, h);
    FULL - FALL * x * x * (3.0 - 2.0 * x)
}

fn banks(b: &mut AreaBuilder) {
    b.solid("lawns", Support::Shell, |g| {
        turf(g, v2(-X, S + 0.4), v2(X, Z1));
        turf(g, v2(-X, Z0), v2(L.0 - 0.35, N - 0.4));
        turf(g, v2(L.1 + 0.2, Z0), v2(X, N - 0.4));
    });
    b.solid("pond", Support::Shell, |g| {
        g.mat(Mat::Earth, [0.20, 0.19, 0.12]);
        g.boxy(v3(-X - 0.3, BED - 0.4, N - 0.3), v3(X + 0.3, BED, S + 0.3));
        g.mat(Mat::Rubble, [0.52, 0.47, 0.38]);
        g.boxy(v3(-X - 0.3, BED - 0.3, S), v3(X + 0.3, -0.02, S + 0.45));
        for (a, c) in [(-X - 0.3, L.0), (L.1, X + 0.3)] {
            g.boxy(v3(a, BED - 0.6, N - 0.45), v3(c, -0.02, N));
        }
        for x in [-X, X] {
            g.boxy(v3(x - 0.24, BED - 0.3, N - 0.1), v3(x + 0.24, -0.35, S + 0.1));
        }
        // The sill of the sluice.
        g.boxy(v3(L.0 - 0.1, BED - 0.6, N - 0.42), v3(L.1 + 0.1, -1.36, N - 0.02));
        g.mat(Mat::Carved, shade(COPING, 0.90));
        let mut run = |x0: f32, x1: f32, z0: f32, z1: f32| {
            let n = ((x1 - x0) / 1.3).round().max(1.0) as usize;
            for k in 0..n {
                let (a, c) = (x0 + (x1 - x0) * k as f32 / n as f32, x0 + (x1 - x0) * (k + 1) as f32 / n as f32);
                g.bevel(v3(a + 0.003, -0.14, z0), v3(c - 0.003, 0.045, z1), 0.018);
            }
        };
        run(-X, X, S - 0.08, S + 0.50);
        run(-X, L.0 + 0.02, N - 0.50, N + 0.08);
        run(L.1 - 0.02, X, N - 0.50, N + 0.08);
    });
    b.solid("leat", Support::Shell, |g| {
        g.mat(Mat::Rubble, [0.44, 0.40, 0.33]);
        g.boxy(v3(L.0 - 0.4, -4.0, Z0 - 0.4), v3(L.1 + 0.4, -3.6, N));
        // A hair back from the wall of the pond, where they meet.
        for (a, c) in [(L.0 - 0.40, L.0 - 0.006), (L.1 + 0.006, L.1 + 0.42)] {
            g.boxy(v3(a, -3.8, Z0), v3(c, -0.02, N - 0.3));
        }
        g.mat(Mat::Carved, shade(COPING, 0.86));
        for (a, c, z0) in [(L.0 - 0.42, L.0 + 0.05, N - 0.5), (L.1 - 0.05, L.1 + 0.42, N - 0.5)] {
            let n = 14;
            for k in 0..n {
                let (p, q) = (Z0 + (z0 - Z0) * k as f32 / n as f32, Z0 + (z0 - Z0) * (k + 1) as f32 / n as f32);
                g.bevel(v3(a, -0.10, p + 0.003), v3(c, 0.045, q - 0.003), 0.015);
            }
        }
        // It goes out under the wall, through bars.
        g.mat(Mat::Rubble, BRICK);
        g.boxy(v3(L.0 - 0.1, -0.9, Z0 - 0.2), v3(L.1 + 0.1, 0.1, Z0 + 0.2));
        g.mat(Mat::Slate, [0.012, 0.014, 0.014]);
        g.boxy(v3(L.0 - 0.1, -3.7, Z0 - 0.25), v3(L.1 + 0.1, -0.85, Z0 - 0.1));
        g.mat(Mat::Iron, IRON);
        for k in 0..9 {
            let x = L.0 + 0.13 + (L.1 - L.0 - 0.26) * k as f32 / 8.0;
            g.bar(v3(x, -3.65, Z0 + 0.10), v3(x, -0.88, Z0 + 0.10), 0.018, 0.018, 6);
        }
    });
    // Down into it on this side, at any height of water.
    b.solid("water stairs", Support::Rests, |g| {
        for k in 0..13 {
            let (y, z) = (-0.2 * (k + 1) as f32, S - 0.28 * k as f32);
            g.mat(Mat::Carved, shade(COPING, 0.72 + 0.05 * (k * 7 % 4) as f32 - 0.016 * k as f32));
            let e = 0.005 * (k % 2) as f32;
            g.bevel(v3(-4.7 + e, BED - 0.1, z - if k == 12 { 0.95 } else { 0.29 }), v3(-3.0 - e, y, z + 0.02), 0.012);
        }
    });
    // And up out of it on the other, if it is high enough.
    b.solid("far steps", Support::Rests, |g| {
        g.mat(Mat::Carved, shade(COPING, 0.80));
        g.bevel(v3(-0.4, BED - 0.1, N - 0.1), v3(2.2, -0.25, N + 0.42), 0.015);
        g.mat(Mat::Carved, shade(COPING, 0.70));
        g.bevel(v3(-0.41, BED - 0.1, N + 0.30), v3(2.21, -0.55, N + 1.0), 0.015);
    });
}

fn mill_walls(b: &mut AreaBuilder) {
    let (xm, zm) = ((MX.0 + MX.1) * 0.5, (MZ.0 + MZ.1) * 0.5);
    let (w, d) = (MX.1 - MX.0, MZ.1 - MZ.0);
    let stone = 2.75;
    let walls = [
        (Iso::yaw(v3(xm, 0.0, MZ.1), 0.0), w, vec![DOOR], vec![Hole { x: -1.6, w: 1.1, sill: 3.4, spring: 4.6, rise: 0.0 }, Hole { x: 1.5, w: 1.1, sill: 3.4, spring: 4.6, rise: 0.0 }], vec![WINDOW]),
        (Iso::yaw(v3(xm, 0.0, MZ.0), PI), w, vec![], vec![Hole { x: 0.0, w: 1.1, sill: 3.4, spring: 4.6, rise: 0.0 }], vec![]),
        (Iso::yaw(v3(MX.0, 0.0, zm), -FRAC_PI_2), d, vec![], vec![], vec![Hole { x: AXLE.z - zm, w: 1.5, sill: LOFT, spring: 7.5, rise: 0.0 }]),
        (Iso::yaw(v3(MX.1, 0.0, zm), FRAC_PI_2), d, vec![Hole { x: 1.8, w: 0.9, sill: 1.0, spring: 2.0, rise: 0.0 }], vec![Hole { x: 1.8, w: 1.1, sill: 3.4, spring: 4.6, rise: 0.0 }], vec![]),
    ];
    b.solid("mill", Support::Shell, |g| {
        for (i, (at, l, low, mid, high)) in walls.iter().enumerate() {
            let h = l * 0.5;
            g.place(at.p, at.q, |g| {
                g.mat(Mat::Rubble, [0.66, 0.58, 0.46]);
                g.at(Vec3::Z * -0.15, |g| g.front(-h, h, -0.6, stone, 0.30, low));
                timbered(g, -h, h, stone, 5.35, 0.18, mid, LIME, 5400 + i as u64);
                timbered(g, -h, h, 5.35, EAVES, 0.18, high, LIME, 5410 + i as u64);
                for o in mid.iter().chain(low.iter().filter(|o| o.sill > 0.5)) {
                    houses::casement(g, *o, 0.18, None);
                }
                if i < 2 {
                    gable(g, *l, EAVES, 3.3, LIME);
                    // The back of it, for whoever is in the loft.
                    g.mat(Mat::Plaster, shade(LIME, 0.8));
                    g.tri(v3(h, EAVES, -0.18), v3(-h, EAVES, -0.18), v3(0.0, EAVES + 3.3, -0.18));
                }
            });
        }
        g.place(v3(xm, 0.0, zm), Quat::from_rotation_y(FRAC_PI_2), |g| roof(g, -d * 0.5, d * 0.5, -w * 0.5, w * 0.5, EAVES, 3.3, 0.38, [0.44, 0.34, 0.25], 5420));
        // Lower down it stands in the stream.
        g.mat(Mat::Rubble, [0.50, 0.45, 0.36]);
        g.boxy(v3(L.1, -3.7, MZ.0 - 0.02), v3(MX.0 + 0.15, -0.3, MZ.1 + 0.02));
        // Tie beams.
        g.mat(Mat::Wood, BEAM);
        for k in 0..4 {
            let z = MZ.0 + 1.0 + (d - 2.0) * k as f32 / 3.0;
            g.bevel(v3(MX.0 + 0.1, EAVES - 0.02, z - 0.09), v3(MX.1 - 0.1, EAVES + 0.18, z + 0.09), 0.012);
        }
    });
    // Floors: stone below, boards above, with a well for the stair.
    let (x0, x1, z0, z1) = (MX.0 + 0.17, MX.1 - 0.17, MZ.0 + 0.17, MZ.1 - 0.17);
    b.solid("mill floor", Support::Rests, |g| {
        g.mat(Mat::Cobble, shade(PATH, 0.70));
        g.boxy(v3(MX.0 + 0.1, -0.2, MZ.0 + 0.1), v3(MX.1 - 0.1, 0.03, MZ.1 - 0.02));
    });
    b.solid("loft floor", Support::Fixed, |g| {
        let mut r = Rng::new(5430);
        let mut z = z0;
        while z < z1 - 0.01 {
            let e = (z + 0.215).min(z1);
            g.mat(Mat::Wood, shade([0.50, 0.41, 0.29], r.range(0.80, 1.12)));
            let (ez, sz) = (e.min(z1), z);
            // Not over the stair.
            let x = if ez > WELL.2 - 0.01 && sz < WELL.3 + 0.01 { WELL.0 } else { x1 };
            g.bevel(v3(x0 + 0.014, LOFT - 0.05, sz + 0.002), v3(x, LOFT, ez - 0.002), 0.005);
            z = e;
        }
        g.mat(Mat::Wood, shade(BEAM, 0.9));
        for k in 0..6 {
            let z = z0 + 0.3 + (z1 - z0 - 0.6) * k as f32 / 5.0;
            let over = z > WELL.2 && z < WELL.3;
            g.boxy(v3(x0 - 0.02, LOFT - 0.26, z - 0.07), v3(if over { WELL.0 + 0.02 } else { x1 + 0.02 }, LOFT - 0.045, z + 0.07));
        }
        g.boxy(v3(WELL.0 - 0.08, LOFT - 0.28, WELL.2 - 0.1), v3(WELL.0, LOFT - 0.01, WELL.3 + 0.1));
    });
    b.solid("mill stair", Support::Rests, |g| {
        let n = 21;
        for k in 0..n - 1 {
            let y = LOFT * (k + 1) as f32 / n as f32;
            let z = FOOT + 0.24 * k as f32;
            g.mat(Mat::Wood, shade([0.50, 0.41, 0.29], 0.85 + 0.06 * (k % 3) as f32));
            g.bevel(v3(WELL.0 + 0.10, y - 0.045, z - 0.01), v3(x1 + 0.02, y, z + 0.27), 0.006);
        }
        g.mat(Mat::Wood, BEAM);
        let rise = LOFT / 21.0;
        for x in [WELL.0 + 0.07, x1 - 0.02] {
            let (a, c) = (v3(x, rise - 0.12, FOOT - 0.01), v3(x, LOFT - 0.10, FOOT + 4.85));
            let s = [v2(-0.03, -0.14), v2(0.03, -0.14), v2(0.03, 0.10), v2(-0.03, 0.10)];
            g.sweep(&s, &[a, c], Vec3::X, false, true);
        }
        g.bar(v3(WELL.0 + 0.07, 1.05, FOOT + 0.05), v3(WELL.0 + 0.07, LOFT + 0.75, FOOT + 4.55), 0.022, 0.022, 7);
        for k in 0..5 {
            let t = k as f32 / 4.0;
            let p = v3(WELL.0 + 0.07, rise + (LOFT - rise) * t * 0.93, FOOT + 0.10 + 4.70 * t * 0.95);
            g.bar(p, p + Vec3::Y * 0.92, 0.024, 0.024, 6);
        }
        // Round the top of it.
        for (a, c) in [(v3(WELL.0 - 0.04, LOFT, WELL.2 - 0.05), v3(WELL.0 - 0.04, LOFT, WELL.3 - 0.75)), (v3(WELL.0 - 0.04, LOFT, WELL.2 - 0.05), v3(x1, LOFT, WELL.2 - 0.05))] {
            let n = (a.distance(c) / 1.0).ceil() as usize;
            for k in 0..=n {
                let p = a.lerp(c, k as f32 / n as f32);
                g.bar(p - Vec3::Y * 0.02, p + Vec3::Y * 0.96, 0.024, 0.024, 6);
            }
            for y in [0.5f32, 0.95] {
                g.bar(a + Vec3::Y * y, c + Vec3::Y * y, 0.022, 0.022, 6);
            }
        }
    });
}
/// Openings in the front of the mill, from the middle of it.
const DOOR: Hole = Hole { x: 0.7, w: 1.12, sill: 0.0, spring: 2.12, rise: 0.0 };
const WINDOW: Hole = Hole { x: -0.6, w: 1.35, sill: 5.95, spring: 7.55, rise: 0.0 };
/// The hole the stair comes up through: x0, x1, z0, z1.
const WELL: (f32, f32, f32, f32) = (12.95, 14.23, -16.6, -11.90);
/// Where the stair starts from.
const FOOT: f32 = -16.72;

/// The wheel, its axle along x through the origin. `bare` is what one bumps into.
fn wheel(bare: bool) -> Mesh {
    let mut g = Geo::default();
    let x = Quat::from_rotation_z(-FRAC_PI_2);
    let half = 0.65;
    if bare {
        g.mat(Mat::Wood, [1.0; 3]);
        g.place(Vec3::ZERO, x, |g| g.lathe(&[v2(R - 0.55, -half), v2(R, -half), v2(R, half), v2(R - 0.55, half), v2(R - 0.55, -half)], 48));
    } else {
        let wet = [0.30, 0.27, 0.19];
        g.place(Vec3::ZERO, x, |g| {
            for s in [-1.0f32, 1.0] {
                g.mat(Mat::Wood, shade(wet, 1.1));
                let (a, c) = (s * half, s * (half - 0.07));
                g.lathe(&[v2(R - 0.52, a.min(c)), v2(R, a.min(c)), v2(R, a.max(c)), v2(R - 0.52, a.max(c)), v2(R - 0.52, a.min(c))], 48);
            }
        });
        for k in 0..40 {
            let a = TAU * k as f32 / 40.0;
            g.place(Vec3::ZERO, Quat::from_rotation_x(a), |g| {
                g.mat(Mat::Wood, shade(wet, 0.75 + 0.09 * (k * 5 % 4) as f32));
                g.boxy(v3(-half + 0.05, R - 0.50, -0.25), v3(half - 0.05, R - 0.45, 0.25));
                g.with(glam::Affine3A::from_rotation_translation(Quat::from_rotation_x(0.5), v3(0.0, R - 0.46, 0.0)), |g| g.boxy(v3(-half + 0.05, 0.0, -0.018), v3(half - 0.05, 0.47, 0.018)));
                // A slat of the outside, with a gap to the next for the water.
                g.boxy(v3(-half + 0.05, R - 0.045, -0.20), v3(half - 0.05, R - 0.004, 0.20));
            });
        }
        for k in 0..8 {
            g.place(Vec3::ZERO, Quat::from_rotation_x(TAU * (k as f32 + 0.5) / 8.0), |g| {
                for s in [-1.0f32, 1.0] {
                    g.mat(Mat::Wood, shade(wet, 1.25));
                    g.bevel(v3(s * 0.52 - 0.05, 0.20, -0.09), v3(s * 0.52 + 0.05, R - 0.42, 0.09), 0.01);
                }
            });
        }
        g.place(Vec3::ZERO, x, |g| {
            g.mat(Mat::Wood, shade(wet, 1.2));
            g.lathe(&[v2(0.0, -1.02), v2(0.10, -1.02), v2(0.10, -0.80), v2(0.26, -0.78), v2(0.26, 0.78), v2(0.17, 0.80), v2(0.17, 1.45), v2(0.0, 1.45)], 16);
            g.mat(Mat::Iron, IRON);
            for y in [-0.70f32, 0.70] {
                g.at(Vec3::Y * y, |g| g.lathe(&[v2(0.255, -0.05), v2(0.275, -0.05), v2(0.275, 0.05), v2(0.255, 0.05)], 16));
            }
        });
    }
    for k in 0..2 {
        g.place(Vec3::ZERO, Quat::from_rotation_x(PI * k as f32), |g| {
            g.mat(Mat::Wood, [0.36, 0.30, 0.20]);
            g.boxy(v3(-half + 0.01, R - 0.12, -0.72), v3(half - 0.01, R - 0.001, 0.72));
            g.place(Vec3::Y * (R - 0.02), Quat::from_rotation_x(-FRAC_PI_2), |g| if bare { slate(g, 0.62) } else { slate(g, 0.62); rose(g, 0.62) });
        });
    }
    g.mesh
}

fn works(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let runs = "water:runs";
    w.meshes.push(wheel(true));
    let bare = w.meshes.len() - 1;
    let me = part(w, "mill-wheel", area, Iso::new(AXLE, Quat::from_rotation_x(0.9)), wheel(false), Motion::Spin { axis: Vec3::X, rate: RATE }, Drive::Flag(runs), 0.8, Noise::Wood);
    w.parts[me].hull = Some(bare);
    w.parts[me].plumb = true;
    for k in 0..2 {
        let q = Quat::from_rotation_x(PI * k as f32);
        w.roses.push(Rose { area, part: Some(me), pose: Iso::new(q * v3(0.0, R + 0.022, 0.0), q * Quat::from_rotation_x(-FRAC_PI_2)), r: 0.62 });
    }
    // What it turns indoors.
    let mut g = Geo::default();
    g.place(Vec3::ZERO, Quat::from_rotation_z(-FRAC_PI_2), |g| {
        g.mat(Mat::Wood, [0.40, 0.31, 0.20]);
        g.lathe(&[v2(0.92, -0.07), v2(1.18, -0.07), v2(1.18, 0.07), v2(0.92, 0.07), v2(0.92, -0.07)], 36);
        g.lathe(&[v2(0.0, -0.45), v2(0.17, -0.45), v2(0.17, 0.12), v2(0.0, 0.12)], 14);
        g.mat(Mat::Wood, [0.62, 0.50, 0.32]);
        for k in 0..40 {
            let a = TAU * k as f32 / 40.0;
            g.place(Vec3::ZERO, Quat::from_rotation_y(a), |g| g.boxy(v3(1.08, 0.06, -0.025), v3(1.15, 0.15, 0.025)));
        }
    });
    g.mat(Mat::Wood, [0.36, 0.28, 0.18]);
    for k in 0..4 {
        g.place(Vec3::ZERO, Quat::from_rotation_x(PI * k as f32 / 4.0), |g| g.bevel(v3(-0.05, -0.98, -0.055), v3(0.05, 0.98, 0.055), 0.008));
    }
    part(w, "pit-wheel", area, Iso::new(v3(8.75, AXLE.y, AXLE.z), Quat::IDENTITY), g.mesh, Motion::Spin { axis: Vec3::X, rate: RATE }, Drive::Flag(runs), 0.8, Noise::Wood);
    let mut g = Geo::default();
    g.mat(Mat::Wood, [0.44, 0.34, 0.22]);
    g.lathe(&[v2(0.0, 0.0), v2(0.13, 0.0), v2(0.13, 4.40), v2(0.0, 4.40)], 12);
    for y in [1.72f32, 2.42] {
        g.at(Vec3::Y * y, |g| g.lathe(&[v2(0.0, 0.0), v2(0.44, 0.0), v2(0.44, 0.06), v2(0.0, 0.06)], 24));
    }
    for k in 0..12 {
        let a = TAU * k as f32 / 12.0;
        let o = v3(a.cos(), 0.0, a.sin()) * 0.38;
        g.bar(o + Vec3::Y * 1.74, o + Vec3::Y * 2.44, 0.032, 0.032, 6);
    }
    part(w, "mill-shaft", area, Iso::new(v3(9.42, 0.95, AXLE.z), Quat::IDENTITY), g.mesh, Motion::Spin { axis: Vec3::Y, rate: -0.46 }, Drive::Flag(runs), 0.8, Noise::None);
    b.solid("stones", Support::Rests, |g| g.at(v3(9.42, 0.03, AXLE.z), |g| {
        g.mat(Mat::Wood, [0.46, 0.36, 0.24]);
        g.lathe(&[v2(0.98, 0.0), v2(0.98, 0.52), v2(1.02, 0.54), v2(1.02, 0.60), v2(0.0, 0.60)], 28);
        g.mat(Mat::Wood, [0.56, 0.45, 0.30]);
        g.lathe(&[v2(0.86, 0.59), v2(0.86, 0.94), v2(0.82, 0.97), v2(0.20, 0.97), v2(0.20, 0.90)], 28);
        g.mat(Mat::Iron, IRON);
        for y in [0.66f32, 0.87] {
            g.at(Vec3::Y * y, |g| g.lathe(&[v2(0.858, 0.0), v2(0.868, 0.0), v2(0.868, 0.03), v2(0.858, 0.03)], 28));
        }
        g.mat(Mat::Wood, [0.50, 0.40, 0.26]);
        g.with(glam::Affine3A::from_rotation_translation(Quat::from_rotation_x(0.6), v3(0.55, 0.44, 0.78)), |g| g.boxy(v3(-0.10, -0.03, 0.0), v3(0.10, 0.0, 0.40)));
    }));
    // Bearings.
    b.solid("bearing", Support::Rests, |g| {
        g.mat(Mat::Wood, [0.38, 0.30, 0.20]);
        for s in [-1.0f32, 1.0] {
            g.bar(v3(5.50, -0.05, AXLE.z + s * 0.75), v3(5.50, AXLE.y - 0.02, AXLE.z + s * 0.10), 0.085, 0.075, 6);
        }
        g.bevel(v3(5.40, AXLE.y - 0.22, AXLE.z - 0.24), v3(5.62, AXLE.y - 0.10, AXLE.z + 0.24), 0.01);
        g.bevel(v3(5.42, 0.78, AXLE.z - 0.55), v3(5.58, 0.92, AXLE.z + 0.55), 0.01);
    });

    // The door it used to need a ladder for.
    let mut g = Geo::default();
    g.at(v3(0.0, 0.0, 0.0), |g| {
        let mut r = Rng::new(5440);
        for k in 0..9 {
            g.mat(Mat::Wood, shade([0.42, 0.20, 0.15], r.range(0.85, 1.12)));
            let (a, c) = (-0.80 + 1.6 * k as f32 / 9.0, -0.80 + 1.6 * (k + 1) as f32 / 9.0);
            g.bevel(v3(a + 0.003, 0.02, -0.02), v3(c - 0.003, 1.99, 0.02), 0.006);
        }
        g.mat(Mat::Wood, [0.30, 0.15, 0.11]);
        for y in [0.25f32, 1.66] {
            g.bevel(v3(-0.80, y, 0.015), v3(0.80, y + 0.13, 0.045), 0.006);
        }
    });
    let q = Quat::from_rotation_y(-FRAC_PI_2);
    let hatch = part(w, "loft-door", area, Iso::new(v3(MX.0 + 0.27, LOFT, AXLE.z + 1.68), q), g.mesh, Motion::Slide(v3(0.0, 0.0, -1.68)), Drive::Flag(runs), 1.1, Noise::Wood);
    w.parts[hatch].noise = Noise::Wood;
    b.a.signs.push(Sign { text: "SHUT\nWHILE SHE TURNS", pose: Iso::new(v3(0.0, 1.12, 0.021), Quat::IDENTITY), w: 1.3, h: 0.44, size: 0.145, ink: [3.0, 2.8, 2.3], on: Some(hatch), ..Default::default() });
    b.solid("loft ledge", Support::Fixed, |g| {
        g.mat(Mat::Wood, [0.44, 0.36, 0.25]);
        g.bevel(v3(7.36, LOFT - 0.09, AXLE.z - 0.78), v3(MX.0 + 0.012, LOFT, AXLE.z + 0.78), 0.01);
        for s in [-0.6f32, 0.6] {
            g.bar(v3(7.45, LOFT - 0.10, AXLE.z + s), v3(MX.0 + 0.02, LOFT - 0.62, AXLE.z + s), 0.04, 0.04, 6);
        }
    });

    // Somewhere to wait for it, over the stream on the far side.
    b.solid("landing stage", Support::Rests, |g| {
        let (z0, z1) = (-22.0, -19.95);
        let mut r = Rng::new(5450);
        for k in 0..14 {
            g.mat(Mat::Wood, shade([0.48, 0.40, 0.28], r.range(0.82, 1.12)));
            let (a, c) = (4.6 + 3.2 * k as f32 / 14.0, 4.6 + 3.2 * (k + 1) as f32 / 14.0);
            g.bevel(v3(a + 0.003, STAGE - 0.055, z0), v3(c - 0.003, STAGE, z1), 0.006);
        }
        g.mat(Mat::Wood, [0.36, 0.29, 0.20]);
        for z in [z0 + 0.12, z1 - 0.14] {
            g.bevel(v3(4.6, STAGE - 0.20, z - 0.06), v3(7.95, STAGE - 0.05, z + 0.06), 0.008);
            for x in [4.72f32, 7.95] {
                g.bar(v3(x, -0.1, z), v3(x, STAGE - 0.05, z), 0.07, 0.07, 7);
            }
        }
        for k in 0..4 {
            let y = STAGE * (k + 1) as f32 / 5.0;
            g.mat(Mat::Wood, shade([0.48, 0.40, 0.28], 0.86 + 0.06 * (k % 2) as f32));
            g.bevel(v3(3.32 + 0.32 * k as f32, y - 0.05, z0 + 0.25), v3(3.32 + 0.32 * (k + 1) as f32 + 0.02, y, z1 - 0.25), 0.008);
            g.boxy(v3(3.40 + 0.32 * k as f32, 0.0, z0 + 0.35), v3(3.32 + 0.32 * (k + 1) as f32, y - 0.04, z0 + 0.43));
            g.boxy(v3(3.40 + 0.32 * k as f32, 0.0, z1 - 0.43), v3(3.32 + 0.32 * (k + 1) as f32, y - 0.04, z1 - 0.35));
        }
        g.mat(Mat::Wood, [0.40, 0.32, 0.22]);
        for (a, c) in [(v3(4.7, STAGE, z0 + 0.05), v3(7.76, STAGE, z0 + 0.05)), (v3(7.76, STAGE, z0 + 0.05), v3(7.76, STAGE, z1 - 0.10))] {
            let n = (a.distance(c) / 1.0).round() as usize;
            for k in 0..=n {
                let p = a.lerp(c, k as f32 / n as f32);
                g.bar(p - Vec3::Y * 0.03, p + Vec3::Y * 0.98, 0.028, 0.028, 6);
            }
            for y in [0.52f32, 0.97] {
                g.bar(a + Vec3::Y * y, c + Vec3::Y * y, 0.024, 0.024, 6);
            }
        }
    });
    // And something to read there.
    let post = v3(4.28, 0.0, -19.55);
    b.solid("wheel board post", Support::Rests, |g| {
        g.mat(Mat::Wood, [0.38, 0.30, 0.20]);
        g.bevel(v3(post.x - 0.045, -0.1, post.z - 0.045), v3(post.x + 0.045, 1.86, post.z + 0.045), 0.008);
    });
    board(b, "wheel board", Iso::new(post + v3(-0.057, 1.55, 0.0), Quat::from_rotation_y(-FRAC_PI_2)), (0.84, 0.50), 0.064, "THE LADDER HAS GONE\nto the town, for the lanterns.\nUntil it is back the way up\nis the boy's idea.\nI don't use it myself.", [0.78, 0.73, 0.58], [0.12, 0.10, 0.07]);
}

fn loft(w: &mut World, b: &mut AreaBuilder, area: usize) {
    // Two shutters on the loft window, which open outwards for a voice.
    let xm = (MX.0 + MX.1) * 0.5;
    let mid = v3(xm + WINDOW.x, 0.0, MZ.1);
    for s in [-1.0f32, 1.0] {
        let mut g = Geo::default();
        let half = WINDOW.w * 0.5;
        g.mat(Mat::Wood, [0.24, 0.33, 0.26]);
        for k in 0..4 {
            let (a, c) = (half * k as f32 / 4.0, half * (k + 1) as f32 / 4.0);
            g.bevel(v3((-s * a).min(-s * c) + 0.002, 0.0, -0.022), v3((-s * a).max(-s * c) - 0.002, WINDOW.spring - WINDOW.sill, 0.022), 0.005);
        }
        g.mat(Mat::Iron, IRON);
        for y in [0.28f32, 1.28] {
            g.bevel(v3((-s * 0.0).min(-s * half * 0.9), y - 0.025, 0.020), v3((-s * 0.0).max(-s * half * 0.9), y + 0.025, 0.030), 0.002);
        }
        part(w, if s < 0.0 { "mill-shutter-l" } else { "mill-shutter-r" }, area, Iso::new(mid + v3(s * half, WINDOW.sill, 0.05), Quat::IDENTITY), g.mesh, Motion::Turn { axis: Vec3::Y, angle: s * 2.2 }, Drive::Flag("mill-shutter"), 0.7, Noise::Wood);
    }
    let at = mid + v3(0.0, (WINDOW.sill + WINDOW.spring) * 0.5, -0.1);
    w.tuned.push(Tuned { id: "mill-shutter", area, pos: at, note: 440.0, flag: "mill-shutter", toggles: true, when: "", deaf: "", within: 5.0, faint: "Up in the mill a pair of shutters answers, faintly, like somebody calling back from another room.", astride: None });
    b.interact(Interact::new("mill-shutters", "Look at the shutters", Verb::Listen(&["Two shutters, no catch, and a chalk mark on each: A, and A. Knocked on, they both hum the same note."]), at, 0.55, 2.2).facing(Vec3::NEG_Z).until("mill-shutter"));

    // The lamp on its stand.
    let to = v3(DIAL.x - LAMP.x, 0.0, DIAL.z - LAMP.z);
    let tilt = ((LAMP.y - (DIAL.y + 0.15 + PLATE + 0.13)) / to.length()).atan();
    let d = v3(0.0, -tilt.sin(), -tilt.cos());
    let q = Quat::from_rotation_arc(Vec3::NEG_Z, to.normalize()) * Quat::from_rotation_y(3.0 * NOTCH);
    b.solid("lamp stand", Support::Rests, |g| g.at(v3(LAMP.x, LOFT, LAMP.z), |g| {
        g.mat(Mat::Wood, [0.40, 0.31, 0.20]);
        for k in 0..3 {
            let a = 0.5 + TAU * k as f32 / 3.0;
            g.bar(v3(0.42 * a.cos(), 0.0, 0.42 * a.sin()), v3(0.05 * a.cos(), 0.95, 0.05 * a.sin()), 0.026, 0.022, 7);
        }
        g.mat(Mat::Iron, IRON);
        g.lathe(&[v2(0.0, 0.90), v2(0.085, 0.90), v2(0.085, 0.97), v2(0.16, 0.99), v2(0.16, 1.005), v2(0.0, 1.005)], 20);
    }));
    let mut g = Geo::default();
    let body = |g: &mut Geo, plain: bool| {
        g.mat(Mat::Iron, IRON);
        g.lathe(&[v2(0.0, -0.392), v2(0.045, -0.392), v2(0.045, -0.24), v2(0.0, -0.24)], 12);
        g.place(Vec3::ZERO, Quat::from_rotation_x(-tilt), |g| {
            g.mat(Mat::Bronze, [0.62, 0.48, 0.24]);
            g.place(Vec3::ZERO, Quat::from_rotation_x(-FRAC_PI_2), |g| {
                if plain {
                    g.lathe(&[v2(0.0, -0.20), v2(0.17, -0.20), v2(0.17, 0.30), v2(0.0, 0.30)], 14);
                } else {
                    g.lathe(&[v2(0.0, -0.215), v2(0.10, -0.205), v2(0.155, -0.16), v2(0.165, -0.10), v2(0.165, 0.10), v2(0.18, 0.11), v2(0.18, 0.13), v2(0.165, 0.14), v2(0.165, 0.27), v2(0.185, 0.28), v2(0.185, 0.31), v2(0.150, 0.31), v2(0.148, 0.255)], 28);
                    g.lathe(&[v2(0.148, 0.10), v2(0.150, -0.10), v2(0.10, -0.18), v2(0.0, -0.195)], 24);
                }
            });
            if plain {
                // Handles to push at, as thick as a hand on them.
                for s in [-1.0f32, 1.0] {
                    g.boxy(v3(s * 0.145 - 0.045, -0.045, 0.15), v3(s * 0.145 + 0.045, 0.045, 0.46));
                }
            } else {
                // Its chimney, a yoke, and two handles to swing it by.
                g.lathe(&[v2(0.050, 0.15), v2(0.050, 0.27), v2(0.075, 0.29), v2(0.040, 0.33), v2(0.0, 0.335)], 14);
                g.mat(Mat::Iron, IRON);
                for s in [-1.0f32, 1.0] {
                    g.bar(v3(s * 0.165, 0.0, 0.0), v3(s * 0.215, 0.0, 0.0), 0.018, 0.018, 8);
                    g.bar(v3(s * 0.205, 0.02, 0.0), v3(s * 0.10, -0.30, 0.0), 0.013, 0.013, 6);
                    g.bar(v3(s * 0.12, 0.0, 0.17), v3(s * 0.15, 0.0, 0.36), 0.012, 0.012, 6);
                    g.mat(Mat::Wood, [0.45, 0.28, 0.16]);
                    g.bar(v3(s * 0.15, 0.0, 0.34), v3(s * 0.165, 0.0, 0.45), 0.018, 0.016, 8);
                    g.mat(Mat::Iron, IRON);
                }
                g.mat(Mat::Glow, [0.045, 0.036, 0.020]);
                g.place(v3(0.0, 0.0, -0.262), Quat::from_rotation_x(-FRAC_PI_2), |g| g.lathe(&[v2(0.150, 0.0), v2(0.11, 0.022), v2(0.06, 0.034), v2(0.0, 0.038)], 24));
            }
        });
    };
    body(&mut g, false);
    let mut plain = Geo::default();
    body(&mut plain, true);
    let me = part(w, "mill-lamp", area, Iso::new(LAMP, q), g.mesh, Motion::Step { axis: Vec3::Y, step: NOTCH }, Drive::Hand, 2.2, Noise::Iron);
    w.meshes.push(plain.mesh);
    w.parts[me].hull = Some(w.meshes.len() - 1);
    w.wicks.push(WickDef { id: "mill-lamp".into(), area, pos: Quat::from_rotation_x(-tilt) * v3(0.0, 0.345, 0.0), body: None, part: Some(me), fuel: Fuel::Candle, lit: false, shadow: false, mesh: None });
    w.lenses.push(Lens { area, on: Some(me), focus: Vec3::ZERO, pos: d * 0.42, dir: d });

    // Sacks, a bin, a hoist, and the miller's book.
    b.solid("sacks", Support::Rests, |g| {
        let mut r = Rng::new(5460);
        for (x, z, n) in [(9.0f32, -17.3f32, 2), (9.65, -17.35, 1), (10.3, -17.2, 2), (8.75, -16.55, 1), (8.75, -11.4, 1)] {
            for k in 0..n {
                g.mat(Mat::Cloth, shade([0.62, 0.52, 0.36], r.range(0.86, 1.1)));
                let (fat, h) = (0.29, 0.62);
                g.place(v3(x + r.s() * 0.03, LOFT + 0.58 * k as f32, z), Quat::from_rotation_y(r.f() * 3.0), |g| g.lathe(&[v2(0.0, 0.0), v2(fat * 0.9, 0.01), v2(fat, 0.12), v2(fat * 0.97, h * 0.55), v2(fat * 0.62, h * 0.82), v2(0.075, h * 0.90), v2(0.115, h), v2(0.0, h * 0.97)], 14));
            }
        }
        for (x, z, r0) in [(12.2f32, -14.6f32, 0.30f32), (10.0, -15.9, 0.27)] {
            g.at(v3(x, LOFT, z), |g| cask(g, r0, 0.72, false));
        }
    });
    b.solid("hoist", Support::Hangs, |g| {
        g.mat(Mat::Iron, IRON);
        // From the third of the tie beams.
        let p = v3(9.6, EAVES, MZ.0 + 1.0 + (MZ.1 - MZ.0 - 2.0) * 2.0 / 3.0);
        g.bar(p + v3(0.0, 0.05, 0.0), p - Vec3::Y * 0.12, 0.012, 0.012, 6);
        g.place(p - Vec3::Y * 0.22, Quat::from_rotation_z(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.035), v2(0.12, -0.035), v2(0.09, 0.0), v2(0.12, 0.035), v2(0.0, 0.035)], 18));
        g.mat(Mat::Leather, [0.52, 0.42, 0.27]);
        g.bar(p - v3(0.0, 0.22, -0.09), p - v3(0.0, 1.25, -0.09), 0.014, 0.014, 6);
        g.mat(Mat::Iron, IRON);
        let hook: Vec<Vec3> = (0..=8).map(|i| { let a = -1.4 + 3.9 * i as f32 / 8.0; p + v3(0.0, -1.34 - 0.055 * a.sin(), 0.09 - 0.055 * a.cos()) }).collect();
        g.sweep(&ngon(6, 0.009, 0.0), &hook, Vec3::X, false, true);
    });
    let desk = v3(11.95, LOFT, -12.55);
    let _ = desk;
    let top = v3(12.2, LOFT + 0.721, -14.6);
    b.solid("mill book", Support::Rests, |g| g.place(top, Quat::from_rotation_y(-1.3), |g| props::open_book(g, 0.36, [0.30, 0.20, 0.12], 14)));
    b.interact(Interact::new("mill-book", "Read the miller's book", Verb::Read("mill-book"), top + Vec3::Y * 0.05, 0.25, 2.3));

    // Out at the bottom, once somebody has been in.
    let door = Iso::yaw(v3(xm + DOOR.x - DOOR.w * 0.5 + 0.01, 0.034, MZ.1 - 0.06), 0.0);
    let mut g = Geo::default();
    houses::door(&mut g, Hole { x: DOOR.w * 0.5 - 0.01, w: DOOR.w - 0.02, sill: 0.0, spring: DOOR.spring - 0.045, rise: 0.0 }, 0.0, [0.24, 0.33, 0.26]);
    part(w, "mill-door", area, door, g.mesh, Motion::Turn { axis: Vec3::Y, angle: -1.9 }, Drive::Flag("mill-open"), 0.9, Noise::Wood);
    let p = v3(xm + DOOR.x, 1.10, MZ.1 - 0.06);
    b.interact(Interact::new("mill-bar", "Lift the bar", Verb::Set("mill-open"), p, 0.55, 2.1).facing(Vec3::NEG_Z).until("mill-open"));
    b.interact(Interact::new("mill-door", "Try the door", Verb::Listen(&["Barred, on the other side. Through the keyhole there is a good deal of machinery, waiting.", "Still barred. The miller went in by the loft, and so must have come out by here."]), p, 0.55, 2.1).facing(Vec3::Z).until("mill-open"));
}

pub fn build(w: &mut World, kinds: &Kinds, sown: &Sown) -> usize {
    let area = w.areas.len();
    let mut b = AreaBuilder::new("water-garden", "The Water Garden");
    b.a.open_sky = true;
    b.a.day = Some(("water", sky));
    b.a.env = sky(FOUR);
    w.dials.push(dial("water", area, DIAL + Vec3::Y * (0.15 + PLATE), 2.6, "", super::REST));
    spans(w, "water", &[("water:runs", 4.5, 10.6), ("water:five", 16.5, 18.2)]);

    let ground = lie(34.0);
    b.solid("ground", Support::Shell, |g| land_round(g, 120.0, &ground, v2(-X - 0.1, Z0 - 0.1), v2(X + 0.1, Z1 + 0.1)));
    let c = [v2(-X, Z0), v2(X, Z0), v2(X, Z1), v2(-X, Z1)];
    b.solid("walls", Support::Shell, |g| yard(g, &c, H, &[(2, X)]));
    way(&mut b, "green", c[2], c[3], X);
    banks(&mut b);
    b.solid("paths", Support::Rests, |g| {
        for (lo, hi) in [(v2(-1.25, 8.4), v2(1.25, Z1 + 0.3)), (v2(-X + 1.6, S + 0.5), v2(X - 1.6, 5.0)), (v2(0.0, -21.8), v2(1.8, N - 0.5)), (v2(1.8, -21.8), v2(3.4, -20.1)), (v2(1.8, -9.05), v2(5.3, N - 0.5)), (v2(L.1 + 0.42, MZ.1 - 0.02), v2(X - 0.25, N - 0.5))] {
            path(g, lo, hi);
        }
        g.at(DIAL, |g| {
            g.mat(Mat::Cobble, shade(PATH, 0.96));
            g.at(Vec3::Y * -0.10, |g| g.cylinder(Vec3::ZERO, 1.95, 0.120, 40));
            g.mat(Mat::Carved, COPING);
            g.lathe(&[v2(0.98, 0.0), v2(0.98, 0.075), v2(0.95, 0.085), v2(0.62, 0.085), v2(0.62, 0.145), v2(0.60, 0.15), v2(0.0, 0.15)], 40);
        });
    });
    b.solid("footbridge", Support::Fixed, |g| {
        // Two bearers, from bank to bank.
        g.mat(Mat::Wood, [0.34, 0.28, 0.19]);
        for z in [-8.72f32, -8.21] {
            g.bevel(v3(L.0 - 0.34, -0.15, z - 0.06), v3(L.1 + 0.34, 0.006, z + 0.06), 0.01);
        }
        for k in 0..7 {
            g.mat(Mat::Wood, shade([0.48, 0.40, 0.28], 0.86 + 0.05 * (k * 3 % 4) as f32));
            let (a, c) = (L.0 - 0.45 + 3.0 * k as f32 / 7.0, L.0 - 0.45 + 3.0 * (k + 1) as f32 / 7.0);
            g.bevel(v3(a + 0.003, 0.0, -8.98), v3(c - 0.003, 0.070, -7.95), 0.008);
        }
    });
    sundial(w, &mut b, area, "water", "water-shadow", DIAL + Vec3::Y * 0.15, true);

    // The sluice, wound up a long time ago and left.
    b.solid("sluice", Support::Rests, |g| {
        g.mat(Mat::Wood, [0.36, 0.30, 0.21]);
        for x in [L.0 + 0.06, L.1 - 0.06] {
            g.bevel(v3(x - 0.07, -1.5, N - 0.32), v3(x + 0.07, 1.52, N - 0.14), 0.01);
        }
        g.bevel(v3(L.0 - 0.12, 1.42, N - 0.34), v3(L.1 + 0.12, 1.60, N - 0.12), 0.01);
        for k in 0..4 {
            g.bevel(v3(L.0 + 0.14, 0.12 + 0.21 * k as f32, N - 0.265), v3(L.1 - 0.14, 0.325 + 0.21 * k as f32, N - 0.205), 0.006);
        }
        g.mat(Mat::Iron, IRON);
        let x = (L.0 + L.1) * 0.5;
        g.bar(v3(x, 0.5, N - 0.235), v3(x, 2.0, N - 0.235), 0.022, 0.022, 8);
        g.at(v3(x, 1.60, N - 0.235), |g| g.lathe(&[v2(0.0, 0.0), v2(0.10, 0.0), v2(0.08, 0.10), v2(0.05, 0.14), v2(0.0, 0.14)], 12));
        for k in 0..4 {
            g.place(v3(x, 1.76, N - 0.235), Quat::from_rotation_y(PI * k as f32 / 4.0), |g| g.bar(v3(-0.30, 0.0, 0.0), v3(0.30, 0.0, 0.0), 0.012, 0.012, 6));
        }
        g.at(v3(x, 1.76, N - 0.235), |g| { let ring: Vec<Vec3> = (0..24).map(|i| { let a = TAU * i as f32 / 24.0; v3(0.30 * a.cos(), 0.0, 0.30 * a.sin()) }).collect(); g.sweep(&ngon(6, 0.014, 0.0), &ring, Vec3::Y, true, false) });
    });
    board(&mut b, "sluice board", Iso::yaw(v3(L.0 - 0.75, 1.05, N - 0.70), 0.35), (0.86, 0.40), 0.062, "SHE TURNS\nas long as there is water\nover the sill, and no longer.\nThat is until about half past ten.", [0.78, 0.73, 0.58], [0.12, 0.10, 0.07]);
    b.solid("sluice post", Support::Rests, |g| {
        g.mat(Mat::Wood, [0.38, 0.30, 0.20]);
        g.place(v3(L.0 - 0.75, 0.0, N - 0.70), Quat::from_rotation_y(0.35), |g| g.bevel(v3(-0.04, -0.1, -0.09), v3(0.04, 1.22, -0.011), 0.006));
    });

    // The water.
    let still = |g: &mut Geo| {
        for v in &mut g.mesh.verts {
            v.mat |= STILL;
        }
    };
    let mut g = Geo::new(Mat::Glow);
    g.mat(Mat::Glow, [1.0; 3]);
    for (x0, x1) in [(-X + 0.1, 0.0), (0.0, X - 0.1)] {
        g.quad(v3(x0, FULL, S), v3(x1, FULL, S), v3(x1, FULL, N), v3(x0, FULL, N));
    }
    still(&mut g);
    // Small leaves that nobody could stand on.
    let mut r = Rng::new(5470);
    for _ in 0..150 {
        let p = v3(r.range(-X + 0.6, X - 0.6), FULL + 0.012 + 0.006 * r.f(), r.range(N + 0.4, S - 0.4));
        if LILIES.iter().any(|l| v2(l.0 - p.x, l.1 - p.z).length() < PAD + 0.45) || p.x > -4.95 && p.x < -2.8 && p.z > -0.8 || p.x > -0.8 && p.x < 2.6 && p.z < N + 1.4 {
            continue;
        }
        let (l, a) = (r.range(0.10, 0.26), r.f() * TAU);
        g.mat(Mat::Grass, shade([0.115, 0.190, 0.055], r.range(0.75, 1.25)));
        let at = |k: usize| { let t = a + 0.25 + (TAU - 0.5) * k as f32 / 9.0; p + v3(t.cos(), 0.0, t.sin()) * l };
        for k in 0..9 {
            g.tri(p, at(k + 1), at(k));
        }
        if r.chance(0.10) {
            bloom(&mut g, p + v3(l * 0.9, 0.0, 0.0), if r.chance(0.5) { [0.95, 0.90, 0.86] } else { [0.93, 0.52, 0.62] });
        }
    }
    let top = part(w, "pond", area, Iso::ID, g.mesh, Motion::Slide(Vec3::NEG_Y * FALL), Drive::Hours("water", LEVEL), 0.22, Noise::None);
    w.parts[top].solid = false;
    for (k, &(x, z, turn)) in LILIES.iter().enumerate() {
        for s in 0..2 {
            let mut m = half_pad(k * 2 + s);
            if s == 0 {
                let mut g = Geo::default();
                g.add(&m);
                bloom(&mut g, v3(PAD * 0.72, 0.055, PAD * 0.42), if k % 2 == 0 { [0.95, 0.90, 0.86] } else { [0.93, 0.52, 0.62] });
                m = g.mesh;
            }
            let ids = [["lily-0a", "lily-0b"], ["lily-1a", "lily-1b"], ["lily-2a", "lily-2b"], ["lily-3a", "lily-3b"], ["lily-4a", "lily-4b"], ["lily-5a", "lily-5b"], ["lily-6a", "lily-6b"], ["lily-7a", "lily-7b"]];
            let shut = 1.44;
            let q = Quat::from_rotation_y(turn + PI * s as f32) * Quat::from_rotation_z(shut);
            let me = part(w, ids[k][s], area, Iso::new(v3(x, FULL + 0.015, z), q), m, Motion::Turn { axis: Vec3::Z, angle: -shut }, Drive::Hours("water", OPEN), 0.5, Noise::None);
            w.parts[me].on = Some(top);
        }
    }
    // The stream under the wheel.
    let mut g = Geo::new(Mat::Glow);
    g.mat(Mat::Glow, [1.05, 1.08, 1.1]);
    g.quad(v3(L.0 - 0.02, -1.15, N - 0.3), v3(L.1 + 0.02, -1.15, N - 0.3), v3(L.1 + 0.02, -1.15, Z0 - 0.15), v3(L.0 - 0.02, -1.15, Z0 - 0.15));
    still(&mut g);
    let me = part(w, "stream", area, Iso::new(Vec3::NEG_Y * 2.2, Quat::IDENTITY), g.mesh, Motion::Slide(Vec3::Y * 2.2), Drive::Flag("water:runs"), 0.45, Noise::None);
    w.parts[me].solid = false;

    // What the hour does to it, painted on a post that stands in it.
    let post = v3(-6.1, 0.0, S - 1.35);
    b.solid("gauge", Support::Rests, |g| {
        g.mat(Mat::Wood, [0.80, 0.76, 0.64]);
        g.bevel(v3(post.x - 0.16, BED - 0.1, post.z - 0.05), v3(post.x + 0.16, 0.42, post.z + 0.03), 0.01);
        g.mat(Mat::Wood, [0.25, 0.20, 0.15]);
        for h in [5.0f32, 7.0, 9.0, 11.0, 13.0, 15.0, 17.0] {
            g.boxy(v3(post.x - 0.155, level(h) - 0.008, post.z - 0.055), v3(post.x + 0.155, level(h) + 0.008, post.z - 0.02));
        }
    });
    for (h, t) in [(5.0f32, "V"), (7.0, "VII"), (9.0, "IX"), (11.0, "XI"), (13.0, "I"), (15.0, "III"), (17.0, "V")] {
        for s in [-1.0f32, 1.0] {
            let q = Quat::from_rotation_y(if s < 0.0 { PI } else { 0.0 });
            b.a.signs.push(Sign { text: t, pose: Iso::new(v3(post.x, level(h) + 0.115, post.z + if s < 0.0 { -0.0506 } else { 0.0306 }), q), w: 0.30, h: 0.20, size: 0.150, ink: [0.14, 0.11, 0.08], ..Default::default() });
        }
    }
    let q = v3(-2.45, 0.0, S + 0.72);
    b.solid("lily post", Support::Rests, |g| {
        g.mat(Mat::Wood, [0.38, 0.30, 0.20]);
        g.bevel(v3(q.x - 0.04, -0.1, q.z - 0.10), v3(q.x + 0.04, 1.10, q.z - 0.013), 0.006);
    });
    board(&mut b, "lily board", Iso::yaw(q + Vec3::Y * 0.92, 0.0), (0.92, 0.42), 0.062, "LILIES\nOpen at eight. They will bear\na gardener, going steadily.\nThe mud will bear nobody.", [0.78, 0.73, 0.58], [0.12, 0.10, 0.07]);

    mill_walls(&mut b);
    works(w, &mut b, area);
    loft(w, &mut b, area);

    // Yew drums round the dial, seats, hedges.
    let mut yews = Hedges::default();
    b.solid("yews", Support::Rests, |g| {
        for (i, (x, z)) in [(-2.55f32, 7.35f32), (2.55, 7.35), (-2.3, 9.5), (2.3, 9.5)].into_iter().enumerate() {
            yews.boxed(g, v3(x - 0.48, 0.0, z - 0.48), v3(x + 0.48, 1.30, z + 0.48), 5500 + 4 * i as u64);
            yews.lump(g, &Iso::ID, v3(x, 1.62, z), Vec3::splat(0.40), 5520 + i as u64);
            stems(g, &Iso::ID, &[vec![v3(x, 0.8, z), v3(x, 1.5, z)]]);
        }
        yews.run(g, v2(-X + 0.75, 5.9), v2(-X + 0.75, Z1 - 0.4), 0.9, 1.5, 5540);
        yews.run(g, v2(X - 0.75, 5.9), v2(X - 0.75, Z1 - 0.4), 0.9, 1.5, 5550);
        yews.run(g, v2(-X + 1.3, Z0 + 0.75), v2(4.6, Z0 + 0.75), 0.9, 1.7, 5560);
        yews.run(g, v2(-3.2, -20.5), v2(-3.2, -10.5), 0.8, 1.25, 5570);
    });
    b.solid("benches", Support::Rests, |g| {
        for (x, z, t) in [(-9.5f32, 6.1f32, PI), (9.5, 6.1, PI), (-6.5, -9.2, 0.0)] {
            g.place(v3(x, 0.0, z), Quat::from_rotation_y(t), |g| {
                g.mat(Mat::Carved, shade(COPING, 0.92));
                for s in [-0.62f32, 0.62] {
                    g.bevel(v3(s - 0.09, -0.05, -0.19), v3(s + 0.09, 0.40, 0.19), 0.02);
                }
                g.bevel(v3(-0.90, 0.39, -0.23), v3(0.90, 0.48, 0.23), 0.02);
            });
        }
    });
    // It was at the dial a minute ago.
    for (k, (p, t, words, when, until)) in [
        (v3(1.55, 0.022, 5.35), 0.5f32, "IT IS STILL\nFOUR", "", "water:runs"),
        (v3(2.35, 0.046, N - 0.95), 2.7, "MIND THE\nLAST ONE", "water:runs", "mill-open"),
        (v3(10.6, 0.022, -9.3), 0.2, "TOLD YOU SO", "mill-open", ""),
    ]
    .into_iter()
    .enumerate()
    {
        let mut g = Geo::default();
        tortoise(&mut g);
        let by = if until.is_empty() { Drive::Flag(when) } else { Drive::While(when, until) };
        let me = part(w, ["tortoise-0", "tortoise-1", "tortoise-2"][k], area, Iso::new(p, Quat::from_rotation_y(t)), g.mesh, Motion::Here, by, 1.0, Noise::None);
        b.a.signs.push(Sign { text: words, pose: Iso::new(SHELL + Vec3::Y * 0.0035, Quat::from_rotation_x(-FRAC_PI_2)), w: 0.21, h: 0.10, size: 0.023, ink: [4.5, 4.2, 2.2], on: Some(me), when, until, ..Default::default() });
    }

    let xm = (MX.0 + MX.1) * 0.5;
    let zm = (MZ.0 + MZ.1) * 0.5;
    b.a.zones.push(Zone { name: "mill", center: v3(xm, 2.7, zm), half: v3(3.05, 2.75, 3.6), yaw: 0.0, sky: 0.42, echo: 0.35, fill: v3(0.012, 0.011, 0.009), soft: 0.5, hush: 0.0 });
    b.a.zones.push(Zone { name: "mill loft", center: v3(xm, 8.4, zm), half: v3(3.05, 2.90, 3.6), yaw: 0.0, sky: 0.55, echo: 0.20, fill: v3(0.014, 0.012, 0.009), soft: 0.5, hush: 0.0 });
    b.a.triggers.push(Trigger { id: "water-garden", center: v3(0.0, 1.5, Z1 - 1.6), half: v3(2.0, 2.0, 1.2), text: "A pond, let down nearly to the mud, and lilies lying about on the bottom of it like plates after dinner.", checkpoint: true });
    b.a.triggers.push(Trigger { id: "across-the-pond", center: v3(0.9, 1.0, N - 0.9), half: v3(1.6, 1.2, 0.8), text: "", checkpoint: true });
    b.a.triggers.push(Trigger { id: "through-the-mill", center: v3(AXLE.x, -2.3, AXLE.z), half: v3(1.0, 0.7, 1.4), text: "Well. Now you have been through the mill.", checkpoint: false });
    b.a.triggers.push(Trigger { id: "mill-loft", center: v3(xm, LOFT + 1.0, zm), half: v3(2.9, 1.2, 3.4), text: "Flour, warm boards, and a lamp somebody has pointed at the wall.", checkpoint: true });
    b.opening("in from the green", &[v3(0.0, 0.03, Z1 - 0.1), v3(0.0, 0.03, 8.7), v3(-1.9, 0.03, 5.0), v3(-3.85, 0.05, S + 0.3)]);
    b.a.spawn = Iso::yaw(v3(0.0, 0.03, Z1 - 1.4), 0.0);
    b.a.floor = -9.0;
    b.a.deep = -2.75;
    let far = 200.0;
    b.a.beyond = vec![(v3(-far, 2.4, -far), v3(far, 60.0, Z0 + 0.3)), (v3(-far, 2.4, Z1 - 0.3), v3(far, 60.0, far)), (v3(-far, 2.4, -far), v3(-X + 0.3, 60.0, far)), (v3(X - 0.3, 2.4, -far), v3(far, 60.0, far))];
    b.a.turned = "You are not the sort of person who climbs walls. It has been a long day.";
    // A lime on the far lawn, and a young tree in each of the near corners.
    let planted = [(1, v3(-9.5, -0.05, -16.5), 0.7, 1.0, 1.0), (3, v3(-13.0, -0.05, 9.6), 1.9, 0.9, 1.0), (3, v3(12.4, -0.05, 9.9), 0.4, 0.95, 1.05)].map(|(sort, at, turn, size, tone)| trees::Stood { at, sort, turn, size, tone });
    b.solid("trunks", Support::Rests, |g| trees::trunks(g, &planted, |_| true));
    w.areas.push(b.finish());
    yews.plant(w, area);

    let flat = |_: f32, _: f32| 0.0;
    let lawn = |p: Vec2| {
        let south = p.y > S + 0.7 && !(p.x.abs() < 1.35 && p.y > 8.2) && (p.y > 5.15 || p.x.abs() > X - 1.5) && (p - v2(DIAL.x, DIAL.z)).length() > 2.1;
        let north = p.y < N - 0.7 && p.x < L.0 - 0.5 && !(p.x > -0.1 && p.x < 1.9) && !(p.x > 1.8 && (p.y > -9.2 || p.y < -20.0));
        let yard = p.x > L.1 + 0.5 && p.y < N - 0.7 && (p.y < MZ.0 - 0.3 || p.x > MX.1 + 0.3 && p.y < MZ.1);
        p.x.abs() < X - 0.3 && p.y > Z0 + 1.3 && (south || north || yard)
    };
    let all = (v2(-X, Z0), v2(X, Z1));
    sown.sow(w, area, LAWN, 500, all, 17.0, &flat, &lawn);
    sown.sow(w, area, DAISY, 501, all, 1.0, &flat, &lawn);
    let edge = |p: Vec2| p.y < N - 0.65 && p.y > N - 1.7 && (p.x < -1.0) || p.x < -X + 2.2 && p.y < N - 0.6 && p.y > Z0 + 1.5;
    sown.sow(w, area, FOXGLOVE, 502, all, 1.6, &flat, &edge);
    sown.sow(w, area, LONG, 503, all, 3.5, &flat, &edge);
    // Reeds stand in it, tall enough to show at dawn.
    let (near, plain) = (tuft(5600, 34, 3, 0.36, (2.6, 4.3), 0.013, [0.10, 0.13, 0.045], [0.30, 0.36, 0.13], false), tuft(5601, 14, 2, 0.36, (2.6, 4.3), 0.026, [0.10, 0.13, 0.045], [0.30, 0.36, 0.13], false));
    let m = w.meshes.len();
    w.meshes.extend([near, plain]);
    let mut r = Rng::new(5602);
    let mut inst = vec![];
    for (lo, hi, n) in [(v2(-X + 0.35, N + 0.4), v2(-X + 1.7, S - 0.4), 46), (v2(X - 1.7, N + 0.4), v2(X - 0.35, S - 0.4), 46), (v2(-13.0, N + 0.25), v2(-9.8, N + 0.9), 14), (v2(9.0, S - 0.9), v2(13.5, S - 0.25), 16)] {
        for _ in 0..n {
            let p = v2(r.range(lo.x, hi.x), r.range(lo.y, hi.y));
            inst.push([v3(p.x, BED, p.y).extend(r.f() * TAU), Vec4::new(r.range(0.80, 1.12), r.s() * 0.04, r.s() * 0.04, r.range(0.8, 1.1))]);
        }
    }
    w.areas[area].scatter.push(Scatter { name: "reeds", mesh: m, inst, range: 60.0, far: Some((m + 1, 14.0)), dense: false });

    // Poplars behind the wall, and the wood.
    kinds.plant_all(w, area, &planted);
    for k in 0..9 {
        kinds.plant_sized(w, area, 2, v3(-14.0 + 4.4 * k as f32, -0.1, Z0 - 5.5 - 0.8 * (k % 2) as f32), k as f32 * 1.7, 0.80 + 0.05 * (k % 3) as f32, 1.0);
    }
    let away = |p: Vec2| p.x.abs() > X + 4.5 || p.y > Z1 + 5.0 || p.y < Z0 - 11.0;
    kinds.wood(w, area, 510, 120, 100.0, &ground, &away);
    area
}
