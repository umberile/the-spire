//! The working parts of a place: what moves, what burns away, what feels
//! weight, where light goes, what answers a voice, and how things are learned.
//! Nothing in here knows which puzzle it belongs to.

use crate::body::Body;
use crate::bvh::Tri;
use crate::geo::Mat;
use crate::level::*;
use crate::player::{Input, Player};
use crate::sim::{Event, Sim, ABED, DT, RISING};
use crate::world::{Hit, World};
use glam::{Quat, Vec2, Vec3};

/// Triangles of part `k` carry this in `Tri::body`, plus `k`.
pub const PART: u32 = 1 << 24;
/// More than this and arms alone won't do it.
pub const HEAVY: f32 = 45.0;
/// How far Manus reaches, and how far a voice carries.
pub const REACH: f32 = 14.0;
pub const EARSHOT: f32 = 26.0;
/// Metres a sung note covers in a second.
pub const CARRIES: f32 = 17.0;
/// How far off a plumb plate can still be made out.
pub const PLUMB: f32 = 70.0;
/// Weight of the traveller, boots and all.
pub const TRAVELLER: f32 = 80.0;

/// Where a part has got to.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Moving {
    pub x: f32,
    pub to: f32,
    pub v: f32,
    /// Cloth: where it caught, across and up from its middle, and how hot it
    /// is before that.
    pub at: Vec2,
    pub heat: f32,
    pub lit: bool,
}

/// The shape of a part, where it is now.
pub struct Shape {
    base: Vec<Tri>,
    pub now: Vec<Tri>,
    pub lo: Vec3,
    pub hi: Vec3,
}

/// A light that keeps you company, or waits where it was sent.
#[derive(Clone, Copy, Debug)]
pub struct Wisp {
    pub area: usize,
    pub pos: Vec3,
    pub vel: Vec3,
    pub away: Option<Vec3>,
    pub age: f32,
}

/// A sung note, spreading.
#[derive(Clone, Copy, Debug)]
pub struct Pulse {
    pub area: usize,
    pub pos: Vec3,
    pub r: f32,
    /// The one thing that will answer it in words, and the words.
    pub word: Option<(usize, &'static str)>,
}

#[derive(Clone, Copy, Debug)]
pub struct Beam {
    pub area: usize,
    pub a: Vec3,
    pub b: Vec3,
}

/// What an outstretched hand would take hold of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Aim {
    Body(usize),
    Part(usize),
    Node(usize),
    /// A plumb plate: which of `World::roses`, or none in particular.
    Rose(Option<usize>),
    Nothing,
}

/// Somebody in one of `World::seats`.
#[derive(Clone, Copy, Debug)]
pub struct Seated {
    pub seat: usize,
    pub age: f32,
    /// How far into it, 0 to 1, now and a tick ago.
    pub down: f32,
    pub was: f32,
    pub rising: bool,
}
/// Seconds that sitting down takes.
const SETTLING: f32 = 1.3;

impl Seated {
    /// Down, and free to look about.
    pub fn settled(&self) -> bool {
        self.age > SETTLING
    }
}

impl World {
    pub fn part(&self, id: &str) -> Option<usize> {
        self.parts.iter().position(|p| p.id == id)
    }
}

impl Shape {
    /// How many triangles there are to bump into.
    pub fn tris(&self) -> usize {
        self.base.len()
    }
}

pub fn shapes(w: &World) -> Vec<Shape> {
    w.parts
        .iter()
        .map(|p| {
            let mut base = vec![];
            if p.solid {
                let m = &w.meshes[p.hull.unwrap_or(p.mesh)];
                for t in m.idx.chunks_exact(3) {
                    let v = [t[0], t[1], t[2]].map(|i| m.verts[i as usize]);
                    base.extend(Tri::new(v[0].p(), v[1].p(), v[2].p(), u32::MAX, v[0].mat as u8, p.plumb && v[0].mat as u8 == Mat::Slate as u8));
                }
            }
            Shape { now: base.clone(), base, lo: Vec3::ZERO, hi: Vec3::ZERO }
        })
        .collect()
}

/// Farthest a fire has to travel to finish a cloth that caught at `at`.
pub fn far_corner(half: Vec2, at: Vec2) -> f32 {
    (half + at.abs()).length()
}

impl Sim {
    pub fn knows(&self, a: Art) -> bool {
        self.flags.contains(a.flag())
    }

    /// Open every door and burn every hanging, for checking what is behind them.
    /// Nothing in the game does this.
    pub fn open_all(&mut self) {
        let w = self.world.clone();
        for (k, p) in w.parts.iter().enumerate() {
            match (p.motion, p.by) {
                (Motion::Spin { .. } | Motion::Run { .. } | Motion::Climb { .. } | Motion::Along { .. }, _) | (_, Drive::Hand) => continue,
                (Motion::Burn { .. }, _) => {
                    self.parts[k].lit = false;
                    self.flags.insert(format!("burnt:{}", p.id));
                }
                (_, Drive::Flag(f)) => {
                    self.flags.insert(f.into());
                }
                (_, Drive::Plate(id)) => self.flags.extend(w.plates.iter().filter(|q| q.id == id).map(|q| q.flag.to_string())),
                (_, Drive::Eye(id)) => self.flags.extend(w.eyes.iter().filter(|q| q.id == id).map(|q| q.flag.to_string())),
                // What comes and goes by itself is not a door.
                (Motion::Here, _) => continue,
                _ => {}
            }
            (self.parts[k].x, self.parts[k].to) = (1.0, 1.0);
            self.poses[k] = self.part_pose(k);
            self.reshape(k);
        }
        self.prev_poses.clone_from(&self.poses);
    }

    /// Put one part where it would be at `x`, burning if it is cloth. For pictures.
    pub fn put_part(&mut self, k: usize, x: f32) {
        (self.parts[k].x, self.parts[k].to) = (x, x);
        self.parts[k].lit = matches!(self.world.parts[k].motion, Motion::Burn { .. }) && x < 1.0;
        for j in k..self.parts.len() {
            if j == k || self.world.parts[j].on == Some(k) {
                self.poses[j] = self.part_pose(j);
                self.prev_poses[j] = self.poses[j];
                self.reshape(j);
            }
        }
    }

    /// Where a part is, given where whatever it is fixed to has got to.
    pub fn part_pose(&self, k: usize) -> Iso {
        let p = &self.world.parts[k];
        let own = p.pose_at(self.parts[k].x);
        p.on.map_or(own, |j| own.then(&self.world.parts[j].pose.inv()).then(&self.poses[j]))
    }

