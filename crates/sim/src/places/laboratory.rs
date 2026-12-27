//! Milestone 3, second half: the laboratory behind the lamps, where weight is
//! weighed, and the stair up to the library's gallery.

use super::gothic::{self, facing, shade, Tint};
use super::library::{GY, LAMP_DOOR, UPPER_DOOR};
use super::stacks::{self, OAK};
use super::vestibule::part;
use super::{figures, props};
use crate::geo::*;
use crate::level::*;
use crate::rng::Rng;
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The room, from the door you come in by at the origin.
const X0: f32 = -5.0;
const X1: f32 = 12.0;
const DEEP: f32 = 14.0;
const HIGH: f32 = 9.8;
/// Along from one door to the other. The library has the same between them.
const UPPER: f32 = 7.5;
/// How high the wall beside the stair begins. A jump from the floor clears 1.4 m,
/// and the three crates in here make a pile of 1.56.
const GUARD: f32 = 3.3;
/// Edge of the balcony, inside of the stair, and where it starts.
const EDGE: f32 = -2.4;
const SIDE: f32 = 9.9;
const FOOT: f32 = -11.0;
const GATE_X: f32 = (SIDE + X1) * 0.5;

pub const PLATE: Vec3 = Vec3::new(6.0, 0.0, -9.6);
/// Where the irons are kept.
pub const IRONS: [Vec3; 3] = [Vec3::new(-3.2, 0.0, -12.6), Vec3::new(-2.3, 0.0, -12.75), Vec3::new(-0.6, 0.0, -12.7)];
pub const IRON_IDS: [&str; 3] = ["iron-1", "iron-2", "iron-3"];
const RING: Vec3 = Vec3::new(2.5, 0.0, -6.4);
const STONE: Tint = [0.62, 0.60, 0.57];
const BLACK: Tint = [0.24, 0.225, 0.215];

fn gate_hole() -> Hole {
    Hole { x: 0.0, w: 1.7, sill: 0.0, spring: 2.25, rise: 1.0 }
}

fn lancet(k: usize) -> Hole {
    Hole { x: 0.4 + 3.3 * k as f32, w: 1.7, sill: 3.4, spring: 6.4, rise: 1.4 }
}

