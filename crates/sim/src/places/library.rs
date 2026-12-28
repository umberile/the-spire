//! Milestone 3, first half: the library. One great room under a painted night,
//! with cases to the galleries, seven lamps before a door, and a light that
//! has to be sent the length of it.

use super::gothic::{self, facing, shade, Tint, Weave};
use super::stacks::{self, OAK};
use super::vestibule::{self, part};
use super::{figures, nods, props};
use crate::geo::*;
use crate::level::*;
use crate::rng::Rng;
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const N: usize = 6;
const BAY: f32 = 7.5;
pub const LONG: f32 = N as f32 * BAY;
/// Inside of the walls, edge of the galleries, and their floor.
const HX: f32 = 10.0;
const GX: f32 = 7.0;
pub const GY: f32 = 5.4;
/// Where the vault begins, and how much higher it goes.
const SPRING: f32 = 15.0;
const RISE: f32 = 7.0;
/// Thickness of the side walls and of the end wall.
const WALL: f32 = 1.0;
const END: f32 = 1.6;

pub const LAMP_DOOR: Hole = Hole { x: 0.0, w: 2.2, sill: 0.0, spring: 2.5, rise: 1.15 };
pub const UPPER_DOOR: Hole = Hole { x: 0.0, w: 1.7, sill: 0.0, spring: 2.1, rise: 0.6 };
pub const GREAT_DOOR: Hole = Hole { x: 0.0, w: 3.4, sill: 0.0, spring: 3.0, rise: 1.3 };
/// The bays the two doors of the laboratory are in.
const LAMPS_AT: f32 = -BAY * 1.5;
const UPPER_AT: f32 = -BAY * 2.5;
/// Where the bridge crosses.
pub const BRIDGE: f32 = -BAY * 2.0;
/// Radius of the round floor in the middle of it.
const ROUND: f32 = 2.4;
/// The stair in the corner.
const STAIR: Vec3 = Vec3::new(8.45, 0.0, -42.35);
/// How far down the right-hand gallery goes.
const SHORT: f32 = -40.85;

const STONE: Tint = [0.86, 0.85, 0.82];
const PLAN: Tint = [0.46, 0.33, 0.235];

/// Height of the beam, and the three glasses it goes by.
const BEAM: f32 = GY + 1.35;
const LAMP: Vec3 = Vec3::new(-7.55, BEAM, -4.0);
pub const GLASSES: [Vec3; 3] = [Vec3::new(-7.55, BEAM, -35.6), Vec3::new(7.55, BEAM, -35.6), Vec3::new(0.0, BEAM, -21.0)];
const EYE: Vec3 = Vec3::new(0.0, BEAM, -LONG);

fn mid(k: usize) -> f32 {
    -BAY * (k as f32 + 0.5)
}

/// The arc of the vault: across, up, and the way in.
fn arc(t: f32) -> (Vec2, Vec2) {
    let a = PI * (1.0 - t);
    (v2(a.cos() * HX, SPRING + a.sin() * RISE), -v2(a.cos() / HX, a.sin() / RISE).normalize())
}

fn window(k: usize, s: f32) -> Hole {
    Hole { x: s * mid(k), w: 3.3, sill: 9.0, spring: 12.3, rise: 1.3 }
}

/// A side wall: `f` works in its own terms, x along it and +z into the room.
/// Along it, x is z on the right-hand side and -z on the left.
fn on_wall(g: &mut Geo, s: f32, x: f32, f: impl FnOnce(&mut Geo)) {
    let at = facing(v3(s * x, 0.0, 0.0), v3(-s, 0.0, 0.0));
    g.place(at.p, at.q, f);
}

fn shell(b: &mut AreaBuilder) {
    b.solid("library floor", Support::Shell, |g| {
        g.split = 6.0;
        g.mat(Mat::Slate, [0.30, 0.29, 0.29]);
        g.boxy(v3(-HX - WALL, -0.6, -LONG - END), v3(HX + WALL, -0.006, 1.0));
        g.split = 1e9;
        // Oak squares, laid turn and turn about, in a dark border.
        let mut r = Rng::new(31);
        let q = 1.0;
        let nz = LONG.round() as i32;
        for i in -10..10 {
            for j in 0..nz {
                let k = r.range(0.86, 1.10);
                let (x, z) = (i as f32 * q, -LONG + j as f32 * LONG / nz as f32);
                let c = v3(x + 0.5 * q, 0.0, z + 0.5 * LONG / nz as f32);
                let edge = i == -7 || i == 6;
                g.mat(Mat::Panel, shade(PLAN, if edge { 0.52 } else { k }));
                g.place(c, Quat::from_rotation_y(if (i + j) % 2 == 0 { 0.0 } else { FRAC_PI_2 }), |g| {
                    let h = 0.5 * q - 0.0015;
                    g.quad(v3(-h, 0.0, h), v3(h, 0.0, h), v3(h, 0.0, -h), v3(-h, 0.0, -h));
                });
            }
        }
        g.mat(Mat::Marble, [0.26, 0.25, 0.27]);
        let slab = |g: &mut Geo, x0: f32, x1: f32, z0: f32, z1: f32| g.boxy(v3(x0, -0.2, z0), v3(x1, 0.0, z1));
        slab(g, -2.6, 2.6, 0.0, 1.0);
        slab(g, -1.8, 1.8, -LONG - END, -LONG);
        slab(g, -HX - WALL, -HX, LAMPS_AT - 1.2, LAMPS_AT + 1.2);
    });
    b.solid("library walls", Support::Shell, |g| {
        g.split = 5.0;
        for s in [-1.0f32, 1.0] {
            on_wall(g, s, HX + WALL * 0.5, |g| {
                let (x0, x1) = if s > 0.0 { (-LONG - END, 1.0) } else { (-1.0, LONG + END) };
                g.mat(Mat::Ashlar, STONE);
                let doors = if s < 0.0 {
                    vec![Hole { x: -LAMPS_AT, ..LAMP_DOOR }, Hole { x: -UPPER_AT, sill: GY, spring: GY + UPPER_DOOR.spring, ..UPPER_DOOR }]
                } else {
                    vec![]
                };
                g.wall(x0, x1, 0.0, 8.7, WALL, &doors);
                let tall: Vec<Hole> = (0..N).map(|k| window(k, s)).collect();
                g.wall(x0, x1, 8.7, SPRING + 0.3, WALL, &tall);
            });
        }
        let gable = |x: f32| SPRING + 0.35 + RISE * (1.0 - (x / HX).powi(2)).max(0.0).sqrt();
        g.mat(Mat::Ashlar, STONE);
        g.at(v3(0.0, 0.0, 0.5), |g| g.wall_top(-HX, HX, 0.0, 1.0, &[vestibule::GATE], &gable, 32));
        g.at(v3(0.0, 0.0, -LONG - END * 0.5), |g| g.wall_top(-HX, HX, 0.0, END, &[GREAT_DOOR], &gable, 32));
        // Lids over the ways out, against the sun.
        g.mat(Mat::Slate, [0.3; 3]);
        g.boxy(v3(-3.2, -0.6, 1.0), v3(3.2, 9.4, 1.3));
        g.boxy(v3(-2.4, -0.6, -LONG - END - 0.3), v3(2.4, 6.0, -LONG - END - 0.02));
        g.boxy(v3(-HX - WALL - 0.3, -0.6, UPPER_AT - 2.0), v3(-HX - WALL - 0.02, 9.0, LAMPS_AT + 2.0));
        g.boxy(v3(-HX - WALL, SPRING + RISE + 0.25, -LONG - END), v3(HX + WALL, SPRING + RISE + 0.6, 1.0));
        for s in [-1.0f32, 1.0] {
            g.boxy(v3((s * (HX - 0.02)).min(s * (HX + WALL)), SPRING + 0.05, -LONG - END), v3((s * (HX - 0.02)).max(s * (HX + WALL)), SPRING + RISE + 0.3, 1.0));
        }
    });
    b.solid("library vault", Support::Shell, |g| {
        let n = 28;
        g.mat(Mat::Firmament, [1.7, 1.9, 2.3]);
        for k in 0..N {
            g.sheet(n, 1, |i, j| {
                let (p, d) = arc(i as f32 / n as f32);
                let z = -BAY * (k + j) as f32;
                (v3(p.x, p.y, z), d.extend(0.0), v2(i as f32 / n as f32 * 27.0, -z))
            });
        }
        // Gilded ribs over every bay, and rails running the length of it.
        let gilt = shade(props::BRASS, 0.72);
        for k in 0..=N {
            let z = -BAY * k as f32;
            let path: Vec<Vec3> = (0..=n).map(|i| arc(i as f32 / n as f32).0.extend(z)).collect();
            g.mat(Mat::Carved, STONE);
            g.sweep(&gothic::rib_section(0.62, 0.46), &path, Vec3::Z, false, true);
            for (i, p) in path.iter().enumerate().skip(2).step_by(4).take(7) {
                let d = arc(i as f32 / n as f32).1;
                g.mat(Mat::Gilt, gilt);
                g.place(*p + (d * 0.42).extend(0.0), Quat::from_rotation_arc(Vec3::NEG_Y, d.extend(0.0)), |g| gothic::boss(g, 0.20, gilt));
            }
        }
        for i in [4usize, 9, 14, 19, 24] {
            let (p, d) = arc(i as f32 / n as f32);
            let c = p - d * 0.02;
            g.mat(Mat::Gilt, gilt);
            let w = v2(d.y, -d.x);
            let sec = [(-0.10f32, 0.0f32), (0.10, 0.0), (0.07, 0.09), (-0.07, 0.09)];
            let at = |q: (f32, f32), z: f32| (c + w * q.0 + d * q.1).extend(z);
            for e in 0..4 {
                let (a, b) = (sec[e], sec[(e + 1) % 4]);
                let (p0, p1, p2, p3) = (at(a, -LONG), at(a, 0.0), at(b, 0.0), at(b, -LONG));
                let out = ((p1 - p0).cross(p3 - p0)).truncate();
                let want = w * ((a.0 + b.0) * 0.5) + d * ((a.1 + b.1) * 0.5 - 0.045);
                if out.dot(want) > 0.0 { g.quad(p0, p1, p2, p3) } else { g.quad(p1, p0, p3, p2) }
            }
        }
    });
    let trim = shade(STONE, 1.05);
    b.solid("library stonework", Support::Fixed, |g| {
        for s in [-1.0f32, 1.0] {
            for k in 0..=N {
                let z = (-BAY * k as f32).clamp(-LONG + 0.42, -0.42);
                let at = facing(v3(s * HX, 0.0, z), v3(-s, 0.0, 0.0));
                let foot = if s > 0.0 && z < SHORT { 0.0 } else { GY };
                g.place(at.p, at.q, |g| gothic::respond(g, foot, SPRING, 0.13, trim));
            }
            on_wall(g, s, HX, |g| {
                for k in 0..N {
                    let o = window(k, s);
                    g.mat(Mat::Carved, trim);
                    gothic::archivolt(g, o, 0.0, 0.36, 0.16, 26);
                    g.at(v3(o.x, 0.0, -0.5), |g| gothic::tracery(g, Hole { x: 0.0, ..o }, 2, 0.12, 0.24, trim));
                    g.mat(Mat::Carved, trim);
                    g.bevel(v3(o.x - 1.9, o.sill - 0.18, -0.10), v3(o.x + 1.9, o.sill + 0.004, 0.18), 0.03);
                }
                let (x0, x1) = if s > 0.0 { (-LONG, 0.0) } else { (0.0, LONG) };
                g.mat(Mat::Carved, trim);
                let sec: Vec<Vec2> = [v2(0.0, -0.16), v2(-0.10, -0.10), v2(-0.22, 0.0), v2(-0.26, 0.10), v2(-0.26, 0.16), v2(0.0, 0.20)].into_iter().rev().collect();
                g.sweep(&sec, &[v3(x1, SPRING, 0.0), v3(x0, SPRING, 0.0)], Vec3::Y, false, true);
            });
        }
        // Round the doors.
        g.at(v3(0.0, 0.0, -LONG), |g| {
            g.mat(Mat::Carved, trim);
            gothic::archivolt(g, GREAT_DOOR, 0.0, 0.50, 0.26, 26);
        });
        g.turn(PI, |g| {
            g.mat(Mat::Carved, trim);
            gothic::archivolt(g, vestibule::GATE, 0.0, 0.55, 0.24, 26);
        });
        on_wall(g, -1.0, HX, |g| {
            g.mat(Mat::Carved, trim);
            gothic::archivolt(g, Hole { x: -LAMPS_AT, ..LAMP_DOOR }, 0.0, 0.30, 0.16, 20);
            gothic::archivolt(g, Hole { x: -UPPER_AT, sill: GY, spring: GY + UPPER_DOOR.spring, ..UPPER_DOOR }, 0.0, 0.24, 0.13, 20);
        });
    });
    let panes = [1.0f32, -1.0].map(|s| {
        let p = Pane { pose: facing(v3(s * (HX + 0.52), 11.8, -LONG * 0.5), v3(-s, 0.0, 0.0)), half: v2(LONG * 0.5, 4.0) };
        let set: Vec<(Vec2, Hole)> = (0..N).map(|k| window(k, s)).map(|o| (v2(o.x + s * LONG * 0.5, -11.8), o)).collect();
        (p, set)
    });
    b.solid("library glass", Support::Fixed, |g| {
        for (p, set) in &panes {
            gothic::glaze(g, p, set);
        }
    });
    b.a.panes = vec![panes.into_iter().next().unwrap().0];
}

