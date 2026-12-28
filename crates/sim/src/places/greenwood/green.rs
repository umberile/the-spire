//! The Green: the middle of the town. Every shop is back at five, the clock
//! has said four since anybody can remember, and tea is getting cold.
//!
//! -z is the way the afternoon sun comes from. The porter's gate is at +z,
//! and each of the gardens has an arch in one of the other three sides.

use super::houses::{gatehouse, House, BEAM, DEEP, DOOR, GATE, LIME, T, TILE};
use super::kit::*;
use super::trees::Kinds;
use super::{dial, houses, sky, FOUR};
use crate::geo::*;
use crate::level::*;
use crate::places::ascent::chair;
use crate::places::exchange::town::IRON;
use crate::places::figures::ball;
use crate::places::gothic::{shade, Tint};
use crate::places::lodging::fittings;
use crate::places::props::{self, BRASS};
use crate::places::vestibule::part;
use crate::rng::Rng;
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Half the green, from the middle to the fronts of the houses.
pub const S: f32 = 25.0;
/// Where the houses stop and the corners begin.
const E: f32 = 23.6;
/// Half of the stretch of wall in the middle of a side.
const GAP: f32 = 3.2;
const H: f32 = 3.3;
/// The middle of the tea table, which runs along z.
pub const TEA: Vec3 = Vec3::new(9.2, 0.0, 9.0);
/// The market hall, whose front looks at whoever comes in from the porter's.
fn hall() -> Iso {
    Iso::yaw(v3(-12.4, 0.0, -6.6), 0.42)
}
pub const WELL: Vec3 = Vec3::new(-9.5, 0.0, 10.5);

/// One side of the green, from its middle: x to the right of whoever faces
/// it, z out into the green. North, west, south, east.
pub fn side(k: usize) -> Iso {
    let q = Quat::from_rotation_y(FRAC_PI_2 * k as f32);
    Iso::new(q * v3(0.0, 0.0, -S), q)
}

const CARDS: [&str; 10] = ["card-0", "card-1", "card-2", "card-3", "card-4", "card-5", "card-6", "card-7", "card-8", "card-9"];

struct Shop {
    side: usize,
    x: f32,
    house: House,
    name: &'static str,
}

const PAINTS: [Tint; 6] = [[0.24, 0.33, 0.26], [0.40, 0.17, 0.13], [0.20, 0.27, 0.36], [0.45, 0.33, 0.15], [0.30, 0.22, 0.30], [0.36, 0.38, 0.33]];

/// Round the green, a side at a time and from left to right.
fn street() -> Vec<Shop> {
    let row = |side: usize, w: [f32; 6], names: [&'static str; 6], doors: [f32; 6], open: [bool; 6], seed: u64| {
        let mut out = vec![];
        let mut x = -E;
        for i in 0..6 {
            if i == 3 {
                x = GAP;
            }
            let k = seed + i as u64;
            let mut r = Rng::new(900 + k * 7);
            let lime = [LIME, [0.90, 0.74, 0.60], [0.80, 0.80, 0.70], [0.92, 0.84, 0.66], [0.84, 0.70, 0.56]][(k * 3 % 5) as usize];
            out.push(Shop {
                side,
                x: x + w[i] * 0.5,
                name: names[i],
                house: House { w: w[i], // One of them a course deeper, or its tiles would lie in line with next door's.
                d: r.range(6.4, 7.6) + if k == 21 { 0.06 } else { 0.0 }, gabled: (k * 5 + i as u64) % 3 == 0, shop: !names[i].is_empty(), door: doors[i], paint: PAINTS[(k * 5 % 6) as usize], lime, tile: shade(TILE, r.range(0.82, 1.12)), seed: 700 + k * 11, open: open[i] },
            });
            x += w[i];
        }
        out
    };
    let mut v = row(0, [7.2, 6.8, 6.4, 6.4, 6.6, 7.4], ["G. MULLION, HATS", "THE LAMPMAN", "", "FIREWORKS", "", ""], [2.2, 1.6, -1.6, 1.8, -1.6, -1.9], [false, true, false, false, false, true], 0);
    v.extend(row(1, [6.8, 7.0, 6.6, 6.6, 6.8, 7.0], ["", "BREAD", "", "THE SHUT EYE", "", "CLOCKS MENDED"], [1.6, -2.1, 1.5, -1.9, 1.6, 2.0], [false; 6], 10));
    v.extend(row(2, [7.0, 6.6, 6.8, 6.8, 6.8, 6.8], ["", "POST", "", "", "CANDLES", ""], [-1.7, 1.8, 1.6, -1.6, -1.9, 1.7], [false; 6], 20));
    v.extend(row(3, [6.6, 7.2, 6.6, 6.8, 6.6, 7.0], ["SEEDS", "", "", "", "E. PELLOW, TEETH", ""], [1.8, -1.8, 1.6, 1.6, -1.8, -1.7], [false; 6], 30));
    v
}

/// The Lampman's front door and the one at the end, on the green's side.
pub fn door_of(which: usize) -> Iso {
    let s = street();
    let h = &s[[1, 5][which]];
    let f = side(h.side);
    Iso::new(f.point(v3(h.x + h.house.door, DOOR.sill, -T * 0.5)), f.q)
}
/// The same doorway, wherever it is seen from.
pub const FRONT: Hole = Hole { x: 0.0, w: DOOR.w, sill: 0.0, spring: DOOR.spring - DOOR.sill, rise: 0.0 };

/// The card in a shop door. It turns over at five.
fn back_at(w: &mut World, b: &mut AreaBuilder, area: usize, id: &'static str, at: Iso, on: Option<usize>) {
    let mut g = Geo::default();
    g.mat(Mat::Wood, [0.86, 0.82, 0.70]);
    g.bevel(v3(-0.20, -0.12, -0.007), v3(0.20, 0.12, 0.007), 0.005);
    g.mat(Mat::Leather, [0.42, 0.34, 0.22]);
    g.bar(v3(-0.15, 0.115, 0.0), v3(0.0, 0.20, 0.0), 0.003, 0.003, 4);
    g.bar(v3(0.15, 0.115, 0.0), v3(0.0, 0.20, 0.0), 0.003, 0.003, 4);
    let me = part(w, id, area, at, g.mesh, Motion::Turn { axis: Vec3::Y, angle: PI }, Drive::Flag("five"), 3.0, Noise::None);
    w.parts[me].solid = false;
    w.parts[me].on = on;
    for (text, q, z) in [("BACK\nAT FIVE", 0.0, 0.0076f32), ("BACK\nAT SIX", PI, -0.0076)] {
        b.a.signs.push(Sign { text, pose: Iso::new(Vec3::Z * z, Quat::from_rotation_y(q)), w: 0.36, h: 0.20, size: 0.062, ink: [0.16, 0.09, 0.07], on: Some(me), ..Default::default() });
    }
}

/// Words on a board fixed to something, a finger thick.
pub fn board(b: &mut AreaBuilder, name: &str, at: Iso, (w, h): (f32, f32), size: f32, text: &'static str, paint: Tint, ink: Tint) {
    b.solid(name, Support::Fixed, |g| g.place(at.p, at.q, |g| {
        g.mat(Mat::Wood, paint);
        g.bevel(v3(-w * 0.5 - 0.03, -h * 0.5 - 0.03, -0.012), v3(w * 0.5 + 0.03, h * 0.5 + 0.03, 0.022), 0.006);
    }));
    b.a.signs.push(Sign { text, pose: Iso::new(at.point(Vec3::Z * 0.0226), at.q), w, h, size, ink, ..Default::default() });
}

