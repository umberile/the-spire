//! The Slip: a quarry where they were blasting stone for his terrace when the
//! afternoon stopped. The shot is still going off, and half the hill is in the
//! air. -z is the way on.

use super::kit::*;
use super::wood::{self, Lay, Ravine, Stood, Wood};
use crate::geo::*;
use crate::level::*;
use crate::places::figures::boulder;
use crate::places::gothic::shade;
use crate::places::props::crate_box;
use crate::rng::{fbm2, mix, noise2, smooth, Rng};
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

pub const IN: f32 = 36.0;
pub const OUT: f32 = -66.0;
/// The bar of rock across the yard, and the way being blown through it.
pub const BAR: f32 = 20.0;
const HALF: f32 = 1.75;
/// The first ledge, how high it is, and where the face of it is.
pub const LEDGE: f32 = 5.2;
pub const FACE: f32 = 5.0;
/// The fin that stands on the ledge, and how high that is.
pub const FIN: f32 = -9.6;
const FIN_TOP: f32 = LEDGE + 5.9;
/// The doorway beyond it.
pub const DOOR: f32 = -23.0;
/// How high the far side of the leap is.
pub const FAR: f32 = 0.6;

fn split(x: f32) -> f32 {
    -45.0 + 0.5 * (x * 0.14 + 1.0).sin() - 0.004 * x * x
}
pub const SPLIT: Ravine = Ravine { mid: split, edge: 5.3, bed: -15.0, seed: 270 };

fn level(z: f32) -> f32 {
    let up = LEDGE * smooth(FACE - 0.5, FACE - 1.0, z);
    // Down to the edge of the leap, and across.
    let down = mix(up, 1.5, smooth(-31.0, -39.0, z));
    mix(down, FAR, smooth(-44.0, -46.0, z))
}
pub fn outside(p: Vec2) -> f32 {
    let wide = mix(mix(6.8, 5.6, smooth(8.0, 2.0, p.y)), mix(4.4, 6.4, smooth(-48.0, -54.0, p.y)), smooth(-27.0, -32.0, p.y));
    (p.x.abs() - wide).max(p.y - IN - 1.0).max(OUT - 1.5 - p.y)
}
pub fn lie(x: f32, z: f32) -> f32 {
    let p = v2(x, z);
    let d = outside(p);
    // Quarried, so that the sides of it are steep, and higher than elsewhere.
    let bank = 6.6 * smooth(0.0, 2.4, d + 0.35 * noise2(p * 0.7, 244)) + 2.2 * smooth(3.0, 5.5, d) + (d - 2.0).clamp(0.0, 40.0) * 0.10 + 1.6 * fbm2(p * 0.06, 241, 3) * smooth(1.8, 8.0, d) + 20.0 * smooth(36.0, 90.0, d);
    let h = level(z) + bank + 0.05 * noise2(p * 0.55, 242) * smooth(0.9, 1.6, (z - FACE).abs());
    let t = (z - split(x)).abs();
    let rough = noise2(p * v2(0.5, 0.35), 243);
    mix(h, SPLIT.bed - 0.9, smooth(SPLIT.edge + 1.02, SPLIT.edge - 0.45, t + 0.10 * rough) * smooth(84.0, 72.0, x.abs()))
}
pub const LAY: Lay = Lay {
    lie,
    outside,
    bare: |p| (p.y - split(p.x)).abs() < SPLIT.edge + 0.9 || outside(p) < 3.4,
    rock: |p, n| n.y < 0.80 && ((p.y - split(p.x)).abs() < SPLIT.edge || outside(p) < 7.0),
};
pub fn on(x: f32, z: f32) -> Vec3 {
    LAY.on(x, z)
}

/// The stones that lead up out of the shot: the middle of the top of each.
pub fn stair(i: usize) -> Vec3 {
    let t = i as f32 / (STAIR - 1) as f32;
    let y = mix(0.34, LEDGE + 0.05, t);
    v3(mix(-1.9, 0.9, t) + 0.35 * (i as f32 * 1.9).sin(), y, mix(16.6, FACE + 0.75, t))
}
pub const STAIR: usize = 14;