fn galleries(b: &mut AreaBuilder) {
    b.solid("galleries", Support::Shell, |g| {
        for s in [-1.0f32, 1.0] {
            let far = if s > 0.0 { SHORT } else { -LONG };
            let (a, c) = (s * GX, s * HX);
            let (x0, x1) = (a.min(c), a.max(c));
            g.split = 5.0;
            g.mat(Mat::Wood, [0.50, 0.37, 0.27]);
            g.boxy(v3(x0, GY - 0.10, far), v3(x1, GY, 0.0));
            g.mat(Mat::Panel, shade(OAK, 0.75));
            g.boxy(v3(x0, GY - 0.30, far), v3(x1, GY - 0.10, 0.0));
            g.split = 1e9;
            let mut z = -1.25;
            while z > far {
                g.mat(Mat::Panel, shade(OAK, 0.9));
                g.boxy(v3(x0 + 0.1, GY - 0.44, z - 0.07), v3(x1, GY - 0.30, z + 0.07));
                z -= 1.25;
            }
            // Arches between the posts, and the edge.
            on_wall(g, s, GX + 0.02, |g| {
                g.mat(Mat::Panel, shade(OAK, 1.0));
                let holes: Vec<Hole> = (0..N).filter(|k| s < 0.0 || *k < 5).map(|k| Hole { x: s * mid(k), w: 6.86, sill: 3.72, spring: 3.72, rise: 0.31 }).collect();
                let (l, r) = if s > 0.0 { (if N > 5 { -BAY * 5.0 - 0.32 } else { -LONG }, 0.0) } else { (0.0, LONG) };
                g.wall(l, r, 3.72, GY - 0.30, 0.22, &holes);
                let (l, r) = if s > 0.0 { (far, 0.0) } else { (0.0, LONG) };
                g.mat(Mat::Panel, shade(OAK, 1.2));
                let sec = [v2(-0.02, -0.40), v2(0.13, -0.38), v2(0.15, -0.31), v2(0.10, -0.28), v2(0.10, -0.08), v2(0.16, -0.05), v2(0.18, -0.001), v2(-0.02, -0.001)];
                g.at(v3(0.0, GY, 0.0), |g| g.sweep(&sec, &[v3(l, 0.0, 0.0), v3(r, 0.0, 0.0)], Vec3::Y, false, true));
                g.mat(Mat::Frieze, [0.80, 0.60, 0.32]);
                g.frieze(v3(l, GY - 0.265, 0.102), v3(r, GY - 0.265, 0.102), Vec3::Y, 0.17, 2);
            });
        }
        g.mat(Mat::Panel, shade(OAK, 1.2));
        g.boxy(v3(GX, GY - 0.42, SHORT - 0.10), v3(HX, GY, SHORT));
    });
    b.solid("gallery posts", Support::Shell, |g| {
        for s in [-1.0f32, 1.0] {
            for k in 0..=N {
                if s > 0.0 && k == N {
                    continue;
                }
                let z = (-BAY * k as f32).clamp(-LONG + 0.28, -0.28);
                g.at(v3(s * (GX + 0.02), 0.0, z), |g| stacks::post(g, 0.135, 3.74));
            }
        }
        // One more to carry the corner by the stair.
        g.at(v3(GX + 0.30, 0.0, SHORT + 0.30), |g| stacks::post(g, 0.12, GY - 0.42));
    });

    // ---- The bridge ----
    b.solid("library bridge", Support::Shell, |g| {
        g.at(v3(0.0, 0.0, BRIDGE), |g| {
            let w = 0.95;
            g.mat(Mat::Wood, [0.50, 0.37, 0.27]);
            g.boxy(v3(-GX, GY - 0.09, -w), v3(-ROUND + 0.35, GY, w));
            g.boxy(v3(ROUND - 0.35, GY - 0.09, -w), v3(GX, GY, w));
            g.prism(&ngon(32, ROUND, PI / 32.0), GY - 0.09, GY - 0.0005);
            g.mat(Mat::Iron, [0.24, 0.225, 0.215]);
            g.prism(&ngon(32, ROUND + 0.07, PI / 32.0), GY - 0.30, GY - 0.09);
            g.at(v3(0.0, GY - 0.30, 0.0), |g| g.lathe(&[v2(0.0, -0.62), v2(0.10, -0.60), v2(0.16, -0.50), v2(0.08, -0.42), v2(0.30, -0.36), v2(1.10, -0.20), v2(ROUND - 0.30, -0.10), v2(ROUND - 0.10, 0.0)], 32));
            for z in [-w + 0.06, w - 0.06] {
                for s in [-1.0f32, 1.0] {
                    g.boxy(v3((s * GX).min(s * (ROUND - 0.4)), GY - 0.30, z - 0.06), v3((s * GX).max(s * (ROUND - 0.4)), GY - 0.09, z + 0.06));
                    // Half an iron arch, with rings in the corner of it.
                    let at = |t: f32| v3(s * (GX - 0.10) + (s * (ROUND - 0.6) - s * (GX - 0.10)) * t, GY - 1.95 + 1.62 * (1.0 - (1.0 - t) * (1.0 - t)), z);
                    let p: Vec<Vec3> = (0..=12).map(|i| at(i as f32 / 12.0)).collect();
                    g.sweep(&[v2(-0.045, -0.055), v2(0.045, -0.055), v2(0.045, 0.055), v2(-0.045, 0.055)], &p, Vec3::Z, false, true);
                    for (t, r) in [(0.10f32, 0.42f32), (0.29, 0.26), (0.44, 0.15)] {
                        let c = v3(at(t).x - s * r * 0.15, GY - 0.33 - r, z);
                        let ring: Vec<Vec3> = (0..20).map(|i| { let a = TAU * i as f32 / 20.0; c + v3(a.cos() * r, a.sin() * r, 0.0) }).collect();
                        g.sweep(&ngon(6, 0.024, 0.0), &ring, Vec3::Z, true, false);
                    }
                    g.bar(v3(s * (GX - 0.05), GY - 2.05, z), v3(s * (GX - 0.05), GY - 0.12, z), 0.05, 0.05, 8);
                }
            }
        });
    });
    b.solid("gallery rails", Support::Rests, |g| {
        let (x, w) = (GX + 0.10, 0.95);
        let line = |s: f32, z0: f32, z1: f32| -> Vec<Vec3> {
            let n = ((z0 - z1).abs() / 3.6).round().max(1.0) as usize;
            (0..=n).map(|i| v3(s * x, GY, z0 + (z1 - z0) * i as f32 / n as f32)).collect()
        };
        for s in [-1.0f32, 1.0] {
            stacks::railing(g, &line(s, -0.10, BRIDGE + w), false);
        }
        stacks::railing(g, &line(-1.0, BRIDGE - w, -LONG + 0.10), false);
        let mut right = line(1.0, BRIDGE - w, SHORT + 0.10);
        right.push(v3(STAIR.x - 0.62, GY, SHORT + 0.10));
        stacks::railing(g, &right, false);
        stacks::railing(g, &[v3(STAIR.x + 0.62, GY, SHORT + 0.10), v3(HX - 0.10, GY, SHORT + 0.10)], false);
        // Along the bridge and round the middle of it.
        let q = (w - 0.03f32) / (ROUND - 0.10);
        let a0 = q.asin();
        for s in [-1.0f32, 1.0] {
            let mut p = vec![v3(-x, GY, BRIDGE + s * (w - 0.03))];
            for i in 0..=8 {
                let a = PI - a0 - (PI - 2.0 * a0) * i as f32 / 8.0;
                p.push(v3(a.cos() * (ROUND - 0.10), GY, BRIDGE + s * a.sin() * (ROUND - 0.10)));
            }
            p.push(v3(x, GY, BRIDGE + s * (w - 0.03)));
            stacks::railing(g, &p, false);
        }
    });

    // ---- The stair in the corner ----
    b.solid("corner stair", Support::Shell, |g| g.at(STAIR, |g| {
        let (n, turn) = (27usize, PI * 3.5);
        let rise = GY / n as f32;
        let r1 = 1.28;
        // The last step leaves towards +z, the first is met coming from -x.
        let a = |k: f32| PI + turn * k / n as f32;
        g.mat(Mat::Iron, [0.40, 0.37, 0.35]);
        for k in 0..n {
            let (a0, a1) = (a(k as f32 - 0.55), a(k as f32 + 1.0));
            let y = rise * (k + 1) as f32;
            let mut p = vec![Vec2::from_angle(a0) * 0.05, Vec2::from_angle(a1) * 0.05];
            for i in 0..=3 {
                p.push(Vec2::from_angle(a1 + (a0 - a1) * i as f32 / 3.0) * r1);
            }
            // A prism's plan is drawn with -z up the page.
            for q in &mut p {
                q.y = -q.y;
            }
            g.prism(&p, y - 0.045, y);
            g.at(v3(0.0, y - rise, 0.0), |g| g.lathe(&[v2(0.075, 0.0), v2(0.075, rise)], 12));
            // A bracket under the nose of each.
            let d = Vec2::from_angle((a0 + a1) * 0.5);
            g.bar(v3(d.x * 0.06, y - 0.16, d.y * 0.06), v3(d.x * (r1 - 0.05), y - 0.05, d.y * (r1 - 0.05)), 0.016, 0.012, 6);
        }
        // The cage: bars up from the floor, all round but where you go in and out.
        // The hoops go round the outside, or feet find them.
        let m = 36;
        let rr = r1 + 0.05;
        for k in 0..m {
            let q = TAU * k as f32 / m as f32;
            let off = |to: f32| ((q - to + PI).rem_euclid(TAU) - PI).abs();
            let d = v3(q.cos(), 0.0, q.sin()) * rr;
            let y0 = if off(PI) < 0.47 { 2.35 } else { 0.0 };
            if off(FRAC_PI_2) < 0.47 {
                g.bar(d + Vec3::Y * y0, d + Vec3::Y * (GY - 0.05), 0.013, 0.013, 6);
                g.bar(d + Vec3::Y * (GY + 2.25), d + Vec3::Y * (GY + 2.62), 0.013, 0.013, 6);
            } else {
                g.bar(d + Vec3::Y * y0, d + Vec3::Y * (GY + 2.62), 0.013, 0.013, 6);
            }
        }
        for (y, a0, a1) in [(0.03f32, PI + 0.47, PI * 3.0 - 0.47), (2.35, 0.0, TAU), (3.9, 0.0, TAU), (GY - 0.05, 0.0, TAU), (GY + 1.0, FRAC_PI_2 + 0.47, FRAC_PI_2 + TAU - 0.47), (GY + 2.25, 0.0, TAU), (GY + 2.62, 0.0, TAU)] {
            let ring: Vec<Vec3> = (0..=40).map(|i| { let q = a0 + (a1 - a0) * i as f32 / 40.0; v3(q.cos() * (rr + 0.026), y, q.sin() * (rr + 0.026)) }).collect();
            g.sweep(&[v2(-0.012, -0.022), v2(0.012, -0.022), v2(0.012, 0.022), v2(-0.012, 0.022)], &ring, Vec3::Y, false, true);
        }
        g.at(v3(0.0, GY, 0.0), |g| g.lathe(&[v2(0.075, 0.0), v2(0.075, 0.95), v2(0.11, 0.98), v2(0.11, 1.03), v2(0.05, 1.08), v2(0.03, 2.55), v2(0.0, 2.58)], 12));
        for k in 0..4 {
            let q = TAU * (k as f32 + 0.5) / 4.0;
            g.sweep(&ngon(6, 0.012, 0.0), &[v3(q.cos() * rr, GY + 2.62, q.sin() * rr), v3(q.cos() * 0.8, GY + 3.05, q.sin() * 0.8), v3(0.0, GY + 3.25, 0.0)], Vec3::X, false, true);
        }
        g.mat(Mat::Gilt, props::BRASS);
        g.at(v3(0.0, GY + 3.30, 0.0), |g| g.with(Affine3A::from_scale(Vec3::splat(0.09)), |g| figures::ball(g, 12)));
        // A plate from the last step to the gallery.
        g.mat(Mat::Iron, [0.40, 0.37, 0.35]);
        g.boxy(v3(-0.58, GY - 0.05, 0.62), v3(0.58, GY - 0.001, SHORT - STAIR.z + 0.03));
    }));
}