/// Somebody at tea, clipped out of yew and sitting on a chair at the origin,
/// facing +z. The head is for a part of its own.
pub fn sitter(y: &mut Hedges, g: &mut Geo, at: &Iso, seed: u64) {
    for (i, (c, h)) in [
        (v3(0.0, 0.58, 0.14), v3(0.23, 0.12, 0.29)),
        (v3(0.0, 0.88, -0.02), v3(0.235, 0.34, 0.18)),
        (v3(0.0, 1.10, 0.0), v3(0.275, 0.12, 0.155)),
        (v3(-0.285, 0.95, 0.10), v3(0.082, 0.21, 0.11)),
        (v3(0.285, 0.95, 0.10), v3(0.082, 0.21, 0.11)),
        (v3(-0.22, 0.80, 0.30), v3(0.078, 0.072, 0.19)),
        (v3(0.22, 0.82, 0.30), v3(0.078, 0.072, 0.19)),
        (v3(-0.11, 0.27, 0.38), v3(0.095, 0.27, 0.10)),
        (v3(0.11, 0.27, 0.38), v3(0.095, 0.27, 0.10)),
    ].into_iter().enumerate() {
        y.lump(g, at, c, h, seed * 20 + i as u64);
    }
    // What it all grows on, up from between the shoes.
    let s = |x: f32| [vec![v3(0.0, 1.10, 0.0), v3(0.285 * x, 0.98, 0.08), v3(0.22 * x, 0.81, 0.30)], vec![v3(0.0, 0.58, 0.14), v3(0.11 * x, 0.50, 0.34), v3(0.11 * x, 0.27, 0.38), v3(0.11 * x, -0.06, 0.38)]];
    stems(g, at, &[vec![v3(0.0, 0.58, 0.14), v3(0.0, 0.88, -0.02), v3(0.0, 1.22, 0.0)]]);
    stems(g, at, &s(-1.0));
    stems(g, at, &s(1.0));
}

/// Where the neck is, and which hats there are.
pub const NECK: Vec3 = Vec3::new(0.0, 1.21, 0.0);
pub fn head(y: &mut Hedges, g: &mut Geo, hat: usize, seed: u64) {
    let id = Iso::ID;
    y.lump(g, &id, v3(0.0, 0.155, 0.0), v3(0.125, 0.165, 0.140), seed * 30);
    y.lump(g, &id, v3(0.0, 0.135, 0.145), v3(0.032, 0.045, 0.045), seed * 30 + 1);
    match hat {
        0 => {
            y.lump(g, &id, v3(0.0, 0.285, 0.0), v3(0.225, 0.034, 0.235), seed * 30 + 2);
            y.lump(g, &id, v3(0.0, 0.395, 0.0), v3(0.125, 0.135, 0.130), seed * 30 + 3);
        }
        1 => {
            // A bun.
            y.lump(g, &id, v3(0.0, 0.335, -0.05), v3(0.075, 0.065, 0.075), seed * 30 + 2);
        }
        2 => {
            y.lump(g, &id, v3(0.0, 0.265, 0.015), v3(0.29, 0.030, 0.29), seed * 30 + 2);
            y.lump(g, &id, v3(0.0, 0.310, 0.0), v3(0.120, 0.060, 0.120), seed * 30 + 3);
            y.lump(g, &id, v3(0.13, 0.330, 0.10), v3(0.050, 0.055, 0.050), seed * 30 + 4);
        }
        _ => {}
    }
}

pub fn teacup(g: &mut Geo, full: bool) {
    g.mat(Mat::Marble, [0.90, 0.88, 0.82]);
    g.lathe(&[v2(0.0, 0.002), v2(0.030, 0.002), v2(0.070, 0.012), v2(0.072, 0.016), v2(0.030, 0.008), v2(0.0, 0.008)], 22);
    g.at(Vec3::Y * 0.008, |g| g.lathe(&[v2(0.0, 0.0), v2(0.020, 0.0), v2(0.022, 0.006)], 26));
    g.at(Vec3::Y * 0.008, |g| g.lathe(&thrown(&[v2(0.022, 0.006), v2(0.030, 0.014), v2(0.036, 0.030), v2(0.041, 0.052)], 4), 26));
    g.at(Vec3::Y * 0.008, |g| g.lathe(&[v2(0.041, 0.052), v2(0.039, 0.052), v2(0.034, 0.030), v2(0.0, 0.012)], 26));
    let ear: Vec<Vec3> = (0..=8).map(|i| { let a = -1.4 + 2.8 * i as f32 / 8.0; v3(0.036 + 0.018 * a.cos(), 0.036 + 0.017 * a.sin(), 0.0) }).collect();
    g.sweep(&ngon(5, 0.0035, 0.0), &ear, Vec3::Z, false, true);
    if full {
        g.mat(Mat::Leather, [0.36, 0.17, 0.06]);
        g.at(Vec3::Y * 0.049, |g| g.lathe(&[v2(0.0355, 0.0), v2(0.0, 0.0)], 18));
    }
}

