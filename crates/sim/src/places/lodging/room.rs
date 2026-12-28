//! Room 712, twice: the evening you go into it from the landing, and the
//! morning you wake up in, whose door opens on somewhere else.

use super::fittings::*;
use crate::geo::*;
use crate::level::*;
use crate::places::gothic::{shade, Tint};
use crate::places::stacks::OAK;
use crate::places::{ascent, figures, props};
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The inside of it. The door is at the origin, in the wall at -z.
const LO: Vec3 = Vec3::new(-1.6, 0.0, DEEP);
const HI: Vec3 = Vec3::new(3.6, 3.0, 5.75);
const MID: f32 = (LO.x + HI.x) * 0.5;
/// The window, by where its middle is along x.
const WX: f32 = 1.45;
const WINDOW: Hole = Hole { x: MID - WX, w: 1.5, sill: 0.72, spring: 2.44, rise: 0.0 };
const PAPER: Tint = [0.46, 0.58, 0.49];
const PAINT: Tint = [0.88, 0.85, 0.77];
const QUILT: Tint = [0.50, 0.135, 0.12];
/// Middle of the bed.
const BED: Vec3 = Vec3::new(2.40, 0.0, 3.05);
const TABLE: Vec3 = Vec3::new(0.10, 0.0, 4.62);

fn on(wall: usize, along: f32, y: f32) -> Iso {
    // Walls at -z, +x, +z and -x, by the world's own x or z.
    match wall {
        0 => Iso::new(v3(along, y, LO.z), Quat::IDENTITY),
        1 => Iso::new(v3(HI.x, y, along), Quat::from_rotation_y(-FRAC_PI_2)),
        2 => Iso::new(v3(along, y, HI.z), Quat::from_rotation_y(PI)),
        _ => Iso::new(v3(LO.x, y, along), Quat::from_rotation_y(FRAC_PI_2)),
    }
}

fn wardrobe(g: &mut Geo) {
    let c = shade(OAK, 0.60);
    let (w, d, h) = (0.62f32, 0.29f32, 2.12f32);
    g.mat(Mat::Panel, c);
    g.bevel(v3(-w - 0.03, 0.0, -d), v3(w + 0.03, 0.16, d + 0.03), 0.012);
    g.bevel(v3(-w - 0.05, h, -d), v3(w + 0.05, h + 0.09, d + 0.06), 0.022);
    g.bevel(v3(-w - 0.08, h + 0.08, -d), v3(w + 0.08, h + 0.13, d + 0.09), 0.018);
    for s in [-1.0f32, 1.0] {
        g.bevel(v3((s * w).min(s * (w - 0.035)), 0.14, -d), v3((s * w).max(s * (w - 0.035)), h + 0.02, d), 0.006);
    }
    g.mat(Mat::Panel, shade(c, 0.6));
    g.boxy(v3(-w + 0.01, 0.14, -d + 0.003), v3(w - 0.01, h + 0.01, -d + 0.02));
    g.boxy(v3(-w + 0.01, 0.14, -d + 0.003), v3(w - 0.01, 0.17, d - 0.02));
    // One door shut, one standing open.
    let door = |g: &mut Geo| {
        g.mat(Mat::Panel, shade(c, 1.12));
        g.bevel(v3(0.0, 0.17, -0.022), v3(w - 0.004, h - 0.004, 0.0), 0.005);
        for (a, b) in [(0.24, 0.78), (0.86, 1.98)] {
            g.bevel(v3(0.075, a, -0.004), v3(w - 0.08, b, 0.012), 0.014);
        }
        g.mat(Mat::Gilt, props::BRASS);
        g.at(v3(w - 0.045, 1.02, 0.018), |g| g.with(Affine3A::from_scale(Vec3::splat(0.017)), |g| figures::ball(g, 10)));
    };
    g.at(v3(-w + 0.002, 0.0, d + 0.022), door);
    g.with(Affine3A::from_scale_rotation_translation(v3(-1.0, 1.0, 1.0), Quat::from_rotation_y(1.75), v3(w - 0.002, 0.0, d + 0.022)), door);
    // A rail, two hangers, and a coat on one of them.
    g.mat(Mat::Gilt, shade(props::BRASS, 0.8));
    g.bar(v3(-w + 0.03, 1.92, 0.0), v3(w - 0.03, 1.92, 0.0), 0.012, 0.012, 8);
    for x in [0.08f32, 0.34] {
        g.mat(Mat::Iron, [0.35, 0.34, 0.33]);
        g.bar(v3(x, 1.935, 0.0), v3(x, 1.87, 0.0), 0.003, 0.003, 5);
        g.mat(Mat::Wood, [0.62, 0.47, 0.30]);
        for s in [-1.0f32, 1.0] {
            g.bar(v3(x, 1.875, 0.0), v3(x, 1.825, s * 0.20), 0.009, 0.008, 6);
        }
    }
    g.mat(Mat::Cloth, [0.24, 0.25, 0.22]);
    g.place(v3(0.34, 1.885, 0.0), Quat::from_rotation_y(FRAC_PI_2), |g| {
        let first = g.mesh.verts.len();
        g.add_dyed(&props::coat(2.3, 1.10));
        for v in &mut g.mesh.verts[first..] {
            v.mat = Mat::Cloth as u32;
        }
    });
}

