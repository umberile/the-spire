//! The night garden. He kept one corner of the evening back for himself, with a
//! lamp by its dial that has held it at midnight ever since, and hedges with
//! ways through them that keep hours of their own.

use super::green::board;
use super::kit::*;
use super::trees::Kinds;
use super::{dial, sky};
use crate::geo::*;
use crate::level::*;
use crate::places::figures::ball;
use crate::places::gothic::shade;
use crate::places::props;
use crate::places::vestibule::part;
use crate::rng::Rng;
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// West and north the wall is close; east and south there is a walk outside
/// the hedges as well.
const W0: f32 = -11.2;
const W1: f32 = 15.0;
const H: f32 = 3.3;
/// Three squares of hedge round the dial, by how far out the middle of each is.
const RINGS: [f32; 3] = [3.9, 7.4, 11.2];
const T: f32 = 0.90;
const TALL: f32 = 2.50;
/// A place to look through, and not to climb through.
const PANE: (f32, f32, f32) = (1.10, 1.05, 1.95);
/// How wide a way is, and the straight one from the arch.
const GAP: f32 = 1.30;
const FRONT: f32 = 2.0;

/// A door of yew that draws aside into the hedge next to it.
struct Way {
    id: &'static str,
    /// Its middle, and which way it draws, by its own width.
    at: Vec2,
    to: Vec2,
    wide: f32,
    flag: &'static str,
    pane: bool,
}
const fn way_of(id: &'static str, x: f32, z: f32, to: (f32, f32), wide: f32, flag: &'static str, pane: bool) -> Way {
    Way { id, at: Vec2::new(x, z), to: Vec2::new(to.0, to.1), wide, flag, pane }
}
const WAYS: [Way; 9] = [
    way_of("way-front-3", RINGS[2], 0.0, (0.0, 1.0), FRONT, "night:five", true),
    way_of("way-front-2", RINGS[1], 0.0, (0.0, 1.0), FRONT, "night:five", true),
    way_of("way-front-1", RINGS[0], 0.0, (0.0, 1.0), FRONT, "night:five", true),
    // Round the outside, in, round the middle, in, and in again.
    way_of("way-nine", W1 - 0.24 - GAP * 0.5, 9.0, (-1.0, 0.0), GAP, "night:nine", false),
    way_of("way-midnight", -6.35, RINGS[2], (1.0, 0.0), GAP, "night:midnight", false),
    way_of("way-three", W0 + 0.24 + GAP * 0.5, 6.3, (1.0, 0.0), GAP, "night:three", false),
    way_of("way-morning", W0 + 0.24 + GAP * 0.5, -6.3, (1.0, 0.0), GAP, "night:morning", false),
    way_of("way-afternoon", 3.65, -RINGS[1], (1.0, 0.0), GAP, "night:afternoon", false),
    way_of("way-in", -2.55, RINGS[0], (1.0, 0.0), GAP, "night:midnight", false),
];

/// The frame of something to look through, along x, middle at the origin's foot.
fn pane(g: &mut Geo) {
    let (w, lo, hi) = PANE;
    g.mat(Mat::Wood, [0.52, 0.50, 0.42]);
    let d = T * 0.5 + 0.03;
    for s in [-1.0f32, 1.0] {
        g.bevel(v3(s * (w * 0.5 + 0.03) - 0.03, lo - 0.06, -d), v3(s * (w * 0.5 + 0.03) + 0.03, hi + 0.06, d), 0.008);
    }
    g.bevel(v3(-w * 0.5 - 0.06, lo - 0.06, -d), v3(w * 0.5 + 0.06, lo, d), 0.008);
    g.bevel(v3(-w * 0.5 - 0.06, hi, -d), v3(w * 0.5 + 0.06, hi + 0.06, d), 0.008);
}

/// Hedge round something to look through, `l` long.
fn with_pane(y: &mut Hedges, g: &mut Geo, at: &Iso, l: f32, t: f32, seed: u64) {
    let (w, lo, hi) = PANE;
    let e = w * 0.5 + 0.03;
    let (p, q) = (at.point(v3(-e - 0.02, lo - 0.05, -t * 0.5 - 0.4)), at.point(v3(e + 0.02, hi + 0.05, t * 0.5 + 0.4)));
    y.clear.push((p.min(q), p.max(q)));
    let mut one = |g: &mut Geo, a: Vec3, b: Vec3, k: u64| {
        // Corners in the frame of the hedge, which is square to the garden.
        let (p, q) = (at.point(a), at.point(b));
        y.boxed(g, p.min(q), p.max(q), seed + k);
    };
    one(g, v3(-l * 0.5, 0.0, -t * 0.5), v3(-e, TALL, t * 0.5), 0);
    one(g, v3(e, 0.0, -t * 0.5), v3(l * 0.5, TALL, t * 0.5), 1);
    one(g, v3(-e - 0.1, 0.0, -t * 0.5), v3(e + 0.1, lo - 0.02, t * 0.5), 2);
    one(g, v3(-e - 0.1, hi + 0.02, -t * 0.5), v3(e + 0.1, TALL, t * 0.5), 3);
    // Dark all the way through, so that no light gets past the frame.
    g.mat(Mat::Grass, shade(YEW, 0.35));
    g.place(at.p, at.q, |g| {
        for s in [-1.0f32, 1.0] {
            let (a, b) = (s * e, s * (e + 0.22));
            g.boxy(v3(a.min(b), 0.0, -t * 0.36), v3(a.max(b), TALL - 0.2, t * 0.36));
        }
        g.boxy(v3(-e, 0.0, -t * 0.36), v3(e, lo - 0.02, t * 0.36));
        g.boxy(v3(-e, hi + 0.02, -t * 0.36), v3(e, TALL - 0.2, t * 0.36));
    });
}

