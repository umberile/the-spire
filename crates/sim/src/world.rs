//! Several places at once, joined by doorways, and questions asked across them.

use crate::bvh::{Bvh, Tri};
use crate::geo::{Mat, Mesh};
use crate::level::*;
use glam::{Quat, Vec3};

#[derive(Default)]
pub struct World {
    pub name: &'static str,
    pub areas: Vec<Area>,
    pub meshes: Vec<Mesh>,
    pub bodies: Vec<BodyDef>,
    pub wicks: Vec<WickDef>,
    pub nodes: Vec<Node>,
    pub vigils: Vec<Vigil>,
    /// Whether you arrive already able to loose an ember (test room only).
    pub ignis: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub area: usize,
    pub pos: Vec3,
    pub normal: Vec3,
    pub dist: f32,
    pub piece: u32,
    pub mat: Mat,
    /// From where the ray began to where it ended up.
    pub via: Iso,
}

/// Where a straight path ends once doorways have had their say.
#[derive(Clone, Copy, Debug)]
pub struct Path {
    pub area: usize,
    pub pos: Vec3,
    pub via: Iso,
}

impl World {
    pub fn link(&mut self, a: (usize, &str), b: (usize, &str)) {
        let find = |w: &World, (ar, n): (usize, &str)| {
            w.areas[ar].portals.iter().position(|p| p.name == n).unwrap_or_else(|| panic!("no portal {n}"))
        };
        let (ia, ib) = (find(self, a), find(self, b));
        let (pa, pb) = (self.areas[a.0].portals[ia].pose, self.areas[b.0].portals[ib].pose);
        let flip = Iso::new(Vec3::ZERO, Quat::from_rotation_y(std::f32::consts::PI));
        for (from, to, ar, i, ta, ti) in [(pa, pb, a.0, ia, b.0, ib), (pb, pa, b.0, ib, a.0, ia)] {
            let p = &mut self.areas[ar].portals[i];
            p.to_area = ta;
            p.to_portal = ti;
            p.xf = from.inv().then(&flip).then(&to);
        }
    }

    pub fn area_named(&self, n: &str) -> Option<usize> {
        self.areas.iter().position(|a| a.name == n)
    }

    /// First doorway a straight move passes through, if nothing solid is asked about.
    pub fn first_crossing(&self, area: usize, a: Vec3, b: Vec3) -> Option<(f32, usize)> {
        let mut best: Option<(f32, usize)> = None;
        for (i, p) in self.areas[area].portals.iter().enumerate() {
            if p.to_area == usize::MAX {
                continue;
            }
            if let Some(t) = p.crossing(a, b) {
                if best.is_none_or(|x| t < x.0) {
                    best = Some((t, i));
                }
            }
        }
        best
    }

    /// Follow a straight move through any doorways.
    pub fn trace(&self, area: usize, a: Vec3, b: Vec3) -> Path {
        let mut out = Path { area, pos: b, via: Iso::ID };
        let mut from = a;
        for _ in 0..6 {
            let Some((t, i)) = self.first_crossing(out.area, from, out.pos) else { break };
            let p = &self.areas[out.area].portals[i];
            // Step just past the plane so the partner portal is not re-entered.
            from = p.xf.point(from.lerp(out.pos, t));
            out.pos = p.xf.point(out.pos);
            out.via = out.via.then(&p.xf);
            out.area = p.to_area;
            // Any point beyond the plane counts as in front of the partner.
            from += self.areas[out.area].portals[p.to_portal].normal() * 1e-4;
        }
        out
    }

    /// Nearest solid thing along a ray, looking through doorways.
    pub fn ray(&self, area: usize, o: Vec3, d: Vec3, max: f32) -> Option<Hit> {
        let (mut area, mut o, mut d) = (area, o, d);
        let mut via = Iso::ID;
        let mut gone = 0.0;
        for _ in 0..6 {
            let left = max - gone;
            let hit = self.areas[area].bvh.ray(o, d, left, true);
            let reach = hit.map_or(left, |h| h.0);
            if let Some((t, i)) = self.first_crossing(area, o, o + d * reach) {
                let p = &self.areas[area].portals[i];
                gone += t * reach;
                o = p.xf.point(o + d * (t * reach));
                d = p.xf.dir(d);
                via = via.then(&p.xf);
                area = p.to_area;
                o += self.areas[area].portals[p.to_portal].normal() * 1e-4;
                continue;
            }
            return hit.map(|(t, tr)| Hit {
                area,
                pos: o + d * t,
                normal: if tr.n.dot(d) < 0.0 { tr.n } else { -tr.n },
                dist: gone + t,
                piece: tr.piece,
                mat: Mat::from_u32(tr.mat as u32),
                via,
            });
        }
        None
    }