    /// Not stirred yet, and not to be seen until it has: this part, or whatever
    /// it is fixed to.
    pub fn nowhere(&self, k: usize) -> bool {
        self.parts[k].x == 0.0 && self.world.shy.contains(&k) || self.world.parts[k].on.is_some_and(|j| self.nowhere(j))
    }

    /// Put a part's triangles where the part is.
    pub(crate) fn reshape(&mut self, k: usize) {
        let iso = self.poses[k];
        let gone = match self.world.parts[k].motion {
            Motion::Burn { .. } => self.parts[k].x > 0.5,
            Motion::Here => self.parts[k].x < 0.5,
            _ => self.nowhere(k),
        };
        let s = &mut self.shapes[k];
        s.now.clear();
        (s.lo, s.hi) = (Vec3::MAX, Vec3::MIN);
        if gone {
            return;
        }
        for t in &s.base {
            let t = Tri { a: iso.point(t.a), b: iso.point(t.b), c: iso.point(t.c), n: iso.dir(t.n), body: PART | k as u32, ..*t };
            s.lo = s.lo.min(t.lo());
            s.hi = s.hi.max(t.hi());
            s.now.push(t);
        }
    }

    /// Moving parts near a box, those just beyond a doorway included.
    pub(crate) fn parts_near(&self, area: usize, lo: Vec3, hi: Vec3, out: &mut Vec<Tri>) {
        parts_near(&self.world, &self.shapes, area, lo, hi, out)
    }

    /// Nearest thing along a ray: walls, moving parts and, if asked, loose things.
    pub fn cast(&self, area: usize, o: Vec3, d: Vec3, max: f32, loose: bool) -> Option<Hit> {
        self.world.ray_with(area, o, d, max, &|ar, o, d, max| {
            let mut best: Option<(f32, Tri)> = None;
            let mut far = max;
            let inv = d.map(|v| 1.0 / if v.abs() < 1e-9 { 1e-9 } else { v });
            for (p, s) in self.world.parts.iter().zip(&self.shapes) {
                if p.area != ar || s.now.is_empty() {
                    continue;
                }
                let (a, b) = ((s.lo - o) * inv, (s.hi - o) * inv);
                if a.min(b).max_element().max(0.0) > a.max(b).min_element().min(far) {
                    continue;
                }
                for t in &s.now {
                    if let Some(l) = t.ray(o, d, far, true) {
                        far = l;
                        best = Some((l, *t));
                    }
                }
            }
            if loose {
                let mut tris = vec![];
                for (i, b) in self.bodies.iter().enumerate() {
                    let h = self.world.bodies[i].half;
                    if b.area != ar || self.held.is_some_and(|x| x.0 == i) {
                        continue;
                    }
                    let along = (b.pos - o).dot(d).clamp(0.0, far);
                    if (o + d * along).distance(b.pos) <= h.length() {
                        b.tris(h, i as u32, self.world.bodies[i].sound as u8, &mut tris);
                    }
                }
                for t in &tris {
                    if let Some(l) = t.ray(o, d, far, true) {
                        far = l;
                        best = Some((l, *t));
                    }
                }
            }
            best
        })
    }

    // ---- Things that move ----

