//! The mill: a river that has stopped, and everything that it used to do for
//! people. -z is the way on, and the last of that is a long way down.

use super::kit::*;
use super::wood::{self, Lay, Stood, Wood};
use crate::geo::*;
use crate::level::*;
use crate::places::gothic::shade;
use crate::places::props::{crate_box, open_book};
use crate::rng::{fbm2, mix, noise2, smooth, Rng};
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const IN: f32 = 36.0;
/// The river, from bank to bank, and how deep.
pub const POND: [f32; 2] = [7.0, 20.5];
const BED: f32 = -1.7;
/// The mill: its corners, and its floors.
pub const MILL: [Vec2; 2] = [Vec2::new(-1.0, -2.0), Vec2::new(6.0, 6.0)];
pub const FLOOR: f32 = 0.6;
pub const LOFT: f32 = 5.0;
pub const HOIST: Vec3 = Vec3::new(4.6, FLOOR + 0.02, -0.4);
/// The fence, and the log across the way through it.
pub const FENCE: f32 = -12.6;
pub const LOG: Vec3 = Vec3::new(0.0, LOFT + 0.95, FENCE + 1.15);
pub const BELT: Vec3 = Vec3::new(1.75, LOFT + 3.35, FENCE + 2.15);
/// The lock, and how high the top of it is.
pub const LOCK: [f32; 2] = [-23.4, -15.4];
pub const HIGH: f32 = 8.3;
pub const PUNT: Vec3 = Vec3::new(0.0, LOFT + 0.05, -19.0);
const RISE: f32 = HIGH - LOFT - 0.05;
/// The end of the flume, and of the place.
pub const FOOT: f32 = -150.0;
pub const OUT: f32 = -164.0;

/// The line the flume takes.
pub fn flume() -> &'static Way {
    static WAY: std::sync::OnceLock<&'static Way> = std::sync::OnceLock::new();
    WAY.get_or_init(|| Way::through(&[
        v3(0.0, HIGH + 0.42, -30.4), v3(0.0, HIGH + 0.40, -33.0), v3(0.0, HIGH + 0.10, -37.5), v3(-1.6, HIGH - 0.9, -45.0), v3(-6.5, HIGH - 2.0, -53.0), v3(-11.5, HIGH - 2.7, -62.0),
        v3(-11.0, HIGH - 3.3, -73.0), v3(-3.0, HIGH - 3.9, -82.0), v3(7.0, HIGH - 4.5, -90.0), v3(13.0, HIGH - 5.2, -100.0), v3(11.5, HIGH - 5.9, -111.0),
        v3(3.5, HIGH - 6.3, -119.0), v3(-3.0, HIGH - 6.6, -128.0), v3(-2.4, HIGH - 6.85, -138.0), v3(0.0, 1.82, -146.0), v3(0.0, 1.77, FOOT),
    ]))
}
/// The stretch of it that fell out.
pub const GAP: [f32; 2] = [15.5, 22.0];

/// How far a spot is from the water, and less than nothing in it.
fn water(p: Vec2) -> f32 {
    let wob = 0.35 * noise2(p * 0.25, 300);
    let pond = (POND[0] - p.y).max(p.y - POND[1]) + wob;
    // And the race, beside the mill.
    let race = (-2.9 - p.x).max(p.x + 1.0).max(-3.0 - p.y).max(p.y - 9.0);
    pond.min(race)
}
fn level(x: f32, z: f32) -> f32 {
    if z > -2.0 {
        return FLOOR - 0.06;
    }
    // Room for the head of the flume.
    let trench = 0.7 * smooth(1.5, 1.1, x.abs()) * smooth(-29.3, -29.8, z);
    let y = mix(LOFT, HIGH, smooth(-15.1, -15.5, z)) - trench;
    // Off the edge, and away down the valley.
    mix(y, 1.0 + 1.2 * smooth(-110.0, -48.0, z), smooth(-34.4, -37.0, z))
}
pub fn outside(p: Vec2) -> f32 {
    if p.y < -36.0 {
        // Under the flume, where nobody goes; and the end of it, where they do.
        let way = flume().points().iter().map(|q| v2(q.x, q.z).distance(p)).fold(f32::MAX, f32::min);
        let end = (p.x.abs() - 5.2).max(OUT - 1.5 - p.y).max(p.y - FOOT - 9.0);
        return (way - 3.0).min(end);
    }
    let wide = mix(mix(4.4, 11.0, smooth(25.0, 20.0, p.y)), 8.2, smooth(8.0, 2.0, p.y));
    (p.x.abs() - wide).max(p.y - IN - 1.0)
}
pub fn lie(x: f32, z: f32) -> f32 {
    let p = v2(x, z);
    let d = outside(p);
    let wall = smooth(-34.0, -37.0, z);
    let bank = mix(5.0, 3.0, wall) * smooth(0.0, 2.8, d + 0.3 * noise2(p * 0.7, 304)) + (d - 2.0).clamp(0.0, 40.0) * 0.10 + 1.5 * fbm2(p * 0.06, 301, 3) * smooth(1.8, 8.0, d) + 20.0 * smooth(40.0, 95.0, d);
    // The river comes in at one side and goes out at the other.
    let run = smooth(1.2 + 0.55 * (x.abs() - 9.0).max(0.0), -0.3, (z - 0.5 * (POND[0] + POND[1])).abs() - 6.5) * smooth(90.0, 70.0, x.abs());
    let h = level(x, z) + bank * (1.0 - run) + 0.05 * noise2(p * 0.55, 302) * smooth(0.5, 1.5, (z + 2.0).abs().min((z + 15.3).abs()));
    let wet = smooth(0.35, -0.9, water(p) + 0.0);
    let h = mix(h, BED + 0.25 * noise2(p * 0.4, 303), wet);
    // The lock is dug right down.
    let lock = (p.x.abs() - 2.9).max(LOCK[0] + 0.3 - z).max(z - LOCK[1] - 0.05);
    if lock < 0.0 {
        LOFT - 1.6
    } else if z > LOCK[1] - 0.1 && z < LOCK[1] + 0.8 && x.abs() < 1.9 {
        LOFT - 0.03
    } else {
        h
    }
}
pub const LAY: Lay = Lay {
    lie,
    outside,
    bare: |p| water(p) < 0.5 || p.y < 7.0 && p.y > -3.4 && p.x > -3.2 && p.x < 6.6 || p.y < -14.9 && p.y > -24.0 && p.x.abs() < 3.4,
    rock: |p, n| n.y < 0.66 && p.y < 40.0 && p.y > -48.0 && !(p.y < -28.5 && p.x.abs() < 2.2),
};
pub fn on(x: f32, z: f32) -> Vec3 {
    LAY.on(x, z)
}

const SIDE: &str = "sawn";

