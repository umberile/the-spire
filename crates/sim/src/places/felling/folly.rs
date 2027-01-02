//! What he had built to watch the tree come down from. It has a chair on top,
//! and no way up to it: the stairs are on order.

use super::wood::{self, lie};
use super::{felt, seen};
use crate::geo::*;
use crate::level::*;
use crate::places::ascent::armchair;
use crate::places::gothic::{archivolt, shade, Tint};
use crate::places::greenwood::green::{teacup, teapot};
use crate::places::props::table;
use crate::rng::smooth;
use crate::world::World;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};

pub const AT: Vec3 = Vec3::new(6.5, 0.0, -20.9);
const HALF: f32 = 2.35;
pub const DECK: f32 = 13.3;
/// Where the leaves come in, on the side towards the tree.
pub const IN: f32 = -19.4;
const STONE: Tint = [0.86, 0.80, 0.70];
/// Which way the chair looks.
pub const FACING: f32 = 0.10;

pub fn build(w: &mut World, b: &mut AreaBuilder) {
    let low = lie(AT.x, AT.z) - 0.5;
    b.solid("the folly", Support::Rests, |g| g.at(AT, |g| {
        // A plain shaft, and a skin of arches stood round it.
        g.mat(Mat::Ashlar, shade(STONE, 0.80));
        g.boxy(v3(-HALF + 0.42, low, -HALF + 0.42), v3(HALF - 0.42, DECK - 0.5, HALF - 0.42));
        let arch = Hole { x: 0.0, w: 2.3, sill: 1.1, spring: 8.9, rise: 1.45 };
        for k in 0..4 {
            g.turn(FRAC_PI_2 * k as f32, |g| g.at(v3(0.0, 0.0, HALF - 0.22), |g| {
                g.mat(Mat::Ashlar, STONE);
                g.wall(-HALF + 0.30, HALF - 0.30, low, DECK - 1.0, 0.36, &[arch]);
                g.mat(Mat::Ashlar, shade(STONE, 1.10));
                archivolt(g, arch, 0.18, 0.16, 0.09, 14);
                // A sill that nobody will ever lean on.
                g.bevel(v3(-1.32, 0.96, 0.10), v3(1.32, 1.12, 0.30), 0.02);
            }));
        }
        // Corners that get thinner as they go up.
        for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            g.at(v3(sx * (HALF - 0.16), 0.0, sz * (HALF - 0.16)), |g| {
                for (y0, y1, r) in [(low, 1.2f32, 0.46f32), (1.2, 5.6, 0.38), (5.6, 10.2, 0.31), (10.2, DECK - 0.72, 0.25)] {
                    g.mat(Mat::Ashlar, shade(STONE, 1.03));
                    g.bevel(v3(-r, y0, -r), v3(r, y1, r), 0.03);
                    g.mat(Mat::Ashlar, shade(STONE, 1.12));
                    if y1 < 11.0 {
                        g.bevel(v3(-r - 0.03, y1 - 0.10, -r - 0.03), v3(r + 0.03, y1 + 0.03, r + 0.03), 0.02);
                    }
                }
            });
        }
        // Plinth, cornice and deck.
        let ring = |g: &mut Geo, r: f32, y0: f32, y1: f32, k: f32| {
            g.mat(Mat::Ashlar, shade(STONE, k));
            g.bevel(v3(-r, y0, -r), v3(r, y1, r), 0.035);
        };
        ring(g, HALF + 0.36, low, -0.55, 0.95);
        ring(g, HALF + 0.10, DECK - 1.06, DECK - 0.86, 1.08);
        ring(g, HALF + 0.24, DECK - 0.86, DECK - 0.66, 1.02);
        ring(g, HALF + 0.44, DECK - 0.66, DECK - 0.46, 1.10);
        g.mat(Mat::Ashlar, shade(STONE, 0.98));
        g.bevel(v3(-HALF - 0.02, DECK - 0.48, -HALF - 0.02), v3(HALF + 0.02, DECK, HALF + 0.02), 0.02);
        for i in 0..9 {
            for k in 0..4 {
                g.turn(FRAC_PI_2 * k as f32, |g| {
                    let x = -HALF + 0.26 + (2.0 * HALF - 0.52) * i as f32 / 8.0;
                    g.mat(Mat::Ashlar, shade(STONE, 1.05));
                    g.bevel(v3(x - 0.085, DECK - 0.84, HALF + 0.05), v3(x + 0.085, DECK - 0.655, HALF + 0.38), 0.02);
                });
            }
        }
        parapet(g);
    }));
    furnish(w, b);
    leaves(w);
}