/// Cases against the walls and out between the posts, upstairs and down.
fn bookcases(b: &mut AreaBuilder) {
    let (mut g, mut lib) = (Geo::default(), Geo::default());
    let mut run = |p: Vec3, n: Vec3, x0: f32, x1: f32, h: f32, seed: u64| {
        let at = facing(p, n);
        let mut books = Geo::default();
        g.place(at.p, at.q, |g| stacks::cases(g, &mut books, x0, x1, h, p.y, seed));
        lib.place(at.p, at.q, |g| g.add(&books.mesh));
    };
    let (low, up) = (4.45f32, 3.05f32);
    let mut seed = 100;
    for s in [-1.0f32, 1.0] {
        let along = |z0: f32, z1: f32| if s > 0.0 { (z0.min(z1), z0.max(z1)) } else { (-z0.max(z1), -z0.min(z1)) };
        for k in 0..N {
            let (z1, z0) = (-BAY * k as f32, -BAY * (k + 1) as f32);
            // Below.
            let spans: Vec<(f32, f32)> = match (s < 0.0, k) {
                (true, 1) => vec![(z1 - 0.47, LAMPS_AT + 1.62)],
                (false, 5) => vec![(z1 - 0.47, SHORT + 0.35)],
                _ => vec![(z1 - if k == 0 { 0.02 } else { 0.47 }, z0 + if k == N - 1 { 0.02 } else { 0.47 })],
            };
            for (a, c) in spans {
                seed += 1;
                let (x0, x1) = along(a, c);
                run(v3(s * HX, 0.0, 0.0), v3(-s, 0.0, 0.0), x0, x1, low, seed);
            }
            // Above, between the pilasters.
            let (a, c) = (z1 - if k == 0 { 0.95 } else { 0.55 }, z0 + if k == N - 1 { 0.95 } else { 0.55 });
            let spans: Vec<(f32, f32)> = match (s < 0.0, k) {
                (true, 2) => vec![(a, UPPER_AT + 1.18), (UPPER_AT - 1.18, c)],
                (false, 5) => vec![],
                _ => vec![(a, c)],
            };
            for (a, c) in spans {
                seed += 1;
                let (x0, x1) = along(a, c);
                run(v3(s * HX, GY, 0.0), v3(-s, 0.0, 0.0), x0, x1, up, seed);
            }
        }
        for k in 1..N {
            let z = -BAY * k as f32;
            for f in [-1.0f32, 1.0] {
                seed += 1;
                let (x0, x1) = (GX + 0.36, HX - 0.03);
                let (x0, x1) = if s * f > 0.0 { (x0, x1) } else { (-x1, -x0) };
                run(v3(0.0, 0.0, z), v3(0.0, 0.0, f), x0, x1, low, seed);
            }
        }
    }
    // Either side of the doors at both ends.
    for (z, f, x0, x1) in [(-LONG, 1.0f32, -GX + 0.45, -2.62f32), (-LONG, 1.0, 2.62, GX - 0.60), (0.0, -1.0, -GX + 0.45, -4.95), (0.0, -1.0, 4.95, GX - 0.45)] {
        seed += 1;
        run(v3(0.0, 0.0, z), v3(0.0, 0.0, f), x0, x1, low, seed);
    }
    // The ends of the presses, each with its letter on both sides of the post
    // that stands in front of it.
    const LETTER: f32 = 0.33;
    for s in [-1.0f32, 1.0] {
        for k in 1..N {
            let at = facing(v3(s * (GX + 0.36), 0.0, -BAY * k as f32), v3(-s, 0.0, 0.0));
            g.place(at.p, at.q, |g| {
                g.mat(Mat::Panel, shade(OAK, 0.9));
                g.bevel(v3(-0.475, 0.0, -0.01), v3(0.475, 4.45, 0.045), 0.012);
                g.mat(Mat::Panel, shade(OAK, 1.2));
                for (y0, y1) in [(0.42f32, 1.36f32), (2.05, 3.95)] {
                    g.bevel(v3(-0.34, y0, 0.04), v3(0.34, y1, 0.066), 0.014);
                }
                g.mat(Mat::Gilt, shade(props::BRASS, 0.8));
                for x in [-LETTER, LETTER] {
                    g.bevel(v3(x - 0.13, 1.52, 0.04), v3(x + 0.13, 1.90, 0.058), 0.008);
                }
            });
            let letters = ["A", "B", "C", "D", "E", "F", "G", "H", "K", "L"];
            let i = (k - 1) * 2 + (s > 0.0) as usize;
            for x in [-LETTER, LETTER] {
                b.a.signs.push(Sign { text: letters[i], pose: Iso::new(at.point(v3(x, 1.71, 0.0595)), at.q), w: 0.22, h: 0.32, size: 0.22, ink: [0.10, 0.07, 0.05], ..Default::default() });
            }
        }
    }
    b.solid("bookcases", Support::Rests, |q| *q = g);
    b.ghost("books", Support::Rests, |q| *q = lib).shadowless = true;
}

/// Where the lamps stand, across and towards the door, seen facing the door.
/// They make the figure on the chart, and one of them is struck out of it.
const STARS: [Vec2; 7] = [Vec2::new(-2.35, 1.25), Vec2::new(-0.85, 1.62), Vec2::new(0.85, 1.40), Vec2::new(2.45, 0.95), Vec2::new(-1.75, -1.35), Vec2::new(1.55, -1.75), Vec2::new(0.20, -0.35)];
const LINES: [(usize, usize); 6] = [(0, 1), (1, 2), (2, 3), (0, 4), (3, 5), (1, 6)];
/// The one that is not there any more.
pub const STRUCK: usize = 2;
pub const SEVEN: [&str; 7] = ["seven-0", "seven-1", "seven-2", "seven-3", "seven-4", "seven-5", "seven-6"];

fn lamp_at(k: usize) -> Vec3 {
    let p = STARS[k];
    v3(-3.55 - p.y * 1.12, 0.0, LAMPS_AT - p.x * 1.18)
}

