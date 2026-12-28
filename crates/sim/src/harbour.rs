//! What a city sounds like once it has its voice back and nobody in it is
//! doing anything in particular: somebody talking behind a window, a ship
//! leaning on her props, a rope at a mast, a bell a long way off.
//!
//! What is heard, and when, follows from the hour alone, so the same game
//! always sounds the same and there is nothing to save. It is no use to the
//! traveller at all, which is the point of it.

use crate::sim::{Event, Sim, DT};
use crate::watch::VOICE;
use glam::Vec3;

/// Something that makes itself heard now and then.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Life {
    /// People behind a window: 0 a man, 1 a woman, 2 a child.
    Talk(u8),
    /// A hull taking the strain.
    Timber,
    /// A line slapping at a mast.
    Rigging,
    /// A bell on another ship, of this note.
    Bell(f32),
    /// A blackbird. It has been saying the same thing since four o'clock, to
    /// the breath; or else it has thought of something new.
    Blackbird { new: bool },
    Pigeon,
    Owl,
    Cricket,
}

/// Something out of doors that keeps its own time and asks nobody.
#[derive(Clone, Copy, Debug)]
pub struct Wild {
    pub area: usize,
    pub pos: Vec3,
    pub life: Life,
    /// Seconds from one time to the next, and how much of that it may be late by.
    pub every: f32,
    pub late: f32,
    /// Only once this is so, and only until that is.
    pub when: &'static [&'static str],
    pub until: &'static str,
}

/// Something that goes on and on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Drone {
    Bees,
    /// Water going over something.
    Race,
}
#[derive(Clone, Copy, Debug)]
pub struct Droning {
    pub area: usize,
    pub pos: Vec3,
    pub drone: Drone,
    /// Half as loud this far off.
    pub near: f32,
    pub when: &'static [&'static str],
    pub until: &'static str,
}

/// And where it is.
#[derive(Clone, Copy, Debug)]
pub struct Haunt {
    pub area: usize,
    pub pos: Vec3,
    pub life: Life,
}

/// Seconds after the great bell begins, once the shutters are going back: a whole
/// city finds that it can be heard, and everybody has been waiting to say something.
const WAKING: f32 = 15.0;
/// It lasts this long, in so many remarks. After that it is only a harbour.
const ALL_AT_ONCE: f32 = 24.0;
const REMARKS: usize = 44;
/// Something is due about once in this many seconds.
const TURN: f64 = 9.0;
/// Farther off than this it could not be told from the wind. Bells carry.
const EARSHOT: f32 = 46.0;
const BELLSHOT: f32 = 170.0;
/// There is less to be heard over in a wood, but nobody hears a cricket from the next field.
const AFIELD: f32 = 75.0;
const UNDERFOOT: f32 = 20.0;

/// Counting round and round by an awkward fraction visits everything evenly
/// and never comes back to the same order twice.
fn round(n: f64, by: f64) -> f32 {
    (n * by).fract() as f32
}

impl Sim {
    /// How far off something is, by the doorway if that is the way to it.
    fn off(&self, area: usize, pos: Vec3) -> Option<f32> {
        let (p, eye) = (&self.player, self.player.eye());
        let here = (area == p.area).then(|| pos.distance(eye));
        let ways = self.world.areas[p.area].portals.iter().filter(|d| d.to_area == area).map(|d| d.xf.inv().point(pos).distance(eye));
        here.into_iter().chain(ways).min_by(f32::total_cmp)
    }

    /// Whether it is the time for something, by the flags.
    pub fn is_time(&self, when: &[&str], until: &str) -> bool {
        when.iter().all(|f| self.flags.contains(*f)) && (until.is_empty() || !self.flags.contains(until))
    }

