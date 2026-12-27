//! Sculpting: signed distance shapes turned into meshes, used for figures,
//! rocks and trees, where boxes would look like boxes.

use crate::geo::{Geo, Mat, Mesh, Vertex, pack_n};
use glam::{Vec2, Vec3};

pub fn sphere(p: Vec3, c: Vec3, r: f32) -> f32 {
    p.distance(c) - r
}
pub fn ellipsoid(p: Vec3, c: Vec3, r: Vec3) -> f32 {
    let q = p - c;
    let k0 = (q / r).length();
    let k1 = (q / (r * r)).length();
    if k1 < 1e-6 { -r.min_element() } else { k0 * (k0 - 1.0) / k1 }
}
/// Capsule whose radius changes from one end to the other.
pub fn limb(p: Vec3, a: Vec3, b: Vec3, ra: f32, rb: f32) -> f32 {
    let (pa, ba) = (p - a, b - a);
    let h = (pa.dot(ba) / ba.length_squared().max(1e-9)).clamp(0.0, 1.0);
    (pa - ba * h).length() - (ra + (rb - ra) * h)
}
pub fn boxd(p: Vec3, c: Vec3, e: Vec3, round: f32) -> f32 {
    let q = (p - c).abs() - (e - Vec3::splat(round));
    q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - round
}
/// Upright cone-like solid with elliptical section between two heights.
pub fn robe(p: Vec3, y0: f32, y1: f32, r0: Vec2, r1: Vec2) -> f32 {
    let t = ((p.y - y0) / (y1 - y0)).clamp(0.0, 1.0);
    let s = t * t * (3.0 - 2.0 * t);
    let r = r0.lerp(r1, s);
    let q = Vec2::new(p.x, p.z);
    let k = (q / r).length();
    let side = (k - 1.0) * r.min_element();
    let cap = (y0 - p.y).max(p.y - y1);
    side.max(cap)
}
pub fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}
pub fn smax(a: f32, b: f32, k: f32) -> f32 {
    -smin(-a, -b, k)
}

/// Turn a distance function into a mesh (naive surface nets).
pub fn sculpt(lo: Vec3, hi: Vec3, cell: f32, mat: Mat, tint: [f32; 3], f: &(dyn Fn(Vec3) -> f32 + Sync)) -> Mesh {
    sculpt_near(lo, hi, cell, 2.4, mat, tint, f)
}