pub fn build(w: &mut World, woods: &Wood) -> usize {
    let area = w.areas.len();
    w.areas.push(Area { name: "the-mill", ..Default::default() });
    let mut b = AreaBuilder::new("the-mill", "The Mill");
    under_it(w, &mut b, area, "mill", hour);
    b.a.spawn = Iso::yaw(on(0.0, 31.0) + Vec3::Y * 0.02, 0.0);
    b.a.floor = -14.0;
    b.a.deep = -0.9;
    b.a.turned = "The river puts you back where it found you, and has gone through your pockets.";
    for (lo, hi) in [
        (v3(-130.0, -30.0, -260.0), v3(-14.0, 90.0, 130.0)), (v3(14.0, -30.0, -260.0), v3(130.0, 90.0, 130.0)),
        (v3(-14.0, -30.0, 41.0), v3(14.0, 90.0, 130.0)), (v3(-14.0, -30.0, FOOT + 11.0), v3(14.0, 90.0, -36.6)), (v3(-14.0, -30.0, -260.0), v3(14.0, 90.0, OUT - 5.0)),
    ] {
        b.a.beyond.push((lo, hi));
    }
    let clear = |p: Vec2| (p.y - 14.0).abs() < 10.5 || p.y < 24.0 && p.y > -34.0 && outside(p) < 2.0 || p.y < -34.0 && flume().points().iter().any(|q| v2(q.x, q.z).distance(p) < 4.0);
    let all = LAY.stand(vec![
        Stood { at: v2(-6.3, 26.2), sort: 1, turn: 2.0, size: 1.0, tone: 0.98 },
        Stood { at: v2(6.8, 29.5), sort: 2, turn: 4.0, size: 1.0, tone: 1.04 },
    ], (330, 100), v2(0.0, -62.0), 138.0, 5190, &clear);
    b.solid("ground", Support::Shell, |g| LAY.land(g, &[(-70.0, -34.0, 1.6), (-34.0, -12.0, 1.1), (-12.0, -3.2, 0.62), (-3.2, 7.0, 0.34), (7.0, 12.0, 0.62), (12.0, 34.0, 1.1), (34.0, 70.0, 1.6)], &[(-176.0, -38.0, 1.5), (-38.0, -33.0, 0.5), (-33.0, -24.0, 0.8), (-24.0, -14.8, 0.20), (-14.8, -2.8, 0.7), (-2.8, 9.0, 0.34), (9.0, 42.0, 0.75)], v2(-120.0, -250.0), v2(120.0, 120.0)));
    b.ghost("roots", Support::Fixed, |g| LAY.roots(g, &all));
    b.rough("trunks", Support::Rests, |g| LAY.trunks(g, &all, &|_| 3.6));
    b.solid("the first bank", Support::Shell, |g| {
        revet(g, -11.5, MILL[0].x - 0.02, -1.9, FLOOR - 0.6, LOFT, 1.1, 1900);
        revet(g, MILL[1].x + 0.02, 11.5, -1.9, FLOOR - 0.6, LOFT, 1.1, 1901);
    });
    way_in(&mut b);
    way(&mut b, "on", Iso::yaw(v3(0.0, 1.0, OUT), 0.0), false, 7.5, 7.5, 1910);

    river(w, &mut b, area);
    house(w, &mut b, area);
    saw(w, &mut b, area);
    lock(w, &mut b, area);
    chute(w, &mut b, area);
    about(&mut b);

    b.a.triggers.push(Trigger { id: "mill-in", center: v3(0.0, 1.5, 30.5), half: v3(4.2, 2.0, 1.2), text: "A river, which has stopped for a moment to listen.", checkpoint: true });
    b.a.triggers.push(Trigger { id: "mill-1", center: v3(2.5, FLOOR + 1.0, 4.4), half: v3(3.0, 1.5, 1.2), text: "", checkpoint: true });
    b.a.triggers.push(Trigger { id: "mill-2", center: v3(2.0, LOFT + 1.0, -4.4), half: v3(5.0, 2.0, 1.2), text: "", checkpoint: true });
    b.a.triggers.push(Trigger { id: "mill-3", center: v3(0.0, LOFT + 1.0, -14.2), half: v3(4.0, 2.0, 0.7), text: "", checkpoint: true });
    b.a.triggers.push(Trigger { id: "mill-4", center: v3(0.0, HIGH + 1.0, -26.0), half: v3(6.0, 2.0, 1.4), text: "", checkpoint: true });
    b.a.triggers.push(Trigger { id: "mill-5", center: v3(0.0, 2.0, FOOT - 6.0), half: v3(4.5, 2.0, 1.4), text: "That was four minutes past four, all of it.", checkpoint: true });
    for (name, path) in [
        ("lane", vec![v2(0.0, 30.0), v2(0.5, 23.0)]),
        ("saw yard", vec![v2(2.4, -4.6), v2(-1.0, -8.0)]),
        ("before the lock", vec![v2(2.6, -14.2), v2(1.4, -14.2)]),
        ("the head of the flume", vec![v2(2.5, -25.5), v2(2.2, -28.5)]),
        ("the brow", vec![v2(0.0, -26.5), v2(-3.4, -28.0), v2(-3.6, -33.0)]),
        ("the foot of it", vec![v2(1.8, FOOT - 4.5), v2(0.6, OUT + 4.6)]),
    ] {
        b.opening(name, &path.into_iter().map(|p| on(p.x, p.y)).collect::<Vec<_>>());
    }
    woods.plant(&LAY, w, area, &all);
    for g in &w.areas[area].groves {
        b.a.groves.push(g.clone());
    }
    w.areas[area] = b.finish();
    w.areas[area].name = "the-mill";
    LAY.loose(w, area, (v2(-9.0, -34.0), v2(9.0, 38.0)), 5200, &|p| water(p) < 0.4 || p.y < 7.2 && p.y > -3.2 && p.x > -3.0 && p.x < 6.4 || p.y < -14.7 && p.y > -24.0 && p.x.abs() < 3.4);
    LAY.loose(w, area, (v2(-5.0, OUT - 3.0), v2(5.0, FOOT + 4.0)), 1700, &|_| false);
    LAY.bracken(w, area, (v2(-24.0, -60.0), v2(24.0, 46.0)), 4600, &|p| water(p) > 1.0);
    LAY.bracken(w, area, (v2(-22.0, OUT - 10.0), v2(22.0, -60.0)), 3600, &|_| true);
    air(w, area);
    area
}

/// The mouth of the old level, in a face of rock.
fn way_in(b: &mut AreaBuilder) {
    let (z, y) = (IN, FLOOR);
    b.solid("the mouth", Support::Shell, |g| {
        let (a, c) = (z - 0.9, z + 1.4);
        crag(g, &[v2(-9.0, c), v2(-1.5, c), v2(-1.5, a), v2(-9.0, a)], y - 1.0, y + 6.6, 0.45, 311);
        crag(g, &[v2(1.5, c), v2(9.0, c), v2(9.0, a), v2(1.5, a)], y - 1.0, y + 6.2, 0.45, 312);
        crag(g, &[v2(-2.2, c), v2(2.2, c), v2(2.2, a + 0.05), v2(-2.2, a + 0.05)], y + 3.1, y + 6.8, 0.25, 313);
        g.mat(Mat::Cliff, [0.4, 0.38, 0.36]);
        g.boxy(v3(-2.0, y + 2.85, a - 0.22), v3(2.0, y + 3.2, c));
        g.place(v3(0.0, y, z), Quat::from_rotation_y(PI), |g| {
            g.mat(Mat::Wood, shade(OLD, 0.75));
            g.wall(-1.75, 1.75, -0.4, 3.0, 0.30, &[super::crown::ADIT]);
        });
    });
    b.portal("back", Iso::yaw(v3(0.0, y, z), PI), super::crown::ADIT);
    b.opening("back", &[v3(0.0, y, z - 1.8), v3(0.0, y, z - 0.5)]);
}

/// Stopped, it is a floor. Going, it is a river.
fn river(w: &mut World, b: &mut AreaBuilder, area: usize) {
    b.ghost("water", Support::Rests, |g| {
        g.mat(Mat::Glow, [1.0; 3]);
        let first = g.mesh.verts.len();
        for i in 0..42 {
            let (a, c) = (-84.0 + 4.0 * i as f32, -80.0 + 4.0 * i as f32);
            g.quad(v3(a, 0.0, POND[1] + 1.0), v3(c, 0.0, POND[1] + 1.0), v3(c, 0.0, POND[0] - 1.0), v3(a, 0.0, POND[0] - 1.0));
        }
        g.quad(v3(-3.3, 0.0, POND[0] - 1.0), v3(-0.6, 0.0, POND[0] - 1.0), v3(-0.6, 0.0, -2.6), v3(-3.3, 0.0, -2.6));
        g.mesh.verts[first..].iter_mut().for_each(|v| v.mat |= STILL);
    });
    // What it is standing on is only there while it is not going.
    let slab = boxes(&[(v3(-26.0, -0.5, POND[0] - 1.2), v3(26.0, 0.0, POND[1] + 1.2)), (v3(-3.3, -0.5, -2.6), v3(-0.6, 0.0, POND[0] - 1.2))]);
    felt(w, area, "the top of the water", Iso::ID, slab.clone(), Motion::Here, Drive::While("", "river"), 1.0);
    let face = felt(w, area, "river", Iso::ID, slab, Motion::Slide(Vec3::Y * -0.02), Drive::Flag("river"), 1.0);
    w.thin.push(face);
    w.stopped.push(Stopped {
        parts: vec![face],
        flag: "river",
        words: ["Let it run", "Stop it"],
        under: vec![(v3(-27.0, -1.0, POND[0] - 0.4), v3(27.0, 0.35, POND[1] + 0.4))],
        behind: vec![(v3(HOIST.x - 1.1, FLOOR - 0.3, HOIST.z - 1.1), v3(HOIST.x + 1.1, FLOOR + 2.4, HOIST.z + 1.1))],
        mind: "Not from where you are standing. You would regret it, and then you would be wet.",
        hears: true,
        ..Default::default()
    });
    // Foam, in rafts and strings, which is how one can tell.
    let (long, step) = (9.0f32, 6usize);
    let mut g = Geo::default();
    let mut r = Rng::new(2700);
    let pale = [0.78, 0.80, 0.80];
    // Strung out along lines that come round to where they began.
    let fleck = |g: &mut Geo, p: Vec3, a: f32, b: f32| {
        g.mat(Mat::Plaster, pale);
        let at = |k: usize| { let t = TAU * k as f32 / 7.0; p + v3(t.cos() * a, 0.0, t.sin() * b) };
        (0..7).for_each(|k| g.tri(p + Vec3::Y * 0.004, at(k + 1), at(k)));
    };
    for _ in 0..34 {
        let (z0, phase, sway) = (mix(POND[0] - 0.1, POND[1] + 0.1, r.f()), r.f() * TAU, r.range(0.1, 0.45));
        let (from, far) = (r.f() * long, r.range(1.5, 7.0));
        for _ in 0..(far * 9.0) as usize {
            let x = from + r.f() * far;
            let z = z0 + sway * (TAU * x / long + phase).sin() + 0.05 * r.s();
            let s = r.range(0.012, 0.042);
            for k in -(step as i32) / 2..(step as i32) / 2 {
                fleck(&mut g, v3(x - long + long * k as f32, 0.006, z), s * r.range(1.3, 3.0), s);
            }
        }
    }
    seen(w, area, "foam", Iso::ID, g.mesh, Motion::Run { by: Vec3::X * long }, Drive::Flag("river"), 0.30, Noise::None);
    let mut g = Geo::default();
    for _ in 0..120 {
        let (x, z, s) = (r.range(-2.8, -1.2), r.f() * 4.0, r.range(0.015, 0.045));
        for k in 0..2 {
            fleck(&mut g, v3(x, 0.006, z + 4.0 * k as f32 - 1.8), s, s * 3.0);
        }
    }
    seen(w, area, "foam in the race", Iso::ID, g.mesh, Motion::Run { by: Vec3::Z * -4.0 }, Drive::Flag("river"), 0.55, Noise::None);
    b.solid("race walls", Support::Shell, |g| {
        g.mat(Mat::Rubble, [0.60, 0.57, 0.52]);
        g.boxy(v3(-3.35, BED - 0.2, -2.4), v3(-2.95, FLOOR + 0.05, 6.4));
        g.boxy(v3(-3.35, BED - 0.2, -2.9), v3(-0.9, 0.9, -2.3));
    });
}

