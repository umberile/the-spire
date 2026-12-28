//! The Long Oak, and the Lampman's way up it: boards up the trunk, a gallery
//! along the underside of a limb, and then nothing at all between there and
//! the sky, which is as solid as anything else he put up.

use super::green::board;
use super::kit::*;
use super::trees;
use crate::geo::*;
use crate::level::*;
use crate::places::exchange::town::IRON;
use crate::places::gothic::{shade, Tint};
use crate::places::lodging::fittings::{plate_at, rose, slate};
use crate::places::vestibule::part;
use crate::rng::Rng;
use crate::world::World;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Where it stands.
pub const AT: Vec3 = Vec3::new(6.5, 0.0, -7.0);
/// The underside of the afternoon.
pub const SKY: f32 = 32.0;
/// The face of the boards up the trunk, out from the middle of it.
const F: f32 = 2.62;
/// Where the part of them that folds is hinged.
const HINGE: f32 = 3.9;
/// The walking side of the gallery, which is its underneath.
const G: f32 = 11.35;
/// How far out it goes.
const OUT: f32 = F + 9.6;
const BOARDS: Tint = [0.52, 0.43, 0.31];
/// The hatch: its middle, and half its width.
pub const HATCH: Vec3 = Vec3::new(1.0, SKY, 2.4);
pub const HALF: f32 = 1.35;
/// Where the winch is, by the foot of the trunk, its shaft towards -x.
pub const WINCH: Vec3 = Vec3::new(AT.x - 3.95, 0.0, AT.z + 2.1);
/// The square end of the shaft, where the crank goes.
pub const SHAFT: Vec3 = Vec3::new(WINCH.x - 0.42, 0.92, WINCH.z);

/// Whether anything of this size may grow here: not across the gallery, nor
/// over the end of it, nor in the way of what comes down from the hatch.
pub fn clear(c: Vec3, r: f32) -> bool {
    let p = v3(0.0, G - 0.7, c.z.clamp(F, OUT + 2.0));
    let d = AT + c - HATCH;
    (c - p).length() > r + 1.3 && v2(d.x, d.z).length() > r + 1.7
}

pub fn hatch() -> Iso {
    Iso::new(HATCH - Vec3::Z * HALF, Quat::from_rotation_x(FRAC_PI_2))
}
pub const LID: Hole = Hole { x: 0.0, w: HALF * 2.0, sill: 0.0, spring: HALF * 2.0, rise: 0.0 };

/// Planks across a walk, their faces at z = 0 and looking along +z.
fn planks(g: &mut Geo, half: f32, y0: f32, y1: f32, seed: u64) {
    let mut r = Rng::new(seed);
    let n = ((y1 - y0) / 0.24).round() as usize;
    for k in 0..n {
        let (a, c) = (y0 + (y1 - y0) * k as f32 / n as f32, y0 + (y1 - y0) * (k + 1) as f32 / n as f32);
        g.mat(Mat::Wood, shade(BOARDS, r.range(0.80, 1.14)));
        let (l, rr) = (r.range(0.0, 0.035), r.range(0.0, 0.035));
        g.bevel(v3(-half + l, a + 0.005, -0.045), v3(half - rr, c - 0.005, 0.0), 0.006);
    }
    g.mat(Mat::Wood, shade(BOARDS, 0.62));
    for x in [-half * 0.72, half * 0.72] {
        g.boxy(v3(x - 0.07, y0, -0.15), v3(x + 0.07, y1, -0.044));
    }
}

