//! Triangles you can bump into, and quick ways to find them.

use glam::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct Tri {
    pub a: Vec3,
    pub b: Vec3,
    pub c: Vec3,
    pub n: Vec3,
    pub piece: u32,
    pub mat: u8,
    pub tint: [u8; 3],
    /// Walking on this turns "down" to face it.
    pub plumb: bool,
    /// Index of the movable body this belongs to, or `u32::MAX`.
    pub body: u32,
}

impl Tri {
    pub fn new(a: Vec3, b: Vec3, c: Vec3, piece: u32, mat: u8, plumb: bool) -> Option<Tri> {
        let n = (b - a).cross(c - a);
        if n.length_squared() < 1e-12 {
            return None;
        }
        Some(Tri { a, b, c, n: n.normalize(), piece, mat, tint: [255; 3], plumb, body: u32::MAX })
    }
    pub fn lo(&self) -> Vec3 {
        self.a.min(self.b).min(self.c)
    }
    pub fn hi(&self) -> Vec3 {
        self.a.max(self.b).max(self.c)
    }

    pub fn closest(&self, p: Vec3) -> Vec3 {
        let (a, b, c) = (self.a, self.b, self.c);
        let (ab, ac, ap) = (b - a, c - a, p - a);
        let (d1, d2) = (ab.dot(ap), ac.dot(ap));
        if d1 <= 0.0 && d2 <= 0.0 {
            return a;
        }
        let bp = p - b;
        let (d3, d4) = (ab.dot(bp), ac.dot(bp));
        if d3 >= 0.0 && d4 <= d3 {
            return b;
        }
        let vc = d1 * d4 - d3 * d2;
        if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
            return a + ab * (d1 / (d1 - d3));
        }
        let cp = p - c;
        let (d5, d6) = (ab.dot(cp), ac.dot(cp));
        if d6 >= 0.0 && d5 <= d6 {
            return c;
        }
        let vb = d5 * d2 - d1 * d6;
        if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
            return a + ac * (d2 / (d2 - d6));
        }
        let va = d3 * d6 - d5 * d4;
        if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
            return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
        }
        let den = 1.0 / (va + vb + vc);
        a + ab * (vb * den) + ac * (vc * den)
    }

    /// Closest pair between this triangle and a segment: (on segment, on triangle).
    pub fn closest_segment(&self, p: Vec3, q: Vec3) -> (Vec3, Vec3) {
        // If the segment pierces the triangle the distance is zero.
        let d = q - p;
        if let Some(t) = self.ray(p, d, 1.0, true) {
            let x = p + d * t;
            return (x, x);
        }
        let mut best = (p, self.closest(p));
        let mut bd = best.0.distance_squared(best.1);
        let mut try_pair = |s: Vec3, t: Vec3| {
            let dd = s.distance_squared(t);
            if dd < bd {
                bd = dd;
                best = (s, t);
            }
        };
        try_pair(q, self.closest(q));
        for (a, b) in [(self.a, self.b), (self.b, self.c), (self.c, self.a)] {
            let (s, t) = seg_seg(p, q, a, b);
            try_pair(s, t);
        }
        best
    }

    /// Hit distance in units of `d`. One-sided unless `both`.
    pub fn ray(&self, o: Vec3, d: Vec3, max: f32, both: bool) -> Option<f32> {
        let (e1, e2) = (self.b - self.a, self.c - self.a);
        let p = d.cross(e2);
        let det = e1.dot(p);
        if det.abs() < 1e-12 || (!both && det < 0.0) {
            return None;
        }
        let inv = 1.0 / det;
        let s = o - self.a;
        let u = s.dot(p) * inv;
        if !(-1e-5..=1.00001).contains(&u) {
            return None;
        }
        let q = s.cross(e1);
        let v = d.dot(q) * inv;
        if v < -1e-5 || u + v > 1.00001 {
            return None;
        }
        let t = e2.dot(q) * inv;
        (t >= 0.0 && t <= max).then_some(t)
    }
}

