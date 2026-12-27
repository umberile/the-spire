//! Behind the wallpaper: whitewash, shelves of linen, a board of bells, and a
//! stair down to a door covered in green baize. Somebody lives at the bottom.

use super::fittings::*;
use crate::geo::*;
use crate::level::*;
use crate::places::gothic::{shade, Tint};
use crate::places::stacks::OAK;
use crate::places::{figures, props};
use crate::rng::Rng;
use crate::world::World;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const T: f32 = 0.12;
/// The room at the top, the stair, and the room at the bottom.
const ULO: Vec3 = Vec3::new(-2.3, 0.0, T);
const UHI: Vec3 = Vec3::new(2.3, 2.7, 4.8);
const STEPS: usize = 18;
const RISE: f32 = 0.178;
const GOING: f32 = 0.26;
const TOP: f32 = UHI.z + T;
const FOOT: f32 = TOP + (STEPS - 1) as f32 * GOING;
const LOW: f32 = -(STEPS as f32) * RISE;
const HALF: f32 = 0.65;
const HEAD: f32 = 2.35;
const LLO: Vec3 = Vec3::new(-1.1, LOW, FOOT + T);
const LHI: Vec3 = Vec3::new(2.9, LOW + 2.6, FOOT + T + 2.6);
const BUNK: Hole = Hole { x: 0.0, w: 1.95, sill: 0.45, spring: 1.95, rise: 0.0 };

const LIMEWASH: Tint = [0.84, 0.82, 0.76];
const GLOSS: Tint = [0.17, 0.25, 0.20];

/// Shiny green to the elbow and whitewash above it, on a wall facing +z.
fn dado(g: &mut Geo, x0: f32, x1: f32) {
    g.mat(SMOOTH, GLOSS);
    g.boxy(v3(x0, 0.0, -0.01), v3(x1, 1.22, 0.006));
    g.bevel(v3(x0, 0.0, 0.0), v3(x1, 0.12, 0.020), 0.006);
    g.mat(SMOOTH, [0.05, 0.05, 0.05]);
    g.boxy(v3(x0, 1.22, -0.01), v3(x1, 1.245, 0.007));
}

const BELLS: [&str; 20] = [
    "712", "713", "714", "715", "716", "717", "718", "719", "720", "721",
    "722", "723", "724", "DESK", "DINING", "CHAPEL", "BATH", "CELLAR", "ROOF", "HIM",
];

/// A bell on a curl of spring, as from its fixing.
fn spring(g: &mut Geo) {
    g.mat(Mat::Iron, [0.42, 0.41, 0.40]);
    let p: Vec<Vec3> = (0..=34).map(|i| {
        let t = i as f32 / 34.0;
        let a = t * TAU * 1.6;
        let r = 0.012 + 0.030 * t;
        v3(r * a.sin(), -0.01 - r * (1.0 - a.cos()) * 0.6 - 0.035 * t, 0.030)
    }).collect();
    g.sweep(&ngon(5, 0.0035, 0.0), &p, Vec3::Z, false, true);
    let end = *p.last().unwrap();
    g.mat(Mat::Gilt, props::BRASS);
    g.at(end - Vec3::Y * 0.062, |g| {
        g.lathe(&[v2(0.032, 0.0), v2(0.035, 0.003), v2(0.027, 0.020), v2(0.021, 0.045), v2(0.010, 0.060), v2(0.0, 0.062)], 16);
        g.lathe(&[v2(0.0, 0.055), v2(0.018, 0.044), v2(0.024, 0.020), v2(0.032, 0.0)], 16);
        g.with(Affine3A::from_translation(v3(0.0, 0.004, 0.0)) * Affine3A::from_scale(Vec3::splat(0.008)), |g| figures::ball(g, 8));
    });
}

fn folded(g: &mut Geo, r: &mut Rng, w: f32, high: f32) {
    let mut y = 0.0;
    while y < high {
        let t = r.range(0.022, 0.048);
        let c = [WHITE, WHITE, [0.90, 0.87, 0.78], [0.62, 0.70, 0.76], [0.74, 0.44, 0.38]][(r.f() * 4.99) as usize];
        g.mat(LINEN, shade(c, r.range(0.90, 1.0)));
        let (a, b) = (r.s() * 0.008, r.s() * 0.008);
        g.bevel(v3(-w * 0.5 + a, y, -0.18 + b), v3(w * 0.5 + a, y + t, 0.17 + b), t * 0.42);
        y += t;
    }
}

