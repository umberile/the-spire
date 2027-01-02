//! Where the ferry comes in: a landing, a wave that had been about to come over
//! the sea wall, and the road up into the wood. -z is inland.

use super::kit::*;
use super::well::gas_lamp;
use super::wood::{Lay, Stood, Wood};
use crate::geo::*;
use crate::level::*;
use crate::places::exchange::town::{boat, cask, hull_at, TIMBER};
use crate::places::figures::{ball, boulder};
use crate::places::gothic::{shade, Tint};
use super::hedge::Hedges;
use super::ferry::{ferry, gate_bed, gate_shade, ivy, shade_on_water, water_gate, Shore, DRAWS, GATE, TRIP, OUT};
use crate::places::props::{self, BRASS};
use crate::rng::{fbm2, mix, noise2, smooth, Rng};
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The water. The top of the beach is about 0.
pub const WATER: f32 = -0.90;
/// The gate in it, and the landing: where the boards start and end.
const STAGE: (f32, f32) = (16.6, 21.4);
pub const DECK: f32 = WATER + 0.32;
const BOAT_X: f32 = -2.12;
pub const BERTH: f32 = 20.15;
const SEAWARD: f32 = TRIP - OUT + BERTH;
/// The sea wall, and the level at the top of it.
pub const WALL: f32 = 3.5;
pub const TOP: f32 = 3.0;
/// The bar across the road.
pub const BAR: Vec3 = Vec3::new(-2.55, TOP + 1.05, -8.2);
/// The cart, where it had got to.
pub const CART: f32 = -14.2;
/// The lamp-post.
pub const LAMP: Vec2 = Vec2::new(1.45, -21.6);
const SNOW: f32 = 3.0;
pub const FIRE: Vec2 = Vec2::new(-1.75, -17.3);
/// The dinghy: its keel on the sand, and its keel on the wave.
pub const LOW: Vec3 = Vec3::new(3.4, -0.27, 8.3);
pub const HIGH: Vec3 = Vec3::new(3.4, TOP - 0.205, WALL + 0.98);
const SMALL: f32 = 3.5;
/// The road, and which way it is going by the end.
const ROAD: [Vec2; 6] = [Vec2::new(0.0, -8.0), Vec2::new(0.0, -24.0), Vec2::new(1.3, -29.5), Vec2::new(5.2, -34.0), Vec2::new(10.0, -36.4), Vec2::new(17.4, -39.52)];
pub const TURN: f32 = -1.172;
pub const ON: Vec2 = Vec2::new(15.1, -38.55);

/// Off to one side of the road, and how far along it that is.
fn road(p: Vec2) -> (f32, f32) {
    let (mut best, mut so) = ((f32::MAX, 0.0), 0.0f32);
    for s in ROAD.windows(2) {
        let (d, l) = (s[1] - s[0], s[0].distance(s[1]));
        let t = ((p - s[0]).dot(d) / (l * l)).clamp(0.0, 1.0);
        let far = p.distance(s[0] + d * t);
        if far < best.0 {
            best = (far, so + l * t);
        }
        so += l;
    }
    best
}
pub fn outside(p: Vec2) -> f32 {
    let beach = (p.x.abs() - 9.5).max(WALL - p.y).max(p.y - 60.0);
    let front = (p.x.abs() - 10.5).max(p.y - WALL).max(-3.0 - p.y);
    let toll = (p.x.abs() - 3.7).max(-9.6 - p.y).max(p.y + 2.8);
    beach.min(front).min(toll).min(road(p).0 - 2.1)
}
pub fn lie(x: f32, z: f32) -> f32 {
    let p = v2(x, z);
    let d = outside(p);
    let up = TOP * smooth(WALL + 0.1, WALL - 0.5, z) + 2.5 * smooth(1.0, 18.0, road(p).1);
    let sand = -0.050 * (z - 4.0).max(0.0) - 0.105 * (z - 15.4).max(0.0);
    let open = smooth(34.0, 10.0, z - 0.25 * (x.abs() - 10.0).max(0.0));
    let hill = 3.3 * smooth(0.0, 3.2, d + 0.35 * noise2(p * 0.6, 704)) + (d - 2.5).clamp(0.0, 30.0) * 0.12 + 1.3 * fbm2(p * 0.06, 701, 3) * smooth(2.0, 8.0, d);
    (up + sand.max(-2.4)) + hill * open - 2.6 * (1.0 - open) * smooth(0.0, 6.0, d) + 0.05 * noise2(p * 0.5, 702)
}
pub const LAY: Lay = Lay { lie, outside, bare: |_| false, rock: |_, _| false };
pub fn on(x: f32, z: f32) -> Vec3 {
    LAY.on(x, z)
}

/// The same afternoon as everywhere else, seen from a road that has not turned
/// yet, and with the sea under it.
/// Where somebody is put down who has only just got here.
pub const ASHORE: Vec3 = Vec3::new(0.0, DECK + 0.01, 18.6);

pub fn light(h: f32) -> Env {
    let e = hour(h);
    Env { sun_dir: Quat::from_rotation_y(TURN) * e.sun_dir, mist_base: WATER, water: 0.30, ..e }
}

