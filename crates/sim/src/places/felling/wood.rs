//! The wood itself: how the ground lies, the beeches, and leaves by the
//! thousand, on the boughs and off them.

use crate::geo::*;
use crate::level::*;
use crate::places::ascent::fern;
use crate::places::cliff::stand_out;
use crate::places::figures::boulder;
use crate::places::gothic::{shade, Tint};
use crate::rng::{fbm2, mix, noise2, smooth, Rng};
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// What the trees have turned, from gold to russet.
pub const TURNED: [Tint; 4] = [[0.90, 0.52, 0.10], [0.80, 0.34, 0.065], [0.66, 0.22, 0.045], [0.94, 0.64, 0.18]];
/// How deep the cut is, and where its middle runs.
pub const DEEP: f32 = 12.0;
pub fn cut(x: f32) -> f32 {
    let off = (x.abs() - 15.0).max(0.0);
    -5.0 + 0.9 * (x * 0.13).sin() - x.signum() * 0.010 * off * off
}
/// Where the lane comes in.
pub fn lane(z: f32) -> f32 {
    1.9 * ((z - 17.0) * 0.105).sin()
}
/// The floor of the court, which is lower than the bank.
pub const COURT: f32 = -0.9;
/// The wall of cordwood between them.
pub const WALL: f32 = -15.6;

/// How far a spot is from where one can walk, on this side and on the other.
pub fn outside(p: Vec2) -> f32 {
    let q = v2(p.x, p.y - 10.5) / v2(12.0, 11.5);
    let glade = (q.length() - 1.0) * 11.0;
    let way = if p.y > 14.0 { ((p.x - lane(p.y)).abs() - 1.9).max(p.y - 44.0) } else { f32::MAX };
    let far = { let q = (v2(p.x, p.y + 25.5).abs() - v2(8.6, 12.0)).max(Vec2::ZERO); q.length() - 2.6 };
    glade.min(way).min(far)
}

/// How far the lip of the cut is from its middle.
pub const EDGE: f32 = 6.1;

/// The height of the ground.
pub fn lie(x: f32, z: f32) -> f32 {
    let p = v2(x, z);
    let d = outside(p);
    let base = COURT * smooth(-14.9, -17.5, z);
    // The banks, and the wood on top of them.
    let bank = 3.5 * smooth(0.0, 2.3, d) + (d - 2.0).max(0.0).min(40.0) * 0.045 + 1.1 * fbm2(p * 0.055, 41, 3) * smooth(1.5, 8.0, d);
    // North of the court it all goes downhill, and a long way.
    // Higher all round, so that the wood has no end to it, but for the view.
    let n = (-44.5 - z).max(0.0);
    let aside = smooth(8.0, 30.0, (x - 2.0).abs() - 12.0 - 0.42 * n);
    let bank = bank + 24.0 * smooth(38.0, 92.0, d) * if z < -44.5 { aside } else { 1.0 } - 0.40 * n * (1.0 - aside * smooth(20.0, 60.0, n));
    let h = base * (1.0 - smooth(0.0, 2.0, d)) + bank + 0.05 * noise2(p * 0.55, 42);
    let t = (z - cut(x)).abs();
    let rough = noise2(p * v2(0.5, 0.35), 43);
    mix(h, -DEEP - 0.9 + 0.5 * noise2(p * 0.4, 45), smooth(EDGE + 1.02, EDGE - 0.45, t + 0.10 * rough) * smooth(84.0, 72.0, x.abs()))
}

/// A piece of ground, for a wood to grow on.
#[derive(Clone, Copy)]
pub struct Lay {
    /// How high it is.
    pub lie: fn(f32, f32) -> f32,
    /// How far a spot is from where one can walk.
    pub outside: fn(Vec2) -> f32,
    /// Where nothing grows and nothing lies.
    pub bare: fn(Vec2) -> bool,
    /// Where it is rock, given which way it faces.
    pub rock: fn(Vec2, Vec3) -> bool,
}

/// The clearing's.
pub const GLADE: Lay = Lay {
    lie,
    outside,
    bare: |p| (p.y - cut(p.x)).abs() < EDGE + 0.9,
    rock: |p, n| (p.y - cut(p.x)).abs() < EDGE && n.y < 0.74,
};

/// Stretches of a grid: from, to, and how fine.
pub type Fine<'a> = &'a [(f32, f32, f32)];

impl Lay {
    pub fn on(&self, x: f32, z: f32) -> Vec3 {
        v3(x, (self.lie)(x, z), z)
    }
    pub fn up(&self, x: f32, z: f32) -> Vec3 {
        let lie = self.lie;
        v3(lie(x - 0.25, z) - lie(x + 0.25, z), 0.5, lie(x, z - 0.25) - lie(x, z + 0.25)).normalize()
    }

    /// The ground, fine where anybody can get near it, and out to `lo` and `hi`.
    pub fn land(&self, g: &mut Geo, xs: Fine, zs: Fine, lo: Vec2, hi: Vec2) {
        let (lie, up) = (self.lie, |x: f32, z: f32| self.up(x, z));
        let lines = |fine: &[(f32, f32, f32)], lo: f32, hi: f32| {
            let mut v = vec![];
            for &(a, b, s) in fine {
                let n = ((b - a) / s).round() as usize;
                v.extend((0..n).map(|i| a + (b - a) * i as f32 / n as f32));
            }
            v.push(fine.last().unwrap().1);
            let (mut a, mut b, mut s) = (v[0], *v.last().unwrap(), 1.2);
            while a > lo || b < hi {
                (a, b, s) = (a - s, b + s, s * 1.17);
                if a > lo - s { v.insert(0, a) }
                if b < hi + s { v.push(b) }
            }
            v
        };
        let (xs, zs) = (lines(xs, lo.x, hi.x), lines(zs, lo.y, hi.y));
        for x in xs.windows(2) {
            for z in zs.windows(2) {
                let m = v2((x[0] + x[1]) * 0.5, (z[0] + z[1]) * 0.5);
                let n = up(m.x, m.y);
                let cliff = (self.rock)(m, n);
                let (mat, dye) = if cliff { (Mat::Cliff, [0.8; 3]) } else { (Mat::Litter, [1.0; 3]) };
                g.mat(mat, dye);
                let first = g.mesh.verts.len();
                let q = [(x[0], z[1]), (x[1], z[1]), (x[1], z[0]), (x[0], z[0])].map(|(x, z)| {
                    if mat == Mat::Litter {
                        let steep = smooth(0.80, 0.45, up(x, z).y);
                        let k = (1.42 + 0.50 * fbm2(v2(x, z) * 0.16, 46, 3)) * mix(1.0, 0.62, steep);
                        let gold = smooth(-0.35, 0.45, noise2(v2(x, z) * 0.13, 47)) * (1.0 - steep);
                        // Leaves do not lie on a bank that steep: it is earth, in streaks.
                        let y = lie(x, z);
                        let k = k * mix(1.0, 0.78 + 0.34 * noise2(v2((x + z) * 0.35, y * 2.3), 48), steep);
                        g.tint = [k * mix(1.0, 0.66, steep), k * mix(mix(1.02, 1.62, gold), 0.96, steep), k * mix(mix(0.94, 1.22, gold), 1.05, steep)];
                    }
                    g.vert(v3(x, lie(x, z), z), up(x, z), v2(x, z))
                });
                if n.y < 0.9 {
                    g.mesh.verts[first..].iter_mut().for_each(|v| v.mat |= FROM_SIDES);
                }
                g.index3(q[0], q[1], q[2]);
                g.index3(q[0], q[2], q[3]);
            }
        }
    }
}

