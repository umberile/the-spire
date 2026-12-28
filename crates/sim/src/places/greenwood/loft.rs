//! Behind the sky: a loft as wide as the Green, over the painted side of the
//! afternoon. The day is put away from here by hand, in an order, and whoever
//! puts it away goes down with it.
//!
//! It is laid out in the Green's own coordinates, so that the hatch is over the
//! hatch and what comes down through it stays in line.

use super::green::board;
use super::oak::{self, HALF, HATCH, SKY};
use crate::dials::Dial;
use crate::geo::*;
use crate::level::*;
use crate::places::exchange::fittings::sack;
use crate::places::exchange::town::IRON;
use crate::places::figures::ball;
use crate::places::gothic::{shade, Tint};
use crate::places::lodging::fittings::plate_at;
use crate::places::props::{self, BRASS};
use crate::places::vestibule::part;
use crate::rng::{mix, smooth, Rng};
use crate::world::World;
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The boards he stood on, and the ones over them.
pub const DECK: f32 = SKY + 0.40;
pub const OVER: f32 = SKY + 6.20;
/// The back of the canvas.
const LINEN: f32 = SKY + 0.02;
const X0: f32 = -15.0;
const X1: f32 = 17.0;
const MID: f32 = 1.0;
const BACK: f32 = 11.0;
/// The front edge of the deck, the end of the walk, the end of the canvas, and
/// the end of the building.
const EDGE: f32 = -1.2;
pub const TIP: f32 = -28.5;
const FAR: f32 = -34.0;
const END: f32 = -52.0;
const PIT: f32 = 17.0;
const EAVES: f32 = SKY + 7.6;
const RIDGE: f32 = SKY + 16.0;
/// Half the walk.
const WALK: f32 = 1.3;

const PLANK: Tint = [0.42, 0.34, 0.25];
const TIMBER: Tint = [0.26, 0.20, 0.145];
const HEMP: Tint = [0.55, 0.45, 0.29];
const ROPE: f32 = 0.013;

fn noise2(p: Vec2) -> f32 {
    crate::rng::noise2(p, 7)
}

/// Where the sun stands, and which way she goes when she is let go.
pub const SUN: Vec3 = Vec3::new(7.4, SKY + 3.55, -38.5);
const SETS: Vec3 = Vec3::new(7.3, -7.8, 0.0);
const LENS: f32 = 1.75;
/// The wedge, under her front wheel.
pub const CHOCK: Vec3 = Vec3::new(SUN.x + 1.42, SKY + 0.33, SUN.z + 1.02);

/// The basket: half its width, and how far it goes.
pub const BASKET: f32 = 1.06;
const FLOOR: f32 = 0.10;
pub const DROP: f32 = DECK + FLOOR - 0.135;
pub const RIDE: f32 = 34.0;

/// What wants weight on it, over the canvas.
pub const TRAY: Vec3 = Vec3::new(10.4, SKY + 3.6, -4.0);
/// The cord that has never been undone, and the sack it holds up.
pub const CORD: Vec3 = Vec3::new(-5.0, SKY + 11.25, -6.0);
/// Where the stars' rail is rung.
pub const KNOCK: Vec3 = Vec3::new(6.0, OVER - 1.05, EDGE + 0.10);
pub const BAGS: [Vec3; 3] = [Vec3::new(TRAY.x, TRAY.y + 0.10, TRAY.z), Vec3::new(8.3, DECK + 0.13, 8.6), Vec3::new(X1 - 0.42, SKY + 4.88, 5.6)];

/// How light it is in here: by the back of the day, until that is covered; by
/// the sun, until she has gone.
fn inside(h: f32) -> Env {
    let covered = smooth(16.0, 17.0, h);
    let low = ((h - 17.6) / 2.9).clamp(0.0, 1.0);
    let set = smooth(0.12, 0.62, low);
    let from = |a: Vec3, b: Vec3, c: Vec3| a.lerp(b, covered).lerp(c, set);
    Env {
        sun_dir: v3(0.165 + 0.13 * low, 0.066 - 0.050 * low, -0.98).normalize(),
        sun: v3(1.0, mix(0.70, 0.40, low), mix(0.40, 0.12, low)) * 3.6 * (1.0 - set),
        sky: false,
        ambient_up: from(v3(0.62, 0.78, 1.02) * 0.78, v3(0.060, 0.058, 0.078), v3(0.017, 0.022, 0.044)),
        ambient_down: from(v3(0.30, 0.39, 0.52) * 0.72, v3(0.036, 0.031, 0.036), v3(0.009, 0.011, 0.021)),
        mist: from(v3(0.36, 0.42, 0.48), v3(0.075, 0.060, 0.050), v3(0.010, 0.012, 0.022)),
        mist_density: 0.0012,
        mist_height: 30.0,
        mist_base: PIT,
        shafts: 0.0011,
        shaft_range: 34.0,
        shadow_range: 46.0,
        exposure: mix(mix(1.0, 1.55, covered), 2.7, set),
        wind: 0.06,
        echo: 0.55,
        motes: 0.9,
        weather: 0.0,
        ..Default::default()
    }
}

/// How high the roof is over here.
fn roof(x: f32) -> f32 {
    mix(RIDGE, EAVES, (x - MID).abs() / (X1 - MID))
}

pub fn hatch() -> Iso {
    Iso::new(HATCH - Vec3::Z * HALF, Quat::from_mat3(&Mat3::from_cols(Vec3::NEG_X, Vec3::Z, Vec3::Y)))
}

pub fn build(w: &mut World) -> usize {
    let area = w.areas.len();
    let mut b = AreaBuilder::new("behind-the-sky", "Behind the Sky");
    b.a.day = Some(("loft", inside));
    b.a.env = inside(16.0);
    b.a.deep = SKY - 2.0;
    b.a.floor = PIT - 20.0;
    w.dials.push(Dial { pace: 0.10, ..super::dial("loft", area, v3(MID, RIDGE - 1.0, BACK - 1.0), 0.0, "", &[("", 16.0), ("night-half", 16.5), ("night-down", 17.0), ("chock-out", 17.6), ("evening", 20.5)]) });
    b.a.zones.push(Zone { name: "the wings", center: v3(MID, (DECK + OVER) * 0.5, (BACK + EDGE) * 0.5 + 0.6), half: v3(X1 - MID, (OVER - DECK) * 0.5 + 0.2, (BACK - EDGE) * 0.5), yaw: 0.0, sky: 0.42, echo: 0.40, fill: Vec3::ZERO, soft: 1.6, hush: 0.0 });

    shell(&mut b);
    deck(&mut b);
    gallery(w, &mut b, area);
    b.portal("green", hatch(), oak::LID);
    lid(w, &mut b, area);
    cage(&mut b);
    night(w, area);
    stars(w, &mut b, area);
    sun(w, &mut b, area);
    ropes(&mut b);
    things(w, &mut b, area);
    b.opening("along the walk", &[v3(MID, DECK + 0.01, EDGE + 0.2), v3(MID, DECK + 0.01, TIP + 0.8)]);
    b.a.triggers.push(Trigger { id: "in-the-loft", center: v3(MID, OVER - 1.6, 5.0), half: v3(16.0, 1.7, 8.0), text: "So this is what is behind it. Dust, mostly, and rope, and the back of a very large picture with the light coming through.", checkpoint: true });
    b.a.spawn = Iso::new(v3(MID, DECK, 6.0), Quat::IDENTITY);
    w.areas.push(b.finish());
    area
}

/// Walls and a roof, and the deep place at the end where the sun goes.
fn shell(b: &mut AreaBuilder) {
    b.solid("walls", Support::Shell, |g| {
        let mut r = Rng::new(701);
        let step = 0.42;
        for (x, s) in [(X0, 1.0f32), (X1, -1.0)] {
            let n = ((BACK - END) / step) as usize;
            for k in 0..n {
                let (a, c) = (mix(END, BACK, k as f32 / n as f32), mix(END, BACK, (k + 1) as f32 / n as f32));
                g.mat(Mat::Wood, shade(TIMBER, r.range(0.62, 0.92)));
                let (a, c) = if s > 0.0 { (c, a) } else { (a, c) };
                g.quad(v3(x, PIT, a), v3(x, PIT, c), v3(x, EAVES + 0.02, c), v3(x, EAVES + 0.02, a));
            }
        }
        for (z, s) in [(BACK, -1.0f32), (END, 1.0)] {
            let n = 2 * ((X1 - MID) / step) as usize;
            for k in 0..n {
                let (a, c) = (mix(X0, X1, k as f32 / n as f32), mix(X0, X1, (k + 1) as f32 / n as f32));
                g.mat(Mat::Wood, shade(TIMBER, r.range(0.62, 0.92)));
                let (a, c) = if s > 0.0 { (a, c) } else { (c, a) };
                g.quad(v3(a, PIT, z), v3(c, PIT, z), v3(c, roof(c) + 0.02, z), v3(a, roof(a) + 0.02, z));
            }
        }
        // What the canvas stops at.
        g.mat(Mat::Rubble, [0.46, 0.40, 0.36]);
        g.quad(v3(X1, PIT, FAR), v3(X0, PIT, FAR), v3(X0, LINEN, FAR), v3(X1, LINEN, FAR));
        g.mat(Mat::Earth, [0.30, 0.25, 0.20]);
        g.quad(v3(X0, PIT, FAR), v3(X1, PIT, FAR), v3(X1, PIT, END), v3(X0, PIT, END));
    })
    .shadowless = true;
    b.solid("roof", Support::Shell, |g| {
        let mut r = Rng::new(702);
        let n = ((BACK - END) / 0.40) as usize;
        for k in 0..n {
            let (a, c) = (mix(END, BACK, k as f32 / n as f32), mix(END, BACK, (k + 1) as f32 / n as f32));
            for x in [X0, X1] {
                g.mat(Mat::Wood, shade(TIMBER, r.range(0.55, 0.88)));
                let (a, c) = if x < MID { (a, c) } else { (c, a) };
                g.quad(v3(x, EAVES, a), v3(MID, RIDGE, a), v3(MID, RIDGE, c), v3(x, EAVES, c));
            }
        }
    })
    .shadowless = true;
    b.solid("trusses", Support::Fixed, |g| {
        let mut z = BACK - 0.5;
        while z > END + 0.4 {
            let half = 0.13;
            g.mat(Mat::Wood, shade(TIMBER, 1.05));
            for (x, s) in [(X0, 1.0f32), (X1, -1.0)] {
                // Post, rafter, and a knee between them.
                let foot = if z < FAR { PIT } else { SKY - 0.1 };
                g.bevel(v3(x - 0.02, foot, z - half), v3(x + s * 0.30, EAVES - 0.1, z + half), 0.02);
                let up = |t: f32, d: f32| v3(mix(x, MID, t), mix(EAVES, RIDGE, t) - d, z);
                g.sweep(&[v2(-half, -0.17), v2(half, -0.17), v2(half, 0.17), v2(-half, 0.17)], &[up(0.0, 0.19), up(1.0, 0.19)], Vec3::Y, false, true);
                g.bar(v3(x + s * 0.2, EAVES - 2.1, z), up(0.13, 0.30), 0.085, 0.085, 8);
            }
            g.bevel(v3(X0, EAVES - 0.42, z - half - 0.01), v3(X1, EAVES - 0.06, z + half + 0.01), 0.025);
            // Collar and king post.
            let y = SKY + 11.6;
            let x = (RIDGE - y) / (RIDGE - EAVES) * (X1 - MID) - 0.25;
            g.bevel(v3(MID - x, y - 0.14, z - 0.10), v3(MID + x, y + 0.14, z + 0.10), 0.02);
            g.bevel(v3(MID - 0.11, EAVES - 0.10, z - 0.10), v3(MID + 0.11, RIDGE - 0.1, z + 0.10), 0.02);
            z -= 5.5;
        }
        // Purlins, on top of the rafters and under the boards.
        for t in [0.33f32, 0.68] {
            for x in [X0, X1] {
                let p = v3(mix(x, MID, t), mix(EAVES, RIDGE, t) - 0.05, 0.0);
                g.bevel(v3(p.x - 0.08, p.y - 0.10, END), v3(p.x + 0.08, p.y + 0.10, BACK), 0.015);
            }
        }
    });
}

