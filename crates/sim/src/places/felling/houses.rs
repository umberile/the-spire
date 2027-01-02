//! Timber houses: oak frames, limewash, tile roofs, and upper floors that lean
//! out for a better view of the street.

use crate::geo::*;
use crate::places::figures::ball;
use crate::places::gothic::{shade, Tint};
use crate::rng::Rng;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::PI;

pub const LIME: Tint = [0.86, 0.79, 0.64];
pub const BEAM: Tint = [0.25, 0.185, 0.125];
pub const TILE: Tint = [0.60, 0.315, 0.205];

/// One storey of a timbered wall in the x-y plane, facing +z, its panels at
/// z = 0 and its posts proud of them. Openings are left clear of studs.
pub fn timbered(g: &mut Geo, x0: f32, x1: f32, y0: f32, y1: f32, t: f32, holes: &[Hole], lime: Tint, seed: u64) {
    let mut r = Rng::new(seed);
    g.mat(Mat::Plaster, lime);
    g.at(v3(0.0, 0.0, -t * 0.5), |g| g.front(x0, x1, y0, y1, t, holes));
    // No two carpenters set a frame quite alike, so no two houses side by side
    // have their timbers in one plane.
    let set = 0.0019 * (seed % 5) as f32;
    g.at(v3(0.0, set * 0.5, set), |g| frame(g, &mut r, x0, x1, y0, y1, holes));
}

fn frame(g: &mut Geo, r: &mut Rng, x0: f32, x1: f32, y0: f32, y1: f32, holes: &[Hole]) {
    let beam = |g: &mut Geo, r: &mut Rng, a: Vec3, c: Vec3, wide: f32| {
        g.mat(Mat::Wood, shade(BEAM, r.range(0.85, 1.2)));
        let d = c - a;
        let q = Quat::from_rotation_arc(Vec3::Y, d.normalize());
        g.place(a, q, |g| g.bevel(v3(-wide * 0.5, 0.0, -0.05), v3(wide * 0.5, d.length(), 0.035), 0.008));
    };
    let clear = |x: f32, y: f32| holes.iter().all(|o| (x - o.x).abs() > o.w * 0.5 + 0.02 || y < o.sill - 0.02 || y > o.top() + 0.02);
    // Sill, head and corner posts.
    for y in [y0 + 0.09, y1 - 0.09] {
        let mut x = x0;
        let mut from = None;
        while x <= x1 + 1e-3 {
            let ok = clear(x, y);
            if ok && from.is_none() {
                from = Some(x);
            }
            if !ok || x + 0.05 > x1 {
                if let Some(f) = from.take() {
                    let e = if ok { x1 } else { x - 0.05 };
                    if e - f > 0.1 {
                        g.mat(Mat::Wood, shade(BEAM, r.range(0.9, 1.15)));
                        g.bevel(v3(f - 0.003, y - 0.093, -0.05), v3(e + 0.003, y + 0.093, 0.042), 0.008);
                    }
                }
            }
            x += 0.05;
        }
    }
    let n = ((x1 - x0) / 0.95).round().max(1.0) as usize;
    let xs: Vec<f32> = (0..=n).map(|k| x0 + 0.08 + (x1 - x0 - 0.16) * k as f32 / n as f32).collect();
    for (k, &x) in xs.iter().enumerate() {
        // A post is cut where a window interrupts it.
        let mut spans = vec![(y0 + 0.17, y1 - 0.17)];
        for o in holes.iter().filter(|o| (x - o.x).abs() < o.w * 0.5 + 0.10) {
            spans = spans.iter().flat_map(|&(a, b)| [(a, b.min(o.sill - 0.10)), (a.max(o.top() + 0.10), b)]).filter(|s| s.1 - s.0 > 0.15).collect();
        }
        for (a, b) in spans {
            beam(g, r, v3(x, a, 0.0), v3(x, b, 0.0), if k == 0 || k == n { 0.20 } else { 0.14 });
        }
    }
    // Posts and a rail round every opening.
    for o in holes {
        for s in [-1.0f32, 1.0] {
            beam(g, r, v3(o.x + s * (o.w * 0.5 + 0.064), (o.sill - 0.08).max(y0), 0.002), v3(o.x + s * (o.w * 0.5 + 0.064), (o.top() + 0.12).min(y1), 0.002), 0.12);
        }
        g.mat(Mat::Wood, BEAM);
        g.bevel(v3(o.x - o.w * 0.5 - 0.12, o.top() - 0.004, -0.05), v3(o.x + o.w * 0.5 + 0.12, o.top() + 0.13, 0.046), 0.008);
        if o.sill > y0 + 0.2 {
            g.bevel(v3(o.x - o.w * 0.5 - 0.14, o.sill - 0.11, -0.05), v3(o.x + o.w * 0.5 + 0.14, o.sill + 0.004, 0.080), 0.010);
        }
    }
    // Curved braces in some of the outer panels.
    for (a, b, up) in [(xs[0], xs[1.min(n)], true), (xs[n], xs[n - 1], true)] {
        let (ya, yb) = (y0 + 0.2, y1 - 0.2);
        let mid = (a + b) * 0.5;
        if n > 2 && up && clear(mid, (ya + yb) * 0.5) && clear(b, ya + 0.1) {
            let bow = |t: f32| v3(a + (b - a) * t, yb - (yb - ya) * t.powf(1.5), 0.0);
            for i in 0..5 {
                let back = Vec3::Z * -0.0016 * (i + 2) as f32;
                beam(g, r, bow(i as f32 / 5.0) + back, bow((i + 1) as f32 / 5.0) + back, 0.13);
            }
        }
    }
}

