//! The mason's yard: piers, vaults, windows and mouldings, cut once here and
//! set up wherever a tall room is wanted.

use crate::geo::*;
use crate::level::{Iso, Pane};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub type Tint = [f32; 3];
pub fn shade(t: Tint, k: f32) -> Tint {
    t.map(|c| c * k)
}

/// How sharply every vault in the house comes to its point.
const POINT: f32 = 1.35;

/// Corners along half a pointed arch, from its crown (0, 1) to its springing
/// (1, 0), each with the way out of the arch.
fn ogive(n: usize) -> Vec<(Vec2, Vec2)> {
    let r = (1.0 + POINT * POINT) * 0.5;
    let end = ((r - 1.0) / r).acos();
    (0..=n)
        .map(|i| {
            let a = end * (1.0 - i as f32 / n as f32);
            (v2(r * a.cos() - r + 1.0, r * a.sin() / POINT), v2(a.cos(), a.sin() * POINT))
        })
        .collect()
}

/// Height of a vault above its springing, as a share of its rise, at a share
/// `t` of the way from the crown line to the wall.
pub fn ogive_at(t: f32) -> f32 {
    let r = (1.0 + POINT * POINT) * 0.5;
    let q = t.abs().min(1.0) + r - 1.0;
    (r * r - q * q).max(0.0).sqrt() / POINT
}

/// A moulded rib: a fillet, a hollow either side, and a roll at the edge.
/// x points away from the vault.
pub fn rib_section(w: f32, d: f32) -> Vec<Vec2> {
    let h = w * 0.5;
    let mut p = vec![v2(-0.12, -h), v2(d * 0.22, -h), v2(d * 0.40, -h * 0.62), v2(d * 0.55, -h * 0.42)];
    for i in 0..=6 {
        let a = -2.0 + 4.0 * i as f32 / 6.0;
        p.push(v2(d * 0.78 + a.cos() * d * 0.22, a.sin() * h * 0.46));
    }
    p.extend([v2(d * 0.55, h * 0.42), v2(d * 0.40, h * 0.62), v2(d * 0.22, h), v2(-0.12, h)]);
    p
}

/// A pointed rib from one springing to another.
pub fn rib(g: &mut Geo, a: Vec3, b: Vec3, rise: f32, w: f32, d: f32) {
    let half = ogive(9);
    let at = |s: f32, y: f32| a.lerp(b, 0.5 + 0.5 * s) + Vec3::Y * y * rise;
    let mut path: Vec<Vec3> = half.iter().rev().map(|(p, _)| at(-p.x, p.y)).collect();
    path.extend(half.iter().skip(1).map(|(p, _)| at(p.x, p.y)));
    let e = (b - a).normalize();
    g.sweep(&rib_section(w, d), &path, e.cross(Vec3::Y), false, true);
}

/// One bay of ribbed vault over the box from `lo` to `hi` (x and z).
#[derive(Clone, Copy)]
pub struct Bay {
    pub lo: Vec2,
    pub hi: Vec2,
    pub spring: f32,
    pub rise: f32,
    pub web: (Mat, Tint),
    pub rib: (Mat, Tint),
    /// Width of the diagonal ribs.
    pub w: f32,
}