/// The two rocks that go over the fin: where the top of each is, down and up.
pub const LIFT: [(Vec3, Vec3); 2] = [
    (Vec3::new(-1.4, LEDGE + 0.36, -6.4), Vec3::new(-1.4, LEDGE + 6.15, -7.1)),
    (Vec3::new(0.9, LEDGE + 0.36, -13.4), Vec3::new(0.35, LEDGE + 6.05, -9.9)),
];
/// The three that came down in the doorway, one on another; and where from.
pub const PILE: [(Vec3, Vec3); 3] = [
    (Vec3::new(0.15, LEDGE + 1.05, DOOR + 1.0), Vec3::new(-3.0, LEDGE + 11.5, DOOR - 2.0)),
    (Vec3::new(-0.25, LEDGE + 2.0, DOOR + 0.75), Vec3::new(1.8, LEDGE + 12.6, DOOR - 0.5)),
    (Vec3::new(0.2, LEDGE + 2.95, DOOR + 1.05), Vec3::new(-0.6, LEDGE + 10.0, DOOR + 3.4)),
];

/// The line the last one takes.
pub fn leap() -> &'static Way {
    static WAY: std::sync::OnceLock<&'static Way> = std::sync::OnceLock::new();
    WAY.get_or_init(|| Way::through(&[
        v3(0.0, LEDGE + 0.32, -28.9), v3(0.0, LEDGE + 0.31, -30.6), v3(0.0, 4.2, -33.9), v3(0.1, 2.05, -37.9), v3(0.1, 2.25, -41.2), v3(0.1, 2.0, -45.0), v3(0.05, 1.25, -49.4), v3(0.0, FAR + 0.30, -52.6), v3(0.0, FAR + 0.27, -57.2),
    ]))
}

/// Dust, and a cooler light: there is less wood over it.
fn dust(h: f32) -> Env {
    let e = hour(h);
    Env { mist_density: 0.0042, mist_height: 22.0, mist: e.mist * v3(1.05, 1.02, 0.98), shafts: 0.0075, ..e }
}