/// A rail each side of the same walk, for somebody standing on it.
fn rails(g: &mut Geo, half: f32, y0: f32, y1: f32) {
    let n = ((y1 - y0) / 1.55).round().max(1.0) as usize;
    for s in [-1.0f32, 1.0] {
        g.mat(Mat::Wood, shade(BOARDS, 0.78));
        for k in 0..=n {
            let y = y0 + 0.06 + (y1 - y0 - 0.12) * k as f32 / n as f32;
            g.bevel(v3(s * half - 0.035, y - 0.035, -0.10), v3(s * half + 0.035, y + 0.035, 1.02), 0.008);
            // Out to it from under the boards.
            let (a, c) = (s * half * 0.62, s * (half + 0.030));
            g.bevel(v3(a.min(c), y - 0.030, -0.125), v3(a.max(c), y + 0.030, -0.048), 0.006);
        }
        g.mat(Mat::Wood, shade(BOARDS, 0.95));
        g.bevel(v3(s * half - 0.045, y0, 1.0), v3(s * half + 0.045, y1, 1.055), 0.012);
        g.mat(Mat::Leather, [0.42, 0.34, 0.22]);
        g.bar(v3(s * half, y0, 0.52), v3(s * half, y1, 0.52), 0.013, 0.013, 6);
    }
}

