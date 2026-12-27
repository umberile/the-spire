//! The middle of the hotel: a well of galleries with no bottom to speak of.
//! The desk is on the floor. The lounge is on the west wall, there is dancing
//! on the north one, and the doors to the cities are on the underside of the
//! roof.

use super::corridor::{longcase, palm};
use super::fittings::*;
use crate::geo::*;
use crate::level::*;
use crate::places::gothic::{shade, Tint, Weave};
use crate::places::stacks::{self, OAK};
use crate::places::vestibule::part;
use crate::places::{ascent, figures, gothic, props};
use crate::rng::Rng;
use crate::world::World;
use glam::{Affine3A, Mat3, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Inner faces of the walls, inner edge of the galleries, floor to floor.
const W: f32 = 13.0;
const I: f32 = 9.0;
const RH: f32 = 4.5;
const SLAB: f32 = 0.34;
/// The underside of the roof, where it is a floor, and where it is higher.
pub const UNDER: f32 = 35.0;
const SKY: f32 = 37.6;
/// Edge of that floor.
const LIP: f32 = 6.3;
const WEST: f32 = -6.5;
const BOTTOM: f32 = -125.0;
/// Where the panelling of the west and north walls stops and floorboards begin.
const BOARDS: f32 = 3.95;

/// The great stair: two flights, both of them going up along +z.
const STEPS: usize = 55;
const RISE: f32 = 0.18;
const GOING: f32 = 0.24;
const RUN: f32 = STEPS as f32 * GOING;
const CLIMB: f32 = STEPS as f32 * RISE;
const HALF: f32 = 1.1;
const FIRST: f32 = -7.8;
const SECOND: f32 = 25.0;

const RUNNER: f32 = 6.5;
const POST: Vec3 = Vec3::new(-W, 16.5, 2.0);
/// Pale writing lightens what it is on, by this much.
const GOLD_ON_DARK: [f32; 3] = [5.2, 5.4, 3.4];
const WHITE_ON_FELT: [f32; 3] = [20.0, 15.5, 15.0];
pub const DOORS: [(&str, &str); 7] = [
    ("DROWNED EXCHANGE", "to-exchange"), ("GREENWOOD", "to-greenwood"), ("INVERTED QUARTER", "to-quarter"), ("GLASSHOUSE", "to-glasshouse"),
    ("BELLFOUNDERS' TOWN", "to-bells"), ("SALT PALACE", "to-salt"), ("", "to-nowhere"),
];
const DOOR_X: f32 = -5.2;
const WELL: [&str; 12] = ["well:1", "well:2", "well:3", "well:4", "well:5", "well:6", "well:7", "well:8", "well:9", "well:10", "well:11", "well:12"];

fn turned(x: Vec3, y: Vec3, z: Vec3) -> Quat {
    Quat::from_mat3(&Mat3::from_cols(x, y, z))
}
/// Standing on the west wall at this height and this far south, facing the desk.
fn west(y: f32, z: f32) -> Iso {
    Iso::new(v3(-W, y, z), turned(Vec3::NEG_Z, Vec3::X, Vec3::NEG_Y))
}
/// Standing on the north wall.
fn north(x: f32, y: f32) -> Iso {
    Iso::new(v3(x, y, -W), turned(Vec3::X, Vec3::Z, Vec3::NEG_Y))
}
/// Standing on the underside of the roof, facing the well.
fn under(x: f32, z: f32) -> Iso {
    Iso::new(v3(x, UNDER, z), Quat::from_rotation_x(PI))
}
/// A wall of the well: north, east, south, west.
fn side(k: usize, y: f32) -> Iso {
    [Iso::yaw(v3(0.0, y, -W), 0.0), Iso::yaw(v3(W, y, 0.0), -FRAC_PI_2), Iso::yaw(v3(0.0, y, W), PI), Iso::yaw(v3(-W, y, 0.0), FRAC_PI_2)][k]
}

/// A handrail and thin uprights, for galleries too far off to look at closely.
fn plain_rail(g: &mut Geo, a: Vec3, b: Vec3, gap: f32) {
    g.mat(Mat::Panel, shade(OAK, 1.1));
    let d = (b - a).normalize();
    let s = Vec3::Y.cross(d) * 0.05;
    for (y0, y1) in [(0.94f32, 1.02f32), (0.02, 0.09)] {
        let (lo, hi) = ((a - s).min(b + s), (a - s).max(b + s));
        g.boxy(lo.min(hi).with_y(a.y + y0), lo.max(hi).with_y(a.y + y1));
    }
    let n = (a.distance(b) / gap).round() as usize;
    g.mat(Mat::Gilt, shade(props::BRASS, 0.6));
    for k in 0..=n {
        let p = a.lerp(b, k as f32 / n as f32);
        let r = if k % 16 == 0 { 0.056 } else { 0.014 };
        g.boxy(p + v3(-r, 0.09, -r), p + v3(r, if k % 16 == 0 { 1.1 } else { 0.94 }, r));
    }
}

/// Part of a gallery: a slab from `lo` to `hi` in plan with its top at `y`,
/// open along one edge.
fn gallery(g: &mut Geo, lo: glam::Vec2, hi: glam::Vec2, y: f32, t: f32, fine: bool) {
    g.mat(SMOOTH, [0.80, 0.74, 0.64]);
    g.boxy(v3(lo.x, y - t, lo.y), v3(hi.x, y - 0.03, hi.y));
    g.mat(Mat::Panel, shade(OAK, 0.50));
    g.boxy(v3(lo.x, y - 0.03, lo.y), v3(hi.x, y, hi.y));
    if fine {
        let (c, h) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
        if h.x > h.y {
            g.place(v3(c.x, y, c.y + 0.1), Quat::from_rotation_y(FRAC_PI_2), |g| ascent::carpet(g, v2(-1.05, -h.x + 0.1), v2(1.05, h.x - 0.1), 0.012, None));
        } else {
            ascent::carpet(g, v2(c.x - 1.05, lo.y + 0.1), v2(c.x + 1.05, hi.y - 0.1), y + 0.012, None);
        }
    }
}
/// The moulding along a gallery's open edge.
fn fascia(g: &mut Geo, a: Vec3, b: Vec3, t: f32) {
    // Runs from b to a, so that it stands out into the well.
    g.mat(Mat::Panel, shade(OAK, 0.72));
    g.sweep(&[v2(0.0, -t - 0.05), v2(0.10, -t - 0.02), v2(0.10, -0.10), v2(0.14, -0.05), v2(0.14, 0.0), v2(0.0, 0.0)], &[b, a], Vec3::Y, false, true);
    g.mat(Mat::Gilt, props::BRASS);
    g.sweep(&[v2(0.10, -0.17), v2(0.112, -0.165), v2(0.112, -0.145), v2(0.10, -0.14)], &[b, a], Vec3::Y, false, true);
}

/// Steps up from the origin along +z, with strings and a carpet.
fn flight(g: &mut Geo) {
    let c = shade(OAK, 0.78);
    for k in 0..STEPS {
        let (y, z) = ((k + 1) as f32 * RISE, k as f32 * GOING);
        g.mat(Mat::Panel, c);
        g.boxy(v3(-HALF + 0.05, y - RISE - 0.14, z), v3(HALF - 0.05, y - 0.02, z + GOING));
        g.bevel(v3(-HALF + 0.05, y - 0.034, z - 0.026), v3(HALF - 0.05, y, z + GOING), 0.008);
        // Carpet, up and over.
        for (w, off, t) in [(0.74f32, 0.004f32, [0.40, 0.035, 0.035]), (0.68, 0.0055, [0.78, 0.50, 0.16]), (0.64, 0.007, [0.40, 0.035, 0.035])] {
            g.mat(Mat::Cloth, t);
            g.quad(v3(-w, y + off, z + GOING), v3(w, y + off, z + GOING), v3(w, y + off, z - 0.026 - off), v3(-w, y + off, z - 0.026 - off));
            g.quad(v3(w, y - 0.034, z - 0.027 - off), v3(-w, y - 0.034, z - 0.027 - off), v3(-w, y + off, z - 0.027 - off), v3(w, y + off, z - 0.027 - off));
            g.quad(v3(w, y - RISE, z - off), v3(-w, y - RISE, z - off), v3(-w, y - 0.03, z - off), v3(w, y - 0.03, z - off));
        }
        g.mat(Mat::Gilt, props::BRASS);
        g.bar(v3(-0.80, y - RISE + 0.014, z - 0.012), v3(0.80, y - RISE + 0.014, z - 0.012), 0.006, 0.006, 5);
    }
    // Strings, and a boarded underside.
    g.mat(Mat::Panel, shade(OAK, 0.60));
    let up = v3(0.0, CLIMB, RUN);
    for s in [-1.0f32, 1.0] {
        let x = s * (HALF - 0.02);
        g.sweep(&[v2(-0.045, -0.30), v2(0.045, -0.30), v2(0.045, 0.26), v2(-0.045, 0.26)], &[v3(x, 0.02, 0.0), v3(x, 0.02, 0.0) + up], Vec3::Y, false, true);
        g.mat(Mat::Gilt, shade(props::BRASS, 0.8));
        g.sweep(&[v2(s * 0.046 - 0.004, -0.02), v2(s * 0.046 + 0.004, -0.02), v2(s * 0.046 + 0.004, 0.015), v2(s * 0.046 - 0.004, 0.015)], &[v3(x, 0.02, 0.0), v3(x, 0.02, 0.0) + up], Vec3::Y, false, true);
        g.mat(Mat::Panel, shade(OAK, 0.60));
    }
    let d = v3(0.0, -0.30, 0.0);
    g.quad(v3(-HALF, 0.0, 0.0) + d, v3(HALF, 0.0, 0.0) + d, v3(HALF, 0.0, 0.0) + d + up, v3(-HALF, 0.0, 0.0) + d + up);
}
fn flight_rails(g: &mut Geo) {
    for s in [-1.0f32, 1.0] {
        let x = s * (HALF - 0.02);
        let p: Vec<Vec3> = (0..=4).map(|k| { let t = 0.012 + 0.976 * k as f32 / 4.0; v3(x, 0.27 + CLIMB * t, RUN * t) }).collect();
        stacks::railing(g, &p, false);
    }
}

fn chandelier(g: &mut Geo) -> Vec<Vec3> {
    g.mat(Mat::Gilt, shade(props::BRASS, 0.9));
    g.lathe(&[v2(0.0, -1.10), v2(0.07, -1.05), v2(0.13, -0.95), v2(0.05, -0.80), v2(0.10, -0.60), v2(0.26, -0.35), v2(0.30, -0.10), v2(0.14, 0.10), v2(0.07, 0.45), v2(0.11, 0.60), v2(0.05, 0.80), v2(0.0, 0.85)], 24);
    let mut out = vec![];
    for (r, y, n) in [(1.75f32, -0.15f32, 14usize), (1.0, 0.45, 8)] {
        let ring: Vec<Vec3> = (0..48).map(|k| { let a = TAU * k as f32 / 48.0; v3(r * a.cos(), y, r * a.sin()) }).collect();
        g.mat(Mat::Gilt, shade(props::BRASS, 0.9));
        g.sweep(&[v2(-0.02, -0.04), v2(0.02, -0.04), v2(0.03, 0.0), v2(0.02, 0.04), v2(-0.02, 0.04), v2(-0.03, 0.0)], &ring, Vec3::Y, true, false);
        for k in 0..n {
            let a = TAU * (k as f32 + 0.5) / n as f32;
            let d = v3(a.cos(), 0.0, a.sin());
            if k % 2 == 0 {
                let p: Vec<Vec3> = (0..=10).map(|i| { let t = i as f32 / 10.0; d * (0.05 + (r - 0.05) * t) + Vec3::Y * (y - 0.32 * (PI * t).sin() * (1.0 - 0.3 * t)) }).collect();
                g.mat(Mat::Gilt, shade(props::BRASS, 0.9));
                g.sweep(&ngon(7, 0.020, 0.0), &p, Vec3::Y, false, false);
            }
            g.at(d * r + Vec3::Y * (y + 0.04), |g| {
                g.mat(Mat::Gilt, shade(props::BRASS, 0.9));
                g.lathe(&[v2(0.0, 0.0), v2(0.05, 0.0), v2(0.07, 0.03), v2(0.0, 0.03)], 12);
                g.mat(Mat::Wax, [0.95, 0.90, 0.78]);
                g.bar(v3(0.0, 0.03, 0.0), v3(0.0, 0.20, 0.0), 0.020, 0.018, 8);
                g.mat(Mat::Glow, [1.0, 0.72, 0.36]);
                g.with(Affine3A::from_translation(v3(0.0, 0.230, 0.0)) * Affine3A::from_scale(v3(0.013, 0.036, 0.013)), |g| figures::ball(g, 7));
            });
            out.push(d * r + Vec3::Y * (y + 0.28));
        }
    }
    out
}

/// A lamp on a stand, with its shade, burning.
fn standard(g: &mut Geo, silk: Tint) -> Vec3 {
    g.mat(Mat::Gilt, shade(props::BRASS, 0.8));
    g.lathe(&[v2(0.0, 0.0), v2(0.17, 0.0), v2(0.18, 0.02), v2(0.06, 0.05), v2(0.018, 0.12), v2(0.030, 0.55), v2(0.016, 0.62), v2(0.016, 1.38), v2(0.0, 1.38)], 18);
    g.at(Vec3::Y * 1.12, |g| { table_lamp(g, silk); });
    g.mat(Mat::Glow, [1.0, 0.70, 0.36]);
    g.at(v3(0.0, 1.44, 0.0), |g| g.with(Affine3A::from_scale(v3(0.02, 0.045, 0.02)), |g| figures::ball(g, 8)));
    v3(0.0, 1.55, 0.0)
}

fn gramophone(g: &mut Geo) {
    g.mat(Mat::Panel, shade(OAK, 0.8));
    g.bevel(v3(-0.20, 0.0, -0.20), v3(0.20, 0.19, 0.20), 0.014);
    g.mat(Mat::Ash, [0.03; 3]);
    g.at(v3(0.0, 0.19, 0.03), |g| g.lathe(&[v2(0.0, 0.0), v2(0.145, 0.0), v2(0.145, 0.012), v2(0.0, 0.012)], 36));
    g.mat(Mat::Gilt, props::BRASS);
    let p: Vec<Vec3> = (0..=12).map(|i| { let t = i as f32 / 12.0; v3(0.0, 0.19 + 0.42 * (t * FRAC_PI_2).sin(), -0.17 - 0.10 * (PI * t).sin() + 0.22 * t * t) }).collect();
    g.sweep(&ngon(8, 0.022, 0.0), &p, Vec3::X, false, true);
    g.place(v3(0.0, 0.60, 0.02), Quat::from_rotation_x(1.12), |g| {
        g.lathe(&[v2(0.024, 0.0), v2(0.05, 0.16), v2(0.10, 0.30), v2(0.20, 0.42), v2(0.34, 0.49)], 26);
        g.lathe(&[v2(0.338, 0.492), v2(0.198, 0.424), v2(0.098, 0.304), v2(0.048, 0.162), v2(0.022, 0.0)], 26);
    });
}

fn key(g: &mut Geo, c: Tint) {
    // Hangs from a hook at the origin.
    g.mat(Mat::Gilt, c);
    let bow: Vec<Vec3> = (0..14).map(|k| { let a = TAU * k as f32 / 14.0; v3(0.022 * a.cos(), -0.020 + 0.022 * a.sin(), 0.0) }).collect();
    g.sweep(&ngon(6, 0.005, 0.0), &bow, Vec3::Z, true, false);
    g.bar(v3(0.0, -0.042, 0.0), v3(0.0, -0.135, 0.0), 0.0055, 0.0055, 7);
    g.boxy(v3(0.0, -0.132, -0.003), v3(0.026, -0.108, 0.003));
    g.boxy(v3(0.0, -0.100, -0.003), v3(0.018, -0.088, 0.003));
}

pub fn build() -> World {
    let mut w = World { name: "atrium", ..Default::default() };
    let mut b = AreaBuilder::new("atrium", "The Lodging");
    b.a.env = Env {
        ambient_up: v3(0.054, 0.046, 0.040),
        ambient_down: v3(0.036, 0.029, 0.026),
        mist: v3(0.034, 0.021, 0.013),
        mist_density: 0.052,
        mist_height: 8.0,
        mist_base: -22.0,
        air: 260.0,
        exposure: 2.6,
        echo: 0.62,
        motes: 0.5,
        ..Default::default()
    };
    b.a.probes = Some((v3(-W + 0.5, -4.0, -W + 0.5), v3(W - 0.5, SKY - 0.5, W - 0.5), 2.7));
    b.a.floor = -34.0;
    // The strips of wall between the galleries below are no way back either.
    b.a.deep = -0.5;

    // ---- The well itself ----
    let t = 0.17;
    b.ghost("walls of the well", Support::Shell, |g| {
        g.mat(Mat::Ash, [0.045; 3]);
        let o = W + t;
        for (lo, hi) in [(v3(-o - 0.4, BOTTOM, -o - 0.4), v3(o + 0.4, SKY + 0.3, -o)), (v3(-o - 0.4, BOTTOM, o), v3(o + 0.4, SKY + 0.3, o + 0.4)), (v3(-o - 0.4, BOTTOM, -o), v3(-o, SKY + 0.3, o)), (v3(o, BOTTOM, -o), v3(o + 0.4, SKY + 0.3, o))] {
            g.boxy(lo, hi);
        }
        g.boxy(v3(-o - 0.4, BOTTOM - 0.3, -o - 0.4), v3(o + 0.4, BOTTOM, o + 0.4));
        g.boxy(v3(-o - 0.4, SKY + 0.02, -o - 0.4), v3(o + 0.4, SKY + 0.3, o + 0.4));
        // Below the last gallery anybody can make out, only the paper.
        g.mat(Mat::Brocade, shade(ascent::PAPER, 0.7));
        for k in 0..4 {
            let at = side(k, 0.0);
            g.place(at.p, at.q, |g| for j in 0..27 {
                let (y0, y1) = (-RH * (j + 1) as f32, -RH * j as f32 - SLAB);
                for i in 0..6 {
                    let (a, c) = (-W + 2.0 * W * i as f32 / 6.0, -W + 2.0 * W * (i + 1) as f32 / 6.0);
                    g.quad(v3(a, y0, 0.0), v3(c, y0, 0.0), v3(c, y1, 0.0), v3(a, y1, 0.0));
                }
            });
        }
    })
    .solid = true;
    let baize = 6.0;
    let gap = |x: f32| (x - 0.61, x + 0.61);
    // Reception, all the way round.
    b.solid("reception walls", Support::Shell, |g| {
        for (k, gaps, hi) in [(0usize, vec![gap(-9.0), gap(-3.5), gap(baize)], BOARDS), (1, vec![gap(-8.5), gap(0.0), gap(6.5)], RH - SLAB), (2, vec![gap(-7.0), gap(-1.5), gap(4.0)], RH - SLAB), (3, vec![(-RUNNER - 0.86, -RUNNER + 0.86)], BOARDS)] {
            let at = side(k, 0.0);
            g.place(at.p, at.q, |g| ascent::papered(g, -W, W, hi, &gaps));
        }
        // Behind the carpet that goes up the wall.
        let at = side(3, 0.0);
        g.place(at.p, at.q, |g| {
            g.mat(Mat::Panel, shade(OAK, 0.42));
            g.boxy(v3(-RUNNER - 0.86, 0.0, -0.05), v3(-RUNNER + 0.86, 2.2, 0.010));
        });
    });
    // The upper floors, on the two sides that kept theirs.
    let upper = |k: usize| RH * k as f32;
    let doors = |k: usize| -> Vec<f32> { (0..5).map(|j| -9.6 + 4.7 * j as f32 + if k % 2 == 0 { 0.0 } else { 1.2 }).collect() };
    let plain = leaf(GREEN);
    b.solid("papered walls", Support::Shell, |g| {
        for k in 1..=7usize {
            let h = if k == 7 { UNDER - upper(7) } else { RH - SLAB };
            let at = side(1, upper(k));
            g.place(at.p, at.q, |g| ascent::papered(g, -W, W, h, &doors(k).into_iter().map(gap).collect::<Vec<_>>()));
            if k <= 3 {
                let at = side(2, upper(k));
                g.place(at.p, at.q, |g| ascent::papered(g, -W, W, h, &doors(k + 1).into_iter().map(gap).collect::<Vec<_>>()));
            }
        }
        // Over the last of the south galleries it goes on up, and near the top
        // it thinks better of it and is the other way up.
        let at = side(2, upper(4));
        g.place(at.p, at.q, |g| {
            ascent::papered(g, -W, W, UNDER - RH - upper(4) + 0.24, &doors(5).into_iter().map(gap).collect::<Vec<_>>());
        });
        let at = under(0.0, W);
        g.place(at.p, at.q, |g| ascent::papered(g, -W, W, RH - 0.24, &(0..7).map(|j| gap(DOOR_X + 2.1 * j as f32)).collect::<Vec<_>>()));
        // The step in the roof, papered like any other wall.
        g.mat(Mat::Panel, shade(OAK, 0.42));
        let at = Iso::new(v3(0.0, SKY, LIP), Quat::from_rotation_x(PI));
        g.place(at.p, at.q, |g| ascent::papered(g, WEST, W, SKY - UNDER - 0.05, &[]));
        let at = Iso::new(v3(WEST, SKY, 0.0), turned(Vec3::Z, Vec3::NEG_Y, Vec3::X) * Quat::from_rotation_y(PI));
        g.place(at.p, at.q, |g| ascent::papered(g, -W, -LIP, SKY - UNDER - 0.05, &[]));
        // The corner of roof beyond it, and the last of the east wall.
        g.mat(Mat::Brocade, ascent::PAPER);
        for (a, c, y0) in [(-W, LIP, UNDER)] {
            let at = side(1, 0.0);
            g.place(at.p, at.q, |g| g.quad(v3(a, y0, 0.004), v3(c, y0, 0.004), v3(c, SKY, 0.004), v3(a, SKY, 0.004)));
        }
        let at = side(2, 0.0);
        g.place(at.p, at.q, |g| g.quad(v3(-WEST, UNDER, 0.004), v3(W, UNDER, 0.004), v3(W, SKY, 0.004), v3(-WEST, SKY, 0.004)));
    });
    b.solid("roof", Support::Shell, |g| {
        g.mat(Mat::Panel, shade(OAK, 0.5));
        g.boxy(v3(WEST, UNDER, LIP), v3(W + 0.1, SKY + 0.1, W + 0.1));
    });
    b.solid("west and north floors", Support::Shell, |g| {
        // Floorboards, on two of the walls.
        let at = west(0.0, 0.0);
        g.place(at.p, at.q, |g| boards(g, v2(-W, -SKY), v2(W, -BOARDS), 0.006, shade(OAK, 0.86)));
        let at = north(0.0, 0.0);
        g.place(at.p, at.q, |g| {
            // Parquet: squares, laid by turns.
            let n = 20;
            let s = 2.0 * W / n as f32;
            for i in 0..n {
                for j in 0..26 {
                    let (x, z) = (-W + s * i as f32, -BOARDS - s * (j + 1) as f32);
                    let z0 = z.max(-SKY);
                    if z0 >= z + s {
                        continue;
                    }
                    for q in 0..3 {
                        g.mat(Mat::Panel, shade(OAK, 0.92 + 0.10 * (((i * 7 + j * 13 + q * 5) % 5) as f32 - 2.0)));
                        let (a, c) = (q as f32 / 3.0, (q + 1) as f32 / 3.0);
                        let (lo, hi) = if (i + j) % 2 == 0 { (v2(x + s * a, z), v2(x + s * c, z + s)) } else { (v2(x, z + s * a), v2(x + s, z + s * c)) };
                        let (lo, hi) = (v2(lo.x, lo.y.max(z0)), v2(hi.x, hi.y.max(z0)));
                        g.quad(v3(lo.x, 0.006, hi.y), v3(hi.x, 0.006, hi.y), v3(hi.x, 0.006, lo.y), v3(lo.x, 0.006, lo.y));
                    }
                }
            }
        });
        g.mat(Mat::Gilt, props::BRASS);
        g.boxy(v3(-W, BOARDS - 0.03, -W), v3(-W + 0.016, BOARDS + 0.03, W));
        g.boxy(v3(-W, BOARDS - 0.03, -W), v3(W, BOARDS + 0.03, -W + 0.016));
    });
    b.solid("painted night", Support::Shell, |g| {
        let n = 6;
        for i in 0..n {
            for j in 0..n {
                let s = 2.0 * W / n as f32;
                let (x, z) = (-W + s * i as f32, -W + s * j as f32);
                g.mat(Mat::Firmament, [1.0; 3]);
                g.quad(v3(x, SKY, z), v3(x + s, SKY, z), v3(x + s, SKY, z + s), v3(x, SKY, z + s));
            }
        }
        g.mat(Mat::Gilt, shade(props::BRASS, 0.8));
        for k in 1..n {
            let c = -W + 2.0 * W * k as f32 / n as f32;
            let end = if c > WEST { LIP } else { W };
            g.bevel(v3(c - 0.06, SKY - 0.05, -W), v3(c + 0.06, SKY + 0.02, end), 0.015);
            let end = if c > LIP { WEST } else { W };
            g.bevel(v3(-W, SKY - 0.05, c - 0.06), v3(end, SKY + 0.02, c + 0.06), 0.015);
        }
    });

    // ---- Galleries ----
    b.solid("galleries", Support::Fixed, |g| {
        gallery(g, v2(I, -W), v2(W, W), 0.0, 0.5, true);
        gallery(g, v2(-W, -W), v2(-I, W), 0.0, 0.5, true);
        gallery(g, v2(-I, -W), v2(I, -I), 0.0, 0.5, true);
        gallery(g, v2(-I, I), v2(I, W), 0.0, 0.5, true);
        for (a, c) in [(v3(I, 0.0, I), v3(I, 0.0, -I)), (v3(I, 0.0, -I), v3(-I, 0.0, -I)), (v3(-I, 0.0, -I), v3(-I, 0.0, I)), (v3(-I, 0.0, I), v3(I, 0.0, I))] {
            fascia(g, a, c, 0.5);
        }
        for k in 1..=7 {
            let y = upper(k);
            gallery(g, v2(I, -W), v2(W, W + 0.01), y, SLAB, true);
            fascia(g, v3(I, y, if k <= 4 { I } else { W + 0.02 }), v3(I, y, -W), SLAB);
            if k <= 4 {
                gallery(g, v2(-W, I), v2(I, W), y, SLAB, true);
                fascia(g, v3(-W, y, I), v3(I, y, I), SLAB);
            }
        }
    });
    b.solid("galleries below", Support::Fixed, |g| {
        for k in 1..=26 {
            let y = -RH * k as f32;
            for (lo, hi) in [(v2(I, -W), v2(W, W)), (v2(-W, -W), v2(-I, W)), (v2(-I, -W), v2(I, -I)), (v2(-I, I), v2(I, W))] {
                gallery(g, lo, hi, y, SLAB, false);
            }
            if k <= 7 {
                for (a, c) in [(v3(I, y, I), v3(I, y, -I)), (v3(I, y, -I), v3(-I, y, -I)), (v3(-I, y, -I), v3(-I, y, I)), (v3(-I, y, I), v3(I, y, I))] {
                    fascia(g, a, c, SLAB);
                    let n = (v3(a.x, 0.0, a.z) + v3(c.x, 0.0, c.z)).normalize() * 0.12;
                    plain_rail(g, a + n, c + n, if k < 4 { 0.24 } else { 0.48 });
                }
                // Doors, as many as will go.
                for s in 0..4 {
                    let at = side(s, y);
                    g.place(at.p, at.q, |g| for x in [-7.4f32, -2.6, 2.2, 7.0] {
                        g.mat(CREAM.0, CREAM.1);
                        g.boxy(v3(x - 0.61, 0.0, -0.02), v3(x + 0.61, 2.24, 0.03));
                        g.mat(GREEN.0, GREEN.1);
                        g.boxy(v3(x - 0.48, 0.01, 0.0), v3(x + 0.48, 2.10, 0.036));
                    });
                }
            }
        }
    });
    b.solid("gallery rails", Support::Rests, |g| {
        let e = I + 0.12;
        for s in [-1.0f32, 1.0] {
            stacks::railing(g, &[v3(-e, 0.0, s * 1.12), v3(-e, 0.0, s * 5.0), v3(-e, 0.0, s * e), v3(-3.0, 0.0, s * e), v3(3.0, 0.0, s * e), v3(e, 0.0, s * e), v3(e, 0.0, s * 5.0), v3(e, 0.0, s * 1.12)], false);
        }
        for k in 1..=7 {
            let y = upper(k);
            if k <= 4 {
                stacks::railing(g, &[v3(-W + 0.1, y, e), v3(-8.0, y, e), v3(-2.3, y, e), v3(3.4, y, e), v3(e, y, e), v3(e, y, 3.6), v3(e, y, -1.9), v3(e, y, -7.4), v3(e, y, -W + 0.1)], false);
            } else {
                stacks::railing(g, &[v3(e, y, W - 0.1), v3(e, y, 7.6), v3(e, y, 2.6), v3(e, y, -2.6), v3(e, y, -7.6), v3(e, y, -W + 0.1)], false);
            }
        }
    });
    b.solid("shut doors", Support::Fixed, |g| {
        let put = |g: &mut Geo, at: Iso, x: f32| {
            let at = Iso::new(at.point(v3(x, 0.0, 0.0)), at.q);
            g.place(at.p, at.q, |g| shut(g, &plain, CREAM));
        };
        for (k, x) in [(0, -9.0), (0, -3.5), (1, -8.5), (1, 6.5), (2, -7.0), (2, -1.5), (2, 4.0)] {
            put(g, side(k, 0.0), x);
        }
        for k in 1..=7 {
            for x in doors(k) {
                put(g, side(1, upper(k)), x);
            }
            if k <= 4 {
                for x in doors(k + 1) {
                    put(g, side(2, upper(k)), x);
                }
            }
        }
        for (k, frame) in [(0usize, (BROWN, baize)), (1, (DARK, 0.0))] {
            let at = side(k, 0.0);
            let at = Iso::new(at.point(v3(frame.1, 0.0, 0.0)), at.q);
            g.place(at.p, at.q, |g| casing(g, frame.0));
        }
    });
    b.portal("baize", Iso::new(side(0, 0.0).point(v3(baize, 0.0, 0.0)), Quat::IDENTITY), DOORWAY);
    b.portal("chapel", side(1, 0.0), DOORWAY);
    let over = |k: usize, x: f32, text: &'static str| Sign { text, pose: Iso::new(side(k, 0.0).point(v3(x, 2.165, 0.047)), side(k, 0.0).q), w: 1.1, h: 0.105, size: 0.085, ink: GOLD_ON_DARK, ..Default::default() };
    b.a.signs.push(over(1, 0.0, "CHAPEL"));

    // ---- The table in the middle ----
    b.solid("dais", Support::Rests, |g| {
        g.mat(SMOOTH, [0.70, 0.62, 0.52]);
        g.lathe(&[v2(0.8, BOTTOM), v2(0.8, -9.0), v2(0.95, -5.0), v2(1.6, -2.3), v2(2.8, -0.85), v2(3.2, -0.55)], 48);
        g.mat(Mat::Panel, shade(OAK, 0.62));
        g.lathe(&[v2(3.1, -0.55), v2(3.42, -0.50), v2(3.42, -0.10), v2(3.48, -0.05), v2(3.48, 0.0), v2(0.0, 0.0)], 64);
        g.mat(Mat::Gilt, props::BRASS);
        g.lathe(&[v2(3.42, -0.20), v2(3.435, -0.19), v2(3.435, -0.16), v2(3.42, -0.15)], 64);
        ascent::carpet(g, v2(-3.0, -3.0), v2(3.0, 3.0), 0.012, Some(3.0));
        // Two bridges to it.
        for s in [-1.0f32, 1.0] {
            let (a, c) = ((s * 3.25).min(s * (I + 0.02)), (s * 3.25).max(s * (I + 0.02)));
            g.mat(Mat::Panel, shade(OAK, 0.62));
            g.boxy(v3(a, -0.30, -1.2), v3(c, -0.0005, 1.2));
            for z in [-1.0f32, 1.0] {
                // A shallow arch under each side.
                let p: Vec<Vec3> = (0..=12).map(|i| { let t = i as f32 / 12.0; v3(a + (c - a) * t, -0.62 + 0.30 * (PI * t).sin(), z * 1.08) }).collect();
                g.sweep(&[v2(-0.07, -0.09), v2(0.07, -0.09), v2(0.07, 0.09), v2(-0.07, 0.09)], &p, Vec3::Y, false, true);
            }
            g.place(v3((a + c) * 0.5, 0.0, 0.0), Quat::from_rotation_y(FRAC_PI_2), |g| ascent::carpet(g, v2(-0.85, -(c - a) * 0.5 - 0.1), v2(0.85, (c - a) * 0.5 + 0.1), 0.0125, None));
        }
    });
    b.solid("dais rails", Support::Rests, |g| {
        let r = 3.34;
        let open = (1.12f32 / r).asin();
        for s in [-1.0f32, 1.0] {
            let mut p: Vec<Vec3> = (0..=8).map(|k| { let a = open + (PI - 2.0 * open) * k as f32 / 8.0; v3(r * a.cos(), 0.0, s * r * a.sin()) }).collect();
            p.insert(0, v3(I + 0.12 - 0.3, 0.0, s * 1.12));
            p.push(v3(-I - 0.12 + 0.3, 0.0, s * 1.12));
            stacks::railing(g, &p, false);
        }
    });
    let table = 0.0125;
    b.solid("table for seven", Support::Rests, |g| g.at(Vec3::Y * table, |g| {
        round_table(g, 1.30, 0.76);
        tablecloth(g, 1.30, 0.76, 0.30, 24.0);
    }));
    let seat = |k: usize| TAU * k as f32 / 7.0 + 0.45;
    let top = table + 0.766;
    b.solid("dinner for seven", Support::Rests, |g| for k in 0..7 {
        // Each place, looked at by whoever is sitting there.
        let q = Quat::from_rotation_y(seat(k));
        g.place(q * v3(0.0, top, 1.02), q, |g| {
            if k != 0 {
                soup(g, true);
            }
            // The last is for somebody left-handed.
            let hand = if k == 6 { -1.0 } else { 1.0 };
            for (x, i) in [(0.17f32, 0usize), (0.20, 2), (-0.17, 1), (-0.20, 1)] {
                if (k, i) != (0, 0) {
                    g.at(v3(x * hand, 0.0, 0.03), |g| cutlery(g, i));
                }
            }
            g.at(v3(0.15, 0.0, -0.20), |g| glass(g, true));
            g.at(v3(-0.17, 0.0, -0.18), napkin);
            g.at(v3(0.0, 0.0, -0.245), |g| {
                g.mat(Mat::Paper, [0.96, 0.94, 0.88]);
                for s in [-1.0f32, 1.0] {
                    g.place(v3(0.0, 0.026, s * 0.0165), Quat::from_rotation_x(-0.55 * s), |g| g.boxy(v3(-0.080, -0.030, -0.0008), v3(0.080, 0.030, 0.0008)));
                }
            });
        });
    });
    // The first has finished his, once his city is heard again, and been passed
    // what he asked for.
    let q = Quat::from_rotation_y(seat(0));
    let place = Iso::new(q * v3(0.0, top, 1.02), q);
    let mut g = Geo::default();
    soup(&mut g, true);
    g.at(v3(0.17, 0.0, 0.03), |g| cutlery(g, 0));
    part(&mut w, "quay-soup", 0, place, g.mesh, Motion::Here, Drive::While("", crate::watch::VOICE), 1.0, Noise::None);
    let mut g = Geo::default();
    soup(&mut g, false);
    g.place(v3(0.015, 0.028, 0.02), Quat::from_rotation_y(0.7) * Quat::from_rotation_x(-0.42), |g| cutlery(g, 0));
    g.at(v3(0.075, 0.0, -0.165), |g| {
        g.mat(Mat::Gilt, SILVER);
        g.lathe(&[v2(0.0, 0.0), v2(0.024, 0.0), v2(0.026, 0.004), v2(0.012, 0.012), v2(0.026, 0.026), v2(0.030, 0.042), v2(0.027, 0.042), v2(0.022, 0.030), v2(0.0, 0.026)], 20);
        g.mat(Mat::Plaster, [0.96, 0.96, 0.94]);
        g.lathe(&[v2(0.026, 0.036), v2(0.012, 0.043), v2(0.0, 0.045)], 16);
    });
    part(&mut w, "quay-done", 0, place, g.mesh, Motion::Here, Drive::While(crate::watch::VOICE, ""), 1.0, Noise::None);
    for (k, text) in ["ANSELM QUAY", "MEREL ASKE", "OSRIC FENN", "ILSE VARRO", "TOBIAH CRANE", "SABINE HOLT"].into_iter().enumerate() {
        let q = Quat::from_rotation_y(seat(k));
        let at = q * v3(0.0, top + 0.026, 1.02 - 0.245 + 0.0165);
        let q = q * Quat::from_rotation_x(-0.55);
        b.a.signs.push(Sign { text, pose: Iso::new(at + q * Vec3::Z * 0.0014, q), w: 0.15, h: 0.04, size: 0.017, ink: [0.08, 0.05, 0.10], ..Default::default() });
    }
    for k in 0..7 {
        let a = seat(k);
        let q = Quat::from_rotation_y(a + PI);
        // The last chair has been drawn out.
        let r = if k == 6 { 2.02 } else { 1.52 };
        if k == 0 {
            // Somebody gets up from this one, when his city is heard again.
            let mut g = Geo::default();
            ascent::chair(&mut g);
            crate::places::vestibule::part(&mut w, "quay-chair", 0, Iso::new(v3(a.sin() * r, table, a.cos() * r), q), g.mesh, Motion::Slide(q * v3(0.0, 0.0, -0.55)), Drive::Flag(crate::watch::VOICE), 0.8, Noise::Wood);
        } else {
            b.solid("dining chair", Support::Rests, |g| g.place(v3(a.sin() * r, table, a.cos() * r), q, ascent::chair));
        }
        b.a.steam.push(Steam { pos: v3(a.sin() * 1.02, top + 0.07, a.cos() * 1.02), size: 0.08, when: "", until: if k == 0 { crate::watch::VOICE } else { "" } });
    }
    b.solid("candles on the table", Support::Rests, |g| g.at(Vec3::Y * top, |g| {
        g.mat(Mat::Gilt, SILVER);
        g.lathe(&[v2(0.0, 0.0), v2(0.13, 0.0), v2(0.14, 0.015), v2(0.05, 0.04), v2(0.022, 0.10), v2(0.036, 0.20), v2(0.018, 0.30), v2(0.0, 0.31)], 22);
        for k in 0..5 {
            let a = TAU * k as f32 / 5.0;
            let e = v3(0.20 * a.cos(), 0.34, 0.20 * a.sin());
            g.mat(Mat::Gilt, SILVER);
            g.sweep(&ngon(6, 0.008, 0.0), &[v3(0.0, 0.26, 0.0), e * v3(0.5, 0.0, 0.5) + Vec3::Y * 0.22, e], Vec3::Y, false, true);
            g.at(e, |g| { g.lathe(&[v2(0.0, 0.0), v2(0.028, 0.0), v2(0.032, 0.014), v2(0.0, 0.014)], 12); props::candle(g, 0.013, 0.16); });
        }
    }));
    for k in 0..5 {
        let a = TAU * k as f32 / 5.0;
        w.wicks.push(WickDef { part: None, id: format!("dinner-{k}"), area: 0, pos: v3(0.20 * a.cos(), top + 0.34 + 0.174, 0.20 * a.sin()), body: None, fuel: Fuel::Taper, lit: true, shadow: false, mesh: None });
    }
    let empty = v3(seat(6).sin(), 0.0, seat(6).cos());
    b.interact(Interact::new("seventh-place", "Look at the empty chair", Verb::Listen(&[
        "Seven places, and six names. The seventh card has been written on, and scraped, and written on, until the paper gave way.",
        "The chair has been drawn out. The soup is hot, and there is a spoon on the wrong side, for somebody left-handed.",
    ]), empty * 1.0 + Vec3::Y * (top + 0.06), 0.30, 2.6));
    b.interact(Interact::new("place-cards", "Read the place cards", Verb::Read("dinner"), v3(seat(3).sin(), 0.0, seat(3).cos()) * 0.80 + Vec3::Y * (top + 0.05), 0.40, 2.6));
    b.interact(Interact::new("quay-card", "Turn the card over", Verb::Read("quay-card"), v3(seat(0).sin(), 0.0, seat(0).cos()) * 0.78 + Vec3::Y * (top + 0.05), 0.22, 2.6).after(crate::watch::VOICE));
    w.echoes.push(Echo { id: "dinner", area: 0, pos: v3(0.0, 1.3, 0.0), lines: &[
        "\"He said seven o'clock.\"",
        "\"It is seven o'clock. It has been seven o'clock since the fish.\"",
        "\"Sit down, Osric. You are making the soup nervous.\"",
        "\"Whose is the empty one?\"",
        "\"Eat something, Sabine. You won't remember if it was good, but you will have had it.\"",
    ] });

    // ---- The desk ----
    let desk = Iso::yaw(v3(-10.9, 0.0125, 0.0), FRAC_PI_2);
    b.solid("reception desk", Support::Rests, |g| g.place(desk.p, desk.q, |g| {
        let (x, z) = (2.3f32, 0.36f32);
        g.mat(Mat::Panel, shade(OAK, 0.66));
        g.bevel(v3(-x, 0.0, -0.02), v3(x, 0.12, z + 0.05), 0.012);
        g.bevel(v3(-x + 0.03, 0.10, 0.0), v3(x - 0.03, 1.03, z), 0.008);
        for s in [-1.0f32, 1.0] {
            g.bevel(v3((s * x).min(s * (x - 0.34)), 0.0, -0.85), v3((s * x).max(s * (x - 0.34)), 1.03, z), 0.010);
        }
        for k in 0..7 {
            let c = -x + 0.33 + (2.0 * x - 0.66) * k as f32 / 6.0;
            g.mat(Mat::Panel, shade(OAK, 0.88));
            g.bevel(v3(c - 0.26, 0.24, z - 0.01), v3(c + 0.26, 0.90, z + 0.030), 0.018);
            g.mat(Mat::Gilt, shade(props::BRASS, 0.8));
            g.at(v3(c, 0.57, z + 0.034), |g| g.with(Affine3A::from_scale(v3(0.035, 0.035, 0.012)), |g| figures::ball(g, 12)));
        }
        g.mat(Mat::Marble, [0.30, 0.34, 0.31]);
        g.bevel(v3(-x - 0.05, 1.03, -0.12), v3(x + 0.05, 1.085, z + 0.09), 0.014);
        for s in [-1.0f32, 1.0] {
            g.bevel(v3((s * (x + 0.05)).min(s * (x - 0.40)), 1.03, -0.90), v3((s * (x + 0.05)).max(s * (x - 0.40)), 1.085, -0.05), 0.014);
        }
        g.at(v3(-0.35, 1.085, 0.14), |g| g.with(Affine3A::from_scale(Vec3::splat(0.9)), |g| props::open_book(g, 0.62, [0.32, 0.10, 0.09], 15)));
        // The bell, the pen, and a bowl of peppermints.
        g.at(v3(0.62, 1.085, 0.22), |g| {
            g.mat(Mat::Panel, shade(OAK, 0.5));
            g.lathe(&[v2(0.0, 0.0), v2(0.062, 0.0), v2(0.066, 0.012), v2(0.0, 0.014)], 24);
            g.mat(Mat::Gilt, props::BRASS);
            g.lathe(&[v2(0.056, 0.016), v2(0.054, 0.035), v2(0.038, 0.058), v2(0.012, 0.068), v2(0.010, 0.078), v2(0.014, 0.084), v2(0.0, 0.088)], 24);
        });
        g.mat(Mat::Wood, [0.18, 0.10, 0.07]);
        g.bar(v3(0.10, 1.095, 0.10), v3(0.22, 1.095, 0.24), 0.005, 0.004, 6);
        g.at(v3(1.35, 1.085, 0.14), |g| {
            g.mat(Mat::Marble, [0.90, 0.90, 0.92]);
            g.lathe(&[v2(0.0, 0.0), v2(0.05, 0.0), v2(0.10, 0.05), v2(0.095, 0.05), v2(0.05, 0.010), v2(0.0, 0.010)], 24);
            let mut r = Rng::new(3);
            for k in 0..26 {
                let (a, d) = (r.f() * TAU, 0.06 * r.f().sqrt());
                g.mat(Mat::Wax, if k % 3 == 0 { [0.80, 0.30, 0.28] } else { [0.96, 0.95, 0.92] });
                g.at(v3(a.cos() * d, 0.028 + 0.016 * r.f(), a.sin() * d), |g| g.with(Affine3A::from_scale(v3(0.011, 0.007, 0.011)), |g| figures::ball(g, 7)));
            }
        });
    }));
    let mut desk_lamp = Vec3::ZERO;
    let lamp_at = Iso::new(desk.point(v3(-1.75, 1.085, 0.10)), desk.q);
    b.solid("desk lamp", Support::Rests, |g| g.place(lamp_at.p, lamp_at.q, |g| desk_lamp = lamp_at.point(table_lamp(g, [0.62, 0.86, 0.60])))).shadowless = true;
    w.wicks.push(WickDef { part: None, id: "desk-lamp".into(), area: 0, pos: desk_lamp, body: None, fuel: Fuel::Shaded, lit: true, shadow: true, mesh: None });
    b.interact(Interact::new("guest-ledger", "Read the register", Verb::Read("guest-ledger"), desk.point(v3(-0.35, 1.13, 0.14)), 0.34, 2.6));
    let bell = desk.point(v3(0.62, 1.15, 0.22));
    w.meshes.push(Mesh::default());
    w.nodes.push(Node { name: "desk bell", area: 0, pose: Iso::new(bell, desk.q), axis: Vec3::X, mesh: w.meshes.len() - 1, every: 0.0, note: 1568.0, ring: "", when: "", ..Default::default() });
    b.interact(Interact::new("desk-bell", "Ring for attention", Verb::Ring { node: 0, note: 1568.0 }, bell, 0.14, 2.6));
    // What comes of ringing, once nobody is watching for it.
    let tea = Iso::new(desk.point(v3(0.25, 1.0855, 0.17)), desk.q);
    let mut g = Geo::default();
    tray(&mut g);
    g.at(v3(-0.05, 0.013, 0.0), |g| {
        plate(g, 0.080);
        g.mat(Mat::Marble, [0.95, 0.95, 0.93]);
        g.lathe(&[v2(0.0, 0.008), v2(0.024, 0.008), v2(0.030, 0.014), v2(0.042, 0.040), v2(0.044, 0.062), v2(0.041, 0.062), v2(0.038, 0.040), v2(0.024, 0.018), v2(0.0, 0.016)], 22);
        g.mat(Mat::Wax, [0.36, 0.15, 0.05]);
        g.lathe(&[v2(0.0405, 0.054), v2(0.0, 0.0545)], 20);
    });
    g.place(v3(0.11, 0.014, 0.05), Quat::from_rotation_y(-0.5), |g| card(g, 0.12, 0.08));
    part(&mut w, "tea", 0, tea, g.mesh, Motion::Here, Drive::While("tea", ""), 1.0, Noise::None);
    w.rules.push(Rule { flag: "tea", when: vec![When::Flag("rang:desk-bell"), When::Unseen("tea")], text: "Something is set down on the desk behind you, with a small clink.", keeps: true });
    b.a.steam.push(Steam { pos: tea.point(v3(-0.05, 0.075, 0.0)), size: 0.05, when: "tea", until: "" });
    b.interact(Interact::new("tea-card", "Read the card", Verb::Listen(&["A cup of tea, the way you take it. The card says: YOU RANG. WE WERE ALREADY HERE."]), tea.point(v3(0.05, 0.05, 0.0)), 0.18, 2.6).after("tea"));

    // Seven hooks.
    let rack = side(3, 0.0);
    let hook = |k: usize| v3(-1.05 + 0.35 * k as f32, 1.86, 0.075);
    b.solid("key rack", Support::Fixed, |g| g.place(rack.p, rack.q, |g| {
        g.mat(Mat::Panel, shade(OAK, 0.85));
        g.bevel(v3(-1.32, 1.48, 0.0), v3(1.32, 2.12, 0.050), 0.012);
        g.bevel(v3(-1.38, 2.10, 0.0), v3(1.38, 2.18, 0.090), 0.016);
        for k in 0..7 {
            let p = hook(k);
            g.mat(Mat::Gilt, props::BRASS);
            g.sweep(&ngon(6, 0.005, 0.0), &[p.with_z(0.045), p.with_z(0.088), p.with_z(0.088) + Vec3::Y * 0.018], Vec3::X, false, true);
            g.mat(Mat::Paper, [0.92, 0.88, 0.78]);
            g.bevel(v3(p.x - 0.150, 1.555, 0.045), v3(p.x + 0.150, 1.605, 0.054), 0.002);
            if k > 0 {
                g.at(p, |g| g.with(Affine3A::from_scale(Vec3::splat(1.25)), |g| key(g, [props::BRASS, [0.55, 0.62, 0.42], [0.70, 0.55, 0.45], [0.80, 0.86, 0.90], [0.62, 0.45, 0.28], [0.90, 0.88, 0.84], [0.30, 0.28, 0.30]][k])));
            }
        }
    }));
    for (k, text) in ["EXCHANGE", "GREENWOOD", "QUARTER", "GLASSHOUSE", "BELLS", "SALT", "?"].into_iter().enumerate() {
        b.a.signs.push(Sign { text, pose: Iso::new(rack.point(v3(hook(k).x, 1.580, 0.0552)), rack.q), w: 0.28, h: 0.042, size: 0.034, ink: [0.10, 0.06, 0.05], ..Default::default() });
    }
    b.interact(Interact::new("empty-hook", "Look at the empty hook", Verb::Listen(&[
        "Seven hooks and six keys. The hook marked EXCHANGE is wet, and so is the wall under it, and there are drops on the carpet, going away across the bridge.",
        "The drops are salt. They go to the table, and round it, and on.",
    ]), rack.point(hook(0)), 0.22, 3.2));
    // The drops.
    b.ghost("drops", Support::Rests, |g| {
        let mut r = Rng::new(77);
        g.mat(Mat::Iron, [0.05, 0.035, 0.035]);
        let path = [v3(-12.7, 0.0, 1.05), v3(-12.2, 0.0, 2.9), v3(-10.0, 0.0, 2.8), v3(-9.2, 0.0, 0.4), v3(-3.4, 0.0, -0.3), v3(-2.2, 0.0, 1.9), v3(0.3, 0.0, 2.75), v3(2.4, 0.0, 1.6), v3(3.5, 0.0, 0.3), v3(9.0, 0.0, -0.2), v3(12.8, 0.0, 0.05)];
        for s in path.windows(2) {
            let n = (s[0].distance(s[1]) / 0.42) as usize;
            for k in 0..n {
                let p = s[0].lerp(s[1], (k as f32 + r.f() * 0.6) / n as f32) + v3(r.s() * 0.09, 0.0, r.s() * 0.09);
                let q = r.range(0.016, 0.040);
                g.at(p, |g| g.lathe(&[v2(q, 0.0132), v2(q * 0.7, 0.0165), v2(0.0, 0.0172)], 10));
            }
        }
    });
    let board = Iso::new(rack.point(v3(2.55, 1.72, 0.010)), rack.q);
    b.solid("directory", Support::Fixed, |g| g.place(board.p, board.q, |g| {
        frame(g, 0.72, 0.96);
        g.mat(SMOOTH, [0.035, 0.045, 0.040]);
        g.quad(v3(-0.36, -0.48, 0.006), v3(0.36, -0.48, 0.006), v3(0.36, 0.48, 0.006), v3(-0.36, 0.48, 0.006));
    }));
    b.a.signs.push(Sign { text: "THE LODGING", pose: Iso::new(board.point(v3(0.0, 0.37, 0.0075)), board.q), w: 0.66, h: 0.11, size: 0.080, ink: WHITE_ON_FELT, ..Default::default() });
    // White letters pressed into felt.
    for (k, row) in [("UNDERFOOT", "THE WELL"), ("MIDDLE", "DINNER"), ("EAST WALL", "CHAPEL"), ("WEST WALL", "LOUNGE"), ("NORTH WALL", "DANCING"), ("SOUTH WALL", "CLOSED"), ("ROOF", "CITIES")].into_iter().enumerate() {
        for (x, text) in [(-0.165, row.0), (0.165, row.1)] {
            b.a.signs.push(Sign { text, pose: Iso::new(board.point(v3(x, 0.22 - 0.098 * k as f32, 0.0075)), board.q), w: 0.32, h: 0.06, size: 0.040, ink: WHITE_ON_FELT, ..Default::default() });
        }
    }
    b.interact(Interact::new("directory", "Read the directory", Verb::Read("directory"), board.point(v3(0.0, 0.0, 0.02)), 0.46, 3.0));

    // ---- Up the wall ----
    let wall = side(3, 0.0);
    b.solid("carpet up the wall", Support::Fixed, |g| {
        g.place(v3(-10.9, 0.0125, RUNNER), Quat::from_rotation_y(FRAC_PI_2), |g| ascent::carpet(g, v2(-0.80, -2.08), v2(0.80, 0.9), 0.006, None));
        let at = west(0.0, RUNNER);
        g.place(at.p, at.q, |g| {
            ascent::carpet(g, v2(-0.80, -13.0), v2(0.80, -0.02), 0.020, None);
            g.mat(Mat::Gilt, props::BRASS);
            for y in [0.16f32, 1.10] {
                g.bar(v3(-0.86, 0.030, -y), v3(0.86, 0.030, -y), 0.010, 0.010, 7);
            }
        });
    });
    plate_at(&mut w, &mut b, 0, "plate on the wall", Iso::new(wall.point(v3(-RUNNER, 2.35, 0.024)), wall.q), 0.62);
    b.a.signs.push(Sign { text: "UPPER FLOORS\nTHIS WAY UP", pose: Iso::new(wall.point(v3(-RUNNER - 1.75, 1.78, 0.0405)), wall.q), w: 1.15, h: 0.40, size: 0.115, ink: [0.10, 0.06, 0.04], ..Default::default() });
    b.solid("notice by the carpet", Support::Fixed, |g| g.place(wall.p, wall.q, |g| {
        g.mat(SMOOTH, [0.93, 0.90, 0.82]);
        g.bevel(v3(-RUNNER - 2.38, 1.52, 0.0), v3(-RUNNER - 1.12, 2.04, 0.040), 0.010);
        // An arrow, straight up the wall.
        g.mat(Mat::Gilt, props::BRASS);
        let x = -RUNNER - 1.75;
        g.tri(v3(x - 0.09, 2.12, 0.0062), v3(x + 0.09, 2.12, 0.0062), v3(x, 2.30, 0.0062));
    }));

    // ---- The lounge, on the west wall ----
    let stand = |b: &mut AreaBuilder, name: &str, at: Iso, f: &mut dyn FnMut(&mut Geo)| {
        b.solid(name, Support::Fixed, |g| g.place(at.p, at.q, |g| g.at(Vec3::Y * 0.006, |g| f(g))));
    };
    let spin = |at: Iso, a: f32| Iso::new(at.p, at.q * Quat::from_rotation_y(a));
    b.solid("lounge rugs", Support::Fixed, |g| {
        for (y, z, a, t) in [(9.5f32, -3.2f32, 0.0f32, [1.0f32, 0.92, 0.86]), (24.6, -4.6, FRAC_PI_2, [0.70, 0.80, 0.95])] {
            let at = spin(west(y, z), a);
            g.place(at.p, at.q, |g| { ascent::one_rug(g, v2(-2.2, -1.65), v2(2.2, 1.65), 0.022, t); });
        }
    });
    let mut lamps = vec![];
    for (y, z, x) in [(9.5f32, -3.2f32, 0.0f32), (24.6, -4.6, 0.7)] {
        let c = west(y, z);
        for (k, a) in [0.35f32, 2.0, 3.65, 5.1].into_iter().enumerate() {
            let a = a + x;
            let at = Iso::new(c.point(v3(1.28 * a.sin(), 0.022, 1.28 * a.cos())), c.q * Quat::from_rotation_y(a + PI));
            stand(&mut b, "lounge chair", at, &mut |g| ascent::armchair(g));
            let _ = k;
        }
        stand(&mut b, "lounge table", Iso::new(c.point(Vec3::Y * 0.022), c.q), &mut |g| {
            round_table(g, 0.42, 0.56);
            g.at(v3(0.10, 0.56, 0.06), |g| glass(g, false));
            g.at(v3(-0.12, 0.56, -0.05), |g| g.turn(0.7, |g| newspaper(g)));
        });
        let l = Iso::new(c.point(v3(2.45, 0.0, -1.25)), c.q);
        stand(&mut b, "lounge lamp", l, &mut |g| lamps.push(l.point(standard(g, [0.96, 0.76, 0.48]))));
    }
    for (y, z, a) in [(6.0f32, -9.6f32, 0.3f32), (12.0, 8.0, 1.0), (28.5, 5.2, 2.0), (20.0, -11.4, 0.0)] {
        stand(&mut b, "lounge palm", spin(west(y, z), a), &mut |g| palm(g));
    }
    let clock = west(12.6, -11.8);
    stand(&mut b, "lounge clock", clock, &mut |g| longcase(g));
    for (y, z, a) in [(29.6f32, 0.2f32, 0.0f32), (6.4, 1.6, PI)] {
        let l = west(y, z);
        stand(&mut b, "lounge settle", spin(l, a), &mut |g| props::settle(g, 1.9));
        let l = Iso::new(l.point(v3(1.45, 0.0, 0.0)), l.q);
        stand(&mut b, "lounge lamp", l, &mut |g| lamps.push(l.point(standard(g, [0.92, 0.62, 0.50]))));
    }
    plate_at(&mut w, &mut b, 0, "plate in the lounge", Iso::new(v3(-W + 0.008, 21.6, 3.4), side(3, 0.0).q), 0.85);
    b.interact(Interact::new("lounge-paper", "Read the newspaper", Verb::Listen(&["THE WEST WALL. Weather, sideways. Chess problem: White to fall and mate in two. There is an apology for yesterday's edition, which slid off."]), west(9.5, -3.2).point(v3(-0.12, 0.62, -0.05)), 0.24, 2.4));

    // The slate on its post. It begins by facing the desk.
    let mut g = Geo::default();
    g.mat(Mat::Gilt, shade(props::BRASS, 0.75));
    g.lathe(&[v2(0.0, 0.0), v2(0.30, 0.0), v2(0.32, 0.03), v2(0.12, 0.08), v2(0.050, 0.16), v2(0.045, 0.62), v2(0.07, 0.66), v2(0.0, 0.70)], 28);
    g.mat(Mat::Panel, shade(OAK, 0.7));
    let (h, m) = (0.66f32, 1.38f32);
    g.bevel(v3(-h, m - h, -0.05), v3(h, m + h, 0.0), 0.012);
    for (a, c) in [(v3(-h - 0.05, m - h - 0.05, -0.06), v3(h + 0.05, m - h, 0.05)), (v3(-h - 0.05, m + h, -0.06), v3(h + 0.05, m + h + 0.05, 0.05)), (v3(-h - 0.05, m - h, -0.06), v3(-h, m + h, 0.05)), (v3(h, m - h, -0.06), v3(h + 0.05, m + h, 0.05))] {
        g.bevel(a, c, 0.010);
    }
    // Something to push.
    g.mat(Mat::Gilt, props::BRASS);
    for s in [-1.0f32, 1.0] {
        g.bar(v3(s * (h + 0.05), m, 0.0), v3(s * (h + 0.24), m, 0.0), 0.016, 0.016, 9);
        g.at(v3(s * (h + 0.26), m, 0.0), |g| g.with(Affine3A::from_scale(Vec3::splat(0.036)), |g| figures::ball(g, 12)));
    }
    g.mat(Mat::Slate, [0.30, 0.33, 0.38]);
    g.boxy(v3(-h, m - h, -0.002), v3(h, m + h, 0.030));
    let bare = g.mesh.clone();
    g.at(v3(0.0, m, -0.012), |g| rose(g, h * 0.94));
    let slate_at = Iso::new(west(POST.y, POST.z).point(Vec3::Y * 0.006), west(POST.y, POST.z).q);
    let me = part(&mut w, "slate", 0, slate_at, g.mesh, Motion::Step { axis: Vec3::Y, step: FRAC_PI_2 }, Drive::Hand, 1.6, Noise::Wood);
    w.meshes.push(bare);
    w.parts[me].hull = Some(w.meshes.len() - 1);
    w.parts[me].plumb = true;
    w.roses.push(Rose { area: 0, part: Some(me), pose: Iso::new(v3(0.0, m, 0.031), Quat::IDENTITY), r: h });
    b.solid("slate's footplate", Support::Fixed, |g| {
        let at = west(POST.y, POST.z);
        g.place(at.p, at.q, |g| {
            g.mat(Mat::Gilt, shade(props::BRASS, 0.6));
            g.lathe(&[v2(0.62, 0.006), v2(0.62, 0.012), v2(0.56, 0.012), v2(0.56, 0.006)], 48);
        });
    });
    let tag = Iso::new(west(POST.y - 1.05, POST.z).point(v3(0.0, 0.0, 0.0)), west(POST.y, POST.z).q);
    b.solid("slate's notice", Support::Fixed, |g| g.place(tag.p, tag.q, |g| {
        g.mat(Mat::Gilt, shade(props::BRASS, 0.8));
        g.bar(v3(0.0, 0.0, 0.0), v3(0.0, 0.62, 0.0), 0.012, 0.012, 8);
        g.place(v3(0.0, 0.70, 0.0), Quat::from_rotation_x(-0.5), |g| { g.mat(SMOOTH, [0.93, 0.90, 0.82]); g.bevel(v3(-0.24, -0.13, -0.012), v3(0.24, 0.13, 0.0), 0.004); });
    }));
    let face = Quat::from_rotation_x(-0.5);
    b.a.signs.push(Sign { text: "SHOVE TO TURN\nPLEASE LEAVE IT\nAS YOU FOUND IT", pose: Iso::new(tag.point(v3(0.0, 0.70, 0.0) + face * Vec3::Z * 0.0015), tag.q * face), w: 0.44, h: 0.23, size: 0.042, ink: [0.10, 0.06, 0.04], ..Default::default() });

    // ---- Dancing, on the north wall ----
    let mut horn = Vec3::ZERO;
    let gram = spin(north(3.6, 13.0), -0.9);
    stand(&mut b, "gramophone", gram, &mut |g| {
        g.with(Affine3A::from_scale(v3(1.2, 1.15, 1.3)), bedside);
        g.at(v3(0.0, 0.73, 0.0), gramophone);
        horn = gram.point(v3(0.0, 1.6, 0.5));
    });
    w.tunes.push(Tune { area: 0, pos: horn, near: 3.6, wall: 0.0, when: "", until: "gramophone" });
    b.interact(Interact::new("gramophone", "Lift the needle", Verb::Set("gramophone"), gram.point(v3(0.0, 0.97, 0.05)), 0.30, 2.6).until("gramophone"));
    w.rules.push(Rule { flag: "waltz-over", when: vec![When::Flag("gramophone")], text: "The music stops. Something that had been turning in the middle of the floor goes on for two more steps.", keeps: true });
    for k in 0..9 {
        let at = if k < 5 { spin(north(-11.6 + 0.95 * k as f32, 28.6), 0.0) } else { spin(north(7.9, 9.4 + 1.05 * (k - 5) as f32 + if k > 6 { 3.4 } else { 0.0 }), -FRAC_PI_2) };
        stand(&mut b, "gilt chair", at, &mut |g| {
            let first = g.mesh.verts.len();
            ascent::chair(g);
            for v in &mut g.mesh.verts[first..] {
                (v.mat, v.color) = (Mat::Gilt as u32, [235, 190, 110, v.color[3]]);
            }
        });
    }
    b.solid("chalk", Support::Fixed, |g| {
        // Somebody has drawn where the feet go, for a beginner.
        let at = north(-1.2, 16.2);
        g.place(at.p, at.q, |g| {
            g.mat(Mat::Paper, [0.92, 0.90, 0.85]);
            for k in 0..12 {
                let a = TAU * k as f32 / 12.0;
                let r = 2.0 + if k % 3 == 1 { 0.32 } else { 0.0 };
                g.place(v3(r * a.cos(), 0.0065, r * a.sin()), Quat::from_rotation_y(-a + 0.4 * (k % 3) as f32), |g| {
                    for (z, l, q) in [(0.05f32, 0.085f32, 0.044f32), (-0.105, 0.035, 0.032)] {
                        let n = 12;
                        let p = |i: usize| { let t = TAU * i as f32 / n as f32; v3(q * t.sin(), 0.001, z + l * t.cos()) };
                        for i in 0..n {
                            g.tri(v3(0.0, 0.001, z), p(i), p(i + 1));
                        }
                    }
                });
            }
        });
    });
    let l = north(-4.2, 28.4);
    stand(&mut b, "dance floor lamp", l, &mut |g| lamps.push(l.point(standard(g, [0.96, 0.80, 0.56]))));
    let l = north(6.9, 14.6);
    stand(&mut b, "dance floor lamp", l, &mut |g| lamps.push(l.point(standard(g, [0.96, 0.80, 0.56]))));

    // ---- The great stair ----
    let foot = Iso::new(v3(FIRST, SECOND - HALF - RUN, -W + 0.006), turned(Vec3::NEG_X, Vec3::Z, Vec3::Y));
    let mid = -W + 0.006 + CLIMB;
    let next = Iso::new(v3(FIRST + HALF, SECOND, mid), turned(Vec3::Y, Vec3::Z, Vec3::X));
    let high = mid + CLIMB;
    let end = FIRST + HALF + RUN;
    b.solid("great stair", Support::Fixed, |g| {
        g.place(foot.p, foot.q, flight);
        g.place(next.p, next.q, flight);
        for (x, z) in [(FIRST, mid), (end + HALF, high)] {
            // A landing, on a column that stands on the north wall.
            g.mat(Mat::Panel, shade(OAK, 0.62));
            g.bevel(v3(x - HALF, SECOND - HALF, z - 0.34), v3(x + HALF, SECOND + HALF, z), 0.014);
            let at = north(x, SECOND);
            g.place(Vec3::new(x, SECOND, z), at.q, |g| ascent::carpet(g, v2(-0.92, -0.92), v2(0.92, 0.92), 0.006, None));
            g.place(at.p, at.q, |g| {
                let h = z - 0.34 + W;
                g.mat(SMOOTH, [0.74, 0.66, 0.55]);
                g.lathe(&[v2(0.62, 0.0), v2(0.62, 0.25), v2(0.50, 0.32), v2(0.44, 0.45), v2(0.36, 0.60), v2(0.32, h - 0.9), v2(0.40, h - 0.7), v2(0.38, h - 0.6), v2(0.62, h - 0.2), v2(0.78, h - 0.12), v2(0.78, h + 0.01)], 28);
                g.mat(Mat::Gilt, props::BRASS);
                for y in [0.52, h - 0.78] {
                    g.at(Vec3::Y * y, |g| g.lathe(&[v2(0.38, 0.0), v2(0.43, 0.02), v2(0.43, 0.05), v2(0.38, 0.07)], 28));
                }
            });
        }
    });
    b.solid("great stair rails", Support::Fixed, |g| {
        g.place(foot.p, foot.q, flight_rails);
        g.place(next.p, next.q, flight_rails);
        let e = HALF - 0.09;
        let q = north(0.0, 0.0).q;
        let c = v3(FIRST, SECOND, mid);
        g.place(c, q, |g| stacks::railing(g, &[v3(-e, 0.0, e), v3(-e, 0.0, -e), v3(e, 0.0, -e)], false));
        // The last side of the last landing has no rail. It is the way on.
        let c = v3(end + HALF, SECOND, high);
        g.place(c, q, |g| stacks::railing(g, &[v3(-e, 0.0, e), v3(e, 0.0, e), v3(e, 0.0, -e)], false));
    });
    b.interact(Interact::new("no-rail", "Look over the edge", Verb::Listen(&["There is no rail on this side. There are four holes where one was, and a brass plate: MIND THE CEILING."]), v3(end + HALF, SECOND + HALF - 0.02, high + 0.02), 0.30, 2.6));

    // ---- The underside of the roof ----
    b.solid("gallery under the roof", Support::Hangs, |g| {
        let at = under(0.0, 0.0);
        g.place(at.p, at.q, |g| {
            // Seen from there: x as it is, and the well at +z of the wall.
            boards(g, v2(WEST, -W), v2(W, -LIP), 0.004, shade(OAK, 0.80));
            g.place(v3(1.2, 0.0, -11.3), Quat::from_rotation_y(FRAC_PI_2), |g| ascent::carpet(g, v2(-0.95, -7.6), v2(0.95, 7.6), 0.014, None));
            g.mat(Mat::Panel, shade(OAK, 0.66));
            g.bevel(v3(WEST - 0.06, -0.20, -LIP - 0.10), v3(W, 0.02, -LIP + 0.06), 0.02);
            g.bevel(v3(WEST - 0.06, -0.20, -W), v3(WEST + 0.10, 0.02, -LIP + 0.06), 0.02);
            let e = LIP + 0.16;
            stacks::railing(g, &[v3(WEST + 0.14, 0.018, -W + 0.12), v3(WEST + 0.14, 0.018, -e), v3(-2.2, 0.018, -e), v3(2.0, 0.018, -e), v3(6.2, 0.018, -e), v3(10.0, 0.018, -e), v3(W - 0.12, 0.018, -e)], false);
        });
    });
    let paints: [Tint; 7] = [[0.10, 0.22, 0.26], [0.16, 0.30, 0.13], [0.42, 0.34, 0.27], [0.74, 0.78, 0.76], [0.34, 0.20, 0.12], [0.86, 0.84, 0.82], [0.24, 0.23, 0.23]];
    b.solid("doors to the cities", Support::Fixed, |g| {
        for (k, paint) in paints.into_iter().enumerate() {
            let at = under(DOOR_X + 2.1 * k as f32, W);
            g.place(at.p, at.q, |g| if k == 0 { casing(g, BROWN) } else { shut(g, &leaf((SMOOTH, paint)), BROWN) });
        }
    });
    for (k, (text, id)) in DOORS.into_iter().enumerate() {
        let at = under(DOOR_X + 2.1 * k as f32, W);
        if !text.is_empty() {
            b.a.signs.push(Sign { text, pose: Iso::new(at.point(v3(0.0, 2.165, 0.0465)), at.q), w: 1.16, h: 0.10, size: 0.078, ink: GOLD_ON_DARK, ..Default::default() });
        }
        let lines: &'static [&'static str] = match k {
            1 => &["Locked. Something green has come under the door and got as far as the carpet."],
            2 => &["Locked. You hear a chair fall over on the other side, and then, after a while, land."],
            3 => &["Locked. There is daylight in the keyhole. Your hand on the door has no shadow."],
            4 => &["Locked. On the other side, a great many people are not making a sound."],
            5 => &["Locked, and crusted white round the hinges. Locked. You had already tried it."],
            _ => &["There was a name over this one. The paint is newer where it was. The door is locked, and there is no keyhole."],
        };
        if k > 0 {
            b.interact(Interact::on_door(id, "Try the door", Verb::Listen(lines), &at));
        }
    }
    let way = under(DOOR_X, W);
    b.portal("exchange", way, DOORWAY);
    b.interact(Interact::on_door("exchange-shut", "Try the door", Verb::Listen(&[
        "Locked. There is water coming from under it, and running up the wall. Up is the wrong word. It runs towards the desk.",
        "The key has a hook of its own, downstairs. The hook is empty.",
    ]), &way).until("exchange-key"));
    b.interact(Interact::on_door("exchange-open", "Unlock the door", Verb::Set("exchange-door"), &way).after("exchange-key").until("exchange-door"));
    // The plate up here has been put away under a sheet.
    let plate = v3(end + HALF, UNDER - 0.006, high + 2.0);
    plate_at(&mut w, &mut b, 0, "plate under the roof", Iso::new(plate, Quat::from_rotation_x(FRAC_PI_2)), 0.80);
    let half = glam::Vec2::new(1.0, 1.0);
    let sheet = part(&mut w, "dust-sheet", 0, Iso::new(plate - Vec3::Y * 0.125, Quat::from_rotation_x(FRAC_PI_2)), gothic::hanging(half.x, half.y, 3.0, Weave { mat: Mat::Cloth, tint: WHITE, trim: [0.80, 0.78, 0.72] }), Motion::Burn { half }, Drive::Heat, 0.16, Noise::None);
    w.meshes.push(gothic::hanging_hull(half.x, half.y));
    w.parts[sheet].hull = Some(w.meshes.len() - 1);
    b.interact(Interact::new("sheet", "Look at the sheet", Verb::Listen(&["A dust sheet, tucked in at the corners. There is something round and flat underneath, and a scorch on one edge where somebody has tried this before."]), plate - Vec3::Y * 0.13, 0.7, 12.5).until("sheet-gone"));
    w.rules.push(Rule { flag: "sheet-gone", when: vec![When::At("dust-sheet", 1.0)], text: "Slate, and brass. The roof has a floor to it.", keeps: true });
    for (k, x) in [(0usize, -2.0f32), (1, 4.6)] {
        let l = under(x, 9.0);
        stand(&mut b, "lamp under the roof", l, &mut |g| lamps.push(l.point(standard(g, [0.96, 0.78, 0.52]))));
        let c = spin(under(x + 1.0, 8.6), PI + 0.3 * k as f32);
        stand(&mut b, "chair under the roof", c, &mut |g| ascent::armchair(g));
    }

    // ---- Light ----
    let hang = v3(1.6, 15.4, -1.4);
    let mut flames = vec![];
    b.solid("chandelier", Support::Hangs, |g| {
        g.at(hang, |g| flames = chandelier(g));
        g.mat(Mat::Bronze, [0.62, 0.50, 0.34]);
        gothic::chain(g, v3(hang.x, SKY, hang.z), hang + Vec3::Y * 0.84, 0.0, 0.10);
    });
    b.a.lights.push(Light { pos: hang - Vec3::Y * 1.5, color: v3(1.0, 0.66, 0.34) * 34.0, radius: 30.0, shadow: true, flicker: 0.015 });
    b.a.lights.push(Light { pos: hang + v3(-1.6, 3.4, 1.8), color: v3(1.0, 0.68, 0.38) * 24.0, radius: 30.0, shadow: false, flicker: 0.015 });
    for p in lamps {
        b.a.lights.push(Light { pos: p, color: v3(1.0, 0.64, 0.32) * 3.4, radius: 9.0, shadow: false, flicker: 0.01 });
    }
    let mut lit = vec![];
    b.solid("reception lamps", Support::Fixed, |g| for (k, x) in [(0usize, -6.3f32), (0, 1.5), (0, 9.3), (1, -4.4), (1, 3.3), (1, 10.4), (2, -9.8), (2, 1.3), (2, 7.2), (3, -9.9), (3, 3.6), (3, 9.6)] {
        let at = side(k, 0.0);
        let at = Iso::new(at.point(v3(x, 1.95, 0.004)), at.q);
        g.place(at.p, at.q, |g| lit.push(at.point(wall_lamp(g))));
    }).shadowless = true;
    for (n, p) in lit.into_iter().enumerate() {
        w.wicks.push(WickDef { part: None, id: format!("reception-{n}"), area: 0, pos: p, body: None, fuel: Fuel::Lamp, lit: true, shadow: matches!(n, 1 | 4 | 7), mesh: None });
    }
    b.solid("gallery lamps", Support::Fixed, |g| for k in 1..=7 {
        // Half way between one door and the next.
        for (s, xs) in [(1usize, [doors(k)[0], doors(k)[3]]), (2, [doors(k + 1)[1], doors(k + 1)[3]])] {
            if s == 2 && k > 4 {
                continue;
            }
            for x in xs {
                let at = side(s, upper(k));
                let at = Iso::new(at.point(v3(x + 2.35, 1.95, 0.004)), at.q);
                g.place(at.p, at.q, |g| {
                    let f = wall_lamp(g);
                    g.mat(Mat::Glow, [1.0, 0.72, 0.36]);
                    g.at(f, |g| g.with(Affine3A::from_scale(v3(0.02, 0.05, 0.02)), |g| figures::ball(g, 7)));
                    b_light(&mut flames, at.point(f + Vec3::Z * 0.2));
                });
            }
        }
    });
    // Those are all behind the chandelier's own in the list.
    for p in flames.drain(22..) {
        b.a.lights.push(Light { pos: p, color: v3(1.0, 0.62, 0.30) * 2.3, radius: 7.5, shadow: false, flicker: 0.02 });
    }
    // Down the well they come on one floor after another.
    for k in 1..=26usize {
        let y = -RH * k as f32 + 2.1;
        let flag = if k == 1 { "" } else { WELL[((k - 2) / 2).min(11)] };
        for s in 0..4 {
            for x in [-5.0f32, 4.6] {
                b.a.beacons.push(Beacon { flag, pos: side(s, y).point(v3(x, 0.0, 0.35)), size: 0.20 + 0.012 * k as f32, color: v3(1.0, 0.60, 0.26) * if k < 8 { 1.0 } else { 1.6 }, reach: if k <= 7 && (x < 0.0) { 9.0 } else { 0.0 } });
            }
        }
    }
    for (k, flag) in WELL.into_iter().enumerate() {
        w.rules.push(Rule { flag, when: vec![When::Since("exchange-door", 0.6 + 0.55 * k as f32)], text: if k == 0 { "A lamp comes on, a long way over your head. Then the ones beyond it." } else { "" }, keeps: true });
    }

    // ---- Ways, and things said on the way ----
    b.opening("from the service stair", &[v3(baize, 0.0, -W - 0.9), v3(baize, 0.0, -W + 1.0), v3(baize, 0.0, -11.0)]);
    b.opening("over the bridges", &[v3(-I - 1.0, 0.0, 0.0), v3(-3.0, 0.0, 0.2), v3(-0.4, 0.0, 2.75), v3(3.0, 0.0, 0.4), v3(I + 1.0, 0.0, 0.0)]);
    b.opening("round reception", &[v3(baize, 0.0, -11.0), v3(-10.0, 0.0, -11.0), v3(-9.9, 0.0, 0.0), v3(-10.0, 0.0, 11.0), v3(11.0, 0.0, 11.0), v3(11.0, 0.0, -11.0), v3(baize, 0.0, -11.0)]);
    b.opening("behind the desk", &[v3(-10.0, 0.0, 3.4), v3(-12.2, 0.0, 3.2), v3(-12.2, 0.0, -2.0)]);
    b.opening("to the chapel", &[v3(11.0, 0.0, 0.0), v3(W - 0.6, 0.0, 0.0), v3(W + 1.4, 0.0, 0.0)]);
    let wx = -W + 0.006;
    b.opening_up("up the carpet", Vec3::X, &[v3(wx, 0.9, RUNNER), v3(wx, 5.2, RUNNER), v3(wx, 11.0, 5.4), v3(wx, 14.4, 5.4), v3(wx, 19.0, 0.4), v3(wx, 22.0, -1.0), v3(wx, 27.0, 1.0)]);
    let nz = -W + 0.006;
    b.opening_up("across the dance floor", Vec3::Z, &[v3(-11.5, 17.0, nz), v3(-9.85, 14.4, nz), v3(-9.85, 9.0, nz), v3(FIRST, 9.0, nz), v3(FIRST, SECOND - HALF - RUN + 0.6, nz)]);
    b.opening_up("up the first flight", Vec3::Z, &[v3(FIRST, SECOND - HALF - RUN - 0.6, nz), v3(FIRST, SECOND, mid)]);
    b.opening_up("up the second flight", Vec3::Z, &[v3(FIRST, SECOND, mid), v3(end + HALF, SECOND, high)]);
    b.opening_up("along the roof", Vec3::NEG_Y, &[v3(7.4, UNDER, 11.2), v3(DOOR_X, UNDER, 11.2), v3(DOOR_X, UNDER, W - 0.6), v3(DOOR_X, UNDER, W + 1.4)]);
    let trig = |id, center, half, text| Trigger { id, center, half, text, checkpoint: true };
    b.a.triggers.push(trig("atrium", v3(baize, 1.0, -11.4), v3(1.6, 1.6, 1.6), "You had expected a lobby. There is a floor, with a desk on it. Then there are the other floors."));
    b.a.triggers.push(trig("lounge", v3(-W + 1.0, 8.0, 0.0), v3(1.5, 3.0, W), "The armchairs were on the wall. Now the desk is."));
    b.a.triggers.push(trig("dance-floor", v3(-4.0, 16.0, -W + 1.0), v3(9.0, 12.0, 1.4), "Parquet, just waxed. The stair goes up from here, and it does not mind which way you mean."));
    b.a.triggers.push(trig("under-roof", v3(3.0, UNDER - 1.0, 10.0), v3(10.0, 1.6, 3.4), "Everything you have walked on today is hanging over your head."));
    b.a.triggers.push(trig("painted-night", v3(0.0, SKY - 1.0, -4.0), v3(W, 1.2, 10.0), "You are standing on a painted night. The gallery with the doors is a little higher than you can climb."));
    b.a.spawn = Iso::yaw(v3(baize, 0.02, -11.4), PI);
    w.areas.push(b.finish());
    w
}

fn b_light(v: &mut Vec<Vec3>, p: Vec3) {
    v.push(p);
}