/// Spout along +x.
pub fn teapot(g: &mut Geo, glaze: Tint) {
    g.mat(Mat::Marble, glaze);
    g.lathe(&[v2(0.0, 0.004), v2(0.062, 0.0), v2(0.064, 0.010)], 36);
    g.lathe(&thrown(&[v2(0.064, 0.010), v2(0.095, 0.036), v2(0.112, 0.082), v2(0.100, 0.128), v2(0.062, 0.152)], 5), 36);
    g.lathe(&thrown(&[v2(0.060, 0.154), v2(0.050, 0.163), v2(0.020, 0.174), v2(0.012, 0.184), v2(0.019, 0.197), v2(0.010, 0.208), v2(0.0, 0.210)], 4), 28);
    let spout: Vec<Vec3> = (0..=8).map(|i| { let t = i as f32 / 8.0; v3(0.088 + 0.105 * t, 0.060 + 0.105 * t.powf(1.6), 0.0) }).collect();
    g.loft(spout.len(), Vec3::Z, false, true, 10, |i| spout[i], |i, k| Vec2::from_angle(TAU * k as f32 / 10.0) * mix2(0.026, 0.011, i as f32 / 8.0));
    let ear: Vec<Vec3> = (0..=12).map(|i| { let a = 1.15 + 3.98 * i as f32 / 12.0; v3(-0.108 + 0.055 * a.cos(), 0.085 + 0.052 * a.sin(), 0.0) }).collect();
    g.sweep(&ngon(7, 0.0085, 0.0), &ear, Vec3::Z, false, true);
}
fn mix2(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn cake(g: &mut Geo) {
    g.mat(Mat::Marble, [0.90, 0.88, 0.82]);
    g.lathe(&[v2(0.0, 0.0), v2(0.075, 0.0), v2(0.070, 0.010), v2(0.022, 0.030), v2(0.020, 0.075), v2(0.045, 0.088), v2(0.170, 0.096), v2(0.172, 0.104), v2(0.0, 0.102)], 32);
    // Three quarters of a sponge, jam in the middle.
    let (a0, a1) = (0.55f32, TAU - 0.35);
    for (y, h, c) in [(0.102f32, 0.036f32, [0.86, 0.62, 0.30]), (0.138, 0.007, [0.52, 0.05, 0.06]), (0.145, 0.036, [0.86, 0.62, 0.30]), (0.181, 0.008, [0.97, 0.95, 0.90])] {
        g.mat(Mat::Plaster, c);
        let r = if h < 0.01 { 0.139 } else { 0.136 };
        let n = 26;
        let at = |k: usize| { let a = a0 + (a1 - a0) * k as f32 / n as f32; v3(a.cos() * r, 0.0, a.sin() * r) };
        let (lo, hi) = (Vec3::Y * y, Vec3::Y * (y + h));
        for k in 0..n {
            let (p, q) = (at(k), at(k + 1));
            g.quad(q + lo, p + lo, p + hi, q + hi);
            g.tri(hi, q + hi, p + hi);
        }
        for (k, s) in [(0usize, 1.0f32), (n, -1.0)] {
            let p = at(k);
            if s > 0.0 { g.quad(lo, hi, p + hi, p + lo) } else { g.quad(lo, p + lo, p + hi, hi) }
        }
    }
}

/// A paper lantern hung by a thread, `r` across the middle.
fn paper_lantern(g: &mut Geo, r: f32, dye: Tint, lit: bool) {
    if !lit {
    g.mat(Mat::Wood, [0.12, 0.09, 0.07]);
    g.lathe(&[v2(0.0, -0.012), v2(r * 0.42, -0.012), v2(r * 0.42, 0.012), v2(0.0, 0.012)], 12);
    g.at(Vec3::Y * -r * 1.78, |g| g.lathe(&[v2(0.0, -0.012), v2(r * 0.42, -0.012), v2(r * 0.42, 0.012), v2(0.0, 0.012)], 12));
    }
    g.mat(if lit { Mat::Glow } else { Mat::Cloth }, dye);
    let ribs = 7;
    let mut p = vec![];
    for k in 0..=ribs * 2 {
        let t = k as f32 / (ribs * 2) as f32;
        let a = (t - 0.5) * 2.0;
        let fat = r * (1.0 - a * a * 0.82).sqrt() * if k % 2 == 0 { 0.96 } else { 1.0 } + lit as u8 as f32 * 0.004;
        p.push(v2(fat, -r * 1.78 * (1.0 - t)));
    }
    g.lathe(&p, 16);
}

/// The ways round and across, a finger proud of the grass.
fn paved(p: Vec2) -> bool {
    let q = p.abs();
    q.max_element() > S - 4.6 || q.x < 1.35 && p.y > 3.0 || q.y < 1.25 && q.x > 3.0 || q.x < 1.35 && p.y < -3.0 || p.length() < 3.6
}

pub fn build(w: &mut World, kinds: &Kinds, sown: &Sown) -> usize {
    let area = w.areas.len();
    let mut b = AreaBuilder::new("the-green", "The Green");
    b.a.open_sky = true;
    b.a.day = Some(("green", sky));
    b.a.env = sky(FOUR);
    // Behind smoked glass, where nobody can get at it with a lamp.
    w.dials.push(Dial0::green(area));
    spans(w, "green", &[("green:dusk", 17.6, 5.0), ("green:night", 19.4, 5.0)]);

    let ground = lie(40.0);
    let (lo, hi) = super::well::hole();
    b.solid("ground", Support::Shell, |g| land_round(g, 130.0, &ground, lo, hi));
    b.solid("setts", Support::Rests, |g| {
        let (o, i) = (S + 0.4, S - 4.6);
        for (lo, hi) in [(v2(-o, -o), v2(o, -i)), (v2(-o, i), v2(o, o)), (v2(-o, -i), v2(-i, i)), (v2(i, -i), v2(o, i))] {
            path(g, lo, hi);
        }
        for (lo, hi) in [(v2(-1.35, 3.2), v2(1.35, i)), (v2(-1.35, -i), v2(1.35, -3.2)), (v2(-i, -1.25), v2(-3.2, 1.25)), (v2(3.2, -1.25), v2(i, 1.25))] {
            path(g, lo, hi);
        }
        plaza(g, Vec3::ZERO, 3.55);
        // A kerb round the grass.
        g.mat(Mat::Carved, shade(COPING, 0.92));
        for k in 0..4 {
            g.place(Vec3::ZERO, Quat::from_rotation_y(FRAC_PI_2 * k as f32), |g| {
                for (a, c) in [(-i, -1.35), (1.35, i)] {
                    g.bevel(v3(a, -0.1, -i - 0.16), v3(c, 0.085, -i + 0.006), 0.015);
                }
            });
        }
    });

    // Houses.
    let shops = street();
    let mut cards = 0;
    for (i, s) in shops.iter().enumerate() {
        let f = side(s.side);
        let at = Iso::new(f.point(v3(s.x, 0.0, 0.0)), f.q);
        b.solid(&format!("house {i}"), Support::Shell, |g| g.place(at.p, at.q, |g| s.house.build(g)));
        if s.house.shop && !s.house.open {
            let (low, _) = s.house.holes();
            let o = low[1];
            let front = Iso::new(at.point(v3(o.x, 2.545, 0.052)), at.q);
            board(&mut b, &format!("fascia {i}"), front, (o.w.max(2.5), 0.26), 0.17, s.name, s.house.paint, [2.6, 2.4, 1.9]);
            // It turns over at five.
            let card = Iso::new(at.point(v3(s.house.door + 0.02, 1.52, -T * 0.45 + 0.030)), at.q);
            back_at(w, &mut b, area, CARDS[cards], card, None);
            cards += 1;
        }
    }
    let lampman = &shops[1];
    let at = side(0).then_x(lampman.x);
    board(&mut b, "lampman's board", Iso::new(at.point(v3(lampman.house.holes().0[1].x, 2.545, 0.052)), at.q), (2.6, 0.26), 0.17, "LAMPMAN TO THE TOWN", lampman.house.paint, [2.6, 2.4, 1.9]);
    // Two doors that are not only painted on.
    for (k, (name, id)) in [("lampman", "lampman-door"), ("end-house", "end-door")].into_iter().enumerate() {
        let on = door_of(k);
        b.portal(name, on, FRONT);
        b.door(id);
        let leaf = part(w, id, area, Iso::new(on.point(v3(-FRONT.w * 0.5 + 0.006, 0.0, 0.055)), on.q), super::homes::leaf(shops[[1, 5][k]].house.paint), Motion::Turn { axis: Vec3::Y, angle: -1.9 }, Drive::Flag("five"), 0.35, Noise::Wood);
        let text: &'static [&'static str] = [&["Shut, and warm to the hand. There is a card on it: BACK AT FIVE."] as &[&str], &["Shut. Somebody has put a mat down on the inside, to keep the draught off a person in bed."]][k];
        if k == 0 {
            back_at(w, &mut b, area, "card-lampman", Iso::new(on.point(v3(0.02, 1.52, 0.099)), on.q), Some(leaf));
        }
        b.interact(Interact::new(["lampman-door", "end-door"][k], "Try the door", Verb::Listen(text), on.point(v3(0.42, 1.04, 0.08)), 0.30, 2.3).until("five"));
        b.opening(["in at the lampman's", "in at the end house"][k], &[on.point(v3(0.0, 0.02, 1.4)), on.point(v3(0.0, 0.02, 0.05))]);
    }
    // Windows with somebody behind them, one of these days.
    for k in 0..4 {
        let mut g = Geo::default();
        let mut r = Rng::new(3300 + k as u64);
        let f = side(k);
        for s in shops.iter().filter(|s| s.side == k) {
            g.place(f.point(v3(s.x, 0.0, 0.0)), f.q, |g| s.house.lights(g, &mut r));
        }
        let me = part(w, ["windows-n", "windows-w", "windows-s", "windows-e"][k], area, Iso::ID, g.mesh, Motion::Here, Drive::Flag("green:dusk"), 1.0, Noise::None);
        w.parts[me].solid = false;
        for (j, s) in shops.iter().filter(|s| s.side == k).enumerate() {
            if j % 2 == 0 {
                b.a.beacons.push(Beacon { flag: "green:dusk", pos: f.point(v3(s.x, 2.0, 1.9)), size: 0.0, color: v3(1.0, 0.58, 0.22) * 0.75, reach: 8.0 });
            }
        }
    }

    // Garden wall between them, an arch to each of the gardens, and a stub at every corner.
    b.solid("walls", Support::Shell, |g| {
        for k in [0usize, 1, 3] {
            let f = side(k);
            let p = |x: f32| { let p = f.point(v3(x, 0.0, 0.0)); v2(p.x, p.z) };
            wall(g, p(-GAP), p(GAP), H, &[Hole { x: GAP, ..ARCH }]);
            surround(g, &run(p(-GAP), p(GAP)).0, Hole { x: GAP, ..ARCH }, THICK);
        }
        let f = side(2);
        for (a, c) in [(-GAP, -1.62), (1.62, GAP)] {
            let p = |x: f32| { let p = f.point(v3(x, 0.0, 0.0)); v2(p.x, p.z) };
            wall(g, p(a), p(c), H, &[]);
        }
        for k in 0..4 {
            let f = side(k);
            let p = |x: f32| { let p = f.point(v3(x, 0.0, 0.0)); v2(p.x, p.z) };
            wall(g, p(-S), p(-E), H + 0.9, &[]);
            wall(g, p(E), p(S), H + 0.9, &[]);
            g.mat(Mat::Carved, COPING);
            let c = f.point(v3(-S, 0.0, 0.0));
            g.bevel(v3(c.x - 0.34, -0.4, c.z - 0.34), v3(c.x + 0.34, H + 1.1, c.z + 0.34), 0.03);
            g.bevel(v3(c.x - 0.42, H + 1.09, c.z - 0.42), v3(c.x + 0.42, H + 1.22, c.z + 0.42), 0.04);
            g.at(v3(c.x, H + 1.21, c.z), |g| g.with(Affine3A::from_scale(Vec3::splat(0.26)), |g| ball(g, 14)));
        }
    });
    b.solid("gatehouse", Support::Shell, |g| g.at(v3(0.0, 0.0, S), |g| gatehouse(g, None)));
    b.portal("porter", Iso::new(v3(0.0, 0.022, S), Quat::from_rotation_y(PI)), GATE);
    // Something to keep it from shutting, which nobody has kicked under it yet.
    let foot = v3(1.50, 0.022, S - DEEP * 0.5 - 0.28);
    let mut g = Geo::default();
    wedge(&mut g);
    let me = part(w, "wedge", area, Iso::yaw(foot, 0.6), g.mesh, Motion::Here, Drive::While("", "porter-wedge"), 1.0, Noise::None);
    w.parts[me].solid = false;
    b.interact(Interact::new("wedge", "Pull the gate open and wedge it", Verb::Set("porter-wedge"), foot + Vec3::Y * 0.10, 0.34, 2.4).until("porter-wedge"));
    b.opening("in from the porter's", &[v3(0.0, 0.03, S - 0.1), v3(0.0, 0.03, 4.2), v3(-2.6, 0.03, 2.2), v3(-2.6, 0.03, -2.2), v3(0.0, 0.03, -4.0), v3(0.0, 0.03, -S + 2.0)]);
    for (k, name) in [(0usize, "water"), (1, "night"), (3, "orchard")] {
        let f = side(k);
        b.portal(name, Iso::new(f.point(v3(0.0, 0.022, 0.0)), f.q), ARCH);
        let text = ["THE WATER GARDEN", "THE NIGHT GARDEN", "", "THE ORCHARD"][k];
        board(&mut b, &format!("way to {name}"), Iso::new(f.point(v3(-2.25, 1.62, THICK * 0.5 + 0.012)), f.q), (1.12, 0.17), 0.088, text, [0.80, 0.75, 0.60], [0.10, 0.14, 0.08]);
    }

    town_dial(w, &mut b, area);
    market(w, &mut b, area);
    let yews = tea(w, &mut b, area);
    super::well::build(w, &mut b, area);
    trimmings(w, &mut b, area);
    let leaves = super::oak::build(w, &mut b, area);

    b.a.zones.push(Zone { name: "under the gatehouse", center: v3(0.0, 1.6, S), half: v3(1.5, 1.7, DEEP * 0.5), yaw: 0.0, sky: 0.55, echo: 0.25, fill: Vec3::ZERO, soft: 0.8, hush: 0.0 });
    b.a.triggers.push(Trigger { id: "the-green", center: v3(0.0, 1.5, S - 2.4), half: v3(2.2, 2.0, 1.2), text: "A whole town round a green, with its kettles on, and nobody in it. All the shops will be back at five.", checkpoint: true });
    b.a.spawn = Iso::yaw(v3(0.0, 0.03, S - 2.2), 0.0);
    b.a.floor = -14.0;
    let far = 300.0;
    b.a.beyond = vec![(v3(-far, 2.6, -far), v3(far, 60.0, -S + 0.3)), (v3(-far, 2.6, S - 0.3), v3(far, 60.0, far)), (v3(-far, 2.6, -far), v3(-S + 0.3, 60.0, far)), (v3(S - 0.3, 2.6, -far), v3(far, 60.0, far))];
    b.a.turned = "You get down again. There are some very old tiles up here, and most of them belong to somebody.";
    w.areas.push(b.finish());
    let leaves = w.grow(leaves, 6150);
    w.areas[area].groves.push(Grove { name: "the long oak", wood: None, bare: 0.0, leaves, reach: 22.0, inst: vec![(Iso::new(super::oak::AT, Quat::IDENTITY), 1.0, 1.0)], on: None });
    for (y, on) in yews {
        y.plant_on(w, area, on);
    }

    let flat = |_: f32, _: f32| 0.0;
    let all = (v2(-S, -S), v2(S, S));
    let lawn = |p: Vec2| !paved(p) && (p - v2(WELL.x, WELL.z)).length() > 2.3 && (p - v2(super::oak::AT.x, super::oak::AT.z)).length() > 3.0;
    sown.sow(w, area, LAWN, 400, all, 17.0, &flat, &lawn);
    sown.sow(w, area, DAISY, 401, all, 0.8, &flat, &lawn);
    let away = |p: Vec2| p.x.abs() > S + 11.5 || p.y.abs() > S + 11.5;
    kinds.wood(w, area, 410, 110, 105.0, &ground, &|p| away(p));
    area
}