/// The same, for a function that can be believed about how far off the surface
/// is: `trust` is how many times too large its answer may be. 1.2 costs about
/// half of what 2.4 does.
pub fn sculpt_near(lo: Vec3, hi: Vec3, cell: f32, trust: f32, mat: Mat, tint: [f32; 3], f: &(dyn Fn(Vec3) -> f32 + Sync)) -> Mesh {
    let size = hi - lo;
    let n = [
        (size.x / cell).ceil() as usize + 1,
        (size.y / cell).ceil() as usize + 1,
        (size.z / cell).ceil() as usize + 1,
    ];
    let at = |i: usize, j: usize, k: usize| lo + Vec3::new(i as f32, j as f32, k as f32) * cell;
    let id = |i: usize, j: usize, k: usize| (k * n[1] + j) * n[0] + i;
    let mut d = vec![0f32; n[0] * n[1] * n[2]];
    let slab = n[0] * n[1];
    std::thread::scope(|s| {
        let threads = std::thread::available_parallelism().map_or(4, |v| v.get()).min(8);
        let per = n[2].div_ceil(threads);
        for (t, chunk) in d.chunks_mut(slab * per).enumerate() {
            s.spawn(move || {
                // Far from the surface only the sign matters, so whole blocks
                // are settled by asking once in the middle.
                const B: usize = 4;
                let planes = chunk.len() / slab;
                let wide = cell * B as f32 * 0.866;
                for k0 in (0..planes).step_by(B) {
                    for j0 in (0..n[1]).step_by(B) {
                        for i0 in (0..n[0]).step_by(B) {
                            let mid = at(i0, j0, k0 + t * per) + Vec3::splat(cell * (B - 1) as f32 * 0.5);
                            let far = f(mid);
                            let far = (far.abs() > wide * trust).then_some(far);
                            for k in k0..(k0 + B).min(planes) {
                                for j in j0..(j0 + B).min(n[1]) {
                                    for i in i0..(i0 + B).min(n[0]) {
                                        chunk[(k * n[1] + j) * n[0] + i] = far.unwrap_or_else(|| f(at(i, j, k + t * per)));
                                    }
                                }
                            }
                        }
                    }
                }
            });
        }
    });
    let mut cell_vert = vec![u32::MAX; d.len()];
    let mut mesh = Mesh::default();
    let e = cell * 0.35;
    let c8 = |t: f32| (t.clamp(0.0, 1.0) * 255.0) as u8;
    let color = [c8(tint[0]), c8(tint[1]), c8(tint[2]), 255];
    for k in 0..n[2] - 1 {
        for j in 0..n[1] - 1 {
            for i in 0..n[0] - 1 {
                let mut v = [0f32; 8];
                let mut mask = 0;
                for (c, vc) in v.iter_mut().enumerate() {
                    *vc = d[id(i + (c & 1), j + ((c >> 1) & 1), k + (c >> 2))];
                    if *vc < 0.0 {
                        mask |= 1 << c;
                    }
                }
                if mask == 0 || mask == 255 {
                    continue;
                }
                let (mut sum, mut cnt) = (Vec3::ZERO, 0.0);
                for a in 0..8usize {
                    for bit in 0..3 {
                        let b = a | (1 << bit);
                        if b == a || (v[a] < 0.0) == (v[b] < 0.0) {
                            continue;
                        }
                        let t = v[a] / (v[a] - v[b]);
                        let c = |q: usize| Vec3::new((q & 1) as f32, ((q >> 1) & 1) as f32, (q >> 2) as f32);
                        sum += c(a).lerp(c(b), t);
                        cnt += 1.0;
                    }
                }
                let p = at(i, j, k) + sum / cnt * cell;
                let g = Vec3::new(
                    f(p + Vec3::X * e) - f(p - Vec3::X * e),
                    f(p + Vec3::Y * e) - f(p - Vec3::Y * e),
                    f(p + Vec3::Z * e) - f(p - Vec3::Z * e),
                )
                .normalize_or(Vec3::Y);
                let a = g.abs();
                let uv = if a.y > a.x && a.y > a.z {
                    [p.x, p.z]
                } else if a.x > a.z {
                    [p.z, -p.y]
                } else {
                    [p.x, -p.y]
                };
                cell_vert[id(i, j, k)] = mesh.verts.len() as u32;
                mesh.verts.push(Vertex { pos: p.into(), normal: pack_n(g, 0.0), uv, color, mat: mat as u32 });
            }
        }
    }
    let mut quad = |a: u32, b: u32, c: u32, e: u32, flip: bool| {
        if [a, b, c, e].contains(&u32::MAX) {
            return;
        }
        if flip {
            mesh.idx.extend([a, c, b, a, e, c]);
        } else {
            mesh.idx.extend([a, b, c, a, c, e]);
        }
    };
    for k in 1..n[2] - 1 {
        for j in 1..n[1] - 1 {
            for i in 1..n[0] - 1 {
                let s = d[id(i, j, k)] < 0.0;
                let cv = |a: usize, b: usize, c: usize| cell_vert[id(a, b, c)];
                if s != (d[id(i + 1, j, k)] < 0.0) {
                    quad(cv(i, j - 1, k - 1), cv(i, j, k - 1), cv(i, j, k), cv(i, j - 1, k), !s);
                }
                if s != (d[id(i, j + 1, k)] < 0.0) {
                    quad(cv(i - 1, j, k - 1), cv(i - 1, j, k), cv(i, j, k), cv(i, j, k - 1), !s);
                }
                if s != (d[id(i, j, k + 1)] < 0.0) {
                    quad(cv(i - 1, j - 1, k), cv(i, j - 1, k), cv(i, j, k), cv(i - 1, j, k), !s);
                }
            }
        }
    }
    drop_crumbs(mesh)
}