/// A balustrade with a way in, where the stairs are to come.
fn parapet(g: &mut Geo) {
    let r = HALF - 0.16;
    for k in 0..4 {
        g.turn(FRAC_PI_2 * k as f32, |g| {
            // Turned a quarter round, +z becomes +x, and so on: the third is -x.
            let runs: Vec<(f32, f32)> = if k == 3 {
                let c = IN - AT.z;
                vec![(-r, c - 0.86), (c + 0.86, r)]
            } else {
                vec![(-r, r)]
            };
            for (a, b) in runs {
                if b - a < 0.3 {
                    continue;
                }
                g.mat(Mat::Ashlar, shade(STONE, 1.06));
                g.bevel(v3(a, DECK - 0.01, r - 0.13), v3(b, DECK + 0.13, r + 0.13), 0.02);
                g.bevel(v3(a, DECK + 0.80, r - 0.14), v3(b, DECK + 0.94, r + 0.14), 0.03);
                let n = ((b - a - 0.2) / 0.27).floor().max(1.0) as usize;
                for i in 0..n {
                    let x = a + (b - a) * (i as f32 + 0.5) / n as f32;
                    g.at(v3(x, DECK + 0.12, r), |g| g.lathe(&[v2(0.075, 0.0), v2(0.075, 0.05), v2(0.042, 0.08), v2(0.080, 0.20), v2(0.082, 0.27), v2(0.038, 0.45), v2(0.045, 0.58), v2(0.070, 0.62), v2(0.070, 0.69)], 12));
                }
            }
            g.at(v3(-r, 0.0, r), |g| {
                g.mat(Mat::Ashlar, shade(STONE, 1.10));
                g.bevel(v3(-0.20, DECK - 0.02, -0.20), v3(0.20, DECK + 1.04, 0.20), 0.025);
                g.bevel(v3(-0.25, DECK + 1.02, -0.25), v3(0.25, DECK + 1.12, 0.25), 0.03);
                g.at(v3(0.0, DECK + 1.11, 0.0), |g| g.lathe(&[v2(0.15, 0.0), v2(0.13, 0.04), v2(0.06, 0.08), v2(0.07, 0.11), v2(0.15, 0.20), v2(0.175, 0.30), v2(0.14, 0.41), v2(0.05, 0.49), v2(0.03, 0.55), v2(0.0, 0.58)], 18));
            });
        });
    }
}

fn furnish(w: &mut World, b: &mut AreaBuilder) {
    let up = v3(AT.x, DECK, AT.z);
    let chair = Iso::yaw(up + v3(0.55, 0.0, 0.45), PI + FACING);
    b.solid("his chair", Support::Rests, |g| g.place(chair.p, chair.q, armchair));
    b.interact(Interact::new("seat", "Sit down", Verb::Set("sitting"), chair.point(v3(0.0, 0.62, 0.05)), 0.62, 2.3).until("seated"));
    w.seats.push(crate::level::Seat { flag: "sitting", then: "seated", area: 0, eye: chair.point(v3(0.0, 1.20, 0.06)), stand: chair.point(v3(0.0, 0.0, 0.86)), yaw: FACING });
    let side = Iso::yaw(chair.point(v3(-0.92, 0.0, 0.10)), PI + FACING);
    b.solid("side table", Support::Rests, |g| g.place(side.p, side.q, |g| table(g, 0.56, 0.46, 0.58)));
    b.solid("his cup", Support::Rests, |g| g.place(side.point(v3(0.08, 0.582, 0.03)), side.q, |g| teacup(g, true)));
    // Somebody was pouring.
    b.ghost("his teapot", Support::Floats, |g| {
        let p = side.point(v3(0.36, 0.86, 0.03));
        g.place(p, side.q * Quat::from_rotation_y(PI) * Quat::from_rotation_z(-0.62), |g| teapot(g, [0.16, 0.20, 0.34]));
    });
    let card = side.point(v3(-0.14, 0.583, 0.09));
    b.solid("the card", Support::Rests, |g| g.place(card, side.q, |g| {
        g.mat(Mat::Paper, [0.97, 0.94, 0.86]);
        for s in [-1.0f32, 1.0] {
            g.with(glam::Affine3A::from_rotation_translation(Quat::from_rotation_x(s * 0.32), v3(0.0, 0.0, -s * 0.026)), |g| g.boxy(v3(-0.065, 0.0, -0.0012), v3(0.065, 0.085, 0.0012)));
        }
    }));
    b.interact(Interact::new("card", "Read the card", Verb::Finish("felling-card"), card + Vec3::Y * 0.05, 0.28, 2.6).after("seated"));
    for flag in ["tree", "gust", "hat", "bough", "rope-gone"] {
        w.rules.push(Rule { flag, when: vec![When::Flag("seated")], text: "", keeps: true });
    }
    w.rules.push(Rule { flag: "sat", when: vec![When::Flag("seated")], text: "Everything that was going to happen does.", keeps: true });
    // A bill of quantities, left where the stairs would start.
    let at = Iso::yaw(v3(AT.x - HALF + 0.029, 0.42, AT.z - 0.1), -FRAC_PI_2);
    crate::places::greenwood::green::board(b, "stairs board", at, (0.66, 0.40), 0.062, "STAIRS\nON ORDER", [0.86, 0.80, 0.68], [0.16, 0.10, 0.08]);
}