pub fn build(w: &mut World, woods: &Wood) -> usize {
    let area = w.areas.len();
    w.areas.push(Area { name: "the-slip", ..Default::default() });
    let mut b = AreaBuilder::new("the-slip", "The Slip");
    under_it(w, &mut b, area, "slip", dust);
    b.a.spawn = Iso::yaw(on(0.0, 32.0) + Vec3::Y * 0.02, 0.0);
    b.a.floor = -30.0;
    b.a.deep = -4.0;
    b.a.turned = "The loose stone carries you back to where you started.";
    for (lo, hi) in [(v3(-130.0, -30.0, -160.0), v3(-12.0, 90.0, 130.0)), (v3(12.0, -30.0, -160.0), v3(130.0, 90.0, 130.0)), (v3(-12.0, -30.0, -160.0), v3(12.0, 90.0, -71.0)), (v3(-12.0, -30.0, 41.0), v3(12.0, 90.0, 130.0))] {
        b.a.beyond.push((lo, hi));
    }

    let all = LAY.stand(vec![
        Stood { at: v2(5.2, 27.4), sort: 1, turn: 2.0, size: 0.95, tone: 0.9 },
    ], (120, 46), v2(0.0, -14.0), 92.0, 5170, &|p| (p.y - split(p.x)).abs() < 8.0 || outside(p) < 7.5);
    b.solid("ground", Support::Shell, |g| LAY.land(g, &[(-70.0, -34.0, 1.5), (-34.0, -11.0, 1.0), (-11.0, 11.0, 0.55), (11.0, 34.0, 1.0), (34.0, 70.0, 1.5)], &[(-72.0, -52.0, 0.8), (-52.0, -38.0, 0.40), (-38.0, 3.7, 0.7), (3.7, 4.9, 0.25), (4.9, 42.0, 0.7)], v2(-120.0, -150.0), v2(120.0, 120.0)));
    b.solid("the split", Support::Shell, |g| wood::banks(g, &SPLIT, lie));
    b.ghost("stream", Support::Rests, |g| wood::brook(g, &SPLIT));
    b.ghost("roots", Support::Fixed, |g| LAY.roots(g, &all));
    b.rough("trunks", Support::Rests, |g| LAY.trunks(g, &all, &|_| 3.6));
    // The bar, either side of the way through it.
    b.solid("the bar", Support::Shell, |g| {
        mass(g, &[v2(-10.5, BAR + 1.5), v2(-HALF - 0.3, BAR + 1.3), v2(-HALF, BAR - 1.4), v2(-10.5, BAR - 1.5)].map(|p| p), -0.6, 6.7, 0.55, 251);
        mass(g, &[v2(HALF + 0.2, BAR + 1.4), v2(10.5, BAR + 1.6), v2(10.5, BAR - 1.5), v2(HALF, BAR - 1.3)], -0.6, 7.3, 0.55, 252);
    });
    b.solid("the face", Support::Shell, |g| mass(g, &[v2(-9.6, FACE), v2(9.6, FACE), v2(9.6, FACE - 1.5), v2(-9.6, FACE - 1.5)], -0.6, LEDGE + 0.02, 0.35, 253));
    b.solid("the fin", Support::Shell, |g| mass(g, &[v2(-9.6, FIN + 0.8), v2(9.6, FIN + 0.8), v2(9.6, FIN - 0.8), v2(-9.6, FIN - 0.8)], LEDGE - 0.6, FIN_TOP, 0.40, 254));
    b.solid("the last wall", Support::Shell, |g| {
        let (z0, z1, top) = (DOOR + 0.9, DOOR - 0.9, LEDGE + 7.4);
        mass(g, &[v2(-9.6, z0), v2(-1.3, z0), v2(-1.3, z1), v2(-9.6, z1)], LEDGE - 0.6, top, 0.40, 255);
        mass(g, &[v2(1.3, z0), v2(9.6, z0), v2(9.6, z1), v2(1.3, z1)], LEDGE - 0.6, top, 0.40, 256);
        // And what was left across the top of it.
        mass(g, &[v2(-2.1, z0 + 0.12), v2(2.1, z0 + 0.12), v2(2.1, z1 - 0.12), v2(-2.1, z1 - 0.12)], LEDGE + 2.75, top + 0.15, 0.25, 257);
        g.mat(Mat::Cliff, [0.55, 0.52, 0.48]);
        g.boxy(v3(-2.0, LEDGE + 2.72, z1), v3(2.0, LEDGE + 2.80, z0));
    });

    way(&mut b, "back", Iso::yaw(v3(0.0, 0.0, IN), PI), true, 8.0, 7.5, 1803);
    way(&mut b, "on", Iso::yaw(v3(0.0, FAR, OUT), 0.0), false, 7.5, 8.0, 1804);

    shot(w, &mut b, area);
    over(w, area);
    pile(w, area);
    last(w, area);
    about(&mut b);
    scree(&mut b);

    b.a.triggers.push(Trigger { id: "slip-in", center: v3(0.0, 1.0, 31.5), half: v3(5.0, 2.0, 1.2), text: "A bang, which has not got as far as being one.", checkpoint: true });
    b.a.triggers.push(Trigger { id: "slip-1", center: v3(0.0, LEDGE + 1.0, 1.0), half: v3(5.6, 2.0, 2.0), text: "", checkpoint: true });
    b.a.triggers.push(Trigger { id: "slip-2", center: v3(0.0, LEDGE + 1.0, -16.5), half: v3(5.6, 2.0, 2.0), text: "", checkpoint: true });
    b.a.triggers.push(Trigger { id: "slip-3", center: v3(0.0, LEDGE + 1.0, -26.0), half: v3(5.6, 2.0, 1.2), text: "", checkpoint: true });
    b.a.triggers.push(Trigger { id: "slip-4", center: v3(0.0, FAR + 1.0, -60.5), half: v3(5.6, 2.0, 1.6), text: "", checkpoint: true });
    for (name, path) in [
        ("quarry yard", vec![v2(-3.0, 30.0), v2(0.0, 24.5)]),
        ("inner yard", vec![v2(3.6, 15.0), v2(3.8, 8.0)]),
        ("ledge", vec![v2(2.5, 1.0), v2(2.8, -6.0)]),
        ("beyond the fin", vec![v2(-3.0, -12.5), v2(-2.0, -20.0)]),
        ("far side", vec![v2(2.4, -55.0), v2(0.6, -62.0)]),
    ] {
        b.opening(name, &path.into_iter().map(|p| on(p.x, p.y)).collect::<Vec<_>>());
    }
    woods.plant(&LAY, w, area, &all);
    for g in &w.areas[area].groves {
        b.a.groves.push(g.clone());
    }
    w.areas[area] = b.finish();
    w.areas[area].name = "the-slip";
    LAY.loose(w, area, (v2(-7.0, -70.0), v2(7.0, 37.0)), 7000, &|p| (p.y - split(p.x)).abs() < 6.2 || [BAR, FACE - 0.5, FIN, DOOR].iter().any(|b| (p.y - b).abs() < 1.8));
    LAY.bracken(w, area, (v2(-26.0, -76.0), v2(26.0, 50.0)), 3600, &|_| true);
    air(w, area);
    area
}