/// A boarded upper storey on a stone lower one, and a wheel.
fn house(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let (lo, hi) = (MILL[0], MILL[1]);
    let mid = (lo + hi) * 0.5;
    let half = (hi - lo) * 0.5;
    let t = 0.40;
    let (eaves, ridge) = (LOFT + 2.35, LOFT + 5.0);
    let door = Hole { x: 0.0, w: 1.5, sill: FLOOR, spring: FLOOR + 2.0, rise: 0.35 };
    let window = |x: f32, y: f32, w: f32, h: f32| Hole { x, w, sill: y, spring: y + h, rise: 0.0 };
    let quarter = Quat::from_rotation_y(FRAC_PI_2);
    b.solid("mill, below", Support::Shell, |g| {
        g.mat(Mat::Rubble, [0.86, 0.80, 0.70]);
        g.at(v3(mid.x, 0.0, hi.y - t * 0.5), |g| g.wall(-half.x, half.x, BED, LOFT - 0.2, t, &[door, window(2.3, FLOOR + 1.0, 0.9, 1.0)]));
        g.at(v3(mid.x, 0.0, lo.y + t * 0.5), |g| g.wall(-half.x, half.x, BED, LOFT - 0.2, t, &[]));
        // Towards the wheel, with a hole for its axle.
        g.place(v3(lo.x + t * 0.5, 0.0, mid.y), quarter, |g| g.wall(-half.y + t, half.y - t, BED, LOFT - 0.2, t, &[window(1.6, FLOOR + 1.0, 1.0, 1.1)]));
        g.place(v3(hi.x - t * 0.5, 0.0, mid.y), quarter, |g| g.wall(-half.y + t, half.y - t, BED, LOFT - 0.2, t, &[]));
        g.mat(Mat::Cobble, [0.66, 0.62, 0.56]);
        g.boxy(v3(lo.x + 0.1, FLOOR - 0.5, lo.y + 0.1), v3(hi.x - 0.1, FLOOR, hi.y - t));
    });
    b.solid("mill, above", Support::Shell, |g| {
        let loft = Hole { x: -0.5, w: 1.4, sill: LOFT, spring: LOFT + 2.05, rise: 0.0 };
        let gable = move |x: f32| eaves + (ridge - eaves) * (1.0 - (x / half.x).abs());
        g.mat(Mat::Wood, shade(OLD, 1.0));
        g.at(v3(mid.x, 0.0, hi.y - 0.10), |g| g.wall_top(-half.x, half.x, LOFT - 0.2, 0.16, &[window(0.0, LOFT + 0.9, 1.2, 1.1)], &gable, 16));
        g.at(v3(mid.x, 0.0, lo.y + 0.10), |g| g.wall_top(-half.x, half.x, LOFT - 0.2, 0.16, &[loft], &gable, 16));
        for x in [lo.x + 0.10, hi.x - 0.10] {
            g.place(v3(x, 0.0, mid.y), quarter, |g| g.wall(-half.y + 0.18, half.y - 0.18, LOFT - 0.2, eaves + 0.05, 0.16, &[window(0.0, LOFT + 0.9, 1.0, 0.9)]));
        }
        // Weatherboards, and posts at the corners.
        let mut r = Rng::new(2710);
        for i in 0..11 {
            let y = LOFT - 0.15 + 0.225 * i as f32;
            for s in [-1.0f32, 1.0] {
                let x = mid.x + s * half.x;
                for (a, c) in [(lo.y, mid.y - 0.52), (mid.y + 0.52, hi.y)] {
                    g.mat(Mat::Wood, shade(OLD, r.range(0.75, 1.05)));
                    g.bevel(v3((x - 0.02 * s).min(x + 0.03 * s), y, a), v3((x - 0.02 * s).max(x + 0.03 * s), y + 0.21, c), 0.006);
                }
            }
        }
        g.mat(Mat::Wood, shade(OLD, 0.7));
        for x in [lo.x, hi.x] {
            for z in [lo.y, hi.y] {
                g.bevel(v3(x - 0.11, LOFT - 0.25, z - 0.11), v3(x + 0.11, eaves, z + 0.11), 0.012);
            }
        }
    });
    // The loft floor, round the hatch, and the beams that it is on.
    let (hx, hz) = ([HOIST.x - 1.0, HOIST.x + 1.0], [HOIST.z - 1.0, HOIST.z + 1.0]);
    b.solid("loft floor", Support::Shell, |g| {
        g.mat(Mat::Wood, shade(DEAL, 0.75));
        let (x0, x1, z0, z1) = (lo.x + 0.15, hi.x - 0.15, lo.y + 0.15, hi.y - 0.15);
        for (a, c) in [(v2(x0, z0), v2(hx[0], z1)), (v2(hx[1], z0), v2(x1, z1)), (v2(hx[0], z0), v2(hx[1], hz[0])), (v2(hx[0], hz[1]), v2(hx[1], z1))] {
            g.boxy(v3(a.x, LOFT - 0.16, a.y), v3(c.x, LOFT - 0.005, c.y));
        }
        g.mat(Mat::Wood, shade(OLD, 0.65));
        for z in [0.95f32, 2.9, 4.6] {
            g.bevel(v3(x0, LOFT - 0.42, z - 0.11), v3(x1, LOFT - 0.16, z + 0.11), 0.014);
        }
    });
    b.solid("hatch rail", Support::Fixed, |g| {
        for z in [hz[0] + 0.05, hz[1] - 0.05] {
            pole(g, v3(hx[0] - 0.08, LOFT - 0.1, z), v3(hx[0] - 0.08, LOFT + 0.95, z), 0.035, 0.03);
        }
        for (x, z) in [(hx[1] - 0.05, hz[1] + 0.08), (hx[0] - 0.08, hz[1] + 0.08)] {
            pole(g, v3(x, LOFT - 0.1, z), v3(x, LOFT + 0.95, z), 0.035, 0.03);
        }
        pole(g, v3(hx[0] - 0.14, LOFT + 0.92, hz[1] + 0.08), v3(hx[1] + 0.02, LOFT + 0.92, hz[1] + 0.08), 0.03, 0.028);
        pole(g, v3(hx[0] - 0.14, LOFT + 0.5, hz[1] + 0.08), v3(hx[1] + 0.02, LOFT + 0.5, hz[1] + 0.08), 0.026, 0.024);
    });
    b.solid("mill roof", Support::Shell, |g| {
        let run = half.x + 0.35;
        let slope = (ridge - eaves) / half.x;
        for s in [-1.0f32, 1.0] {
            let n = 15;
            let mut r = Rng::new(2720);
            for i in 0..n {
                let (a, c) = (run * i as f32 / n as f32, run * (i + 1) as f32 / n as f32 + 0.05);
                let y = |x: f32| ridge + 0.14 - slope * x;
                let (z0, z1) = (lo.y - 0.35, hi.y + 0.35);
                let m = 24;
                for k in 0..m {
                    let (za, zb) = (mix(z0, z1, k as f32 / m as f32), mix(z0, z1, (k + 1) as f32 / m as f32));
                    g.mat(Mat::Tile, shade([0.62, 0.38, 0.26], r.range(0.72, 1.08)));
                    let lift = 0.045;
                    let p = [v3(mid.x + s * a, y(a), za), v3(mid.x + s * a, y(a), zb), v3(mid.x + s * c, y(c) + lift, zb), v3(mid.x + s * c, y(c) + lift, za)];
                    if s > 0.0 { g.quad(p[0], p[1], p[2], p[3]) } else { g.quad(p[1], p[0], p[3], p[2]) }
                    let d = Vec3::Y * 0.055;
                    if s > 0.0 { g.quad(p[3], p[2], p[2] - d, p[3] - d) } else { g.quad(p[2], p[3], p[3] - d, p[2] - d) }
                }
            }
            // What is under them.
            g.mat(Mat::Wood, shade(OLD, 0.6));
            let y = |x: f32| ridge + 0.08 - slope * x;
            let (z0, z1) = (lo.y - 0.33, hi.y + 0.33);
            let q = [v3(mid.x, y(0.0), z0), v3(mid.x, y(0.0), z1), v3(mid.x + s * run, y(run), z1), v3(mid.x + s * run, y(run), z0)];
            if s > 0.0 { g.quad(q[3], q[2], q[1], q[0]) } else { g.quad(q[0], q[1], q[2], q[3]) }
        }
        for z in [lo.y - 0.36, hi.y + 0.36] {
            for s in [-1.0f32, 1.0] {
                g.mat(Mat::Wood, shade(OLD, 0.8));
                let (p, q) = (v3(mid.x, ridge + 0.10, z), v3(mid.x + s * (run + 0.06), ridge + 0.10 - slope * (run + 0.06), z));
                let d = (q - p).normalize();
                g.place((p + q) * 0.5, Quat::from_rotation_z(d.y.atan2(d.x)), |g| g.bevel(v3(-p.distance(q) * 0.5, -0.12, -0.03), v3(p.distance(q) * 0.5, 0.12, 0.03), 0.008));
            }
        }
        g.mat(Mat::Tile, [0.52, 0.32, 0.22]);
        g.bar(v3(mid.x, ridge + 0.12, lo.y - 0.36), v3(mid.x, ridge + 0.12, hi.y + 0.36), 0.10, 0.10, 8);
    });
    b.a.zones.push(Zone { name: "in the mill", center: v3(mid.x, (FLOOR + LOFT) * 0.5 - 0.1, mid.y), half: v3(half.x - 0.35, (LOFT - FLOOR) * 0.5, half.y - 0.35), yaw: 0.0, sky: 0.30, echo: 0.35, fill: v3(0.010, 0.008, 0.006), soft: 0.5, hush: 0.2 });
    b.a.zones.push(Zone { name: "in the loft", center: v3(mid.x, LOFT + 2.0, mid.y), half: v3(half.x - 0.15, 2.1, half.y - 0.15), yaw: 0.0, sky: 0.36, echo: 0.25, fill: v3(0.010, 0.008, 0.006), soft: 0.4, hush: 0.1 });
    lamp(b, v3(lo.x + t - 0.02, FLOOR + 2.1, 4.6), Vec3::X, 4.4);
    lamp(b, v3(hi.x - t + 0.02, FLOOR + 2.1, 1.6), Vec3::NEG_X, 4.4);
    lamp(b, v3(lo.x + 0.20, LOFT + 1.9, 0.0), Vec3::X, 4.0);

    // The jetty.
    b.solid("jetty", Support::Rests, |g| {
        g.at(v3(mid.x, 0.0, 0.0), |g| decking(g, v3(-1.2, 0.33, hi.y + 0.02), v3(1.2, 0.40, 9.3), 0.24, OLD, 2730));
        for (x, z) in [(-1.1f32, 6.6f32), (1.1, 6.6), (-1.1, 9.1), (1.1, 9.1)] {
            pole(g, v3(mid.x + x, BED - 0.3, z), v3(mid.x + x, if z > 8.0 { 1.15 } else { 0.34 }, z), 0.10, 0.09);
        }
        g.mat(Mat::Wood, shade(OLD, 0.7));
        for z in [6.7f32, 9.0] {
            g.bevel(v3(mid.x - 1.15, 0.20, z - 0.06), v3(mid.x + 1.15, 0.335, z + 0.06), 0.01);
        }
    });
    // The wheel, in the race.
    let hub = v3(-1.98, 1.95, 2.0);
    let mut g = Geo::default();
    let (r0, wide) = (2.35f32, 0.55f32);
    for s in [-1.0f32, 1.0] {
        g.mat(Mat::Wood, shade(OLD, 0.75));
        let ring: Vec<Vec3> = (0..40).map(|i| { let a = TAU * i as f32 / 40.0; v3(s * wide, a.sin() * (r0 - 0.16), a.cos() * (r0 - 0.16)) }).collect();
        g.sweep(&[v2(-0.14, -0.035), v2(0.14, -0.035), v2(0.14, 0.035), v2(-0.14, 0.035)], &ring, Vec3::X, true, false);
        for i in 0..8 {
            let a = TAU * i as f32 / 8.0;
            g.bar(v3(s * wide, 0.0, 0.0), v3(s * wide, a.sin() * (r0 - 0.2), a.cos() * (r0 - 0.2)), 0.055, 0.05, 6);
        }
    }
    for i in 0..24 {
        let a = TAU * i as f32 / 24.0;
        g.mat(Mat::Wood, shade(OLD, 0.70 + 0.1 * (i % 3) as f32));
        g.place(v3(0.0, a.sin() * (r0 - 0.20), a.cos() * (r0 - 0.20)), Quat::from_rotation_x(-a), |g| {
            g.boxy(v3(-wide, -0.016, -0.22), v3(wide, 0.016, 0.24));
        });
    }
    g.mat(Mat::Wood, shade(OLD, 0.6));
    g.bar(v3(-0.85, 0.0, 0.0), v3(1.9, 0.0, 0.0), 0.13, 0.13, 10);
    // And the big cog on the inner end of it.
    g.mat(Mat::Wood, shade(DEAL, 0.7));
    g.place(v3(1.75, 0.0, 0.0), Quat::from_rotation_z(-FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.06), v2(0.72, -0.06), v2(0.72, 0.06), v2(0.0, 0.06)], 30));
    for i in 0..26 {
        let a = TAU * i as f32 / 26.0;
        g.place(v3(1.75, a.sin() * 0.76, a.cos() * 0.76), Quat::from_rotation_x(-a), |g| g.bevel(v3(-0.05, -0.030, -0.05), v3(0.05, 0.030, 0.07), 0.006));
    }
    let mut g2 = Geo::default();
    g2.add(&own(g.mesh));
    let wheel = both(w, area, "the wheel", Iso::new(hub, Quat::IDENTITY), g2.mesh, boxes(&[(v3(-wide, -1.9, -1.4), v3(wide, 1.9, 1.4)), (v3(1.66, -0.7, -0.7), v3(1.85, 0.7, 0.7))]), Motion::Spin { axis: Vec3::X, rate: -1.1 }, Drive::Flag("river"), 1.6, Noise::Engine);
    let _ = wheel;
    // The hoist, which is for sacks.
    let mut g = Geo::default();
    decking(&mut g, v3(-0.94, -0.06, -0.94), v3(0.94, 0.0, 0.94), 0.235, DEAL, 2740);
    g.mat(Mat::Wood, shade(OLD, 0.8));
    for z in [-0.7f32, 0.7] {
        g.bevel(v3(-0.92, -0.13, z - 0.05), v3(0.92, -0.06, z + 0.05), 0.01);
    }
    for (x, z) in [(-0.88f32, -0.88f32), (0.88, -0.88), (0.88, 0.88), (-0.88, 0.88)] {
        rope(&mut g, v3(x, 0.02, z), v3(0.0, 2.3, 0.0), 0.0, 0.014);
    }
    let up = LOFT - HOIST.y - 0.003;
    both(w, area, "hoist", Iso::new(HOIST, Quat::IDENTITY), g.mesh, boxes(&[(v3(-0.94, -0.12, -0.94), v3(0.94, 0.0, 0.94))]), Motion::Climb { by: Vec3::Y * up, soft: 0.2 }, Drive::Flag("river"), 0.50, Noise::Wood);
    // Its rope, which is wound in as it comes up: two lengths, one in the other.
    let top = ridge - 0.45;
    let mut g = Geo::default();
    rope(&mut g, v3(0.0, 2.3, 0.0), v3(0.0, top - HOIST.y, 0.0), 0.0, 0.020);
    seen(w, area, "hoist rope", Iso::new(HOIST, Quat::IDENTITY), g.mesh, Motion::Here, Drive::While("", "river"), 1.0, Noise::None);
    let mut g = Geo::default();
    rope(&mut g, v3(0.0, LOFT + 2.3 - HOIST.y, 0.0), v3(0.0, top - HOIST.y, 0.0), 0.0, 0.020);
    seen(w, area, "hoist rope, up", Iso::new(HOIST, Quat::IDENTITY), g.mesh, Motion::Here, Drive::Flag("river"), 1.0, Noise::None);
    b.solid("hoist beam", Support::Fixed, |g| {
        g.mat(Mat::Wood, shade(OLD, 0.7));
        let y = ridge - 0.40;
        g.bevel(v3(mid.x - 0.3, y - 0.08, HOIST.z - 0.09), v3(HOIST.x + 0.35, y + 0.08, HOIST.z + 0.09), 0.012);
        g.bar(v3(mid.x, LOFT - 0.1, HOIST.z), v3(mid.x, ridge, HOIST.z), 0.09, 0.08, 8);
        g.bar(v3(mid.x, LOFT + 2.9, HOIST.z), v3(HOIST.x - 0.3, y - 0.05, HOIST.z), 0.05, 0.05, 6);
    });
}

