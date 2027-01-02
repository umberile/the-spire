//! The Bald Crown: the top of the hill, with the storm still over it. -z is
//! the way on, and it goes in at a door in the rock.

use super::kit::*;
use super::wood::{self, Lay, Stood, Wood};
use crate::geo::*;
use crate::level::*;
use crate::places::gothic::shade;
use crate::rng::{fbm2, fbm3, mix, noise2, smooth, Rng};
use crate::world::World;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const IN: f32 = 32.0;
/// How high the top of it is.
pub const TOP: f32 = 6.0;
/// The fire across the path: from here to here.
pub const FIRE: [f32; 2] = [8.2, 11.8];
/// The cleft the oak stands in.
pub const CLEFT: f32 = -15.6;
pub const OAK: Vec3 = Vec3::new(0.0, TOP, CLEFT);
/// The door in the rock, and where the grate hangs.
pub const DOOR: f32 = -30.0;
pub const ADIT: Hole = Hole { x: 0.0, w: 1.9, sill: 0.0, spring: 2.25, rise: 0.0 };
/// The cloud: where it is to begin with, and how far it was going.
pub const CLOUD: Vec3 = Vec3::new(0.5, 20.0, 9.0);
pub const DRIFT: Vec3 = Vec3::new(-0.5, 0.0, -23.0);
/// The peg, and where the kite has got to.
pub const PEG: Vec3 = Vec3::new(-2.9, TOP, -22.6);
pub const KITE: Vec3 = Vec3::new(-1.0, TOP + 9.4, -24.4);

fn bald(z: f32) -> f32 {
    smooth(13.0, 5.0, z) * smooth(-16.5, -14.0, z)
}
fn level(z: f32) -> f32 {
    mix(mix(0.0, 2.6, smooth(28.0, 14.0, z)), TOP, smooth(14.0, 2.0, z))
}
pub fn outside(p: Vec2) -> f32 {
    let wide = mix(mix(4.6, 3.9, smooth(18.0, 12.0, p.y)), mix(8.6, 4.8, smooth(-14.0, -17.0, p.y)), smooth(7.0, 2.0, p.y));
    (p.x.abs() - wide).max(p.y - IN - 1.0).max(DOOR - 1.5 - p.y)
}
pub fn lie(x: f32, z: f32) -> f32 {
    let p = v2(x, z);
    let d = outside(p);
    let bank = 4.6 * smooth(0.0, 2.6, d + 0.3 * noise2(p * 0.7, 284)) + (d - 2.0).clamp(0.0, 40.0) * 0.09;
    let drop = -19.0 * smooth(0.4, 9.5, d) + 0.5 * smooth(0.0, 0.5, d) * smooth(1.6, 0.6, d);
    let far = 1.5 * fbm2(p * 0.06, 281, 3) * smooth(1.8, 8.0, d) + 22.0 * smooth(46.0, 95.0, d);
    level(z) + mix(bank, drop, bald(z)) + far + 0.06 * noise2(p * 0.5, 282) * smooth(0.5, 2.0, (z - CLEFT).abs())
}
pub const LAY: Lay = Lay {
    lie,
    outside,
    bare: |p| outside(p) < 0.4 && p.y > 7.5 && p.y < 12.5 || (p.y - CLEFT).abs() < 2.0,
    rock: |p, n| n.y < 0.72 && outside(p) < 70.0 && (p.y > 5.0 || p.y < -14.0 || outside(p) > 6.0),
};
pub fn on(x: f32, z: f32) -> Vec3 {
    LAY.on(x, z)
}

/// What is left of the daylight under that.
fn storm(h: f32) -> Env {
    let e = hour(h);
    let t = ((h - 16.0) / 2.4).clamp(0.0, 1.0);
    let k = mix(0.62, 0.9, t);
    Env {
        sun: e.sun * mix(0.78, 1.0, t),
        zenith: e.zenith * v3(0.62, 0.66, 0.78),
        horizon: e.horizon * v3(0.95, 0.86, 0.80),
        cloud_dark: e.cloud_dark * v3(0.45, 0.48, 0.60),
        cloud_cover: 0.74,
        ambient_up: e.ambient_up * v3(0.92, 0.98, 1.14) * k,
        ambient_down: e.ambient_down * k,
        mist_density: 0.0016,
        ..e
    }
}

