//! Two houses that open at five: the Lampman's, who looked after the sun, and
//! the one at the end, where somebody has been in bed all afternoon.
//!
//! In both, the street door is at the origin and the room goes back along +z.

use super::green::board;
use super::kit::*;
use super::trees::Kinds;
use super::{oak, sky};
use crate::geo::*;
use crate::level::*;
use crate::places::ascent::{carpet, chair};
use crate::places::exchange::town::{basket, knob};
use crate::places::figures::ball;
use crate::places::gothic::{shade, Tint};
use crate::places::greenwood::houses::{casement, BEAM, DOOR};
use crate::places::lodging::fittings::{self, plate_at};
use crate::places::props::{self, BRASS};
use crate::places::vestibule::part;
use crate::rng::{mix, Rng};
use crate::world::World;
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const T: f32 = 0.18;
const IN: f32 = T * 0.5;
pub const FRONT: Hole = Hole { x: 0.0, w: DOOR.w, sill: 0.0, spring: DOOR.spring - DOOR.sill, rise: 0.0 };
const WALLS: Tint = [0.86, 0.79, 0.66];

/// Indoors, by the light of whatever hour it is outside.
fn indoors(h: f32) -> Env {
    let e = sky(h);
    Env { shadow_range: 20.0, shaft_range: 9.0, wind: 0.0, motes: 0.9, echo: 0.10, exposure: mix(e.exposure * 0.80, 3.3, e.night), ..e }
}

/// The leaf of either door, hinge at the origin, reaching along +x, its
/// outside at +z.
pub fn leaf(paint: Tint) -> Mesh {
    let mut g = Geo::default();
    let (w, h) = (FRONT.w - 0.012, FRONT.spring - 0.01);
    let n = 7;
    for k in 0..n {
        let (a, b) = (w * k as f32 / n as f32, w * (k + 1) as f32 / n as f32);
        g.mat(Mat::Wood, shade(paint, 0.94 + 0.04 * (k % 3) as f32));
        g.bevel(v3(a + 0.002, 0.006, -0.028), v3(b - 0.002, h, 0.022), 0.006);
    }
    // So that nothing shows between them.
    g.mat(Mat::Wood, shade(paint, 0.5));
    g.boxy(v3(0.004, 0.010, -0.012), v3(w - 0.004, h - 0.004, 0.004));
    g.mat(Mat::Iron, [0.22, 0.22, 0.21]);
    for y in [0.35f32, h - 0.35] {
        g.bevel(v3(0.02, y - 0.03, 0.020), v3(w * 0.7, y + 0.03, 0.036), 0.003);
        g.mat(Mat::Wood, shade(paint, 0.8));
        g.bevel(v3(0.05, y - 0.07, -0.056), v3(w - 0.05, y + 0.07, -0.026), 0.006);
        g.mat(Mat::Iron, [0.22, 0.22, 0.21]);
    }
    knob(&mut g, v3(w - 0.10, 1.04, 0.022));
    g.place(v3(w - 0.10, 1.04, -0.028), Quat::from_rotation_y(PI), |g| knob(g, Vec3::ZERO));
    g.mesh
}

/// The bare room: limewash, a boarded floor, beams across, posts in the walls.
/// The +x wall can do without posts, if something else is wanted on it.
fn room(b: &mut AreaBuilder, lo: Vec3, hi: Vec3, back: &[Hole], beams: &[f32], posts: bool) {
    let mid = (lo + hi) * 0.5;
    b.solid("walls", Support::Shell, |g| {
        g.mat(fittings::SMOOTH, WALLS);
        let door = Hole { x: -mid.x, ..FRONT };
        // The back wall is seen from inside, its x turned round.
        let back: Vec<Hole> = back.iter().map(|o| Hole { x: mid.x - o.x, ..*o }).collect();
        fittings::shell(g, lo, hi, T, [&[door], &[], &back, &[]]);
    });
    b.solid("floor", Support::Rests, |g| fittings::boards(g, v2(lo.x, lo.z - IN), v2(hi.x, hi.z), 0.004, [0.50, 0.38, 0.25]));
    b.solid("timbers", Support::Fixed, |g| {
        let mut r = Rng::new(41);
        for z in beams {
            g.mat(Mat::Wood, shade(BEAM, r.range(0.95, 1.2)));
            g.bevel(v3(lo.x - 0.05, hi.y - 0.19, z - 0.10), v3(hi.x + 0.05, hi.y + 0.03, z + 0.10), 0.02);
            for x in [lo.x, hi.x].into_iter().take(1 + posts as usize) {
                let s = if x < mid.x { 1.0f32 } else { -1.0 };
                g.bevel(v3((x - 0.05 * s).min(x + 0.045 * s), -0.05, z - 0.09), v3((x - 0.05 * s).max(x + 0.045 * s), hi.y, z + 0.09), 0.012);
            }
        }
        // Skirting, except across the door.
        g.mat(Mat::Wood, shade(BEAM, 1.15));
        let half = FRONT.w * 0.5;
        for (a, c) in [(lo.x, -half - 0.08), (half + 0.08, hi.x)] {
            g.bevel(v3(a, 0.0, lo.z - 0.01), v3(c, 0.14, lo.z + 0.025), 0.006);
        }
        g.bevel(v3(lo.x, 0.0, hi.z - 0.025), v3(hi.x, 0.14, hi.z + 0.01), 0.006);
        for (x, s) in [(lo.x, 1.0f32), (hi.x, -1.0)] {
            g.bevel(v3((x - 0.01 * s).min(x + 0.025 * s), 0.0, lo.z), v3((x - 0.01 * s).max(x + 0.025 * s), 0.14, hi.z), 0.006);
        }
        for s in [-1.0f32, 1.0] {
            g.bevel(v3(s * (half + 0.05) - 0.05, 0.0, lo.z - 0.02), v3(s * (half + 0.05) + 0.05, FRONT.spring + 0.02, lo.z + 0.03), 0.008);
        }
        g.bevel(v3(-half - 0.12, FRONT.spring - 0.004, lo.z - 0.02), v3(half + 0.12, FRONT.spring + 0.12, lo.z + 0.035), 0.008);
    });
}

/// A window on the street, seen from inside: only the light of it by day, and
/// nothing much by night.
fn street_window(w: &mut World, b: &mut AreaBuilder, area: usize, id: &'static str, x: f32, wide: f32, sill: f32, top: f32) {
    let at = Iso::new(v3(x, 0.0, IN + 0.10), Quat::IDENTITY);
    let o = Hole { x: 0.0, w: wide, sill, spring: top, rise: 0.0 };
    b.solid(id, Support::Fixed, |g| g.place(at.p, at.q, |g| {
        casement(g, o, 0.14, None);
        g.mat(Mat::Wood, shade(BEAM, 1.1));
        let h = wide * 0.5;
        for s in [-1.0f32, 1.0] {
            g.bevel(v3(s * (h + 0.05) - 0.055, sill - 0.05, -0.11), v3(s * (h + 0.05) + 0.055, top + 0.06, 0.02), 0.008);
        }
        g.bevel(v3(-h - 0.11, top, -0.11), v3(h + 0.11, top + 0.11, 0.025), 0.008);
        g.bevel(v3(-h - 0.14, sill - 0.07, -0.11), v3(h + 0.14, sill, 0.13), 0.010);
    }));
    let mut g = Geo::default();
    g.mat(Mat::Glow, [0.72, 0.61, 0.43]);
    g.quad(v3(-wide * 0.5, sill, -0.0740), v3(wide * 0.5, sill, -0.0740), v3(wide * 0.5, top, -0.0740), v3(-wide * 0.5, top, -0.0740));
    let me = part(w, if id == "lampman window" { "lampman-day" } else { "end-day" }, area, at, g.mesh, Motion::Here, Drive::While("", "green:dusk"), 1.0, Noise::None);
    w.parts[me].solid = false;
    b.a.beacons.push(Beacon { flag: "house:day", pos: v3(x, (sill + top) * 0.5, 1.15), size: 0.0, color: v3(1.0, 0.84, 0.62) * 0.62, reach: 8.5 });
}