pub fn build(w: &mut World, woods: &Wood) -> usize {
    let area = w.areas.len();
    w.areas.push(Area { name: "the-landing", ..Default::default() });
    let mut b = AreaBuilder::new("the-landing", "The Landing");
    under_it(w, &mut b, area, "landing", light);
    b.a.spawn = Iso::yaw(ASHORE, 0.0);
    b.a.floor = WATER - 30.0;
    b.a.turned = "There are rocks, and then a good deal of water.";
    b.a.beyond = vec![
        (v3(-300.0, -60.0, WALL), v3(300.0, WATER + 0.06, 300.0)),
        (v3(-300.0, -60.0, -200.0), v3(-12.0, 90.0, 300.0)), (v3(12.0, -60.0, -20.0), v3(300.0, 90.0, 300.0)),
        (v3(-12.0, -60.0, -200.0), v3(-4.6, 90.0, -11.0)), (v3(4.6, -60.0, -20.0), v3(12.0, 90.0, -11.0)),
        (v3(-4.6, -60.0, -200.0), v3(40.0, 90.0, -46.0)), (v3(18.5, -60.0, -46.0), v3(60.0, 90.0, -20.0)),
    ];
    let clear = |p: Vec2| outside(p) < 2.4 || p.y > WALL - 2.0 + 0.5 * (p.x.abs() - 11.0).max(0.0);
    let all = LAY.stand(vec![
        Stood { at: v2(-7.4, -12.5), sort: 1, turn: 1.0, size: 1.0, tone: 1.02 },
        Stood { at: v2(6.9, -14.0), sort: 2, turn: 2.6, size: 1.0, tone: 0.98 },
        Stood { at: v2(-15.0, -2.5), sort: 0, turn: 4.2, size: 1.0, tone: 1.04 },
        Stood { at: v2(15.2, -1.5), sort: 2, turn: 0.4, size: 1.0, tone: 0.98 },
        Stood { at: v2(-5.6, -25.5), sort: 2, turn: 5.2, size: 1.0, tone: 0.96 },
    ], (200, 90), v2(2.0, -30.0), 95.0, 7091, &clear);
    b.solid("ground", Support::Shell, |g| LAY.land(g, &[(-50.0, -12.0, 1.3), (-12.0, 20.0, 0.55), (20.0, 50.0, 1.3)], &[(-50.0, -8.0, 0.7), (-8.0, 1.9, 0.5), (1.9, WALL + 0.6, 0.27)], v2(-130.0, -150.0), v2(130.0, WALL + 0.6)));
    b.solid("beach", Support::Shell, beach);
    b.ghost("roots", Support::Fixed, |g| LAY.roots(g, &all));
    b.rough("trunks", Support::Rests, |g| LAY.trunks(g, &all, &|_| 3.4));
    let sea = b.ghost("open water", Support::Floats, |g| {
        g.mat(Mat::Glow, [1.0; 3]);
        let o = 900.0f32;
        g.quad(v3(-o, WATER, o), v3(o, WATER, o), v3(o, WATER, 5.0), v3(-o, WATER, 5.0));
        for v in &mut g.mesh.verts {
            v.mat |= OVERHEAD;
        }
    });
    sea.shadowless = true;
    sea.solid = true;
    way(&mut b, "on", Iso::yaw(v3(ON.x, lie(ON.x, ON.y), ON.y), TURN), false, 7.5, 7.5, 7110);

    // The gate, from this side of it.
    let gate = Iso::yaw(v3(BOAT_X, WATER, SEAWARD), PI);
    b.solid("bed of the gate", Support::Shell, |g| g.place(gate.p, gate.q, gate_bed));
    b.solid("water gate", Support::Rests, |g| g.place(gate.p, gate.q, water_gate));
    b.portal("sea", gate, GATE);
    b.a.signs.push(Sign { text: "HIGH WATER", pose: Iso::new(gate.point(v3(0.0, 4.48, 0.372)), gate.q), w: 2.6, h: 0.16, size: 0.115, ink: [0.16, 0.14, 0.10], ..Default::default() });
    landing(&mut b, &gate);
    wall(&mut b);
    wave(w, area);
    toll(w, &mut b, area);
    cart(w, &mut b, area);
    winter(w, &mut b, area);
    left_there(&mut b);

    b.a.triggers.push(Trigger { id: "greenwood-landing", center: v3(0.0, 0.6, 18.4), half: v3(1.4, 1.6, 2.8), text: "Wet boards, and no wind at all. In front of you is a wave, and it has been in front of you for some time.", checkpoint: true });
    b.a.triggers.push(Trigger { id: "sea-front", center: v3(0.0, TOP + 1.0, 0.5), half: v3(9.0, 2.0, 2.4), text: "", checkpoint: true });
    b.a.triggers.push(Trigger { id: "up-the-road", center: on(3.5, -32.0) + Vec3::Y, half: v3(3.5, 2.0, 3.0), text: "Behind the snow there is a wood, and in the wood it is autumn, and has been about to stop being.", checkpoint: true });
    for (name, path) in [
        ("the beach", vec![v3(0.0, DECK, 16.8), on(0.0, 14.0), on(3.4, 11.4)]),
        ("the front", vec![on(3.4, 2.4), on(2.0, 0.0), on(-2.2, -3.0), on(-2.6, -5.6)]),
        ("up the road", vec![on(-0.4, -25.4), on(1.2, -29.4), on(5.2, -34.0), on(9.9, -36.4)]),
    ] {
        b.opening(name, &path);
    }
    woods.plant(&LAY, w, area, &all);
    for g in &w.areas[area].groves {
        b.a.groves.push(g.clone());
    }
    w.areas[area] = b.finish();
    w.areas[area].name = "the-landing";
    let mut yews = Hedges::default();
    ivy(&mut yews, &gate, 900);
    yews.plant(w, area);
    ferry(w, area, &Shore {
        boat: "boat-wood",
        home: Iso::yaw(v3(BOAT_X, WATER - DRAWS, BERTH + TRIP), PI),
        by: Vec3::NEG_Z * TRIP,
        here: 1.0,
        post: v3(-1.05, DECK + 0.55, STAGE.0 + 0.55),
        bell: Iso::yaw(v3(1.05, DECK + 1.24, STAGE.1 - 0.10), -FRAC_PI_2 - 0.5),
    });
    LAY.loose(w, area, (v2(-14.0, -44.0), v2(20.0, WALL - 0.4)), 6200, &|p| p.distance(LAMP) < 3.8 || p.y > -3.0 && p.x.abs() < 11.0 && noise2(p * 0.5, 720) > -0.15);
    LAY.bracken(w, area, (v2(-26.0, -56.0), v2(34.0, 2.0)), 2600, &|p| outside(p) > 0.9 && p.y < 0.5);
    let m = super::wood::aloft(lie, v3(-9.0, TOP + 0.3, -18.0), v3(9.0, TOP + 9.0, 3.0), 420, 7130, &|p| p.y > lie(p.x, p.z) + 0.3);
    seen(w, area, "ride-air", Iso::ID, m, Motion::Slide(v3(-3.0, -11.0, -3.0)), Drive::Flag("evening"), 0.18, Noise::None);
    area
}

/// Sand, wet sand, and leaves as far down it as they had got.
fn beach(g: &mut Geo) {
    let line = |fine: (f32, f32, f32), lo: f32, hi: f32| {
        let n = ((fine.1 - fine.0) / fine.2).round() as usize;
        let mut v: Vec<f32> = (0..=n).map(|i| mix(fine.0, fine.1, i as f32 / n as f32)).collect();
        let (mut a, mut b, mut s) = (fine.0, fine.1, fine.2);
        while a > lo { s *= 1.2; a -= s; v.insert(0, a.max(lo)); }
        s = fine.2;
        while b < hi { s *= 1.2; b += s; v.push(b.min(hi)); }
        v
    };
    let (xs, zs) = (line((-13.0, 13.0, 0.5), -130.0, 130.0), line((WALL + 0.35, 27.0, 0.45), WALL + 0.35, 60.0));
    let at = |x: f32, z: f32| lie(x, z) - 0.05 * smooth(WALL + 0.9, WALL + 0.4, z);
    for x in xs.windows(2) {
        for z in zs.windows(2) {
            let m = v2((x[0] + x[1]) * 0.5, (z[0] + z[1]) * 0.5);
            let soil = lie(m.x, m.y) - WATER > 1.15 + 0.2 * noise2(m * 0.7, 705) && outside(m) > 0.4;
            g.mat(if soil { Mat::Litter } else { Mat::Lawn }, [1.0; 3]);
            let first = g.mesh.verts.len();
            let q = [(x[0], z[1]), (x[1], z[1]), (x[1], z[0]), (x[0], z[0])].map(|(x, z)| {
                let y = at(x, z);
                let up = LAY.up(x, z);
                if soil {
                    g.tint = [1.35, 1.4, 1.3];
                } else {
                    let wet = smooth(0.50, 0.04, y - WATER + 0.06 * noise2(v2(x, z) * 0.5, 706));
                    let k = 1.0 + 0.10 * noise2(v2(x, z) * 0.9, 707);
                    g.tint = (v3(0.60, 0.48, 0.32) * k).lerp(v3(0.27, 0.215, 0.15), wet).into();
                }
                g.vert(v3(x, y, z), up, v2(x, z))
            });
            if LAY.up(m.x, m.y).y < 0.9 {
                g.mesh.verts[first..].iter_mut().for_each(|v| v.mat |= FROM_SIDES);
            }
            g.index3(q[0], q[1], q[2]);
            g.index3(q[0], q[2], q[3]);
        }
    }
}