fn shell(b: &mut AreaBuilder) {
    b.solid("laboratory shell", Support::Shell, |g| {
        g.split = 4.0;
        g.mat(Mat::Slate, [0.30; 3]);
        g.boxy(v3(X0 - 1.0, -0.6, -DEEP - 1.0), v3(X1 + 1.0, -0.008, 1.0));
        // Flagstones, no two alike, with dark joints.
        let mut r = Rng::new(61);
        let mut z = -DEEP;
        while z < -0.01 {
            let d = r.range(0.62, 0.95).min(-z);
            let d = if -z - d < 0.35 { -z } else { d };
            let mut x = X0 - r.f() * 0.8;
            while x < X1 {
                let l = r.range(0.7, 1.35);
                let (a, c) = (x.max(X0), (x + l).min(X1));
                if c - a > 0.02 {
                    g.mat(if r.chance(0.3) { Mat::Marble } else { Mat::Slate }, shade([0.52, 0.50, 0.48], r.range(0.62, 1.12)));
                    let (e, y) = (0.006, -0.0025 * r.f());
                    g.quad(v3(a + e, y, z + d - e), v3(c - e, y, z + d - e), v3(c - e, y, z + e), v3(a + e, y, z + e));
                }
                x += l;
            }
            z += d;
        }
        g.mat(Mat::Slate, [0.5; 3]);
        g.boxy(v3(-1.2, -0.3, 0.0), v3(1.2, 0.0, 1.0));
        g.mat(Mat::Ashlar, STONE);
        g.at(v3(0.0, 0.0, 0.5), |g| g.wall(X0 - 1.0, X1 + 1.0, 0.0, HIGH, 1.0, &[LAMP_DOOR, Hole { x: UPPER, sill: GY, spring: GY + UPPER_DOOR.spring, ..UPPER_DOOR }]));
        let windows: Vec<Hole> = (0..3).map(lancet).collect();
        g.at(v3(0.0, 0.0, -DEEP - 0.5), |g| g.wall(X0 - 1.0, X1 + 1.0, 0.0, HIGH, 1.0, &windows));
        g.boxy(v3(X0 - 1.0, 0.0, -DEEP), v3(X0, HIGH, 0.0));
        g.boxy(v3(X1, 0.0, -DEEP), v3(X1 + 1.0, HIGH, 0.0));
        g.mat(Mat::Slate, [0.2; 3]);
        g.boxy(v3(-2.0, -0.6, 1.0), v3(UPPER + 2.0, HIGH, 1.3));
        // Boards and beams overhead.
        g.mat(Mat::Wood, [0.36, 0.27, 0.20]);
        g.boxy(v3(X0 - 1.0, HIGH, -DEEP - 1.0), v3(X1 + 1.0, HIGH + 0.4, 1.0));
        g.split = 1e9;
    });
    b.solid("laboratory timbers", Support::Shell, |g| {
        for k in 0..5 {
            let z = -1.4 - 2.8 * k as f32;
            g.mat(Mat::Panel, shade(OAK, 0.72));
            g.bevel(v3(X0, HIGH - 0.42, z - 0.17), v3(X1, HIGH, z + 0.17), 0.035);
            for (x, s) in [(X0, 1.0f32), (X1, -1.0)] {
                // A curved brace down to a stone corbel.
                let p: Vec<Vec3> = (0..=10).map(|i| { let a = FRAC_PI_2 * i as f32 / 10.0; v3(x + s * (0.12 + 1.9 * (1.0 - a.cos())), HIGH - 2.3 + 2.0 * a.sin(), z) }).collect();
                g.sweep(&[v2(-0.13, -0.11), v2(0.13, -0.11), v2(0.13, 0.11), v2(-0.13, 0.11)], &p, Vec3::Z, false, true);
                g.bevel(v3((x + s * 0.24).min(x - s * 0.02), HIGH - 2.5, z - 0.14), v3((x + s * 0.24).max(x - s * 0.02), HIGH - 0.4, z + 0.14), 0.02);
                g.mat(Mat::Carved, shade(STONE, 1.15));
                g.bevel(v3((x + s * 0.36).min(x - s * 0.02), HIGH - 2.72, z - 0.22), v3((x + s * 0.36).max(x - s * 0.02), HIGH - 2.48, z + 0.22), 0.04);
                g.mat(Mat::Panel, shade(OAK, 0.72));
            }
        }
        for x in [-2.2f32, 1.5, 5.2, 8.9] {
            g.bevel(v3(x - 0.09, HIGH - 0.20, -DEEP), v3(x + 0.09, HIGH, 0.0), 0.02);
        }
    });
    b.solid("laboratory mouldings", Support::Fixed, |g| {
        let trim = shade(STONE, 1.25);
        g.at(v3(0.0, 0.0, -DEEP), |g| {
            for k in 0..3 {
                let o = lancet(k);
                g.mat(Mat::Carved, trim);
                gothic::archivolt(g, o, 0.0, 0.26, 0.14, 22);
                g.at(v3(o.x, 0.0, -0.5), |g| gothic::tracery(g, Hole { x: 0.0, ..o }, 1, 0.11, 0.2, trim));
                g.mat(Mat::Carved, trim);
                g.bevel(v3(o.x - 1.1, o.sill - 0.16, -0.1), v3(o.x + 1.1, o.sill + 0.004, 0.16), 0.03);
            }
        });
        g.turn(PI, |g| {
            g.mat(Mat::Carved, trim);
            gothic::archivolt(g, LAMP_DOOR, 0.0, 0.30, 0.15, 20);
            gothic::archivolt(g, Hole { x: -UPPER, sill: GY, spring: GY + UPPER_DOOR.spring, ..UPPER_DOOR }, 0.0, 0.24, 0.12, 20);
        });
    });
    b.solid("laboratory glass", Support::Fixed, |g| {
        let p = Pane { pose: facing(v3(4.0, 5.4, -DEEP - 0.55), Vec3::Z), half: v2(6.0, 3.0) };
        let set: Vec<(Vec2, Hole)> = (0..3).map(lancet).map(|o| (v2(o.x - 4.0, -5.4), o)).collect();
        gothic::glaze(g, &p, &set);
    });

    // ---- Up to the gallery ----
    b.solid("laboratory stair", Support::Shell, |g| {
        let n = 27;
        let (rise, run) = (GY / n as f32, (EDGE - FOOT) / n as f32);
        for k in 0..n {
            let z = FOOT + run * k as f32;
            g.mat(Mat::Carved, shade(STONE, if k % 2 == 0 { 1.0 } else { 0.94 }));
            g.bevel(v3(SIDE - 0.02, rise * (k + 1) as f32 - 0.06, z - 0.03), v3(X1, rise * (k + 1) as f32, EDGE + 0.02), 0.012);
            // What the tread lies on, down into the one before.
            g.boxy(v3(SIDE - 0.02, rise * k as f32 - 0.02, z + 0.01), v3(X1, rise * (k + 1) as f32 - 0.05, EDGE + 0.01));
        }
        // Closed behind, for whoever looks under the balcony.
        g.mat(Mat::Ashlar, shade(STONE, 1.05));
        g.boxy(v3(SIDE - 0.04, -0.02, EDGE - 0.12), v3(X1, GY - 0.29, EDGE + 0.05));
        // The wall beside it: level as far as anybody could get over it, with
        // a coping that climbs from there.
        g.mat(Mat::Ashlar, shade(STONE, 1.05));
        let end = EDGE - 0.06;
        let slope = |z: f32| (((z - FOOT) / (EDGE - FOOT)).clamp(0.0, 1.0) * GY + 1.05).max(GUARD);
        let knee = FOOT + (EDGE - FOOT) * (GUARD - 1.05) / GY;
        g.place(v3(SIDE - 0.15, 0.0, 0.0), Quat::from_rotation_y(-FRAC_PI_2), |g| g.wall_top(FOOT, end, 0.0, 0.30, &[], &slope, 24));
        g.mat(Mat::Carved, shade(STONE, 1.25));
        let sec = [v2(-0.20, -0.02), v2(0.20, -0.02), v2(0.20, 0.06), v2(0.13, 0.11), v2(-0.13, 0.11), v2(-0.20, 0.06)];
        g.sweep(&sec, &[v3(SIDE - 0.15, GUARD, FOOT), v3(SIDE - 0.15, GUARD, knee), v3(SIDE - 0.15, slope(end), end)], Vec3::Y, false, true);
        // The balcony.
        g.mat(Mat::Wood, [0.46, 0.34, 0.25]);
        g.boxy(v3(5.4, GY - 0.08, EDGE), v3(X1, GY, 0.0));
        g.mat(Mat::Panel, shade(OAK, 0.8));
        g.boxy(v3(5.4, GY - 0.30, EDGE), v3(X1, GY - 0.08, 0.0));
        g.bevel(v3(5.34, GY - 0.34, EDGE - 0.08), v3(SIDE - 0.02, GY - 0.02, EDGE + 0.02), 0.03);
        g.bevel(v3(5.32, GY - 0.34, EDGE - 0.08), v3(5.42, GY - 0.02, 0.0), 0.03);
        for x in [5.7f32, 7.6] {
            g.bevel(v3(x - 0.12, GY - 0.62, EDGE + 0.1), v3(x + 0.12, GY - 0.30, 0.0), 0.03);
            let p: Vec<Vec3> = (0..=8).map(|i| { let a = FRAC_PI_2 * i as f32 / 8.0; v3(x, GY - 2.0 + 1.45 * a.sin(), -0.08 - 1.75 * (1.0 - a.cos())) }).collect();
            g.sweep(&[v2(-0.10, -0.10), v2(0.10, -0.10), v2(0.10, 0.10), v2(-0.10, 0.10)], &p, Vec3::X, false, true);
        }
    });
    b.solid("balcony rail", Support::Rests, |g| {
        stacks::railing(g, &[v3(5.50, GY, -0.08), v3(5.50, GY, EDGE + 0.10), v3(7.6, GY, EDGE + 0.10), v3(SIDE - 0.32, GY, EDGE + 0.10)], false);
    });

    // ---- The gatehouse at its foot ----
    b.solid("gatehouse", Support::Shell, |g| g.at(v3(GATE_X, 0.0, FOOT - 0.34), |g| {
        let h = 5.9;
        let w = X1 - GATE_X;
        g.mat(Mat::Ashlar, shade(STONE, 1.05));
        g.wall(-w - 0.30, w, 0.0, h, 0.62, &[gate_hole()]);
        g.mat(Mat::Carved, shade(STONE, 1.25));
        for z in [0.0f32, PI] {
            g.turn(z, |g| gothic::archivolt(g, gate_hole(), 0.31, 0.22, 0.12, 20));
        }
        g.bevel(v3(-w - 0.42, h, -0.44), v3(w, h + 0.22, 0.44), 0.05);
        // Wheels on the head of it, and the chain that comes down.
        g.mat(Mat::Iron, BLACK);
        for x in [-0.55f32, 0.55] {
            g.bevel(v3(x - 0.14, h + 0.22, -0.10), v3(x - 0.08, h + 0.72, 0.10), 0.01);
            g.bevel(v3(x + 0.08, h + 0.22, -0.10), v3(x + 0.14, h + 0.72, 0.10), 0.01);
            g.place(v3(x, h + 0.60, 0.0), Quat::from_rotation_z(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.07), v2(0.26, -0.07), v2(0.20, -0.02), v2(0.20, 0.02), v2(0.26, 0.07), v2(0.0, 0.07)], 24));
        }
        let turn = v3(-w - 0.62, h + 0.60, 0.0);
        g.bar(v3(-w - 0.95, h + 0.60, 0.0), v3(0.8, h + 0.60, 0.0), 0.035, 0.035, 10);
        g.place(turn, Quat::from_rotation_z(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.09), v2(0.34, -0.09), v2(0.27, -0.03), v2(0.27, 0.03), v2(0.34, 0.09), v2(0.0, 0.09)], 28));
        gothic::chain(g, turn + v3(0.0, 0.0, 0.29), v3(turn.x, 0.12, 0.29), 0.0, 0.20);
    }));
    b.solid("chain run", Support::Fixed, |g| {
        // An iron channel in the floor from the plate to the foot of the chain.
        g.mat(Mat::Iron, BLACK);
        let from = v3(GATE_X - (X1 - GATE_X) - 0.62, 0.0, FOOT - 0.05);
        for (a, c) in [(from, v3(from.x, 0.0, PLATE.z)), (v3(from.x, 0.0, PLATE.z), v3(PLATE.x + 1.1, 0.0, PLATE.z))] {
            let (lo, hi) = (a.min(c) - v3(0.09, 0.01, 0.09), a.max(c) + v3(0.09, 0.012, 0.09));
            g.bevel(lo, hi, 0.005);
        }
        g.bevel(v3(from.x - 0.16, 0.0, from.z - 0.16), v3(from.x + 0.16, 0.14, from.z + 0.16), 0.03);
    });
}

