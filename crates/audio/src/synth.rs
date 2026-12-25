//! The recordings, except that nothing was recorded.

use crate::{Cue, Rng, Surface, Svf, SURFACES};
use std::f32::consts::TAU;

pub const BELL_HZ: f32 = 196.0;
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
        Surface::Grass => 0.24,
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
        let key = if matches!(c, Cue::Bell(_)) { Cue::Bell(0.0) } else { c };
        let e = self.index.iter().find(|e| e.0 == key).expect("every cue has a recording");
        (e.1, e.2)
    }
    pub fn cues(&self) -> Vec<Cue> {
        self.index.iter().map(|e| e.0).collect()
    }
}