struct Dial0;
impl Dial0 {
    fn green(area: usize) -> crate::dials::Dial {
        let mut d = dial("green", area, v3(0.0, 0.15 + PLATE, 0.0), 0.0, "", &[("", FOUR), ("evening", 18.4), ("night", 21.5)]);
        d.pace = 0.16;
        d
    }
    /// The large clock on the market hall, which goes by the gardens until it
    /// has five from all of them, and after that by the sun.
    fn clock(area: usize, at: Vec3) -> crate::dials::Dial {
        let mut d = dial("clock", area, at, 0.0, "", &[("", FOUR), ("five", 17.0), ("evening", 18.4), ("night", 21.5)]);
        d.pace = 0.45;
        d
    }
}

trait Across {
    fn then_x(&self, x: f32) -> Iso;
}
impl Across for Iso {
    fn then_x(&self, x: f32) -> Iso {
        Iso::new(self.point(Vec3::X * x), self.q)
    }
}

/// The town's own dial, under glass.
fn town_dial(w: &mut World, b: &mut AreaBuilder, area: usize) {
    b.solid("steps", Support::Rests, |g| {
        g.mat(Mat::Carved, COPING);
        g.lathe(&[v2(1.30, 0.0), v2(1.30, 0.075), v2(1.27, 0.085), v2(0.86, 0.085), v2(0.86, 0.145), v2(0.84, 0.15), v2(0.0, 0.15)], 40);
    });
    let top = sundial(w, b, area, "green", "green-shadow", v3(0.0, 0.15, 0.0), true);
    b.solid("dome", Support::Fixed, |g| g.at(top - Vec3::Y * 0.02, |g| {
        g.mat(Mat::Bronze, shade(BRASS, 0.55));
        g.lathe(&[v2(0.425, 0.0), v2(0.445, 0.0), v2(0.445, 0.030), v2(0.425, 0.034)], 48);
        for k in 0..6 {
            // Each comes down in the widest gap there is, between one and two,
            // five and six, and nine and ten.
            let a = TAU * (k as f32 + 1.167) / 6.0;
            let rib: Vec<Vec3> = (0..=10).map(|i| { let t = FRAC_PI_2 * i as f32 / 10.0; v3(a.cos() * 0.432 * t.cos(), 0.02 + 0.40 * t.sin(), a.sin() * 0.432 * t.cos()) }).collect();
            g.sweep(&ngon(5, 0.0055, 0.0), &rib, Vec3::Y, false, false);
        }
        g.at(Vec3::Y * 0.42, |g| g.lathe(&[v2(0.030, -0.01), v2(0.034, 0.0), v2(0.018, 0.012), v2(0.022, 0.03), v2(0.0, 0.05)], 14));
        // A hasp, and the padlock.
        g.at(v3(0.0, 0.015, 0.45), |g| {
            g.mat(Mat::Iron, [0.30, 0.30, 0.29]);
            g.bevel(v3(-0.024, -0.055, -0.010), v3(0.024, 0.0, 0.012), 0.004);
            g.sweep(&ngon(5, 0.005, 0.0), &[v3(-0.014, -0.004, 0.0), v3(-0.014, 0.022, 0.0), v3(0.0, 0.034, 0.0), v3(0.014, 0.022, 0.0), v3(0.014, -0.004, 0.0)], Vec3::Z, false, true);
        });
    }));
    b.interact(Interact::new("dome", "Look at the padlock", Verb::Listen(&["Smoked glass, so dark that only the sun gets through it. A label: \"Glazed by order of the Council, after what the boys did with the bicycle lamp.\""]), top + Vec3::Y * 0.10, 0.42, 2.2));
}