/// A log that is in the way, and a saw that is for logs.
fn saw(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let y = LOFT;
    // The fence: whole poles, sharpened, and a way through for carts.
    b.solid("the fence", Support::Rests, |g| {
        let mut r = Rng::new(2750);
        let mut x = -11.2f32;
        while x < 11.2 {
            if x.abs() > 1.42 && lie(x, FENCE) < y + 1.6 {
                let p = v3(x, lie(x, FENCE), FENCE + r.s() * 0.03);
                let h = r.range(3.1, 3.5);
                pole(g, p - Vec3::Y * 0.5, p + Vec3::Y * h, 0.135, 0.125);
                g.mat(Mat::Wood, shade(DEAL, 0.8));
                g.bar(p + Vec3::Y * h, p + Vec3::Y * (h + 0.34), 0.124, 0.01, 9);
            }
            x += 0.262;
        }
        g.mat(Mat::Wood, shade(OLD, 0.8));
        for h in [0.9f32, 2.5] {
            for s in [-1.0f32, 1.0] {
                g.bevel(v3((s * 1.35).min(s * 9.4), y + h - 0.07, FENCE - 0.20), v3((s * 1.35).max(s * 9.4), y + h + 0.07, FENCE - 0.11), 0.01);
            }
        }
        for s in [-1.0f32, 1.0] {
            g.bevel(v3(s * 1.36 - 0.13, y - 0.4, FENCE - 0.15), v3(s * 1.36 + 0.13, y + 4.15, FENCE + 0.15), 0.02);
            // And the saw's own frame, out from that.
            g.bevel(v3(s * 1.36 - 0.10, y - 0.4, LOG.z + 0.85), v3(s * 1.36 + 0.10, y + 4.15, LOG.z + 1.05), 0.02);
            g.bevel(v3(s * 1.36 - 0.09, y + 3.95, FENCE), v3(s * 1.36 + 0.09, y + 4.13, LOG.z + 1.0), 0.014);
        }
        g.bevel(v3(-1.5, y + 4.13, FENCE - 0.12), v3(1.5, y + 4.33, FENCE + 0.12), 0.02);
        g.bevel(v3(-2.4, y + 4.13, LOG.z + 0.85), v3(2.4, y + 4.33, LOG.z + 1.05), 0.02);
    });
    // The bench the log is on, in two halves, with room to walk between them.
    b.solid("saw bench", Support::Rests, |g| {
        g.mat(Mat::Wood, shade(OLD, 0.85));
        for s in [-1.0f32, 1.0] {
            for x in [0.98f32, 3.6] {
                for z in [-0.42f32, 0.42] {
                    g.bevel(v3(s * x - 0.07, y - 0.3, LOG.z + z - 0.07), v3(s * x + 0.07, y + 0.36, LOG.z + z + 0.07), 0.01);
                }
            }
            for z in [-0.42f32, 0.42] {
                g.bevel(v3((s * 0.9).min(s * 5.1), y + 0.30, LOG.z + z - 0.06), v3((s * 0.9).max(s * 5.1), y + 0.42, LOG.z + z + 0.06), 0.01);
            }
            for z in [-0.42f32, 0.42] {
                g.bevel(v3(s * 5.0 - 0.07, y - 0.3, LOG.z + z - 0.07), v3(s * 5.0 + 0.07, y + 0.36, LOG.z + z + 0.07), 0.01);
            }
        }
    });
    let fat = 0.52;
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        let mut g = Geo::default();
        g.place(Vec3::ZERO, Quat::from_rotation_y(FRAC_PI_2), |g| wood::billet(g, fat, if s < 0.0 { 0.0 } else { -2.9 }, if s < 0.0 { 2.9 } else { 0.0 }, 2760 + i as u64));
        let mut h = Geo::new(Mat::Beech);
        h.loft(2, Vec3::Y, false, true, 8, |k| Vec3::X * s * [0.0f32, 2.9][if s > 0.0 { k } else { 1 - k }], |_, k| Vec2::from_angle(TAU * (k as f32 + 0.5) / 8.0) * fat);
        both(w, area, ["half a log", "the other half"][i], Iso::new(LOG, Quat::IDENTITY), g.mesh, h.mesh, Motion::Slide(Vec3::X * s * 2.0), Drive::Flag(SIDE), 1.1, Noise::Wood);
    }
    // What holds the log still so that it cannot be cut. He was very firm.
    let mut g = Geo::default();
    let n = 9;
    let arc = |k: usize| { let a = -0.72 + (PI + 1.44) * k as f32 / n as f32; v3(0.34, a.sin() * (fat + 0.035), a.cos() * (fat + 0.035)) + LOG };
    let l = arc(0).distance(arc(1));
    g.mat(Mat::Cloth, HEMP);
    for o in [-0.045f32, 0.0, 0.045] {
        g.bar(v3(o, -0.01, 0.0), v3(o, l + 0.01, 0.0), 0.022, 0.022, 6);
    }
    w.meshes.push(g.mesh);
    let mesh = w.meshes.len() - 1;
    for k in 0..n {
        let (p, q) = (arc(k), arc(k + 1));
        w.wicks.push(WickDef { part: None, id: "log-rope".into(), area, pos: (p + q) * 0.5, body: None, fuel: Fuel::Cord, lit: false, shadow: false, mesh: Some((mesh, Iso::new(p, Quat::from_rotation_arc(Vec3::Y, (q - p).normalize())))) });
    }
    w.rules.push(Rule { flag: "log-loose", when: vec![When::Lit("log-rope")], text: "", keeps: true });
    // The shaft from the mill, which goes round when the wheel does.
    let (a, c) = (v3(BELT.x, BELT.y, -2.1), v3(BELT.x, BELT.y, BELT.z + 0.1));
    let mut g = Geo::default();
    g.mat(Mat::Iron, [0.30, 0.28, 0.27]);
    g.bar(v3(0.0, 0.0, a.z - c.z + 0.3), v3(0.0, 0.0, -0.18), 0.045, 0.045, 10);
    let drum = |g: &mut Geo, r: f32| g.place(Vec3::ZERO, Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.10), v2(r, -0.10), v2(r + 0.012, 0.0), v2(r, 0.10), v2(0.0, 0.10)], 26));
    g.mat(Mat::Wood, shade(DEAL, 0.7));
    g.at(v3(0.0, 0.0, -0.1), |g| drum(g, 0.34));
    for i in 0..5 {
        let t = TAU * i as f32 / 5.0;
        g.bar(v3(t.cos() * 0.1, t.sin() * 0.1, 0.01), v3(t.cos() * 0.33, t.sin() * 0.33, 0.01), 0.02, 0.02, 5);
    }
    seen(w, area, "line shaft", Iso::new(c, Quat::IDENTITY), g.mesh, Motion::Spin { axis: Vec3::Z, rate: 3.2 }, Drive::Flag("river"), 3.0, Noise::None);
    b.solid("hangers", Support::Fixed, |g| {
        // A post half-way, a bracket at the fence, and a hole in the mill.
        g.mat(Mat::Wood, shade(OLD, 0.75));
        let z = -6.6;
        g.bevel(v3(BELT.x + 0.14, y - 0.4, z - 0.09), v3(BELT.x + 0.32, BELT.y + 0.3, z + 0.09), 0.014);
        g.bevel(v3(BELT.x - 0.16, BELT.y - 0.16, z - 0.07), v3(BELT.x + 0.16, BELT.y - 0.03, z + 0.07), 0.01);
        g.bevel(v3(BELT.x - 0.14, BELT.y - 0.18, LOG.z + 0.88), v3(BELT.x + 0.14, BELT.y - 0.03, LOG.z + 1.45), 0.01);
        g.bevel(v3(BELT.x - 0.09, BELT.y - 0.10, LOG.z + 0.88), v3(BELT.x + 0.09, y + 4.14, LOG.z + 1.03), 0.01);
    });
    // The saw: an arm on a pin, and a blade on the end of it.
    let pin = v3(0.0, BELT.y, BELT.z - 0.02);
    let arm = 1.75;
    b.solid("saw pin", Support::Fixed, |g| {
        g.mat(Mat::Iron, BLACK);
        g.bar(v3(-1.3, pin.y, pin.z - 0.25), v3(1.3, pin.y, pin.z - 0.25), 0.04, 0.04, 8);
        for s in [-1.0f32, 1.0] {
            g.bevel(v3(s * 1.28 - 0.05, pin.y - 0.06, LOG.z + 0.86), v3(s * 1.28 + 0.05, pin.y + 0.06, pin.z - 0.18), 0.008);
        }
    });
    let mut g = Geo::default();
    g.mat(Mat::Wood, shade(DEAL, 0.9));
    g.bevel(v3(-0.16, -arm, -0.05), v3(-0.07, 0.15, 0.05), 0.01);
    g.bevel(v3(0.07, -arm, -0.05), v3(0.16, 0.15, 0.05), 0.01);
    g.mat(Mat::Iron, BLACK);
    g.bar(v3(-0.2, -arm + 0.08, 0.0), v3(0.2, -arm + 0.08, 0.0), 0.022, 0.022, 8);
    let hinge = v3(0.0, pin.y, pin.z - 0.25);
    let swing = Motion::Turn { axis: Vec3::X, angle: 1.16 };
    let high = Quat::from_rotation_x(-0.55);
    let k = seen(w, area, "saw arm", Iso::new(hinge, high), g.mesh, swing, Drive::While("sawing", "sawn"), 1.5, Noise::Wood);
    let mut g = Geo::default();
    g.mat(Mat::Iron, [0.62, 0.62, 0.64]);
    let teeth = 44;
    let r0 = 0.62;
    let rim: Vec<Vec3> = (0..teeth * 2).map(|i| { let a = TAU * i as f32 / (teeth * 2) as f32; v3(0.0, a.sin(), a.cos()) * if i % 2 == 0 { r0 } else { r0 - 0.045 } }).collect();
    g.bar(v3(-0.10, 0.0, 0.0), v3(0.10, 0.0, 0.0), 0.05, 0.05, 10);
    for i in 0..rim.len() {
        let (p, q) = (rim[i], rim[(i + 1) % rim.len()]);
        g.tri(v3(0.004, 0.0, 0.0), p + Vec3::X * 0.003, q + Vec3::X * 0.003);
        g.tri(v3(-0.004, 0.0, 0.0), q - Vec3::X * 0.003, p - Vec3::X * 0.003);
        g.tri(v3(0.004, 0.0, 0.0), q + Vec3::X * 0.003, p + Vec3::X * 0.003);
    }
    let at = hinge + high * v3(0.0, -arm + 0.08, 0.0);
    let d = seen(w, area, "saw blade", Iso::new(at, Quat::IDENTITY), g.mesh, Motion::Spin { axis: Vec3::X, rate: 9.0 }, Drive::Flag("turning"), 6.0, Noise::Engine);
    w.parts[d].on = Some(k);
    w.rules.push(Rule { flag: "turning", when: vec![When::Flag("river"), When::Flag("belt")], text: "", keeps: false });
    w.rules.push(Rule { flag: "sawing", when: vec![When::Flag("turning"), When::Flag("log-loose")], text: "", keeps: false });
    w.rules.push(Rule { flag: "sawn", when: vec![When::At("saw arm", 1.0)], text: "It goes through it as if it were a cheese, and both halves get out of the way.", keeps: true });
    // The belt, which somebody was just throwing on.
    let mut g = Geo::default();
    g.mat(Mat::Leather, [0.34, 0.22, 0.14]);
    let (ca, ra, cb, rb) = (v2(BELT.x, BELT.y), 0.365f32, v2(0.0, BELT.y), 0.255f32);
    let n = 22;
    let mut loopy = vec![];
    for i in 0..=n { let t = -FRAC_PI_2 + PI * i as f32 / n as f32; loopy.push(ca + Vec2::from_angle(t) * ra) }
    for i in 0..=n { let t = FRAC_PI_2 + PI * i as f32 / n as f32; loopy.push(cb + Vec2::from_angle(t) * rb) }
    let m = loopy.len();
    let off = v3(BELT.x, BELT.y, BELT.z);
    for i in 0..m {
        let (p, q) = (loopy[i], loopy[(i + 1) % m]);
        let v = |p: Vec2, z: f32| v3(p.x, p.y, off.z + z) - off;
        g.quad(v(p, 0.07), v(q, 0.07), v(q, -0.07), v(p, -0.07));
        g.quad(v(p, -0.07), v(q, -0.07), v(q, 0.07), v(p, 0.07));
    }
    let slack = v3(0.10, -0.62, 0.85);
    let q = Quat::from_rotation_z(0.10) * Quat::from_rotation_x(0.0);
    let hull = boxes(&[(v3(-BELT.x - 0.3, -0.42, -0.12), v3(0.42, 0.42, 0.12))]);
    let e = both(w, area, "belt", Iso::new(off + slack, Quat::IDENTITY), g.mesh, hull, Motion::Climb { by: -slack, soft: 0.2 }, Drive::Flag("belt"), 2.4, Noise::Wood);
    let _ = q;
    w.thin.push(e);
    w.stopped.push(Stopped { parts: vec![e], flag: "belt", words: ["Let it go on", "Take it off again"], ..Default::default() });
    let mut g = Geo::default();
    g.mat(Mat::Wood, shade(DEAL, 0.7));
    g.place(Vec3::ZERO, Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.10), v2(0.235, -0.10), v2(0.245, 0.0), v2(0.235, 0.10), v2(0.0, 0.10)], 22));
    g.mat(Mat::Iron, BLACK);
    g.bar(v3(0.0, 0.0, -0.25), v3(0.0, 0.0, 0.14), 0.03, 0.03, 8);
    seen(w, area, "saw pulley", Iso::new(v3(0.0, BELT.y, BELT.z), Quat::IDENTITY), g.mesh, Motion::Spin { axis: Vec3::Z, rate: 4.6 }, Drive::Flag("turning"), 4.0, Noise::None);
    // Years of it.
    let m = wood::heap(v2(-1.1, LOG.z - 0.9), v2(1.1, LOG.z + 1.3), (16, 16), &|p| {
        let q = (p - v2(0.0, LOG.z + 0.2)) / v2(0.95, 0.95);
        y - 0.06 + 0.22 * (1.0 - q.length_squared()).max(0.0)
    }, 2770);
    b.solid("sawdust", Support::Rests, |g| {
        g.mat(Mat::Wood, [0.9; 3]);
        let mut m = m;
        m.verts.iter_mut().for_each(|v| { v.mat = Mat::Ash as u32 | v.mat & 0x100; v.color = [255, 226, 160, 255] });
        g.add(&m);
    });
}