fn linen(g: &mut Geo, w: f32, h: f32) {
    let mut r = Rng::new(41);
    g.mat(Mat::Wood, [0.66, 0.58, 0.46]);
    let bays = 3;
    for k in 0..=bays {
        let x = -w * 0.5 + w * k as f32 / bays as f32;
        g.boxy(v3(x - 0.022, 0.0, 0.0), v3(x + 0.022, h, 0.46));
    }
    let shelves = [0.10f32, 0.56, 1.02, 1.48, 1.94];
    for (j, y) in shelves.into_iter().enumerate() {
        g.mat(Mat::Wood, [0.66, 0.58, 0.46]);
        g.bevel(v3(-w * 0.5, y - 0.026, 0.0), v3(w * 0.5, y, 0.47), 0.004);
        for k in 0..bays {
            let x0 = -w * 0.5 + w * k as f32 / bays as f32 + 0.05;
            let bay = w / bays as f32 - 0.10;
            if j == 4 {
                // Pillows and blankets, where nobody has to reach often.
                for q in 0..2 {
                    g.mat(LINEN, shade(WHITE, 0.95));
                    g.at(v3(x0 + bay * (0.27 + 0.46 * q as f32), y + 0.085, 0.24), |g| pillow(g, v3(bay * 0.23, 0.085, 0.19), 9));
                }
            } else if (j + k) % 4 == 3 {
                for q in 0..3 {
                    for v in 0..2 {
                        g.mat(Mat::Cloth, shade([[0.46, 0.22, 0.18], [0.34, 0.38, 0.33], [0.56, 0.48, 0.36]][(q + v) % 3], 1.0));
                        g.bar(v3(x0 + bay * (0.18 + 0.32 * q as f32), y + 0.066 + 0.128 * v as f32, 0.05), v3(x0 + bay * (0.18 + 0.32 * q as f32), y + 0.066 + 0.128 * v as f32, 0.43), 0.065, 0.065, 14);
                    }
                }
            } else {
                for q in 0..3 {
                    let high = r.range(0.14, 0.36);
                    g.at(v3(x0 + bay * (0.17 + 0.33 * q as f32), y, 0.24), |g| folded(g, &mut r, bay * 0.29, high));
                }
            }
        }
    }
}

/// A door covered in green cloth, so that it shuts without a sound.
fn baize() -> Mesh {
    let mut g = Geo::default();
    let (x0, x1, y0, h) = (0.004, DW - 0.004, 0.010, DH - 0.004);
    g.mat(Mat::Panel, shade(OAK, 0.5));
    g.boxy(v3(x0, y0, -0.056), v3(x1, h, -0.018));
    for s in [-1.0f32, 1.0] {
        let face = |z: f32| -0.037 + s * z;
        let put = |g: &mut Geo, a: Vec3, b: Vec3| {
            let (p, q) = (face(a.z), face(b.z));
            g.bevel(v3(a.x, a.y, p.min(q)), v3(b.x, b.y, p.max(q)), 0.004);
        };
        g.mat(Mat::Cloth, [0.13, 0.36, 0.20]);
        put(&mut g, v3(x0, y0, 0.015), v3(x1, h, 0.026));
        g.mat(Mat::Gilt, props::BRASS);
        put(&mut g, v3(x0 + 0.03, 0.03, 0.024), v3(x1 - 0.03, 0.22, 0.029));
        put(&mut g, v3(x1 - 0.14, 0.95, 0.024), v3(x1 - 0.05, 1.25, 0.029));
        // Nails, in lines, all the way round and across.
        let mut nail = |x: f32, y: f32| g.at(v3(x, y, face(0.027)), |g| g.with(Affine3A::from_scale(v3(0.007, 0.007, 0.005)), |g| figures::ball(g, 6)));
        for k in 0..=17 {
            let x = x0 + 0.035 + (x1 - x0 - 0.07) * k as f32 / 17.0;
            for y in [0.26, 1.36, h - 0.035] {
                nail(x, y);
            }
        }
        for k in 1..34 {
            let y = 0.26 + (h - 0.295) * k as f32 / 34.0;
            nail(x0 + 0.035, y);
            nail(x1 - 0.035, y);
        }
    }
    // An enamel plate, on the side the guests do not see.
    g.mat(SMOOTH, [0.93, 0.91, 0.84]);
    g.bevel(v3(DW * 0.5 - 0.17, 1.56, -0.012), v3(DW * 0.5 + 0.17, 1.68, -0.006), 0.002);
    g.mesh
}

