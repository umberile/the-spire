//! The well on the Green, and what it is a well into: a street of the next city
//! along, which has sold its ground. From underneath it hangs over the stars
//! with its lights on. From inside it is a street, and very well kept.

use super::green::{board, WELL};
use super::houses;
use super::kit::COPING;
use crate::geo::*;
use crate::level::*;
use crate::places::ascent;
use crate::places::exchange::town::{cut, window, IRON};
use crate::places::figures::ball;
use crate::places::gothic::{shade, Tint};
use crate::places::lodging::fittings::plate_at;
use crate::places::props::BRASS;
use crate::places::vestibule::part;
use crate::rng::{mix, Rng};
use crate::world::World;
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Half across the opening, and how far down it is from the grass.
const R: f32 = 0.70;
const DEPTH: f32 = 5.0;
/// Which way the steps up to it face: towards where the basket comes down.
const FRONT: f32 = 2.23;
/// The way through, a square hatch lying flat.
const MOUTH: Hole = Hole { x: 0.0, w: R * 2.0, sill: 0.0, spring: R * 2.0, rise: 0.0 };

/// The hole there has to be in the grass for it.
pub fn hole() -> (Vec2, Vec2) {
    let c = v2(WELL.x, WELL.z);
    (c - 0.705, c + 0.705)
}

pub fn head() -> Iso {
    Iso::new(WELL, Quat::from_rotation_y(FRONT))
}

/// The well-head, its lid, and the shaft.
pub fn build(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let at = head();
    b.solid("well", Support::Fixed, |g| g.place(at.p, at.q, |g| {
        g.mat(Mat::Rubble, [0.80, 0.74, 0.62]);
        g.lathe(&[v2(1.02, -0.2), v2(1.0, 0.72), v2(0.72, 0.72), v2(0.72, -1.0)], 30);
        g.mat(Mat::Carved, COPING);
        g.lathe(&[v2(1.08, 0.70), v2(1.08, 0.80), v2(1.04, 0.84), v2(0.72, 0.84), v2(0.70, 0.80), v2(0.70, 0.70)], 30);
        for k in 0..4 {
            let (y, z) = (0.21 * (4 - k) as f32, 0.98 + 0.29 * k as f32);
            g.bevel(v3(-0.56, -0.15, z - 0.10), v3(0.56, y, z + 0.29), 0.012);
        }
        g.mat(Mat::Wood, houses::BEAM);
        for s in [-1.0f32, 1.0] {
            g.bevel(v3(s * 1.0 - 0.08, 0.80, -0.08), v3(s * 1.0 + 0.08, 3.68, 0.08), 0.015);
            // What carries the eaves.
            g.bevel(v3(s * 1.0 - 0.055, 2.90, -0.88), v3(s * 1.0 + 0.055, 3.01, 0.88), 0.012);
            g.bar(v3(s * 0.98, 2.35, 0.0), v3(s * 0.55, 2.98, 0.0), 0.04, 0.04, 6);
        }
        g.bar(v3(-1.02, 2.80, 0.0), v3(1.02, 2.80, 0.0), 0.07, 0.07, 12);
        g.mat(Mat::Leather, [0.60, 0.50, 0.32]);
        for k in 0..9 {
            let ring: Vec<Vec3> = (0..14).map(|i| { let a = TAU * i as f32 / 14.0; v3(-0.20 + 0.034 * k as f32, 2.80 + 0.084 * a.cos(), 0.084 * a.sin()) }).collect();
            g.sweep(&ngon(5, 0.016, 0.0), &ring, Vec3::X, true, false);
        }
        houses::roof(g, -1.05, 1.05, -0.85, 0.85, 3.02, 0.80, 0.22, houses::TILE, 99);
    }));
    b.solid("shaft", Support::Fixed, |g| g.place(at.p, at.q, |g| {
        g.mat(Mat::Rubble, [0.46, 0.47, 0.42]);
        // Round as far as the mason's patience went, and square after that.
        let n = 32;
        for k in 0..n {
            let on = |k: usize| {
                let a = TAU * k as f32 / n as f32;
                let d = Vec2::from_angle(a);
                (d * 0.72, d * (R + 0.02) / d.abs().max_element())
            };
            let ((a, b), (c, d)) = (on(k), on(k + 1));
            let p = |q: Vec2| v3(q.x, -0.98, q.y);
            g.quad(p(a), p(b), p(d), p(c));
        }
        for k in 0..4 {
            g.place(Vec3::ZERO, Quat::from_rotation_y(FRAC_PI_2 * k as f32), |g| {
                g.quad(v3(-R, -DEPTH, -R), v3(R, -DEPTH, -R), v3(R, -0.97, -R), v3(-R, -0.97, -R));
            });
        }
        g.mat(Mat::Iron, shade(IRON, 0.7));
        for k in 0..12 {
            let y = -0.40 - 0.38 * k as f32;
            if k == 7 {
                continue;
            }
            g.sweep(&ngon(6, 0.012, 0.0), &[v3(-0.17, y, -R - 0.03), v3(-0.17, y - 0.02, -R + 0.09), v3(0.17, y - 0.02, -R + 0.09), v3(0.17, y, -R - 0.03)], Vec3::Y, false, true);
        }
    }));
    let down = Iso::new(at.point(v3(0.0, -DEPTH, R)), at.q * Quat::from_rotation_x(-FRAC_PI_2));
    b.portal("well", down, MOUTH);

    // Nobody's business until evening.
    let mut g = Geo::default();
    let mut r = Rng::new(88);
    for k in 0..7 {
        let x = -0.80 + 0.229 * k as f32;
        g.mat(Mat::Wood, shade([0.50, 0.42, 0.32], r.range(0.75, 1.05)));
        g.bevel(v3(x + 0.004, 0.0, 0.02 + 0.02 * r.f()), v3(x + 0.225, 0.045, 1.76 - 0.03 * r.f()), 0.005);
    }
    g.mat(Mat::Iron, IRON);
    for x in [-0.55f32, 0.55] {
        g.boxy(v3(x - 0.035, 0.044, -0.03), v3(x + 0.035, 0.056, 1.45));
        g.bar(v3(x - 0.06, 0.02, 0.0), v3(x + 0.06, 0.02, 0.0), 0.022, 0.022, 8);
    }
    let hinge = Iso::new(at.point(v3(0.0, 0.842, -0.90)), at.q);
    let lid = part(w, "well-lid", area, hinge, g.mesh, Motion::Turn { axis: Vec3::X, angle: -1.68 }, Drive::Flag("well-open"), 0.45, Noise::Wood);
    let top = Quat::from_mat3(&Mat3::from_cols(Vec3::X, Vec3::NEG_Z, Vec3::Y));
    let under = Quat::from_mat3(&Mat3::from_cols(Vec3::X, Vec3::Z, Vec3::NEG_Y));
    b.a.signs.push(Sign { text: "SHUT\nuntil evening", pose: Iso::new(v3(0.0, 0.0462, 0.95), top), w: 0.92, h: 0.42, size: 0.14, ink: [0.70, 0.66, 0.56], on: Some(lid), ..Default::default() });
    b.a.signs.push(Sign { text: "INVERTED QUARTER\nby well\n\nOne at a time.\nFeet first, for what good\nit will do you.", pose: Iso::new(v3(0.0, -0.0012, 0.98), under), w: 1.36, h: 1.0, size: 0.115, ink: [0.80, 0.76, 0.66], on: Some(lid), ..Default::default() });
    b.interact(Interact::new("well", "Listen at the well", Verb::Listen(&["Nailed down, a long time ago. With an ear to it you can hear a street: shoes, a door, and somebody practising the piano. It all sounds as if it were being done by people standing on their heads."]), at.point(v3(0.0, 0.92, 0.0)), 0.62, 2.6).until("well-open"));
    w.rules.push(Rule { flag: "well-open", when: vec![When::Since("landed", 11.0)], text: "Over by the houses somebody has taken the lid off the well. There is a light on at the bottom.", keeps: true });
    b.a.beacons.push(Beacon { flag: "well-open", pos: at.point(v3(0.0, -3.6, 0.0)), size: 0.0, color: v3(1.0, 0.74, 0.42) * 0.55, reach: 8.0 });
    b.a.zones.push(Zone { name: "down the well", center: WELL - Vec3::Y * 2.4, half: v3(0.72, 2.6, 0.72), yaw: FRONT, sky: 0.12, echo: 0.65, fill: Vec3::ZERO, soft: 0.8, hush: 0.4 });
}

