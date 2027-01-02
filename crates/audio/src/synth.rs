//! The recordings, except that nothing was recorded.

use crate::{Cue, Rng, Surface, Svf, Throat, SURFACES};
use std::f32::consts::TAU;

pub const BELL_HZ: f32 = 196.0;
pub const CHIME_HZ: f32 = 523.25;
const STEPS: usize = 7;
const KNOCKS: usize = 4;

pub struct Bank {
    pub clips: Vec<Vec<f32>>,
    index: Vec<(Cue, usize, usize)>,
}

struct Make {
    rate: f32,
    rng: Rng,
    out: Vec<f32>,
}

impl Make {
    fn new(rate: f32, seed: u32, secs: f32) -> Make {
        Make { rate, rng: Rng::new(seed), out: vec![0.0; (secs * rate) as usize] }
    }
    /// Filtered noise with a shaped loudness. `f` gives (loudness, pitch).
    fn noise(&mut self, at: f32, secs: f32, q: f32, band: usize, f: impl Fn(f32) -> (f32, f32)) {
        let (a, n) = ((at * self.rate) as usize, (secs * self.rate) as usize);
        let mut s = Svf::default();
        for i in 0..n {
            let t = i as f32 / n as f32;
            let (g, hz) = f(t);
            let x = self.rng.s();
            let (l, b, h) = s.run(x, hz, q, self.rate);
            if let Some(o) = self.out.get_mut(a + i) {
                *o += [l, b, h][band] * g;
            }
        }
    }
    /// A struck note that dies away.
    fn note(&mut self, at: f32, hz: f32, gain: f32, secs: f32) {
        let a = (at * self.rate) as usize;
        let ph = self.rng.f() * 0.4;
        let k = 6.9 / (secs * self.rate);
        let rise = 0.0006 * self.rate;
        for i in 0..self.out.len().saturating_sub(a) {
            let e = (-(i as f32) * k).exp();
            if e < 1e-4 {
                break;
            }
            let up = (i as f32 / rise).min(1.0);
            self.out[a + i] += (TAU * hz * i as f32 / self.rate + ph).sin() * gain * e * up;
        }
    }
    /// Something with a throat: `f` gives (loudness, pitch) all the way along,
    /// and a little of the octave comes with it.
    fn whistle(&mut self, at: f32, secs: f32, f: impl Fn(f32) -> (f32, f32)) {
        let (a, n) = ((at * self.rate) as usize, (secs * self.rate) as usize);
        let mut ph = 0.0f32;
        for i in 0..n {
            let (g, hz) = f(i as f32 / n as f32);
            ph = (ph + hz / self.rate).fract();
            if let Some(o) = self.out.get_mut(a + i) {
                *o += ((TAU * ph).sin() + 0.07 * (2.0 * TAU * ph).sin()) * g;
            }
        }
    }
    /// Grains of grit: tiny separate clicks.
    fn grit(&mut self, at: f32, secs: f32, count: usize, gain: f32, lo: f32, hi: f32) {
        for _ in 0..count {
            let t = at + self.rng.f() * secs;
            let hz = self.rng.range(lo, hi);
            let g = gain * self.rng.f().powi(2);
            self.noise(t, 0.006, 2.0, 1, move |t| (g * (1.0 - t).powi(2), hz));
        }
    }
    /// Bring to a loudness, remove any lean, and make sure it ends in silence.
    fn done(mut self, peak: f32) -> Vec<f32> {
        let n = self.out.len();
        // One-pole high-pass at 20 Hz.
        let k = 1.0 - TAU * 20.0 / self.rate;
        let (mut x0, mut y0) = (0.0, 0.0);
        for o in &mut self.out {
            let y = k * (y0 + *o - x0);
            (x0, y0) = (*o, y);
            *o = y;
        }
        let top = self.out.iter().fold(1e-6f32, |m, x| m.max(x.abs()));
        let fade = (0.02 * self.rate) as usize;
        for (i, o) in self.out.iter_mut().enumerate() {
            let end = ((n - 1 - i) as f32 / fade as f32).min(1.0);
            let start = (i as f32 / (0.0008 * self.rate)).min(1.0);
            *o *= peak / top * end * start;
        }
        self.out
    }
}