fn seg_seg(p1: Vec3, q1: Vec3, p2: Vec3, q2: Vec3) -> (Vec3, Vec3) {
    let (d1, d2, r) = (q1 - p1, q2 - p2, p1 - p2);
    let (a, e, f) = (d1.length_squared().max(1e-12), d2.length_squared().max(1e-12), d2.dot(r));
    let (b, c) = (d1.dot(d2), d1.dot(r));
    let den = a * e - b * b;
    let mut s = if den > 1e-12 { ((b * f - c * e) / den).clamp(0.0, 1.0) } else { 0.0 };
    let mut t = (b * s + f) / e;
    if t < 0.0 {
        t = 0.0;
        s = (-c / a).clamp(0.0, 1.0);
    } else if t > 1.0 {
        t = 1.0;
        s = ((b - c) / a).clamp(0.0, 1.0);
    }
    (p1 + d1 * s, p2 + d2 * t)
}

#[derive(Clone, Copy, Debug)]
struct Node {
    lo: Vec3,
    hi: Vec3,
    /// Leaf: first triangle. Branch: index of the right child (left is next).
    at: u32,
    count: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Bvh {
    nodes: Vec<Node>,
    pub tris: Vec<Tri>,
}

impl Bvh {
    pub fn build(mut tris: Vec<Tri>) -> Bvh {
        let mut nodes = Vec::with_capacity(tris.len() / 2 + 1);
        if !tris.is_empty() {
            Self::split(&mut tris, 0, &mut nodes);
        }
        Bvh { nodes, tris }
    }

    /// `first` is where these triangles start among all of them.
    fn split(s: &mut [Tri], first: usize, nodes: &mut Vec<Node>) {
        let n = s.len();
        let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
        let (mut clo, mut chi) = (Vec3::MAX, Vec3::MIN);
        for t in s.iter() {
            lo = lo.min(t.lo());
            hi = hi.max(t.hi());
            let c = t.a + t.b + t.c;
            clo = clo.min(c);
            chi = chi.max(c);
        }
        let me = nodes.len();
        nodes.push(Node { lo, hi, at: first as u32, count: n as u32 });
        let e = chi - clo;
        if n <= 4 || e.max_element() < 1e-5 {
            return;
        }
        let ax = if e.x >= e.y && e.x >= e.z { 0 } else if e.y >= e.z { 1 } else { 2 };
        // Binned surface-area split.
        const B: usize = 12;
        let bin = |t: &Tri| {
            (((t.a + t.b + t.c)[ax] - clo[ax]) / e[ax] * B as f32).clamp(0.0, B as f32 - 1.0) as usize
        };
        let mut bl = [Vec3::MAX; B];
        let mut bh = [Vec3::MIN; B];
        let mut bc = [0usize; B];
        for t in s.iter() {
            let b = bin(t);
            bl[b] = bl[b].min(t.lo());
            bh[b] = bh[b].max(t.hi());
            bc[b] += 1;
        }
        let area = |l: Vec3, h: Vec3| {
            let d = (h - l).max(Vec3::ZERO);
            d.x * d.y + d.y * d.z + d.z * d.x
        };
        let mut best = (f32::MAX, 0);
        let mut right = [0f32; B];
        let (mut l, mut h, mut c) = (Vec3::MAX, Vec3::MIN, 0);
        for i in (1..B).rev() {
            l = l.min(bl[i]);
            h = h.max(bh[i]);
            c += bc[i];
            right[i] = if c > 0 { area(l, h) * c as f32 } else { 0.0 };
        }
        (l, h, c) = (Vec3::MAX, Vec3::MIN, 0);
        for i in 1..B {
            l = l.min(bl[i - 1]);
            h = h.max(bh[i - 1]);
            c += bc[i - 1];
            if c > 0 && c < n {
                let cost = area(l, h) * c as f32 + right[i];
                if cost < best.0 {
                    best = (cost, i);
                }
            }
        }
        let mut mid = 0;
        if best.1 > 0 {
            for i in 0..n {
                if bin(&s[i]) < best.1 {
                    s.swap(i, mid);
                    mid += 1;
                }
            }
        }
        if mid == 0 || mid == n {
            mid = n / 2;
            s.select_nth_unstable_by(mid, |p, q| (p.a + p.b + p.c)[ax].total_cmp(&(q.a + q.b + q.c)[ax]));
        }
        let (left, right) = s.split_at_mut(mid);
        let r;
        if n > 100_000 {
            // Two hands for the big ones. It comes out the same either way.
            let mut other = std::thread::scope(|t| {
                let other = t.spawn(|| {
                    let mut o = Vec::with_capacity(right.len() / 2 + 1);
                    Self::split(right, first + mid, &mut o);
                    o
                });
                Self::split(left, first, nodes);
                other.join().unwrap()
            });
            r = nodes.len() as u32;
            for n in other.iter_mut().filter(|n| n.count == 0) {
                n.at += r;
            }
            nodes.append(&mut other);
        } else {
            Self::split(left, first, nodes);
            r = nodes.len() as u32;
            Self::split(right, first + mid, nodes);
        }
        nodes[me].at = r;
        nodes[me].count = 0;
    }

