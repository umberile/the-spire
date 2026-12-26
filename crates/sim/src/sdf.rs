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
                            let far = (far.abs() > wide * 2.4).then_some(far);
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