/// The paving is this thick, and the roof they have put over their end of the
/// well is this far from it.
const SLAB: f32 = 0.60;
const ROOF: f32 = 3.80;
pub const LEDGE: f32 = -SLAB - ROOF;
/// The far end of that roof, the plate in the paving, and the gate.
const LIP: f32 = -5.2;
pub const PLUMB: f32 = -3.95;
pub const GATE: f32 = -27.0;
/// Where the plates of it leave off and the bars begin.
const OPEN: f32 = -1.15;
/// Half the road, and half from house to house.
const ROAD: f32 = 2.9;
const WIDE: f32 = 4.7;
const NEAR: f32 = 8.6;
const AWAY: f32 = -92.0;
const KERB: f32 = 0.12;

/// Their way up. Everything in the street is laid out in this.
fn turned() -> Iso {
    Iso::new(v3(0.0, -SLAB, 0.0), Quat::from_rotation_z(PI))
}

const STONES: [Tint; 5] = [[0.58, 0.57, 0.53], [0.50, 0.50, 0.50], [0.62, 0.58, 0.50], [0.44, 0.46, 0.48], [0.56, 0.52, 0.47]];
const PAINTS: [Tint; 6] = [[0.030, 0.034, 0.040], [0.16, 0.030, 0.028], [0.030, 0.075, 0.055], [0.030, 0.050, 0.105], [0.15, 0.115, 0.035], [0.075, 0.035, 0.075]];

/// What there is to see on a blind, in the window's own size, standing on the
/// sill. They keep their furniture on the ceiling.
#[derive(Clone, Copy, PartialEq)]
enum Shade {
    Reader,
    Cat,
    Lamp,
    Pot,
    Watcher,
}

fn shadow(g: &mut Geo, s: Shade) {
    g.mat(Mat::Ash, [0.012, 0.010, 0.010]);
    let round = |g: &mut Geo, c: Vec2, r: Vec2| {
        let o: Vec<Vec2> = (0..18).map(|k| c + Vec2::from_angle(TAU * k as f32 / 18.0) * r).collect();
        cut(g, &o, 0.0, 0.004);
    };
    let block = |g: &mut Geo, p: [Vec2; 4]| cut(g, &p, 0.0, 0.0044);
    match s {
        Shade::Reader => {
            // The chair, the reader, and the book.
            slices(g, 0.0, &[(0.0, -0.40, -0.27), (0.60, -0.45, -0.30), (0.88, -0.48, -0.33), (0.95, -0.46, -0.36)]);
            slices(g, 0.0004, &[(0.0, -0.34, 0.31), (0.20, -0.33, 0.33), (0.29, -0.32, 0.30), (0.34, -0.31, 0.10), (0.44, -0.30, 0.02), (0.55, -0.30, -0.02), (0.62, -0.28, -0.05), (0.655, -0.22, -0.09), (0.70, -0.20, -0.10), (0.735, -0.215, -0.055), (0.77, -0.23, -0.045), (0.80, -0.235, -0.028), (0.825, -0.235, -0.045), (0.87, -0.225, -0.050), (0.905, -0.195, -0.075), (0.925, -0.155, -0.11)]);
            block(g, [v2(-0.12, 0.42), v2(0.17, 0.41), v2(0.17, 0.46), v2(-0.12, 0.54)]);
            block(g, [v2(0.13, 0.42), v2(0.165, 0.41), v2(0.285, 0.62), v2(0.25, 0.635)]);
            block(g, [v2(0.10, 0.44), v2(0.135, 0.42), v2(0.16, 0.655), v2(0.125, 0.66)]);
        }
        Shade::Cat => {
            round(g, v2(0.0, 0.16), v2(0.13, 0.17));
            round(g, v2(0.03, 0.36), v2(0.082, 0.072));
            for x in [-0.03f32, 0.085] {
                cut(g, &[v2(x - 0.028, 0.39), v2(x + 0.028, 0.39), v2(x, 0.475)], 0.0, 0.0044);
            }
            g.sweep(&ngon(5, 0.016, 0.0), &[v3(-0.10, 0.03, 0.008), v3(-0.26, 0.04, 0.008), v3(-0.31, 0.13, 0.008), v3(-0.27, 0.20, 0.008)], Vec3::Z, false, true);
        }
        Shade::Lamp => {
            block(g, [v2(-0.42, 0.0), v2(0.42, 0.0), v2(0.42, 0.035), v2(-0.42, 0.035)]);
            block(g, [v2(-0.012, 0.03), v2(0.012, 0.03), v2(0.012, 0.36), v2(-0.012, 0.36)]);
            round(g, v2(0.0, 0.12), v2(0.055, 0.085));
            block(g, [v2(-0.17, 0.34), v2(0.17, 0.34), v2(0.09, 0.56), v2(-0.09, 0.56)]);
        }
        Shade::Pot => {
            block(g, [v2(-0.075, 0.0), v2(0.075, 0.0), v2(0.10, 0.17), v2(-0.10, 0.17)]);
            for k in 0..7 {
                let a = 0.55 + 0.34 * k as f32;
                let d = Vec2::from_angle(a);
                let l = 0.34 + 0.08 * (k % 3) as f32;
                cut(g, &[v2(0.0, 0.15), v2(0.0, 0.15) + d * l * 0.5 + d.perp() * -0.035, v2(0.0, 0.15) + d * l, v2(0.0, 0.15) + d * l * 0.5 + d.perp() * 0.035], 0.0, 0.004 + 0.0002 * k as f32);
            }
        }
        // Quite still, and looking at the well.
        Shade::Watcher => {
            let half = [(0.0f32, 0.235f32), (0.30, 0.225), (0.46, 0.228), (0.545, 0.215), (0.595, 0.175), (0.63, 0.105), (0.66, 0.058), (0.70, 0.050), (0.73, 0.062), (0.77, 0.082), (0.83, 0.094), (0.89, 0.090), (0.935, 0.070), (0.965, 0.038), (0.975, 0.012)];
            slices(g, 0.0, &half.map(|(y, x)| (y, -x, x)));
        }
    }
}