    pub fn bounds(&self) -> (Vec3, Vec3) {
        self.nodes.first().map_or((Vec3::ZERO, Vec3::ZERO), |n| (n.lo, n.hi))
    }

    pub fn overlap(&self, lo: Vec3, hi: Vec3, mut f: impl FnMut(&Tri)) {
        if self.nodes.is_empty() {
            return;
        }
        let mut stack = [0u32; 64];
        let mut sp = 1;
        while sp > 0 {
            sp -= 1;
            let i = stack[sp] as usize;
            let n = &self.nodes[i];
            if n.lo.cmpgt(hi).any() || n.hi.cmplt(lo).any() {
                continue;
            }
            if n.count > 0 {
                for t in &self.tris[n.at as usize..(n.at + n.count) as usize] {
                    if !(t.lo().cmpgt(hi).any() || t.hi().cmplt(lo).any()) {
                        f(t);
                    }
                }
            } else {
                stack[sp] = i as u32 + 1;
                stack[sp + 1] = n.at;
                sp += 2;
            }
        }
    }

    /// Nearest hit along a ray. `d` should be unit length.
    pub fn ray(&self, o: Vec3, d: Vec3, max: f32, both: bool) -> Option<(f32, &Tri)> {
        self.ray_if(o, d, max, both, |_, _| true)
    }