fn washstand(g: &mut Geo) {
    let c = shade(OAK, 0.72);
    g.mat(Mat::Panel, c);
    for s in [-1.0f32, 1.0] {
        for t in [-1.0f32, 1.0] {
            g.bar(v3(s * 0.33, 0.0, t * 0.17), v3(s * 0.33, 0.74, t * 0.17), 0.013, 0.022, 9);
        }
    }
    g.bevel(v3(-0.36, 0.58, -0.20), v3(0.36, 0.73, 0.20), 0.008);
    g.bevel(v3(-0.36, 0.20, -0.20), v3(0.36, 0.225, 0.20), 0.006);
    g.mat(Mat::Marble, [0.84, 0.82, 0.80]);
    g.bevel(v3(-0.39, 0.73, -0.21), v3(0.39, 0.765, 0.225), 0.008);
    g.bevel(v3(-0.39, 0.765, -0.21), v3(0.39, 0.93, -0.185), 0.008);
    // Basin and jug.
    let blue = [0.84, 0.89, 0.93];
    g.mat(Mat::Marble, blue);
    g.at(v3(-0.09, 0.765, 0.01), |g| g.lathe(&[v2(0.0, 0.0), v2(0.075, 0.0), v2(0.080, 0.012), v2(0.140, 0.055), v2(0.172, 0.105), v2(0.180, 0.112), v2(0.170, 0.110), v2(0.134, 0.062), v2(0.072, 0.020), v2(0.0, 0.016)], 38));
    g.at(v3(-0.09, 0.777, -0.005), |g| {
        g.lathe(&[v2(0.0, 0.005), v2(0.050, 0.005), v2(0.054, 0.015), v2(0.088, 0.095), v2(0.082, 0.165), v2(0.046, 0.235), v2(0.056, 0.285), v2(0.050, 0.285), v2(0.040, 0.235), v2(0.0, 0.22)], 30);
        let p: Vec<Vec3> = (0..=8).map(|i| { let a = -0.9 + 2.4 * i as f32 / 8.0; v3(0.055 + 0.065 * a.cos(), 0.20 + 0.075 * a.sin(), 0.0) }).collect();
        g.sweep(&ngon(7, 0.008, 0.0), &p, Vec3::Z, false, true);
    });
    // Towels, folded, and a cake of soap nobody has used.
    for k in 0..3 {
        g.mat(LINEN, shade(WHITE, 0.97 + 0.03 * k as f32));
        g.bevel(v3(0.12, 0.767 + 0.034 * k as f32, -0.12), v3(0.345 - 0.012 * k as f32, 0.799 + 0.034 * k as f32, 0.15), 0.014);
    }
    g.mat(Mat::Wax, [0.72, 0.80, 0.62]);
    g.with(Affine3A::from_translation(v3(0.235, 0.880, 0.02)) * Affine3A::from_scale(v3(0.036, 0.012, 0.024)), |g| figures::ball(g, 12));
}

/// The harbour, with its boats sitting on the bottom.
fn harbour(g: &mut Geo) {
    let (w, h) = (0.92, 0.54);
    frame(g, w, h);
    g.mat(Mat::Paper, [0.62, 0.66, 0.62]);
    g.quad(v3(-w * 0.5, -h * 0.5, 0.004), v3(w * 0.5, -h * 0.5, 0.004), v3(w * 0.5, h * 0.5, 0.004), v3(-w * 0.5, h * 0.5, 0.004));
    let z = |k: usize| 0.0052 + 0.0009 * k as f32;
    g.mat(Mat::Paper, [0.50, 0.44, 0.33]);
    g.quad(v3(-w * 0.5, -h * 0.5, z(0)), v3(w * 0.5, -h * 0.5, z(0)), v3(w * 0.5, -0.05, z(0)), v3(-w * 0.5, -0.07, z(0)));
    // Warehouses along the quay.
    for (k, (x, l, t)) in [(-0.40f32, 0.10f32, 0.17f32), (-0.31, 0.07, 0.11), (-0.23, 0.09, 0.21), (-0.12, 0.08, 0.14), (0.29, 0.08, 0.15), (0.38, 0.07, 0.20)].into_iter().enumerate() {
        g.mat(Mat::Paper, shade([0.42, 0.36, 0.33], 0.85 + 0.07 * (k % 4) as f32));
        g.quad(v3(x - l * 0.5, -0.07, z(1)), v3(x + l * 0.5, -0.07, z(1)), v3(x + l * 0.5, t, z(1)), v3(x - l * 0.5, t, z(1)));
        g.tri(v3(x - l * 0.56, t, z(1)), v3(x + l * 0.56, t, z(1)), v3(x, t + 0.05, z(1)));
        g.mat(Mat::Paper, [0.80, 0.66, 0.38]);
        for j in 0..3 {
            let (a, b) = (x - 0.018 + 0.026 * (j % 2) as f32, -0.02 + 0.05 * j as f32);
            g.quad(v3(a, b, z(2)), v3(a + 0.010, b, z(2)), v3(a + 0.010, b + 0.016, z(2)), v3(a, b + 0.016, z(2)));
        }
    }
    // Hulls lying over on their sides.
    for (x, y, s, tip) in [(0.02f32, -0.12f32, 1.0f32, 0.34f32), (0.22, -0.17, 0.72, -0.42), (-0.24, -0.19, 0.85, 0.28)] {
        g.place(v3(x, y, z(3)), Quat::from_rotation_z(tip), |g| g.with(Affine3A::from_scale(Vec3::splat(s)), |g| {
            g.mat(Mat::Paper, [0.23, 0.16, 0.12]);
            let q = [v2(-0.13, 0.035), v2(-0.10, -0.03), v2(0.09, -0.03), v2(0.14, 0.045)];
            g.quad(q[0].extend(0.0), q[1].extend(0.0), q[2].extend(0.0), q[3].extend(0.0));
            for m in [-0.04f32, 0.05] {
                g.quad(v3(m - 0.003, 0.03, 0.0), v3(m + 0.003, 0.03, 0.0), v3(m + 0.002, 0.21, 0.0), v3(m - 0.002, 0.21, 0.0));
            }
        }));
    }
}

/// How far off the other side of the well is, and how thick.
const FACE: f32 = HI.z + 6.0;
const THICK: f32 = 0.32;
/// The room over there, and the bed and table in it.
const THERE: Vec3 = Vec3::new(WX, 0.0, FACE + THICK);