    pub(crate) fn move_parts(&mut self) {
        let w = self.world.clone();
        self.prev_poses.clone_from(&self.poses);
        // Nobody is carried twice in one go, even through a doorway.
        let mut carried = false;
        let mut taken = vec![false; self.bodies.len()];
        for (k, p) in w.parts.iter().enumerate() {
            let was = self.parts[k];
            let m = &mut self.parts[k];
            match p.by {
                Drive::Flag(f) => m.to = self.flags.contains(f) as u8 as f32,
                Drive::Plate(id) => {
                    if let Some(i) = w.plates.iter().position(|q| q.id == id) {
                        let full = self.flags.contains(w.plates[i].flag);
                        m.to = if full { 1.0 } else { (self.loads[i] / w.plates[i].need).min(0.96) };
                    }
                }
                Drive::Eye(id) => {
                    if let Some(i) = w.eyes.iter().position(|q| q.id == id) {
                        m.to = self.gaze[i];
                    }
                }
                Drive::While(a, b) => m.to = ((a.is_empty() || self.flags.contains(a)) && (b.is_empty() || !self.flags.contains(b))) as u8 as f32,
                Drive::Hours(d, table) => {
                    let was = self.parts[k];
                    self.parts[k].to = self.by_the_hour(d, table, &was);
                }
                Drive::Shadow(d) => {
                    let now = self.hour_of(d);
                    let m = &mut self.parts[k];
                    m.x += ((now - m.x) / 24.0).round() * 24.0;
                    m.to = now;
                }
                Drive::Any(fs) => m.to = fs.iter().any(|f| self.flags.contains(*f)) as u8 as f32,
                Drive::Hand | Drive::Heat => {}
            }
            let m = &mut self.parts[k];
            match p.motion {
                Motion::Spin { .. } | Motion::Run { .. } => {
                    m.v += (m.to - m.v).clamp(-p.speed * DT, p.speed * DT);
                    m.x += m.v * DT;
                }
                Motion::Burn { .. } => {
                    if m.lit {
                        m.x = (m.x + p.speed * DT).min(1.0);
                    }
                    m.v = (m.x - was.x) / DT;
                }
                Motion::Here => {
                    if m.x != m.to {
                        m.x = m.to;
                        self.reshape(k);
                    }
                    continue;
                }
                _ => {
                    m.x += (m.to - m.x).clamp(-p.speed * DT, p.speed * DT);
                    m.v = (m.x - was.x) / DT;
                }
            }
            let m = *m;
            // It has come to rest once it has all but stopped. What follows a slow
            // thing catches up with it on every tick, and must not say so each time.
            let slow = 0.1 * p.speed;
            if was.v.abs() > slow && m.v.abs() <= slow && !matches!(p.motion, Motion::Spin { .. } | Motion::Run { .. } | Motion::Burn { .. }) && !self.about_to_catch(p) {
                self.events.push(Event::Stops { area: p.area, pos: self.poses[k].p, noise: p.noise });
            }
            let towed = p.on.is_some_and(|j| self.poses[j].p != self.prev_poses[j].p || self.poses[j].q != self.prev_poses[j].q);
            if m.x == was.x && !towed {
                continue;
            }
            let old = self.poses[k];
            let new = self.part_pose(k);
            self.poses[k] = new;
            if let Motion::Run { by } = p.motion {
                // Begun again: it was never seen to go back.
                self.prev_poses[k].p -= by * (m.x.floor() - was.x.floor());
            }
            if was.v == 0.0 && m.x != was.x {
                self.events.push(Event::Starts { area: p.area, pos: new.p, noise: p.noise });
            }
            if let Motion::Burn { .. } = p.motion {
                if (was.x <= 0.5) != (m.x <= 0.5) {
                    self.reshape(k);
                }
                if m.x >= 1.0 {
                    self.flags.insert(format!("burnt:{}", p.id));
                }
                continue;
            }
            let (lo, hi) = (self.shapes[k].lo, self.shapes[k].hi);
            self.reshape(k);
            if !p.solid || w.thin.contains(&k) {
                continue;
            }
            // Whoever and whatever stands on it goes with it.
            let rides = p.motion.rides();
            let aboard = |area: usize, q: Vec3| rides && area == p.area && q.cmpge(lo).all() && q.x <= hi.x && q.z <= hi.z && q.y <= hi.y + 2.5;
            let step = |q: Vec3| new.point(old.inv().point(q)) - q;
            if rides && (hi - lo).x.min((hi - lo).z) > 3.0 {
                // The draught of something that size puts out lamps as it goes
                // by. They are seen to again once it is home.
                let (mid, home) = ((lo + hi) * 0.5, m.x == 0.0);
                for i in 0..self.wicks.len() {
                    let d = &w.wicks[i];
                    if d.area != p.area || !matches!(d.fuel, Fuel::Lamp | Fuel::Shaded) || d.body.is_some() || d.part.is_some() {
                        continue;
                    }
                    if home {
                        self.wicks[i].lit |= d.lit;
                    } else if self.wicks[i].lit && m.x > was.x && d.pos.y < hi.y && d.pos.distance(mid.with_y(d.pos.y)) < 6.0 && d.pos.y > lo.y {
                        self.wicks[i].lit = false;
                        self.events.push(Event::Snuffed { area: p.area, pos: d.pos });
                    }
                }
            }
            let me = &self.player;
            if !carried && me.area == p.area && ((me.grounded && me.on == PART | k as u32) || aboard(me.area, me.pos + Vec3::Y * 0.02)) {
                let from = me.eye();
                let d = step(me.pos);
                // Somebody whose floor a plumb plate is leans as it leans.
                let turn = (new.q * old.q.inverse()).normalize();
                if p.plumb && !me.loose && me.on == PART | k as u32 && me.tip >= 1.0 && turn.dot(Quat::IDENTITY).abs() < 0.999_999_99 {
                    if let Some(n) = self.stands_on_plate(k, &old) {
                        // It went a little way round while they were falling to it.
                        let right = Quat::IDENTITY.slerp(Quat::from_rotation_arc(me.up(), n), 0.05);
                        self.player.frame = (turn * right * self.player.frame).normalize();
                    }
                }
                self.player.pos += d;
                carried = true;
                if let Motion::Along { .. } = p.motion {
                    // They look where they are going.
                    let f = (turn * Vec3::NEG_Z).with_y(0.0);
                    self.player.yaw = (self.player.yaw + (-f.x).atan2(-f.z)).rem_euclid(std::f32::consts::TAU);
                }
                // Half-way up, and going as fast as it ever will.
                if let Some(t) = w.throws.iter().find(|t| t.part == k && was.x <= 0.6 && m.x > 0.6) {
                    let at = new.inv().point(self.player.pos);
                    if at.cmpge(t.lo).all() && at.cmple(t.hi).all() {
                        self.player.vel = t.vel;
                        self.player.grounded = false;
                        self.player.on = u32::MAX;
                        self.events.push(Event::Thrown);
                    }
                }
                if let Some((_, i)) = w.first_crossing(p.area, from, from + d) {
                    let q = &w.areas[p.area].portals[i];
                    self.player.transform(&q.xf, q.to_area);
                    self.came_through(q.xf);
                }
            }
            for t in w.throws.iter().filter(|t| t.part == k && was.x <= 0.6 && m.x > 0.6) {
                for b in self.bodies.iter_mut().filter(|b| b.area == p.area) {
                    let at = new.inv().point(b.pos);
                    if at.cmpge(t.lo).all() && at.cmple(t.hi).all() {
                        (b.vel, b.still) = (t.vel, 0.0);
                    }
                }
            }
            for i in 0..self.bodies.len() {
                let b = &mut self.bodies[i];
                if b.area != p.area {
                    continue;
                }
                if aboard(b.area, b.pos) && !taken[i] {
                    taken[i] = true;
                    let to = b.pos + step(b.pos);
                    let path = w.trace(b.area, b.pos, to);
                    if path.area != b.area {
                        let was = &mut self.prev_bodies[i];
                        *was = Body { area: path.area, pos: path.via.point(was.pos), rot: path.via.q * was.rot, ..*was };
                        b.vel = path.via.dir(b.vel);
                        b.rot = (path.via.q * b.rot).normalize();
                    }
                    (b.area, b.pos) = (path.area, path.pos);
                    b.still = b.still.min(0.3);
                } else if b.pos.cmpge(lo - 0.6).all() && b.pos.cmple(hi + 0.6).all() {
                    b.still = 0.0;
                }
            }
        }
    }

    /// The way a plumb plate on this part faces, if it is the traveller's up.
    fn stands_on_plate(&self, k: usize, at: &Iso) -> Option<Vec3> {
        self.world.roses.iter().filter(|r| r.part == Some(k)).map(|r| at.dir(r.pose.dir(Vec3::Z))).find(|n| n.dot(self.player.up()) > 0.98)
    }

    /// Whether it waits on a plate that has all it needs and is a moment from
    /// catching, which will move it the last of the way.
    fn about_to_catch(&self, p: &Part) -> bool {
        let Drive::Plate(id) = p.by else { return false };
        self.world.plates.iter().zip(&self.loads).any(|(q, l)| q.id == id && *l >= q.need * 0.96 && !self.flags.contains(q.flag))
    }

    /// Turn a part that turns by hand, pushing along `d` at a point on it.
    pub(crate) fn turn_part(&mut self, k: usize, at: Vec3, d: Vec3) {
        if let Motion::Step { axis, .. } = self.world.parts[k].motion {
            let iso = self.poses[k];
            let arm = (at - iso.p).cross(d).dot(iso.dir(axis));
            let m = &mut self.parts[k];
            m.to = m.to.round() + if arm < 0.0 { -1.0 } else { 1.0 };
        }
    }

    // ---- Weight ----

    pub(crate) fn weigh(&mut self) {
        let w = self.world.clone();
        for (i, p) in w.plates.iter().enumerate() {
            let within = |q: Vec3| q.cmpge(p.lo).all() && q.cmple(p.hi).all();
            let mut load = 0.0;
            for (k, b) in self.bodies.iter().enumerate() {
                if b.area == p.area && within(b.pos) && self.held.is_none_or(|h| h.0 != k) {
                    load += w.bodies[k].mass;
                }
            }
            let me = &self.player;
            if me.area == p.area && me.grounded && within(me.pos + Vec3::Y * 0.1) {
                load += TRAVELLER;
            }
            self.loads[i] += (load - self.loads[i]) * 0.12;
            if self.loads[i] >= p.need * 0.985 && self.flags.insert(p.flag.to_string()) {
                self.events.push(Event::Latch { area: p.area, pos: (p.lo + p.hi) * 0.5 });
                self.events.push(Event::Checkpoint);
            }
        }
    }

