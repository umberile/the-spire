//! The hotel's chapel. The pews are on the walls and the font is on the
//! ceiling, and everybody who comes in is on the wrong side of it.

use super::fittings::*;
use crate::geo::*;
use crate::level::*;
use crate::places::gothic::{self, shade, Tint};
use crate::places::stacks::OAK;
use crate::places::vestibule::part;
use crate::places::{ascent, props};
use crate::world::World;
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Half as wide as it is, and it is as high as it is wide.
const H: f32 = 4.5;
const LONG: f32 = 14.0;
const T: f32 = 0.17;
const CROSS: f32 = 3.1;
const FONT: f32 = 9.0;
const STONE: Tint = [0.80, 0.77, 0.71];

/// One of its four sides, seen by somebody standing on it at `z` and looking
/// towards the window: floor, left wall, ceiling, right wall.
fn on(k: usize, z: f32) -> Iso {
    let a = FRAC_PI_2 * k as f32;
    let up = v3(a.sin(), a.cos(), 0.0);
    Iso::new(v3(0.0, H, z) - up * H, Quat::from_mat3(&Mat3::from_cols(up.cross(Vec3::Z), up, Vec3::Z)))
}

fn pew(g: &mut Geo, w: f32) {
    let c = shade(OAK, 0.72);
    let h = w * 0.5;
    g.mat(Mat::Panel, c);
    g.bevel(v3(-h, 0.42, -0.20), v3(h, 0.465, 0.20), 0.010);
    g.place(v3(0.0, 0.44, -0.20), Quat::from_rotation_x(-0.10), |g| {
        g.bevel(v3(-h, 0.0, -0.030), v3(h, 0.50, 0.010), 0.008);
        g.bevel(v3(-h, 0.48, -0.045), v3(h, 0.53, 0.025), 0.012);
    });
    for s in [-1.0f32, 1.0] {
        let x = s * (h + 0.02);
        g.bevel(v3(x - 0.035, 0.0, -0.27), v3(x + 0.035, 0.90, 0.24), 0.012);
        g.bevel(v3(x - 0.050, 0.88, -0.29), v3(x + 0.050, 0.95, 0.26), 0.014);
        g.bevel(v3(x - 0.045, 0.0, -0.29), v3(x + 0.045, 0.09, 0.26), 0.010);
    }
    // A shelf for books behind, a rail to kneel at, and somebody's hassock.
    g.bevel(v3(-h, 0.68, -0.42), v3(h, 0.70, -0.24), 0.004);
    g.mat(Mat::Leather, [0.24, 0.07, 0.07]);
    for x in [-0.6f32, 0.7] {
        g.bevel(v3(x * h - 0.17, 0.004, 0.30), v3(x * h + 0.17, 0.12, 0.50), 0.030);
    }
    for (x, t) in [(-0.55f32, [0.30f32, 0.09, 0.09]), (0.1, [0.10, 0.12, 0.22]), (0.62, [0.30, 0.09, 0.09])] {
        g.mat(Mat::Leather, t);
        g.boxy(v3(x * h - 0.055, 0.70, -0.40), v3(x * h + 0.055, 0.728, -0.26));
    }
}