fn lamps(w: &mut World, b: &mut AreaBuilder) {
    let mut top = 0.0;
    b.solid("seven lamps", Support::Rests, |g| {
        for k in 0..7 {
            g.at(lamp_at(k), |g| top = stacks::lamp(g, 1.22));
        }
    });
    for (k, id) in SEVEN.into_iter().enumerate() {
        w.wicks.push(WickDef { part: None, id: id.into(), area: 0, pos: lamp_at(k) + Vec3::Y * top, body: None, fuel: Fuel::Lamp, lit: false, shadow: false, mesh: None });
    }
    // Brass let into the floor from lamp to lamp.
    b.solid("lines in the floor", Support::Fixed, |g| {
        g.mat(Mat::Gilt, shade(props::BRASS, 0.8));
        for (i, j) in LINES {
            let (p, q) = (lamp_at(i), lamp_at(j));
            let d = (q - p).normalize();
            let e = d.cross(Vec3::Y) * 0.016;
            let (p, q) = (p + d * 0.27 + Vec3::Y * 0.003, q - d * 0.27 + Vec3::Y * 0.003);
            g.quad(p + e, q + e, q - e, p - e);
        }
        for k in 0..7 {
            g.at(lamp_at(k), |g| g.lathe(&[v2(0.27, -0.01), v2(0.27, 0.002), v2(0.25, 0.004), v2(0.235, 0.002), v2(0.235, -0.01)], 32));
        }
    });
    // The chart, beside the door.
    let c = facing(v3(-HX + 0.02, 2.12, LAMPS_AT - 2.34), v3(1.0, 0.0, 0.0));
    b.solid("star chart", Support::Fixed, |g| g.place(c.p, c.q, |g| {
        let (hw, hh) = (0.82, 0.80);
        g.mat(Mat::Panel, shade(OAK, 0.8));
        g.bevel(v3(-hw - 0.09, -2.10, -0.03), v3(hw + 0.09, 2.0, 0.02), 0.01);
        g.mat(Mat::Paper, [0.10, 0.14, 0.24]);
        g.boxy(v3(-hw, -hh, 0.0), v3(hw, hh, 0.045));
        g.mat(Mat::Gilt, shade(props::BRASS, 0.9));
        for (a, e) in [(v3(-hw - 0.09, hh, 0.0), v3(hw + 0.09, hh + 0.09, 0.09)), (v3(-hw - 0.09, -hh - 0.09, 0.0), v3(hw + 0.09, -hh, 0.09)), (v3(-hw - 0.09, -hh, 0.0), v3(-hw, hh, 0.09)), (v3(hw, -hh, 0.0), v3(hw + 0.09, hh, 0.09))] {
            g.bevel(a, e, 0.022);
        }
        let scale = 0.275;
        let at = |k: usize| (STARS[k] * scale).extend(0.0475);
        g.mat(Mat::Gilt, [0.78, 0.70, 0.50]);
        // Rings for the hours, then the figure.
        for r in [0.33f32, 0.57, 0.78] {
            for i in 0..72 {
                let (a, e) = (TAU * i as f32 / 72.0, TAU * (i as f32 + 0.5) / 72.0);
                let q = |a: f32, r: f32| v3(a.cos() * r, a.sin() * r, 0.0462);
                if r * a.sin().abs().max(e.sin().abs()) < hh - 0.02 {
                    g.quad(q(a, r - 0.0012), q(a, r + 0.0012), q(e, r + 0.0012), q(e, r - 0.0012));
                }
            }
        }
        for (i, j) in LINES {
            let (p, q) = (at(i), at(j));
            let d = (q - p).normalize();
            let e = v3(-d.y, d.x, 0.0) * 0.0035;
            let (p, q) = (p + d * 0.075, q - d * 0.075);
            g.quad(p - e, q - e, q + e, p + e);
        }
        for k in 0..7 {
            g.at(at(k) + Vec3::Z * 0.001, |g| stacks::star(g, if k == STRUCK { 0.040 } else { 0.066 }, 8));
        }
        let mut r = Rng::new(4);
        for _ in 0..46 {
            let p = v3(r.range(-0.78, 0.78), r.range(-0.74, 0.64), 0.0465);
            g.at(p, |g| stacks::star(g, 0.007 + 0.007 * r.f(), 4));
        }
        // Scored through, over and over, down to the bare board.
        g.mat(Mat::Wood, [0.74, 0.56, 0.40]);
        for i in 0..22 {
            let across = i % 5 == 4;
            let a = if across { 2.35 } else { 0.72 } + 0.10 * r.s();
            let (d, l) = (Vec2::from_angle(a), r.range(0.10, 0.155));
            let o = STARS[STRUCK] * scale + d.perp() * if across { r.s() * 0.05 } else { -0.085 + 0.0085 * i as f32 };
            let (p, q) = (o - d * l, o + d * l * r.range(0.75, 1.0));
            let e = d.perp() * r.range(0.0035, 0.0065);
            let z = 0.0500 + 0.0001 * (i % 3) as f32;
            g.quad((p - e * 0.3).extend(z), (o - e).extend(z), q.extend(z), (o + e).extend(z));
            g.tri((p - e * 0.3).extend(z), (o + e).extend(z), (p + e * 0.3).extend(z));
        }
    }));
    b.a.signs.push(Sign { text: "TOWARDS THE DOOR", pose: Iso::new(c.point(v3(0.0, 0.715, 0.047)), c.q), w: 1.3, h: 0.10, size: 0.066, ink: [0.75, 0.66, 0.44], ..Default::default() });
    b.interact(Interact::new("star-chart", "Look at the chart", Verb::Read("star-chart"), c.point(v3(0.0, 0.0, 0.06)), 0.85, 3.2));
    b.interact(Interact::new("lamp-door", "Try the door", Verb::Listen(&[
        "Locked, and no keyhole. Seven lamps stand about in front of it, and there is a chart on the wall.",
        "It moves a very little in its frame, as if someone on the other side were waiting for you to get it right.",
    ]), v3(-HX - 0.35, 1.3, LAMPS_AT), 0.7, 2.6).until("lamp-door"));
    let six: Vec<When> = (0..7).map(|k| if k == STRUCK { When::Out(SEVEN[k]) } else { When::Lit(SEVEN[k]) }).collect();
    w.rules.push(Rule { flag: "lamp-door", when: six, text: "Six lamps, and a dark place where the seventh would be. The door comes open by itself.", keeps: true });
    w.rules.push(Rule { flag: "lamps:all", when: SEVEN.iter().map(|k| When::Lit(k)).chain([When::Not("lamp-door")]).collect(), text: "All seven are burning. The door does nothing. The chart does not have seven any more.", keeps: false });
    for (id, s) in [("lamp-door-l", 1.0f32), ("lamp-door-r", -1.0)] {
        let hinge = Iso::yaw(v3(-HX - 0.42, 0.0, LAMPS_AT + s * (LAMP_DOOR.w * 0.5 + 0.05)), FRAC_PI_2);
        part(w, id, 0, hinge, stacks::leaf(LAMP_DOOR, s, shade(OAK, 1.25)), Motion::Turn { axis: Vec3::Y, angle: s * 1.75 }, Drive::Flag("lamp-door"), 0.42, Noise::Wood);
    }
}

fn yaw_to(n: Vec3) -> f32 {
    n.x.atan2(n.z)
}

/// Which way each glass has to face, and how many notches out it is found.
pub fn turned() -> [(f32, f32); 3] {
    let legs = [LAMP, GLASSES[0], GLASSES[1], GLASSES[2], EYE];
    let mut out = [(0.0, 0.0); 3];
    for (k, off) in [3.0f32, -4.0, -3.0].into_iter().enumerate() {
        let (a, c) = ((legs[k + 1] - legs[k]).normalize(), (legs[k + 2] - legs[k + 1]).normalize());
        out[k] = (yaw_to(c - a), off);
    }
    out
}
const NOTCH: f32 = PI / 12.0;
pub const GLASS_IDS: [&str; 3] = ["glass-1", "glass-2", "glass-3"];

/// A polished plate in a brass frame, on a pin above or below.
fn looking_glass(hung: bool) -> Mesh {
    let mut g = Geo::default();
    let (w, h) = (0.44, 0.52);
    let brass = shade(props::BRASS, 0.9);
    let s = if hung { 1.0f32 } else { -1.0 };
    let oval = |k: f32, z: f32, n: usize| -> Vec<Vec3> { (0..n).map(|i| { let a = TAU * i as f32 / n as f32; v3(a.cos() * w * k, a.sin() * h * k, z) }).collect() };
    g.mat(Mat::Gilt, [0.86, 0.92, 0.97]);
    let n = 40;
    let rim = oval(1.0, 0.02, n);
    for i in 0..n {
        g.tri(v3(0.0, 0.0, 0.02), rim[i], rim[(i + 1) % n]);
    }
    g.mat(Mat::Panel, shade(OAK, 0.8));
    let back = oval(1.0, -0.03, n);
    for i in 0..n {
        g.tri(v3(0.0, 0.0, -0.03), back[(i + 1) % n], back[i]);
    }
    g.mat(Mat::Gilt, brass);
    g.sweep(&ngon(10, 0.036, 0.0), &oval(1.05, 0.0, n), Vec3::Z, true, false);
    for k in 0..16 {
        let a = TAU * k as f32 / 16.0;
        g.at(v3(a.cos() * w * 1.05, a.sin() * h * 1.05, 0.030), |g| g.with(Affine3A::from_scale(Vec3::splat(0.018)), |g| figures::ball(g, 8)));
    }
    // A fork, from the pin round to both sides.
    let fork: Vec<Vec3> = (0..=16).map(|i| { let a = PI * i as f32 / 16.0; v3(a.cos() * w * 1.24, s * a.sin() * h * 1.22, 0.0) }).collect();
    g.sweep(&ngon(8, 0.020, 0.0), &fork, Vec3::Z, false, true);
    for e in [-1.0f32, 1.0] {
        g.bar(v3(e * w * 1.03, 0.0, 0.0), v3(e * w * 1.30, 0.0, 0.0), 0.024, 0.024, 8);
        g.at(v3(e * w * 1.32, 0.0, 0.0), |g| g.with(Affine3A::from_scale(Vec3::splat(0.040)), |g| figures::ball(g, 10)));
    }
    g.bar(v3(0.0, s * h * 1.18, 0.0), v3(0.0, s * (h * 1.22 + 0.09), 0.0), 0.040, 0.040, 12);
    g.mesh
}