impl Bay {
    pub fn build(&self, g: &mut Geo) {
        let c = (self.lo + self.hi) * 0.5;
        let h = (self.hi - self.lo) * 0.5;
        let half = ogive(9);
        let n = half.len() - 1;
        g.mat(self.web.0, self.web.1);
        // Four webs, each a pointed barrel cut off along the diagonals.
        for turn in 0..2 {
            let (a, b) = if turn == 0 { (h.x, h.y) } else { (h.y, h.x) };
            let put = |u: f32, y: f32, w: f32| {
                let q = if turn == 0 { v2(u * a, w * b) } else { v2(w * b, u * a) };
                v3(c.x + q.x, self.spring + y * self.rise, c.y + q.y)
            };
            for s in [-1.0f32, 1.0] {
                g.sheet(2 * n, 3, |i, j| {
                    let (k, sx) = if i <= n { (n - i, -1.0f32) } else { (i - n, 1.0) };
                    let (p, o) = half[k];
                    let w = p.x + (1.0 - p.x) * j as f32 / 3.0;
                    let m = v2(-o.x / a * sx, -o.y / self.rise);
                    let nn = if turn == 0 { v3(m.x, m.y, 0.0) } else { v3(0.0, m.y, m.x) };
                    let arc = (k as f32 / n as f32) * (a * a + self.rise * self.rise).sqrt() * 1.08;
                    (put(p.x * sx, p.y, w * s), nn.normalize(), v2(w * s * b, arc))
                });
            }
        }
        g.mat(self.rib.0, self.rib.1);
        let y = self.spring;
        let (l, r) = (self.lo, self.hi);
        rib(g, v3(l.x, y, l.y), v3(r.x, y, r.y), self.rise, self.w, self.w * 1.25);
        rib(g, v3(l.x, y, r.y), v3(r.x, y, l.y), self.rise, self.w, self.w * 1.25);
    }

    /// The carved stone where the ribs meet.
    pub fn boss(&self, g: &mut Geo, r: f32, tint: Tint) {
        let c = (self.lo + self.hi) * 0.5;
        g.at(v3(c.x, self.spring + self.rise - self.w * 1.1, c.y), |g| boss(g, r, tint));
    }
}

/// A round flower of leaves, facing down.
pub fn boss(g: &mut Geo, r: f32, tint: Tint) {
    g.mat(Mat::Gilt, tint);
    g.lathe(&[v2(0.0, -r * 0.55), v2(r * 0.20, -r * 0.50), v2(r * 0.30, -r * 0.34), v2(r * 0.42, -r * 0.30), v2(r * 0.95, -r * 0.18), v2(r, -r * 0.05), v2(r * 0.92, r * 0.3), v2(0.0, r * 0.3)], 20);
    for i in 0..8 {
        g.turn(TAU * i as f32 / 8.0, |g| {
            leaf(g, &[(r * 0.25, -r * 0.30), (r * 0.55, -r * 0.42), (r * 0.90, -r * 0.36), (r * 1.12, -r * 0.16)], r * 0.46, r * 0.07);
        });
    }
}

/// A stiff leaf growing along (outwards, up) points, `w` wide at its widest.
fn leaf(g: &mut Geo, at: &[(f32, f32)], w: f32, t: f32) {
    // Round the points off.
    let n = 7;
    let m = at.len() - 1;
    let path = |i: usize| {
        let u = i as f32 / (n - 1) as f32 * m as f32;
        let k = (u.floor() as usize).min(m - 1);
        let f = u - k as f32;
        let q = |j: isize| at[(k as isize + j).clamp(0, m as isize) as usize];
        let c = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * f + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f + (3.0 * b - a - 3.0 * c + d) * f * f * f);
        let (p0, p1, p2, p3) = (q(-1), q(0), q(1), q(2));
        v3(0.0, c(p0.1, p1.1, p2.1, p3.1), c(p0.0, p1.0, p2.0, p3.0))
    };
    let sec = |i: usize, k: usize| {
        let u = i as f32 / (n - 1) as f32;
        let wide = w * 0.5 * (0.55 + 1.5 * u - 1.75 * u * u).max(0.10);
        let e = [v2(-1.0, 0.1), v2(-0.45, -0.7), v2(0.0, -0.15), v2(0.45, -0.7), v2(1.0, 0.1), v2(0.45, 1.0), v2(0.0, 0.45), v2(-0.45, 1.0)][k];
        v2(e.y * t * (1.15 - 0.75 * u), -e.x * wide)
    };
    // Laid out round its width, which never turns, however far the tip curls
    // over. Laid out round the vertical it would twist where it doubles back.
    g.loft(n, Vec3::X, false, true, 8, path, sec);
}