/// Whose windows are lit at night, by how far across and how far up they are,
/// and how much of each the blind covers.
const LIT: [(i32, i32, f32); 4] = [(-1, 1, 0.55), (2, 0, 1.0), (1, -1, 0.30), (-2, -2, 0.75)];

/// What there is to see out of the window: the other side of a well, and a
/// window in it like this one. Seen only through the glass; the sun is not
/// asked to notice it.
fn across(g: &mut Geo, day: bool) {
    let (x0, x1, y0, y1, z0, z1) = (WX - 6.0, WX + 6.0, -7.0f32, 9.0f32, HI.z + 0.10, FACE);
    // Brick, and a hundred years of chimneys. By day the sun is behind it; at
    // night there is only what spills over from this room.
    let dim = |t: Tint| if day { shade(t, 0.62) } else { [t[0] * 0.17, t[1] * 0.20, t[2] * 0.29] };
    let brick = dim([0.46, 0.36, 0.31]);
    let stone = dim([0.60, 0.57, 0.52]);
    let paint = dim([0.62, 0.61, 0.56]);
    let (w, h) = (0.62f32, 0.86f32);
    let middle = |i: i32, j: i32| v2(WX + 2.35 * i as f32, 1.55 + 3.1 * j as f32);
    let windows: Vec<Hole> = (-2..=2).flat_map(|i| (-2..=2).map(move |j| (i, j))).map(|(i, j)| { let c = middle(i, j); Hole { x: -c.x, w: 2.0 * w, sill: c.y - h, spring: c.y + h, rise: 0.0 } }).collect();
    let bricks = |g: &mut Geo, f: &mut dyn FnMut(&mut Geo)| {
        // Ashlar at a third of its size is near enough to brick from here.
        g.uv_scale = 3.0;
        f(g);
        g.uv_scale = 1.0;
    };
    g.mat(Mat::Ashlar, brick);
    bricks(g, &mut |g| {
        g.place(v3(0.0, 0.0, z1 + THICK * 0.5), Quat::from_rotation_y(PI), |g| g.front(-x1, -x0, y0, y1, THICK, &windows));
        g.quad(v3(x0, y0, z1), v3(x0, y0, z0), v3(x0, y1, z0), v3(x0, y1, z1));
        g.quad(v3(x1, y0, z0), v3(x1, y0, z1), v3(x1, y1, z1), v3(x1, y1, z0));
        // The side this room is on, round the window.
        g.quad(v3(x0, y0, z0), v3(x1, y0, z0), v3(x1, LO.y - 0.05, z0), v3(x0, LO.y - 0.05, z0));
        g.quad(v3(x0, HI.y + 0.05, z0), v3(x1, HI.y + 0.05, z0), v3(x1, y1, z0), v3(x0, y1, z0));
        for s in [-1.0f32, 1.0] {
            let (a, b) = if s < 0.0 { (x0, LO.x + 0.2) } else { (HI.x - 0.2, x1) };
            g.quad(v3(a, LO.y - 0.05, z0), v3(b, LO.y - 0.05, z0), v3(b, HI.y + 0.05, z0), v3(a, HI.y + 0.05, z0));
        }
    });
    g.mat(Mat::Slate, dim([0.30, 0.30, 0.31]));
    g.quad(v3(x0, y0, z1), v3(x1, y0, z1), v3(x1, y0, z0), v3(x0, y0, z0));
    // What sky there is.
    g.mat(Mat::Glow, if day { [0.105, 0.115, 0.125] } else { [0.0011, 0.0014, 0.0021] });
    g.quad(v3(x0, y1, z0), v3(x1, y1, z0), v3(x1, y1, z1), v3(x0, y1, z1));
    // A course of stone under each row of windows.
    g.mat(Mat::Carved, shade(stone, 0.8));
    for j in -2..=2 {
        let y = 1.55 + 3.1 * j as f32 - h - 0.55;
        g.bevel(v3(x0, y - 0.09, z1 - 0.07), v3(x1, y + 0.09, z1 + 0.05), 0.02);
    }
    for i in -2i32..=2 {
        for j in -2i32..=2 {
            let c = middle(i, j);
            let here = i == 0 && j == 0;
            g.at(c.extend(z1), |g| {
                g.mat(Mat::Carved, stone);
                g.bevel(v3(-w - 0.13, -h - 0.11, -0.11), v3(w + 0.13, -h + 0.005, 0.16), 0.02);
                g.bevel(v3(-w - 0.16, h - 0.005, -0.035), v3(w + 0.16, h + 0.24, 0.10), 0.02);
                // The sashes, two lights over one, set well back.
                g.mat(SMOOTH, paint);
                for s in [-1.0f32, 1.0] {
                    g.boxy(v3((s * w).min(s * (w - 0.055)), -h, 0.13), v3((s * w).max(s * (w - 0.055)), h, 0.20));
                }
                g.boxy(v3(-w, h - 0.06, 0.13), v3(w, h, 0.20));
                g.boxy(v3(-w, -h, 0.13), v3(w, -h + 0.08, 0.20));
                g.boxy(v3(-w, -0.028, 0.12), v3(w, 0.028, 0.19));
                g.boxy(v3(-0.014, 0.0, 0.15), v3(0.014, h, 0.18));
                if here {
                    return;
                }
                let flat = |g: &mut Geo, a: Vec2, b: Vec2, z: f32, t: Tint| {
                    g.mat(Mat::Glow, t);
                    g.quad(v3(b.x, a.y, z), v3(a.x, a.y, z), v3(a.x, b.y, z), v3(b.x, b.y, z));
                };
                let blind = LIT.iter().find(|l| !day && (l.0, l.1) == (i, j)).map(|l| l.2);
                if let Some(down) = blind {
                    // Somebody else's lamp, further in, and a blind that takes the
                    // light. (A tint is kept in steps of 1/255, so these are whole ones.)
                    flat(g, v2(-w, -h), v2(w, h), 0.29, [6.0, 4.0, 2.0].map(|c| c / 255.0));
                    flat(g, v2(-w, h - 2.0 * h * down), v2(w, h), 0.24, [10.0, 7.0, 3.0].map(|c| c / 255.0));
                    flat(g, v2(-w, h - 2.0 * h * down - 0.03), v2(w, h - 2.0 * h * down), 0.238, [3.0, 2.0, 1.0].map(|c| c / 255.0));
                    return;
                }
                // Nobody in: the glass has only the sky in it, more at the top.
                let sky: Tint = if day { [0.036, 0.040, 0.045] } else { [0.0040; 3] };
                flat(g, v2(-w, -h), v2(w, h), 0.26, sky);
                let first = g.mesh.verts.len() - 4;
                for v in &mut g.mesh.verts[first..first + 2] {
                    for c in &mut v.color[..3] {
                        *c /= 3;
                    }
                }
                g.mat(Mat::Cloth, dim([0.46, 0.44, 0.40]));
                let odd = (i * 7 + j * 3).rem_euclid(5);
                if odd > 2 {
                    g.boxy(v3(-w, h - 0.35 * odd as f32 + 0.25, 0.215), v3(w, h, 0.225));
                } else {
                    for s in [-1.0f32, 1.0] {
                        let e = 0.16 + 0.05 * odd as f32;
                        g.boxy(v3((s * w).min(s * (w - e)), -h, 0.215), v3((s * w).max(s * (w - e)), h, 0.225));
                    }
                }
            });
        }
    }
    // Rain, on its way down.
    g.mat(Mat::Iron, dim([0.30, 0.31, 0.31]));
    for i in [-1i32, 1] {
        let x = WX + 2.35 * (i as f32 + if i < 0 { 0.64 } else { 0.42 });
        g.bar(v3(x, y0, z1 - 0.10), v3(x, y1, z1 - 0.10), 0.055, 0.055, 10);
        for j in -2..=2 {
            let y = 3.1 * j as f32 + 0.35;
            g.bar(v3(x, y, z1 - 0.10), v3(x, y + 0.12, z1 - 0.10), 0.075, 0.075, 10);
            g.boxy(v3(x - 0.13, y + 0.03, z1 - 0.055), v3(x + 0.13, y + 0.09, z1 + 0.02));
        }
    }
    // The lamp over the door in the yard.
    let y = v3(WX - 1.36, YARD, z1);
    g.bar(y + v3(0.0, 0.20, 0.02), y + v3(0.0, 0.20, -0.30), 0.014, 0.014, 6);
    g.at(y + v3(0.0, 0.06, -0.30), |g| g.lathe(&[v2(0.16, 0.0), v2(0.05, 0.10), v2(0.02, 0.15), v2(0.0, 0.15), v2(0.0, 0.14), v2(0.045, 0.09), v2(0.155, -0.004)], 16));
    if !day {
        g.mat(Mat::Glow, [0.30, 0.17, 0.06]);
        g.at(y + v3(0.0, 0.03, -0.30), |g| g.with(Affine3A::from_scale(Vec3::splat(0.032)), |g| figures::ball(g, 10)));
    }
    // The walls of the room over there.
    let (a, b, top, back) = (THERE.x - 1.9, THERE.x + 1.9, 2.8, THERE.z + 3.1);
    // By day it has no more light than a room has with its lamps out.
    let dim = |t: Tint| shade(t, if day { 0.62 } else { 0.8 });
    g.mat(Mat::Brocade, dim(PAPER));
    g.quad(v3(b, 0.0, back), v3(a, 0.0, back), v3(a, top, back), v3(b, top, back));
    g.quad(v3(a, 0.0, back), v3(a, 0.0, THERE.z), v3(a, top, THERE.z), v3(a, top, back));
    g.quad(v3(b, 0.0, THERE.z), v3(b, 0.0, back), v3(b, top, back), v3(b, top, THERE.z));
    g.mat(Mat::Panel, dim(shade(OAK, 0.82)));
    g.quad(v3(a, 0.0, back), v3(b, 0.0, back), v3(b, 0.0, THERE.z), v3(a, 0.0, THERE.z));
    g.mat(SMOOTH, dim([0.90, 0.88, 0.82]));
    g.quad(v3(a, top, THERE.z), v3(b, top, THERE.z), v3(b, top, back), v3(a, top, back));
    g.boxy(v3(a, 0.0, back - 0.02), v3(b, 0.95, back));
}