/// A floor of boards along z, with a square hole in it.
fn boarded(g: &mut Geo, r: &mut Rng, (lo, hi): (Vec2, Vec2), (y0, y1): (f32, f32), hole: (Vec2, Vec2), tint: Tint) {
    let n = ((hi.x - lo.x) / 0.235).round() as usize;
    // Its edges fall between two boards.
    let mut cuts: Vec<f32> = (0..=n).map(|k| mix(lo.x, hi.x, k as f32 / n as f32)).collect();
    for e in [hole.0.x, hole.1.x] {
        let k = (1..n).min_by(|a, b| (cuts[*a] - e).abs().total_cmp(&(cuts[*b] - e).abs())).unwrap();
        cuts[k] = e;
    }
    for k in cuts.windows(2) {
        let (a, c) = (k[0], k[1]);
        let mid = (a + c) * 0.5;
        g.mat(Mat::Wood, shade(tint, r.range(0.80, 1.12)));
        let open = mid > hole.0.x && mid < hole.1.x;
        for (p, q) in if open { vec![(lo.y, hole.0.y), (hole.1.y, hi.y)] } else { vec![(lo.y, hi.y)] } {
            g.boxy(v3(a + 0.002, y0, p), v3(c - 0.002, y1, q));
        }
    }
    // Nothing shows between them.
    g.mat(Mat::Wood, shade(tint, 0.35));
    for (p, q) in [(lo, v2(hole.0.x, hi.y)), (v2(hole.1.x, lo.y), hi), (v2(hole.0.x, lo.y), v2(hole.1.x, hole.0.y)), (v2(hole.0.x, hole.1.y), v2(hole.1.x, hi.y))] {
        g.boxy(v3(p.x, y0 + 0.012, p.y), v3(q.x, y1 - 0.012, q.y));
    }
}

fn deck(b: &mut AreaBuilder) {
    let (lo, hi) = (HATCH - HALF, HATCH + HALF);
    b.solid("deck", Support::Shell, |g| {
        let mut r = Rng::new(711);
        boarded(g, &mut r, (v2(X0, EDGE), v2(X1, BACK)), (DECK - 0.10, DECK), (v2(lo.x, lo.z), v2(hi.x, hi.z)), PLANK);
        // Its edge over the canvas, and the four sides of the hatch.
        g.mat(Mat::Wood, shade(PLANK, 0.75));
        g.bevel(v3(X0, SKY, EDGE - 0.05), v3(X1, DECK - 0.004, EDGE + 0.03), 0.008);
        g.mat(Mat::Wood, shade(PLANK, 0.85));
        let e = 0.005;
        for (p, q) in [(v2(lo.x - 0.05, lo.z - 0.05), v2(lo.x + e, hi.z + 0.05)), (v2(hi.x - e, lo.z - 0.05), v2(hi.x + 0.05, hi.z + 0.05)), (v2(lo.x, lo.z - 0.05), v2(hi.x, lo.z + e)), (v2(lo.x, hi.z - e), v2(hi.x, hi.z + 0.05))] {
            // The lid goes away through the side at -x.
            let y = if q.x <= lo.x + e { DECK - 0.15 } else { SKY };
            g.boxy(v3(p.x, y, p.y), v3(q.x, DECK - 0.004, q.y));
        }
    });
    b.solid("the walk", Support::Rests, |g| {
        let mut r = Rng::new(712);
        let n = ((EDGE - TIP) / 0.26).round() as usize;
        for k in 0..n {
            let (a, c) = (mix(EDGE, TIP, k as f32 / n as f32), mix(EDGE, TIP, (k + 1) as f32 / n as f32));
            g.mat(Mat::Wood, shade(PLANK, r.range(0.78, 1.12)));
            let (l, q) = (r.range(0.0, 0.04), r.range(0.0, 0.04));
            g.bevel(v3(MID - WALK + l, DECK - 0.055, c + 0.004), v3(MID + WALK - q, DECK, a - 0.004), 0.005);
        }
        g.mat(Mat::Wood, shade(PLANK, 0.55));
        for s in [-1.0f32, 1.0] {
            g.boxy(v3(MID + s * 0.75 - 0.05, DECK - 0.17, TIP), v3(MID + s * 0.75 + 0.05, DECK - 0.05, EDGE));
        }
        // Little feet, with room between them for a night to come out.
        let feet = 9;
        for k in 0..=feet {
            let z = mix(EDGE - 0.4, TIP + 0.10, k as f32 / feet as f32);
            g.boxy(v3(MID - WALK + 0.05, DECK - 0.20, z - 0.05), v3(MID + WALK - 0.05, DECK - 0.13, z + 0.05));
            for s in [-1.0f32, 1.0] {
                g.boxy(v3(MID + s * (WALK - 0.09) - 0.035, SKY, z - 0.035), v3(MID + s * (WALK - 0.09) + 0.035, DECK - 0.13, z + 0.035));
            }
        }
    });
    // A rail across the end of it, where there is only the dark after.
    b.solid("the end of the walk", Support::Rests, |g| {
        g.mat(Mat::Wood, shade(PLANK, 0.8));
        for x in [MID - WALK + 0.08, MID, MID + WALK - 0.08] {
            g.bevel(v3(x - 0.04, DECK - 0.01, TIP + 0.05), v3(x + 0.04, DECK + 1.04, TIP + 0.13), 0.008);
        }
        g.bevel(v3(MID - WALK, DECK + 1.02, TIP + 0.03), v3(MID + WALK, DECK + 1.09, TIP + 0.15), 0.012);
        g.mat(Mat::Leather, HEMP);
        g.bar(v3(MID - WALK + 0.08, DECK + 0.55, TIP + 0.09), v3(MID + WALK - 0.08, DECK + 0.55, TIP + 0.09), 0.014, 0.014, 6);
    });
    // The back of the day.
    b.solid("the back of the sky", Support::Shell, |g| {
        let (nx, nz) = (64usize, 70usize);
        let at = |i: usize, k: usize| {
            let (x, z) = (mix(X0, X1, i as f32 / nx as f32), mix(EDGE + 0.02, FAR, k as f32 / nz as f32));
            // It is stretched, but not as well as all that.
            let y = 0.010 * (noise2(v2(x * 0.45, z * 0.45)) - 0.5) + 0.004 * (noise2(v2(x * 1.9, z * 1.9)) - 0.5);
            v3(x, LINEN + y, z)
        };
        // The paint has come through, more in some places than others.
        let dye = |p: Vec3| {
            let t = noise2(v2(p.x * 0.22 + 7.0, p.z * 0.16)) * 0.7 + noise2(v2(p.x * 0.8, p.z * 0.6 + 3.0)) * 0.3;
            let warm = smooth(-14.0, -34.0, p.z) * smooth(-2.0, 8.0, p.x);
            v3(0.60, 0.67, 0.72).lerp(v3(0.36, 0.52, 0.76), smooth(0.25, 0.80, t)).lerp(v3(0.88, 0.70, 0.47), warm * 0.7).to_array()
        };
        g.mat(Mat::Cloth, [1.0; 3]);
        for i in 0..nx {
            for k in 0..nz {
                let q = [at(i, k), at(i + 1, k), at(i + 1, k + 1), at(i, k + 1)].map(|p| {
                    g.tint = dye(p);
                    g.vert(p, Vec3::Y, v2(p.x, p.z))
                });
                g.mesh.idx.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
            }
        }
    });
    b.ghost("seams", Support::Rests, |g| {
        // Widths of it sewn together, and where it has been patched.
        g.mat(Mat::Cloth, [0.40, 0.42, 0.42]);
        for k in 1..13 {
            let x = X0 + 2.46 * k as f32;
            if (x - MID).abs() > WALK + 0.05 {
                g.boxy(v3(x - 0.022, LINEN, FAR), v3(x + 0.022, LINEN + 0.0085, EDGE));
            }
        }
        let mut r = Rng::new(719);
        for k in 0..9 {
            let s = if k % 2 == 0 { 1.0f32 } else { -1.0 };
            let p = v3(MID + s * r.range(2.6, 14.0), LINEN + 0.0092, r.range(-30.0, -2.5));
            let (a, c) = (r.range(0.18, 0.55), r.range(0.18, 0.45));
            g.mat(Mat::Cloth, shade([0.70, 0.66, 0.54], r.range(0.8, 1.05)));
            g.place(p, Quat::from_rotation_y(r.range(-0.4, 0.4)), |g| {
                g.quad(v3(-a, 0.0, c), v3(a, 0.0, c), v3(a, 0.0, -c), v3(-a, 0.0, -c));
                g.mat(Mat::Leather, [0.20, 0.16, 0.12]);
                for (n, l, m, turn) in [((a * 14.0) as usize, a, c, false), ((c * 14.0) as usize, c, a, true)] {
                    for i in 0..n {
                        let t = mix(-l, l, (i as f32 + 0.5) / n as f32);
                        for e in [-1.0f32, 1.0] {
                            let q = if turn { v3(e * m, 0.0012, t) } else { v3(t, 0.0012, e * m) };
                            let h = if turn { v3(0.030, 0.0008, 0.005) } else { v3(0.005, 0.0008, 0.030) };
                            g.boxy(q - h, q + h);
                        }
                    }
                }
            });
        }
    });
    let flat = Quat::from_rotation_x(-FRAC_PI_2);
    for (text, p, yaw, w, h, size) in [
        ("AFTERNOON", v3(-7.6, LINEN + 0.0125, -9.0), 0.0, 9.0, 1.8, 1.25),
        ("THIS SIDE IN", v3(-7.6, LINEN + 0.0125, -11.0), 0.0, 6.0, 0.8, 0.46),
        ("4 O'CLOCK", v3(9.6, LINEN + 0.0125, -15.0), 0.0, 7.0, 1.6, 1.05),
        ("Not to be folded", v3(9.6, LINEN + 0.0125, -16.6), 0.0, 6.0, 0.7, 0.40),
    ] {
        b.a.signs.push(Sign { text, pose: Iso::new(p, Quat::from_rotation_y(yaw) * flat), w, h, size, ink: [0.22, 0.25, 0.30], until: "night-down", ..Default::default() });
    }
}

