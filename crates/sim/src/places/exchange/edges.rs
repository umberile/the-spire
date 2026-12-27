//! Where the street stops. Across every way round the back of it stands
//! something a harbour would have there anyhow: a net loft, a timber yard, two
//! locked passages beside the Exchange, and the wall the fishmarket backs on to.

use super::street::{leaf, sign, HALL, QUAY};
use super::town::*;
use crate::geo::*;
use crate::level::*;
use crate::places::figures::ball;
use crate::places::gothic::{shade, Tint};
use crate::places::props::BRASS;
use crate::rng::Rng;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The quay seen from the bottom, which is where both ends of it are measured from.
const UP: f32 = QUAY - BED;
/// Halfway from the harbour wall to the first house, and how far that is.
const MID: f32 = 9.12;
const HALF: f32 = 5.93;
const TAR: Tint = [0.105, 0.120, 0.115];
const STONE: Tint = [0.52, 0.54, 0.48];

pub fn build(b: &mut AreaBuilder) {
    net_loft(b);
    timber_yard(b);
    for s in [-1.0f32, 1.0] {
        passage(b, s);
    }
    market_back(b);
    // And if somebody has found a way round or over all the same, it is no
    // place to be left: behind the houses there is no door to come back by.
    let far = 400.0;
    b.a.turned = "Nothing that way but the backs of things. You are where you last stood.";
    b.a.beyond.extend([
        // The roofs, and the top of the harbour wall. Not the air over the
        // wreck: whoever finds a way up her rigging is welcome to it.
        (v3(-far, 2.2, 3.7), v3(far, far, 27.0)),
        (v3(-far, 2.2, 27.0), v3(-6.6, far, 53.5)),
        (v3(8.0, 2.2, 27.0), v3(far, far, 53.5)),
        (v3(-far, 2.2, 53.5), v3(far, far, far)),
        (v3(-far, 4.0, -far), v3(far, far, 3.7)),
        (v3(8.0, 1.3, 57.0), v3(22.0, far, 77.0)),
        // Behind the west side, the east side, the market, and the Exchange.
        (v3(-far, -far, 3.2), v3(-13.6, far, far)),
        (v3(13.6, -far, 3.2), v3(far, far, 56.5)),
        (v3(21.5, -far, 56.5), v3(far, far, 77.5)),
        (v3(13.6, -far, 77.5), v3(far, far, far)),
        (v3(-far, -far, HALL.z + 0.7), v3(far, far, far)),
    ]);
}

/// Tarred boards, each lapped over the one below, on the face z = 0. `wide` is
/// how far they reach to either side at a height.
fn boards(g: &mut Geo, r: &mut Rng, y0: f32, y1: f32, wide: &dyn Fn(f32) -> f32, holes: &[Hole], paint: Tint) {
    let n = ((y1 - y0) / 0.23).round() as usize;
    for k in 0..n {
        let (a, c) = (y0 + (y1 - y0) * k as f32 / n as f32, y0 + (y1 - y0) * (k + 1) as f32 / n as f32);
        let half = wide(c);
        let mut x = -half;
        let mut cuts: Vec<(f32, f32)> = holes.iter().filter(|h| h.sill < c - 0.02 && h.spring > a + 0.02).map(|h| (h.x - h.w * 0.5, h.x + h.w * 0.5)).collect();
        cuts.push((half, half));
        cuts.sort_by(|p, q| p.0.total_cmp(&q.0));
        for (from, to) in cuts {
            while x < from - 0.01 {
                let end = if from - x < 3.6 { from } else { x + r.range(1.6, 3.2) };
                g.mat(Mat::Wood, shade(paint, r.range(0.72, 1.30)));
                g.quad(v3(x, a, 0.042), v3(end, a, 0.042), v3(end, c + 0.01, 0.012), v3(x, c + 0.01, 0.012));
                g.quad(v3(x, a, 0.0), v3(end, a, 0.0), v3(end, a, 0.042), v3(x, a, 0.042));
                x = end;
            }
            x = to;
        }
    }
}

/// A frame of plain boards round an opening.
fn frame(g: &mut Geo, h: &Hole, paint: Tint) {
    g.mat(Mat::Wood, paint);
    let (l, r) = (h.x - h.w * 0.5, h.x + h.w * 0.5);
    for x in [l - 0.13, r - 0.005] {
        g.bevel(v3(x, h.sill - 0.03, -0.03), v3(x + 0.135, h.spring + 0.02, 0.070), 0.008);
    }
    g.bevel(v3(l - 0.19, h.spring - 0.006, -0.03), v3(r + 0.19, h.spring + 0.16, 0.095), 0.010);
    g.bevel(v3(l - 0.19, h.sill - 0.10, -0.03), v3(r + 0.19, h.sill + 0.004, 0.105), 0.010);
}

