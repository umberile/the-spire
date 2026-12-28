//! The Auditors, the silence they keep, and the bells they would sooner
//! nobody rang.

use crate::bvh::Tri;
use crate::level::*;
use crate::player::Player;
use crate::sim::{Event, Sim, DT};
use crate::works::PART;
use glam::{Quat, Vec3};

/// Set when a city has its voice back. Until then, nothing in it is heard.
pub const VOICE: &str = "voice";
/// How high an Auditor's eyes are, and how much room it takes up.
pub const EYES: f32 = 2.78;
const GIRTH: f32 = 0.62;
const TALL: f32 = 3.2;
/// They keep a dignified pace. Anybody can walk away from one.
const PACE: f32 = 1.35;
const COMING: f32 = 2.5;
/// A door opening is no reason to look up. How long somebody has, having come
/// in at one, before anybody begins to wonder.
const GRACE: f32 = 2.0;
/// How high a step it takes, up or down. Anything more is furniture.
const STEP: f32 = 0.2;
/// How long it gets nowhere for before it thinks of somewhere else to be, and
/// how long it goes round the edge of something.
const PATIENCE: f32 = 1.5;
const ROUND: f32 = 12.0;
/// How long they look something up for, once reminded.
pub const LOOKING_UP: f32 = 7.0;
/// How long it takes over offering one, however near it was to begin with.
const OFFER: f32 = 1.0;
/// Close enough to offer an arm.
const ARM: f32 = 1.45;
/// Seconds: the arm is taken, the walk is over, and you are on your own again.
pub const LED: f32 = 1.3;
const LEFT: f32 = 3.4;
/// The great bell: how long between strokes, and how many.
pub const STROKE: f32 = 4.6;
pub const STROKES: u32 = 12;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Mood {
    /// Going its rounds.
    Round,
    /// Coming over. How long since it last saw who it is coming for.
    Coming(f32),
    /// Going back the way it came.
    Back,
    /// Its nose in the ledger, for this much longer.
    Ledger(f32),
    /// Off duty, for good.
    Done,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Watcher {
    pub pos: Vec3,
    pub yaw: f32,
    /// The head, from straight ahead, and how far it is bowed.
    pub turn: f32,
    pub bow: f32,
    pub mood: Mood,
    /// How sure it is that there is somebody there: 0 not at all, 1 quite.
    pub sure: f32,
    pub seen: Vec3,
    /// The stop on its round that it is making for, and which way along.
    pub next: usize,
    pub back: bool,
    pub wait: f32,
    pub gone: f32,
    trail: Vec<Vec3>,
    /// How near it is to giving up on getting where it is going, 0 to 1.
    #[serde(default)]
    stuck: f32,
    /// Which way round something it is going (left, if above nothing), and for
    /// how many seconds yet it will not change its mind.
    #[serde(default)]
    side: f32,
    /// How far off the straight way that is taking it.
    #[serde(default)]
    bend: f32,
}

impl Watcher {
    pub fn new(d: &Auditor) -> Watcher {
        let to = d.round.get(1).map_or(d.face, |p| p.0 - d.round[0].0);
        let yaw = to.x.atan2(to.z);
        Watcher { pos: d.round[0].0, yaw, turn: 0.0, bow: 0.0, mood: Mood::Round, sure: 0.0, seen: Vec3::ZERO, next: 0, back: false, wait: 1.0, gone: 0.0, trail: vec![], stuck: 0.0, side: 0.0, bend: 0.0 }
    }
    /// Make for the stop after this one, whichever way along it is going.
    fn go_on(&mut self, d: &Auditor) {
        let last = d.round.len() - 1;
        if d.ring {
            self.next = (self.next + 1) % d.round.len();
            return;
        }
        if self.next == last {
            self.back = true;
        } else if self.next == 0 {
            self.back = false;
        }
        self.next = if self.back { self.next - 1 } else { self.next + 1 };
    }
    /// It faces +z, before turning.
    pub fn iso(&self) -> Iso {
        Iso::new(self.pos, Quat::from_rotation_y(self.yaw))
    }
    pub fn eyes(&self) -> Vec3 {
        self.pos + Vec3::Y * EYES
    }
    pub fn gaze(&self) -> Vec3 {
        Quat::from_rotation_y(self.yaw + self.turn) * Vec3::Z
    }
    /// Whether it is standing about as high as its round is. An older save may
    /// have left one up on the furniture.
    pub fn afoot(&self, d: &Auditor) -> bool {
        let near = |f: fn(f32, f32) -> f32| d.round.iter().map(|r| r.0.y).reduce(f).unwrap_or(self.pos.y);
        self.pos.y > near(f32::min) - 0.4 && self.pos.y < near(f32::max) + 0.4
    }
    pub fn sound(&self) -> bool {
        self.pos.is_finite() && self.yaw.is_finite() && self.turn.is_finite() && self.bow.is_finite() && self.sure.is_finite()
    }
}

/// The short way round from one bearing to another.
fn swing(from: f32, to: f32) -> f32 {
    (to - from + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

impl Sim {
    /// How completely silent it is where the traveller stands: 0 to 1.
    pub fn hush(&self) -> f32 {
        if self.flags.contains(VOICE) {
            return 0.0;
        }
        let p = self.player.eye();
        let mut h = 0.0f32;
        for z in self.world.areas[self.player.area].zones.iter().filter(|z| z.hush > 0.0) {
            let out = (z.local(p).abs() - z.half).max_element();
            h = h.max(z.hush * (1.0 - (out / z.soft.max(0.01)).clamp(0.0, 1.0)));
        }
        h
    }

    /// Whether an Auditor could make out the traveller from where it is, and how
    /// well: 0 not at all, 1 at arm's length.
    pub fn makes_out(&self, i: usize) -> f32 {
        let (d, w, p) = (&self.world.auditors[i], &self.watchers[i], &self.player);
        if d.area != p.area {
            return 0.0;
        }
        let eyes = w.eyes();
        let to = p.pos + p.up() * 0.9 - eyes;
        let flat = to.with_y(0.0).length();
        // Nobody has ever asked them to audit a ceiling, however far off.
        let above = p.up().y < 0.5 && to.y > 0.6;
        if flat < 0.01 || above || to.y > flat * 0.36 {
            return if flat < 1.2 && to.y.abs() < 3.0 { 1.0 } else { 0.0 };
        }
        let carrying = self.held.is_some_and(|h| self.wicks.iter().enumerate().any(|(k, s)| s.lit && self.world.wicks[k].body == Some(h.0)));
        let bright = if carrying || self.wisp.is_some() { 1.3 } else { 1.0 };
        let far = d.keen * bright * (1.0 - 0.45 * p.crouch);
        // Straight ahead they miss nothing. Out of the corner of an eye they do.
        let ahead = w.gaze().dot(to.with_y(0.0) / flat);
        let wide = ((ahead - 0.10) / 0.55).clamp(0.0, 1.0);
        let near = 1.0 - flat / far;
        if near <= 0.0 || wide <= 0.0 {
            return 0.0;
        }
        let clear = [p.eye(), p.pos + p.up() * 0.7].into_iter().any(|at| {
            let v = at - eyes;
            let l = v.length();
            self.cast(p.area, eyes, v / l, l - 0.05, false).is_none()
        });
        if clear { (0.25 + 0.75 * near) * wide } else { 0.0 }
    }

    pub(crate) fn audit(&mut self) {
        let w = self.world.clone();
        let awake = !self.flags.contains(VOICE);
        self.arrived += DT;
        for (i, d) in w.auditors.iter().enumerate() {
            // Nobody walks the rounds of a place there is nobody in.
            if d.area != self.player.area && !w.areas[self.player.area].portals.iter().any(|p| p.to_area == d.area) {
                continue;
            }
            let sees = if awake && self.led.is_none() && self.arrived > GRACE { self.makes_out(i) } else { 0.0 };
            let me = self.player.pos;
            let mut a = self.watchers[i].clone();
            if !awake {
                a.mood = Mood::Done;
            }
            // Singing reminds them of something they had meant to look up.
            let sung = self.pulses.iter().any(|q| q.area == d.area && {
                let l = q.pos.distance(a.eyes());
                l < q.r && l >= q.r - 17.0 * DT * 1.5 && l < 17.0
            });
            if sung && a.mood != Mood::Done {
                a.mood = Mood::Ledger(LOOKING_UP);
                a.sure = 0.0;
                self.events.push(Event::Lulled { area: d.area, pos: a.eyes() });
            }
            let was = a.sure;
            if !matches!(a.mood, Mood::Ledger(_) | Mood::Done) {
                // They notice running.
                let haste = if self.player.vel.length() > 5.0 { 1.4 } else { 1.0 };
                a.sure = (a.sure + if sees > 0.0 { DT * (0.30 + 0.75 * sees) * haste } else { -DT * 0.30 }).clamp(0.0, 1.0);
                if sees > 0.0 {
                    a.seen = me;
                }
            }
            if was < 0.18 && a.sure >= 0.18 && a.mood == Mood::Round {
                self.events.push(Event::Noticed { area: d.area, pos: a.eyes() });
            }
            let to = |p: Vec3| {
                let v = p - a.pos;
                v.x.atan2(v.z)
            };
            // What it wants: which way to face, how fast to go, where to look.
            let (mut face, mut pace, mut look, mut bow) = (a.yaw, 0.0, 0.0, 0.0);
            let mut goal = a.pos;
            match a.mood {
                Mood::Done => {
                    // Up, towards where it came from.
                    face = to(d.done);
                    bow = -0.34;
                }
                Mood::Ledger(t) => {
                    a.mood = if t > DT { Mood::Ledger(t - DT) } else if a.trail.is_empty() { Mood::Round } else { Mood::Back };
                    bow = 0.62;
                }
                Mood::Coming(lost) => {
                    let lost = if sees > 0.0 { 0.0 } else { lost + DT };
                    face = to(a.seen);
                    goal = a.seen;
                    // Nothing that size sets off all at once.
                    a.wait += DT;
                    pace = COMING * (0.25 + 0.75 * a.wait).min(1.0);
                    if sees > 0.0 && goal.with_y(0.0).distance(a.pos.with_y(0.0)) < ARM * 0.8 {
                        pace = 0.0;
                    }
                    a.mood = if lost > 3.2 || (lost > 0.8 && goal.with_y(0.0).distance(a.pos.with_y(0.0)) < 0.8) { Mood::Back } else { Mood::Coming(lost) };
                    if a.mood == Mood::Back {
                        a.sure = 0.0;
                    }
                }
                // Whoever it has by the arm has all its attention until they are gone.
                Mood::Back if self.led.is_some_and(|t| t < LED) && (me - a.pos).with_y(0.0).length() < ARM + 0.4 => {
                    face = to(me);
                    bow = 0.45;
                }
                Mood::Back => {
                    if let Some(p) = a.trail.last().copied() {
                        goal = p;
                        face = to(p);
                        pace = PACE;
                        if p.with_y(0.0).distance(a.pos.with_y(0.0)) < 0.35 {
                            a.trail.pop();
                        }
                    } else {
                        (a.mood, a.wait) = (Mood::Round, 0.0);
                    }
                    if a.sure >= 1.0 {
                        (a.mood, a.wait) = (Mood::Coming(0.0), 0.0);
                    }
                }
                Mood::Round => {
                    let (stop, rest) = d.round[a.next];
                    if a.sure > 0.18 {
                        // It stops, and turns its head, and then the rest of it.
                        look = swing(a.yaw, to(a.seen));
                        if a.sure > 0.45 || look.abs() > 1.2 {
                            face = to(a.seen);
                        }
                        if a.sure >= 1.0 {
                            (a.mood, a.wait) = (Mood::Coming(0.0), 0.0);
                            a.trail.clear();
                            a.trail.push(a.pos);
                            self.events.push(Event::Coming { area: d.area, pos: a.eyes() });
                        }
                    } else if stop.with_y(0.0).distance(a.pos.with_y(0.0)) < 0.18 {
                        a.wait += DT;
                        if d.round.len() == 1 {
                            face = d.face.x.atan2(d.face.z);
                        }
                        // It looks about, in no hurry.
                        look = (a.wait * 0.9).sin() * 0.55 * (a.wait * 1.2).min(1.0);
                        if a.wait > rest && d.round.len() > 1 {
                            a.wait = 0.0;
                            a.go_on(d);
                        }
                    } else {
                        goal = stop;
                        face = to(stop);
                        pace = PACE;
                        look = (self.time as f32 * 0.55 + i as f32 * 1.7).sin() * 0.30;
                    }
                }
            }
            if pace > 0.0 {
                face += a.bend;
            }
            let turn = swing(a.yaw, face);
            let quick = if matches!(a.mood, Mood::Coming(_)) { 2.6 } else { 1.25 };
            a.yaw += turn.clamp(-quick * DT, quick * DT);
            a.turn += (look.clamp(-1.25, 1.25) - a.turn).clamp(-1.5 * DT, 1.5 * DT);
            a.bow += (bow - a.bow).clamp(-1.3 * DT, 1.3 * DT);
            // It walks where it is facing, once it is facing there.
            if pace > 0.0 && turn.abs() < 0.9 {
                let v = (goal - a.pos).with_y(0.0);
                let l = v.length();
                if l > 0.02 {
                    let step = (pace * DT).min(l);
                    let from = a.pos;
                    let way = self.stride(d, &a, goal, step);
                    let bend = way.map_or(0.0, |w| w.1);
                    if let Some((p, _)) = way {
                        a.pos = p;
                    }
                    a.gone += from.distance(a.pos);
                    a.bend += (bend - a.bend) * 0.12;
                    a.side = if bend != 0.0 { bend.signum() } else { a.side.signum() * (a.side.abs() - DT).max(0.0) };
                    a.stuck = if way.is_none() { a.stuck + DT / PATIENCE } else if a.side != 0.0 { a.stuck + DT / ROUND } else { 0.0 };
                    if a.stuck > 1.0 || (way.is_none() && matches!(a.mood, Mood::Coming(_))) {
                        // There is no getting there from here.
                        (a.stuck, a.side) = (0.0, 0.0);
                        match a.mood {
                            Mood::Coming(_) => {
                                a.mood = Mood::Back;
                                a.sure = 0.0;
                            }
                            Mood::Back => { a.trail.pop(); }
                            Mood::Round if d.ring => a.go_on(d),
                            // Back the way it came, from whichever end.
                            Mood::Round if d.round.len() > 1 => {
                                a.back = !a.back;
                                a.next = if a.back { a.next.max(1) - 1 } else { (a.next + 1).min(d.round.len() - 1) };
                            }
                            _ => {}
                        }
                    }
                    if matches!(a.mood, Mood::Coming(_)) && a.trail.last().is_none_or(|t| t.distance(a.pos) > 0.7) {
                        a.trail.push(a.pos);
                    }
                }
            }
            // Close enough; and never in the same breath as making up its mind, or
            // somebody who met one coming round a corner would have no time to sing.
            let reach = (me - a.pos).with_y(0.0).length();
            if matches!(a.mood, Mood::Coming(_)) && a.wait > OFFER && sees > 0.0 && reach < ARM && (me.y - a.pos.y).abs() < 1.6 && self.player.up().y > 0.9 && self.asleep.is_none() && self.rapt.is_none() {
                self.drop_held(Vec3::ZERO);
                self.led = Some(0.0);
                a.mood = Mood::Back;
                a.sure = 0.0;
                self.events.push(Event::Led);
            }
            self.watchers[i] = a;
        }
    }

    /// One step for something three metres high, going round what it meets: where
    /// that gets it, and how far off the straight way it had to turn.
    fn stride(&self, d: &Auditor, a: &Watcher, goal: Vec3, step: f32) -> Option<(Vec3, f32)> {
        let from = a.pos;
        let dir = (goal - from).with_y(0.0).normalize_or_zero();
        let inside = |p: Vec3| p.x >= d.leash.0.x && p.z >= d.leash.0.z && p.x <= d.leash.1.x && p.z <= d.leash.1.z;
        // Whatever stands near enough to brush against.
        let (lo, hi) = (from + Vec3::new(-GIRTH, STEP, -GIRTH) - step, from + Vec3::new(GIRTH, TALL, GIRTH) + step);
        let mut near = vec![];
        self.world.areas[d.area].bvh.overlap(lo, hi, |t| near.push(*t));
        self.parts_near(d.area, lo, hi, &mut near);
        let room = |p: Vec3| {
            let (foot, neck) = (p + Vec3::Y * (STEP + GIRTH), p + Vec3::Y * (TALL - GIRTH));
            near.iter().map(|t| { let (s, q) = t.closest_segment(foot, neck); s.distance(q) }).fold(GIRTH, f32::min)
        };
        let now = room(from);
        let free = |bend: f32| {
            let to = from + Quat::from_rotation_y(bend) * dir * step;
            // One that is too close to something already may only draw away.
            if !inside(to) || room(to) < now.min(GIRTH - 0.001) {
                return None;
            }
            let g = self.cast(d.area, to + Vec3::Y * 0.8, Vec3::NEG_Y, 1.6, false)?;
            ((g.dist - 0.8).abs() <= STEP).then(|| (to.with_y(to.y + 0.8 - g.dist), bend))
        };
        if let Some(p) = free(0.0) {
            return Some(p);
        }
        // Round it, and all the way round if where it is going is on the far
        // side; but nobody beyond the end of its beat is worth walking up and
        // down for.
        let most = if inside(goal) { 8 } else { 4 };
        let round = |side: f32| (1..=most).map(|k| side * 0.3 * k as f32).find_map(free);
        if a.side != 0.0 {
            return round(a.side.signum()).or_else(|| round(-a.side.signum()));
        }
        match (round(1.0), round(-1.0)) {
            (Some(l), Some(r)) => Some(if l.1 <= -r.1 { l } else { r }),
            (l, r) => l.or(r),
        }
    }

    /// Whether one of them is standing here.
    pub(crate) fn watcher_at(&self, area: usize, at: Vec3) -> bool {
        // A little less than its skirts, so that what is thrown past one goes past.
        self.world.auditors.iter().zip(&self.watchers).any(|(d, a)| {
            let v = at - a.pos;
            d.area == area && v.with_y(0.0).length() < 0.5 && (0.0..3.2).contains(&v.y)
        })
    }

    /// Something to bump into, while they are not looking.
    pub(crate) fn watchers_near(&self, out: &mut Vec<Tri>) {
        for (d, a) in self.world.auditors.iter().zip(&self.watchers) {
            if d.area != self.player.area || a.pos.distance_squared(self.player.pos) > 16.0 || matches!(a.mood, Mood::Coming(_)) {
                continue;
            }
            let ring = |k: usize, y: f32| {
                let t = std::f32::consts::TAU * k as f32 / 8.0;
                a.pos + Vec3::new(t.cos() * GIRTH, y, t.sin() * GIRTH)
            };
            for k in 0..8 {
                let (p, q, r, s) = (ring(k, 0.0), ring(k, 3.2), ring(k + 1, 3.2), ring(k + 1, 0.0));
                for t in [[p, q, r], [p, r, s]] {
                    out.extend(Tri::new(t[0], t[1], t[2], u32::MAX, crate::geo::Mat::Bronze as u8, false).map(|t| Tri { body: PART | (PART - 1), ..t }));
                }
            }
        }
    }

    /// Being walked back to the harbour, very civilly.
    pub(crate) fn see_out(&mut self) {
        let Some(t) = self.led else { return };
        let to = t + DT;
        if t < LED && to >= LED {
            if let Some((area, at)) = self.world.harbour {
                self.player = Player::new(area, at);
                self.prev = self.player;
                self.wisp = None;
                self.embers.clear();
                self.pulses.clear();
                self.stand_firm();
            }
            let n = self.talk.entry("led".into()).or_insert(0);
            let line = self.world.courtesies.get((*n).min(self.world.courtesies.len().saturating_sub(1))).copied();
            *n += 1;
            if let Some(l) = line {
                self.events.push(Event::Say(l));
            }
            if let Some(d) = self.world.slip {
                if !self.journal.iter().any(|j| j == d) {
                    self.note(d);
                    self.events.push(Event::Found(d));
                }
            }
            self.events.push(Event::Checkpoint);
        }
        self.led = (to < LEFT).then_some(to);
    }

    /// How dark it is while being seen out.
    pub fn led_away(&self) -> f32 {
        let Some(t) = self.led else { return 0.0 };
        let s = |a: f32, b: f32| {
            let x = ((t - a) / (b - a)).clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        s(0.3, LED - 0.1) * (1.0 - s(LED + 0.4, LEFT))
    }

    /// Whether a loose thing has been hung where it belongs, and stays there.
    pub fn hung(&self, body: usize) -> bool {
        self.world.cradles.iter().any(|c| c.body == body && self.flags.contains(c.flag))
    }

    /// Things brought back to where they hang take themselves up on the hook.
    pub(crate) fn hang(&mut self) {
        let w = self.world.clone();
        for c in &w.cradles {
            let n = &w.nodes[c.node];
            let at = n.pose.then(&Iso::ID);
            if !self.flags.contains(c.flag) {
                let b = &self.bodies[c.body];
                let mine = self.held.is_some_and(|h| h.0 == c.body);
                if b.area != n.area || b.pos.distance(at.point(c.at)) > c.near {
                    continue;
                }
                if mine {
                    self.drop_held(Vec3::ZERO);
                }
                self.flags.insert(c.flag.into());
                self.swings[c.node].vel = 1.0;
                self.events.push(Event::Latch { area: n.area, pos: at.p });
                self.events.push(Event::Say(c.text));
                self.events.push(Event::Checkpoint);
            }
            let q = at.q * Quat::from_axis_angle(n.axis, self.swings[c.node].angle);
            let want = Iso::new(at.p, q).point(c.at);
            let b = &mut self.bodies[c.body];
            // Drawn up on to it, not there all at once.
            let near = b.area == n.area && b.pos.distance(want) < 3.0;
            let k = if near { 0.12 } else { 1.0 };
            b.area = n.area;
            b.pos = if b.pos.distance(want) < 0.02 { want } else { b.pos.lerp(want, k) };
            b.rot = b.rot.slerp(q, k).normalize();
            (b.vel, b.spin, b.still) = (Vec3::ZERO, Vec3::ZERO, 0.5);
        }
    }

    /// Clocks that have come to an hour.
    pub(crate) fn chime(&mut self) {
        let w = self.world.clone();
        for (s, t) in w.strikes.iter().zip(&mut self.struck) {
            if !self.flags.contains(s.flag) {
                *t = 0.0;
                continue;
            }
            let n = |t: f32| ((t - Strikes::WAIT) / Strikes::EVERY).floor();
            let was = *t;
            *t += DT;
            if n(was) == n(*t) || n(*t) < 0.0 || n(*t) >= s.count as f32 {
                continue;
            }
            // From where it is, if that is here or through a doorway, and
            // otherwise from over the walls.
            let me = self.player.area;
            let near = me == s.area || w.areas[me].portals.iter().any(|p| p.to_area == s.area);
            let (area, pos) = if near { (s.area, s.pos) } else { (me, self.player.eye() + Vec3::Y * 24.0) };
            self.events.push(Event::Bell { area, pos, note: s.note });
        }
    }

    /// The great bell, which nobody is ringing.
    pub(crate) fn peal(&mut self) {
        if self.world.great.is_empty() || !self.flags.contains(VOICE) {
            return;
        }
        let was = self.pealing.unwrap_or(-DT);
        let now = was + DT;
        self.pealing = Some(now);
        let stroke = |t: f32| (t / STROKE).floor();
        if stroke(was) == stroke(now) || stroke(now) as u32 >= STROKES {
            return;
        }
        let w = self.world.clone();
        for &k in &w.great {
            // Pushed the way it is going already.
            let s = &mut self.swings[k];
            s.vel += if s.vel < 0.0 { -1.5 } else { 1.5 };
        }
        // From where it hangs, if that is here or through a doorway. Otherwise from over everything.
        let me = self.player.area;
        let nodes = || w.great.iter().map(|&k| &w.nodes[k]);
        let near = nodes().find(|n| n.area == me).or_else(|| nodes().find(|n| w.areas[me].portals.iter().any(|p| p.to_area == n.area)));
        let (area, pos) = near.map_or((me, self.player.eye() + Vec3::Y * 24.0), |n| (n.area, n.pose.p));
        self.events.push(Event::Bell { area, pos, note: w.nodes[w.great[0]].note });
        if let Some(t) = w.tolls.iter().find(|t| t.flag == VOICE) {
            self.tolled = Some((t.over, 0.0));
        }
    }

    /// A bell is struck, by hand or by force.
    pub(crate) fn strike(&mut self, i: usize, hard: f32) {
        let w = self.world.clone();
        let n = &w.nodes[i];
        self.swings[i].vel += hard;
        if n.ring.is_empty() || (!n.when.is_empty() && !self.flags.contains(n.when)) {
            return;
        }
        self.events.push(Event::Bell { area: n.area, pos: n.pose.p, note: n.note });
        if self.flags.insert(n.ring.into()) {
            self.events.push(Event::Checkpoint);
        }
        if let Some(t) = w.tolls.iter().find(|t| t.flag == n.ring) {
            self.tolled = Some((t.over, 0.0));
        }
    }
}