/// Make the part of a shape where `side` is below nothing out of something else,
/// and cut the triangles where the two meet, so that the join runs where it
/// ought to and not in steps from one corner to the next.
pub fn inlay(m: &mut Mesh, mat: Mat, side: impl Fn(Vec3, Vec3) -> f32) {
    let s: Vec<f32> = m.verts.iter().map(|v| side(v.p(), v.n())).collect();
    let old = std::mem::take(&mut m.idx);
    // Every corner may be needed once on either side.
    let mut twin = vec![u32::MAX; s.len()];
    let mut met = std::collections::HashMap::<(u32, u32, bool), u32>::new();
    let mut corner = |verts: &mut Vec<Vertex>, i: u32, inner: bool| {
        if !inner {
            return i;
        }
        if twin[i as usize] == u32::MAX {
            twin[i as usize] = verts.len() as u32;
            let v = verts[i as usize];
            verts.push(Vertex { mat: mat as u32, ..v });
        }
        twin[i as usize]
    };
    let mut between = |verts: &mut Vec<Vertex>, a: u32, b: u32, inner: bool| {
        let (a, b) = (a.min(b), a.max(b));
        *met.entry((a, b, inner)).or_insert_with(|| {
            let (v, w) = (verts[a as usize], verts[b as usize]);
            let (x, y) = (s[a as usize], s[b as usize]);
            let t = (x / (x - y)).clamp(0.03, 0.97);
            let mix = |p: [f32; 2], q: [f32; 2]| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
            // Laid out flat the same way as its neighbours, or near enough.
            verts.push(Vertex { pos: v.p().lerp(w.p(), t).into(), normal: pack_n(v.n().lerp(w.n(), t).normalize_or(Vec3::Y), 0.0), uv: mix(v.uv, w.uv), mat: if inner { mat as u32 } else { v.mat }, ..v });
            verts.len() as u32 - 1
        })
    };
    for t in old.chunks_exact(3) {
        let inner = [0, 1, 2].map(|k| s[t[k] as usize] < 0.0);
        if inner[0] == inner[1] && inner[1] == inner[2] {
            for i in t {
                let i = corner(&mut m.verts, *i, inner[0]);
                m.idx.push(i);
            }
            continue;
        }
        // One corner is on its own; turn it to the front.
        let k = (0..3).find(|k| inner[*k] != inner[(k + 1) % 3] && inner[*k] != inner[(k + 2) % 3]).unwrap();
        let (a, b, c, i) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3], inner[k]);
        let v = &mut m.verts;
        let (a1, ab, ac) = (corner(v, a, i), between(v, a, b, i), between(v, a, c, i));
        m.idx.extend([a1, ab, ac]);
        let (b1, c1, ab, ac) = (corner(v, b, !i), corner(v, c, !i), between(v, a, b, !i), between(v, a, c, !i));
        m.idx.extend([ab, b1, c1, ab, c1, ac]);
    }
}

/// Where a corner faces quite another way from everything round it, it is the
/// measuring that was at fault: a crease finer than the cells. It takes the way
/// its triangles face.
pub fn agree(m: &mut Mesh) {
    let mut sum = vec![Vec3::ZERO; m.verts.len()];
    for t in m.idx.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p());
        let n = (b - a).cross(c - a);
        t.iter().for_each(|i| sum[*i as usize] += n);
    }
    for (v, n) in m.verts.iter_mut().zip(sum) {
        let n = n.normalize_or_zero();
        if n != Vec3::ZERO && v.n().dot(n) < 0.80 {
            v.normal = pack_n(n, 0.0);
        }
    }
}