pub fn build(w: &mut World, woods: &Wood) -> usize {
    let area = w.areas.len();
    w.areas.push(Area { name: "the-crown", ..Default::default() });
    let mut b = AreaBuilder::new("the-crown", "The Bald Crown");
    under_it(w, &mut b, area, "crown", storm);
    b.a.spawn = Iso::yaw(on(0.0, 28.0) + Vec3::Y * 0.02, 0.0);
    b.a.floor = -34.0;
    b.a.deep = -5.0;
    b.a.turned = "It is a long way down through the bracken, and the only path back is the one you came by.";
    for (lo, hi) in [(v3(-130.0, -50.0, -160.0), v3(-15.0, 90.0, 130.0)), (v3(15.0, -50.0, -160.0), v3(130.0, 90.0, 130.0)), (v3(-15.0, -50.0, -160.0), v3(15.0, 90.0, -34.0)), (v3(-15.0, -50.0, 37.0), v3(15.0, 90.0, 130.0))] {
        b.a.beyond.push((lo, hi));
    }
    let all = LAY.stand(vec![
        Stood { at: v2(-8.0, 24.0), sort: 2, turn: 1.0, size: 1.0, tone: 0.95 },
        Stood { at: v2(8.4, 26.5), sort: 0, turn: 3.0, size: 1.05, tone: 1.05 },
    ], (170, 50), v2(0.0, -4.0), 96.0, 5180, &|p| { let d = outside(p); p.y < 13.0 && p.y > -19.0 && d < 24.0 || p.y < 15.0 && p.y > -52.0 && d < 13.0 });
    b.solid("ground", Support::Shell, |g| LAY.land(g, &[(-70.0, -34.0, 1.5), (-34.0, -11.0, 1.0), (-11.0, 11.0, 0.62), (11.0, 34.0, 1.0), (34.0, 70.0, 1.5)], &[(-60.0, -36.0, 1.1), (-36.0, 38.0, 0.68)], v2(-120.0, -140.0), v2(120.0, 120.0)));
    grass(&mut b);
    b.ghost("roots", Support::Fixed, |g| LAY.roots(g, &all));
    b.rough("trunks", Support::Rests, |g| LAY.trunks(g, &all, &|_| 3.6));
    // Rock, either side of the fire and either side of the oak.
    b.solid("the shoulders", Support::Shell, |g| {
        crag(g, &[v2(-11.0, 13.4), v2(-3.7, 12.8), v2(-3.5, 7.4), v2(-11.0, 6.6)], 1.2, 7.4, 0.55, 291);
        crag(g, &[v2(3.5, 12.9), v2(11.0, 13.6), v2(11.0, 6.4), v2(3.7, 7.2)], 1.2, 8.1, 0.55, 292);
    });
    b.solid("the cleft", Support::Shell, |g| {
        let (a, c) = (CLEFT + 1.5, CLEFT - 1.5);
        crag(g, &[v2(-15.0, a + 0.5), v2(-1.55, a), v2(-1.75, c), v2(-15.0, c - 0.4)], TOP - 7.0, TOP + 7.2, 0.55, 293);
        crag(g, &[v2(1.55, a), v2(15.0, a + 0.3), v2(15.0, c - 0.6), v2(1.75, c)], TOP - 7.0, TOP + 8.0, 0.55, 294);
    });
    b.solid("the last face", Support::Shell, |g| {
        let (a, c) = (DOOR + 0.9, DOOR - 1.4);
        crag(g, &[v2(-9.0, a), v2(-1.5, a), v2(-1.5, c), v2(-9.0, c)], TOP - 0.8, TOP + 7.5, 0.45, 295);
        crag(g, &[v2(1.5, a), v2(9.0, a), v2(9.0, c), v2(1.5, c)], TOP - 0.8, TOP + 7.5, 0.45, 296);
        crag(g, &[v2(-2.2, a - 0.05), v2(2.2, a - 0.05), v2(2.2, c), v2(-2.2, c)], TOP + 4.9, TOP + 7.7, 0.25, 297);
        g.mat(Mat::Cliff, [0.4, 0.38, 0.36]);
        g.boxy(v3(-2.0, TOP + 4.7, c), v3(2.0, TOP + 5.0, a + 0.22));
    });
    b.solid("the mouth", Support::Shell, |g| g.at(v3(0.0, TOP, DOOR), |g| {
        g.mat(Mat::Wood, shade(OLD, 0.75));
        g.wall(-1.75, 1.75, -0.4, 4.95, 0.30, &[ADIT]);
    }));
    b.portal("down", Iso::yaw(v3(0.0, TOP, DOOR), 0.0), ADIT);
    b.opening("down", &[v3(0.0, TOP, DOOR + 1.6), v3(0.0, TOP, DOOR + 0.5)]);
    way(&mut b, "back", Iso::yaw(v3(0.0, 0.0, IN), PI), true, 7.5, 7.5, 1805);

    fire(w, &mut b, area);
    cloud(w, &mut b, area);
    oak(w, &mut b, area);
    kite(w, &mut b, area);
    about(&mut b);

    b.a.triggers.push(Trigger { id: "crown-in", center: v3(0.0, 1.5, 27.0), half: v3(4.5, 2.5, 1.2), text: "Thunder, by the feel of it, about to be said.", checkpoint: true });
    b.a.triggers.push(Trigger { id: "crown-1", center: v3(0.0, TOP + 0.5, 3.0), half: v3(6.0, 2.5, 2.0), text: "", checkpoint: true });
    b.a.triggers.push(Trigger { id: "crown-2", center: v3(0.0, TOP + 1.0, -20.0), half: v3(4.5, 2.0, 1.0), text: "", checkpoint: true });
    for (name, path) in [
        ("lane up", vec![v2(0.0, 26.0), v2(0.0, 15.0)]),
        ("the top", vec![v2(0.0, 5.0), v2(3.0, -4.0), v2(3.4, -9.0)]),
        ("behind the oak", vec![v2(0.0, -20.0), v2(0.0, -27.0)]),
    ] {
        b.opening(name, &path.into_iter().map(|p| on(p.x, p.y)).collect::<Vec<_>>());
    }
    woods.plant(&LAY, w, area, &all);
    for g in &w.areas[area].groves {
        b.a.groves.push(g.clone());
    }
    w.areas[area] = b.finish();
    w.areas[area].name = "the-crown";
    LAY.loose(w, area, (v2(-9.0, -31.0), v2(9.0, 33.0)), 4200, &|p| p.y > 6.4 && p.y < 13.6 || (p.y - CLEFT).abs() < 2.4);
    LAY.bracken(w, area, (v2(-26.0, -40.0), v2(26.0, 44.0)), 6200, &|p| p.y > 14.0 || outside(p) > 0.3);
    air(w, area);
    area
}