/// A leaf-carved capital from y to y + h, growing from a shaft of radius `r0`
/// to `r1`, under a moulded slab of `slab` half-widths.
pub fn capital(g: &mut Geo, r0: f32, r1: f32, h: f32, leaves: usize, tint: Tint) {
    g.mat(Mat::Carved, tint);
    g.lathe(&[v2(r0 * 0.9, -h * 0.02), v2(r0 * 1.10, 0.0), v2(r0 * 1.14, h * 0.05), v2(r0 * 1.06, h * 0.10), v2(r0 * 0.98, h * 0.12), v2(r0 * 1.0, h * 0.45), v2(r0 * 0.6 + r1 * 0.4, h * 0.70), v2(r1, h * 0.86), v2(0.0, h * 0.86)], 20);
    for tier in 0..2 {
        let (y, k) = (h * (0.10 + 0.26 * tier as f32), 0.72 + 0.28 * tier as f32);
        for i in 0..leaves {
            let a = TAU * (i as f32 + 0.5 * tier as f32) / leaves as f32;
            let w = TAU * r0 / leaves as f32 * 1.25;
            let out = r0 + (r1 - r0) * k;
            g.at(v3(0.0, y, 0.0), |g| {
                g.turn(a, |g| leaf(g, &[(r0 * 0.98, 0.0), (r0 * 1.06, h * 0.20), (r0 * 0.7 + out * 0.34, h * 0.38), (out * 1.02, h * 0.46), (out * 1.09, h * 0.36), (out * 1.0, h * 0.30)], w, w * 0.13))
            });
        }
    }
}

/// An eight-sided moulded slab.
fn abacus(g: &mut Geo, r: f32, y: f32, h: f32) {
    for (r, y0, y1) in [(r * 0.90, 0.0, 0.35), (r, 0.35, 1.0)] {
        g.prism(&ngon(8, r / (PI / 8.0).cos(), PI / 8.0), y + h * y0, y + h * y1);
    }
}

/// A slender round shaft with a moulded foot and a ring at its waist.
fn shaft(g: &mut Geo, p: Vec2, r: f32, y0: f32, y1: f32, ring: f32, seg: usize) {
    let mut prof = vec![v2(r * 1.7, y0), v2(r * 1.72, y0 + r * 0.35), v2(r * 1.5, y0 + r * 0.65), v2(r * 1.2, y0 + r * 0.8), v2(r * 1.32, y0 + r * 1.1), v2(r * 1.25, y0 + r * 1.35), v2(r, y0 + r * 1.55)];
    if ring > y0 && ring < y1 {
        prof.extend([v2(r, ring - r * 0.8), v2(r * 1.35, ring - r * 0.55), v2(r * 1.45, ring), v2(r * 1.35, ring + r * 0.55), v2(r, ring + r * 0.8)]);
    }
    prof.push(v2(r, y1));
    g.at(v3(p.x, 0.0, p.y), |g| g.lathe(&prof, seg));
}

/// A great pier: a drum with shafts all round it, on a stepped foot, under a
/// carved capital. `r` is its reach at the shafts; the top is at `h`.
pub fn pier(g: &mut Geo, r: f32, h: f32, shafts: usize, tint: Tint) {
    g.mat(Mat::Carved, shade(tint, 0.96));
    g.taper(&ngon(8, r * 1.75, PI / 8.0), 0.0, 0.26, 1.0, Vec2::ZERO);
    g.taper(&ngon(8, r * 1.75, PI / 8.0), 0.26, 0.32, 0.94, Vec2::ZERO);
    g.taper(&ngon(8, r * 1.52, PI / 8.0), 0.32, 0.62, 0.97, Vec2::ZERO);
    let cap = (r * 1.15).min(h * 0.2);
    let neck = h - cap - r * 0.24;
    g.lathe(&[v2(r * 1.30, 0.62), v2(r * 1.32, 0.70), v2(r * 1.20, 0.80), v2(r * 0.98, 0.86), v2(r * 0.80, 0.98), v2(r * 0.80, neck + 0.02)], 24);
    for k in 0..shafts {
        let a = TAU * k as f32 / shafts as f32;
        shaft(g, Vec2::from_angle(a) * r * 0.80, r * 0.20, 0.78, neck + 0.02, 0.78 + (neck - 0.78) * 0.5, 12);
    }
    g.at(v3(0.0, neck, 0.0), |g| capital(g, r * 0.98, r * 1.36, cap, 10, tint));
    g.mat(Mat::Carved, tint);
    abacus(g, r * 1.42, h - r * 0.24 - cap * 0.14, r * 0.24 + cap * 0.14);
}