/// A pair of doors, shut, filling an opening.
fn shut(g: &mut Geo, h: &Hole, z: f32, paint: Tint, rows: usize) {
    let m = leaf(h.w * 0.5, h.spring - h.sill, paint, rows);
    g.at(v3(h.x - h.w * 0.5, h.sill, z), |g| g.add(&m));
    g.place(v3(h.x + h.w * 0.5, h.sill, z), Quat::from_rotation_y(PI), |g| g.add(&m));
}

/// Netting: diamonds of twine on a surface given by how far along and how far
/// down it is, both 0 to 1.
fn netting(g: &mut Geo, nu: usize, nv: usize, on: &dyn Fn(f32, f32) -> Vec3) {
    let at = |i: f32, j: usize| on((i / nu as f32).clamp(0.0, 1.0), j as f32 / nv as f32);
    for j in 0..nv {
        let shift = (j % 2) as f32 * 0.5;
        for i in 0..=nu {
            let a = at(i as f32 + shift, j);
            for d in [-0.5f32, 0.5] {
                let c = at(i as f32 + shift + d, j + 1);
                if a.distance(c) > 0.02 {
                    g.sweep(&ngon(3, 0.0075, 0.0), &[a, c], v3(0.3, 1.0, 0.2).normalize(), false, false);
                }
            }
        }
    }
    let foot: Vec<Vec3> = (0..=nu * 2).map(|i| on(i as f32 / (nu * 2) as f32, 1.0)).collect();
    g.sweep(&ngon(5, 0.014, 0.0), &foot, Vec3::Y, false, true);
}

