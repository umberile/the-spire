//! What the hotel is furnished with. Everything stands on y = 0 and faces +z
//! unless it says otherwise.

use crate::geo::*;
use crate::level::*;
use crate::places::gothic::{shade, Tint};
use crate::places::stacks::{self, OAK};
use crate::places::{ascent, figures, props};
use crate::rng::Rng;
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// A guest's door: how big, how far back in the wall it hangs, how thick the
/// wall is.
pub const DW: f32 = 0.96;
pub const DH: f32 = 2.10;
pub const DEEP: f32 = 0.15;
pub const DOORWAY: Hole = Hole { x: 0.0, w: DW, sill: 0.0, spring: DH, rise: 0.0 };
/// How far a door's outer face stands back from the wall.
const BACK: f32 = 0.073;

pub const GREEN: (Mat, Tint) = (SMOOTH, [0.33, 0.47, 0.41]);
pub const CREAM: (Mat, Tint) = (SMOOTH, [0.86, 0.83, 0.74]);
/// Plaster that has never had a crack in it.
pub const SMOOTH: Mat = Mat::Wax;
/// Linen, ironed.
pub const LINEN: Mat = Mat::Paper;
pub const BROWN: (Mat, Tint) = (Mat::Panel, [0.258, 0.179, 0.129]);
pub const DARK: (Mat, Tint) = (Mat::Panel, [0.169, 0.117, 0.085]);
pub const WHITE: Tint = [0.94, 0.93, 0.89];
pub const SILVER: Tint = [0.85, 0.84, 0.82];
const INK: Tint = [0.10, 0.06, 0.04];

/// The frame round a door in a wall that faces +z: what stands proud of the
/// wall, and the way through it.
pub fn casing(g: &mut Geo, paint: (Mat, Tint)) {
    g.mat(paint.0, paint.1);
    let (x, h, f) = (DW * 0.5, DH, 0.13);
    for e in [-1.0f32, 1.0] {
        let (a, b) = ((e * x).min(e * (x + f)), (e * x).max(e * (x + f)));
        g.bevel(v3(a, 0.0, -DEEP - 0.04), v3(b, h, 0.045), 0.012);
        g.bevel(v3(a - 0.012, 0.0, -0.06), v3(b + 0.012, 0.22, 0.058), 0.010);
        // What the door shuts against.
        let s = (e * (x - 0.018), e * (x + 0.01));
        g.boxy(v3(s.0.min(s.1), 0.0, -BACK + 0.002), v3(s.0.max(s.1), h, -BACK + 0.030));
    }
    g.bevel(v3(-x - f, h, -DEEP - 0.04), v3(x + f, h + 0.13, 0.045), 0.012);
    g.bevel(v3(-x - f - 0.05, h + 0.13, -0.06), v3(x + f + 0.05, h + 0.19, 0.085), 0.018);
}

/// A panelled door, alike on both sides but for the number. Its hinge is at
/// the origin; it reaches along +x, and its outer face looks towards -z.
pub fn leaf(paint: (Mat, Tint)) -> Mesh {
    let mut g = Geo::default();
    let (x0, x1, y0, h) = (0.004, DW - 0.004, 0.010, DH - 0.004);
    let mid = DW * 0.5;
    g.mat(paint.0, paint.1);
    g.boxy(v3(x0, y0, -0.050), v3(x1, h, -0.024));
    for s in [-1.0f32, 1.0] {
        // Rails and stiles, proud of the panels, on this face and that one.
        g.place(v3(mid, 0.0, -0.037), if s > 0.0 { Quat::IDENTITY } else { Quat::from_rotation_y(PI) }, |g| {
            let (x, s, z0, t) = ((x1 - x0) * 0.5, 0.115, 0.008, 0.025);
            g.mat(paint.0, paint.1);
            for (a, b) in [(v2(-x, y0), v2(-x + s, h)), (v2(x - s, y0), v2(x, h)), (v2(-x + s, y0), v2(x - s, 0.24)), (v2(-x + s, 0.92), v2(x - s, 1.06)), (v2(-x + s, h - 0.13), v2(x - s, h)), (v2(-0.05, 0.24), v2(0.05, 0.92)), (v2(-0.05, 1.06), v2(0.05, h - 0.13))] {
                g.bevel(v3(a.x, a.y, z0), v3(b.x, b.y, t), 0.007);
            }
            for (a, b) in [(v2(-x + s, 0.24), v2(-0.05, 0.92)), (v2(0.05, 0.24), v2(x - s, 0.92)), (v2(-x + s, 1.06), v2(-0.05, h - 0.13)), (v2(0.05, 1.06), v2(x - s, h - 0.13))] {
                g.bevel(v3(a.x + 0.045, a.y + 0.045, z0), v3(b.x - 0.045, b.y - 0.045, 0.019), 0.006);
            }
        });
        g.place(v3(DW - 0.072, 0.0, -0.037 + 0.025 * s), if s > 0.0 { Quat::IDENTITY } else { Quat::from_rotation_y(PI) }, |g| lever(g, -s));
    }
    // A brass plate for the number.
    g.mat(Mat::Gilt, props::BRASS);
    g.bevel(v3(mid - 0.135, 1.515, -0.068), v3(mid + 0.135, 1.665, -0.055), 0.004);
    g.mesh
}

