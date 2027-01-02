//! Every sound in the game, made from arithmetic.
//!
//! The mixer needs no sound card: it fills a buffer of stereo samples when
//! asked, so the same code runs on a speaker's thread and in a test.

mod band;
mod synth;

use std::sync::Arc;
pub use synth::Bank;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Stone,
    Earth,
    Grass,
    Wood,
    Metal,
    Cloth,
    Leaves,
}
pub const SURFACES: [Surface; 7] = [Surface::Stone, Surface::Earth, Surface::Grass, Surface::Wood, Surface::Metal, Surface::Cloth, Surface::Leaves];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Step(Surface),
    Land(Surface),
    Knock(Surface),
    /// Strike pitch in hertz.
    Bell(f32),
    Kindle,
    Cast,
    Page,
    Take,
    Put,
    Cross,
    /// Stone moving, somewhere.
    Settle,
    /// The faint ring of old magic.
    Ring,
    /// Something heavy drops into its catch.
    Clank,
    /// A latch lifts and a hinge gives.
    Hinge,
    /// Force takes hold; force lets go hard; force finds nothing.
    Grip,
    Shove,
    Fizzle,
    /// A sung note, and a tuned thing answering at this many hertz.
    Sing,
    Chime(f32),
    /// Speech, too old to be more than its tune.
    Murmur,
    Sense,
    Wisp,
    Snuff,
    /// Understanding.
    Learn,
    Tick,
    /// Down goes somewhere else.
    Plumb,
    /// Bedclothes.
    Sheets,
    /// People saying things to one another, too far off for words: a man, a
    /// woman or a child.
    Talk(Throat),
    /// A ship's timbers taking the strain.
    Timber,
    /// A great tree coming down, and the ground finding out.
    Crash,
    /// A great many dry leaves, all at once.
    Rustle,
    /// A line slapping at a mast.
    Rigging,
    /// A blackbird: the one phrase, or one of several.
    Blackbird { new: bool },
    Pigeon,
    Owl,
    Cricket,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Throat {
    Man,
    Woman,
    Child,
}

/// Where a sound comes from, worked out by whoever knows where the ears are.
#[derive(Clone, Copy, Debug)]
pub struct At {
    pub gain: f32,
    /// -1 left, 1 right.
    pub pan: f32,
    /// 0 near and clear, 1 far away or behind a wall.
    pub dull: f32,
}
impl At {
    pub const HERE: At = At { gain: 1.0, pan: 0.0, dull: 0.0 };
}