/// West of the steps: three floors of tarred boards, for making and mending.
fn net_loft(b: &mut AreaBuilder) {
    let at = Iso::yaw(v3(-13.0, BED, MID), FRAC_PI_2);
    let (eaves, rise) = (8.4f32, 3.7f32);
    let cart = Hole { x: -3.2, w: 2.8, sill: -0.08, spring: 2.45, rise: 0.0 };
    let door = Hole { x: 4.15, w: 1.10, sill: UP, spring: UP + 2.1, rise: 0.0 };
    let loft = Hole { x: 0.0, w: 1.5, sill: 6.35, spring: 8.10, rise: 0.0 };
    let mut wins: Vec<Hole> = [1.35f32, -2.2, -4.5].map(|x| Hole { x, w: 1.1, sill: 4.25, spring: 5.45, rise: 0.0 }).to_vec();
    wins.extend([-3.4f32, 3.4].map(|x| Hole { x, w: 1.0, sill: 6.65, spring: 7.80, rise: 0.0 }));
    let mut all = wins.clone();
    all.extend([door, loft]);
    let trim = [0.40, 0.41, 0.36];
    let paint = [0.10, 0.17, 0.16];
    b.solid("net loft", Support::Rests, |g| g.place(at.p, at.q, |g| {
        let mut r = Rng::new(1871);
        g.mat(Mat::Rubble, [0.46, 0.47, 0.42]);
        g.at(v3(0.0, 0.0, -0.13), |g| g.front(-HALF, HALF, -0.6, 3.08, 0.26, &[cart]));
        g.mat(Mat::Wood, shade(TAR, 0.6));
        g.at(v3(0.0, 0.0, -0.13), |g| g.front(-HALF, HALF, 3.08, eaves, 0.26, &all));
        g.boxy(v3(-HALF, -0.6, -7.2), v3(HALF, eaves, -0.26));
        cut(g, &[v2(-HALF, eaves), v2(HALF, eaves), v2(0.0, eaves + rise)], -7.2, 0.0);
        boards(g, &mut r, 3.30, eaves + rise, &|y| if y < eaves { HALF } else { (HALF * (1.0 - (y - eaves) / rise)).max(0.05) }, &all, TAR);
        // The beam the boards start from, a band between the floors, corner posts.
        g.mat(Mat::Wood, shade(TIMBER, 0.9));
        g.bevel(v3(-HALF + 0.006, 3.02, -0.05), v3(HALF - 0.006, 3.30, 0.10), 0.02);
        g.mat(Mat::Wood, trim);
        g.bevel(v3(-HALF + 0.006, 5.98, -0.02), v3(HALF - 0.006, 6.14, 0.09), 0.012);
        for x in [-HALF + 0.096, HALF - 0.096] {
            g.bevel(v3(x - 0.09, 3.30, -0.02), v3(x + 0.09, eaves, 0.10), 0.012);
        }
        for h in &all {
            frame(g, h, trim);
        }
        // Its big doors, which have silted up a little, under a balk of oak.
        g.mat(Mat::Carved, shade(STONE, 1.1));
        for s in [-1.0f32, 1.0] {
            let x = cart.x + s * (cart.w * 0.5 + 0.162);
            g.bevel(v3(x - 0.17, -0.58, -0.05), v3(x + 0.17, cart.spring, 0.09), 0.02);
        }
        g.mat(Mat::Wood, TIMBER);
        g.bevel(v3(cart.x - 1.95, cart.spring, -0.05), v3(cart.x + 1.95, cart.spring + 0.32, 0.14), 0.02);
        shut(g, &cart, -0.12, paint, 2);
        // A door on the quay, and the one the nets go in and out by.
        let one = leaf(door.w, door.spring - door.sill, paint, 3);
        g.at(v3(door.x - door.w * 0.5, door.sill, -0.10), |g| g.add(&one));
        g.mat(Mat::Gilt, shade(BRASS, 0.7));
        g.at(v3(door.x + 0.40, door.sill + 1.02, 0.0), |g| g.with(Affine3A::from_scale(Vec3::splat(0.045)), |g| ball(g, 10)));
        g.mat(Mat::Carved, shade(STONE, 1.05));
        g.bevel(v3(door.x - 0.80, UP - 0.05, -0.02), v3(door.x + 0.80, UP + 0.10, 0.42), 0.02);
        shut(g, &loft, -0.12, paint, 2);
        for (i, h) in wins.iter().enumerate() {
            // One lamp left on, by whoever thought they would be back.
            let pane = if i == 3 { (Mat::Glow, [0.150, 0.082, 0.030]) } else { (Mat::Marble, WET) };
            window(g, v3(h.x, h.sill, 0.0), h.w, h.spring - h.sill, 0.18, (3, 3), trim, pane);
            if i >= 3 {
                let m = shutter(h.w * 0.5, h.spring - h.sill, paint);
                for s in [-1.0f32, 1.0] {
                    g.place(v3(h.x + s * (h.w * 0.5 + 0.14), h.sill, if s > 0.0 { 0.045 } else { 0.107 }), if s > 0.0 { Quat::IDENTITY } else { Quat::from_rotation_y(PI) }, |g| g.add(&m));
                }
            }
        }
        // Slates, and the boards along the edge of them.
        let (o, z0, z1) = (0.38f32, 0.42f32, -7.3f32);
        let k = rise / HALF;
        g.mat(Mat::Slate, [0.34, 0.39, 0.41]);
        for s in [-1.0f32, 1.0] {
            let (e, t) = ((s * (HALF + o), eaves - o * k + 0.10), (0.0, eaves + rise + 0.10));
            let p = [v3(e.0, e.1, z0), v3(t.0, t.1, z0), v3(t.0, t.1, z1), v3(e.0, e.1, z1)];
            if s < 0.0 { g.quad(p[0], p[1], p[2], p[3]) } else { g.quad(p[3], p[2], p[1], p[0]) }
            let d = Vec3::NEG_Y * 0.10;
            if s < 0.0 { g.quad(p[3] + d, p[2] + d, p[1] + d, p[0] + d) } else { g.quad(p[0] + d, p[1] + d, p[2] + d, p[3] + d) }
        }
        g.mat(Mat::Wood, trim);
        for s in [-1.0f32, 1.0] {
            let p = [v3(s * (HALF + o), eaves - o * k + 0.02, z0 - 0.03), v3(0.0, eaves + rise + 0.02, z0 - 0.03)];
            g.sweep(&[v2(-0.035, -0.17), v2(0.035, -0.17), v2(0.035, 0.12), v2(-0.035, 0.12)], &if s > 0.0 { [p[0], p[1]] } else { [p[1], p[0]] }, Vec3::Y, false, true);
        }
        // The hoist.
        g.mat(Mat::Wood, TIMBER);
        g.bevel(v3(-0.11, 8.62, -0.3), v3(0.11, 8.86, 1.75), 0.02);
        g.bar(v3(0.0, 8.30, 0.03), v3(0.0, 8.68, 0.95), 0.06, 0.06, 7);
        g.mat(Mat::Iron, IRON);
        g.bar(v3(0.0, 8.66, 1.50), v3(0.0, 8.30, 1.50), 0.022, 0.022, 7);
        g.mat(Mat::Bark, [0.34, 0.28, 0.20]);
        g.bar(v3(0.0, 8.32, 1.50), v3(0.0, 7.75, 1.50), 0.018, 0.018, 6);
        // A pole on brackets, for drying on.
        g.mat(Mat::Wood, shade(TIMBER, 1.2));
        for x in [-5.45f32, -3.35, -1.15] {
            g.bar(v3(x, 5.93, 0.0), v3(x, 5.93, 0.72), 0.045, 0.040, 7);
            g.bar(v3(x, 5.52, 0.02), v3(x, 5.90, 0.52), 0.032, 0.032, 6);
        }
        g.bar(v3(-5.75, 5.99, 0.62), v3(-0.85, 5.99, 0.62), 0.045, 0.040, 9);
    }));
    // What is on the hook, and what is over the pole.
    b.ghost("nets", Support::Hangs, |g| g.place(at.p, at.q, |g| {
        g.at(v3(0.0, 7.82, 1.50), |g| super::bell::net(g, 0.42, 1.15, 1872));
        // A toggle through the neck of it.
        g.mat(Mat::Wood, TIMBER);
        g.bar(v3(-0.15, 7.755, 1.50), v3(0.15, 7.755, 1.50), 0.022, 0.022, 7);
        g.mat(Mat::Bark, [0.34, 0.29, 0.20]);
        let over = |x0: f32, x1: f32, front: f32, seed: f32| move |u: f32, v: f32| {
            // Over the pole and down either side of it, the long side outwards.
            let l = v * (front + 0.55) - 0.55;
            let sway = 0.05 * (u * 9.0 + seed).sin() + 0.03 * (u * 23.0 + v * 4.0 + seed).sin();
            let y = 6.045 - l.abs() + 0.10 * l.max(0.0) * (u * 5.0 + seed).sin();
            v3(x0 + (x1 - x0) * u + 0.05 * (v * 7.0 + seed).sin() * l.max(0.0), y, 0.62 + if l < 0.0 { -0.055 } else { 0.055 } + sway * l.abs())
        };
        netting(g, 15, 17, &over(-5.55, -3.05, 1.75, 0.4));
        g.mat(Mat::Bark, [0.24, 0.26, 0.20]);
        netting(g, 11, 14, &over(-2.95, -1.10, 1.30, 2.6));
    }));
    b.solid("glass floats", Support::Fixed, |g| g.place(at.p, at.q, |g| {
        // By the door on a nail, in the netting they came in.
        let nail = v3(5.18, UP + 1.95, 0.05);
        g.mat(Mat::Iron, IRON);
        g.bar(nail - Vec3::Z * 0.06, nail + Vec3::Z * 0.10, 0.012, 0.012, 6);
        for (dx, dy, s, c) in [(0.0f32, -0.42f32, 0.15f32, [0.10f32, 0.26, 0.20]), (-0.17, -0.66, 0.13, [0.09, 0.20, 0.24]), (0.15, -0.70, 0.14, [0.16, 0.26, 0.12]), (0.0, -0.93, 0.12, [0.10, 0.24, 0.22])] {
            let p = nail + v3(dx, dy, 0.10);
            g.mat(Mat::Marble, c);
            g.at(p, |g| g.with(Affine3A::from_scale(Vec3::splat(s)), |g| ball(g, 14)));
            g.mat(Mat::Bark, [0.34, 0.28, 0.20]);
            for q in 0..3 {
                let a = PI * q as f32 / 3.0;
                let ring: Vec<Vec3> = (0..16).map(|i| { let t = TAU * i as f32 / 16.0; p + v3(a.cos() * t.sin(), t.cos(), a.sin() * t.sin()) * (s + 0.004) }).collect();
                g.sweep(&ngon(4, 0.008, 0.0), &ring, v3(-a.sin(), 0.0, a.cos()), true, false);
            }
            g.bar(p + Vec3::Y * s, nail + Vec3::Z * 0.08, 0.007, 0.007, 4);
        }
    }));
    sign(b, "net loft board", Iso::new(at.point(v3(2.78, UP + 1.55, 0.05)), at.q), 0.98, 0.56, 0.082, "NETS\nmended while\nyou wait");
    b.solid("loft goods", Support::Rests, |g| {
        let y = QUAY - 0.012;
        for (x, z, a) in [(-12.45f32, 8.55f32, 1.45f32), (-12.40, 8.0, 1.66)] {
            g.place(v3(x, y, z), Quat::from_rotation_y(a), pot);
        }
        g.at(v3(-12.55, y, 6.70), |g| cask(g, 0.30, 0.84, false));
        g.at(v3(-12.05, y, 7.10), |g| basket(g, 0.26, 0.24));
    });
    growth(b, "loft weed", at, 40, &[(-HALF + 0.2, HALF - 0.3, 3.02, 0.10), (-HALF + 0.3, 1.9, 5.98, 0.09)], &|x, y| (x > -HALF + 0.15 && x < -0.4 && !(-4.95..=-1.45).contains(&x) && y < 2.9).then_some(0.0));
}