/// The clearing's ground.
pub fn land(g: &mut Geo) {
    GLADE.land(g, &[(-82.0, -44.0, 1.35), (-44.0, -15.0, 0.97), (-15.0, 15.0, 0.62), (15.0, 44.0, 0.97), (44.0, 82.0, 1.35)], &[(-43.0, -18.0, 0.8), (-18.0, -13.1, 0.5), (-13.1, -11.5, 0.36), (-11.5, 2.9, 0.36), (2.9, 47.0, 0.72)], v2(-120.0, -150.0), v2(120.0, 120.0));
}

/// Somewhere a stream has cut its way down through rock, across a wood.
#[derive(Clone, Copy)]
pub struct Ravine {
    pub mid: fn(f32) -> f32,
    /// How far its lip is from its middle.
    pub edge: f32,
    /// How high the bottom of it is.
    pub bed: f32,
    pub seed: i32,
}

/// The clearing's.
pub const CUT: Ravine = Ravine { mid: cut, edge: EDGE, bed: -DEEP, seed: 70 };

pub fn sides(g: &mut Geo) {
    banks(g, &CUT, lie);
}

/// The two sides of it: beds of rock with leaves lying on their ledges, and a
/// stream at the bottom that is not going anywhere either.
pub fn banks(g: &mut Geo, c: &Ravine, lie: fn(f32, f32) -> f32) {
    let (cut, edge, bed) = (c.mid, c.edge, c.bed);
    let (nx, ny) = (286usize, if bed < -DEEP - 1.0 || lie(0.0, cut(0.0) + edge + 2.0) - bed > 15.0 { 54usize } else { 34 });
    for s in [-1.0f32, 1.0] {
        let at = |i: usize, j: usize| {
            let x = -80.0 + 160.0 * i as f32 / nx as f32;
            let lip = cut(x) + s * (edge + 0.55);
            // The ground is coarse out there, and lies lower than it says.
            let top = lie(x, lip + s * 0.75) - 0.5 * smooth(42.0, 54.0, x.abs());
            let v = j as f32 / ny as f32;
            if j == ny {
                return v3(x, top - 0.42, lip + s * 0.95);
            }
            let y = mix(bed - 0.6, top + 0.04, v.min(1.0));
            // Half the size the valley's are: this is a small river.
            let out = stand_out(v3(x, y, lip) * 1.7, x * 1.7 + 90.0 * s, 0.0, c.seed + s as i32) * 0.62;
            // Nowhere so far in that the earth behind it shows.
            let out = out.max(-0.22);
            let foot = 1.9 * (1.0 - v).powf(1.6);
            let round = smooth(0.90, 1.0, v) * 0.45;
            v3(x, y, lip - s * (0.25 + out + foot - round + 0.02 * (x.abs() - 15.0).max(0.0)))
        };
        for i in 0..nx {
            for j in 0..ny {
                let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                let n = (q[1] - q[0]).cross(q[3] - q[0]).normalize_or(Vec3::Y);
                let n = if n.dot(v3(0.0, 0.3, -s)) < 0.0 { -n } else { n };
                let norm = |i: usize, j: usize| {
                    let (a, b) = (at(i.max(1) - 1, j.min(ny - 1)), at((i + 1).min(nx), j.min(ny - 1)));
                    let (c, d) = (at(i, j.max(1) - 1), at(i, (j + 1).min(ny - 1)));
                    let m = (b - a).cross(d - c).normalize_or(n);
                    let m = if m.dot(n) < 0.0 { -m } else { m };
                    (m + n * 0.8).normalize()
                };
                let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
                let v: [u32; 4] = std::array::from_fn(|k| {
                    let (p, n) = (q[k], norm(c[k].0, c[k].1));
                    let damp = smooth(bed + 7.0, bed + 0.5, p.y);
                    let k = (1.05 + 0.30 * noise2(v2(p.x * 0.4, p.y * 1.5), 50)) * mix(1.0, 0.55, damp);
                    g.mat(Mat::Cliff, [k, k * mix(0.97, 1.06, damp), k * 0.95]);
                    g.open = mix(1.0, 0.42, smooth(bed + 11.0, bed + 1.0, p.y));
                    g.vert(p, n, v2(p.x, p.z))
                });
                let o = if (q[1] - q[0]).cross(q[3] - q[0]).dot(n) > 0.0 { [0, 1, 2, 3] } else { [0, 3, 2, 1] };
                g.index3(v[o[0]], v[o[1]], v[o[2]]);
                g.index3(v[o[0]], v[o[2]], v[o[3]]);
                v.iter().for_each(|&i| g.mesh.verts[i as usize].mat |= FROM_SIDES);
            }
        }
    }
    g.open = 0.5;
    let mut r = Rng::new(56);
    for i in 0..40 {
        let x = r.range(-26.0, 26.0);
        let p = v3(x, bed + 0.1, cut(x) + r.s() * 3.0);
        let m = boulder(560 + i % 5);
        g.place(p, Quat::from_rotation_y(r.f() * TAU), |g| g.with(Affine3A::from_scale(Vec3::splat(r.range(0.7, 2.2))), |g| g.add(&m)));
    }
    g.open = 1.0;
    // What has come to rest on the ledges.
    g.mat(Mat::Grass, [1.0; 3]);
    let rock: Vec<[Vertex; 3]> = g.mesh.idx.chunks_exact(3).map(|t| [0, 1, 2].map(|k| g.mesh.verts[t[k] as usize])).filter(|v| v[0].mat & 0xff == Mat::Cliff as u32 && v.iter().all(|v| v.n().y > 0.52) && v[0].p().x.abs() < 24.0).collect();
    for v in rock {
        for _ in 0..7 {
            let (a, b) = (r.f(), r.f());
            let (a, b) = if a + b > 1.0 { (1.0 - a, 1.0 - b) } else { (a, b) };
            let p = v[0].p() + (v[1].p() - v[0].p()) * a + (v[2].p() - v[0].p()) * b;
            g.tint = dye(&mut r);
            let n = (v[0].n() * 1.4 + about(&mut r)).normalize();
            fallen(g, p + n * 0.01, n, about(&mut r), r.range(0.09, 0.14));
        }
    }
}

pub fn stream(g: &mut Geo) {
    brook(g, &CUT);
}
pub fn brook(g: &mut Geo, c: &Ravine) {
    let (cut, y) = (c.mid, c.bed + 0.28);
    g.mat(Mat::Glow, [1.0; 3]);
    let first = g.mesh.verts.len();
    for i in 0..76 {
        let (a, b) = (-76.0 + 2.0 * i as f32, -74.0 + 2.0 * i as f32);
        g.quad(v3(a, y, cut(a) + 4.6), v3(b, y, cut(b) + 4.6), v3(b, y, cut(b) - 4.6), v3(a, y, cut(a) - 4.6));
    }
    g.mesh.verts[first..].iter_mut().for_each(|v| v.mat |= STILL);
}