/// A stone that goes from one place to another, turning as it does.
fn stone(w: &mut World, area: usize, id: &'static str, from: Vec3, to: Vec3, [mesh, hull]: [Mesh; 2], flag: &'static str, speed: f32) -> usize {
    both(w, area, id, Iso::new(from, Quat::IDENTITY), mesh, hull, Motion::Climb { by: to - from, soft: 0.22 }, Drive::Flag(flag), speed, Noise::Stone)
}

/// The shot: what is going up in the air on this side, what has gone up on
/// the other, and the fire in the middle of it.
fn shot(w: &mut World, b: &mut AreaBuilder, area: usize) {
    let mid = v3(0.0, 1.7, BAR);
    let mut r = Rng::new(2100);
    let mut parts = vec![];
    // The steps.
    const IDS: [&str; STAIR] = ["shot-0", "shot-1", "shot-2", "shot-3", "shot-4", "shot-5", "shot-6", "shot-7", "shot-8", "shot-9", "shot-10", "shot-11", "shot-12", "shot-13"];
    for (i, id) in IDS.into_iter().enumerate() {
        let p = stair(i);
        let big = r.range(1.35, 1.65);
        let h = r.range(0.34, 0.55).min(p.y + 0.14);
        // Where it lies when it has come down: out of the way, along the sides.
        let s = if i % 2 == 0 { -1.0 } else { 1.0 };
        let (x, z) = (s * (4.0 + 1.3 * r.f()), (p.z - 0.5 - r.f()).clamp(6.6, 16.5));
        let to = v3(x, lie(x, z) + h * 0.55 + 0.02 * i as f32, z);
        parts.push(stone(w, area, id, p, to, flagstone(big, big * r.range(0.80, 0.95), h, 2110 + i as u64), "shot", 1.35 + 0.1 * (i % 3) as f32));
    }
    // And everything else, too small or too high to be any use.
    for (k, id) in ["shot-grit-0", "shot-grit-1", "shot-grit-2"].into_iter().enumerate() {
        let mut g = Geo::default();
        for i in 0..[44, 60, 46][k] {
            let d = (wood::about(&mut r) * v3(1.0, 0.7, 1.0) + v3(0.0, 0.55, [0.9, -0.5, 0.2][k])).normalize();
            let far = 1.2 + 7.5 * r.f().powf(0.7);
            let p = mid + d * far;
            if p.y < 0.3 || (p.x - mix(-1.9, 0.9, ((16.6 - p.z) / 11.0).clamp(0.0, 1.0))).abs() < 1.5 && p.z < 18.0 && p.y > 0.2 && p.y < 9.0 {
                continue;
            }
            let m = boulder(2150 + (i % 5) as u64);
            let s = r.range(0.14, 0.62) * (1.0 - far * 0.045);
            g.place(p, Quat::from_axis_angle(wood::about(&mut r), r.f() * 3.0), |g| g.with(Affine3A::from_scale(Vec3::splat(s)), |g| g.add(&m)));
        }
        seen(w, area, id, Iso::ID, own(g.mesh), Motion::Slide(v3([-2.0, 1.5, 0.5][k], -11.5, [5.0, -4.0, 1.0][k])), Drive::Flag("shot"), 1.5, Noise::None);
    }
    // The fire, and the smoke round it.
    let mut g = Geo::default();
    for i in 0..46 {
        let d = (wood::about(&mut r) + Vec3::Y * 0.25).normalize();
        let l = r.range(0.7, 2.1);
        let hot = r.f();
        g.mat(Mat::Glow, [1.05 + 0.75 * hot, 0.26 + 0.52 * hot, 0.03 + 0.14 * hot * hot]);
        let side = d.any_orthonormal_vector() * r.range(0.10, 0.26);
        let p = |t: f32| mid + d * l * t + v3(0.05 * (t * 9.0 + i as f32).sin(), 0.10 * t, 0.0);
        let line: Vec<Vec3> = (0..=6).map(|k| p(0.15 + 0.85 * k as f32 / 6.0)).collect();
        g.loft(7, side.normalize(), false, true, 5, |k| line[k], |k, j| Vec2::from_angle(TAU * j as f32 / 5.0) * side.length() * (1.0 - (k as f32 / 6.0).powi(2)).max(0.02));
    }
    let fire = seen(w, area, "shot fire", Iso::ID, g.mesh, Motion::Here, Drive::While("", "shot"), 1.0, Noise::None);
    let mut g = Geo::default();
    for i in 0..15 {
        let a = TAU * i as f32 / 15.0 * 2.0 + r.f();
        let p = mid + v3(a.cos() * r.range(0.6, 1.25), r.range(-1.0, 3.0), r.s() * 1.3);
        billow(&mut g, p, r.range(0.42, 0.80), if i % 3 == 0 { [0.62, 0.40, 0.25] } else { [0.34, 0.29, 0.26] }, 2170 + i as u64 % 5);
    }
    for i in 0..7 {
        billow(&mut g, mid + v3(r.s() * 1.6, 3.6 + 0.9 * i as f32, r.s() * 1.4), 0.9 + 0.16 * i as f32, [0.46, 0.40, 0.36], 2180 + i as u64 % 3);
    }
    seen(w, area, "shot smoke", Iso::ID, own(g.mesh), Motion::Here, Drive::While("", "shot"), 1.0, Noise::None);
    b.a.beacons.push(Beacon { flag: "shot-fire", pos: mid + Vec3::Y * 0.2, size: 2.6, color: v3(1.7, 0.66, 0.19), reach: 15.0 });
    w.rules.push(Rule { flag: "shot-fire", when: vec![When::Not("shot")], text: "", keeps: false });
    // Nobody walks into it while it is going on.
    let stop = felt(w, area, "shot stop", Iso::new(v3(0.0, 0.0, BAR), Quat::IDENTITY), boxes(&[(v3(-HALF - 0.1, -0.3, -1.1), v3(HALF + 0.1, 6.6, 1.1))]), Motion::Here, Drive::While("", "shot"), 1.0);
    let _ = fire;
    parts.insert(0, stop);
    w.stopped.push(Stopped {
        parts,
        flag: "shot",
        words: ["Let it go off", "Send it back"],
        under: vec![(v3(-HALF - 1.0, -1.0, BAR - 5.0), v3(HALF + 1.0, 4.0, BAR + 5.5))],
        mind: "Not from as near as that.",
        behind: vec![(v3(-HALF - 0.6, -1.0, BAR - 1.7), v3(HALF + 0.6, 4.0, BAR + 1.7))],
        ..Default::default()
    });
    b.solid("rubble", Support::Rests, |g| {
        let mut r = Rng::new(2190);
        for i in 0..34 {
            let s = if i % 2 == 0 { -1.0f32 } else { 1.0 };
            let (x, z) = (s * r.range(1.9, 6.0), BAR + r.s().signum() * r.range(1.7, 4.2));
            let m = boulder(2150 + i % 5);
            let k = r.range(0.35, 0.95);
            g.place(v3(x, lie(x, z) + 0.10 * k, z), Quat::from_rotation_y(r.f() * TAU), |g| g.with(Affine3A::from_scale(Vec3::splat(k)), |g| g.add(&m)));
        }
    });
}