/// Three shafts climbing a wall that faces +z, from y0 to a small capital that
/// ends at y1.
pub fn respond(g: &mut Geo, y0: f32, y1: f32, r: f32, tint: Tint) {
    g.mat(Mat::Carved, tint);
    let cap = r * 3.0;
    for (x, z, k) in [(-1.55f32, 0.25f32, 0.72f32), (1.55, 0.25, 0.72), (0.0, 0.85, 1.0)] {
        shaft(g, v2(x * r, z * r), r * k, y0, y1 - cap, y0 + (y1 - y0) * 0.55, 12);
        g.at(v3(x * r, y1 - cap, z * r), |g| capital(g, r * k, r * k * 1.7, cap, 6, tint));
        g.mat(Mat::Carved, tint);
    }
    g.bevel(v3(-r * 3.2, y1 - cap * 0.14, -0.05), v3(r * 3.2, y1 + 0.05, r * 2.6), r * 0.2);
}

/// Moulded orders round an arch in a wall that faces +z at height `z`.
pub fn archivolt(g: &mut Geo, o: Hole, z: f32, w: f32, d: f32, seg: usize) {
    let sec = [
        v2(-w, -0.03), v2(-0.015, -0.03), v2(-0.015, d * 0.18), v2(-w * 0.10, d * 0.40), v2(-w * 0.22, d * 0.48), v2(-w * 0.33, d * 0.42),
        v2(-w * 0.42, d * 0.30), v2(-w * 0.50, d * 0.52), v2(-w * 0.60, d * 0.72), v2(-w * 0.72, d * 0.74), v2(-w * 0.80, d * 0.60), v2(-w * 0.84, d), v2(-w, d * 0.92),
    ];
    // Listed the other way about, so that it faces out.
    g.arch_trim(o, z, &sec, seg);
}

fn bar_section(w: f32, d: f32) -> [Vec2; 8] {
    let (h, e) = (w * 0.5, d * 0.5);
    [v2(-h * 0.35, -e), v2(h * 0.35, -e), v2(h, -e * 0.3), v2(h, e * 0.3), v2(h * 0.35, e), v2(-h * 0.35, e), v2(-h, e * 0.3), v2(-h, -e * 0.3)]
}