/// A shape cut out of card, told from the bottom up: height, left, right.
fn slices(g: &mut Geo, z: f32, s: &[(f32, f32, f32)]) {
    for p in s.windows(2) {
        let (a, b) = (p[0], p[1]);
        g.quad(v3(a.1, a.0, z + 0.004), v3(a.2, a.0, z + 0.004), v3(b.2, b.0, z + 0.004), v3(b.1, b.0, z + 0.004));
    }
}

struct House {
    /// Middle of its front along the street.
    z: f32,
    w: f32,
    floors: usize,
    /// Which opening on the ground floor is the door.
    door: usize,
    stone: Tint,
    paint: Tint,
}

const TALL: f32 = 3.30;
const STOREY: f32 = 3.05;

impl House {
    fn cols(&self) -> usize {
        ((self.w - 0.5) / 1.8).round().max(2.0) as usize
    }
    fn x(&self, i: usize) -> f32 {
        -self.w * 0.5 + 0.45 + (self.w - 0.9) * (i as f32 + 0.5) / self.cols() as f32
    }
    fn h(&self) -> f32 {
        TALL + STOREY * self.floors as f32 + 0.5
    }
    /// Its face on z = 0, looking +z. `near` ones have more to them.
    fn build(&self, g: &mut Geo, r: &mut Rng, near: bool, blinds: &[(usize, usize, Shade)]) {
        const T: f32 = 0.34;
        let (x, h) = (self.w * 0.5, self.h());
        let mut holes = vec![];
        for i in 0..self.cols() {
            holes.push(if i == self.door { Hole { x: self.x(i), w: 1.10, sill: 0.34, spring: 2.44, rise: 1.0 } } else { Hole { x: self.x(i), w: 1.04, sill: 0.95, spring: 2.75, rise: 0.0 } });
            for f in 0..self.floors {
                let y = TALL + 0.55 + STOREY * f as f32;
                holes.push(Hole { x: self.x(i), w: 1.0, sill: y, spring: y + 1.80 - 0.22 * f as f32, rise: 0.0 });
            }
        }
        g.mat(Mat::Ashlar, self.stone);
        g.at(v3(0.0, 0.0, -T * 0.5), |g| g.front(-x, x, -0.02, h, T, &holes));
        g.boxy(v3(-x, -0.02, -7.0), v3(-x + 0.3, h, -T + 0.01));
        g.boxy(v3(x - 0.3, -0.02, -7.0), v3(x, h, -T + 0.01));
        g.boxy(v3(-x + 0.3, -0.02, -7.0), v3(x - 0.3, h, -6.7));
        g.mat(Mat::Ash, [0.018, 0.018, 0.022]);
        g.quad(v3(-x, 0.0, -T - 0.3), v3(x, 0.0, -T - 0.3), v3(x, h, -T - 0.3), v3(-x, h, -T - 0.3));
        // Mouldings: over the ground floor, under the parapet, and on top of it.
        g.mat(Mat::Carved, shade(self.stone, 1.12));
        for (y, tall, out) in [(TALL, 0.16, 0.07), (h - 0.52, 0.12, 0.10), (h - 0.40, 0.10, 0.20), (h - 0.02, 0.10, 0.09)] {
            g.bevel(v3(-x + 0.004, y, -T * 0.9), v3(x - 0.004, y + tall, out), 0.02);
        }
        // The roof, which is low, and the stacks.
        g.mat(Mat::Slate, [0.26, 0.28, 0.31]);
        let (a, m) = (h + 0.02, h + 1.5);
        g.quad(v3(-x, a, -T), v3(x, a, -T), v3(x, m, -3.5), v3(-x, m, -3.5));
        g.quad(v3(x, a, -7.0), v3(-x, a, -7.0), v3(-x, m, -3.5), v3(x, m, -3.5));
        g.mat(Mat::Ashlar, shade(self.stone, 0.8));
        for s in [-1.0f32, 1.0] {
            g.tri(v3(s * x, a, -T), v3(s * x, a, -7.0), v3(s * x, m, -3.5));
            g.tri(v3(s * x, a, -7.0), v3(s * x, a, -T), v3(s * x, m, -3.5));
        }
        g.bevel(v3(x - 0.62, h - 0.2, -4.4), v3(x - 0.02, m + 1.1, -2.7), 0.02);
        g.mat(Mat::Tile, [0.62, 0.36, 0.24]);
        for k in 0..4 {
            g.at(v3(x - 0.32, m + 1.1, -4.15 + 0.40 * k as f32), |g| g.lathe(&[v2(0.12, -0.02), v2(0.10, 0.10), v2(0.09, 0.42), v2(0.11, 0.46), v2(0.07, 0.46), v2(0.07, 0.30)], 10));
        }
        for (n, o) in holes.iter().enumerate() {
            let (col, floor) = (n / (self.floors + 1), n % (self.floors + 1));
            if col == self.door && floor == 0 {
                self.front_door(g, o, near);
                continue;
            }
            let (tall, wide) = (o.spring - o.sill, o.w);
            let told = blinds.iter().find(|b| b.0 == col && b.1 == floor);
            let lit = told.is_some() || r.chance(0.62);
            let k = r.range(0.42, 0.85);
            let hue: Tint = [[0.155, 0.092, 0.036], [0.150, 0.082, 0.028], [0.120, 0.092, 0.054], [0.135, 0.060, 0.030]][r.int(4)];
            let pane = if lit { (Mat::Glow, shade(hue, k)) } else { (Mat::Tile, [0.030, 0.036, 0.048]) };
            window(g, v3(o.x, o.sill, 0.0), wide, tall, 0.20, (2, 4), [0.62, 0.60, 0.55], pane);
            if let Some(b) = told {
                g.place(v3(o.x, o.spring - 0.075, -0.194), Quat::from_rotation_z(PI), |g| g.with(Affine3A::from_scale(v3(1.25, 1.25, 1.0)), |g| shadow(g, b.2)));
            } else if lit && r.chance(0.5) {
                // Their blinds pull up.
                g.mat(Mat::Cloth, [[0.40, 0.33, 0.22], [0.24, 0.10, 0.08], [0.16, 0.20, 0.17]][r.int(3)]);
                let y = o.sill + tall * r.range(0.25, 0.5);
                g.quad(v3(o.x - wide * 0.46, o.sill + 0.06, -0.192), v3(o.x + wide * 0.46, o.sill + 0.06, -0.192), v3(o.x + wide * 0.46, y, -0.192), v3(o.x - wide * 0.46, y, -0.192));
            }
            g.mat(Mat::Carved, shade(self.stone, 1.16));
            g.bevel(v3(o.x - wide * 0.5 - 0.09, o.sill - 0.10, -0.12), v3(o.x + wide * 0.5 + 0.09, o.sill + 0.004, 0.08), 0.012);
            g.bevel(v3(o.x - wide * 0.5 - 0.13, o.spring - 0.004, -0.10), v3(o.x + wide * 0.5 + 0.13, o.spring + 0.20, 0.035), 0.012);
        }
        if near {
            self.railings(g);
        }
    }