/// A door handle, its key-plate, and the arm pointing along x by `s`.
fn lever(g: &mut Geo, s: f32) {
    g.mat(Mat::Gilt, props::BRASS);
    g.bevel(v3(-0.030, 0.90, -0.004), v3(0.030, 1.12, 0.008), 0.004);
    g.bar(v3(0.0, 1.045, 0.004), v3(0.0, 1.045, 0.052), 0.011, 0.011, 10);
    let p: Vec<Vec3> = (0..=6).map(|i| { let t = i as f32 / 6.0; v3(s * 0.125 * t, 1.045 - 0.010 * (PI * t).sin(), 0.052 - 0.004 * t) }).collect();
    g.sweep(&ngon(8, 0.0095, 0.0), &p, Vec3::Y, false, true);
    g.mat(Mat::Ash, [0.02; 3]);
    g.quad(v3(-0.006, 0.945, 0.0085), v3(0.006, 0.945, 0.0085), v3(0.004, 0.975, 0.0085), v3(-0.004, 0.975, 0.0085));
}

/// Where a door's number goes, seen from in front of its wall.
pub fn number_at() -> Iso {
    Iso::new(v3(0.0, 1.59, -BACK + 0.0085), Quat::IDENTITY)
}

/// A door that does not open, in a wall that faces +z.
pub fn shut(g: &mut Geo, leaf: &Mesh, frame: (Mat, Tint)) {
    casing(g, frame);
    g.place(v3(DW * 0.5, 0.0, -0.135), Quat::from_rotation_y(PI), |g| g.add(leaf));
    g.mat(Mat::Ash, [0.03; 3]);
    g.quad(v3(-DW * 0.5, 0.0, -DEEP + 0.004), v3(DW * 0.5, 0.0, -DEEP + 0.004), v3(DW * 0.5, DH, -DEEP + 0.004), v3(-DW * 0.5, DH, -DEEP + 0.004));
}

/// The number on a door.
pub fn number(text: &'static str, wall: &Iso) -> Sign {
    Sign { text, pose: number_at().then(wall), w: 0.26, h: 0.13, size: 0.115, ink: INK, ..Default::default() }
}

/// A door that opens, away from whoever is outside it, into this place. `at`
/// is the doorway: in the outer face of the wall, looking in.
#[allow(clippy::too_many_arguments)]
pub fn hung(w: &mut World, b: &mut AreaBuilder, area: usize, at: Iso, id: &'static str, by: &'static str, paint: (Mat, Tint), text: &'static str) -> usize {
    let part = hung_mesh(w, area, at, id, by, leaf(paint));
    if !text.is_empty() {
        b.a.signs.push(Sign { text, pose: Iso::new(v3(DW * 0.5, 1.59, -0.0685), Quat::from_rotation_y(PI)), w: 0.26, h: 0.13, size: 0.115, ink: INK, on: Some(part), ..Default::default() });
    }
    part
}

/// The same, whatever the door is made of.
pub fn hung_mesh(w: &mut World, area: usize, at: Iso, id: &'static str, by: &'static str, mesh: Mesh) -> usize {
    w.meshes.push(mesh);
    w.parts.push(Part {
        on: None,
        id,
        area,
        pose: Iso::new(at.point(v3(-DW * 0.5, 0.0, 0.135)), at.q),
        mesh: w.meshes.len() - 1,
        hull: None,
        solid: true,
        motion: Motion::Turn { axis: Vec3::Y, angle: -1.56 },
        by: Drive::Flag(by),
        speed: 0.9,
        noise: Noise::Wood,
        plumb: false,
        flies: false,
    });
    w.parts.len() - 1
}

/// A tulip of frosted glass, for the lamps.
pub fn tulip(g: &mut Geo) {
    g.mat(Mat::Wax, [0.98, 0.90, 0.74]);
    let n = g.mesh.verts.len();
    g.lathe(&[v2(0.050, 0.0), v2(0.075, 0.03), v2(0.085, 0.10), v2(0.075, 0.16), v2(0.100, 0.21), v2(0.096, 0.21), v2(0.071, 0.16), v2(0.081, 0.10), v2(0.071, 0.03), v2(0.046, 0.0)], 18);
    for v in &mut g.mesh.verts[n..] {
        v.mat |= CLEAR;
    }
}

/// A lamp on a wall that faces +z. Returns where it burns.
pub fn wall_lamp(g: &mut Geo) -> Vec3 {
    let f = stacks::sconce(g);
    g.at(v3(0.0, 0.10, 0.26), tulip);
    f
}

/// A lamp with a shade, to stand on something. Returns where it burns.
pub fn table_lamp(g: &mut Geo, silk: Tint) -> Vec3 {
    g.mat(Mat::Gilt, props::BRASS);
    g.lathe(&[v2(0.0, 0.0), v2(0.082, 0.0), v2(0.086, 0.012), v2(0.034, 0.030), v2(0.015, 0.07), v2(0.030, 0.13), v2(0.016, 0.19), v2(0.012, 0.29), v2(0.0, 0.29)], 20);
    // The wire that holds the shade.
    g.bar(v3(0.0, 0.28, 0.0), v3(0.0, 0.449, 0.0), 0.003, 0.003, 5);
    for k in 0..3 {
        let a = TAU * k as f32 / 3.0;
        g.bar(v3(0.0, 0.446, 0.0), v3(0.083 * a.cos(), 0.446, 0.083 * a.sin()), 0.002, 0.002, 4);
    }
    g.mat(Mat::Wax, silk);
    g.lathe(&[v2(0.168, 0.235), v2(0.150, 0.31), v2(0.105, 0.40), v2(0.082, 0.455), v2(0.080, 0.455), v2(0.103, 0.40), v2(0.148, 0.31), v2(0.166, 0.235)], 28);
    v3(0.0, 0.25, 0.0)
}