/// Boards on posts, a seat to wait on, and the book.
fn landing(b: &mut AreaBuilder, gate: &Iso) {
    b.solid("landing", Support::Rests, |g| {
        let (z0, z1) = STAGE;
        let n = ((z1 - z0) / 0.235).round() as usize;
        for k in 0..n {
            let z = z0 + (z1 - z0) * k as f32 / n as f32;
            g.mat(Mat::Wood, shade([0.50, 0.45, 0.37], 0.90 + 0.06 * ((k * 7) % 4) as f32));
            g.bevel(v3(-1.15, DECK - 0.06, z + 0.006), v3(1.15, DECK, z + (z1 - z0) / n as f32 - 0.006), 0.008);
        }
        g.mat(Mat::Wood, TIMBER);
        for x in [-1.05f32, 1.05] {
            g.bevel(v3(x - 0.06, DECK - 0.20, z0), v3(x + 0.06, DECK - 0.055, z1), 0.01);
            for (k, z) in [z0 + 0.55, (z0 + z1) * 0.5, z1 - 0.10].into_iter().enumerate() {
                let up = if k == 1 { -0.02 } else if x > 0.0 && k == 2 { 1.36 } else { 0.75 };
                g.bar(v3(x, lie(x, z) - 0.8, z), v3(x, DECK + up, z), 0.085, 0.080, 9);
                if lie(x, z) < WATER - 0.05 {
                    g.mat(Mat::Wood, [0.075, 0.095, 0.055]);
                    g.bar(v3(x, WATER - 0.40, z), v3(x, WATER + 0.045, z), 0.093, 0.089, 9);
                    g.mat(Mat::Wood, shade(TIMBER, 0.45));
                    g.bar(v3(x, WATER + 0.03, z), v3(x, WATER + 0.105, z), 0.087, 0.0845, 9);
                    g.mat(Mat::Wood, TIMBER);
                }
            }
        }
    });
    b.ghost("water in the shade", Support::Floats, |g| {
        for x in [-1.05f32, 1.05] {
            let ring: Vec<(Vec3, Vec3)> = (0..=14).map(|i| { let (s, c) = (TAU * i as f32 / 14.0).sin_cos(); (v3(x + 0.085 * c, 0.0, STAGE.1 - 0.10 + 0.085 * s), v3(c, 0.0, s) * 0.15) }).collect();
            shade_on_water(g, WATER + 0.004, &ring);
        }
        gate_shade(g, gate);
    })
    .shadowless = true;
    let bell = Iso::yaw(v3(1.05, DECK + 1.24, STAGE.1 - 0.10), -FRAC_PI_2 - 0.5);
    b.solid("landing bell", Support::Fixed, |g| g.place(bell.point(Vec3::Z * 0.085), bell.q, super::ferry::landing_bell));
    // A box to sit on, on the boards, and the book on it.
    let seat = v3(0.74, DECK, 17.5);
    b.solid("fish box", Support::Rests, |g| g.place(seat, Quat::from_rotation_y(0.06), |g| {
        g.mat(Mat::Wood, [0.56, 0.48, 0.36]);
        for k in 0..3 {
            g.bevel(v3(-0.24, 0.14 * k as f32 + 0.004, -0.36), v3(0.24, 0.14 * k as f32 + 0.134, 0.36), 0.006);
        }
        g.bevel(v3(-0.26, 0.418, -0.38), v3(0.26, 0.445, 0.38), 0.006);
    }));
    b.solid("ferry book", Support::Rests, |g| g.place(seat + v3(0.0, 0.446, 0.02), Quat::from_rotation_y(FRAC_PI_2), |g| props::open_book(g, 0.34, [0.14, 0.19, 0.24], 13)));
    b.interact(Interact::new("ferry-book", "Read the ferry book", Verb::Read("ferry-book"), seat + v3(0.0, 0.49, 0.02), 0.26, 2.3));
    // What keeps the beach to its own size.
    let rocks: Vec<Mesh> = (0..4).map(|k| boulder(730 + k)).collect();
    b.solid("rocks", Support::Rests, |g| {
        let mut r = Rng::new(7140);
        for i in 0..46 {
            let s = if i % 2 == 0 { 1.0f32 } else { -1.0 };
            let z = mix(4.6, 27.0, (i / 2) as f32 / 23.0) + r.s() * 0.4;
            let x = s * (10.3 + 0.9 * r.f() + 0.05 * (z - 12.0).max(0.0));
            let k = r.range(1.2, 2.3);
            g.mat(Mat::Cliff, shade([0.62, 0.60, 0.56], r.range(0.75, 1.05)));
            g.place(v3(x, lie(x, z).max(WATER - 0.9) + 0.1 * k, z), Quat::from_rotation_y(r.f() * TAU), |g| g.with(Affine3A::from_scale(v3(1.0, r.range(0.75, 1.25), 1.0) * k), |g| g.add_dyed(&rocks[i % 4])));
        }
    });
}

/// The sea wall, and the front along the top of it.
fn wall(b: &mut AreaBuilder) {
    const STONE: Tint = [0.58, 0.55, 0.48];
    b.solid("sea wall", Support::Shell, |g| {
        g.mat(Mat::Ashlar, STONE);
        g.boxy(v3(-16.0, -1.2, WALL - 0.7), v3(16.0, TOP - 0.10, WALL));
        g.mat(Mat::Ashlar, [0.20, 0.24, 0.15]);
        g.boxy(v3(-16.0, -1.2, WALL - 0.2), v3(16.0, 0.62, WALL + 0.02));
        g.mat(Mat::Carved, shade(STONE, 1.12));
        let mut x = -16.0f32;
        let mut r = Rng::new(7150);
        while x < 16.0 {
            let e = (x + r.range(1.1, 1.7)).min(16.0);
            g.bevel(v3(x + 0.005, TOP - 0.12, WALL - 0.55), v3(e - 0.005, TOP + 0.04, WALL + 0.07), 0.018);
            x = e;
        }
        // Setts, as far as the bar.
        g.mat(Mat::Cobble, [0.50, 0.48, 0.44]);
        for (x0, x1, z0, z1) in [(-10.4f32, 10.4f32, -2.9f32, WALL - 0.54), (-3.5, 3.5, -9.4, -2.9)] {
            g.boxy(v3(x0, TOP - 0.7, z0), v3(x1, TOP + 0.085, z1));
        }
    });
    b.solid("railing", Support::Rests, |g| {
        // With a way down to boats, and one the cart is going to make.
        let z = WALL - 0.28;
        for (a, c) in [(-9.6f32, -1.5f32), (1.5, 2.45), (4.35, 9.6)] {
            let n = ((c - a) / 1.3).ceil() as usize;
            g.mat(Mat::Iron, BLACK);
            for i in 0..=n {
                let x = mix(a, c, i as f32 / n as f32);
                g.bar(v3(x, TOP - 0.25, z), v3(x, TOP + 1.06, z), 0.032, 0.026, 8);
                g.at(v3(x, TOP + 1.06, z), |g| g.with(Affine3A::from_scale(Vec3::splat(0.052)), |g| ball(g, 9)));
            }
            for y in [0.52f32, 1.0] {
                g.bar(v3(a, TOP + y, z), v3(c, TOP + y, z), 0.019, 0.019, 7);
            }
        }
    });
    // Two posts for boats, and a seat.
    b.solid("bollards", Support::Rests, |g| {
        g.mat(Mat::Iron, [0.16, 0.16, 0.17]);
        for x in [-0.95f32, 0.95] {
            g.at(v3(x, TOP + 0.02, WALL - 0.20), |g| g.lathe(&[v2(0.15, 0.0), v2(0.12, 0.06), v2(0.105, 0.34), v2(0.16, 0.42), v2(0.155, 0.50), v2(0.0, 0.55)], 16));
        }
    });
    b.solid("bench on the front", Support::Rests, |g| g.at(v3(-6.4, TOP + 0.085, 0.2), |g| {
        g.mat(Mat::Wood, [0.50, 0.42, 0.30]);
        for k in 0..4 {
            g.bevel(v3(-0.95, 0.43, -0.22 + 0.12 * k as f32), v3(0.95, 0.47, -0.115 + 0.12 * k as f32), 0.008);
        }
        g.mat(Mat::Iron, BLACK);
        for x in [-0.8f32, 0.8] {
            g.bevel(v3(x - 0.03, -0.05, -0.20), v3(x + 0.03, 0.435, 0.24), 0.01);
        }
    }));
    paper(b, "shore-card", "Read the postcard", "shore-card", Iso::new(v3(-6.1, TOP + 0.085 + 0.473, 0.22), Quat::from_rotation_y(-0.3) * Quat::from_rotation_x(-FRAC_PI_2)), v2(0.15, 0.10));
}

