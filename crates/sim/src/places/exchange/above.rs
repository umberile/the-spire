//! The top of the bell tower, which is the only thing in the city that is
//! above the sea; and the way on.
//!
//! The deck is y = 0, and the wood is towards +z, where the sun is.

use super::hall::UPDOOR;
use super::town::*;
use crate::geo::*;
use crate::level::*;
use crate::places::figures::ball;
use crate::places::gothic::{shade, Tint};
use crate::places::props::{self, BRASS};
use crate::rng::{mix, noise3, smooth, Rng};
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

pub const WATER: f32 = -2.5;
const HALF: f32 = 3.1;
/// The stairwell: along x, its foot at the right.
const WX: (f32, f32) = (-2.45, 2.35);
const WZ: (f32, f32) = (-2.60, -1.45);
const FOOT: f32 = -3.24;
const STONE: Tint = [0.66, 0.64, 0.56];

pub fn build() -> AreaBuilder {
    let mut b = AreaBuilder::new("above-the-exchange", "High Water");
    b.a.open_sky = true;
    b.a.env = Env {
        sun_dir: v3(-0.30, 0.27, 0.91).normalize(),
        sun: v3(1.0, 0.70, 0.40) * 4.6,
        sky: true,
        zenith: v3(0.16, 0.30, 0.52),
        horizon: v3(0.72, 0.58, 0.40),
        glow: v3(0.60, 0.34, 0.13),
        ground: v3(0.10, 0.12, 0.10),
        ambient_up: v3(0.20, 0.25, 0.32),
        ambient_down: v3(0.12, 0.11, 0.09),
        mist: v3(0.62, 0.48, 0.32),
        mist_density: 0.0016,
        mist_base: WATER,
        mist_height: 9.0,
        air: 330.0,
        air_pow: 1.5,
        exposure: 1.0,
        shadow_range: 40.0,
        shafts: 0.0,
        shaft_range: 40.0,
        wind: 0.5,
        water: 0.8,
        echo: 0.0,
        motes: 0.3,
        weather: 0.5,
        ..Default::default()
    };
    b.solid("tower top", Support::Shell, |g| {
        g.mat(Mat::Ashlar, STONE);
        let low = FOOT - 0.3;
        // Solid, but for the stair.
        g.boxy(v3(-HALF, low, WZ.1), v3(HALF, -0.02, HALF));
        g.boxy(v3(-HALF, low, -HALF), v3(HALF, -0.02, WZ.0));
        g.boxy(v3(-HALF, low, WZ.0), v3(WX.0, -0.02, WZ.1));
        g.boxy(v3(WX.0, low, WZ.0), v3(WX.1 + 0.1, FOOT, WZ.1));
        g.place(v3(WX.1 + 0.09, FOOT, (WZ.0 + WZ.1) * 0.5), Quat::from_rotation_y(-FRAC_PI_2), |g| {
            let half = (WZ.1 - WZ.0) * 0.5;
            g.front(-half, half, 0.0, -0.02 - FOOT, 0.18, &[UPDOOR]);
        });
        g.mat(Mat::Carved, shade(STONE, 1.05));
        // Flags on the deck.
        for (x0, x1, z0, z1) in [(-HALF, HALF, WZ.1, HALF), (-HALF, HALF, -HALF, WZ.0), (-HALF, WX.0, WZ.0, WZ.1), (WX.1 + 0.18, HALF, WZ.0, WZ.1)] {
            g.quad(v3(x0, 0.0, z1), v3(x1, 0.0, z1), v3(x1, 0.0, z0), v3(x0, 0.0, z0));
        }
        for (a, c) in [(v3(WX.0, -0.02, WZ.0), v3(WX.1 + 0.18, 0.0, WZ.0)), (v3(WX.1 + 0.18, -0.02, WZ.1), v3(WX.0, 0.0, WZ.1)), (v3(WX.0, -0.02, WZ.1), v3(WX.0, 0.0, WZ.0)), (v3(WX.1 + 0.18, -0.02, WZ.0), v3(WX.1 + 0.18, 0.0, WZ.1))] {
            // The edge of the flags, round the hole.
            g.quad(v3(a.x, a.y, a.z), v3(c.x, a.y, c.z), v3(c.x, c.y, c.z), v3(a.x, c.y, a.z));
        }
        // String course and parapet, open in front.
        let o = 0.28;
        for (x0, x1, z0, z1) in [(-HALF - o, HALF + o, HALF, HALF + o), (-HALF - o, HALF + o, -HALF - o, -HALF), (-HALF - o, -HALF, -HALF, HALF), (HALF, HALF + o, -HALF, HALF)] {
            g.boxy(v3(x0, -0.42, z0), v3(x1, 0.0, z1));
        }
        for k in 0..4 {
            let q = Quat::from_rotation_y(FRAC_PI_2 * k as f32);
            let gap = if k == 0 { 0.78 } else { 0.0 };
            for s in if gap > 0.0 { &[-1.0f32, 1.0][..] } else { &[1.0f32][..] } {
                let c = HALF + if k % 2 == 0 { 0.22 } else { -0.06 };
                let (a, c) = (if gap > 0.0 { s * gap } else { -c }, s * c);
                g.place(Vec3::ZERO, q, |g| {
                    g.bevel(v3(a.min(c), -0.01, HALF - 0.06), v3(a.max(c), 0.82, HALF + 0.22), 0.02);
                    let o = if k % 2 == 0 { 0.05 } else { -0.05 };
                    let (a, c) = if gap > 0.0 { (a, c + s * o) } else { (a - o, c + o) };
                    g.bevel(v3(a.min(c), 0.815, HALF - 0.11), v3(a.max(c), 0.95, HALF + 0.27), 0.025);
                });
            }
        }
        for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            g.at(v3(x * (HALF + 0.08), 0.95, z * (HALF + 0.08)), |g| {
                g.bevel(v3(-0.20, -0.01, -0.20), v3(0.20, 0.22, 0.20), 0.02);
                g.at(Vec3::Y * 0.22, |g| g.lathe(&[v2(0.13, 0.0), v2(0.12, 0.03), v2(0.07, 0.06), v2(0.075, 0.09), v2(0.13, 0.13), v2(0.175, 0.19), v2(0.195, 0.26), v2(0.185, 0.33), v2(0.145, 0.40), v2(0.095, 0.45), v2(0.055, 0.49), v2(0.030, 0.55), v2(0.0, 0.64)], 28));
            });
        }
    });
    b.solid("stair up", Support::Rests, |g| {
        let n = 17;
        let (x0, x1) = (WX.0 + 0.02, WX.1 - 0.95);
        for k in 0..n {
            let y = FOOT * (k as f32 + 1.0) / (n + 1) as f32;
            let x = x0 + (x1 - x0) * k as f32 / n as f32;
            g.mat(Mat::Carved, shade(STONE, 0.9 + 0.05 * (k % 3) as f32));
            g.bevel(v3(x, FOOT - 0.01, WZ.0 - 0.01), v3(x + (x1 - x0) / n as f32 + 0.012, y, WZ.1 + 0.01), 0.008);
        }
    });
    b.solid("well rail", Support::Rests, |g| {
        g.mat(Mat::Iron, IRON);
        let (z0, z1) = (WZ.1 + 0.08, WX.1 + 0.30);
        for (a, c) in [(v3(WX.0 + 0.2, 0.0, z0), v3(z1, 0.0, z0)), (v3(z1, 0.0, z0), v3(z1, 0.0, WZ.0 - 0.10))] {
            let n = (a.distance(c) / 0.9).ceil() as usize;
            for k in 0..=n {
                let p = a.lerp(c, k as f32 / n as f32);
                g.bar(p - Vec3::Y * 0.01, p + Vec3::Y * 0.98, 0.018, 0.018, 8);
            }
            for y in [0.5f32, 0.98] {
                g.bar(a + Vec3::Y * y, c + Vec3::Y * y, 0.018, 0.018, 8);
            }
        }
    });
    b.portal("belfry", Iso::new(v3(WX.1 + 0.18, FOOT, (WZ.0 + WZ.1) * 0.5), Quat::from_rotation_y(-FRAC_PI_2)), UPDOOR);
    b.opening("up on to the roof", &[v3(WX.1 - 0.4, FOOT, -2.0), v3(-1.9, -0.18, -2.0), v3(-2.75, 0.0, -2.0), v3(-2.75, 0.0, -0.6)]);

    // The sea, from the other side.
    let sea = b.ghost("open water", Support::Floats, |g| {
        g.mat(Mat::Glow, [1.0; 3]);
        let (i, o) = (HALF - 0.05, 900.0f32);
        for (x0, x1, z0, z1) in [(-o, o, i, o), (-o, o, -o, -i), (-o, -i, -i, i), (i, o, -i, i)] {
            g.quad(v3(x0, WATER, z1), v3(x1, WATER, z1), v3(x1, WATER, z0), v3(x0, WATER, z0));
        }
        for v in &mut g.mesh.verts {
            v.mat |= OVERHEAD;
        }
    });
    sea.shadowless = true;
    sea.solid = true;
    // Down the outside, to where the boat is.
    let (stage, z0) = (WATER + 0.32, HALF + 0.28);
    b.solid("landing steps", Support::Fixed, |g| {
        let n = 11;
        for k in 0..n {
            let y = (stage) * (k as f32 + 1.0) / (n + 1) as f32;
            g.mat(Mat::Carved, shade(STONE, 0.86 + 0.05 * (k % 3) as f32));
            g.bevel(v3(-0.80, FOOT - 0.3, if k == 0 { HALF - 0.02 } else { z0 - 0.02 + 0.29 * k as f32 }), v3(0.80, y, z0 + 0.29 * (k + 1) as f32), 0.012);
        }
        g.quad(v3(-0.78, 0.0, z0 + 0.0), v3(0.78, 0.0, z0), v3(0.78, 0.0, HALF - 0.01), v3(-0.78, 0.0, HALF - 0.01));
        g.mat(Mat::Wood, [0.46, 0.42, 0.35]);
        let z1 = z0 + 0.29 * n as f32;
        for k in 0..12 {
            let z = z1 + 0.235 * k as f32;
            g.bevel(v3(-1.15, stage - 0.06, z + 0.006), v3(1.15, stage, z + 0.229), 0.008);
        }
        g.mat(Mat::Wood, TIMBER);
        // The end of it is let into the last step.
        g.bevel(v3(-1.12, stage - 0.20, z1 - 0.10), v3(1.12, stage - 0.055, z1 + 0.12), 0.01);
        for x in [-1.05f32, 1.05] {
            for z in [z1 + 0.10, z1 + 1.4, z1 + 2.72] {
                g.bar(v3(x, FOOT - 0.3, z), v3(x, stage + if z > z1 + 1.0 { 0.75 } else { -0.02 }, z), 0.085, 0.080, 9);
                // Weed as far up as it is always wet, and a dark line above.
                g.mat(Mat::Wood, [0.075, 0.095, 0.055]);
                g.bar(v3(x, WATER - 0.40, z), v3(x, WATER + 0.045, z), 0.093, 0.089, 9);
                g.mat(Mat::Wood, shade(TIMBER, 0.45));
                g.bar(v3(x, WATER + 0.03, z), v3(x, WATER + 0.105, z), 0.087, 0.0845, 9);
                g.mat(Mat::Wood, TIMBER);
            }
            g.bevel(v3(x - 0.06, stage - 0.20, z1), v3(x + 0.06, stage - 0.055, z1 + 2.82), 0.01);
        }
        // The same on the stone, where the sea stands against it.
        for (up, out, dye) in [(0.050f32, 0.012f32, [0.085f32, 0.110, 0.060]), (0.120, 0.006, shade(STONE, 0.42))] {
            g.mat(Mat::Carved, dye);
            g.boxy(v3(-0.80 - out, WATER - 0.35, HALF - 0.02), v3(0.80 + out, WATER + up, z1 + out));
            // And round the tower.
            let (h, y0, y1) = (HALF + out, WATER - 0.35, WATER + up);
            for (x0, x1, z0, z1) in [(-h, h, HALF - 0.02, h), (-h, h, -h, 0.02 - HALF), (-h, 0.02 - HALF, 0.02 - HALF, HALF - 0.02), (HALF - 0.02, h, 0.02 - HALF, HALF - 0.02)] {
                g.boxy(v3(x0, y0, z0), v3(x1, y1, z1));
            }
        }
    });
    let z1 = z0 + 0.29 * 11.0;
    let at = v3(2.12, WATER - 0.14, z1 + 1.55);
    b.solid("the boat", Support::Floats, |g| g.place(at, Quat::from_rotation_y(FRAC_PI_2 + 0.05) * Quat::from_rotation_x(0.03), |g| {
        boat(g, 4.4, [0.20, 0.36, 0.18]);
        wetted(g);
        // Bottom boards, a hand above the water.
        g.mat(Mat::Wood, [0.50, 0.44, 0.33]);
        for k in 0..7 {
            let z = -0.60 + 0.20 * k as f32;
            // As far each way as the planking lets it.
            let mut t = 0.5f32;
            while t < 0.97 && 0.748 * (1.0 - (2.0 * t - 1.0).powf(2.5)).max(0.0).powf(0.58) * 0.80 > z.abs() + 0.07 {
                t += 0.01;
            }
            let x = (t - 0.5) * 4.4;
            g.bevel(v3(-x, 0.175, z - 0.097), v3(x * 0.97, 0.205, z + 0.097), 0.006);
        }
    }));
    // Where the hull and the posts stand in it, the sea has their dark in it.
    let gloom = b.ghost("water in the shade", Support::Floats, |g| {
        g.mat(Mat::Glow, [1.0; 3]);
        let line = |g: &mut Geo, edge: &[(Vec3, Vec3)]| {
            // Dark at the edge and nothing by the end of it.
            const FADE: [(f32, u8); 4] = [(0.0, 80), (0.30, 125), (0.65, 205), (1.0, 255)];
            for (y, k) in FADE.windows(2).map(|w| (w[0], w[1])).collect::<Vec<_>>() {
                for e in edge.windows(2) {
                    let p = |e: &(Vec3, Vec3), t: f32| { let q = e.0 + e.1 * t; v3(q.x, WATER + 0.004, q.z) };
                    let from = g.mesh.verts.len();
                    g.quad(p(&e[0], y.0), p(&e[1], y.0), p(&e[1], k.0), p(&e[0], k.0));
                    for v in &mut g.mesh.verts[from..] {
                        let q = v3(v.pos[0], 0.0, v.pos[2]);
                        let near = [&e[0], &e[1]].iter().map(|e| v3(p(e, y.0).x, 0.0, p(e, y.0).z).distance(q)).fold(f32::MAX, f32::min);
                        let c = if near < 1e-3 { y.1 } else { k.1 };
                        v.color[..3].fill(c);
                    }
                }
            }
        };
        let q = Quat::from_rotation_y(FRAC_PI_2 + 0.05) * Quat::from_rotation_x(0.03);
        // Round the hull once, down one side and back up the other.
        let mut rim: Vec<Vec3> = vec![];
        for (s, back) in [(1.0f32, false), (-1.0, true)] {
            for k in 1..40 {
                let t = if back { 40 - k } else { k } as f32 / 40.0;
                let skin = |v: f32| at + q * hull_at(4.4, 4.4 * 0.17, 4.4 * 0.13, t, v, s).0;
                if let Some(v) = (0..=100).map(|v| v as f32 / 100.0).find(|v| skin(*v).y > WATER) {
                    if v > 0.0 { rim.push(skin(v)) }
                }
            }
        }
        rim.push(rim[0]);
        let mid = v3(at.x, 0.0, at.z);
        let n = rim.len() - 1;
        let edge: Vec<(Vec3, Vec3)> = (0..=n).map(|i| {
            let (a, p, c) = (rim[(i + n - 1) % n], rim[i], rim[(i + 1) % n]);
            let out = (c - a).with_y(0.0).cross(Vec3::Y).normalize_or(Vec3::X);
            (p, if out.dot(p.with_y(0.0) - mid) < 0.0 { -out } else { out } * 0.34)
        }).collect();
        line(g, &edge);
        for x in [-1.05f32, 1.05] {
            for z in [z1 + 0.10, z1 + 1.4, z1 + 2.72] {
                let ring: Vec<(Vec3, Vec3)> = (0..=14).map(|i| { let (s, c) = (TAU * i as f32 / 14.0).sin_cos(); (v3(x + 0.085 * c, 0.0, z + 0.085 * s), v3(c, 0.0, s) * 0.15) }).collect();
                line(g, &ring);
            }
        }
        // The right way up, whichever way round it was gone.
        for t in g.mesh.idx.chunks_exact_mut(3) {
            let p = |i: u32| Vec3::from(g.mesh.verts[i as usize].pos);
            if (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0])).y < 0.0 {
                t.swap(1, 2);
            }
        }
        for v in &mut g.mesh.verts {
            v.mat |= OVERHEAD;
            v.normal = pack_n(Vec3::Y, 0.0);
        }
    });
    gloom.shadowless = true;
    b.solid("painter", Support::Hangs, |g| {
        g.mat(Mat::Bark, [0.46, 0.38, 0.26]);
        let (a, c) = (v3(1.05, stage + 0.55, z1 + 2.72), at + v3(-0.02, 0.62, 2.0));
        let p: Vec<Vec3> = (0..=14).map(|i| { let t = i as f32 / 14.0; a.lerp(c, t) - Vec3::Y * 0.32 * (t * (1.0 - t) * 4.0) }).collect();
        g.sweep(&ngon(6, 0.012, 0.0), &p, Vec3::Y, false, true);
        for k in 0..4 {
            let ring: Vec<Vec3> = (0..14).map(|i| { let t = TAU * i as f32 / 14.0; v3(1.05 + 0.093 * t.cos(), stage + 0.50 + 0.024 * k as f32, z1 + 2.72 + 0.093 * t.sin()) }).collect();
            g.sweep(&ngon(5, 0.012, 0.0), &ring, Vec3::Y, true, false);
        }
    });
    b.interact(Interact::new("to-the-greenwood", "Step into the boat", Verb::Finish("greenwood"), at + v3(-0.25, 0.42, 0.0), 0.55, 2.9));
    let sign = Iso::yaw(v3(-1.05, stage + 1.10, z1 + 1.4), 0.95 + FRAC_PI_2 * 1.05);
    b.solid("ferry board", Support::Fixed, |g| {
        g.mat(Mat::Wood, TIMBER);
        g.bar(v3(-1.05, stage + 0.70, z1 + 1.4), v3(-1.05, stage + 1.42, z1 + 1.4), 0.045, 0.045, 8);
        g.place(sign.p, sign.q, |g| {
            g.mat(Mat::Wood, [0.72, 0.68, 0.54]);
            g.bevel(v3(-0.36, -0.24, 0.042), v3(0.36, 0.26, 0.070), 0.008);
        });
    });
    b.a.signs.push(Sign { text: "GREENWOOD\nby water\n\nLeaves in the\nafternoon.\nIt is.", pose: Iso::new(sign.point(v3(0.0, 0.01, 0.0712)), sign.q), w: 0.66, h: 0.46, size: 0.062, ink: [0.06, 0.12, 0.06], ..Default::default() });
    // Somewhere to sit, and something somebody left on it.
    let seat = v3(1.9, 0.0, 1.7);
    b.solid("bench", Support::Rests, |g| g.place(seat, Quat::from_rotation_y(-FRAC_PI_2), |g| {
        g.mat(Mat::Wood, [0.46, 0.42, 0.35]);
        for x in [-0.6f32, 0.6] {
            g.bevel(v3(x - 0.04, 0.0, -0.20), v3(x + 0.04, 0.42, 0.20), 0.008);
        }
        for z in [-0.195f32, -0.063, 0.069] {
            g.bevel(v3(-0.78, 0.418, z), v3(0.78, 0.46, z + 0.133), 0.008);
        }
    }));
    b.solid("bench book", Support::Rests, |g| g.place(seat + v3(0.0, 0.461, -0.25), Quat::from_rotation_y(-FRAC_PI_2 + 0.2), |g| props::open_book(g, 0.34, [0.12, 0.20, 0.10], 12)));
    b.interact(Interact::new("lookout-book", "Read the lookout's book", Verb::Read("lookout-book"), seat + v3(0.0, 0.50, -0.25), 0.22, 2.3));

    // What else is tall enough: vanes, a masthead, the dome of the Custom House.
    b.ghost("mastheads", Support::Floats, |g| {
        let mut r = Rng::new(70);
        for (x, z, h) in [(-13.0f32, -22.0f32, 2.4f32), (10.0, -30.0, 3.2), (16.0, -9.0, 1.6), (-24.0, -8.0, 1.9), (24.0, -48.0, 4.2), (-9.0, -52.0, 2.6), (-36.0, -34.0, 3.0)] {
            g.mat(Mat::Slate, [0.34, 0.38, 0.40]);
            g.at(v3(x, WATER - 0.2, z), |g| {
                g.lathe(&[v2(h * 0.30, 0.0), v2(h * 0.24, 0.2), v2(0.0, h)], 8);
                g.mat(Mat::Gilt, shade(BRASS, 0.9));
                g.bar(v3(0.0, h * 0.9, 0.0), v3(0.0, h + 1.3, 0.0), 0.03, 0.015, 6);
                let a = r.f() * TAU;
                let d = v3(a.cos(), 0.0, a.sin());
                g.bar(v3(0.0, h + 0.8, 0.0) - d * 0.5, v3(0.0, h + 0.8, 0.0) + d * 0.6, 0.022, 0.012, 5);
            });
        }
    })
    .shadowless = true;
    wood(&mut b);
    b.a.triggers.push(Trigger { id: "high-water", center: v3(0.0, 1.2, 0.8), half: v3(2.8, 1.6, 2.2), text: "Air. You had stopped noticing you were not breathing any. Behind you, a long way down, somebody is shouting about herring.", checkpoint: true });
    b.a.spawn = Iso::yaw(v3(0.0, 0.02, 0.0), std::f32::consts::PI);
    b.a.floor = WATER - 30.0;
    // Nobody walks to the Greenwood: above the waves, below the boards of the
    // boat, and everywhere but in the stair, which goes down past them.
    let (top, far, out) = (WATER + 0.06, 1000.0, HALF + 0.03);
    b.a.beyond = vec![(v3(-far, -far, out), v3(far, top, far)), (v3(-far, -far, -far), v3(far, top, -out)), (v3(-far, -far, -far), v3(-out, top, far)), (v3(out, -far, -far), v3(far, top, far))];
    b.a.turned = "It bears you for a moment, out of manners. You are where you last stood.";
    b
}