    pub fn ray_if(
        &self,
        o: Vec3,
        d: Vec3,
        max: f32,
        both: bool,
        keep: impl Fn(&Tri, f32) -> bool,
    ) -> Option<(f32, &Tri)> {
        if self.nodes.is_empty() {
            return None;
        }
        let inv = d.recip();
        let enter = |n: &Node, best: f32| -> f32 {
            let t0 = (n.lo - o) * inv;
            let t1 = (n.hi - o) * inv;
            // A zero direction component gives NaN only on the slab's own face.
            let fix = |v: Vec3, r: f32| Vec3::new(
                if v.x.is_nan() { r } else { v.x },
                if v.y.is_nan() { r } else { v.y },
                if v.z.is_nan() { r } else { v.z },
            );
            let a = fix(t0.min(t1), f32::MIN).max_element().max(0.0);
            let b = fix(t0.max(t1), f32::MAX).min_element().min(best);
            if a <= b * 1.00001 + 1e-5 { a } else { f32::INFINITY }
        };
        let mut best = max;
        let mut hit = None;
        let mut stack = [(0u32, 0f32); 64];
        let mut sp = 1;
        if enter(&self.nodes[0], best).is_infinite() {
            return None;
        }
        while sp > 0 {
            sp -= 1;
            let (i, t) = stack[sp];
            if t > best {
                continue;
            }
            let n = &self.nodes[i as usize];
            if n.count > 0 {
                for tr in &self.tris[n.at as usize..(n.at + n.count) as usize] {
                    if let Some(t) = tr.ray(o, d, best, both) {
                        if keep(tr, t) {
                            best = t;
                            hit = Some(tr);
                        }
                    }
                }
            } else {
                let (l, r) = (i + 1, n.at);
                let tl = enter(&self.nodes[l as usize], best);
                let tr = enter(&self.nodes[r as usize], best);
                let (near, far) = if tl < tr { ((l, tl), (r, tr)) } else { ((r, tr), (l, tl)) };
                if far.1.is_finite() {
                    stack[sp] = far;
                    sp += 1;
                }
                if near.1.is_finite() {
                    stack[sp] = near;
                    sp += 1;
                }
            }
        }
        hit.map(|t| (best, t))
    }
}

/// Sweep a ball along `d` (unit) against a list of triangles.
/// Returns distance travelled, contact point and the triangle.
pub fn sweep_ball<'a>(tris: &'a [Tri], o: Vec3, d: Vec3, max: f32, r: f32) -> Option<(f32, Vec3, &'a Tri)> {
    let mut best: Option<(f32, Vec3, &Tri)> = None;
    for t in tris {
        let lim = best.as_ref().map_or(max, |b| b.0);
        // Face, moved out by the radius.
        if t.n.dot(d) < -1e-5 {
            let off = t.n * r;
            let m = Tri { a: t.a + off, b: t.b + off, c: t.c + off, ..*t };
            if let Some(s) = m.ray(o, d, lim, false) {
                best = Some((s, o + d * s - off, t));
                continue;
            }
        }
        // Edges and corners.
        for (a, b) in [(t.a, t.b), (t.b, t.c), (t.c, t.a)] {
            let lim = best.as_ref().map_or(max, |b| b.0);
            if let Some((s, p)) = ball_edge(o, d, r, a, b) {
                if s <= lim && (o + d * s - p).dot(d) < 0.0 {
                    best = Some((s, p, t));
                }
            }
        }
    }
    best
}

fn ball_edge(o: Vec3, d: Vec3, r: f32, a: Vec3, b: Vec3) -> Option<(f32, Vec3)> {
    let ab = b - a;
    let ao = o - a;
    let ab2 = ab.length_squared();
    if ab2 < 1e-12 {
        return None;
    }
    let dp = d - ab * (d.dot(ab) / ab2);
    let op = ao - ab * (ao.dot(ab) / ab2);
    let qa = dp.length_squared();
    let mut best: Option<(f32, Vec3)> = None;
    if qa > 1e-9 {
        let qb = op.dot(dp);
        let qc = op.length_squared() - r * r;
        let disc = qb * qb - qa * qc;
        if disc >= 0.0 {
            let t = (-qb - disc.sqrt()) / qa;
            let k = (ao + d * t).dot(ab) / ab2;
            if t >= 0.0 && (0.0..=1.0).contains(&k) {
                best = Some((t, a + ab * k));
            }
        }
    }
    for e in [a, b] {
        let m = o - e;
        let qb = m.dot(d);
        let qc = m.length_squared() - r * r;
        let disc = qb * qb - qc;
        if disc >= 0.0 {
            let t = -qb - disc.sqrt();
            if t >= 0.0 && best.is_none_or(|b| t < b.0) {
                best = Some((t, e));
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A big heap is sorted by several threads; every triangle must still be
    /// where the tree says it is.
    #[test]
    fn a_big_heap_is_sorted_right() {
        let mut r = crate::rng::Rng::new(5);
        let mut some = || Vec3::new(r.range(-50.0, 50.0), r.range(-5.0, 5.0), r.range(-50.0, 50.0));
        let tris: Vec<Tri> = (0..250_000).filter_map(|_| {
            let (a, b, c) = (some(), some() * 0.01, some() * 0.01);
            Tri::new(a, a + b, a + c, 0, 0, false)
        }).collect();
        let b = Bvh::build(tris.clone());
        for t in tris.iter().step_by(997) {
            let mid = (t.a + t.b + t.c) / 3.0;
            let mut found = false;
            b.overlap(mid, mid, |o| found |= o.a == t.a && o.b == t.b && o.c == t.c);
            assert!(found, "lost the one at {mid}");
        }
    }
}