/// Nothing has ever grown on the top of it but grass, and that not willingly.
fn grass(b: &mut AreaBuilder) {
    let p = b.a.pieces.last().unwrap();
    let (first, count) = (p.first as usize, p.count as usize);
    let own: std::collections::BTreeSet<u32> = b.a.mesh.idx[first..first + count].iter().copied().collect();
    let all: Vec<u32> = own.into_iter().collect();
    for q in all.chunks_exact(4) {
        let m = q.iter().map(|&i| b.a.mesh.verts[i as usize].p()).sum::<Vec3>() / 4.0;
        let d = outside(v2(m.x, m.z));
        if b.a.mesh.verts[q[0] as usize].mat as u8 != Mat::Litter as u8 || d > 14.0 || bald(m.z + 1.2 * noise2(v2(m.x, m.z) * 0.6, 286)) < 0.35 {
            continue;
        }
        for &i in q {
            let v = &mut b.a.mesh.verts[i as usize];
            let p = v2(v.pos[0], v.pos[2]);
            let (k, h) = (0.86 + 0.34 * fbm2(p * 0.30, 287, 3), smooth(0.05, 0.5, noise2(p * 0.17, 288)));
            v.mat = v.mat & !0xff | Mat::Ground as u32;
            // Grass, and where it has worn through.
            let c = [0.74 * k - 0.45 * h, 0.05 + 0.10 * h, 0.0];
            (0..3).for_each(|j| v.color[j] = (c[j] * 255.0).clamp(0.0, 255.0) as u8);
        }
    }
}

/// It had got as far as the path.
fn fire(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let mut r = Rng::new(2400);
    let mut g = Geo::default();
    for i in 0..120 {
        let (x, z) = (r.s() * 3.6, mix(FIRE[0], FIRE[1], r.f()));
        let edge = 1.0 - ((z - 10.0).abs() / 2.0).powi(2);
        let h = r.range(0.5, 1.15) + 1.25 * edge * r.f();
        lick(&mut g, v3(x, lie(x, z) - 0.04, z), h, v3(-0.20, 0.0, -0.34), &mut r);
        if i % 3 == 0 {
            // Sparks, which are not going anywhere either.
            let p = v3(x - 0.6, lie(x, z) + h + r.range(0.2, 2.8), z - 0.9 - r.f());
            g.mat(Mat::Glow, [2.0, 0.7, 0.12]);
            g.place(p, Quat::from_axis_angle(wood::about(&mut r), r.f() * 3.0), |g| g.boxy(Vec3::splat(-0.010), Vec3::splat(0.010)));
        }
    }
    seen(w, area, "heath fire", Iso::ID, g.mesh, Motion::Here, Drive::While("", "heath-out"), 1.0, Noise::None);
    let mut g = Geo::default();
    for i in 0..13 {
        let t = i as f32 / 12.0;
        billow(&mut g, v3(-1.6 - 3.4 * t + r.s() * 1.3, lie(0.0, 8.0) + 3.4 + 6.5 * t, 8.4 - 5.5 * t + r.s()), 0.65 + 1.0 * t, [0.50, 0.46, 0.45], 2410 + i as u64);
    }
    seen(w, area, "heath smoke", Iso::ID, own(g.mesh), Motion::Here, Drive::While("", "heath-out"), 1.0, Noise::None);
    felt(w, area, "heath heat", Iso::new(v3(0.0, lie(0.0, 10.0), 10.0), Quat::IDENTITY), boxes(&[(v3(-3.8, -1.5, -1.9), v3(3.8, 5.0, 2.0))]), Motion::Here, Drive::While("", "heath-out"), 1.0);
    b.a.beacons.push(Beacon { flag: "heath-burns", pos: v3(0.0, lie(0.0, 10.0) + 1.2, 10.2), size: 0.0, color: v3(2.3, 0.86, 0.22), reach: 15.0 });
    w.rules.push(Rule { flag: "heath-burns", when: vec![When::Not("heath-out")], text: "", keeps: false });
    w.rules.push(Rule { flag: "heath-out", when: vec![When::At("rain", 1.0), When::At("cloud", 0.0)], text: "It comes down all at once, like a drawer of knives, and there is no fire.", keeps: true });
    // What it has been over is black.
    b.ghost("burnt ground", Support::Fixed, |g| {
        g.mat(Mat::Litter, [0.16, 0.14, 0.13]);
        let n = (18, 14);
        let at = |i: usize, j: usize| { let (x, z) = (-4.1 + 8.2 * i as f32 / n.0 as f32, 14.3 - 7.6 * j as f32 / n.1 as f32); (x, z) };
        g.sheet(n.0, n.1, |i, j| {
            let (x, z) = at(i, j);
            let rim = [(z - 13.6) * 0.9, 6.9 - z, 0.0].into_iter().fold(0.0f32, f32::max).max(0.0) + 0.4 * noise2(v2(x, z) * 0.9, 283).max(0.0) * smooth(12.4, 13.6, z);
            (v3(x, lie(x, z) + 0.022 - 0.12 * rim, z), v3(lie(x - 0.3, z) - lie(x + 0.3, z), 0.6, lie(x, z - 0.3) - lie(x, z + 0.3)).normalize(), v2(x, -z))
        });
        // And what was growing there.
        let mut r = Rng::new(2420);
        for _ in 0..70 {
            let (x, z) = (r.s() * 3.7, r.range(7.6, 13.0));
            let p = v3(x, lie(x, z) - 0.02, z);
            g.mat(Mat::Bark, [0.10, 0.09, 0.09]);
            let t = p + v3(r.s() * 0.12, r.range(0.12, 0.42), r.s() * 0.12);
            g.bar(p, t, 0.012, 0.004, 5);
            g.bar(p.lerp(t, 0.5), p.lerp(t, 0.6) + v3(r.s(), 0.7, r.s()) * 0.11, 0.006, 0.003, 4);
        }
    });
}