    // ---- Light ----

    /// Is anything giving light within `reach` of here?
    pub fn light_at(&self, area: usize, at: Vec3, reach: f32) -> bool {
        self.wisp.is_some_and(|l| l.area == area && l.pos.distance(at) < reach)
            || (0..self.wicks.len()).any(|i| {
                self.wicks[i].lit && {
                    let (a, p) = self.wick_pos(i);
                    a == area && p.distance(at) < reach
                }
            })
    }

    /// Send every lens's beam as far as it will go.
    pub fn shine(&mut self) {
        let w = self.world.clone();
        self.beams.clear();
        let mut met = vec![false; w.eyes.len()];
        for l in &w.lenses {
            let at = l.on.map_or(Iso::ID, |k| self.poses[k]);
            if !self.light_at(l.area, at.point(l.focus), 0.38) {
                continue;
            }
            let (mut at, mut d) = (at.point(l.pos), at.dir(l.dir));
            for _ in 0..12 {
                let hit = self.cast(l.area, at, d, 120.0, true).filter(|h| h.area == l.area);
                let end = hit.map_or(at + d * 120.0, |h| h.pos);
                for (e, m) in w.eyes.iter().zip(&mut met) {
                    if e.area == l.area && end.distance(e.pos) < e.radius && d.dot(e.axis) < -0.8 {
                        *m = true;
                    }
                }
                self.beams.push(Beam { area: l.area, a: at, b: end });
                let Some(h) = hit.filter(|h| h.body != u32::MAX && h.body & PART != 0) else { break };
                let k = (h.body & !PART) as usize;
                let Some(m) = w.mirrors.iter().find(|m| m.part == w.parts[k].id) else { break };
                let iso = self.poses[k];
                let n = iso.dir(m.normal);
                let q = iso.inv().point(h.pos) - m.at;
                let across = (q - m.normal * q.dot(m.normal)).abs();
                let flat = Vec2::new(Vec2::new(across.x, across.z).length(), across.y);
                if d.dot(n) > -0.05 || q.dot(m.normal).abs() > 0.03 || flat.cmpgt(m.half).any() {
                    break;
                }
                d = (d - n * 2.0 * d.dot(n)).normalize();
                at = h.pos + n * 0.004;
            }
        }
        for (i, e) in w.eyes.iter().enumerate() {
            let open = self.flags.contains(e.flag);
            let g = &mut self.gaze[i];
            *g = (*g + if met[i] || open { DT / 2.4 } else { -DT / 3.0 }).clamp(0.0, 1.0);
            if *g >= 1.0 && self.flags.insert(e.flag.to_string()) {
                self.events.push(Event::Latch { area: e.area, pos: e.pos });
                self.events.push(Event::Checkpoint);
            }
        }
    }

    // ---- A light of one's own ----

    /// Call it, send it to where you are looking, or call it back.
    pub(crate) fn will_o_wisp(&mut self) {
        let p = self.player;
        match &self.wisp {
            Some(l) if l.away.is_some() => {
                self.wisp = Some(Wisp { area: p.area, pos: p.eye() + p.look() * 1.2, vel: Vec3::ZERO, away: None, age: 0.0 });
            }
            None => {
                self.wisp = Some(Wisp { area: p.area, pos: p.eye() + p.look() * 0.6, vel: p.look() * 1.5, away: None, age: 0.0 });
            }
            Some(l) => {
                let l = *l;
                let hit = self.cast(p.area, p.eye(), p.look(), 18.0, true);
                let (area, via, to) = match hit {
                    Some(h) => (h.area, h.via, h.pos + h.normal * 0.30),
                    None => {
                        let t = self.world.trace(p.area, p.eye(), p.eye() + p.look() * 18.0);
                        (t.area, t.via, t.pos)
                    }
                };
                // Off a kerb or a sill is not far enough off the ground.
                let low = self.cast(area, to, Vec3::NEG_Y, 0.30, false).map_or(0.0, |h| 0.30 - h.dist);
                let to = to + Vec3::Y * low;
                self.wisp = Some(Wisp { area, pos: via.point(l.pos), vel: via.dir(l.vel), away: Some(to), age: l.age });
            }
        }
        self.events.push(Event::Wisp);
    }

    pub(crate) fn tend_wisp(&mut self) {
        let Some(mut l) = self.wisp else { return };
        let p = self.player;
        l.age += DT;
        let t = self.time as f32;
        let to = match l.away {
            Some(a) => a,
            None => {
                if l.area != p.area || l.pos.distance(p.eye()) > 14.0 {
                    (l.area, l.pos, l.vel) = (p.area, p.eye(), Vec3::ZERO);
                }
                let off = p.frame * (glam::Quat::from_rotation_y(p.yaw) * Vec3::new(0.52, 0.16, -0.85));
                // Not through the wall.
                let far = off.length();
                let room = self.cast(p.area, p.eye(), off / far, far + 0.2, false).map_or(far, |h| (h.dist - 0.2).max(0.1));
                p.eye() + off / far * room
            }
        };
        let to = to + Vec3::new((t * 1.3).sin() * 0.05, (t * 1.7).sin() * 0.06, (t * 1.1).cos() * 0.05);
        let want = ((to - l.pos) * 5.0).clamp_length_max(if l.away.is_some() { 11.0 } else { 9.0 });
        l.vel += (want - l.vel) * (1.0 - (-9.0 * DT).exp());
        l.pos += l.vel * DT;
        self.wisp = Some(l);
    }

    // ---- Force ----