/// How long the stair of leaves is, and how much it climbs.
const LONG: f32 = 3.25;
const RISE: f32 = 1.84;
/// Its foot, beside the tree as the tree leans.
pub const FOOT: Vec3 = Vec3::new(0.90, DECK - RISE - 0.01, IN);

/// How high the heap is that they make.
pub fn heap(p: Vec2) -> f32 {
    2.20 * smooth(-25.3, -20.6, p.y) * smooth(-17.3, -18.5, p.y) * smooth(4.0, 2.2, p.x)
}

fn leaves(w: &mut World) {
    let top = Iso::yaw(FOOT, 0.0);
    seen(w, "gust", top, wood::drift(LONG, RISE, 1.45, 320), Motion::Slide(v3(0.3, -14.9, 0.4)), Drive::Flag("gust"), 0.85, Noise::Leaves);
    let stair = felt(w, "gust-stair", top, wood::slab(LONG, RISE, 1.5), Motion::Here, Drive::While("", "gust"), 9.0);
    let (lo, hi) = (v2(0.45, -25.3), v2(4.0, -17.3));
    let at = v3(0.0, -1.0, 0.0);
    seen(w, "gust-heap", Iso::yaw(at - Vec3::Y * 2.7, 0.0), wood::heap(lo, hi, (18, 40), &heap, 321), Motion::Slide(Vec3::Y * 2.7), Drive::Flag("gust"), 0.95, Noise::None);
    let hull = {
        let mut g = Geo::new(Mat::Litter);
        let n = (9usize, 20usize);
        let p = |i: usize, j: usize| { let p = lo + (hi - lo) * v2(i as f32 / n.0 as f32, j as f32 / n.1 as f32); v3(p.x, heap(p), p.y) };
        for i in 0..n.0 {
            for j in 0..n.1 {
                g.quad(p(i, j + 1), p(i + 1, j + 1), p(i + 1, j), p(i, j));
            }
        }
        g.mesh
    };
    let below = felt(w, "gust-heap-hull", Iso::yaw(at, 0.0), hull, Motion::Here, Drive::While("gust", ""), 9.0);
    // Some of them only got as far as the ledge.
    let ledge = v3(AT.x - HALF - 0.21, DECK - 0.446, IN);
    let bit = |p: Vec2| 0.30 * smooth(1.25, 0.2, p.y.abs()) * smooth(-0.24, -0.02, p.x) * smooth(0.30, 0.1, p.x);
    let m = wood::heap(v2(-0.22, -1.25), v2(0.20, 1.25), (4, 18), &bit, 322);
    let part = seen(w, "gust-ledge", Iso::yaw(ledge, 0.0), m, Motion::Here, Drive::While("gust", ""), 9.0, Noise::None);
    w.parts[part].solid = true;
    w.stopped.push(Stopped {
        parts: vec![stair, below, part],
        flag: "gust",
        words: ["Let them fall", "Send them back up"],
        held: ("", ""),
        under: vec![(v3(0.3, -2.0, -25.5), v3(4.1, 0.6, -17.2))],
        mind: "Not while you are standing where they would land.",
        until: "seated",
        ..Default::default()
    });
}