/// Height of the lamp in the yard.
const YARD: f32 = -1.25;
/// Where the lamp stands in the room across the well.
const LAMP: Vec3 = Vec3::new(THERE.x - 0.44, 0.60, THERE.z + 2.62);

/// The things in it: a table laid for one, and a bed turned down.
fn there(g: &mut Geo, day: bool) {
    let table = THERE + v3(0.16, 0.0, 0.62);
    let first = g.mesh.verts.len();
    g.at(table, |g| {
        round_table(g, 0.36, 0.74);
        tablecloth(g, 0.36, 0.74, 0.24, 9.0);
        g.at(v3(0.02, 0.7455, 0.0), |g| { soup(g, true); });
    });
    // The chair, drawn out.
    g.place(THERE + v3(-0.42, 0.0, 0.92), Quat::from_rotation_y(1.9), ascent::chair);
    g.place(THERE + v3(0.55, 0.0, 2.02), Quat::from_rotation_y(-FRAC_PI_2), |g| { bed(g, 0.70, 1.02, true, QUILT); });
    g.at(LAMP * v3(1.0, 0.0, 1.0), bedside);
    g.at(LAMP + Vec3::Y * 0.035, |g| { table_lamp(g, [1.0, 0.84, 0.60]); });
    // Curtains like these.
    g.mat(Mat::Cloth, [0.50, 0.17, 0.14]);
    for s in [-1.0f32, 1.0] {
        let x = THERE.x + s * 0.56;
        g.sheet(24, 1, |i, j| {
            let u = i as f32 / 24.0;
            let fold = (u * TAU * 4.0).sin();
            (v3(x + (u - 0.5) * 0.34, 0.1 + 2.5 * j as f32, THERE.z + 0.08 + 0.03 * fold), v3(-0.5 * (u * TAU * 4.0).cos(), 0.0, -1.0).normalize(), v2(u, 2.4 * j as f32))
        });
    }
    if day {
        // The sun would come in over the roof and through the ceiling.
        for v in &mut g.mesh.verts[first..] {
            for c in &mut v.color[..3] {
                *c = (*c as f32 * 0.45) as u8;
            }
        }
    }
}