/// One rock that had come down, and one that had not.
fn over(w: &mut World, area: usize) {
    let [(a0, a1), (b0, b1)] = LIFT;
    let a = stone(w, area, "landed rock", a0, a1, flagstone(2.5, 2.3, 0.85, 2201), "rock-up", 0.72);
    w.stopped.push(Stopped { parts: vec![a], flag: "rock-up", words: ["Send it back up", "Let it land"], behind: vec![(a0 - v3(1.4, 1.0, 1.3), a0 + v3(1.4, 2.0, 1.3))], mind: "It is right over your head.", ..Default::default() });
    let c = stone(w, area, "hanging rock", b1, b0, flagstone(2.3, 2.5, 0.80, 2202), "rock-down", 0.72);
    w.stopped.push(Stopped {
        parts: vec![c],
        flag: "rock-down",
        words: ["Let it land", "Send it back up"],
        under: vec![(b0 - v3(1.4, 1.0, 1.4), b0 + v3(1.4, 2.0, 1.4))],
        mind: "It is right over your head.",
        ..Default::default()
    });
}

/// Three in the doorway, which came down one after another.
fn pile(w: &mut World, area: usize) {
    const IDS: [(&str, &str); 3] = [("pile-first", "pile-first-up"), ("pile-second", "pile-second-up"), ("pile-third", "pile-third-up")];
    for (i, (id, flag)) in IDS.into_iter().enumerate() {
        let (at, up) = PILE[i];
        let k = stone(w, area, id, at, up, flagstone([2.9, 2.5, 2.2][i], [1.7, 1.9, 1.7][i], [1.15, 0.94, 0.94][i], 2210 + i as u64), flag, 0.95);
        let mut s = Stopped { parts: vec![k], flag, words: ["Send it back up", "Let it land"], ..Default::default() };
        if i < 2 {
            s.needs.push((IDS[i + 1].1, true, "It grates, and stays. There is another on top of it, and that one came down later."));
        }
        // Going back to where it had got to is coming down.
        s.behind = vec![(v3(-1.9, LEDGE - 1.0, DOOR - 1.2), v3(1.9, LEDGE + 3.0, DOOR + 2.4))];
        s.mind = "You are standing where it lands.";
        w.stopped.push(s);
    }
}