/// A hearth in the back wall at z = 0, facing -z, with a small fire in it, and
/// its chimney up to a ceiling `high` off the floor.
fn hearth(g: &mut Geo, high: f32) {
    g.mat(Mat::Brick, [0.92, 0.84, 0.76]);
    for s in [-1.0f32, 1.0] {
        g.boxy(v3(s * 0.70 - 0.20, 0.0, -0.52), v3(s * 0.70 + 0.20, 1.32, 0.02));
    }
    g.boxy(v3(-0.52, 0.0, -0.10), v3(0.52, 1.32, 0.02));
    g.mat(Mat::Slate, [0.05, 0.045, 0.04]);
    g.quad(v3(0.50, 0.02, -0.105), v3(-0.50, 0.02, -0.105), v3(-0.50, 1.10, -0.105), v3(0.50, 1.10, -0.105));
    g.mat(Mat::Brick, [0.92, 0.84, 0.76]);
    g.boxy(v3(-0.52, 1.08, -0.52), v3(0.52, 1.34, 0.02));
    g.mat(fittings::SMOOTH, shade(WALLS, 0.94));
    g.boxy(v3(-0.80, 1.45, -0.44), v3(0.80, high + 0.02, 0.02));
    // Soot.
    g.mat(Mat::Slate, [0.07, 0.055, 0.045]);
    for s in [-1.0f32, 1.0] {
        let x = s * 0.497;
        let q = [v3(x, 0.02, -0.12), v3(x, 0.02, -0.50), v3(x, 1.09, -0.50), v3(x, 1.09, -0.12)];
        if s > 0.0 { g.quad(q[1], q[0], q[3], q[2]) } else { g.quad(q[0], q[1], q[2], q[3]) }
    }
    g.mat(Mat::Wood, shade(BEAM, 1.1));
    g.bevel(v3(-1.02, 1.32, -0.66), v3(1.02, 1.46, 0.02), 0.015);
    g.mat(Mat::Carved, [0.62, 0.57, 0.49]);
    g.bevel(v3(-1.0, -0.02, -0.98), v3(1.0, 0.045, -0.50), 0.012);
    g.boxy(v3(-0.50, 0.0, -0.52), v3(0.50, 0.045, -0.05));
    // Logs, and a kettle on a crane.
    for (k, (x, y, a)) in [(-0.09f32, 0.10f32, 0.22f32), (0.10, 0.10, -0.18), (0.0, 0.19, 0.05)].into_iter().enumerate() {
        g.mat(Mat::Bark, [0.16 + 0.03 * k as f32, 0.11, 0.08]);
        g.place(v3(x, y, -0.28), Quat::from_rotation_y(a), |g| g.bar(v3(-0.27, 0.0, 0.0), v3(0.27, 0.0, 0.0), 0.050, 0.044, 9));
    }
    g.mat(Mat::Iron, [0.13, 0.13, 0.135]);
    g.bar(v3(0.46, 1.00, -0.16), v3(0.17, 1.00, -0.25), 0.012, 0.012, 6);
    g.bar(v3(0.22, 1.00, -0.24), v3(0.22, 0.86, -0.24), 0.006, 0.006, 5);
    g.at(v3(0.22, 0.52, -0.24), |g| {
        g.lathe(&[v2(0.0, 0.0), v2(0.11, 0.0), v2(0.135, 0.05), v2(0.125, 0.14), v2(0.07, 0.19), v2(0.03, 0.20), v2(0.022, 0.225), v2(0.0, 0.235)], 20);
        let bail: Vec<Vec3> = (0..=10).map(|i| { let a = PI * i as f32 / 10.0; v3(0.115 * a.cos(), 0.15 + 0.19 * a.sin(), 0.0) }).collect();
        g.sweep(&ngon(5, 0.006, 0.0), &bail, Vec3::Z, false, true);
        g.bar(v3(-0.11, 0.09, 0.0), v3(-0.21, 0.17, 0.0), 0.022, 0.012, 7);
    });
}

/// Shelves against a wall at z = 0, facing +z, with books on them: `full` of
/// the way along each.
fn shelves(g: &mut Geo, wide: f32, high: f32, rows: usize, full: f32, seed: u64) {
    let mut r = Rng::new(seed);
    let deep = 0.24;
    let h = wide * 0.5;
    g.mat(Mat::Wood, shade(BEAM, 1.35));
    for s in [-1.0f32, 1.0] {
        g.bevel(v3(s * h - 0.018, 0.0, 0.0), v3(s * h + 0.018, high, deep), 0.004);
    }
    g.boxy(v3(-h, 0.0, 0.0), v3(h, high, 0.012));
    let pitch = (high - 0.10) / rows as f32;
    for k in 0..=rows {
        let y = 0.06 + pitch * k as f32;
        g.mat(Mat::Wood, shade(BEAM, 1.45));
        g.bevel(v3(-h, y - 0.012, 0.0), v3(h, y + 0.012, deep - 0.004), 0.004);
        if k == rows {
            break;
        }
        let (mut x, end) = (-h + 0.03, -h + 0.03 + (wide - 0.06) * (full * r.range(0.75, 1.15)).min(1.0));
        while x < end - 0.05 {
            let (t, tall, d) = (r.range(0.018, 0.044), pitch * r.range(0.62, 0.84), r.range(0.14, 0.18));
            let c: [Tint; 6] = [[0.30, 0.09, 0.07], [0.10, 0.17, 0.12], [0.11, 0.13, 0.24], [0.36, 0.25, 0.12], [0.20, 0.13, 0.09], [0.42, 0.37, 0.27]];
            g.mat(Mat::Leather, shade(c[r.int(6)], r.range(0.8, 1.2)));
            g.bevel(v3(x, y + 0.012, 0.02), v3(x + t - 0.0015, y + 0.012 + tall, 0.02 + d), 0.003);
            x += t;
        }
    }
}

/// A rag rug, `r` across half, wound out of whatever there was.
fn rug(g: &mut Geo, r: f32, long: f32, seed: u64) {
    let mut q = Rng::new(seed);
    let n = (r / 0.045) as usize;
    let dyes: [Tint; 6] = [[0.52, 0.17, 0.13], [0.66, 0.56, 0.38], [0.22, 0.30, 0.38], [0.36, 0.42, 0.28], [0.58, 0.36, 0.18], [0.40, 0.36, 0.32]];
    for k in 0..n {
        let (a, c) = (r * k as f32 / n as f32, r * (k + 1) as f32 / n as f32);
        g.mat(Mat::Cloth, shade(dyes[q.int(6)], q.range(0.85, 1.1)));
        g.with(Affine3A::from_scale(v3(1.0, 1.0, long)), |g| g.lathe(&[v2(c, 0.002), v2((a + c) * 0.5, 0.016), v2(a, 0.004)], 40));
    }
}