/// A tiled roof whose ridge runs along x, from eaves at `y`, `d` deep, with a
/// ridge `up` above them. It hangs over by `over`.
pub fn roof(g: &mut Geo, x0: f32, x1: f32, z0: f32, z1: f32, y: f32, up: f32, over: f32, tile: Tint, seed: u64) {
    let mut r = Rng::new(seed);
    let first = g.mesh.verts.len();
    // Nor are any two side by side of a height, by the thickness of a line.
    let y = y - 0.0029 * (seed % 2) as f32;
    let mid = (z0 + z1) * 0.5;
    let half = (z1 - z0) * 0.5;
    let (a, b) = (x0 - over, x1 + over);
    let slope = up / half;
    for s in [-1.0f32, 1.0] {
        let eave = v3(0.0, y - over * slope, mid + s * (half + over));
        let ridge = v3(0.0, y + up, mid);
        let l = eave.distance(ridge);
        let n = (l / 0.24).round() as usize;
        let down = (eave - ridge) / l;
        let out = v3(0.0, half, s * up).normalize();
        // Boards under it.
        g.mat(Mat::Wood, shade(BEAM, 0.75));
        let (p, q) = (ridge - out * 0.10, eave - out * 0.10);
        let f = |x: f32, p: Vec3| p.with_x(x);
        if s > 0.0 { g.quad(f(a, p), f(b, p), f(b, q), f(a, q)) } else { g.quad(f(b, p), f(a, p), f(a, q), f(b, q)) }
        // And over them, for what might be seen between two tiles.
        let (p, q) = (ridge - out * 0.016, eave - out * 0.016);
        if s > 0.0 { g.quad(f(b, p), f(a, p), f(a, q), f(b, q)) } else { g.quad(f(a, p), f(b, p), f(b, q), f(a, q)) }
        let q = eave - out * 0.10;
        // And one along the ends of the rafters, up to the last of the tiles.
        let (p, q) = (q, eave + down * 0.047 - out * 0.008);
        if s > 0.0 { g.quad(f(a, p), f(b, p), f(b, q), f(a, q)) } else { g.quad(f(b, p), f(a, p), f(a, q), f(b, q)) }
        // Courses of tiles, each tipped a little over the one below.
        let wide = 0.17;
        for k in 0..n {
            let top = ridge + down * l * k as f32 / n as f32;
            let foot = ridge + down * (l * (k + 1) as f32 / n as f32 + 0.05);
            let m = ((b - a) / 1.36).ceil() as usize;
            for j in 0..m {
                let (xa, xb) = (a + (b - a) * j as f32 / m as f32, a + (b - a) * (j + 1) as f32 / m as f32);
                g.mat(Mat::Tile, shade(tile, r.range(0.78, 1.16)));
                let lift = out * (0.022 + 0.004 * r.int(4) as f32);
                let (p, q) = (top - out * 0.012, foot + lift);
                let c = [f(xa, p), f(xb, p), f(xb, q), f(xa, q)];
                if s > 0.0 { g.quad(c[3], c[2], c[1], c[0]) } else { g.quad(c[2], c[3], c[0], c[1]) }
                let (p, q) = (foot + lift, foot - out * 0.012);
                let c = [f(xa, p), f(xb, p), f(xb, q), f(xa, q)];
                if s > 0.0 { g.quad(c[3], c[2], c[1], c[0]) } else { g.quad(c[2], c[3], c[0], c[1]) }
                // Joints between the tiles of a run.
                g.mat(Mat::Tile, shade(tile, 0.40));
                let mut x = xa + wide * ((k % 2) as f32 * 0.5 + 0.5);
                while x < xb - 0.02 {
                    let (p, q) = (top + down * 0.03 + out * 0.004 + lift * 0.2, foot + lift + out * 0.002);
                    let c = [f(x - 0.004, p), f(x + 0.004, p), f(x + 0.004, q), f(x - 0.004, q)];
                    if s > 0.0 { g.quad(c[3], c[2], c[1], c[0]) } else { g.quad(c[2], c[3], c[0], c[1]) }
                    x += wide;
                }
            }
        }
        // Bargeboards up the gables, and a gutter's worth of shadow.
        g.mat(Mat::Wood, BEAM);
        for x in [a, b] {
            let q = Quat::from_rotation_arc(Vec3::Y, -down);
            g.place(eave.with_x(x) - out * 0.09, q, |g| g.bevel(v3(-0.03, -0.02, -0.10), v3(0.03, l + 0.02, 0.10), 0.008));
        }
    }
    g.mat(Mat::Tile, shade(tile, 0.85));
    let n = ((b - a) / 0.42).round() as usize;
    for k in 0..n {
        let (xa, xb) = (a + (b - a) * k as f32 / n as f32, a + (b - a) * (k + 1) as f32 / n as f32 + 0.02);
        g.loft(2, Vec3::Y, false, true, 9, |i| v3(if i == 0 { xa } else { xb }, y + up - 0.035, mid), |i, k| { let t = PI * k as f32 / 8.0; v2(0.125 * t.cos(), 0.115 * t.sin()) * if i == 0 { 1.0 } else { 1.06 } });
    }
    // Clay, and not glazed: with a sheen on it a low sun turns it to white grit.
    for v in &mut g.mesh.verts[first..] {
        v.mat |= DULL;
    }
}