/// Somebody tall, clipped out of yew and growing in a tub, with his hands
/// behind him, reading what is in front of him along +z. The head is for a part
/// of its own.
const FIGURE_NECK: Vec3 = Vec3::new(0.0, 1.70, 0.06);
fn reader(y: &mut Hedges, g: &mut Geo, at: &Iso, seed: u64) {
    let e = Vec3::splat;
    // A long coat, and it hangs well.
    let coat = [(v3(0.0, 0.42, -0.04), v3(0.275, 0.10, 0.215)), (v3(0.0, 0.66, -0.03), v3(0.250, 0.16, 0.190)), (v3(0.0, 1.00, -0.01), v3(0.232, 0.16, 0.150)), (v3(0.0, 1.18, 0.0), v3(0.222, 0.14, 0.140)), (v3(0.0, 1.42, 0.0), v3(0.245, 0.13, 0.150)), (v3(0.0, 1.55, 0.0), v3(0.215, 0.07, 0.110)), (v3(0.0, 1.64, 0.02), v3(0.070, 0.08, 0.070))];
    let arm = |s: f32| [(v3(s * 0.235, 1.51, 0.0), e(0.085)), (v3(s * 0.315, 1.24, -0.06), e(0.072)), (v3(s * 0.20, 1.06, -0.20), e(0.060)), (v3(s * 0.04, 1.02 + s * 0.02, -0.23), e(0.055))];
    // A collar, turned up.
    let collar = [(v3(-0.10, 1.61, -0.02), v3(0.040, 0.075, 0.055)), (v3(0.0, 1.63, -0.075), v3(0.050, 0.085, 0.035)), (v3(0.10, 1.61, -0.02), v3(0.040, 0.075, 0.055))];
    y.figure(g, at, &[&coat, &arm(-1.0), &arm(1.0), &collar], seed);
}
fn readers_head(y: &mut Hedges, g: &mut Geo, seed: u64) {
    let e = Vec3::splat;
    y.figure(g, &Iso::ID, &[
        &[(v3(0.0, 0.06, 0.035), v3(0.060, 0.060, 0.075)), (v3(0.0, 0.16, 0.015), v3(0.088, 0.125, 0.110))],
        &[(v3(0.0, 0.17, 0.125), v3(0.018, 0.028, 0.022)), (v3(0.0, 0.125, 0.140), v3(0.024, 0.022, 0.026))],
        // Hair, brushed straight back.
        &[(v3(0.0, 0.255, 0.05), v3(0.075, 0.045, 0.060)), (v3(0.0, 0.265, -0.04), v3(0.085, 0.050, 0.080)), (v3(0.0, 0.18, -0.12), e(0.060)), (v3(0.0, 0.08, -0.13), v3(0.055, 0.050, 0.040))],
    ], seed);
}

/// Two people of yew, in the middle of a waltz.
fn dancers(y: &mut Hedges, g: &mut Geo, seed: u64) {
    let e = Vec3::splat;
    for (k, s) in [(0u64, -1.0f32), (1, 1.0)] {
        let at = Iso::new(v3(0.0, 0.0, s * 0.25), Quat::from_rotation_y(if s > 0.0 { PI } else { 0.0 }));
        let trunk = [(v3(0.0, 0.98, -0.02), v3(0.150, 0.13, 0.115)), (v3(0.0, 1.14, -0.02), v3(0.135, 0.12, 0.105)), (v3(0.0, 1.32, -0.03), v3(0.175, 0.12, 0.110)), (v3(0.0, 1.42, -0.03), v3(0.150, 0.06, 0.085)), (v3(0.0, 1.50, -0.02), v3(0.055, 0.06, 0.055)), (v3(0.0, 1.63, -0.03), v3(0.085, 0.120, 0.100))];
        // One arm out to the side, and one round the other.
        let out = [(v3(0.18 * -s, 1.38, -0.02), e(0.062)), (v3(0.36 * -s, 1.34, 0.12), e(0.050)), (v3(0.58 * -s, 1.42, 0.22), e(0.042))];
        let round = [(v3(0.18 * s, 1.37, -0.02), e(0.062)), (v3(0.27 * s, 1.20, 0.13), e(0.052)), (v3(0.12 * s, 1.18, 0.33), e(0.045))];
        if k == 0 {
            // A dress, still on its way round.
            let skirt = [(v3(0.0, 0.94, -0.02), v3(0.170, 0.12, 0.135)), (v3(0.02, 0.62, -0.08), v3(0.270, 0.20, 0.235)), (v3(0.05, 0.28, -0.15), v3(0.390, 0.24, 0.350)), (v3(0.09, 0.14, -0.19), v3(0.440, 0.14, 0.390))];
            let bun = [(v3(0.0, 1.70, -0.13), e(0.062))];
            y.figure(g, &at, &[&trunk, &out, &round, &skirt, &bun], seed);
        } else {
            let legs = [[(v3(-0.08, 0.92, -0.02), v3(0.10, 0.12, 0.10)), (v3(-0.10, 0.48, 0.03), e(0.078)), (v3(-0.10, 0.06, 0.00), e(0.060)), (v3(-0.11, 0.05, 0.12), v3(0.052, 0.045, 0.075))], [(v3(0.08, 0.92, -0.04), v3(0.10, 0.12, 0.10)), (v3(0.13, 0.50, -0.10), e(0.078)), (v3(0.15, 0.08, -0.24), e(0.060)), (v3(0.16, 0.06, -0.14), v3(0.052, 0.045, 0.075))]];
            // Tails.
            let tails = [(v3(0.0, 0.95, -0.12), v3(0.13, 0.12, 0.07)), (v3(0.05, 0.62, -0.24), v3(0.11, 0.10, 0.05))];
            y.figure(g, &at, &[&trunk, &out, &round, &legs[0], &legs[1], &tails], seed + 1);
        }
    }
}

