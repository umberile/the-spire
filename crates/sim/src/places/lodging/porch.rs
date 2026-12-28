//! The other side of the first city's door: a wet porch, a chained gate, and
//! what can be seen through it.

use super::fittings::*;
use crate::geo::*;
use crate::level::*;
use crate::places::gothic::{self, shade, Tint};
use crate::places::exchange::{self, town::BED};
use crate::places::props;
use crate::places::vestibule::part;
use crate::rng::Rng;
use crate::world::World;
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

const LO: Vec3 = Vec3::new(-1.7, 0.0, DEEP);
const HI: Vec3 = Vec3::new(1.7, 2.8, 4.3);
const DAMP: Tint = [0.42, 0.44, 0.40];

/// Where the wall the porch is built against stands, facing the sea.
pub const FACE: f32 = HI.z - 1.0;

/// The gate: two leaves of iron bars. There is a chain, and a padlock nobody
/// could fault, and neither of them is holding anything; that is done by a turn
/// of tarred cord.
fn gate(w: &mut World, b: &mut AreaBuilder) {
    let z = HI.z + DEEP * 0.5;
    for s in [-1.0f32, 1.0] {
        let mut g = Geo::default();
        g.mat(Mat::Iron, [0.28, 0.33, 0.31]);
        // Reaching from the hinge to the middle.
        let x = |k: f32| -s * k;
        for k in 0..=8 {
            let a = x(0.030 + 1.150 * k as f32 / 8.0);
            g.bar(v3(a, 0.03, 0.0), v3(a, 2.42, 0.0), 0.015, 0.015, 8);
        }
        for y in [0.12f32, 1.0, 1.72, 2.36] {
            g.boxy(v3(x(1.196).min(x(0.012)), y - 0.025, -0.013), v3(x(1.196).max(x(0.012)), y + 0.025, 0.013));
        }
        for k in 0..8 {
            // A ring between each pair of bars, under the top rail.
            let a = x(0.030 + 1.150 * (k as f32 + 0.5) / 8.0);
            let ring: Vec<Vec3> = (0..14).map(|i| { let t = TAU * i as f32 / 14.0; v3(a + 0.054 * t.cos(), 2.275 + 0.054 * t.sin(), 0.0) }).collect();
            g.sweep(&ngon(6, 0.008, 0.0), &ring, Vec3::Z, true, false);
        }
        if s < 0.0 {
            gothic::chain(&mut g, v3(1.02, 1.12, -0.045), v3(0.70, 1.12, -0.045), 0.20, 0.055);
            g.mat(Mat::Gilt, shade(props::BRASS, 0.7));
            g.bevel(v3(0.81, 0.79, -0.09), v3(0.91, 0.90, -0.045), 0.012);
        }
        part(w, if s < 0.0 { "sea-gate" } else { "sea-gate-2" }, 0, Iso::new(v3(s * 1.2, 0.0, z), Quat::IDENTITY), g.mesh, Motion::Turn { axis: Vec3::Y, angle: s * 1.50 }, Drive::Flag("gate-open"), 0.42, Noise::Iron);
    }
    let mut g = Geo::default();
    g.mat(Mat::Bark, [0.20, 0.14, 0.09]);
    let turns: Vec<Vec3> = (0..=70).map(|i| { let t = i as f32 / 70.0; let a = TAU * 5.0 * t; v3(0.052 * a.cos(), -0.055 + 0.11 * t, 0.040 * a.sin()) }).collect();
    g.sweep(&ngon(6, 0.0125, 0.0), &turns, Vec3::Y, false, true);
    for s in [-1.0f32, 1.0] {
        g.sweep(&ngon(6, 0.011, 0.0), &[v3(0.0, 0.05 * s, -0.045), v3(s * 0.05, 0.02, -0.062), v3(s * 0.085, -0.055, -0.056), v3(s * 0.10, -0.15, -0.050)], Vec3::Z, false, true);
    }
    w.meshes.push(g.mesh);
    let at = v3(0.0, 1.16, z);
    w.wicks.push(WickDef { part: None, id: "lashing".into(), area: 0, pos: at, body: None, fuel: Fuel::Cord, lit: false, shadow: false, mesh: Some((w.meshes.len() - 1, Iso::new(at, Quat::IDENTITY))) });
    w.rules.push(Rule { flag: "lashing-lit", when: vec![When::Lit("lashing")], text: "", keeps: true });
    w.rules.push(Rule { flag: "gate-open", when: vec![When::Since("lashing-lit", 1.3)], text: "The cord drops off the gate in two pieces. The padlock stays exactly where it was, looking after nothing.", keeps: true });
    b.interact(Interact::new("exchange-gate", "Look through the gate", Verb::Read("exchange-gate"), v3(0.0, 1.62, z - 0.03), 0.30, 2.4).until("gate-open"));
    b.opening("out on to the quay", &[v3(0.0, 0.0, 3.2), v3(0.0, 0.0, 5.0), v3(0.0, -DEEP, 7.4)]);
}