fn fire(w: &mut World, b: &mut AreaBuilder, area: usize, id: &str, at: Vec3) {
    for (k, (p, fuel)) in [(v3(-0.04, 0.24, -0.30), Fuel::Torch), (v3(-0.19, 0.19, -0.27), Fuel::Candle), (v3(0.13, 0.19, -0.33), Fuel::Candle)].into_iter().enumerate() {
        w.wicks.push(WickDef { id: format!("{id}-{k}"), area, pos: at + p, body: None, part: None, fuel, lit: true, shadow: false, mesh: None });
    }
    b.a.steam.push(Steam { pos: at + v3(0.01, 0.71, -0.24), size: 0.03, when: "", until: "" });
}

// ---- The Lampman's ----

const LO: Vec3 = Vec3::new(-1.60, 0.0, IN);
const HI: Vec3 = Vec3::new(4.80, 5.40, 6.40);
/// The floor he works on, which has nothing going up to it.
const DECK: f32 = 2.78;
const EDGE: f32 = 3.10;

/// Shoes, soles and all, on the wall at x = `HI.x`: their up is -x, and their
/// front goes up the wall.
fn up_the_wall(y: f32, z: f32) -> Iso {
    Iso::new(v3(HI.x, y, z), Quat::from_mat3(&Mat3::from_cols(Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y)))
}