fn step(rate: f32, s: Surface, seed: u32, hard: f32) -> Vec<f32> {
    let mut m = Make::new(rate, seed * 131 + s as u32 * 17 + 3, 0.34 + 0.2 * hard);
    // Heel, then toe.
    let toe = m.rng.range(0.055, 0.085);
    for (at, g) in [(0.002, 1.0f32), (toe, 0.45 - 0.25 * hard)] {
        match s {
            Surface::Stone => {
                let hz = m.rng.range(1300.0, 2100.0);
                m.noise(at, 0.020, 1.4, 1, move |t| (0.75 * g * (1.0 - t).powi(3), hz));
                let hz = m.rng.range(82.0, 105.0);
                m.note(at, hz, 0.55 * g, 0.09 + 0.10 * hard);
                m.noise(at, 0.09, 0.7, 0, move |t| (0.35 * g * (1.0 - t).powi(2), 420.0));
                m.grit(at, 0.10, 9, 0.30 * g, 2600.0, 6500.0);
            }
            Surface::Earth => {
                m.noise(at, 0.13, 0.7, 0, move |t| (0.9 * g * (t * 14.0).min(1.0) * (1.0 - t).powi(2), 330.0));
                m.note(at, 66.0, 0.45 * g, 0.12);
                m.grit(at + 0.01, 0.12, 14, 0.22 * g, 1200.0, 3800.0);
            }
            Surface::Grass => {
                let hz = m.rng.range(2400.0, 3600.0);
                m.noise(at, 0.17, 0.6, 1, move |t| (0.42 * g * (t * std::f32::consts::PI).sin().powi(2), hz * (1.0 + 0.4 * t)));
                m.noise(at, 0.12, 0.7, 0, move |t| (0.7 * g * (1.0 - t).powi(2), 260.0));
                m.note(at, 60.0, 0.30 * g, 0.10);
            }
            Surface::Leaves => {
                // Dry ones, several deep: a crush, and then each of them.
                let hz = m.rng.range(2900.0, 4200.0);
                m.noise(at, 0.15, 0.5, 1, move |t| (0.34 * g * (t * 9.0).min(1.0) * (1.0 - t).powi(2), hz * (1.0 - 0.25 * t)));
                m.noise(at, 0.10, 0.7, 0, move |t| (0.50 * g * (1.0 - t).powi(2), 300.0));
                m.grit(at, 0.19, 34, 0.50 * g, 2200.0, 7200.0);
                m.note(at, 62.0, 0.26 * g, 0.09);
            }
            Surface::Wood => {
                let b = m.rng.range(0.92, 1.1);
                for (hz, k, d) in [(118.0, 0.65, 0.12), (232.0, 0.36, 0.09), (415.0, 0.20, 0.06), (760.0, 0.10, 0.04)] {
                    m.note(at, hz * b, k * g, d + 0.05 * hard);
                }
                m.noise(at, 0.018, 1.0, 1, move |t| (0.45 * g * (1.0 - t).powi(2), 1500.0));
            }
            Surface::Metal => {
                let b = m.rng.range(0.92, 1.1);
                for (hz, k, d) in [(310.0, 0.30, 0.22), (742.0, 0.24, 0.30), (1290.0, 0.18, 0.24), (2210.0, 0.10, 0.16)] {
                    m.note(at, hz * b, k * g, d);
                }
                m.noise(at, 0.012, 1.0, 1, move |t| (0.5 * g * (1.0 - t).powi(2), 2800.0));
            }
            Surface::Cloth => {
                m.noise(at, 0.11, 0.7, 0, move |t| (0.6 * g * (t * 18.0).min(1.0) * (1.0 - t).powi(2), 240.0));
                m.note(at, 72.0, 0.35 * g, 0.08);
            }
        }
    }
    if hard > 0.0 {
        m.note(0.0, 52.0, 0.9 * hard, 0.20);
        m.noise(0.0, 0.16, 0.7, 0, move |t| (0.7 * hard * (1.0 - t).powi(2), 190.0));
    }
    let peak = match s {
        Surface::Stone => 0.30,
        Surface::Wood => 0.33,
        Surface::Metal => 0.24,
        Surface::Earth => 0.30,
        Surface::Grass | Surface::Leaves => 0.24,
        Surface::Cloth => 0.22,
    };
    m.done(peak * (1.0 + 0.6 * hard))
}

fn knock(rate: f32, s: Surface, seed: u32) -> Vec<f32> {
    let mut m = Make::new(rate, seed * 977 + s as u32 * 29 + 11, 0.7);
    let b = m.rng.range(0.85, 1.2);
    let modes: &[(f32, f32, f32)] = match s {
        Surface::Wood => &[(142.0, 0.8, 0.16), (296.0, 0.5, 0.13), (521.0, 0.35, 0.09), (980.0, 0.2, 0.05)],
        Surface::Metal => &[(690.0, 0.35, 0.55), (1480.0, 0.35, 0.60), (2630.0, 0.28, 0.42), (4020.0, 0.15, 0.25)],
        Surface::Stone => &[(180.0, 0.5, 0.06), (640.0, 0.35, 0.035), (1900.0, 0.25, 0.02)],
        _ => &[(88.0, 0.7, 0.10), (150.0, 0.3, 0.06)],
    };
    for &(hz, k, d) in modes {
        m.note(0.001, hz * b, k, d);
    }
    let hz = if s == Surface::Metal { 3500.0 } else { 1200.0 };
    m.noise(0.0, 0.03, 0.8, 1, move |t| (0.6 * (1.0 - t).powi(3), hz));
    if matches!(s, Surface::Stone | Surface::Earth) {
        m.grit(0.01, 0.2, 14, 0.25, 1500.0, 5000.0);
    }
    m.done(0.42)
}