fn weighing(w: &mut World, b: &mut AreaBuilder) {
    // The gate.
    let mut g = Geo::default();
    let o = gate_hole();
    let (hw, h) = (o.w * 0.5 + 0.10, o.top() + 0.12);
    g.mat(Mat::Iron, [0.30, 0.27, 0.25]);
    for k in 0..8 {
        let x = -hw + 0.06 + (2.0 * hw - 0.12) * k as f32 / 7.0;
        g.bevel(v3(x - 0.028, 0.12, -0.028), v3(x + 0.028, h, 0.028), 0.006);
        g.at(v3(x, 0.0, 0.0), |g| g.taper(&[v2(-0.028, -0.028), v2(0.028, -0.028), v2(0.028, 0.028), v2(-0.028, 0.028)].map(|p| p * -1.0), 0.012, 0.125, 1.0, Vec2::ZERO));
    }
    for k in 0..6 {
        let y = 0.30 + (h - 0.45) * k as f32 / 5.0;
        g.bevel(v3(-hw, y - 0.030, -0.040), v3(hw, y + 0.030, 0.040), 0.008);
    }
    part(w, "gallery-gate", 0, Iso::new(v3(GATE_X, 0.0, FOOT - 0.34), Quat::IDENTITY), g.mesh, Motion::Slide(v3(0.0, o.top() + 0.02, 0.0)), Drive::Plate("gallery-plate"), 0.45, Noise::Iron);

    // The plate, proud of the floor until something stands on it.
    let e = 1.08;
    let mut g = Geo::default();
    g.mat(Mat::Bronze, [0.62, 0.45, 0.30]);
    g.bevel(v3(-e, -0.10, -e), v3(e, 0.075, e), 0.02);
    g.mat(Mat::Gilt, shade(props::BRASS, 0.8));
    g.at(v3(0.0, 0.075, 0.0), |g| {
        for r in [0.92f32, 0.46] {
            g.lathe(&[v2(r + 0.025, -0.01), v2(r + 0.02, 0.006), v2(r - 0.02, 0.006), v2(r - 0.025, -0.01)], 48);
        }
        // Places for three.
        for k in 0..3 {
            let a = TAU * k as f32 / 3.0 + 0.5;
            g.at(v3(a.cos() * 0.62, 0.0, a.sin() * 0.62), |g| g.lathe(&[v2(0.235, -0.01), v2(0.23, 0.005), v2(0.205, 0.005), v2(0.20, -0.01)], 32));
        }
    });
    part(w, "plate", 0, Iso::new(PLATE, Quat::IDENTITY), g.mesh, Motion::Slide(v3(0.0, -0.065, 0.0)), Drive::Plate("gallery-plate"), 1.2, Noise::Stone);
    b.solid("plate frame", Support::Fixed, |g| g.at(PLATE, |g| {
        g.mat(Mat::Iron, BLACK);
        let o = e + 0.14;
        let i = e + 0.015;
        for (a, c) in [(v2(-o, -o), v2(o, -i)), (v2(-o, i), v2(o, o)), (v2(-o, -i), v2(-i, i)), (v2(i, -i), v2(o, i))] {
            g.bevel(v3(a.x, -0.02, a.y), v3(c.x, 0.012, c.y), 0.004);
        }
    }));
    w.plates.push(Plate { id: "gallery-plate", area: 0, lo: PLATE - v3(e, 0.2, e), hi: PLATE + v3(e, 2.4, e), need: 150.0, flag: "gallery-gate" });
    w.rules.push(Rule { flag: "gate-said", when: vec![When::Flag("gallery-gate")], text: "Something in the wall takes the weight, and keeps it. The gate stays up.", keeps: true });

    // The irons, on a low stone shelf, but for one.
    b.solid("iron shelf", Support::Rests, |g| {
        g.mat(Mat::Carved, shade(STONE, 1.1));
        g.bevel(v3(-3.75, 0.0, -13.30), v3(-1.80, 0.20, -12.15), 0.03);
        g.mat(Mat::Gilt, shade(props::BRASS, 0.7));
        for k in 0..2 {
            g.at(IRONS[k] + Vec3::Y * 0.2, |g| g.lathe(&[v2(0.235, -0.01), v2(0.23, 0.006), v2(0.21, 0.006), v2(0.205, -0.01)], 28));
        }
    });
    let (r, tall) = (0.185, 0.46);
    w.meshes.push(stacks::weight(r, tall));
    let mesh = w.meshes.len() - 1;
    for (k, id) in IRON_IDS.into_iter().enumerate() {
        let y = if k < 2 { 0.2 } else { 0.0 } + tall * 0.5 + 0.004;
        w.bodies.push(BodyDef { id, name: "iron weight", area: 0, pose: Iso::yaw(IRONS[k] + Vec3::Y * y, 0.4 * k as f32), half: v3(r, tall * 0.5, r), mass: 50.0, mesh, sound: Mat::Iron });
    }
    // Shoes, side by side, next to the one that is not on the shelf.
    let boot = props::boot();
    b.solid("somebody's boots", Support::Rests, |g| {
        g.mat(Mat::Leather, [0.36, 0.24, 0.15]);
        for e in [-1.0f32, 1.0] {
            g.place(IRONS[2] + v3(0.42 + e * 0.07, 0.0, -0.02), Quat::from_rotation_y(0.04 * e), |g| g.add_dyed(&boot));
        }
    });
    b.interact(Interact::new("fenn", "Look at the boots", Verb::Listen(&["Laced, and tied in a bow. Whoever was in them did not undo them to get out."]), IRONS[2] + v3(0.42, 0.16, 0.02), 0.24, 2.4));
    b.interact(Interact::new("gallery-gate", "Look at the gate", Verb::Listen(&[
        "An iron gate, down. A chain goes up from it, over a wheel, and back along the floor to a bronze plate.",
        "Beyond it a stair goes up to the gallery.",
    ]), v3(GATE_X, 1.3, FOOT - 0.40), 0.6, 2.6).until("gallery-gate"));
    let post = PLATE + v3(1.62, 0.0, 1.25);
    b.solid("plate notice", Support::Rests, |g| g.at(post, |g| {
        g.mat(Mat::Iron, BLACK);
        g.lathe(&[v2(0.0, 0.0), v2(0.17, 0.0), v2(0.17, 0.03), v2(0.05, 0.07), v2(0.022, 0.12), v2(0.022, 1.0), v2(0.0, 1.0)], 14);
        g.place(v3(0.0, 1.05, 0.02), Quat::from_rotation_y(-0.7) * Quat::from_rotation_x(-0.6), |g| {
            g.mat(Mat::Gilt, shade(props::BRASS, 0.85));
            g.bevel(v3(-0.30, -0.16, -0.012), v3(0.30, 0.16, 0.012), 0.006);
        });
    }));
    let plaque = Quat::from_rotation_y(-0.7) * Quat::from_rotation_x(-0.6);
    for (text, y, size) in [("THREE IRONS,", 0.055f32, 0.070f32), ("OR THE EQUIVALENT", -0.055, 0.052)] {
        b.a.signs.push(Sign { text, pose: Iso::new(post + v3(0.0, 1.05, 0.02) + plaque * v3(0.0, y, 0.0135), plaque), w: 0.56, h: 0.10, size, ink: [0.10, 0.07, 0.05], ..Default::default() });
    }
}

fn lesson(b: &mut AreaBuilder) {
    b.solid("ring of force", Support::Fixed, |g| g.at(RING, |g| gothic::learning_ring(g, 1.05)));
    b.a.signs.push(Sign { text: "MANUS", pose: Iso::new(RING + v3(0.0, 0.004, 0.84), Quat::from_rotation_x(-FRAC_PI_2)), w: 0.62, h: 0.14, size: 0.105, ink: [0.55, 0.40, 0.18], ..Default::default() });
    let desk = Iso::yaw(v3(0.75, 0.0, -5.0), 0.45);
    let tip = Quat::from_rotation_x(props::LECTERN_TIP);
    b.solid("manus lectern", Support::Rests, |g| g.place(desk.p, desk.q, props::lectern));
    let on = |v: Vec3| desk.point(props::LECTERN_TOP + tip * v);
    b.solid("manus primer", Support::Rests, |g| g.place(on(v3(0.0, 0.0, 0.03)), desk.q * tip, |g| props::open_book(g, 0.60, [0.14, 0.22, 0.14], 15)));
    b.interact(Interact::new("primer-manus", "Read the primer", Verb::Read("primer-manus"), on(v3(0.0, 0.05, 0.03)), 0.36, 2.5));
    b.interact(Interact::new("ring-manus", "Sit in the ring", Verb::Sit("ring-manus"), RING + Vec3::Y * 0.02, 0.62, 3.0));
}