impl Lay {
    /// Roots, where a tree has been left standing on the edge of a bank.
    pub fn roots(&self, g: &mut Geo, all: &[Stood]) {
        let (lie, outside) = (self.lie, self.outside);
        for s in all.iter().filter(|s| s.sort < 3 && outside(s.at) < 8.5) {
            let mut r = Rng::new((s.turn * 1e5) as u64 + 9);
            for _ in 0..9 {
                let (mut p, mut a) = (s.at, r.f() * TAU);
                let to = outside(p + Vec2::from_angle(a) * 0.5) - outside(p);
                // Downhill, mostly.
                if to > 0.1 && outside(s.at) > 3.0 && r.f() < 0.75 {
                    a += PI;
                }
                p += Vec2::from_angle(a) * KINDS[s.sort].r * s.size;
                let n = 9 + r.int(7);
                let w = KINDS[s.sort].r * r.range(0.16, 0.30);
                let mut line = vec![];
                for i in 0..=n {
                    let t = i as f32 / n as f32;
                    // In and out of the ground as it goes.
                    line.push(v3(p.x, lie(p.x, p.y) + w * (0.35 - 1.3 * t * t) + 0.06 * (t * 11.0 + s.turn).sin(), p.y));
                    a += r.s() * 0.42;
                    p += Vec2::from_angle(a) * 0.34;
                }
                g.mat(Mat::Beech, [0.72, 0.68, 0.62]);
                g.loft(n + 1, Vec3::Y, false, false, 7, |i| line[i], |i, k| Vec2::from_angle(TAU * k as f32 / 7.0) * w * (1.0 - 0.72 * i as f32 / n as f32));
            }
        }
    }

    /// Bracken, gone over, between two corners. Its own meshes if it is the first.
    pub fn bracken(&self, w: &mut World, area: usize, (lo, hi): (Vec2, Vec2), most: usize, keep: &dyn Fn(Vec2) -> bool) {
        let (lie, outside) = (self.lie, self.outside);
        let first = w.meshes.len();
        for mut m in [fern(5, 10, 10), fern(6, 7, 5)] {
            let mut r = Rng::new(74);
            for v in &mut m.verts {
                let k = v.color[1] as f32 / 255.0 * r.range(0.9, 1.1);
                v.color[..3].copy_from_slice(&[2.2f32, 1.12, 0.20].map(|c| (k * c * 255.0).min(255.0) as u8));
                v.normal[3] = 0;
            }
            w.meshes.push(m);
        }
        let mut r = Rng::new(75);
        let mut inst = vec![];
        for _ in 0..26000 {
            let p = v2(r.range(lo.x, hi.x), r.range(lo.y, hi.y));
            let d = outside(p);
            // In beds, up on the banks, and a little way down them.
            let bed = noise2(p * 0.17, 57) + 0.35 * noise2(p * 0.6, 58);
            if d < 0.5 || d > 20.0 || bed < if d < 2.6 { -0.12 } else { -0.10 } || (self.bare)(p) || !keep(p) {
                continue;
            }
            let n = self.up(p.x, p.y);
            inst.push([v3(p.x, lie(p.x, p.y) - 0.05, p.y).extend(r.f() * TAU), glam::Vec4::new(r.range(0.55, 1.25), n.x * 0.5 + r.s() * 0.1, n.z * 0.5 + r.s() * 0.1, r.range(0.7, 1.2))]);
            if inst.len() >= most {
                break;
            }
        }
        w.areas[area].scatter.push(Scatter { name: "bracken", mesh: first, inst, range: 62.0, far: Some((first + 1, 13.0)), dense: true });
    }
}

/// The clearing's, which also hangs over the edge of the cut.
pub fn bracken(w: &mut World, area: usize, keep: &dyn Fn(Vec2) -> bool) {
    GLADE.bracken(w, area, (v2(-34.0, -62.0), v2(34.0, 60.0)), 6500, keep);
    let mut r = Rng::new(76);
    let inst = &mut w.areas[area].scatter.last_mut().unwrap().inst;
    for i in 0..230 {
        let (x, s) = (-40.0 + 80.0 * (i / 2) as f32 / 115.0 + r.s() * 0.25, if i % 2 == 0 { 1.0 } else { -1.0 });
        let z = cut(x) + s * (EDGE + r.range(0.15, 0.55));
        if x.abs() < 2.9 || noise2(v2(x, z) * 0.35, 60) < -0.25 {
            continue;
        }
        inst.push([v3(x, lie(x, cut(x) + s * (EDGE + 1.3)) - 0.06, z).extend(r.f() * TAU), glam::Vec4::new(r.range(0.45, 0.85), r.s() * 0.15, -s * 0.35, r.range(0.8, 1.2))]);
    }
}

/// One dry leaf, seen from both sides, folded a little down its middle.
pub fn fallen(g: &mut Geo, at: Vec3, n: Vec3, along: Vec3, l: f32) {
    let along = (along - n * along.dot(n)).normalize_or(n.any_orthonormal_vector());
    let side = n.cross(along);
    // Down the middle, and out to the edge: so far along, so far out, so far up.
    let p = |u: f32, v: f32| at + (along * u + side * v + n * (v.abs() * 0.42 + 0.16 * u * u)) * l;
    for s in [1.0f32, -1.0] {
        for e in [1.0f32, -1.0] {
            let nn = (n - side * e * 0.42).normalize() * s;
            let i = [(0.0f32, 0.0f32), (0.28, 0.24), (0.62, 0.26), (1.0, 0.0)].map(|(u, v)| g.vert(p(u, v * e), nn, v2(v * e, u) * l));
            let c = if s * e > 0.0 { [0, 3, 2, 1] } else { [0, 1, 2, 3] };
            g.index3(i[c[0]], i[c[1]], i[c[2]]);
            g.index3(i[c[0]], i[c[2]], i[c[3]]);
        }
    }
}

/// Dye for one leaf that is not on a tree any more.
pub fn dye(r: &mut Rng) -> Tint {
    let t = TURNED[[0, 0, 1, 1, 2, 3][r.int(6)]];
    shade(t, r.range(0.42, 0.70))
}

pub fn about(r: &mut Rng) -> Vec3 {
    v3(r.s(), r.s(), r.s()).normalize_or(Vec3::Y)
}

/// How one sort of beech grows.
#[derive(Clone, Copy)]
pub struct Beech {
    pub h: f32,
    pub r: f32,
    /// Where its crown starts, how wide that gets, and how many limbs hold it up.
    pub foot: f32,
    pub wide: f32,
    pub limbs: usize,
    /// How many boughs hang off each metre of side branch, and how long they are.
    pub thick: f32,
    pub long: f32,
    pub turned: usize,
    pub seed: u64,
}

