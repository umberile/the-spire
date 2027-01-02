//! Several places at once, joined by doorways, and questions asked across them.

use crate::bvh::{Bvh, Tri};
use crate::geo::{Foliage, Leaf, Mat, Mesh};
use crate::level::*;
use glam::{Quat, Vec3};

#[derive(Default)]
pub struct World {
    pub name: &'static str,
    pub areas: Vec<Area>,
    /// Which of them a new game begins in.
    pub start: usize,
    pub meshes: Vec<Mesh>,
    /// Every leaf of every tree and hedge. See `Grove`.
    pub leaves: Vec<Leaf>,
    pub bodies: Vec<BodyDef>,
    pub wicks: Vec<WickDef>,
    pub nodes: Vec<Node>,
    pub rules: Vec<Rule>,
    pub parts: Vec<Part>,
    /// Those of them that are nowhere at all until they first stir: what comes
    /// in by a hole in the sky, and would be seen waiting outside it.
    pub shy: Vec<usize>,
    /// Meshes that throw no shadow, such as whatever the light is coming from.
    pub bright: Vec<usize>,
    /// Parts that can be aimed at, and walked through: rain, a cloud.
    pub thin: Vec<usize>,
    pub stopped: Vec<Stopped>,
    pub throws: Vec<Throw>,
    pub plates: Vec<Plate>,
    pub lenses: Vec<Lens>,
    pub mirrors: Vec<Mirror>,
    pub eyes: Vec<Eye>,
    pub tuned: Vec<Tuned>,
    pub echoes: Vec<Echo>,
    pub circles: Vec<Circle>,
    pub roses: Vec<Rose>,
    pub beds: Vec<Bed>,
    pub seats: Vec<Seat>,
    pub rounds: Vec<Round>,
    pub tunes: Vec<Tune>,
    pub auditors: Vec<Auditor>,
    pub cradles: Vec<Cradle>,
    pub tolls: Vec<Toll>,
    pub strikes: Vec<Strikes>,
    pub dials: Vec<crate::dials::Dial>,
    pub spans: Vec<crate::dials::Span>,
    pub damp: Vec<Damp>,
    pub penned: Vec<Penned>,
    pub shoals: Vec<Shoal>,
    pub people: Vec<Person>,
    pub statues: Vec<Statue>,
    /// What some of the meshes look like from far enough away.
    pub plainer: Vec<crate::plainer::Plainer>,
    /// Where trespassers are shown back to, what is said, and what is left in
    /// their hand.
    pub harbour: Option<(usize, Iso)>,
    pub courtesies: &'static [&'static str],
    pub slip: Option<&'static str>,
    /// The bell that rings itself once a city has its voice back.
    pub great: Vec<usize>,
    /// And who is heard now and then after that.
    pub haunts: Vec<crate::harbour::Haunt>,
    pub wild: Vec<crate::harbour::Wild>,
    pub drones: Vec<crate::harbour::Droning>,
    /// What you arrive already knowing (test room only).
    pub known: Vec<Art>,
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub area: usize,
    pub pos: Vec3,
    pub normal: Vec3,
    pub dist: f32,
    pub piece: u32,
    pub mat: Mat,
    /// The loose thing or moving part it belongs to, or `u32::MAX`.
    pub body: u32,
    /// It is part of a plumb plate.
    pub plumb: bool,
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
        for (ar, i) in [(a.0, ia), (b.0, ib)] {
            self.areas[ar].portals[i].lid = self.roofed_beyond(ar, i);
        }
    }

    /// Would sunlight coming in by this opening have had to pass through
    /// something in the place beyond?
    fn roofed_beyond(&self, area: usize, i: usize) -> bool {
        let (a, p) = (&self.areas[area], &self.areas[area].portals[i]);
        if a.env.sun == Vec3::ZERO || p.normal().dot(a.env.sun_dir) >= 0.0 {
            return false;
        }
        let (o, d) = (&self.areas[p.to_area], p.xf.dir(a.env.sun_dir));
        // Walls that nobody can ever reach were never made solid, but they
        // keep the light out like any others.
        let shell: Vec<Tri> = o
            .pieces
            .iter()
            .filter(|p| !p.solid && p.support == Support::Shell)
            .flat_map(|p| o.mesh.idx[p.first as usize..(p.first + p.count) as usize].chunks_exact(3))
            .filter_map(|t| {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| o.mesh.verts[i as usize].p());
                Tri::new(a, b, c, 0, 0, false)
            })
            .collect();
        let mut open = 0;
        for x in 0..5 {
            for y in 0..5 {
                let l = Vec3::new((x as f32 / 4.0 - 0.5) * p.w * 0.9, p.h * (0.05 + 0.9 * y as f32 / 4.0), -0.05);
                let from = p.xf.point(p.pose.point(l));
                open += (o.bvh.ray(from, d, 800.0, true).is_none() && !shell.iter().any(|t| t.ray(from, d, 800.0, true).is_some())) as i32;
            }
        }
        open < 13
    }

    /// Keep these leaves for a grove, in no order at all: see `Grove::leaves`.
    pub fn grow(&mut self, f: Foliage, seed: u64) -> (usize, usize) {
        let (first, n) = (self.leaves.len(), f.all.len());
        let mut r = crate::rng::Rng::new(seed ^ 0x5eed_1eaf);
        self.leaves.extend(f.all);
        for i in (1..n).rev() {
            self.leaves.swap(first + i, first + r.int(i + 1));
        }
        (first, n)
    }

    /// Take in everything from another world. Its places keep their names.
    pub fn absorb(&mut self, mut o: World) {
        let (a0, m0, b0, n0, p0) = (self.areas.len(), self.meshes.len(), self.bodies.len(), self.nodes.len(), self.parts.len());
        let l0 = self.leaves.len();
        for a in &mut o.areas {
            for p in a.portals.iter_mut().filter(|p| p.to_area != usize::MAX) {
                p.to_area += a0;
            }
            for g in &mut a.groves {
                g.wood.iter_mut().flatten().for_each(|m| *m += m0);
                g.leaves.0 += l0;
                g.on = g.on.map(|p| p + p0);
            }
            for s in &mut a.scatter {
                s.mesh += m0;
                s.far = s.far.map(|(m, d)| (m + m0, d));
            }
            for s in &mut a.signs {
                s.on = s.on.map(|p| p + p0);
            }
            for t in &mut a.interacts {
                if let Verb::Ring { node, .. } = &mut t.verb {
                    *node += n0;
                }
            }
        }
        o.bodies.iter_mut().for_each(|b| (b.area, b.mesh) = (b.area + a0, b.mesh + m0));
        o.nodes.iter_mut().for_each(|n| (n.area, n.mesh) = (n.area + a0, n.mesh + m0));
        for k in &mut o.wicks {
            k.area += a0;
            k.body = k.body.map(|b| b + b0);
            k.part = k.part.map(|p| p + p0);
            k.mesh = k.mesh.map(|(m, i)| (m + m0, i));
        }
        for p in &mut o.parts {
            p.area += a0;
            p.mesh += m0;
            p.hull = p.hull.map(|m| m + m0);
            p.on = p.on.map(|k| k + p0);
        }
        self.shy.extend(o.shy.iter().map(|k| k + p0));
        self.thin.extend(o.thin.iter().map(|k| k + p0));
        self.bright.extend(o.bright.iter().map(|m| m + m0));
        o.plates.iter_mut().for_each(|x| x.area += a0);
        o.lenses.iter_mut().for_each(|x| (x.area, x.on) = (x.area + a0, x.on.map(|p| p + p0)));
        o.eyes.iter_mut().for_each(|x| x.area += a0);
        o.tuned.iter_mut().for_each(|x| x.area += a0);
        o.echoes.iter_mut().for_each(|x| x.area += a0);
        o.circles.iter_mut().for_each(|x| x.area += a0);
        o.roses.iter_mut().for_each(|x| (x.area, x.part) = (x.area + a0, x.part.map(|p| p + p0)));
        o.beds.iter_mut().for_each(|x| x.area += a0);
        o.seats.iter_mut().for_each(|x| x.area += a0);
        o.rounds.iter_mut().for_each(|x| x.area += a0);
        o.tunes.iter_mut().for_each(|x| x.area += a0);
        o.auditors.iter_mut().for_each(|x| (x.area, x.body, x.head, x.dark) = (x.area + a0, x.body + m0, x.head + m0, x.dark + m0));
        o.people.iter_mut().for_each(|x| (x.area, x.body, x.head) = (x.area + a0, x.body + m0, x.head + m0));
        o.statues.iter_mut().for_each(|x| (x.area, x.mesh, x.cast) = (x.area + a0, x.mesh + m0, x.cast + m0));
        o.cradles.iter_mut().for_each(|x| (x.body, x.node) = (x.body + b0, x.node + n0));
        o.penned.iter_mut().for_each(|x| x.body += b0);
        o.stopped.iter_mut().flat_map(|x| &mut x.parts).for_each(|x| *x += p0);
        o.throws.iter_mut().for_each(|x| x.part += p0);
        o.plainer.iter_mut().for_each(|x| (x.mesh, x.far) = (x.mesh + m0, x.far + m0));
        o.haunts.iter_mut().for_each(|x| x.area += a0);
        o.wild.iter_mut().for_each(|x| x.area += a0);
        o.drones.iter_mut().for_each(|x| x.area += a0);
        o.dials.iter_mut().for_each(|x| x.area += a0);
        o.strikes.iter_mut().for_each(|x| x.area += a0);
        o.shoals.iter_mut().for_each(|x| (x.area, x.mesh) = (x.area + a0, x.mesh + m0));
        self.great.extend(o.great.iter().map(|n| n + n0));
        if let Some((a, at)) = o.harbour {
            (self.harbour, self.courtesies, self.slip) = (Some((a + a0, at)), o.courtesies, o.slip);
        }
        self.areas.append(&mut o.areas);
        self.auditors.append(&mut o.auditors);
        self.people.append(&mut o.people);
        self.statues.append(&mut o.statues);
        self.plainer.append(&mut o.plainer);
        self.cradles.append(&mut o.cradles);
        self.tolls.append(&mut o.tolls);
        self.strikes.append(&mut o.strikes);
        self.dials.append(&mut o.dials);
        self.spans.append(&mut o.spans);
        self.damp.append(&mut o.damp);
        self.penned.append(&mut o.penned);
        self.haunts.append(&mut o.haunts);
        self.wild.append(&mut o.wild);
        self.drones.append(&mut o.drones);
        self.shoals.append(&mut o.shoals);
        self.meshes.append(&mut o.meshes);
        self.leaves.append(&mut o.leaves);
        self.bodies.append(&mut o.bodies);
        self.wicks.append(&mut o.wicks);
        self.nodes.append(&mut o.nodes);
        self.rules.append(&mut o.rules);
        self.parts.append(&mut o.parts);
        self.stopped.append(&mut o.stopped);
        self.throws.append(&mut o.throws);
        self.plates.append(&mut o.plates);
        self.lenses.append(&mut o.lenses);
        self.mirrors.append(&mut o.mirrors);
        self.eyes.append(&mut o.eyes);
        self.tuned.append(&mut o.tuned);
        self.echoes.append(&mut o.echoes);
        self.circles.append(&mut o.circles);
        self.roses.append(&mut o.roses);
        self.beds.append(&mut o.beds);
        self.seats.append(&mut o.seats);
        self.rounds.append(&mut o.rounds);
        self.tunes.append(&mut o.tunes);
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
        self.ray_with(area, o, d, max, &|_, _, _, _| None)
    }

    /// The same, asking `more` about things that are not part of the walls.
    pub fn ray_with(&self, area: usize, o: Vec3, d: Vec3, max: f32, more: &dyn Fn(usize, Vec3, Vec3, f32) -> Option<(f32, Tri)>) -> Option<Hit> {
        let (mut area, mut o, mut d) = (area, o, d);
        let mut via = Iso::ID;
        let mut gone = 0.0;
        for _ in 0..6 {
            let left = max - gone;
            let mut hit = self.areas[area].bvh.ray(o, d, left, true).map(|(t, tr)| (t, *tr));
            hit = more(area, o, d, hit.map_or(left, |h| h.0)).or(hit);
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
                body: tr.body,
                plumb: tr.plumb,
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
                if !p.door.is_empty() || !self.areas[p.to_area].portals[p.to_portal].door.is_empty() {
                    // Shut, as far as standing light is concerned.
                    let n = p.normal();
                    return (Some(Seen { area, pos: o + d * (t * reach), normal: if n.dot(d) > 0.0 { -n } else { n }, back: false, mat: Mat::Wood, tint: Vec3::splat(0.25) }), glass);
                }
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