fn beam(w: &mut World, b: &mut AreaBuilder) {
    // ---- The lamp behind its lens ----
    let base = v3(LAMP.x, GY, LAMP.z);
    let brass = shade(props::BRASS, 0.92);
    b.solid("great lamp", Support::Rests, |g| g.at(base, |g| {
        g.mat(Mat::Panel, shade(OAK, 0.95));
        g.bevel(v3(-0.28, 0.0, -0.66), v3(0.28, 0.10, 0.24), 0.02);
        g.bevel(v3(-0.23, 0.10, -0.60), v3(0.23, 0.82, 0.18), 0.02);
        g.bevel(v3(-0.29, 0.82, -0.68), v3(0.29, 0.88, 0.25), 0.02);
        g.mat(Mat::Panel, shade(OAK, 1.2));
        for s in [-1.0f32, 1.0] {
            g.bevel(v3((s * 0.22).min(s * 0.245), 0.20, -0.50), v3((s * 0.22).max(s * 0.245), 0.72, 0.08), 0.01);
        }
        g.mat(Mat::Gilt, brass);
        g.at(v3(0.0, 0.88, 0.0), |g| g.lathe(&[v2(0.0, 0.0), v2(0.13, 0.0), v2(0.15, 0.03), v2(0.14, 0.14), v2(0.09, 0.20), v2(0.045, 0.24), v2(0.040, 0.36), v2(0.052, 0.38), v2(0.040, 0.405), v2(0.0, 0.40)], 24));
        // A dished plate behind the flame, and the lens before it.
        g.place(v3(0.0, 1.35, 0.205), Quat::from_rotation_x(-FRAC_PI_2), |g| {
            g.mat(Mat::Gilt, [0.90, 0.90, 0.88]);
            g.lathe(&[v2(0.27, 0.10), v2(0.20, 0.045), v2(0.10, 0.012), v2(0.0, 0.0)], 32);
            g.mat(Mat::Gilt, brass);
            g.lathe(&[v2(0.0, -0.02), v2(0.12, -0.008), v2(0.22, 0.03), v2(0.285, 0.095), v2(0.27, 0.105)], 32);
        });
        let ring = |r: f32, z: f32| -> Vec<Vec3> { (0..32).map(|i| { let a = TAU * i as f32 / 32.0; v3(a.cos() * r, 1.35 + a.sin() * r, z) }).collect() };
        g.mat(Mat::Gilt, brass);
        g.sweep(&ngon(10, 0.035, 0.0), &ring(0.30, -0.50), Vec3::Z, true, false);
        for y in [0.0f32] {
            g.bar(v3(0.0, 0.88, 0.17 + y), v3(0.0, 1.10, 0.19), 0.022, 0.022, 8);
            g.bar(v3(0.0, 0.88, -0.50), v3(0.0, 1.06, -0.50), 0.030, 0.026, 10);
        }
        // Glass with a face like still water.
        g.mat(Mat::Gilt, [0.70, 0.84, 0.90]);
        for (z, s) in [(-0.50f32, 1.0f32), (-0.50, -1.0)] {
            g.place(v3(0.0, 1.35, z), Quat::from_rotation_x(s * FRAC_PI_2), |g| g.lathe(&[v2(0.285, 0.0), v2(0.24, 0.022), v2(0.15, 0.044), v2(0.07, 0.054), v2(0.0, 0.057)], 32));
        }
        // Slides for the shutter.
        g.mat(Mat::Iron, [0.24, 0.225, 0.215]);
        for s in [-1.0f32, 1.0] {
            g.bar(v3(s * 0.345, 0.30, -0.74), v3(s * 0.345, 1.75, -0.74), 0.016, 0.016, 8);
            g.bar(v3(s * 0.345, 0.45, -0.74), v3(s * 0.20, 0.45, -0.58), 0.014, 0.014, 6);
            g.bar(v3(s * 0.345, 1.35, -0.74), v3(s * 0.32, 1.35, -0.50), 0.014, 0.014, 6);
        }
        g.bar(v3(-0.345, 1.75, -0.74), v3(0.345, 1.75, -0.74), 0.016, 0.016, 8);
    }));
    w.wicks.push(WickDef { part: None, id: "great-lamp".into(), area: 0, pos: LAMP, body: None, fuel: Fuel::Lamp, lit: false, shadow: false, mesh: None });
    w.lenses.push(Lens { area: 0, on: None, focus: LAMP, pos: LAMP + v3(0.0, 0.0, -0.57), dir: Vec3::NEG_Z });
    let mut g = Geo::default();
    g.mat(Mat::Iron, [0.30, 0.27, 0.26]);
    g.with(Affine3A::from_rotation_x(FRAC_PI_2), |g| {
        g.lathe(&[v2(0.0, -0.012), v2(0.31, -0.012), v2(0.325, 0.0), v2(0.31, 0.012), v2(0.0, 0.012)], 32);
        g.lathe(&[v2(0.0, -0.030), v2(0.10, -0.026), v2(0.12, -0.012), v2(0.12, 0.012), v2(0.10, 0.026), v2(0.0, 0.030)], 24);
    });
    for s in [-1.0f32, 1.0] {
        g.bevel(v3((s * 0.31).min(s * 0.37), -0.05, -0.022), v3((s * 0.31).max(s * 0.37), 0.05, 0.022), 0.006);
    }
    part(w, "shutter", 0, Iso::new(base + v3(0.0, 1.35, -0.74), Quat::IDENTITY), g.mesh, Motion::Slide(v3(0.0, -0.70, 0.0)), Drive::Flag("shutter"), 0.9, Noise::Iron);
    w.tuned.push(Tuned { id: "shutter", area: 0, pos: base + v3(0.0, 1.35, -0.74), note: 311.0, flag: "shutter", toggles: true, when: "", deaf: "", within: 7.0, faint: "Over by the great lamp a piece of iron answers, faintly. It would have to hear you from nearer than this.", astride: None });
    b.interact(Interact::new("shutter", "Look at the shutter", Verb::Listen(&["An iron plate in front of the lens, and no handle on it. When you tap it, it gives back a clear small note, and shivers."]), base + v3(0.0, 1.35, -0.77), 0.30, 2.4));
    let note = facing(base + v3(-0.248, 0.47, -0.21), v3(-1.0, 0.0, 0.0));
    b.solid("lamp note", Support::Fixed, |g| g.place(note.p, note.q, |g| {
        g.mat(Mat::Paper, [0.88, 0.82, 0.68]);
        g.boxy(v3(-0.11, -0.16, 0.0), v3(0.11, 0.16, 0.004));
        g.mat(Mat::Ash, [0.13, 0.11, 0.11]);
        for k in 0..12 {
            let y = 0.125 - 0.021 * k as f32;
            g.quad(v3(-0.085, y - 0.002, 0.0046), v3(0.04 + 0.04 * ((k * 3) % 4) as f32 / 4.0, y - 0.002, 0.0046), v3(0.04 + 0.04 * ((k * 3) % 4) as f32 / 4.0, y + 0.002, 0.0046), v3(-0.085, y + 0.002, 0.0046));
        }
    }));
    b.interact(Interact::new("lamp-note", "Read the note", Verb::Read("lamp-note"), note.point(v3(0.0, 0.0, 0.01)), 0.24, 2.4));

    // ---- Glasses ----
    let turned = turned();
    for (k, at) in GLASSES.into_iter().enumerate() {
        let hung = k == 2;
        let (yaw, off) = turned[k];
        part(w, GLASS_IDS[k], 0, Iso::yaw(at, yaw - off * NOTCH), looking_glass(hung), Motion::Step { axis: Vec3::Y, step: NOTCH }, Drive::Hand, 4.0, Noise::Iron);
        w.mirrors.push(Mirror { part: GLASS_IDS[k], at: v3(0.0, 0.0, 0.02), normal: Vec3::Z, half: v2(0.42, 0.50) });
        if !hung {
            b.solid("glass stand", Support::Rests, |g| g.at(v3(at.x, GY, at.z), |g| {
                let top = BEAM - GY - 0.52 * 1.22 - 0.09;
                g.mat(Mat::Gilt, brass);
                g.lathe(&[v2(0.0, 0.0), v2(0.27, 0.0), v2(0.28, 0.03), v2(0.22, 0.06), v2(0.10, 0.10), v2(0.05, 0.16), v2(0.045, top - 0.10), v2(0.075, top - 0.06), v2(0.075, top), v2(0.0, top)], 28);
            }));
            b.interact(Interact::new(["glass-1", "glass-2"][k], "Look at the glass", Verb::Listen(&["A mirror on a pin. It turns a notch at a time, with a click, and stays where it is put."]), v3(at.x, GY + 0.30, at.z), 0.20, 2.0));
        }
    }
    // What was written on the floor, and scrubbed off.
    let gold = [1.0, 0.78, 0.42];
    let on_floor = |p: Vec3, yaw: f32| Iso::new(p + Vec3::Y * 0.008, Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-FRAC_PI_2));
    for (text, p, yaw, wide) in [
        ("OVER THE HALL TO ITS FELLOW", v3(-8.55, GY, GLASSES[0].z), -FRAC_PI_2, 3.4f32),
        ("BACK, TO THE GLASS UNDER THE PLANETS", v3(8.55, GY, GLASSES[1].z), FRAC_PI_2, 4.2),
        ("THE LAST ONE LOOKS DOWN THE HALL, AT THE EYE", v3(0.0, GY, BRIDGE - 1.18), 0.0, 3.4),
    ] {
        b.a.signs.push(Sign { text, pose: on_floor(p, yaw), w: wide, h: 0.2, size: if wide > 4.0 { 0.17 } else if yaw == 0.0 { 0.105 } else { 0.17 }, ink: gold, sung: true, ..Default::default() });
    }

    // ---- The Eye ----
    let c = EYE;
    b.solid("the eye", Support::Fixed, |g| g.at(c, |g| {
        g.mat(Mat::Bronze, [0.50, 0.37, 0.25]);
        g.with(Affine3A::from_rotation_x(FRAC_PI_2), |g| {
            g.lathe(&[v2(1.02, -0.05), v2(1.46, -0.05), v2(1.50, 0.05), v2(1.42, 0.14), v2(1.30, 0.12), v2(1.22, 0.22), v2(1.10, 0.24), v2(1.02, 0.14)], 48);
        });
        // Lashes, or rays.
        for k in 0..28 {
            let a = TAU * (k as f32 + 0.5) / 28.0;
            let l = if k % 2 == 0 { 0.46 } else { 0.30 };
            g.mat(Mat::Gilt, shade(props::BRASS, 0.85));
            g.place(v3(0.0, 0.0, 0.04), Quat::from_rotation_z(a), |g| g.with(Affine3A::from_rotation_x(FRAC_PI_2), |g| {
                g.taper(&[v2(1.47, -0.075), v2(1.47 + l, 0.0), v2(1.47, 0.075), v2(1.42, 0.0)], -0.05, 0.05, 0.6, v2(1.5, 0.0));
            }));
        }
        g.with(Affine3A::from_scale(Vec3::splat(0.92)), |g| {
            g.mat(Mat::Marble, [0.86, 0.82, 0.74]);
            figures::ball(g, 40);
        });
        // Iris and pupil, sunk a little.
        g.place(v3(0.0, 0.0, 0.0), Quat::from_rotation_x(FRAC_PI_2), |g| {
            let cap = |r: f32, k: f32| v2(r, (0.92f32 * 0.92 - r * r).sqrt() * k);
            g.mat(Mat::Gilt, props::BRASS);
            g.lathe(&[cap(0.44, 1.0), cap(0.43, 1.012), cap(0.32, 1.010), cap(0.20, 1.008)], 40);
            g.mat(Mat::Iron, [0.05, 0.05, 0.06]);
            g.lathe(&[cap(0.21, 1.010), cap(0.12, 1.012), v2(0.0, 0.92 * 1.013)], 32);
        });
    }));
    for (id, s) in [("eyelid-u", 1.0f32), ("eyelid-l", -1.0)] {
        let mut g = Geo::default();
        let (nu, nv) = (32, 12);
        for (r, f) in [(1.0f32, 1.0f32), (0.95, -1.0)] {
            g.mat(Mat::Bronze, [0.86, 0.62, 0.40]);
            g.sheet(nu, nv, |i, j| {
                let (a, t) = (PI * i as f32 / nu as f32, FRAC_PI_2 * j as f32 / nv as f32 * 1.02 - 0.01);
                let d = v3(a.cos(), s * a.sin() * t.sin(), a.sin() * t.cos());
                (d * r, d * f, v2(a, t))
            });
        }
        g.mat(Mat::Gilt, shade(props::BRASS, 0.8));
        let edge: Vec<Vec3> = (0..=nu).map(|i| { let a = PI * i as f32 / nu as f32; v3(a.cos(), s * 0.012, a.sin()) * 0.985 }).collect();
        g.sweep(&ngon(6, 0.022, 0.0), &edge, Vec3::Y, false, true);
        part(w, id, 0, Iso::new(c, Quat::IDENTITY), g.mesh, Motion::Turn { axis: Vec3::X, angle: -s * 1.12 }, Drive::Eye("library-eye"), 0.6, Noise::Iron);
    }
    w.eyes.push(Eye { id: "library-eye", area: 0, pos: c + v3(0.0, 0.0, 0.95), axis: Vec3::Z, radius: 0.72, flag: "eye-open" });
    b.a.beacons.push(Beacon { flag: "eye-open", pos: c + v3(0.0, 0.0, 0.98), size: 0.9, color: v3(1.0, 0.72, 0.34) * 0.8, reach: 0.0 });
    w.rules.push(Rule { flag: "great-door", when: vec![When::Flag("eye-open")], text: "The eye looks at you for some time. Under it, the great door goes back.", keeps: true });
    for (id, s) in [("great-door-l", -1.0f32), ("great-door-r", 1.0)] {
        part(w, id, 0, Iso::new(v3(s * GREAT_DOOR.w * 0.25, 0.0, -LONG - END * 0.5), Quat::IDENTITY), great_leaf(s), Motion::Slide(v3(s * 1.90, 0.0, 0.0)), Drive::Flag("great-door"), 0.17, Noise::Stone);
    }
    b.interact(Interact::new("great-door", "Try the great door", Verb::Listen(&[
        "It has no handle on this side. Over it there is an eye, shut.",
        "You have the feeling of having knocked at a house where they are in, and are waiting to see who it is.",
    ]), v3(0.0, 1.4, -LONG - 0.6), 0.9, 2.8).until("great-door"));
}