    fn front_door(&self, g: &mut Geo, o: &Hole, near: bool) {
        let (l, z) = (o.w * 0.5, -0.20);
        g.mat(Mat::Wood, self.paint);
        g.boxy(v3(o.x - l, o.sill, z - 0.05), v3(o.x + l, o.spring - 0.06, z));
        for (x0, x1) in [(-l + 0.10, -0.05), (0.05, l - 0.10)] {
            for (y0, y1) in [(0.12, 0.62), (0.76, 1.36), (1.50, 1.94)] {
                g.bevel(v3(o.x + x0, o.sill + y0, z - 0.01), v3(o.x + x1, o.sill + y1, z + 0.022), 0.014);
            }
        }
        // Over it a fan, with the hall light on.
        g.mat(Mat::Carved, [0.66, 0.64, 0.58]);
        g.boxy(v3(o.x - l, o.spring - 0.06, z - 0.04), v3(o.x + l, o.spring, z + 0.03));
        let fan: Vec<Vec2> = (0..=16).map(|k| v2(o.x, o.spring) + Vec2::from_angle(PI * k as f32 / 16.0) * l).collect();
        g.mat(Mat::Glow, [0.090, 0.054, 0.021]);
        cut(g, &fan, z - 0.05, z - 0.03);
        g.mat(Mat::Wood, [0.62, 0.60, 0.55]);
        for k in 1..6 {
            let d = Vec2::from_angle(PI * k as f32 / 6.0) * l;
            g.bar(v3(o.x, o.spring, z - 0.02), v3(o.x + d.x, o.spring + d.y, z - 0.02), 0.011, 0.011, 5);
        }
        g.mat(Mat::Gilt, BRASS);
        g.at(v3(o.x + l - 0.09, o.sill + 1.02, z + 0.045), |g| g.with(Affine3A::from_scale(Vec3::splat(0.036)), |g| ball(g, 12)));
        // A knocker, hanging the way they do here.
        g.bar(v3(o.x, o.sill + 1.44, z), v3(o.x, o.sill + 1.44, z + 0.05), 0.016, 0.016, 7);
        let ring: Vec<Vec3> = (0..14).map(|k| { let a = TAU * k as f32 / 14.0; v3(o.x + 0.052 * a.sin(), o.sill + 1.492 + 0.052 * a.cos(), z + 0.045) }).collect();
        g.sweep(&ngon(6, 0.009, 0.0), &ring, Vec3::Z, true, false);
        g.mat(Mat::Carved, shade(self.stone, 1.05));
        g.bevel(v3(o.x - l - 0.10, -0.02, -0.30), v3(o.x + l + 0.10, 0.17, 0.62), 0.012);
        g.bevel(v3(o.x - l - 0.10, 0.10, -0.30), v3(o.x + l + 0.10, 0.345, 0.31), 0.012);
        if near {
            g.mat(Mat::Carved, shade(self.stone, 1.16));
            for s in [-1.0f32, 1.0] {
                g.bevel(v3(o.x + s * (l + 0.13) - 0.12, 0.33, -0.05), v3(o.x + s * (l + 0.13) + 0.12, o.spring + 0.05, 0.055), 0.012);
            }
        }
    }

    /// Spikes in front of the windows. They are the only thing in the street
    /// that has never needed holding down.
    fn railings(&self, g: &mut Geo) {
        let d = self.x(self.door);
        g.mat(Mat::Iron, shade(IRON, 0.55));
        for (a, c) in [(-self.w * 0.5 + 0.10, d - 0.78), (d + 0.78, self.w * 0.5 - 0.10)] {
            if c - a < 0.5 {
                continue;
            }
            for y in [0.14f32, 0.92] {
                g.boxy(v3(a, y, 0.58), v3(c, y + 0.03, 0.61));
            }
            for x in [a, c] {
                g.boxy(v3(x - 0.014, 0.90, 0.02), v3(x + 0.014, 0.93, 0.60));
            }
            let n = ((c - a) / 0.135).round() as usize;
            for k in 0..=n {
                let x = mix(a, c, k as f32 / n as f32);
                g.boxy(v3(x - 0.010, -0.01, 0.585), v3(x + 0.010, 1.05, 0.605));
                g.at(v3(x, 1.05, 0.595), |g| g.lathe(&[v2(0.020, 0.0), v2(0.024, 0.02), v2(0.0, 0.10)], 6));
            }
        }
    }
}

/// Both sides of it: -1 is on the left of somebody walking away from the well.
fn terrace() -> [Vec<House>; 2] {
    [(-1.0f32, 71u64), (1.0, 72)].map(|(_, seed)| {
        let mut r = Rng::new(seed);
        let mut z = NEAR;
        let mut all: Vec<House> = vec![];
        while z > AWAY {
            let w = [5.4f32, 7.1, 5.6, 7.3, 5.2][r.int(5)];
            let mut k = House { z: z - w * 0.5, w, floors: 2 + r.int(3), door: 0, stone: STONES[r.int(5)], paint: PAINTS[(all.len() + seed as usize) % 6] };
            k.door = r.int(k.cols());
            if let Some(p) = all.last() {
                // No two alike side by side.
                if p.floors == k.floors {
                    k.floors = 2 + (k.floors - 1) % 3;
                }
            }
            z -= w;
            all.push(k);
        }
        all
    })
}