/// Stone tracery filling an opening in a wall that faces +z: lancets with
/// foiled heads, then as many foiled rounds as will fit above them. Stands
/// around z = 0. Returns where the lancets' middles are.
pub fn tracery(g: &mut Geo, o: Hole, lights: usize, bar: f32, depth: f32, tint: Tint) {
    g.mat(Mat::Carved, tint);
    let sec = bar_section(bar, depth);
    let thin = bar_section(bar * 0.62, depth * 0.62);
    let half = o.w * 0.5;
    let main: Vec<Vec2> = arch_points(o.w, o.spring, o.rise, 40);
    let mut curves: Vec<Vec2> = main.clone();
    let each = (o.w - bar * (lights - 1) as f32) / lights as f32;
    // The lancets stand a little lower than the main arch springs.
    let low = if lights > 1 { o.spring - each * 0.35 } else { o.spring };
    let mut under = vec![];
    for i in 0..lights {
        let x = -half + each * 0.5 + (each + bar) * i as f32;
        if i > 0 {
            let mx = x - (each + bar) * 0.5;
            g.sweep(&sec, &[v3(mx, o.sill - 0.02, 0.0), v3(mx, low + 0.03, 0.0)], Vec3::Z, false, true);
        }
        if lights > 1 {
            let pts = arch_points(each + bar, low, o.rise.max(1.3), 18);
            let p: Vec<Vec3> = pts.iter().map(|p| v3(p.x + x, p.y, 0.0)).collect();
            g.sweep(&sec, &p, Vec3::Z, false, true);
            curves.extend(p.windows(2).flat_map(|w| [w[0], w[0].lerp(w[1], 0.5)]).map(|p| p.truncate()));
            under.push((x, each));
        }
        // A cusp either side of each head.
        let (w, y) = (each, low);
        for s in [-1.0f32, 1.0] {
            let p: Vec<Vec3> = (0..=8)
                .map(|k| {
                    let a = FRAC_PI_2 + s * (0.25 - 2.05 * k as f32 / 8.0);
                    v3(x + s * w * 0.22 + a.cos() * w * 0.26, y + w * 0.12 + a.sin() * w * 0.26, 0.0)
                })
                .collect();
            g.sweep(&thin, &p, Vec3::Z, false, true);
        }
    }
    if lights > 1 {
        let within = |p: Vec2| {
            let above = under.iter().any(|(x, w)| (p.x - x).abs() <= w * 0.5 + bar && p.y > low);
            above && p.y < main.windows(2).find(|w| p.x >= w[0].x && p.x <= w[1].x).map_or(o.spring, |w| w[0].y + (w[1].y - w[0].y) * (p.x - w[0].x) / (w[1].x - w[0].x).max(1e-6))
        };
        let inside_lancet = |p: Vec2| {
            under.iter().any(|(x, w)| {
                let e = (p.x - x).abs() / ((w + bar) * 0.5);
                let r = o.rise.max(1.3);
                let rr = (1.0 + r * r) * 0.5;
                e < 1.0 && p.y < low + ((rr * rr - (e + rr - 1.0).powi(2)).max(0.0)).sqrt() * (w + bar) * 0.5
            })
        };
        let mut rounds: Vec<(Vec2, f32)> = vec![];
        let top = o.top();
        for _ in 0..(1 + 2 * (lights - 1)) {
            let mut best = (Vec2::ZERO, 0.0f32);
            for i in 0..=60 {
                for j in 0..=60 {
                    let p = v2(-half + o.w * i as f32 / 60.0, low + (top - low) * j as f32 / 60.0);
                    if !within(p) || inside_lancet(p) {
                        continue;
                    }
                    let mut d = curves.iter().map(|q| q.distance(p)).fold(f32::MAX, f32::min);
                    for (c, r) in &rounds {
                        d = d.min(c.distance(p) - r);
                    }
                    // The middle is preferred, so the pattern comes out even.
                    let score = d - p.x.abs() * 0.002;
                    if score > best.1 {
                        best = (p, d);
                    }
                }
            }
            let (c, r) = best;
            if r < bar * 1.3 {
                break;
            }
            let pair: &[f32] = if c.x.abs() < o.w * 0.03 { &[0.0] } else { &[1.0, -1.0] };
            for s in pair {
                let c = v2(c.x.abs() * s, c.y);
                rounds.push((c, r));
                foiled(g, c, r, bar, depth);
            }
        }
    }
    // Iron across the lancets, to tie the glass in.
    g.mat(Mat::Iron, [0.20, 0.19, 0.19]);
    let n = ((low - o.sill) / 0.8).round().max(2.0) as usize;
    for k in 1..n {
        let y = o.sill + (low - o.sill) * k as f32 / n as f32;
        g.boxy(v3(-half - 0.02, y - 0.012, -0.012), v3(half + 0.02, y + 0.012, 0.012));
    }
}