pub fn build(w: &mut World, b: &mut AreaBuilder, area: usize) -> [Mesh; 4] {
    let (trunk, leaves) = trees::long_oak(&clear);
    b.solid("the long oak", Support::Shell, |g| g.at(AT, |g| g.add(&trunk)));
    // The limb he hung it from.
    let limb: Vec<Vec3> = (0..=12).map(|i| { let t = i as f32 / 12.0; v3(0.25 * (t * 5.0).sin() * t, 12.45 + 0.9 * t * t + 0.12 * (t * 9.0).sin(), 0.2 + (OUT + 1.2) * t) }).collect();
    b.ghost("the low limb", Support::Fixed, |g| g.at(AT, |g| {
        g.mat(Mat::Bark, [0.34, 0.285, 0.21]);
        g.loft(limb.len(), Vec3::Y, false, true, 16, |i| limb[i], |i, k| {
            let a = TAU * k as f32 / 16.0;
            Vec2::from_angle(a) * mix2(0.74, 0.22, i as f32 / 12.0) * (1.0 + 0.05 * (a * 5.0 + i as f32).sin())
        });
    }));

    let turned = |z: f32| Iso::new(AT + v3(0.0, G, z), Quat::from_rotation_x(FRAC_PI_2));
    b.solid("trunk walk", Support::Fixed, |g| g.at(AT + Vec3::Z * F, |g| {
        planks(g, 1.05, HINGE + 0.03, G - 0.02, 51);
        rails(g, 1.12, HINGE + 0.45, G - 1.25);
        // Struts back to the tree.
        g.mat(Mat::Wood, shade(BOARDS, 0.6));
        for k in 0..5 {
            let y = HINGE + 0.4 + 1.65 * k as f32;
            for s in [-1.0f32, 1.0] {
                g.bar(v3(s * 0.75, y, -0.14), v3(s * 0.30, y - 0.35, -1.55), 0.055, 0.055, 7);
            }
        }
    }));
    // Upside down, underneath: x across, y towards the trunk.
    b.solid("gallery", Support::Hangs, |g| {
        let at = turned(0.0);
        // y of the planks is +z here, and their faces look down.
        g.place(at.p, at.q, |g| {
            planks(g, 0.98, F + 0.02, OUT, 52);
            rails(g, 1.05, F + 1.35, OUT - 0.02);
        });
        g.mat(Mat::Iron, IRON);
        for k in 0..6 {
            let z = F + 0.7 + (OUT - F - 1.2) * k as f32 / 5.0;
            let up = 12.45 + 0.9 * ((z - 0.2) / (OUT + 1.2)).powi(2);
            for s in [-1.0f32, 1.0] {
                // Up from the joists.
                g.bar(AT + v3(s * 0.98 * 0.72, G + 0.08, z), AT + v3(s * 0.12, up, z), 0.016, 0.016, 6);
            }
        }
    });

    // The bottom of it, which he took up after him.
    let mut g = Geo::default();
    planks(&mut g, 1.02, -(HINGE - 0.30), -0.03, 53);
    g.at(v3(0.0, -2.05, -0.012), |g| slate(g, 0.74));
    let bare = g.mesh.clone();
    g.at(v3(0.0, -2.05, -0.012), |g| rose(g, 0.74));
    let at = AT + v3(0.0, HINGE, F);
    let me = part(w, "oak-stair", area, Iso::new(at, Quat::from_rotation_x(PI)), g.mesh, Motion::Turn { axis: Vec3::X, angle: PI }, Drive::Flag("oak-down"), 0.24, Noise::Wood);
    w.meshes.push(bare);
    w.parts[me].hull = Some(w.meshes.len() - 1);
    w.parts[me].plumb = true;
    w.roses.push(Rose { area, part: Some(me), pose: Iso::new(v3(0.0, -2.05, 0.030), Quat::IDENTITY), r: 0.74 });

    // The plate on the limb, and a shutter over it.
    let p = turned(F + 1.72);
    plate_at(w, b, area, "plate under the limb", Iso::new(p.p, p.q), 0.72);
    let mut g = Geo::default();
    g.mat(Mat::Wood, shade(BOARDS, 0.7));
    for k in 0..6 {
        let x = -0.80 + 1.6 * k as f32 / 6.0;
        g.bevel(v3(x + 0.004, -0.80, 0.047), v3(x + 1.6 / 6.0 - 0.004, 0.80, 0.072), 0.004);
    }
    g.mat(Mat::Iron, IRON);
    for y in [-0.6f32, 0.6] {
        g.bevel(v3(-0.80, y - 0.03, 0.070), v3(0.80, y + 0.03, 0.080), 0.002);
    }
    part(w, "oak-shutter", area, p, g.mesh, Motion::Slide(Vec3::Z * 1.72), Drive::Flag("oak-shutter-open"), 0.8, Noise::Wood);
    let cord = AT + v3(0.84, 0.0, F + 0.95);
    b.ghost("cord", Support::Hangs, |g| {
        g.mat(Mat::Leather, [0.60, 0.50, 0.32]);
        g.bar(cord + Vec3::Y * G, cord + Vec3::Y * (G - 1.05), 0.008, 0.008, 6);
        g.mat(Mat::Wood, [0.55, 0.20, 0.14]);
        g.at(cord + Vec3::Y * (G - 1.20), |g| g.lathe(&[v2(0.0, 0.0), v2(0.022, 0.005), v2(0.030, 0.04), v2(0.018, 0.11), v2(0.026, 0.15), v2(0.0, 0.16)], 12));
    });
    b.interact(Interact::new("oak-cord", "Pull the cord", Verb::Set("oak-shutter-open"), cord + Vec3::Y * (G - 1.12), 0.26, 2.6).until("oak-shutter-open"));
    // At the end of the gallery, for whoever is standing on it.
    let end = AT + v3(0.0, G - 2.32, OUT - 0.02);
    b.solid("end of the walk", Support::Hangs, |g| {
        g.mat(Mat::Wood, shade(BOARDS, 0.78));
        for s in [-1.0f32, 1.0] {
            g.bevel(AT + v3(s * 1.05 - 0.035, G - 2.72, OUT - 0.07), AT + v3(s * 1.05 + 0.035, G + 0.02, OUT), 0.006);
        }
        g.bevel(AT + v3(-1.18, G - 2.76, OUT - 0.07), AT + v3(1.18, G - 2.68, OUT), 0.006);
    });
    board(b, "end of the gallery", Iso::new(end + v3(0.0, -0.24, -0.040), Quat::from_rotation_z(PI) * Quat::from_rotation_y(PI)), (1.30, 0.24), 0.078, "LAMPMAN ONLY PAST HERE\nMind the sky", [0.30, 0.22, 0.15], [3.4, 3.1, 2.4]);

    winch(w, b, area);

    // What is overhead, for anybody who falls against it.
    b.rough("the sky", Support::Floats, |g| {
        g.mat(Mat::Wood, [1.0; 3]);
        let far = 45.0;
        let (lo, hi) = (HATCH - HALF, HATCH + HALF);
        for (x0, x1, z0, z1) in [(-far, far, -far, lo.z), (-far, far, hi.z, far), (-far, lo.x, lo.z, hi.z), (hi.x, far, lo.z, hi.z)] {
            g.boxy(v3(x0, SKY, z0), v3(x1, SKY + 0.5, z1));
        }
    });
    b.solid("hatch frame", Support::Floats, |g| {
        g.mat(Mat::Wood, [0.30, 0.24, 0.18]);
        let o = HALF + 0.16;
        for (lo, hi) in [(v3(-o, -0.10, -o), v3(o, 0.04, -HALF)), (v3(-o, -0.10, HALF), v3(o, 0.04, o)), (v3(-o, -0.10, -HALF), v3(-HALF, 0.04, HALF)), (v3(HALF, -0.10, -HALF), v3(o, 0.04, HALF))] {
            g.bevel(HATCH + lo, HATCH + hi, 0.02);
        }
    });
    b.ghost("rope ladder", Support::Floats, |g| {
        let z = HATCH.z - HALF + 0.05;
        let n = 34;
        let at = |k: f32| v3(HATCH.x + 0.10 * (k * 0.31).sin() * k / 20.0, SKY - 0.05 - 0.36 * k, z + 0.10 * (k * 0.23).sin() * k / 20.0);
        g.mat(Mat::Leather, [0.42, 0.35, 0.24]);
        for s in [-1.0f32, 1.0] {
            let way: Vec<Vec3> = (0..=n).map(|k| at(k as f32) + Vec3::X * s * 0.21).collect();
            g.sweep(&ngon(5, 0.013, 0.0), &way, Vec3::Z, false, true);
        }
        for k in 1..n {
            if k == 19 || k == 27 {
                continue;
            }
            let tip = if k == 23 { 0.12 } else { 0.0 };
            g.mat(Mat::Wood, shade(BOARDS, 0.8 + 0.06 * (k % 4) as f32));
            g.bar(at(k as f32) + v3(-0.25, tip, 0.0), at(k as f32) + v3(0.25, -tip, 0.0), 0.017, 0.017, 6);
        }
    });
    b.portal("sky", hatch(), LID);
    b.opening_up("along the underside of the limb", Vec3::NEG_Y, &[AT + v3(0.0, G, F + 1.0), AT + v3(0.0, G, OUT - 0.2)]);
    b.a.triggers.push(Trigger { id: "on-the-sky", center: v3(0.0, SKY - 1.1, 0.0), half: v3(40.0, 0.8, 40.0), text: "You have landed on the afternoon. It is canvas, painted, stretched over boards, and it could do with sweeping.", checkpoint: false });
    b.a.triggers.push(Trigger { id: "up-the-oak", center: AT + v3(0.0, 8.0, F + 1.0), half: v3(1.5, 2.4, 1.2), text: "The whole green stands up in front of you like a picture on a wall. There are cups on the table. None of them falls off.", checkpoint: false });
    leaves
}

