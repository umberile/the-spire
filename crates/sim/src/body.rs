//! A handful of loose things that can be lifted, stacked, weighed and thrown.

use crate::bvh::Tri;
use crate::level::Iso;
use crate::world::World;
use glam::{Mat3, Quat, Vec3};

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Body {
    pub area: usize,
    pub pos: Vec3,
    pub rot: Quat,
    pub vel: Vec3,
    pub spin: Vec3,
    pub still: f32,
}

/// Rounding of the contact points on a body's corners.
const RHO: f32 = 0.03;
const SUB: usize = 3;

struct Contact {
    a: usize,
    /// `usize::MAX` for the unmoving world.
    b: usize,
    p: Vec3,
    n: Vec3,
    depth: f32,
    jn: f32,
    jt: Vec3,
}

fn studs(h: Vec3) -> Vec<Vec3> {
    let e = (h - Vec3::splat(RHO)).max(Vec3::splat(0.004));
    let mut v = Vec::with_capacity(26);
    for x in -1..=1 {
        for y in -1..=1 {
            for z in -1..=1 {
                if x | y | z != 0 {
                    v.push(Vec3::new(x as f32, y as f32, z as f32) * e);
                }
            }
        }
    }
    v
}

impl Body {
    pub fn iso(&self) -> Iso {
        Iso { q: self.rot, p: self.pos }
    }

    /// The body's own box, as triangles the traveller can lean on or stand on.
    pub fn tris(&self, half: Vec3, index: u32, mat: u8, out: &mut Vec<Tri>) {
        for ax in 0..3 {
            for s in [-1.0f32, 1.0] {
                let mut n = Vec3::ZERO;
                n[ax] = s;
                let (mut u, mut v) = (Vec3::ZERO, Vec3::ZERO);
                u[(ax + 1) % 3] = half[(ax + 1) % 3] * s;
                v[(ax + 2) % 3] = half[(ax + 2) % 3];
                let c = n * half[ax];
                let p = [c - u - v, c + u - v, c + u + v, c - u + v].map(|q| self.rot * q + self.pos);
                for t in [[0, 1, 2], [0, 2, 3]] {
                    if let Some(mut t) = Tri::new(p[t[0]], p[t[1]], p[t[2]], u32::MAX, mat, false) {
                        t.body = index;
                        out.push(t);
                    }
                }
            }
        }
    }
}

/// How hard each body hit something this tick.
pub type Knocks = Vec<(usize, f32)>;