/// Something stuffed: `half` across, and square in plan as pillows are.
pub fn pillow(g: &mut Geo, half: Vec3, n: usize) {
    for s in [1.0f32, -1.0] {
        g.sheet(n, n, |i, j| {
            let (u, v) = (i as f32 / n as f32 * 2.0 - 1.0, j as f32 / n as f32 * 2.0 - 1.0);
            let f = |u: f32, v: f32| {
                let (a, b) = (1.0 - u.abs().powi(4), 1.0 - v.abs().powi(4));
                // Drawn in along the edges, so that the corners stick out.
                let p = v3(u * (1.0 - 0.07 * (1.0 - v * v)), (a * b).max(0.0).powf(0.45), v * (1.0 - 0.07 * (1.0 - u * u)));
                v3(p.x * half.x, p.y * half.y * s, p.z * half.z)
            };
            let e = 0.03;
            let du = f((u + e).min(1.0), v) - f((u - e).max(-1.0), v);
            let dv = f(u, (v + e).min(1.0)) - f(u, (v - e).max(-1.0));
            let rim = (1.0 - u.abs().max(v.abs())) < 0.02;
            let n = if rim { v3(u, 1.1 * s, v) } else { dv.cross(du) * s };
            (f(u, v), n.normalize_or(Vec3::Y * s), v2(u * half.x, v * half.z))
        });
    }
}

/// A bed, head at -z, `w` and `l` its half-sizes. Turned down on the +x side if
/// asked, and otherwise made. Returns how high the pillow is.
pub fn bed(g: &mut Geo, w: f32, l: f32, down: bool, quilt: Tint) -> f32 {
    let wood = shade(OAK, 0.62);
    // Head and foot, padded and buttoned, in a carved frame.
    for (z, top, s) in [(-l, 1.36f32, 1.0f32), (l, 0.80, -1.0)] {
        g.place(v3(0.0, 0.0, z), if s > 0.0 { Quat::IDENTITY } else { Quat::from_rotation_y(PI) }, |g| {
            g.mat(Mat::Panel, wood);
            for e in [-1.0f32, 1.0] {
                g.bevel(v3(e * w - 0.045, 0.0, -0.085), v3(e * w + 0.045, top, 0.005), 0.012);
                g.at(v3(e * w, top + 0.045, -0.04), |g| g.with(Affine3A::from_scale(Vec3::splat(0.055)), |g| figures::ball(g, 14)));
            }
            let arch: Vec<Vec3> = (0..=16).map(|i| { let t = i as f32 / 16.0 * 2.0 - 1.0; v3(t * w, top - 0.03 + 0.13 * (1.0 - t * t), -0.04) }).collect();
            g.sweep(&[v2(-0.045, -0.03), v2(0.045, -0.03), v2(0.052, 0.0), v2(0.03, 0.035), v2(-0.03, 0.035), v2(-0.052, 0.0)], &arch, Vec3::Y, false, true);
            g.bevel(v3(-w, 0.22, -0.075), v3(w, 0.40, -0.005), 0.012);
            g.mat(Mat::Cloth, shade(quilt, 0.75));
            g.sheet(28, 12, |i, j| {
                let (u, v) = (i as f32 / 28.0 * 2.0 - 1.0, j as f32 / 12.0);
                let y1 = top - 0.05 + 0.13 * (1.0 - u * u);
                let f = |u: f32, v: f32| {
                    let edge = (1.0 - u.abs().powi(8)) * (1.0 - (2.0 * v - 1.0).abs().powi(8));
                    0.045 * edge.max(0.0).sqrt() - 0.020 * ((u * PI * 3.5).cos() * (v * PI * 3.0).cos()).abs().powi(6) - 0.045
                };
                let e = 0.02;
                let n = v3(-(f(u + e, v) - f(u - e, v)) / (2.0 * e * w), -(f(u, v + e) - f(u, v - e)) / (2.0 * e * (y1 - 0.4)), 1.0);
                (v3(u * (w - 0.04), 0.38 + (y1 - 0.38) * v, f(u, v) + 0.012), n.normalize(), v2(u * w, v))
            });
            g.mat(Mat::Panel, wood);
            // The board behind it, cut to the arch.
            for k in 0..16 {
                let at = |k: usize| { let t = k as f32 / 8.0 - 1.0; (t * w, top - 0.03 + 0.13 * (1.0 - t * t)) };
                let (a, b) = (at(k), at(k + 1));
                g.boxy(v3(a.0, 0.38, -0.07), v3(b.0, a.1.min(b.1), -0.035));
            }
        });
    }
    g.mat(Mat::Panel, wood);
    for e in [-1.0f32, 1.0] {
        g.bevel(v3((e * w).min(e * (w - 0.05)), 0.24, -l), v3((e * w).max(e * (w - 0.05)), 0.40, l), 0.010);
    }
    g.mat(LINEN, shade(WHITE, 0.92));
    g.bevel(v3(-w + 0.045, 0.30, -l + 0.02), v3(w - 0.045, 0.58, l - 0.02), 0.07);
    // The under-sheet, drawn tight.
    let top = 0.592;
    g.mat(LINEN, WHITE);
    g.bevel(v3(-w + 0.040, 0.40, -l + 0.018), v3(w - 0.040, top, l - 0.018), 0.072);
    // Bolster and pillows.
    for e in [-1.0f32, 1.0] {
        let lean = if down { 0.20 } else { 0.42 };
        g.mat(LINEN, shade(WHITE, 1.02));
        g.place(v3(e * w * 0.48, top + 0.075, -l + 0.25), Quat::from_rotation_y(0.03 * e) * Quat::from_rotation_x(lean), |g| pillow(g, v3(w * 0.45, 0.085, 0.235), 14));
    }
    // The quilt: up over the bed, down both sides, and folded back from one
    // corner. Seen from above it stops along a line.
    let (over, r) = (0.36f32, 0.075f32);
    let edge = |s: f32| if down { -l + 0.56 + ((s + 0.15) * 0.95).max(0.0).min(0.95) } else { -l + 0.50 };
    let hang = move |s: f32, lift: f32| -> (Vec3, Vec3) {
        // Along the cloth from the middle: flat, round the edge, then down.
        let (a, flat) = (s.abs(), w + 0.012 - r);
        let bend = r * FRAC_PI_2;
        let (x, y, n) = if a <= flat {
            (a, 0.0, v3(0.0, 1.0, 0.0))
        } else if a <= flat + bend {
            let q = (a - flat) / r;
            (flat + r * q.sin(), -r * (1.0 - q.cos()), v3(q.sin(), q.cos(), 0.0))
        } else {
            (flat + r, -r - (a - flat - bend), v3(1.0, 0.0, 0.0))
        };
        let n = v3(n.x * s.signum(), n.y, 0.0);
        (v3(x * s.signum(), top + 0.018 + y, 0.0) + n * lift, n)
    };
    let wide = w - r + r * FRAC_PI_2 + over;
    let puff = |s: f32, z: f32| 0.030 * ((s * PI / 0.27).sin() * (z * PI / 0.27).sin()).abs().powf(0.55);
    let foot = l - 0.055;
    // Its lining first, plain, and seen from below or at the fold.
    for (n, m, side) in [(24usize, 20usize, -1.0f32), (24, 20, 1.0), (72, 76, 1.0)] {
    let fine = n == 72;
    g.mat(Mat::Cloth, if fine { quilt } else { shade(quilt, 0.6) });
    g.sheet(n, m, |i, j| {
        let s = (i as f32 / n as f32 * 2.0 - 1.0) * wide;
        let at = |s: f32, t: f32| {
            let z = foot + (edge(s) - foot) * t;
            let sag = 0.010 * (z * 9.0).sin() * ((s.abs() - w).max(0.0) / over);
            // Pressed flat where the sheet is folded back over it.
            let free = ((z - edge(s)) / 0.10 - 1.4).clamp(0.0, 1.0);
            hang(s, if fine { 0.012 + puff(s, z) * free + sag * free } else { 0.006 }).0 + Vec3::Z * z
        };
        let t = j as f32 / m as f32;
        // Sewn to its lining all the way round.
        let hem = i == 0 || i == n || j == 0 || j == m;
        let e = 0.004;
        let n = (at(s, (t + e).min(1.0)) - at(s, (t - e).max(0.0))).cross(at(s + 0.01, t) - at(s - 0.01, t));
        let up = hang(s, 0.0).1;
        let seam = foot + (edge(s) - foot) * t;
        (if hem { hang(s, 0.006).0 + Vec3::Z * seam } else { at(s, t) }, if n.dot(up) < 0.0 { -n } else { n }.normalize_or(up) * side, v2(s, t * 2.0))
    });
    }
    // The sheet turned back over the edge of it, and the quilt's own lining.
    let lap = if down { 0.30 } else { 0.24 };
    g.mat(LINEN, WHITE);
    for side in [-1.0f32, 1.0] {
    g.sheet(48, 8, |i, j| {
        let s = (i as f32 / 48.0 * 2.0 - 1.0) * (wide - 0.10);
        let t = j as f32 / 8.0;
        let e = 0.01;
        let slope = (edge(s + e) - edge(s - e)) / (2.0 * e);
        let z = edge(s) - 0.012 + (lap + 0.03) * t;
        // Rolled at the fold, thin where it ends.
        let lift = 0.018 + 0.050 * (1.0 - (1.0 - t * 2.4).max(0.0).powi(2)).max(0.0).sqrt() * (1.0 - 0.30 * t);
        let hem = i == 0 || i == 48 || j == 0 || j == 8;
        let (p, n) = hang(s, if hem { lift * 0.85 } else if side > 0.0 { lift } else { lift * 0.7 });
        // Both faces of it look outwards at the fold and at the hem.
        let out = v3(slope, 0.0, -1.0) * ((1.0 - t * 5.0).max(0.0) - (t * 5.0 - 4.0).max(0.0));
        (p + Vec3::Z * z, (n * side + out).normalize(), v2(s, t * 0.3))
    });
    }
    top + 0.16
}

