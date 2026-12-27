//! A waltz, for a small band in the next room. Written for the hotel, and
//! played by arithmetic: a fiddle, a bass on the first beat, and somebody at
//! the back with the other two.

use crate::{Rng, Svf};
use std::f32::consts::TAU;

/// Beats a second.
const PACE: f32 = 2.42;

/// Melody: note (0 is a rest) and beats.
#[rustfmt::skip]
const TUNE: &[(u8, u8)] = &[
    (74, 2), (79, 1), (82, 2), (81, 1), (81, 1), (78, 1), (74, 1), (72, 3),
    (72, 2), (74, 1), (75, 1), (74, 1), (72, 1), (70, 3), (0, 1), (74, 1), (79, 1),
    (77, 2), (71, 1), (75, 3), (75, 1), (79, 1), (84, 1), (82, 2), (79, 1),
    (81, 1), (79, 1), (76, 1), (78, 2), (81, 1), (79, 3), (79, 1), (0, 2),
    // The middle, where it cheers up for a while.
    (77, 2), (74, 1), (82, 3), (81, 1), (79, 1), (77, 1), (75, 3),
    (75, 2), (79, 1), (77, 1), (75, 1), (72, 1), (74, 3), (78, 2), (81, 1),
    (82, 2), (81, 1), (79, 2), (74, 1), (75, 1), (77, 1), (79, 1), (84, 3),
    (82, 1), (81, 1), (79, 1), (78, 1), (76, 1), (78, 1), (79, 3), (0, 3),
];

const GM: [u8; 4] = [43, 58, 62, 67];
const D7: [u8; 4] = [38, 57, 60, 66];
const G7: [u8; 4] = [43, 59, 62, 65];
const CM: [u8; 4] = [36, 60, 63, 67];
const A7: [u8; 4] = [45, 58, 61, 67];
const BB: [u8; 4] = [46, 58, 62, 65];
const F7: [u8; 4] = [41, 57, 60, 63];
/// One to a bar: the bass, and three for the other two beats.
#[rustfmt::skip]
const CHORDS: [[u8; 4]; 32] = [
    GM, GM, D7, D7, D7, D7, GM, GM, G7, CM, CM, GM, A7, D7, GM, GM,
    BB, BB, F7, F7, F7, F7, BB, D7, GM, GM, CM, CM, GM, D7, GM, D7,
];
const BEATS: usize = 96;

fn hz(n: u8) -> f32 {
    440.0 * 2f32.powf((n as f32 - 69.0) / 12.0)
}

#[derive(Clone, Copy, Default)]
struct Pluck {
    hz: f32,
    ph: f32,
    e: f32,
    fade: f32,
}

pub struct Band {
    beat: f32,
    /// When each note of the tune begins, in beats.
    starts: Vec<(f32, f32, u8)>,
    plucks: [Pluck; 8],
    next: usize,
    bow: f32,
    ph: [f32; 2],
    pitch: f32,
    body: [Svf; 2],
    soft: f32,
    rng: Rng,
}

impl Band {
    pub fn new() -> Band {
        let mut at = 0.0;
        let starts = TUNE
            .iter()
            .map(|&(n, l)| {
                let s = (at, at + l as f32, n);
                at += l as f32;
                s
            })
            .collect::<Vec<_>>();
        assert_eq!(at as usize, BEATS, "the tune and the chords are different lengths");
        Band { beat: 0.0, starts, plucks: Default::default(), next: 0, bow: 0.0, ph: [0.0; 2], pitch: 440.0, body: Default::default(), soft: 0.0, rng: Rng::new(712) }
    }

    fn pluck(&mut self, n: u8, loud: f32, secs: f32) {
        self.plucks[self.next] = Pluck { hz: hz(n), ph: 0.0, e: loud, fade: 5.0 / secs };
        self.next = (self.next + 1) % self.plucks.len();
    }

    /// One sample. `loud` is 0 when nobody can hear, and then nobody plays,
    /// but they do not lose their place.
    pub fn next(&mut self, loud: f32, rate: f32) -> f32 {
        let was = self.beat;
        // They linger on the second beat, as people who know how do.
        let lilt = [1.10, 0.90, 1.0][was as usize % 3];
        self.beat = (was + PACE * lilt / rate) % BEATS as f32;
        if loud < 1e-4 {
            return 0.0;
        }
        if self.beat as usize != was as usize {
            let b = self.beat as usize;
            let c = CHORDS[b / 3];
            match b % 3 {
                0 => self.pluck(if b / 3 % 2 == 1 { c[0] + 7 } else { c[0] }, 0.50, 1.1),
                _ => {
                    for n in &c[1..] {
                        let l = 0.10 + 0.03 * self.rng.f();
                        self.pluck(*n, l, 0.32);
                    }
                }
            }
        }
        let mut out = 0.0;
        for p in &mut self.plucks {
            if p.e > 1e-4 {
                p.ph = (p.ph + p.hz / rate).fract();
                let a = TAU * p.ph;
                out += (a.sin() + 0.42 * (2.0 * a).sin() + 0.16 * (3.0 * a).sin()) * p.e;
                p.e *= 1.0 - p.fade / rate;
            }
        }
        // The fiddle: a bowed buzz through a wooden box.
        let i = self.starts.partition_point(|s| s.0 <= self.beat).max(1) - 1;
        let (a, z, n) = self.starts[i];
        let on = n > 0 && self.beat < z - 0.10;
        self.bow += ((on as u8 as f32) - self.bow) * (if on { 16.0 } else { 22.0 } / rate);
        if n > 0 {
            // Fingers slide a little on the way to a note.
            self.pitch += (hz(n) - self.pitch) * (42.0 / rate);
        }
        let held = ((self.beat - a) * 0.8).min(1.0);
        let shake = 1.0 + 0.0075 * held * (TAU * 5.6 * self.beat / PACE).sin();
        let mut buzz = 0.0;
        for (k, ph) in self.ph.iter_mut().enumerate() {
            *ph = (*ph + self.pitch * shake * (1.0 + 0.0022 * k as f32) / rate).fract();
            buzz += 1.0 - 2.0 * *ph;
        }
        buzz += self.rng.s() * 0.10;
        let v = self.body[0].run(buzz, 1150.0, 0.9, rate).0 * 0.55 + self.body[1].run(buzz, 2900.0, 2.2, rate).1 * 0.16;
        out += v * self.bow * (0.20 + 0.07 * held);
        // Nothing sharp gets through.
        self.soft += (out - self.soft) * 0.5;
        self.soft * loud * 0.55
    }
}

impl Default for Band {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_band_keeps_time_and_does_not_shout() {
        let mut b = Band::new();
        let r = 24_000.0;
        let out: Vec<f32> = (0..(r * 42.0) as usize).map(|_| b.next(1.0, r)).collect();
        let peak = out.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        let rms = (out.iter().map(|v| v * v).sum::<f32>() / out.len() as f32).sqrt();
        println!("waltz: average {:.1} dB, peak {:.1} dB", 20.0 * rms.log10(), 20.0 * peak.log10());
        assert!(peak < 0.8 && peak > 0.12 && rms > 0.02, "peak {peak}, average {rms}");
        // Unheard, they go on with it.
        let (mut heard, mut not) = (Band::new(), Band::new());
        for _ in 0..(r * 9.0) as usize {
            heard.next(1.0, r);
            assert_eq!(not.next(0.0, r), 0.0);
        }
        assert_eq!(heard.beat, not.beat);
    }
}