/// Half of the great door, middle of its foot at the origin.
fn great_leaf(s: f32) -> Mesh {
    let mut g = Geo::default();
    let o = GREAT_DOOR;
    let w = o.w * 0.5;
    let top = move |x: f32| {
        let d = ((x + s * w * 0.5).abs() / w).min(1.0);
        let r = (1.0 + o.rise * o.rise) * 0.5;
        let q = d + r - 1.0;
        o.spring + (r * r - q * q).max(0.0).sqrt() * w + 0.22
    };
    g.mat(Mat::Bronze, [0.40, 0.31, 0.24]);
    g.wall_top(-w * 0.5 + 0.002, w * 0.5 + 0.02, 0.012, 0.22, &[], &top, 14);
    if s < 0.0 {
        g.boxy(v3(w * 0.5 - 0.02, 0.012, -0.12), v3(w * 0.5 + 0.10, o.spring + 0.6, 0.12));
    }
    for z in [-1.0f32, 1.0] {
        g.with(Affine3A::from_scale(v3(1.0, 1.0, z)), |g| {
            g.mat(Mat::Bronze, [0.54, 0.41, 0.29]);
            for x in [-w * 0.5 + 0.08, w * 0.5 - 0.08] {
                g.bevel(v3(x - 0.075, 0.02, 0.09), v3(x + 0.075, top(x).min(top(x + 0.08)).min(top(x - 0.08)) - 0.24, 0.155), 0.018);
            }
            // A wheel in every panel, each with a different number of teeth.
            for k in 0..3 {
                let y = 0.02 + 1.04 * k as f32;
                g.mat(Mat::Bronze, [0.54, 0.41, 0.29]);
                g.bevel(v3(-w * 0.5 + 0.15, y, 0.09), v3(w * 0.5 - 0.15, y + 0.13, 0.150), 0.018);
                g.mat(Mat::Gilt, shade(props::BRASS, 0.75));
                gear(g, v3(0.0, y + 0.59, 0.11), 0.36, 13 + k * 4 + (s > 0.0) as usize * 3, 0.05);
            }
        });
    }
    g.mesh
}

/// A toothed wheel lying against the plane z, facing +z.
pub fn gear(g: &mut Geo, at: Vec3, r: f32, teeth: usize, t: f32) {
    let mut p = vec![];
    for i in 0..teeth {
        for (e, k) in [(-0.27f32, 0.88f32), (-0.15, 1.0), (0.15, 1.0), (0.27, 0.88)] {
            p.push(Vec2::from_angle(TAU * (i as f32 + e) / teeth as f32) * r * k);
        }
    }
    let n = p.len();
    let hub = 0.70 * r;
    g.at(at, |g| {
        for i in 0..n {
            let (a, b) = (p[i], p[(i + 1) % n]);
            let (c, d) = (a.normalize() * hub, b.normalize() * hub);
            g.quad(c.extend(t), a.extend(t), b.extend(t), d.extend(t));
            g.quad(a.extend(-0.01), b.extend(-0.01), b.extend(t), a.extend(t));
            g.quad(d.extend(-0.01), c.extend(-0.01), c.extend(t), d.extend(t));
            g.quad(a.extend(-0.01), c.extend(-0.01), d.extend(-0.01), b.extend(-0.01));
        }
        let spokes = 5;
        for k in 0..spokes {
            let d = Vec2::from_angle(TAU * k as f32 / spokes as f32);
            g.bar((d * r * 0.12).extend(t * 0.5), (d * hub * 1.02).extend(t * 0.5), r * 0.055, r * 0.045, 6);
        }
        g.place(Vec3::ZERO, Quat::from_rotation_x(FRAC_PI_2), |g| g.lathe(&[v2(0.0, -0.01), v2(r * 0.17, -0.01), v2(r * 0.19, t * 0.6), v2(r * 0.12, t * 1.3), v2(0.0, t * 1.45)], 16));
    });
}