/// How high the wave stands, `t` of the way round from its back to its front.
const CURL: [(f32, f32); 15] = [(6.2, -0.5), (4.7, 0.30), (3.5, 1.20), (2.6, 2.15), (1.9, 2.95), (1.2, 3.55), (0.5, 3.84), (-0.15, 3.76), (-0.62, 3.40), (-0.74, 3.10), (-0.48, 3.16), (-0.10, 3.02), (0.28, 2.30), (0.34, 1.2), (0.10, -0.4)];

fn wave(w: &mut World, area: usize) {
    let mut g = Geo::default();
    let (n, m) = (200usize, CURL.len() - 1);
    // Points between those, and round.
    let prof = |t: f32| {
        let i = (t as usize).min(m - 1);
        let f = t - i as f32;
        let p = |k: isize| { let q = CURL[k.clamp(0, m as isize) as usize]; v2(q.0, q.1) };
        let (a, b, c, d) = (p(i as isize - 1), p(i as isize), p(i as isize + 1), p(i as isize + 2));
        (b * 2.0 + (c - a) * f + (a * 2.0 - b * 5.0 + c * 4.0 - d) * f * f + (b * 3.0 - a - c * 3.0 + d) * f * f * f) * 0.5
    };
    let rows = m * 4;
    let crest = WALL + 0.72;
    let at = |i: usize, j: usize| {
        let x = mix(-12.5, 12.5, i as f32 / n as f32);
        let q = prof(j as f32 / 4.0);
        let near = smooth(3.4, 1.5, (x - HIGH.x).abs());
        let k = mix(1.0 + 0.10 * (x * 0.42 + 0.8).sin() + 0.05 * (x * 1.13).sin(), 0.715, near) * mix(1.0, 0.72, smooth(8.0, 12.5, x.abs()));
        let rough = (0.045 * noise2(v2(x * 1.3, j as f32 * 0.5), 711) + 0.05 * noise2(v2(x * 3.9, j as f32 * 0.8), 719) * smooth(20.0, 26.0, j as f32)) * smooth(0.3, 1.2, q.y);
        v3(x, q.y * k + rough + 0.05, crest + q.x * (1.0 + 0.06 * (x * 0.7).sin()) + 0.10 * noise2(v2(x * 0.8, 3.0), 712))
    };
    let mut row: Vec<Vec<u32>> = vec![];
    g.mat(Mat::Marble, [1.0; 3]);
    for i in 0..=n {
        row.push((0..=rows).map(|j| {
            let p = at(i, j);
            let (a, c) = (at(i, (j + 1).min(rows)) - at(i, j.saturating_sub(1)), at((i + 1).min(n), j) - at(i.saturating_sub(1), j));
            let up = c.cross(a).normalize_or(Vec3::Y);
            // The back of it is in its own shade, all of it.
            let up = (up + Vec3::Z * 0.45 * smooth(26.0, 20.0, j as f32)).normalize();
            // Bottle green where it is thick, lighter at the top, white where it turns over.
            let high = smooth(0.8, 3.6, p.y);
            let foam = smooth(17.0, 25.0, j as f32 + 5.0 * noise2(v2(p.x * 1.1, 2.0), 713)) * smooth(46.0, 38.0, j as f32) * mix(1.0, smooth(-0.30, 0.18, noise2(v2(p.x * 2.6, j as f32 * 0.42), 717) + 0.5 * noise2(v2(p.x * 7.0, j as f32 * 1.1), 718)), smooth(24.0, 29.0, j as f32))
                + 0.7 * smooth(0.05, 0.0, noise2(v2(p.x * 0.55, j as f32 * 0.17), 714).abs()) * smooth(2.0, 20.0, j as f32);
            g.tint = v3(0.020, 0.075, 0.075).lerp(v3(0.085, 0.27, 0.22), high).lerp(v3(0.90, 0.93, 0.92), foam.clamp(0.0, 1.0)).into();
            g.vert(p, up, v2(p.x, j as f32 * 0.1))
        }).collect());
    }
    for i in 0..n {
        for j in 0..rows {
            let q = [row[i][j], row[i + 1][j], row[i + 1][j + 1], row[i][j + 1]];
            g.index3(q[0], q[1], q[2]);
            g.index3(q[0], q[2], q[3]);
        }
    }
    // Spray, thrown up and not come down; and the lip of it, in lumps.
    let mut r = Rng::new(7160);
    for i in 0..90 {
        let x = mix(-11.6, 11.6, i as f32 / 89.0) + 0.12 * r.s();
        if (x - HIGH.x).abs() < 2.1 {
            continue;
        }
        let k = ((x + 12.5) / 25.0 * n as f32) as usize;
        let p = at(k, 32);
        billow(&mut g, p + v3(0.0, 0.05 + 0.10 * r.s(), 0.10 * r.s()), r.range(0.07, 0.15), [1.0, 1.0, 1.0], 7170 + i);
    }
    g.mat(Mat::Wax, [0.88, 0.93, 0.93]);
    for _ in 0..420 {
        let x = 11.8 * r.s();
        if (x - HIGH.x).abs() < 1.9 {
            continue;
        }
        let k = ((x + 12.5) / 25.0 * n as f32) as usize;
        let p = at(k, 30) + v3(0.0, 0.15 + 1.5 * r.f().powi(2), -0.35 - 1.3 * r.f());
        let s = r.range(0.006, 0.020);
        g.with(Affine3A::from_scale_rotation_translation(v3(s, s * 1.3, s), Quat::IDENTITY, p), |g| ball(g, 7));
    }
    let hull = boxes(&[(v3(-12.5, -0.6, WALL + 0.75), v3(HIGH.x - 1.9, 3.5, WALL + 3.6)), (v3(HIGH.x - 1.9, -0.6, WALL + 0.75), v3(HIGH.x + 1.9, 2.55, WALL + 3.6)), (v3(HIGH.x + 1.9, -0.6, WALL + 0.75), v3(12.5, 3.5, WALL + 3.6))]);
    let down = v3(0.0, -5.4, 0.0);
    let k = both(w, area, "wave", Iso::ID, g.mesh, hull, Motion::Slide(down), Drive::Flag("wave"), 0.62, Noise::Leaves);
    w.parts[k].flies = true;
    // What there is of it afterwards, going back where it came from.
    let mut g = Geo::default();
    g.mat(Mat::Wax, [0.88, 0.91, 0.90]);
    for s in 0..5 {
        let z = 6.2 + 2.1 * s as f32;
        let line: Vec<Vec3> = (0..=70).map(|i| { let x = mix(-9.6, 9.6, i as f32 / 70.0); let z = z + 0.5 * (x * 0.5 + s as f32 * 1.7).sin() + 0.3 * noise2(v2(x * 0.9, s as f32), 715); v3(x, lie(x, z) + 0.016, z) }).collect();
        for i in 0..70 {
            let wide = |i: usize| 0.075 * smooth(-0.15, 0.35, noise2(v2(i as f32 * 0.17, s as f32 * 9.0), 716)) + 0.0005;
            let d = |i: usize| Vec3::Z * wide(i);
            g.quad(line[i] + d(i), line[i + 1] + d(i + 1), line[i + 1] - d(i + 1), line[i] - d(i));
        }
    }
    let k2 = seen(w, area, "foam on the sand", Iso::ID, g.mesh, Motion::Here, Drive::Flag("wave"), 1.0, Noise::None);
    w.parts[k2].flies = true;

    // A dinghy, which the wave had picked up.
    let mut g = Geo::default();
    let turn = Quat::IDENTITY;
    g.place(Vec3::ZERO, turn, |g| boat(g, SMALL, [0.16, 0.28, 0.46]));
    g.mat(Mat::Wood, [0.56, 0.48, 0.36]);
    let half = |x: f32| (0..60).map(|k| k as f32 * 0.012).take_while(|z| hull_z(x, *z) < 0.17).last().unwrap_or(0.0);
    for k in 0..5 {
        let z = -0.40 + 0.20 * k as f32;
        let mut x = 0.0f32;
        while x < SMALL * 0.42 && half(x) > z.abs() + 0.04 {
            x += 0.05;
        }
        if x > 0.2 {
            g.bevel(v3(-x, 0.175, z - 0.096), v3(x, 0.205, z + 0.096), 0.006);
        }
    }
    let gap = 0.50;
    let mut h = vec![(v3(-1.15, 0.03, -0.46), v3(1.15, 0.205, 0.46))];
    for s in [-1.0f32, 1.0] {
        let (z0, z1) = ((s * 0.46).min(s * 0.56), (s * 0.46).max(s * 0.56));
        h.push((v3(-1.25, 0.03, z0), v3(-gap, 1.25, z1)));
        h.push((v3(gap, 0.03, z0), v3(1.25, 1.25, z1)));
        h.push((v3((s * 1.15).min(s * 1.25), 0.03, -0.5), v3((s * 1.15).max(s * 1.25), 1.25, 0.5)));
    }
    let k3 = both(w, area, "dinghy", Iso::new(HIGH, Quat::IDENTITY), own(g.mesh), boxes(&h), Motion::Slide(LOW - HIGH), Drive::Flag("wave"), 0.55, Noise::None);
    w.parts[k3].flies = true;
    w.stopped.push(Stopped {
        parts: vec![k, k3],
        flag: "wave",
        words: ["Let it break", "Send it back up"],
        behind: vec![(v3(-12.5, -1.5, WALL - 0.1), v3(12.5, 1.6, WALL + 4.6))],
        mind: "You would be underneath it. It would be better to be in something that floats.",
        ..Default::default()
    });
}