pub fn build() -> World {
    let mut w = World { name: "service", ..Default::default() };
    let mut b = AreaBuilder::new("service", "The Service Stair");
    b.a.env = Env { ambient_up: v3(0.070, 0.066, 0.056), ambient_down: v3(0.046, 0.043, 0.037), exposure: 2.1, echo: 0.22, motes: 0.35, ..Default::default() };
    b.a.probes = Some((v3(-2.0, LOW + 0.3, 0.4), v3(2.6, 2.4, LHI.z - 0.3), 1.3));

    let (mx, lz) = ((LLO.x + LHI.x) * 0.5, (LLO.z + LHI.z) * 0.5);
    let up = Hole { x: 0.0, w: 1.0, sill: 0.0, spring: 2.18, rise: 0.0 };
    let well = Hole { x: 0.0, w: HALF * 2.0, sill: 0.0, spring: HEAD, rise: 0.0 };
    b.ghost("service walls", Support::Shell, |g| {
        g.mat(Mat::Plaster, LIMEWASH);
        shell(g, ULO, UHI, T, [&[up], &[], &[well], &[]]);
        shell(g, LLO, LHI, T, [&[Hole { x: -mx, ..well }], &[BUNK], &[Hole { x: mx, w: DW + 0.20, sill: 0.0, spring: DH + 0.08, rise: 0.0 }], &[]]);
        // The stairwell: two sides, and a ceiling that comes down with you.
        for s in [-1.0f32, 1.0] {
            g.boxy(v3((s * HALF).min(s * (HALF + T)), LOW - 0.2, TOP - 0.001), v3((s * HALF).max(s * (HALF + T)), HEAD + 0.12, FOOT + 0.001));
        }
        let (a, c) = (HEAD, HEAD + LOW);
        g.quad(v3(-HALF, a, TOP - 0.01), v3(HALF, a, TOP - 0.01), v3(HALF, c, FOOT + 0.01), v3(-HALF, c, FOOT + 0.01));
        g.quad(v3(HALF, a + 0.1, TOP - 0.01), v3(-HALF, a + 0.1, TOP - 0.01), v3(-HALF, c + 0.1, FOOT + 0.01), v3(HALF, c + 0.1, FOOT + 0.01));
        // Where the bed is let into the wall.
        let (x0, x1, z0, z1) = (LHI.x + T - 0.001, LHI.x + 0.95, lz - BUNK.w * 0.5, lz + BUNK.w * 0.5);
        let (y0, y1) = (LOW + BUNK.sill, LOW + BUNK.spring);
        g.mat(Mat::Wood, [0.60, 0.52, 0.40]);
        g.boxy(v3(x0, y0 - 0.08, z0), v3(x1, y0 - 0.002, z1));
        g.boxy(v3(x0, y1 + 0.002, z0), v3(x1, y1 + 0.08, z1));
        g.boxy(v3(x1, y0 - 0.08, z0 - 0.08), v3(x1 + 0.08, y1 + 0.08, z1 + 0.08));
        g.boxy(v3(x0, y0 - 0.08, z0 - 0.08), v3(x1, y1 + 0.08, z0 - 0.002));
        g.boxy(v3(x0, y0 - 0.08, z1 + 0.002), v3(x1, y1 + 0.08, z1 + 0.08));
    })
    .solid = true;
    b.solid("service dado", Support::Fixed, |g| {
        for (at, runs) in [
            (Iso::yaw(v3(0.0, 0.0, ULO.z), 0.0), vec![(-2.3, -0.5), (0.5, 2.3)]),
            (Iso::yaw(v3(UHI.x, 0.0, 0.0), -FRAC_PI_2), vec![(ULO.z, UHI.z)]),
            (Iso::yaw(v3(0.0, 0.0, UHI.z), PI), vec![(-2.3, -HALF - 0.004), (HALF + 0.004, 2.3)]),
            (Iso::yaw(v3(ULO.x, 0.0, 0.0), FRAC_PI_2), vec![(-UHI.z, -ULO.z)]),
            (Iso::yaw(v3(0.0, LOW, LLO.z), 0.0), vec![(LLO.x, -HALF - 0.004), (HALF + 0.004, LHI.x)]),
            (Iso::yaw(v3(0.0, LOW, LHI.z), PI), vec![(-LHI.x, -0.61), (0.61, -LLO.x)]),
            (Iso::yaw(v3(LLO.x, LOW, 0.0), FRAC_PI_2), vec![(-LHI.z, -LLO.z)]),
        ] {
            g.place(at.p, at.q, |g| for (a, c) in runs { dado(g, a, c) });
        }
        // Down the stair it follows the steps.
        for s in [-1.0f32, 1.0] {
            let x = s * (HALF - 0.006);
            let q = [v3(x, 0.0, TOP), v3(x, LOW, FOOT), v3(x, LOW + 1.22, FOOT), v3(x, 1.22, TOP)];
            g.mat(SMOOTH, GLOSS);
            if s > 0.0 { g.quad(q[0], q[1], q[2], q[3]) } else { g.quad(q[1], q[0], q[3], q[2]) }
            let k = [v3(x, 1.22, TOP), v3(x, LOW + 1.22, FOOT), v3(x, LOW + 1.25, FOOT), v3(x, 1.25, TOP)];
            g.mat(SMOOTH, [0.05; 3]);
            if s > 0.0 { g.quad(k[0], k[1], k[2], k[3]) } else { g.quad(k[1], k[0], k[3], k[2]) }
        }
        // A step down out of the wall has to have an edge to it.
        g.mat(Mat::Wood, [0.50, 0.40, 0.29]);
        for s in [-1.0f32, 1.0] {
            g.bevel(v3((s * 0.496).min(s * 0.58), 0.0, 0.0), v3((s * 0.496).max(s * 0.58), 2.18, T + 0.022), 0.006);
            g.bevel(v3((s * (HALF - 0.004)).min(s * (HALF + 0.08)), 0.0, UHI.z - 0.022), v3((s * (HALF - 0.004)).max(s * (HALF + 0.08)), HEAD, TOP), 0.006);
        }
        g.bevel(v3(-0.58, 2.176, 0.0), v3(0.58, 2.26, T + 0.022), 0.006);
        g.bevel(v3(-HALF - 0.08, HEAD - 0.004, UHI.z - 0.022), v3(HALF + 0.08, HEAD + 0.08, TOP), 0.006);
    });
    b.solid("service floors", Support::Shell, |g| {
        let tint = [0.62, 0.52, 0.40];
        boards(g, v2(ULO.x, 0.0), v2(UHI.x, TOP), 0.004, tint);
        boards(g, v2(LLO.x, FOOT), v2(LHI.x, LHI.z), LOW + 0.004, tint);
    });
    b.solid("service stair", Support::Rests, |g| {
        for k in 0..STEPS - 1 {
            let (y, z) = (-(k as f32 + 1.0) * RISE, TOP + k as f32 * GOING);
            g.mat(Mat::Wood, [0.55, 0.45, 0.33]);
            g.boxy(v3(-HALF, y - RISE - 0.15, z), v3(HALF, y - 0.03, z + GOING));
            g.bevel(v3(-HALF, y - 0.032, z - 0.002), v3(HALF, y, z + GOING + 0.022), 0.009);
            // Worn bare down the middle, and edged in brass.
            g.mat(Mat::Gilt, shade(props::BRASS, 0.7));
            g.boxy(v3(-HALF + 0.06, y - 0.004, z + GOING - 0.012), v3(HALF - 0.06, y + 0.0015, z + GOING + 0.0235));
        }
        g.mat(Mat::Panel, shade(OAK, 0.8));
        let (a, c) = (v3(-HALF + 0.07, 0.92, TOP + 0.1), v3(-HALF + 0.07, 0.92 + LOW, FOOT + 0.1));
        g.bar(a, c, 0.024, 0.024, 10);
        g.mat(Mat::Iron, [0.30; 3]);
        for k in 0..5 {
            let p = a.lerp(c, 0.06 + 0.22 * k as f32);
            g.bar(p, v3(-HALF, p.y - 0.06, p.z), 0.008, 0.008, 6);
        }
    });

    // ---- The board of bells ----
    let board = Iso::yaw(v3(ULO.x + 0.008, 0.0, 2.35), FRAC_PI_2);
    let peg = |k: usize| v3(-1.22 + 0.271 * (k % 10) as f32, if k < 10 { 2.13 } else { 1.72 }, 0.030);
    b.solid("bell board", Support::Fixed, |g| g.place(board.p, board.q, |g| {
        g.mat(Mat::Panel, shade(OAK, 0.6));
        g.bevel(v3(-1.45, 1.40, 0.0), v3(1.45, 2.30, 0.028), 0.008);
        g.bevel(v3(-1.50, 2.28, 0.0), v3(1.50, 2.35, 0.060), 0.012);
        g.bevel(v3(-1.50, 1.36, 0.0), v3(1.50, 1.42, 0.050), 0.012);
        for k in 0..BELLS.len() {
            g.at(peg(k) - Vec3::Z * 0.002, |g| {
                g.mat(Mat::Iron, [0.30; 3]);
                g.bevel(v3(-0.018, -0.022, 0.0), v3(0.018, 0.022, 0.034), 0.004);
            });
            if k > 0 {
                g.at(peg(k), |g| g.with(Affine3A::from_scale(Vec3::splat(1.3)), spring));
            }
            g.at(peg(k) - Vec3::Y * 0.245, |g| {
                g.mat(Mat::Paper, [0.90, 0.87, 0.78]);
                g.bevel(v3(-0.115, -0.032, -0.004), v3(0.115, 0.032, 0.003), 0.002);
            });
        }
        // The wires go up through the ceiling, and are gathered on the way.
        g.mat(Mat::Iron, [0.25; 3]);
        for k in 0..10 {
            let x = peg(k).x;
            g.bar(v3(x, 2.35, 0.03), v3(x * 0.55, 2.70, 0.03), 0.003, 0.003, 4);
        }
    }));
    for (k, text) in BELLS.into_iter().enumerate() {
        b.a.signs.push(Sign { text, pose: Iso::new(board.point(peg(k) + v3(0.0, -0.245, 0.0042)), board.q), w: 0.22, h: 0.055, size: 0.044, ink: [0.10, 0.08, 0.07], ..Default::default() });
    }
    let mut g = Geo::default();
    g.with(Affine3A::from_scale(Vec3::splat(1.3)), spring);
    w.meshes.push(g.mesh);
    w.nodes.push(Node { name: "bell of 712", area: 0, pose: Iso::new(board.point(peg(0)), board.q), axis: Vec3::Z, mesh: w.meshes.len() - 1, every: 7.12, note: 1244.5, ring: "", when: "", ..Default::default() });
    b.interact(Interact::new("bell-board", "Look at the bells", Verb::Listen(&[
        "One bell for every room on the seventh floor, and some others. The one that is still swinging is yours.",
        "You are here, and 712 is ringing. Whoever it is wants something, and has been taught to wait.",
        "It is polished more than the others. You think of all the bells you have not rung.",
    ]), board.point(peg(0) + v3(0.02, -0.10, 0.03)), 0.34, 2.8));
    b.interact(Interact::new("bell-him", "Look at the last bell", Verb::Listen(&["HIM. The bell is there and the spring is there. There is no wire to it."]), board.point(peg(19) - v3(0.0, 0.12, -0.03)), 0.16, 2.4));

    // ---- Linen ----
    let shelf = Iso::yaw(v3(UHI.x - 0.022, 0.0, 2.45), -FRAC_PI_2);
    b.solid("linen shelves", Support::Rests, |g| g.place(shelf.p, shelf.q, |g| linen(g, 3.9, 2.3)));
    // A paper label pasted on the edge of each shelf, hanging a little below it.
    let labels = [("SEVEN", 1.02f32), ("FORTY-ONE", 1.02), ("ELEVEN HUNDRED", 1.02), ("DROWNED", 1.48), ("EVERYBODY", 0.56), ("ROOF, UNDERSIDE", 1.48)].into_iter().enumerate().map(|(k, (t, y))| (t, v3([-1.3f32, 0.0, 1.3][k % 3], y - 0.027, 0.4715)));
    let labels: Vec<_> = labels.collect();
    b.ghost("linen labels", Support::Fixed, |g| g.place(shelf.p, shelf.q, |g| {
        g.mat(Mat::Paper, [0.90, 0.84, 0.70]);
        for (text, p) in &labels {
            let w = 0.05 + 0.0085 * text.len() as f32;
            g.boxy(*p - v3(w, 0.022, 0.0025), *p + v3(w, 0.022, 0.0));
        }
    }));
    for (text, p) in labels {
        b.a.signs.push(Sign { text, pose: Iso::new(shelf.point(p + Vec3::Z * 0.0006), shelf.q), w: 0.06 + 0.017 * text.len() as f32, h: 0.040, size: 0.024, ink: [0.10, 0.07, 0.05], ..Default::default() });
    }
    b.interact(Interact::new("linen", "Look at the linen", Verb::Listen(&[
        "Sheets, sorted by floor, and each floor's shelf is labelled. The pile for ELEVEN HUNDRED is the same size as the pile for SEVEN.",
        "The ones for ROOF, UNDERSIDE have tapes sewn on, to tie them to the beds.",
    ]), shelf.point(v3(0.35, 1.30, 0.40)), 0.55, 2.4));
    let hamper = v3(1.35, 0.004, 4.28);
    b.solid("laundry hamper", Support::Rests, |g| g.at(hamper, |g| {
        g.mat(Mat::Bark, [0.70, 0.56, 0.36]);
        let (x, z, h) = (0.42f32, 0.28f32, 0.62f32);
        for (a, c) in [(v3(-x, 0.07, -z), v3(x, h, -z + 0.03)), (v3(-x, 0.07, z - 0.03), v3(x, h, z)), (v3(-x, 0.07, -z), v3(-x + 0.03, h, z)), (v3(x - 0.03, 0.07, -z), v3(x, h, z)), (v3(-x, 0.07, -z), v3(x, 0.12, z))] {
            g.bevel(a, c, 0.012);
        }
        for s in [-1.0f32, 1.0] {
            for t in [-1.0f32, 1.0] {
                g.mat(Mat::Iron, [0.25; 3]);
                g.at(v3(s * (x - 0.07), 0.036, t * (z - 0.06)), |g| g.with(Affine3A::from_scale(v3(0.016, 0.036, 0.036)), |g| figures::ball(g, 12)));
            }
        }
        let mut r = Rng::new(9);
        for k in 0..7 {
            g.mat(LINEN, shade(WHITE, r.range(0.85, 1.0)));
            g.place(v3(r.s() * 0.16, 0.56 + 0.028 * k as f32, r.s() * 0.08), Quat::from_rotation_y(r.f() * 3.0) * Quat::from_rotation_x(r.s() * 0.2), |g| pillow(g, v3(0.24, 0.07, 0.17), 8));
        }
    }));
    let notice = Iso::yaw(v3(-1.45, 1.62, UHI.z - 0.004), PI);
    b.solid("notice to staff", Support::Fixed, |g| g.place(notice.p, notice.q, |g| {
        g.mat(Mat::Paper, [0.92, 0.88, 0.77]);
        g.boxy(v3(-0.24, -0.32, -0.004), v3(0.24, 0.32, 0.002));
        g.mat(Mat::Ash, [0.40, 0.36, 0.32]);
        for k in 0..14 {
            let y = 0.13 - 0.030 * k as f32;
            let l = [0.38f32, 0.40, 0.24, 0.39, 0.31][k % 5];
            g.quad(v3(-0.20, y, 0.0026), v3(-0.20 + l, y, 0.0026), v3(-0.20 + l, y + 0.006, 0.0026), v3(-0.20, y + 0.006, 0.0026));
        }
        g.mat(Mat::Gilt, props::BRASS);
        for (x, y) in [(-0.22f32, 0.30f32), (0.22, 0.30), (-0.22, -0.30), (0.22, -0.30)] {
            g.at(v3(x, y, 0.004), |g| g.with(Affine3A::from_scale(v3(0.008, 0.008, 0.004)), |g| figures::ball(g, 8)));
        }
    }));
    b.a.signs.push(Sign { text: "TO ALL FLOORS", pose: Iso::new(notice.point(v3(0.0, 0.225, 0.0040)), notice.q), w: 0.42, h: 0.08, size: 0.050, ink: [0.10, 0.06, 0.04], ..Default::default() });
    b.interact(Interact::new("staff-notice", "Read the notice", Verb::Read("staff-notice"), notice.point(v3(0.0, 0.0, 0.01)), 0.36, 2.5));

    // ---- The cupboard ----
    let deal = v3(1.78, LOW + 0.004, LLO.z + 0.36);
    b.solid("writing table", Support::Rests, |g| g.at(deal, |g| {
        props::table(g, 1.15, 0.58, 0.74);
        g.at(v3(-0.10, 0.74, 0.03), |g| props::papers(g, 0.21, 0.29, 7));
        g.at(v3(-0.38, 0.74, -0.04), |g| g.turn(0.5, |g| props::papers(g, 0.18, 0.25, 3)));
        // Ink, two pens, scissors for wicks.
        g.mat(Mat::Marble, [0.12, 0.13, 0.20]);
        g.at(v3(0.17, 0.74, -0.12), |g| g.lathe(&[v2(0.0, 0.0), v2(0.032, 0.0), v2(0.034, 0.010), v2(0.030, 0.040), v2(0.014, 0.048), v2(0.015, 0.060), v2(0.0, 0.058)], 16));
        g.mat(Mat::Wood, [0.30, 0.20, 0.13]);
        for (x, a) in [(0.24f32, 0.4f32), (0.29, 0.7)] {
            g.place(v3(x, 0.746, 0.06), Quat::from_rotation_y(a), |g| g.bar(v3(0.0, 0.0, -0.08), v3(0.0, 0.0, 0.08), 0.0045, 0.003, 6));
        }
        g.mat(Mat::Iron, [0.40; 3]);
        for a in [0.12f32, -0.12] {
            g.place(v3(0.43, 0.7435, 0.02), Quat::from_rotation_y(a + 1.0), |g| {
                g.boxy(v3(-0.004, 0.0, -0.09), v3(0.004, 0.003, 0.05));
                g.at(v3(0.0, 0.0015, 0.065), |g| g.with(Affine3A::from_scale(v3(0.015, 0.002, 0.018)), |g| figures::ball(g, 10)));
            });
        }
    }));
    b.solid("stool", Support::Rests, |g| g.at(deal + v3(-0.05, 0.0, 0.62), |g| {
        g.mat(Mat::Wood, [0.52, 0.41, 0.29]);
        g.lathe(&[v2(0.0, 0.43), v2(0.155, 0.43), v2(0.165, 0.445), v2(0.155, 0.465), v2(0.0, 0.46)], 26);
        for k in 0..3 {
            let a = TAU * k as f32 / 3.0;
            g.bar(v3(0.16 * a.cos(), 0.0, 0.16 * a.sin()), v3(0.09 * a.cos(), 0.44, 0.09 * a.sin()), 0.014, 0.017, 9);
        }
    }));
    b.interact(Interact::new("pell-drafts", "Read the papers", Verb::Read("pell-drafts"), deal + v3(-0.10, 0.77, 0.03), 0.24, 2.5));
    let nail = Iso::yaw(v3(1.78, LOW + 1.52, LLO.z), 0.0);
    let mut flame = Vec3::ZERO;
    b.solid("the missing lamp", Support::Fixed, |g| g.place(nail.p, nail.q, |g| {
        flame = nail.point(wall_lamp(g));
        // Its pipe, cut short.
        g.mat(Mat::Gilt, shade(props::BRASS, 0.7));
        let p = [v3(0.03, -0.05, 0.012), v3(0.05, -0.16, 0.018), v3(0.12, -0.22, 0.018), v3(0.20, -0.20, 0.018)];
        g.sweep(&ngon(7, 0.008, 0.0), &p, Vec3::Z, false, true);
    })).shadowless = true;
    w.wicks.push(WickDef { part: None, id: "lamp-eleven".into(), area: 0, pos: flame, body: None, fuel: Fuel::Lamp, lit: true, shadow: true, mesh: None });
    b.interact(Interact::new("lamp-eleven", "Look at the lamp", Verb::Listen(&["The eleventh lamp from upstairs, on a nail. The pipe has been cut a hand's breadth below the plate, and joined to nothing. It is burning."]), nail.point(v3(0.0, 0.05, 0.12)), 0.30, 2.8));
    // The bed in the wall.
    let bunk = v3(LHI.x + T, LOW + BUNK.sill, lz);
    b.solid("bed in the wall", Support::Rests, |g| g.at(bunk, |g| {
        let (z, x) = (BUNK.w * 0.5 - 0.03, 0.80);
        g.mat(LINEN, shade(WHITE, 0.86));
        g.bevel(v3(-0.08, 0.0, -z), v3(x, 0.13, z), 0.035);
        g.mat(Mat::Cloth, [0.36, 0.37, 0.40]);
        g.bevel(v3(-0.092, 0.05, -z + 0.52), v3(x - 0.01, 0.150, z - 0.012), 0.035);
        g.mat(LINEN, WHITE);
        g.bevel(v3(-0.096, 0.10, -z + 0.46), v3(x - 0.003, 0.160, -z + 0.645), 0.018);
        g.place(v3(0.36, 0.20, -z + 0.23), Quat::from_rotation_z(0.03), |g| pillow(g, v3(0.33, 0.075, 0.19), 12));
        // A shelf over the foot of it: a mug, a comb, a candle end.
        g.mat(Mat::Wood, [0.55, 0.45, 0.33]);
        g.bevel(v3(0.60, 0.92, 0.10), v3(0.83, 0.945, 0.90), 0.004);
        g.mat(Mat::Marble, [0.80, 0.84, 0.88]);
        g.at(v3(0.70, 0.945, 0.30), |g| g.lathe(&[v2(0.0, 0.0), v2(0.036, 0.0), v2(0.040, 0.085), v2(0.036, 0.085), v2(0.033, 0.008), v2(0.0, 0.008)], 18));
        g.at(v3(0.70, 0.945, 0.62), |g| { props::candle(g, 0.018, 0.05); });
    }));
    b.solid("bed curtain", Support::Hangs, |g| {
        let at = Iso::yaw(v3(LHI.x - 0.045, LOW, lz), -FRAC_PI_2);
        g.place(at.p, at.q, |g| {
            g.mat(Mat::Iron, [0.32; 3]);
            g.bar(v3(-1.05, 2.05, 0.0), v3(1.05, 2.05, 0.0), 0.009, 0.009, 7);
            for x in [-1.03f32, 1.03] {
                g.bar(v3(x, 2.05, 0.0), v3(x, 2.05, -0.046), 0.007, 0.007, 6);
            }
            for side in [1.0f32, -1.0] {
                g.mat(Mat::Cloth, shade([0.45, 0.42, 0.36], if side > 0.0 { 1.0 } else { 0.8 }));
                g.sheet(40, 10, |i, j| {
                    let (u, v) = (i as f32 / 40.0, j as f32 / 10.0);
                    let f = |u: f32, v: f32| v3(0.70 + 0.34 * u + 0.02 * (1.0 - v), 0.30 + 1.75 * v, (0.024 + 0.012 * (1.0 - v)) * (u * TAU * 5.0).sin() + 0.003 * side);
                    let n = (f(u + 0.01, v) - f(u - 0.01, v)).cross(f(u, v + 0.02) - f(u, v - 0.02));
                    (f(u, v), n.normalize_or(Vec3::Z) * side, v2(u, v * 2.0))
                });
            }
        });
    });
    b.interact(Interact::new("pell-letter", "Look under the pillow", Verb::Read("pell-letter"), bunk + v3(0.16, 0.20, -BUNK.w * 0.5 + 0.27), 0.28, 2.4));
    w.echoes.push(Echo { id: "pell", area: 0, pos: bunk + v3(0.3, 0.5, 0.0), lines: &["\"Two Rs. I did tell them. Two Rs and two Ls.\"", "\"She'll see it's not my writing. She'll see that, won't she.\"", "\"Ten lit, and one for me.\""] });
    b.solid("boots under the stair table", Support::Rests, |g| {
        let boot = props::boot();
        g.place(deal + v3(0.24, 0.0, 0.02), Quat::from_rotation_y(0.1), |g| boots(g, &boot, [0.14, 0.10, 0.08]));
    });

    // ---- The way through ----
    let out = Iso::yaw(v3(0.0, LOW, LHI.z + DEEP), PI);
    b.solid("baize door frame", Support::Fixed, |g| {
        let inner = Iso::yaw(v3(0.0, LOW, LHI.z), PI);
        g.place(inner.p, inner.q, |g| casing(g, BROWN));
    });
    let leaf = hung_mesh(&mut w, 0, out, "baize-door", "baize", baize());
    b.a.signs.push(Sign { text: "SMILE", pose: Iso::new(v3(DW * 0.5, 1.62, -0.0052), Quat::IDENTITY), w: 0.32, h: 0.11, size: 0.085, ink: [0.10, 0.08, 0.07], on: Some(leaf), ..Default::default() });
    b.portal("hall", out, DOORWAY);
    b.door("baize-door");
    b.interact(Interact::on_door("baize", "Pull the door", Verb::Set("baize"), &Iso::new(out.point(v3(0.0, 0.0, DEEP)), out.q)).until("baize"));
    b.portal("corridor", Iso::ID, Hole { x: 0.0, ..up });

    let lamp = Iso::yaw(v3(1.45, 1.90, ULO.z), 0.0);
    let mut over = Vec3::ZERO;
    b.solid("service lamp", Support::Fixed, |g| g.place(lamp.p, lamp.q, |g| over = lamp.point(wall_lamp(g)))).shadowless = true;
    w.wicks.push(WickDef { part: None, id: "service-lamp".into(), area: 0, pos: over, body: None, fuel: Fuel::Lamp, lit: true, shadow: true, mesh: None });

    // Half way down, over people's heads, so that nobody has to feel for the next step.
    let half_way = Iso::yaw(v3(HALF, -RISE * 9.0 + 1.97, TOP + 8.0 * GOING), -FRAC_PI_2);
    let mut flame = Vec3::ZERO;
    b.solid("stair lamp", Support::Fixed, |g| g.place(half_way.p, half_way.q, |g| g.with(Affine3A::from_scale(Vec3::splat(0.72)), |g| flame = half_way.point(wall_lamp(g) * 0.72)))).shadowless = true;
    w.wicks.push(WickDef { part: None, id: "stair-lamp".into(), area: 0, pos: flame, body: None, fuel: Fuel::Lamp, lit: true, shadow: true, mesh: None });

    b.opening("behind the paper", &[v3(0.0, 0.0, -1.0), v3(0.0, 0.0, 1.0), v3(0.0, 0.0, 4.4)]);
    b.opening("down the service stair", &[v3(0.0, 0.0, 4.4), v3(0.0, LOW, FOOT + 0.6), v3(-0.1, LOW, LHI.z - 0.9)]);
    b.a.triggers.push(Trigger { id: "service", center: v3(0.0, 1.2, 1.6), half: v3(2.2, 1.4, 1.2), text: "Whitewash and floorboards. It smells of starch and warm iron, and a small bell is going.", checkpoint: true });
    b.a.spawn = Iso::yaw(v3(0.0, 0.02, 1.2), PI);
    b.a.floor = LOW - 6.0;
    w.areas.push(b.finish());
    w
}