    /// What light coming the other way along a ray last touched, looking through
    /// doorways and glass. Also says whether glass was in the way.
    pub fn light_ray(&self, area: usize, o: Vec3, d: Vec3, max: f32) -> (Option<Seen>, bool) {
        let (mut area, mut o, mut d) = (area, o, d);
        let (mut left, mut glass) = (max, false);
        let is_glass = |t: &Tri| t.mat == Mat::Glass as u8;
        for _ in 0..4 {
            let bvh = &self.areas[area].bvh;
            let hit = bvh.ray_if(o, d, left, true, |t, _| !is_glass(t));
            let reach = hit.map_or(left, |h| h.0);
            let cross = self.first_crossing(area, o, o + d * reach);
            glass |= !self.areas[area].panes.is_empty() && bvh.ray_if(o, d, cross.map_or(reach, |c| c.0 * reach), true, |t, _| is_glass(t)).is_some();
            if let Some((t, i)) = cross {
                let p = &self.areas[area].portals[i];
                left -= t * reach;
                o = p.xf.point(o + d * (t * reach));
                d = p.xf.dir(d);
                area = p.to_area;
                o += self.areas[area].portals[p.to_portal].normal() * 1e-4;
                continue;
            }
            let seen = hit.map(|(t, tr)| {
                let away = tr.n.dot(d) > 0.0;
                Seen {
                    area,
                    pos: o + d * t,
                    normal: if away { -tr.n } else { tr.n },
                    back: away,
                    mat: Mat::from_u32(tr.mat as u32),
                    tint: Vec3::new(tr.tint[0] as f32, tr.tint[1] as f32, tr.tint[2] as f32) / 255.0,
                }
            });
            return (seen, glass);
        }
        (None, glass)
    }

    /// Collect the triangles near a mover at `at`. Standing in a doorway, the
    /// far side's floor and walls take over from whatever lies behind it here.
    pub fn gather(&self, area: usize, at: Vec3, lo: Vec3, hi: Vec3, out: &mut Vec<Tri>) {
        let a = &self.areas[area];
        let live = a.portals.iter().find(|p| {
            if p.to_area == usize::MAX {
                return false;
            }
            let l = p.local(at);
            l.z > -0.02 && l.z < 1.6 && p.inside(l, 0.05)
        });
        let Some(p) = live else {
            a.bvh.overlap(lo, hi, |t| out.push(*t));
            return;
        };
        let inv = p.pose.inv();
        a.bvh.overlap(lo, hi, |t| {
            let l = [inv.point(t.a), inv.point(t.b), inv.point(t.c)];
            let (mn, mx) = (l[0].min(l[1]).min(l[2]), l[0].max(l[1]).max(l[2]));
            let over = mx.x > -p.w * 0.5 + 0.02 && mn.x < p.w * 0.5 - 0.02 && mx.y > -0.6 && mn.y < p.h - 0.02;
            if mn.z >= -0.001 || !over {
                out.push(*t);
            } else {
                clip(*t, p.pose.p, p.normal(), out);
            }
        });
        let q = &self.areas[p.to_area].portals[p.to_portal];
        // The far side, brought over here.
        let back = p.xf.inv();
        let c = (lo + hi) * 0.5;
        let e = (hi - lo) * 0.5;
        let cc = p.xf.point(c);
        let ax = [p.xf.dir(Vec3::X), p.xf.dir(Vec3::Y), p.xf.dir(Vec3::Z)];
        let ee = ax[0].abs() * e.x + ax[1].abs() * e.y + ax[2].abs() * e.z;
        let mut far = Vec::new();
        self.areas[p.to_area].bvh.overlap(cc - ee, cc + ee, |t| clip(*t, q.pose.p, q.normal(), &mut far));
        out.extend(far.into_iter().map(|t| Tri {
            a: back.point(t.a),
            b: back.point(t.b),
            c: back.point(t.c),
            n: back.dir(t.n),
            ..t
        }));
    }
}

/// Something light bounced off. In the coordinates of its own place.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    pub area: usize,
    pub pos: Vec3,
    pub normal: Vec3,
    /// Seen from behind: the ray started inside something.
    pub back: bool,
    pub mat: Mat,
    pub tint: Vec3,
}

/// Keep the part of a triangle on the side the normal points to.
fn clip(t: Tri, o: Vec3, n: Vec3, out: &mut Vec<Tri>) {
    let v = [t.a, t.b, t.c];
    let d = v.map(|p| (p - o).dot(n));
    if d.iter().all(|&x| x >= -1e-4) {
        out.push(t);
        return;
    }
    if d.iter().all(|&x| x <= 1e-4) {
        return;
    }
    let mut poly: Vec<Vec3> = Vec::with_capacity(4);
    for i in 0..3 {
        let j = (i + 1) % 3;
        if d[i] >= 0.0 {
            poly.push(v[i]);
        }
        if (d[i] >= 0.0) != (d[j] >= 0.0) {
            poly.push(v[i].lerp(v[j], d[i] / (d[i] - d[j])));
        }
    }
    for k in 1..poly.len().saturating_sub(1) {
        if let Some(mut x) = Tri::new(poly[0], poly[k], poly[k + 1], t.piece, t.mat, t.plumb) {
            x.body = t.body;
            out.push(x);
        }
    }
}

/// An empty collision set, handy in tests.
pub fn no_tris() -> Bvh {
    Bvh::default()
}