/// A lock with one gate, which was on its way down, and a punt.
fn lock(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let (z0, z1) = (LOCK[0], LOCK[1]);
    let low = LOFT - 1.9;
    let top = HIGH + 0.12;
    let gate = Hole { x: 0.0, w: 2.0, sill: LOFT, spring: LOFT + 2.55, rise: 0.0 };
    b.solid("the lock", Support::Shell, |g| {
        g.mat(Mat::Ashlar, [0.66, 0.62, 0.55]);
        g.at(v3(0.0, 0.0, z1 + 0.25), |g| g.wall(-11.5, 11.5, low, top, 0.5, &[gate]));
        for s in [-1.0f32, 1.0] {
            g.boxy(v3((s * 2.6).min(s * 3.1), low, z0 - 0.5), v3((s * 2.6).max(s * 3.1), top, z1));
        }
        g.boxy(v3(-2.6, low, z0 - 0.5), v3(2.6, HIGH - 0.02, z0));
        g.mat(Mat::Ashlar, [0.56, 0.53, 0.47]);
        g.bevel(v3(-11.5, top, z1 - 0.08), v3(-1.3, top + 0.14, z1 + 0.58), 0.02);
        g.bevel(v3(1.3, top, z1 - 0.08), v3(11.5, top + 0.14, z1 + 0.58), 0.02);
        g.bevel(v3(-1.3, top, z1 - 0.08), v3(1.3, top + 0.14, z1 - 0.005), 0.01);
    });
    // The gate: it came out of a slot in the wall over the way in.
    let mut g = Geo::default();
    for i in 0..6 {
        g.mat(Mat::Wood, shade(OLD, [0.8, 0.95, 0.72, 0.88, 0.78, 0.9][i]));
        g.bevel(v3(-1.14, 0.44 * i as f32, -0.05), v3(1.14, 0.44 * i as f32 + 0.434, 0.05), 0.010);
    }
    g.mat(Mat::Iron, BLACK);
    for x in [-0.8f32, 0.8] {
        g.bevel(v3(x - 0.05, 0.05, 0.048), v3(x + 0.05, 2.62, 0.064), 0.004);
    }
    let hung = 2.08;
    let d = both(w, area, "lock gate", Iso::new(v3(0.0, LOFT + hung, z1 + 0.60), Quat::IDENTITY), g.mesh, boxes(&[(v3(-1.14, 0.0, -0.06), v3(1.14, 2.64, 0.06))]), Motion::Slide(Vec3::Y * -(hung + 0.03)), Drive::Flag("lock"), 1.9, Noise::Wood);
    b.solid("gate posts", Support::Fixed, |g| {
        g.mat(Mat::Wood, shade(OLD, 0.7));
        for s in [-1.0f32, 1.0] {
            g.bevel(v3(s * 1.25 - 0.10, LOFT - 0.4, z1 + 0.49), v3(s * 1.25 + 0.10, LOFT + 5.0, z1 + 0.73), 0.014);
        }
        g.bevel(v3(-1.5, LOFT + 4.95, z1 + 0.46), v3(1.5, LOFT + 5.15, z1 + 0.76), 0.02);
    });
    // The water in it.
    let mut g = Geo::default();
    g.mat(Mat::Glow, [1.0; 3]);
    g.quad(v3(-2.62, 0.0, z1 + 0.02), v3(2.62, 0.0, z1 + 0.02), v3(2.62, 0.0, z0 - 0.02), v3(-2.62, 0.0, z0 - 0.02));
    g.mesh.verts.iter_mut().for_each(|v| v.mat |= STILL);
    let hull = boxes(&[(v3(-2.58, -0.6, z0 + 0.02), v3(2.58, 0.0, z1 - 0.02))]);
    let m = Motion::Climb { by: Vec3::Y * RISE, soft: 0.2 };
    let sheet = both(w, area, "lock water", Iso::new(v3(0.0, LOFT - 0.26, 0.0), Quat::IDENTITY), g.mesh, hull, m, Drive::Flag("lock"), 0.42, Noise::Wood);
    w.bright.push(w.parts[sheet].mesh);
    // The punt.
    let mut g = Geo::default();
    let (hw, hl) = (0.92f32, 2.9f32);
    decking(&mut g, v3(-hw, -0.06, -hl), v3(hw, 0.0, hl), 0.26, OLD, 2780);
    for s in [-1.0f32, 1.0] {
        g.mat(Mat::Wood, shade(OLD, 0.75));
        g.bevel(v3(s * hw - 0.035, -0.44, -hl), v3(s * hw + 0.035, 0.13, hl), 0.01);
        g.bevel(v3(-hw, -0.44, s * hl - 0.03), v3(hw, 0.02, s * hl + 0.03), 0.01);
    }
    let hull = boxes(&[(v3(-hw - 0.03, -0.44, -hl), v3(hw + 0.03, 0.0, hl))]);
    let p = both(w, area, "punt", Iso::new(PUNT, Quat::IDENTITY), g.mesh, hull, m, Drive::Flag("lock"), 0.42, Noise::None);
    w.stopped.push(Stopped {
        parts: vec![d],
        flag: "lock",
        words: ["Let it drop", "Send it back up"],
        lets: vec![("river", true, "It would shut with nothing behind it. The river is not coming down, so there is nothing to keep in.")],
        under: vec![(v3(-1.5, LOFT - 1.0, z1 - 0.2), v3(1.5, LOFT + 2.2, z1 + 1.2))],
        mind: "You are standing where the gate comes down.",
        ..Default::default()
    });
    let _ = p;
}