/// A gas lamp. Its light is this high.
const LAMP: f32 = 3.32;
pub fn gas_lamp(g: &mut Geo) {
    g.mat(Mat::Iron, shade(IRON, 0.6));
    g.lathe(&[v2(0.17, -0.02), v2(0.17, 0.10), v2(0.12, 0.16), v2(0.10, 0.62), v2(0.065, 0.72), v2(0.045, 0.80), v2(0.036, 2.86), v2(0.060, 2.90), v2(0.036, 2.96), v2(0.050, 3.04), v2(0.0, 3.04)], 12);
    g.bar(v3(-0.26, 2.78, 0.0), v3(0.26, 2.78, 0.0), 0.012, 0.012, 6);
    let q = |a: usize, r: f32, y: f32| { let t = TAU * (a as f32 + 0.5) / 4.0; v3(r * t.cos(), y, r * t.sin()) };
    for k in 0..4 {
        g.bar(q(k, 0.115, 3.03), q(k, 0.205, 3.52), 0.010, 0.010, 5);
        g.bar(q(k, 0.205, 3.52), q(k + 1, 0.205, 3.52), 0.012, 0.012, 5);
        g.bar(q(k, 0.115, 3.04), q(k + 1, 0.115, 3.04), 0.010, 0.010, 5);
    }
    g.place(Vec3::ZERO, Quat::from_rotation_y(TAU / 8.0), |g| g.lathe(&[v2(0.23, 3.52), v2(0.16, 3.62), v2(0.06, 3.70), v2(0.05, 3.76), v2(0.075, 3.80), v2(0.0, 3.90)], 4));
    g.mat(Mat::Glow, [0.50, 0.31, 0.125]);
    for k in 0..4 {
        g.quad(q(k + 1, 0.108, 3.05), q(k, 0.108, 3.05), q(k, 0.196, 3.51), q(k + 1, 0.196, 3.51));
    }
}

/// Links end to end.
fn chain(g: &mut Geo, a: Vec3, b: Vec3) {
    let n = (a.distance(b) / 0.058).round().max(1.0) as usize;
    let along = (b - a).normalize();
    let (s, t) = along.any_orthonormal_pair();
    for k in 0..n {
        let c = a.lerp(b, (k as f32 + 0.5) / n as f32);
        let side = if k % 2 == 0 { s } else { t };
        let ring: Vec<Vec3> = (0..10).map(|i| { let u = TAU * i as f32 / 10.0; c + along * 0.040 * u.cos() + side * 0.020 * u.sin() }).collect();
        g.sweep(&ngon(4, 0.0065, 0.0), &ring, side.cross(along), true, false);
    }
}

/// The street under the well.
pub fn street(w: &mut World) -> usize {
    let area = w.areas.len();
    let mut b = AreaBuilder::new("under-the-well", "The Inverted Quarter");
    let t = turned();
    b.a.open_sky = true;
    b.a.env = Env {
        // The moon is under it with everything else.
        sun_dir: v3(0.34, -0.80, -0.30).normalize(),
        sun: v3(0.52, 0.66, 1.0) * 0.42,
        sky: true,
        stars: 0.62,
        zenith: v3(0.0040, 0.0078, 0.022),
        horizon: v3(0.0085, 0.0140, 0.030),
        ambient_up: v3(0.013, 0.017, 0.028),
        ambient_down: v3(0.026, 0.036, 0.066),
        exposure: 2.8,
        shadow_range: 45.0,
        echo: 0.35,
        motes: 0.35,
        weather: 0.45,
        air: 5000.0,
        ..Default::default()
    };
    let rows = terrace();

    // The road, with a hole in it.
    b.solid("the road", Support::Shell, |g| g.place(t.p, t.q, |g| {
        g.mat(Mat::Cobble, [0.44, 0.44, 0.45]);
        for (x0, x1, z0, z1) in [(-ROAD, ROAD, AWAY, -R), (-ROAD, ROAD, R, NEAR), (-ROAD, -R, -R, R), (R, ROAD, -R, R)] {
            g.boxy(v3(x0, -SLAB, z0), v3(x1, 0.0, z1));
        }
        for s in [-1.0f32, 1.0] {
            let span = |a: f32, c: f32| if s > 0.0 { (a, c) } else { (-c, -a) };
            g.mat(Mat::Carved, [0.56, 0.55, 0.53]);
            let n = ((NEAR - AWAY) / 1.35) as usize;
            for k in 0..n {
                let (z0, z1) = (mix(AWAY, NEAR, k as f32 / n as f32), mix(AWAY, NEAR, (k + 1) as f32 / n as f32));
                let (x0, x1) = span(ROAD - 0.002, ROAD + 0.20);
                g.bevel(v3(x0, -0.3, z0 + 0.004), v3(x1, KERB + 0.008, z1 - 0.004), 0.012);
            }
            g.mat(Mat::Ashlar, [0.42, 0.42, 0.42]);
            let (x0, x1) = span(ROAD + 0.19, WIDE + 0.2);
            g.boxy(v3(x0, -SLAB, AWAY), v3(x1, KERB, NEAR));
        }
        // What the houses and the end of it stand on.
        g.mat(Mat::Ashlar, [0.40, 0.40, 0.40]);
        g.boxy(v3(-WIDE - 7.4, -SLAB, NEAR - 0.002), v3(WIDE + 7.4, -0.02, NEAR + 7.4));
        for s in [-1.0f32, 1.0] {
            let (x0, x1) = if s > 0.0 { (WIDE + 0.19, WIDE + 7.4) } else { (-WIDE - 7.4, -WIDE - 0.19) };
            g.boxy(v3(x0, -SLAB, AWAY), v3(x1, KERB - 0.02, NEAR));
        }
    }));

    // Who is in, and what they are doing.
    let blinds: [&[(usize, usize, usize, Shade)]; 2] = [
        &[(0, 1, 1, Shade::Reader), (1, 0, 0, Shade::Cat), (1, 1, 0, Shade::Reader), (1, 2, 0, Shade::Reader), (1, 0, 1, Shade::Lamp), (1, 2, 2, Shade::Watcher), (2, 1, 1, Shade::Pot), (2, 0, 0, Shade::Watcher), (3, 0, 2, Shade::Watcher), (4, 1, 1, Shade::Reader), (5, 0, 0, Shade::Watcher)],
        &[(0, 0, 1, Shade::Cat), (0, 1, 2, Shade::Watcher), (1, 0, 0, Shade::Watcher), (1, 1, 0, Shade::Watcher), (1, 1, 1, Shade::Reader), (1, 2, 1, Shade::Cat), (1, 0, 2, Shade::Pot), (2, 0, 1, Shade::Lamp), (2, 1, 0, Shade::Reader), (3, 1, 1, Shade::Pot), (4, 0, 1, Shade::Watcher), (5, 1, 0, Shade::Cat)],
    ];
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        let mut r = Rng::new(810 + i as u64);
        for (n, k) in rows[i].iter().enumerate() {
            let near = k.z > GATE - 8.0;
            let at = Iso::new(t.point(v3(s * WIDE, KERB, k.z)), t.q * Quat::from_rotation_y(-s * FRAC_PI_2));
            let told: Vec<(usize, usize, Shade)> = blinds[i].iter().filter(|q| q.0 == n).map(|q| (q.1.min(k.cols() - 1), q.2, q.3)).collect();
            b.solid(&format!("house {i} {n}"), Support::Hangs, |g| g.place(at.p, at.q, |g| k.build(g, &mut r, near, &told)));
        }
    }
    let end = House { z: 0.0, w: 2.0 * WIDE + 0.4, floors: 3, door: 2, stone: STONES[0], paint: PAINTS[3] };
    let at = Iso::new(t.point(v3(0.0, -0.0, NEAR)), t.q * Quat::from_rotation_y(PI));
    b.solid("house at the end", Support::Hangs, |g| g.place(at.p, at.q, |g| end.build(g, &mut Rng::new(860), false, &[(1, 1, Shade::Watcher), (3, 2, Shade::Lamp)])));

    lamps(&mut b, &t, &rows);
    well_house(w, &mut b, area, &t);
    held_down(&mut b, &t, &rows);
    gate(&mut b, &t);

    b.portal("green", Iso::new(v3(0.0, 0.0, R), Quat::from_rotation_x(-FRAC_PI_2) * Quat::from_rotation_y(PI)), MOUTH);
    b.a.zones.push(Zone { name: "the top of the well", center: v3(0.0, -0.3, 0.0), half: v3(R, 0.35, R), yaw: 0.0, sky: 0.2, echo: 0.6, fill: Vec3::ZERO, soft: 0.6, hush: 0.0 });
    b.a.triggers.push(Trigger { id: "under-the-well", center: v3(0.0, LEDGE + 1.0, -2.0), half: v3(1.5, 0.9, 3.4), text: "You have come out at the bottom of the well. There is a street here, with its lights on, and it is over your head.", checkpoint: true });
    b.a.triggers.push(Trigger { id: "in-the-quarter", center: v3(0.0, -SLAB - 1.0, (GATE + PLUMB) * 0.5), half: v3(WIDE, 0.8, (PLUMB - GATE) * 0.5 + 1.5), text: "Seen from here there is nothing wrong with the street at all. It is only everybody in it who is upside down.", checkpoint: true });
    b.a.spawn = Iso::new(v3(0.0, LEDGE + 0.01, -2.6), Quat::IDENTITY);
    b.a.floor = -75.0;
    b.opening_up("up the street", Vec3::NEG_Y, &[v3(0.0, -SLAB, LIP - 0.8), v3(0.0, -SLAB, GATE + 1.2)]);
    w.areas.push(b.finish());
    area
}