/// The triangle at the end of a roof, facing +z, over a wall `w` wide.
pub fn gable(g: &mut Geo, w: f32, y: f32, up: f32, lime: Tint) {
    g.mat(Mat::Plaster, lime);
    let h = w * 0.5;
    g.tri(v3(-h, y, 0.0), v3(h, y, 0.0), v3(0.0, y + up, 0.0));
    g.mat(Mat::Wood, BEAM);
    g.bevel(v3(-0.08, y, -0.05), v3(0.08, y + up - 0.08, 0.04), 0.008);
    for s in [-1.0f32, 1.0] {
        let t = 0.52;
        let (a, b) = (v3(0.0, y + 0.16, 0.0), v3(s * h * t, y + up * (1.0 - t) - 0.06, 0.0));
        let d = b - a;
        g.place(a, Quat::from_rotation_arc(Vec3::Y, d.normalize()), |g| g.bevel(v3(-0.07, 0.0, -0.05), v3(0.07, d.length(), 0.03), 0.008));
    }
    g.bevel(v3(-h, y - 0.09, -0.05), v3(h, y + 0.09, 0.046), 0.008);
}

/// A small-paned window in an opening of a wall `t` thick whose face is z = 0.
/// Dark behind unless `lit`.
pub fn casement(g: &mut Geo, o: Hole, t: f32, lit: Option<Tint>) {
    let (l, r) = (o.x - o.w * 0.5, o.x + o.w * 0.5);
    let z = -t * 0.55;
    match lit {
        Some(c) => g.mat(Mat::Glow, c),
        None => g.mat(Mat::Slate, [0.10, 0.12, 0.13]),
    };
    g.quad(v3(l, o.sill, z), v3(r, o.sill, z), v3(r, o.spring, z), v3(l, o.spring, z));
    g.mat(Mat::Wood, [0.62, 0.56, 0.44]);
    let n = (o.w / 0.55).round().max(1.0) as usize;
    for k in 0..=n {
        let x = l + (r - l) * k as f32 / n as f32;
        let w = if k == 0 || k == n { 0.035 } else { 0.028 };
        g.bevel(v3((x - w).max(l), o.sill, z - 0.01), v3((x + w).min(r), o.spring, z + 0.05), 0.005);
    }
    for y in [o.sill, o.spring - 0.05] {
        g.bevel(v3(l, y, z - 0.01), v3(r, y + 0.05, z + 0.05), 0.005);
    }
    g.mat(Mat::Slate, [0.30, 0.31, 0.32]);
    let m = ((o.spring - o.sill) / 0.21).round() as usize;
    for k in 1..m {
        let y = o.sill + (o.spring - o.sill) * k as f32 / m as f32;
        g.boxy(v3(l + 0.02, y - 0.006, z), v3(r - 0.02, y + 0.006, z + 0.014));
    }
    for k in 0..n * 3 {
        if k % 3 != 0 {
            let x = l + (r - l) * k as f32 / (n * 3) as f32;
            g.boxy(v3(x - 0.005, o.sill + 0.03, z), v3(x + 0.005, o.spring - 0.03, z + 0.013));
        }
    }
}