/// The boards overhead, which are boards underfoot to whoever comes up by the
/// hatch: a rail along the edge, the right way up for them, that the stars go by.
fn gallery(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let (lo, hi) = (HATCH - BASKET - 0.09, HATCH + BASKET + 0.09);
    b.solid("the boards overhead", Support::Fixed, |g| {
        let mut r = Rng::new(721);
        boarded(g, &mut r, (v2(X0, EDGE), v2(X1, BACK)), (OVER, OVER + 0.07), (v2(lo.x, lo.z), v2(hi.x, hi.z)), shade(PLANK, 0.86));
        g.mat(Mat::Wood, shade(TIMBER, 0.95));
        for k in 0..=13 {
            let x = mix(X0 + 0.2, X1 - 0.2, k as f32 / 13.0);
            if x < lo.x - 0.1 || x > hi.x + 0.1 {
                g.boxy(v3(x - 0.06, OVER + 0.07, EDGE), v3(x + 0.06, OVER + 0.27, BACK));
            }
        }
        let e = 0.005;
        for (a, c) in [(lo.x - 0.10, lo.x + e), (hi.x - e, hi.x + 0.10)] {
            g.boxy(v3(a, OVER - 0.02, lo.z - 0.10), v3(c, OVER + 0.27, hi.z + 0.10));
        }
        for (a, c) in [(lo.z - 0.10, lo.z + e), (hi.z - e, hi.z + 0.10)] {
            g.boxy(v3(lo.x, OVER - 0.02, a), v3(hi.x, OVER + 0.27, c));
        }
        g.bevel(v3(X0, OVER - 0.13, EDGE - 0.06), v3(X1, OVER + 0.30, EDGE + 0.03), 0.015);
        // Hung from the ties.
        g.mat(Mat::Iron, IRON);
        for z in [BACK - 0.5, BACK - 6.0] {
            for k in 0..5 {
                let x = mix(X0 + 2.0, X1 - 2.0, k as f32 / 4.0) + if k == 2 { 2.4 } else { 0.0 };
                g.bar(v3(x, OVER + 0.05, z), v3(x, EAVES - 0.2, z), 0.018, 0.018, 6);
            }
        }
    });
    let rail = v3(0.0, KNOCK.y, KNOCK.z);
    b.solid("the stars' rail", Support::Hangs, |g| {
        let n = 20;
        for k in 0..=n {
            let x = mix(X0 + 0.12, X1 - 0.12, k as f32 / n as f32);
            g.mat(Mat::Wood, shade(PLANK, 0.8));
            g.bevel(v3(x - 0.032, rail.y + 0.05, rail.z - 0.032), v3(x + 0.032, OVER + 0.02, rail.z + 0.032), 0.007);
            g.mat(Mat::Gilt, shade(BRASS, 0.9));
            g.lathe_at(v3(x, rail.y + 0.052, rail.z));
        }
        g.bar(v3(X0 + 0.02, rail.y, rail.z), v3(X1 - 0.02, rail.y, rail.z), 0.036, 0.036, 14);
        g.mat(Mat::Leather, HEMP);
        for t in [0.40f32, 0.72] {
            g.bar(v3(X0 + 0.02, OVER - t, rail.z), v3(X1 - 0.02, OVER - t, rail.z), 0.012, 0.012, 6);
        }
        // From here to every tin there is.
        g.mat(Mat::Iron, [0.40, 0.38, 0.34]);
        for k in 0..28 {
            let x = X0 + 0.8 + 1.13 * k as f32;
            if (x - MID).abs() < WALK + 0.3 {
                continue;
            }
            g.bar(v3(x, rail.y - 0.03, rail.z), v3(x, SKY + 0.10, EDGE - 0.12), 0.003, 0.003, 4);
        }
    });
    // Upside down to the deck, and the right way up to whoever can read it.
    let over = Quat::from_rotation_z(PI);
    board(b, "stars' board", Iso::new(v3(KNOCK.x + 0.95, OVER - 0.62, KNOCK.z + 0.052), over), (0.74, 0.30), 0.105, "STARS\nRing and return", [0.12, 0.13, 0.20], [2.6, 2.4, 1.8]);
    let down = Quat::from_mat3(&Mat3::from_cols(Vec3::NEG_X, Vec3::NEG_Z, Vec3::NEG_Y));
    for (text, p, w0, h, size) in [("PIM WAS HERE\nit is just the back", v3(3.6, OVER - 0.003, 1.9), 1.6, 0.42, 0.135), ("SO WAS C", v3(3.75, OVER - 0.003, 1.45), 0.8, 0.2, 0.12)] {
        b.a.signs.push(Sign { text, pose: Iso::new(p, down), w: w0, h, size, ink: [0.80, 0.80, 0.74], ..Default::default() });
    }
    plate_at(w, b, area, "plate overhead", Iso::new(v3(KNOCK.x, OVER, 4.1), Quat::from_rotation_x(FRAC_PI_2)), 0.75);

    // A knocker on a string.
    let mut g = Geo::default();
    g.mat(Mat::Leather, HEMP);
    g.bar(Vec3::ZERO, Vec3::Y * 0.24, 0.004, 0.004, 5);
    g.mat(Mat::Wood, [0.52, 0.36, 0.20]);
    g.at(Vec3::Y * 0.27, |g| g.with(Affine3A::from_scale(v3(0.034, 0.045, 0.034)), |g| ball(g, 10)));
    w.meshes.push(g.mesh);
    // It hangs the way the Lampman stood, which is upwards.
    let hung = Iso::new(KNOCK + v3(0.16, 0.036, 0.0), Quat::IDENTITY);
    w.nodes.push(Node { name: "stars' knocker", area, pose: hung, axis: Vec3::X, mesh: w.meshes.len() - 1, note: 369.99, ..Default::default() });
    b.interact(Interact::new("star-knocker", "Ring the rail", Verb::Ring { node: w.nodes.len() - 1, note: 369.99 }, KNOCK, 0.22, 2.0));
    w.tuned.push(Tuned {
        id: "star-rail",
        area,
        pos: KNOCK,
        note: 369.99,
        flag: "stars-out",
        toggles: false,
        when: "night-down",
        deaf: "The rail gives you its note back, and a few hundred tins rattle somewhere under your voice and stay shut. There is no night for them to come out in.",
        within: 2.0,
        faint: "A long brass rail answers, over your head. It wants somebody close to it, which is to say standing where he stood.",
        ..Default::default()
    });
}

trait Collar {
    fn lathe_at(&mut self, p: Vec3);
}
impl Collar for Geo {
    /// A brass socket on a rail, a post going up out of it.
    fn lathe_at(&mut self, p: Vec3) {
        self.at(p, |g| g.lathe(&[v2(0.0, -0.02), v2(0.050, -0.02), v2(0.050, 0.03), v2(0.040, 0.045), v2(0.0, 0.045)], 12));
    }
}

/// The way in, and what comes down over it once somebody is in.
fn lid(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let mut g = Geo::default();
    let h = HALF + 0.02;
    let mut r = Rng::new(731);
    for k in 0..11 {
        let (a, c) = (mix(-h, h, k as f32 / 11.0), mix(-h, h, (k + 1) as f32 / 11.0));
        g.mat(Mat::Wood, shade(PLANK, r.range(0.70, 0.95)));
        g.bevel(v3(-h, 0.0, a + 0.002), v3(h, 0.05, c - 0.002), 0.004);
    }
    g.mat(Mat::Iron, IRON);
    for x in [-0.95f32, 0.95] {
        g.bevel(v3(x - 0.04, 0.048, -h + 0.05), v3(x + 0.04, 0.060, h - 0.05), 0.003);
    }
    let at = Iso::new(HATCH + Vec3::Y * 0.10, Quat::IDENTITY);
    let me = part(w, "sky-lid", area, at, g.mesh, Motion::Slide(Vec3::NEG_X * (2.0 * HALF + 0.06)), Drive::Any(&["sky-open", "evening"]), 1.1, Noise::Wood);
    b.a.signs.push(Sign { text: "MIND THE GREEN", pose: Iso::new(v3(0.0, 0.0508, 0.0), Quat::from_rotation_x(-FRAC_PI_2)), w: 1.7, h: 0.3, size: 0.17, ink: [0.72, 0.68, 0.56], on: Some(me), ..Default::default() });
    // Open to anybody, until there is somebody in.
    w.rules.push(Rule { flag: "sky-open", when: vec![When::Not("in-the-loft")], text: "", keeps: false });
}

/// What the basket runs up and down in, open towards the back. It is also what
/// stops somebody who comes in at a run from going on into the rafters.
fn cage(b: &mut AreaBuilder) {
    // Standing on the rim of the hatch.
    let r = HALF + 0.035;
    let side = [(v2(-r, r), v2(-r, -r)), (v2(-r, -r), v2(r, -r)), (v2(r, -r), v2(r, r))];
    b.solid("guides", Support::Rests, |g| g.at(HATCH, |g| {
        g.mat(Mat::Iron, IRON);
        let (y0, y1) = (DECK - SKY, OVER - SKY);
        for (x, z) in POSTS {
            g.bevel(v3(x * r - 0.03, y0 - 0.01, z * r - 0.03), v3(x * r + 0.03, y1 + 0.01, z * r + 0.03), 0.006);
        }
        for k in 0..4 {
            let y = mix(y0 + 0.03, y1 - 0.03, k as f32 / 3.0);
            for (a, c) in side {
                g.bar(v3(a.x, y, a.y), v3(c.x, y, c.y), 0.013, 0.013, 6);
            }
        }
    }));
    b.ghost("netting", Support::Fixed, |g| g.at(HATCH, |g| {
        g.mat(Mat::Leather, shade(HEMP, 0.8));
        let (y0, y1) = (DECK - SKY + 0.04, OVER - SKY - 0.04);
        let (wide, tall, step) = (2.0 * r, y1 - y0, 0.34);
        for (a, c) in side {
            let at = |u: f32, y: f32| { let p = a.lerp(c, u / wide); v3(p.x, y0 + y, p.y) };
            for k in 1..((wide + tall) / step) as usize {
                let d = k as f32 * step;
                // Up to the right, and up to the left.
                let (p, q) = (v2((d - tall).max(0.0), (tall - d).max(0.0)), v2(d.min(wide), tall - (d - wide).max(0.0)));
                let q = v2(q.x, (p.y + q.x - p.x).min(tall));
                g.bar(at(p.x, p.y), at(q.x, q.y), 0.0045, 0.0045, 4);
                g.bar(at(wide - p.x, p.y), at(wide - q.x, q.y), 0.0045, 0.0045, 4);
            }
        }
    }));
    b.rough("net to lean on", Support::Rests, |g| g.at(HATCH, |g| {
        g.mat(Mat::Leather, [1.0; 3]);
        for (a, c) in side {
            let (lo, hi) = (a.min(c) - 0.012, a.max(c) + 0.012);
            g.boxy(v3(lo.x, DECK - SKY, lo.y), v3(hi.x, OVER - SKY, hi.y));
        }
    }));
}