pub fn lampman(w: &mut World) -> usize {
    let area = w.areas.len();
    let mut b = AreaBuilder::new("lampman", "The Lampman's");
    b.a.day = Some(("green", indoors));
    b.a.env = indoors(16.0);
    room(&mut b, LO, HI, &[], &[1.55, 4.75], false);
    b.a.zones.push(Zone { name: "lampman indoors", center: (LO + HI) * 0.5, half: (HI - LO) * 0.5 + 0.1, yaw: 0.0, sky: 0.25, echo: 0.12, fill: v3(0.030, 0.022, 0.013), soft: 0.4, hush: 0.4 });
    b.portal("green", Iso::new(Vec3::ZERO, Quat::IDENTITY), FRONT);
    b.opening("in from the green", &[v3(0.0, 0.01, 0.1), v3(0.0, 0.01, 1.6), v3(3.4, 0.01, 1.6)]);
    street_window(w, &mut b, area, "lampman window", 2.95, 2.4, 0.95, 2.10);

    // The floor above, with a wall to it where the ladder used to go.
    b.solid("deck", Support::Fixed, |g| {
        let mut r = Rng::new(43);
        let n = 26;
        for k in 0..n {
            let (a, c) = (LO.x + (HI.x - LO.x) * k as f32 / n as f32, LO.x + (HI.x - LO.x) * (k + 1) as f32 / n as f32);
            g.mat(Mat::Wood, shade([0.46, 0.35, 0.23], r.range(0.85, 1.12)));
            g.boxy(v3(a, DECK - 0.05, EDGE), v3(c, DECK, HI.z));
        }
        g.mat(Mat::Wood, shade(BEAM, 1.15));
        // The last of them short of the chimney.
        for z in [EDGE + 0.09, 4.50, 5.76] {
            g.bevel(v3(LO.x, DECK - 0.26, z - 0.09), v3(HI.x, DECK - 0.045, z + 0.09), 0.015);
        }
        // Boarded in, to the height of a man's belt, but for the gap.
        for (a, c) in [(LO.x, -0.62f32), (0.42, HI.x)] {
            let n = ((c - a) / 0.20).round() as usize;
            for k in 0..n {
                let (p, q) = (a + (c - a) * k as f32 / n as f32, a + (c - a) * (k + 1) as f32 / n as f32);
                g.mat(Mat::Wood, shade([0.42, 0.33, 0.22], r.range(0.82, 1.12)));
                g.bevel(v3(p + 0.002, DECK - 0.02, EDGE + 0.02), v3(q - 0.002, DECK + 0.96, EDGE + 0.06), 0.004);
            }
            g.mat(Mat::Wood, shade(BEAM, 1.1));
            g.bevel(v3(a, DECK + 0.95, EDGE - 0.02), v3(c, DECK + 1.03, EDGE + 0.10), 0.012);
        }
        for x in [-0.62f32, 0.42] {
            g.bevel(v3(x - 0.05, DECK - 0.03, EDGE - 0.01), v3(x + 0.05, DECK + 1.12, EDGE + 0.09), 0.010);
        }
        // Two marks worn in the edge by a ladder.
        g.mat(Mat::Wood, [0.50, 0.40, 0.28]);
        for x in [-0.33f32, 0.13] {
            g.bevel(v3(x - 0.045, DECK - 0.17, EDGE - 0.006), v3(x + 0.045, DECK + 0.002, EDGE + 0.05), 0.004);
        }
    });
    let tag = Iso::new(v3(-0.10, DECK - 0.36, EDGE + 0.075), Quat::from_rotation_y(PI));
    board(&mut b, "ladder tag", tag, (0.62, 0.17), 0.058, "LADDER: LENT\nSee under BOYS", [0.80, 0.74, 0.58], [0.16, 0.10, 0.07]);

    // His way up instead: a plate, his boots, and the end of a good carpet.
    let foot = up_the_wall(0.62, 1.55);
    plate_at(w, &mut b, area, "plate by the door", Iso::new(v3(HI.x, 1.25, 1.55), Quat::from_rotation_y(-FRAC_PI_2)), 0.55);
    b.ghost("carpet up the wall", Support::Fixed, |g| {
        g.place(foot.p + Vec3::Y * 1.24, foot.q, |g| carpet(g, v2(-0.42, 0.0), v2(0.42, 2.82), 0.012, None));
        // And along, over the edge of the floor.
        let along = Quat::from_mat3(&Mat3::from_cols(Vec3::Y, Vec3::NEG_X, Vec3::Z));
        g.place(v3(HI.x, 4.68, 1.13), along, |g| carpet(g, v2(-0.42, 0.0), v2(0.42, 4.2), 0.017, None));
    });
    let shoe = props::boot();
    b.solid("boots on the wall", Support::Fixed, |g| {
        let at = up_the_wall(0.34, 0.62);
        g.place(at.p, at.q, |g| fittings::boots(g, &shoe, [0.17, 0.11, 0.07]));
        let at = up_the_wall(0.52, 1.55);
        g.place(at.p, at.q, |g| {
            g.mat(Mat::Cloth, [0.42, 0.34, 0.21]);
            g.bevel(v3(-0.42, 0.0, -0.20), v3(0.42, 0.022, 0.09), 0.006);
        });
    });
    let at = up_the_wall(0.52, 1.55);
    b.a.signs.push(Sign { text: "WIPE YOUR FEET", pose: Iso::new(at.point(v3(0.0, 0.0226, -0.055)), at.q * Quat::from_rotation_x(-FRAC_PI_2)), w: 0.76, h: 0.2, size: 0.085, ink: [0.14, 0.10, 0.08], ..Default::default() });
    b.interact(Interact::new("wall-boots", "Look at the boots", Verb::Listen(&["A pair of boots, side by side on the wall, where he stepped out of them. There is a carpet on from there. It goes up."]), v3(HI.x - 0.12, 0.42, 0.62), 0.24, 2.3));

    // Downstairs.
    let fireside = v3(1.75, 0.0, HI.z);
    b.solid("hearth", Support::Rests, |g| g.at(fireside, |g| {
        hearth(g, DECK - 0.05);
    }));
    fire(w, &mut b, area, "lampman-fire", fireside);
    b.solid("kitchen", Support::Rests, |g| {
        g.place(v3(-0.55, 0.0, 4.55), Quat::from_rotation_y(FRAC_PI_2), |g| {
            props::table(g, 1.5, 0.72, 0.76);
            g.at(v3(-0.45, 0.76, 0.10), |g| super::green::teacup(g, false));
            g.at(v3(-0.10, 0.76, -0.12), |g| super::green::teapot(g, [0.52, 0.44, 0.30]));
            g.at(v3(0.45, 0.76, 0.05), |g| {
                fittings::plate(g, 0.12);
                g.mat(Mat::Plaster, [0.64, 0.42, 0.20]);
                g.at(Vec3::Y * 0.012, |g| g.with(Affine3A::from_scale(v3(0.075, 0.045, 0.055)), |g| ball(g, 10)));
            });
        });
        g.place(v3(0.30, 0.0, 4.55), Quat::from_rotation_y(-FRAC_PI_2 + 0.25), chair);
        // Lamp glasses along the window, largest first.
        g.mat(Mat::Wood, shade(BEAM, 1.3));
        g.bevel(v3(1.70, 0.82, IN), v3(4.20, 0.87, IN + 0.41), 0.008);
        for k in 0..7 {
            let s = 1.0 - 0.09 * k as f32;
            g.at(v3(1.92 + 0.34 * k as f32, 0.87, IN + 0.315), |g| {
                g.mat(Mat::Bronze, shade(BRASS, 0.7));
                g.lathe(&[v2(0.0, 0.0), v2(0.055 * s, 0.0), v2(0.055 * s, 0.03 * s), v2(0.035 * s, 0.05 * s), v2(0.0, 0.05 * s)], 14);
                g.mat(Mat::Marble, [0.74, 0.78, 0.78]);
                g.lathe(&[v2(0.030 * s, 0.05 * s), v2(0.065 * s, 0.11 * s), v2(0.060 * s, 0.17 * s), v2(0.030 * s, 0.23 * s), v2(0.026 * s, 0.32 * s), v2(0.0, 0.32 * s)], 16);
            });
        }
    });
    b.ghost("rag rug", Support::Rests, |g| g.at(v3(1.75, 0.004, 4.25), |g| rug(g, 0.62, 1.35, 71)));
    b.solid("lamp shelves", Support::Rests, |g| g.place(v3(3.65, 0.0, HI.z - 0.028), Quat::from_rotation_y(PI), |g| {
        shelves(g, 1.5, 2.05, 5, 0.0, 72);
        // Everybody's lamps, each with its label, in for the winter.
        let mut r = Rng::new(73);
        for k in 0..5 {
            for i in 0..5 {
                if r.chance(0.12) {
                    continue;
                }
                g.at(v3(-0.60 + 0.30 * i as f32, 0.072 + 0.39 * k as f32, 0.13), |g| {
                    let s = r.range(0.85, 1.1);
                    g.mat(Mat::Bronze, shade(BRASS, r.range(0.45, 0.9)));
                    g.lathe(&[v2(0.0, 0.0), v2(0.060 * s, 0.0), v2(0.060 * s, 0.015), v2(0.030, 0.035), v2(0.055 * s, 0.075), v2(0.040, 0.10), v2(0.0, 0.10)], 14);
                    g.mat(Mat::Marble, [0.62, 0.67, 0.66]);
                    g.lathe(&[v2(0.026, 0.10), v2(0.052 * s, 0.145), v2(0.044 * s, 0.19), v2(0.024, 0.23), v2(0.0, 0.23)], 14);
                    g.mat(Mat::Paper, [0.86, 0.80, 0.64]);
                    g.place(v3(0.0, 0.045, 0.062 * s), Quat::from_rotation_x(-0.2), |g| g.boxy(v3(-0.030, -0.014, 0.0), v3(0.030, 0.014, 0.002)));
                });
            }
        }
    }));
    b.interact(Interact::new("lamp-shelves", "Look at the lamps", Verb::Listen(&["Everybody's lamps, cleaned and filled and labelled by house. The dust on them has been dusted, and then dusted again."]), v3(3.65, 1.25, HI.z - 0.15), 0.45, 2.5));
    b.solid("log basket", Support::Rests, |g| g.at(v3(0.50, 0.0, HI.z - 0.36), |g| {
        basket(g, 0.23, 0.30);
        for k in 0..5 {
            g.mat(Mat::Bark, [0.20 + 0.02 * k as f32, 0.14, 0.10]);
            g.bar(v3(-0.10 + 0.05 * k as f32, 0.05, -0.08 + 0.04 * (k % 3) as f32), v3(-0.13 + 0.065 * k as f32, 0.50 + 0.03 * (k % 2) as f32, 0.06 - 0.05 * (k % 3) as f32), 0.040, 0.036, 7);
        }
    }));
    // Poles with hooks and snuffers on, for things a long way up.
    b.solid("poles", Support::Rests, |g| {
        for (k, (x, l)) in [(-1.30f32, 2.45f32), (-1.12, 2.55), (-0.95, 2.35)].into_iter().enumerate() {
            let (a, c) = (v3(x, 0.0, 2.35 + 0.1 * k as f32), v3(x - 0.12, l, 2.95));
            g.mat(Mat::Wood, [0.52, 0.41, 0.26]);
            g.bar(a, c, 0.018, 0.014, 7);
            g.mat(Mat::Bronze, shade(BRASS, 0.8));
            g.at(c, |g| match k {
                0 => { let h: Vec<Vec3> = (0..=8).map(|i| { let a = -FRAC_PI_2 + 4.2 * i as f32 / 8.0; v3(0.055 * a.cos(), 0.05 + 0.055 * a.sin(), 0.0) }).collect(); g.sweep(&ngon(5, 0.008, 0.0), &h, Vec3::Z, false, true); }
                1 => g.lathe(&[v2(0.045, -0.02), v2(0.050, -0.02), v2(0.012, 0.09), v2(0.0, 0.10)], 14),
                _ => g.lathe(&[v2(0.012, -0.02), v2(0.022, 0.0), v2(0.006, 0.05), v2(0.0, 0.10)], 10),
            });
        }
        g.mat(Mat::Wood, shade(BEAM, 1.2));
        g.bevel(v3(LO.x, 2.30, 2.90), v3(-0.85, 2.38, 3.00), 0.01);
    });
    let sheet = Iso::new(v3(-1.56, 1.50, 1.05), Quat::from_rotation_y(FRAC_PI_2));
    b.solid("letter on the wall", Support::Fixed, |g| g.place(sheet.p, sheet.q, |g| {
        g.mat(Mat::Wood, shade(BEAM, 1.3));
        g.bevel(v3(-0.34, -0.36, -0.04), v3(0.34, 0.36, -0.006), 0.01);
        g.mat(Mat::Paper, [0.93, 0.90, 0.78]);
        g.place(v3(-0.03, 0.02, 0.0), Quat::from_rotation_z(0.03), |g| {
            g.boxy(v3(-0.15, -0.21, -0.004), v3(0.15, 0.21, 0.0));
            g.mat(Mat::Paper, [0.20, 0.24, 0.42]);
            for k in 0..9 {
                // A round hand, that goes downhill.
                let y = 0.15 - 0.035 * k as f32;
                g.place(v3(0.0, y, 0.0006), Quat::from_rotation_z(-0.05), |g| g.quad(v3(-0.12, -0.004, 0.0), v3(0.12 - 0.05 * (k % 3) as f32, -0.004, 0.0), v3(0.12 - 0.05 * (k % 3) as f32, 0.004, 0.0), v3(-0.12, 0.004, 0.0)));
            }
        });
    }));
    b.interact(Interact::new("corin-letter", "Read the letter", Verb::Read("corin-letter"), sheet.p, 0.30, 2.3).facing(Vec3::X));

    // Upstairs: the bench, the crank on it, and what to do.
    let bench = v3(2.35, DECK, HI.z - 0.42);
    b.solid("bench", Support::Fixed, |g| g.at(bench, |g| {
        props::table(g, 2.2, 0.74, 0.82);
        g.mat(Mat::Wood, shade(BEAM, 1.3));
        g.bevel(v3(-1.15, 1.30, 0.32), v3(1.15, 1.34, 0.42), 0.006);
        // Stars that want mending: tin, with a hole in each.
        for k in 0..5 {
            g.at(v3(-0.92 + 0.20 * k as f32, 1.34, 0.38), |g| star(g, 0.055));
        }
        g.place(v3(0.62, 0.82, 0.02), Quat::from_rotation_y(0.10), |g| props::open_book(g, 0.36, [0.32, 0.20, 0.12], 18));
        g.at(v3(-0.80, 0.82, 0.12), |g| basket(g, 0.17, 0.16));
        for k in 0..6 {
            let a = TAU * k as f32 / 6.0;
            g.place(v3(-0.80 + 0.07 * a.cos(), 0.93 + 0.012 * k as f32, 0.12 + 0.07 * a.sin()), Quat::from_rotation_x(1.1) * Quat::from_rotation_y(a), |g| star(g, 0.050));
        }
        g.mat(Mat::Cloth, [0.50, 0.15, 0.12]);
        g.bevel(v3(-0.42, 0.82, -0.24), v3(0.24, 0.829, 0.20), 0.003);
    }));
    b.interact(Interact::new("lamp-log", "Read the day book", Verb::Read("lamp-log"), bench + v3(0.62, 0.88, 0.02), 0.24, 2.3));
    let card = Iso::new(v3(2.35, DECK + 1.72, HI.z - 0.012), Quat::from_rotation_y(PI));
    board(&mut b, "card of instructions", card, (0.92, 0.56), 0.060, "TO PUT\nTHE DAY AWAY\n\nRead before touching", [0.88, 0.83, 0.68], [0.13, 0.09, 0.08]);
    b.interact(Interact::new("lamp-rules", "Read the instructions", Verb::Read("lamp-rules"), card.p, 0.36, 2.6).facing(Vec3::NEG_Z));
    b.solid("bed upstairs", Support::Fixed, |g| g.at(v3(-0.95, DECK, 5.15), |g| {
        cot(g, 0.42, 0.98, [0.36, 0.34, 0.28]);
    }));
    crank(w, area, v3(2.20, DECK + 0.829, HI.z - 0.45));

    b.a.triggers.push(Trigger { id: "lampman", center: v3(0.6, 1.4, 1.6), half: v3(2.0, 1.5, 1.3), text: "The kettle is on. The floor upstairs has everything on it, and no stairs.", checkpoint: true });
    b.a.triggers.push(Trigger { id: "lampman-up", center: v3(1.6, DECK + 1.2, 5.0), half: v3(3.0, 1.2, 1.4), text: "", checkpoint: true });
    b.a.spawn = Iso::yaw(v3(0.0, 0.01, 0.8), PI);
    b.a.floor = -8.0;
    w.rules.push(Rule { flag: "house:day", when: vec![When::Not("green:dusk")], text: "", keeps: false });
    w.areas.push(b.finish());
    area
}