/// One last rock, on the edge of the slope, which had only just set off.
fn last(w: &mut World, area: usize) {
    let way = leap();
    let [mesh, hull] = flagstone(2.3, 3.1, 0.42, 2220);
    let k = both(w, area, "last rock", Iso::ID, mesh, hull, Motion::Along { way, soft: 0.16 }, Drive::Flag("leap"), 0.26, Noise::Stone);
    w.stopped.push(Stopped {
        parts: vec![k],
        flag: "leap",
        words: ["Let it go", "Send it back"],
        under: vec![(v3(-1.6, -3.0, -43.0), v3(1.6, 8.0, -31.5)), (v3(-1.6, FAR - 1.0, -60.0), v3(1.6, FAR + 2.0, -49.0))],
        mind: "You are standing exactly where it wants to go.",
        ..Default::default()
    });
}

/// Loose stone, where it has run out at the foot of things.
fn scree(b: &mut AreaBuilder) {
    b.solid("scree", Support::Rests, |g| {
        let mut r = Rng::new(2230);
        let mut n = 0;
        for i in 0..900 {
            let (x, z) = (r.s() * 8.0, r.range(-64.0, 34.0));
            let d = outside(v2(x, z));
            if !(-1.3..0.5).contains(&d) || (z - split(x)).abs() < 7.0 || [BAR, FIN, DOOR].iter().any(|b| (z - b).abs() < 1.6) || (z - FACE + 0.6).abs() < 1.3 || n > 130 {
                continue;
            }
            n += 1;
            let m = boulder(2150 + i % 5);
            let k = r.range(0.20, 0.85);
            g.place(v3(x, lie(x, z) + 0.06 * k, z), Quat::from_rotation_y(r.f() * TAU), |g| g.with(Affine3A::from_scale(v3(k, k * 0.8, k)), |g| g.add(&m)));
        }
    });
}