/// Something blown: an outline drawn smoothly through a few points, with
/// `what` in it up to `full`.
fn blown(g: &mut Geo, keys: &[Vec2], glass: Tint, what: Tint, full: f32) {
    let at = |i: isize| keys[i.clamp(0, keys.len() as isize - 1) as usize];
    let mut line = vec![keys[0]];
    for i in 0..keys.len() as isize - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        let n = ((c - b).length() / 0.012).ceil().clamp(2.0, 6.0) as usize;
        for k in 1..=n {
            let t = k as f32 / n as f32;
            let p = 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
            line.push(v2(p.x.max(0.0), p.y));
        }
    }
    let first = g.mesh.verts.len();
    let top = line.iter().position(|p| p.y > full).unwrap_or(line.len() - 1).max(1);
    g.mat(Mat::Wax, what);
    g.lathe(&line[..=top], 20);
    g.mat(Mat::Wax, glass);
    g.lathe(&line[top..], 20);
    for v in &mut g.mesh.verts[first..] {
        v.mat |= BLOWN;
    }
}

/// A flask, retort or jar of thick greenish glass, with something in most.
fn vessel(g: &mut Geo, r: &mut Rng) {
    let k = r.range(0.7, 1.15);
    let glass: Tint = [[0.60, 0.82, 0.72], [0.74, 0.84, 0.86], [0.80, 0.64, 0.36]][r.int(3)];
    let kind = r.int(4);
    // The rest of it goes by the size, so that the benches stay as they were laid.
    let odd = (k * 9973.0) as usize;
    let what: Tint = [[0.62, 0.20, 0.10], [0.18, 0.36, 0.52], [0.66, 0.50, 0.14], [0.24, 0.42, 0.20], [0.38, 0.17, 0.36], shade(glass, 0.8)][odd % 6];
    let full = if odd % 7 == 0 { 0.0 } else { 0.05 + 0.02 * (odd % 4) as f32 };
    let cork = |g: &mut Geo, y: f32, w: f32| {
        g.mat(Mat::Leather, [0.60, 0.44, 0.28]);
        g.lathe(&[v2(w * 0.86, y - 0.012), v2(w * 1.10, y + 0.020), v2(w * 1.02, y + 0.024), v2(0.0, y + 0.024)], 12);
    };
    let label = |g: &mut Geo, r: f32, y: f32, h: f32| {
        // Pasted on, and written on twice.
        let (a, b) = (0.5 + odd as f32, 1.7 + odd as f32);
        g.mat(Mat::Paper, shade([0.90, 0.84, 0.68], 0.8 + 0.05 * (odd % 4) as f32));
        g.lathe_arc(&[v2(r + 0.0008, y - h), v2(r + 0.0008, y + h)], 8, a, b);
        g.mat(Mat::Ash, [0.20, 0.13, 0.10]);
        for (e, w) in [(0.35f32, 0.10f32), (-0.05, 0.25), (-0.40, 0.45)] {
            g.lathe_arc(&[v2(r + 0.0013, y + h * (e - 0.06)), v2(r + 0.0013, y + h * (e + 0.06))], 6, a + 0.15, b - 0.15 - w);
        }
    };
    g.with(Affine3A::from_scale(Vec3::splat(k)), |g| match kind {
        0 => {
            blown(g, &[v2(0.0, 0.0), v2(0.045, 0.0), v2(0.078, 0.028), v2(0.092, 0.075), v2(0.074, 0.122), v2(0.034, 0.152), v2(0.022, 0.175), v2(0.020, 0.262), v2(0.031, 0.274), v2(0.027, 0.281), v2(0.017, 0.276), v2(0.0, 0.262)], glass, what, full);
            if odd % 3 == 0 {
                cork(g, 0.281, 0.021);
            }
        }
        1 => {
            blown(g, &[v2(0.0, 0.0), v2(0.078, 0.0), v2(0.089, 0.012), v2(0.066, 0.080), v2(0.036, 0.158), v2(0.025, 0.186), v2(0.024, 0.236), v2(0.034, 0.247), v2(0.030, 0.253), v2(0.021, 0.249), v2(0.0, 0.236)], glass, what, full);
            if odd % 3 == 1 {
                cork(g, 0.253, 0.025);
            }
        }
        2 => {
            blown(g, &[v2(0.0, 0.0), v2(0.056, 0.0), v2(0.066, 0.012), v2(0.066, 0.090), v2(0.066, 0.160), v2(0.052, 0.190), v2(0.050, 0.204), v2(0.056, 0.210), v2(0.0, 0.210)], glass, what, 0.02 + full * 1.3);
            label(g, 0.066, 0.092, 0.034);
            g.mat(Mat::Panel, [0.62, 0.46, 0.32]);
            g.lathe(&[v2(0.0, 0.205), v2(0.044, 0.205), v2(0.050, 0.216), v2(0.048, 0.236), v2(0.016, 0.242), v2(0.012, 0.250), v2(0.017, 0.262), v2(0.0, 0.268)], 14);
        }
        _ => {
            blown(g, &[v2(0.0, 0.030), v2(0.045, 0.034), v2(0.078, 0.064), v2(0.086, 0.100), v2(0.066, 0.146), v2(0.032, 0.166), v2(0.0, 0.172)], glass, what, 0.035 + full * 0.6);
            let keys = [v3(0.0, 0.148, 0.0), v3(0.050, 0.182, 0.0), v3(0.115, 0.166, 0.0), v3(0.180, 0.115, 0.0), v3(0.245, 0.058, 0.0)];
            let bend = |t: f32| { let i = (t as usize).min(3); let f = t - i as f32; let q = |j: isize| keys[j.clamp(0, 4) as usize]; let i = i as isize; 0.5 * (2.0 * q(i) + (q(i + 1) - q(i - 1)) * f + (2.0 * q(i - 1) - 5.0 * q(i) + 4.0 * q(i + 1) - q(i + 2)) * f * f + (3.0 * q(i) - q(i - 1) - 3.0 * q(i + 1) + q(i + 2)) * f * f * f) };
            let first = g.mesh.verts.len();
            g.mat(Mat::Wax, glass);
            g.loft(13, Vec3::Z, false, true, 10, |i| bend(i as f32 / 3.0), |i, j| Vec2::from_angle(TAU * j as f32 / 10.0) * (0.030 - 0.0017 * i as f32));
            for v in &mut g.mesh.verts[first..] {
                v.mat |= BLOWN;
            }
            g.mat(Mat::Iron, BLACK);
            g.lathe(&[v2(0.052, 0.040), v2(0.058, 0.040), v2(0.058, 0.047), v2(0.052, 0.047), v2(0.052, 0.040)], 18);
            for e in 0..3 {
                let d = Vec2::from_angle(TAU * e as f32 / 3.0 + 0.5);
                g.bar(v3(d.x * 0.072, 0.0, d.y * 0.072), v3(d.x * 0.055, 0.043, d.y * 0.055), 0.0035, 0.0035, 6);
            }
        }
    });
}

