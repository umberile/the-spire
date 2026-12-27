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
}

/// And where it is.
#[derive(Clone, Copy, Debug)]
pub struct Haunt {
    pub area: usize,
    pub pos: Vec3,
    pub life: Life,
}

/// Seconds after the great bell begins before anybody thinks of answering it.
const WAKING: f32 = 15.0;
/// Something is due about once in this many seconds.
const TURN: f64 = 9.0;
/// Farther off than this it could not be told from the wind. Bells carry.
const EARSHOT: f32 = 46.0;
const BELLSHOT: f32 = 170.0;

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

    pub(crate) fn stir(&mut self) {
        if self.world.haunts.is_empty() || !self.flags.contains(VOICE) || self.pealing.is_none_or(|t| t < WAKING) {
            return;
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
        };
        let first = 0.1 + 4.6 * when;
        // Somebody answers, or thinks better of it; a ship's bell is struck in pairs.
        let beats = match what {
            x if x < 0.50 => [first, if more < 0.7 { first + 2.5 + more } else { f32::MAX }],
            x if (0.80..0.94).contains(&x) => [first, first + 0.72],
            _ => [first, f32::MAX],
        };
        let Some(k) = beats.iter().position(|t| due(*t)) else { return };
        let w = self.world.clone();
        let near: Vec<_> = w
            .haunts
            .iter()
            .filter(|h| kind(h.life) && self.off(h.area, h.pos).is_some_and(|l| l < if let Life::Bell(_) = h.life { BELLSHOT } else { EARSHOT }))
            .collect();
        if near.is_empty() {
            return;
        }
        let mut i = (which * near.len() as f32) as usize % near.len();
        if let (1, Life::Talk(_)) = (k, near[i].life) {
            // From the next window along.
            i = (i + 1) % near.len();
        }
        let h = near[i];
        self.events.push(Event::Stir { area: h.area, pos: h.pos, life: h.life });
    }
}