/// Weed from the ledges, and barnacles as high as the water used to stand.
fn growth(b: &mut AreaBuilder, name: &str, at: Iso, n: usize, ledges: &[(f32, f32, f32, f32)], face: &dyn Fn(f32, f32) -> Option<f32>) {
    b.ghost(name, Support::Fixed, |g| g.place(at.p, at.q, |g| {
        let mut r = Rng::new(name.len() as u64 * 97);
        for &(x0, x1, y, z) in ledges {
            for _ in 0..((x1 - x0) * 0.9) as usize {
                let (p, k) = (v3(r.range(x0, x1), y + 0.01, z), 1 + r.int(3));
                weed(g, &mut r, p, k);
            }
        }
        barnacles(g, &mut r, -HALF - 5.0, HALF + 5.0, 2.2, n * 3, face);
    }));
}

/// East of the steps: a yard for timber that came by water, and still smells of it.
fn timber_yard(b: &mut AreaBuilder) {
    let at = Iso::yaw(v3(13.0, BED, MID), -FRAC_PI_2);
    let top = 5.85f32;
    let gate = Hole { x: 3.05, w: 3.5, sill: -0.08, spring: 3.05, rise: 0.0 };
    b.solid("timber yard", Support::Rests, |g| g.place(at.p, at.q, |g| {
        g.mat(Mat::Rubble, [0.50, 0.44, 0.38]);
        g.at(v3(0.0, 0.0, -0.25), |g| g.front(-HALF, HALF, -0.6, top, 0.5, &[gate]));
        // Nothing to be seen through the gate but the back of it.
        g.mat(Mat::Ash, [0.02, 0.025, 0.028]);
        g.boxy(v3(gate.x - 1.9, -0.6, -0.62), v3(gate.x + 1.9, 3.2, -0.50));
        g.mat(Mat::Carved, STONE);
        g.bevel(v3(-HALF, top, -0.60), v3(HALF, top + 0.17, 0.10), 0.03);
        g.bevel(v3(-HALF + 0.3, -0.58, -0.02), v3(gate.x - 2.2, 0.62, 0.10), 0.02);
        // Gateposts, taller than the wall, each with something round on it.
        for s in [-1.0f32, 1.0] {
            let x = gate.x + s * (gate.w * 0.5 + 0.27);
            g.bevel(v3(x - 0.30, -0.58, -0.55), v3(x + 0.30, 0.66, 0.24), 0.03);
            g.bevel(v3(x - 0.26, 0.60, -0.52), v3(x + 0.26, top + 0.62, 0.19), 0.025);
            g.bevel(v3(x - 0.34, top + 0.60, -0.60), v3(x + 0.34, top + 0.78, 0.27), 0.03);
            g.at(v3(x, top + 0.78, -0.16), |g| {
                g.lathe(&[v2(0.20, 0.0), v2(0.17, 0.05), v2(0.10, 0.09), v2(0.11, 0.13)], 16);
                g.at(Vec3::Y * 0.36, |g| g.with(Affine3A::from_scale(Vec3::splat(0.25)), |g| ball(g, 16)));
            });
        }
        g.mat(Mat::Wood, TIMBER);
        g.bevel(v3(gate.x - 2.0, gate.spring, -0.47), v3(gate.x + 2.0, gate.spring + 0.36, 0.12), 0.02);
        shut(g, &gate, -0.14, [0.17, 0.11, 0.07], 3);
        g.mat(Mat::Iron, IRON);
        // A bar across it, and its two staples.
        g.bevel(v3(gate.x - 1.62, 1.34, -0.09), v3(gate.x + 1.62, 1.46, -0.02), 0.01);
        for x in [gate.x - 0.7, gate.x + 0.7] {
            g.bevel(v3(x - 0.05, 1.26, -0.10), v3(x + 0.05, 1.54, 0.01), 0.008);
        }
    }));
    // A drying shed behind, with the boards in it laid open to the air.
    b.solid("drying shed", Support::Rests, |g| g.place(at.p, at.q, |g| {
        let mut r = Rng::new(612);
        let (z0, z1) = (-1.35f32, -4.9f32);
        g.mat(Mat::Wood, shade(TIMBER, 0.85));
        for x in [-5.4f32, -1.8, 1.8, 5.4] {
            for z in [z0, z1] {
                g.bevel(v3(x - 0.11, -0.7, z - 0.11), v3(x + 0.11, 8.75, z + 0.11), 0.015);
            }
            g.bevel(v3(x - 0.08, 4.30, z1), v3(x + 0.08, 4.48, z0), 0.01);
            // Braces up to the plate.
            for s in [-1.0f32, 1.0] {
                if (x + s * 0.9).abs() < 5.6 {
                    g.bar(v3(x, 7.75, z0), v3(x + s * 0.85, 8.60, z0), 0.055, 0.055, 6);
                }
            }
        }
        for z in [z0, z1] {
            g.bevel(v3(-5.9, 8.55, z - 0.10), v3(5.9, 8.75, z + 0.10), 0.015);
            g.bevel(v3(-5.5, 4.40, z - 0.09), v3(5.5, 4.56, z + 0.09), 0.015);
        }
        for bay in 0..3 {
            let x0 = -5.24 + 3.6 * bay as f32;
            let high = [19usize, 13, 17][bay];
            for k in 0..high {
                let y = 4.56 + 0.165 * k as f32;
                g.mat(Mat::Wood, shade([0.42, 0.36, 0.27], r.range(0.8, 1.2)));
                // Laths between the layers, and the layer.
                for x in [x0 + 0.25, x0 + 1.64, x0 + 3.02] {
                    g.boxy(v3(x - 0.03, y - 0.002, z1 + 0.05), v3(x + 0.03, y + 0.087, z0 - 0.05));
                }
                for (a, c) in [(-0.14f32, -1.10f32), (-1.18, -2.30), (-2.38, -3.40)] {
                    g.mat(Mat::Wood, shade([0.50, 0.40, 0.27], r.range(0.62, 1.15)));
                    g.boxy(v3(x0 + r.range(0.0, 0.16), y + 0.085, z0 + c), v3(x0 + 3.26 - r.range(0.0, 0.18), y + 0.165, z0 + a));
                }
            }
        }
        g.mat(Mat::Slate, [0.36, 0.40, 0.41]);
        let (zm, y0, y1) = ((z0 + z1) * 0.5, 8.55f32, 10.35f32);
        let x = HALF + 0.15;
        for (s, z) in [(1.0f32, z0 + 0.75), (-1.0, z1 - 0.75)] {
            let p = [v3(-x, y0, z), v3(x, y0, z), v3(x, y1, zm), v3(-x, y1, zm)];
            let d = Vec3::NEG_Y * 0.09;
            if s > 0.0 {
                g.quad(p[0], p[1], p[2], p[3]);
                g.quad(p[3] + d, p[2] + d, p[1] + d, p[0] + d);
                g.quad(p[0] + d, p[1] + d, p[1], p[0]);
            } else {
                g.quad(p[1], p[0], p[3], p[2]);
                g.quad(p[2] + d, p[3] + d, p[0] + d, p[1] + d);
            }
        }
        g.mat(Mat::Wood, shade(TIMBER, 0.7));
        for e in [-x + 0.05, x - 0.05] {
            let p = [v3(e, y0 - 0.1, z0 + 0.7), v3(e, y0 - 0.1, z1 - 0.7), v3(e, y1 - 0.06, zm)];
            g.tri(p[0], p[1], p[2]);
            g.tri(p[1], p[0], p[2]);
        }
        g.bar(v3(-x, y1 - 0.02, zm), v3(x, y1 - 0.02, zm), 0.06, 0.06, 7);
    }));
    // A derrick, for getting it over the wall, with the last of a cargo on it.
    let (foot, tip) = (v3(-3.6, -0.6, -0.95), v3(-2.7, 11.1, 2.55));
    b.solid("derrick", Support::Rests, |g| g.place(at.p, at.q, |g| {
        g.mat(Mat::Wood, shade(TIMBER, 1.05));
        g.bar(foot, foot.with_y(10.4), 0.20, 0.14, 12);
        let heel = foot.with_y(6.9);
        g.bar(heel, tip, 0.13, 0.085, 10);
        g.mat(Mat::Iron, IRON);
        for y in [6.8f32, 7.05, 10.1, 10.3] {
            g.at(foot.with_y(y), |g| g.lathe(&[v2(0.16, 0.0), v2(0.215, 0.0), v2(0.205, 0.09), v2(0.14, 0.09)], 14));
        }
        g.bar(foot.with_y(10.3), tip, 0.022, 0.022, 6);
        g.bar(foot.with_y(10.3), v3(-5.4, 8.65, -4.9), 0.020, 0.020, 6);
        super::people::hanger(g, tip - Vec3::Y * 0.04, v3(tip.x, 8.05, tip.z));
        // Slung twice round, and level, because nobody has touched it since.
        for s in [-1.0f32, 1.0] {
            g.bar(v3(tip.x, 8.10, tip.z), v3(tip.x + s * 0.85, 7.42, tip.z - 0.23), 0.014, 0.014, 5);
            g.bar(v3(tip.x, 8.10, tip.z), v3(tip.x + s * 0.85, 7.42, tip.z + 0.23), 0.014, 0.014, 5);
        }
        let mut r = Rng::new(9);
        for k in 0..4 {
            for q in 0..2 {
                g.mat(Mat::Wood, shade([0.52, 0.42, 0.28], r.range(0.7, 1.1)));
                let e = r.s() * 0.10;
                g.boxy(v3(tip.x - 1.75 + e, 7.10 + 0.082 * k as f32, tip.z - 0.23 + 0.235 * q as f32), v3(tip.x + 1.75 + e, 7.18 + 0.082 * k as f32, tip.z + 0.225 * q as f32));
            }
        }
    }));
    b.solid("deals", Support::Rests, |g| {
        let mut r = Rng::new(31);
        let y = QUAY - 0.013;
        // A pile on the quay, and four stood up against the wall.
        for k in 0..5 {
            for q in 0..4 {
                g.mat(Mat::Wood, shade([0.52, 0.42, 0.28], r.range(0.65, 1.15)));
                let e = r.s() * 0.13;
                g.boxy(v3(11.64 + 0.29 * q as f32, y + 0.082 * k as f32, 5.55 + e), v3(11.92 + 0.29 * q as f32, y + 0.081 + 0.082 * k as f32, 9.0 + e));
            }
        }
        for (k, z) in [4.0f32, 4.27, 4.60, 4.88].into_iter().enumerate() {
            g.mat(Mat::Wood, shade([0.54, 0.44, 0.29], r.range(0.65, 1.15)));
            let long = 2.7 + 0.35 * (k % 3) as f32;
            g.place(v3(12.93 - 0.17 * long, y, z), Quat::from_rotation_z(-0.17) * Quat::from_rotation_y(r.s() * 0.05), |g| g.boxy(v3(-0.045, 0.0, -0.12), v3(0.0, long, 0.12)));
        }
    });
    sign(b, "timber yard board", Iso::new(at.point(v3(gate.x, 4.42, 0.02)), at.q), 2.70, 0.98, 0.215, "GREENWOOD DEALS\ncut this afternoon");
    growth(b, "yard weed", at, 46, &[(-HALF + 0.2, 0.8, top + 0.02, 0.10)], &|x, y| (x > 0.0 && (x < 0.72 || x > 5.45) && x < HALF && y > 0.70).then_some(0.0));
}