/// A beam balance as tall as a child, its pans level.
fn balance(g: &mut Geo) {
    let brass = shade(props::BRASS, 0.95);
    g.mat(Mat::Panel, shade(OAK, 1.1));
    g.bevel(v3(-0.42, 0.0, -0.18), v3(0.42, 0.08, 0.18), 0.015);
    g.mat(Mat::Gilt, brass);
    g.at(v3(0.0, 0.08, 0.0), |g| g.lathe(&[v2(0.0, 0.0), v2(0.10, 0.0), v2(0.11, 0.02), v2(0.05, 0.05), v2(0.022, 0.10), v2(0.020, 0.35), v2(0.035, 0.38), v2(0.020, 0.41), v2(0.016, 0.80), v2(0.030, 0.83), v2(0.0, 0.88)], 18));
    let p: Vec<Vec3> = (0..=12).map(|i| { let t = i as f32 / 12.0 * 2.0 - 1.0; v3(t * 0.46, 0.90 + 0.035 * (1.0 - t * t), 0.0) }).collect();
    g.loft(13, Vec3::Y, false, true, 4, |i| p[i], |i, k| { let h = 0.012 + 0.024 * (1.0 - (i as f32 / 6.0 - 1.0).abs()); [v2(-0.008, -h), v2(0.008, -h), v2(0.008, h), v2(-0.008, h)][k] });
    for s in [-1.0f32, 1.0] {
        let c = v3(s * 0.45, 0.90, 0.0);
        for k in 0..3 {
            let a = TAU * k as f32 / 3.0;
            g.bar(c, v3(c.x + a.cos() * 0.13, 0.40, a.sin() * 0.13), 0.0025, 0.0025, 4);
        }
        g.at(v3(c.x, 0.385, 0.0), |g| g.lathe(&[v2(0.0, 0.0), v2(0.07, 0.002), v2(0.14, 0.018), v2(0.143, 0.024), v2(0.07, 0.010), v2(0.0, 0.008)], 24));
    }
}