/// Advance all bodies one tick. `held` names one that is being carried and
/// where (in its own place's coordinates) the hand wants it.
pub fn step(w: &World, bodies: &mut [Body], held: Option<(usize, Vec3, Quat)>, dt: f32, parts: &dyn Fn(usize, Vec3, Vec3, &mut Vec<Tri>)) -> Knocks {
    let mut knocks = vec![];
    let h = dt / SUB as f32;
    let defs = &w.bodies;
    let studs: Vec<Vec<Vec3>> = defs.iter().map(|d| studs(d.half)).collect();
    let im: Vec<f32> = defs.iter().map(|d| 1.0 / d.mass).collect();
    let ii: Vec<Vec3> = defs
        .iter()
        .map(|d| {
            let s = d.half * 2.0;
            let k = d.mass / 12.0;
            Vec3::new(s.y * s.y + s.z * s.z, s.x * s.x + s.z * s.z, s.x * s.x + s.y * s.y)
                .map(|v| 1.0 / (k * v).max(1e-5))
        })
        .collect();

    // Wake anything touched by something moving. Lying awake is not moving, or
    // two crates would keep each other up all night.
    let moving: Vec<(usize, Vec3, f32)> = bodies
        .iter()
        .enumerate()
        .filter(|(i, b)| b.still < 0.1 || held.is_some_and(|x| x.0 == *i))
        .map(|(i, b)| (b.area, b.pos, defs[i].half.length()))
        .collect();
    for (i, b) in bodies.iter_mut().enumerate() {
        if held.is_some_and(|x| x.0 == i) {
            b.still = 0.0;
        }
        let r = defs[i].half.length() + 0.06;
        if b.still >= 0.5 && moving.iter().any(|m| m.0 == b.area && m.1.distance(b.pos) < m.2 + r) {
            b.still = 0.3;
        }
    }

    // Surroundings of each moving body.
    let mut near: Vec<Vec<Tri>> = Vec::with_capacity(bodies.len());
    for (i, b) in bodies.iter().enumerate() {
        let mut t = vec![];
        if b.still < 0.5 {
            let r = Vec3::splat(defs[i].half.length() + 0.15 + b.vel.length() * dt);
            w.gather(b.area, b.pos, b.pos - r, b.pos + r, &mut t);
            parts(b.area, b.pos - r, b.pos + r, &mut t);
        }
        near.push(t);
    }

    for _ in 0..SUB {
        for (i, b) in bodies.iter_mut().enumerate() {
            if b.still >= 0.5 {
                continue;
            }
            if let Some((_, to, q)) = held.filter(|x| x.0 == i) {
                let want = ((to - b.pos) * 14.0).clamp_length_max(9.0);
                b.vel += (want - b.vel) * (1.0 - (-30.0 * h).exp());
                let mut dq = q * b.rot.inverse();
                if dq.w < 0.0 {
                    dq = -dq;
                }
                let (ax, an) = dq.to_axis_angle();
                let ws = if an.is_finite() { ax * an * 12.0 } else { Vec3::ZERO };
                b.spin += (ws.clamp_length_max(10.0) - b.spin) * (1.0 - (-25.0 * h).exp());
            } else {
                b.vel += Vec3::NEG_Y * 9.8 * h;
                b.vel *= 1.0 - 0.05 * h;
                b.spin *= 1.0 - 0.6 * h;
            }
        }

        let mut cs: Vec<Contact> = vec![];
        for i in 0..bodies.len() {
            let b = bodies[i];
            if b.still >= 0.5 {
                continue;
            }
            for s in &studs[i] {
                let p = b.rot * *s + b.pos;
                // Sunk behind a face: come back out the nearest way, never the
                // far side of a thin board. Near faces: every distinct one, so
                // a corner is felt as a corner.
                // Only the very nearest surface can say that we are inside it;
                // the underside of a table is no business of what stands on it.
                let mut behind: Option<(f32, Vec3, Vec3)> = None;
                let mut nearest = f32::MAX;
                let mut front: [Option<(f32, Vec3, Vec3)>; 3] = [None; 3];
                for t in &near[i] {
                    let side = t.n.dot(p - t.a);
                    let q = t.closest(p);
                    let d = p - q;
                    let l = d.length();
                    let facing = side > 0.0;
                    if l < nearest - 1e-5 || (l < nearest + 1e-5 && facing) {
                        nearest = l;
                        let square = (d - t.n * side).length() < 0.004;
                        behind = (!facing && square && l < 0.2).then_some((RHO + l, t.n, q));
                    }
                    if facing && l < RHO {
                        let n = if l > 1e-5 { d / l } else { t.n };
                        for f in front.iter_mut() {
                            match f {
                                Some(o) if o.1.dot(n) > 0.95 => {
                                    if RHO - l > o.0 {
                                        *o = (RHO - l, n, q);
                                    }
                                    break;
                                }
                                Some(_) => {}
                                None => {
                                    *f = Some((RHO - l, n, q));
                                    break;
                                }
                            }
                        }
                    }
                }
                for (depth, n, q) in front.into_iter().chain([behind]).flatten() {
                    cs.push(Contact { a: i, b: usize::MAX, p: q, n, depth, jn: 0.0, jt: Vec3::ZERO });
                }
            }
            for j in 0..bodies.len() {
                let o = bodies[j];
                if i == j || o.area != b.area {
                    continue;
                }
                let reach = defs[i].half.length() + defs[j].half.length() + RHO;
                if b.pos.distance_squared(o.pos) > reach * reach {
                    continue;
                }
                let inv = o.iso().inv();
                let hj = defs[j].half;
                for s in &studs[i] {
                    let l = inv.point(b.rot * *s + b.pos);
                    let over = hj + Vec3::splat(RHO) - l.abs();
                    if over.min_element() <= 0.0 {
                        continue;
                    }
                    let k = if over.x < over.y && over.x < over.z { 0 } else if over.y < over.z { 1 } else { 2 };
                    let mut n = Vec3::ZERO;
                    n[k] = l[k].signum();
                    let mut q = l;
                    q[k] = hj[k] * l[k].signum();
                    cs.push(Contact {
                        a: i,
                        b: j,
                        p: o.rot * q + o.pos,
                        n: o.rot * n,
                        depth: over[k].min(0.1),
                        jn: 0.0,
                        jt: Vec3::ZERO,
                    });
                }
            }
        }

        let ang = |b: &Body, i: usize, v: Vec3| -> Vec3 {
            let r = Mat3::from_quat(b.rot);
            r * (ii[i] * (r.transpose() * v))
        };
        for it in 0..10 {
            for c in cs.iter_mut() {
                let ra = c.p - bodies[c.a].pos;
                let va = bodies[c.a].vel + bodies[c.a].spin.cross(ra);
                let (rb, vb) = if c.b != usize::MAX {
                    let o = &bodies[c.b];
                    let rb = c.p - o.pos;
                    (rb, o.vel + o.spin.cross(rb))
                } else {
                    (Vec3::ZERO, Vec3::ZERO)
                };
                let rel = va - vb;
                let eff = |d: Vec3| -> f32 {
                    let mut k = im[c.a] + ang(&bodies[c.a], c.a, ra.cross(d)).cross(ra).dot(d);
                    if c.b != usize::MAX {
                        k += im[c.b] + ang(&bodies[c.b], c.b, rb.cross(d)).cross(rb).dot(d);
                    }
                    k
                };
                let vn = rel.dot(c.n);
                if it == 0 && vn < -0.9 {
                    knocks.push((c.a, -vn));
                }
                let bias = ((c.depth - 0.004).max(0.0) * 0.2 / h).min(1.2);
                let dj = (-(vn - bias) / eff(c.n)).max(-c.jn);
                c.jn += dj;
                let mut j = c.n * dj;
                let vt = rel - c.n * vn;
                if vt.length_squared() > 1e-10 {
                    let t = vt.normalize();
                    let old = c.jt;
                    c.jt = (c.jt - t * (vt.length() / eff(t))).clamp_length_max(0.6 * c.jn);
                    j += c.jt - old;
                }
                let dw = ang(&bodies[c.a], c.a, ra.cross(j));
                let a = &mut bodies[c.a];
                a.vel += j * im[c.a];
                a.spin += dw;
                if c.b != usize::MAX {
                    let dw = ang(&bodies[c.b], c.b, rb.cross(j));
                    let o = &mut bodies[c.b];
                    if o.still < 0.5 {
                        o.vel -= j * im[c.b];
                        o.spin -= dw;
                    }
                }
            }
        }

        for (i, b) in bodies.iter_mut().enumerate() {
            if b.still >= 0.5 {
                continue;
            }
            b.vel = b.vel.clamp_length_max(22.0);
            let mut d = b.vel * h;
            // Never let the middle of a thing pass through a face.
            let l = d.length();
            if l > 0.02 {
                let dir = d / l;
                for t in &near[i] {
                    if let Some(s) = t.ray(b.pos, dir, l + defs[i].half.min_element() * 0.5, false) {
                        d = dir * (s - defs[i].half.min_element() * 0.5).max(0.0).min(l);
                    }
                }
            }
            let to = b.pos + d;
            let path = w.trace(b.area, b.pos, to);
            if path.area != b.area || path.via != Iso::ID {
                b.vel = path.via.dir(b.vel);
                b.spin = path.via.dir(b.spin);
                b.rot = (path.via.q * b.rot).normalize();
                b.area = path.area;
                near[i].clear();
                let r = Vec3::splat(defs[i].half.length() + 0.15);
                w.gather(b.area, path.pos, path.pos - r, path.pos + r, &mut near[i]);
                parts(b.area, path.pos - r, path.pos + r, &mut near[i]);
            }
            b.pos = path.pos;
            let a = b.spin.length();
            if a > 1e-5 {
                b.rot = (Quat::from_axis_angle(b.spin / a, a * h) * b.rot).normalize();
            }
        }
    }

    for (i, b) in bodies.iter_mut().enumerate() {
        if held.is_some_and(|x| x.0 == i) {
            continue;
        }
        if b.still < 0.5 {
            if b.vel.length_squared() < 0.012 && b.spin.length_squared() < 0.06 {
                b.still += dt;
                if b.still >= 0.5 {
                    b.vel = Vec3::ZERO;
                    b.spin = Vec3::ZERO;
                }
            } else {
                b.still = 0.0;
            }
        }
    }
    knocks
}