/// Wood is dark where the water has just been, and green where it always is.
/// Only what is in the builder so far is wetted.
fn wetted(g: &mut Geo) {
    for v in &mut g.mesh.verts {
        let wet = smooth(WATER + 0.105, WATER + 0.045, v.pos[1]);
        for (c, k) in v.color.iter_mut().zip([0.30f32, 0.40, 0.34]) {
            *c = (*c as f32 * mix(1.0, k, wet)) as u8;
        }
    }
}

/// The shore opposite, where it is always this time of day.
fn wood(b: &mut AreaBuilder) {
    let shore = |x: f32| 128.0 + 14.0 * (x * 0.021).sin() + 6.0 * (x * 0.07 + 1.0).sin() + x.abs().max(60.0) * 0.12;
    let rise = |x: f32, d: f32| WATER - 0.6 + d * 0.105 + 3.0 * (x * 0.018 + 0.6).sin() * (d / 60.0).min(1.0) + (d * 0.02).powi(2) * 2.0;
    b.ghost("greenwood shore", Support::Shell, |g| {
        g.mat(Mat::Grass, [0.52, 0.50, 0.22]);
        g.sheet(60, 14, |i, j| {
            let (x, d) = ((i as f32 - 30.0) * 14.0, (14 - j) as f32 * 9.0 - 4.0);
            (v3(x, rise(x, d.max(0.0)) - if d < 0.0 { 1.5 } else { 0.0 }, shore(x) + d), v3(0.0, 1.0, -0.12).normalize(), v2(x, d))
        });
    })
    .far = true;
    b.ghost("greenwood", Support::Rests, |g| {
        let mut r = Rng::new(1000);
        // Undergrowth along the front of it, so that there are no bare feet.
        let crown = |seg: usize, seed: f32| {
            let mut m = Geo::default();
            m.mat(Mat::Grass, [1.0; 3]);
            ball(&mut m, seg);
            for v in &mut m.mesh.verts {
                let p = Vec3::from(v.pos);
                let k = 0.80 + 0.42 * (noise3(p * 1.5 + seed) - 0.5) + 0.16 * (noise3(p * 3.3 - seed) - 0.5);
                v.pos = (p * (k + 0.15)).into();
                // Darker underneath and in the hollows.
                let lit = (0.55 + 0.35 * p.y + 1.1 * (k - 0.80)).clamp(0.22, 1.0);
                for c in &mut v.color[..3] {
                    *c = (255.0 * lit) as u8;
                }
            }
            m.mesh
        };
        let near = [1.0f32, 5.0, 9.0].map(|k| crown(16, k));
        let away = [2.0f32, 6.0, 11.0].map(|k| crown(10, k));
        let leaf = |g: &mut Geo, at: Vec3, s: Vec3, green: Tint| {
            g.mat(Mat::Grass, green);
            let k = (s.x * 977.0) as usize % 3;
            let m = if at.z < shore(at.x) + 26.0 { &near[k] } else { &away[k] };
            g.place(at, Quat::from_rotation_y(s.x * 31.0), |g| g.with(Affine3A::from_scale(s * 1.15), |g| g.add_dyed(m)));
        };
        for k in 0..420 {
            let x = -390.0 + 780.0 * k as f32 / 419.0 + r.s();
            let d = r.range(0.5, 9.0);
            if (x - 8.0).abs() < 5.2 {
                continue;
            }
            let h = r.range(1.2, 3.2);
            leaf(g, v3(x, rise(x, d) + h * 0.35, shore(x) + d), v3(h * 1.4, h, h * 1.2), shade([0.17, 0.25, 0.055], r.range(0.6, 1.2)));
        }
        for _ in 0..1500 {
            let x = r.s() * 390.0;
            let d = 4.0 + 114.0 * r.f().powf(1.3);
            // A ride cut straight back into it, with the light coming down.
            if (x - 8.0).abs() < 5.5 + d * 0.03 {
                continue;
            }
            let h = r.range(9.0, 17.0);
            let at = v3(x, rise(x, d) - 0.3, shore(x) + d);
            {
                g.mat(Mat::Bark, [0.16, 0.13, 0.09]);
                g.bar(at - Vec3::Y * 1.5, at + v3(r.s() * 0.5, h * 0.82, 0.0), 0.30, 0.10, 5);
            }
            let green = shade(if r.chance(0.12) { [0.36, 0.30, 0.06] } else { [0.19, 0.29, 0.06] }, r.range(0.65, 1.25));
            let turn = r.f() * TAU;
            for q in 0..if d < 40.0 { 5 } else { 2 } {
                let t = q as f32 / 4.0;
                let a = turn + 2.4 * q as f32;
                let o = v3(a.cos(), 0.0, a.sin()) * h * if d < 40.0 { 0.16 } else { 0.12 } * (1.0 - 0.55 * t);
                let s = h * r.range(0.19, 0.28) * (1.0 - 0.2 * t);
                leaf(g, at + Vec3::Y * h * (0.40 + 0.42 * t) + o, v3(s * r.range(0.9, 1.25), s * 0.85, s), shade(green, r.range(0.8, 1.2)));
            }
        }
    })
    .far = true;
    // A gate at the end of the ride. It is open.
    b.ghost("wood gate", Support::Rests, |g| {
        let (x, d) = (8.0f32, 6.0f32);
        g.at(v3(x, rise(x, d) - 0.2, shore(x) + d), |g| {
            g.mat(Mat::Ashlar, [0.62, 0.60, 0.48]);
            for s in [-1.0f32, 1.0] {
                g.boxy(v3(s * 2.6 - 0.6, 0.0, -0.6), v3(s * 2.6 + 0.6, 5.2, 0.6));
                g.at(v3(s * 2.6, 5.2, 0.0), |g| g.with(Affine3A::from_scale(Vec3::splat(0.62)), |g| ball(g, 10)));
            }
        });
    })
    .far = true;
}