/// What the air is doing.
#[derive(Clone, Copy, Debug)]
pub struct Scene {
    /// Wind heard, 0..1.
    pub wind: f32,
    /// Water at one's feet, 0..1.
    pub water: f32,
    /// 0 open field, 1 cathedral.
    pub echo: f32,
    pub fire: f32,
    pub fire_pan: f32,
    /// Stone dragging, chains running, and the great engine: 0..1 each.
    pub grind: f32,
    pub chain: f32,
    pub engine: f32,
    /// Music in another room: how loud, from which side, through how much wall.
    pub waltz: f32,
    pub waltz_pan: f32,
    pub waltz_dull: f32,
    /// A great many bees.
    pub bees: f32,
    pub bees_pan: f32,
    /// Nothing is heard at all: 0 to 1.
    pub hush: f32,
    /// Master volume, 0..1.
    pub volume: f32,
    pub paused: bool,
}
impl Default for Scene {
    fn default() -> Self {
        Scene { wind: 0.0, water: 0.0, echo: 0.1, fire: 0.0, fire_pan: 0.0, grind: 0.0, chain: 0.0, engine: 0.0, waltz: 0.0, waltz_pan: 0.0, waltz_dull: 0.5, bees: 0.0, bees_pan: 0.0, hush: 0.0, volume: 0.8, paused: false }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Msg {
    Play(Cue, At),
    /// A menu's own sound. It is no part of the world, so neither a pause nor
    /// a silence takes anything off it.
    Menu(Cue, At),
    Scene(Scene),
}

struct Voice {
    clip: usize,
    pos: f64,
    rate: f64,
    left: f32,
    right: f32,
    /// One-pole low-pass amount and state.
    k: f32,
    z: f32,
    send: f32,
    menu: bool,
}

/// Beyond this much hush a sound is not even begun.
const DEAF: f32 = 0.97;
/// How loud everything is at full volume.
const LOUD: f32 = 1.15;

pub struct Mixer {
    rate: f32,
    bank: Arc<Bank>,
    voices: Vec<Voice>,
    scene: Scene,
    now: Scene,
    rng: Rng,
    wind: [Wind; 2],
    water: [Water; 2],
    fire: Fire,
    works: Works,
    bees: Bees,
    band: band::Band,
    wall: [f32; 2],
    hall: Hall,
    duck: f32,
    /// A silence has just been lifted, and goes at once.
    lifted: bool,
    settle_in: f32,
    ring_in: f32,
    last: usize,
}

/// A small fast random source, private to the sound.
#[derive(Clone)]
pub struct Rng(u32);
impl Rng {
    pub fn new(s: u32) -> Rng {
        Rng(s.wrapping_mul(2654435761).max(1))
    }
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
    /// 0..1
    pub fn f(&mut self) -> f32 {
        (self.next() >> 8) as f32 / (1 << 24) as f32
    }
    /// -1..1
    pub fn s(&mut self) -> f32 {
        self.f() * 2.0 - 1.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

/// A two-pole filter that can be swept without clicking.
#[derive(Clone, Copy, Default)]
pub struct Svf {
    a: f32,
    b: f32,
}
impl Svf {
    /// Returns (low, band, high).
    pub fn run(&mut self, x: f32, hz: f32, q: f32, rate: f32) -> (f32, f32, f32) {
        let g = (std::f32::consts::PI * (hz / rate).min(0.45)).tan();
        let k = 1.0 / q;
        let a1 = 1.0 / (1.0 + g * (g + k));
        let v3 = x - self.b;
        let v1 = a1 * self.a + g * a1 * v3;
        let v2 = self.b + g * a1 * self.a + g * g * a1 * v3;
        self.a = 2.0 * v1 - self.a;
        self.b = 2.0 * v2 - self.b;
        (v2, v1 * k, x - k * v1 - v2)
    }
}

/// Wind over rough ground: two bands of noise that wander.
struct Wind {
    low: Svf,
    high: Svf,
    gust: f32,
    gust_to: f32,
    left: f32,
    hz: f32,
    rng: Rng,
}
impl Wind {
    fn new(seed: u32) -> Wind {
        Wind { low: Svf::default(), high: Svf::default(), gust: 0.4, gust_to: 0.6, left: 1.0, hz: 320.0, rng: Rng::new(seed) }
    }
    fn next(&mut self, amount: f32, rate: f32) -> f32 {
        self.left -= 1.0 / rate;
        if self.left <= 0.0 {
            self.left = self.rng.range(1.2, 4.5);
            self.gust_to = self.rng.f().powf(1.6);
        }
        self.gust += (self.gust_to - self.gust) * (0.7 / rate);
        let g = 0.25 + 0.75 * self.gust;
        self.hz += (190.0 + 420.0 * self.gust * amount.max(0.3) - self.hz) * (1.1 / rate);
        let n = self.rng.s();
        let body = self.low.run(n, self.hz, 0.9, rate).1;
        let whistle = self.high.run(n, self.hz * 3.3 + 160.0, 5.0, rate).1;
        (body * 0.58 * g + whistle * 0.055 * g * g) * amount
    }
}

/// Open water against a wall and a few posts: a swell that comes up every few
/// seconds and runs off again, and small slaps underneath it.
struct Water {
    body: Svf,
    foam: Svf,
    cluck: Svf,
    /// How far through this swell, how long it takes and how high it comes.
    at: f32,
    secs: f32,
    high: f32,
    slap: f32,
    hz: f32,
    due: f32,
    rng: Rng,
}
impl Water {
    fn new(seed: u32) -> Water {
        Water { body: Svf::default(), foam: Svf::default(), cluck: Svf::default(), at: 0.0, secs: 5.0, high: 0.8, slap: 0.0, hz: 500.0, due: 1.0, rng: Rng::new(seed) }
    }
    fn next(&mut self, amount: f32, rate: f32) -> f32 {
        self.at += 1.0 / (self.secs * rate);
        if self.at >= 1.0 {
            (self.at, self.secs, self.high) = (0.0, self.rng.range(4.0, 7.0), self.rng.range(0.55, 1.0));
        }
        // Up quicker than it goes down.
        let up = (std::f32::consts::PI * self.at.powf(0.7)).sin().max(0.0).powi(2) * self.high;
        self.due -= 1.0 / rate;
        if self.due <= 0.0 {
            self.due = self.rng.range(0.35, 1.9);
            self.slap = self.rng.range(0.25, 1.0) * (0.45 + 0.55 * up);
            self.hz = self.rng.range(330.0, 820.0);
        }
        self.slap *= 1.0 - 17.0 / rate;
        let n = self.rng.s();
        let body = self.body.run(n, 170.0 + 380.0 * up, 0.7, rate).0;
        let foam = self.foam.run(n, 1500.0 + 900.0 * up, 0.8, rate).1;
        // The pitch of a slap goes up as the hollow fills.
        let cluck = self.cluck.run(n * self.slap, self.hz * (1.6 - 0.6 * self.slap), 5.0, rate).1;
        (body * (0.16 + 0.62 * up) + foam * 0.075 * up * up + cluck * 0.55) * amount
    }
}

/// A fire: a low mutter, and wood giving way.
struct Fire {
    hum: Svf,
    pops: [(f32, f32, Svf); 3],
    flicker: f32,
    rng: Rng,
}
impl Fire {
    fn next(&mut self, rate: f32) -> f32 {
        self.flicker += (self.rng.s() - self.flicker * 0.02) * (14.0 / rate);
        let n = self.rng.s();
        let hum = self.hum.run(n, 210.0, 0.8, rate).0 * (0.55 + 0.45 * (self.flicker * 3.0).tanh());
        let mut out = hum * 0.55;
        for p in &mut self.pops {
            if p.0 < 0.0005 && self.rng.f() < 3.4 / rate {
                *p = (self.rng.f().powi(3) * 0.9 + 0.06, self.rng.range(900.0, 4200.0), Svf::default());
            }
            let e = p.0;
            p.0 *= 1.0 - 210.0 / rate;
            out += p.2.run(n * e, p.1, 3.0, rate).1 * 1.8;
        }
        out
    }
}

/// Machinery: stone on stone, chain over a wheel, and an engine turning over.
struct Works {
    stone: [Svf; 2],
    slip: f32,
    links: Svf,
    link: f32,
    due: f32,
    ph: [f32; 5],
    breath: Svf,
    rng: Rng,
}
impl Works {
    fn next(&mut self, grind: f32, chain: f32, engine: f32, rate: f32) -> f32 {
        let n = self.rng.s();
        let mut out = 0.0;
        if grind > 1e-4 {
            // Stone never slides evenly: it catches and lets go.
            self.slip += (self.rng.f() - self.slip) * (60.0 / rate);
            let g = 0.35 + 1.1 * self.slip;
            out += (self.stone[0].run(n, 92.0, 1.6, rate).1 * 1.5 + self.stone[1].run(n, 640.0, 0.8, rate).1 * 0.22 * self.slip) * g * grind;
        }
        if chain > 1e-4 {
            self.due -= 1.0 / rate;
            if self.due < 0.0 {
                self.due = self.rng.range(0.07, 0.13);
                self.link = self.rng.range(0.5, 1.0);
            }
            self.link *= 1.0 - 38.0 / rate;
            out += self.links.run(n * self.link, 1900.0, 6.0, rate).1 * 1.3 * chain;
        }
        if engine > 1e-4 {
            let pitch = 0.55 + 0.45 * engine;
            for (i, (hz, g)) in [(41.2f32, 0.55f32), (61.7, 0.34), (82.6, 0.26), (123.8, 0.13), (246.9, 0.05)].into_iter().enumerate() {
                self.ph[i] = (self.ph[i] + hz * pitch / rate).fract();
                out += (std::f32::consts::TAU * self.ph[i]).sin() * g * 0.34 * engine;
            }
            out += self.breath.run(n, 260.0 + 340.0 * engine, 0.7, rate).0 * 0.30 * engine * engine;
        }
        out
    }
}

/// A cloud of bees: seven that are nearest, each on a note of its own that it
/// cannot quite keep to, coming by and going off again.
struct Bees {
    one: [(f32, f32, f32); 7],
    comb: Svf,
    rng: Rng,
}
impl Bees {
    fn new(seed: u32) -> Bees {
        let mut rng = Rng::new(seed);
        Bees { one: std::array::from_fn(|i| (rng.f(), 0.0, i as f32 * 1.7)), comb: Svf::default(), rng }
    }
    fn next(&mut self, rate: f32) -> f32 {
        let mut x = 0.0;
        for (i, (ph, drift, by)) in self.one.iter_mut().enumerate() {
            *drift += (self.rng.s() * 1.6 - *drift) * (9.0 / rate);
            *by += (0.23 + 0.11 * i as f32) / rate;
            let hz = [198.0f32, 214.0, 226.0, 233.0, 247.0, 262.0, 305.0][i] * (1.0 + 0.9 * *drift);
            *ph = (*ph + hz / rate).fract();
            // Wings make something between a reed and a saw.
            let saw = 2.0 * *ph - 1.0;
            let near = 0.35 + 0.65 * (*by * std::f32::consts::TAU).sin().max(0.0).powi(2);
            x += (saw - saw * saw * saw) * near;
        }
        let (low, band, _) = self.comb.run(x, 620.0, 0.8, rate);
        (low * 0.55 + band * 0.45) * 0.22
    }
}

/// Echo: eight delay lines feeding one another.
struct Hall {
    line: Vec<Vec<f32>>,
    at: [usize; 8],
    damp: [f32; 8],
}
impl Hall {
    fn new(rate: f32) -> Hall {
        let ms = [31.7f32, 37.9, 43.3, 53.1, 61.7, 71.9, 83.3, 97.1];
        Hall { line: ms.iter().map(|m| vec![0.0; (m * 0.001 * rate) as usize + 1]).collect(), at: [0; 8], damp: [0.0; 8] }
    }
    fn next(&mut self, x: f32, echo: f32, rate: f32) -> (f32, f32) {
        // Seconds for the echo to die away.
        let secs = 0.25 + 4.2 * echo * echo;
        let mut v = [0.0f32; 8];
        let mut sum = 0.0;
        for i in 0..8 {
            v[i] = self.line[i][self.at[i]];
            sum += v[i];
        }
        let bright = 0.62 - 0.27 * echo;
        for i in 0..8 {
            let n = self.line[i].len();
            let fb = 10f32.powf(-3.0 * n as f32 / rate / secs);
            // Householder mixing keeps every line equally loud.
            let y = (v[i] - sum * 0.25) * fb;
            self.damp[i] += (y - self.damp[i]) * bright;
            self.line[i][self.at[i]] = x * 0.35 + self.damp[i] + 1e-20;
            self.at[i] = (self.at[i] + 1) % n;
        }
        ((v[0] - v[2] + v[4] - v[6]) * 0.5, (v[1] - v[3] + v[5] - v[7]) * 0.5)
    }
}

impl Mixer {
    pub fn new(rate: u32) -> Mixer {
        Mixer::with(rate, Arc::new(Bank::new(rate as f32)))
    }

    /// Making the recordings is nearly all of the work, so one set of them,
    /// made for this rate, does for every device that wants it.
    pub fn with(rate: u32, bank: Arc<Bank>) -> Mixer {
        let r = rate as f32;
        Mixer {
            rate: r,
            bank,
            voices: Vec::with_capacity(64),
            scene: Scene::default(),
            now: Scene { volume: 0.0, ..Scene::default() },
            rng: Rng::new(77),
            wind: [Wind::new(5), Wind::new(91)],
            water: [Water::new(17), Water::new(230)],
            fire: Fire { hum: Svf::default(), pops: [(0.0, 1000.0, Svf::default()); 3], flicker: 0.0, rng: Rng::new(7) },
            bees: Bees::new(411),
            works: Works { stone: Default::default(), slip: 0.0, links: Svf::default(), link: 0.0, due: 0.0, ph: [0.0; 5], breath: Svf::default(), rng: Rng::new(303) },
            band: band::Band::new(),
            wall: [0.0; 2],
            hall: Hall::new(r),
            duck: 1.0,
            lifted: false,
            settle_in: 22.0,
            ring_in: 55.0,
            last: usize::MAX,
        }
    }

    pub fn send(&mut self, m: Msg) {
        match m {
            Msg::Scene(s) => {
                self.lifted |= self.scene.hush > DEAF && s.hush == 0.0;
                self.scene = s;
            }
            Msg::Play(c, at) => self.play(c, at),
            Msg::Menu(c, at) => self.start(c, at, true),
        }
    }

    fn play(&mut self, c: Cue, at: At) {
        if self.scene.hush <= DEAF {
            self.start(c, at, false);
        }
    }

    fn start(&mut self, c: Cue, at: At, menu: bool) {
        if at.gain < 0.002 || self.voices.len() >= 48 {
            return;
        }
        let r = self.bank.find(c);
        // Never the same recording twice running.
        let mut clip = r.0 + (self.rng.f() * r.1 as f32) as usize % r.1;
        if clip == self.last && r.1 > 1 {
            clip = r.0 + (clip - r.0 + 1) % r.1;
        }
        self.last = clip;
        let (pitch, level) = match c {
            Cue::Bell(hz) => (hz / synth::BELL_HZ, 1.0),
            Cue::Step(_) | Cue::Land(_) | Cue::Knock(_) => (self.rng.range(0.93, 1.08), self.rng.range(0.85, 1.0)),
            Cue::Chime(hz) => (hz / synth::CHIME_HZ, 1.0),
            Cue::Tick | Cue::Sing | Cue::Learn | Cue::Blackbird { new: false } => (1.0, 1.0),
            _ => (self.rng.range(0.96, 1.05), 1.0),
        };
        let g = at.gain * level;
        let a = (at.pan.clamp(-1.0, 1.0) * 0.8 + 1.0) * std::f32::consts::FRAC_PI_4;
        let hz = 16000.0 * (0.03f32).powf(at.dull.clamp(0.0, 1.0));
        self.voices.push(Voice {
            clip,
            pos: 0.0,
            rate: pitch as f64,
            left: g * a.cos() * 1.2,
            right: g * a.sin() * 1.2,
            k: 1.0 - (-std::f32::consts::TAU * hz / self.rate).exp(),
            z: 0.0,
            send: match c {
                Cue::Tick | Cue::Cricket => 0.0,
                Cue::Bell(_) | Cue::Ring | Cue::Settle | Cue::Sing | Cue::Chime(_) | Cue::Learn | Cue::Murmur | Cue::Clank | Cue::Talk(_) | Cue::Timber | Cue::Crash | Cue::Rigging => 1.0,
                _ => 0.55 + 0.45 * at.dull,
            },
            menu,
        });
    }

    /// Fill a buffer with left, right, left, right...
    pub fn render(&mut self, out: &mut [f32]) {
        let dt = 1.0 / self.rate;
        for v in self.voices.iter_mut().filter(|v| v.menu && v.pos == 0.0) {
            // At the volume just asked for, so that it can be judged by ear.
            let g = self.scene.volume * self.scene.volume * LOUD;
            (v.left, v.right) = (v.left * g, v.right * g);
        }
        for f in out.chunks_exact_mut(2) {
            let (n, s) = (&mut self.now, &self.scene);
            let k = dt * 2.2;
            n.wind += (s.wind - n.wind) * k;
            n.water += (s.water - n.water) * k;
            n.echo += (s.echo - n.echo) * k;
            n.fire += (s.fire - n.fire) * k * 2.0;
            n.fire_pan += (s.fire_pan - n.fire_pan) * k * 3.0;
            n.grind += (s.grind - n.grind) * k * 3.0;
            n.chain += (s.chain - n.chain) * k * 4.0;
            n.engine += (s.engine - n.engine) * k * 0.7;
            n.bees += (s.bees - n.bees) * k * 1.5;
            n.bees_pan += (s.bees_pan - n.bees_pan) * k * 3.0;
            n.waltz += (s.waltz - n.waltz) * k * 2.0;
            n.waltz_pan += (s.waltz_pan - n.waltz_pan) * k * 3.0;
            n.waltz_dull += (s.waltz_dull - n.waltz_dull) * k * 3.0;
            n.volume += (s.volume - n.volume) * dt * 12.0;
            // It closes over you, and is gone all at once.
            // What ends a silence outright must not lose its own beginning to it.
            self.lifted &= n.hush > 0.001 && s.hush == 0.0;
            n.hush += (s.hush - n.hush) * dt * if self.lifted { 300.0 } else if s.hush < n.hush { 40.0 } else { 5.0 };
            if n.hush > 0.999 && s.hush >= 1.0 {
                n.hush = 1.0;
            }
            self.duck += (if s.paused { 0.12 } else { 1.0 } - self.duck) * dt * 7.0;
            let now = *n;

            let mut l = self.wind[0].next(now.wind, self.rate);
            let mut r = self.wind[1].next(now.wind, self.rate);
            // Most of the wind is the same in both ears.
            let m = (l + r) * 0.5;
            (l, r) = (m + (l - m) * 0.7, m + (r - m) * 0.7);
            let mut echo = 0.0;
            if now.water > 1e-4 {
                let (a, b) = (self.water[0].next(now.water, self.rate), self.water[1].next(now.water, self.rate));
                l += a * 0.75 + b * 0.25;
                r += b * 0.75 + a * 0.25;
            }
            if now.fire > 1e-4 {
                let x = self.fire.next(self.rate) * now.fire;
                l += x * (1.0 - now.fire_pan * 0.6) * 0.8;
                r += x * (1.0 + now.fire_pan * 0.6) * 0.8;
                echo += x * 0.3;
            }
            if now.grind + now.chain + now.engine > 1e-4 {
                let x = self.works.next(now.grind, now.chain, now.engine, self.rate) * 0.62;
                l += x;
                r += x;
                echo += x * 0.45;
            }
            if now.bees > 1e-4 {
                let x = self.bees.next(self.rate) * now.bees;
                l += x * (1.0 - now.bees_pan * 0.6);
                r += x * (1.0 + now.bees_pan * 0.6);
            }
            let x = self.band.next(if now.waltz > 1e-4 { now.waltz } else { 0.0 }, self.rate);
            if x != 0.0 {
                // Walls keep the top of it for themselves.
                let hz = 9000.0 * 0.045f32.powf(now.waltz_dull.clamp(0.0, 1.0));
                let c = (std::f32::consts::TAU * hz * dt).min(0.9);
                self.wall[0] += (x - self.wall[0]) * c;
                self.wall[1] += (self.wall[0] - self.wall[1]) * c;
                let y = self.wall[1];
                l += y * (1.0 - now.waltz_pan * 0.7);
                r += y * (1.0 + now.waltz_pan * 0.7);
                echo += y * 0.6;
            }
            let mut menu = [0.0f32; 2];
            for v in &mut self.voices {
                let c = &self.bank.clips[v.clip];
                let i = v.pos as usize;
                let t = (v.pos - i as f64) as f32;
                let a = c.get(i).copied().unwrap_or(0.0);
                let b = c.get(i + 1).copied().unwrap_or(0.0);
                v.z += (a + (b - a) * t - v.z) * v.k;
                v.pos += v.rate;
                if v.menu {
                    menu[0] += v.z * v.left;
                    menu[1] += v.z * v.right;
                    continue;
                }
                l += v.z * v.left;
                r += v.z * v.right;
                echo += v.z * (v.left + v.right) * 0.5 * v.send;
            }
            let (a, b) = self.hall.next(echo, now.echo, self.rate);
            let wet = 0.10 + 0.75 * now.echo;
            l += a * wet;
            r += b * wet;
            let g = now.volume * now.volume * self.duck * LOUD * (1.0 - now.hush).powi(2);
            f[0] = soft(l * g + menu[0]);
            f[1] = soft(r * g + menu[1]);
        }
        let bank = &self.bank;
        self.voices.retain(|v| (v.pos as usize) < bank.clips[v.clip].len());

        if !self.scene.paused {
            let secs = out.len() as f32 * 0.5 * dt;
            self.settle_in -= secs;
            self.ring_in -= secs;
            if self.settle_in < 0.0 {
                self.settle_in = self.rng.range(28.0, 80.0);
                let at = At { gain: self.rng.range(0.10, 0.28) + 0.25 * self.scene.echo, pan: self.rng.s() * 0.8, dull: 0.35 };
                // It needs a building to do it in.
                if self.scene.echo > 0.05 {
                    self.play(Cue::Settle, at);
                }
            }
            if self.ring_in < 0.0 {
                self.ring_in = self.rng.range(70.0, 170.0);
                let at = At { gain: 0.10, pan: self.rng.s() * 0.6, dull: 0.1 };
                self.play(Cue::Ring, at);
            }
        }
    }

    pub fn voices(&self) -> usize {
        self.voices.len()
    }
}

/// Straight up to about two thirds, then a soft ceiling just below 1.
fn soft(x: f32) -> f32 {
    let a = x.abs();
    if a < 0.65 {
        x
    } else {
        x.signum() * (0.65 + 0.33 * ((a - 0.65) / 0.33).tanh())
    }
}