fn about(b: &mut AreaBuilder) {
    notice(b, "slip-orders", "Read the notice", "slip-orders", Iso::yaw(on(2.7, 26.4), 0.2));
    notice(b, "slip-rocks", "Read the notice", "slip-rocks", Iso::yaw(on(2.9, -3.0), 0.25));
    notice(b, "slip-pile", "Read the notice", "slip-pile", Iso::yaw(on(-3.2, -17.4), -0.2));
    notice(b, "slip-last", "Read the notice", "slip-last", Iso::yaw(on(2.6, -27.0), 0.3));
    // The powder, a good way from anything, with the lid off.
    let at = Iso::yaw(on(-4.3, 28.0), 0.6);
    b.solid("powder boxes", Support::Rests, |g| {
        for (x, y, z, turn, s) in [(0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.62f32), (0.75, 0.0, 0.10, 0.25, 0.62), (0.36, 0.62, 0.04, -0.15, 0.56)] {
            let m = crate_box(s);
            let p = at.point(v3(x, 0.0, z));
            g.place(v3(p.x, lie(p.x, p.z) + y + s * 0.5 - 0.02, p.z), at.q * Quat::from_rotation_y(turn), |g| g.add(&m));
        }
    });
    let p = at.point(v3(0.36, 0.0, 0.04));
    let top = lie(p.x, p.z) + 1.122;
    b.solid("shot book", Support::Rests, |g| g.place(v3(p.x, top, p.z), at.q * Quat::from_rotation_y(-0.15), |g| g.with(Affine3A::from_scale(Vec3::splat(0.62)), |g| crate::places::props::open_book(g, 0.50, [0.36, 0.16, 0.12], 12))));
    b.interact(Interact::new("slip-book", "Read the shot-firer's book", Verb::Read("slip-book"), v3(p.x, top + 0.04, p.z), 0.28, 2.4));
    // What they turned up, and put to one side.
    let q = on(4.4, -14.2);
    b.solid("dug up", Support::Rests, |g| {
        g.place(q + Vec3::Y * 0.02, Quat::from_rotation_y(-0.5), |g| {
            g.mat(Mat::Wood, shade(OLD, 0.9));
            g.bevel(v3(-0.75, 0.0, -0.32), v3(0.75, 0.06, 0.32), 0.008);
            for x in [-0.6f32, 0.6] {
                g.bevel(v3(x - 0.05, -0.12, -0.3), v3(x + 0.05, 0.0, 0.3), 0.01);
            }
        });
        // A stone head, smiling, the size of a loaf; a three-legged bronze
        // cauldron; and a flat stone with a hole worn through it by a finger.
        let at = Iso::yaw(q + Vec3::Y * 0.08, -0.5);
        g.mat(Mat::Carved, [0.56, 0.56, 0.50]);
        g.place(at.point(v3(-0.45, 0.13, 0.0)), at.q, |g| g.with(Affine3A::from_scale(v3(0.11, 0.15, 0.12)), |g| crate::places::figures::ball(g, 18)));
        g.mat(Mat::Bronze, [0.42, 0.50, 0.36]);
        g.place(at.point(v3(0.10, 0.10, 0.0)), at.q, |g| {
            g.lathe(&[v2(0.0, 0.0), v2(0.10, 0.015), v2(0.155, 0.08), v2(0.16, 0.16), v2(0.15, 0.20), v2(0.175, 0.215), v2(0.165, 0.225), v2(0.14, 0.205), v2(0.145, 0.10), v2(0.09, 0.03), v2(0.0, 0.02)], 26);
            for k in 0..3 {
                let a = TAU * k as f32 / 3.0 + 0.4;
                g.bar(v3(a.cos() * 0.10, 0.04, a.sin() * 0.10), v3(a.cos() * 0.135, -0.10, a.sin() * 0.135), 0.022, 0.016, 8);
            }
            for s in [-1.0f32, 1.0] {
                let ear: Vec<Vec3> = (0..=10).map(|i| { let a = PI * i as f32 / 10.0; v3(s * 0.155, 0.20 + 0.075 * a.sin(), 0.05 * a.cos()) }).collect();
                g.sweep(&ngon(6, 0.012, 0.0), &ear, Vec3::X, false, true);
            }
        });
    });
    b.interact(Interact::new("dug-up", "Look at what they dug up", Verb::Listen(&[
        "A bronze pot with three feet and two ears. There is writing cast inside it, a great deal of it, and somebody has been keeping nails in it.",
        "Nine of these in a row once meant that you owned everything. There is only the one. Somebody must have the others.",
    ]), q + v3(0.05, 0.28, 0.0), 0.45, 2.5));
}