/// It was on its way across the hill, raining. Then it was not on its way.
fn cloud(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let mut r = Rng::new(2430);
    let mut g = Geo::default();
    for i in 0..19 {
        let a = TAU * i as f32 / 8.0 + r.s() * 0.3;
        let (out, up) = if i < 8 { (4.6, 0.3) } else if i < 14 { (2.3, 1.4) } else { (1.9, 3.4) };
        let s = r.range(2.3, 3.1);
        // Darkest underneath.
        let k = 0.30 + 0.07 * up;
        billow(&mut g, v3(a.cos() * out, up + r.s() * 0.3, a.sin() * out * 0.85), s, [k, k * 1.02, k * 1.14], 2440 + i as u64);
    }
    let mut hull = Geo::new(Mat::Cloth);
    hull.at(Vec3::Y * -1.6, |g| g.lathe(&[v2(0.0, 0.0), v2(5.6, 0.3), v2(6.8, 2.2), v2(5.2, 5.0), v2(0.0, 7.0)], 14));
    let c = both(w, area, "cloud", Iso::new(CLOUD, Quat::IDENTITY), own(g.mesh), hull.mesh, Motion::Climb { by: DRIFT, soft: 0.3 }, Drive::Flag("cloud"), 0.55, Noise::None);
    w.thin.push(c);
    w.stopped.push(Stopped { parts: vec![c], flag: "cloud", words: ["Let it blow over", "Send it back"], ..Default::default() });
    // The rain under it, which has not landed.
    let mut g = Geo::default();
    for _ in 0..1500 {
        let p = Vec2::from_angle(r.f() * TAU) * 5.2 * r.f().sqrt();
        let y = -2.2 - 8.0 * r.f();
        let l = r.range(0.16, 0.42);
        g.mat(Mat::Wax, [0.80, 0.86, 0.94]);
        g.bar(v3(p.x, y, p.y * 0.9), v3(p.x + 0.02, y - l, p.y * 0.9 - 0.03), 0.005, 0.011, 3);
    }
    let mut hull = Geo::new(Mat::Cloth);
    hull.at(Vec3::Y * -10.4, |g| g.lathe(&[v2(0.0, 0.0), v2(5.0, 0.0), v2(5.3, 8.4), v2(0.0, 8.4)], 14));
    let rain = part_on(w, area, "rain", Some(c), Iso::new(CLOUD, Quat::IDENTITY), g.mesh, hull.mesh, Motion::Slide(Vec3::Y * -21.0), Drive::Flag("rain"), 1.5);
    w.stopped.push(Stopped { parts: vec![rain], flag: "rain", words: ["Let it rain", "Send it back up"], hears: true, ..Default::default() });
    // And what it was about to say. It comes out of the front of it.
    let mut g = Geo::default();
    let line: Vec<Vec3> = bolt(v3(0.8, -0.2, 5.5), v3(0.5, -4.8, 6.3), 0.55, 2450);
    jag(&mut g, &line, 0.060, 1.0);
    jag(&mut g, &bolt(line[4], line[4] + v3(1.0, -1.2, 0.5), 0.3, 2451), 0.026, 0.9);
    let mut hull = Geo::new(Mat::Cloth);
    hull.bar(v3(0.8, -0.6, 5.7), v3(0.5, -5.2, 6.4), 0.75, 0.65, 8);
    let stub = part_on(w, area, "bolt", Some(c), Iso::new(CLOUD, Quat::IDENTITY), g.mesh, hull.mesh, Motion::Slide(Vec3::Y * 7.0), Drive::Any(&["bolt", "struck"]), 9.0);
    w.stopped.push(Stopped {
        parts: vec![stub],
        flag: "bolt",
        words: ["Let it strike", "Let it strike"],
        until: "struck",
        lets: vec![
            ("cloud", true, "It would come down on the path, where there is nothing to hit but you. It wants something taller."),
            ("rain", false, "The rain has come down and the oak is streaming with it. It would hiss at most. Send the rain back up first."),
        ],
        under: vec![(v3(-3.2, TOP - 1.0, CLEFT - 3.5), v3(3.2, TOP + 3.0, CLEFT + 5.4))],
        mind: "You are standing next to the tallest thing on the hill. Move.",
        ..Default::default()
    });
    // All of it, for as long as it lasts.
    let mut g = Geo::default();
    let from = CLOUD + DRIFT + v3(0.8, -0.2, 5.5);
    let to = OAK + v3(0.3, 10.2, 0.6);
    let line = bolt(from, to, 0.8, 2452);
    jag(&mut g, &line, 0.10, 2.4);
    jag(&mut g, &bolt(to, OAK + v3(0.1, 0.4, 1.9), 0.35, 2453), 0.07, 2.4);
    for (i, k) in [3usize, 5, 6].into_iter().enumerate() {
        jag(&mut g, &bolt(line[k], line[k] + v3([2.2, -2.4, 1.4][i], -2.0, [0.5, 1.0, -1.0][i]), 0.4, 2454 + i as u64), 0.030, 2.0);
    }
    let k = seen(w, area, "the strike", Iso::ID, g.mesh, Motion::Here, Drive::While("bolt", "struck"), 1.0, Noise::None);
    w.bright.push(w.parts[k].mesh);
    b.a.beacons.push(Beacon { flag: "flash", pos: OAK + v3(0.0, 9.0, 4.0), size: 0.0, color: v3(16.0, 18.0, 24.0), reach: 46.0 });
    w.rules.push(Rule { flag: "flash", when: vec![When::Flag("bolt"), When::Not("struck")], text: "", keeps: false });
    w.rules.push(Rule { flag: "struck", when: vec![When::Since("bolt", 0.28)], text: "It says it. The front of the oak comes off like the lid of a box.", keeps: true });
}

#[allow(clippy::too_many_arguments)]
fn part_on(w: &mut World, area: usize, id: &'static str, on: Option<usize>, pose: Iso, mesh: Mesh, hull: Mesh, motion: Motion, by: Drive, speed: f32) -> usize {
    let k = both(w, area, id, pose, mesh, hull, motion, by, speed, Noise::None);
    w.thin.push(k);
    w.parts[k].flies = true;
    w.parts[k].on = on;
    k
}