/// A bedside table with a drawer.
pub fn bedside(g: &mut Geo) {
    let c = shade(OAK, 0.66);
    g.mat(Mat::Panel, c);
    g.bevel(v3(-0.25, 0.60, -0.21), v3(0.25, 0.635, 0.22), 0.012);
    g.bevel(v3(-0.225, 0.44, -0.195), v3(0.225, 0.60, 0.190), 0.006);
    g.bevel(v3(-0.225, 0.14, -0.19), v3(0.225, 0.165, 0.185), 0.006);
    for s in [-1.0f32, 1.0] {
        for t in [-1.0f32, 1.0] {
            g.bar(v3(s * 0.205, 0.0, t * 0.175), v3(s * 0.205, 0.45, t * 0.175), 0.012, 0.022, 9);
        }
    }
    g.mat(Mat::Panel, shade(c, 1.25));
    g.bevel(v3(-0.19, 0.465, 0.185), v3(0.19, 0.580, 0.200), 0.005);
    g.mat(Mat::Gilt, props::BRASS);
    g.at(v3(0.0, 0.523, 0.212), |g| g.with(Affine3A::from_scale(Vec3::splat(0.016)), |g| figures::ball(g, 10)));
}

/// A round table on one turned leg.
pub fn round_table(g: &mut Geo, r: f32, h: f32) {
    let c = shade(OAK, 0.72);
    g.mat(Mat::Panel, c);
    g.lathe(&[v2(0.0, h - 0.04), v2(r - 0.02, h - 0.04), v2(r, h - 0.022), v2(r - 0.01, h), v2(0.0, h)], 44);
    g.lathe(&[v2(0.05, 0.12), v2(0.036, 0.20), v2(0.058, 0.34), v2(0.033, 0.48), v2(0.05, h - 0.12), v2(0.11, h - 0.04)], 18);
    let k = (r / 0.35).clamp(0.9, 1.8);
    for i in 0..4 {
        g.turn(TAU * (i as f32 + 0.5) / 4.0, |g| g.sweep(&[v2(-0.018, -0.020), v2(0.018, -0.020), v2(0.018, 0.020), v2(-0.018, 0.020)], &[v3(0.0, 0.17, 0.02), v3(0.0, 0.15, 0.13 * k), v3(0.0, 0.05, 0.24 * k), v3(0.0, 0.020, 0.30 * k)], Vec3::Y, false, true));
    }
}