    /// Whatever sings in the trees round here.
    fn wilds(&mut self) {
        // Nor can anything be heard to happen where it is no time at all.
        if self.world.dials.iter().any(|d| d.area == self.player.area && !d.blade.is_empty() && !self.flags.contains(d.blade)) {
            return;
        }
        for k in 0..self.world.wild.len() {
            let w = self.world.wild[k];
            let every = w.every as f64;
            let t = self.time / every + (k as f64 * 0.618_033_988_7).fract();
            let n = t.floor();
            let (now, due) = (((t - n) * every) as f32, w.every * w.late * round(n + 7.0 * k as f64, 0.569_840_290_9));
            let far = if w.life == Life::Cricket { UNDERFOOT } else { AFIELD };
            if now - DT < due && due <= now && self.is_time(w.when, w.until) && self.off(w.area, w.pos).is_some_and(|l| l < far) {
                self.heard(Haunt { area: w.area, pos: w.pos, life: w.life }, 1.0);
            }
        }
    }

    pub(crate) fn stir(&mut self) {
        self.wilds();
        let since = self.pealing.unwrap_or(0.0) - WAKING;
        if self.world.haunts.is_empty() || !self.flags.contains(VOICE) || since < 0.0 {
            return;
        }
        if since < ALL_AT_ONCE {
            return self.outcry(since);
        }
        let n = (self.time / TURN).floor();
        let now = (self.time - n * TURN) as f32;
        let due = |t: f32| now - DT < t && t <= now;
        let (which, what, when, more) = (round(n, 0.618_033_988_7), round(n, 0.754_877_666_2), round(n, 0.569_840_290_9), round(n, 0.324_717_957_2));
        // By far the most of it is people.
        let kind = |l: Life| match l {
            Life::Talk(_) => what < 0.50,
            Life::Timber => (0.50..0.64).contains(&what),
            Life::Rigging => (0.64..0.80).contains(&what),
            Life::Bell(_) => (0.80..0.94).contains(&what),
            // They have clocks of their own.
            Life::Blackbird { .. } | Life::Pigeon | Life::Owl | Life::Cricket => false,
        };
        let first = 0.1 + 4.6 * when;
        // Somebody answers, or thinks better of it; a ship's bell is struck in pairs.
        let beats = match what {
            x if x < 0.50 => [first, if more < 0.7 { first + 2.5 + more } else { f32::MAX }],
            x if (0.80..0.94).contains(&x) => [first, first + 0.72],
            _ => [first, f32::MAX],
        };
        let Some(k) = beats.iter().position(|t| due(*t)) else { return };
        let near = self.within(kind);
        if near.is_empty() {
            return;
        }
        let mut i = (which * near.len() as f32) as usize % near.len();
        if let (1, Life::Talk(_)) = (k, near[i].life) {
            // From the next window along.
            i = (i + 1) % near.len();
        }
        self.heard(near[i], 1.0);
    }

    /// Everybody at once, dying away as they remember their manners.
    fn outcry(&mut self, since: f32) {
        // Thick and fast to begin with, and farther and farther between.
        let when = |k: usize| ALL_AT_ONCE * ((k as f32 + 0.9 * round(k as f64, 0.569_840_290_9)) / REMARKS as f32).powf(1.5);
        for k in (0..REMARKS).filter(|k| since - DT < when(*k) && when(*k) <= since) {
            let near = self.within(|l| matches!(l, Life::Talk(_)));
            if !near.is_empty() {
                self.heard(near[(round(k as f64 + 1.0, 0.618_033_988_7) * near.len() as f32) as usize % near.len()], 3.0 - 2.0 * since / ALL_AT_ONCE);
            }
        }
    }

    /// What there is of a kind near enough to be told from the wind.
    fn within(&self, kind: impl Fn(Life) -> bool) -> Vec<Haunt> {
        let far = |h: &Haunt| if let Life::Bell(_) = h.life { BELLSHOT } else { EARSHOT };
        self.world.haunts.iter().filter(|h| kind(h.life) && self.off(h.area, h.pos).is_some_and(|l| l < far(h))).copied().collect()
    }

    fn heard(&mut self, h: Haunt, loud: f32) {
        self.events.push(Event::Stir { area: h.area, pos: h.pos, life: h.life, loud });
    }
}