/// The two halves of the night, a drawer's worth of black cloth to each side.
fn night(w: &mut World, area: usize) {
    const IDS: [[&str; 7]; 2] = [["night-l-0", "night-l-1", "night-l-2", "night-l-3", "night-l-4", "night-l-5", "night-l-6"], ["night-r-0", "night-r-1", "night-r-2", "night-r-3", "night-r-4", "night-r-5", "night-r-6"]];
    let wide = (X1 - MID - WALK) / 7.0;
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        for k in 0..7 {
            let mut g = Geo::default();
            let (z0, z1) = (EDGE - 0.10, FAR + 0.05);
            let n = 26;
            // Hung in folds, which do not all pull out.
            let y = |t: f32, z: f32| 0.0035 * (t * TAU * 6.0 + z * 0.13 + k as f32).sin() * (1.0 - 0.6 * t);
            let long = 10;
            for a in 0..n {
                let (t, u) = (a as f32 / n as f32, (a + 1) as f32 / n as f32);
                for c in 0..long {
                    let (z, zz) = (mix(z0, z1, c as f32 / long as f32), mix(z0, z1, (c + 1) as f32 / long as f32));
                    let tone = 0.85 + 0.35 * noise2(v2(t * 3.0 + k as f32 * 5.0 + i as f32 * 50.0, z * 0.2));
                    g.mat(Mat::Cloth, shade([0.030, 0.036, 0.085], tone));
                    let p = |t: f32, z: f32| v3(s * (wide + 0.03) * (t - 1.0), y(t, z), z);
                    if s > 0.0 {
                        g.quad(p(t, z), p(u, z), p(u, zz), p(t, zz));
                    } else {
                        g.quad(p(u, z), p(t, z), p(t, zz), p(u, zz));
                    }
                }
            }
            // The stars are in tins, let into it.
            for q in tins(i, k) {
                g.mat(Mat::Iron, [0.50, 0.49, 0.46]);
                g.at(v3(q.x - s * (wide * (k as f32 + 1.0)), 0.0, q.y), |g| {
                    let r = q.z * 1.7 + 0.022;
                    g.lathe(&[v2(r + 0.012, 0.0), v2(r + 0.010, 0.010), v2(r, 0.012), v2(r - 0.004, 0.006), v2(0.0, 0.006)], 12);
                });
            }
            g.mat(Mat::Wood, [0.12, 0.09, 0.07]);
            g.bar(v3(0.0, 0.008, z0), v3(0.0, 0.008, z1), 0.018, 0.018, 7);
            if k == 6 {
                // What it is drawn by.
                g.mat(Mat::Leather, shade(HEMP, 0.7));
                for z in [-3.0f32, -12.0, -21.0, -30.0] {
                    g.bar(v3(0.0, 0.012, z), v3(s * 16.0, 0.012, z), 0.009, 0.009, 5);
                }
            }
            let far = wide * (k as f32 + 1.0);
            // Each lies on the one that comes out after it.
            let at = v3(MID + s * WALK, LINEN + 0.030 + 0.011 * (6 - k) as f32, 0.0);
            let me = part(w, IDS[i][k], area, Iso::new(at, Quat::IDENTITY), g.mesh, Motion::Slide(Vec3::X * s * far), Drive::Flag(["night-left", "night-right"][i]), (2.1 / far).min(1.0), if k == 6 { Noise::Wood } else { Noise::None });
            w.parts[me].solid = false;
        }
    }
    for f in ["night-left", "night-right"] {
        w.rules.push(Rule { flag: "night-half", when: vec![When::Flag(f)], text: "", keeps: true });
    }
    w.rules.push(Rule { flag: "night-down", when: vec![When::At("night-l-6", 1.0), When::At("night-r-6", 1.0)], text: "The two halves meet the walls and lie still. It is dark now, under there. Nobody has looked up yet.", keeps: true });

    // The left: a sack, and what holds it up.
    let mut g = Geo::default();
    g.place(v3(0.0, -0.60, 0.0), Quat::from_rotation_z(FRAC_PI_2), |g| g.with(Affine3A::from_scale(v3(1.9, 1.9, 1.6)), |g| g.at(v3(0.0, -0.14, 0.0), |g| sack(g, [0.46, 0.40, 0.29], 2.0))));
    g.mat(Mat::Leather, HEMP);
    g.bar(v3(0.0, -0.10, 0.0), v3(0.0, 14.0, 0.0), 0.016, 0.016, 6);
    let top = CORD - Vec3::Y * 0.36;
    let me = part(w, "sack-left", area, Iso::new(top, Quat::IDENTITY), g.mesh, Motion::Slide(Vec3::NEG_Y * 6.9), Drive::Flag("night-left"), 0.75, Noise::Wood);
    w.parts[me].solid = false;
    let mut g = Geo::default();
    g.mat(Mat::Bark, [0.62, 0.50, 0.30]);
    // Round the collar and round the neck of the sack, a good many times.
    let turns: Vec<Vec3> = (0..=84).map(|i| { let t = i as f32 / 84.0; let a = TAU * 6.0 * t; v3(-0.07 + 0.14 * t, 0.34 + 0.185 * a.cos(), 0.135 * a.sin()) }).collect();
    g.sweep(&ngon(6, 0.015, 0.0), &turns, Vec3::X, false, true);
    let neck: Vec<Vec3> = (0..=60).map(|i| { let t = i as f32 / 60.0; let a = TAU * 5.0 * t; v3(0.055 * a.cos(), -0.10 + 0.20 * t, 0.055 * a.sin()) }).collect();
    g.sweep(&ngon(6, 0.014, 0.0), &neck, Vec3::Y, false, true);
    for s in [-1.0f32, 1.0] {
        g.sweep(&ngon(6, 0.012, 0.0), &[v3(s * 0.05, 0.08, 0.05), v3(s * 0.12, 0.02, 0.09), v3(s * 0.15, -0.12, 0.08), v3(s * 0.17, -0.30, 0.09)], Vec3::Z, false, true);
    }
    w.meshes.push(g.mesh);
    w.wicks.push(WickDef { part: None, id: "sky-cord".into(), area, pos: CORD, body: None, fuel: Fuel::Cord, lit: false, shadow: false, mesh: Some((w.meshes.len() - 1, Iso::new(CORD, Quat::IDENTITY))) });
    w.rules.push(Rule { flag: "sky-cord-lit", when: vec![When::Lit("sky-cord")], text: "", keeps: true });
    w.rules.push(Rule { flag: "night-left", when: vec![When::Since("sky-cord-lit", 1.3)], text: "The cord goes. The sack comes down, and half a night runs out from under the walk as if it had been waiting behind a door.", keeps: true });

    // The right: a tray, with one sandbag in it.
    let mut g = Geo::default();
    let h = 0.66;
    g.mat(Mat::Wood, shade(PLANK, 0.9));
    for k in 0..6 {
        let x = mix(-h, h, k as f32 / 6.0);
        g.boxy(v3(x + 0.003, -0.04, -h), v3(x + h / 3.0 - 0.003, 0.0, h));
    }
    g.mat(Mat::Wood, shade(PLANK, 0.7));
    for s in [-1.0f32, 1.0] {
        g.bevel(v3(s * h - 0.03, -0.05, -h - 0.03), v3(s * h + 0.03, 0.17, h + 0.03), 0.006);
        g.bevel(v3(-h, -0.05, s * h - 0.03), v3(h, 0.17, s * h + 0.03), 0.006);
    }
    let bare = g.mesh.clone();
    g.mat(Mat::Leather, HEMP);
    let ring = Vec3::Y * 1.7;
    for (x, z) in [(-h, -h), (h, -h), (h, h), (-h, h)] {
        g.bar(v3(x, 0.16, z), ring, 0.012, 0.012, 6);
    }
    g.bar(ring, Vec3::Y * 16.0, 0.016, 0.016, 6);
    g.mat(Mat::Iron, IRON);
    g.at(ring, |g| g.lathe(&[v2(0.0, -0.05), v2(0.04, -0.03), v2(0.05, 0.02), v2(0.0, 0.07)], 10));
    let me = part(w, "sky-tray", area, Iso::new(TRAY, Quat::IDENTITY), g.mesh, Motion::Slide(Vec3::NEG_Y * 1.3), Drive::Plate("sky-tray"), 0.35, Noise::Wood);
    w.meshes.push(bare);
    w.parts[me].hull = Some(w.meshes.len() - 1);
    w.plates.push(Plate { id: "sky-tray", area, lo: TRAY - v3(h, 1.5, h), hi: TRAY + v3(h, 0.9, h), need: 74.0, flag: "night-right" });
    w.rules.push(Rule { flag: "night-right-said", when: vec![When::Flag("night-right")], text: "That is enough. The tray goes down, and the other half of the night comes out from under the walk, slowly, on dry wheels.", keeps: true });
    for (k, p) in BAGS.into_iter().enumerate() {
        let mut g = Geo::default();
        g.at(Vec3::Y * -0.115, |g| sack(g, [0.50, 0.43, 0.31], 5.0 + k as f32));
        w.meshes.push(g.mesh);
        let q = Quat::from_rotation_y([0.4, 2.0, 1.4][k]);
        w.bodies.push(BodyDef { id: ["sky-bag-0", "sky-bag-1", "sky-bag-2"][k], name: "sandbag", area, pose: Iso::new(p + Vec3::Y * 0.02, q), half: v3(0.30, 0.115, 0.185), mass: 26.0, mesh: w.meshes.len() - 1, sound: Mat::Cloth });
    }
}

/// Where the stars are in one breadth of the night: across, along, and how big.
/// Across is from the middle of the loft.
fn tins(side: usize, k: usize) -> Vec<Vec3> {
    let s = if side == 0 { -1.0f32 } else { 1.0 };
    let wide = (X1 - MID - WALK) / 7.0;
    let mut r = Rng::new(760 + (side * 7 + k) as u64);
    let mut out: Vec<Vec3> = vec![];
    let hen: &[Vec2] = if side == 1 { &HEN } else { &[] };
    let (lo, hi) = (wide * k as f32, wide * (k as f32 + 1.0));
    let mine = |x: f32| x > lo + 0.08 && x < hi - 0.12;
    for h in hen {
        if mine(h.x) {
            out.push(v3(s * h.x, h.y, 0.034));
        }
    }
    let mut left = 26;
    while left > 0 {
        left -= 1;
        let (x, z) = (r.range(lo + 0.12, hi - 0.16), r.range(FAR + 0.8, EDGE - 0.7));
        let size = 0.011 + 0.018 * r.f().powi(3);
        let near_hen = hen.iter().any(|h| (h.x - x).abs() < 0.9 && (h.y - z).abs() < 0.9);
        if !near_hen && out.iter().all(|q| (q.x.abs() - x).hypot(q.y - z) > 0.5) {
            out.push(v3(s * x, z, size));
        }
    }
    out
}

/// The hen: beak, head, back, tail, and what she is sitting on. The last of
/// them wants a new tin.
const HEN: [Vec2; 9] = [
    Vec2::new(2.55, -7.4), Vec2::new(3.35, -8.2), Vec2::new(4.1, -7.1), Vec2::new(5.45, -6.6), Vec2::new(6.75, -7.6), Vec2::new(7.75, -8.6), Vec2::new(6.5, -5.4), Vec2::new(4.7, -5.0), Vec2::new(5.5, -5.9),
];