/// The way lightning goes from one place to another.
fn bolt(a: Vec3, b: Vec3, wild: f32, seed: u64) -> Vec<Vec3> {
    let mut r = Rng::new(seed);
    let n = (a.distance(b) / 0.75).ceil().max(4.0) as usize;
    (0..=n).map(|i| { let t = i as f32 / n as f32; a.lerp(b, t) + v3(r.s(), r.s() * 0.3, r.s()) * wild * (4.0 * t * (1.0 - t)).min(1.0) }).collect()
}
fn jag(g: &mut Geo, line: &[Vec3], r: f32, bright: f32) {
    let n = line.len() - 1;
    for (i, p) in line.windows(2).enumerate() {
        g.mat(Mat::Glow, [1.5 * bright, 1.7 * bright, 2.3 * bright]);
        g.bar(p[0], p[1], r * (1.0 - 0.75 * i as f32 / n as f32), r * (1.0 - 0.75 * (i + 1) as f32 / n as f32), 5);
    }
}

/// How the oak is made: where its surface is, without and then within.
fn bark(p: Vec3) -> f32 {
    use crate::sdf::*;
    let q = p - OAK;
    let a = q.z.atan2(q.x);
    let y = q.y.max(0.0);
    let girth = 1.72 + 0.75 * (-y * 1.5).exp() + 0.10 * (a * 5.0 + 0.8 * (y * 0.5).sin()).sin() + 0.05 * (a * 11.0 - y * 0.6).sin() - 0.05 * y;
    let trunk = (v2(q.x, q.z).length() - girth) * 0.8;
    let mut d = smax(trunk, q.y - 5.4, 0.5);
    for (from, to, big, small) in LIMBS {
        // Each one crooked in its own way.
        let m = (from + to) * 0.5 + v3(0.5 * (to.y * 1.7).sin(), 0.45, 0.5 * (to.x * 1.3).cos());
        d = smin(d, limb(q, from, m, big, mix(big, small, 0.5)), 0.45);
        d = smin(d, limb(q, m, to, mix(big, small, 0.5), small), 0.10);
    }
    d + 0.05 * fbm3(v3(p.x * 2.6, p.y * 0.9, p.z * 2.6), 3)
}
const LIMBS: [(Vec3, Vec3, f32, f32); 7] = [
    (Vec3::new(-0.5, 4.3, 0.2), Vec3::new(-4.6, 8.4, 1.5), 0.72, 0.16),
    (Vec3::new(0.6, 4.4, 0.1), Vec3::new(4.8, 7.6, 0.8), 0.66, 0.15),
    (Vec3::new(0.0, 4.6, -0.2), Vec3::new(0.3, 10.2, 0.6), 0.78, 0.13),
    (Vec3::new(-0.2, 4.4, -0.5), Vec3::new(-2.6, 9.6, -3.0), 0.52, 0.12),
    (Vec3::new(0.3, 4.5, -0.4), Vec3::new(2.9, 9.9, -2.6), 0.50, 0.11),
    (Vec3::new(-0.2, 4.0, 0.7), Vec3::new(-1.7, 6.8, 4.6), 0.50, 0.12),
    (Vec3::new(0.4, 4.0, 0.6), Vec3::new(2.3, 7.9, 4.2), 0.44, 0.11),
];
fn hollow(p: Vec3) -> f32 {
    let q = p - OAK;
    let room = (v2(q.x, q.z).length() - (1.20 - 0.10 * q.y.max(0.0))).max(-q.y - 0.3).max(q.y - 4.0);
    // Out at the back, where it has been open for a hundred years.
    let high = 2.45 - 1.1 * (q.x.abs() / 0.8).powi(3);
    let back = (q.x.abs() - 0.82).max(q.y - high).max(-q.y - 0.3).max(q.z);
    room.min(back) + 0.03 * fbm3(p * 2.2, 2)
}
/// What comes off it at the front.
fn front(p: Vec3, more: f32) -> f32 {
    let q = p - OAK;
    let high = 3.1 - 1.9 * (q.x.abs() / 1.0).powi(2) + 0.16 * (q.x * 9.0).sin();
    (q.x.abs() - 0.86 - 0.07 * (q.y * 7.0).sin() - more).max(q.y - high - more).max(-q.y - 0.3).max(0.35 - q.z)
}