/// A round with a flower cut in it.
fn foiled(g: &mut Geo, c: Vec2, r: f32, bar: f32, depth: f32) {
    let ring = |r: f32, n: usize| -> Vec<Vec3> { (0..n).map(|i| (c + Vec2::from_angle(TAU * i as f32 / n as f32) * r).extend(0.0)).collect() };
    g.sweep(&bar_section(bar, depth), &ring(r + bar * 0.05, 28), Vec3::Z, true, false);
    let n = if r > bar * 6.0 { 6 } else { 4 };
    let q = r * if n == 6 { 0.60 } else { 0.50 };
    let s = r - q - bar * 0.15;
    for k in 0..n {
        let a = TAU * k as f32 / n as f32 + FRAC_PI_2;
        let m = c + Vec2::from_angle(a) * q;
        let span = if n == 6 { 1.95 } else { 2.05 };
        let p: Vec<Vec3> = (0..=9).map(|i| (m + Vec2::from_angle(a - span + 2.0 * span * i as f32 / 9.0) * s).extend(0.0)).collect();
        g.sweep(&bar_section(bar * 0.6, depth * 0.6), &p, Vec3::Z, false, true);
    }
}

/// The great wheel: a square opening of half-width `r` filled in round a ring,
/// with petals. Stands around z = 0, middle at the origin.
pub fn rose(g: &mut Geo, r: f32, t: f32, tint: Tint) {
    g.mat(Mat::Ashlar, tint);
    let n = 48;
    let sq = |a: f32| {
        let d = Vec2::from_angle(a);
        d / d.abs().max_element() * r * 1.002
    };
    for i in 0..n {
        let (a, b) = (TAU * i as f32 / n as f32, TAU * (i + 1) as f32 / n as f32);
        let (p, q) = (Vec2::from_angle(a) * r * 0.97, Vec2::from_angle(b) * r * 0.97);
        for s in [-1.0f32, 1.0] {
            let z = s * t * 0.5;
            let [p, q, pp, qq] = [p, q, sq(a), sq(b)].map(|v| v.extend(z));
            if s > 0.0 { g.quad(p, pp, qq, q) } else { g.quad(q, qq, pp, p) }
        }
        g.quad(p.extend(t * 0.5), q.extend(t * 0.5), q.extend(-t * 0.5), p.extend(-t * 0.5));
    }
    g.mat(Mat::Carved, tint);
    let ring = |r: f32, n: usize, z: f32| -> Vec<Vec3> { (0..n).map(|i| (Vec2::from_angle(TAU * i as f32 / n as f32) * r).extend(z)).collect() };
    g.sweep(&[v2(-0.22, -0.02), v2(0.10, -0.02), v2(0.10, 0.10), v2(0.02, 0.20), v2(-0.08, 0.16), v2(-0.14, 0.24), v2(-0.22, 0.20)].map(|p| p * r * 0.42), &ring(r * 0.97, 48, t * 0.5), Vec3::Z, true, false);
    let sec = bar_section(r * 0.045, r * 0.09);
    let thin = bar_section(r * 0.028, r * 0.06);
    g.sweep(&sec, &ring(r * 0.24, 24, 0.0), Vec3::Z, true, false);
    foiled(g, Vec2::ZERO, r * 0.21, r * 0.028, r * 0.06);
    let petals = 12;
    for k in 0..petals {
        let a = TAU * k as f32 / petals as f32;
        let (d, s) = (Vec2::from_angle(a), Vec2::from_angle(a).perp());
        g.sweep(&sec, &[(d * r * 0.24).extend(0.0), (d * r * 0.70).extend(0.0)], Vec3::Z, false, true);
        // Each pair of spokes carries a round-headed light and a circle.
        let mid = Vec2::from_angle(a + PI / petals as f32);
        let (rr, at) = (r * 0.70, r * 0.70 * (PI / petals as f32).sin());
        let c = mid * rr * (PI / petals as f32).cos();
        let p: Vec<Vec3> = (0..=10).map(|i| (c + Vec2::from_angle(a + PI / petals as f32 - FRAC_PI_2 + PI * i as f32 / 10.0) * at).extend(0.0)).collect();
        g.sweep(&sec, &p, Vec3::Z, false, true);
        let p: Vec<Vec3> = (0..=8).map(|i| (c - mid * at * 0.15 + Vec2::from_angle(a + PI / petals as f32 - 2.2 + 4.4 * i as f32 / 8.0) * at * 0.62).extend(0.0)).collect();
        g.sweep(&thin, &p, Vec3::Z, false, true);
        foiled(g, d * r * 0.865 + s * 0.0, r * 0.085, r * 0.022, r * 0.05);
    }
}