fn lamps(b: &mut AreaBuilder, t: &Iso, rows: &[Vec<House>; 2]) {
    let mut at = vec![];
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        // One between every other pair of houses, turn about.
        for k in rows[i].iter().skip(i).step_by(2) {
            if k.z - k.w * 0.5 > AWAY + 0.5 {
                at.push(v3(s * (ROAD + 0.42), KERB, k.z - k.w * 0.5));
            }
        }
    }
    b.solid("street lamps", Support::Hangs, |g| g.place(t.p, t.q, |g| {
        for p in &at {
            g.at(*p, gas_lamp);
        }
    }));
    for (k, p) in at.iter().enumerate() {
        let reach = if p.z > GATE - 12.0 { 12.0 } else { 0.0 };
        if k < 30 {
            b.a.beacons.push(Beacon { flag: "", pos: t.point(*p + Vec3::Y * LAMP), size: 0.30, color: v3(1.0, 0.62, 0.28) * 0.60, reach });
        }
    }
}

/// Their end of the well: a kerb round it, and an iron roof on posts, which is
/// what anybody who comes down it lands on.
fn well_house(w: &mut World, b: &mut AreaBuilder, area: usize, t: &Iso) {
    let (half, back) = (1.30f32, 1.35f32);
    b.solid("kerb of the well", Support::Hangs, |g| g.place(t.p, t.q, |g| {
        g.mat(Mat::Carved, [0.60, 0.59, 0.55]);
        g.lathe(&[v2(1.04, -0.02), v2(1.04, 0.10), v2(0.98, 0.14), v2(0.98, 0.62), v2(1.05, 0.68), v2(1.05, 0.76), v2(1.01, 0.80), v2(0.74, 0.80), v2(0.72, 0.76), v2(0.72, -0.02)], 36);
    }));
    b.solid("roof over the well", Support::Hangs, |g| g.place(t.p, t.q, |g| {
        g.mat(Mat::Iron, shade(IRON, 0.75));
        for z in [back - 0.10, -1.72, LIP + 0.10] {
            for x in [-half + 0.08, half - 0.08] {
                g.at(v3(x, 0.0, z), |g| g.lathe(&[v2(0.12, -0.02), v2(0.12, 0.10), v2(0.075, 0.16), v2(0.055, 0.50), v2(0.045, 0.56), v2(0.040, ROOF - 0.42), v2(0.065, ROOF - 0.36), v2(0.045, ROOF - 0.28), v2(0.09, ROOF - 0.06), v2(0.09, ROOF + 0.01)], 12));
            }
        }
        // Plates of it, riveted, with a gutter all round to catch whatever it is
        // that falls here. Under the well itself it is only bars.
        let n = 3;
        for k in 0..n {
            let (z0, z1) = (mix(LIP, OPEN, k as f32 / n as f32), mix(LIP, OPEN, (k + 1) as f32 / n as f32));
            for (x0, x1) in [(-half, 0.0), (0.0, half)] {
                g.mat(Mat::Iron, shade(IRON, 0.85 + 0.08 * ((k * 2 + (x0 < -0.1) as usize) % 3) as f32));
                g.bevel(v3(x0 + 0.004, ROOF, z0 + 0.004), v3(x1 - 0.004, ROOF + 0.05, z1 - 0.004), 0.006);
            }
        }
        g.mat(Mat::Iron, shade(IRON, 0.62));
        for x in [-half, half] {
            g.bevel(v3(x - 0.035, ROOF - 0.26, LIP - 0.03), v3(x + 0.035, ROOF + 0.09, back + 0.03), 0.01);
        }
        for z in [LIP, back] {
            g.bevel(v3(-half - 0.03, ROOF - 0.26, z - 0.035), v3(half + 0.03, ROOF + 0.09, z + 0.035), 0.01);
        }
        // Cresting, for people looking at it from a window opposite.
        for k in 0..=22 {
            let z = mix(LIP, back, k as f32 / 22.0);
            for x in [-half, half] {
                g.at(v3(x, ROOF + 0.08, z), |g| g.lathe(&[v2(0.022, 0.0), v2(0.014, 0.10), v2(0.034, 0.15), v2(0.0, 0.26)], 6));
            }
        }
    }));
    b.ghost("bars under the well", Support::Hangs, |g| g.place(t.p, t.q, |g| {
        g.mat(Mat::Iron, shade(IRON, 0.7));
        g.boxy(v3(-half, ROOF - 0.01, OPEN - 0.03), v3(half, ROOF + 0.05, OPEN + 0.03));
        for k in 1..22 {
            let x = mix(-half, half, k as f32 / 22.0);
            g.boxy(v3(x - 0.011, ROOF, OPEN), v3(x + 0.011, ROOF + 0.045, back));
        }
        for k in 1..4 {
            let z = mix(OPEN, back, k as f32 / 4.0);
            g.bar(v3(-half, ROOF + 0.022, z), v3(half, ROOF + 0.022, z), 0.013, 0.013, 6);
        }
    }));
    b.rough("to stand on", Support::Hangs, |g| g.place(t.p, t.q, |g| {
        g.mat(Mat::Iron, [1.0; 3]);
        g.boxy(v3(-half, ROOF, OPEN), v3(half, ROOF + 0.05, back));
    }));
    // A notice right across it, so that nobody starts up the street from under
    // the hole they have just come out of.
    let (y0, y1) = (0.28f32, 1.96f32);
    b.solid("notice", Support::Hangs, |g| g.place(t.p, t.q, |g| {
        g.mat(Mat::Wood, [0.055, 0.075, 0.105]);
        g.bevel(v3(-half + 0.10, y0 + 0.02, -1.75), v3(half - 0.10, y1, -1.69), 0.01);
        g.mat(Mat::Iron, shade(IRON, 0.62));
        for x in [-1.08f32, 1.08] {
            g.bevel(v3(x - 0.03, -0.02, -1.76), v3(x + 0.03, y1 + 0.02, -1.68), 0.006);
        }
    }));
    // For whoever has just come out, the right way up for them.
    let face = |z: f32, s: f32, q: Quat| Iso::new(v3(0.0, -SLAB - (y0 + y1) * 0.5, z + s * 0.0312), q);
    b.a.signs.push(Sign { text: "YOU ARE STANDING ON OUR ROOF.\n\nKindly come down.\n(Up.)", pose: face(-1.72, 1.0, Quat::IDENTITY), w: 1.30, h: 1.0, size: 0.125, ink: [3.4, 3.2, 2.7], ..Default::default() });
    b.a.signs.push(Sign { text: "GREENWOOD\nby well\n\nMind the evening.", pose: face(-1.72, -1.0, t.q * Quat::from_rotation_y(PI)), w: 1.30, h: 1.0, size: 0.125, ink: [1.5, 1.42, 1.2], ..Default::default() });
    b.a.beacons.push(Beacon { flag: "", pos: v3(0.0, -SLAB - 1.9, 0.75), size: 0.0, color: v3(1.0, 0.76, 0.48) * 0.42, reach: 4.5 });
    let on = Iso::new(v3(0.0, -SLAB, PLUMB), Quat::from_rotation_x(FRAC_PI_2));
    plate_at(w, b, area, "plate in the road", on, 0.62);
    b.a.beacons.push(Beacon { flag: "", pos: v3(0.0, -SLAB - 2.2, PLUMB + 0.6), size: 0.0, color: v3(1.0, 0.72, 0.42) * 0.26, reach: 5.5 });
}