fn font(g: &mut Geo) {
    g.mat(Mat::Marble, [0.86, 0.83, 0.78]);
    let eight = |r0: f32, r1: f32, y0: f32, y1: f32, g: &mut Geo| {
        let ring = |r: f32| -> Vec<Vec2> { ngon(8, r, PI / 8.0) };
        let (a, c) = (ring(r0), ring(r1));
        for i in 0..8 {
            let j = (i + 1) % 8;
            g.quad(v3(a[j].x, y0, a[j].y), v3(a[i].x, y0, a[i].y), v3(c[i].x, y1, c[i].y), v3(c[j].x, y1, c[j].y));
        }
    };
    let flat = |r0: f32, r1: f32, y: f32, g: &mut Geo| {
        let (a, c) = (ngon(8, r0, PI / 8.0), ngon(8, r1, PI / 8.0));
        for i in 0..8 {
            let j = (i + 1) % 8;
            g.quad(v3(a[j].x, y, a[j].y), v3(a[i].x, y, a[i].y), v3(c[i].x, y, c[i].y), v3(c[j].x, y, c[j].y));
        }
    };
    for (r0, r1, y0, y1) in [(0.78f32, 0.78f32, 0.0f32, 0.12f32), (0.60, 0.60, 0.12, 0.24), (0.30, 0.24, 0.24, 0.34), (0.24, 0.24, 0.34, 0.56), (0.24, 0.52, 0.56, 0.74), (0.52, 0.56, 0.74, 1.00)] {
        eight(r0, r1, y0, y1, g);
    }
    flat(0.78, 0.60, 0.12, g);
    flat(0.60, 0.30, 0.24, g);
    flat(0.56, 0.44, 1.00, g);
    eight(0.44, 0.36, 1.00, 0.80, g);
    // Water, which has stayed where it was put.
    g.mat(Mat::Gilt, [0.20, 0.27, 0.31]);
    let c = ngon(8, 0.425, PI / 8.0);
    for i in 0..8 {
        let j = (i + 1) % 8;
        g.tri(v3(0.0, 0.955, 0.0), v3(c[j].x, 0.955, c[j].y), v3(c[i].x, 0.955, c[i].y));
    }
    g.mat(Mat::Gilt, props::BRASS);
    for k in 0..8 {
        let a = TAU * k as f32 / 8.0;
        g.place(v3(0.505 * a.sin(), 0.87, 0.505 * a.cos()), Quat::from_rotation_y(a), |g| g.at(v3(0.0, 0.0, 0.004), |g| {
            g.bevel(v3(-0.05, -0.008, -0.01), v3(0.05, 0.008, 0.012), 0.003);
            g.bevel(v3(-0.008, -0.05, -0.01), v3(0.008, 0.05, 0.012), 0.003);
        }));
    }
}