/// The way through a gatehouse, and how high its floor above is.
pub const GATE: Hole = Hole { x: 0.0, w: 2.7, sill: 0.0, spring: 3.0, rise: 0.0 };
pub const DEEP: f32 = 2.2;

/// A room over a gate: middle of the way through at the origin, the wall it
/// stands in along x. The same from both sides.
pub fn gatehouse(g: &mut Geo, lit: Option<Tint>) {
    let (hw, hd, y0, y1) = (2.75, DEEP * 0.5, 3.30, 5.55);
    for s in [-1.0f32, 1.0] {
        // Posts and curved brackets.
        for z in [-1.0f32, 1.0] {
            g.mat(Mat::Carved, [0.74, 0.68, 0.56]);
            g.bevel(v3(s * 1.62 - 0.20, -0.3, z * (hd - 0.24) - 0.20), v3(s * 1.62 + 0.20, 0.42, z * (hd - 0.24) + 0.20), 0.02);
            g.mat(Mat::Wood, BEAM);
            g.bevel(v3(s * 1.62 - 0.13, 0.41, z * (hd - 0.24) - 0.13), v3(s * 1.62 + 0.13, 3.06, z * (hd - 0.24) + 0.13), 0.012);
            let bow: Vec<Vec3> = (0..=8).map(|i| { let a = PI * 0.5 * i as f32 / 8.0; v3(s * (1.60 - 0.88 * (1.0 - a.cos())), 2.06 + 0.98 * a.sin(), z * (hd - 0.24)) }).collect();
            g.sweep(&[v2(-0.06, -0.07), v2(0.06, -0.07), v2(0.06, 0.07), v2(-0.06, 0.07)], &bow, Vec3::Z, false, true);
        }
        g.mat(Mat::Wood, BEAM);
        g.bevel(v3(s * 2.55 - 0.13, 3.04, -hd - 0.12), v3(s * 2.55 + 0.13, y0, hd + 0.12), 0.012);
        g.bevel(v3(s * 1.05 - 0.10, 3.10, -hd - 0.10), v3(s * 1.05 + 0.10, y0, hd + 0.10), 0.012);
    }
    g.mat(Mat::Wood, shade(BEAM, 0.9));
    for z in [-hd - 0.02, hd + 0.02] {
        g.bevel(v3(-hw - 0.05, 3.02, z - 0.11), v3(hw + 0.05, y0 + 0.02, z + 0.11), 0.012);
    }
    g.mat(Mat::Wood, [0.40, 0.32, 0.22]);
    g.boxy(v3(-hw, y0 - 0.024, -hd), v3(hw, y0 + 0.05, hd));
    let win = Hole { x: 0.0, w: 1.65, sill: 4.15, spring: 5.10, rise: 0.0 };
    for k in 0..2 {
        g.place(Vec3::ZERO, Quat::from_rotation_y(PI * k as f32), |g| {
            g.at(v3(0.0, 0.0, hd + 0.04), |g| {
                timbered(g, -hw, hw, y0, y1, 0.16, &[win], LIME, 5 + k as u64);
                casement(g, win, 0.16, lit);
            });
        });
        g.place(Vec3::ZERO, Quat::from_rotation_y(PI * 0.5 + PI * k as f32), |g| {
            g.at(v3(0.0, 0.0, hw), |g| {
                timbered(g, -hd - 0.04, hd + 0.04, y0, y1, 0.16, &[], LIME, 9 + k as u64);
                g.at(Vec3::ZERO, |g| gable(g, 2.0 * hd + 0.08, y1, 1.75, LIME));
            });
        });
    }
    roof(g, -hw, hw, -hd - 0.04, hd + 0.04, y1, 1.80, 0.34, TILE, 21);
    // Somebody's idea of a finishing touch.
    g.mat(Mat::Slate, [0.33, 0.35, 0.37]);
    for s in [-1.0f32, 1.0] {
        g.at(v3(s * (hw + 0.30), y1 + 1.86, 0.0), |g| {
            g.bar(Vec3::ZERO, Vec3::Y * 0.42, 0.035, 0.018, 7);
            g.at(Vec3::Y * 0.46, |g| g.with(Affine3A::from_scale(Vec3::splat(0.075)), |g| ball(g, 10)));
        });
    }
}