/// How high the skin of the dinghy is, so far along and so far across.
fn hull_z(x: f32, z: f32) -> f32 {
    let t = x / SMALL + 0.5;
    for v in 1..=40 {
        let p = hull_at(SMALL, SMALL * 0.17, SMALL * 0.13, t.clamp(0.02, 0.98), v as f32 / 40.0, 1.0).0;
        if p.z.abs() >= z {
            return p.y;
        }
    }
    9.0
}

fn toll(w: &mut World, b: &mut AreaBuilder, area: usize) {
    // A box for whoever takes the money.
    let at = v3(-3.15, TOP + 0.085, -6.4);
    b.solid("toll box", Support::Rests, |g| g.place(at + v3(-0.45, 0.0, 0.0), Quat::from_rotation_y(FRAC_PI_2), |g| {
        g.mat(Mat::Wood, [0.30, 0.36, 0.30]);
        for (a, c) in [(v3(-0.55, -0.1, -0.50), v3(0.55, 2.15, -0.44)), (v3(-0.55, -0.1, -0.5), v3(-0.49, 2.15, 0.42)), (v3(0.49, -0.1, -0.5), v3(0.55, 2.15, 0.42)), (v3(-0.55, -0.1, 0.36), v3(0.55, 0.98, 0.42))] {
            g.bevel(a, c, 0.010);
        }
        g.mat(Mat::Wood, [0.56, 0.46, 0.32]);
        g.bevel(v3(-0.60, 0.96, 0.26), v3(0.60, 1.00, 0.52), 0.010);
        g.mat(Mat::Slate, [0.34, 0.35, 0.40]);
        for s in [-1.0f32, 1.0] {
            g.place(v3(s * 0.34, 2.28, -0.04), Quat::from_rotation_z(-s * 0.52), |g| g.bevel(v3(-0.44, -0.02, -0.60), v3(0.44, 0.02, 0.62), 0.008));
        }
        g.mat(Mat::Wood, [0.30, 0.36, 0.30]);
        g.boxy(v3(-0.18, 2.1, -0.49), v3(0.18, 2.34, -0.45));
        g.boxy(v3(-0.18, 2.1, 0.37), v3(0.18, 2.34, 0.41));
        g.boxy(v3(-0.55, 2.08, 0.36), v3(0.55, 2.16, 0.42));
    }));
    board(b, "tolls", Iso::yaw(v3(-3.68, TOP + 1.60, -8.9), 0.55), (0.92, 0.94), 0.062, "TOLLS\n\nOn foot . . . 1\nOn a horse . . 2\nUnder a horse . 1\nA cart . . . . 4\nA cart, unattended,\nno charge has been agreed", [0.86, 0.82, 0.70], [0.13, 0.10, 0.08]);
    b.solid("toll board post", Support::Rests, |g| {
        g.mat(Mat::Wood, TIMBER);
        let p = v3(-3.68, TOP, -8.9) + Quat::from_rotation_y(0.55) * v3(0.0, 0.0, -0.05);
        g.bar(p - Vec3::Y * 0.3, p + Vec3::Y * 2.15, 0.055, 0.050, 9);
    });
    // The bar itself, which was being lifted for somebody.
    b.solid("bar posts", Support::Rests, |g| {
        g.mat(Mat::Wood, [0.88, 0.85, 0.76]);
        for z in [-0.13f32, 0.13] {
            g.bevel(v3(BAR.x - 0.10, TOP - 0.3, BAR.z + z - 0.05), v3(BAR.x + 0.10, BAR.y + 0.22, BAR.z + z + 0.05), 0.012);
        }
        g.mat(Mat::Iron, BLACK);
        g.bar(BAR - Vec3::Z * 0.22, BAR + Vec3::Z * 0.22, 0.026, 0.026, 8);
        g.mat(Mat::Wood, [0.88, 0.85, 0.76]);
        g.bevel(v3(2.45, TOP - 0.3, BAR.z - 0.16), v3(2.66, TOP + 1.36, BAR.z + 0.16), 0.012);
        g.mat(Mat::Wood, OLD);
        g.bar(v3(-2.74, TOP - 0.3, BAR.z), v3(-2.74, TOP + 1.34, BAR.z), 0.045, 0.040, 8);
        // Hurdles from there to the bank, either side.
        for s in [-1.0f32, 1.0] {
            g.mat(Mat::Wood, OLD);
            let (a, c) = (if s < 0.0 { -4.3 } else { 2.58 }, if s < 0.0 { -2.70f32 } else { 4.3 });
            for y in [0.35f32, 0.75, 1.15] {
                g.bevel(v3(a, TOP + y, BAR.z - 0.03), v3(c, TOP + y + 0.11, BAR.z + 0.03), 0.008);
            }
        }
    });
    let tilt = 0.10f32;
    let mut g = Geo::default();
    for k in 0..8 {
        g.mat(Mat::Wax, if k % 2 == 0 { [0.66, 0.14, 0.10] } else { [0.90, 0.87, 0.78] });
        let (a, c) = (-0.35 + 0.685 * k as f32, -0.35 + 0.685 * (k + 1) as f32);
        g.bar(v3(a, 0.0, 0.0), v3(c, 0.0, 0.0), 0.062 - 0.002 * k as f32, 0.060 - 0.002 * k as f32, 10);
    }
    g.mat(Mat::Iron, [0.20, 0.20, 0.21]);
    g.bevel(v3(-0.86, -0.22, -0.11), v3(-0.34, 0.20, 0.11), 0.02);
    let h = boxes(&[(v3(-0.86, -0.22, -0.11), v3(0.0, 0.20, 0.11)), (v3(0.0, -1.1, -0.09), v3(5.1, 1.1, 0.09))]);
    let q = Quat::from_rotation_z(tilt);
    let k = both(w, area, "toll bar", Iso::new(BAR, q), g.mesh, h, Motion::Turn { axis: Vec3::Z, angle: 1.28 }, Drive::Flag("toll-up"), 1.0, Noise::Wood);
    w.stopped.push(Stopped { parts: vec![k], flag: "toll-up", words: ["Let it go up", "Let it come down"], until: "cart", ..Default::default() });
    notice(b, "shore-toll", "Read the notice", "shore-toll", Iso::yaw(v3(2.9, TOP + 0.085, -5.6), -0.45));
}