fn owl(g: &mut Geo) {
    let egg = |g: &mut Geo, c: Vec3, h: Vec3, n: usize| g.with(Affine3A::from_scale_rotation_translation(h, Quat::IDENTITY, c), |g| ball(g, n));
    g.mat(Mat::Leather, [0.40, 0.29, 0.17]);
    egg(g, v3(0.0, 0.15, 0.0), v3(0.088, 0.150, 0.082), 12);
    g.mat(Mat::Leather, [0.74, 0.66, 0.50]);
    egg(g, v3(0.0, 0.14, 0.022), v3(0.070, 0.125, 0.068), 12);
    g.mat(Mat::Leather, [0.34, 0.24, 0.14]);
    egg(g, v3(0.0, 0.315, 0.0), v3(0.083, 0.075, 0.074), 12);
    for s in [-1.0f32, 1.0] {
        g.mat(Mat::Leather, [0.70, 0.60, 0.44]);
        egg(g, v3(s * 0.034, 0.318, 0.048), v3(0.036, 0.040, 0.030), 10);
        g.mat(Mat::Glow, [0.95, 0.52, 0.06]);
        egg(g, v3(s * 0.034, 0.322, 0.072), v3(0.014, 0.014, 0.008), 8);
        g.mat(Mat::Slate, [0.01; 3]);
        egg(g, v3(s * 0.034, 0.322, 0.078), v3(0.0075, 0.0075, 0.005), 6);
        // Tufts, and a wing folded down each side.
        g.mat(Mat::Leather, [0.30, 0.21, 0.12]);
        g.bar(v3(s * 0.045, 0.365, 0.010), v3(s * 0.068, 0.425, -0.005), 0.016, 0.002, 5);
        egg(g, v3(s * 0.076, 0.135, -0.014), v3(0.026, 0.125, 0.070), 9);
        g.mat(Mat::Leather, [0.62, 0.50, 0.24]);
        egg(g, v3(s * 0.035, 0.008, 0.045), v3(0.018, 0.012, 0.030), 6);
    }
    g.mat(Mat::Leather, [0.10, 0.08, 0.06]);
    g.bar(v3(0.0, 0.312, 0.074), v3(0.0, 0.288, 0.092), 0.010, 0.002, 5);
}

/// A chair for lying back in and looking up from.
fn long_chair(g: &mut Geo) {
    let wood = [0.42, 0.27, 0.16];
    g.mat(Mat::Wood, wood);
    for s in [-1.0f32, 1.0] {
        let x = s * 0.30;
        g.bar(v3(x, 0.30, 0.78), v3(x, 0.40, -0.10), 0.022, 0.022, 7);
        g.bar(v3(x, 0.40, -0.10), v3(x, 1.02, -0.72), 0.022, 0.018, 7);
        g.bar(v3(x, 0.0, 0.66), v3(x, 0.33, 0.62), 0.020, 0.022, 7);
        g.bar(v3(x, 0.0, -0.30), v3(x, 0.44, -0.12), 0.020, 0.022, 7);
        g.bar(v3(x, 0.0, -0.42), v3(x, 0.60, -0.31), 0.018, 0.018, 7);
        g.bevel(v3(x - 0.035, 0.585, -0.32), v3(x + 0.035, 0.612, 0.22), 0.008);
        g.bar(v3(x, 0.37, 0.18), v3(x, 0.59, 0.18), 0.016, 0.016, 6);
    }
    let n = 17;
    for k in 0..n {
        let t = k as f32 / (n - 1) as f32;
        let p = if t < 0.55 { v3(0.0, 0.30, 0.76).lerp(v3(0.0, 0.40, -0.10), t / 0.55) } else { v3(0.0, 0.40, -0.10).lerp(v3(0.0, 1.00, -0.70), (t - 0.55) / 0.45) };
        let q = Quat::from_rotation_x(if t < 0.55 { 0.115 } else { 0.785 });
        g.mat(Mat::Wood, shade(wood, 0.95 + 0.07 * (k % 3) as f32));
        g.place(p + Vec3::Y * 0.022, q, |g| g.bevel(v3(-0.30, -0.008, -0.021), v3(0.30, 0.008, 0.021), 0.003));
    }
    // A rug, thrown back.
    g.mat(Mat::Cloth, [0.13, 0.15, 0.30]);
    for k in 0..6 {
        let z = 0.70 - 0.13 * k as f32;
        g.place(v3(0.05, 0.345 + 0.015 * k as f32, z), Quat::from_rotation_y(0.04 * k as f32) * Quat::from_rotation_x(0.115), |g| g.bevel(v3(-0.33, -0.004, -0.072), v3(0.30, 0.026 + 0.006 * (k % 2) as f32, 0.072), 0.010));
    }
}