    /// What force would act on, looking along the gaze.
    pub fn aim(&self) -> (Aim, Option<Hit>) {
        let p = &self.player;
        let (o, d) = (p.eye(), p.look());
        let hit = self.cast(p.area, o, d, REACH, true);
        if let Some(h) = hit.filter(|h| h.body != u32::MAX) {
            if h.body & PART == 0 && !self.hung(h.body as usize) {
                return (Aim::Body(h.body as usize), hit);
            }
            let k = (h.body & !PART) as usize;
            if h.body & PART != 0 && (self.world.parts[k].by == Drive::Hand || self.stopped(k).is_some()) {
                return (Aim::Part(k), hit);
            }
        }
        // What has stopped is waiting to be touched, and answers from further off.
        if let Some(h) = if hit.is_none() && !self.world.stopped.is_empty() { self.cast(p.area, o, d, 26.0, true) } else { None } {
            let k = (h.body & !PART) as usize;
            if h.body != u32::MAX && h.body & PART != 0 && self.stopped(k).is_some() {
                return (Aim::Part(k), Some(h));
            }
        }
        // Near enough counts, for small things.
        let end = hit.map_or(REACH, |h| h.dist);
        let path = self.world.trace(p.area, o, o + d * end);
        let (from, d2) = (path.via.point(o), path.via.dir(d));
        let mut best = (0.055f32, Aim::Nothing);
        for (i, b) in self.bodies.iter().enumerate() {
            let to = b.pos - from;
            let along = to.dot(d2);
            if b.area == path.area && !self.hung(i) && along > 0.3 && along < end + 0.6 && self.held.is_none_or(|h| h.0 != i) {
                let off = ((to - d2 * along).length() - self.world.bodies[i].half.min_element()).max(0.0) / along;
                if off < best.0 {
                    best = (off, Aim::Body(i));
                }
            }
        }
        for (i, n) in self.world.nodes.iter().enumerate() {
            let to = n.pose.p - from;
            let along = to.dot(d2);
            if n.area == path.area && along > 0.3 && along < end + 0.6 && (to - d2 * along).length() < 0.5 && best.1 == Aim::Nothing {
                best.1 = Aim::Node(i);
            }
        }
        (best.1, hit)
    }

    /// Whether a loose thing is shut in somewhere, and not to be had yet.
    pub fn penned(&self, body: usize) -> Option<&Penned> {
        self.world.penned.iter().find(|c| c.body == body && !self.flags.contains(c.until))
    }

    /// The same, saying so.
    fn refused(&mut self, body: usize) -> bool {
        let Some(text) = self.penned(body).map(|c| c.text) else { return false };
        self.events.push(Event::Fizzle);
        self.events.push(Event::Say(text));
        true
    }

    /// Which stopped thing this part is, or is some of.
    pub fn stopped(&self, k: usize) -> Option<usize> {
        self.world.stopped.iter().position(|s| s.parts.contains(&k) && (s.until.is_empty() || !self.flags.contains(s.until)))
    }

    /// Have it finish, or send it back.
    pub(crate) fn touch(&mut self, i: usize) {
        let w = self.world.clone();
        let s = &w.stopped[i];
        if !s.held.0.is_empty() && !self.flags.contains(s.held.0) {
            self.events.push(Event::Say(s.held.1));
            return;
        }
        let to = !self.flags.contains(s.flag);
        if let Err(text) = self.may(s, to, &|f| self.flags.contains(f)) {
            self.events.push(Event::Say(text));
        } else if to {
            self.flags.insert(s.flag.into());
        } else {
            self.flags.remove(s.flag);
        }
    }