fn room(w: &mut World, area: usize, day: bool) -> AreaBuilder {
    let mut b = AreaBuilder::new(if day { "room" } else { "room-night" }, "Room 712");
    b.a.env = if day {
        Env {
            sun_dir: v3(0.42, 0.62, 0.88).normalize(),
            sun: v3(1.0, 0.92, 0.80) * 6.5,
            sky: true,
            zenith: v3(0.60, 0.68, 0.78),
            horizon: v3(0.80, 0.84, 0.88),
            ambient_up: v3(0.105, 0.110, 0.112),
            ambient_down: v3(0.085, 0.080, 0.070),
            exposure: 3.9,
            shafts: 0.003,
            shaft_range: 14.0,
            shadow_range: 16.0,
            echo: 0.10,
            motes: 0.7,
            ..Default::default()
        }
    } else {
        Env { ambient_up: v3(0.020, 0.022, 0.030), ambient_down: v3(0.018, 0.015, 0.013), exposure: 3.4, echo: 0.10, motes: 0.3, ..Default::default() }
    };
    b.a.probes = Some((LO + 0.25, HI - 0.25, 1.15));
    let gap = Hole { x: -MID, w: DW + 0.20, sill: 0.0, spring: DH + 0.08, rise: 0.0 };
    b.ghost("walls of the room", Support::Shell, |g| {
        g.mat(SMOOTH, [0.92, 0.90, 0.85]);
        shell(g, LO, HI, DEEP, [&[gap], &[], &[WINDOW], &[]]);
    })
    .solid = true;
    let out = b.ghost("across the well", Support::Shell, |g| across(g, day));
    (out.shadowless, out.solid) = (true, true);
    b.ghost("the room across the well", Support::Shell, |g| there(g, day)).shadowless = true;
    // The light in the well is its own, and none of it gets in here.
    let zone = |fill: Vec3| Zone { name: "the well", center: v3(WX, 1.0, FACE - 1.0), half: v3(7.0, 9.0, 1.6), yaw: 0.0, sky: 0.0, echo: 0.6, fill, soft: 0.8, hush: 0.0 };
    if day {
        b.a.zones.push(zone(v3(0.30, 0.33, 0.37)));
    } else {
        b.a.zones.push(zone(v3(0.012, 0.014, 0.020)));
        b.a.lights.push(Light { pos: LAMP + v3(0.0, 0.285, 0.0), color: v3(1.0, 0.66, 0.34) * 0.55, radius: 3.6, shadow: false, flicker: 0.0 });
        b.a.lights.push(Light { pos: v3(WX - 1.36, YARD, FACE - 0.34), color: v3(1.0, 0.60, 0.26) * 1.3, radius: 3.2, shadow: false, flicker: 0.02 });
    }
    b.solid("wainscot and paper", Support::Fixed, |g| {
        let (hx, hz, h) = ((HI.x - LO.x) * 0.5, (HI.z - LO.z) * 0.5, HI.y);
        let door = Hole { x: -MID, w: 1.22, sill: 0.0, spring: DH + 0.13, rise: 0.0 };
        let win = Hole { w: WINDOW.w + 0.16, sill: WINDOW.sill - 0.08, spring: WINDOW.spring + 0.08, ..WINDOW };
        let mid = v2(MID, (LO.z + HI.z) * 0.5);
        for (k, half, holes) in [(0usize, hx, vec![door]), (1, hz, vec![]), (2, hx, vec![win]), (3, hz, vec![])] {
            let at = on(k, if k % 2 == 0 { mid.x } else { mid.y }, 0.0);
            g.place(at.p, at.q, |g| painted(g, -half, half, h, PAINT, PAPER, &holes));
        }
    });
    b.solid("bedroom floor", Support::Rests, |g| boards(g, v2(LO.x, LO.z), v2(HI.x, HI.z), 0.004, shade(OAK, 0.82)));
    b.solid("bedroom rug", Support::Rests, |g| {
        ascent::one_rug(g, v2(-0.62, 1.45), v2(2.55, 3.95), 0.018, [0.92, 0.95, 1.0]);
    });

    // ---- The door ----
    b.solid("bedroom door frame", Support::Fixed, |g| g.at(v3(0.0, 0.0, LO.z), |g| casing(g, CREAM)));
    let (id, by) = if day { ("leaf-day", "morning-door") } else { ("leaf-night", "door-712") };
    let leaf = hung(w, &mut b, area, Iso::ID, id, by, GREEN, "712");
    b.portal("door", Iso::ID, DOORWAY);
    b.door(id);
    if day {
        b.interact(Interact::on_door("out", "Open the door", Verb::Set("morning-door"), &Iso::new(v3(0.0, 0.0, DEEP), Quat::IDENTITY)).until("morning-door"));
    }
    if !day {
        // A card on a loop of string, over the handle.
        let at = Iso::new(v3(DW - 0.150, 0.918, -0.128), Quat::from_rotation_y(PI)).then(&w.parts[leaf].pose);
        let mut g = Geo::default();
        g.mat(Mat::Paper, [0.95, 0.93, 0.86]);
        g.bevel(v3(-0.085, -0.045, -0.0015), v3(0.085, 0.045, 0.0015), 0.001);
        g.mat(Mat::Cloth, [0.72, 0.66, 0.52]);
        for s in [-1.0f32, 1.0] {
            g.bar(v3(s * 0.045, 0.036, 0.002), v3(s * 0.006, 0.138, 0.004), 0.0016, 0.0016, 5);
        }
        w.meshes.push(g.mesh);
        w.parts.push(Part { on: Some(leaf), id: "card-712", area, pose: at, mesh: w.meshes.len() - 1, hull: None, solid: false, motion: Motion::Here, by: Drive::While("", ""), speed: 1.0, noise: Noise::None, plumb: false, flies: false });
        let card = w.parts.len() - 1;
        for (text, when, until) in [("BEING MADE UP", "", "room-ready"), ("READY", "room-ready", "")] {
            b.a.signs.push(Sign { text, pose: Iso::new(v3(0.0, -0.004, 0.0026), Quat::IDENTITY), w: 0.155, h: 0.06, size: if when.is_empty() { 0.017 } else { 0.034 }, ink: [0.45, 0.08, 0.07], when, until, on: Some(card), ..Default::default() });
        }
    }
    if day {
        w.rules.push(Rule { flag: "went-out", when: vec![When::Flag("morning-door")], text: "You came in by this door, off a terrace in the open air. It gives on a corridor.", keeps: true });
    }

    // ---- The window ----
    b.solid("window", Support::Fixed, |g| {
        let at = on(2, WX, 0.0);
        g.place(at.p, at.q, |g| {
            let (x, y0, y1) = (WINDOW.w * 0.5, WINDOW.sill, WINDOW.spring);
            g.mat(CREAM.0, shade(CREAM.1, 1.04));
            for s in [-1.0f32, 1.0] {
                g.bevel(v3((s * (x - 0.03)).min(s * (x + 0.10)), y0 - 0.04, -0.146), v3((s * (x - 0.03)).max(s * (x + 0.10)), y1 + 0.06, 0.035), 0.010);
            }
            g.bevel(v3(-x - 0.10, y1 - 0.03, -0.146), v3(x + 0.10, y1 + 0.10, 0.040), 0.010);
            // Short enough for the curtains to hang clear of it.
            g.bevel(v3(-x - 0.15, y0 - 0.06, -0.146), v3(x + 0.15, y0 + 0.01, 0.074), 0.014);
            // Sashes: two lights over two.
            let mid = (y0 + y1) * 0.5;
            for (a, b, z) in [(y0, mid + 0.02, -0.055f32), (mid - 0.02, y1, -0.10)] {
                g.bevel(v3(-x, a, z - 0.018), v3(x, a + 0.055, z + 0.018), 0.006);
                g.bevel(v3(-x, b - 0.045, z - 0.018), v3(x, b, z + 0.018), 0.006);
                for q in [-1.0f32, 1.0] {
                    g.bevel(v3((q * x).min(q * (x - 0.055)), a, z - 0.018), v3((q * x).max(q * (x - 0.055)), b, z + 0.018), 0.006);
                }
                g.boxy(v3(-0.013, a, z - 0.012), v3(0.013, b, z + 0.012));
            }
            g.mat(Mat::Gilt, props::BRASS);
            g.bevel(v3(-0.03, mid + 0.02, -0.055), v3(0.03, mid + 0.035, -0.02), 0.003);
            g.bar(v3(-x - 0.42, y1 + 0.20, 0.13), v3(x + 0.42, y1 + 0.20, 0.13), 0.017, 0.017, 10);
            for s in [-1.0f32, 1.0] {
                g.at(v3(s * (x + 0.44), y1 + 0.20, 0.13), |g| g.with(Affine3A::from_scale(Vec3::splat(0.034)), |g| figures::ball(g, 12)));
                g.bar(v3(s * (x + 0.30), y1 + 0.20, 0.0), v3(s * (x + 0.30), y1 + 0.20, 0.13), 0.009, 0.009, 6);
            }
        });
    });
    b.ghost("curtains", Support::Fixed, |g| {
        let at = on(2, WX, 0.0);
        g.place(at.p, at.q, |g| for s in [-1.0f32, 1.0] {
            // Drawn back by day, half across at night, tied at the waist.
            let (c, half) = if day { (s * 0.93, 0.20f32) } else { (s * 0.80, 0.32) };
            for side in [1.0f32, -1.0] {
                g.mat(Mat::Cloth, shade([0.50, 0.17, 0.14], if side > 0.0 { 1.0 } else { 0.8 }));
                g.sheet(56, 22, |i, j| {
                    let (u, v) = (i as f32 / 56.0, j as f32 / 22.0);
                    let f = |u: f32, v: f32| {
                        let y = 0.05 + (WINDOW.spring + 0.17 - 0.05) * v;
                        let tie = (-((v - 0.40) / 0.13).powi(2)).exp() * if day { 0.62 } else { 0.25 };
                        let k = half * (1.0 - tie) * (1.0 + 0.22 * (1.0 - v));
                        let out = c + s * half * 0.55 * tie;
                        let fold = (u * TAU * 6.5 + 0.6 * (v * 5.0).sin()).sin();
                        v3(out + (u - 0.5) * 2.0 * k, y, 0.13 + (0.034 + 0.02 * (1.0 - v)) * fold + 0.004 * side)
                    };
                    let n = (f(u + 0.005, v) - f(u - 0.005, v)).cross(f(u, v + 0.01) - f(u, v - 0.01));
                    (f(u, v), n.normalize_or(Vec3::Z) * side, v2(u * 1.4, v * 2.4))
                });
            }
        });
    });
    b.interact(Interact::new("look-out", "Look out", Verb::Listen(if day {
        &["Another wall, and a window in it, and in the window a table with a bowl on it. Nobody is at the table. The chair has been drawn out."]
    } else {
        &["It is night out there. There is a wall across the way, with a window in it, and a lamp, and a bed turned down for somebody."]
    }), v3(WX, 1.62, HI.z + 0.02), 0.62, 2.8));

    // ---- The bed ----
    let bed_q = Quat::from_rotation_y(-FRAC_PI_2);
    let (half, long) = (0.82, 1.04);
    let mut high = 0.0;
    b.solid("bed", Support::Rests, |g| g.place(BED, bed_q, |g| g.with(Affine3A::from_scale(v3(-1.0, 1.0, 1.0)), |g| high = bed(g, half, long, true, QUILT))));
    let pillow = BED + bed_q * v3(-half * 0.48, high, -long + 0.26);
    b.solid("card on the pillow", Support::Fixed, |g| g.place(BED + bed_q * v3(half * 0.45, high + 0.004, -long + 0.27), bed_q * Quat::from_rotation_y(0.3) * Quat::from_rotation_x(0.20), |g| card(g, 0.15, 0.10)));
    b.interact(Interact::new("pillow-card", "Read the card", Verb::Read(if day { "pillow-day" } else { "pillow-night" }), BED + bed_q * v3(half * 0.45, high + 0.02, -long + 0.27), 0.18, 2.6));
    let (here, there) = if day { ("bed-day", "bed-night") } else { ("bed-night", "bed-day") };
    b.interact(Interact::new(here, "Lie down", Verb::Sleep(here), BED + bed_q * v3(-half * 0.45, 0.66, 0.05), 0.55, 2.5));
    w.beds.push(Bed {
        id: here,
        area,
        head: Iso::new(pillow + v3(-0.10, 0.10, 0.0), Quat::from_rotation_y(1.15) * Quat::from_rotation_x(0.42)),
        stand: Iso::yaw(v3(1.15, 0.03, 1.55), 1.15),
        wakes: there,
        text: if day { "Evening again. The soup is hot, and somebody has turned the bed down." } else { "Morning. Somebody has been in and drawn the curtains." },
    });
    b.solid("picture of a harbour", Support::Fixed, |g| {
        let at = on(1, BED.z, 2.02);
        g.place(at.p + at.q * Vec3::Z * 0.009, at.q, harbour);
    });
    b.interact(Interact::new("harbour", "Look at the picture", Verb::Listen(&["A harbour, in oils, at low water. The boats have all sat down on the bottom. There is a brass plate: THE EXCHANGE, FROM THE QUAY."]), on(1, BED.z, 2.02).point(v3(0.0, 0.0, 0.03)), 0.45, 3.4));
    let mut lit = vec![];
    for (i, z) in [BED.z - 1.22, BED.z + 1.22].into_iter().enumerate() {
        let at = Iso::new(v3(HI.x - 0.27, 0.0, z), bed_q);
        b.solid("bedside table", Support::Rests, |g| g.place(at.p, at.q, bedside));
        let top = Iso::new(at.point(v3(if i == 0 { 0.03 } else { -0.03 }, 0.635, -0.02)), at.q);
        b.solid("bedside lamp", Support::Rests, |g| g.place(top.p, top.q, |g| lit.push(top.point(table_lamp(g, [1.0, 0.84, 0.60]))))).shadowless = true;
    }
    b.solid("glass of water", Support::Rests, |g| g.at(v3(HI.x - 0.36, 0.635, BED.z - 1.36), |g| glass(g, false)));
    b.solid("slippers", Support::Rests, |g| g.place(v3(2.62, 0.004, BED.z - half - 0.06), Quat::from_rotation_y(PI), slippers));

    // ---- Supper, or breakfast ----
    b.solid("table by the window", Support::Rests, |g| g.at(TABLE, |g| {
        round_table(g, 0.44, 0.74);
        tablecloth(g, 0.44, 0.74, 0.24, 11.0);
    }));
    let top = TABLE + Vec3::Y * 0.7455;
    b.solid(if day { "breakfast" } else { "supper" }, Support::Rests, |g| g.at(top, |g| {
        if day {
            g.at(v3(0.02, 0.0, 0.05), |g| g.with(Affine3A::from_scale(Vec3::splat(0.72)), covered));
            g.at(v3(-0.29, 0.0, -0.12), |g| {
                plate(g, 0.075);
                g.mat(Mat::Marble, [0.95, 0.95, 0.93]);
                g.lathe(&[v2(0.0, 0.007), v2(0.022, 0.007), v2(0.014, 0.022), v2(0.025, 0.045), v2(0.027, 0.060), v2(0.0, 0.052)], 18);
                g.mat(Mat::Wax, [0.86, 0.66, 0.48]);
                g.with(Affine3A::from_translation(v3(0.0, 0.072, 0.0)) * Affine3A::from_scale(v3(0.0225, 0.030, 0.0225)), |g| figures::ball(g, 14));
            });
        } else {
            g.at(v3(0.0, 0.0, -0.16), |g| {
                soup(g, true);
                // The chair is on this side of the table, looking at the window.
                for (x, k) in [(-0.165f32, 0usize), (0.16, 1)] {
                    g.at(v3(x, 0.0, -0.045), |g| g.turn(PI, |g| cutlery(g, k)));
                }
            });
            // Bread, under a cloth, and the pot it came out of.
            g.at(v3(-0.24, 0.0, 0.14), |g| {
                plate(g, 0.085);
                g.mat(Mat::Wax, [0.62, 0.38, 0.17]);
                g.with(Affine3A::from_translation(v3(0.0, 0.030, 0.0)) * Affine3A::from_scale(v3(0.055, 0.030, 0.045)), |g| figures::ball(g, 16));
            });
            g.at(v3(0.20, 0.0, 0.16), |g| {
                g.mat(Mat::Gilt, SILVER);
                g.lathe(&[v2(0.0, 0.0), v2(0.085, 0.0), v2(0.105, 0.025), v2(0.112, 0.085), v2(0.104, 0.120), v2(0.112, 0.124), v2(0.075, 0.155), v2(0.018, 0.170), v2(0.012, 0.185), v2(0.022, 0.198), v2(0.0, 0.208)], 28);
            });
        }
        g.at(v3(0.0, 0.0, 0.30), |g| g.with(Affine3A::from_scale(Vec3::splat(0.62)), |g| flowers(g, 1, 3)));
    }));
    if !day {
        b.a.steam.push(Steam { pos: top + v3(0.0, 0.07, -0.16), size: 0.09, when: "", until: "" });
    }
    b.solid("chair", Support::Rests, |g| g.place(TABLE + v3(0.05, 0.0, -0.78), Quat::from_rotation_y(-0.16), ascent::chair));
    b.interact(if day {
        Interact::new("breakfast", "Look under the cover", Verb::Listen(&["Kidneys, bacon, a tomato cut in half. It is all exactly the right temperature. You were asleep a minute ago, and nobody knew when you would wake.", "You put the cover back. When you lift it again there is one more rasher."]), top + v3(0.02, 0.09, 0.05), 0.26, 2.6)
    } else {
        Interact::new("soup", "Try the soup", Verb::Listen(&["Leek and potato, very hot. It is just how you like it, and you try to remember telling anyone.", "The bowl is full again. You did not see it done, and you were looking at it."]), top + v3(0.0, 0.05, -0.16), 0.22, 2.6)
    });

    // ---- Along the other wall ----
    let robe = Iso::new(v3(LO.x + 0.375, 0.0, 2.45), Quat::from_rotation_y(FRAC_PI_2));
    b.solid("wardrobe", Support::Rests, |g| g.place(robe.p, robe.q, wardrobe));
    b.interact(Interact::new("your-coat", "Look at the coat", Verb::Listen(&["It is your coat. It has been brushed, and the pocket you have been losing things through since the pass has been sewn up. You are still wearing your coat."]), robe.point(v3(0.32, 1.40, 0.05)), 0.40, 2.6));
    b.solid("washstand", Support::Rests, |g| g.place(v3(2.35, 0.0, LO.z + 0.26), Quat::IDENTITY, washstand));
    b.solid("bedroom armchair", Support::Rests, |g| g.place(v3(2.90, 0.0, 5.03), Quat::from_rotation_y(-2.45), ascent::armchair));
    b.solid("bedroom clock", Support::Fixed, |g| {
        let at = on(3, 4.35, 1.95);
        g.place(at.p + at.q * Vec3::Z * 0.054, at.q, |g| stopped_clock(g, 0.17));
    });
    let rules = on(0, -1.11, 1.52);
    b.solid("house rules", Support::Fixed, |g| g.place(rules.p + Vec3::Z * 0.009, rules.q, |g| {
        frame(g, 0.40, 0.54);
        g.mat(Mat::Paper, [0.93, 0.90, 0.82]);
        g.quad(v3(-0.20, -0.27, 0.006), v3(0.20, -0.27, 0.006), v3(0.20, 0.27, 0.006), v3(-0.20, 0.27, 0.006));
        g.mat(Mat::Ash, [0.42, 0.39, 0.34]);
        for k in 0..11 {
            let y = 0.12 - 0.032 * k as f32;
            let l = [0.150, 0.158, 0.110, 0.155, 0.090][k % 5];
            g.quad(v3(-0.16, y, 0.0068), v3(-0.16 + l * 2.0, y, 0.0068), v3(-0.16 + l * 2.0, y + 0.006, 0.0068), v3(-0.16, y + 0.006, 0.0068));
        }
    }));
    b.a.signs.push(Sign { text: "HOUSE RULES", pose: Iso::new(rules.point(v3(0.0, 0.20, 0.0162)), rules.q), w: 0.36, h: 0.07, size: 0.046, ink: [0.10, 0.06, 0.04], ..Default::default() });
    b.interact(Interact::new("house-rules", "Read the notice", Verb::Read("house-rules"), rules.point(v3(0.0, 0.0, 0.03)), 0.32, 2.5));

    // ---- Light ----
    let table = top + v3(0.0, 0.0, 0.0);
    for (i, p) in lit.into_iter().enumerate() {
        w.wicks.push(WickDef { part: None, id: format!("{}-lamp-{i}", b.a.name), area, pos: p, body: None, fuel: Fuel::Shaded, lit: !day, shadow: i == 0, mesh: None });
    }
    if day {
        // The day comes in at the window whether or not the sun does.
        b.a.lights.push(Light { pos: v3(WX, 1.75, HI.z - 0.15), color: v3(0.80, 0.90, 1.0) * 2.6, radius: 7.5, shadow: false, flicker: 0.0 });
    } else {
        b.a.lights.push(Light { pos: table + v3(0.0, 0.75, -0.2), color: v3(1.0, 0.66, 0.34) * 0.9, radius: 5.0, shadow: false, flicker: 0.03 });
    }
    b.opening("the door of 712", &[v3(0.85, 0.0, 1.9), v3(0.0, 0.0, 1.0), v3(0.0, 0.0, -1.0)]);
    b.opening("round the bed", &[v3(0.0, 0.0, 0.9), v3(1.2, 0.0, 1.5), v3(0.75, 0.0, 2.8), v3(1.05, 0.0, 4.0), v3(1.5, 0.0, 4.95)]);
    b.a.spawn = Iso::yaw(v3(0.3, 0.02, 1.0), PI);
    b.a.floor = -6.0;
    b
}

/// Both of them: 0 is the evening, 1 the morning.
pub fn build() -> World {
    let mut w = World { name: "rooms", ..Default::default() };
    let (n, d) = (room(&mut w, 0, false), room(&mut w, 1, true));
    w.areas.push(n.finish());
    w.areas.push(d.finish());
    w
}