pub fn build(w: &mut World, kinds: &Kinds, sown: &Sown) -> usize {
    let area = w.areas.len();
    let mut b = AreaBuilder::new("night-garden", "The Night Garden");
    b.a.open_sky = true;
    b.a.day = Some(("night", sky));
    b.a.env = sky(0.0);
    let d = dial("night", area, Vec3::Y * (0.15 + PLATE), 2.6, "", super::REST);
    let his = d.at(24.0, 1.90).with_y(0.0);
    w.dials.push(d);
    spans(w, "night", &[("night:nine", 19.5, 22.4), ("night:midnight", 22.8, 1.3), ("night:three", 1.6, 4.9), ("night:morning", 7.3, 10.9), ("night:afternoon", 13.1, 15.9), ("night:five", 16.2, 17.8), ("night:dark", 19.4, 5.0)]);

    let ground = lie(32.0);
    b.solid("ground", Support::Shell, |g| land(g, 115.0, &ground, None));
    let c = [v2(W0, W0), v2(W1, W0), v2(W1, W1), v2(W0, W1)];
    b.solid("walls", Support::Shell, |g| yard(g, &c, H, &[(1, -W0)]));
    way(&mut b, "green", c[1], c[2], -W0);
    b.solid("paths", Support::Rests, |g| {
        path(g, v2(1.95, -0.95), v2(W1 + 0.3, 0.95));
        // As wide as the arch, under the arch.
        path(g, v2(W1 - 0.42, -1.25), v2(W1 + 0.3, 1.25));
        plaza(g, Vec3::ZERO, 2.35);
        g.mat(Mat::Carved, COPING);
        g.lathe(&[v2(0.98, 0.0), v2(0.98, 0.075), v2(0.95, 0.085), v2(0.62, 0.085), v2(0.62, 0.145), v2(0.60, 0.15), v2(0.0, 0.15)], 40);
    });
    sundial(w, &mut b, area, "night", "night-shadow", Vec3::Y * 0.15, true);

    // The hedges, with a view through each of them on all four sides.
    let mut yews = Hedges::default();
    b.solid("hedges", Support::Rests, |g| {
        let mut seed = 7000u64;
        // A straight piece from one point to another, square to the garden.
        let mut piece = |g: &mut Geo, a: Vec2, c: Vec2| {
            seed += 20;
            yews.run(g, a, c, T, TALL, seed);
        };
        let e = PANE.0 * 0.5 + 0.35;
        let doors = |lo: f32, hi: f32, cut: &[(f32, f32)]| {
            let mut out = vec![];
            let mut x = lo;
            for &(a, c) in cut {
                out.push((x, a));
                x = c;
            }
            out.push((x, hi));
            out
        };
        for (k, &r) in RINGS.iter().enumerate() {
            let end = r + T * 0.5;
            let near = |z: f32, along_x: bool| WAYS.iter().filter(move |w| !w.pane && if along_x { (w.at.y - z).abs() < 0.01 } else { (w.at.x - z).abs() < 0.01 }).map(move |w| { let m = if along_x { w.at.x } else { w.at.y }; (m - w.wide * 0.5, m + w.wide * 0.5) });
            // South, then north, then west: the outermost has only a south and an east.
            for (z, there) in [(r, true), (-r, k < 2)] {
                if !there {
                    continue;
                }
                let mut cut: Vec<(f32, f32)> = near(z, true).collect();
                cut.push((-e, e));
                cut.sort_by(|a, b| a.0.total_cmp(&b.0));
                let lo = if k == 2 { W0 + 0.2 } else { -end };
                for (a, c) in doors(lo, end, &cut) {
                    piece(g, v2(a, z), v2(c, z));
                }
            }
            if k < 2 {
                for (a, c) in doors(-r + T * 0.5, r - T * 0.5, &[(-e, e)]) {
                    piece(g, v2(-r, a), v2(-r, c));
                }
            }
            let lo = if k == 2 { W0 + 0.2 } else { -r + T * 0.5 };
            for (a, c) in doors(lo, r - T * 0.5, &[(-FRONT * 0.5, FRONT * 0.5)]) {
                piece(g, v2(r, a), v2(r, c));
            }
        }
        // Across the walks: with a way through, and without.
        piece(g, v2(RINGS[2] + T * 0.5, 9.0), v2(W1 - 0.24 - GAP, 9.0));
        piece(g, v2(W0 + 0.24 + GAP, 6.3), v2(-RINGS[1] - T * 0.5, 6.3));
        piece(g, v2(W0 + 0.24 + GAP, -6.3), v2(-RINGS[1] - T * 0.5, -6.3));
        piece(g, v2(8.3, W0 + 0.2), v2(8.3, -RINGS[1] - T * 0.5));
        piece(g, v2(RINGS[0] + T * 0.5, 4.8), v2(RINGS[1] - T * 0.5, 4.8));
    });
    b.solid("looks", Support::Rests, |g| {
        let l = PANE.0 + 0.72;
        for (k, &r) in RINGS.iter().enumerate() {
            for (j, (p, q)) in [(v3(0.0, 0.0, r), 0.0f32), (v3(0.0, 0.0, -r), 0.0), (v3(-r, 0.0, 0.0), FRAC_PI_2)].into_iter().enumerate() {
                if k == 2 && j > 0 {
                    continue;
                }
                let at = Iso::yaw(p, q);
                with_pane(&mut yews, g, &at, l, T, 7600 + 40 * (k * 3 + j) as u64);
                g.place(at.p, at.q, pane);
            }
        }
    });
    let mut later = vec![];
    for (k, o) in WAYS.iter().enumerate() {
        let across = o.to.x != 0.0;
        let q = if across { 0.0 } else { FRAC_PI_2 };
        let mut y = Hedges::default();
        let mut g = Geo::default();
        let mut hull = Geo::default();
        // A little thinner than what it goes into.
        let t = T - 0.10;
        let half = |l: f32| if across { v3(l * 0.5, 0.0, t * 0.5) } else { v3(t * 0.5, 0.0, l * 0.5) };
        if o.pane {
            with_pane(&mut y, &mut g, &Iso::yaw(Vec3::ZERO, q), o.wide, t, 7900 + 50 * k as u64);
            g.place(Vec3::ZERO, Quat::from_rotation_y(q), pane);
            hull.add(&g.mesh);
        } else {
            y.boxed(&mut g, -half(o.wide + 0.04), half(o.wide + 0.04).with_y(TALL - 0.03), 7900 + 50 * k as u64);
            hull.boxy(-half(o.wide) - Vec3::Y * 0.1, half(o.wide).with_y(TALL - 0.1));
        }
        w.meshes.push(hull.mesh);
        let bare = w.meshes.len() - 1;
        let go = v3(o.to.x, 0.0, o.to.y) * (o.wide + 0.033);
        let me = part(w, o.id, area, Iso::new(v3(o.at.x, -0.006, o.at.y), Quat::IDENTITY), g.mesh, Motion::Slide(go), Drive::Flag(o.flag), 0.62, Noise::Wood);
        w.parts[me].hull = Some(bare);
        later.push((y, Some(me)));
    }

    // What hour each of them keeps, cut in a stone beside it.
    let mut stone = |name: &str, p: Vec2, yaw: f32, text: &'static str| {
        let at = Iso::yaw(v3(p.x, 0.0, p.y), yaw);
        b.solid(&format!("stone {name}"), Support::Rests, |g| g.place(at.p, at.q, |g| {
            g.mat(Mat::Carved, shade(COPING, 0.86));
            g.bevel(v3(-0.31, -0.1, -0.07), v3(0.31, 0.92, 0.07), 0.025);
            g.bevel(v3(-0.36, -0.1, -0.11), v3(0.36, 0.10, 0.11), 0.02);
        }));
        b.a.signs.push(Sign { text, pose: Iso::new(at.point(v3(0.0, 0.62, 0.0706)), at.q), w: 0.54, h: 0.46, size: 0.082, ink: [0.05, 0.05, 0.06], ..Default::default() });
    };
    let off = T * 0.5 + 0.09;
    stone("front", v2(RINGS[2] + off, -1.55), FRAC_PI_2, "OPEN\nAT FIVE\nin the\nafternoon");
    stone("nine", v2(12.75, 9.0 - off), PI, "OPEN\nAT NINE\nin the\nevening");
    stone("midnight", v2(-4.95, RINGS[2] + off), 0.0, "OPEN\nAT\nMIDNIGHT");
    stone("three", v2(-8.75, 6.3 + off), 0.0, "OPEN\nAT THREE\nin the\nmorning");
    stone("morning", v2(-8.75, -6.3 + off), 0.0, "OPEN\nAT NINE\nin the\nmorning");
    stone("afternoon", v2(5.05, -RINGS[1] - off), PI, "OPEN\nAT THREE\nin the\nafternoon");
    stone("in", v2(-1.35, RINGS[0] + off), 0.0, "OPEN\nAT\nMIDNIGHT");

    board(&mut b, "private", Iso::new(v3(W1 - THICK * 0.5 - 0.012, 1.66, 2.35), Quat::from_rotation_y(-FRAC_PI_2)), (1.12, 0.56), 0.070, "PRIVATE\nThis garden is not included\nin the afternoon.\nThe hedges go by the dial.\nThe dial goes by my lamp.", [0.10, 0.12, 0.20], [2.6, 2.5, 2.1]);

    // The lamp, and somewhere to lie and look up.
    let flame = v3(0.0, 1.60, 0.0);
    b.solid("his lamp", Support::Rests, |g| g.at(his, |g| {
        g.mat(Mat::Bronze, [0.40, 0.33, 0.20]);
        g.lathe(&[v2(0.17, 0.0), v2(0.17, 0.03), v2(0.09, 0.07), v2(0.035, 0.12), v2(0.022, 0.30), v2(0.034, 0.36), v2(0.020, 0.42), v2(0.018, 1.30), v2(0.040, 1.35), v2(0.022, 1.40), v2(0.085, 1.475), v2(0.095, 1.50), v2(0.0, 1.50)], 22);
        for k in 0..4 {
            // None of them between the flame and the dial.
            let a = TAU * k as f32 / 4.0;
            let o = v3(a.cos(), 0.0, a.sin()) * 0.088;
            g.bar(o + Vec3::Y * 1.50, o + Vec3::Y * 1.78, 0.005, 0.005, 5);
        }
        g.lathe(&[v2(0.0, 1.775), v2(0.105, 1.775), v2(0.110, 1.79), v2(0.045, 1.85), v2(0.030, 1.88), v2(0.034, 1.90), v2(0.0, 1.925)], 20);
        g.mat(Mat::Wax, [0.86, 0.79, 0.62]);
        g.at(Vec3::Y * 1.50, |g| g.lathe(&[v2(0.0, 0.0), v2(0.020, 0.0), v2(0.019, 0.075), v2(0.0, 0.078)], 12));
    }));
    w.wicks.push(WickDef { id: "his-lamp".into(), area, pos: his + flame, body: None, part: None, fuel: Fuel::Vigil, lit: true, shadow: true, mesh: None });
    b.interact(Interact::new("his-lamp", "Pinch out the lamp", Verb::Listen(&["You pinch it out. It thinks about that for a moment, and goes on burning.", "It has been told to stay lit. You have only asked it not to."]), his + flame, 0.20, 2.2));
    // Whoever clipped this knew him. It stands where a light let in from the arch
    // would otherwise come to rest at five.
    let tub = v3(1.10, 0.02, -0.385);
    let him = Iso::yaw(tub, (-tub.x).atan2(-tub.z));
    b.solid("reader", Support::Rests, |g| {
        g.place(him.p, him.q, |g| {
            g.mat(Mat::Slate, [0.33, 0.34, 0.36]);
            g.bevel(v3(-0.235, 0.0, -0.215), v3(0.235, 0.34, 0.215), 0.018);
            for y in [0.02, 0.30] {
                g.bevel(v3(-0.25, y, -0.23), v3(0.25, y + 0.045, 0.23), 0.010);
            }
        });
        reader(&mut yews, g, &him, 8500);
    });
    let mut y = Hedges::default();
    let mut g = Geo::default();
    readers_head(&mut y, &mut g, 8530);
    let neck = Iso::new(him.point(FIGURE_NECK), him.q * Quat::from_rotation_x(0.30));
    let me = part(w, "reader-head", area, neck, g.mesh, Motion::Turn { axis: v3(0.12, 1.0, 0.0).normalize(), angle: 2.2 }, Drive::Flag("reader-looked"), 60.0, Noise::None);
    later.push((y, Some(me)));
    w.rules.push(Rule { flag: "reader-looked", when: vec![When::Flag("night-court"), When::Flag("night:five"), When::Unseen("reader-head")], text: "", keeps: true });
    b.interact(Interact::new("reader", "Look at the yew", Verb::Listen(&["Somebody tall, in yew. The clippers have taken trouble over the coat. They have not been able to do anything about the smile."]), him.point(v3(0.0, 1.55, 0.0)), 0.34, 2.2));
    let chair = Iso::yaw(v3(-2.30, 0.0, -1.55), 0.75);
    b.solid("long chair", Support::Rests, |g| g.place(chair.p, chair.q, long_chair));
    b.interact(Interact::new("long-chair", "Look at the chair", Verb::Listen(&["It leans back a good deal further than is polite. There is a dent in it the shape of somebody tall, and dust in the dent."]), chair.point(v3(0.0, 0.5, -0.1)), 0.42, 2.2));
    let t = v3(-1.30, 0.0, -2.65);
    b.solid("night table", Support::Rests, |g| g.at(t, |g| {
        g.mat(Mat::Panel, shade(props::OAK, 0.70));
        g.at(Vec3::Y * 0.56, |g| g.lathe(&[v2(0.0, -0.03), v2(0.36, -0.03), v2(0.38, -0.015), v2(0.37, 0.0), v2(0.0, 0.0)], 28));
        g.bar(v3(0.0, 0.05, 0.0), v3(0.0, 0.54, 0.0), 0.032, 0.026, 9);
        for k in 0..3 {
            let a = 0.3 + TAU * k as f32 / 3.0;
            g.bar(v3(0.0, 0.14, 0.0), v3(0.25 * a.cos(), 0.0, 0.25 * a.sin()), 0.022, 0.018, 7);
        }
        g.place(v3(-0.06, 0.561, 0.04), Quat::from_rotation_y(2.6), |g| props::open_book(g, 0.30, [0.10, 0.11, 0.24], 16));
        g.mat(Mat::Paper, [0.88, 0.84, 0.74]);
        g.place(v3(0.19, 0.561, -0.13), Quat::from_rotation_y(2.1), |g| g.boxy(v3(-0.075, 0.0, -0.105), v3(0.075, 0.003, 0.105)));
        // A cup, with a ring in the bottom of it.
        g.at(v3(0.18, 0.56, 0.17), |g| {
            g.mat(Mat::Bronze, [0.78, 0.78, 0.80]);
            g.lathe(&[v2(0.0, 0.0), v2(0.034, 0.0), v2(0.032, 0.004), v2(0.004, 0.010), v2(0.004, 0.075), v2(0.030, 0.10), v2(0.037, 0.135), v2(0.031, 0.175), v2(0.030, 0.175), v2(0.035, 0.135), v2(0.0, 0.085)], 18);
        });
    }));
    b.interact(Interact::new("night-book", "Read the book", Verb::Read("night-book"), t + v3(-0.06, 0.61, 0.04), 0.20, 2.2));
    b.interact(Interact::new("night-letter", "Read the letter", Verb::Read("night-letter"), t + v3(0.19, 0.58, -0.13), 0.14, 2.2));

    // An owl, on the hedge.
    let perch = v3(2.1, TALL - 0.02, -RINGS[0] + 0.12);
    let mut g = Geo::default();
    owl(&mut g);
    let me = part(w, "owl", area, Iso::yaw(perch, 0.9), g.mesh, Motion::Turn { axis: Vec3::Y, angle: -1.5 }, Drive::Flag("owl-turned"), 60.0, Noise::None);
    w.parts[me].solid = false;
    w.rules.push(Rule { flag: "owl-turned", when: vec![When::Flag("night-court"), When::Since("night-court", 4.0), When::Unseen("owl")], text: "", keeps: true });
    b.interact(Interact::new("owl", "Look at the owl", Verb::Listen(&["An owl, not in a book. There is somebody you ought to tell."]), perch + Vec3::Y * 0.2, 0.34, 4.2));

    // Down the dead ends: a waltz, a sword that has been found a use for, and a rose.
    let mut y = Hedges::default();
    let mut g = Geo::default();
    dancers(&mut y, &mut g, 8600);
    let me = part(w, "waltz", area, Iso::yaw(v3(-9.7, 0.0, 13.2), 0.5), g.mesh, Motion::Turn { axis: Vec3::Y, angle: 2.4 }, Drive::Flag("waltzed"), 60.0, Noise::None);
    let mut hull = Geo::default();
    hull.cylinder(Vec3::Y * -0.1, 0.45, 1.8, 10);
    w.meshes.push(hull.mesh);
    w.parts[me].hull = Some(w.meshes.len() - 1);
    later.push((y, Some(me)));
    w.rules.push(Rule { flag: "waltzed", when: vec![When::Flag("night-waltz"), When::Since("night-waltz", 2.0), When::Unseen("waltz")], text: "", keeps: true });
    b.a.triggers.push(Trigger { id: "night-waltz", center: v3(-7.2, 1.2, 13.2), half: v3(3.4, 1.6, 1.5), text: "Two people of clipped yew, half-way round a waltz. There is no music.", checkpoint: true });

    let stake = v3(9.4, 0.0, -5.2);
    b.solid("stone and sword", Support::Rests, |g| g.at(stake, |g| {
        let mut r = Rng::new(8700);
        g.mat(Mat::Rock, [0.62, 0.61, 0.58]);
        g.with(Affine3A::from_scale_rotation_translation(v3(0.46, 0.30, 0.36), Quat::from_rotation_y(0.4), Vec3::Y * 0.12), |g| ball(g, 9));
        g.mat(Mat::Iron, [0.62, 0.63, 0.65]);
        g.place(v3(0.03, 0.30, 0.0), Quat::from_rotation_z(-0.10), |g| {
            g.bevel(v3(-0.024, 0.0, -0.005), v3(0.024, 0.62, 0.005), 0.004);
            g.mat(Mat::Bronze, props::BRASS);
            g.bevel(v3(-0.13, 0.62, -0.018), v3(0.13, 0.655, 0.018), 0.008);
            g.bar(v3(0.0, 0.65, 0.0), v3(0.0, 0.80, 0.0), 0.014, 0.012, 8);
            g.at(v3(0.0, 0.825, 0.0), |g| g.with(Affine3A::from_scale(Vec3::splat(0.030)), |g| ball(g, 9)));
        });
        // The rose it is holding up, and the string.
        g.mat(Mat::Bark, [0.24, 0.27, 0.12]);
        let stem: Vec<Vec3> = (0..=18).map(|i| { let t = i as f32 / 18.0; v3(0.46 - 0.40 * t + 0.09 * (t * 9.0).sin(), 1.32 * t, 0.06 * (t * 11.0).cos()) }).collect();
        g.sweep(&ngon(6, 0.010, 0.0), &stem, Vec3::Z, false, true);
        for (i, p) in stem.iter().enumerate().skip(4) {
            for s in 0..3 {
                let a = i as f32 * 2.4 + s as f32 * 2.1;
                g.mat(Mat::Grass, shade([0.11, 0.17, 0.06], r.range(0.8, 1.3)));
                crate::places::ascent::leaf(g, *p, Vec3::Y, v3(a.cos(), 0.3, a.sin()).normalize(), r.range(0.05, 0.09));
            }
            if i % 4 == 2 {
                bud(g, *p + v3(0.0, 0.03, 0.05), 0.045, [0.90, 0.86, 0.84]);
            }
        }
        g.mat(Mat::Leather, [0.70, 0.60, 0.42]);
        g.at(v3(0.09, 0.98, 0.0), |g| g.lathe(&[v2(0.030, -0.012), v2(0.036, 0.0), v2(0.030, 0.012), v2(0.026, 0.0), v2(0.030, -0.012)], 12));
    }));
    b.interact(Interact::new("rose-stake", "Try the sword", Verb::Listen(&["It comes up an inch out of the stone in your hand, quite easily, and the sky gets a little brighter. The rose leans over. You put it back. You have enough to do."]), stake + v3(0.09, 0.95, 0.0), 0.32, 2.3));

    let bell = v3(-3.4, 0.0, -9.6);
    b.solid("rose under wire", Support::Rests, |g| g.at(bell, |g| {
        g.mat(Mat::Carved, shade(COPING, 0.90));
        g.lathe(&[v2(0.26, 0.0), v2(0.26, 0.06), v2(0.15, 0.10), v2(0.12, 0.20), v2(0.12, 0.72), v2(0.20, 0.80), v2(0.27, 0.82), v2(0.27, 0.88), v2(0.0, 0.88)], 26);
        g.mat(Mat::Earth, [0.24, 0.17, 0.12]);
        g.at(Vec3::Y * 0.88, |g| g.lathe(&[v2(0.085, 0.0), v2(0.06, 0.03), v2(0.0, 0.04)], 14));
        g.mat(Mat::Grass, [0.12, 0.22, 0.07]);
        g.bar(v3(0.0, 0.90, 0.0), v3(0.012, 1.17, 0.0), 0.006, 0.005, 6);
        for (k, y) in [0.99f32, 1.06].into_iter().enumerate() {
            crate::places::ascent::leaf(g, v3(0.005, y, 0.0), Vec3::Y, v3(if k == 0 { 1.0 } else { -1.0 }, 0.35, 0.2).normalize(), 0.075);
        }
        // Four thorns.
        for k in 0..4 {
            let a = 1.7 * k as f32;
            let p = v3(0.004, 0.955 + 0.045 * k as f32, 0.0);
            g.bar(p, p + v3(a.cos() * 0.014, 0.004, a.sin() * 0.014), 0.0025, 0.0003, 4);
        }
        bud(g, v3(0.012, 1.18, 0.0), 0.040, [0.80, 0.07, 0.09]);
        g.mat(Mat::Iron, [0.52, 0.53, 0.55]);
        g.at(Vec3::Y * 0.88, |g| {
            let rib = [v2(0.170, 0.0), v2(0.172, 0.16), v2(0.168, 0.28), v2(0.150, 0.36), v2(0.098, 0.420), v2(0.012, 0.445)];
            for k in 0..14 {
                let a = TAU * k as f32 / 14.0;
                for r in rib.windows(2) {
                    g.bar(v3(r[0].x * a.cos(), r[0].y, r[0].x * a.sin()), v3(r[1].x * a.cos(), r[1].y, r[1].x * a.sin()), 0.0020, 0.0020, 4);
                }
            }
            for (r, y) in [(0.170, 0.004), (0.1725, 0.09), (0.1725, 0.18), (0.168, 0.28), (0.125, 0.395)] {
                g.at(Vec3::Y * y, |g| g.lathe(&[v2(r, -0.0025), v2(r + 0.003, 0.0), v2(r, 0.0025), v2(r - 0.003, 0.0), v2(r, -0.0025)], 28));
            }
            g.lathe(&[v2(0.016, 0.440), v2(0.020, 0.455), v2(0.012, 0.462), v2(0.024, 0.478), v2(0.018, 0.492), v2(0.0, 0.497)], 14);
        });
    }));
    b.interact(Interact::new("rose", "Look at the rose", Verb::Listen(&["One rose, with four thorns, under a cover made of wire. It had asked for glass. It lets you know that it was expecting somebody else, and then it coughs."]), bell + Vec3::Y * 1.1, 0.30, 2.4));

    // Things that come out after dark.
    let mut on = vec![];
    for (id, p) in [("glow-0", v3(9.3, 1.1, 5.2)), ("glow-1", v3(-2.0, 1.1, 13.2)), ("glow-2", v3(-5.6, 1.1, 1.0)), ("glow-3", v3(0.3, 1.5, 0.6))] {
        let me = part(w, id, area, Iso::new(p - Vec3::Y * 4.0, Quat::IDENTITY), Mesh::default(), Motion::Slide(Vec3::Y * 4.0), Drive::Flag("night:dark"), 0.30, Noise::None);
        w.parts[me].solid = false;
        on.push((me, p));
    }
    for (k, (on, p)) in on.into_iter().enumerate() {
        for j in 0..2 {
            let mut g = Geo::default();
            let mut r = Rng::new(8800 + 10 * k as u64 + j as u64);
            for _ in 0..9 {
                let p = v3(r.s() * if k == 1 { 4.0 } else { 1.1 }, r.s() * 0.7, r.s() * if k == 2 || k == 0 { 3.0 } else { 1.0 });
                g.mat(Mat::Glow, [0.95, 1.30, 0.30]);
                g.with(Affine3A::from_scale_rotation_translation(Vec3::splat(0.0085), Quat::IDENTITY, p), |g| ball(g, 5));
            }
            let ids = [["fly-0a", "fly-0b"], ["fly-1a", "fly-1b"], ["fly-2a", "fly-2b"], ["fly-3a", "fly-3b"]];
            // Up and down, more than round.
            let axis = [v3(1.0, 0.10, 0.0), v3(0.0, 0.10, 1.0)][if k == 1 { 0 } else { (k + j) % 2 }];
            let axis = if k == 0 || k == 2 { v3(0.0, 0.10, 1.0) } else { axis };
            let me = part(w, ids[k][j], area, Iso::new(p - Vec3::Y * 4.0, Quat::IDENTITY), g.mesh, Motion::Spin { axis: axis.normalize(), rate: [0.42, -0.31][j] }, Drive::Flag("night:dark"), 1.0, Noise::None);
            w.parts[me].solid = false;
            w.parts[me].on = Some(on);
            w.parts[me].flies = true;
        }
    }

    b.a.triggers.push(Trigger { id: "night-garden", center: v3(W1 - 1.6, 1.5, 0.0), half: v3(1.2, 2.0, 2.0), text: "It is the middle of the night. Through the arch behind you it is four in the afternoon, and neither of them seems to have noticed the other.", checkpoint: true });
    for (id, p, h) in [("night-south", v3(9.0, 1.2, 13.2), v3(2.0, 1.4, 1.5)), ("night-second", v3(-6.3, 1.2, 9.3), v3(1.6, 1.4, 1.4)), ("night-west", v3(-9.4, 1.2, 3.6), v3(1.5, 1.4, 1.6)), ("night-north", v3(-6.0, 1.2, -9.4), v3(1.6, 1.4, 1.5)), ("night-third", v3(3.6, 1.2, -5.6), v3(1.6, 1.4, 1.2))] {
        b.a.triggers.push(Trigger { id, center: p, half: h, text: if id == "night-west" { "A long wet lawn between two hedges. You can hear how quiet it is." } else { "" }, checkpoint: true });
    }
    b.a.triggers.push(Trigger { id: "night-court", center: v3(0.0, 1.2, 0.0), half: v3(3.3, 1.4, 3.3), text: "A lamp, a long chair, and the whole of the sky. He did himself rather well.", checkpoint: true });
    b.opening("in from the green", &[v3(W1 - 0.1, 0.03, 0.0), v3(13.2, 0.03, 0.0), v3(13.2, 0.03, 7.6), v3(13.2, 0.03, -8.0)]);
    b.a.spawn = Iso::yaw(v3(W1 - 1.5, 0.03, 0.0), FRAC_PI_2);
    b.a.floor = -8.0;
    let far = 200.0;
    b.a.beyond = vec![(v3(-far, 2.3, -far), v3(far, 60.0, W0 + 0.3)), (v3(-far, 2.3, W1 - 0.3), v3(far, 60.0, far)), (v3(-far, 2.3, -far), v3(W0 + 0.3, 60.0, far)), (v3(W1 - 0.3, 2.3, -far), v3(far, 60.0, far))];
    b.a.turned = "You are not the sort of person who climbs walls. It has been a long day.";
    w.areas.push(b.finish());
    yews.plant(w, area);
    for (y, on) in later {
        y.plant_on(w, area, on);
    }

    let flat = |_: f32, _: f32| 0.0;
    let hedged = |p: Vec2| {
        let m = p.abs().max_element();
        RINGS.iter().enumerate().any(|(k, r)| (m - r).abs() < T * 0.5 + 0.06 && (k < 2 || p.x > r - 0.6 || p.y > r - 0.6))
    };
    let lawn = |p: Vec2| p.x > W0 + 0.3 && p.x < W1 - 0.3 && p.y > W0 + 0.3 && p.y < W1 - 0.3 && !hedged(p) && !(p.x > 1.5 && p.y.abs() < 1.08) && p.length() > 2.45;
    let all = (v2(W0, W0), v2(W1, W1));
    sown.sow(w, area, LAWN, 700, all, 15.0, &flat, &lawn);
    sown.sow(w, area, DAISY, 701, all, 1.6, &flat, &lawn);
    let foot = |p: Vec2| {
        let m = p.abs().max_element();
        lawn(p) && RINGS.iter().any(|r| (0.52..0.85).contains(&(m - r).abs()))
    };
    sown.sow(w, area, LONG, 702, all, 2.6, &flat, &foot);
    sown.sow(w, area, FOXGLOVE, 703, all, 0.8, &flat, &|p| foot(p) && p.x < 0.0);
    let away = |p: Vec2| p.x < W0 - 5.0 || p.x > W1 + 5.0 || p.y < W0 - 5.0 || p.y > W1 + 5.0;
    kinds.wood(w, area, 710, 110, 100.0, &ground, &away);
    area
}

/// A rose half open: cups, one inside another.
fn bud(g: &mut Geo, at: Vec3, r: f32, dye: [f32; 3]) {
    for (k, (w, lift, tall)) in [(1.0f32, 0.0f32, 0.95f32), (0.78, 0.22, 1.02), (0.55, 0.42, 1.02), (0.32, 0.62, 0.92)].into_iter().enumerate() {
        g.mat(Mat::Cloth, shade(dye, 1.12 - 0.14 * k as f32));
        g.place(at + Vec3::Y * r * lift * 0.5, Quat::from_rotation_y(1.3 * k as f32) * Quat::from_rotation_x(0.10 * (k % 2) as f32), |g| {
            let (w, t) = (w * r, tall * r);
            g.lathe(&[v2(0.0, -0.10 * r), v2(w * 0.45, -0.04 * r), v2(w * 0.88, t * 0.35), v2(w * 0.95, t * 0.75), v2(w * 1.06, t), v2(w * 0.92, t * 0.94), v2(w * 0.80, t * 0.55), v2(0.0, t * 0.30)], [5, 6, 5, 7][k]);
        });
    }
}