/// A tin star for hanging behind the sky, `r` across half.
pub fn star(g: &mut Geo, r: f32) {
    g.mat(Mat::Iron, [0.56, 0.55, 0.50]);
    g.place(Vec3::ZERO, Quat::from_rotation_x(FRAC_PI_2), |g| g.prism(&(0..10).map(|i| { let a = TAU * i as f32 / 10.0 + 0.314; Vec2::from_angle(a) * if i % 2 == 0 { r } else { r * 0.45 } }).collect::<Vec<_>>(), -0.004, 0.004));
}

/// The crank, on the bench, and the shaft it belongs on.
fn crank(w: &mut World, area: usize, p: Vec3) {
    let m = oak::crank();
    let (lo, hi) = m.bounds();
    let c = (lo + hi) * 0.5;
    let mut g = Geo::default();
    g.at(-c, |g| g.add(&m));
    w.meshes.push(g.mesh);
    let mesh = w.meshes.len() - 1;
    let half = (hi - lo) * 0.5;
    // Lying on its side.
    let q = Quat::from_rotation_z(FRAC_PI_2);
    w.bodies.push(BodyDef { id: "crank", name: "crank", area, pose: Iso::new(p + Vec3::Y * (half.x + 0.003), q), half, mass: 3.4, mesh, sound: Mat::Iron });
    let node = w.nodes.iter().position(|n| n.name == "winch shaft").expect("the oak comes first");
    w.cradles.push(Cradle { body: w.bodies.len() - 1, node, at: c, near: 0.60, flag: "crank-on", text: "Square on square. It goes home as if it had only been away for the weekend.", keep: |_| true, among: &["the-green", "lampman"] });
}

/// A plain bed, head at +z, made: half sizes.
fn cot(g: &mut Geo, w: f32, l: f32, wool: Tint) {
    g.mat(Mat::Wood, shade(BEAM, 1.5));
    for (z, h) in [(-l, 0.62f32), (l, 0.95)] {
        for s in [-1.0f32, 1.0] {
            g.bevel(v3(s * w - 0.03, 0.0, z - 0.03), v3(s * w + 0.03, h, z + 0.03), 0.008);
        }
        for y in [0.36, h - 0.08] {
            g.bevel(v3(-w, y - 0.05, z - 0.018), v3(w, y + 0.05, z + 0.018), 0.006);
        }
    }
    for s in [-1.0f32, 1.0] {
        g.bevel(v3(s * w - 0.018, 0.26, -l), v3(s * w + 0.018, 0.38, l), 0.006);
    }
    g.mat(fittings::LINEN, [0.90, 0.87, 0.80]);
    g.bevel(v3(-w + 0.02, 0.30, -l + 0.03), v3(w - 0.02, 0.50, l - 0.03), 0.04);
    g.mat(Mat::Cloth, wool);
    g.bevel(v3(-w - 0.022, 0.33, -l + 0.02), v3(w + 0.022, 0.535, l * 0.42), 0.035);
    g.mat(fittings::LINEN, [0.95, 0.93, 0.88]);
    g.bevel(v3(-w - 0.018, 0.42, l * 0.36), v3(w + 0.018, 0.548, l * 0.52), 0.020);
    g.at(v3(0.0, 0.575, l * 0.76), |g| fittings::pillow(g, v3(w * 0.74, 0.075, 0.17), 14));
}

// ---- The house at the end ----

const LO2: Vec3 = Vec3::new(-5.35, 0.0, IN);
const HI2: Vec3 = Vec3::new(1.62, 2.66, 6.10);
/// The window over the bed, and the bed under it.
const LOOK: Hole = Hole { x: -3.10, w: 1.55, sill: 1.02, spring: 2.12, rise: 0.0 };
/// The hill, and who is on it.
const BROW: Vec3 = Vec3::new(-5.2, 0.0, 33.0);

fn hill(x: f32, z: f32) -> f32 {
    let far = ((z - 8.0) / 20.0).clamp(0.0, 1.0);
    let far = far * far * (3.0 - 2.0 * far);
    let d = v2((x - BROW.x) / 30.0, (z - BROW.z) / 13.0).length_squared();
    -0.34 + 3.9 * (-d).exp() * far + 0.5 * far * crate::rng::noise2(v2(x, z) * 0.05, 5)
}