pub const KINDS: [Beech; 4] = [
    Beech { h: 31.0, r: 0.60, foot: 12.5, wide: 7.4, limbs: 22, thick: 7.0, long: 1.35, turned: 1, seed: 5101 },
    Beech { h: 27.0, r: 0.46, foot: 10.0, wide: 6.2, limbs: 20, thick: 7.2, long: 1.25, turned: 0, seed: 5102 },
    Beech { h: 33.0, r: 0.74, foot: 14.5, wide: 8.0, limbs: 23, thick: 6.4, long: 1.40, turned: 2, seed: 5103 },
    Beech { h: 6.4, r: 0.085, foot: 1.5, wide: 2.3, limbs: 13, thick: 9.0, long: 0.72, turned: 3, seed: 5104 },
];

type Limb = (Vec3, Vec3, Vec3, f32);
fn on(l: &Limb, t: f32) -> Vec3 {
    l.0 * (1.0 - t) * (1.0 - t) + l.1 * 2.0 * t * (1.0 - t) + l.2 * t * t
}

impl Beech {
    /// Its trunk's middle and how thick it is, so far up.
    pub fn bole(&self, y: f32) -> (Vec3, f32) {
        let t = (y / self.h).clamp(0.0, 1.0);
        let s = self.seed as f32;
        let bend = self.h * 0.011;
        (v3((t * 3.9 + s).sin() * t, 0.0, (t * 3.1 - s).cos() * t) * bend + Vec3::Y * y, self.r * (1.0 - t.powf(1.25)).max(0.02) * 0.94 + 0.012)
    }

    fn arms(&self) -> Vec<Limb> {
        let mut r = Rng::new(self.seed);
        (0..self.limbs).map(|k| {
            let f = (k as f32 + 0.6 * r.f()) / self.limbs as f32;
            let y = mix(self.foot, self.h * 0.93, f.powf(0.9));
            let a = k as f32 * 2.399 + r.s() * 0.35;
            let out = v3(a.cos(), 0.0, a.sin());
            let t = (y - self.foot) / (self.h - self.foot);
            // Out as far as there is light, and up before out.
            let reach = self.wide * (PI * (0.22 + 0.78 * t)).sin().max(0.12).powf(0.7) * r.range(0.78, 1.12);
            let (from, thick) = self.bole(y);
            (from, from + out * reach * 0.42 + Vec3::Y * reach * r.range(0.34, 0.60), from + out * reach + Vec3::Y * reach * r.range(0.30, 0.55), thick * mix(0.40, 0.55, t))
        }).collect()
    }

    /// What is wood of it. `bole`: with its trunk.
    pub fn wood(&self, g: &mut Geo, fine: bool, bole: bool, clear: &dyn Fn(Vec3) -> bool) {
        g.mat(Mat::Beech, [1.0; 3]);
        let big = self.h > 10.0;
        if bole {
            let (n, seg) = if fine { (16, if big { 22 } else { 7 }) } else { (6, if big { 9 } else { 4 }) };
            let ys: Vec<f32> = (0..=n).map(|i| { let t = i as f32 / n as f32; -0.5 + (self.h * 0.97 + 0.5) * t * mix(t, 1.0, 0.42) }).collect();
            g.loft(ys.len(), Vec3::X, false, false, seg, |i| self.bole(ys[i].max(0.0)).0.with_y(ys[i]), |i, k| {
                let (y, a) = (ys[i].max(0.0), TAU * k as f32 / seg as f32);
                let foot = (-y / (self.r * 1.5)).exp() * (0.25 + 0.85 * (0.5 + 0.5 * (a * 5.0 + self.seed as f32).cos()).powf(1.6));
                Vec2::from_angle(a) * (self.bole(y).1 + self.r * foot) * (1.0 + 0.035 * (a * 3.0 + y * 0.35).sin())
            });
        }
        for l in self.arms().into_iter().filter(|l| [0.5, 0.75, 1.0].iter().all(|&t| clear(on(l, t)))) {
            let (n, seg) = if fine { (7, if big { 7 } else { 4 }) } else { (3, 3) };
            g.loft(n + 1, Vec3::Y, false, false, seg, |i| on(&l, i as f32 / n as f32), |i, k| Vec2::from_angle(TAU * k as f32 / seg as f32) * l.3 * (1.0 - 0.88 * i as f32 / n as f32));
            if fine {
                for (a, b) in self.sides(&l).into_iter().filter(|s| clear(s.1)) {
                    g.bar(a, b, l.3 * 0.26, l.3 * 0.05, 3);
                }
            }
        }
    }

    /// Branches off a limb, by turns to either side and all in one plane.
    fn sides(&self, l: &Limb) -> Vec<(Vec3, Vec3)> {
        let n = if self.h > 10.0 { 8 } else { 5 };
        let long = l.0.distance(l.2);
        (0..n).map(|j| {
            let t = 0.28 + 0.66 * (j as f32 + 0.5) / n as f32;
            let p = on(l, t);
            let d = (on(l, (t + 0.05).min(1.0)) - on(l, t - 0.05)).normalize_or(Vec3::Y);
            let side = d.cross(Vec3::Y).normalize_or(Vec3::X) * if j % 2 == 0 { 1.0 } else { -1.0 };
            (p, p + (d * 0.62 + side * 0.80 + Vec3::Y * 0.04) * long * mix(0.46, 0.20, t))
        }).collect()
    }

    /// Its leaves, which a beech holds out flat, one floor above another.
    /// Nothing hangs where `clear` says not.
    pub fn leaves(&self, clear: &dyn Fn(Vec3) -> bool) -> Foliage {
        let mut r = Rng::new(self.seed + 7);
        let mut g = Foliage::default();
        let heart = v3(0.0, mix(self.foot, self.h, 0.42), 0.0);
        for (k, l) in self.arms().iter().enumerate().filter(|(_, l)| [0.5, 0.75, 1.0].iter().all(|&t| clear(on(l, t)))) {
            let turned = TURNED[(self.turned + (k * 7 % 5 == 0) as usize + (k * 11 % 9 == 0) as usize * 2) % 4];
            let tone = r.range(0.80, 1.14);
            let mut lines = self.sides(l);
            lines.push((on(l, 0.35), on(l, 1.0)));
            for (a, b) in lines {
                let way = b - a;
                let n = (way.length() * self.thick).max(5.0) as usize;
                for j in 0..n {
                    let t = (j as f32 + r.f()) / n as f32;
                    let p = a.lerp(b, 0.10 + 0.95 * t) + v3(r.s() * 0.25, r.s() * 0.30 - 0.05, r.s() * 0.25) * self.long;
                    let flat = way.with_y(0.0).normalize_or(Vec3::X);
                    let side = flat.cross(Vec3::Y) * if j % 2 == 0 { 1.0 } else { -1.0 };
                    let along = (flat * r.range(0.5, 1.1) + side * r.range(0.2, 1.0) + Vec3::Y * r.range(-0.42, 0.10)).normalize();
                    let size = self.long * r.range(0.72, 1.22);
                    if !clear(p) || !clear(p + along * size) {
                        continue;
                    }
                    let out = (p - heart).normalize_or(Vec3::Y);
                    let high = smooth(self.foot, self.h, p.y);
                    g.open = (0.42 + 0.30 * high + 0.22 * out.length() * smooth(0.3, 1.0, v2(p.x, p.z).length() / self.wide)).clamp(0.3, 1.0);
                    let c = tone * r.range(0.80, 1.16) * mix(0.80, 1.06, high);
                    g.tint = [turned[0] * c, turned[1] * c * r.range(0.86, 1.18), turned[2] * c];
                    g.hang(p - along * size * 0.4, along, (Vec3::Y + about(&mut r) * 0.42).normalize(), (Vec3::Y * 0.75 + out * 0.6).normalize(), size, 0.10, Leaf::BOUGH + [0, 1, 1][r.int(3)]);
                }
            }
        }
        g
    }
}