/// Dust, leaves, and small stones on their way to somewhere.
fn air(w: &mut World, area: usize) {
    let clear = |p: Vec3| !(p.x.abs() < 1.6 && p.z > BAR - 2.0 && p.z < BAR + 2.0);
    for (i, (id, lo, hi, n)) in [
        ("slip-air-0", v3(-8.0, 0.0, 21.0), v3(8.0, 12.0, 36.0), 420usize),
        ("slip-air-1", v3(-8.0, 0.0, 5.0), v3(8.0, 14.0, 19.0), 380),
        ("slip-air-2", v3(-8.0, 5.0, -24.0), v3(8.0, 20.0, 5.0), 620),
        ("slip-air-3", v3(-9.0, -6.0, -50.0), v3(9.0, 18.0, -24.0), 620),
        ("slip-air-4", v3(-8.0, 0.0, -66.0), v3(8.0, 14.0, -50.0), 420),
    ].into_iter().enumerate() {
        let mut m = wood::aloft(lie, lo, hi, n, 2280 + i as u64, &clear);
        let mut g = Geo::default();
        let mut r = Rng::new(2290 + i as u64);
        for k in 0..46 {
            let p = v3(mix(lo.x, hi.x, r.f()), 0.0, mix(lo.z, hi.z, r.f()));
            let p = p.with_y(lie(p.x, p.z).max(lo.y) + 1.9 + r.f() * 7.0);
            if p.x.abs() < 3.0 && p.y < LEDGE + 8.5 {
                continue;
            }
            let s = boulder(2150 + k % 5);
            g.place(p, Quat::from_axis_angle(wood::about(&mut r), r.f() * 3.0), |g| g.with(Affine3A::from_scale(Vec3::splat(r.range(0.06, 0.42))), |g| g.add(&s)));
        }
        let g = own(g.mesh);
        let base = m.verts.len() as u32;
        m.verts.extend_from_slice(&g.verts);
        m.idx.extend(g.idx.iter().map(|i| i + base));
        seen(w, area, id, Iso::ID, m, Motion::Slide(v3(-3.0, lo.y - hi.y - 4.0, -3.0)), Drive::Flag("evening"), 0.20, Noise::None);
    }
}