/// Older than the town, and hollow, and in the way.
fn oak(w: &mut World, b: &mut AreaBuilder, area: usize) {
    use crate::sdf::sculpt;
    let dye = [0.62, 0.55, 0.46];
    let (lo, hi) = (OAK + v3(-5.4, -0.55, -4.0), OAK + v3(5.6, 11.0, 5.4));
    let m = sculpt(lo, hi, 0.115, Mat::Bark, dye, &|p| bark(p).max(-hollow(p)).max(-front(p, 0.02)));
    b.solid("the oak", Support::Rests, |g| {
        g.add(&m);
        // Twigs, at the ends of everything.
        let mut r = Rng::new(2460);
        for (from, to, _, small) in LIMBS {
            let m = (from + to) * 0.5 + v3(0.5 * (to.y * 1.7).sin(), 0.45, 0.5 * (to.x * 1.3).cos());
            for k in 0..9 {
                let p = OAK + to.lerp(m, 0.03 + 0.05 * k as f32);
                let d = (to.normalize() + wood::about(&mut r) * 0.9).normalize();
                let e = p + d * r.range(0.6, 1.5);
                g.mat(Mat::Bark, shade(dye, 0.8));
                g.bar(p, e, small * 0.55, 0.018, 5);
                for _ in 0..3 {
                    let s = p.lerp(e, r.range(0.3, 0.95));
                    g.bar(s, s + (d + wood::about(&mut r)).normalize() * r.range(0.25, 0.6), 0.016, 0.005, 4);
                }
            }
        }
    });
    b.a.zones.push(Zone { name: "in the oak", center: OAK + Vec3::Y * 1.9, half: v3(1.2, 2.2, 1.25), yaw: 0.0, sky: 0.35, echo: 0.25, fill: Vec3::ZERO, soft: 0.5, hush: 0.3 });
    // The front of it, which comes down flat.
    let hinge = OAK + v3(0.0, 0.05, 2.25);
    let mut m = sculpt(OAK + v3(-1.4, -0.3, 0.2), OAK + v3(1.4, 3.5, 2.9), 0.085, Mat::Bark, dye, &|p| bark(p).max(-hollow(p)).max(front(p, 0.0)).max(OAK.y + 0.04 - p.y).max(-bark(p) - 0.27));
    for v in &mut m.verts {
        for c in 0..3 { v.pos[c] -= hinge.to_array()[c] }
    }
    let mut hull = Geo::new(Mat::Bark);
    hull.place(Vec3::ZERO, Quat::from_rotation_x(-0.20), |g| g.boxy(v3(-0.82, 0.0, -0.30), v3(0.82, 2.8, 0.02)));
    let hull = hull.mesh;
    let lid = both(w, area, "front of the oak", Iso::new(hinge, Quat::IDENTITY), own(m), hull, Motion::Fall { axis: Vec3::X, angle: FRAC_PI_2 + 0.17 }, Drive::Flag("struck"), 1.6, Noise::Tree);
    let _ = lid;
    // And what is going on inside.
    let mut r = Rng::new(2470);
    let mut g = Geo::default();
    for i in 0..46 {
        let a = r.f() * TAU;
        let out = r.range(0.2, 1.1);
        let p = OAK + v3(a.cos() * out, r.range(0.0, 0.1), a.sin() * out);
        lick(&mut g, p, r.range(0.7, 2.5), v3(r.s() * 0.08, 0.0, 0.10), &mut r);
        if i < 9 {
            let q = OAK + v3((i as f32 - 4.0) * 0.20, 2.2 - 0.10 * (i as f32 - 4.0).powi(2) * 0.4, 1.6);
            lick(&mut g, q, r.range(0.5, 1.1), v3(0.0, 0.0, 0.25), &mut r);
        }
    }
    seen(w, area, "oak fire", Iso::ID, g.mesh, Motion::Here, Drive::While("struck", "oak-out"), 1.0, Noise::None);
    let mut g = Geo::default();
    for i in 0..9 {
        let t = i as f32 / 8.0;
        billow(&mut g, OAK + v3(r.s() * 0.5 - 1.6 * t, 3.9 + 7.4 * t, 2.4 - 1.5 * t), 0.5 + 0.9 * t, [0.36, 0.33, 0.33], 2480 + i as u64);
    }
    seen(w, area, "oak smoke", Iso::ID, own(g.mesh), Motion::Here, Drive::While("struck", "oak-out"), 1.0, Noise::None);
    felt(w, area, "oak heat", Iso::new(OAK, Quat::IDENTITY), boxes(&[(v3(-1.3, -0.3, -1.6), v3(1.3, 4.0, 1.75))]), Motion::Here, Drive::While("struck", "oak-out"), 1.0);
    b.a.beacons.push(Beacon { flag: "oak-burns", pos: OAK + v3(0.0, 1.5, 0.9), size: 0.0, color: v3(2.6, 0.95, 0.24), reach: 15.0 });
    w.rules.push(Rule { flag: "oak-burns", when: vec![When::Flag("struck"), When::Not("oak-out")], text: "", keeps: false });
    w.rules.push(Rule { flag: "oak-out", when: vec![When::Flag("struck"), When::At("rain", 1.0), When::At("cloud", 1.0)], text: "It goes out with a noise like a very long word.", keeps: true });
}