fn stars(w: &mut World, b: &mut AreaBuilder, area: usize) {
    const IDS: [&str; 6] = ["stars-0", "stars-1", "stars-2", "stars-3", "stars-4", "stars-5"];
    let mut waves: Vec<Geo> = (0..6).map(|_| Geo::default()).collect();
    let mut r = Rng::new(765);
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        for k in 0..7 {
            for q in tins(i, k) {
                if (q.x - HEN[8].x).abs() < 0.01 && (q.y - HEN[8].y).abs() < 0.01 {
                    continue;
                }
                let far = ((EDGE - q.y) / (EDGE - FAR) * 6.0) as usize;
                let g = &mut waves[far.min(5)];
                // Not all the one colour, if you look.
                let hue = [[1.0, 0.86, 0.62], [0.80, 0.88, 1.0], [1.0, 0.97, 0.90], [1.0, 0.74, 0.52]][r.int(4)];
                let e = 5.0 + 90.0 * q.z;
                g.mat(Mat::Glow, hue.map(|c| c * e));
                let y = LINEN + 0.030 + 0.011 * (6 - k) as f32;
                let at = v3(MID + s * WALK + q.x, y + 0.0145, q.y);
                g.at(at, |g| g.lathe(&[v2(q.z * 1.5, 0.0), v2(q.z * 0.9, 0.006), v2(0.0, 0.008)], 10));
                // The lid, standing open behind it.
                g.mat(Mat::Iron, [0.50, 0.49, 0.46]);
                let rr = q.z * 1.7 + 0.022;
                g.place(at + v3(0.0, 0.0, -rr), Quat::from_rotation_x(FRAC_PI_2 - 0.35), |g| g.at(v3(0.0, 0.0, -rr), |g| g.lathe(&[v2(0.0, -0.002), v2(rr, -0.002), v2(rr, 0.003), v2(0.0, 0.003)], 12)));
            }
        }
    }
    for (k, g) in waves.into_iter().enumerate() {
        let me = part(w, IDS[k], area, Iso::ID, g.mesh, Motion::Here, Drive::Flag(["star-wave-0", "star-wave-1", "star-wave-2", "star-wave-3", "star-wave-4", "star-wave-5"][k]), 1.0, Noise::None);
        w.parts[me].solid = false;
        w.rules.push(Rule { flag: ["star-wave-0", "star-wave-1", "star-wave-2", "star-wave-3", "star-wave-4", "star-wave-5"][k], when: vec![When::Since("stars-out", 0.35 + 0.42 * k as f32)], text: "", keeps: true });
        for s in [-1.0f32, 1.0] {
            let z = mix(EDGE, FAR, (k as f32 + 0.5) / 6.0);
            b.a.beacons.push(Beacon { flag: ["star-wave-0", "star-wave-1", "star-wave-2", "star-wave-3", "star-wave-4", "star-wave-5"][k], pos: v3(MID + s * 8.0, SKY + 1.6, z), size: 0.0, color: v3(0.80, 0.84, 1.0) * 0.16, reach: 11.0 });
        }
    }
    w.rules.push(Rule { flag: "stars-said", when: vec![When::Since("stars-out", 1.0)], text: "You give the rail its note back, and a few hundred tin lids open, nearest first, all the way to the end. All but the hen's.", keeps: true });
}

/// The sun, on her carriage, on a slope, with a wedge under her.
fn sun(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let way = SETS.normalize();
    // The top of the rails, under the wheels.
    let under = SUN - Vec3::Y * 2.86;
    b.solid("her rails", Support::Shell, |g| {
        for z in [-0.72f32, 0.72] {
            let (a, c) = (under - way * 2.0 + Vec3::Z * z, under + way * 12.6 + Vec3::Z * z);
            g.mat(Mat::Iron, [0.40, 0.33, 0.27]);
            g.sweep(&[v2(-0.045, -0.12), v2(0.045, -0.12), v2(0.045, 0.0), v2(-0.045, 0.0)], &[a, c], Vec3::Y, false, true);
            g.mat(Mat::Wood, shade(TIMBER, 0.9));
            g.sweep(&[v2(-0.13, -0.42), v2(0.13, -0.42), v2(0.13, -0.115), v2(-0.13, -0.115)], &[a, c], Vec3::Y, false, true);
        }
        g.mat(Mat::Wood, shade(TIMBER, 0.85));
        for k in 0..8 {
            let p = under + way * (-1.7 + 2.25 * k as f32) - Vec3::Y * 0.30;
            for z in [-0.72f32, 0.72] {
                if p.y > PIT + 0.6 {
                    g.bar(v3(p.x, PIT - 0.05, SUN.z + z * 2.2), v3(p.x, p.y, SUN.z + z), 0.13, 0.11, 8);
                }
            }
            g.boxy(v3(p.x - 0.09, p.y - 0.14, SUN.z - 1.0), v3(p.x + 0.09, p.y + 0.06, SUN.z + 1.0));
            if k < 7 && p.y - 4.0 > PIT {
                g.bar(v3(p.x, p.y - 3.6, SUN.z - 1.25), v3(p.x, p.y - 0.5, SUN.z + 0.95), 0.06, 0.06, 6);
                g.bar(v3(p.x, p.y - 3.6, SUN.z + 1.25), v3(p.x, p.y - 0.5, SUN.z - 0.95), 0.06, 0.06, 6);
            }
        }
        // Something level, for a wedge to sit on.
        g.mat(Mat::Wood, shade(PLANK, 0.9));
        g.bevel(CHOCK - v3(0.34, 0.24, 0.20), CHOCK + v3(0.34, -0.115, 0.20), 0.01);
        g.bar(CHOCK - v3(0.0, 0.20, 0.0), CHOCK - v3(0.0, 1.35, 0.42), 0.05, 0.05, 6);
    });

    let mut g = Geo::default();
    let out = Quat::from_rotation_y(-0.16);
    g.place(Vec3::ZERO, out, |g| {
        // A lens in rings, with everything burning behind it.
        g.with(Affine3A::from_rotation_x(FRAC_PI_2), |g| {
            let n = 9;
            for k in 0..n {
                let (a, c) = (LENS * k as f32 / n as f32, LENS * (k + 1) as f32 / n as f32);
                let t = k as f32 / n as f32;
                let e = mix(3.4, 1.5, t);
                g.mat(Mat::Glow, [e, e * mix(0.54, 0.36, t), e * mix(0.15, 0.05, t)]);
                g.lathe(&[v2(c - 0.012, 0.10 - 0.16 * t * t), v2(a.max(0.0001), 0.16 - 0.16 * t * t)], 56);
            }
            g.mat(Mat::Gilt, shade(BRASS, 0.8));
            for k in 1..n {
                let a = LENS * k as f32 / n as f32;
                let t = k as f32 / n as f32;
                g.at(Vec3::Y * (0.115 - 0.16 * t * t), |g| g.lathe(&[v2(a + 0.012, -0.02), v2(a + 0.010, 0.025), v2(a - 0.018, 0.025), v2(a - 0.020, -0.02)], 56));
            }
            g.lathe(&[v2(LENS + 0.02, -0.75), v2(LENS + 0.16, -0.72), v2(LENS + 0.18, -0.10), v2(LENS + 0.24, -0.06), v2(LENS + 0.24, 0.06), v2(LENS + 0.12, 0.12), v2(LENS - 0.02, 0.02)], 64);
            g.mat(Mat::Bronze, [0.42, 0.30, 0.19]);
            g.lathe(&[v2(0.0, -1.75), v2(0.55, -1.70), v2(1.15, -1.42), v2(LENS - 0.10, -1.02), v2(LENS + 0.05, -0.72)], 48);
        });
        // Rays, cut out of sheet, as in any picture of her.
        for k in 0..24 {
            let a = TAU * k as f32 / 24.0;
            let long = if k % 2 == 0 { 0.62 } else { 0.38 };
            g.mat(Mat::Gilt, shade(BRASS, if k % 2 == 0 { 0.95 } else { 0.75 }));
            g.place(v3(a.cos(), a.sin(), 0.0) * (LENS + 0.20) - Vec3::Z * 0.30, Quat::from_rotation_z(a - FRAC_PI_2), |g| {
                let c = v3(0.0, long * 0.3, 0.03);
                let p = [v3(-0.13, 0.0, 0.0), v3(0.13, 0.0, 0.0), v3(0.0, long, 0.0)];
                for (i, j) in [(0usize, 1usize), (1, 2), (2, 0)] {
                    g.tri(c, p[i], p[j]);
                    g.tri(c - Vec3::Z * 0.06, p[j], p[i]);
                }
            });
        }
        g.mat(Mat::Iron, IRON);
        g.at(v3(0.0, LENS + 0.1, -0.85), |g| g.lathe(&[v2(0.20, -0.30), v2(0.20, 0.55), v2(0.30, 0.60), v2(0.05, 0.85), v2(0.0, 0.85)], 16));
    });
    // Her carriage, whose floor is level though the rails are not.
    let tilt = Quat::from_rotation_z(way.y.atan2(way.x));
    g.mat(Mat::Wood, [0.34, 0.13, 0.09]);
    g.bevel(v3(-1.55, -2.18, -0.92), v3(1.55, -1.98, 0.92), 0.02);
    for (x, z) in [(-1.3f32, -0.75f32), (1.3, -0.75), (-1.3, 0.75), (1.3, 0.75)] {
        g.bar(v3(x, -2.0, z), v3(x * 0.80, -0.55, -0.35 + z * 0.25), 0.055, 0.045, 8);
    }
    g.mat(Mat::Iron, IRON);
    g.place(Vec3::Y * -2.86, tilt, |g| {
        for x in [-1.25f32, 1.25] {
            for z in [-0.72f32, 0.72] {
                g.place(v3(x, 0.30, z), Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.055), v2(0.30, -0.055), v2(0.30, 0.055), v2(0.20, 0.03), v2(0.07, 0.06), v2(0.0, 0.06)], 22));
            }
            g.bar(v3(x, 0.30, -0.80), v3(x, 0.30, 0.80), 0.035, 0.035, 8);
        }
    });
    for (x, z) in [(-1.0f32, -0.72f32), (1.0, -0.72), (-1.0, 0.72), (1.0, 0.72)] {
        let axle = Vec3::Y * -2.86 + tilt * v3(x * 1.25, 0.30, z);
        g.bar(axle, v3(axle.x, -2.1, z), 0.05, 0.05, 6);
    }
    w.meshes.push(g.mesh);
    w.bright.push(w.meshes.len() - 1);
    let mesh = w.meshes.len() - 1;
    w.parts.push(Part { on: None, id: "sun", area, pose: Iso::new(SUN, Quat::IDENTITY), mesh, hull: None, solid: false, motion: Motion::Climb { by: SETS, soft: 0.2 }, by: Drive::Flag("evening"), speed: 1.0 / RIDE, noise: Noise::Iron, plumb: false, flies: false });

    let mut g = Geo::default();
    let (l, h, d) = (0.26, 0.115, 0.13);
    g.mat(Mat::Wood, [0.50, 0.38, 0.22]);
    let p = [v2(-l, -h), v2(l, -h), v2(l, -h + 0.05), v2(-l, h)];
    g.quad(p[0].extend(d), p[1].extend(d), p[2].extend(d), p[3].extend(d));
    g.quad(p[1].extend(-d), p[0].extend(-d), p[3].extend(-d), p[2].extend(-d));
    for (i, j) in [(0usize, 1usize), (1, 2), (2, 3), (3, 0)] {
        g.quad(p[i].extend(-d), p[j].extend(-d), p[j].extend(d), p[i].extend(d));
    }
    w.meshes.push(g.mesh);
    w.bodies.push(BodyDef { id: "chock", name: "wedge", area, pose: Iso::new(CHOCK, Quat::IDENTITY), half: v3(l, h, d), mass: 5.0, mesh: w.meshes.len() - 1, sound: Mat::Wood });
    w.penned.push(Penned { body: w.bodies.len() - 1, until: "stars-out", text: "It is a wedge, and it is stamped C.V., and it does not so much as creak. Not while there is nothing up here to put in her place." });
    w.rules.push(Rule { flag: "chock-out", when: vec![When::Away("chock", 0.5)], text: "She leans on the rope, and stops. A long way behind you something comes down in a rush, and hangs there, creaking.", keeps: true });

    // The basket, which is what she hangs against.
    let up = v3(HATCH.x, OVER + FLOOR, HATCH.z);
    let empty = Mesh::default();
    let hoist = part(w, "hoist", area, Iso::new(up, Quat::IDENTITY), empty, Motion::Climb { by: Vec3::NEG_Y * (OVER - DECK), soft: 0.12 }, Drive::Flag("chock-out"), 1.0 / 3.6, Noise::Wood);
    w.parts[hoist].solid = false;
    // Its floor is a hand above the deck, and the deck does not count.
    let c = v3(HATCH.x, DECK + 0.20, HATCH.z);
    w.plates.push(Plate { id: "in-basket", area, lo: c - v3(0.90, 0.05, 0.90), hi: c + v3(0.90, 2.0, 0.90), need: 70.0, flag: "in-basket" });
    w.rules.push(Rule { flag: "evening", when: vec![When::Flag("in-basket"), When::At("hoist", 1.0)], text: "You are all there is on the other end of the rope. She goes down, and so do you.", keeps: true });
    w.rules.push(Rule { flag: "night", when: vec![When::Since("evening", 17.0)], text: "", keeps: true });
    w.rules.push(Rule { flag: "landed", when: vec![When::At("basket-green", 1.0)], text: "It is the end of the day. It has taken its time.", keeps: true });
}