/// Sculpt directly into a builder.
pub fn sculpt_into(g: &mut Geo, lo: Vec3, hi: Vec3, cell: f32, f: &(dyn Fn(Vec3) -> f32 + Sync)) {
    let mut m = sculpt(lo, hi, cell, g.mat, g.tint, f);
    // Nothing this curved can be unwrapped without smears. (Something small
    // with a finer weave than usual keeps its own.)
    if g.uv_scale == 1.0 {
        for v in &mut m.verts {
            v.mat |= crate::geo::FROM_SIDES;
        }
    }
    g.add(&m);
}

/// Take away the points that make no difference: where a surface is flat to
/// within `tol`, evenly coloured and unfolded one way, it does with far fewer.
pub fn thin(m: &mut Mesh, tol: f32) {
    let way = |v: &Vertex| {
        let a = v.n().abs();
        if v.mat & crate::geo::FROM_SIDES != 0 { 3 } else if a.y > a.x && a.y > a.z { 0 } else if a.x > a.z { 1 } else { 2 }
    };
    // Colour can jump further between points that were far apart to begin with.
    let shade = if tol > 0.001 { 48 } else { 22 };
    for _ in 0..16 {
        let n = m.verts.len();
        // Which triangles meet at each point.
        let mut first = vec![0u32; n + 1];
        for i in &m.idx {
            first[*i as usize + 1] += 1;
        }
        for i in 0..n {
            first[i + 1] += first[i];
        }
        let (mut fill, mut at) = (first.clone(), vec![0u32; m.idx.len()]);
        for (k, i) in m.idx.iter().enumerate() {
            at[fill[*i as usize] as usize] = k as u32 / 3;
            fill[*i as usize] += 1;
        }
        let mut done = vec![false; n];
        let mut gone = vec![false; m.idx.len() / 3];
        let mut any = 0;
        let mut ring: Vec<(u32, u32)> = vec![];
        for v in 0..n {
            let around = &at[first[v] as usize..first[v + 1] as usize];
            if done[v] || !(3..=9).contains(&around.len()) {
                continue;
            }
            ring.clear();
            ring.extend(around.iter().map(|t| {
                let t = &m.idx[*t as usize * 3..][..3];
                let k = t.iter().position(|i| *i as usize == v).unwrap();
                (t[(k + 1) % 3], t[(k + 2) % 3])
            }));
            // Not at an edge, and not beside anything already moved.
            let whole = ring.iter().all(|(a, _)| !done[*a as usize] && ring.iter().filter(|(_, b)| a == b).count() == 1);
            let here = &m.verts[v];
            let (p, nor, w) = (here.p(), here.n(), way(here));
            let alike = |k: u32| {
                let o = &m.verts[k as usize];
                way(o) == w && o.mat == here.mat && o.n().dot(nor) > 0.95 && (0..3).all(|c| o.color[c].abs_diff(here.color[c]) < shade)
            };
            if !whole || !ring.iter().all(|(a, _)| alike(*a)) {
                continue;
            }
            let mut best: Option<(f32, u32)> = None;
            'to: for &(u, _) in &ring {
                let q = m.verts[u as usize].p();
                let far = q.distance(p);
                if best.is_some_and(|b| b.0 <= far) || (q - p).dot(nor).abs() > tol {
                    continue;
                }
                for &(a, b) in &ring {
                    if a == u || b == u {
                        continue;
                    }
                    let (a, b) = (m.verts[a as usize].p(), m.verts[b as usize].p());
                    let (new, old) = ((a - q).cross(b - q), (a - p).cross(b - p));
                    let long = a.distance_squared(b).max(a.distance_squared(q)).max(b.distance_squared(q));
                    if new.length() < 0.16 * long || new.dot(old) < 0.93 * new.length() * old.length() || (p - q).dot(new.normalize()).abs() > tol {
                        continue 'to;
                    }
                }
                // Two shared neighbours and no more, or the skin would pinch.
                let theirs = &at[first[u as usize] as usize..first[u as usize + 1] as usize];
                let shared = ring.iter().filter(|(a, _)| *a != u && theirs.iter().any(|t| m.idx[*t as usize * 3..][..3].contains(a))).count();
                if shared == 2 {
                    best = Some((far, u));
                }
            }
            let Some((_, u)) = best else { continue };
            for &t in around {
                let tri = &mut m.idx[t as usize * 3..][..3];
                if tri.contains(&u) {
                    gone[t as usize] = true;
                } else {
                    tri.iter_mut().filter(|i| **i as usize == v).for_each(|i| *i = u);
                }
            }
            done[v] = true;
            for (a, _) in &ring {
                done[*a as usize] = true;
            }
            any += 1;
        }
        m.idx = m.idx.chunks_exact(3).zip(&gone).filter(|(_, g)| !**g).flat_map(|(t, _)| t.iter().copied()).collect();
        // And the points nobody uses any more.
        let mut to = vec![u32::MAX; n];
        let mut kept = vec![];
        for i in &mut m.idx {
            let k = &mut to[*i as usize];
            if *k == u32::MAX {
                *k = kept.len() as u32;
                kept.push(m.verts[*i as usize]);
            }
            *i = *k;
        }
        m.verts = kept;
        if any * 40 < n {
            break;
        }
    }
}