/// The sorts of it in the world, each made once.
pub struct Wood {
    wood: [[usize; 2]; 4],
    leaves: [(usize, usize); 4],
}

pub fn wood(w: &mut World) -> Wood {
    let mut all = Wood { wood: [[0; 2]; 4], leaves: [(0, 0); 4] };
    for (i, k) in KINDS.iter().enumerate() {
        for (j, fine) in [true, false].into_iter().enumerate() {
            let mut g = Geo::default();
            k.wood(&mut g, fine, true, &|_| true);
            w.meshes.push(g.mesh);
            all.wood[i][j] = w.meshes.len() - 1;
        }
        all.leaves[i] = w.grow(k.leaves(&|_| true), k.seed);
    }
    all
}

#[derive(Clone, Copy, Debug)]
pub struct Stood {
    pub at: Vec2,
    pub sort: usize,
    pub turn: f32,
    pub size: f32,
    pub tone: f32,
}

/// Where the view is, on the far side: nothing is left standing in it.
pub fn view(p: Vec2) -> bool {
    let n = -40.0 - p.y;
    n > 0.0 && (p.x - (2.0 + 0.02 * n)).abs() < 12.0 + 0.42 * n
}

/// Where everything stands in the clearing.
pub fn stand() -> Vec<Stood> {
    GLADE.stand(vec![
        // The one the rope goes back to, and its neighbours in the glade.
        Stood { at: v2(6.6, 13.4), sort: 2, turn: 0.4, size: 1.0, tone: 1.0 },
        Stood { at: v2(-8.6, 15.4), sort: 0, turn: 2.0, size: 1.05, tone: 0.95 },
        Stood { at: v2(-7.4, 5.2), sort: 1, turn: 4.0, size: 1.0, tone: 1.08 },
    ], (151, 64), v2(0.0, -2.0), 92.0, 5150, &|p| (p.y - cut(p.x)).abs() < 8.2 || view(p))
}

impl Lay {
    /// Where everything stands: these, and then so many big and so many small,
    /// within `far` of `mid`, but nowhere that is `not` for trees.
    pub fn stand(&self, mut all: Vec<Stood>, (big, little): (usize, usize), mid: Vec2, far: f32, seed: u64, not: &dyn Fn(Vec2) -> bool) -> Vec<Stood> {
        let outside = self.outside;
        let mut r = Rng::new(seed);
        for _ in 0..9000 {
            let small = all.len() >= big;
            if all.len() >= big + little {
                break;
            }
            let p = Vec2::from_angle(r.f() * TAU) * far * r.f().powf(0.62) + mid;
            let d = outside(p);
            let sort = if small { 3 } else { r.int(3) };
            let room = if small { 1.6 } else { 2.9 };
            if d < if small { 2.6 } else { 2.9 } || not(p) || small && d > 26.0 {
                continue;
            }
            if all.iter().any(|s| s.at.distance(p) < room + if s.sort == 3 { 1.2 } else { 2.9 }) {
                continue;
            }
            all.push(Stood { at: p, sort, turn: r.f() * TAU, size: r.range(0.86, 1.12), tone: r.range(0.84, 1.14) });
        }
        all
    }

    /// Where a trunk goes into the ground: where that is lowest all round it, far
    /// off, so that none shows its underside on a slope. Nobody gets near those.
    fn foot(&self, p: Vec2) -> f32 {
        let (lie, outside) = (self.lie, self.outside);
        let far = smooth(12.0, 18.0, outside(p));
        let low = (0..8).map(|i| p + Vec2::from_angle(TAU * i as f32 / 8.0) * 2.2).map(|q| lie(q.x, q.y)).fold(f32::MAX, f32::min);
        mix(lie(p.x, p.y), low - 0.5 * smooth(44.0, 60.0, p.length()), far)
    }

    /// Something to walk into, inside the trunks that can be got at.
    pub fn trunks(&self, g: &mut Geo, all: &[Stood], tall: &dyn Fn(usize) -> f32) {
        for (i, s) in all.iter().enumerate().filter(|(_, s)| (self.outside)(s.at) < 16.0) {
            let k = &KINDS[s.sort];
            g.mat(Mat::Beech, [1.0; 3]);
            g.cylinder(v3(s.at.x, (self.lie)(s.at.x, s.at.y) - 0.3, s.at.y), k.r * s.size * 0.92, tall(i), 10);
        }
    }
}

impl Wood {
    pub fn plant(&self, lay: &Lay, w: &mut World, area: usize, all: &[Stood]) {
        let foot = |p| lay.foot(p);
        for (sort, name) in ["beeches", "slim beeches", "old beeches", "young beeches"].into_iter().enumerate() {
            let inst = all.iter().filter(|s| s.sort == sort).map(|s| (Iso::yaw(v3(s.at.x, foot(s.at) - 0.12, s.at.y), s.turn), s.size, s.tone)).collect();
            w.areas[area].groves.push(Grove { name, wood: Some(self.wood[sort]), bare: 42.0, leaves: self.leaves[sort], reach: if sort == 3 { 14.0 } else { 27.0 }, inst, on: None });
        }
    }
}

/// A cut end: the grain goes round, dark at the heart and next to the bark.
/// `rim` is listed anticlockwise as it is looked at.
pub fn sawn(g: &mut Geo, mid: Vec3, rim: &[Vec3], seed: u64) {
    let mut q = Rng::new(seed + 31);
    let m = rim.len();
    let n = (rim[0] - mid).cross(rim[m / 4] - mid).normalize();
    let r = rim[0].distance(mid);
    let pale = shade([1.10, 0.86, 0.60], q.range(0.84, 1.04));
    let (cut, heart) = (v2(q.f() * 3.0, q.f() * 3.0), (rim[q.int(m)] - mid) * 0.12);
    let fs = [0.0f32, 0.07, 0.20, 0.36, 0.53, 0.71, 0.90, 1.0];
    let shades = [0.55f32, 0.66, 0.86, 0.95, 1.0, 1.0, 0.95, 0.62];
    for i in 0..fs.len() - 1 {
        for k in 0..m {
            let c = [(k, i), (k + 1, i), (k + 1, i + 1), (k, i + 1)].map(|(k, i)| {
                // A ring is a little darker on one side of where it stops.
                let s = shades[i];
                g.mat(Mat::Wood, [pale[0] * s, pale[1] * s * s.sqrt(), pale[2] * s * s]);
                let at = (mid + heart * (1.0 - fs[i])).lerp(rim[k % m], fs[i]);
                g.vert(at, n, cut + v2(fs[i] * r * 1.1, k as f32 * 0.13 / m as f32))
            });
            g.index3(c[0], c[3], c[2]);
            g.index3(c[0], c[2], c[1]);
        }
    }
}