/// The basket, in both of the places it goes through, keeping step.
pub fn cars(w: &mut World, loft: usize, green: usize) {
    let first = w.meshes.len();
    w.meshes.extend([basket(), basket_hull(), gate(), gate_hull()]);
    let hoist = w.part("hoist");
    for (k, (area, on, y)) in [(loft, hoist, OVER + FLOOR), (green, None, DECK + FLOOR)].into_iter().enumerate() {
        let at = HATCH.with_y(y);
        let me = w.parts.len();
        w.parts.push(Part { on, id: ["basket-loft", "basket-green"][k], area, pose: Iso::new(at, Quat::IDENTITY), mesh: first, hull: Some(first + 1), solid: true, motion: Motion::Climb { by: Vec3::NEG_Y * DROP, soft: 0.12 }, by: Drive::Flag("evening"), speed: 1.0 / RIDE, noise: Noise::Wood, plumb: false, flies: false });
        // Its gate stands open wherever it stops.
        let hinge = at + v3(-0.50, 0.0, BASKET - 0.02);
        w.parts.push(Part { on: Some(me), id: ["basket-gate-loft", "basket-gate-green"][k], area, pose: Iso::new(hinge, Quat::IDENTITY), mesh: first + 2, hull: Some(first + 3), solid: true, motion: Motion::Turn { axis: Vec3::Y, angle: -1.9 }, by: Drive::Any(&["basket-open", "landed"]), speed: 0.9, noise: Noise::Wood, plumb: false, flies: false });
        w.wicks.push(WickDef { id: format!("basket-lantern-{k}"), area, pos: v3(0.72, 1.80, 0.72), body: None, part: Some(me), fuel: Fuel::Candle, lit: true, shadow: false, mesh: None });
        if k == 1 {
            // It would be seen from below, standing about on top of the sky.
            w.shy.push(me);
        }
    }
    w.rules.push(Rule { flag: "basket-open", when: vec![When::At("hoist", 1.0), When::Not("evening")], text: "", keeps: false });
}

const POSTS: [(f32, f32); 4] = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
const TALL: f32 = 1.02;

/// Wicker between posts, from `a` to `b` along the floor.
fn wicker(g: &mut Geo, a: Vec3, b: Vec3, tall: f32) {
    let d = b - a;
    let l = d.length();
    let n = (l / 0.115).round().max(2.0) as usize;
    let aside = v3(-d.z, 0.0, d.x) / l;
    g.mat(Mat::Leather, [0.44, 0.32, 0.18]);
    for k in 0..=n {
        let p = a + d * k as f32 / n as f32;
        g.bar(p, p + Vec3::Y * tall, 0.0095, 0.0095, 5);
    }
    let rows = (tall / 0.062) as usize;
    for r in 0..rows {
        let tone = 0.82 + 0.10 * ((r * 7 + 3) % 5) as f32;
        g.mat(Mat::Leather, shade([0.60, 0.44, 0.25], tone));
        let y = 0.03 + (tall - 0.05) * r as f32 / rows as f32;
        let way: Vec<Vec3> = (0..=n).map(|k| a + d * k as f32 / n as f32 + Vec3::Y * y + aside * 0.012 * if (k + r) % 2 == 0 { 1.0 } else { -1.0 }).collect();
        g.sweep(&[v2(-0.007, -0.030), v2(0.007, -0.030), v2(0.007, 0.030), v2(-0.007, 0.030)], &way, Vec3::Y, false, true);
    }
    g.mat(Mat::Leather, [0.36, 0.25, 0.14]);
    g.bar(a + Vec3::Y * tall, b + Vec3::Y * tall, 0.032, 0.032, 9);
}

fn basket() -> Mesh {
    let mut g = Geo::default();
    let h = BASKET;
    g.mat(Mat::Wood, shade(PLANK, 0.8));
    for k in 0..9 {
        let (a, c) = (mix(-h, h, k as f32 / 9.0), mix(-h, h, (k + 1) as f32 / 9.0));
        g.mat(Mat::Wood, shade(PLANK, 0.84 + 0.05 * (k * 5 % 4) as f32));
        g.boxy(v3(a + 0.002, -0.035, -h), v3(c - 0.002, 0.0, h));
    }
    g.mat(Mat::Wood, shade(PLANK, 0.6));
    for z in [-0.8f32, 0.0, 0.8] {
        g.boxy(v3(-h, -FLOOR, z - 0.06), v3(h, -0.034, z + 0.06));
    }
    let e = h - 0.03;
    wicker(&mut g, v3(-e, 0.0, -e), v3(e, 0.0, -e), TALL);
    wicker(&mut g, v3(e, 0.0, e), v3(e, 0.0, -e), TALL);
    wicker(&mut g, v3(-e, 0.0, -e), v3(-e, 0.0, e), TALL);
    wicker(&mut g, v3(-e, 0.0, e), v3(-0.52, 0.0, e), TALL);
    wicker(&mut g, v3(0.52, 0.0, e), v3(e, 0.0, e), TALL);
    g.mat(Mat::Wood, shade(TIMBER, 1.2));
    for (x, z) in POSTS {
        g.bevel(v3(x * e - 0.035, -0.03, z * e - 0.035), v3(x * e + 0.035, 2.20, z * e + 0.035), 0.008);
    }
    for (a, c) in [(-0.52f32, e), (0.52, e)] {
        g.bevel(v3(a - 0.028, -0.03, c - 0.028), v3(a + 0.028, TALL + 0.05, c + 0.028), 0.006);
    }
    for s in [-1.0f32, 1.0] {
        g.bevel(v3(-e, 2.14, s * e - 0.03), v3(e, 2.21, s * e + 0.03), 0.008);
        g.bevel(v3(s * e - 0.03, 2.14, -e), v3(s * e + 0.03, 2.21, e), 0.008);
    }
    let ring = Vec3::Y * 3.25;
    g.mat(Mat::Leather, HEMP);
    for (x, z) in POSTS {
        g.bar(v3(x * e, 2.18, z * e), ring, 0.014, 0.014, 6);
    }
    g.bar(ring, Vec3::Y * 44.0, 0.018, 0.018, 7);
    g.mat(Mat::Iron, IRON);
    g.at(ring, |g| g.lathe(&[v2(0.0, -0.09), v2(0.05, -0.07), v2(0.075, 0.0), v2(0.05, 0.07), v2(0.03, 0.14), v2(0.0, 0.15)], 14));
    // A lantern in one corner.
    g.at(v3(0.72, 1.80, 0.72), |g| {
        g.mat(Mat::Iron, IRON);
        g.bar(v3(0.0, 0.20, 0.0), v3(0.30, 0.38, 0.30), 0.007, 0.007, 5);
        g.lathe(&[v2(0.0, -0.10), v2(0.075, -0.10), v2(0.080, -0.075), v2(0.0, -0.070)], 12);
        g.lathe(&[v2(0.085, 0.13), v2(0.03, 0.19), v2(0.0, 0.21)], 12);
        for k in 0..4 {
            let a = TAU * (k as f32 + 0.5) / 4.0;
            g.bar(v3(a.cos() * 0.070, -0.08, a.sin() * 0.070), v3(a.cos() * 0.070, 0.14, a.sin() * 0.070), 0.005, 0.005, 5);
        }
        g.mat(Mat::Wax, [0.92, 0.86, 0.72]);
        g.cylinder(v3(0.0, -0.072, 0.0), 0.020, 0.058, 10);
    });
    g.mesh
}

/// The same to bump into, with nothing over the side to fall out of.
fn basket_hull() -> Mesh {
    let mut g = Geo::new(Mat::Wood);
    let h = BASKET;
    g.boxy(v3(-h, -FLOOR, -h), v3(h, 0.0, h));
    let t = 0.06;
    let top = 2.3;
    g.boxy(v3(-h, 0.0, -h), v3(h, top, -h + t));
    g.boxy(v3(h - t, 0.0, -h), v3(h, top, h));
    g.boxy(v3(-h, 0.0, -h), v3(-h + t, top, h));
    g.boxy(v3(-h, 0.0, h - t), v3(-0.50, top, h));
    g.boxy(v3(0.50, 0.0, h - t), v3(h, top, h));
    g.mesh
}

fn gate() -> Mesh {
    let mut g = Geo::default();
    wicker(&mut g, v3(0.03, 0.04, 0.0), v3(0.97, 0.04, 0.0), TALL - 0.06);
    g.mat(Mat::Iron, IRON);
    g.bevel(v3(0.90, 0.70, -0.030), v3(1.01, 0.76, 0.030), 0.004);
    g.mesh
}