/// Cutting and roughening can leave crumbs hanging in the air. Keep only the
/// parts that are a fair size next to the largest.
fn drop_crumbs(mesh: Mesh) -> Mesh {
    let mut root: Vec<u32> = (0..mesh.verts.len() as u32).collect();
    fn find(r: &mut [u32], mut i: u32) -> u32 {
        while r[i as usize] != i {
            r[i as usize] = r[r[i as usize] as usize];
            i = r[i as usize];
        }
        i
    }
    for t in mesh.idx.chunks_exact(3) {
        for k in 1..3 {
            let (a, b) = (find(&mut root, t[0]), find(&mut root, t[k]));
            root[a as usize] = b;
        }
    }
    let mut size = vec![0u32; mesh.verts.len()];
    for t in mesh.idx.chunks_exact(3) {
        size[find(&mut root, t[0]) as usize] += 1;
    }
    let big = size.iter().copied().max().unwrap_or(0);
    let mut out = Mesh::default();
    let mut to = vec![u32::MAX; mesh.verts.len()];
    for t in mesh.idx.chunks_exact(3) {
        if size[find(&mut root, t[0]) as usize] * 12 < big {
            continue;
        }
        for &i in t {
            if to[i as usize] == u32::MAX {
                to[i as usize] = out.verts.len() as u32;
                out.verts.push(mesh.verts[i as usize]);
            }
            out.idx.push(to[i as usize]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thinning_keeps_the_shape_and_leaves_no_holes() {
        let f = |p: Vec3| smin(boxd(p, Vec3::ZERO, Vec3::new(0.5, 0.2, 0.3), 0.05), sphere(p, Vec3::new(0.4, 0.3, 0.0), 0.25), 0.1);
        let mut m = sculpt(Vec3::splat(-0.8), Vec3::splat(0.8), 0.03, Mat::Carved, [1.0; 3], &f);
        let before = m.idx.len();
        thin(&mut m, 0.003);
        assert!(m.idx.len() * 2 < before, "{} of {before}", m.idx.len());
        let mut edges = std::collections::HashMap::new();
        for t in m.idx.chunks_exact(3) {
            let v = [0, 1, 2].map(|k| m.verts[t[k] as usize].p());
            assert!(f((v[0] + v[1] + v[2]) / 3.0).abs() < 0.012);
            for k in 0..3 {
                *edges.entry((t[k], t[(k + 1) % 3])).or_insert(0) += 1;
            }
        }
        assert!(edges.iter().all(|((a, b), n)| *n == 1 && edges.get(&(*b, *a)) == Some(&1)), "a hole");
    }
}