/// Whatever is not fastened goes up. They have got used to fastening it.
fn held_down(b: &mut AreaBuilder, t: &Iso, rows: &[Vec<House>; 2]) {
    // The rail, along both kerbs, with a gap at every door.
    b.solid("the rail", Support::Hangs, |g| g.place(t.p, t.q, |g| {
        for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
            let x = s * (ROAD + 0.10);
            let mut from = NEAR - 0.3;
            let doors: Vec<f32> = rows[i].iter().map(|k| k.z - s * -k.x(k.door)).collect();
            for stop in doors.iter().map(|d| (d + 0.65, d - 0.65)).chain([(AWAY, AWAY)]) {
                let to = stop.0;
                if from - to > 0.6 {
                    let n = ((from - to) / 2.2).ceil().max(1.0) as usize;
                    g.mat(Mat::Iron, shade(IRON, 0.6));
                    for k in 0..=n {
                        let z = mix(from, to, k as f32 / n as f32);
                        g.bar(v3(x, KERB - 0.02, z), v3(x, KERB + 0.94, z), 0.020, 0.020, 7);
                    }
                    g.mat(Mat::Gilt, shade(BRASS, 0.9));
                    g.bar(v3(x, KERB + 0.95, from + 0.03), v3(x, KERB + 0.95, to - 0.03), 0.026, 0.026, 9);
                }
                from = stop.1;
            }
        }
    }));
    // A kitchen chair on a chain, straight up.
    let foot = v3(1.9, 0.0, -11.6);
    b.solid("chair", Support::Hangs, |g| g.place(t.p, t.q, |g| {
        g.mat(Mat::Iron, IRON);
        g.at(foot, |g| g.lathe(&[v2(0.07, -0.01), v2(0.07, 0.015), v2(0.02, 0.03), v2(0.0, 0.03)], 12));
        chain(g, foot + Vec3::Y * 0.02, foot + Vec3::Y * 1.42);
        g.place(foot + v3(0.0, 1.40, 0.0), Quat::from_rotation_y(0.7) * Quat::from_rotation_x(PI + 0.5), |g| g.at(v3(0.0, -0.94, 0.20), |g| ascent::chair(g)));
    }));
    // A dog's lead, taut, and the collar at the end of it done up.
    let foot = v3(-2.2, 0.0, -14.8);
    b.ghost("lead", Support::Hangs, |g| g.place(t.p, t.q, |g| {
        g.mat(Mat::Iron, IRON);
        g.at(foot, |g| g.lathe(&[v2(0.05, -0.01), v2(0.05, 0.015), v2(0.02, 0.03), v2(0.0, 0.03)], 12));
        g.mat(Mat::Leather, [0.34, 0.13, 0.08]);
        g.bar(foot, foot + Vec3::Y * 1.62, 0.008, 0.008, 6);
        let ring: Vec<Vec3> = (0..20).map(|k| { let a = TAU * k as f32 / 20.0; foot + v3(0.010 * a.sin(), 1.70 - 0.082 * a.cos(), 0.082 * a.sin()) }).collect();
        g.sweep(&[v2(-0.004, -0.014), v2(0.004, -0.014), v2(0.004, 0.014), v2(-0.004, 0.014)], &ring, Vec3::X, true, false);
        g.mat(Mat::Gilt, BRASS);
        g.at(foot + v3(0.0, 1.795, 0.0), |g| g.cylinder(Vec3::ZERO, 0.018, 0.003, 10));
    }));
    // Washing, across the street, as high as it will go.
    let (a, c) = (v3(-WIDE + 0.02, 5.1, -19.0), v3(WIDE - 0.02, 5.4, -19.6));
    b.ghost("washing", Support::Fixed, |g| g.place(t.p, t.q, |g| {
        let at = |u: f32| a.lerp(c, u) + Vec3::Y * 0.26 * 4.0 * u * (1.0 - u);
        g.mat(Mat::Leather, [0.55, 0.50, 0.40]);
        g.sweep(&ngon(5, 0.007, 0.0), &(0..=24).map(|k| at(k as f32 / 24.0)).collect::<Vec<_>>(), Vec3::Y, false, false);
        for (n, (u0, u1, tall, dye)) in [(0.12f32, 0.32f32, 1.65f32, [0.80, 0.79, 0.74]), (0.36, 0.42, 0.52, [0.62, 0.20, 0.16]), (0.44, 0.50, 0.50, [0.62, 0.20, 0.16]), (0.55, 0.68, 0.95, [0.44, 0.52, 0.60]), (0.72, 0.90, 1.35, [0.78, 0.76, 0.66])].into_iter().enumerate() {
            g.mat(Mat::Cloth, dye);
            for s in [-1.0f32, 1.0] {
                g.sheet(12, 8, |i, j| {
                    let i = if s > 0.0 { i } else { 12 - i };
                    let (u, v) = (i as f32 / 12.0, j as f32 / 8.0);
                    let fold = 0.055 * v * (u * 17.0 + n as f32).sin();
                    let p = at(mix(u0, u1, u)) + v3(0.0, tall * v, fold + s * 0.003);
                    (p, v3(-0.055 * 17.0 * v * (u * 17.0 + n as f32).cos() / ((u1 - u0) * 9.4), 0.0, 1.0).normalize() * s, v2(u, v) * tall)
                });
            }
        }
    }))
    .shadowless = false;
    // What the street is called.
    let k = &rows[1][1];
    let p = Iso::new(t.point(v3(WIDE - 0.02, KERB + 2.98, k.z + k.w * 0.5 - 0.75)), t.q * Quat::from_rotation_y(-FRAC_PI_2));
    board(b, "name of the street", p, (1.05, 0.24), 0.135, "HIGH STREET", [0.05, 0.08, 0.13], [1.5, 1.42, 1.2]);
}