fn gate_hull() -> Mesh {
    let mut g = Geo::new(Mat::Wood);
    g.boxy(v3(0.02, 0.02, -0.03), v3(0.98, 2.3, 0.03));
    g.mesh
}

/// Every cord there is comes down to a pin on the back wall, with its name over it.
fn ropes(b: &mut AreaBuilder) {
    let z = BACK - 0.16;
    let names: [(&'static str, bool); 12] = [
        ("NIGHT, left\ntied", true), ("NIGHT, right\nwants weight", true), ("STARS\nsee rail", true), ("SUN\nsee NIGHT", true), ("MOON\ngoes by herself", true), ("WIND\nlight", true),
        ("WIND\nnot light", true), ("RAIN\nSundays", true), ("ROOKS", true), ("SNOW\nLENT", false), ("THUNDER\nask first", true), ("SWIFTS\nMay only", true),
    ];
    b.solid("pin rail", Support::Fixed, |g| {
        for (a, c) in [(-13.4f32, -2.2f32), (4.2, 15.4)] {
            g.mat(Mat::Wood, shade(TIMBER, 1.5));
            g.bevel(v3(a, DECK + 0.98, z - 0.10), v3(c, DECK + 1.08, z + 0.17), 0.012);
            for k in 0..=6 {
                let x = mix(a + 0.15, c - 0.15, k as f32 / 6.0);
                g.bevel(v3(x - 0.05, DECK - 0.01, z + 0.02), v3(x + 0.05, DECK + 1.0, z + 0.16), 0.01);
            }
        }
    });
    b.ghost("cords", Support::Fixed, |g| {
        let mut r = Rng::new(741);
        for (k, (_, whole)) in names.into_iter().enumerate() {
            let x = pin(k);
            g.mat(Mat::Wood, [0.50, 0.36, 0.20]);
            g.at(v3(x, DECK + 1.03, z - 0.02), |g| g.lathe(&[v2(0.0, -0.20), v2(0.014, -0.19), v2(0.017, 0.06), v2(0.026, 0.10), v2(0.022, 0.19), v2(0.0, 0.21)], 9));
            g.mat(Mat::Leather, shade(HEMP, r.range(0.75, 1.05)));
            // Made fast in a figure of eight, and the rest of it hung up in a coil.
            let eight: Vec<Vec3> = (0..=40).map(|i| { let a = TAU * 2.0 * i as f32 / 40.0; v3(x + 0.045 * a.sin(), DECK + 1.03 + 0.12 * (a * 0.5).cos(), z - 0.045 - 0.02 * a.cos()) }).collect();
            g.sweep(&ngon(5, ROPE, 0.0), &eight, Vec3::Z, false, true);
            if whole {
                let coil = r.range(0.17, 0.25);
                for i in 0..5 {
                    let (rr, t) = (coil + 0.008 * i as f32, i as f32 * 0.024);
                    let loop_: Vec<Vec3> = (0..=22).map(|j| { let a = TAU * j as f32 / 22.0; v3(x + rr * 0.62 * a.sin(), DECK + 0.90 - rr + rr * a.cos(), z - 0.075 - 0.018 * i as f32 + 0.03 * (a * 2.0 + t).sin()) }).collect();
                    g.sweep(&ngon(5, ROPE, 0.0), &loop_, Vec3::Z, true, false);
                }
                g.bar(v3(x, DECK + 1.15, z - 0.04), v3(x + 0.05, OVER + 0.06, z + 0.02), ROPE, ROPE, 5);
            } else {
                g.bar(v3(x, DECK + 1.15, z - 0.04), v3(x + 0.01, DECK + 1.62, z - 0.03), ROPE, ROPE, 5);
            }
        }
        // And over the canvas, all the ones that go to something.
        for k in 0..46 {
            let s = if k % 2 == 0 { 1.0f32 } else { -1.0 };
            let p = v3(MID + s * r.range(2.4, 13.5), 0.0, r.range(FAR + 1.0, -1.0));
            let y = SKY + if k % 5 == 0 { 3.4 + 2.5 * r.f() } else { 5.5 + 5.0 * r.f() };
            let top = roof(p.x) - 0.008;
            if y > top - 0.6 || (p.x - TRAY.x).abs() < 1.4 && (p.z - TRAY.z).abs() < 1.4 || (p.x - CORD.x).abs() < 1.2 && (p.z - CORD.z).abs() < 1.2 {
                continue;
            }
            g.mat(Mat::Leather, shade(HEMP, r.range(0.5, 0.9)));
            g.bar(p.with_y(y), p.with_y(top), ROPE, ROPE, 4);
            if k % 5 == 0 {
                g.place(p.with_y(y - 0.24), Quat::from_rotation_y(r.f() * TAU) * Quat::from_rotation_z(FRAC_PI_2), |g| g.at(v3(0.0, -0.075, 0.0), |g| sack(g, shade([0.46, 0.40, 0.29], r.range(0.7, 1.0)), k as f32)));
            } else {
                g.mat(Mat::Iron, IRON);
                g.at(p.with_y(y), |g| g.lathe(&[v2(0.0, -0.09), v2(0.035, -0.06), v2(0.03, 0.02), v2(0.0, 0.05)], 8));
            }
        }
        // His own lines along to her, which are what the basket hangs by.
        g.mat(Mat::Leather, HEMP);
        g.bar(v3(HATCH.x + 0.12, RIDGE - 0.65, HATCH.z), v3(HATCH.x + 0.12, RIDGE - 0.65, SUN.z), 0.018, 0.018, 6);
    });
    b.solid("the great pulley", Support::Fixed, |g| {
        for z in [HATCH.z, SUN.z] {
            g.mat(Mat::Wood, [0.30, 0.18, 0.11]);
            g.place(v3(HATCH.x + 0.06, RIDGE - 0.80, z), Quat::from_rotation_z(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.05), v2(0.24, -0.05), v2(0.20, 0.0), v2(0.24, 0.05), v2(0.0, 0.05)], 22));
            g.mat(Mat::Iron, IRON);
            g.bar(v3(HATCH.x - 0.06, RIDGE - 0.80, z), v3(HATCH.x - 0.06, RIDGE - 0.04, z), 0.02, 0.02, 6);
            g.bar(v3(HATCH.x + 0.18, RIDGE - 0.80, z), v3(HATCH.x + 0.18, RIDGE - 0.10, z), 0.02, 0.02, 6);
        }
    });
    for (k, (text, _)) in names.into_iter().enumerate() {
        board(b, &format!("pin {k}"), Iso::new(v3(pin(k), DECK + 1.72, BACK - 0.03), Quat::from_rotation_y(PI)), (0.76, 0.27), 0.082, text, [0.80, 0.74, 0.58], [0.16, 0.10, 0.07]);
    }
}

fn pin(k: usize) -> f32 {
    if k < 6 { -12.6 + 1.9 * k as f32 } else { 5.2 + 1.9 * (k - 6) as f32 }
}