/// A plank door in an opening, shut, with its knob and a letter-slot.
pub fn door(g: &mut Geo, o: Hole, t: f32, paint: Tint) {
    let (l, r, z) = (o.x - o.w * 0.5, o.x + o.w * 0.5, -t * 0.45);
    g.mat(Mat::Wood, paint);
    let n = (o.w / 0.17).round() as usize;
    for k in 0..n {
        let (a, b) = (l + (r - l) * k as f32 / n as f32, l + (r - l) * (k + 1) as f32 / n as f32);
        g.bevel(v3(a + 0.002, o.sill, z - 0.04), v3(b - 0.002, o.spring, z + 0.01), 0.006);
    }
    g.mat(Mat::Iron, [0.22, 0.22, 0.21]);
    for y in [0.35f32, o.spring - o.sill - 0.35] {
        g.bevel(v3(l + 0.02, o.sill + y - 0.03, z), v3(l + (r - l) * 0.7, o.sill + y + 0.03, z + 0.018), 0.003);
    }
    crate::places::exchange::town::knob(g, v3(r - 0.12, o.sill + 1.04, z + 0.01));
}

pub struct House {
    pub w: f32,
    pub d: f32,
    /// Ends of the roof to the street, instead of its side.
    pub gabled: bool,
    pub shop: bool,
    pub door: f32,
    pub paint: Tint,
    pub lime: Tint,
    pub tile: Tint,
    pub seed: u64,
    /// The door is a real one, and somebody else hangs it.
    pub open: bool,
}

pub const DOOR: Hole = Hole { x: 0.0, w: 1.12, sill: 0.16, spring: 2.24, rise: 0.0 };
pub const LOW: f32 = 2.75;
pub const HIGH: f32 = 5.35;
pub const JETTY: f32 = 0.42;
pub const T: f32 = 0.18;