pub fn build() -> World {
    let mut w = World { name: "chapel", ..Default::default() };
    let mut b = AreaBuilder::new("chapel", "The Chapel");
    b.a.env = Env { ambient_up: v3(0.050, 0.052, 0.062), ambient_down: v3(0.036, 0.034, 0.036), exposure: 2.6, echo: 0.72, motes: 0.5, ..Default::default() };
    b.a.probes = Some((v3(-H + 0.4, 0.4, T + 0.4), v3(H - 0.4, 2.0 * H - 0.4, LONG - 0.4), 1.6));
    let (lo, hi) = (v3(-H, 0.0, T), v3(H, 2.0 * H, LONG));
    let r = 2.7;
    b.ghost("chapel shell", Support::Shell, |g| {
        g.mat(Mat::Ashlar, STONE);
        shell(g, lo, hi, T, [&[Hole { x: 0.0, w: DW + 0.02, sill: 0.0, spring: DH + 0.01, rise: 0.0 }], &[], &[Hole { x: 0.0, w: r * 2.0, sill: H - r, spring: H + r, rise: 0.0 }], &[]]);
    })
    .solid = true;
    b.solid("chapel ribs", Support::Fixed, |g| {
        // Four sides, all alike, so that none of them is the floor.
        for z in [T + 0.10, 4.75, 10.9, LONG - 0.12] {
            let n = 8;
            let c = 1.15;
            let mut p = vec![];
            for k in 0..4 {
                let a = FRAC_PI_2 * k as f32;
                for i in 0..=n {
                    let t = a + FRAC_PI_2 * i as f32 / n as f32;
                    let o = v2((a + PI / 4.0).cos().signum(), (a + PI / 4.0).sin().signum()) * (H - c);
                    p.push(v3(o.x + c * t.cos(), H + o.y + c * t.sin(), z));
                }
            }
            g.mat(Mat::Carved, STONE);
            g.sweep(&[v2(-0.02, -0.16), v2(0.02, -0.16), v2(0.02, 0.16), v2(-0.02, 0.16)].map(|q| v2(q.x, q.y)), &p, Vec3::Z, true, false);
            // And stone behind it, out to the corners.
            for k in 0..4 {
                let a = FRAC_PI_2 * k as f32;
                let s = v2((a + PI / 4.0).cos().signum(), (a + PI / 4.0).sin().signum());
                let corner = v3(s.x * H, H + s.y * H, 0.0);
                let first = k * (n + 1);
                g.mat(Mat::Ashlar, STONE);
                for i in 0..n {
                    let (u, v) = (p[first + i], p[first + i + 1]);
                    let q = |v: Vec3, e: f32| v3(v.x, v.y, z + e);
                    g.tri(q(corner, 0.15), q(v, 0.15), q(u, 0.15));
                    g.tri(q(corner, -0.15), q(u, -0.15), q(v, -0.15));
                }
            }
        }
        // The cornice, if that is what it is, along all four edges.
        g.mat(Mat::Carved, shade(STONE, 0.95));
        for (x, y) in [(-1.0f32, 0.0f32), (1.0, 0.0), (1.0, 2.0), (-1.0, 2.0)] {
            let (cx, cy) = (x * H, y * H);
            let (dx, dy) = (-x * 0.16, (1.0 - y) * 0.16);
            let (a, c) = (v3(cx.min(cx + dx), cy.min(cy + dy), T), v3(cx.max(cx + dx), cy.max(cy + dy), LONG));
            g.bevel(a, c, 0.05);
        }
    });
    b.solid("chapel window", Support::Fixed, |g| {
        // The wheel, in the one wall that could not be a floor.
        // Its stone is let into the wall, a finger proud, with a moulding round.
        let deep = 0.5;
        let face = LONG - 0.02;
        g.place(v3(0.0, H, face + deep * 0.5), Quat::from_rotation_y(PI), |g| gothic::rose(g, r, deep, shade(STONE, 0.92)));
        g.place(v3(0.0, H, LONG), Quat::from_rotation_y(PI), |g| {
            g.mat(Mat::Carved, STONE);
            let e = r + 0.07;
            g.sweep(&[v2(-0.10, -0.02), v2(0.11, -0.02), v2(0.11, 0.03), v2(0.07, 0.05), v2(0.05, 0.10), v2(-0.02, 0.12), v2(-0.06, 0.07), v2(-0.10, 0.05)], &[v3(-e, -e, 0.0), v3(e, -e, 0.0), v3(e, e, 0.0), v3(-e, e, 0.0)], Vec3::Z, true, false);
        });
        let p = Pane { pose: Iso::yaw(v3(0.0, H, face + deep * 0.5 + 0.05), PI), half: Vec2::splat(r) };
        let half = Hole { x: 0.0, w: r * 2.0, sill: -0.001, spring: 0.0, rise: 1.0 };
        gothic::glaze(g, &p, &[(Vec2::ZERO, half)]);
        g.with(Affine3A::from_translation(p.pose.p) * Affine3A::from_rotation_z(PI) * Affine3A::from_translation(-p.pose.p), |g| gothic::glaze(g, &p, &[(Vec2::ZERO, half)]));
    });
    b.solid("chapel paving", Support::Rests, |g| {
        g.mat(Mat::Tile, [0.86, 0.84, 0.82]);
        for j in 0..7 {
            let (a, c) = (T + (LONG - T) * j as f32 / 7.0, T + (LONG - T) * (j + 1) as f32 / 7.0);
            g.quad(v3(-H, 0.004, c), v3(H, 0.004, c), v3(H, 0.004, a), v3(-H, 0.004, a));
        }
    });
    // One carpet, all the way round.
    b.solid("carpet all the way round", Support::Fixed, |g| for k in 0..4 {
        let at = on(k, CROSS);
        g.place(at.p, at.q * Quat::from_rotation_y(FRAC_PI_2), |g| ascent::carpet(g, v2(-0.75, -H + 0.17), v2(0.75, H - 0.17), 0.013, None));
    });
    for (k, name) in ["plate in the floor", "plate in the left wall", "plate in the ceiling", "plate in the right wall"].into_iter().enumerate() {
        let at = on(k, CROSS);
        plate_at(&mut w, &mut b, 0, name, Iso::new(at.point(Vec3::Y * 0.002), at.q * Quat::from_rotation_x(-FRAC_PI_2)), 0.62);
    }
    // Pews, on the two walls. Hymn numbers, where they would want them.
    for (k, name) in [(1usize, "pews on the left"), (3, "pews on the right")] {
        b.solid(name, Support::Fixed, |g| for row in 0..5 {
            for s in [-1.0f32, 1.0] {
                let at = on(k, 5.75 + 1.12 * row as f32);
                let p = at.point(v3(s * 2.45, 0.0, 0.0));
                g.place(p, at.q, |g| pew(g, 2.55));
            }
        });
    }
    b.solid("font", Support::Hangs, |g| {
        let at = on(2, FONT);
        g.place(at.p, at.q, font);
    });
    // The hotel's own books, and somewhere to read one.
    let stand = Iso::yaw(v3(-1.55, 0.004, FONT + 0.35), 0.75 + PI * 0.5);
    b.solid("gravitas lectern", Support::Rests, |g| g.place(stand.p, stand.q, props::lectern));
    b.solid("gravitas primer", Support::Rests, |g| g.place(stand.point(props::LECTERN_TOP), stand.q * Quat::from_rotation_x(props::LECTERN_TIP), |g| props::open_book(g, 0.52, [0.16, 0.20, 0.30], 13)));
    b.interact(Interact::new("primer-gravitas", "Read the primer", Verb::Read("primer-gravitas"), stand.point(props::LECTERN_TOP + Vec3::Y * 0.05), 0.36, 2.4));
    let ring = v3(0.45, 0.004, FONT);
    b.solid("gravitas ring", Support::Rests, |g| g.at(ring, |g| gothic::learning_ring(g, 1.05)));
    b.interact(Interact::new("ring-gravitas", "Sit in the ring", Verb::Sit("ring-gravitas"), ring + Vec3::Y * 0.02, 0.62, 3.0));
    w.circles.push(Circle {
        id: "ring-gravitas",
        area: 0,
        pos: ring,
        art: Art::Gravitas,
        text: "primer-gravitas",
        thoughts: &[
            "There is water over your head. It is level. It has been level all this time.",
            "Something has hold of you by the soles of the feet, and has had since you were born.",
            "It is only leaning. You could lean on something else.",
            "The slate in the ceiling is a long way down.",
        ],
    });
    let board = Iso::yaw(v3(2.2, 1.95, T + 0.004), 0.0);
    b.solid("hymn board", Support::Fixed, |g| g.place(board.p, board.q, |g| {
        g.mat(Mat::Panel, shade(OAK, 0.6));
        g.bevel(v3(-0.30, -0.42, 0.0), v3(0.30, 0.38, 0.030), 0.010);
        g.taper(&[v2(-0.34, 0.0), v2(0.34, 0.0), v2(0.34, 0.05), v2(-0.34, 0.05)], 0.38, 0.52, 0.3, Vec2::ZERO);
        g.mat(SMOOTH, [0.93, 0.91, 0.84]);
        for y in [-0.27f32, -0.03, 0.21] {
            g.boxy(v3(-0.23, y - 0.085, 0.028), v3(0.23, y + 0.085, 0.034));
        }
    }));
    for (y, text) in [(0.21f32, "712"), (-0.03, "712"), (-0.27, "ALL SIT")] {
        b.a.signs.push(Sign { text, pose: Iso::new(board.point(v3(0.0, y, 0.0352)), board.q), w: 0.43, h: 0.15, size: if text.len() > 3 { 0.085 } else { 0.13 }, ink: [0.10, 0.06, 0.05], ..Default::default() });
    }
    b.interact(Interact::new("hymn-board", "Look at the board", Verb::Listen(&["Two hymns, and they are the same hymn. Then ALL SIT. You look for somewhere."]), board.point(v3(0.0, 0.0, 0.04)), 0.40, 3.0));
    b.interact(Interact::new("look-font", "Look up at the font", Verb::Listen(&[
        "A stone font, standing on the ceiling, full to the brim. It has not dripped. There is something at the bottom of it, which is to say the top.",
        "The water in it is salt. You can smell it from down here.",
    ]), on(2, FONT).point(Vec3::Y * 0.8), 0.6, 9.0).until("exchange-key"));
    w.echoes.push(Echo { id: "congregation", area: 0, pos: v3(0.0, H, 8.0), lines: &[
        "\"All rise.\"",
        "\"Which way?\"",
        "\"The collection plate went past me, and it is still going.\"",
        "\"Hold on to your hats at the amen.\"",
    ] });

    // The key, at the bottom of the font.
    let mut g = Geo::default();
    g.mat(Mat::Gilt, [0.40, 0.62, 0.52]);
    g.place(Vec3::ZERO, Quat::from_rotation_z(0.0), |g| g.with(Affine3A::from_scale(Vec3::splat(1.5)), |g| {
        let bow: Vec<Vec3> = (0..14).map(|k| { let a = TAU * k as f32 / 14.0; v3(0.022 * a.cos(), 0.0, -0.075 + 0.022 * a.sin()) }).collect();
        g.sweep(&ngon(6, 0.005, 0.0), &bow, Vec3::Y, true, false);
        g.bar(v3(0.0, 0.0, -0.053), v3(0.0, 0.0, 0.045), 0.0055, 0.0055, 7);
        g.boxy(v3(0.0, -0.003, 0.018), v3(0.026, 0.003, 0.042));
        g.boxy(v3(0.0, -0.003, -0.010), v3(0.018, 0.003, 0.002));
    }));
    let at = on(2, FONT);
    let key = Iso::new(at.point(v3(0.05, 0.966, 0.03)), at.q * Quat::from_rotation_y(0.6));
    let me = part(&mut w, "wet-key", 0, key, g.mesh, Motion::Here, Drive::While("", "exchange-key"), 1.0, Noise::None);
    w.parts[me].solid = false;
    b.interact(Interact::new("wet-key", "Take the key", Verb::Set("exchange-key"), key.p, 0.24, 1.9).until("exchange-key"));
    w.rules.push(Rule { flag: "took-key", when: vec![When::Flag("exchange-key")], text: "A brass key, gone green, with EXCHANGE on the tag. You dry it on your sleeve. You dry it again.", keeps: true });

    // Lamps, one to a side. Nobody has said which way a flame should point.
    let mut lit = vec![];
    b.solid("chapel door frame", Support::Fixed, |g| g.place(v3(0.0, 0.0, T), Quat::IDENTITY, |g| casing(g, DARK)));
    b.solid("chapel lamps", Support::Fixed, |g| {
        for x in [-2.6f32, 3.4] {
            let at = Iso::yaw(v3(x, 1.95, T), 0.0);
            g.place(at.p, at.q, |g| lit.push(at.point(wall_lamp(g))));
        }
    })
    .shadowless = true;
    for (n, p) in lit.into_iter().enumerate() {
        w.wicks.push(WickDef { part: None, id: format!("chapel-{n}"), area: 0, pos: p, body: None, fuel: Fuel::Lamp, lit: true, shadow: n == 0, mesh: None });
    }
    b.a.lights.push(Light { pos: v3(0.0, H, LONG - 3.6), color: v3(0.72, 0.80, 1.0) * 6.0, radius: 14.0, shadow: true, flicker: 0.0 });
    b.a.lights.push(Light { pos: v3(0.0, H + 1.8, 5.4), color: v3(0.95, 0.86, 0.74) * 2.2, radius: 9.0, shadow: false, flicker: 0.0 });

    b.portal("well", Iso::ID, DOORWAY);
    b.opening("into the chapel", &[v3(0.0, 0.0, -1.0), v3(0.0, 0.0, 1.2), v3(0.2, 0.0, 7.4), v3(2.0, 0.0, 12.6)]);
    b.opening_up("along the ceiling", Vec3::NEG_Y, &[v3(0.0, 2.0 * H, CROSS), v3(0.0, 2.0 * H, FONT - 1.3)]);
    b.opening_up("between the pews on the left", Vec3::X, &[v3(-H, H, CROSS), v3(-H, H, 12.0)]);
    b.opening_up("between the pews on the right", Vec3::NEG_X, &[v3(H, H, CROSS), v3(H, H, 12.0)]);
    b.a.triggers.push(Trigger { id: "chapel", center: v3(0.0, 1.0, 1.6), half: v3(2.5, 1.6, 1.4), text: "The congregation would have been sitting on the walls.", checkpoint: true });
    b.a.triggers.push(Trigger { id: "chapel-ceiling", center: v3(0.0, 2.0 * H - 1.0, 5.0), half: v3(3.0, 1.2, 4.0), text: "You land as if you had stepped off a kerb. The door you came in by is up there, on the ceiling.", checkpoint: true });
    b.a.spawn = Iso::yaw(v3(0.0, 0.02, 1.2), PI);
    b.a.floor = -8.0;
    w.areas.push(b.finish());
    w
}