/// A length of trunk, lying along z from `a` to `b`, sawn at both ends.
pub fn billet(g: &mut Geo, r: f32, a: f32, b: f32, seed: u64) {
    let m = 18;
    let lobe = |k: usize| { let t = TAU * (k % m) as f32 / m as f32; r * (1.0 + 0.04 * (t * 2.0 + seed as f32).cos() + 0.02 * (t * 3.0).sin()) };
    let at = |k: usize, z: f32| { let t = TAU * (k % m) as f32 / m as f32; v3(t.cos(), t.sin(), 0.0) * lobe(k) + Vec3::Z * z };
    g.mat(Mat::Beech, [0.95; 3]);
    g.loft(4, Vec3::Y, false, false, m, |i| Vec3::Z * mix(a, b, i as f32 / 3.0), |_, k| Vec2::from_angle(TAU * k as f32 / m as f32) * lobe(m + m / 2 - k));
    sawn(g, Vec3::Z * b, &(0..m).map(|k| at(k, b)).collect::<Vec<_>>(), seed);
    sawn(g, Vec3::Z * a, &(0..m).rev().map(|k| at(k, a)).collect::<Vec<_>>(), seed + 1);
}

/// What has been cut already: a pale top with its rings, a hinge of splinters
/// along one side, and roots.
pub fn stump(g: &mut Geo, at: Vec3, r: f32, h: f32, seed: u64) {
    let mut q = Rng::new(seed);
    let turn = q.f() * TAU;
    g.at(at, |g| g.turn(turn, |g| {
        g.mat(Mat::Beech, [0.92, 0.92, 0.90]);
        let ys = [-0.9f32, 0.0, 0.10, h * 0.5, h];
        g.loft(5, Vec3::X, false, false, 20, |i| Vec3::Y * ys[i], |i, k| {
            let a = TAU * k as f32 / 20.0;
            let foot = (-ys[i].max(0.0) / (r * 0.45)).exp() * (0.15 + 0.60 * (0.5 + 0.5 * (a * 5.0).cos()).powi(2));
            Vec2::from_angle(a) * r * (1.0 + foot)
        });
        g.mat(Mat::Wood, [1.02, 0.84, 0.60]);
        // As wide as the trunk is there, and a hair over it.
        let rim = |k: usize| { let a = TAU * (k % 20) as f32 / 20.0; v3(a.cos(), 0.0, -a.sin()) * r * (1.0 + (-h / (r * 0.45)).exp() * (0.15 + 0.60 * (0.5 + 0.5 * ((FRAC_PI_2 - a) * 5.0).cos()).powi(2))) * 1.004 + Vec3::Y * (h - 0.004) };
        sawn(g, Vec3::Y * (h + 0.008), &(0..20).map(rim).collect::<Vec<_>>(), seed);
        g.mat(Mat::Wood, [1.10, 0.92, 0.66]);
        for i in 0..9 {
            let x = mix(-0.7, 0.7, (i as f32 + 0.5) / 9.0) * r;
            let p = v3(x, h - 0.02, -0.42 * r + q.s() * 0.04);
            g.bar(p, p + v3(q.s() * 0.02, q.range(0.05, 0.20), q.s() * 0.03), 0.026, 0.003, 4);
        }
    }));
}

/// Cordwood: a wall of split logs laid through it, their ends showing on both
/// sides, from `a` to `b` along x and up from the ground to `top`.
pub fn cordwood(g: &mut Geo, a: f32, b: f32, z: f32, deep: f32, top: f32, low: &dyn Fn(f32) -> f32, seed: u64) {
    let mut r = Rng::new(seed);
    let cell = 0.285;
    let rows = ((top + 1.3) / (cell * 0.88)) as i32;
    for j in 0..rows {
        let y = top - cell * 0.5 - j as f32 * cell * 0.88;
        let n = ((b - a) / cell).floor() as i32 - (j & 1);
        for i in 0..n {
            let x = a + cell * (0.5 + 0.5 * (j & 1) as f32 + i as f32) + (b - a - cell * (n + (j & 1)) as f32) * 0.5;
            if y < low(x) - 0.25 {
                continue;
            }
            let rad = cell * r.range(0.43, 0.515);
            let p = v3(x + r.s() * 0.015, y + r.s() * 0.012, z);
            let (o, half) = (r.s() * 0.045, deep * 0.5 + r.s() * 0.035);
            let m = 10;
            let turn = r.f() * TAU;
            let lobe = r.range(0.02, 0.09);
            let out = |k: usize| { let t = TAU * (k % m) as f32 / m as f32; rad * (1.0 + lobe * (t * 2.0 + turn).cos()) };
            let at = |k: usize, zz: f32| { let t = turn + TAU * (k % m) as f32 / m as f32; p + v3(t.cos() * out(k), t.sin() * out(k), zz) };
            g.mat(Mat::Beech, shade([0.95, 0.93, 0.88], r.range(0.70, 1.05)));
            for k in 0..m {
                // Only as much of its side as shows.
                let whole = [(o + half, o - half), (o + half, o + half)];
                let ends = [(o + half, o + half - 0.20), (o - half + 0.20, o - half)];
                for (z0, z1) in if j == 0 || i == 0 || i == n - 1 { whole } else { ends } {
                    if z0 == z1 {
                        continue;
                    }
                    g.quad(at(k + 1, z0), at(k, z0), at(k, z1), at(k + 1, z1));
                }
            }
            // Cut ends: the grain goes round, dark at the heart and at the bark.
            let pale = shade([1.10, 0.86, 0.60], r.range(0.70, 1.12));
            let cut = v2(r.f() * 3.0, r.f() * 3.0);
            let heart = v3(r.s(), r.s(), 0.0) * rad * 0.2;
            let red = r.range(0.45, 0.9);
            for s in [1.0f32, -1.0] {
                let zz = o + half * s;
                for (r0, r1, c0, c1) in [(0.0f32, 0.42f32, red, 0.92f32), (0.42, 0.88, 0.96, 1.0), (0.88, 1.0, 0.94, 0.55)] {
                    for k in 0..m {
                        let q = [(k, r0), (k + 1, r0), (k + 1, r1), (k, r1)].map(|(k, f)| {
                            let c = if f == r0 { c0 } else { c1 };
                            g.mat(Mat::Wood, [pale[0] * c, pale[1] * c * c.sqrt(), pale[2] * c * c]);
                            let mid = p + heart + Vec3::Z * zz;
                            g.vert(mid.lerp(at(k, zz), f), Vec3::Z * s, cut + v2(f * rad * 1.4, k as f32 * 0.02))
                        });
                        let c = if s > 0.0 { [0, 3, 2, 1] } else { [0, 1, 2, 3] };
                        g.index3(q[c[0]], q[c[1]], q[c[2]]);
                        g.index3(q[c[0]], q[c[2]], q[c[3]]);
                    }
                }
            }
        }
    }
    // Nothing shows through it.
    g.mat(Mat::Earth, [0.18, 0.13, 0.10]);
    let inset = if b - a < 3.0 { 0.27 } else { 0.05 };
    g.boxy(v3(a + inset, -1.6, z - deep * 0.5 + 0.13), v3(b - inset, top - 0.15, z + deep * 0.5 - 0.13));
}

