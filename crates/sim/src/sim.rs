//! The game itself, one sixtieth of a second at a time, with no idea whether
//! anyone is watching.

use crate::body::{self, Body};
use crate::geo::Mat;
use crate::level::*;
use crate::player::{Input, Player};
use crate::rng::Rng;
use crate::works::{self, Beam, Moving, Pulse, Shape, Wisp, HEAVY, PART};
use crate::watch::Watcher;
use crate::world::World;
use glam::{Quat, Vec3};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

pub const DT: f32 = 1.0 / 60.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Step { mat: Mat, loud: f32 },
    /// A footfall, and not the traveller's.
    Second { area: usize, pos: Vec3, mat: Mat, loud: f32 },
    Jump,
    Land { mat: Mat, speed: f32 },
    /// Open a document.
    Read(&'static str),
    /// Words at the foot of the screen.
    Say(&'static str),
    Lit { area: usize, pos: Vec3 },
    Knock { area: usize, pos: Vec3, mat: Mat, speed: f32 },
    Bell { area: usize, pos: Vec3, note: f32 },
    /// A small bell, somewhere.
    Tinkle { area: usize, pos: Vec3, note: f32 },
    Crossed,
    PickedUp,
    PutDown,
    Cast,
    Found(&'static str),
    Checkpoint,
    Finished,
    /// A part of the place begins to move, or comes to rest.
    Starts { area: usize, pos: Vec3, noise: Noise },
    Stops { area: usize, pos: Vec3, noise: Noise },
    /// Something has caught for good.
    Latch { area: usize, pos: Vec3 },
    Snuffed { area: usize, pos: Vec3 },
    /// Words from long ago.
    Echo { area: usize, pos: Vec3, text: &'static str },
    /// A tuned thing gives its note.
    Chime { area: usize, pos: Vec3, note: f32 },
    /// Force takes hold, pushes, or finds nothing there.
    Grip,
    Shove,
    Fizzle,
    Sang,
    /// Sent up into the air by something that came up underfoot.
    Thrown,
    Sensed,
    Wisp,
    Chose(Art),
    Sat,
    Think(&'static str),
    Learned(Art),
    /// "Up" has changed.
    Tipped,
    /// An Auditor has seen something, or is coming over, or has remembered
    /// something it meant to look up.
    Noticed { area: usize, pos: Vec3 },
    Coming { area: usize, pos: Vec3 },
    Lulled { area: usize, pos: Vec3 },
    /// An arm is offered, and taken.
    Led,
    /// Lies down, and is somewhere else on waking.
    Lay,
    Woke,
    /// Somebody else's business, heard in passing. An ordinary voice is 1.
    Stir { area: usize, pos: Vec3, life: crate::harbour::Life, loud: f32 },
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Wick {
    pub lit: bool,
    pub heat: f32,
    /// Seconds since it caught, for the flare as it takes.
    pub age: f32,
    /// Burnt up. Nothing left to light.
    #[serde(default)]
    pub spent: bool,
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

/// Footsteps with nobody in them, a little behind the traveller's own. There
/// is nothing to see or to bump into, and they never come any nearer.
#[derive(Clone, Debug, Default)]
struct Second {
    area: usize,
    /// Where the traveller has lately been, oldest first, a hand's breadth apart.
    trail: VecDeque<Vec3>,
    /// Footfalls on their way: the wait, what they fall on, how loudly.
    due: Vec<(f32, Mat, f32)>,
    /// The traveller's latest, until one more has been taken than that.
    last: Option<(Mat, f32)>,
    /// How long the traveller has been standing still.
    rest: f32,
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
    /// A lit lamp that fingers can put out.
    Snuff(usize),
    /// A loose thing too heavy for arms.
    Heavy(usize),
    /// A part that turns when pushed.
    Turn(usize),
    /// Something stopped half-way.
    Stop(usize),
}

/// Said to whoever has fallen out of the world, or into the mud, or stuck fast.
pub const PUT_BACK: &str = "The ground thinks better of it, and puts you back.";

pub struct Sim {
    pub world: Arc<World>,
    pub player: Player,
    pub prev: Player,
    pub bodies: Vec<Body>,
    pub prev_bodies: Vec<Body>,
    pub wicks: Vec<Wick>,
    pub swings: Vec<Swing>,
    /// These as they were a tick ago, so that a fast screen can show what lies
    /// between. Nothing in here reads them, and they are not saved.
    pub prev_swings: Vec<Swing>,
    pub prev_watchers: Vec<Watcher>,
    pub prev_beams: Vec<Beam>,
    pub embers: Vec<Ember>,
    /// What is carried, and the move from the traveller's place to its own.
    pub held: Option<(usize, Iso)>,
    /// Held by force, this far off, and not in the hands.
    pub mind: Option<f32>,
    pub parts: Vec<Moving>,
    pub poses: Vec<Iso>,
    pub prev_poses: Vec<Iso>,
    pub shapes: Vec<Shape>,
    /// Kilograms felt by each plate.
    pub loads: Vec<f32>,
    pub beams: Vec<Beam>,
    /// How far open each eye is.
    pub gaze: Vec<f32>,
    pub wisp: Option<Wisp>,
    /// What each dial says, and said a tick ago.
    pub hours: Vec<crate::dials::Hour>,
    pub prev_hours: Vec<crate::dials::Hour>,
    pub pulses: Vec<Pulse>,
    /// Seconds since things nearby were asked what they answer to.
    pub sensed: Option<f32>,
    /// Sung writing on show: place and number, and for how long so far.
    pub shown: BTreeMap<(usize, usize), f32>,
    /// An echo, its next line, and the wait before it.
    pub speaking: Option<(usize, usize, f32)>,
    pub chosen: Option<Art>,
    /// Sitting in a circle, and for how long.
    pub rapt: Option<(usize, f32)>,
    /// In a bed, and for how long. After `ABED` seconds it is the other bed.
    pub asleep: Option<(usize, f32)>,
    /// The line from the hand to the last plate that answered, and its age.
    pub line: Option<(usize, Vec3, Vec3, f32)>,
    /// What Manus would take hold of now.
    pub aimed: works::Aim,
    pub flags: BTreeSet<String>,
    pub journal: Vec<String>,
    pub talk: BTreeMap<String, usize>,
    pub time: f64,
    pub events: Vec<Event>,
    pub focus: Option<(Focus, Vec3, Iso)>,
    pub(crate) last: Input,
    touched: f32,
    second: Second,
    /// Where the traveller last stood firmly.
    firm: Player,
    /// Seconds on the ground so far; below nothing, seconds off it.
    footing: f32,
    /// Put back a moment ago, with the key that took them there still down.
    halted: f32,
    /// Seconds since anybody was told that they had been.
    shown_back: f32,
    /// Put back, and not touched ground since.
    returned: bool,
    /// Where the traveller has been hanging in the air, and for how long.
    caught: (Vec3, f32),
    /// How long each cradle's own thing has been out of anybody's reach.
    astray: Vec<f32>,
    /// How long flags that something is waiting on have been set.
    ages: BTreeMap<&'static str, f32>,
    /// How long since something last did not know which way is down.
    pub(crate) puzzled: f32,
    /// Seconds until an answer in words has been read.
    pub(crate) reading: f32,
    pub watchers: Vec<Watcher>,
    /// How long since the traveller came in at a door.
    pub(crate) arrived: f32,
    /// In a chair, and which.
    pub seat: Option<works::Seated>,
    /// Being shown out, and for how long.
    pub led: Option<f32>,
    /// Where the sea last felt a bell, and how long ago.
    pub tolled: Option<(Vec3, f32)>,
    /// How long each clock that strikes has been at its hour.
    pub(crate) struck: Vec<f32>,
    /// How long the great bell has been at it.
    pub(crate) pealing: Option<f32>,
    /// Where the traveller last stood firmly the right way up, and not on a roof
    /// or behind the scenery.
    inside: Player,
}

/// Seconds from lying down to waking up, and from then to being on your feet.
pub const ABED: f32 = 3.0;
pub const RISING: f32 = 3.4;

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
    #[serde(default)]
    pub parts: BTreeMap<String, Moving>,
    #[serde(default)]
    pub spent: BTreeSet<String>,
    #[serde(default)]
    pub chosen: Option<Art>,
    #[serde(default)]
    pub watchers: BTreeMap<String, Watcher>,
    /// Where the traveller last stood firmly, and in which place, by name:
    /// the numbers change from one version to the next.
    #[serde(default)]
    pub firm: Option<(String, Player)>,
    /// The same, on a floor and not up a wall or on a roof.
    #[serde(default)]
    pub inside: Option<(String, Player)>,
    #[serde(default)]
    pub hours: BTreeMap<String, crate::dials::Hour>,
    /// The light, if it is out: the place, where it is, and whether it was sent there.
    #[serde(default)]
    pub wisp: Option<(String, Vec3, bool)>,
}

impl Saved {
    /// There was another Greenwood before this one. Whoever was left in it is
    /// put ashore at the landing of the one that is there now, in the afternoon.
    fn from_the_old_wood(&self) -> Option<Saved> {
        const GONE: [&str; 9] = ["the-ride", "porters-garden", "the-green", "water-garden", "orchard", "night-garden", "lampman", "end-house", "behind-the-sky"];
        if !GONE.contains(&self.area.as_str()) {
            return None;
        }
        let mut s = self.clone();
        s.area = "the-landing".into();
        s.player = Player::new(0, Iso::ID);
        s.player.pos = Self::ASHORE;
        s.player.grounded = true;
        (s.firm, s.inside, s.wisp) = (None, None, None);
        for f in ["five", "evening", "night"] {
            s.flags.remove(f);
        }
        s.hours.clear();
        Some(s)
    }
    /// On the boards of the landing.
    pub const ASHORE: Vec3 = crate::places::felling::shore::ASHORE;
}

/// A bell that only answers the hand that rings it.
fn only_by_hand(w: &World, node: usize) -> bool {
    w.nodes[node].ring.is_empty()
}

impl Sim {
    /// Where to be put back to, from now on.
    pub(crate) fn stand_firm(&mut self) {
        self.firm = self.player;
        self.footing = 0.0;
        self.returned = false;
    }

    /// Whether somebody could go on from there: not at the bottom of anything
    /// that has no way up.
    fn can_go_on(w: &World, p: &Player) -> bool {
        let a = &w.areas[p.area];
        p.sound() && p.pos.y >= a.floor.max(a.deep)
    }

    pub fn new(world: Arc<World>) -> Sim {
        let player = Player::new(world.start, world.areas[world.start].spawn);
        let bodies: Vec<Body> = world
            .bodies
            .iter()
            .map(|d| Body {
                area: d.area,
                pos: d.pose.p,
                rot: d.pose.q,
                vel: Vec3::ZERO,
                spin: Vec3::ZERO,
                // Put where they rest, and left there until something touches them.
                still: 0.5,
            })
            .collect();
        let wicks = world.wicks.iter().map(|d| Wick { lit: d.lit, heat: 0.0, age: 10.0, spent: false }).collect();
        let poses: Vec<Iso> = world.parts.iter().map(|p| p.pose_at(0.0)).collect();
        let mut sim = Sim {
            mind: None,
            parts: vec![Moving::default(); world.parts.len()],
            prev_poses: poses.clone(),
            poses,
            shapes: works::shapes(&world),
            loads: vec![0.0; world.plates.len()],
            beams: vec![],
            gaze: vec![0.0; world.eyes.len()],
            wisp: None,
            hours: Sim::hours_of(&world),
            prev_hours: Sim::hours_of(&world),
            pulses: vec![],
            sensed: None,
            shown: BTreeMap::new(),
            speaking: None,
            chosen: world.known.first().copied(),
            rapt: None,
            asleep: None,
            line: None,
            aimed: works::Aim::Nothing,
            player,
            prev: player,
            prev_bodies: bodies.clone(),
            bodies,
            wicks,
            swings: vec![Swing::default(); world.nodes.len()],
            prev_swings: vec![Swing::default(); world.nodes.len()],
            prev_watchers: world.auditors.iter().map(Watcher::new).collect(),
            prev_beams: vec![],
            embers: vec![],
            held: None,
            flags: world.known.iter().map(|a| a.flag().to_string()).collect(),
            journal: vec![],
            talk: BTreeMap::new(),
            time: 0.0,
            events: vec![],
            focus: None,
            last: Input::default(),
            touched: 0.0,
            second: Second::default(),
            firm: player,
            footing: 0.0,
            halted: 0.0,
            shown_back: 1e3,
            returned: false,
            caught: (player.pos, 0.0),
            astray: vec![0.0; world.cradles.len()],
            ages: BTreeMap::new(),
            puzzled: 9.0,
            reading: 0.0,
            watchers: world.auditors.iter().map(Watcher::new).collect(),
            arrived: 0.0,
            seat: None,
            led: None,
            tolled: None,
            struck: vec![0.0; world.strikes.len()],
            pealing: None,
            inside: player,
            world,
        };
        for k in 0..sim.parts.len() {
            sim.reshape(k);
        }
        // It has been the hour it is for some time.
        let w = sim.world.clone();
        for (i, d) in w.dials.iter().enumerate().filter(|(_, d)| d.blade.is_empty()) {
            if let Some(h) = sim.light_on(d).map(|way| d.hour(way)) {
                sim.hours[i] = crate::dials::Hour { now: h, to: h, life: 1.0, told: true };
            }
        }
        sim.prev_hours.clone_from(&sim.hours);
        for (k, p) in w.parts.iter().enumerate() {
            match p.by {
                Drive::Hours(d, table) => sim.put_part(k, crate::dials::read(table, sim.hour_of(d))),
                Drive::Shadow(d) => sim.put_part(k, sim.hour_of(d)),
                _ => {}
            }
        }
        sim
    }

    pub fn wick_pos(&self, i: usize) -> (usize, Vec3) {
        let d = &self.world.wicks[i];
        match (d.body, d.part) {
            (Some(b), _) => (self.bodies[b].area, self.bodies[b].iso().point(d.pos)),
            (_, Some(p)) => (d.area, self.poses[p].point(d.pos)),
            _ => (d.area, d.pos),
        }
    }

    /// Any heat, from any source, offered to whatever can burn nearby.
    pub fn warm(&mut self, area: usize, at: Vec3, reach: f32, amount: f32, except: Option<usize>) {
        for i in 0..self.wicks.len() {
            if self.wicks[i].lit || self.wicks[i].spent || Some(i) == except {
                continue;
            }
            let (a, p) = self.wick_pos(i);
            let d = p.distance(at);
            if a != area || d > reach {
                continue;
            }
            if let Some(d) = self.shut_in(i) {
                if std::mem::take(&mut self.puzzled) > 4.0 {
                    self.events.push(Event::Say(d));
                }
                continue;
            }
            self.wicks[i].heat += amount * (1.0 - 0.5 * d / reach);
            if self.wicks[i].heat >= 1.0 {
                self.wicks[i].lit = true;
                self.wicks[i].age = 0.0;
                self.events.push(Event::Lit { area: a, pos: p });
            }
        }
        for k in 0..self.parts.len() {
            let p = &self.world.parts[k];
            let Motion::Burn { half } = p.motion else { continue };
            if p.area != area || self.parts[k].lit {
                continue;
            }
            let l = p.pose.inv().point(at);
            let on = l.truncate().clamp(-half, half);
            if l.distance(on.extend(0.0)) > reach {
                continue;
            }
            if let Some(d) = self.world.damp.iter().find(|d| d.part == p.id && !self.flags.contains(d.dry)) {
                if std::mem::take(&mut self.puzzled) > 4.0 {
                    self.events.push(Event::Say(d.text));
                }
                continue;
            }
            let m = &mut self.parts[k];
            m.heat += amount;
            if m.heat >= 1.0 {
                (m.lit, m.at) = (true, on);
                self.events.push(Event::Lit { area, pos: at });
            }
        }
    }

    /// What is said when somebody tries to light something no fire can get at.
    fn shut_in(&self, wick: usize) -> Option<&'static str> {
        self.world.damp.iter().find(|d| d.part == self.world.wicks[wick].id && !self.flags.contains(d.dry)).map(|d| d.text)
    }

    fn holding_flame(&self) -> Option<usize> {
        let (b, _) = self.held?;
        (0..self.wicks.len()).find(|&i| self.world.wicks[i].body == Some(b) && self.wicks[i].lit)
    }

    /// The one thing being looked at closely enough to act on.
    pub fn find_focus(&self) -> Option<(Focus, Vec3, Iso)> {
        let w = &self.world;
        let p = &self.player;
        let (eye, dir) = (p.eye(), p.look());
        let far = 4.5;
        let hit = self.cast(p.area, eye, dir, far, false);
        let end = hit.map_or(far, |h| h.dist);
        // Things are judged in the place the gaze ends up in, but what is written
        // for a doorway may belong to this side of it.
        let path = w.trace(p.area, eye, eye + dir * end.max(0.01));
        let from = path.via.point(eye);
        let d2 = path.via.dir(dir);
        let mut best: Option<(f32, Focus, Vec3, Iso)> = None;
        let mut offer_by = |(from, d2, via): (Vec3, Vec3, Iso), f: Focus, at: Vec3, size: f32, reach: f32| {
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
            // Whatever is mounted on a thing that turns comes before turning it.
            let score = if matches!(f, Focus::Turn(_) | Focus::Stop(_)) { 0.35 } else { miss / size } + along * 0.15;
            if best.is_none_or(|b| score < b.0) {
                best = Some((score, f, at, via));
            }
        };
        let there = |f: &str, u: &str| (f.is_empty() || self.flags.contains(f)) && (u.is_empty() || !self.flags.contains(u));
        let hidden = |t: &Interact, from: Vec3| t.side != Vec3::ZERO && (from - t.pos).dot(t.side) <= 0.0;
        if path.area != p.area {
            for (i, t) in w.areas[p.area].interacts.iter().enumerate().filter(|(_, t)| there(t.when, t.until)) {
                // Not what is behind the doorway, on this side of the wall it is in.
                let near = t.pos - (t.pos - eye).normalize_or_zero() * 0.1;
                if hidden(t, eye) || w.first_crossing(p.area, eye, near).is_some() {
                    continue;
                }
                offer_by((eye, dir, Iso::ID), Focus::Thing(i), t.pos, t.size, t.reach);
            }
        }
        // Nor is what has been put down on the sill out of reach from here.
        let mine = |at: Vec3| w.first_crossing(p.area, eye, at - (at - eye).normalize_or_zero() * 0.1).is_none();
        let seen_from = |ar: usize, at: Vec3| match () {
            _ if ar == path.area => Some((from, d2, path.via)),
            _ if ar == p.area && mine(at) => Some((eye, dir, Iso::ID)),
            _ => None,
        };
        let a = &w.areas[path.area];
        for (i, t) in a.interacts.iter().enumerate().filter(|(_, t)| there(t.when, t.until) && !hidden(t, from)) {
            offer_by((from, d2, path.via), Focus::Thing(i), t.pos, t.size, t.reach);
        }
        if let Some(h) = hit.filter(|h| h.body != u32::MAX && h.dist < 2.4) {
            let k = (h.body & !PART) as usize;
            if w.parts[k].by == Drive::Hand {
                offer_by((from, d2, path.via), Focus::Turn(k), h.pos, 0.25, 2.6);
            }
        }
        if let Some(h) = hit.filter(|h| h.body != u32::MAX && h.body & PART != 0 && h.dist < 3.0) {
            if let Some(i) = self.stopped((h.body & !PART) as usize) {
                offer_by((from, d2, path.via), Focus::Stop(i), h.pos, 0.25, 3.2);
            }
        }
        let flame = self.holding_flame();
        for i in 0..self.wicks.len() {
            let (ar, at) = self.wick_pos(i);
            let in_hand = w.wicks[i].body.is_some() && w.wicks[i].body == self.held.map(|h| h.0);
            if self.wicks[i].spent || in_hand || self.shut_in(i).is_some() {
                continue;
            }
            let Some(by) = seen_from(ar, at) else { continue };
            if self.wicks[i].lit {
                if matches!(w.wicks[i].fuel, Fuel::Lamp | Fuel::Shaded) && self.held.is_none() {
                    offer_by(by, Focus::Snuff(i), at, 0.18, 2.3);
                }
                continue;
            }
            if flame.is_some() {
                offer_by(by, Focus::Kindle(i), at, 0.16, 2.3);
            } else if self.held.is_none() && w.wicks[i].body.is_none() {
                offer_by(by, Focus::Cold(i), at, 0.13, 2.0);
            }
        }
        if self.held.is_none() {
            for (i, b) in self.bodies.iter().enumerate() {
                if self.hung(i) || self.penned(i).is_some() {
                    continue;
                }
                if let Some(by) = seen_from(b.area, b.pos) {
                    let h = w.bodies[i].half;
                    let what = if w.bodies[i].mass > HEAVY { Focus::Heavy(i) } else { Focus::Lift(i) };
                    offer_by(by, what, b.pos, h.max_element().max(0.14), 2.5);
                }
            }
        }
        best.map(|(_, f, at, via)| (f, at, via))
    }

    pub(crate) fn drop_held(&mut self, push: Vec3) {
        self.mind = None;
        if let Some((b, via)) = self.held.take() {
            self.bodies[b].vel = self.bodies[b].vel * 0.35 + via.dir(push);
            self.bodies[b].still = 0.0;
        }
    }

    /// Is there a flame close enough to read by?
    pub fn lit_near(&self, area: usize, at: Vec3, reach: f32) -> bool {
        self.light_at(area, at, reach)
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
        if self.held.is_some() && !matches!(self.focus, Some((Focus::Thing(_) | Focus::Stop(_), _, _))) {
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
            Some((Focus::Cold(i), _, _)) => self.say(match self.world.wicks[i].fuel {
                Fuel::Cord => "Tarred cord. It would burn the whole of its length, if something started it.",
                _ => "Cold. It wants a flame brought to it.",
            }),
            Some((Focus::Snuff(i), at, _)) => {
                self.wicks[i].lit = false;
                self.wicks[i].heat = 0.0;
                self.events.push(Event::Snuffed { area: self.world.wicks[i].area, pos: at });
            }
            Some((Focus::Heavy(_), _, _)) => self.say("You get your arms round it, and it stays exactly where it is."),
            Some((Focus::Stop(i), _, _)) => self.touch(i),
            Some((Focus::Turn(k), at, via)) => {
                let d = via.dir(self.player.look());
                self.turn_part(k, at, d);
            }
            Some((Focus::Thing(i), _, via)) => {
                let area = self.world.trace_area(&self.player, &via);
                let t = self.world.areas[area].interacts[i].clone();
                if t.dark && !self.lit_near(area, t.pos, 4.4) {
                    self.say(match t.verb {
                        Verb::Read(_) => "There is writing here. You would need a light to make it out.",
                        _ => "There is something here. You would need a light to say what.",
                    });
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
                        if !only_by_hand(&self.world, node) {
                            self.strike(node, 2.6);
                            return;
                        }
                        self.swings[node].vel += 2.6;
                        let n = &self.world.nodes[node];
                        self.events.push(Event::Bell { area: n.area, pos: n.pose.p, note });
                        self.flags.insert(format!("rang:{}", t.id));
                    }
                    Verb::Set(flag) => {
                        self.flags.insert(flag.to_string());
                        self.sit_in(flag);
                    }
                    Verb::Hail { flag, note } => {
                        if !self.flags.remove(flag) {
                            self.flags.insert(flag.to_string());
                        }
                        if note > 0.0 {
                            self.events.push(Event::Tinkle { area, pos: t.pos, note });
                        }
                    }
                    Verb::Sit(id) => self.sit(id),
                    Verb::Sleep(id) => self.lie_down(id),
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

    /// Everything remembered from before a threshold comes along.
    pub(crate) fn came_through(&mut self, xf: Iso) {
        let area = self.player.area;
        self.arrived = 0.0;
        self.prev.transform(&xf, area);
        self.prev.yaw = self.player.yaw;
        if let Some(h) = &mut self.held {
            h.1 = xf.inv().then(&h.1);
        }
        if let Some(l) = self.wisp.as_mut().filter(|l| l.away.is_none()) {
            (l.area, l.pos, l.vel) = (area, xf.point(l.pos), xf.dir(l.vel));
        }
        self.events.push(Event::Crossed);
        // Some rooms do not let anybody in on their head.
        if self.world.areas[area].upright && self.player.up().y < -0.5 {
            self.tip_to(Vec3::Y);
        }
    }

    /// Where a second pair of feet is kept, let it keep up.
    fn follow(&mut self, step: Option<(Mat, f32)>) {
        const APART: f32 = 0.1;
        let (p, s) = (&self.player, &mut self.second);
        let Some(gap) = self.world.areas[p.area].second else {
            *s = Second::default();
            return;
        };
        if s.area != p.area || s.trail.back().is_some_and(|b| b.distance(p.pos) > 1.0) {
            *s = Second { area: p.area, ..Default::default() };
        }
        if s.trail.back().is_none_or(|b| b.distance(p.pos) >= APART) {
            s.trail.push_back(p.pos);
        }
        // Nobody falls in behind until there is room to.
        let long = (gap / APART) as usize + 1;
        if s.trail.len() < long {
            return;
        }
        s.trail.drain(..s.trail.len() - long);
        if let Some((mat, loud)) = step {
            // Nearly in time with yours, and never quite.
            let late = Rng::new((self.time * 60.0) as u64).range(0.17, 0.23);
            s.due.push((late, mat, loud));
            s.last = step;
        }
        s.rest = if p.vel.length() < 0.3 { s.rest + DT } else { 0.0 };
        if s.rest > 0.5 {
            if let Some((mat, loud)) = s.last.take() {
                s.due.push((0.0, mat, loud.min(0.65) * 0.8));
            }
        }
        let pos = s.trail[0];
        for d in &mut s.due {
            d.0 -= DT;
        }
        for (_, mat, loud) in s.due.extract_if(.., |d| d.0 <= 0.0) {
            self.events.push(Event::Second { area: p.area, pos, mat, loud });
        }
    }

    pub fn tick(&mut self, inp: &Input) {
        // Nobody walks off in the middle of a thought.
        let quiet = Input { look: inp.look, crouch: true, ..Default::default() };
        let still = Input::default();
        let inp = if self.asleep.is_some() || self.led.is_some() { &still } else if self.rapt.is_some() { &quiet } else { inp };
        let about = Input { look: inp.look, ..still };
        let inp = match self.lounge(inp) {
            Some(true) => &about,
            Some(false) => &still,
            None => inp,
        };
        // Whoever has just been put back is not marched straight off again by the key
        // they are still holding. They can look about them meanwhile.
        self.halted = if inp.mv == glam::Vec2::ZERO { 0.0 } else { (self.halted - DT).max(0.0) };
        self.shown_back += DT;
        let stay = Input { mv: glam::Vec2::ZERO, jump: false, ..*inp };
        let inp = if self.halted > 0.0 { &stay } else { inp };
        let w = self.world.clone();
        self.time += DT as f64;
        let told = self.events.len();
        self.prev = self.player;
        self.prev_bodies.copy_from_slice(&self.bodies);
        self.prev_swings.clone_from(&self.swings);
        self.prev_watchers.clone_from(&self.watchers);
        self.prev_beams.clone_from(&self.beams);

        self.move_parts();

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
        let r = Vec3::splat(2.6 + self.player.vel.length() * DT);
        self.parts_near(self.player.area, self.player.pos + self.player.up() * 0.9 - r, self.player.pos + self.player.up() * 0.9 + r, &mut extra);
        self.watchers_near(&mut extra);
        let m = self.player.tick(&w, inp, &extra, DT);
        for (b, d) in m.pushed {
            if b & PART != 0 {
                continue;
            }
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
        let step = m.step.then(|| (mat, if inp.crouch { 0.35 } else if inp.sprint { 1.0 } else { 0.65 }));
        if let Some((mat, loud)) = step {
            self.events.push(Event::Step { mat, loud });
        }
        if let Some(xf) = m.crossed {
            self.came_through(xf);
        }
        self.follow(step);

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
            if let Some(far) = self.mind {
                off = Vec3::new(0.0, 0.0, -far);
            }
            let to = p.eye() + rot * off;
            let level = p.frame * Quat::from_rotation_y(p.yaw);
            let body = &self.bodies[b];
            let here = via.point(to);
            let slack = if self.mind.is_some() { 5.0 } else { 1.9 };
            if body.pos.distance(here) > slack {
                self.drop_held(Vec3::ZERO);
                self.events.push(Event::PutDown);
            } else {
                drive = Some((b, here, (via.q * level).normalize()));
            }
        }
        self.touched -= DT;

        let before: Vec<usize> = self.bodies.iter().map(|b| b.area).collect();
        let old: Vec<Iso> = self.bodies.iter().map(|b| b.iso()).collect();
        let shapes = std::mem::take(&mut self.shapes);
        let knocks = body::step(&w, &mut self.bodies, drive, DT, &|a, lo, hi, out| works::parts_near(&w, &shapes, a, lo, hi, out));
        self.shapes = shapes;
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
            // Nothing is ever lost, nor left lying where nobody can get at it.
            let a = &w.areas[b.area];
            let held = self.held.is_some_and(|h| h.0 == i);
            let mut gone = b.pos.y < a.floor || (b.pos.y < a.deep && b.still >= 0.5 && !held);
            if let Some(k) = w.cradles.iter().position(|c| c.body == i) {
                let c = &w.cradles[k];
                let fine = if b.area == w.nodes[c.node].area { (c.keep)(b.pos) } else { c.among.contains(&a.name) };
                let out = !fine && !held && !self.hung(i);
                let t = if out { self.astray[k] + DT } else { 0.0 };
                self.astray[k] = t;
                // Lying there. Or rocking there: not everything ever lies still.
                gone |= t > 8.0 || (t > 2.0 && b.still >= 0.5);
            }
            if gone || !b.pos.is_finite() {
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
                    self.mind = None;
                }
                self.say("It has gone back to where it was. Things do, here.");
            }
        }
        self.hang();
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
                let f = w.wicks[i].fuel;
                self.warm(a, p, f.reach(), DT * f.eager(), Some(i));
                if self.wicks[i].age > f.life() {
                    (self.wicks[i].lit, self.wicks[i].spent) = (false, true);
                }
            } else {
                self.wicks[i].heat = (self.wicks[i].heat - DT * 0.4).max(0.0);
            }
        }
        // Burning cloth sets light to what is near its edge.
        for k in 0..w.parts.len() {
            let (p, m) = (&w.parts[k], self.parts[k]);
            if let (Motion::Burn { half }, true) = (p.motion, m.lit && m.x < 1.0) {
                let r = m.x * works::far_corner(half, m.at);
                let a = (self.time * 7.3 + k as f64) as f32;
                let q = m.at + glam::Vec2::from_angle(a) * r;
                if q.abs().cmple(half).all() {
                    self.warm(p.area, p.pose.point(q.extend(0.0)), 0.6, 0.35, None);
                }
            }
        }
        for f in w.rules.iter().flat_map(|r| &r.when).filter_map(|c| if let When::Since(f, _) = c { Some(*f) } else { None }).collect::<std::collections::BTreeSet<_>>() {
            if self.flags.contains(f) {
                *self.ages.entry(f).or_default() += DT;
            } else {
                self.ages.remove(f);
            }
        }
        for v in &w.rules {
            let lit = |id: &str| w.wicks.iter().zip(&self.wicks).any(|(d, s)| d.id == id && s.lit);
            let so = v.when.iter().all(|c| match *c {
                When::Lit(id) => lit(id),
                When::Out(id) => !lit(id),
                When::Flag(f) => self.flags.contains(f),
                When::Not(f) => !self.flags.contains(f),
                When::Read(d) => self.journal.iter().any(|j| j == d),
                When::At(p, x) => w.part(p).is_some_and(|k| self.parts[k].x == x && self.parts[k].v == 0.0),
                When::Moves(p) => w.part(p).is_some_and(|k| self.parts[k].v != 0.0),
                When::Aboard(p) => w.part(p).is_some_and(|k| self.player.grounded && self.player.on == PART | k as u32),
                When::Since(f, t) => self.ages.get(f).is_some_and(|a| *a >= t),
                When::Unseen(p) => w.part(p).is_some_and(|k| {
                    let to = self.poses[k].p - self.player.eye();
                    w.parts[k].area == self.player.area && to.length() < 16.0 && to.normalize_or_zero().dot(self.player.look()) < 0.1
                }),
                When::Away(id, far) => w.bodies.iter().zip(&self.bodies).any(|(d, b)| d.id == id && (b.area != d.area || b.pos.distance(d.pose.p) >= far)),
            });
            if so {
                if self.flags.insert(v.flag.into()) {
                    if !v.text.is_empty() {
                        self.events.push(Event::Say(v.text));
                    }
                    // Worth saving, if it was worth mentioning.
                    if v.keeps && !v.text.is_empty() {
                        self.events.push(Event::Checkpoint);
                    }
                }
            } else if !v.keeps {
                self.flags.remove(v.flag);
            }
        }
        self.weigh();
        self.shine();
        self.tell();
        self.audit();
        self.resound();
        self.tend_wisp();
        self.dream();
        self.doze();
        self.see_out();
        self.peal();
        self.chime();
        self.stir();
        self.tolled = self.tolled.map(|t| (t.0, t.1 + DT)).filter(|t| t.1 < 14.0);
        self.go_round();
        self.puzzled += DT;
        self.line = self.line.map(|l| (l.0, l.1, l.2, l.3 + DT)).filter(|l| l.3 < 0.7);
        self.sensed = self.sensed.map(|t| t + DT).filter(|t| *t < 6.0);
        let mut embers = std::mem::take(&mut self.embers);
        embers.retain_mut(|e| {
            e.life -= DT;
            e.vel += Vec3::NEG_Y * 0.9 * DT;
            let step = e.vel * DT;
            let l = step.length();
            if self.watcher_at(e.area, e.pos + step) {
                self.warm(e.area, e.pos, 0.55, 2.4, None);
                if std::mem::take(&mut self.puzzled) > 4.0 {
                    self.say("It goes out on the bronze. The Auditor makes a note of the time.");
                }
                return false;
            }
            if let Some(h) = self.cast(e.area, e.pos, step / l, l + 0.05, true) {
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

        // Bells. Some do not wait to be rung.
        for (i, s) in self.swings.iter_mut().enumerate() {
            let n = &self.world.nodes[i];
            if n.every > 0.0 && n.area == self.player.area && (self.time / n.every as f64).floor() != ((self.time - DT as f64) / n.every as f64).floor() {
                s.vel += 5.0;
                self.events.push(Event::Tinkle { area: n.area, pos: n.pose.p, note: n.note });
            }
            s.vel += (-s.angle * 14.0 - s.vel * 0.55) * DT;
            s.angle += s.vel * DT;
        }

        // Fallen out of the world, or falling along it for ever, or stuck fast
        // with nothing underfoot: set back a short way, not punished.
        let p = &self.player;
        let more = if p.grounded { DT } else { -DT };
        self.footing = more + if (self.footing > 0.0) == p.grounded { self.footing } else { 0.0 };
        if self.footing > 0.5 && p.on == u32::MAX && p.tip >= 1.0 && Sim::can_go_on(&w, p) {
            self.firm = Player { vel: Vec3::ZERO, ..*p };
        }
        self.returned &= !(p.grounded && Sim::can_go_on(&w, p));
        // Between a chair and a wall there may be neither a floor nor a fall.
        self.caught = if p.grounded || p.area != self.prev.area || p.pos.distance(self.caught.0) > 0.3 { (p.pos, 0.0) } else { (self.caught.0, self.caught.1 + DT) };
        let upright = p.up().y > 0.999;
        let sunk = p.grounded && upright && p.pos.y < w.areas[p.area].deep;
        // Falling sideways out of doors, and already past where anybody walks.
        let lost = w.areas[p.area].edged && !upright && !p.grounded && w.areas[p.area].beyond.iter().any(|b| p.pos.cmpge(b.0).all() && p.pos.cmple(b.1).all());
        if p.pos.y < w.areas[p.area].floor || sunk || (!upright && self.footing < -4.5) || lost || self.caught.1 > 2.0 || !p.pos.is_finite() {
            let a = p.area;
            // Put back there once already, and nothing to stand on: not again.
            let back = self.firm.area == a && !self.returned && Sim::can_go_on(&w, &self.firm);
            self.player = if back { self.firm } else { Player::new(a, w.areas[a].spawn) };
            self.prev = self.player;
            self.footing = 0.0;
            self.caught = (self.player.pos, 0.0);
            self.returned = true;
            self.say(PUT_BACK);
        }

        self.come_back();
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

        // Nothing is offered to somebody who is asleep, or away in their thoughts.
        let up = self.rapt.is_none() && self.asleep.is_none() && self.led.is_none() && self.seat.is_none();
        self.focus = if up { self.find_focus() } else { None };
        if inp.use_ && !self.last.use_ && up {
            self.act();
        }
        // Which discipline, and how far off a held thing hangs.
        let mine: Vec<Art> = Art::ALL.into_iter().filter(|a| self.knows(*a)).collect();
        if let (Some(far), true) = (self.mind, inp.wheel != 0) {
            let near = 1.3 + self.held.map_or(0.3, |h| w.bodies[h.0].half.max_element()) * 1.5;
            self.mind = Some((far + inp.wheel as f32 * 0.5).clamp(near, works::REACH - 3.0));
        } else if !mine.is_empty() {
            let at = mine.iter().position(|a| Some(*a) == self.chosen).unwrap_or(0) as i32;
            let to = match inp.pick {
                0 => mine[(at - inp.wheel as i32).rem_euclid(mine.len() as i32) as usize],
                k => Art::ALL.into_iter().nth(k as usize - 1).filter(|a| self.knows(*a)).unwrap_or(mine[at as usize]),
            };
            if self.chosen != Some(to) {
                self.chosen = Some(to);
                self.events.push(Event::Chose(to));
            }
        }
        self.aimed = match self.chosen {
            Some(Art::Manus) if self.held.is_none() => match self.aim().0 {
                works::Aim::Body(i) if self.penned(i).is_some() => works::Aim::Nothing,
                a => a,
            },
            Some(Art::Gravitas) => self.sight().map_or(works::Aim::Nothing, |s| works::Aim::Rose(s.0)),
            _ => works::Aim::Nothing,
        };
        let cast = inp.cast && !self.last.cast && up;
        let other = inp.throw && !self.last.throw && up;
        if other && self.held.is_some() {
            let dir = self.player.look();
            let mass = w.bodies[self.held.unwrap().0].mass;
            let hard = if self.mind.is_some() { (760.0 / mass).min(13.0) } else { 9.0 / (1.0 + mass * 0.06) };
            if self.mind.is_some() {
                self.events.push(Event::Shove);
            }
            self.drop_held(dir * hard);
            self.events.push(Event::PutDown);
        } else if cast && self.mind.is_some() {
            self.drop_held(Vec3::ZERO);
            self.events.push(Event::PutDown);
        } else if other {
            match self.chosen {
                Some(Art::Ignis) => self.will_o_wisp(),
                Some(Art::Manus) => self.shove(),
                Some(Art::Vox) => {
                    self.sensed = Some(0.0);
                    self.events.push(Event::Sensed);
                }
                Some(Art::Gravitas) => self.right_way_up(),
                None => {}
            }
        } else if cast && self.chosen == Some(Art::Manus) && self.held.is_none() {
            self.take_hold();
        } else if cast && self.chosen == Some(Art::Vox) {
            self.sing();
        } else if cast && self.chosen == Some(Art::Gravitas) {
            self.plumb();
        } else if cast && self.chosen == Some(Art::Ignis) && self.embers.len() < 12 {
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
        // Whatever has just been said wants reading, and voices wait their turn.
        let said = self.events[told.min(self.events.len())..].iter().filter_map(|e| if let Event::Say(t) = e { Some(works::reading(t)) } else { None });
        self.reading = said.fold(self.reading, f32::max);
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
            parts: part_keys(w).into_iter().zip(&self.parts).map(|(k, m)| (k, *m)).collect(),
            spent: w.wicks.iter().zip(&self.wicks).filter(|x| x.1.spent).map(|x| x.0.id.clone()).collect(),
            chosen: self.chosen,
            watchers: w.auditors.iter().zip(&self.watchers).map(|(d, a)| (d.id.to_string(), a.clone())).collect(),
            firm: Some((w.areas[self.firm.area].name.into(), self.firm)),
            inside: Some((w.areas[self.inside.area].name.into(), self.inside)),
            hours: w.dials.iter().zip(&self.hours).map(|(d, h)| (d.id.to_string(), *h)).collect(),
            wisp: self.wisp.map(|l| (w.areas[l.area].name.into(), l.away.unwrap_or(l.pos), l.away.is_some())),
        }
    }

    /// Put a saved game back. Anything the save names that no longer exists is
    /// skipped; anything it doesn't mention stays where it starts.
    pub fn load(world: Arc<World>, s: &Saved) -> Result<Sim, String> {
        if s.world != world.name {
            return Err(format!("this save belongs to \"{}\"", s.world));
        }
        if let Some(old) = s.from_the_old_wood() {
            return Sim::load(world, &old);
        }
        let area = world.area_named(&s.area).ok_or_else(|| format!("unknown place \"{}\"", s.area))?;
        if !s.player.pos.is_finite() || !s.player.frame.is_normalized() {
            return Err("the traveller's position is not a real place".into());
        }
        let mut sim = Sim::new(world.clone());
        sim.player = Player { area, ..s.player };
        if !s.player.sound() {
            // Where is known, and which way up. The rest is only manner.
            sim.player = Player { area, pos: s.player.pos, frame: s.player.frame, grounded: s.player.grounded, ..Player::new(area, Iso::ID) };
        }
        sim.prev = sim.player;
        // Nobody is moved by being saved in the middle of a jump. But a point in
        // the air is not somewhere to be put back to.
        let firm = s.firm.as_ref().and_then(|(n, p)| Some(Player { area: world.area_named(n)?, ..*p }));
        sim.firm = [firm, Some(sim.player).filter(|p| p.grounded)]
            .into_iter()
            .flatten()
            .find(|p| Sim::can_go_on(&world, p))
            .unwrap_or(Player::new(area, world.areas[area].spawn));
        sim.inside = s.inside.as_ref().and_then(|(n, p)| Some(Player { area: world.area_named(n)?, ..*p })).unwrap_or(sim.firm);
        if !Sim::can_go_on(&world, &sim.inside) || sim.inside.up().y < 0.999 {
            sim.inside = Player::new(area, world.areas[area].spawn);
        }
        sim.caught = (sim.player.pos, 0.0);
        for (id, (an, b)) in &s.bodies {
            let (Some(i), Some(a)) = (world.bodies.iter().position(|d| d.id == id), world.area_named(an)) else {
                continue;
            };
            if b.pos.is_finite() && b.rot.is_normalized() {
                sim.bodies[i] = Body { area: a, still: if b.pos == sim.bodies[i].pos { 0.5 } else { 0.0 }, ..*b };
            }
        }
        sim.prev_bodies = sim.bodies.clone();
        for (i, d) in world.wicks.iter().enumerate() {
            if let Some(&l) = s.lit.get(&d.id) {
                sim.wicks[i].lit = l;
                if l && d.fuel.life().is_finite() {
                    // Still burning, and with the whole of itself left to burn.
                    sim.wicks[i].age = 0.0;
                }
            }
            sim.wicks[i].spent = s.spent.contains(&d.id);
        }
        sim.finish_burning();
        let keys = part_keys(&world);
        for (k, d) in world.parts.iter().enumerate() {
            if let Some(m) = s.parts.get(&keys[k]).filter(|m| m.x.is_finite() && m.to.is_finite()) {
                sim.parts[k] = Moving { v: 0.0, ..*m };
                sim.poses[k] = d.pose_at(m.x);
            }
        }
        for k in 0..world.parts.len() {
            sim.poses[k] = sim.part_pose(k);
            sim.prev_poses[k] = sim.poses[k];
            sim.reshape(k);
        }
        for (i, d) in world.auditors.iter().enumerate() {
            if let Some(a) = s.watchers.get(d.id).filter(|a| a.sound() && a.next < d.round.len() && a.afoot(d)) {
                sim.watchers[i] = a.clone();
            }
        }
        for (i, e) in world.eyes.iter().enumerate() {
            sim.gaze[i] = s.flags.contains(e.flag) as u8 as f32;
        }
        sim.flags.extend(s.flags.iter().cloned());
        for (i, d) in world.dials.iter().enumerate() {
            if let Some(h) = s.hours.get(d.id).filter(|h| [h.now, h.to, h.life].iter().all(|v| v.is_finite())) {
                sim.hours[i] = *h;
            }
        }
        sim.prev_hours = sim.hours.clone();
        if let Some((a, p, sent)) = &s.wisp {
            if let Some(area) = world.area_named(a).filter(|_| p.is_finite()) {
                sim.wisp = Some(Wisp { area, pos: *p, vel: Vec3::ZERO, away: sent.then_some(*p), age: 1.0 });
            }
        }
        // What has already come of waiting is not waited for again.
        for r in world.rules.iter().filter(|r| sim.flags.contains(r.flag)) {
            for c in &r.when {
                if let When::Since(f, t) = *c {
                    if sim.flags.contains(f) {
                        let a = sim.ages.entry(f).or_default();
                        *a = a.max(t);
                    }
                }
            }
        }
        for (t, s) in sim.struck.iter_mut().zip(&world.strikes) {
            *t = if sim.flags.contains(s.flag) { 1e6 } else { 0.0 };
        }
        // It has said what it had to say.
        sim.pealing = sim.flags.contains(crate::watch::VOICE).then_some(1e6);
        sim.chosen = s.chosen.filter(|a| sim.knows(*a)).or(sim.chosen);
        sim.journal = s.journal.clone();
        sim.talk = s.talk.clone();
        sim.time = s.time;
        Ok(sim)
    }

    /// Games saved while a cord burned used to open with the fire out, and past
    /// a certain length nothing could start it again. If it had got nearly as far
    /// as the bowl it was going to, say that it arrived.
    fn finish_burning(&mut self) {
        let w = self.world.clone();
        let was = self.wicks.clone();
        let cords = || w.wicks.iter().zip(&was).filter(|(d, _)| d.fuel == Fuel::Cord);
        for (i, d) in w.wicks.iter().enumerate().filter(|(_, d)| d.fuel == Fuel::Brazier) {
            let near = |c: &WickDef| c.area == d.area && c.pos.distance(d.pos) < 2.2;
            if !self.wicks[i].lit && cords().any(|(c, k)| k.spent && near(c)) && !cords().any(|(c, k)| k.lit && near(c)) {
                self.wicks[i].lit = true;
            }
        }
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
        for m in &self.parts {
            eat(m.x.to_bits());
        }
        for h in &self.hours {
            eat(h.now.to_bits());
        }
        for a in &self.watchers {
            eat(a.pos.x.to_bits() ^ a.pos.z.to_bits().rotate_left(7) ^ a.yaw.to_bits().rotate_left(13));
        }
        h
    }
}

/// What each part is called in a save. Shutters are all called "shutter", so
/// after the first of a name the rest are numbered.
fn part_keys(w: &World) -> Vec<String> {
    let mut met: BTreeMap<&str, usize> = BTreeMap::new();
    w.parts
        .iter()
        .map(|p| {
            let n = met.entry(p.id).or_insert(0);
            *n += 1;
            if *n == 1 { p.id.to_string() } else { format!("{}#{n}", p.id) }
        })
        .collect()
}

impl Sim {
    /// Whoever has got up on the roofs, or in behind the houses, and is on
    /// their own feet there, is put back where they last stood.
    fn come_back(&mut self) {
        let w = self.world.clone();
        let beyond = |p: &Player| w.areas[p.area].beyond.iter().any(|b| p.pos.cmpge(b.0).all() && p.pos.cmple(b.1).all());
        if self.firm.up().y > 0.999 && !beyond(&self.firm) {
            self.inside = self.firm;
        }
        let p = &self.player;
        // Carried over it is not the same as walking in it.
        let carried = p.on & PART != 0 && p.on != u32::MAX && w.parts.get((p.on & !PART) as usize).is_some_and(|k| k.motion.rides());
        if !p.grounded || carried || p.up().y < 0.999 || !beyond(p) {
            return;
        }
        let a = &w.areas[p.area];
        let back = self.inside.area == p.area && !beyond(&self.inside) && self.inside.pos.y > a.floor.max(a.deep);
        let to = if back { self.inside } else { Player::new(p.area, a.spawn) };
        // Their feet are put back. Where they are looking is their own affair.
        let h = to.frame.inverse() * p.heading();
        self.player = if back { Player { yaw: (-h.x).atan2(-h.z), pitch: p.pitch, ..to } } else { to };
        self.prev = self.player;
        self.footing = 0.0;
        self.halted = 0.8;
        if std::mem::take(&mut self.shown_back) > 6.0 {
            self.say(a.turned);
        }
    }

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
            Focus::Cold(i) => match self.world.wicks[i].fuel {
                Fuel::Cord => "Feel the cord".into(),
                Fuel::Brazier => "Touch the coals".into(),
                _ => "Touch the wick".into(),
            },
            Focus::Snuff(_) => "Put it out".into(),
            Focus::Heavy(i) => format!("Try to lift the {}", self.world.bodies[i].name),
            Focus::Turn(_) => "Push it round".into(),
            Focus::Stop(i) => {
                let s = &self.world.stopped[i];
                s.words[self.flags.contains(s.flag) as usize].into()
            }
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