    /// Whether anything is in its way, or anybody, going to or fro, if things
    /// were as `flag` says.
    fn may(&self, s: &Stopped, to: bool, flag: &dyn Fn(&str) -> bool) -> Result<(), &'static str> {
        if let Some(n) = s.needs.iter().find(|n| flag(n.0) != n.1) {
            return Err(n.2);
        }
        if let Some(n) = s.lets.iter().find(|n| to && flag(n.0) != n.1) {
            return Err(n.2);
        }
        if !s.with.0.is_empty() && flag(s.with.0) != to {
            return Err(s.with.1);
        }
        let p = &self.player;
        let aboard = p.grounded && s.parts.iter().any(|&k| p.on == PART | k as u32);
        if aboard && !s.bears.is_empty() {
            return Err(s.bears);
        }
        let here = p.area == self.world.parts[s.parts[0]].area;
        if here && !aboard && if to { &s.under } else { &s.behind }.iter().any(|(lo, hi)| p.pos.cmpge(*lo).all() && p.pos.cmple(*hi).all()) {
            return Err(s.mind);
        }
        Ok(())
    }

    /// A raised voice: everything that hears it turns over, all at once. What
    /// would be in the way of something else by then stays as it is.
    fn all_turn(&mut self) {
        let w = self.world.clone();
        let (area, eye) = (self.player.area, self.player.eye());
        let mut go: Vec<&Stopped> = w.stopped.iter().filter(|s| {
            let k = s.parts[0];
            s.hears
                && w.parts[k].area == area
                && (s.until.is_empty() || !self.flags.contains(s.until))
                && (s.held.0.is_empty() || self.flags.contains(s.held.0))
                && s.parts.iter().any(|&k| !self.shapes[k].now.is_empty() && eye.distance(eye.clamp(self.shapes[k].lo, self.shapes[k].hi)) < EARSHOT)
        }).collect();
        let mut why = None;
        loop {
            let then = |f: &str| self.flags.contains(f) != go.iter().any(|s| s.flag == f);
            let Some((i, text)) = go.iter().enumerate().find_map(|(i, s)| Some((i, self.may(s, !self.flags.contains(s.flag), &then).err()?))) else { break };
            why = why.or(Some(text));
            go.remove(i);
        }
        for s in &go {
            if !self.flags.remove(s.flag) {
                self.flags.insert(s.flag.into());
            }
        }
        if let Some(text) = why {
            self.events.push(Event::Say(text));
        }
    }

    pub(crate) fn take_hold(&mut self) {
        if let (Aim::Part(k), _) = self.aim() {
            if let Some(i) = self.stopped(k) {
                self.touch(i);
                return;
            }
        }
        if let (Aim::Body(i), hit) = self.aim() {
            if self.refused(i) {
                return;
            }
            let p = &self.player;
            // By the way it was seen, which may lead back into this same place.
            let via = match hit {
                Some(h) if h.body == i as u32 => h.via,
                _ => self.world.trace(p.area, p.eye(), p.eye() + p.look() * hit.map_or(REACH, |h| h.dist)).via,
            };
            let far = via.point(p.eye()).distance(self.bodies[i].pos);
            self.held = Some((i, via));
            self.mind = Some(far.clamp(1.3 + self.world.bodies[i].half.max_element() * 1.5, REACH - 3.0));
            self.bodies[i].still = 0.0;
            self.events.push(Event::Grip);
        } else {
            self.events.push(Event::Fizzle);
        }
    }

    /// Push at whatever is looked at: loose things, mechanisms, bells, flames.
    pub(crate) fn shove(&mut self) {
        let (what, hit) = self.aim();
        let p = self.player;
        let end = hit.map_or(REACH, |h| h.dist);
        let path = self.world.trace(p.area, p.eye(), p.eye() + p.look() * end);
        let d = path.via.dir(p.look());
        if let Aim::Body(i) = what {
            if self.refused(i) {
                return;
            }
        }
        self.events.push(Event::Shove);
        match what {
            Aim::Body(i) => {
                let m = self.world.bodies[i].mass;
                let b = &mut self.bodies[i];
                b.vel += (d + Vec3::Y * 0.12) * (520.0 / m).clamp(1.2, 9.0);
                b.still = 0.0;
            }
            Aim::Part(k) => match self.stopped(k) {
                Some(i) => self.touch(i),
                None => self.turn_part(k, hit.unwrap().pos, d),
            },
            Aim::Node(i) => self.strike(i, 3.2),
            Aim::Rose(_) | Aim::Nothing => {}
        }
        // Small flames do not stand up to it.
        let from = path.via.point(p.eye());
        for i in 0..self.wicks.len() {
            let f = self.world.wicks[i].fuel;
            let (a, at) = self.wick_pos(i);
            let along = (at - from).dot(d);
            if self.wicks[i].lit && a == path.area && matches!(f, Fuel::Candle | Fuel::Taper | Fuel::Lamp | Fuel::Shaded) && along > 0.0 && along < end + 0.3 && (from + d * along).distance(at) < 0.35 {
                self.wicks[i].lit = false;
                self.wicks[i].heat = 0.0;
                self.events.push(Event::Snuffed { area: a, pos: at });
            }
        }
    }

    // ---- The plumb line ----

    /// The plumb plate being looked at, where on it, and which way it faces,
    /// all as seen from here.
    pub fn sight(&self) -> Option<(Option<usize>, Vec3, Vec3)> {
        let p = &self.player;
        let (o, d) = (p.eye(), p.look());
        let straight = |d: Vec3| self.cast(p.area, o, d, PLUMB, true).filter(|h| h.plumb);
        let named = |h: &Hit| {
            (0..self.world.roses.len()).find(|&i| {
                let r = &self.world.roses[i];
                r.area == h.area && self.rose(i).p.distance(h.pos) < r.r * 1.3
            })
        };
        let answer = |h: Hit| {
            let back = h.via.inv();
            (named(&h), back.point(h.pos), back.dir(h.normal))
        };
        if let Some(h) = straight(d) {
            return Some(answer(h));
        }
        // Near enough counts, as long as it is really in view.
        let mut best = 0.045f32;
        let mut out = None;
        for (i, r) in self.world.roses.iter().enumerate().filter(|r| r.1.area == p.area) {
            let to = self.rose(i).p - o;
            let l = to.length();
            let off = ((to.normalize_or(d) - d).length() - r.r * 0.7 / l.max(0.1)).max(0.0);
            if l > PLUMB || off >= best {
                continue;
            }
            if let Some(h) = straight(to / l).filter(|h| (h.dist - l).abs() < 0.3) {
                best = off;
                out = Some(answer(h));
            }
        }
        out
    }

    /// Where plate `i` is now.
    pub fn rose(&self, i: usize) -> Iso {
        let r = &self.world.roses[i];
        r.part.map_or(r.pose, |k| r.pose.then(&self.poses[k]))
    }

    /// Everything solid close enough to be in the way of turning over.
    fn close_by(&self) -> Vec<Tri> {
        let p = &self.player;
        let mid = p.pos + p.up() * (p.height() * 0.5);
        let r = Vec3::splat(2.2);
        let mut tris = vec![];
        // By the eye, like every other move: feet first through a doorway, the
        // middle is behind it already.
        self.world.gather(p.area, p.eye(), mid - r, mid + r, &mut tris);
        self.parts_near(p.area, mid - r, mid + r, &mut tris);
        tris
    }

    pub(crate) fn tip_to(&mut self, up: Vec3) -> bool {
        let tris = self.close_by();
        let (area, eye) = (self.player.area, self.player.eye());
        let mid = self.player.pos + self.player.up() * (self.player.height() * 0.5);
        if !self.player.upend(up, &tris) {
            self.events.push(Event::Fizzle);
            self.events.push(Event::Say("There isn't the room here to stand that way up."));
            return false;
        }
        // Over in one go, about the middle of the body, the eye may have gone in
        // at a doorway, and whoever it belongs to goes with it.
        let half = self.world.trace(area, eye, mid);
        let end = self.world.trace(half.area, half.pos, half.via.point(self.player.eye()));
        let via = half.via.then(&end.via);
        if end.area != area || via != Iso::ID {
            self.player.transform(&via, end.area);
            self.came_through(via);
        }
        // It happened between one moment and the next; the camera makes up
        // the difference.
        self.prev = self.player;
        self.events.push(Event::Tipped);
        true
    }

    /// Make the surface looked at the floor.
    pub(crate) fn plumb(&mut self) {
        let p = self.player;
        match self.sight() {
            Some((_, _, n)) if p.up().dot(n) > 0.9999 => {
                self.events.push(Event::Fizzle);
                self.events.push(Event::Say("That is your floor already."));
            }
            Some((_, at, n)) => {
                let from = p.eye() + p.look_rot() * Vec3::new(0.16, -0.22, -0.3);
                if self.tip_to(n) {
                    self.player.loose = false;
                    self.line = Some((p.area, from, at, 0.0));
                }
            }
            None => {
                self.events.push(Event::Fizzle);
                if std::mem::take(&mut self.puzzled) > 4.0 {
                    self.events.push(Event::Say("Nothing over there has an opinion about which way is down. It wants a slate with a brass rose in it."));
                }
            }
        }
    }

    /// Go back to the down that everybody else uses.
    pub(crate) fn right_way_up(&mut self) {
        if self.player.up().y > 0.9999 {
            self.events.push(Event::Fizzle);
        } else {
            if self.tip_to(Vec3::Y) {
                self.player.loose = true;
            }
        }
    }

    // ---- Sleep, and what happens meanwhile ----

    pub(crate) fn lie_down(&mut self, id: &str) {
        if let Some(i) = self.world.beds.iter().position(|b| b.id == id) {
            if self.held.is_some() {
                self.drop_held(Vec3::ZERO);
            }
            self.asleep = Some((i, 0.0));
            self.events.push(Event::Lay);
        }
    }

    pub(crate) fn sit_in(&mut self, flag: &str) {
        if let Some(i) = self.world.seats.iter().position(|s| s.flag == flag && s.area == self.player.area) {
            if self.held.is_some() {
                self.drop_held(Vec3::ZERO);
            }
            self.seat = Some(Seated { seat: i, age: 0.0, down: 0.0, was: 0.0, rising: false });
        }
    }

    /// Sitting: nothing for it but to look about. Says whether one may yet,
    /// or nothing at all if nobody is sitting.
    pub(crate) fn lounge(&mut self, inp: &Input) -> Option<bool> {
        let s = self.seat.as_mut()?;
        let w = self.world.clone();
        let to = &w.seats[s.seat];
        s.age += DT;
        // Long enough to have sat down, and then until they would sooner not.
        s.rising |= s.age > 3.0 && (inp.mv != glam::Vec2::ZERO || inp.jump || inp.use_ && !self.last.use_);
        s.was = s.down;
        s.down = (s.down + if s.rising { -DT / 0.7 } else { DT / SETTLING }).clamp(0.0, 1.0);
        let settled = s.settled();
        if s.age > SETTLING + 0.8 && !to.then.is_empty() && !self.flags.contains(to.then) {
            self.flags.insert(to.then.into());
        }
        if s.rising && s.down == 0.0 && s.was == 0.0 {
            self.seat = None;
            return None;
        }
        if !settled {
            let p = &mut self.player;
            let d = to.stand - p.pos;
            p.pos += (d - p.up() * d.dot(p.up())) * 0.07;
            let turn = (to.yaw - p.yaw + std::f32::consts::PI).rem_euclid(2.0 * std::f32::consts::PI) - std::f32::consts::PI;
            p.yaw += turn * 0.07;
            p.pitch += (-0.04 - p.pitch) * 0.07;
        }
        Some(settled)
    }

    /// Where the eyes are for somebody in a chair, and how far into it they are.
    pub fn lounging(&self, t: f32) -> Option<(Vec3, f32)> {
        let s = self.seat?;
        let k = s.was + (s.down - s.was) * t;
        Some((self.world.seats[s.seat].eye, k * k * (3.0 - 2.0 * k)))
    }

    pub(crate) fn doze(&mut self) {
        let Some((i, t)) = self.asleep else { return };
        let to = t + DT;
        if t < ABED && to >= ABED {
            let w = self.world.clone();
            let from = &w.beds[i];
            if let Some(j) = w.beds.iter().position(|b| b.id == from.wakes) {
                let b = &w.beds[j];
                self.player = Player::new(b.area, b.stand);
                self.prev = self.player;
                self.wisp = None;
                self.embers.clear();
                self.pulses.clear();
                self.asleep = Some((j, to));
                self.events.push(Event::Woke);
                if !from.text.is_empty() {
                    self.events.push(Event::Say(from.text));
                }
                self.events.push(Event::Checkpoint);
                return;
            }
        }
        self.asleep = (to < ABED + RISING).then_some((i, to));
    }

    /// How dark it is behind the eyes, 0 to 1, and how far onto the pillow.
    pub fn drowse(&self) -> (f32, f32) {
        let Some((_, t)) = self.asleep else { return (0.0, 0.0) };
        let s = |a: f32, b: f32| {
            let x = ((t - a) / (b - a)).clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        (s(1.1, 2.3) * (1.0 - s(ABED + 0.3, ABED + 1.7)), s(0.0, 1.3) * (1.0 - s(ABED + 1.6, ABED + RISING)))
    }

    /// Notice having come round to the far end of somewhere.
    pub(crate) fn go_round(&mut self) {
        let w = self.world.clone();
        for r in w.rounds.iter().filter(|r| r.area == self.player.area) {
            let n = self.talk.get(r.id).copied().unwrap_or(0);
            let (mid, half) = r.ends[(n + 1) % 2];
            if (self.player.pos + self.player.up() - mid).abs().cmple(half).all() {
                self.talk.insert(r.id.into(), n + 1);
                if let Some(f) = r.flags.get(n) {
                    self.flags.insert(f.to_string());
                }
            }
        }
    }

    // ---- Voice ----

    pub(crate) fn sing(&mut self) {
        let p = &self.player;
        if self.pulses.len() < 4 {
            let (area, pos) = (p.area, p.eye());
            // Nobody answers while somebody else is in the middle of saying something.
            let busy = self.speaking.is_some_and(|(i, line, wait)| line < self.world.echoes[i].lines.len() || wait > 1.0);
            let word = if busy { None } else { self.word(area, pos) };
            if let Some((i, text)) = word {
                self.reading = self.world.tuned[i].pos.distance(pos) / CARRIES + reading(text);
            }
            self.pulses.push(Pulse { area, pos, r: 0.0, word });
            self.events.push(Event::Sang);
            self.all_turn();
        }
    }

    /// Whether a tuned thing has anything left to do when it is sung to.
    pub fn listens(&self, t: &Tuned) -> bool {
        t.toggles || !self.flags.contains(t.flag)
    }

    /// Who will answer a note in words, if anybody. When something does as it
    /// is told nobody need say a thing. Otherwise what is not awake says so;
    /// and what is only out of reach gives a hint, unless there are voices here
    /// that have not been heard yet.
    fn word(&self, area: usize, from: Vec3) -> Option<(usize, &'static str)> {
        let w = &self.world;
        let far = |at: Vec3| at.distance(from);
        let near: Vec<(usize, &Tuned)> = w.tuned.iter().enumerate().filter(|(_, t)| t.area == area && far(t.pos) < EARSHOT && self.listens(t)).collect();
        let awake = |t: &Tuned| t.when.is_empty() || self.flags.contains(t.when);
        let mine = |t: &Tuned| awake(t) && far(t.pos) <= t.within;
        if near.iter().any(|(_, t)| mine(t) && t.in_the_way(from).is_none()) {
            return None;
        }
        if let Some(x) = near.iter().filter(|(_, t)| mine(t)).find_map(|(i, t)| Some((*i, t.in_the_way(from)?))) {
            return Some(x);
        }
        let nearest = |asleep: bool| {
            near.iter()
                .filter(|(_, t)| awake(t) != asleep)
                .map(|(i, t)| (*i, if asleep { t.deaf } else { t.faint }))
                .filter(|x| !x.1.is_empty())
                .min_by(|a, b| far(w.tuned[a.0].pos).total_cmp(&far(w.tuned[b.0].pos)))
        };
        nearest(true).or_else(|| if self.unheard(area, from) { None } else { nearest(false) })
    }

    /// Whether a note from here will come to a voice nobody has listened to yet.
    fn unheard(&self, area: usize, from: Vec3) -> bool {
        self.world.echoes.iter().any(|e| e.area == area && e.pos.distance(from) < EARSHOT && !self.flags.contains(&format!("heard:{}", e.id)))
    }

    pub(crate) fn resound(&mut self) {
        let w = self.world.clone();
        let mut pulses = std::mem::take(&mut self.pulses);
        for q in &mut pulses {
            let from = q.r;
            q.r += CARRIES * DT;
            let passes = |a: usize, at: Vec3| a == q.area && {
                let l = at.distance(q.pos);
                l >= from && l < q.r
            };
            for (i, t) in w.tuned.iter().enumerate() {
                if !passes(t.area, t.pos) {
                    continue;
                }
                self.events.push(Event::Chime { area: t.area, pos: t.pos, note: t.note });
                if let Some((_, text)) = q.word.filter(|x| x.0 == i) {
                    self.events.push(Event::Say(text));
                }
                if (!t.when.is_empty() && !self.flags.contains(t.when)) || q.pos.distance(t.pos) > t.within || t.in_the_way(q.pos).is_some() {
                    continue;
                }
                if self.flags.contains(t.flag) {
                    if t.toggles {
                        self.flags.remove(t.flag);
                    }
                } else {
                    self.flags.insert(t.flag.to_string());
                }
            }
            for (ai, a) in w.areas.iter().enumerate().filter(|a| a.0 == q.area) {
                for (i, s) in a.signs.iter().enumerate() {
                    if s.sung && passes(ai, s.pose.p) {
                        self.shown.insert((ai, i), 0.0);
                    }
                }
            }
            for (i, e) in w.echoes.iter().enumerate() {
                // One at a time, and one you have not heard before one you have,
                // even if it is further off.
                let old = |i: usize| self.flags.contains(&format!("heard:{}", w.echoes[i].id));
                if passes(e.area, e.pos) && self.speaking.is_none_or(|s| s.0 != i && old(s.0) && !old(i)) && !(old(i) && self.unheard(q.area, q.pos)) {
                    // Not in the same breath: what the note has done may have something to say first.
                    self.speaking = Some((i, 0, 0.1));
                }
            }
            for (i, n) in w.nodes.iter().enumerate() {
                if passes(n.area, n.pose.p) {
                    self.swings[i].vel += 0.7;
                    // A bell that has only swayed looks very like one that has rung.
                    let bare = n.when.is_empty() || self.flags.contains(n.when);
                    if !n.sung.is_empty() && bare && !self.flags.contains(n.ring) && q.pos.distance(n.pose.p) < 9.0 {
                        self.events.push(Event::Say(n.sung));
                        self.reading = reading(n.sung);
                    }
                }
            }
        }
        pulses.retain(|q| q.r < EARSHOT);
        self.pulses = pulses;
        self.shown.retain(|_, t| {
            *t += DT;
            *t < SHOWN
        });
        self.reading = (self.reading - DT).max(0.0);
        if let Some((i, line, wait)) = self.speaking {
            let e = &w.echoes[i];
            // The dead can wait until the living have been read.
            self.speaking = if wait > 0.0 || self.reading > 0.0 {
                Some((i, line, (wait - DT).max(0.0)))
            } else if let Some(t) = e.lines.get(line) {
                self.events.push(Event::Echo { area: e.area, pos: e.pos, text: t });
                Some((i, line + 1, 1.9 + t.len() as f32 * 0.052))
            } else {
                self.flags.insert(format!("heard:{}", e.id));
                None
            };
        }
    }

    // ---- Learning ----

    pub(crate) fn sit(&mut self, id: &str) {
        let w = self.world.clone();
        let Some(i) = w.circles.iter().position(|c| c.id == id) else { return };
        let c = &w.circles[i];
        if self.knows(c.art) {
            self.events.push(Event::Say("You have had what this one has to give."));
        } else if !self.journal.iter().any(|j| j == c.text) {
            self.events.push(Event::Say("A brass ring let into the floor, and a worn place in the middle where people have sat. You would have to know what for."));
        } else {
            self.rapt = Some((i, 0.0));
            self.events.push(Event::Sat);
        }
    }

    pub(crate) fn dream(&mut self) {
        let Some((i, t)) = self.rapt else { return };
        let w = self.world.clone();
        let c = &w.circles[i];
        let to = t + DT;
        // Which thought it is by then. Each stays as long as it takes to read.
        let at = |t: f32| {
            let mut left = t;
            c.thoughts.iter().take_while(|l| { left -= pondering(l); left >= 0.0 }).count()
        };
        if t == 0.0 || at(t) != at(to) {
            if let Some(line) = c.thoughts.get(at(to)) {
                self.events.push(Event::Think(line));
            } else {
                self.rapt = None;
                self.flags.insert(c.art.flag().to_string());
                self.chosen = Some(c.art);
                self.events.push(Event::Learned(c.art));
                self.events.push(Event::Checkpoint);
                return;
            }
        }
        // Settle into the middle of it.
        let p = &mut self.player;
        let d = c.pos - p.pos;
        let flat = d - p.up() * d.dot(p.up());
        p.pos += flat * 0.05;
        self.rapt = Some((i, to));
    }
}