/// His, and nobody is to touch it. It is made fast to a peg, and to the grate
/// over the old level, which he has been using as an anchor.
fn kite(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let mut g = Geo::default();
    let (h, l) = (0.95f32, 1.35f32);
    // A sheet, by the hem, over two canes.
    g.mat(Mat::Cloth, [0.86, 0.80, 0.68]);
    let (t, e, s, f) = (v3(0.0, h * 0.8, 0.0), v3(h, 0.0, -0.10), v3(0.0, -l, 0.0), v3(-h, 0.0, -0.10));
    for (a, c, k) in [(t, f, 1.0f32), (f, s, 0.9), (s, e, 0.96), (e, t, 0.86)] {
        g.mat(Mat::Cloth, if k < 0.9 || k == 1.0 { [0.70 * k, 0.20 * k, 0.14 * k] } else { [0.86 * k, 0.80 * k, 0.66 * k] });
        let m = Vec3::Z * 0.10;
        g.tri(m, a, c);
        g.tri(m - Vec3::Z * 0.012, c - Vec3::Z * 0.012, a - Vec3::Z * 0.012);
    }
    g.mat(Mat::Wood, DEAL);
    g.bar(t - Vec3::Z * 0.02, s - Vec3::Z * 0.02, 0.014, 0.014, 6);
    g.bar(e - Vec3::Z * 0.02, f - Vec3::Z * 0.02, 0.013, 0.013, 6);
    // Two eyes and a great many teeth.
    g.mat(Mat::Cloth, [0.05, 0.04, 0.05]);
    for x in [-0.26f32, 0.26] {
        g.place(v3(x, 0.10, 0.092), Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.085, 0.0), v2(0.085, 0.008), v2(0.0, 0.010)], 16));
    }
    for i in 0..7 {
        let x = -0.27 + 0.09 * i as f32;
        let y = -0.33 + 0.5 * x * x;
        g.tri(v3(x - 0.045, y, 0.090), v3(x + 0.045, y, 0.090), v3(x, y - 0.11, 0.092));
    }
    // Its tail, with a bow for everybody he could think of.
    let tail: Vec<Vec3> = (0..=26).map(|i| { let t = i as f32 / 26.0; s + v3(0.55 * (t * 9.0).sin() * t, -0.5 * t * 1.4, -3.4 * t) }).collect();
    g.mat(Mat::Cloth, HEMP);
    g.sweep(&ngon(5, 0.007, 0.0), &tail, Vec3::Y, false, true);
    for i in 1..9 {
        let p = tail[i * 3];
        g.mat(Mat::Cloth, [[0.18, 0.30, 0.46], [0.66, 0.52, 0.16], [0.34, 0.42, 0.22]][i % 3]);
        for s in [-1.0f32, 1.0] {
            let q = [p, p + v3(s * 0.16, 0.07, 0.02), p + v3(s * 0.16, -0.07, -0.02)];
            g.tri(q[0], q[1], q[2]);
            g.tri(q[0], q[2], q[1]);
        }
    }
    let rise = 2.62;
    let at = Iso::new(KITE, Quat::from_rotation_y(0.25) * Quat::from_rotation_x(-0.55));
    let mut hull = Geo::new(Mat::Cloth);
    hull.boxy(v3(-h, -l, -0.25), v3(h, h * 0.8, 0.2));
    let k = both(w, area, "kite", at, g.mesh, hull.mesh, Motion::Climb { by: v3(-0.9, rise + 0.3, -0.5), soft: 0.25 }, Drive::Flag("kite"), 1.1, Noise::None);
    w.thin.push(k);
    // The line down to the grate, over a hook in the rock.
    let hook = v3(0.0, TOP + 5.6, DOOR + 1.25);
    b.solid("hook", Support::Fixed, |g| {
        g.mat(Mat::Iron, BLACK);
        g.bar(hook - Vec3::Z * 0.9, hook + Vec3::Z * 0.02, 0.028, 0.024, 8);
        g.bar(hook, hook + Vec3::Y * 0.12, 0.024, 0.014, 8);
    });
    let mut g = Geo::default();
    let end = KITE - v3(0.0, 0.3, 0.2);
    rope(&mut g, v3(0.0, TOP + 2.5, DOOR + 0.42), hook + v3(0.0, 0.03, 0.0), 0.0, 0.012);
    rope(&mut g, hook + v3(0.0, 0.03, 0.0), end, 0.0, 0.010);
    seen(w, area, "kite line", Iso::ID, g.mesh, Motion::Here, Drive::While("", "kite"), 1.0, Noise::None);
    let mut g = Geo::default();
    rope(&mut g, v3(0.0, TOP + 2.5 + rise, DOOR + 0.42), hook + v3(0.0, 0.03, 0.0), 0.0, 0.012);
    rope(&mut g, hook + v3(0.0, 0.03, 0.0), end + v3(-0.9, rise + 0.3, -0.5), 0.0, 0.010);
    seen(w, area, "kite line, out", Iso::ID, g.mesh, Motion::Here, Drive::Flag("kite"), 1.0, Noise::None);
    // The grate.
    let mut g = Geo::default();
    g.mat(Mat::Iron, [0.30, 0.25, 0.22]);
    for i in 0..9 {
        let x = -0.96 + 0.24 * i as f32;
        g.bar(v3(x, 0.03, 0.0), v3(x, 2.42, 0.0), 0.020, 0.020, 8);
    }
    for y in [0.14f32, 0.85, 1.60, 2.34] {
        g.bevel(v3(-1.06, y - 0.035, -0.014), v3(1.06, y + 0.035, 0.014), 0.005);
    }
    let gate = both(w, area, "grate", Iso::new(v3(0.0, TOP, DOOR + 0.42), Quat::IDENTITY), g.mesh, boxes(&[(v3(-1.06, 0.0, -0.06), v3(1.06, 2.45, 0.06))]), Motion::Slide(Vec3::Y * rise), Drive::Flag("kite"), 1.1, Noise::Iron);
    b.solid("grate posts", Support::Fixed, |g| {
        g.mat(Mat::Wood, shade(OLD, 0.7));
        for s in [-1.0f32, 1.0] {
            g.bevel(v3(s * 1.17 - 0.09, TOP - 0.3, DOOR + 0.14), v3(s * 1.17 + 0.09, TOP + 4.85, DOOR + 0.54), 0.014);
        }
        g.bevel(v3(-1.3, TOP + 4.72, DOOR + 0.14), v3(1.3, TOP + 4.90, DOOR + 0.54), 0.014);
    });
    w.stopped.push(Stopped {
        parts: vec![k, gate],
        flag: "kite",
        words: ["Let it go up", "Bring it down"],
        held: ("kite-loose", "It tugs. There is a second line on it, made fast to a peg in the ground, with a knot that somebody was proud of."),
        behind: vec![(v3(-1.1, TOP - 0.5, DOOR - 0.5), v3(1.1, TOP + 2.0, DOOR + 1.1))],
        mind: "Not while you are standing under the grate.",
        ..Default::default()
    });
    // And the line to the peg, in lengths, so that it can burn.
    let peg = on(PEG.x, PEG.z);
    b.solid("peg", Support::Rests, |g| {
        g.mat(Mat::Wood, shade(OLD, 0.8));
        g.bar(peg - v3(0.05, 0.3, 0.0), peg + v3(0.06, 0.42, 0.0), 0.030, 0.036, 8);
        lashing(g, peg + Vec3::Y * 0.28, Vec3::Y, 0.040, 3);
    });
    let (a, z) = (peg + v3(0.03, 0.30, 0.0), KITE - v3(0.05, 0.55, 0.0));
    let n = (a.distance(z) / 0.42).ceil() as usize;
    let d = (z - a) / n as f32;
    let mut g = Geo::default();
    g.mat(Mat::Cloth, HEMP);
    g.bar(Vec3::ZERO, Vec3::Y * d.length() * 1.02, 0.013, 0.013, 6);
    w.meshes.push(g.mesh);
    let mesh = w.meshes.len() - 1;
    let q = Quat::from_rotation_arc(Vec3::Y, d.normalize());
    for i in 0..n {
        let p = a + d * i as f32;
        w.wicks.push(WickDef { part: None, id: "peg-line".into(), area, pos: p + d * 0.5, body: None, fuel: Fuel::Cord, lit: false, shadow: false, mesh: Some((mesh, Iso::new(p, q))) });
    }
    w.rules.push(Rule { flag: "kite-loose", when: vec![When::Lit("peg-line")], text: "So much for the knot.", keeps: true });
}