fn bell(rate: f32) -> Vec<f32> {
    let mut m = Make::new(rate, 4242, 11.0);
    // Hum, prime, tierce, quint, nominal and the rest, as a founder tunes
    // them. Each is a close pair, which makes the slow beat of a real bell.
    for (r, g, d) in [(0.5, 0.40, 10.5), (1.0, 0.42, 7.0), (1.19, 0.40, 6.0), (1.5, 0.16, 4.2), (2.0, 0.46, 4.6), (2.52, 0.18, 2.6), (2.66, 0.15, 2.3), (3.01, 0.17, 1.9), (4.17, 0.13, 1.2), (5.43, 0.09, 0.8), (6.79, 0.06, 0.5)] {
        m.note(0.0, BELL_HZ * r, g * 0.6, d);
        m.note(0.0, BELL_HZ * r * 1.0021 + 0.17, g * 0.4, d * 0.92);
    }
    m.noise(0.0, 0.035, 1.0, 1, |t| (0.9 * (1.0 - t).powi(3), 2900.0));
    m.noise(0.0, 0.05, 0.7, 0, |t| (0.6 * (1.0 - t).powi(2), 500.0));
    m.done(0.62)
}

fn settle(rate: f32, seed: u32) -> Vec<f32> {
    let mut m = Make::new(rate, seed * 53 + 900, 4.6);
    // A groan made of many small slips.
    let base = m.rng.range(46.0, 68.0);
    m.noise(0.0, 4.2, 2.2, 1, move |t| {
        let e = (t * std::f32::consts::PI).sin().powi(2);
        (0.9 * e * (0.7 + 0.3 * (t * 37.0).sin()), base * (1.0 + 0.25 * (t * 5.0).sin()))
    });
    let slips = 10 + (m.rng.f() * 9.0) as usize;
    for _ in 0..slips {
        let t = 0.4 + m.rng.f() * 2.9;
        let g = 0.25 + 0.4 * m.rng.f();
        let hz = m.rng.range(70.0, 190.0);
        m.note(t, hz, g * 0.45, 0.10);
        m.noise(t, 0.05, 0.9, 0, move |t| (g * (1.0 - t).powi(2), 380.0));
    }
    m.grit(1.6, 2.4, 22, 0.16, 900.0, 3200.0);
    m.done(0.55)
}