impl House {
    /// The openings of the front, low and high.
    pub fn holes(&self) -> (Vec<Hole>, Vec<Hole>) {
        let mut low = vec![Hole { x: self.door, ..DOOR }];
        let side = if self.door > 0.0 { -1.0 } else { 1.0 };
        let room = self.w * 0.5 - 0.5 - (self.door * side + 0.9);
        if self.shop {
            low.push(Hole { x: side * (self.w * 0.5 - 0.55 - room * 0.5), w: room.min(3.3), sill: 0.86, spring: 2.22, rise: 0.0 });
        } else {
            for k in 0..(room / 2.2).floor().max(1.0) as usize {
                low.push(Hole { x: side * (self.w * 0.5 - 1.25 - 2.1 * k as f32), w: 1.15, sill: 1.05, spring: 2.15, rise: 0.0 });
            }
        }
        let n = (self.w / 2.7).floor() as usize;
        let high = (0..n).map(|k| Hole { x: self.w * ((k as f32 + 0.5) / n as f32 - 0.5), w: 1.15, sill: 3.75, spring: 4.80, rise: 0.0 }).collect();
        (low, high)
    }
    pub fn ridge(&self) -> f32 {
        let half = if self.gabled { self.w } else { self.d + JETTY } * 0.5;
        half * 0.98
    }

