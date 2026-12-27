//! Plainer copies of finely made things, for when they are too far off for
//! anybody to see what was left out.

use crate::geo::{pack_n, Mat, Mesh, Vertex};
use crate::world::World;
use glam::{Vec2, Vec3};
use std::collections::{HashMap, HashSet};

/// A mesh to draw in place of another from some way off.
#[derive(Clone, Debug)]
pub struct Plainer {
    pub mesh: usize,
    pub far: usize,
    /// From how far away, in metres.
    pub from: f32,
}

/// The same shape with everything that lies within one `cell` drawn together
/// into one point. It keeps its colours, its materials and the way it faces.
pub fn plainer(m: &Mesh, cell: f32) -> Mesh {
    // Where each lot of corners ends up. All sides of a thing share these, so
    // that no gaps open between them.
    let key = |v: &Vertex| (v.p() / cell).floor().as_ivec3().to_array();
    let mut spots: HashMap<[i32; 3], (Vec3, f32)> = HashMap::new();
    for v in &m.verts {
        let s = spots.entry(key(v)).or_insert((Vec3::ZERO, 0.0));
        *s = (s.0 + v.p(), s.1 + 1.0);
    }
    struct Lot {
        n: Vec3,
        color: [f32; 4],
        uv: Vec2,
        sway: f32,
        count: f32,
    }
    // What faces another way or is made of something else is kept apart.
    let mut lots: HashMap<([i32; 3], u32, u8), u32> = HashMap::new();
    let (mut made, mut at): (Vec<Lot>, Vec<([i32; 3], u32)>) = (vec![], vec![]);
    let to: Vec<u32> = m
        .verts
        .iter()
        .map(|v| {
            let (k, n) = (key(v), v.n());
            let a = n.abs();
            let axis = if a.x >= a.y && a.x >= a.z { 0 } else if a.y >= a.z { 1 } else { 2 };
            let side = axis * 2 + (n[axis as usize] < 0.0) as u8;
            let i = *lots.entry((k, v.mat, side)).or_insert_with(|| {
                made.push(Lot { n: Vec3::ZERO, color: [0.0; 4], uv: Vec2::from(v.uv), sway: v.sway(), count: 0.0 });
                at.push((k, v.mat));
                made.len() as u32 - 1
            });
            let l = &mut made[i as usize];
            l.n += n;
            l.count += 1.0;
            for (c, w) in l.color.iter_mut().zip(v.color) {
                *c += w as f32;
            }
            i
        })
        .collect();
    let verts = made
        .iter()
        .zip(&at)
        .map(|(l, (k, mat))| {
            let (p, n) = spots[k];
            Vertex { pos: (p / n).into(), normal: pack_n(l.n.normalize_or(Vec3::Y), l.sway), uv: l.uv.into(), color: l.color.map(|c| (c / l.count).round() as u8), mat: *mat }
        })
        .collect();
    let mut out = Mesh { verts, idx: vec![] };
    let mut had: HashSet<[u32; 3]> = HashSet::new();
    for t in m.idx.chunks_exact(3) {
        let o = [t[0], t[1], t[2]];
        // Lines of writing are thinner than the cells, and would come out as blots.
        if o.iter().all(|i| m.verts[*i as usize].mat == Mat::Ash as u32) {
            continue;
        }
        let t = o.map(|i| to[i as usize]);
        let p = t.map(|i| out.verts[i as usize].p());
        if (p[1] - p[0]).cross(p[2] - p[0]).length_squared() < 1e-14 {
            continue;
        }
        // Drawn in to a few corners, a small face can end up inside out.
        let facing = |p: [Vec3; 3], n: Vec3| (p[1] - p[0]).cross(p[2] - p[0]).dot(n);
        let own = o.map(|i| &m.verts[i as usize]);
        let mean = |v: [Vec3; 3]| v[0] + v[1] + v[2];
        let inside_out = facing(own.map(|v| v.p()), mean(own.map(|v| v.n()))) > 0.0 && facing(p, mean(t.map(|i| out.verts[i as usize].n()))) < 0.0;
        let t = if inside_out { [t[0], t[2], t[1]] } else { t };
        // Begun at its lowest corner, so that the same one is known again.
        let first = (0..3).min_by_key(|&i| t[i]).unwrap();
        let t = [t[first], t[(first + 1) % 3], t[(first + 2) % 3]];
        if had.insert(t) {
            out.idx.extend(t);
        }
    }
    out
}

impl World {
    /// Make a plainer copy of a mesh, for `from` metres away and further.
    pub fn plain(&mut self, mesh: usize, cell: f32, from: f32) {
        self.meshes.push(plainer(&self.meshes[mesh], cell));
        self.plainer.push(Plainer { mesh, far: self.meshes.len() - 1, from });
    }

    /// Which mesh to draw for `mesh`, or for whatever it is a copy of, from as
    /// far away as `off` says.
    pub fn mesh_from(&self, mesh: usize, off: impl Fn() -> f32) -> usize {
        let Some(own) = self.plainer.iter().find(|p| p.mesh == mesh || p.far == mesh).map(|p| p.mesh) else { return mesh };
        let off = off();
        self.plainer.iter().filter(|p| p.mesh == own && off >= p.from).max_by(|a, b| a.from.total_cmp(&b.from)).map_or(own, |p| p.far)
    }

    /// How far off across the ground a spot in one place is from a spot in
    /// another, as somebody looking through a doorway between them sees it. Two
    /// doorways off is further than anybody can see. How high up they are does
    /// not come into it, so that a head changes when its shoulders do.
    pub fn apart(&self, a: (usize, Vec3), b: (usize, Vec3)) -> f32 {
        let far = |p: Vec3| (p - b.1).with_y(0.0).length();
        if a.0 == b.0 {
            return far(a.1);
        }
        self.areas[a.0].portals.iter().filter(|p| p.to_area == b.0).map(|p| far(p.xf.point(a.1))).fold(1e6, f32::min)
    }
}