/// Beside the Exchange, where a passage goes through to the back of it. `s` is
/// which side.
fn passage(b: &mut AreaBuilder, s: f32) {
    let at = Iso::yaw(v3(s * 11.05, BED, HALL.z), PI);
    let c = shade(STONE, 1.12);
    // Along it x is measured outwards, away from the Exchange.
    let out = -s;
    let arch = Hole { x: out * 0.42, w: 1.15, sill: 0.06, spring: 2.30, rise: 0.575 };
    let high = 4.7f32;
    let name = if s < 0.0 { "west passage" } else { "east passage" };
    let span = |a: f32, c: f32| ((out * a).min(out * c), (out * a).max(out * c));
    b.solid(name, Support::Rests, |g| g.place(at.p, at.q, |g| {
        let (x0, x1) = span(-1.75, 1.75);
        g.mat(Mat::Ashlar, c);
        g.at(v3(0.0, 0.0, -0.20), |g| g.front(x0, x1, -0.6, high, 0.40, &[arch]));
        g.mat(Mat::Ash, [0.02, 0.025, 0.028]);
        g.boxy(v3(arch.x - 0.75, -0.6, -1.5), v3(arch.x + 0.75, 3.1, -0.40));
        // The return, along the end of the last house.
        g.mat(Mat::Ashlar, c);
        let (a, d) = span(1.30, 1.75);
        g.boxy(v3(a, -0.6, 0.0), v3(d, high, 2.75));
        g.mat(Mat::Carved, shade(c, 1.12));
        for (y, o, t) in [(high, 0.09f32, 0.14f32), (high + 0.14, 0.20, 0.16)] {
            g.bevel(v3(x0, y, -0.40 - o), v3(x1, y + t, o), 0.025);
            let (a, d) = span(1.30 - o, 1.75);
            g.bevel(v3(a, y, o - 0.03), v3(d, y + t - 0.002, 2.75), 0.025);
        }
        g.arch_trim(arch, 0.0, &trim_section(0.0, 0.17, 0.06), 14);
        g.bevel(v3(arch.x - 0.11, arch.top() - 0.02, -0.02), v3(arch.x + 0.11, arch.top() + 0.30, 0.11), 0.02);
        g.bevel(v3(arch.x - 0.80, -0.58, -0.38), v3(arch.x + 0.80, 0.072, 0.30), 0.02);
        // Bars, and a lock nobody has ever been seen to open.
        g.mat(Mat::Iron, IRON);
        for k in 0..7 {
            let x = -0.48 + 0.16 * k as f32;
            let y = arch.spring + (0.575f32.powi(2) - x * x).max(0.0).sqrt() - 0.01;
            g.bar(v3(arch.x + x, 0.05, -0.17), v3(arch.x + x, y, -0.17), 0.014, 0.014, 7);
        }
        for y in [0.32f32, 1.22, 2.26] {
            g.boxy(v3(arch.x - 0.585, y - 0.025, -0.19), v3(arch.x + 0.585, y + 0.025, -0.15));
        }
        g.bevel(v3(arch.x + 0.30, 1.02, -0.20), v3(arch.x + 0.50, 1.32, -0.11), 0.012);
        // Spikes along the top.
        for k in 0..16 {
            let x = out * (-1.62 + 0.21 * k as f32);
            g.at(v3(x, high + 0.29, -0.19), |g| g.lathe(&[v2(0.013, 0.0), v2(0.013, 0.26), v2(0.030, 0.30), v2(0.0, 0.46)], 6));
        }
    }));
    let text = if s < 0.0 { "MEMBERS" } else { "FORMER\nMEMBERS" };
    let up = arch.top() + 0.66;
    sign(b, if s < 0.0 { "members" } else { "former members" }, Iso::new(at.point(v3(arch.x, up, 0.01)), at.q), 0.92, 0.38, 0.115, text);
}