/// What he kept up here besides.
fn things(w: &mut World, b: &mut AreaBuilder, area: usize) {
    // A shelf too high for anybody.
    b.solid("high shelf", Support::Fixed, |g| {
        let p = BAGS[2] - Vec3::Y * 0.135;
        g.mat(Mat::Wood, shade(PLANK, 0.8));
        g.bevel(v3(X1 - 0.86, p.y - 0.05, p.z - 1.3), v3(X1 + 0.01, p.y + 0.012, p.z + 1.3), 0.008);
        for z in [-1.0f32, 1.0] {
            g.bar(v3(X1 - 0.02, p.y - 0.62, p.z + z), v3(X1 - 0.72, p.y - 0.04, p.z + z), 0.03, 0.03, 6);
        }
        g.mat(Mat::Iron, [0.46, 0.45, 0.42]);
        for (k, z) in [0.62f32, 0.88, 1.12].into_iter().enumerate() {
            g.at(v3(X1 - 0.30, p.y + 0.01, p.z - z), |g| g.lathe(&[v2(0.0, 0.0), v2(0.09, 0.0), v2(0.09, 0.14 + 0.03 * k as f32), v2(0.0, 0.14 + 0.03 * k as f32)], 14));
        }
    });
    // A lectern, facing the back of the day.
    let desk = Iso::yaw(v3(-2.9, DECK, -0.35), 0.25);
    b.solid("lectern", Support::Rests, |g| g.place(desk.p, desk.q, |g| {
        g.mat(Mat::Wood, [0.34, 0.22, 0.13]);
        g.bevel(v3(-0.30, 0.0, -0.22), v3(0.30, 0.06, 0.22), 0.01);
        g.bevel(v3(-0.05, 0.05, -0.05), v3(0.05, 1.02, 0.05), 0.01);
        g.place(v3(0.0, 1.06, 0.0), Quat::from_rotation_x(0.45), |g| {
            g.bevel(v3(-0.36, -0.02, -0.26), v3(0.36, 0.015, 0.26), 0.006);
            g.bevel(v3(-0.36, 0.0, 0.24), v3(0.36, 0.05, 0.275), 0.004);
            g.at(Vec3::Y * 0.016, |g| props::open_book(g, 0.52, [0.24, 0.10, 0.12], 11));
        });
    }));
    b.interact(Interact::new("evenings-book", "Read the ledger", Verb::Read("evenings-book"), desk.point(v3(0.0, 1.12, 0.05)), 0.32, 2.4));
    // A chart of what is up there.
    let chart = Iso::new(v3(MID, DECK + 1.75, BACK - 0.03), Quat::from_rotation_y(PI));
    b.solid("chart", Support::Fixed, |g| g.place(chart.p, chart.q, |g| {
        g.mat(Mat::Wood, shade(TIMBER, 1.3));
        g.bevel(v3(-1.05, -0.78, -0.02), v3(1.05, 0.78, 0.020), 0.01);
        g.mat(Mat::Paper, [0.115, 0.135, 0.230]);
        g.quad(v3(-0.98, -0.71, 0.0215), v3(0.98, -0.71, 0.0215), v3(0.98, 0.71, 0.0215), v3(-0.98, 0.71, 0.0215));
        let dot = |g: &mut Geo, p: Vec2, r: f32| {
            g.mat(Mat::Paper, [0.95, 0.90, 0.74]);
            g.place(p.extend(0.0225), Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(r, 0.0), v2(0.0, 0.0012)], 8));
        };
        let line = |g: &mut Geo, a: Vec2, c: Vec2| {
            g.mat(Mat::Paper, [0.50, 0.52, 0.58]);
            let n = (c - a).normalize().perp() * 0.0025;
            g.quad((a - n).extend(0.0220), (c - n).extend(0.0220), (c + n).extend(0.0220), (a + n).extend(0.0220));
        };
        let mut r = Rng::new(781);
        for _ in 0..90 {
            dot(g, v2(r.range(-0.94, 0.94), r.range(-0.56, 0.66)), r.range(0.003, 0.006));
        }
        // The hen, two ladles, and Mrs Pell's bicycle.
        let hen: Vec<Vec2> = HEN.iter().map(|h| v2(0.30 + (h.x - 5.2) * 0.082, 0.28 - (h.y + 6.7) * 0.082)).collect();
        for (i, j) in [(0usize, 1usize), (1, 2), (2, 3), (3, 4), (4, 5), (4, 6), (6, 7), (7, 2)] {
            line(g, hen[i], hen[j]);
        }
        for (o, s) in [(v2(-0.70, 0.36), 1.0f32), (v2(-0.42, -0.22), -0.8)] {
            let p: Vec<Vec2> = [v2(0.0, 0.0), v2(0.12, 0.03), v2(0.22, 0.0), v2(0.31, -0.06), v2(0.30, -0.16), v2(0.44, -0.17), v2(0.46, -0.07)].iter().map(|q| o + *q * s.abs() * v2(s.signum(), 1.0)).collect();
            for k in p.windows(2) {
                line(g, k[0], k[1]);
            }
            line(g, p[6], p[3]);
            p.iter().for_each(|q| dot(g, *q, 0.011));
        }
        let (a, c) = (v2(0.42, -0.30), v2(0.76, -0.30));
        for o in [a, c] {
            for k in 0..12 {
                let q = |k: usize| o + Vec2::from_angle(TAU * k as f32 / 12.0) * 0.115;
                line(g, q(k), q(k + 1));
            }
        }
        for (p, q) in [(a, a + v2(0.11, 0.17)), (a + v2(0.11, 0.17), a + v2(0.27, 0.17)), (a + v2(0.27, 0.17), c), (a, a + v2(0.15, 0.0)), (a + v2(0.15, 0.0), a + v2(0.27, 0.17)), (a + v2(0.15, 0.0), a + v2(0.09, 0.22)), (a + v2(0.27, 0.17), a + v2(0.26, 0.25)), (a + v2(0.26, 0.25), a + v2(0.32, 0.26))] {
            line(g, p, q);
            dot(g, p, 0.010);
            dot(g, q, 0.010);
        }
        for (i, h) in hen.iter().enumerate() {
            if i < 8 {
                dot(g, *h, 0.012);
            } else {
                line(g, *h - 0.016, *h + 0.016);
                line(g, *h + v2(-0.016, 0.016), *h + v2(0.016, -0.016));
            }
        }
    }));
    for (text, x, y, wide) in [("THE LADLE", -0.46, 0.46, 0.40), ("THE OTHER LADLE", -0.60, -0.12, 0.5), ("THE HEN\nwants a new tin", 0.30, 0.56, 0.5), ("MRS PELL", 0.59, -0.47, 0.4), ("What is up there, and in what order. J.T.", 0.0, -0.64, 1.7)] {
        b.a.signs.push(Sign { text, pose: Iso::new(chart.point(v3(x, y, 0.0232)), chart.q), w: wide, h: 0.13, size: 0.050, ink: [0.88, 0.84, 0.70], ..Default::default() });
    }
    // The moon, behind a curtain, being let alone.
    let moon = v3(-11.6, DECK + 1.45, 6.4);
    let face = Quat::from_rotation_y(FRAC_PI_2 - 0.55);
    b.solid("the moon", Support::Rests, |g| {
        g.mat(Mat::Wood, shade(TIMBER, 1.2));
        g.at(moon.with_y(DECK), |g| g.lathe(&[v2(0.0, 0.0), v2(0.42, 0.0), v2(0.42, 0.05), v2(0.10, 0.09), v2(0.055, 0.16), v2(0.055, 0.50), v2(0.0, 0.50)], 18));
        g.place(moon, face, |g| g.with(Affine3A::from_rotation_x(FRAC_PI_2), |g| {
            g.mat(Mat::Paper, [0.95, 0.91, 0.78]);
            g.lathe(&[v2(0.0, -0.16), v2(0.55, -0.14), v2(0.86, -0.05), v2(0.90, 0.0), v2(0.86, 0.06), v2(0.55, 0.13), v2(0.0, 0.15)], 48);
            g.mat(Mat::Gilt, shade(BRASS, 0.7));
            g.lathe(&[v2(0.885, -0.03), v2(0.935, -0.03), v2(0.935, 0.03), v2(0.885, 0.03)], 48);
        }));
        // Somebody has drawn a hare on it, at a mortar.
        g.place(moon, face, |g| {
            g.mat(Mat::Paper, [0.66, 0.63, 0.56]);
            let blot = |g: &mut Geo, c: Vec2, e: Vec2, a: f32| {
                let n = 20;
                let q = |k: usize| { let p = Vec2::from_angle(a).rotate(Vec2::from_angle(TAU * k as f32 / n as f32) * e) + c; p.extend(0.156 - 0.060 * p.length_squared()) };
                for k in 0..n {
                    g.tri(c.extend(0.158 - 0.060 * c.length_squared()), q(k), q(k + 1));
                }
            };
            blot(g, v2(-0.16, -0.12), v2(0.20, 0.27), 0.25);
            blot(g, v2(-0.03, 0.18), v2(0.13, 0.11), 0.1);
            blot(g, v2(-0.10, 0.40), v2(0.045, 0.17), 0.20);
            blot(g, v2(0.02, 0.41), v2(0.042, 0.16), -0.15);
            blot(g, v2(0.08, 0.00), v2(0.14, 0.040), 0.25);
            blot(g, v2(-0.10, -0.38), v2(0.21, 0.07), 0.0);
            blot(g, v2(0.24, 0.02), v2(0.030, 0.23), -0.06);
            blot(g, v2(0.27, -0.33), v2(0.15, 0.13), 0.0);
        });
    });
    let rod = moon + Vec3::Y * 1.02 + face * v3(0.0, 0.0, 0.42);
    b.solid("moon's rod", Support::Fixed, |g| {
        g.mat(Mat::Iron, IRON);
        g.bar(rod - face * Vec3::X * 1.25, rod + face * Vec3::X * 1.25, 0.014, 0.014, 8);
        for s in [-1.0f32, 1.0] {
            let p = rod + face * Vec3::X * 1.22 * s;
            g.bar(p, p.with_y(OVER), 0.010, 0.010, 6);
        }
    });
    let mut g = Geo::default();
    // Hung from its middle, pleated; drawn aside, it bunches up.
    let n = 40;
    let half = 1.12;
    for i in 0..n {
        let x = |i: usize| mix(-half, half, i as f32 / n as f32);
        let z = |i: usize| 0.035 * (x(i) * 13.0).sin();
        g.mat(Mat::Cloth, shade([0.62, 0.58, 0.48], 0.92 + 0.10 * (i as f32 * 1.3).sin()));
        let (a, c) = (v3(x(i), -2.35, z(i) * 1.5), v3(x(i + 1), -2.35, z(i + 1) * 1.5));
        let (d, e) = (v3(x(i + 1), -0.01, z(i + 1)), v3(x(i), -0.01, z(i)));
        g.quad(a, c, d, e);
        g.quad(c, a, e, d);
    }
    g.mat(Mat::Iron, IRON);
    for i in 0..9 {
        g.place(v3(mix(-half + 0.04, half - 0.04, i as f32 / 8.0), 0.0, 0.0), Quat::from_rotation_z(FRAC_PI_2), |g| g.lathe(&[v2(0.020, -0.004), v2(0.026, -0.004), v2(0.026, 0.004), v2(0.020, 0.004)], 12));
    }
    let me = part(w, "moon-curtain", area, Iso::new(rod, face), g.mesh, Motion::Slide(Vec3::ZERO), Drive::Flag("moon-seen"), 0.7, Noise::None);
    w.parts[me].motion = Motion::Slide(face * Vec3::X * 2.05);
    w.parts[me].solid = false;
    b.interact(Interact::new("moon-curtain", "Draw the curtain", Verb::Set("moon-seen"), rod + v3(0.0, -1.0, 0.0), 0.8, 2.8).until("moon-seen"));
    b.interact(Interact::new("moon", "Look at the moon", Verb::Listen(&["The moon, on a stand. Somebody has drawn a hare on it, standing at a bowl, pounding something. It looks as though it has been told to have it ready by a certain time.", "There is a label. GOES BY HERSELF. PLEASE DO NOT HELP."]), moon + face * v3(0.0, 0.0, 0.17), 0.8, 3.0).after("moon-seen"));
    // A sheet of tin, hung up by two corners.
    let tin = v3(13.4, DECK + 1.9, 9.3);
    b.solid("thunder", Support::Hangs, |g| {
        g.mat(Mat::Iron, [0.42, 0.42, 0.41]);
        let n = 10;
        let q = |i: usize| v3(tin.x - 0.7 + 1.4 * i as f32 / n as f32, tin.y, tin.z + 0.035 * (i as f32 * 0.9).sin());
        for i in 0..n {
            let (a, c) = (q(i), q(i + 1));
            g.quad(a.with_y(tin.y - 1.05), a, c, c.with_y(tin.y - 1.05));
            g.quad(c.with_y(tin.y - 1.05), c, a, a.with_y(tin.y - 1.05));
        }
        g.mat(Mat::Leather, HEMP);
        for x in [-0.62f32, 0.62] {
            g.bar(v3(tin.x + x, tin.y - 0.02, tin.z), v3(tin.x + x, OVER + 0.02, tin.z), ROPE, ROPE, 5);
        }
    });
    b.interact(Interact::new("thunder", "Lean on the tin", Verb::Listen(&["It gives a long roll, going away to the west. On the Green, for all you know, somebody has looked up, and gone to see about the washing."]), tin - Vec3::Y * 0.5, 0.6, 2.4));
    // Tins, a glue pot, and a chair the Lampman sat in on Sundays.
    b.solid("bench", Support::Rests, |g| {
        g.place(v3(10.6, DECK, 9.9), Quat::IDENTITY, |g| {
            props::table(g, 1.8, 0.66, 0.80);
            g.mat(Mat::Iron, [0.50, 0.49, 0.46]);
            for k in 0..7 {
                let p = v3(-0.74 + 0.17 * k as f32, 0.80, 0.10 * ((k * 3) % 4) as f32 - 0.15);
                g.at(p, |g| g.lathe(&[v2(0.0, 0.0), v2(0.055, 0.0), v2(0.055, 0.035), v2(0.045, 0.040), v2(0.0, 0.032)], 14));
            }
            g.mat(Mat::Gilt, shade(BRASS, 0.7));
            g.at(v3(0.62, 0.80, 0.0), |g| g.lathe(&[v2(0.0, 0.0), v2(0.07, 0.0), v2(0.085, 0.10), v2(0.07, 0.15), v2(0.062, 0.15), v2(0.070, 0.05), v2(0.0, 0.05)], 16));
        });
        g.place(v3(9.4, DECK, 9.1), Quat::from_rotation_y(2.6), crate::places::ascent::chair);
    });
    // And a card, at the end of the walk, where nobody can say he did not see it.
    let at = Iso::new(v3(MID - 0.52, DECK + 0.80, TIP + 0.155), Quat::IDENTITY);
    board(b, "his card", at, (0.62, 0.36), 0.062, "TO THE LAMPMAN\nThe wedge is mine.\nSo is what it is under.\nC.V.", [0.86, 0.83, 0.74], [0.16, 0.08, 0.10]);
}