/// Glass for openings that all lie in one plane, set `back` behind it. The
/// pattern is measured from the middle of the pane they share.
pub fn glaze(g: &mut Geo, pane: &Pane, openings: &[(Vec2, Hole)]) {
    g.mat(Mat::Glass, [1.0; 3]);
    g.place(pane.pose.p, pane.pose.q, |g| {
        for (at, o) in openings {
            let mut pts = vec![v2(-o.w * 0.5, o.sill), v2(o.w * 0.5, o.sill)];
            let mut top = arch_points(o.w, o.spring, o.rise, 24);
            top.reverse();
            pts.extend(top);
            let c = v2(0.0, (o.sill + o.spring) * 0.5);
            for i in 0..pts.len() {
                let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                g.tri((c + *at).extend(0.0), (a * 1.004 + *at).extend(0.0), (b * 1.004 + *at).extend(0.0));
            }
        }
    });
}

/// Where a wall-hung thing goes: `p` on the wall, facing `n`.
pub fn facing(p: Vec3, n: Vec3) -> Iso {
    Iso::new(p, Quat::from_rotation_y(n.x.atan2(n.z)))
}

/// Chain from `a` to `b`, hanging `sag` below the straight line in the middle.
pub fn chain(g: &mut Geo, a: Vec3, b: Vec3, sag: f32, link: f32) {
    let at = |t: f32| a.lerp(b, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t);
    let len: f32 = (0..32).map(|i| at(i as f32 / 32.0).distance(at((i + 1) as f32 / 32.0))).sum();
    let n = (len / (link * 0.74)).ceil().max(1.0) as usize;
    let r = link * 0.105;
    for i in 0..n {
        let (p, q) = (at(i as f32 / n as f32), at((i + 1) as f32 / n as f32));
        let d = (q - p).normalize();
        let side = d.cross(if d.y.abs() > 0.95 { Vec3::X } else { Vec3::Y }).normalize();
        let up = side.cross(d);
        let (x, z) = if i % 2 == 0 { (side, up) } else { (up, side) };
        let c = (p + q) * 0.5;
        // A long ring: two straights and two rounds.
        let (hl, hw) = (p.distance(q) * 0.5 + r * 1.6 - link * 0.24, link * 0.24);
        let loop_: Vec<Vec3> = (0..12)
            .map(|k| {
                let a = TAU * (k as f32 + 0.5) / 12.0;
                c + d * (a.sin() * hw + a.sin().signum() * hl.max(0.0)) + x * a.cos() * hw
            })
            .collect();
        g.sweep(&ngon(6, r, 0.0), &loop_, z, true, false);
    }
}

/// A brass ring let into the floor, with its ticks and a worn middle.
pub fn learning_ring(g: &mut Geo, r: f32) {
    let flat = |g: &mut Geo, r0: f32, r1: f32, y: f32| g.lathe(&[v2(r1, -0.01), v2(r1, y - 0.002), v2(r1 - 0.003, y), v2(r0 + 0.003, y), v2(r0, y - 0.002), v2(r0, -0.01)], 64);
    g.mat(Mat::Gilt, super::props::BRASS);
    flat(g, r - 0.075, r, 0.010);
    flat(g, r - 0.30, r - 0.275, 0.009);
    for k in 0..24 {
        let a = TAU * k as f32 / 24.0;
        let l = if k % 6 == 0 { 0.17 } else { 0.08 };
        g.turn(a, |g| g.boxy(v3(-0.007, -0.01, r - 0.075 - l), v3(0.007, 0.009, r - 0.07)));
    }
    for k in 0..4 {
        g.turn(TAU * k as f32 / 4.0, |g| g.taper(&[v2(0.05, -(r - 0.31)), v2(0.0, -(r - 0.46)), v2(-0.05, -(r - 0.31))], -0.01, 0.009, 1.0, Vec2::ZERO));
    }
}