/// The wall behind the fishmarket, which has the backs of the next street on
/// the far side of it.
fn market_back(b: &mut AreaBuilder) {
    let at = Iso::yaw(v3(21.43, BED, 67.0), -FRAC_PI_2);
    let c = [0.55, 0.52, 0.45];
    let (half, high) = (10.45f32, 4.66f32);
    let door = Hole { x: 0.0, w: 3.0, sill: 0.112, spring: 2.95, rise: 0.0 };
    let wins: Vec<Hole> = [-7.15f32, -4.85, 4.85, 7.15].map(|x| Hole { x, w: 1.25, sill: 1.35, spring: 2.75, rise: 0.0 }).to_vec();
    b.solid("back of the market", Support::Rests, |g| g.place(at.p, at.q, |g| {
        let mut all = wins.clone();
        all.push(door);
        g.mat(Mat::Rubble, c);
        g.at(v3(0.0, 0.0, -0.17), |g| g.front(-half, half, -0.6, high, 0.34, &all));
        g.boxy(v3(-half, -0.6, -0.46), v3(half, high, -0.34));
        // Round the ends of it to the houses on either side.
        for s in [-1.0f32, 1.0] {
            let (x0, x1) = ((s * half).min(s * (half + 0.32)), (s * half).max(s * (half + 0.32)));
            g.mat(Mat::Rubble, c);
            g.boxy(v3(x0, -0.6, -0.46), v3(x1, high, 2.75));
            g.mat(Mat::Carved, shade(STONE, 1.1));
            g.bevel(v3(x0 - 0.05, high, -0.52), v3(x1 + 0.05, high + 0.13, 2.75), 0.02);
        }
        g.mat(Mat::Carved, shade(STONE, 1.1));
        for (x0, x1) in [(-half, door.x - 1.75), (door.x + 1.75, half)] {
            g.bevel(v3(x0, -0.58, -0.02), v3(x1, 0.72, 0.08), 0.02);
        }
        for h in &wins {
            // Hatches they took the boxes in by.
            g.bevel(v3(h.x - h.w * 0.5 - 0.14, h.sill - 0.13, -0.03), v3(h.x + h.w * 0.5 + 0.14, h.sill + 0.01, 0.14), 0.018);
            g.bevel(v3(h.x - h.w * 0.5 - 0.12, h.spring - 0.008, -0.03), v3(h.x + h.w * 0.5 + 0.12, h.spring + 0.22, 0.06), 0.018);
        }
        for s in [-1.0f32, 1.0] {
            g.bevel(v3(s * 1.66 - 0.17, -0.58, -0.03), v3(s * 1.66 + 0.17, door.spring, 0.09), 0.02);
        }
        g.bevel(v3(-2.05, door.spring, -0.03), v3(2.05, door.spring + 0.34, 0.13), 0.02);
        for (h, paint) in wins.iter().zip([[0.10f32, 0.17, 0.16], [0.20, 0.07, 0.05], [0.10, 0.17, 0.16], [0.19, 0.17, 0.12]]) {
            let m = shutter(h.w * 0.5, h.spring - h.sill, paint);
            g.at(v3(h.x - h.w * 0.5, h.sill, -0.13), |g| g.add(&m));
            g.place(v3(h.x + h.w * 0.5, h.sill, -0.066), Quat::from_rotation_y(PI), |g| g.add(&m));
        }
        shut(g, &door, -0.12, [0.12, 0.16, 0.18], 3);
        g.mat(Mat::Wood, TIMBER);
        g.bevel(v3(-1.35, 1.42, -0.075), v3(1.35, 1.56, 0.005), 0.012);
        g.mat(Mat::Iron, IRON);
        for x in [-0.95f32, 0.95] {
            g.bevel(v3(x - 0.05, 1.36, -0.09), v3(x + 0.05, 1.63, 0.02), 0.008);
        }
        // Hooks on a rail, for whatever was too long for the slabs.
        for (x0, x1) in [(-8.4f32, -3.6f32), (3.6, 8.4)] {
            g.bar(v3(x0, 3.42, 0.16), v3(x1, 3.42, 0.16), 0.020, 0.020, 7);
            for x in [x0 + 0.1, (x0 + x1) * 0.5, x1 - 0.1] {
                g.bar(v3(x, 3.42, -0.02), v3(x, 3.42, 0.16), 0.018, 0.018, 6);
            }
            for k in 0..9 {
                let x = x0 + 0.35 + 0.51 * k as f32;
                let hook: Vec<Vec3> = (0..=8).map(|i| { let a = 0.4 + 4.2 * i as f32 / 8.0; v3(x, 3.27 + 0.045 * a.cos(), 0.16 + 0.045 * a.sin()) }).collect();
                g.bar(v3(x, 3.43, 0.16), v3(x, 3.31, 0.17), 0.007, 0.007, 5);
                g.sweep(&ngon(5, 0.008, 0.0), &hook, Vec3::X, false, true);
            }
        }
    }));
    sign(b, "criers' board", Iso::new(at.point(v3(0.0, 3.72, 0.01)), at.q), 2.30, 0.56, 0.145, "NO CRYING OF FISH\nbefore six in the morning");
}