/// The flume: a trough on trestles all the way down the valley, full of
/// water that is going somewhere.
fn chute(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let way = flume();
    let long = way.long();
    let trough = |g: &mut Geo, s0: f32, s1: f32, seed: u64| {
        let n = ((s1 - s0) / 0.8).ceil() as usize;
        let mut r = Rng::new(seed);
        let at = |i: usize| { let s = mix(s0, s1, i as f32 / n as f32); (way.point(s), way.turn(s)) };
        // Boards along the bottom and up either side, a length at a time.
        let sec: [(Vec2, Vec2); 5] = [(v2(-0.62, -0.50), v2(-0.21, -0.50)), (v2(-0.20, -0.50), v2(0.20, -0.50)), (v2(0.21, -0.50), v2(0.62, -0.50)), (v2(-0.92, 0.16), v2(-0.64, -0.48)), (v2(0.64, -0.48), v2(0.92, 0.16))];
        for (a, c) in sec {
            let d = (c - a).normalize();
            let out = v2(d.y, -d.x) * 0.045;
            for i in 0..n {
                let (p, q) = (at(i), at(i + 1));
                g.mat(Mat::Wood, shade(OLD, r.range(0.78, 1.05)));
                let v = |t: (Vec3, Quat), e: Vec2| t.0 + t.1 * v3(e.x, e.y, 0.0);
                let o = [v(p, a), v(p, c), v(q, c), v(q, a)];
                g.quad(o[0], o[1], o[2], o[3]);
                let u = [v(p, a + out), v(p, c + out), v(q, c + out), v(q, a + out)];
                g.quad(u[1], u[0], u[3], u[2]);
                g.quad(o[3], u[3], u[0], o[0]);
                g.quad(o[1], u[1], u[2], o[2]);
            }
        }
        for i in 0..=n / 3 {
            let t = at((i * 3).min(n));
            g.place(t.0, t.1, |g| {
                g.mat(Mat::Wood, shade(OLD, 0.65));
                g.bevel(v3(-1.0, -0.66, -0.06), v3(1.0, -0.545, 0.06), 0.008);
                for s in [-1.0f32, 1.0] {
                    g.bar(v3(s * 0.70, -0.60, 0.0), v3(s * 0.955, 0.19, 0.0), 0.04, 0.035, 5);
                }
            });
        }
    };
    let leg = |g: &mut Geo, s: f32| {
        let (p, q) = (way.point(s), way.turn(s));
        if p.y - 0.52 - lie(p.x, p.z) < 0.25 {
            return;
        }
        let side = q * Vec3::X;
        for k in [-1.0f32, 1.0] {
            let f = p + side * k * (0.85 + 0.16 * (p.y - lie(p.x, p.z)).max(0.0));
            pole(g, v3(f.x, lie(f.x, f.z) - 0.4, f.z), p + side * k * 0.72 - Vec3::Y * 0.52, 0.095, 0.080);
        }
        let h = p.y - 0.6 - lie(p.x, p.z);
        if h > 2.2 {
            let (y, e) = (p.y - 0.6 - h * 0.5, 0.80 + 0.08 * h);
            pole(g, (p + side * e).with_y(y), (p - side * e).with_y(y + 0.15), 0.05, 0.05);
        }
    };
    b.solid("flume", Support::Rests, |g| {
        trough(g, 0.0, GAP[0], 2790);
        trough(g, GAP[1], long, 2791);
        let mut s = 1.6;
        while s < long - 1.0 {
            if s > 5.0 && (s < GAP[0] + 0.5 || s > GAP[1] - 0.5) {
                leg(g, s);
            }
            s += 5.2;
        }
        leg(g, GAP[0] - 0.3);
        leg(g, GAP[1] + 0.3);
    });
    // The water in it, as far as it goes: when the river runs, and the trough is whole.
    for (i, (s0, s1, by)) in [(0.0, GAP[0], Drive::Flag("river")), (GAP[0], long, Drive::Flag("full"))].into_iter().enumerate() {
        let mut g = Geo::default();
        g.mat(Mat::Glow, [1.0; 3]);
        let n = ((s1 - s0) / 1.0).ceil() as usize;
        for k in 0..n {
            let [a, c] = [k, k + 1].map(|k| { let s = mix(s0, s1, k as f32 / n as f32); (way.point(s), way.turn(s)) });
            let v = |t: (Vec3, Quat), x: f32| t.0 + t.1 * v3(x, -0.24, 0.0);
            g.quad(v(a, -0.74), v(a, 0.74), v(c, 0.74), v(c, -0.74));
        }
        g.mesh.verts.iter_mut().for_each(|v| v.mat |= STILL);
        seen(w, area, ["water in the flume", "and the rest of it"][i], Iso::ID, g.mesh, Motion::Here, by, 1.0, Noise::None);
    }
    w.rules.push(Rule { flag: "full", when: vec![When::Flag("river"), When::Flag("span")], text: "", keeps: false });
    // The stretch that fell.
    let mut g = Geo::default();
    trough(&mut g, GAP[0] + 0.14, GAP[1] - 0.14, 2792);
    let (p, q) = (way.point((GAP[0] + GAP[1]) * 0.5), way.turn((GAP[0] + GAP[1]) * 0.5));
    let home = Iso::new(p, q);
    let mut m = g.mesh;
    let back = home.inv();
    for v in &mut m.verts {
        v.pos = back.point(v.p()).into();
        v.normal = pack_n(back.dir(v.n()), 0.0);
    }
    let down = lie(p.x, p.z) + 0.9 - p.y;
    let l = (GAP[1] - GAP[0]) * 0.5;
    let hull = boxes(&[(v3(-1.0, -0.7, -l), v3(1.0, 0.2, l))]);
    let low = Iso::new(p + Vec3::Y * (down - 0.012), q);
    let s = both(w, area, "flume span", low, m, hull, Motion::Climb { by: Vec3::Y * -down, soft: 0.25 }, Drive::Flag("span"), 1.0, Noise::Wood);
    w.stopped.push(Stopped { parts: vec![s], flag: "span", words: ["Send it back up", "Let it fall again"], ..Default::default() });
    // The boat: half a log, dug out.
    let mut g = Geo::default();
    let (half, rr) = (1.45f32, 0.50f32);
    let n = 18;
    for i in 0..n {
        let t = |i: usize| mix(-half, half, i as f32 / n as f32);
        let fat = |z: f32| 1.0 - 0.55 * (z.abs() / half).powi(6);
        let ring = |z: f32, a: f32, r: f32| v3(a.cos() * r * fat(z), a.sin() * r * 0.78 * fat(z) + 0.16, z);
        for k in 0..12 {
            let a = |k: usize| PI + PI * k as f32 / 12.0;
            g.mat(Mat::Beech, [0.80, 0.78, 0.70]);
            g.quad(ring(t(i), a(k + 1), rr), ring(t(i), a(k), rr), ring(t(i + 1), a(k), rr), ring(t(i + 1), a(k + 1), rr));
        }
        for s in [-1.0f32, 1.0] {
            g.mat(Mat::Wood, [0.90, 0.70, 0.46]);
            let (p, q) = (ring(t(i), if s > 0.0 { 0.0 } else { PI }, rr), ring(t(i + 1), if s > 0.0 { 0.0 } else { PI }, rr));
            let inn = Vec3::X * -s * 0.07;
            if s > 0.0 { g.quad(p, p + inn, q + inn, q) } else { g.quad(p + inn, p, q, q + inn) }
            g.mat(Mat::Wood, [0.72, 0.54, 0.34]);
            let low = Vec3::Y * -0.16;
            if s > 0.0 { g.quad(p + inn, p + inn + low, q + inn + low, q + inn) } else { g.quad(p + inn + low, p + inn, q + inn, q + inn + low) }
        }
    }
    g.mat(Mat::Wood, [0.80, 0.62, 0.40]);
    g.boxy(v3(-0.42, -0.06, -half + 0.05), v3(0.42, 0.0, half - 0.05));
    for s in [-1.0f32, 1.0] {
        g.boxy(v3(-0.33, -0.1, s * (half - 0.05) - 0.03), v3(0.33, 0.22, s * (half - 0.05) + 0.03));
    }
    let hull = boxes(&[(v3(-0.50, -0.30, -half), v3(0.50, 0.0, half))]);
    let k = both(w, area, "log boat", Iso::ID, g.mesh, hull, Motion::Along { way, soft: 0.16 }, Drive::Flag("boat"), 0.062, Noise::Wood);
    w.stopped.push(Stopped {
        parts: vec![k],
        flag: "boat",
        words: ["Let it go", "Send it back"],
        needs: vec![
            ("river", true, "It rocks, and settles. There is no water under it. Something would have to be done about the river."),
            ("span", true, "It wants to. So would you, if you could not see that there is a piece missing out of the middle."),
        ],
        under: vec![],
        mind: "",
        ..Default::default()
    });
    // Somewhere to get on, and somewhere to get off.
    b.solid("stages", Support::Rests, |g| {
        for (z0, z1, y, side) in [(-32.6f32, -28.9f32, HIGH + 0.40, 1.0f32), (FOOT - 1.7, FOOT + 1.7, 1.75, 1.0)] {
            let (a, c) = (0.98 * side, 2.5 * side);
            g.at(Vec3::ZERO, |g| decking(g, v3(a.min(c), y - 0.07, z0), v3(a.max(c), y, z1), 0.25, OLD, 2795));
            g.mat(Mat::Wood, shade(OLD, 0.7));
            for z in [z0 + 0.15, z1 - 0.15] {
                g.bevel(v3(a.min(c), y - 0.19, z - 0.06), v3(a.max(c), y - 0.07, z + 0.06), 0.01);
                for x in [a + 0.1 * side, c - 0.1 * side] {
                    pole(g, v3(x, lie(x, z) - 0.4, z), v3(x, y - 0.1, z), 0.08, 0.075);
                }
            }
        }
    });
    w.stopped.last_mut().unwrap().mind = "You are in its way.";
}