/// Linen over a round table: it hangs in folds. The table top is at `h`.
pub fn tablecloth(g: &mut Geo, r: f32, h: f32, drop: f32, folds: f32) {
    g.mat(LINEN, WHITE);
    let n = (folds as usize * 8).max(48);
    g.lathe(&[v2(r + 0.012, h + 0.0045), v2(0.0, h + 0.005)], 48);
    g.sheet(n, 6, |i, j| {
        let (a, t) = (TAU * i as f32 / n as f32, j as f32 / 6.0);
        let f = |a: f32, t: f32| {
            let out = r + 0.012 + 0.075 * t + 0.060 * t * (a * folds).cos();
            v3(a.sin() * out, h + 0.0045 - drop * t, a.cos() * out)
        };
        let nn = (f(a + 0.01, t) - f(a - 0.01, t)).cross(f(a, t - 0.05) - f(a, t + 0.05));
        (f(a, t), nn.normalize_or(Vec3::Y), v2(a * r, drop * t))
    });
}

pub fn plate(g: &mut Geo, r: f32) {
    g.mat(Mat::Marble, [0.95, 0.95, 0.93]);
    g.lathe(&[v2(0.0, 0.0), v2(r * 0.55, 0.0), v2(r, 0.020), v2(r, 0.024), v2(r * 0.70, 0.012), v2(r * 0.62, 0.008), v2(0.0, 0.007)], 34);
    g.mat(Mat::Gilt, props::BRASS);
    g.lathe(&[v2(r * 0.985, 0.0238), v2(r * 0.93, 0.0218)], 34);
}

/// A plate, a bowl on it, and what is in the bowl. Returns the middle of that.
pub fn soup(g: &mut Geo, full: bool) -> Vec3 {
    plate(g, 0.125);
    g.at(Vec3::Y * 0.008, |g| {
        g.mat(Mat::Marble, [0.95, 0.95, 0.93]);
        g.lathe(&[v2(0.0, 0.0), v2(0.045, 0.0), v2(0.048, 0.010), v2(0.080, 0.030), v2(0.094, 0.062), v2(0.097, 0.066), v2(0.090, 0.064), v2(0.076, 0.034), v2(0.045, 0.016), v2(0.0, 0.014)], 34);
        g.mat(Mat::Gilt, props::BRASS);
        g.lathe(&[v2(0.0972, 0.0662), v2(0.0915, 0.0648)], 34);
        if full {
            // Leek and potato, with a turn of pepper.
            g.mat(Mat::Wax, [0.66, 0.70, 0.40]);
            g.lathe(&[v2(0.085, 0.050), v2(0.0, 0.051)], 30);
            let mut r = Rng::new(5);
            for _ in 0..16 {
                let (a, d) = (r.f() * TAU, 0.070 * r.f().sqrt());
                g.mat(Mat::Leather, if r.chance(0.5) { [0.24, 0.42, 0.14] } else { [0.10, 0.08, 0.07] });
                g.place(v3(a.cos() * d, 0.0515, a.sin() * d), Quat::from_rotation_y(r.f() * 3.0), |g| g.boxy(v3(-0.004, 0.0, -0.0015), v3(0.004, 0.001, 0.0015)));
            }
        }
    });
    v3(0.0, 0.065, 0.0)
}

/// A spoon, fork or knife lying with its handle towards +z.
pub fn cutlery(g: &mut Geo, kind: usize) {
    g.mat(Mat::Gilt, SILVER);
    g.bevel(v3(-0.004, 0.0, 0.0), v3(0.004, 0.0035, 0.095), 0.0012);
    g.bevel(v3(-0.0065, 0.0, 0.080), v3(0.0065, 0.0040, 0.118), 0.0015);
    match kind {
        0 => g.with(Affine3A::from_translation(v3(0.0, 0.0035, -0.026)) * Affine3A::from_scale(v3(0.019, 0.0042, 0.029)), |g| figures::ball(g, 12)),
        1 => {
            g.bevel(v3(-0.011, 0.0, -0.022), v3(0.011, 0.003, 0.002), 0.001);
            for k in 0..4 {
                g.boxy(v3(-0.011 + 0.0062 * k as f32, 0.0005, -0.062), v3(-0.0076 + 0.0062 * k as f32, 0.0025, -0.020));
            }
        }
        _ => g.bevel(v3(-0.004, 0.0, -0.105), v3(0.009, 0.0018, 0.002), 0.0006),
    }
}

pub fn glass(g: &mut Geo, tall: bool) {
    // Frosted, so that a lamp behind it shows through.
    g.mat(Mat::Wax, [0.88, 0.94, 0.93]);
    let first = g.mesh.verts.len();
    if tall {
        g.lathe(&[v2(0.0, 0.0), v2(0.033, 0.0), v2(0.033, 0.002), v2(0.005, 0.008), v2(0.004, 0.075), v2(0.012, 0.085), v2(0.034, 0.110), v2(0.038, 0.145), v2(0.034, 0.175), v2(0.0325, 0.175), v2(0.036, 0.145), v2(0.032, 0.112), v2(0.0, 0.092)], 18);
    } else {
        g.lathe(&[v2(0.0, 0.0), v2(0.029, 0.0), v2(0.034, 0.095), v2(0.0325, 0.095), v2(0.028, 0.006), v2(0.0, 0.006)], 18);
    }
    for v in &mut g.mesh.verts[first..] {
        v.mat |= CLEAR;
    }
}