fn about(b: &mut AreaBuilder) {
    notice(b, "crown-orders", "Read the notice", "crown-orders", Iso::yaw(on(2.7, 23.6), -0.1));
    notice(b, "crown-oak", "Read the notice", "crown-oak", Iso::yaw(on(4.4, -7.6), 0.35));
    notice(b, "crown-kite", "Read the notice", "crown-kite", Iso::yaw(on(-3.3, -20.9), -0.15));
    // A stone somebody has been at already.
    let at = on(-5.0, -5.0);
    let m = own(crate::places::figures::boulder(2490));
    b.solid("the stone", Support::Rests, |g| {
        g.place(at + Vec3::Y * 0.30, Quat::from_rotation_y(0.7), |g| g.with(glam::Affine3A::from_scale(v3(1.7, 1.45, 1.5)), |g| g.add(&m)));
        g.mat(Mat::Iron, [0.03, 0.03, 0.03]);
        g.place(at + v3(0.0, 0.82, 0.0), Quat::from_rotation_y(0.5), |g| g.boxy(v3(-0.045, -0.08, -0.008), v3(0.045, 0.030, 0.008)));
    });
    // And a rope, to keep the queue straight.
    b.solid("queue", Support::Rests, |g| {
        let p: Vec<Vec3> = [(-3.4f32, -2.6f32), (-2.4, -4.4), (-2.9, -6.6)].into_iter().map(|(x, z)| on(x, z)).collect();
        for p in &p {
            pole(g, *p - Vec3::Y * 0.3, *p + Vec3::Y * 0.95, 0.030, 0.026);
        }
        for q in p.windows(2) {
            rope(g, q[0] + Vec3::Y * 0.85, q[1] + Vec3::Y * 0.85, 0.16, 0.014);
        }
    });
    b.interact(Interact::new("slot", "Look at the stone", Verb::Listen(&[
        "There is a slot in the top of it, about as wide as a hand and very deep, and nothing in it.",
        "The rope is for the queue. The queue went on for some generations, by the state of the grass, and then a boy came up to hold somebody's horse.",
    ]), at + v3(0.0, 0.8, 0.0), 0.5, 2.6));
    // His shoes, which he has taken off to run.
    let pair = crate::places::props::boot();
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        b.solid("small boots", Support::Rests, |g| {
            let p = on(-1.9 + 0.13 * s, -21.6 + 0.05 * s);
            g.place(p, Quat::from_rotation_y(0.5 + 0.35 * i as f32), |g| g.with(glam::Affine3A::from_scale(Vec3::splat(0.66)), |g| {
                g.mat(Mat::Leather, [0.22, 0.13, 0.08]);
                g.add_dyed(&pair);
            }));
        });
    }
    b.interact(Interact::new("small-boots", "Look at the boots", Verb::Listen(&["A pair of boots, size nothing much, put down side by side by somebody who has been told about that. The grass has not grown up round them. It has not had the time."]), on(-1.9, -21.6) + Vec3::Y * 0.12, 0.35, 2.4));
}

/// Leaves that have been blown right up here, and rooks.
fn air(w: &mut World, area: usize) {
    let clear = |p: Vec3| !(p.x.abs() < 2.4 && (p.z - CLEFT).abs() < 2.6);
    for (i, (id, lo, hi, n)) in [
        ("crown-air-0", v3(-6.0, 0.0, 14.0), v3(6.0, 11.0, 30.0), 480usize),
        ("crown-air-1", v3(-9.0, 5.0, -12.0), v3(9.0, 16.0, 7.0), 420),
        ("crown-air-2", v3(-5.0, 6.0, -29.0), v3(5.0, 16.0, -18.0), 320),
    ].into_iter().enumerate() {
        let m = wood::aloft(lie, lo, hi, n, 2500 + i as u64, &clear);
        seen(w, area, id, Iso::ID, m, Motion::Slide(v3(-4.0, lo.y - hi.y - 2.0, -4.0)), Drive::Flag("evening"), 0.18, Noise::None);
    }
    // Two dozen of them, thrown up off the trees like burnt paper.
    let mut g = Geo::default();
    let mut r = Rng::new(2510);
    for _ in 0..26 {
        let p = v3(13.0 + r.range(0.0, 16.0), 9.0 + r.range(0.0, 12.0), -14.0 + r.s() * 15.0);
        g.mat(Mat::Cloth, [0.035, 0.035, 0.045]);
        g.place(p, Quat::from_rotation_y(r.f() * TAU) * Quat::from_rotation_z(r.s() * 0.6), |g| {
            let up = r.range(-0.15, 0.42);
            for s in [-1.0f32, 1.0] {
                let (a, c, d, e) = (v3(0.03 * s, 0.0, -0.10), v3(0.30 * s, up * 0.7, -0.12), v3(0.56 * s, up, 0.04), v3(0.04 * s, 0.0, 0.10));
                for q in [[a, c, e], [c, d, e]] {
                    g.tri(q[0], q[1], q[2]);
                    g.tri(q[0], q[2], q[1]);
                }
            }
            g.bar(v3(0.0, 0.0, -0.26), v3(0.0, 0.0, 0.12), 0.035, 0.050, 6);
            g.bar(v3(0.0, 0.0, 0.10), v3(0.0, 0.0, 0.28), 0.045, 0.012, 6);
        });
    }
    seen(w, area, "rooks", Iso::ID, g.mesh, Motion::Slide(v3(30.0, 22.0, -46.0)), Drive::Flag("evening"), 0.07, Noise::None);
}