/// As far as anybody goes tonight.
fn gate(b: &mut AreaBuilder, t: &Iso) {
    let h = 2.95f32;
    b.solid("gate", Support::Hangs, |g| g.place(t.p, t.q, |g| g.at(Vec3::Z * GATE, |g| {
        for s in [-1.0f32, 1.0] {
            g.mat(Mat::Carved, [0.60, 0.59, 0.55]);
            let x = s * 1.62;
            g.bevel(v3(x - 0.24, -0.02, -0.24), v3(x + 0.24, h + 0.10, 0.24), 0.02);
            g.bevel(v3(x - 0.31, h + 0.09, -0.31), v3(x + 0.31, h + 0.24, 0.31), 0.03);
            g.at(v3(x, h + 0.50, 0.0), |g| g.with(Affine3A::from_scale(Vec3::splat(0.27)), |g| ball(g, 18)));
            // On to the houses either side.
            g.mat(Mat::Iron, shade(IRON, 0.55));
            let n = 22;
            let (a, c) = (s * 1.86, s * (WIDE + 0.02));
            for y in [0.22f32, h - 0.35] {
                g.boxy(v3(a.min(c), y, -0.022), v3(a.max(c), y + 0.045, 0.022));
            }
            for k in 0..n {
                let x = mix(a, c, (k as f32 + 0.5) / n as f32);
                g.boxy(v3(x - 0.012, -0.01, -0.012), v3(x + 0.012, h - 0.16, 0.012));
                g.at(v3(x, h - 0.16, 0.0), |g| g.lathe(&[v2(0.024, 0.0), v2(0.028, 0.03), v2(0.0, 0.16)], 6));
            }
        }
        // The leaves of it, shut.
        g.mat(Mat::Iron, shade(IRON, 0.5));
        for s in [-1.0f32, 1.0] {
            let (a, c) = (s * 0.015, s * 1.385);
            for y in [0.10f32, 1.02, 1.30, 2.30] {
                g.boxy(v3(a.min(c), y, -0.020), v3(a.max(c), y + 0.045, 0.020));
            }
            for x in [a + s * 0.02, c - s * 0.02] {
                g.boxy(v3(x - 0.024, 0.04, -0.024), v3(x + 0.024, 2.42, 0.024));
            }
            for k in 1..10 {
                let x = mix(a, c, k as f32 / 10.0);
                let top = 2.42 + 0.42 * (1.0 - k as f32 / 10.0);
                g.boxy(v3(x - 0.010, 0.10, -0.010), v3(x + 0.010, top, 0.010));
                g.at(v3(x, top, 0.0), |g| g.lathe(&[v2(0.020, 0.0), v2(0.024, 0.025), v2(0.0, 0.13)], 6));
                let ring: Vec<Vec3> = (0..12).map(|i| { let a = TAU * i as f32 / 12.0; v3(x + 0.058 * a.cos(), 1.18 + 0.058 * a.sin(), 0.0) }).collect();
                g.sweep(&ngon(4, 0.007, 0.0), &ring, Vec3::Z, true, false);
            }
        }
        // And the rail goes on through it.
        g.mat(Mat::Gilt, BRASS);
        g.bar(v3(0.72, 0.0, 0.72), v3(0.72, 1.0, 0.72), 0.022, 0.022, 8);
        g.bar(v3(0.72, 1.0, 0.74), v3(0.72, 1.0, -9.0), 0.028, 0.028, 10);
        for z in [-2.4f32, -4.6, -6.8, -9.0] {
            g.bar(v3(0.72, 0.0, z), v3(0.72, 1.0, z), 0.022, 0.022, 8);
        }
    })));
    let at = |x: f32, y: f32, z: f32| t.point(v3(x, y, GATE + z));
    b.a.beacons.push(Beacon { flag: "", pos: at(0.0, 2.9, 1.2), size: 0.0, color: v3(1.0, 0.70, 0.38) * 0.45, reach: 8.0 });
    board(b, "terms", Iso::new(at(-2.55, 1.62, 0.030), t.q), (1.16, 1.22), 0.074, "THE INVERTED QUARTER\n\nThe ground of this Quarter\nis the property of\nC. VAEL, Esq.\nand is no longer here.\n\nHOLD THE RAIL.\n\nOsric Fenn, for the Council", [0.05, 0.08, 0.13], [1.5, 1.42, 1.2]);
    b.interact(Interact::new("the-rail", "Take hold of the rail", Verb::Finish("inverted"), at(0.72, 1.0, 0.60), 0.34, 2.6));
}