/// A napkin folded to stand up like a mitre.
pub fn napkin(g: &mut Geo) {
    g.mat(LINEN, WHITE);
    for s in [0.0f32, PI] {
        g.turn(s, |g| {
            let p = |x: f32, y: f32| v3(x, y, 0.020 + 0.028 * (1.0 - (x / 0.055).powi(2)).max(0.0) * (1.0 - y / 0.17));
            for (a, b, c) in [(p(-0.055, 0.0), p(0.0, 0.0), p(0.0, 0.16)), (p(0.0, 0.0), p(0.055, 0.0), p(0.0, 0.16)), (p(-0.055, 0.0), p(0.0, 0.16), p(-0.040, 0.085)), (p(0.055, 0.0), p(0.040, 0.085), p(0.0, 0.16))] {
                g.tri(a, b, c);
                g.tri(a, c, b);
            }
        });
    }
    g.boxy(v3(-0.050, 0.0, -0.020), v3(0.050, 0.030, 0.020));
}

/// A tray, with a cover over whatever it is.
pub fn covered(g: &mut Geo) {
    tray(g);
    g.lathe(&[v2(0.165, 0.012), v2(0.160, 0.05), v2(0.125, 0.115), v2(0.06, 0.15), v2(0.012, 0.158), v2(0.010, 0.18), v2(0.022, 0.19), v2(0.0, 0.205)], 26);
}
pub fn tray(g: &mut Geo) {
    g.mat(Mat::Gilt, SILVER);
    g.lathe(&[v2(0.0, 0.0), v2(0.24, 0.0), v2(0.27, 0.025), v2(0.265, 0.03), v2(0.235, 0.012), v2(0.0, 0.012)], 30);
}

pub fn card(g: &mut Geo, w: f32, h: f32) {
    g.mat(Mat::Paper, [0.95, 0.93, 0.86]);
    g.bevel(v3(-w * 0.5, 0.0, -h * 0.5), v3(w * 0.5, 0.004, h * 0.5), 0.0015);
}

/// A pair of leather slippers with their heels at z = 0, toes to +z.
pub fn slippers(g: &mut Geo) {
    for e in [-1.0f32, 1.0] {
        g.place(v3(e * 0.062, 0.0, 0.13), Quat::from_rotation_y(PI), |g| {
            g.mat(Mat::Leather, [0.24, 0.16, 0.12]);
            g.with(Affine3A::from_scale(v3(0.048, 0.010, 0.130)), |g| g.at(v3(0.0, 1.0, 0.0), |g| figures::ball(g, 14)));
            g.mat(Mat::Cloth, [0.50, 0.13, 0.12]);
            g.with(Affine3A::from_scale(v3(0.046, 0.052, 0.072)), |g| g.at(v3(0.0, 0.6, -0.70), |g| figures::ball(g, 14)));
        });
    }
}

/// Flowers in a jug. `stage` 0 is shut, 1 is out, 2 is over.
pub fn flowers(g: &mut Geo, stage: usize, seed: u64) {
    g.mat(Mat::Marble, [0.80, 0.86, 0.90]);
    g.lathe(&[v2(0.0, 0.0), v2(0.055, 0.0), v2(0.060, 0.012), v2(0.098, 0.09), v2(0.092, 0.16), v2(0.052, 0.225), v2(0.060, 0.26), v2(0.054, 0.26), v2(0.046, 0.225), v2(0.0, 0.215)], 26);
    let mut r = Rng::new(seed);
    let droop = [0.0f32, 0.35, 1.1][stage];
    for k in 0..11 {
        let a = TAU * k as f32 / 11.0 + r.s() * 0.3;
        let (out, up) = (r.range(0.07, 0.20) * (1.0 + 0.4 * droop), r.range(0.20, 0.34) - 0.10 * droop);
        let head = v3(a.cos() * out, 0.24 + up, a.sin() * out);
        let mid = v3(a.cos() * out * 0.45, 0.24 + up * 0.75 + 0.05 * droop, a.sin() * out * 0.45);
        g.mat(Mat::Leather, [0.22, 0.36, 0.15]);
        g.sweep(&ngon(5, 0.0035, 0.0), &[v3(a.cos() * 0.03, 0.20, a.sin() * 0.03), mid, head], Vec3::Y, false, false);
        for q in 0..2 {
            let t = 0.35 + 0.3 * q as f32;
            g.place(v3(a.cos() * 0.03, 0.20, a.sin() * 0.03).lerp(mid, t * 1.3), Quat::from_rotation_y(-a + 0.8 * r.s()) * Quat::from_rotation_z(0.7 - droop * 0.4), |g| g.with(Affine3A::from_scale(v3(0.085, 0.004, 0.018)), |g| g.at(v3(1.0, 0.0, 0.0), |g| figures::ball(g, 7))));
        }
        let c = [[0.78, 0.16, 0.14], [0.90, 0.62, 0.55], [0.86, 0.42, 0.20]][k % 3];
        g.mat(Mat::Cloth, shade(c, [0.85, 1.0, 0.62][stage]));
        let dir = (head - mid).normalize_or(Vec3::Y);
        g.place(head, Quat::from_rotation_arc(Vec3::Y, (dir - Vec3::Y * 0.8 * droop).normalize_or(Vec3::X)), |g| match stage {
            0 => g.with(Affine3A::from_scale(v3(0.019, 0.034, 0.019)), |g| g.at(Vec3::Y * 0.8, |g| figures::ball(g, 9))),
            _ => {
                let n = if stage == 1 { 6 } else { 3 };
                for i in 0..n {
                    g.place(Vec3::ZERO, Quat::from_rotation_y(TAU * i as f32 / n as f32) * Quat::from_rotation_z(if stage == 1 { 0.75 } else { 0.1 }), |g| g.with(Affine3A::from_scale(v3(0.034, 0.0065, 0.020)), |g| g.at(v3(0.9, 0.0, 0.0), |g| figures::ball(g, 8))));
                }
                g.mat(Mat::Wax, [0.85, 0.70, 0.25]);
                g.with(Affine3A::from_scale(Vec3::splat(0.012)), |g| figures::ball(g, 8));
            }
        });
    }
    if stage == 2 {
        for _ in 0..15 {
            let (a, d) = (r.f() * TAU, r.range(0.09, 0.27));
            g.mat(Mat::Cloth, shade([0.78, 0.20, 0.16], r.range(0.6, 1.0)));
            g.place(v3(a.cos() * d, 0.002, a.sin() * d), Quat::from_rotation_y(r.f() * 6.0), |g| g.with(Affine3A::from_scale(v3(0.020, 0.0025, 0.013)), |g| figures::ball(g, 7)));
        }
    }
}