/// How long a line spoken at the foot of the screen stays there.
pub fn reading(text: &str) -> f32 {
    2.2 + text.len() as f32 * 0.058
}

/// How long a thought stays with somebody who is sitting still for it.
pub fn pondering(text: &str) -> f32 {
    (1.8 + text.len() as f32 * 0.048).max(3.4)
}

/// Seconds that sung writing stays to be read.
pub const SHOWN: f32 = 24.0;

pub(crate) fn parts_near(w: &World, shapes: &[Shape], area: usize, lo: Vec3, hi: Vec3, out: &mut Vec<Tri>) {
    let mut take = |ar: usize, lo: Vec3, hi: Vec3, back: Option<&Iso>| {
        for (k, (p, s)) in w.parts.iter().zip(shapes).enumerate() {
            if p.area != ar || w.thin.contains(&k) || s.lo.cmpgt(hi).any() || s.hi.cmplt(lo).any() {
                continue;
            }
            for t in &s.now {
                if t.lo().cmple(hi).all() && t.hi().cmpge(lo).all() {
                    out.push(match back {
                        None => *t,
                        Some(b) => Tri { a: b.point(t.a), b: b.point(t.b), c: b.point(t.c), n: b.dir(t.n), ..*t },
                    });
                }
            }
        }
    };
    take(area, lo, hi, None);
    let (c, e) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
    for p in w.areas[area].portals.iter().filter(|p| p.to_area != usize::MAX) {
        let l = p.local(c);
        if l.z.abs() < e.max_element() + 0.5 && p.inside(l, e.max_element()) {
            let cc = p.xf.point(c);
            let ee = p.xf.dir(Vec3::X).abs() * e.x + p.xf.dir(Vec3::Y).abs() * e.y + p.xf.dir(Vec3::Z).abs() * e.z;
            take(p.to_area, cc - ee, cc + ee, Some(&p.xf.inv()));
        }
    }
}

/// What a surface is, for whoever only has the number.
pub fn mat_of(t: &Tri) -> Mat {
    Mat::from_u32(t.mat as u32)
}