fn mix2(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// The winch at the foot of it.
fn winch(w: &mut World, b: &mut AreaBuilder, area: usize) {
    b.solid("winch", Support::Rests, |g| g.at(WINCH, |g| {
        g.mat(Mat::Carved, COPING);
        g.bevel(v3(-0.55, -0.1, -0.42), v3(0.55, 0.14, 0.42), 0.02);
        g.mat(Mat::Iron, IRON);
        for s in [-1.0f32, 1.0] {
            for z in [-0.28f32, 0.28] {
                g.bar(v3(s * 0.30, 0.13, z), v3(s * 0.30, 0.94, z * 0.18), 0.024, 0.022, 7);
            }
            g.place(v3(s * 0.30, 0.92, 0.0), Quat::from_rotation_z(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.035), v2(0.062, -0.035), v2(0.062, 0.035), v2(0.0, 0.035)], 16));
        }
        g.place(v3(0.0, 0.92, 0.0), Quat::from_rotation_z(FRAC_PI_2), |g| {
            g.lathe(&[v2(0.0, -0.265), v2(0.15, -0.265), v2(0.15, -0.245), v2(0.095, -0.24), v2(0.095, 0.24), v2(0.15, 0.245), v2(0.15, 0.265), v2(0.0, 0.265)], 20);
            g.mat(Mat::Leather, [0.55, 0.45, 0.29]);
            for k in 0..14 {
                let y = -0.22 + 0.44 * k as f32 / 13.0;
                g.at(Vec3::Y * y, |g| g.lathe(&[v2(0.093, -0.017), v2(0.115, 0.0), v2(0.093, 0.017)], 18));
            }
        });
        g.mat(Mat::Iron, [0.42, 0.42, 0.40]);
        g.boxy(v3(-0.46, 0.902, -0.018), v3(-0.30, 0.938, 0.018));
    }));
    b.ghost("winch rope", Support::Fixed, |g| {
        g.mat(Mat::Leather, [0.55, 0.45, 0.29]);
        let (a, c) = (WINCH + v3(0.05, 1.0, 0.05), AT + v3(-1.30, 9.3, F + 0.15));
        g.bar(a, c, 0.012, 0.012, 6);
        g.mat(Mat::Iron, IRON);
        g.place(c, Quat::from_rotation_z(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.03), v2(0.10, -0.03), v2(0.07, 0.0), v2(0.10, 0.03), v2(0.0, 0.03)], 16));
        g.bar(c, AT + v3(-1.05, 9.3, F - 0.05), 0.02, 0.02, 6);
        g.mat(Mat::Leather, [0.55, 0.45, 0.29]);
        g.bar(c, AT + v3(-1.06, HINGE + 3.4, F + 0.10), 0.012, 0.012, 6);
    });
    // Where the crank goes. It is in the Lampman's kitchen.
    let mut g = Geo::default();
    g.mat(Mat::Iron, [0.40, 0.40, 0.38]);
    g.bevel(v3(-0.002, -0.034, -0.034), v3(0.030, 0.034, 0.034), 0.004);
    w.meshes.push(g.mesh);
    w.nodes.push(Node { name: "winch shaft", area, pose: Iso::new(SHAFT, Quat::IDENTITY), axis: Vec3::X, mesh: w.meshes.len() - 1, ..Default::default() });
    b.interact(Interact::new("winch", "Look at the winch", Verb::Listen(&["A rope goes up from the drum into the tree, to the bottom of a stair that somebody has folded up out of reach. The shaft ends in a square, and there is no crank on it.", "Square, about an inch across. Your fingers are not."]), SHAFT, 0.30, 2.3).until("crank-on"));
    b.interact(Interact::new("wind", "Turn the crank", Verb::Set("oak-down"), SHAFT + v3(-0.1, 0.0, 0.0), 0.40, 2.3).after("crank-on").until("oak-down"));
}

/// The crank: its square socket at the origin, and the handle towards -x.
pub fn crank() -> Mesh {
    let mut g = Geo::default();
    g.mat(Mat::Iron, [0.36, 0.35, 0.33]);
    g.bevel(v3(-0.045, -0.034, -0.034), v3(0.035, 0.034, 0.034), 0.006);
    let arm = [v3(-0.022, -0.02, 0.0), v3(-0.030, -0.12, 0.0), v3(-0.034, -0.26, 0.0), v3(-0.034, -0.30, 0.0)];
    g.sweep(&[v2(-0.012, -0.022), v2(0.012, -0.022), v2(0.012, 0.022), v2(-0.012, 0.022)], &arm, Vec3::Z, false, true);
    g.mat(Mat::Wood, [0.50, 0.33, 0.19]);
    g.place(v3(-0.045, -0.285, 0.0), Quat::from_rotation_z(FRAC_PI_2), |g| g.lathe(&[v2(0.0, 0.0), v2(0.014, 0.002), v2(0.019, 0.03), v2(0.016, 0.09), v2(0.020, 0.13), v2(0.0, 0.145)], 12));
    g.mesh
}