/// A picture frame round nothing: `w` and `h` are what it leaves clear.
pub fn frame(g: &mut Geo, w: f32, h: f32) {
    g.mat(Mat::Gilt, shade(props::BRASS, 0.8));
    let (x, y) = (w * 0.5, h * 0.5);
    let path = [v3(-x, -y, 0.0), v3(x, -y, 0.0), v3(x, y, 0.0), v3(-x, y, 0.0)];
    g.sweep(&[v2(0.0, 0.0), v2(0.062, 0.0), v2(0.062, 0.022), v2(0.048, 0.040), v2(0.030, 0.034), v2(0.012, 0.046), v2(0.0, 0.030)], &path, Vec3::Z, true, false);
}

/// Plain wainscot, painted, with paper over it, on a wall that faces +z.
pub fn painted(g: &mut Geo, x0: f32, x1: f32, h: f32, paint: Tint, paper: Tint, gaps: &[Hole]) {
    let mut runs = vec![];
    let mut at = x0;
    for o in gaps {
        runs.push((at, o.x - o.w * 0.5, 0.0f32, h));
        at = o.x + o.w * 0.5;
        runs.push((o.x - o.w * 0.5, at, o.top(), h));
        if o.sill > 0.0 {
            runs.push((o.x - o.w * 0.5, at, 0.0, o.sill));
        }
    }
    runs.push((at, x1, 0.0, h));
    for (a, b, lo, hi) in runs.into_iter().filter(|r| r.1 - r.0 > 0.01) {
        if hi > 1.0 {
            g.mat(Mat::Brocade, paper);
            let y = lo.max(1.0);
            let n = ((b - a) / 2.0).ceil().max(1.0) as usize;
            for k in 0..n {
                let (s, e) = (a + (b - a) * k as f32 / n as f32, a + (b - a) * (k + 1) as f32 / n as f32);
                g.quad(v3(s, y, 0.004), v3(e, y, 0.004), v3(e, hi, 0.004), v3(s, hi, 0.004));
            }
        }
        if lo > 0.0 {
            continue;
        }
        g.mat(SMOOTH, paint);
        let top = hi.min(1.0);
        g.boxy(v3(a, 0.0, -0.01), v3(b, top, 0.014));
        g.bevel(v3(a, 0.0, 0.0), v3(b, 0.17, 0.034), 0.008);
        if hi > 1.0 {
            g.bevel(v3(a, 0.97, 0.0), v3(b, 1.04, 0.040), 0.010);
        }
        let n = ((b - a) / 0.60).round().max(1.0) as usize;
        for k in 0..n {
            let (p, q) = (a + (b - a) * k as f32 / n as f32, a + (b - a) * (k + 1) as f32 / n as f32);
            if q - p > 0.22 && top > 0.6 {
                g.bevel(v3(p + 0.07, 0.25, 0.0), v3(q - 0.07, top - 0.10, 0.026), 0.012);
            }
        }
    }
    g.mat(SMOOTH, [0.90, 0.87, 0.80]);
    g.bevel(v3(x0, h - 0.22, 0.0), v3(x1, h - 0.10, 0.09), 0.03);
    g.bevel(v3(x0, h - 0.12, 0.0), v3(x1, h + 0.01, 0.17), 0.03);
}

/// Four walls, a floor and a ceiling round the box from `lo` to `hi`, `t`
/// thick. Holes go in the walls at -z, +x, +z and -x, each seen from inside,
/// its x from the middle of the wall.
pub fn shell(g: &mut Geo, lo: Vec3, hi: Vec3, t: f32, holes: [&[Hole]; 4]) {
    let (c, e) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
    for (k, holes) in holes.into_iter().enumerate() {
        let (yaw, half, off) = [(0.0, e.x, e.z), (-FRAC_PI_2, e.z, e.x), (PI, e.x, e.z), (FRAC_PI_2, e.z, e.x)][k];
        let q = Quat::from_rotation_y(yaw);
        g.place(v3(c.x, lo.y, c.z) - q * Vec3::Z * (off + t * 0.5), q, |g| g.wall(-half - t, half + t, -t, 2.0 * e.y + t, t, holes));
    }
    g.boxy(v3(lo.x - t, lo.y - t, lo.z - t), v3(hi.x + t, lo.y, hi.z + t));
    g.boxy(v3(lo.x - t, hi.y, lo.z - t), v3(hi.x + t, hi.y + t, hi.z + t));
}