pub fn end_house(w: &mut World, kinds: &Kinds, sown: &Sown) -> usize {
    let area = w.areas.len();
    let mut b = AreaBuilder::new("end-house", "The House at the End");
    b.a.open_sky = true;
    b.a.day = Some(("green", |h| Env { motes: 0.7, ..sky(h) }));
    b.a.env = sky(16.0);
    room(&mut b, LO2, HI2, &[LOOK], &[1.70, 3.90], true);
    b.solid("roof", Support::Shell, |g| {
        g.mat(Mat::Tile, super::houses::TILE);
        g.boxy(v3(LO2.x - 0.5, HI2.y + 0.17, -0.5), v3(HI2.x + 0.5, HI2.y + 0.40, HI2.z + 0.55));
    });
    b.solid("hillside", Support::Shell, |g| land(g, 100.0, &hill, None));
    b.a.zones.push(Zone { name: "end house indoors", center: (LO2 + HI2) * 0.5, half: (HI2 - LO2) * 0.5 + 0.09, yaw: 0.0, sky: 0.21, echo: 0.08, fill: v3(0.026, 0.018, 0.011), soft: 0.3, hush: 0.6 });
    b.portal("green", Iso::new(Vec3::ZERO, Quat::IDENTITY), FRONT);
    b.opening("in from the green", &[v3(0.0, 0.01, 0.1), v3(0.0, 0.01, 1.8), v3(-3.1, 0.01, 2.6)]);
    street_window(w, &mut b, area, "end window", -4.35, 1.15, 0.92, 2.02);

    // The bed, crosswise under the window.
    let bed = Iso::new(v3(LOOK.x, 0.0, HI2.z - 0.56), Quat::from_rotation_y(FRAC_PI_2));
    b.solid("bed", Support::Rests, |g| g.place(bed.p, bed.q, |g| {
        cot(g, 0.46, 0.88, [0.30, 0.40, 0.46]);
        // Patches, on top.
        let mut r = Rng::new(61);
        let dyes: [Tint; 5] = [[0.62, 0.26, 0.20], [0.78, 0.64, 0.36], [0.30, 0.42, 0.34], [0.74, 0.70, 0.62], [0.30, 0.32, 0.50]];
        for i in 0..5 {
            for j in 0..6 {
                g.mat(Mat::Cloth, shade(dyes[(i * 2 + j * 3 + r.chance(0.5) as usize) % 5], r.range(0.85, 1.1)));
                let (x, z) = (-0.44 + 0.176 * i as f32, -0.84 + 0.195 * j as f32);
                g.bevel(v3(x + 0.003, 0.525, z + 0.003), v3(x + 0.173, 0.5385, z + 0.192), 0.004);
            }
        }
    }));
    // Who is in it, until it gets dark.
    let mut yews = Hedges::default();
    let mut g = Geo::default();
    let e = Vec3::splat;
    yews.figure(&mut g, &Iso::ID, &[
        &[(v3(0.0, 0.67, 0.66), v3(0.088, 0.085, 0.115))],
        &[(v3(0.0, 0.58, 0.47), v3(0.125, 0.055, 0.080)), (v3(0.0, 0.565, 0.16), v3(0.130, 0.060, 0.120)), (v3(0.02, 0.555, -0.22), v3(0.105, 0.052, 0.13)), (v3(0.05, 0.55, -0.50), v3(0.080, 0.050, 0.09))],
        &[(v3(-0.13, 0.59, 0.44), e(0.046)), (v3(-0.19, 0.585, 0.22), e(0.040)), (v3(-0.12, 0.61, 0.04), e(0.036))],
        &[(v3(0.13, 0.59, 0.44), e(0.046)), (v3(0.21, 0.585, 0.24), e(0.040)), (v3(0.25, 0.60, 0.05), e(0.036))],
    ], 9100);
    let me = part(w, "somebody in bed", area, bed, g.mesh, Motion::Here, Drive::While("", "green:night"), 1.0, Noise::None);
    w.parts[me].solid = false;
    let boy = me;
    let pillow = bed.point(v3(0.0, 0.62, 0.40));
    b.interact(Interact::new("in-bed", "Look at the bed", Verb::Listen(&["Somebody about nine years old, in yew. The hedge has come up through the floor to do it. Someone has tucked it in."]), pillow, 0.42, 2.4).until("green:night"));
    let mut g = Geo::default();
    let mut r = Rng::new(62);
    for _ in 0..26 {
        let p = v3(r.s() * 0.26, if r.chance(0.5) { 0.0 } else { 0.0 }, 0.30 + r.s() * 0.40);
        let y = if p.z > 0.52 { 0.655 } else { 0.545 };
        let a = r.f() * TAU;
        g.mat(Mat::Grass, shade(YEW, r.range(0.9, 1.5)));
        crate::places::ascent::leaf(&mut g, p.with_y(y), Vec3::Y, v3(a.cos(), 0.05, a.sin()).normalize(), r.range(0.03, 0.06));
    }
    let me = part(w, "leaves on the pillow", area, bed, g.mesh, Motion::Here, Drive::Flag("green:night"), 1.0, Noise::None);
    w.parts[me].solid = false;
    b.interact(Interact::new("out-of-bed", "Look at the bed", Verb::Listen(&["Empty, and still warm. A few leaves on the pillow. The window has been opened from this side, by somebody who had to stand on the bed."]), pillow, 0.42, 2.4).after("green:night"));

    // The window, and a blind somebody has been at with a pin.
    let at = Iso::new(v3(LOOK.x, 0.0, HI2.z), Quat::from_rotation_y(PI));
    b.solid("look window", Support::Fixed, |g| g.place(at.p, at.q, |g| {
        let h = LOOK.w * 0.5;
        g.mat(Mat::Wood, shade(BEAM, 1.2));
        for s in [-1.0f32, 1.0] {
            g.bevel(v3(s * (h + 0.043) - 0.05, LOOK.sill - 0.05, -T - 0.02), v3(s * (h + 0.043) + 0.05, LOOK.spring + 0.06, 0.03), 0.008);
        }
        g.bevel(v3(-h - 0.10, LOOK.spring - 0.012, -T - 0.02), v3(h + 0.10, LOOK.spring + 0.10, 0.035), 0.008);
        g.bevel(v3(-h - 0.13, LOOK.sill - 0.06, -T - 0.05), v3(h + 0.13, LOOK.sill + 0.014, 0.08), 0.010);
        g.mat(Mat::Wood, shade(BEAM, 0.9));
        g.bar(v3(-h, LOOK.spring - 0.045, -0.045), v3(h, LOOK.spring - 0.045, -0.045), 0.032, 0.032, 12);
    }));
    let (hw, tall) = (LOOK.w * 0.5 - 0.015, LOOK.spring - LOOK.sill - 0.05);
    let mut g = Geo::default();
    g.mat(Mat::Paper, [0.075, 0.090, 0.165]);
    for z in [0.0f32, -0.006] {
        let q = [v3(-hw, 0.0, z), v3(hw, 0.0, z), v3(hw, tall, z), v3(-hw, tall, z)];
        if z == 0.0 { g.quad(q[0], q[1], q[2], q[3]) } else { g.quad(q[1], q[0], q[3], q[2]) }
    }
    g.mat(Mat::Wood, shade(BEAM, 1.4));
    g.bevel(v3(-hw, -0.015, -0.014), v3(hw, 0.015, 0.012), 0.004);
    g.mat(Mat::Glow, [1.6, 1.35, 0.95]);
    let mut r = Rng::new(64);
    let prick = |g: &mut Geo, x: f32, y: f32, s: f32| {
        let c = v3(x, y, 0.0012);
        let p = |k: usize| { let a = TAU * k as f32 / 6.0; c + v3(a.cos(), a.sin(), 0.0) * s };
        for k in 0..6 {
            g.tri(c, p(k), p((k + 1) % 6));
        }
    };
    for _ in 0..70 {
        prick(&mut g, r.s() * (hw - 0.05), 0.06 + r.f() * (tall - 0.12), r.range(0.0016, 0.0030));
    }
    // A plough, a kite, and what may be a hen.
    for (x, y) in [(-0.52f32, 0.80f32), (-0.40, 0.86), (-0.29, 0.83), (-0.18, 0.78), (-0.16, 0.68), (0.0, 0.66), (0.02, 0.77), (0.30, 0.52), (0.40, 0.66), (0.50, 0.50), (0.39, 0.34), (0.36, 0.22), (0.33, 0.13), (-0.42, 0.30), (-0.34, 0.24), (-0.24, 0.25), (-0.16, 0.33), (-0.11, 0.41), (-0.06, 0.38), (-0.24, 0.13), (-0.28, 0.13)] {
        prick(&mut g, x, y, 0.0052);
    }
    let me = part(w, "blind", area, Iso::new(at.point(v3(0.0, LOOK.sill + 0.02, -0.045)), at.q), g.mesh, Motion::Slide(Vec3::Y * (tall + 0.02)), Drive::Flag("green:night"), 60.0, Noise::None);
    w.parts[me].solid = false;
    b.interact(Interact::new("blind", "Look at the blind", Verb::Listen(&["Dark blue paper, pricked all over with a pin. Whoever did it has never seen the real thing, and has had to go by descriptions."]), at.point(v3(0.0, 1.55, 0.05)), 0.40, 2.6).until("green:night"));
    // To keep anybody from going out that way.
    b.rough("window bar", Support::Fixed, |g| g.boxy(v3(LOOK.x - LOOK.w * 0.5, LOOK.sill, HI2.z + 0.05), v3(LOOK.x + LOOK.w * 0.5, LOOK.spring, HI2.z + 0.12)));

    // Hearth, chair drawn up to the bed, table with everything on it.
    let fireside = v3(-0.35, 0.0, HI2.z);
    b.solid("hearth", Support::Rests, |g| g.at(fireside, |g| hearth(g, HI2.y)));
    fire(w, &mut b, area, "end-fire", fireside);
    b.ghost("rag rug", Support::Rests, |g| g.at(v3(-1.55, 0.004, 4.35), |g| rug(g, 0.66, 1.25, 75)));
    // Everything there is to read, and he has read it.
    b.solid("his books", Support::Rests, |g| {
        g.place(v3(LO2.x + 0.005, 0.0, 4.95), Quat::from_rotation_y(FRAC_PI_2), |g| shelves(g, 1.35, 1.62, 4, 0.97, 76));
        let mut r = Rng::new(77);
        for (x, z, n) in [(-4.05f32, 4.55f32, 9usize), (-4.32, 4.18, 5)] {
            for k in 0..n {
                g.mat(Mat::Leather, shade([[0.30, 0.09, 0.07], [0.10, 0.17, 0.12], [0.11, 0.13, 0.24], [0.36, 0.25, 0.12]][r.int(4)], r.range(0.8, 1.2)));
                g.place(v3(x, 0.004 + 0.034 * k as f32, z), Quat::from_rotation_y(r.range(-0.5, 0.5)), |g| g.bevel(v3(-0.085, 0.0, -0.115), v3(0.085, 0.0335, 0.115), 0.003));
            }
        }
    });
    b.interact(Interact::new("his-books", "Look at the books", Verb::Listen(&["Forty or fifty, all the way along, and every one read to pieces. In the backs of them somebody has been keeping count, in fives."]), v3(LO2.x + 0.2, 1.05, 4.95), 0.42, 2.4));
    b.solid("bedside chair", Support::Rests, |g| g.place(v3(-3.0, 0.0, HI2.z - 1.52), Quat::from_rotation_y(0.15), chair));
    let t = Iso::yaw(v3(LO2.x + 0.62, 0.0, 3.10), FRAC_PI_2);
    b.solid("kitchen table", Support::Rests, |g| g.place(t.p, t.q, |g| {
        props::table(g, 1.7, 0.86, 0.76);
        g.place(v3(-0.42, 0.76, 0.06), Quat::from_rotation_y(0.12), |g| props::open_book(g, 0.28, [0.20, 0.26, 0.22], 13));
        g.mat(Mat::Paper, [0.90, 0.85, 0.70]);
        g.place(v3(0.18, 0.761, 0.02), Quat::from_rotation_y(-0.10), |g| {
            g.boxy(v3(-0.16, 0.0, -0.22), v3(0.16, 0.003, 0.22));
            g.mat(Mat::Wax, [0.42, 0.05, 0.05]);
            g.at(v3(0.09, 0.003, 0.15), |g| g.lathe(&[v2(0.028, 0.0), v2(0.026, 0.006), v2(0.0, 0.007)], 14));
        });
        // Draughts, in the middle of a game.
        g.at(v3(0.58, 0.762, 0.0), |g| {
            for i in 0..8 {
                for j in 0..8 {
                    g.mat(Mat::Panel, if (i + j) % 2 == 0 { [0.66, 0.50, 0.30] } else { [0.20, 0.12, 0.08] });
                    g.boxy(v3(-0.16 + 0.04 * i as f32, 0.0, -0.16 + 0.04 * j as f32), v3(-0.12 + 0.04 * i as f32, 0.014, -0.12 + 0.04 * j as f32));
                }
            }
            for (i, j, c) in [(1usize, 0usize, 0usize), (3, 0, 0), (2, 3, 0), (5, 2, 0), (4, 5, 1), (7, 6, 1), (0, 7, 1), (6, 7, 1), (3, 4, 1)] {
                g.mat(Mat::Panel, [[0.10, 0.07, 0.06], [0.84, 0.76, 0.60]][c]);
                g.at(v3(-0.14 + 0.04 * i as f32, 0.014, -0.14 + 0.04 * j as f32), |g| g.lathe(&[v2(0.0155, 0.0), v2(0.0165, 0.004), v2(0.0155, 0.008), v2(0.0, 0.008)], 14));
            }
        });
    }));
    b.interact(Interact::new("aske-book", "Read the exercise book", Verb::Read("aske-book"), t.point(v3(-0.42, 0.82, 0.06)), 0.20, 2.3));
    b.interact(Interact::new("aske-deed", "Read the agreement", Verb::Read("aske-deed"), t.point(v3(0.18, 0.79, 0.02)), 0.22, 2.3));
    // What it says on the bottle.
    let s = v3(-1.72, 0.0, HI2.z - 0.36);
    b.solid("medicine", Support::Rests, |g| g.at(s, |g| {
        g.mat(Mat::Wood, shade(BEAM, 1.6));
        g.bevel(v3(-0.20, 0.56, -0.20), v3(0.20, 0.60, 0.20), 0.008);
        for (x, z) in [(-0.16f32, -0.16f32), (0.16, -0.16), (-0.16, 0.16), (0.16, 0.16)] {
            g.bar(v3(x, 0.0, z), v3(x, 0.57, z), 0.018, 0.018, 7);
        }
        g.at(v3(-0.04, 0.60, -0.02), |g| {
            g.mat(Mat::Marble, [0.20, 0.34, 0.26]);
            g.lathe(&[v2(0.0, 0.0), v2(0.038, 0.0), v2(0.040, 0.01), v2(0.040, 0.105), v2(0.014, 0.130), v2(0.014, 0.150), v2(0.0, 0.150)], 18);
            g.mat(Mat::Wood, [0.66, 0.50, 0.32]);
            g.at(Vec3::Y * 0.149, |g| g.lathe(&[v2(0.011, 0.0), v2(0.013, 0.020), v2(0.0, 0.020)], 10));
            g.mat(Mat::Paper, [0.92, 0.89, 0.78]);
            g.at(Vec3::Y * 0.030, |g| g.lathe_arc(&[v2(0.0408, 0.0), v2(0.0408, 0.052)], 10, PI * 1.05, PI * 1.95));
        });
        g.place(v3(0.10, 0.602, 0.0), Quat::from_rotation_y(0.4), |g| fittings::cutlery(g, 2));
    }));
    b.interact(Interact::new("medicine", "Look at the bottle", Verb::Listen(&["\"One spoonful at bedtime.\" It is full."]), s + v3(-0.04, 0.68, -0.02), 0.16, 2.2));

    // Pegs by the door. There is something on them until it gets dark.
    let pegs = v3(HI2.x, 0.0, 2.5);
    b.solid("pegs", Support::Fixed, |g| {
        g.mat(Mat::Wood, shade(BEAM, 1.3));
        g.bevel(v3(HI2.x - 0.03, 1.56, 1.95), v3(HI2.x + 0.01, 1.66, 3.05), 0.006);
        for (z, y) in [(2.20f32, 1.61f32), (2.75, 1.61)] {
            g.bar(v3(HI2.x - 0.02, y, z), v3(HI2.x - 0.10, y + 0.02, z), 0.012, 0.014, 7);
        }
    });
    let mut g = Geo::default();
    for (z, long, k, dye) in [(2.20f32, 1.18f32, 1.0f32, [0.36, 0.16, 0.14]), (2.75, 0.95, 0.66, [0.24, 0.30, 0.42])] {
        g.mat(Mat::Cloth, dye);
        g.with(Affine3A::from_scale_rotation_translation(Vec3::splat(k), Quat::from_rotation_y(-FRAC_PI_2), v3(HI2.x - 0.115, 1.60, z)), |g| g.add_dyed(&props::coat(z, long)));
    }
    let shoe = props::boot();
    for (z, k) in [(2.20f32, 0.88f32), (2.75, 0.60)] {
        g.with(Affine3A::from_scale_rotation_translation(Vec3::splat(k), Quat::from_rotation_y(-FRAC_PI_2), v3(HI2.x - 0.20, 0.004, z)), |g| fittings::boots(g, &shoe, [0.20, 0.13, 0.08]));
    }
    // They hang still, so what is laid on them from three sides may be laid on flat.
    g.mesh.verts.iter_mut().for_each(|v| v.mat &= !FROM_SIDES);
    let me = part(w, "coats", area, Iso::ID, g.mesh, Motion::Here, Drive::While("", "green:night"), 1.0, Noise::None);
    w.parts[me].solid = false;
    b.interact(Interact::new("coats", "Look at the coats", Verb::Listen(&["Two coats and two pairs of boots, one of each a good deal smaller. The small ones have never been out in anything."]), pegs + v3(-0.15, 1.25, 0.0), 0.45, 2.3).until("green:night"));
    b.interact(Interact::new("no-coats", "Look at the pegs", Verb::Listen(&["Two pegs, and nothing on them."]), pegs + v3(-0.08, 1.55, 0.0), 0.40, 2.3).after("green:night"));

    // A long way off, on the hill: two people, and a lantern between them.
    let top = BROW.with_y(hill(BROW.x, BROW.z));
    let mut g = Geo::default();
    let cloth = |g: &mut Geo, c: Vec3, h: Vec3, dye: Tint| {
        g.mat(Mat::Cloth, dye);
        g.with(Affine3A::from_scale_rotation_translation(h, Quat::IDENTITY, c), |g| ball(g, 12));
    };
    for (x, k, dye) in [(-0.42f32, 1.0f32, [0.36, 0.16, 0.14]), (0.42, 0.68, [0.24, 0.30, 0.42])] {
        // Sitting, leaning back on their hands, faces up.
        g.with(Affine3A::from_scale_rotation_translation(Vec3::splat(k), Quat::from_rotation_y(PI), v3(x, 0.0, 0.0)), |g| {
            cloth(g, v3(0.0, 0.34, 0.0), v3(0.20, 0.36, 0.15), dye);
            cloth(g, v3(0.0, 0.10, 0.28), v3(0.19, 0.11, 0.42), dye);
            for s in [-1.0f32, 1.0] {
                g.bar(v3(s * 0.17, 0.56, -0.02), v3(s * 0.24, 0.02, -0.30), 0.060, 0.038, 8);
            }
            g.mat(Mat::Wax, [0.66, 0.50, 0.40]);
            g.with(Affine3A::from_scale_rotation_translation(v3(0.095, 0.115, 0.105), Quat::from_rotation_x(-0.6), v3(0.0, 0.83, -0.05)), |g| ball(g, 12));
            g.mat(Mat::Leather, [0.16, 0.10, 0.06]);
            g.with(Affine3A::from_scale_rotation_translation(v3(0.105, 0.110, 0.100), Quat::from_rotation_x(-0.6), v3(0.0, 0.845, -0.085)), |g| ball(g, 12));
        });
    }
    let me = part(w, "two people", area, Iso::new(top, Quat::IDENTITY), g.mesh, Motion::Here, Drive::Flag("green:night"), 1.0, Noise::None);
    w.parts[me].solid = false;
    b.a.beacons.push(Beacon { flag: "green:night", pos: top + v3(0.02, 0.16, -0.35), size: 0.30, color: v3(1.0, 0.62, 0.26) * 1.6, reach: 4.5 });
    b.interact(Interact::new("two-people", "Look out", Verb::Listen(&["Two people on the hill, a long way off, sitting down, one large and one small. They are both looking up."]), at.point(v3(0.0, 1.60, 0.0)), 0.42, 3.0).after("green:night"));

    b.a.triggers.push(Trigger { id: "end-house", center: v3(-0.6, 1.4, 1.6), half: v3(1.6, 1.4, 1.3), text: "Somebody has brought a bed downstairs, to be near the fire.", checkpoint: true });
    b.a.spawn = Iso::yaw(v3(0.0, 0.01, 0.8), PI);
    b.a.floor = -8.0;
    w.areas.push(b.finish());
    yews.plant_on(w, area, Some(boy));

    let flat = |x: f32, z: f32| hill(x, z);
    sown.sow(w, area, LONG, 960, (v2(-9.0, 6.6), v2(4.0, 16.0)), 5.0, &flat, &|p| p.y > 6.7);
    sown.sow(w, area, LAWN, 961, (v2(-12.0, 6.6), v2(6.0, 22.0)), 9.0, &flat, &|p| p.y > 6.7);
    // Trees either side of the hill, and none on it.
    let away = |p: Vec2| p.y > 14.0 && (p.x - BROW.x).abs() > 13.0 + 0.10 * (p.y - 14.0) || p.y < -12.0;
    kinds.wood(w, area, 965, 46, 85.0, &hill, &away);
    area
}