/// Leaves in the air, strung out along the way the wind was going when it
/// stopped. Each is as it was: on its edge, on its back, half-way over.
pub fn aloft(lie: fn(f32, f32) -> f32, lo: Vec3, hi: Vec3, n: usize, seed: u64, clear: &dyn Fn(Vec3) -> bool) -> Mesh {
    let mut g = Geo::new(Mat::Grass);
    let mut r = Rng::new(seed);
    let wind = v3(-0.62, 0.10, -0.78).normalize();
    let size = hi - lo;
    let gusts: Vec<(Vec3, f32, f32)> = (0..5).map(|_| (lo + size * v3(r.f(), r.f().powf(1.3), r.f()), r.f() * TAU, r.range(0.35, 0.9))).collect();
    let mut done = 0;
    for i in 0..n * 4 {
        if done >= n {
            break;
        }
        let p = if i % 5 < 3 {
            // In a gust: a long rope of them, twisting.
            let (c, turn, fat) = gusts[r.int(gusts.len())];
            let t = r.s() * size.length() * 0.5;
            let a = t * 0.55 + turn;
            let side = wind.cross(Vec3::Y).normalize();
            c + wind * t + (side * a.cos() + Vec3::Y * a.sin()) * (0.5 + 0.07 * t.abs()) + about(&mut r) * fat * r.f()
        } else {
            lo + size * v3(r.f(), r.f(), r.f())
        };
        if p.cmplt(lo).any() || p.cmpgt(hi).any() || p.y < lie(p.x, p.z) + 0.25 || !clear(p) {
            continue;
        }
        g.tint = dye(&mut r);
        let n = about(&mut r);
        let along = (wind + about(&mut r) * 0.9).normalize_or(Vec3::X);
        fallen(&mut g, p, n, along, r.range(0.075, 0.115));
        done += 1;
    }
    g.mesh
}

/// Leaves thick enough to stand on: `long` along +x, rising by `rise`, its top
/// at the origin to start with.
pub fn drift(long: f32, rise: f32, wide: f32, seed: u64) -> Mesh {
    let mut g = Geo::new(Mat::Grass);
    let mut r = Rng::new(seed);
    let n = (long * wide * 330.0) as usize;
    for i in 0..n {
        let (u, v) = (r.f(), r.s());
        // Ragged at the sides and at either end.
        let edge = 1.0 - 0.13 * (0.5 + 0.5 * (u * 17.0 + seed as f32).sin()) * (v.abs() > 0.0) as u8 as f32;
        let deep = if i % 3 == 0 { r.f() * 0.30 } else { r.f() * 0.05 };
        let p = v3(long * (u * 1.04 - 0.02), rise * u - deep * (1.0 - 0.6 * v * v), v * wide * 0.5 * edge);
        g.tint = shade(dye(&mut r), if deep > 0.08 { 0.62 } else { 1.0 });
        let n = (Vec3::Y * 1.5 + about(&mut r)).normalize();
        fallen(&mut g, p, n, about(&mut r), r.range(0.085, 0.13));
    }
    // And some that were only going the same way.
    for _ in 0..n / 9 {
        let u = r.f();
        let p = v3(long * u, rise * u - 0.15 - r.f().powi(2) * 0.9, r.s() * wide * 0.62);
        g.tint = dye(&mut r);
        let (n, a) = (about(&mut r), about(&mut r));
        fallen(&mut g, p, n, a, r.range(0.075, 0.11));
    }
    g.mesh
}

/// What one can feel of that underfoot.
pub fn slab(long: f32, rise: f32, wide: f32) -> Mesh {
    let mut g = Geo::new(Mat::Litter);
    g.place(Vec3::ZERO, Quat::from_rotation_z((rise / long).atan()), |g| {
        let l = (long * long + rise * rise).sqrt();
        g.boxy(v3(0.0, -0.18, -wide * 0.5), v3(l, 0.0, wide * 0.5));
    });
    g.mesh
}

/// A heap of them, as high as `h` says, over a rectangle; its foot at 0.
pub fn heap(lo: Vec2, hi: Vec2, n: (usize, usize), h: &dyn Fn(Vec2) -> f32, seed: u64) -> Mesh {
    let mut g = Geo::new(Mat::Litter);
    let at = |p: Vec2| v3(p.x, h(p), p.y);
    let up = |p: Vec2| v3(h(p - Vec2::X * 0.1) - h(p + Vec2::X * 0.1), 0.2, h(p - Vec2::Y * 0.1) - h(p + Vec2::Y * 0.1)).normalize();
    for i in 0..n.0 {
        for j in 0..n.1 {
            let p = |a: usize, b: usize| lo + (hi - lo) * v2(a as f32 / n.0 as f32, b as f32 / n.1 as f32);
            let q = [(i, j + 1), (i + 1, j + 1), (i + 1, j), (i, j)].map(|(a, b)| {
                let p = p(a, b);
                let k = 1.0 + 0.16 * noise2(p * 1.9, 48);
                g.tint = [k * 1.06, k * 1.02, k * 0.95];
                g.vert(at(p), up(p), p)
            });
            g.index3(q[0], q[1], q[2]);
            g.index3(q[0], q[2], q[3]);
        }
    }
    g.mat(Mat::Grass, [1.0; 3]);
    let mut r = Rng::new(seed);
    for _ in 0..((hi - lo).x * (hi - lo).y * 46.0) as usize {
        let p = lo + (hi - lo) * v2(r.f(), r.f());
        if h(p) < 0.02 {
            continue;
        }
        g.tint = dye(&mut r);
        let n = (up(p) * 1.3 + about(&mut r)).normalize();
        fallen(&mut g, at(p) + Vec3::Y * 0.015, n, about(&mut r), r.range(0.08, 0.12));
    }
    g.mesh
}

impl Lay {
    /// Loose ones on the ground, curled, for whoever looks at their feet.
    pub fn loose(&self, w: &mut World, area: usize, (lo, hi): (Vec2, Vec2), many: usize, not: &dyn Fn(Vec2) -> bool) {
        let (lie, outside) = (self.lie, self.outside);
        let first = w.meshes.len();
        for near in [true, false] {
            let mut g = Geo::new(Mat::Grass);
            let mut r = Rng::new(71);
            for _ in 0..if near { 15 } else { 5 } {
                let p = Vec2::from_angle(r.f() * TAU) * 0.42 * r.f().sqrt();
                g.tint = dye(&mut r);
                let n = (Vec3::Y * 1.1 + about(&mut r)).normalize();
                let l = r.range(0.07, 0.11) * if near { 1.0 } else { 1.5 };
                fallen(&mut g, v3(p.x, 0.012 + 0.02 * r.f(), p.y), n, about(&mut r), l);
            }
            w.meshes.push(g.mesh);
        }
        let mut r = Rng::new(72);
        let mut inst = vec![];
        for _ in 0..many {
            let p = v2(r.range(lo.x, hi.x), r.range(lo.y, hi.y));
            let d = outside(p);
            let n = self.up(p.x, p.y);
            if d > 4.5 || not(p) {
                continue;
            }
            inst.push([v3(p.x, lie(p.x, p.y), p.y).extend(r.f() * TAU), glam::Vec4::new(r.range(0.8, 1.2), n.x / n.y.max(0.3), n.z / n.y.max(0.3), r.range(0.8, 1.15))]);
        }
        w.areas[area].scatter.push(Scatter { name: "loose leaves", mesh: first, inst, range: 34.0, far: Some((first + 1, 11.0)), dense: false });
    }
}