/// Boards along z on a floor at height `y`.
pub fn boards(g: &mut Geo, lo: Vec2, hi: Vec2, y: f32, tint: Tint) {
    let n = ((hi.x - lo.x) / 0.16).round().max(1.0) as usize;
    let mut r = Rng::new(17);
    for k in 0..n {
        let (a, b) = (lo.x + (hi.x - lo.x) * k as f32 / n as f32, lo.x + (hi.x - lo.x) * (k + 1) as f32 / n as f32);
        g.mat(Mat::Panel, shade(tint, r.range(0.85, 1.12)));
        g.quad(v3(a, y, hi.y), v3(b, y, hi.y), v3(b, y, lo.y), v3(a, y, lo.y));
    }
}

/// A clock on a wall, stopped where they all are.
pub fn stopped_clock(g: &mut Geo, r: f32) {
    stacks::clock(g, r, 7.2, 12.0);
}

/// Boots, standing, toes to +z.
pub fn boots(g: &mut Geo, boot: &Mesh, dye: Tint) {
    for e in [-1.0f32, 1.0] {
        g.mat(Mat::Leather, dye);
        g.place(v3(e * 0.075, 0.0, 0.0), Quat::from_rotation_y(0.06 * e), |g| {
            let first = g.mesh.verts.len();
            g.add_dyed(boot);
            // It may be on something that comes and goes.
            for v in &mut g.mesh.verts[first..] {
                v.mat = Mat::Leather as u32;
            }
        });
    }
}

pub fn newspaper(g: &mut Geo) {
    g.mat(Mat::Paper, [0.86, 0.83, 0.75]);
    g.bevel(v3(-0.15, 0.0, -0.20), v3(0.15, 0.018, 0.20), 0.006);
    g.mat(Mat::Ash, [0.35, 0.33, 0.30]);
    // Columns, too small to read.
    for c in 0..3 {
        for k in 0..13 {
            let (x, z) = (-0.135 + 0.093 * c as f32, -0.055 + 0.018 * k as f32);
            let l = 0.080 * if k % 5 == 4 { 0.55 } else { 1.0 };
            g.quad(v3(x, 0.0183, z + 0.0035), v3(x + l, 0.0183, z + 0.0035), v3(x + l, 0.0183, z), v3(x, 0.0183, z));
        }
    }
    g.boxy(v3(-0.135, 0.018, -0.082), v3(0.135, 0.0186, -0.079));
}

/// The corridor's carpet as a runner between two points on the ground,
/// `half` wide each side.
pub fn runner(g: &mut Geo, a: Vec3, b: Vec3, half: f32) {
    let d = b - a;
    let l = d.length();
    let up = if d.normalize().y.abs() > 0.9 { Vec3::Z } else { Vec3::Y };
    let q = Quat::from_mat3(&glam::Mat3::from_cols(up.cross(d / l), up, d / l));
    g.place(a, q, |g| ascent::carpet(g, v2(-half, 0.0), v2(half, l), 0.012, None));
}

/// A plumb plate of dark slate, `r` across the middle, facing +z from a wall
/// at z = 0. Only the slate is solid: whoever aims at the brass means the stone.
pub fn slate(g: &mut Geo, r: f32) {
    g.mat(Mat::Slate, [0.30, 0.33, 0.38]);
    g.place(Vec3::ZERO, Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(r, 0.0), v2(r, 0.030), v2(r - 0.012, 0.042), v2(0.0, 0.042)], 56));
}

/// The brass let into it: a rose of the winds, with a plumb line for north.
pub fn rose(g: &mut Geo, r: f32) {
    let z = 0.0435;
    g.mat(Mat::Gilt, props::BRASS);
    g.place(Vec3::Z * 0.0415, Quat::from_rotation_x(FRAC_PI_2), |g| {
        g.lathe(&[v2(r * 0.93, 0.0), v2(r * 0.93, 0.004), v2(r * 0.885, 0.004), v2(r * 0.885, 0.0)], 56);
        g.lathe(&[v2(r * 0.52, 0.0), v2(r * 0.52, 0.003), v2(r * 0.50, 0.003), v2(r * 0.50, 0.0)], 44);
    });
    for k in 0..16 {
        let a = TAU * k as f32 / 16.0;
        let (long, wide) = if k % 4 == 0 { (0.86, 0.105) } else if k % 2 == 0 { (0.62, 0.080) } else { (0.40, 0.045) };
        let d = |a: f32, l: f32| v3(a.sin() * l * r, a.cos() * l * r, z + 0.0012 * (k % 4 == 0) as i32 as f32 + 0.0006 * (k % 2 == 0) as i32 as f32);
        // The small points are narrower, so that no two of a height overlap.
        let half = if k % 2 == 0 { FRAC_PI_2 * 0.5 } else { FRAC_PI_2 * 0.25 };
        let (tip, s, t) = (d(a, long), d(a - half, wide * 1.4), d(a + half, wide * 1.4));
        let c = d(a, 0.0);
        g.mat(Mat::Gilt, props::BRASS);
        g.tri(c, tip, s);
        g.mat(Mat::Gilt, shade(props::BRASS, 0.45));
        g.tri(c, t, tip);
    }
}

/// Set a plumb plate into a place. `at` is on the face it is set in, looking out.
pub fn plate_at(w: &mut World, b: &mut AreaBuilder, area: usize, name: &str, at: Iso, r: f32) {
    b.solid(name, Support::Fixed, |g| g.place(at.p, at.q, |g| slate(g, r))).plumb = true;
    b.ghost(&format!("{name}, brass"), Support::Fixed, |g| g.place(at.p, at.q, |g| rose(g, r)));
    w.roses.push(Rose { area, part: None, pose: Iso::new(at.point(Vec3::Z * 0.042), at.q), r });
}