fn furniture(w: &mut World, b: &mut AreaBuilder) {
    let mut r = Rng::new(302);
    // A stove like a beehive, and what stands about it.
    let hot = v3(-3.55, 0.0, -4.2);
    b.solid("furnace", Support::Rests, |g| g.place(hot, Quat::from_rotation_y(FRAC_PI_2), |g| {
        g.mat(Mat::Carved, shade(STONE, 0.95));
        g.bevel(v3(-1.05, 0.0, -1.10), v3(1.05, 0.16, 1.05), 0.03);
        g.mat(Mat::Rubble, [0.62, 0.40, 0.31]);
        // The dome, open in front.
        let prof: Vec<Vec2> = (0..=12).map(|i| { let a = FRAC_PI_2 * i as f32 / 12.0; v2(0.95 * a.cos().max(0.24), 0.16 + if i == 0 { 0.0 } else { 0.75 + 0.95 * a.sin() }) }).collect();
        let gap = 0.46;
        g.lathe_arc(&prof, 30, FRAC_PI_2 + gap, FRAC_PI_2 + TAU - gap);
        // Lined with something blacker, from the top down so that it faces in.
        g.mat(Mat::Rubble, [0.30, 0.22, 0.18]);
        let lining: Vec<Vec2> = prof.iter().rev().map(|p| v2((p.x - 0.09).max(0.0), p.y - 0.09 * (p.y > 0.2) as i32 as f32)).collect();
        g.lathe_arc(&lining, 30, FRAC_PI_2 + gap + 0.10, FRAC_PI_2 + TAU - gap - 0.10);
        // The dome closes again above the mouth.
        g.mat(Mat::Rubble, [0.62, 0.40, 0.31]);
        let over: Vec<Vec2> = prof.iter().copied().filter(|p| p.y > 1.15).collect();
        g.lathe_arc(&over, 8, FRAC_PI_2 - gap - 0.01, FRAC_PI_2 + gap + 0.01);
        // The mouth: jambs, a lintel, and the hollow behind.
        let z = 0.95 * gap.cos();
        let x = 0.95 * gap.sin();
        g.mat(Mat::Carved, shade(STONE, 1.05));
        for s in [-1.0f32, 1.0] {
            g.bevel(v3((s * x).min(s * (x + 0.16)), 0.16, z - 0.45), v3((s * x).max(s * (x + 0.16)), 1.16, z + 0.12), 0.02);
        }
        g.bevel(v3(-x - 0.20, 1.10, z - 0.55), v3(x + 0.20, 1.36, z + 0.14), 0.03);
        g.bevel(v3(-x, 0.16, -0.1), v3(x, 0.42, z + 0.05), 0.02);
        for k in 0..18 {
            let s = r.range(0.05, 0.09);
            g.mat(Mat::Ash, [0.16, 0.10, 0.08]);
            g.place(v3(r.s() * 0.30, 0.46, 0.18 + r.s() * 0.30), Quat::from_euler(glam::EulerRot::XYZ, k as f32, r.f() * 3.0, 0.0), |g| g.bevel(Vec3::splat(-s), Vec3::splat(s), s * 0.35));
        }
        g.mat(Mat::Iron, BLACK);
        g.at(v3(0.0, 1.83, 0.0), |g| g.lathe(&[v2(0.25, 0.0), v2(0.25, 0.08), v2(0.17, 0.14), v2(0.16, HIGH - 1.83), v2(0.0, HIGH - 1.83)], 20));
    }));
    w.wicks.push(WickDef { part: None, id: "furnace".into(), area: 0, pos: hot + v3(0.52, 0.40, 0.0), body: None, fuel: Fuel::Brazier, lit: true, shadow: true, mesh: None });

    // Benches along the walls, crowded.
    let benches = [(v3(4.6, 0.0, -13.15), 0.0f32, 5.6f32), (v3(X0 + 0.75, 0.0, -8.6), FRAC_PI_2, 3.6), (v3(4.6, 0.0, -0.85), PI, 3.4)];
    b.solid("workbenches", Support::Rests, |g| {
        for (p, yaw, l) in benches {
            g.place(p, Quat::from_rotation_y(yaw), |g| {
                g.mat(Mat::Panel, shade(OAK, 0.95));
                g.bevel(v3(-l * 0.5, 0.84, -0.45), v3(l * 0.5, 0.92, 0.45), 0.015);
                g.bevel(v3(-l * 0.5 + 0.06, 0.20, -0.38), v3(l * 0.5 - 0.06, 0.24, 0.36), 0.008);
                for x in [-l * 0.5 + 0.10, 0.0, l * 0.5 - 0.10] {
                    for z in [-0.36f32, 0.36] {
                        g.bevel(v3(x - 0.05, 0.0, z - 0.05), v3(x + 0.05, 0.84, z + 0.05), 0.010);
                    }
                }
            });
        }
    });
    b.solid("glassware", Support::Rests, |g| {
        for (i, (p, yaw, l)) in benches.into_iter().enumerate() {
            g.place(p + Vec3::Y * 0.92, Quat::from_rotation_y(yaw), |g| {
                let n = (l / 0.26) as usize;
                for k in 0..n {
                    let x = -l * 0.5 + 0.2 + (l - 0.4) * k as f32 / (n - 1) as f32;
                    if i == 1 && x.abs() < 0.80 || i == 0 && (x + 0.9).abs() < 0.5 {
                        continue;
                    }
                    if r.chance(0.82) {
                        g.place(v3(x, 0.0, -0.22 + r.s() * 0.10), Quat::from_rotation_y(r.f() * TAU), |g| vessel(g, &mut r));
                    }
                    if r.chance(0.35) {
                        g.place(v3(x + 0.05, 0.0, 0.16 + r.s() * 0.08), Quat::from_rotation_y(r.f() * TAU), |g| vessel(g, &mut r));
                    }
                }
            });
        }
        // Jars on the shelves under the benches.
        for (p, yaw, l) in benches {
            g.place(p + Vec3::Y * 0.24, Quat::from_rotation_y(yaw), |g| {
                for k in 0..(l / 0.34) as usize {
                    // Clear of the legs at the far end.
                    if r.chance(0.75) && 0.34 * (k as f32) < l - 0.56 {
                        g.place(v3(-l * 0.5 + 0.28 + 0.34 * k as f32, 0.0, r.s() * 0.12), Quat::from_rotation_y(r.f() * TAU), |g| g.with(Affine3A::from_scale(Vec3::splat(1.5)), |g| vessel(g, &mut r)));
                    }
                }
            });
        }
    });
    let scales = v3(X0 + 0.75, 0.92, -8.6);
    b.solid("balance", Support::Rests, |g| g.place(scales, Quat::from_rotation_y(FRAC_PI_2), balance));
    let log = benches[0].0 + v3(-0.9, 0.92, 0.08);
    b.solid("log book", Support::Rests, |g| g.at(log, |g| props::open_book(g, 0.54, [0.16, 0.12, 0.10], 14)));
    b.interact(Interact::new("lab-log", "Read the log", Verb::Read("lab-log"), log + Vec3::Y * 0.05, 0.36, 2.5));
    b.interact(Interact::new("balance", "Look at the balance", Verb::Listen(&["One pan has a feather in it. The other has nothing, and is lower."]), scales + v3(0.1, 0.5, 0.0), 0.42, 2.4));
    b.ghost("feather", Support::Rests, |g| g.place(scales + v3(0.0, 0.410, 0.45), Quat::from_rotation_y(0.5), |g| {
        g.mat(Mat::Paper, [0.95, 0.94, 0.90]);
        g.sheet(6, 1, |i, j| { let t = i as f32 / 6.0; (v3(-0.09 + 0.18 * t, 0.004 + 0.02 * t * t, (j as f32 * 2.0 - 1.0) * 0.022 * (PI * (0.1 + 0.85 * t)).sin()), Vec3::Y, v2(t, j as f32)) });
    }));
    // A slate with the whole business drawn on it.
    let slate = facing(v3(-1.2 - 2.0, 2.05, -0.03), v3(0.0, 0.0, -1.0));
    b.solid("chalk board", Support::Fixed, |g| g.place(slate.p, slate.q, |g| {
        let (hw, hh) = (1.15, 0.80);
        g.mat(Mat::Slate, [0.17, 0.18, 0.19]);
        g.boxy(v3(-hw, -hh, -0.03), v3(hw, hh, 0.03));
        g.mat(Mat::Panel, shade(OAK, 0.9));
        for (a, e) in [(v3(-hw - 0.07, hh, -0.03), v3(hw + 0.07, hh + 0.07, 0.06)), (v3(-hw - 0.07, -hh - 0.07, -0.03), v3(hw + 0.07, -hh, 0.10)), (v3(-hw - 0.07, -hh, -0.03), v3(-hw, hh, 0.06)), (v3(hw, -hh, -0.03), v3(hw + 0.07, hh, 0.06))] {
            g.bevel(a, e, 0.012);
        }
        g.mat(Mat::Plaster, [0.86, 0.87, 0.85]);
        let mut line = |pts: &[(f32, f32)]| {
            for p in pts.windows(2) {
                let (a, b) = (v2(p[0].0, p[0].1), v2(p[1].0, p[1].1));
                let d = (b - a).normalize();
                let e = d.perp() * 0.0055;
                g.quad((a - e - d * 0.004).extend(0.0312), (b - e + d * 0.004).extend(0.0312), (b + e + d * 0.004).extend(0.0312), (a + e - d * 0.004).extend(0.0312));
            }
        };
        // The plate with three on it, the chain, the wheel and the gate going up.
        line(&[(-0.95, -0.42), (-0.15, -0.42), (-0.15, -0.50), (-0.95, -0.50), (-0.95, -0.42)]);
        for k in 0..3 {
            let x = -0.80 + 0.25 * k as f32;
            line(&[(x - 0.075, -0.41), (x - 0.075, -0.24), (x - 0.03, -0.19), (x + 0.03, -0.19), (x + 0.075, -0.24), (x + 0.075, -0.41)]);
            let ring: Vec<(f32, f32)> = (0..=8).map(|i| { let a = TAU * i as f32 / 8.0; (x + a.cos() * 0.035, -0.15 + a.sin() * 0.035) }).collect();
            line(&ring);
        }
        line(&[(-0.55, -0.50), (-0.55, -0.62), (0.28, -0.62), (0.28, 0.44)]);
        let wheel: Vec<(f32, f32)> = (0..=14).map(|i| { let a = TAU * i as f32 / 14.0; (0.40 + a.cos() * 0.12, 0.46 + a.sin() * 0.12) }).collect();
        line(&wheel);
        line(&[(0.52, 0.46), (0.52, 0.34), (0.52, 0.20)]);
        for k in 0..4 {
            let x = 0.32 + 0.133 * k as f32;
            line(&[(x, 0.18), (x, -0.22), (x + 0.02, -0.26)]);
        }
        for k in 0..3 {
            let y = 0.12 - 0.13 * k as f32;
            line(&[(0.30, y), (0.74, y)]);
        }
        line(&[(0.90, -0.30), (0.90, 0.10)]);
        line(&[(0.84, 0.02), (0.90, 0.11), (0.96, 0.02)]);
        line(&[(0.26, -0.50), (1.0, -0.50)]);
        // A sum, with the answer rubbed out.
        for k in 0..3 {
            let y = 0.62 - 0.10 * k as f32;
            line(&[(-0.92, y), (-0.84, y + 0.03), (-0.80, y - 0.02)]);
            line(&[(-0.74, y), (-0.55 + 0.05 * k as f32, y)]);
        }
        line(&[(-0.95, 0.33), (-0.45, 0.33)]);
    }));
    b.interact(Interact::new("chalk", "Look at the board", Verb::Listen(&["A drawing in chalk. Three weights sit on a plate, and a gate goes up. Under it is a sum, 50 and 50 and 50, and somebody has rubbed out the last one and put it back."]), slate.point(v3(0.0, 0.0, 0.04)), 0.8, 3.0));
    // Shelves of jars under the balcony, and crates that will do for weight too.
    b.solid("jar shelves", Support::Rests, |g| {
        for (k, y) in [0.10f32, 0.75, 1.40, 2.05, 2.70].into_iter().enumerate() {
            g.mat(Mat::Panel, shade(OAK, 0.9));
            g.bevel(v3(6.75, y - 0.04, -0.42), v3(9.45, y, -0.02), 0.008);
            if k == 4 {
                continue;
            }
            for i in 0..9 {
                if r.chance(0.8) {
                    g.place(v3(6.98 + 0.28 * i as f32, y, -0.22 + r.s() * 0.05), Quat::from_rotation_y(r.f() * TAU), |g| g.with(Affine3A::from_scale(Vec3::splat(1.25)), |g| vessel(g, &mut r)));
                }
            }
        }
        g.mat(Mat::Panel, shade(OAK, 1.0));
        for x in [6.72f32, 9.48] {
            g.bevel(v3(x - 0.03, 0.0, -0.44), v3(x + 0.03, 2.74, -0.01), 0.01);
        }
    });
    w.meshes.push(props::crate_box(0.52));
    let mesh = w.meshes.len() - 1;
    for (i, p) in [v3(8.7, 0.264, -5.1), v3(8.55, 0.264, -5.85), v3(8.66, 0.79, -5.45)].into_iter().enumerate() {
        w.bodies.push(BodyDef { id: ["lab-crate-1", "lab-crate-2", "lab-crate-3"][i], name: "crate", area: 0, pose: Iso::yaw(p, 0.1 * i as f32), half: Vec3::splat(0.26), mass: 18.0, mesh, sound: Mat::Wood });
    }
    b.ghost("laboratory papers", Support::Rests, |g| {
        let clear = |p: Vec2| (p - v2(PLATE.x, PLATE.z)).abs().max_element() > 1.5 && (p - v2(RING.x, RING.z)).length() > 1.2 && p.x > -2.0;
        stacks::litter(g, 91, 26, v2(-2.0, -11.6), v2(8.6, -1.6), 0.0, &clear);
    }).shadowless = true;
    // Lights on the walls. The one over the crates is out of reach from the top of them:
    // lower down it was a step to the coping, and over that is the stair.
    let mut lit = vec![];
    b.solid("laboratory sconces", Support::Fixed, |g| {
        for (p, n) in [
            (v3(1.75, 2.35, -0.02), Vec3::NEG_Z), (v3(X1 - 0.02, GY + 2.0, -1.2), Vec3::NEG_X), (v3(X1 - 0.02, 4.4, -7.0), Vec3::NEG_X), (v3(8.35, 2.3, -DEEP + 0.02), Vec3::Z), (v3(-0.45, 2.3, -DEEP + 0.02), Vec3::Z),
            (v3(SIDE - 0.32, 3.40, -6.6), Vec3::NEG_X), (v3(X0 + 0.02, 2.3, -6.15), Vec3::X), (v3(5.75, GY + 2.0, -0.02), Vec3::NEG_Z),
        ] {
            let at = facing(p, n);
            g.place(at.p, at.q, |g| lit.push(at.point(stacks::sconce(g))));
        }
    })
    .shadowless = true;
    for (k, p) in lit.into_iter().enumerate() {
        w.wicks.push(WickDef { part: None, id: format!("lab-sconce-{k}"), area: 0, pos: p, body: None, fuel: if k == 1 || k == 3 || k == 6 { Fuel::Lamp } else { Fuel::Candle }, lit: k != 4, shadow: k == 5 || k == 3, mesh: None });
    }
    // Copper over the long bench, piped from the stove and back.
    b.solid("copper drum", Support::Fixed, |g| {
        let copper: Tint = [0.74, 0.42, 0.29];
        let (x, y, z0, z1) = (X0 + 0.72, 3.45f32, -9.9f32, -7.3f32);
        g.mat(Mat::Bronze, copper);
        g.place(v3(x, y, z0), Quat::from_rotation_x(FRAC_PI_2), |g| {
            let l = z1 - z0;
            g.lathe(&[v2(0.0, -0.20), v2(0.28, -0.16), v2(0.46, -0.05), v2(0.53, 0.05), v2(0.56, 0.06), v2(0.56, 0.12), v2(0.53, 0.13), v2(0.53, l * 0.5 - 0.05), v2(0.56, l * 0.5 - 0.04), v2(0.56, l * 0.5 + 0.04), v2(0.53, l * 0.5 + 0.05), v2(0.53, l - 0.13), v2(0.56, l - 0.12), v2(0.56, l - 0.06), v2(0.53, l - 0.05), v2(0.46, l + 0.05), v2(0.28, l + 0.16), v2(0.0, l + 0.20)], 32);
        });
        g.mat(Mat::Iron, BLACK);
        for z in [z0 + 0.45, z1 - 0.45] {
            g.bevel(v3(X0 - 0.02, y - 0.62, z - 0.05), v3(x + 0.35, y - 0.52, z + 0.05), 0.01);
            g.bar(v3(X0, y - 1.15, z), v3(x + 0.25, y - 0.58, z), 0.03, 0.03, 8);
            let band: Vec<Vec3> = (0..=16).map(|i| { let a = PI * (1.0 + i as f32 / 16.0); v3(x + a.cos() * 0.57, y + a.sin() * 0.57, z) }).collect();
            g.sweep(&[v2(-0.03, -0.012), v2(0.03, -0.012), v2(0.03, 0.012), v2(-0.03, 0.012)], &band, Vec3::Z, false, true);
        }
        g.mat(Mat::Bronze, copper);
        let pipe = |g: &mut Geo, keys: &[Vec3], r: f32| {
            // Round the corners off.
            let mut p = vec![keys[0]];
            for k in 1..keys.len() - 1 {
                let (a, b, c) = (keys[k - 1], keys[k], keys[k + 1]);
                let (u, v) = ((a - b).normalize() * 0.18, (c - b).normalize() * 0.18);
                for i in 0..=5 {
                    let t = i as f32 / 5.0;
                    p.push((b + u).lerp(b, t).lerp(b.lerp(b + v, t), t));
                }
            }
            p.push(*keys.last().unwrap());
            g.sweep(&ngon(12, r, 0.0), &p, Vec3::new(0.31, 0.77, 0.55).normalize(), false, true);
            for q in [keys[0], *keys.last().unwrap()] {
                g.at(q, |g| g.with(Affine3A::from_scale(Vec3::splat(r * 1.7)), |g| figures::ball(g, 12)));
            }
        };
        pipe(g, &[v3(x, y + 0.50, z1 - 0.3), v3(x, 5.6, z1 - 0.3), v3(X0 + 0.30, 5.6, z1 - 0.3), v3(X0 + 0.30, 5.6, -5.0), v3(-3.6, 5.6, -5.0), v3(-3.6, 5.6, -4.35)], 0.055);
        pipe(g, &[v3(x + 0.1, y - 0.50, -8.9), v3(x + 0.1, 2.35, -8.9), v3(x + 0.1, 2.35, -9.6), v3(x + 0.1, 0.98, -9.6)], 0.035);
        pipe(g, &[v3(x - 0.1, y + 0.45, z0 + 0.5), v3(x - 0.1, 6.3, z0 + 0.5), v3(X0 + 0.22, 6.3, z0 + 0.5), v3(X0 + 0.22, 6.3, -13.75), v3(-1.45, 6.3, -13.75), v3(-1.45, 0.05, -13.75)], 0.045);
    });
    // Tongs, ladles and hooks by the stove.
    b.solid("tool rail", Support::Fixed, |g| {
        let at = facing(v3(X0 + 0.02, 2.0, -1.55), Vec3::X);
        g.place(at.p, at.q, |g| {
            g.mat(Mat::Iron, BLACK);
            g.bar(v3(-0.95, 0.0, 0.06), v3(0.95, 0.0, 0.06), 0.014, 0.014, 8);
            for x in [-0.9f32, 0.0, 0.9] {
                g.bar(v3(x, 0.0, -0.03), v3(x, 0.0, 0.06), 0.018, 0.012, 8);
            }
            for k in 0..8 {
                let x = -0.80 + 0.23 * k as f32;
                let l = 0.62 + 0.22 * ((k * 5) % 4) as f32 / 3.0;
                g.mat(Mat::Iron, shade(BLACK, 0.9 + 0.1 * (k % 3) as f32));
                g.bar(v3(x, 0.04, 0.076), v3(x, -l, 0.085), 0.009, 0.011, 7);
                match k % 3 {
                    0 => g.place(v3(x, -l, 0.10), Quat::from_rotation_x(0.5), |g| g.lathe(&[v2(0.0, -0.05), v2(0.04, -0.045), v2(0.065, -0.01), v2(0.060, -0.01), v2(0.036, -0.035), v2(0.0, -0.04)], 14)),
                    1 => {
                        let p: Vec<Vec3> = (0..=8).map(|i| { let a = PI * i as f32 / 8.0; v3(x + 0.04 - a.cos() * 0.04, -l - a.sin() * 0.05, 0.085) }).collect();
                        g.sweep(&ngon(6, 0.009, 0.0), &p, Vec3::Z, false, true);
                    }
                    _ => g.bevel(v3(x - 0.05, -l - 0.13, 0.076), v3(x + 0.05, -l, 0.094), 0.004),
                }
            }
        });
    });
    // Drawings, pinned up and added to.
    b.solid("drawings", Support::Fixed, |g| {
        for (i, (p, n, hw, hh)) in [
            (v3(3.35, 1.95, -0.012), Vec3::NEG_Z, 0.42f32, 0.55f32), (v3(4.40, 2.10, -0.012), Vec3::NEG_Z, 0.50, 0.38), (v3(5.35, 1.90, -0.012), Vec3::NEG_Z, 0.34, 0.46),
            (v3(2.35, 2.35, -DEEP + 0.012), Vec3::Z, 0.40, 0.55), (v3(6.9, 2.45, -DEEP + 0.012), Vec3::Z, 0.55, 0.42), (v3(5.75, 2.30, -DEEP + 0.012), Vec3::Z, 0.34, 0.48),
        ].into_iter().enumerate() {
            let at = facing(p, n);
            g.place(at.p, at.q * Quat::from_rotation_z(0.02 * (i as f32 * 2.3).sin()), |g| {
                g.mat(Mat::Paper, shade([0.86, 0.79, 0.64], 0.9 + 0.04 * (i % 4) as f32));
                g.boxy(v3(-hw, -hh, -0.004), v3(hw, hh, 0.003));
                g.mat(Mat::Ash, [0.20, 0.15, 0.13]);
                let mut stroke = |a: Vec2, b: Vec2, w: f32| {
                    let e = (b - a).normalize_or(Vec2::X).perp() * w;
                    g.quad((a - e).extend(0.0036), (b - e).extend(0.0036), (b + e).extend(0.0036), (a + e).extend(0.0036));
                };
                let m = hw.min(hh);
                for (r, k) in [(0.78f32, 40usize), (0.56, 32), (0.20, 16)] {
                    for q in 0..k {
                        let (a, b) = (TAU * q as f32 / k as f32, TAU * (q + 1) as f32 / k as f32);
                        stroke(Vec2::from_angle(a) * m * r, Vec2::from_angle(b) * m * r, 0.0022);
                    }
                }
                for q in 0..5 + i {
                    let a = TAU * q as f32 / (5 + i) as f32 + 0.3;
                    stroke(Vec2::from_angle(a) * m * 0.20, Vec2::from_angle(a) * m * 0.78, 0.0018);
                    stroke(Vec2::from_angle(a) * m * 0.78, Vec2::from_angle(a + 0.9) * m * 0.56, 0.0014);
                }
                for q in 0..4 {
                    let y = -hh * 0.84 + 0.030 * q as f32;
                    stroke(v2(-hw * 0.8, y), v2(hw * (0.2 + 0.15 * ((q * 3 + i) % 4) as f32), y), 0.0020);
                }
                g.mat(Mat::Iron, BLACK);
                for (x, y) in [(-1.0f32, 1.0f32), (1.0, 1.0)] {
                    g.at(v3(x * (hw - 0.025), y * (hh - 0.025), 0.004), |g| g.with(Affine3A::from_scale(Vec3::splat(0.009)), |g| figures::ball(g, 8)));
                }
            });
        }
    });
    super::nods::pot(b, v3(-4.25, 0.0, -5.95));
    super::nods::cast_skin(b, v3(X0 + 0.30, 5.6, -5.62));
    // Something that hangs, for the room to have a top to it.
    b.solid("hanging things", Support::Hangs, |g| {
        for (i, (x, z)) in [(-1.0f32, -9.8f32), (0.3, -9.8), (5.0, -4.2), (6.1, -4.2), (3.9, -12.6)].into_iter().enumerate() {
            let top = HIGH - 0.40;
            g.mat(Mat::Iron, BLACK);
            g.at(v3(x, HIGH - 0.44, z), |g| g.lathe(&[v2(0.0, -0.04), v2(0.03, -0.03), v2(0.03, 0.0), v2(0.07, 0.01), v2(0.07, 0.03), v2(0.0, 0.03)], 12));
            let y = 6.2 + 0.35 * (i % 3) as f32;
            g.mat(Mat::Iron, BLACK);
            gothic::chain(g, v3(x, y + 0.42, z), v3(x, top, z), 0.0, 0.12);
            let q = 0.22 + 0.05 * (i % 2) as f32;
            g.mat(Mat::Bronze, [[0.55, 0.42, 0.28], [0.35, 0.44, 0.42], [0.60, 0.36, 0.24]][i % 3]);
            g.at(v3(x, y, z), |g| {
                g.with(Affine3A::from_scale(Vec3::splat(q)), |g| figures::ball(g, 18));
                g.lathe(&[v2(q * 1.25, -0.01), v2(q * 1.32, 0.0), v2(q * 1.25, 0.01), v2(q * 1.25, -0.01)], 28);
                for e in 0..4 {
                    let d = Vec2::from_angle(FRAC_PI_2 * e as f32 + 0.4);
                    g.bar(v3(d.x * q * 0.95, 0.0, d.y * q * 0.95), v3(d.x * q * 1.27, 0.0, d.y * q * 1.27), 0.006, 0.006, 6);
                }
                g.lathe(&[v2(0.0, q * 0.95), v2(0.03, q * 1.0), v2(0.02, 0.36), v2(0.035, 0.40), v2(0.0, 0.44)], 10);
            });
        }
    });
}