/// Beyond the trees: a hill, a river and some evening.
pub fn beyond(g: &mut Geo) {
    let h = |x: f32, z: f32| {
        let d = -z;
        let course = 10.0 + 60.0 * (d * 0.0075).sin() + 0.05 * d;
        let off = (x - course).abs();
        let hills = 64.0 * smooth(40.0, 420.0, off) * (0.45 + 0.75 * (0.5 + 0.5 * fbm2(v2(x, z) * 0.0042, 51, 4)));
        let end = 150.0 * smooth(900.0, 1800.0, d) * (0.5 + 0.6 * noise2(v2(x * 0.0021, 3.0), 52).abs());
        -36.0 + hills + end + 2.5 * fbm2(v2(x, z) * 0.03, 53, 3) * smooth(12.0, 50.0, off) - 11.0 * smooth(40.0, 15.0, off)
    };
    let bed = |x: f32, z: f32| { let d = -z; (x - (10.0 + 60.0 * (d * 0.0075).sin() + 0.05 * d)).abs() };
    let (nx, nz) = (170usize, 130usize);
    let gx = |i: usize, z: f32| { let t = i as f32 / nx as f32 * 2.0 - 1.0; t * (190.0 + 1.15 * -z) };
    let gz = |j: usize| -128.0 - 1900.0 * (j as f32 / nz as f32).powf(1.9);
    for i in 0..nx {
        for j in 0..nz {
            let q = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| {
                let z = gz(j);
                let x = gx(i, z);
                let wood = smooth(-0.05, 0.10, fbm2(v2(x, z) * 0.011, 54, 3));
                // The woods stand up out of the fields.
                let y = h(x, z) + wood * smooth(135.0, 230.0, -z) * smooth(42.0, 75.0, bed(x, z)) * (5.0 + 6.0 * noise2(v2(x, z) * 0.19, 59).abs());
                let e = 3.0 + -z * 0.01;
                let n = v3(h(x - e, z) - h(x + e, z), 2.0 * e, h(x, z - e) - h(x, z + e)).normalize();
                // Woods that have turned, and fields between them.
                let k = 0.8 + 0.5 * noise2(v2(x, z) * 0.12, 55);
                let (a, b) = ([0.50, 0.44, 0.20], shade(TURNED[1], 0.62 * k));
                g.mat(Mat::Litter, std::array::from_fn(|c| mix(a[c], b[c], wood) * [2.0, 3.0, 3.6][c]));
                g.vert(v3(x, y, z), n, v2(x, z) * 0.02)
            });
            g.index3(q[0], q[1], q[2]);
            g.index3(q[0], q[2], q[3]);
        }
    }
    g.mat(Mat::Glow, [0.115, 0.095, 0.078]);
    let y = -43.5;
    for j in 0..nz * 3 {
        let z = |j: usize| -128.0 - 1700.0 * (j as f32 / (nz * 3) as f32).powf(1.7);
        let c = |z: f32| { let d = -z; 10.0 + 60.0 * (d * 0.0075).sin() + 0.05 * d };
        let (a, b) = (z(j), z(j + 1));
        g.quad(v3(c(a) - 30.0, y, a), v3(c(a) + 30.0, y, a), v3(c(b) + 30.0, y, b), v3(c(b) - 30.0, y, b));
    }
}

/// From a tree that grows up to one that lies along -z.
pub fn laid() -> Affine3A {
    Affine3A::from_rotation_x(-FRAC_PI_2)
}

/// A tree that goes somewhere: its trunk, its crown, and something to bump
/// into, standing up from the part's own middle.
#[allow(clippy::too_many_arguments)]
pub fn going(w: &mut World, b: &mut AreaBuilder, area: usize, id: &'static str, kind: &Beech, pin: Iso, motion: Motion, by: Drive, speed: f32, clear: &dyn Fn(Vec3) -> bool) -> usize {
    let mut g = Geo::new(Mat::Beech);
    let n = 9;
    let top = kind.h * 0.80;
    g.loft(n + 1, Vec3::X, false, true, 10, |i| kind.bole(top * i as f32 / n as f32).0, |i, k| Vec2::from_angle(TAU * k as f32 / 10.0) * kind.bole(top * i as f32 / n as f32).1 * 1.02);
    w.meshes.extend([Mesh::default(), g.mesh]);
    let m = w.meshes.len();
    w.parts.push(Part { on: None, id, area, pose: pin, mesh: m - 2, hull: Some(m - 1), solid: true, motion, by, speed, noise: Noise::Tree, plumb: false, flies: false });
    let k = w.parts.len() - 1;
    let wood = [true, false].map(|fine| {
        let mut g = Geo::default();
        kind.wood(&mut g, fine, true, clear);
        w.meshes.push(g.mesh);
        w.meshes.len() - 1
    });
    let leaves = w.grow(kind.leaves(clear), kind.seed);
    b.a.groves.push(Grove { name: id, wood: Some(wood), bare: 40.0, leaves, reach: 22.0, inst: vec![(Iso::ID, 1.0, 1.0)], on: Some(k) });
    k
}

/// Sets what grows on the ground as it has been made, which is not quite as it
/// was worked out, and takes out whatever has come up through something.
pub fn settle(w: &mut World) {
    let earth = |t: &crate::bvh::Tri| matches!(Mat::from_u32(t.mat as u32), Mat::Litter | Mat::Lawn | Mat::Grass | Mat::Earth | Mat::Ground | Mat::Cliff);
    for a in &mut w.areas {
        let Area { scatter, bvh, .. } = a;
        for s in scatter.iter_mut().filter(|s| s.name == "bracken") {
            let tall = w.meshes[s.mesh].verts.iter().map(|v| v.pos[1]).fold(0.0, f32::max);
            s.inst.retain_mut(|i| {
                let (foot, h) = (i[0].truncate(), tall * i[1].x);
                let Some((l, t)) = bvh.ray_if(foot + Vec3::Y * 1.5, Vec3::NEG_Y, 2.4, false, |_, _| true) else { return false };
                if !earth(t) {
                    return false;
                }
                i[0].y += 1.5 - l - 0.03;
                let foot = i[0].truncate();
                (0..4).all(|k| {
                    let d = Quat::from_rotation_y(i[0].w + FRAC_PI_2 * k as f32) * Vec3::X;
                    bvh.ray_if(foot + Vec3::Y * (h * 0.5).max(0.05), d, 0.30, true, |t, _| !earth(t)).is_none_or(|(l, t)| l >= 0.08 && t.n.dot(d) <= 0.0)
                })
            });
        }
    }
}