fn cart(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let mut g = Geo::default();
    let bed = 0.86f32;
    g.mat(Mat::Wood, [0.46, 0.34, 0.22]);
    g.bevel(v3(-0.86, bed - 0.09, -1.45), v3(0.86, bed, 1.45), 0.012);
    for s in [-1.0f32, 1.0] {
        for y in [0.14f32, 0.38] {
            g.bevel(v3(s * 0.86 - 0.025, bed + y, -1.42), v3(s * 0.86 + 0.025, bed + y + 0.15, 1.42), 0.008);
        }
        for z in [-1.36f32, -0.45, 0.45, 1.36] {
            g.bevel(v3(s * 0.90 - 0.035, bed - 0.05, z - 0.04), v3(s * 0.90 + 0.035, bed + 0.60, z + 0.04), 0.008);
        }
        // Shafts, with no horse.
        g.bar(v3(s * 0.48, bed - 0.05, 1.3), v3(s * 0.40, bed - 0.34, 3.1), 0.045, 0.030, 8);
        // Wheels.
        for z in [-0.88f32, 0.88] {
            g.place(v3(s * 1.04, 0.56, z), Quat::from_rotation_y(FRAC_PI_2), |g| {
                let ring: Vec<Vec3> = (0..30).map(|i| { let t = TAU * i as f32 / 30.0; v3(t.cos(), t.sin(), 0.0) * 0.52 }).collect();
                g.mat(Mat::Wood, [0.60, 0.20, 0.13]);
                g.sweep(&[v2(-0.035, -0.040), v2(0.030, -0.040), v2(0.030, 0.040), v2(-0.035, 0.040)], &ring, Vec3::Z, true, false);
                for i in 0..10 {
                    let t = TAU * i as f32 / 10.0;
                    g.bar(Vec3::ZERO, v3(t.cos(), t.sin(), 0.0) * 0.50, 0.026, 0.020, 6);
                }
                g.place(Vec3::ZERO, Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.11), v2(0.07, -0.11), v2(0.095, 0.0), v2(0.07, 0.11), v2(0.0, 0.11)], 12));
                g.mat(Mat::Iron, [0.22, 0.22, 0.23]);
                let ring: Vec<Vec3> = ring.iter().map(|p| *p * (0.548 / 0.52)).collect();
                g.sweep(&[v2(-0.012, -0.045), v2(0.012, -0.045), v2(0.012, 0.045), v2(-0.012, 0.045)], &ring, Vec3::Z, true, false);
            });
        }
    }
    g.mat(Mat::Iron, BLACK);
    for z in [-0.88f32, 0.88] {
        g.bar(v3(-1.1, 0.56, z), v3(1.1, 0.56, z), 0.032, 0.032, 8);
        g.bevel(v3(-0.5, 0.56, z - 0.07), v3(0.5, bed - 0.08, z + 0.07), 0.01);
    }
    // Barrels of something, and one that is leaving.
    for (x, z) in [(-0.42f32, -1.0f32), (0.42, -1.0), (-0.42, -0.20), (0.42, -0.20), (-0.42, 0.62), (0.42, 0.62)] {
        g.at(v3(x, bed, z), |g| cask(g, 0.335, 0.86, false));
    }
    g.mat(Mat::Cloth, HEMP);
    for z in [-1.0f32, 0.62] {
        rope(&mut g, v3(-0.89, bed + 0.52, z), v3(0.89, bed + 0.52, z), -0.44, 0.016);
    }
    let y = |z: f32| lie(0.0, z).max(if z > -9.4 { TOP + 0.085 } else { -9.0 }) + 0.005;
    let pts: Vec<Vec3> = [CART, -12.6, -11.0, -9.4, -7.0, -4.0, -1.0, 0.85].map(|z| v3(0.0, y(z) + if z < -9.0 { 0.07 } else { 0.0 }, z)).to_vec();
    let h = boxes(&[(v3(-1.12, 0.05, -1.5), v3(1.12, 1.75, 1.5)), (v3(-0.55, 0.40, 1.5), v3(0.55, 0.95, 3.1))]);
    let k = both(w, area, "runaway cart", Iso::ID, own(g.mesh), h, Motion::Along { way: Way::carried(&pts), soft: 0.22 }, Drive::Flag("cart"), 0.42, Noise::Wood);
    w.parts[k].flies = true;
    w.stopped.push(Stopped {
        parts: vec![k],
        flag: "cart",
        words: ["Let it run", "Send it back up the road"],
        lets: vec![("toll-up", true, "It would get as far as the bar, and then there would be a cart and a bar.")],
        under: vec![(v3(-1.45, TOP - 0.5, CART), v3(1.45, TOP + 4.0, WALL))],
        mind: "It is pointing at you. Stand somewhere else.",
        until: "thawed",
        ..Default::default()
    });
    // Hedges of brushwood to the road where it is narrow, so that it fills it.
    b.solid("wattle", Support::Rests, |g| {
        let mut r = Rng::new(7190);
        for s in [-1.0f32, 1.0] {
            for k in 0..10 {
                let z = -9.9 - 0.95 * k as f32;
                let x = s * (1.72 + 0.04 * r.s());
                let p = on(x, z);
                g.mat(Mat::Wood, shade(OLD, r.range(0.75, 1.0)));
                g.bar(p - Vec3::Y * 0.35, p + v3(0.03 * r.s(), 1.18 + 0.1 * r.f(), 0.03 * r.s()), 0.040, 0.032, 7);
                if k < 9 {
                    let q = on(s * 1.72, z - 0.95);
                    for j in 0..9 {
                        let y = 0.10 + 0.115 * j as f32;
                        g.mat(Mat::Wood, shade([0.52, 0.42, 0.30], r.range(0.7, 1.1)));
                        let side = if (j + k) % 2 == 0 { 0.045 } else { -0.045 };
                        let m = (p + q) * 0.5;
                        g.sweep(&ngon(5, 0.024, 0.0), &[p + Vec3::Y * y, v3(m.x + side, m.y + y, m.z), q + Vec3::Y * y], Vec3::Y, false, true);
                    }
                }
            }
        }
    });
}