pub fn build() -> World {
    let mut w = World { name: "laboratory", ..Default::default() };
    let mut b = AreaBuilder::new("laboratory", "The Laboratory");
    b.a.env = Env {
        sky: true,
        zenith: v3(0.34, 0.44, 0.62) * 1.2,
        horizon: v3(0.52, 0.60, 0.72) * 1.2,
        exposure: 3.5,
        ambient_up: v3(0.050, 0.060, 0.078),
        ambient_down: v3(0.036, 0.036, 0.040),
        mist: v3(0.030, 0.032, 0.036),
        mist_density: 0.0022,
        mist_height: 30.0,
        echo: 0.45,
        weather: 0.15,
        motes: 0.9,
        ..Default::default()
    };
    b.a.probes = Some((v3(X0 + 0.3, 0.3, -DEEP + 0.3), v3(X1 - 0.3, HIGH - 0.4, -0.3), 1.7));
    shell(&mut b);
    weighing(&mut w, &mut b);
    lesson(&mut b);
    furniture(&mut w, &mut b);
    b.portal("library", Iso::yaw(Vec3::ZERO, PI), LAMP_DOOR);
    b.portal("gallery", Iso::yaw(v3(UPPER, GY, 0.0), PI), UPPER_DOOR);
    b.opening("laboratory door", &[v3(0.0, 0.0, -2.8), v3(0.0, 0.0, -0.3), v3(0.0, 0.0, 2.4)]);
    b.opening("under the gallery gate", &[v3(7.6, 0.0, -12.2), v3(GATE_X, 0.0, -12.5), v3(GATE_X, 0.0, -11.6), v3(GATE_X, GY, EDGE + 0.7), v3(UPPER, GY, -1.2), v3(UPPER, GY, 1.6)]);
    b.a.spawn = Iso::yaw(v3(0.0, 0.0, -1.6), 0.0);
    b.a.floor = -6.0;
    b.a.triggers.push(Trigger { id: "laboratory", center: v3(0.0, 1.5, -1.6), half: v3(2.0, 2.0, 1.4), text: "It smells of hot brick and vinegar. The stove is going, and nobody is minding it.", checkpoint: true });
    w.echoes.push(Echo { id: "fenn", area: 0, pos: PLATE + v3(0.0, 1.4, 0.0), lines: &[
        "\"Stand on it, Tibb. Only to see.\"",
        "\"Look at that. Up like a curtain.\"",
        "\"He'd like you to stay on it a while. He says he's timing something.\"",
        "\"No, he didn't say what.\"",
    ] });
    w.circles.push(Circle {
        id: "ring-manus",
        area: 0,
        pos: RING,
        art: Art::Manus,
        text: "primer-manus",
        thoughts: &[
            "Your hands are in your lap. You leave them there.",
            "There is an iron over by the wall. It is cold, and one side has been worn smooth by people giving up.",
            "It comes to you that you know this, and that you are four yards away.",
            "You take hold.",
        ],
    });
    w.areas.push(b.finish());
    w
}