/// What a hanging is made of, and its gold edge.
#[derive(Clone, Copy)]
pub struct Weave {
    pub mat: Mat,
    pub tint: Tint,
    pub trim: Tint,
}

/// Cloth of half-width `w` and half-height `h` with a pattern on both sides,
/// hung in shallow folds, facing +z about its middle. Its foot stirs.
pub fn hanging(w: f32, h: f32, folds: f32, cloth: Weave) -> Mesh {
    let mut g = Geo::default();
    let (nu, nv) = (((w * 14.0) as usize).max(10), ((h * 5.0) as usize).max(6));
    let deep = 0.045;
    let wave = move |x: f32, t: f32| ((x / w * folds * PI).sin() * 0.7 + (x / w * folds * 1.7 * PI + 1.0).sin() * 0.3) * deep * (0.25 + 0.75 * t);
    for s in [1.0f32, -1.0] {
        for (band, mat, tint) in [(false, cloth.mat, cloth.tint), (true, Mat::Gilt, cloth.trim)] {
            g.mat(mat, tint);
            let spans: &[(f32, f32, f32, f32)] = if band { &[(-1.0, 1.0, -1.0, -0.965), (-1.0, 1.0, 0.975, 1.0)] } else { &[(-1.0, 1.0, -0.965, 0.975)] };
            for (x0, x1, y0, y1) in spans {
                let nv = if band { 1 } else { nv };
                for j in 0..nv {
                    for i in 0..nu {
                        let c = |i: usize, j: usize| {
                            let (x, y) = ((x0 + (x1 - x0) * i as f32 / nu as f32) * w, (y0 + (y1 - y0) * j as f32 / nv as f32) * h);
                            let t = 0.5 - 0.5 * y / h;
                            let e = 0.01;
                            let slope = (wave(x + e, t) - wave(x - e, t)) / (2.0 * e);
                            (v3(x, y, wave(x, t) + s * 0.006), v3(-slope, 0.0, 1.0).normalize() * s, v2(x * s, -y), t)
                        };
                        let q = [c(i, j), c(i + 1, j), c(i + 1, j + 1), c(i, j + 1)];
                        let k: Vec<u32> = q
                            .iter()
                            .map(|(p, n, uv, t)| {
                                g.sway = 0.35 * t * t;
                                g.vert(*p, *n, *uv)
                            })
                            .collect();
                        if s > 0.0 {
                            g.index3(k[0], k[1], k[2]);
                            g.index3(k[0], k[2], k[3]);
                        } else {
                            g.index3(k[0], k[2], k[1]);
                            g.index3(k[0], k[3], k[2]);
                        }
                    }
                }
            }
        }
    }
    g.mesh
}

/// A sheet of the same size with nothing on it, to bump into.
pub fn hanging_hull(w: f32, h: f32) -> Mesh {
    let mut g = Geo::new(Mat::Cloth);
    g.boxy(v3(-w, -h, -0.05), v3(w, h, 0.05));
    g.mesh
}

/// The pole a cloth hangs from, with brackets back to the wall.
pub fn pole(g: &mut Geo, w: f32, back: f32) {
    g.mat(Mat::Iron, [0.26, 0.24, 0.23]);
    g.bar(v3(-w - 0.16, 0.0, 0.0), v3(w + 0.16, 0.0, 0.0), 0.022, 0.022, 10);
    for s in [-1.0f32, 1.0] {
        g.at(v3(s * (w + 0.18), 0.0, 0.0), |g| g.with(Affine3A::from_scale(Vec3::splat(0.045)), |g| super::figures::ball(g, 10)));
        g.bar(v3(s * w * 0.92, 0.0, 0.0), v3(s * w * 0.92, -0.05, -back - 0.02), 0.014, 0.018, 6);
    }
}