// ---- Winter, about six yards of it ----

/// How deep it lies for good.
fn deep(x: f32, z: f32) -> f32 {
    let p = v2(x, z);
    let rim = SNOW + 0.75 * noise2(p * 0.55, 40) + 0.30 * noise2(p * 1.9, 41);
    let t = (rim - p.distance(LAMP)) / 1.5 - 3.0 * smooth(0.3, 1.3, outside(p));
    let bed = 0.13 * smooth(0.0, 1.0, t) + 0.05 * t.clamp(-1.0, 0.2);
    bed + smooth(1.0, 0.0, t.abs()) * (0.022 * noise2(p * 4.6, 42) + 0.012 * noise2(p * 11.0, 43)) + 0.02 * noise2(p * 1.3, 44) * smooth(0.2, 1.0, t)
}
fn snow(x: f32, z: f32) -> f32 {
    lie(x, z) + deep(x, z).max(-0.06 - 0.6 * smooth(0.2, 1.2, outside(v2(x, z))))
}

fn winter(w: &mut World, b: &mut AreaBuilder, area: usize) {
    const WHITE: Tint = [0.86, 0.90, 0.97];
    b.solid("a little snow", Support::Shell, |g| {
        g.mat(Mat::Wax, WHITE);
        let n = 64;
        let at = |i: usize| (i as f32 / n as f32 * 2.0 - 1.0) * (SNOW + 1.5);
        g.sheet(n, n, |i, j| {
            let (x, z) = (LAMP.x + at(j), LAMP.y - at(i));
            let e = 0.10;
            let k = v3(snow(x - e, z) - snow(x + e, z), 2.0 * e, snow(x, z - e) - snow(x, z + e)).normalize();
            (v3(x, snow(x, z), z), k, v2(x, z))
        });
    });
    // The drift across the road.
    let high = |x: f32, z: f32| {
        let t = (z + 21.6) / 2.55 + 0.10 * noise2(v2(x, z) * 0.6, 45);
        let bank = (1.0 - t.abs().powf(3.2)).max(-0.2);
        let side = 1.0 - 0.15 * ((x - 0.3) / 3.2).powi(2);
        (1.95 + 0.25 * noise2(v2(x * 0.5, z * 0.4), 46)) * bank * side + 0.05 * noise2(v2(x, z) * 2.2, 47)
    };
    let mut g = Geo::default();
    g.mat(Mat::Wax, WHITE);
    let (n, m) = (56usize, 56usize);
    let p = |x: f32, z: f32| lie(x.clamp(-1.9, 1.9), z) + high(x, z);
    g.sheet(n, m, |i, j| {
        let (x, z) = (mix(-3.9, 3.9, j as f32 / m as f32), mix(-18.7, -24.5, i as f32 / n as f32));
        let e = 0.06;
        let k = v3(p(x - e, z) - p(x + e, z), 2.0 * e, p(x, z - e) - p(x, z + e)).normalize();
        (v3(x, p(x, z), z), k, v2(x, z))
    });
    let y = lie(0.0, -21.6);
    let hull = boxes(&[(v3(-4.2, y - 1.5, -23.6), v3(4.2, y + 2.6, -19.6))]);
    let k = both(w, area, "drift", Iso::ID, g.mesh, hull, Motion::Slide(v3(0.0, -4.4, 0.0)), Drive::Flag("thawed"), 0.42, Noise::None);
    w.parts[k].flies = true;
    let foot = v3(LAMP.x, lie(LAMP.x, LAMP.y), LAMP.y);
    b.solid("lamp-post", Support::Rests, |g| {
        g.at(foot, gas_lamp);
        g.mat(Mat::Wax, WHITE);
        // Lying on the bar of it, and on its hat.
        g.at(foot + Vec3::Y * 2.79, |g| g.with(Affine3A::from_scale(v3(0.20, 0.016, 0.022)), |g| ball(g, 10)));
        g.place(foot, Quat::from_rotation_y(TAU / 8.0), |g| g.lathe(&[v2(0.235, 3.535), v2(0.215, 3.575), v2(0.155, 3.660), v2(0.070, 3.725), v2(0.050, 3.735)], 4));
        // A parcel in brown paper, dropped.
        let p = v3(LAMP.x - 0.35, 0.0, LAMP.y - 1.35);
        g.place(v3(p.x, snow(p.x, p.z) + 0.045, p.z), Quat::from_rotation_y(0.7) * Quat::from_rotation_x(0.10), |g| {
            g.mat(Mat::Paper, [0.52, 0.37, 0.22]);
            g.bevel(v3(-0.16, -0.07, -0.11), v3(0.16, 0.07, 0.11), 0.012);
            g.mat(Mat::Cloth, [0.78, 0.72, 0.60]);
            g.boxy(v3(-0.004, -0.072, -0.112), v3(0.004, 0.0725, 0.112));
            g.boxy(v3(-0.162, -0.072, -0.004), v3(0.162, 0.0725, 0.004));
        });
        // Prints, two and two, going off to where there is no snow to show them.
        g.mat(Mat::Wax, [0.36, 0.42, 0.56]);
        for k in 0..9 {
            let t = k as f32 * 0.36;
            let s = if k % 2 == 0 { 1.0f32 } else { -1.0 };
            let c = LAMP + v2(-0.55 - t * 0.30, -0.95 - t * 0.80) + v2(0.94, -0.35) * 0.09 * s;
            if deep(c.x, c.y) < 0.04 {
                break;
            }
            for e in [-0.022f32, 0.022] {
                let q = c + v2(0.94, -0.35) * e;
                g.at(v3(q.x, snow(q.x, q.y) + 0.002, q.y), |g| g.with(Affine3A::from_scale_rotation_translation(v3(0.018, 0.004, 0.045), Quat::from_rotation_y(0.35), Vec3::ZERO), |g| ball(g, 8)));
            }
        }
    });
    w.wicks.push(WickDef { id: "wood-lamp".into(), area, pos: foot + Vec3::Y * 3.27, body: None, part: None, fuel: Fuel::Vigil, lit: true, shadow: false, mesh: None });
    b.interact(Interact::new("wood-lamp-post", "Look at the lamp-post", Verb::Listen(&[
        "An iron lamp-post, alight, in the middle of a wood. There is snow on it, and round it, and nowhere else.",
        "Somebody has been standing under it. The prints are small and cloven and go off in a hurry, and there is a parcel they did not come back for.",
    ]), foot + v3(-0.10, 1.35, 0.0), 0.50, 3.0).after("thawed"));
    // The watchman's fire, laid and not lit.
    let f = on(FIRE.x + 0.12, FIRE.y);
    b.solid("fire basket", Support::Rests, |g| g.at(f, |g| {
        g.mat(Mat::Iron, [0.17, 0.16, 0.16]);
        for k in 0..10 {
            let (s, c) = (TAU * k as f32 / 10.0).sin_cos();
            g.bar(v3(s * 0.20, 0.34, c * 0.20), v3(s * 0.29, 0.86, c * 0.29), 0.013, 0.013, 6);
        }
        for (y, r) in [(0.36f32, 0.204f32), (0.60, 0.246), (0.85, 0.29)] {
            let ring: Vec<Vec3> = (0..24).map(|i| { let (s, c) = (TAU * i as f32 / 24.0).sin_cos(); v3(s * r, y, c * r) }).collect();
            g.sweep(&ngon(6, 0.014, 0.0), &ring, Vec3::Y, true, false);
        }
        g.lathe(&[v2(0.0, 0.33), v2(0.20, 0.33), v2(0.20, 0.36), v2(0.0, 0.36)], 20);
        for k in 0..3 {
            let (s, c) = (TAU * k as f32 / 3.0).sin_cos();
            g.bar(v3(s * 0.17, 0.35, c * 0.17), v3(s * 0.30, -0.06, c * 0.30), 0.018, 0.018, 7);
        }
        g.mat(Mat::Slate, [0.07, 0.07, 0.08]);
        let mut r = Rng::new(7210);
        for _ in 0..34 {
            let (a, d, s) = (r.f() * TAU, r.f().sqrt() * 0.19, r.range(0.04, 0.075));
            g.place(v3(d * a.cos(), 0.44 + 0.28 * r.f(), d * a.sin()), Quat::from_rotation_y(a) * Quat::from_rotation_x(a * 2.0), |g| g.bevel(Vec3::splat(-s), Vec3::splat(s), 0.012));
        }
    }));
    w.wicks.push(WickDef { id: "watch-fire".into(), area, pos: f + Vec3::Y * 0.84, body: None, part: None, fuel: Fuel::Brazier, lit: false, shadow: false, mesh: None });
    w.rules.push(Rule { flag: "thawed", when: vec![When::Lit("watch-fire")], text: "The drift thinks about it, and goes. It had only been waiting for a reason.", keeps: true });
    notice(b, "shore-snow", "Read the notice", "shore-snow", Iso::yaw(on(1.28, -16.5), -0.5));
}