fn about(b: &mut AreaBuilder) {
    notice(b, "mill-river", "Read the notice", "mill-river", Iso::yaw(on(2.5, 23.4), 0.15));
    notice(b, "mill-saw", "Read the notice", "mill-saw", Iso::yaw(on(-2.7, -8.4), -0.2));
    notice(b, "mill-lock", "Read the notice", "mill-lock", Iso::yaw(on(2.2, -14.55), 0.0));
    notice(b, "mill-flume", "Read the notice", "mill-flume", Iso::yaw(on(3.4, -28.4), 0.35));
    // The miller's table, and his book.
    let t = v3(0.35, FLOOR, 4.4);
    b.solid("miller's table", Support::Rests, |g| {
        g.mat(Mat::Wood, shade(DEAL, 0.8));
        g.bevel(v3(t.x - 0.65, FLOOR + 0.72, t.z - 0.40), v3(t.x + 0.65, FLOOR + 0.77, t.z + 0.40), 0.01);
        for (x, z) in [(-0.55f32, -0.3f32), (0.55, -0.3), (0.55, 0.3), (-0.55, 0.3)] {
            g.bevel(v3(t.x + x - 0.035, FLOOR - 0.01, t.z + z - 0.035), v3(t.x + x + 0.035, FLOOR + 0.725, t.z + z + 0.035), 0.006);
        }
    });
    b.solid("day book", Support::Rests, |g| g.place(t + v3(0.1, 0.772, 0.02), Quat::from_rotation_y(0.2), |g| g.with(Affine3A::from_scale(Vec3::splat(0.78)), |g| open_book(g, 0.50, [0.22, 0.17, 0.30], 14))));
    b.interact(Interact::new("mill-book", "Read the miller's book", Verb::Read("mill-book"), t + v3(0.1, 0.82, 0.02), 0.28, 2.4));
    // Sacks, and boxes, and what they fished out of the river.
    b.solid("sacks", Support::Rests, |g| {
        let mut r = Rng::new(2800);
        for (x, y, z) in [(5.0f32, FLOOR, 4.9f32), (4.3, FLOOR, 5.1), (5.1, FLOOR, 4.2), (4.75, FLOOR + 0.42, 4.75), (0.2, LOFT, 4.7), (0.9, LOFT, 5.0), (0.5, LOFT + 0.42, 4.85)] {
            g.mat(Mat::Cloth, shade([0.62, 0.53, 0.38], r.range(0.85, 1.1)));
            g.place(v3(x, y, z), Quat::from_rotation_y(r.f() * TAU), |g| g.with(Affine3A::from_scale(v3(1.0, 1.0, 0.8)), |g| g.lathe(&[v2(0.0, 0.0), v2(0.24, 0.005), v2(0.31, 0.10), v2(0.32, 0.24), v2(0.25, 0.38), v2(0.09, 0.45), v2(0.06, 0.48), v2(0.11, 0.55), v2(0.0, 0.53)], 14)));
        }
        let m = crate_box(0.7);
        g.place(v3(-0.25, LOFT + 0.35, 3.0), Quat::from_rotation_y(0.2), |g| g.add(&m));
    });
    // Half a stone, out of a fruit, from a long way upstream.
    let p = on(-2.5, 22.6);
    b.solid("fruit stone", Support::Rests, |g| {
        for (i, (x, turn)) in [(-0.42f32, 0.5f32), (0.40, -0.7)].into_iter().enumerate() {
            g.place(p + v3(x, 0.262, 0.1 * i as f32), Quat::from_rotation_y(turn), |g| g.with(Affine3A::from_scale(v3(0.37, 0.25, 0.52)), |g| {
                let (n, m) = (22, 9);
                let at = |i: usize, j: usize, k: f32| {
                    let (a, b) = (TAU * i as f32 / n as f32, FRAC_PI_2 * j as f32 / m as f32);
                    // Wrinkled like a walnut, and pointed at one end.
                    let w = 1.0 + 0.07 * noise2(v2(a * 3.0, b * 5.0), 320) * k;
                    let e = 1.0 + 0.22 * a.sin().max(0.0).powi(6);
                    v3(a.cos() * b.sin(), -b.cos(), a.sin() * b.sin() * e) * (0.86 + 0.14 * k) * w
                };
                for i in 0..n {
                    for j in 0..m {
                        g.mat(Mat::Wood, [0.52, 0.27, 0.16]);
                        g.quad(at(i, j + 1, 1.0), at(i + 1, j + 1, 1.0), at(i + 1, j, 1.0), at(i, j, 1.0));
                        g.mat(Mat::Wood, [0.86, 0.62, 0.42]);
                        g.quad(at(i, j, 0.0), at(i + 1, j, 0.0), at(i + 1, j + 1, 0.0), at(i, j + 1, 0.0));
                    }
                    g.mat(Mat::Wood, [0.70, 0.44, 0.28]);
                    g.quad(at(i, m, 0.0), at(i + 1, m, 0.0), at(i + 1, m, 1.0), at(i, m, 1.0));
                }
            }));
        }
    });
    b.interact(Interact::new("fruit-stone", "Look at the two halves", Verb::Listen(&[
        "A peach stone, as long as your arm, in two halves. It is quite dry inside, and lined, and it has been slept in.",
        "It was opened from the inside. Whoever it was folded the blanket.",
    ]), p + Vec3::Y * 0.3, 0.55, 2.6));
}