fn ring(rate: f32) -> Vec<f32> {
    let mut m = Make::new(rate, 31, 7.0);
    let n = m.out.len();
    for (hz, g, sl) in [(587.3f32, 0.5f32, 0.31f32), (880.9, 0.34, 0.43), (1322.0, 0.20, 0.27), (1977.5, 0.10, 0.61)] {
        for i in 0..n {
            let t = i as f32 / rate;
            let e = (t / 7.0 * std::f32::consts::PI).sin().max(0.0).powi(2);
            m.out[i] += (TAU * hz * t).sin() * g * e * (0.7 + 0.3 * (TAU * sl * t).sin());
        }
    }
    m.done(0.30)
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A blackbird on a roof: a few round notes, in no hurry, that slide into one
/// another, and then something scratchy, as if it had lost interest.
fn blackbird(rate: f32, seed: u32) -> Vec<f32> {
    let mut m = Make::new(rate, 500 + seed, 3.0);
    let notes = 4 + (m.rng.f() * 3.0) as usize;
    let mut t = 0.02;
    let mut last = m.rng.range(1750.0, 2300.0);
    for k in 0..notes {
        // Never the same note twice, and never very far.
        let step = [0.794f32, 0.841, 0.891, 1.122, 1.189, 1.260][m.rng.f().mul_add(6.0, 0.0) as usize % 6];
        let hz = if (1500.0..2800.0).contains(&(last * step)) { last * step } else { last / step };
        let (from, secs) = (last, m.rng.range(0.13, 0.34));
        let g = m.rng.range(0.65, 1.0) * if k == 0 { 0.8 } else { 1.0 };
        let bend = m.rng.range(-0.05, 0.05);
        m.whistle(t, secs, move |x| {
            let up = (x * 11.0).min(1.0) * ((1.0 - x) * 4.0).min(1.0);
            (up * g, (from + (hz - from) * smooth(0.0, 0.25, x)) * (1.0 + bend * x) * (1.0 + 0.006 * (TAU * 27.0 * x * secs).sin()))
        });
        last = hz;
        t += secs + m.rng.range(0.02, 0.11);
    }
    t += 0.04;
    for _ in 0..4 + (m.rng.f() * 5.0) as usize {
        let (a, b) = (m.rng.range(3300.0, 5600.0), m.rng.range(3300.0, 6200.0));
        let (secs, g) = (m.rng.range(0.022, 0.060), m.rng.range(0.10, 0.26));
        m.whistle(t, secs, move |x| ((x * std::f32::consts::PI).sin().max(0.0) * g, a + (b - a) * x));
        t += secs + m.rng.range(0.012, 0.05);
    }
    m.done(0.24)
}

/// Half a sentence with the voice left in and the words left out: a buzz in a
/// throat, through a mouth that keeps changing its mind.
fn talk(rate: f32, who: Throat, seed: u32) -> Vec<f32> {
    let (hz, mouth, seeds) = match who {
        Throat::Man => (108.0, 1.0, 300),
        Throat::Woman => (196.0, 1.16, 320),
        Throat::Child => (285.0, 1.34, 340),
    };
    let mut m = Make::new(rate, seeds + seed, 3.4);
    // Where the mouth is for a, e, i, o and u.
    const VOWELS: [(f32, f32); 5] = [(730.0, 1090.0), (530.0, 1750.0), (310.0, 2150.0), (520.0, 880.0), (350.0, 760.0)];
    let words = 5 + (m.rng.f() * 7.0) as usize;
    let ask = m.rng.f() < 0.35;
    let mut f = [Svf::default(); 4];
    let (mut ph, mut slow, mut at) = (0.0f32, 0.0f32, 0.04f32);
    let mut from = VOWELS[(m.rng.f() * 5.0) as usize % 5];
    let mut tune = 1.1;
    for k in 0..words {
        let last = k + 1 == words;
        let secs = if last { m.rng.range(0.24, 0.36) } else { m.rng.range(0.10, 0.19) };
        let to = VOWELS[(m.rng.f() * 5.0) as usize % 5];
        let lean = m.rng.range(0.92, 1.20);
        let loud = m.rng.range(0.55, 1.0);
        // It runs downhill to the full stop, unless it is a question.
        let fall = 1.12 - 0.30 * k as f32 / words as f32;
        let hiss = m.rng.f() < 0.4;
        let (a, n) = ((at * rate) as usize, (secs * rate) as usize);
        for i in 0..n {
            let Some(o) = m.out.get_mut(a + i) else { break };
            let t = i as f32 / n as f32;
            let bend = if last { if ask { 0.9 + 0.5 * t } else { 1.0 - 0.18 * t } } else { 1.0 };
            // The voice slides from one syllable to the next. Only machines step.
            tune += (lean * fall * bend - tune) * (14.0 / rate);
            ph = (ph + hz * tune * (1.0 + 0.012 * (TAU * 5.3 * (at + t * secs)).sin()) / rate).fract();
            // A throat is no saw: take the edge off it.
            slow += ((1.0 - 2.0 * ph) - slow) * (TAU * 900.0 / rate).min(1.0);
            let e = (t * 7.0).min(1.0) * ((1.0 - t) * 4.0).min(1.0) * loud;
            let w = (t * 2.5).min(1.0);
            let (p, q) = ((from.0 + (to.0 - from.0) * w) * mouth, (from.1 + (to.1 - from.1) * w) * mouth);
            let air = m.rng.s();
            let x = slow + air * 0.05;
            let mut y = f[0].run(x, p, 5.0, rate).1 + f[1].run(x, q, 7.0, rate).1 * 0.55 + f[2].run(x, 2600.0 * mouth, 7.0, rate).1 * 0.18 + slow * 0.10;
            if hiss && t < 0.3 {
                y += f[3].run(air, 3900.0, 1.5, rate).1 * 0.35 * (t / 0.3 * std::f32::consts::PI).sin();
            }
            *o += y * e;
        }
        from = to;
        at += secs + if m.rng.f() < 0.16 { m.rng.range(0.10, 0.26) } else { m.rng.range(0.005, 0.045) };
        if at > 2.9 {
            break;
        }
    }
    m.out.truncate(((at + 0.06) * rate) as usize);
    m.done(0.24)
}

impl Bank {
    pub fn new(rate: f32) -> Bank {
        let mut b = Bank { clips: vec![], index: vec![] };
        for s in SURFACES {
            b.add(Cue::Step(s), (0..STEPS).map(|i| step(rate, s, i as u32 + 1, 0.0)));
            b.add(Cue::Land(s), (0..3).map(|i| step(rate, s, i as u32 + 40, 1.0)));
            b.add(Cue::Knock(s), (0..KNOCKS).map(|i| knock(rate, s, i as u32 + 1)));
        }
        b.add(Cue::Bell(0.0), [bell(rate)]);
        b.add(Cue::Settle, (0..4).map(|i| settle(rate, i + 1)));
        b.add(Cue::Ring, [ring(rate)]);
        b.add(Cue::Kindle, (0..3).map(|i| {
            let mut m = Make::new(rate, 60 + i, 0.8);
            m.noise(0.0, 0.7, 0.8, 1, |t| (0.9 * (t * 7.0).min(1.0) * (1.0 - t).powi(2), 380.0 + 900.0 * (t * 3.0).min(1.0)));
            m.noise(0.0, 0.5, 0.7, 0, |t| (0.7 * (t * 9.0).min(1.0) * (1.0 - t).powi(2), 230.0));
            m.grit(0.05, 0.4, 12, 0.35, 1400.0, 4600.0);
            m.done(0.34)
        }));
        b.add(Cue::Cast, (0..3).map(|i| {
            let mut m = Make::new(rate, 80 + i, 0.6);
            m.noise(0.0, 0.42, 1.3, 1, |t| (0.8 * (t * 12.0).min(1.0) * (1.0 - t).powi(2), 700.0 + 1700.0 * t));
            m.grit(0.02, 0.35, 16, 0.35, 2200.0, 6200.0);
            m.done(0.30)
        }));
        b.add(Cue::Page, (0..4).map(|i| {
            let mut m = Make::new(rate, 100 + i, 0.5);
            let (a, c) = (m.rng.range(16.0, 24.0), m.rng.range(2600.0, 3600.0));
            m.noise(0.0, 0.40, 0.7, 1, move |t| {
                let e = (t * std::f32::consts::PI).sin().powf(1.5) * (0.55 + 0.45 * (t * a + (t * 41.0).sin()).sin());
                (0.7 * e, c * (1.0 + 0.5 * t))
            });
            m.grit(0.05, 0.32, 14, 0.4, 2600.0, 7000.0);
            m.done(0.20)
        }));
        b.add(Cue::Take, (0..2).map(|i| {
            let mut m = Make::new(rate, 120 + i, 0.25);
            m.noise(0.0, 0.16, 0.8, 1, |t| (0.6 * (t * std::f32::consts::PI).sin(), 900.0 + 500.0 * t));
            m.note(0.01, 210.0, 0.25, 0.05);
            m.done(0.16)
        }));
        b.add(Cue::Put, (0..2).map(|i| {
            let mut m = Make::new(rate, 130 + i, 0.25);
            m.noise(0.0, 0.10, 0.8, 0, |t| (0.8 * (1.0 - t).powi(2), 600.0));
            m.note(0.0, 130.0, 0.5, 0.08);
            m.done(0.18)
        }));
        b.add(Cue::Cross, [{
            let mut m = Make::new(rate, 140, 1.4);
            m.noise(0.0, 1.3, 1.2, 1, |t| (0.8 * (t * std::f32::consts::PI).sin().powi(2), 160.0 + 260.0 * t));
            m.done(0.16)
        }]);
        b.add(Cue::Clank, (0..2).map(|i| {
            let mut m = Make::new(rate, 160 + i, 2.6);
            for (hz, k, d) in [(58.0, 0.9, 0.5), (96.0, 0.6, 0.4), (183.0, 0.4, 0.7), (412.0, 0.22, 1.1), (877.0, 0.16, 1.5), (1493.0, 0.09, 0.9)] {
                m.note(0.0, hz, k, d);
                m.note(0.13, hz * 1.02, k * 0.35, d);
            }
            m.noise(0.0, 0.05, 0.8, 1, |t| (1.0 * (1.0 - t).powi(2), 1300.0));
            m.noise(0.13, 0.04, 0.8, 1, |t| (0.4 * (1.0 - t).powi(2), 1700.0));
            m.grit(0.1, 0.8, 20, 0.12, 1200.0, 4200.0);
            m.done(0.50)
        }));
        b.add(Cue::Hinge, (0..2).map(|i| {
            let mut m = Make::new(rate, 170 + i, 1.9);
            m.note(0.0, 330.0, 0.35, 0.05);
            m.noise(0.0, 0.02, 1.0, 1, |t| (0.8 * (1.0 - t), 1800.0));
            // A long wooden complaint.
            let b = m.rng.range(210.0, 260.0);
            m.noise(0.12, 1.6, 14.0, 1, move |t| ((0.5 + 0.5 * (t * 90.0 + (t * 23.0).sin() * 3.0).sin()) * (t * std::f32::consts::PI).sin().powi(2) * 0.8, b * (1.0 + 0.5 * t + 0.08 * (t * 19.0).sin())));
            m.note(1.55, 74.0, 0.8, 0.20);
            m.done(0.34)
        }));
        b.add(Cue::Grip, [{
            let mut m = Make::new(rate, 180, 0.9);
            m.noise(0.0, 0.8, 3.0, 1, |t| (0.8 * (t * std::f32::consts::PI).sin().powi(2), 110.0 + 190.0 * t));
            m.note(0.02, 73.4, 0.5, 0.7);
            m.note(0.05, 146.8, 0.25, 0.8);
            m.done(0.26)
        }]);
        b.add(Cue::Shove, (0..2).map(|i| {
            let mut m = Make::new(rate, 184 + i, 0.8);
            m.noise(0.0, 0.5, 0.8, 0, |t| (1.0 * (t * 40.0).min(1.0) * (1.0 - t).powi(3), 700.0 - 560.0 * t));
            m.note(0.0, 49.0, 0.9, 0.35);
            m.done(0.42)
        }));
        b.add(Cue::Fizzle, [{
            let mut m = Make::new(rate, 188, 0.4);
            m.noise(0.0, 0.3, 1.5, 1, |t| (0.6 * (t * 20.0).min(1.0) * (1.0 - t).powi(2), 260.0 - 120.0 * t));
            m.done(0.14)
        }]);
        b.add(Cue::Sing, [{
            // One open vowel, from nobody in particular.
            let mut m = Make::new(rate, 190, 3.4);
            let n = m.out.len();
            let mut f = [Svf::default(); 3];
            let mut ph = 0.0f32;
            for i in 0..n {
                let t = i as f32 / rate;
                let e = (t * 9.0).min(1.0) * (-(t - 0.25).max(0.0) * 1.7).exp();
                ph = (ph + 220.0 * (1.0 + 0.006 * (TAU * 5.1 * t).sin() * (t * 2.0).min(1.0)) / rate).fract();
                let buzz = (1.0 - 2.0 * ph) * 0.5 + m.rng.s() * 0.04;
                let v = f[0].run(buzz, 620.0, 7.0, rate).1 + f[1].run(buzz, 1080.0, 9.0, rate).1 * 0.6 + f[2].run(buzz, 2650.0, 10.0, rate).1 * 0.25;
                m.out[i] += v * e;
            }
            for (hz, g) in [(440.0, 0.10), (660.0, 0.07), (880.0, 0.05)] {
                m.note(0.05, hz, g, 3.0);
            }
            m.done(0.34)
        }]);
        b.add(Cue::Chime(0.0), [{
            let mut m = Make::new(rate, 196, 5.0);
            for (r, g, d) in [(1.0, 0.6, 4.6), (2.76, 0.22, 2.6), (5.40, 0.10, 1.4), (8.93, 0.05, 0.8)] {
                m.note(0.0, CHIME_HZ * r, g, d);
                m.note(0.0, CHIME_HZ * r * 1.003, g * 0.5, d * 0.9);
            }
            m.done(0.30)
        }]);
        b.add(Cue::Murmur, (0..5).map(|i| {
            // The tune of a sentence without its words.
            let mut m = Make::new(rate, 200 + i, 2.4);
            let mut t = 0.05;
            while t < 1.9 {
                let d = m.rng.range(0.07, 0.19);
                let hz = m.rng.range(260.0, 720.0);
                let up = m.rng.range(1.1, 2.4);
                let g = m.rng.range(0.35, 0.9) * (1.0 - t * 0.25);
                m.noise(t, d, 6.0, 1, move |x| (g * (x * std::f32::consts::PI).sin(), hz * (1.0 + 0.2 * x)));
                m.noise(t, d, 8.0, 1, move |x| (g * 0.5 * (x * std::f32::consts::PI).sin(), hz * up * 1.9));
                t += d + if m.rng.f() < 0.2 { 0.16 } else { m.rng.range(0.0, 0.04) };
            }
            m.done(0.17)
        }));
        b.add(Cue::Sense, [{
            let mut m = Make::new(rate, 210, 2.0);
            for (k, hz) in [587.3, 698.5, 880.0].into_iter().enumerate() {
                m.note(k as f32 * 0.11, hz, 0.22, 1.6);
            }
            m.noise(0.0, 1.0, 2.0, 1, |t| (0.12 * (t * std::f32::consts::PI).sin(), 2400.0 + 1500.0 * t));
            m.done(0.15)
        }]);
        b.add(Cue::Wisp, [{
            let mut m = Make::new(rate, 214, 1.2);
            m.noise(0.0, 0.5, 1.2, 1, |t| (0.5 * (t * std::f32::consts::PI).sin(), 900.0 + 1300.0 * t));
            m.note(0.10, 784.0, 0.25, 0.9);
            m.note(0.16, 1174.7, 0.16, 0.9);
            m.done(0.16)
        }]);
        b.add(Cue::Snuff, [{
            let mut m = Make::new(rate, 216, 0.6);
            m.noise(0.0, 0.45, 0.8, 1, |t| (0.8 * (t * 30.0).min(1.0) * (1.0 - t).powi(2), 3200.0 - 1500.0 * t));
            m.done(0.12)
        }]);
        b.add(Cue::Learn, [{
            let mut m = Make::new(rate, 220, 9.0);
            // Fifths stacked up from the floor, each let in after the last.
            for (k, hz) in [73.4f32, 110.0, 146.8, 220.0, 329.6, 493.9, 739.9].into_iter().enumerate() {
                let at = 0.35 * k as f32;
                let a = (at * rate) as usize;
                for i in a..m.out.len() {
                    let t = (i - a) as f32 / rate;
                    let e = (t * 0.9).min(1.0) * (1.0 - (i as f32 / m.out.len() as f32)).powi(2);
                    m.out[i] += ((TAU * hz * t).sin() + 0.4 * (TAU * hz * 2.003 * t).sin()) * e * 0.30 / (1.0 + k as f32 * 0.35);
                }
            }
            m.done(0.40)
        }]);
        b.add(Cue::Plumb, (0..2).map(|i| {
            // A weight let go on the end of a line, and the line going tight.
            let mut m = Make::new(rate, 230 + i, 2.4);
            m.noise(0.0, 0.75, 1.1, 1, |t| (0.8 * (t * 5.0).min(1.0) * (1.0 - t).powi(2), 520.0 - 390.0 * t));
            let n = m.out.len();
            let mut ph = 0.0f32;
            for i in 0..n {
                let t = i as f32 / rate;
                ph = (ph + (98.0 * (-t * 2.6).exp() + 41.0) / rate).fract();
                m.out[i] += (TAU * ph).sin() * 0.75 * (t * 14.0).min(1.0) * (-t * 2.4).exp();
            }
            for (hz, g, d) in [(1244.5, 0.10, 1.3), (1864.7, 0.05, 0.9)] {
                m.note(0.46, hz, g, d);
            }
            m.done(0.36)
        }));
        b.add(Cue::Sheets, (0..2).map(|i| {
            let mut m = Make::new(rate, 240 + i, 1.5);
            for (at, l, g, hz) in [(0.0, 0.55, 0.5, 1500.0), (0.35, 0.7, 0.35, 900.0), (0.8, 0.5, 0.22, 1900.0)] {
                m.noise(at, l, 0.6, 1, move |t| (g * (t * std::f32::consts::PI).sin().powi(2), hz * (1.0 + 0.4 * t)));
            }
            m.note(0.10, 92.0, 0.20, 0.16);
            m.done(0.20)
        }));
        for who in [Throat::Man, Throat::Woman, Throat::Child] {
            b.add(Cue::Talk(who), (0..if who == Throat::Child { 3 } else { 5 }).map(|i| talk(rate, who, i)));
        }
        b.add(Cue::Timber, (0..3).map(|i| {
            // Oak on oak: it sticks, and slips, and sticks, quicker as she leans.
            let mut m = Make::new(rate, 360 + i, 2.9);
            let b = m.rng.range(0.85, 1.15);
            let long = m.rng.range(1.5, 2.3);
            let mut t = 0.05;
            while t < long {
                let x = t / long;
                let g = (x * std::f32::consts::PI).sin().powf(1.5) * m.rng.range(0.5, 1.0);
                for (hz, k, d) in [(196.0, 0.8, 0.05), (415.0, 0.55, 0.035), (930.0, 0.25, 0.02)] {
                    m.note(t, hz * b * (1.0 + 0.10 * x), k * g, d);
                }
                t += m.rng.range(0.8, 1.2) / (16.0 + 26.0 * (x * 2.6).sin().abs());
            }
            m.note(long + 0.12, 88.0, 0.9, 0.22);
            m.noise(long + 0.12, 0.05, 0.8, 0, |t| (0.5 * (1.0 - t).powi(2), 420.0));
            m.done(0.30)
        }));
        b.add(Cue::Crash, (0..2).map(|i| {
            let mut m = Make::new(rate, 410 + i, 3.4);
            // The trunk, twice, for it bounces; what is under it; and every bough.
            for (at, g) in [(0.01, 1.0f32), (0.27, 0.42)] {
                for (hz, k, d) in [(37.0, 1.0, 0.55), (58.0, 0.7, 0.35), (96.0, 0.5, 0.20), (171.0, 0.3, 0.10)] {
                    m.note(at, hz, k * g, d);
                }
                m.noise(at, 0.30, 0.6, 0, move |t| (1.1 * g * (1.0 - t).powi(3), 240.0));
                m.noise(at, 0.06, 0.8, 1, move |t| (0.5 * g * (1.0 - t).powi(2), 1300.0));
            }
            for _ in 0..26 {
                let at = 0.01 + m.rng.f().powi(2) * 1.1;
                let hz = m.rng.range(500.0, 2400.0);
                let g = 0.42 * m.rng.f() * (1.0 - at * 0.7);
                m.noise(at, 0.022, 1.6, 1, move |t| (g * (1.0 - t).powi(3), hz));
            }
            m.noise(0.05, 2.9, 0.5, 1, |t| (0.20 * (t * 16.0).min(1.0) * (1.0 - t).powi(3), 3600.0 - 1500.0 * t));
            m.grit(0.2, 2.2, 260, 0.10, 2400.0, 7000.0);
            m.done(0.62)
        }));
        b.add(Cue::Rustle, (0..3).map(|i| {
            let mut m = Make::new(rate, 430 + i, 2.3);
            let swell = m.rng.range(0.20, 0.34);
            m.noise(0.0, 2.1, 0.5, 1, move |t| (0.42 * (t / swell).min(1.0).powi(2) * (1.0 - t).powf(1.6), 3300.0 + 900.0 * (t * 7.0).sin()));
            m.noise(0.05, 1.5, 0.6, 1, |t| (0.20 * (t * 4.0).min(1.0) * (1.0 - t).powi(2), 1300.0));
            m.grit(0.1, 1.7, 220, 0.22, 2600.0, 7600.0);
            m.done(0.26)
        }));
        b.add(Cue::Rigging, (0..3).map(|i| {
            // A gust, a wet rope, a long hollow pole: never two slaps alike.
            let mut m = Make::new(rate, 370 + i, 3.0);
            let b = m.rng.range(0.9, 1.12);
            let slaps = 4 + (m.rng.f() * 5.0) as usize;
            let mut t = 0.03;
            for k in 0..slaps {
                let g = m.rng.range(0.35, 1.0) * (1.0 - 0.6 * k as f32 / slaps as f32);
                for (hz, k, d) in [(372.0, 0.7, 0.10), (811.0, 0.42, 0.07), (1540.0, 0.18, 0.05), (2710.0, 0.06, 0.12)] {
                    m.note(t, hz * b, k * g, d);
                }
                m.noise(t, 0.02, 0.9, 1, move |t| (0.4 * g * (1.0 - t).powi(2), 1700.0));
                t += m.rng.range(0.13, 0.46);
                if t > 2.6 {
                    break;
                }
            }
            m.done(0.26)
        }));
        b.add(Cue::Blackbird { new: false }, [blackbird(rate, 4)]);
        b.add(Cue::Blackbird { new: true }, (0..6).map(|i| blackbird(rate, 40 + i)));
        b.add(Cue::Pigeon, [{
            // Five to a bar, twice through, and one over.
            let mut m = Make::new(rate, 520, 6.4);
            for bar in 0..3 {
                for (t, secs, hz, g) in [(0.0f32, 0.26f32, 452.0f32, 0.55f32), (0.34, 0.62, 486.0, 1.0), (1.04, 0.50, 470.0, 0.85), (1.76, 0.24, 494.0, 0.70), (2.06, 0.32, 456.0, 0.55)] {
                    if bar == 2 && t > 0.0 {
                        continue;
                    }
                    let up = move |x: f32| (x * std::f32::consts::PI).sin().max(0.0).powf(0.6) * g;
                    let t = 0.03 + t + 2.74 * bar as f32;
                    m.whistle(t, secs, move |x| (up(x) * 0.8, hz * (1.0 + 0.03 * (x * 3.1).sin())));
                    // More breath than voice.
                    m.noise(t, secs, 7.0, 1, move |x| (up(x) * 0.34, hz * 1.02));
                }
            }
            m.done(0.20)
        }]);
        b.add(Cue::Owl, (0..2).map(|i| {
            let mut m = Make::new(rate, 530 + i, 5.2);
            let b = m.rng.range(0.97, 1.03) * 760.0;
            let up = |x: f32| (x * 9.0).min(1.0) * ((1.0 - x) * 5.0).min(1.0);
            m.whistle(0.02, 0.85, move |x| (up(x) * 0.8, b * (0.97 + 0.05 * (x * std::f32::consts::PI).sin())));
            // It thinks about that.
            m.whistle(2.75, 0.11, move |x| (up(x) * 0.45, b * 0.96));
            m.whistle(3.15, 1.75, move |x| {
                // Shaking to begin with, and then not.
                let shake = 0.5 + 0.5 * (TAU * 13.0 * 1.75 * x).sin();
                (up(x) * (shake * (1.0 - smooth(0.35, 0.60, x)) + smooth(0.35, 0.60, x)) * (0.55 + 0.45 * x), b * (0.985 + 0.045 * smooth(0.3, 0.6, x) - 0.06 * smooth(0.75, 1.0, x)))
            });
            m.noise(0.02, 0.85, 3.0, 1, move |x| (up(x) * 0.05, b * 2.0));
            m.done(0.22)
        }));
        b.add(Cue::Cricket, (0..4).map(|i| {
            let mut m = Make::new(rate, 540 + i, 0.24);
            let hz = m.rng.range(4150.0, 4700.0);
            for k in 0..3 + i as usize % 2 {
                let g = [0.6f32, 0.9, 1.0, 0.8][k];
                m.whistle(0.004 + 0.036 * k as f32, 0.021, move |x| ((x * std::f32::consts::PI).sin().max(0.0) * g, hz * (1.0 - 0.02 * x)));
            }
            m.done(0.10)
        }));
        b.add(Cue::Tick, [{
            let mut m = Make::new(rate, 150, 0.08);
            m.note(0.0, 640.0, 0.5, 0.03);
            m.noise(0.0, 0.008, 1.0, 1, |t| (0.5 * (1.0 - t), 2600.0));
            m.done(0.10)
        }]);
        b
    }
    fn add(&mut self, c: Cue, clips: impl IntoIterator<Item = Vec<f32>>) {
        let a = self.clips.len();
        self.clips.extend(clips);
        self.index.push((c, a, self.clips.len() - a));
    }
    /// First recording and how many there are.
    pub fn find(&self, c: Cue) -> (usize, usize) {
        let key = match c {
            Cue::Bell(_) => Cue::Bell(0.0),
            Cue::Chime(_) => Cue::Chime(0.0),
            c => c,
        };
        let e = self.index.iter().find(|e| e.0 == key).expect("every cue has a recording");
        (e.1, e.2)
    }
    pub fn cues(&self) -> Vec<Cue> {
        self.index.iter().map(|e| e.0).collect()
    }
}