/// On the other side of the boards, on a flat stone.
fn left_there(b: &mut AreaBuilder) {
    let at = Iso::yaw(on(-5.2, 11.6), 0.5);
    b.solid("flat stone", Support::Rests, |g| g.place(at.p, at.q, |g| {
        g.mat(Mat::Carved, [0.52, 0.51, 0.46]);
        g.with(Affine3A::from_scale(v3(1.18, 1.0, 0.86)), |g| g.lathe(&[v2(0.0, -0.2), v2(0.56, -0.2), v2(0.58, 0.02), v2(0.555, 0.09), v2(0.50, 0.145), v2(0.42, 0.172), v2(0.30, 0.182), v2(0.0, 0.180)], 30));
    }));
    b.solid("lacquer box", Support::Rests, |g| g.place(at.point(Vec3::Y * 0.181), at.q, lacquer));
    b.interact(Interact::new("lacquer-box", "Look at the box", Verb::Listen(&[
        "A box of black lacquer, tied both ways with red cord. It is dry, and there is no dust on it, and whoever sat here has worn the stone.",
        "You could undo the knot. It is only that it weighs about as much as a very long time. You put it back.",
    ]), at.point(Vec3::Y * 0.28), 0.34, 2.4));
}

/// Black, and tied with a red cord.
fn lacquer(g: &mut Geo) {
    let (l, d) = (0.170f32, 0.125);
    g.mat(Mat::Wax, [0.020, 0.016, 0.018]);
    g.bevel(v3(-l, 0.012, -d), v3(l, 0.135, d), 0.014);
    g.bevel(v3(-l + 0.02, 0.0, -d + 0.02), v3(l - 0.02, 0.02, d - 0.02), 0.004);
    g.bevel(v3(-l - 0.006, 0.118, -d - 0.006), v3(l + 0.006, 0.172, d + 0.006), 0.016);
    // Waves along the foot of it, in gold, and a small sun.
    g.mat(Mat::Gilt, shade(BRASS, 1.05));
    for s in [0.0f32, PI] {
        g.place(Vec3::ZERO, Quat::from_rotation_y(s), |g| {
            for k in 0..7 {
                let c = v3(-0.132 + 0.044 * k as f32, 0.034, d + 0.0005);
                for r in [0.020f32, 0.012] {
                    let arc: Vec<Vec3> = (0..=8).map(|i| { let a = PI * i as f32 / 8.0; c + v3(r * a.cos(), r * a.sin(), 0.0) }).collect();
                    g.sweep(&ngon(4, 0.0014, 0.0), &arc, Vec3::Z, false, false);
                }
            }
        });
    }
    g.at(v3(0.090, 0.1722, -0.045), |g| g.lathe(&[v2(0.028, 0.0), v2(0.0, 0.0012)], 24));
    // Red cord both ways, and a knot nobody has tried.
    g.mat(Mat::Cloth, [0.62, 0.055, 0.045]);
    for q in [0.0f32, FRAC_PI_2] {
        let (h, e) = if q == 0.0 { (l + 0.011, d) } else { (d + 0.011, l) };
        let _ = e;
        g.place(Vec3::ZERO, Quat::from_rotation_y(q), |g| {
            g.sweep(&ngon(6, 0.0055, 0.0), &[v3(-h, 0.006, 0.0), v3(-h, 0.172, 0.0), v3(-h + 0.012, 0.177, 0.0), v3(h - 0.012, 0.177, 0.0), v3(h, 0.172, 0.0), v3(h, 0.006, 0.0)], Vec3::Z, true, false);
        });
    }
    for (a, r) in [(0.5f32, 0.040f32), (0.5 + PI, 0.040), (2.2, 0.030), (2.2 + PI, 0.030)] {
        let c = v3(a.cos(), 0.0, a.sin()) * r;
        let loop_: Vec<Vec3> = (0..12).map(|i| { let t = TAU * i as f32 / 12.0; v3(0.0, 0.186, 0.0) + c * (1.0 - t.cos()) * 0.62 + v3(-c.z, 0.0, c.x) * t.sin() * 0.42 + Vec3::Y * 0.010 * (1.0 - t.cos()) * 0.5 }).collect();
        g.sweep(&ngon(5, 0.0045, 0.0), &loop_, Vec3::Y, true, false);
    }
}