    /// Everything but the lights in the windows. Its front is z = 0, looking
    /// at +z, and it goes back from there.
    pub fn build(&self, g: &mut Geo) {
        let (low, high) = self.holes();
        let h = self.w * 0.5;
        g.mat(Mat::Ashlar, [0.62, 0.57, 0.48]);
        // The plinth, broken for the door.
        let (l, r) = (self.door - DOOR.w * 0.5, self.door + DOOR.w * 0.5);
        for (a, b) in [(-h - 0.05, l - 0.006), (r + 0.006, h + 0.05)] {
            g.boxy(v3(a, -0.4, -0.35), v3(b, 0.42, 0.06));
        }
        g.boxy(v3(-h - 0.05, -0.4, -self.d - 0.05), v3(-h + 0.3, 0.42, -0.35));
        g.boxy(v3(h - 0.3, -0.4, -self.d - 0.05), v3(h + 0.05, 0.42, -0.35));
        g.mat(Mat::Carved, [0.80, 0.74, 0.62]);
        g.bevel(v3(l - 0.12, -0.3, -T - 0.10), v3(r + 0.12, 0.164, 0.34), 0.015);
        timbered(g, -h, h, 0.40, LOW, T, &low, self.lime, self.seed);
        for (k, o) in low.iter().enumerate().skip(1) {
            casement(g, *o, T, None);
            let _ = k;
        }
        if !self.open {
            door(g, low[0], T, self.paint);
        }
        g.mat(Mat::Plaster, shade(self.lime, 0.9));
        // Sides and back, a skin each.
        for (y0, y1, z0) in [(0.40, LOW + 0.1, 0.0), (LOW + 0.1, HIGH, JETTY)] {
            for s in [-1.0f32, 1.0] {
                g.place(v3(s * h, 0.0, 0.0), Quat::from_rotation_y(s * PI * 0.5), |g| {
                    // Its end a hair behind the front, and not in line with next door's.
                    let e = 0.004 + 0.0017 * (self.seed % 5) as f32;
                    let (a, b) = if s > 0.0 { (-z0 + e, self.d) } else { (-self.d, z0 - e) };
                    timbered(g, a, b, y0, y1, T, &[], shade(self.lime, 0.95), self.seed + 3);
                });
            }
            g.mat(Mat::Plaster, shade(self.lime, 0.9));
            let z = -self.d - 0.006;
            g.quad(v3(h, y0, z), v3(-h, y0, z), v3(-h, y1, z), v3(h, y1, z));
        }
        // The floor above looks out over the one below, on the ends of its joists.
        g.mat(Mat::Wood, shade(BEAM, 0.6));
        g.boxy(v3(-h + 0.01, LOW - 0.14, -T + 0.01), v3(h - 0.01, LOW + 0.34, -0.03));
        g.mat(Mat::Wood, shade(BEAM, 1.05));
        let n = (self.w / 0.62).round() as usize;
        for k in 0..=n {
            let x = -h + 0.10 + (self.w - 0.2) * k as f32 / n as f32;
            g.bevel(v3(x - 0.075, LOW - 0.10, -0.3), v3(x + 0.075, LOW + 0.08, JETTY + 0.07), 0.012);
        }
        g.quad(v3(-h, LOW + 0.079, 0.0), v3(h, LOW + 0.079, 0.0), v3(h, LOW + 0.079, JETTY), v3(-h, LOW + 0.079, JETTY));
        g.bevel(v3(-h - 0.03, LOW + 0.08, JETTY - 0.20), v3(h + 0.03, LOW + 0.30, JETTY + 0.06), 0.012);
        g.at(v3(0.0, 0.0, JETTY), |g| {
            timbered(g, -h, h, LOW + 0.1, HIGH, T, &high, self.lime, self.seed + 1);
            for o in &high {
                casement(g, *o, T, None);
            }
        });
        let up = self.ridge();
        if self.gabled {
            g.at(v3(0.0, 0.0, JETTY), |g| gable(g, self.w, HIGH, up, self.lime));
            g.place(v3(0.0, 0.0, -self.d), Quat::from_rotation_y(PI), |g| gable(g, self.w, HIGH, up, self.lime));
            g.with(Affine3A::from_rotation_y(PI * 0.5), |g| roof(g, -JETTY, self.d, -h, h, HIGH, up, 0.38, self.tile, self.seed + 5));
        } else {
            for s in [-1.0f32, 1.0] {
                g.place(v3(s * h, 0.0, (JETTY - self.d) * 0.5), Quat::from_rotation_y(s * PI * 0.5), |g| gable(g, self.d + JETTY, HIGH, up, self.lime));
            }
            roof(g, -h, h, -self.d, JETTY, HIGH, up, 0.38, self.tile, self.seed + 5);
        }
        // A chimney, with a pot.
        let c = v3(h * 0.55 * if self.seed % 2 == 0 { 1.0 } else { -1.0 }, 0.0, -self.d * 0.62);
        g.mat(Mat::Brick, [1.0, 0.95, 0.90]);
        let top = HIGH + up + 0.9;
        g.boxy(v3(c.x - 0.36, HIGH - 0.2, c.z - 0.28), v3(c.x + 0.36, top, c.z + 0.28));
        g.mat(Mat::Carved, [0.74, 0.62, 0.50]);
        g.bevel(v3(c.x - 0.43, top - 0.02, c.z - 0.35), v3(c.x + 0.43, top + 0.12, c.z + 0.35), 0.02);
        g.mat(Mat::Tile, [0.72, 0.42, 0.28]);
        for x in [-0.17f32, 0.17] {
            g.at(v3(c.x + x, top + 0.11, c.z), |g| g.lathe(&[v2(0.12, 0.0), v2(0.10, 0.10), v2(0.10, 0.34), v2(0.13, 0.38), v2(0.12, 0.42), v2(0.08, 0.42), v2(0.08, 0.30)], 12));
        }
    }

    /// Its windows as they are with somebody at home, a finger in front of the glass.
    pub fn lights(&self, g: &mut Geo, r: &mut Rng) {
        let (low, high) = self.holes();
        for (o, z) in low.iter().skip(1).map(|o| (o, 0.0)).chain(high.iter().map(|o| (o, JETTY))) {
            if r.chance(0.72) {
                let k = r.range(0.55, 1.15);
                g.mat(Mat::Glow, [0.155 * k, 0.088 * k, 0.032 * k]);
                let z = z - T * 0.55 + 0.004;
                g.quad(v3(o.x - o.w * 0.5, o.sill, z), v3(o.x + o.w * 0.5, o.sill, z), v3(o.x + o.w * 0.5, o.spring, z), v3(o.x - o.w * 0.5, o.spring, z));
            }
        }
    }
}