fn air(w: &mut World, area: usize) {
    let inside = |p: Vec3| p.x > MILL[0].x - 0.5 && p.x < MILL[1].x + 0.5 && p.z > MILL[0].y - 0.5 && p.z < MILL[1].y + 0.5 && p.y < LOFT + 5.5;
    let clear = |p: Vec3| !inside(p);
    for (i, (id, lo, hi, n)) in [
        ("mill-air-0", v3(-5.0, 0.0, 20.0), v3(5.0, 10.0, 34.0), 480usize),
        ("mill-air-1", v3(-12.0, 0.6, 7.0), v3(12.0, 12.0, 20.0), 620),
        ("mill-air-2", v3(-8.0, 5.0, -14.0), v3(8.0, 15.0, -2.0), 520),
        ("mill-air-3", v3(-8.0, 8.0, -34.0), v3(8.0, 19.0, -15.0), 620),
        ("mill-air-4", v3(-16.0, 2.0, -80.0), v3(8.0, 16.0, -38.0), 900),
        ("mill-air-5", v3(-8.0, 2.0, -124.0), v3(18.0, 14.0, -80.0), 900),
        ("mill-air-6", v3(-7.0, 1.0, -162.0), v3(7.0, 11.0, -124.0), 700),
    ].into_iter().enumerate() {
        let m = wood::aloft(lie, lo, hi, n, 2820 + i as u64, &clear);
        seen(w, area, id, Iso::ID, m, Motion::Slide(v3(-3.0, lo.y - hi.y - 2.0, -3.0)), Drive::Flag("evening"), 0.18, Noise::None);
    }
}