/// The market hall and its clocks.
fn market(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let at = hall();
    let (hw, d, y0, y1) = (3.9f32, 5.8f32, 2.95f32, 5.55f32);
    let up = 3.7;
    b.solid("market hall", Support::Shell, |g| g.place(at.p, at.q, |g| {
        for (i, x) in [-hw + 0.24, -1.25, 1.25, hw - 0.24].into_iter().enumerate() {
            for (j, z) in [-0.24f32, -d * 0.5, -d + 0.24].into_iter().enumerate() {
                if (1..=2).contains(&i) && j == 1 {
                    continue;
                }
                g.mat(Mat::Carved, [0.74, 0.68, 0.56]);
                g.bevel(v3(x - 0.24, -0.3, z - 0.24), v3(x + 0.24, 0.46, z + 0.24), 0.025);
                g.mat(Mat::Wood, BEAM);
                g.bevel(v3(x - 0.15, 0.45, z - 0.15), v3(x + 0.15, y0 - 0.18, z + 0.15), 0.02);
                for s in [-1.0f32, 1.0] {
                    if (x + s * 0.9).abs() < hw {
                        let bow: Vec<Vec3> = (0..=6).map(|i| { let a = FRAC_PI_2 * i as f32 / 6.0; v3(x + s * (0.10 + 0.72 * (1.0 - a.cos())), y0 - 1.0 + 0.82 * a.sin(), z) }).collect();
                        g.sweep(&[v2(-0.05, -0.06), v2(0.05, -0.06), v2(0.05, 0.06), v2(-0.05, 0.06)], &bow, Vec3::Z, false, true);
                    }
                }
            }
        }
        g.mat(Mat::Cobble, shade(PATH, 0.88));
        g.boxy(v3(-hw - 0.006, -0.1, -d - 0.006), v3(hw + 0.006, 0.05, 0.006));
        g.mat(Mat::Wood, shade(BEAM, 1.1));
        for z in [-0.24f32, -d * 0.5, -d + 0.24] {
            g.bevel(v3(-hw - 0.08, y0 - 0.20, z - 0.14), v3(hw + 0.08, y0 + 0.02, z + 0.14), 0.02);
        }
        let n = 13;
        for k in 0..=n {
            let x = -hw + 0.1 + (hw * 2.0 - 0.2) * k as f32 / n as f32;
            g.bevel(v3(x - 0.06, y0 - 0.02, -d - 0.14), v3(x + 0.06, y0 + 0.14, 0.18), 0.012);
        }
        g.mat(Mat::Wood, shade(BEAM, 1.25));
        g.boxy(v3(-hw, y0 + 0.14, -d), v3(hw, y0 + 0.18, 0.0));
        let win = |x: f32| Hole { x, w: 1.0, sill: 3.85, spring: 4.85, rise: 0.0 };
        for (p, q, w, holes) in [(v3(0.0, 0.0, 0.12), 0.0, hw * 2.0, vec![]), (v3(0.0, 0.0, -d - 0.12), PI, hw * 2.0, vec![win(-1.6), win(1.6)]), (v3(hw, 0.0, -d * 0.5), FRAC_PI_2, d + 0.24, vec![win(-1.2), win(1.2)]), (v3(-hw, 0.0, -d * 0.5), -FRAC_PI_2, d + 0.24, vec![win(-1.2), win(1.2)])] {
            g.place(p, Quat::from_rotation_y(q), |g| {
                houses::timbered(g, -w * 0.5, w * 0.5, y0 + 0.12, y1, T, &holes, [0.90, 0.82, 0.66], 55 + (q * 10.0) as i64 as u64 % 9);
                for o in &holes {
                    houses::casement(g, *o, T, None);
                }
            });
        }
        g.at(v3(0.0, 0.0, 0.12), |g| houses::gable(g, hw * 2.0, y1, up, [0.90, 0.82, 0.66]));
        g.place(v3(0.0, 0.0, -d - 0.12), Quat::from_rotation_y(PI), |g| houses::gable(g, hw * 2.0, y1, up, [0.90, 0.82, 0.66]));
        g.with(Affine3A::from_rotation_y(FRAC_PI_2), |g| houses::roof(g, -0.12, d + 0.12, -hw, hw, y1, up, 0.42, shade(TILE, 0.95), 77));
    }));
    b.a.zones.push(Zone { name: "under the market hall", center: at.point(v3(0.0, 1.45, -d * 0.5)), half: v3(hw, 1.5, d * 0.5), yaw: 0.42, sky: 0.45, echo: 0.2, fill: Vec3::ZERO, soft: 1.2, hush: 0.0 });

    let bell = at.point(v3(0.0, 6.85, -0.4));
    w.dials.push(Dial0::clock(area, bell));
    spans(w, "clock", &[("clock:five", 16.9, 17.9), ("clock:six", 18.0, 20.9), ("clock:nine", 21.0, 5.0)]);
    for (flag, count) in [("clock:five", 5), ("clock:six", 6), ("clock:nine", 9)] {
        w.strikes.push(Strikes { flag, count, area, pos: bell, note: 311.1 });
    }
    // One large face, which has had nothing to do, and four small ones.
    let faces = [("clock", v3(0.0, 6.85, 0.20), 0.92f32, ""), ("porter", v3(-2.70, 4.55, 0.20), 0.46, "PORTER"), ("water", v3(-0.90, 4.55, 0.20), 0.46, "WATER"), ("orchard", v3(0.90, 4.55, 0.20), 0.46, "ORCHARD"), ("night", v3(2.70, 4.55, 0.20), 0.46, "NIGHT")];
    let ids = [["clock-town-h", "clock-town-m"], ["clock-porter-h", "clock-porter-m"], ["clock-water-h", "clock-water-m"], ["clock-orchard-h", "clock-orchard-m"], ["clock-night-h", "clock-night-m"]];
    for (i, (id, p, r, name)) in faces.into_iter().enumerate() {
        let f = Iso::new(at.point(p), at.q);
        b.solid(&format!("clock {id}"), Support::Fixed, |g| g.place(f.p, f.q * Quat::from_rotation_x(FRAC_PI_2), |g| {
            g.mat(Mat::Gilt, shade(BRASS, 0.85));
            g.lathe(&[v2(r * 1.08, -0.06), v2(r * 1.08, 0.030), v2(r * 0.97, 0.040), v2(r * 0.94, 0.012)], 40);
            g.mat(Mat::Paper, [0.88, 0.85, 0.75]);
            g.lathe(&[v2(r * 0.96, 0.008), v2(0.0, 0.008)], 40);
        }));
        for h in 0..12 {
            let a = TAU * (h as f32 + 1.0) / 12.0;
            let o = v3(a.sin(), a.cos(), 0.0) * r * 0.76;
            b.a.signs.push(Sign { text: ["I", "II", "III", "IIII", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII"][h], pose: Iso::new(f.point(o + Vec3::Z * 0.0086), f.q * Quat::from_rotation_z(-a)), w: r * 0.36, h: r * 0.24, size: r * 0.20, ink: [0.09, 0.08, 0.07], ..Default::default() });
        }
        for (k, (l, wide, z)) in [(0.50f32, 0.050f32, 0.020f32), (0.78, 0.034, 0.028)].into_iter().enumerate() {
            let mut g = Geo::default();
            g.mat(Mat::Iron, [0.045, 0.045, 0.05]);
            let (l, wide) = (l * r, wide * r);
            g.with(Affine3A::from_rotation_x(FRAC_PI_2), |g| g.prism(&[v2(wide * 0.6, -r * 0.16), v2(wide, 0.0), v2(wide * 0.8, l * 0.82), v2(0.0, l), v2(-wide * 0.8, l * 0.82), v2(-wide, 0.0), v2(-wide * 0.6, -r * 0.16)], 0.0, 0.005));
            let step = if k == 0 { -TAU / 12.0 } else { -TAU };
            let me = part(w, ids[i][k], area, Iso::new(f.point(Vec3::Z * z), f.q), g.mesh, Motion::Step { axis: Vec3::Z, step }, Drive::Shadow(id), 1e6, Noise::None);
            w.parts[me].solid = false;
        }
        if !name.is_empty() {
            board(b, &format!("name of {id}"), Iso::new(at.point(p + v3(0.0, -0.72, -0.066)), at.q), (0.92, 0.15), 0.090, name, [0.74, 0.68, 0.53], [0.12, 0.09, 0.06]);
        }
    }
    b.interact(Interact::new("clocks", "Look at the clocks", Verb::Listen(&["One large clock, and four small ones underneath for the four gardens. Under them, in gilt: WHEN ALL FOUR ARE AGREED."]), at.point(v3(0.0, 4.55, 0.3)), 1.5, 9.0).facing(at.dir(Vec3::Z)));
    board(b, "agreed", Iso::new(at.point(v3(0.0, y0 - 0.10, 0.148)), at.q), (3.6, 0.19), 0.125, "WHEN ALL FOUR ARE AGREED", [0.74, 0.68, 0.53], [0.12, 0.09, 0.06]);

    // Under it: the notices, and the trestles.
    let nb = Iso::new(at.point(v3(1.9, 1.55, -d + 0.42)), at.q);
    b.solid("notice board", Support::Fixed, |g| g.place(nb.p, nb.q, |g| {
        g.mat(Mat::Wood, [0.44, 0.35, 0.25]);
        g.bevel(v3(-1.25, -0.62, -0.05), v3(1.25, 0.62, 0.0), 0.01);
        g.bevel(v3(-1.32, 0.60, -0.07), v3(1.32, 0.70, 0.05), 0.01);
        for x in [-1.18f32, 1.18] {
            g.bevel(v3(x - 0.05, -1.52, -0.09), v3(x + 0.05, 0.62, -0.02), 0.01);
        }
        for (x, y, wd, h, a, c) in [(-0.72f32, 0.02f32, 0.62f32, 0.86f32, 0.02f32, 0.98f32), (0.0, 0.12, 0.44, 0.60, -0.03, 0.88), (0.62, -0.06, 0.58, 0.74, 0.015, 0.94), (0.05, -0.38, 0.36, 0.26, 0.06, 0.82)] {
            g.place(v3(x, y, 0.004), Quat::from_rotation_z(a), |g| {
                g.mat(Mat::Paper, shade([0.90, 0.85, 0.72], c));
                g.boxy(v3(-wd * 0.5, -h * 0.5, -0.003), v3(wd * 0.5, h * 0.5, 0.0));
                g.mat(Mat::Iron, [0.3, 0.2, 0.15]);
                g.at(v3(0.0, h * 0.5 - 0.03, 0.0), |g| g.with(Affine3A::from_scale(Vec3::splat(0.010)), |g| ball(g, 6)));
            });
        }
    }));
    let f = nb.dir(Vec3::Z);
    for (id, prompt, doc, x, y) in [("vote", "Read the result of the vote", "green-vote", -0.72f32, 0.02f32), ("fete", "Read the bill", "green-fete", 0.0, 0.14), ("lost", "Read the notice", "green-lost", 0.62, -0.06)] {
        b.interact(Interact::new(id, prompt, Verb::Read(doc), nb.point(v3(x, y, 0.02)), 0.24, 2.4).facing(f));
    }
    for (i, (big, small)) in [("RESULT\nOF THE\nVOTE", 0.105f32), ("GRAND\nEVENING\nFETE", 0.075), ("LOST", 0.13)].into_iter().enumerate() {
        let (x, y, a) = [(-0.72f32, 0.24f32, 0.02f32), (0.0, 0.18, -0.03), (0.62, 0.16, 0.015)][i];
        b.a.signs.push(Sign { text: big, pose: Iso::new(nb.point(v3(x, y, 0.0046)), nb.q * Quat::from_rotation_z(a)), w: [0.56, 0.40, 0.52][i], h: 0.40, size: small, ink: [0.12, 0.08, 0.07], ..Default::default() });
    }
    b.solid("trestles", Support::Rests, |g| g.place(at.point(v3(-1.9, 0.05, -d + 1.1)), at.q, |g| {
        for k in 0..4 {
            g.mat(Mat::Wood, shade([0.50, 0.40, 0.28], 0.9 + 0.06 * k as f32));
            g.bevel(v3(-1.2, 0.02 + 0.062 * k as f32, -0.36 + 0.03 * k as f32), v3(1.2 - 0.05 * k as f32, 0.078 + 0.062 * k as f32, 0.34), 0.01);
        }
        g.at(v3(0.5, 0.264, 0.0), |g| crate::places::exchange::town::basket(g, 0.27, 0.30));
        g.mat(Mat::Cloth, [0.62, 0.20, 0.16]);
        g.at(v3(0.5, 0.53, 0.0), |g| g.with(Affine3A::from_scale(v3(0.24, 0.09, 0.22)), |g| ball(g, 10)));
        g.mat(Mat::Cloth, [0.80, 0.68, 0.30]);
        g.at(v3(0.60, 0.56, 0.08), |g| g.with(Affine3A::from_scale(v3(0.13, 0.08, 0.12)), |g| ball(g, 9)));
    }));
    b.interact(Interact::new("bunting", "Look in the basket", Verb::Listen(&["Bunting, ironed and folded, with a label: FOR THE EVENING. Underneath it is some more bunting, older, with the same label. It goes on down."]), at.point(v3(-1.4, 0.62, -d + 1.1)), 0.30, 2.3));
}

/// Tea, and who is at it.
fn tea(w: &mut World, b: &mut AreaBuilder, area: usize) -> Vec<(Hedges, Option<usize>)> {
    let mut later = vec![];
    let (l, hw, y) = (2.75f32, 0.56f32, 0.74f32);
    let c = TEA;
    b.solid("tea table", Support::Rests, |g| g.at(c, |g| {
        g.mat(Mat::Wood, [0.42, 0.33, 0.22]);
        g.bevel(v3(-hw + 0.02, y - 0.05, -l + 0.02), v3(hw - 0.02, y - 0.004, l - 0.02), 0.008);
        for z in [-l + 0.45, 0.0, l - 0.45] {
            for s in [-1.0f32, 1.0] {
                g.bar(v3(s * 0.46, 0.0, z), v3(s * 0.20, y - 0.04, z), 0.030, 0.026, 7);
            }
            g.bar(v3(-0.36, 0.30, z), v3(0.36, 0.30, z), 0.018, 0.018, 6);
        }
        // The cloth: flat on top, and hanging in folds.
        g.mat(fittings::LINEN, [0.95, 0.93, 0.87]);
        g.quad(v3(-hw, y, l), v3(hw, y, l), v3(hw, y, -l), v3(-hw, y, -l));
        for (a, d, out) in [(v3(-hw, y, l), Vec3::X * hw * 2.0, Vec3::Z), (v3(hw, y, l), Vec3::NEG_Z * l * 2.0, Vec3::X), (v3(hw, y, -l), Vec3::NEG_X * hw * 2.0, Vec3::NEG_Z), (v3(-hw, y, -l), Vec3::Z * l * 2.0, Vec3::NEG_X)] {
            let n = (d.length() / 0.06) as usize;
            for front in [true, false] {
                let f = |i: usize, j: usize| {
                    let (u, v) = (i as f32 / n as f32, j as f32 / 4.0);
                    // Every fold dies out at the corners, where two sides meet.
                    let end = (u.min(1.0 - u) * d.length() / 0.25).min(1.0);
                    let fold = ((u * d.length() * 9.0).sin() * 0.022 + (u * d.length() * 23.0).sin() * 0.006 + 0.012) * v * end;
                    a + d * u + out * (fold - 0.002) - Vec3::Y * (0.001 + (0.29 + 0.012 * (u * d.length() * 5.0).sin()) * v)
                };
                for i in 0..n {
                    for j in 0..4 {
                        let q = [f(i, j + 1), f(i + 1, j + 1), f(i + 1, j), f(i, j)];
                        if front { g.quad(q[0], q[1], q[2], q[3]) } else { g.quad(q[1], q[0], q[3], q[2]) }
                    }
                }
            }
        }
    }));
    let mut yews = Hedges::default();
    let mut r = Rng::new(77);
    // Three to a side, one at the far end, and a place laid for one more.
    let mut seats: Vec<(Vec3, f32)> = vec![];
    for (s, z) in [(-1.0f32, -1.75f32), (-1.0, 0.0), (-1.0, 1.75), (1.0, -1.75), (1.0, 0.0)] {
        seats.push((c + v3(s * (hw + 0.42), 0.0, z), -s * FRAC_PI_2));
    }
    seats.push((c + v3(0.0, 0.0, -l - 0.45), 0.0));
    let spare = (c + v3(hw + 0.55, 0.0, 1.75), -FRAC_PI_2 - 0.30);
    b.solid("chairs", Support::Rests, |g| {
        for (p, a) in seats.iter().chain([&spare]) {
            g.place(*p, Quat::from_rotation_y(*a), chair);
        }
    });
    b.solid("the company", Support::Rests, |g| {
        for (i, (p, a)) in seats.iter().enumerate() {
            sitter(&mut yews, g, &Iso::yaw(*p, *a), 60 + i as u64);
        }
    });
    let ids = ["guest-1", "guest-2", "guest-3", "guest-4", "guest-5", "guest-6"];
    let turned = ["looked:1", "looked:2", "looked:3", "looked:4", "looked:5", "looked:6"];
    // To the empty chair, all of them, one after another, when it can't be seen.
    for (i, (p, a)) in seats.iter().enumerate() {
        let mut y = Hedges::default();
        let mut g = Geo::default();
        head(&mut y, &mut g, [0, 1, 2, 0, 2, 0][i], 40 + i as u64);
        let at = Iso::yaw(*p + Quat::from_rotation_y(*a) * NECK, *a);
        let to = at.inv().dir(spare.0 + Vec3::Y * 1.2 - at.p);
        let turn = to.x.atan2(to.z).clamp(-1.5, 1.5);
        let me = part(w, ids[i], area, at, g.mesh, Motion::Turn { axis: Vec3::Y, angle: turn }, Drive::Flag(turned[i]), 60.0, Noise::None);
        w.parts[me].solid = false;
        later.push((y, Some(me)));
        w.rules.push(Rule { flag: turned[i], when: vec![When::Flag("tea-table"), When::Since("tea-table", 3.0 + 2.5 * i as f32), When::Unseen(ids[i])], text: "", keeps: true });
    }
    w.rules.push(Rule { flag: "all-looked", when: turned.iter().map(|t| When::Flag(t)).collect(), text: "", keeps: true });
    b.a.triggers.push(Trigger { id: "tea-table", center: c + Vec3::Y * 1.2, half: v3(4.2, 2.0, 5.4), text: "Tea for seven, and six of them have come. The hedge has grown up over all of them, and somebody keeps it clipped.", checkpoint: false });

    // What is on the table.
    b.solid("tea things", Support::Rests, |g| g.at(c + Vec3::Y * y, |g| {
        for (i, (p, a)) in seats.iter().chain([&spare]).enumerate() {
            let q = Quat::from_rotation_y(*a);
            let f = q * Vec3::Z;
            let edge = *p + f * if i == 5 { 0.45 + 0.24 } else if i == 6 { 0.0 } else { 0.42 + 0.22 } - c;
            let edge = if i == 6 { v3(hw - 0.22, 0.0, 1.75) } else { edge };
            let q = if i == 6 { Quat::from_rotation_y(-FRAC_PI_2) } else { q };
            g.place(edge.with_y(0.0), q, |g| {
                g.at(v3(0.05, 0.0, 0.0), |g| fittings::plate(g, 0.085));
                g.at(v3(-0.17, 0.0, 0.07), |g| teacup(g, true));
                // Its points away from whoever is to use it.
                g.place(v3(0.145, 0.004, -0.02), Quat::from_rotation_y(PI), |g| fittings::cutlery(g, 1));
            });
        }
        g.at(v3(-0.05, 0.0, 0.95), |g| g.turn(0.7, |g| teapot(g, [0.42, 0.26, 0.17])));
        g.at(v3(0.08, 0.0, -0.95), |g| g.turn(2.6, |g| teapot(g, [0.30, 0.38, 0.46])));
        g.at(v3(0.0, 0.0, 0.10), cake);
        for (x, z) in [(0.10f32, 0.60f32), (-0.12, -0.52)] {
            g.at(v3(x, 0.0, z), |g| {
                g.mat(Mat::Marble, [0.90, 0.88, 0.82]);
                g.lathe(&[v2(0.0, 0.002), v2(0.026, 0.0), v2(0.040, 0.02), v2(0.046, 0.055), v2(0.040, 0.056), v2(0.0, 0.040)], 18);
                g.mat(Mat::Marble, [0.95, 0.95, 0.93]);
                for _ in 0..9 {
                    let p = v3(r.s() * 0.022, 0.050 + r.f() * 0.010, r.s() * 0.022);
                    g.boxy(p - 0.007, p + 0.007);
                }
            });
        }
        g.at(v3(-0.10, 0.0, -1.55), |g| {
            fittings::plate(g, 0.12);
            for k in 0..7 {
                let a = TAU * k as f32 / 6.0;
                let p = if k == 6 { v3(0.0, 0.035, 0.0) } else { v3(a.cos() * 0.058, 0.014, a.sin() * 0.058) };
                g.mat(Mat::Plaster, shade([0.80, 0.56, 0.28], 0.9 + 0.05 * (k % 3) as f32));
                g.at(p, |g| g.lathe(&[v2(0.0, 0.0), v2(0.030, 0.0), v2(0.032, 0.012), v2(0.026, 0.026), v2(0.0, 0.030)], 12));
            }
        });
    }));
    for z in [0.95f32, -0.95] {
        b.a.steam.push(Steam { pos: c + v3(0.04 * z, y + 0.22, z), size: 0.05, when: "", until: "" });
    }
    b.interact(Interact::new("teapot", "Lift the lid", Verb::Listen(&["Something small is asleep in it, with its tail round it. It has been drinking the tea.", "Still asleep. You put the lid back on quietly, the way one closes a nursery door."]), c + v3(0.08, y + 0.12, -0.95), 0.14, 2.2));
    b.interact(Interact::new("place-card", "Read the card by the empty place", Verb::Read("green-card"), c + v3(hw - 0.40, y + 0.04, 1.75), 0.12, 2.2));
    // Folded, and stood up at the head of the plate.
    let tent = Iso::yaw(c + v3(hw - 0.40, y, 1.75), FRAC_PI_2);
    b.solid("place card", Support::Rests, |g| g.place(tent.p, tent.q, |g| {
        g.mat(Mat::Paper, [0.90, 0.84, 0.66]);
        for s in [0.0f32, PI] {
            g.place(Vec3::ZERO, Quat::from_rotation_y(s) * Quat::from_rotation_x(-0.42), |g| g.boxy(v3(-0.065, 0.0, 0.0315), v3(0.065, 0.078, 0.0330)));
        }
    }));
    b.a.signs.push(Sign { text: "CORIN", pose: Iso::new(tent.point(Quat::from_rotation_x(-0.42) * v3(0.0, 0.042, 0.0334)), tent.q * Quat::from_rotation_x(-0.42)), w: 0.11, h: 0.05, size: 0.026, ink: [0.20, 0.12, 0.10], ..Default::default() });
    // Somebody was in the middle of this.
    b.solid("shears", Support::Rests, |g| g.place(c + v3(-1.9, 0.012, 2.45), Quat::from_rotation_y(0.8), |g| {
        for s in [-1.0f32, 1.0] {
            g.place(Vec3::ZERO, Quat::from_rotation_y(s * 0.11), |g| {
                g.mat(Mat::Iron, [0.46, 0.46, 0.45]);
                g.prism(&[v2(-0.004 * s, 0.0), v2(0.030 * s, -0.02), v2(0.022 * s, -0.24), v2(0.0, -0.29)].map(|p| if s > 0.0 { p } else { v2(p.x, p.y) }).iter().copied().rev().collect::<Vec<_>>(), 0.0, 0.006);
                g.mat(Mat::Wood, [0.52, 0.38, 0.22]);
                g.bar(v3(0.0, 0.012, 0.0), v3(s * -0.02, 0.016, 0.24), 0.012, 0.016, 7);
            });
        }
    }));
    b.interact(Interact::new("shears", "Look at the shears", Verb::Listen(&["Warm in the handles. The clippings on the grass are still wet at the ends."]), c + v3(-1.9, 0.04, 2.45), 0.24, 2.3));
    b.ghost("clippings", Support::Rests, |g| {
        for _ in 0..90 {
            let p = c + v3(-1.7 + r.s() * 0.55, 0.012, 1.95 + r.s() * 0.55);
            let a = r.f() * TAU;
            g.mat(Mat::Grass, shade(YEW, r.range(0.9, 1.6)));
            crate::places::ascent::leaf(g, p, Vec3::Y, v3(a.cos(), 0.1, a.sin()).normalize(), r.range(0.03, 0.07));
        }
    });
    later.push((yews, None));
    later
}

/// Where somebody put the knife down, and in which place.
pub fn beside_the_cake() -> (Vec3, usize) {
    (TEA + v3(-0.22, 0.74, 0.40), 1)
}

/// A wedge of oak on a loop of string.
pub fn wedge(g: &mut Geo) {
    g.mat(Mat::Wood, [0.62, 0.47, 0.28]);
    let (l, t, h) = (0.15, 0.045, 0.075);
    let p = [v3(-l, 0.0, t), v3(l, 0.0, t), v3(l, h, t), v3(-l, 0.008, t)];
    let q = p.map(|p| v3(p.x, p.y, -t));
    g.quad(p[0], p[1], p[2], p[3]);
    g.quad(q[1], q[0], q[3], q[2]);
    g.quad(p[3], p[2], q[2], q[3]);
    g.quad(p[1], q[1], q[2], p[2]);
    g.quad(p[0], p[3], q[3], q[0]);
    g.quad(q[0], q[1], p[1], p[0]);
    g.mat(Mat::Leather, [0.70, 0.60, 0.42]);
    let string: Vec<Vec3> = (0..16).map(|i| { let a = TAU * i as f32 / 16.0; v3(l + 0.055 - 0.060 * a.cos(), 0.035 - 0.028 * a.cos().abs(), 0.045 * a.sin()) }).collect();
    g.sweep(&ngon(5, 0.004, 0.0), &string, Vec3::Y, true, false);
}

/// How far a string between two hooks has come down, `t` of the way along it.
fn strung(a: Vec3, c: Vec3, t: f32) -> Vec3 {
    a.lerp(c, t) - Vec3::Y * a.distance(c) * 0.042 * 4.0 * t * (1.0 - t)
}

/// Smaller things that make it a town: lanterns for the evening, hats, lamps.
fn trimmings(w: &mut World, b: &mut AreaBuilder, area: usize) {
    // Strung across for the evening, and never lit: over the corners, where
    // they are in nobody's way and in front of nobody's clock.
    let h = hall();
    let ties = [
        (h.point(v3(-3.95, 4.9, -2.5)), side(1).point(v3(8.6, 5.1, 0.46))),
        (h.point(v3(3.95, 4.9, -5.0)), side(0).point(v3(-6.4, 5.1, 0.46))),
        (side(3).point(v3(-9.8, 5.1, 0.46)), side(2).point(v3(-9.8, 5.1, 0.46))),
        (side(1).point(v3(-8.0, 5.1, 0.46)), side(2).point(v3(13.4, 5.1, 0.46))),
        (side(0).point(v3(12.0, 5.1, 0.46)), side(3).point(v3(-12.0, 5.1, 0.46))),
    ];
    let dyes: [Tint; 5] = [[0.78, 0.26, 0.18], [0.86, 0.62, 0.20], [0.34, 0.50, 0.46], [0.84, 0.76, 0.58], [0.60, 0.30, 0.42]];
    let mut glow = Geo::default();
    b.ghost("lantern strings", Support::Fixed, |g| {
        // Each end of each on a hook, going in under somebody's eaves.
        g.mat(Mat::Iron, IRON);
        let hall = h.dir(Vec3::X);
        for (i, (a, c)) in ties.iter().enumerate() {
            let into = |k: usize| -side(k).dir(Vec3::Z);
            let (p, q) = [(hall, into(1)), (-hall, into(0)), (into(3), into(2)), (into(1), into(2)), (into(0), into(3))][i];
            for (e, d) in [(*a, p), (*c, q)] {
                g.bar(e - d * 0.03, e + d * 0.62, 0.011, 0.011, 6);
            }
        }
        for (i, (a, c)) in ties.iter().enumerate() {
            let l = a.distance(*c);
            let at = |t: f32| strung(*a, *c, t);
            g.mat(Mat::Leather, [0.16, 0.13, 0.10]);
            g.sweep(&ngon(4, 0.008, 0.0), &(0..=24).map(|k| at(k as f32 / 24.0)).collect::<Vec<_>>(), Vec3::Y, false, false);
            let n = (l / 1.9) as usize;
            for k in 1..n {
                let p = at(k as f32 / n as f32);
                let big = 0.17 + 0.05 * ((k * 7 + i * 3) % 3) as f32 * 0.5;
                let dye = dyes[(k + i * 2) % 5];
                g.mat(Mat::Leather, [0.16, 0.13, 0.10]);
                g.bar(p, p - Vec3::Y * 0.10, 0.004, 0.004, 4);
                g.at(p - Vec3::Y * 0.10, |g| paper_lantern(g, big, dye, false));
                // The same again, a hair larger, with a candle in it.
                glow.at(p - Vec3::Y * 0.10, |g| paper_lantern(g, big, [dye[0] * 0.42, dye[1] * 0.28, dye[2] * 0.13], true));
            }
        }
    }).far = false;
    let me = part(w, "lanterns-lit", area, Iso::ID, glow.mesh, Motion::Here, Drive::Flag("green:dusk"), 1.0, Noise::None);
    w.parts[me].solid = false;
    for (a, c) in ties {
        for t in [0.28f32, 0.72] {
            let p = strung(a, c, t);
            b.a.beacons.push(Beacon { flag: "green:dusk", pos: p - Vec3::Y * 0.3, size: 0.0, color: v3(1.0, 0.60, 0.26) * 1.3, reach: 10.0 });
        }
    }

    // The hatter's stall.
    let f = side(0);
    let at = Iso::new(f.point(v3(-21.2, 0.022, 1.25)), f.q);
    b.solid("hat stall", Support::Rests, |g| g.place(at.p, at.q, |g| {
        props::table(g, 1.5, 0.62, 0.78);
        for (i, (x, z)) in [(-0.45f32, 0.02f32), (0.04, -0.05), (0.50, 0.06)].into_iter().enumerate() {
            g.at(v3(x, 0.78, z), |g| {
                g.mat(Mat::Wood, [0.55, 0.42, 0.28]);
                let hh = [0.23f32, 0.10, 0.12][i];
                // As tall as the hat wants.
                g.lathe(&[v2(0.07, 0.0), v2(0.07, 0.012), v2(0.014, 0.022), v2(0.012, 0.085 + hh), v2(0.05, 0.100 + hh), v2(0.03, 0.118 + hh), v2(0.0, 0.122 + hh)], 14);
                let dye = [[0.09, 0.13, 0.11], [0.62, 0.52, 0.34], [0.30, 0.12, 0.10]][i];
                g.mat(Mat::Cloth, dye);
                g.at(Vec3::Y * 0.12, |g| g.lathe(&[v2(0.092, 0.006), v2(0.150, 0.0), v2(0.158, 0.012), v2(0.150, 0.012), v2(0.094, 0.014), v2(0.090, hh * 0.5), v2(if i == 0 { 0.104 } else { 0.080 }, hh), v2(0.0, hh + 0.006)], 26));
                g.mat(Mat::Cloth, [0.55, 0.20, 0.14]);
                g.at(Vec3::Y * 0.12, |g| g.lathe(&[v2(0.0945, 0.016), v2(0.0935, 0.052), v2(0.088, 0.052)], 26));
                if i == 0 {
                    g.mat(Mat::Paper, [0.92, 0.88, 0.76]);
                    g.place(v3(0.035, 0.165, 0.092), Quat::from_rotation_y(0.35) * Quat::from_rotation_z(-0.12), |g| g.boxy(v3(-0.030, -0.020, 0.0), v3(0.030, 0.042, 0.002)));
                }
            });
        }
    }));
    b.interact(Interact::new("hat", "Look at the tall hat", Verb::Listen(&["Bottle green, much sat on, with its price still stuck in the band. It would be too big for almost anybody."]), at.point(v3(-0.45, 1.02, 0.02)), 0.20, 2.3));

    // Lamp posts, that nobody has had to light.
    for (x, z) in [(19.3f32, 19.3f32), (-19.3, 19.3), (-19.3, -19.3), (19.3, -19.3)] {
        let mut top = 0.0;
        b.solid("lamp post", Support::Rests, |g| g.at(v3(x, 0.0, z), |g| top = crate::places::exchange::town::lamp_post(g)));
        b.a.beacons.push(Beacon { flag: "green:dusk", pos: v3(x, top, z), size: 0.42, color: v3(1.0, 0.62, 0.28) * 2.4, reach: 13.0 });
    }
}