pub fn build() -> World {
    let mut w = World { name: "porch", ..Default::default() };
    let mut b = AreaBuilder::new("exchange-porch", "The Drowned Exchange");
    b.a.open_sky = true;
    b.a.env = Env { mist_base: BED, shadow_range: 90.0, ..exchange::deep() };
    let doorway = Hole { x: 0.0, w: DW + 0.20, sill: 0.0, spring: DH + 0.08, rise: 0.0 };
    let front = Hole { x: 0.0, w: 2.4, sill: 0.0, spring: 2.45, rise: 0.0 };
    b.solid("porch", Support::Shell, |g| {
        g.mat(Mat::Wood, DAMP);
        shell(g, LO, HI, DEEP, [&[doorway], &[], &[front], &[]]);
        // It is built against the end of a quay.
        g.mat(Mat::Rubble, [0.42, 0.45, 0.42]);
        g.boxy(v3(-13.0, BED - 0.5, -3.0), v3(13.0, -DEEP, HI.z + DEEP - 0.01));
        g.boxy(v3(-13.0, -DEEP - 0.1, -3.0), v3(LO.x - DEEP, 7.5, FACE));
        g.boxy(v3(HI.x + DEEP, -DEEP - 0.1, -3.0), v3(13.0, 7.5, FACE));
        g.boxy(v3(LO.x - DEEP, HI.y + DEEP, -3.0), v3(HI.x + DEEP, 7.5, FACE));
        g.boxy(v3(-13.0, -DEEP - 0.1, -3.0), v3(13.0, 7.5, -1.6));
        g.mat(Mat::Wood, shade(DAMP, 0.7));
        for z in [LO.z + 0.06, 2.2, HI.z - 0.06] {
            for s in [-1.0f32, 1.0] {
                g.bevel(v3((s * HI.x).min(s * (HI.x - 0.11)), 0.0, z - 0.07), v3((s * HI.x).max(s * (HI.x - 0.11)), HI.y, z + 0.07), 0.012);
            }
            g.bevel(v3(LO.x, HI.y - 0.14, z - 0.07), v3(HI.x, HI.y, z + 0.07), 0.012);
        }
    });
    b.solid("porch door frame", Support::Fixed, |g| g.at(v3(0.0, 0.0, LO.z), |g| casing(g, (Mat::Wood, shade(DAMP, 0.8)))));
    hung(&mut w, &mut b, 0, Iso::ID, "exchange-leaf", "exchange-door", (SMOOTH, [0.10, 0.22, 0.26]), "");
    b.portal("roof", Iso::ID, DOORWAY);
    b.door("exchange-leaf");
    b.solid("puddles", Support::Rests, |g| {
        let mut r = Rng::new(4);
        g.mat(Mat::Gilt, [0.14, 0.19, 0.20]);
        for (x, z, q) in [(0.3f32, 1.2f32, 0.42f32), (-0.8, 2.5, 0.55), (0.9, 3.2, 0.38), (0.0, 3.7, 0.30)] {
            g.at(v3(x, 0.002, z), |g| {
                let (u, h) = (r.f() * TAU, r.range(0.10, 0.18));
                let p: Vec<Vec3> = (0..32).map(|k| { let a = TAU * k as f32 / 32.0; let l = q * (1.0 + h * (3.0 * a + u).sin() + h * 0.7 * (2.0 * a - u).cos()); v3(a.cos() * l, 0.0, a.sin() * l * 0.7) }).collect();
                for k in 0..32 {
                    g.tri(Vec3::ZERO, p[(k + 1) % 32], p[k]);
                }
            });
        }
    });
    gate(&mut w, &mut b);
    let sign = Iso::yaw(v3(1.7, 1.62, 3.2), -std::f32::consts::FRAC_PI_2);
    b.solid("tide board", Support::Fixed, |g| g.place(sign.p, sign.q, |g| {
        g.mat(SMOOTH, [0.82, 0.84, 0.78]);
        g.bevel(v3(-0.46, -0.30, 0.0), v3(0.46, 0.30, 0.03), 0.008);
    }));
    b.a.signs.push(Sign { text: "NEXT HIGH WATER\nWHEN IT COMES DOWN", pose: Iso::new(sign.point(v3(0.0, 0.05, 0.0312)), sign.q), w: 0.84, h: 0.34, size: 0.072, ink: [0.08, 0.12, 0.13], ..Default::default() });
    exchange::street::build(&mut w, &mut b);
    b.a.lights.push(Light { pos: v3(0.0, 2.2, 3.4), color: v3(0.50, 0.80, 0.82) * 1.4, radius: 6.0, shadow: false, flicker: 0.0 });

    b.opening("into the porch", &[v3(0.0, 0.0, -1.0), v3(0.1, 0.0, 1.4), v3(-0.3, 0.0, 3.6)]);
    b.a.triggers.push(Trigger { id: "exchange-porch", center: v3(0.0, 1.0, 1.8), half: v3(1.6, 1.4, 1.4), text: "The right way up again, and wet boards. It smells of low tide. Nobody has said anything here for a long time.", checkpoint: true });
    b.a.spawn = Iso::yaw(v3(0.0, 0.02, 1.3), PI);
    b.a.floor = BED - 20.0;
    b.a.upright = true;
    w.areas.push(b.finish());
    // What can be gone into, each a place of its own.
    let store = exchange::store::build(&mut w);
    w.areas.push(store.finish());
    let one = &w.auditors[0];
    let faces = (one.body, one.head, one.dark);
    let custom = exchange::custom::build(&mut w, faces);
    w.areas.push(custom.finish());
    let hall = exchange::hall::build(&mut w, faces);
    w.areas.push(hall.finish());
    w.areas.push(exchange::above::build().finish());
    let top = w.areas.len() - 1;
    exchange::above::afloat(&mut w, top);
    exchange::voices::build(&mut w, 0, 4);
    w.link((0, "exchange hall"), (3, "street"));
    w.link((3, "belfry door"), (4, "belfry"));
    w.link((0, "custom"), (2, "street"));
    w.link((0, "store"), (1, "street"));
    w.link((0, "loading door"), (1, "loading door"));
    w
}