/// The planets, hung over the middle of the hall. They stopped with the clock.
fn orrery(w: &mut World, b: &mut AreaBuilder) {
    let c = v3(0.0, 12.0, GLASSES[2].z);
    let brass = shade(props::BRASS, 0.9);
    b.solid("orrery", Support::Hangs, |g| g.at(c, |g| {
        gothic::chain(g, v3(0.0, 2.35, 0.0), v3(0.0, SPRING + RISE - c.y, 0.0), 0.0, 0.34);
        g.mat(Mat::Gilt, brass);
        g.lathe(&[v2(0.0, -0.60), v2(0.05, -0.60), v2(0.06, -0.52), v2(0.05, -0.44), v2(0.05, 0.42), v2(0.09, 0.50), v2(0.06, 0.60), v2(0.045, 1.50), v2(0.12, 1.62), v2(0.14, 1.80), v2(0.07, 1.95), v2(0.05, 2.30), v2(0.0, 2.38)], 20);
        g.with(Affine3A::from_scale(Vec3::splat(0.46)), |g| { g.mat(Mat::Gilt, [0.98, 0.76, 0.36]); figures::ball(g, 32); });
        for k in 0..12 {
            let a = TAU * k as f32 / 12.0;
            g.turn(a, |g| g.with(Affine3A::from_rotation_x(FRAC_PI_2), |g| g.taper(&[v2(-0.05, 0.42), v2(0.05, 0.42), v2(0.0, if k % 2 == 0 { 0.82 } else { 0.66 })], -0.02, 0.02, 1.0, Vec2::ZERO)));
        }
        // Down to the glass that hangs under it.
        let foot = BEAM + 0.52 * 1.22 + 0.09 - c.y;
        g.lathe(&[v2(0.0, foot), v2(0.075, foot), v2(0.075, foot + 0.06), v2(0.045, foot + 0.10), v2(0.032, foot + 0.16), v2(0.032, -0.72), v2(0.07, -0.66), v2(0.0, -0.58)], 16);
        for k in 1..4 {
            g.at(v3(0.0, foot + (-0.6 - foot) * k as f32 / 4.0, 0.0), |g| g.with(Affine3A::from_scale(Vec3::splat(0.062)), |g| figures::ball(g, 12)));
        }
    }));
    // Three hoops, each with its worlds on it.
    let hoops: [(f32, f32, f32, f32, &'static str); 3] = [(1.45, 0.16, 0.34, 0.95, "hoop-1"), (2.35, -0.10, -0.21, 0.72, "hoop-2"), (3.35, 0.05, 0.13, 1.18, "hoop-3")];
    for (i, (r, tip, rate, up, id)) in hoops.into_iter().enumerate() {
        let mut g = Geo::default();
        g.mat(Mat::Gilt, brass);
        let n = 64;
        let ring: Vec<Vec3> = (0..n).map(|k| { let a = TAU * k as f32 / n as f32; v3(a.cos() * r, 0.0, a.sin() * r) }).collect();
        g.sweep(&[v2(-0.012, -0.045), v2(0.012, -0.045), v2(0.012, 0.045), v2(-0.012, 0.045)], &ring, Vec3::Y, true, false);
        for k in 0..72 {
            let a = TAU * k as f32 / 72.0;
            g.turn(a, |g| g.boxy(v3(-0.004, 0.044, r - 0.02), v3(0.004, if k % 6 == 0 { 0.085 } else { 0.060 }, r + 0.012)));
        }
        // Arms up to a collar on the shaft.
        for k in 0..3 {
            let a = TAU * k as f32 / 3.0 + i as f32;
            let d = v3(a.cos(), 0.0, a.sin());
            let p: Vec<Vec3> = (0..=8).map(|q| { let t = q as f32 / 8.0; d * (0.08 + (r - 0.08) * t) + Vec3::Y * (up * 0.55 * (1.0 - t) * (1.0 - t) * (1.0 + t)) }).collect();
            g.sweep(&ngon(6, 0.016, 0.0), &p, Vec3::Y, false, true);
        }
        g.at(v3(0.0, up * 0.55, 0.0), |g| g.lathe(&[v2(0.052, -0.04), v2(0.10, -0.04), v2(0.11, 0.0), v2(0.10, 0.04), v2(0.052, 0.04)], 20));
        let worlds: &[(f32, f32, Mat, Tint)] = [
            &[(0.4, 0.13, Mat::Marble, [0.55, 0.40, 0.32]), (3.6, 0.10, Mat::Iron, [0.50, 0.36, 0.30])][..],
            &[(1.9, 0.21, Mat::Marble, [0.30, 0.46, 0.60]), (4.9, 0.16, Mat::Bronze, [0.72, 0.42, 0.26])][..],
            &[(2.8, 0.34, Mat::Marble, [0.80, 0.62, 0.42]), (5.6, 0.24, Mat::Marble, [0.42, 0.58, 0.50])][..],
        ][i];
        for (a, q, mat, tint) in worlds {
            g.at(v3(a.cos() * r, 0.0, a.sin() * r), |g| {
                g.mat(*mat, *tint);
                g.with(Affine3A::from_scale(Vec3::splat(*q)), |g| figures::ball(g, 22));
                if *q > 0.3 {
                    g.mat(Mat::Gilt, brass);
                    g.place(Vec3::ZERO, Quat::from_rotation_z(0.5), |g| g.lathe(&[v2(q * 1.35, -0.008), v2(q * 1.85, -0.008), v2(q * 1.85, 0.008), v2(q * 1.35, 0.008), v2(q * 1.35, -0.008)], 40));
                }
            });
        }
        let y = [0.0f32, -0.02, 0.0][i];
        part(w, id, 0, Iso::new(c + Vec3::Y * (y + 0.95 - up * 0.55), Quat::from_rotation_z(tip * 0.0)), g.mesh, Motion::Spin { axis: Vec3::Y, rate }, Drive::Flag("eye-open"), 1.0, Noise::None);
    }
}

fn furniture(w: &mut World, b: &mut AreaBuilder) {
    // Reading tables, leaving the middle and both sides clear.
    let tables = [(-3.95f32, -24.6f32), (3.95, -24.6), (-3.95, -32.2), (3.95, -32.2), (3.95, -11.0)];
    let mut r = Rng::new(88);
    let mut lights = vec![];
    b.solid("reading tables", Support::Rests, |g| {
        for (x, z) in tables {
            g.place(v3(x, 0.0, z), Quat::from_rotation_y(FRAC_PI_2), |g| {
                stacks::reading_table(g, 3.4, 1.15);
                for s in [-1.0f32, 1.0] {
                    g.at(v3(0.0, 0.0, s * 0.98), |g| stacks::bench(g, 2.9));
                }
            });
        }
    });
    b.solid("books on the tables", Support::Rests, |g| {
        for (i, (x, z)) in tables.into_iter().enumerate() {
            for k in 0..3 {
                let p = v3(x + r.s() * 0.16, 0.7815, z - 1.05 + 1.05 * k as f32 + r.s() * 0.12);
                g.place(p, Quat::from_rotation_y(if r.chance(0.5) { FRAC_PI_2 } else { -FRAC_PI_2 } + r.s() * 0.2), |g| props::open_book(g, r.range(0.44, 0.56), [[0.30, 0.12, 0.09], [0.12, 0.16, 0.24], [0.14, 0.20, 0.14]][k], 13));
            }
            for k in 0..4 {
                let (px, pz) = (x + if k % 2 == 0 { 0.36 } else { -0.38 } + r.s() * 0.05, z - 1.42 + 0.92 * k as f32 + r.s() * 0.1);
                let mut y = 0.7815;
                for _ in 0..2 + r.int(3) {
                    let t = r.range(0.03, 0.06);
                    g.place(v3(px, y, pz), Quat::from_rotation_y(r.s() * 0.5), |g| stacks::lying(g, r.range(0.16, 0.21), r.range(0.22, 0.28), t, [[0.32, 0.12, 0.09], [0.13, 0.17, 0.26], [0.34, 0.23, 0.13], [0.15, 0.22, 0.16], [0.52, 0.44, 0.30]][r.int(5)]));
                    y += t;
                }
            }
            // A pair of candles down the middle.
            for s in [-1.0f32, 1.0] {
                let p = v3(x + 0.02, 0.7815, z + s * 0.54);
                g.at(p, |g| {
                    g.mat(Mat::Gilt, props::BRASS);
                    g.lathe(&[v2(0.0, 0.0), v2(0.085, 0.0), v2(0.090, 0.012), v2(0.040, 0.026), v2(0.016, 0.050), v2(0.014, 0.12), v2(0.024, 0.135), v2(0.014, 0.15), v2(0.014, 0.23), v2(0.040, 0.245), v2(0.036, 0.255), v2(0.0, 0.252)], 18);
                    let h = [0.13f32, 0.09, 0.16, 0.11, 0.07][i];
                    let mut top = 0.0;
                    g.at(v3(0.0, 0.252, 0.0), |g| top = props::candle(g, 0.013, h));
                    lights.push(p + Vec3::Y * (0.252 + top + 0.012));
                });
            }
        }
    });
    b.ghost("papers on the tables", Support::Rests, |g| {
        for (i, (x, z)) in tables.into_iter().enumerate() {
            stacks::litter(g, 40 + i as u64, 7, v2(x - 0.42, z - 1.5), v2(x + 0.42, z + 1.5), 0.7815, &|_| true);
        }
    }).shadowless = true;
    // A desk with a light in some of the alcoves.
    let desks = [(-8.55f32, -26.25f32), (8.55, -18.75), (-8.55, -41.25), (8.55, -3.75), (8.55, -33.75)];
    b.solid("alcove desks", Support::Rests, |g| {
        for (i, (x, z)) in desks.into_iter().enumerate() {
            g.place(v3(x, 0.0, z), Quat::from_rotation_y(FRAC_PI_2), |g| {
                stacks::reading_table(g, 1.7, 0.85);
                g.at(v3(-0.25 + 0.1 * i as f32, 0.7815, 0.02), |g| props::open_book(g, 0.50, [0.28, 0.11, 0.08], 12));
            });
            let p = v3(x - 0.05, 0.7815, z + 0.62);
            g.at(p, |g| {
                g.mat(Mat::Gilt, props::BRASS);
                g.lathe(&[v2(0.0, 0.0), v2(0.075, 0.0), v2(0.080, 0.012), v2(0.020, 0.022), v2(0.016, 0.10), v2(0.034, 0.11), v2(0.030, 0.12), v2(0.0, 0.118)], 16);
                let mut top = 0.0;
                g.at(v3(0.0, 0.118, 0.0), |g| top = props::candle(g, 0.013, 0.10 + 0.02 * i as f32));
                lights.push(p + Vec3::Y * (0.118 + top + 0.012));
            });
            let side = x.signum();
            g.place(v3(x - side * 0.80, 0.0, z), Quat::from_rotation_y(FRAC_PI_2), |g| stacks::bench(g, 1.2));
        }
    });
    for (k, p) in lights.into_iter().enumerate() {
        w.wicks.push(WickDef { part: None, id: format!("reading-{k}"), area: 0, pos: p, body: None, fuel: Fuel::Candle, lit: k % 5 != 3, shadow: k < 4, mesh: None });
    }
    // Sconces on the ends of the presses, and between the windows upstairs.
    let mut lit = vec![];
    b.solid("sconces", Support::Fixed, |g| {
        let mut set: Vec<(Vec3, f32)> = vec![];
        for s in [-1.0f32, 1.0] {
            for k in 1..N {
                let z = -BAY * k as f32;
                set.push((v3(s * (GX + 0.315), 2.72, z), s));
                set.push((v3(s * (HX - 0.243), GY + 1.95, z), s));
            }
        }
        for (p, s) in set {
            let at = facing(p, v3(-s, 0.0, 0.0));
            g.place(at.p, at.q, |g| lit.push(at.point(stacks::sconce(g))));
        }
    });
    for (k, p) in lit.into_iter().enumerate() {
        w.wicks.push(WickDef { part: None, id: format!("sconce-{k}"), area: 0, pos: p, body: None, fuel: if k % 2 == 0 { Fuel::Lamp } else { Fuel::Candle }, lit: k % 7 != 5, shadow: false, mesh: None });
    }
    b.solid("globes", Support::Rests, |g| {
        for (x, z, r, sky) in [(-4.3f32, -39.6f32, 0.74f32, false), (4.3, -39.6, 0.74, true), (4.4, -4.4, 0.58, false)] {
            g.place(v3(x, 0.0, z), Quat::from_rotation_y(0.4 + x), |g| stacks::globe(g, r, sky));
        }
    });
    b.solid("ladders", Support::Rests, |g| {
        for (x, z, s) in [(-1.0f32, -20.6f32, 1.0f32), (1.0, -28.4, 1.0), (-1.0, -36.0, 1.0), (1.0, -13.6, 1.0)] {
            stacks::ladder(g, v3(x * 8.62, 0.0, z), v3(x * (HX - stacks::DEEP - 0.20), 4.34, z + 0.05 * s), 0.52);
        }
    });
    b.ghost("papers on the floor", Support::Rests, |g| {
        let clear = |p: Vec2| tables.iter().all(|t| (p.x - t.0).abs() > 1.3 || (p.y - t.1).abs() > 1.9) && (p.x.abs() < 6.6);
        stacks::litter(g, 5, 120, v2(-6.5, -LONG + 1.0), v2(6.5, -1.0), 0.0, &clear);
        // More of them under the bridge, as if they had come down together.
        stacks::litter(g, 6, 60, v2(-2.6, -19.5), v2(3.0, -12.0), 0.0, &clear);
        stacks::litter(g, 7, 24, v2(-9.2, -33.0), v2(-7.6, -21.5), GY, &|_| true);
        stacks::litter(g, 8, 18, v2(8.0, -30.0), v2(9.3, -3.0), GY, &|_| true);
    }).shadowless = true;
    b.ghost("carpets", Support::Rests, |g| {
        for (z0, z1) in [(-10.2f32, -1.6f32), (-31.4, -22.8), (-41.8, -33.2)] {
            g.mat(Mat::Rug, [0.62, 0.66, 0.86]);
            let (w, y) = (1.75, 0.004);
            g.sheet(1, 1, |i, j| (v3(-w + 2.0 * w * i as f32, y, z1 + (z0 - z1) * j as f32), Vec3::Y, v2(i as f32, j as f32)));
        }
    }).shadowless = true;
    // A board by the gate for people who are new.
    let board = facing(v3(4.15, 1.75, -0.02), v3(0.0, 0.0, -1.0));
    b.solid("readers' board", Support::Fixed, |g| g.place(board.p, board.q, |g| {
        g.mat(Mat::Panel, shade(OAK, 0.8));
        g.bevel(v3(-0.44, -0.60, -0.03), v3(0.44, 0.60, 0.05), 0.02);
        g.mat(Mat::Paper, [0.88, 0.82, 0.68]);
        g.boxy(v3(-0.36, -0.52, 0.04), v3(0.36, 0.52, 0.056));
        g.mat(Mat::Ash, [0.13, 0.11, 0.11]);
        for k in 0..17 {
            let y = 0.33 - 0.046 * k as f32;
            if k % 4 == 3 {
                continue;
            }
            let x1 = 0.12 + 0.16 * ((k * 5 + 2) % 6) as f32 / 6.0;
            g.quad(v3(-0.29, y - 0.005, 0.0565), v3(x1, y - 0.005, 0.0565), v3(x1, y + 0.005, 0.0565), v3(-0.29, y + 0.005, 0.0565));
        }
    }));
    b.a.signs.push(Sign { text: "TO READERS", pose: Iso::new(board.point(v3(0.0, 0.425, 0.0575)), board.q), w: 0.62, h: 0.10, size: 0.072, ink: [0.12, 0.09, 0.08], ..Default::default() });
    b.interact(Interact::new("readers", "Read the board", Verb::Read("readers"), board.point(v3(0.0, 0.0, 0.07)), 0.55, 2.8));
    nods::exchanges(b, facing(v3(-4.12, 1.72, -0.03), v3(0.0, 0.0, -1.0)));
    nods::returns(w, b, Iso::yaw(v3(-4.9, 0.0, -1.0), PI + 0.16));
    nods::slip(b, v3(8.50, 0.7815, -18.75 - 0.43));
    // Blue and gold, out over the galleries.
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        for k in 1..N {
            let half = v2(0.80, 1.85);
            w.meshes.push(gothic::hanging_hull(half.x, half.y));
            let hull = w.meshes.len() - 1;
            let at = Iso::new(v3(s * 8.55, 11.1, -BAY * k as f32), Quat::IDENTITY);
            let id: &'static str = [["banner-l1", "banner-l2", "banner-l3", "banner-l4", "banner-l5"], ["banner-r1", "banner-r2", "banner-r3", "banner-r4", "banner-r5"]][i][k - 1];
            let weave = if (k + i) % 2 == 0 { Weave { mat: Mat::Brocade, tint: [0.17, 0.27, 0.62], trim: props::BRASS } } else { Weave { mat: Mat::Brocade, tint: [0.72, 0.52, 0.20], trim: props::BRASS } };
            let p = part(w, id, 0, at, gothic::hanging(half.x, half.y, 3.0 + 0.4 * k as f32, weave), Motion::Burn { half }, Drive::Heat, 0.2, Noise::None);
            w.parts[p].hull = Some(hull);
            b.solid("banner bracket", Support::Fixed, |g| {
                g.mat(Mat::Iron, [0.26, 0.24, 0.23]);
                let y = at.p.y + half.y + 0.03;
                g.bar(v3(s * (HX - 0.05), y, at.p.z), v3(s * 7.55, y, at.p.z), 0.028, 0.024, 10);
                g.at(v3(s * 7.52, y, at.p.z), |g| g.with(Affine3A::from_scale(Vec3::splat(0.055)), |g| figures::ball(g, 10)));
                g.bar(v3(s * (HX - 0.05), y - 0.62, at.p.z), v3(s * 9.36, y, at.p.z), 0.018, 0.018, 8);
            });
        }
    }
    for (id, x, tint) in [("banner-l", -5.0f32, [0.17, 0.27, 0.62]), ("banner-r", 5.0, [0.72, 0.52, 0.20])] {
        let half = v2(1.15, 3.1);
        w.meshes.push(gothic::hanging_hull(half.x, half.y));
        let hull = w.meshes.len() - 1;
        let at = v3(x, 10.4, -LONG + 0.18);
        let p = part(w, id, 0, Iso::new(at, Quat::IDENTITY), gothic::hanging(half.x, half.y, 4.0, Weave { mat: Mat::Brocade, tint, trim: props::BRASS }), Motion::Burn { half }, Drive::Heat, 0.14, Noise::None);
        w.parts[p].hull = Some(hull);
        b.solid("banner pole", Support::Fixed, |g| g.at(at + v3(0.0, half.y + 0.03, 0.0), |g| gothic::pole(g, half.x, 0.18)));
    }
    // The clock over the eye, stopped with all the others.
    let face = v3(0.0, 12.35, -LONG);
    let r = 2.35;
    b.solid("library clock", Support::Fixed, |g| g.at(face, |g| stacks::clock(g, r, 7.2, 12.0)));
    for (k, n) in ["XII", "I", "II", "III", "IIII", "V", "VI", "VII", "VIII", "IX", "X", "XI"].into_iter().enumerate() {
        let a = TAU * k as f32 / 12.0;
        let q = Quat::from_rotation_z(-a);
        b.a.signs.push(Sign { text: n, pose: Iso::new(face + q * v3(0.0, r * 0.775, 0.0415), q), w: 0.80, h: 0.40, size: 0.34, ink: [0.10, 0.08, 0.07], ..Default::default() });
    }
    b.interact(Interact::new("library-clock", "Look at the hall", Verb::Listen(&["All of it, from up here, and the clock at the far end. It says twelve minutes past seven. So did the one on your mantel at home, the morning you left, and you had thought nothing of it."]), v3(0.0, GY + 1.0, BRIDGE - ROUND + 0.10), 0.3, 1.9));
    // Reading by the far window of the gallery.
    let settle = v3(-8.3, GY, -LONG + 0.34);
    b.solid("gallery settle", Support::Rests, |g| g.at(settle, |g| props::settle(g, 1.9)));
    nods::wine(w, b, settle + v3(-0.34, 0.47, 0.03));
}

fn lesson(b: &mut AreaBuilder) {
    let c = v3(0.0, GY, BRIDGE);
    b.solid("ring of voice", Support::Fixed, |g| g.at(c, |g| gothic::learning_ring(g, 1.05)));
    b.a.signs.push(Sign { text: "VOX", pose: Iso::new(c + v3(0.0, 0.004, 0.84), Quat::from_rotation_x(-FRAC_PI_2)), w: 0.62, h: 0.14, size: 0.105, ink: [0.55, 0.40, 0.18], ..Default::default() });
    // Read from the ring. Behind it there is only the rail.
    let desk = facing(c + v3(1.10, 0.0, 1.28), v3(-1.10, 0.0, -1.28));
    let tip = Quat::from_rotation_x(props::LECTERN_TIP);
    b.solid("vox lectern", Support::Rests, |g| g.place(desk.p, desk.q, props::lectern));
    let on = |v: Vec3| desk.point(props::LECTERN_TOP + tip * v);
    b.solid("vox primer", Support::Rests, |g| g.place(on(v3(0.0, 0.0, 0.03)), desk.q * tip, |g| props::open_book(g, 0.60, [0.10, 0.14, 0.30], 15)));
    b.interact(Interact::new("primer-vox", "Read the primer", Verb::Read("primer-vox"), on(v3(0.0, 0.05, 0.03)), 0.36, 2.5));
    b.interact(Interact::new("ring-vox", "Sit in the ring", Verb::Sit("ring-vox"), c + Vec3::Y * 0.02, 0.62, 3.0));
}

pub fn build() -> World {
    let mut w = World { name: "library", ..Default::default() };
    let mut b = AreaBuilder::new("library", "The Scholar's Wing");
    b.a.env = Env {
        sun_dir: v3(0.74, 0.50, 0.26).normalize(),
        sun: v3(0.88, 0.94, 1.0) * 12.0,
        sky: true,
        zenith: v3(0.30, 0.40, 0.56) * 1.7,
        horizon: v3(0.62, 0.68, 0.76) * 1.7,
        glow: v3(0.7, 0.76, 0.85) * 0.5,
        ground: v3(0.22, 0.23, 0.25),
        ambient_up: v3(0.11, 0.12, 0.14),
        ambient_down: v3(0.085, 0.080, 0.075),
        mist: v3(0.10, 0.11, 0.125),
        mist_density: 0.0025,
        mist_height: 60.0,
        exposure: 3.7,
        shafts: 0.0024,
        shaft_range: 48.0,
        shadow_range: 52.0,
        wind: 0.06,
        echo: 0.85,
        weather: 0.04,
        motes: 1.0,
        ..Default::default()
    };
    b.a.probes = Some((v3(-HX + 0.3, 0.3, -LONG + 0.3), v3(HX - 0.3, 21.4, -0.3), 2.0));
    // Closed doors have an outside, which only the next room sees.
    b.a.zones.push(Zone { name: "past the lamp door", center: v3(-HX - 0.75, 1.9, LAMPS_AT), half: v3(0.33, 2.2, 1.4), yaw: 0.0, sky: 0.0, echo: 1.0, fill: v3(0.03, 0.028, 0.024), soft: 0.1, hush: 0.0 });
    shell(&mut b);
    galleries(&mut b);
    bookcases(&mut b);
    lamps(&mut w, &mut b);
    beam(&mut w, &mut b);
    orrery(&mut w, &mut b);
    furniture(&mut w, &mut b);
    lesson(&mut b);

    // ---- The bolt on the corner stair ----
    let gate = STAIR + v3(-1.33, 0.0, 0.0);
    let mut g = Geo::default();
    g.mat(Mat::Iron, [0.25, 0.23, 0.22]);
    // Hung on one side of the gap in the cage, reaching across it.
    let wide = 1.24;
    for k in 0..6 {
        let x = 0.03 + (wide - 0.06) * k as f32 / 5.0;
        g.bar(v3(x, 0.05, 0.0), v3(x, 2.26, 0.0), 0.012, 0.012, 6);
    }
    for y in [0.07f32, 1.05, 2.24] {
        g.boxy(v3(0.0, y - 0.022, -0.012), v3(wide, y + 0.022, 0.012));
    }
    g.boxy(v3(wide * 0.62, 1.0, 0.012), v3(wide + 0.04, 1.10, 0.05));
    part(&mut w, "stair-gate", 0, Iso::yaw(gate + v3(-0.02, 0.0, -wide * 0.5), -FRAC_PI_2), g.mesh, Motion::Turn { axis: Vec3::Y, angle: -1.9 }, Drive::Flag("stair-gate"), 0.8, Noise::Iron);
    b.interact(Interact::new("stair-bolted", "Try the stair", Verb::Listen(&["Bolted, on the inside. The stair goes up to the gallery, so somebody must be able to come down."]), gate + v3(-0.10, 1.05, 0.0), 0.45, 2.2).until("stair-gate"));
    b.interact(Interact::new("stair-bolt", "Draw the bolt", Verb::Set("stair-gate"), gate + v3(0.09, 1.05, 0.30), 0.30, 1.5).until("stair-gate"));

    b.portal("warm gate", Iso::yaw(Vec3::ZERO, PI), vestibule::GATE);
    b.portal("laboratory", Iso::yaw(v3(-HX - WALL, 0.0, LAMPS_AT), FRAC_PI_2), LAMP_DOOR);
    b.door("lamp-door-l");
    b.portal("upper door", Iso::yaw(v3(-HX - WALL, GY, UPPER_AT), FRAC_PI_2), UPPER_DOOR);
    b.portal("great door", Iso::yaw(v3(0.0, 0.0, -LONG - END), 0.0), GREAT_DOOR);
    b.door("great-door-l");

    b.opening("back to the vestibule", &[v3(0.0, 0.0, -3.0), v3(0.0, 0.0, -0.4), v3(0.0, 0.0, 2.6)]);
    b.opening("down the middle of the library", &[v3(0.0, 0.0, -2.0), v3(0.0, 0.0, -LONG + 1.5)]);
    b.opening("shaded side of the library", &[v3(-5.9, 0.0, -17.0), v3(-5.9, 0.0, -LONG + 1.5)]);
    b.opening("sunny side of the library", &[v3(5.95, 0.0, -1.5), v3(5.95, 0.0, -LONG + 4.6)]);
    b.opening("the door behind the lamps", &[v3(-1.4, 0.0, LAMPS_AT + 0.2), v3(-7.0, 0.0, LAMPS_AT + 0.1), v3(-HX - 0.5, 0.0, LAMPS_AT), v3(-HX - 3.0, 0.0, LAMPS_AT)]);
    b.opening("the upper door", &[v3(-8.6, GY, UPPER_AT), v3(-HX - 0.5, GY, UPPER_AT), v3(-HX - 2.0, GY, UPPER_AT)]);
    b.opening("left gallery", &[v3(-8.65, GY, -1.0), v3(-8.65, GY, -LONG + 1.6)]);
    b.opening("right gallery", &[v3(8.65, GY, -1.0), v3(8.65, GY, SHORT + 1.0)]);
    b.opening("bridge", &[v3(-8.4, GY, BRIDGE), v3(8.4, GY, BRIDGE)]);
    b.opening("the great door", &[v3(0.0, 0.0, -LONG + 3.0), v3(0.0, 0.0, -LONG - 0.8), v3(0.0, 0.0, -LONG - 3.2)]);
    b.a.spawn = Iso::yaw(v3(0.0, 0.0, -2.2), 0.0);
    b.a.floor = -6.0;
    b.a.triggers.push(Trigger { id: "library", center: v3(0.0, 2.0, -3.0), half: v3(6.0, 4.0, 2.4), text: "Morning, in here, and a cold one. Somebody has lit the candles and left their books open.", checkpoint: true });
    b.a.triggers.push(Trigger { id: "gallery", center: v3(-8.5, GY + 1.0, UPPER_AT), half: v3(1.4, 1.4, 1.6), text: "", checkpoint: true });
    w.echoes.push(Echo { id: "corrow", area: 0, pos: v3(-3.95, 1.25, -24.6), lines: &[
        "\"Miss Corrow. That's four times you've sent for the same chart.\"",
        "\"There were seven on it the first time.\"",
        "\"There are seven on it now.\"",
        "\"Yes. Look at how it's done, though. Six of them are ink.\"",
    ] });
    w.echoes.push(Echo { id: "orrery", area: 0, pos: v3(8.7, GY + 1.3, -24.0), lines: &[
        "\"It goes backwards, Provost.\"",
        "\"It goes. You told me it couldn't be made to go.\"",
        "\"But they'll learn the sky wrong.\"",
        "\"They'll learn it from me.\"",
    ] });
    let (tint, h) = ([0.33, 0.12, 0.09], 0.785);
    let (m, half) = stacks::loose_book(tint);
    w.meshes.push(m);
    let mesh = w.meshes.len() - 1;
    for (i, (x, z)) in [(4.3f32, -10.0f32), (-3.6, -31.0)].into_iter().enumerate() {
        w.bodies.push(BodyDef { id: ["book-1", "book-2"][i], name: "book", area: 0, pose: Iso::yaw(v3(x, h + half.y, z), 0.4), half, mass: 1.6, mesh, sound: Mat::Leather });
    }
    w.areas.push(b.finish());
    w.circles.push(Circle {
        id: "ring-vox",
        area: 0,
        pos: v3(0.0, GY, BRIDGE),
        art: Art::Vox,
        text: "primer-vox",
        thoughts: &[
            "It is quiet the way a room goes quiet when you come into it.",
            "You hum, to hear how big it is. It tells you, a little late.",
            "There are other voices under yours. They have been going round a long time and have worn smooth.",
            "They have left room for one more note. You find it.",
        ],
    });
    w
}
