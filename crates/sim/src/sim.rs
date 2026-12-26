//! The game itself, one sixtieth of a second at a time, with no idea whether
//! anyone is watching.

use crate::body::{self, Body};
use crate::geo::Mat;
use crate::level::*;
use crate::player::{Input, Player};
use crate::world::World;
use glam::{Quat, Vec3};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

pub const DT: f32 = 1.0 / 60.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Step { mat: Mat, loud: f32 },
    Jump,
    Land { mat: Mat, speed: f32 },
    /// Open a document.
    Read(&'static str),
    /// Words at the foot of the screen.
    Say(&'static str),
    Lit { area: usize, pos: Vec3 },
    Knock { area: usize, pos: Vec3, mat: Mat, speed: f32 },
    Bell { area: usize, pos: Vec3, note: f32 },
    Crossed,
    PickedUp,
    PutDown,
    Cast,
    Found(&'static str),
    Checkpoint,
    Finished,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Wick {
    pub lit: bool,
    pub heat: f32,
    /// Seconds since it caught, for the flare as it takes.
    pub age: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Ember {
    pub area: usize,
    pub pos: Vec3,
    pub vel: Vec3,
    pub life: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Swing {
    pub angle: f32,
    pub vel: f32,
}

/// What pressing E would do right now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Focus {
    Thing(usize),
    Lift(usize),
    /// Touch the carried flame to a wick.
    Kindle(usize),
    /// An unlit wick and nothing to light it with.
    Cold(usize),
}

pub struct Sim {
    pub world: Arc<World>,
    pub player: Player,
    pub prev: Player,
    pub bodies: Vec<Body>,
    pub prev_bodies: Vec<Body>,
    pub wicks: Vec<Wick>,
    pub swings: Vec<Swing>,
    pub embers: Vec<Ember>,
    /// What is carried, and the move from the traveller's place to its own.
    pub held: Option<(usize, Iso)>,
    pub flags: BTreeSet<String>,
    pub journal: Vec<String>,
    pub talk: BTreeMap<String, usize>,
    pub time: f64,
    pub events: Vec<Event>,
    pub focus: Option<(Focus, Vec3, Iso)>,
    last: Input,
    touched: f32,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Saved {
    pub world: String,
    pub area: String,
    pub player: Player,
    pub bodies: BTreeMap<String, (String, Body)>,
    pub lit: BTreeMap<String, bool>,
    pub flags: BTreeSet<String>,
    pub journal: Vec<String>,
    pub talk: BTreeMap<String, usize>,
    pub time: f64,
}

impl Sim {
    pub fn new(world: Arc<World>) -> Sim {
        let player = Player::new(0, world.areas[0].spawn);
        let bodies: Vec<Body> = world
            .bodies
            .iter()
            .map(|d| Body {
                area: d.area,
                pos: d.pose.p,
                rot: d.pose.q,
                vel: Vec3::ZERO,
                spin: Vec3::ZERO,
                still: 0.0,
            })
            .collect();
        let wicks = world.wicks.iter().map(|d| Wick { lit: d.lit, heat: 0.0, age: 10.0 }).collect();
        Sim {
            player,
            prev: player,
            prev_bodies: bodies.clone(),
            bodies,
            wicks,
            swings: vec![Swing::default(); world.nodes.len()],
            embers: vec![],
            held: None,
            flags: BTreeSet::new(),
            journal: vec![],
            talk: BTreeMap::new(),
            time: 0.0,
            events: vec![],
            focus: None,
            last: Input::default(),
            touched: 0.0,
            world,
        }
    }

    pub fn wick_pos(&self, i: usize) -> (usize, Vec3) {
        let d = &self.world.wicks[i];
        match d.body {
            Some(b) => (self.bodies[b].area, self.bodies[b].iso().point(d.pos)),
            None => (d.area, d.pos),
        }
    }

    /// Any heat, from any source, offered to whatever can burn nearby.
    pub fn warm(&mut self, area: usize, at: Vec3, reach: f32, amount: f32, except: Option<usize>) {
        for i in 0..self.wicks.len() {
            if self.wicks[i].lit || Some(i) == except {
                continue;
            }
            let (a, p) = self.wick_pos(i);
            let d = p.distance(at);
            if a != area || d > reach {
                continue;
            }
            self.wicks[i].heat += amount * (1.0 - 0.5 * d / reach);
            if self.wicks[i].heat >= 1.0 {
                self.wicks[i].lit = true;
                self.wicks[i].age = 0.0;
                self.events.push(Event::Lit { area: a, pos: p });
            }
        }
    }

    fn holding_flame(&self) -> Option<usize> {
        let (b, _) = self.held?;
        (0..self.wicks.len()).find(|&i| self.world.wicks[i].body == Some(b) && self.wicks[i].lit)
    }

    /// The one thing being looked at closely enough to act on.
    fn find_focus(&self) -> Option<(Focus, Vec3, Iso)> {
        let w = &self.world;
        let p = &self.player;
        let (eye, dir) = (p.eye(), p.look());
        let far = 4.5;
        let hit = w.ray(p.area, eye, dir, far);
        let end = hit.map_or(far, |h| h.dist);
        // Everything is judged in the place the gaze ends up in.
        let path = w.trace(p.area, eye, eye + dir * end.max(0.01));
        let from = path.via.point(eye);
        let d2 = path.via.dir(dir);
        let mut best: Option<(f32, Focus, Vec3)> = None;
        let mut offer = |f: Focus, at: Vec3, size: f32, reach: f32| {
            let to = at - from;
            let along = to.dot(d2);
            if along < 0.0 || to.length() > reach + size {
                return;
            }
            let miss = (to - d2 * along).length();
            if miss > size + 0.03 * along {
                return;
            }
            // Something solid in front of it?
            if along - size * 1.3 > end + 0.05 {
                return;
            }
            let score = miss / size + along * 0.15;
            if best.is_none_or(|b| score < b.0) {
                best = Some((score, f, at));
            }
        };
        let a = &w.areas[path.area];
        for (i, t) in a.interacts.iter().enumerate() {
            offer(Focus::Thing(i), t.pos, t.size, t.reach);
        }
        let flame = self.holding_flame();
        for i in 0..self.wicks.len() {
            let (ar, at) = self.wick_pos(i);
            let mine = w.wicks[i].body.is_some() && w.wicks[i].body == self.held.map(|h| h.0);
            if ar != path.area || self.wicks[i].lit || mine {
                continue;
            }
            if flame.is_some() {
                offer(Focus::Kindle(i), at, 0.16, 2.3);
            } else if self.held.is_none() && w.wicks[i].body.is_none() {
                offer(Focus::Cold(i), at, 0.13, 2.0);
            }
        }
        if self.held.is_none() {
            for (i, b) in self.bodies.iter().enumerate() {
                if b.area == path.area {
                    let h = w.bodies[i].half;
                    offer(Focus::Lift(i), b.pos, h.max_element().max(0.14), 2.5);
                }
            }
        }
        best.map(|(_, f, at)| (f, at, path.via))
    }

    fn drop_held(&mut self, push: Vec3) {
        if let Some((b, via)) = self.held.take() {
            self.bodies[b].vel = self.bodies[b].vel * 0.35 + via.dir(push);
            self.bodies[b].still = 0.0;
        }
    }

    /// Is there a flame close enough to read by?
    pub fn lit_near(&self, area: usize, at: Vec3, reach: f32) -> bool {
        (0..self.wicks.len()).any(|i| {
            let (a, p) = self.wick_pos(i);
            self.wicks[i].lit && a == area && p.distance(at) < reach
        })
    }

    fn say(&mut self, s: &'static str) {
        self.events.push(Event::Say(s));
    }

    pub fn note(&mut self, id: &str) {
        if !self.journal.iter().any(|j| j == id) {
            self.journal.push(id.to_string());
        }
    }

    fn act(&mut self) {
        if let Some((Focus::Kindle(i), _, _)) = self.focus {
            self.touched = 0.35;
            let (a, p) = self.wick_pos(i);
            self.warm(a, p, 0.1, 2.0, None);
            return;
        }
        // You can read a wall with a candle in your hand.
        if self.held.is_some() && !matches!(self.focus, Some((Focus::Thing(_), _, _))) {
            self.drop_held(Vec3::ZERO);
            self.events.push(Event::PutDown);
            return;
        }
        match self.focus {
            Some((Focus::Lift(i), _, via)) => {
                self.held = Some((i, via));
                self.bodies[i].still = 0.0;
                self.events.push(Event::PickedUp);
            }
            Some((Focus::Cold(_), _, _)) => self.say("Cold. It wants a flame brought to it."),
            Some((Focus::Thing(i), _, via)) => {
                let area = self.world.trace_area(&self.player, &via);
                let t = self.world.areas[area].interacts[i].clone();
                if t.dark && !self.lit_near(area, t.pos, 3.6) {
                    self.say("There is writing here. You would need a light to make it out.");
                    return;
                }
                match t.verb {
                    Verb::Read(doc) => {
                        if !self.journal.iter().any(|j| j == doc) {
                            self.events.push(Event::Found(doc));
                        }
                        self.note(doc);
                        self.events.push(Event::Read(doc));
                    }
                    Verb::Listen(lines) => {
                        let n = self.talk.entry(t.id.to_string()).or_insert(0);
                        let line = lines[(*n).min(lines.len() - 1)];
                        *n += 1;
                        self.say(line);
                    }
                    Verb::Ring { node, note } => {
                        self.swings[node].vel += 2.6;
                        let n = &self.world.nodes[node];
                        self.events.push(Event::Bell { area: n.area, pos: n.pose.p, note });
                        self.flags.insert(format!("rang:{}", t.id));
                    }
                    Verb::Finish(doc) => {
                        self.note(doc);
                        self.events.push(Event::Read(doc));
                        self.events.push(Event::Finished);
                    }
                }
            }
            _ => {}
        }
    }

    pub fn tick(&mut self, inp: &Input) {
        let w = self.world.clone();
        self.time += DT as f64;
        self.prev = self.player;
        self.prev_bodies.copy_from_slice(&self.bodies);

        // Movable things are solid to the traveller, except the one in hand.
        let mut extra = vec![];
        for (i, b) in self.bodies.iter().enumerate() {
            if b.area == self.player.area
                && self.held.is_none_or(|h| h.0 != i)
                && b.pos.distance_squared(self.player.pos) < 16.0
            {
                b.tris(w.bodies[i].half, i as u32, w.bodies[i].sound as u8, &mut extra);
            }
        }
        let m = self.player.tick(&w, inp, &extra, DT);
        for (b, d) in m.pushed {
            let k = (22.0 / w.bodies[b as usize].mass).min(2.0);
            let b = &mut self.bodies[b as usize];
            if b.vel.dot(d) < 0.8 {
                b.vel += d * k * 0.2;
                b.still = 0.0;
            }
        }
        let mut mat = Mat::from_u32(self.player.ground as u32);
        if let (Mat::Ground, Some(f)) = (mat, w.areas[self.player.area].underfoot) {
            mat = f(self.player.pos.x, self.player.pos.z);
        }
        if m.jumped {
            self.events.push(Event::Jump);
        }
        if let Some(speed) = m.landed {
            self.events.push(Event::Land { mat, speed });
        }
        if m.step {
            let loud = if inp.crouch { 0.35 } else if inp.sprint { 1.0 } else { 0.65 };
            self.events.push(Event::Step { mat, loud });
        }
        if let Some(xf) = m.crossed {
            // Everything remembered from before the threshold comes along.
            let area = self.player.area;
            self.prev.transform(&xf, area);
            self.prev.yaw = self.player.yaw;
            if let Some(h) = &mut self.held {
                h.1 = xf.inv().then(&h.1);
            }
            self.events.push(Event::Crossed);
        }

        // Carrying.
        let mut drive = None;
        if let Some((b, via)) = self.held {
            let p = &self.player;
            let half = w.bodies[b].half;
            let reach = 0.55 + half.max_element() * 1.6;
            let small = half.max_element() < 0.25;
            let rot = p.look_rot();
            let mut off = if small { Vec3::new(0.26, -0.24, -reach) } else { Vec3::new(0.0, -0.18, -reach - 0.15) };
            if self.touched > 0.0 {
                off = Vec3::new(0.05, -0.1, -reach - 0.35);
            }
            let to = p.eye() + rot * off;
            let level = p.frame * Quat::from_rotation_y(p.yaw);
            let body = &self.bodies[b];
            let here = via.point(to);
            if body.pos.distance(here) > 1.9 {
                self.drop_held(Vec3::ZERO);
                self.events.push(Event::PutDown);
            } else {
                drive = Some((b, here, (via.q * level).normalize()));
            }
        }
        self.touched -= DT;

        let before: Vec<usize> = self.bodies.iter().map(|b| b.area).collect();
        let old: Vec<Iso> = self.bodies.iter().map(|b| b.iso()).collect();
        let knocks = body::step(&w, &mut self.bodies, drive, DT);
        for i in 0..self.bodies.len() {
            let b = self.bodies[i];
            // A jump further than any speed allows means it used a doorway.
            if before[i] != b.area || old[i].p.distance(b.pos) > 0.6 {
                if let Some((_, pi)) = w.areas[before[i]]
                    .portals
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p.to_area == b.area)
                    .map(|(k, p)| (p.xf.point(old[i].p).distance(b.pos), k))
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                {
                    let xf = w.areas[before[i]].portals[pi].xf;
                    let was = &mut self.prev_bodies[i];
                    was.pos = xf.point(was.pos);
                    was.rot = xf.q * was.rot;
                    was.area = b.area;
                    if let Some(h) = &mut self.held {
                        if h.0 == i {
                            h.1 = h.1.then(&xf);
                        }
                    }
                }
            }
            // Nothing is ever lost.
            if b.pos.y < w.areas[b.area].floor || !b.pos.is_finite() {
                let d = &w.bodies[i];
                self.bodies[i] = Body {
                    area: d.area,
                    pos: d.pose.p,
                    rot: d.pose.q,
                    vel: Vec3::ZERO,
                    spin: Vec3::ZERO,
                    still: 0.0,
                };
                self.prev_bodies[i] = self.bodies[i];
                if self.held.is_some_and(|h| h.0 == i) {
                    self.held = None;
                }
                self.say("It has gone back to where it was. Things do, here.");
            }
        }
        let mut loudest: BTreeMap<usize, f32> = BTreeMap::new();
        for (i, v) in knocks {
            let e = loudest.entry(i).or_insert(0.0);
            *e = e.max(v);
        }
        for (i, speed) in loudest {
            if self.held.is_none_or(|h| h.0 != i) {
                let b = &self.bodies[i];
                self.events.push(Event::Knock { area: b.area, pos: b.pos, mat: w.bodies[i].sound, speed });
            }
        }

        // Fire.
        for i in 0..self.wicks.len() {
            if self.wicks[i].lit {
                self.wicks[i].age += DT;
                let (a, p) = self.wick_pos(i);
                self.warm(a, p, w.wicks[i].fuel.reach(), DT * 2.5, Some(i));
            } else {
                self.wicks[i].heat = (self.wicks[i].heat - DT * 0.4).max(0.0);
            }
        }
        for v in &w.vigils {
            if !self.flags.contains(v.flag)
                && v.wicks.iter().all(|id| w.wicks.iter().zip(&self.wicks).any(|(d, s)| d.id == *id && s.lit))
            {
                self.flags.insert(v.flag.into());
                self.events.push(Event::Say(v.text));
                self.events.push(Event::Checkpoint);
            }
        }
        let mut embers = std::mem::take(&mut self.embers);
        embers.retain_mut(|e| {
            e.life -= DT;
            e.vel += Vec3::NEG_Y * 0.9 * DT;
            let step = e.vel * DT;
            let l = step.length();
            if let Some(h) = w.ray(e.area, e.pos, step / l, l + 0.05) {
                self.warm(h.area, h.pos, 0.55, 2.4, None);
                return false;
            }
            let path = w.trace(e.area, e.pos, e.pos + step);
            e.vel = path.via.dir(e.vel);
            e.area = path.area;
            e.pos = path.pos;
            self.warm(e.area, e.pos, 0.35, 2.4, None);
            e.life > 0.0
        });
        self.embers = embers;

        // Bells.
        for s in &mut self.swings {
            s.vel += (-s.angle * 14.0 - s.vel * 0.55) * DT;
            s.angle += s.vel * DT;
        }

        // Fallen out of the world: set back, not punished.
        if self.player.pos.y < w.areas[self.player.area].floor {
            let a = self.player.area;
            let at = w.areas[a].spawn;
            self.player = Player::new(a, at);
            self.prev = self.player;
            self.say("The ground thinks better of it, and puts you back.");
        }

        for t in &w.areas[self.player.area].triggers {
            let d = (self.player.pos + self.player.up() - t.center).abs();
            if d.cmple(t.half).all() && !self.flags.contains(t.id) {
                self.flags.insert(t.id.to_string());
                if !t.text.is_empty() {
                    self.events.push(Event::Say(t.text));
                }
                if t.checkpoint {
                    self.events.push(Event::Checkpoint);
                }
            }
        }

        self.focus = self.find_focus();
        if inp.use_ && !self.last.use_ {
            self.act();
        }
        if inp.throw && !self.last.throw && self.held.is_some() {
            let dir = self.player.look();
            let mass = w.bodies[self.held.unwrap().0].mass;
            self.drop_held(dir * (9.0 / (1.0 + mass * 0.06)));
            self.events.push(Event::PutDown);
        } else if w.ignis && inp.cast && !self.last.cast && self.embers.len() < 12 {
            let p = &self.player;
            let from = p.eye() + p.look_rot() * Vec3::new(0.12, -0.12, -0.15);
            let path = w.trace(p.area, p.eye(), from);
            self.embers.push(Ember {
                area: path.area,
                pos: path.pos,
                vel: path.via.dir(p.look()) * 15.0,
                life: 3.5,
            });
            self.events.push(Event::Cast);
        }
        self.last = *inp;
    }

    pub fn save(&self) -> Saved {
        let w = &self.world;
        Saved {
            world: w.name.into(),
            area: w.areas[self.player.area].name.into(),
            player: self.player,
            bodies: self
                .bodies
                .iter()
                .enumerate()
                .map(|(i, b)| (w.bodies[i].id.to_string(), (w.areas[b.area].name.to_string(), *b)))
                .collect(),
            lit: w.wicks.iter().zip(&self.wicks).map(|(d, s)| (d.id.clone(), s.lit)).collect(),
            flags: self.flags.clone(),
            journal: self.journal.clone(),
            talk: self.talk.clone(),
            time: self.time,
        }
    }

    /// Put a saved game back. Anything the save names that no longer exists is
    /// skipped; anything it doesn't mention stays where it starts.
    pub fn load(world: Arc<World>, s: &Saved) -> Result<Sim, String> {
        if s.world != world.name {
            return Err(format!("this save belongs to \"{}\"", s.world));
        }
        let area = world.area_named(&s.area).ok_or_else(|| format!("unknown place \"{}\"", s.area))?;
        if !s.player.pos.is_finite() || !s.player.frame.is_normalized() {
            return Err("the traveller's position is not a real place".into());
        }
        let mut sim = Sim::new(world.clone());
        sim.player = s.player;
        sim.player.area = area;
        sim.prev = sim.player;
        for (id, (an, b)) in &s.bodies {
            let (Some(i), Some(a)) = (world.bodies.iter().position(|d| d.id == id), world.area_named(an)) else {
                continue;
            };
            if b.pos.is_finite() && b.rot.is_normalized() {
                sim.bodies[i] = Body { area: a, still: 0.0, ..*b };
            }
        }
        sim.prev_bodies = sim.bodies.clone();
        for (i, d) in world.wicks.iter().enumerate() {
            if let Some(&l) = s.lit.get(&d.id) {
                sim.wicks[i].lit = l;
            }
        }
        sim.flags = s.flags.clone();
        sim.journal = s.journal.clone();
        sim.talk = s.talk.clone();
        sim.time = s.time;
        Ok(sim)
    }

    /// Everything that matters, boiled down to one number, for checking that
    /// two runs went the same way.
    pub fn digest(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        let mut eat = |v: u32| {
            for b in v.to_le_bytes() {
                h = (h ^ b as u64).wrapping_mul(0x1000_0000_01b3);
            }
        };
        let p = &self.player;
        for v in p.pos.to_array().into_iter().chain(p.vel.to_array()).chain(p.frame.to_array()).chain([p.yaw, p.pitch]) {
            eat(v.to_bits());
        }
        for b in &self.bodies {
            for v in b.pos.to_array().into_iter().chain(b.rot.to_array()) {
                eat(v.to_bits());
            }
        }
        for w in &self.wicks {
            eat(w.lit as u32);
        }
        h
    }
}

impl Sim {
    /// What the use key would do now, in words, and where to put the words
    /// (in the traveller's own place).
    pub fn offer(&self) -> Option<(String, Vec3)> {
        let (f, at, via) = self.focus?;
        let words = match f {
            Focus::Thing(i) => {
                let area = self.world.trace_area(&self.player, &via);
                self.world.areas[area].interacts[i].prompt.to_string()
            }
            Focus::Lift(i) => format!("Pick up the {}", self.world.bodies[i].name),
            Focus::Kindle(_) => "Light it".into(),
            Focus::Cold(_) => "Touch the wick".into(),
        };
        Some((words, via.inv().point(at)))
    }
}

impl World {
    /// Which place a gaze that has passed through `via` has ended in.
    fn trace_area(&self, p: &Player, via: &Iso) -> usize {
        if *via == Iso::ID {
            return p.area;
        }
        let eye = p.eye();
        let far = 4.5;
        let end = self.ray(p.area, eye, p.look(), far).map_or(far, |h| h.dist);
        self.trace(p.area, eye, eye + p.look() * end.max(0.01)).area
    }
}
