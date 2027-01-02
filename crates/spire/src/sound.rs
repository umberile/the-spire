//! From what happened in the world to what is heard, and out to the speakers.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use glam::Vec3;
use spire_audio::{At, Bank, Cue, Mixer, Msg, Scene, Surface, Throat};
use spire_sim::geo::Mat;
use spire_sim::harbour::{Drone, Life};
use spire_sim::level::{Fuel, Motion, Noise};
use spire_sim::sim::{Event, Sim};
use spire_sim::watch::VOICE;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::sync::Arc;
use std::time::Instant;

pub fn surface(m: Mat) -> Surface {
    match m {
        Mat::Earth | Mat::Ground | Mat::Ash => Surface::Earth,
        Mat::Litter => Surface::Leaves,
        Mat::Grass | Mat::Lawn => Surface::Grass,
        Mat::Wood | Mat::Bark | Mat::Beech | Mat::Panel => Surface::Wood,
        Mat::Bronze | Mat::Gilt | Mat::Iron => Surface::Metal,
        Mat::Cloth | Mat::Paper | Mat::Rug | Mat::Brocade | Mat::Leather => Surface::Cloth,
        _ => Surface::Stone,
    }
}

/// How a place in the world sounds from where the traveller stands.
pub fn hear(sim: &Sim, area: usize, pos: Vec3, near: f32) -> At {
    let p = &sim.player;
    let eye = p.eye();
    let mut best: Option<(f32, Vec3, f32)> = (area == p.area).then(|| ((pos - eye).length(), pos, 0.0));
    // Sound comes through doorways too, a little muffled.
    for d in &sim.world.areas[p.area].portals {
        if d.to_area == area {
            let there = d.xf.inv().point(pos);
            let l = (there - eye).length();
            if best.is_none_or(|b| l < b.0) {
                best = Some((l, there, 0.3));
            }
        }
    }
    let Some((l, at, wall)) = best else { return At { gain: 0.0, pan: 0.0, dull: 1.0 } };
    let right = p.look_rot() * Vec3::X;
    At {
        gain: 1.0 / (1.0 + (l / near).powf(1.5)) * (1.0 - wall),
        pan: (at - eye).normalize_or(Vec3::ZERO).dot(right),
        dull: (wall + (l / 160.0).powf(0.8)).min(1.0),
    }
}

pub fn cue(sim: &Sim, e: &Event) -> Option<(Cue, At)> {
    let here = |g: f32| At { gain: g, ..At::HERE };
    Some(match e {
        Event::Step { mat, loud } => (Cue::Step(surface(*mat)), here(0.30 + 0.45 * loud)),
        Event::Second { area, pos, mat, loud } => {
            // As one's own, but softer, and from where one was.
            let mut a = hear(sim, *area, *pos, 4.0);
            a.gain *= 0.62 * (0.30 + 0.45 * loud);
            a.dull = (a.dull + 0.2).min(1.0);
            (Cue::Step(surface(*mat)), a)
        }
        Event::Jump => (Cue::Take, here(0.5)),
        Event::Land { mat, speed } => (Cue::Land(surface(*mat)), here((speed / 9.0).clamp(0.25, 1.0))),
        Event::Read(_) | Event::Found(_) => (Cue::Page, here(0.8)),
        Event::Lit { area, pos } => (Cue::Kindle, hear(sim, *area, *pos, 4.0)),
        Event::Knock { area, pos, mat, speed } => {
            let mut a = hear(sim, *area, *pos, 4.0);
            a.gain *= (speed / 5.0).clamp(0.0, 1.0).powf(1.3);
            (Cue::Knock(surface(*mat)), a)
        }
        Event::Bell { area, pos, note } => {
            // A whole city is meant to hear the great one.
            let great = sim.world.great.iter().any(|&k| sim.world.nodes[k].note == *note) || sim.world.strikes.iter().any(|s| s.note == *note);
            (Cue::Bell(*note), hear(sim, *area, *pos, if great { 60.0 } else { 28.0 }))
        }
        Event::Tinkle { area, pos, note } => (Cue::Chime(*note), hear(sim, *area, *pos, 3.5)),
        Event::Crossed => (Cue::Cross, here(0.6)),
        Event::PickedUp => (Cue::Take, here(1.0)),
        Event::PutDown => (Cue::Put, here(1.0)),
        Event::Cast => (Cue::Cast, here(0.9)),
        Event::Starts { area, pos, noise } => {
            // Shutters going back all down a street are for the whole street.
            let near = if sim.world.areas[*area].env.under.is_some() { 14.0 } else { 5.0 };
            match noise {
                Noise::Wood => (Cue::Hinge, hear(sim, *area, *pos, near)),
                Noise::Tree => (Cue::Timber, hear(sim, *area, *pos, 30.0)),
                Noise::Leaves => (Cue::Rustle, hear(sim, *area, *pos, 12.0)),
                _ => return None,
            }
        }
        Event::Stir { area, pos, life, loud: raised } => {
            let (c, near, loud) = match life {
                Life::Talk(0) => (Cue::Talk(Throat::Man), 14.0, 0.75),
                Life::Talk(1) => (Cue::Talk(Throat::Woman), 14.0, 0.65),
                Life::Talk(_) => (Cue::Talk(Throat::Child), 14.0, 0.55),
                Life::Timber => (Cue::Timber, 14.0, 0.45),
                Life::Rigging => (Cue::Rigging, 16.0, 0.40),
                Life::Bell(hz) => (Cue::Bell(*hz), 40.0, 0.34),
                Life::Blackbird { new } => (Cue::Blackbird { new: *new }, 20.0, 0.62),
                Life::Pigeon => (Cue::Pigeon, 24.0, 0.50),
                Life::Owl => (Cue::Owl, 24.0, 0.60),
                Life::Cricket => (Cue::Cricket, 5.0, 0.42),
            };
            // Raising a voice makes it carry more than it makes it loud.
            let mut a = hear(sim, *area, *pos, near * raised);
            a.gain *= loud * raised.sqrt();
            // There is glass in the way, or a good deal of air.
            let open = matches!(life, Life::Blackbird { .. } | Life::Pigeon | Life::Owl | Life::Cricket);
            a.dull = (a.dull + if open { 0.0 } else { 0.22 }).min(1.0);
            (c, a)
        }
        Event::Stops { area, pos, noise } => match noise {
            Noise::Iron => (Cue::Clank, hear(sim, *area, *pos, 6.0)),
            Noise::Stone => (Cue::Land(Surface::Stone), hear(sim, *area, *pos, 6.0)),
            // Only one way has the ground at the end of it.
            Noise::Tree if sim.world.parts.iter().zip(&sim.parts).any(|(p, m)| p.noise == Noise::Tree && p.area == *area && m.x > 0.5) => (Cue::Crash, hear(sim, *area, *pos, 40.0)),
            _ => return None,
        },
        Event::Latch { area, pos } => (Cue::Clank, hear(sim, *area, *pos, 9.0)),
        Event::Snuffed { area, pos } => (Cue::Snuff, hear(sim, *area, *pos, 4.0)),
        Event::Echo { area, pos, .. } => (Cue::Murmur, hear(sim, *area, *pos, 9.0)),
        Event::Chime { area, pos, note } => (Cue::Chime(*note), hear(sim, *area, *pos, 14.0)),
        Event::Grip => (Cue::Grip, here(0.9)),
        Event::Shove => (Cue::Shove, here(0.9)),
        Event::Fizzle => (Cue::Fizzle, here(0.8)),
        Event::Sang => (Cue::Sing, here(0.9)),
        Event::Thrown => (Cue::Shove, here(1.0)),
        Event::Sensed => (Cue::Sense, here(0.9)),
        Event::Wisp => (Cue::Wisp, here(0.9)),
        Event::Chose(_) => (Cue::Tick, here(0.8)),
        Event::Sat => (Cue::Put, here(0.8)),
        Event::Learned(_) => (Cue::Learn, here(1.0)),
        Event::Tipped => (Cue::Plumb, here(0.9)),
        Event::Lay => (Cue::Sheets, here(0.9)),
        Event::Woke => (Cue::Sheets, here(0.5)),
        Event::Led => (Cue::Cross, here(0.4)),
        Event::Noticed { .. } | Event::Coming { .. } | Event::Lulled { .. } => return None,
        Event::Say(_) | Event::Think(_) | Event::Checkpoint | Event::Finished => return None,
    })
}

pub fn scene(sim: &Sim, volume: f32, paused: bool) -> Scene {
    let p = &sim.player;
    let a = &sim.world.areas[p.area];
    let (mut sky, mut echo) = (1.0f32, a.env.echo);
    for z in &a.zones {
        if z.contains(p.eye()) {
            (sky, echo) = (z.sky, z.echo);
        }
    }
    // At the bottom of a sea there is always something going over.
    let sea = if a.env.under.is_some() { 0.34 } else { 0.0 };
    let mut wind = a.env.wind.max(sea) * sim.life_in(p.area) * (0.2 + 0.8 * sky);
    // A windy place is heard through its doorway, and so is a wet one.
    let mut water = a.env.water;
    // And there is one overhead, once there is anybody to hear it.
    if a.env.under.is_some() && sim.flags.contains(VOICE) {
        water = water.max(0.22 * (0.2 + 0.8 * sky));
    }
    for d in &a.portals {
        if let Some(b) = sim.world.areas.get(d.to_area) {
            let l = p.eye().distance(d.pose.p + d.pose.dir(Vec3::Y));
            wind = wind.max(b.env.wind * sim.life_in(d.to_area) * 0.55 / (1.0 + (l / 3.0).powi(2)));
            water = water.max(b.env.water * 0.45 / (1.0 + (l / 4.0).powi(2)));
        }
    }
    let (mut bees, mut drift) = (0.0f32, 0.0f32);
    for d in sim.world.drones.iter().filter(|d| sim.is_time(d.when, d.until)) {
        let h = hear(sim, d.area, d.pos, d.near);
        match d.drone {
            Drone::Bees => (bees, drift) = (bees + h.gain * 0.5, drift + h.gain * 0.5 * h.pan),
            Drone::Race => water = water.max(h.gain * 0.8),
        }
    }
    let (mut fire, mut lean) = (0.0f32, 0.0f32);
    for (i, k) in sim.wicks.iter().enumerate() {
        let loud = match sim.world.wicks[i].fuel {
            Fuel::Candle | Fuel::Taper | Fuel::Lamp | Fuel::Shaded | Fuel::Vigil => continue,
            Fuel::Torch => 0.45,
            _ => 1.0,
        };
        if k.lit {
            let (ar, pos) = sim.wick_pos(i);
            let h = hear(sim, ar, pos, 3.2);
            fire += h.gain * loud;
            lean += h.gain * loud * h.pan;
        }
    }
    let (mut grind, mut chain, mut engine) = (0.0f32, 0.0f32, 0.0f32);
    for (k, d) in sim.world.parts.iter().enumerate() {
        let m = &sim.parts[k];
        if let Motion::Burn { .. } = d.motion {
            if m.lit && m.x < 1.0 {
                fire += hear(sim, d.area, sim.poses[k].p, 4.0).gain * 1.4;
            }
            continue;
        }
        if m.v == 0.0 || d.noise == Noise::None {
            continue;
        }
        let g = hear(sim, d.area, sim.poses[k].p, if d.noise == Noise::Engine { 12.0 } else { 5.0 }).gain;
        match d.noise {
            Noise::Stone => grind = grind.max(g),
            Noise::Iron => chain = chain.max(g),
            Noise::Engine => engine = engine.max(g * m.v.abs().min(1.0).max(if matches!(d.motion, Motion::Climb { .. }) { 1.0 } else { 0.0 })),
            _ => {}
        }
    }
    // The nearest band that is playing.
    let mut waltz = At { gain: 0.0, pan: 0.0, dull: 0.6 };
    for t in &sim.world.tunes {
        let on = (t.when.is_empty() || sim.flags.contains(t.when)) && (t.until.is_empty() || !sim.flags.contains(t.until));
        let h = hear(sim, t.area, t.pos, t.near);
        if on && h.gain > waltz.gain {
            waltz = At { dull: (h.dull + t.wall).min(1.0), ..h };
        }
    }
    Scene { waltz: waltz.gain, waltz_pan: waltz.pan, waltz_dull: waltz.dull, grind, chain, engine, wind, water, echo, bees: bees.min(1.0), bees_pan: drift / bees.max(1e-3), fire: fire.min(1.3), fire_pan: lean / fire.max(1e-3), hush: sim.hush(), volume, paused }
}

/// The recordings, made for one sample rate at a time. Making them takes a good
/// part of a second, so it is done on another thread, and once.
#[derive(Default)]
struct Shelf {
    ready: Option<(u32, Arc<Bank>)>,
    making: Option<(u32, Receiver<Arc<Bank>>)>,
}

impl Shelf {
    /// The recordings, or nothing yet; ask again.
    fn at(&mut self, rate: u32) -> Option<Arc<Bank>> {
        if let Some((r, rx)) = &self.making {
            match rx.try_recv() {
                Ok(b) => (self.ready, self.making) = (Some((*r, b)), None),
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => self.making = None,
            }
        }
        if let Some((_, b)) = self.ready.as_ref().filter(|r| r.0 == rate) {
            return Some(b.clone());
        }
        if self.making.as_ref().is_none_or(|m| m.0 != rate) {
            let (tx, rx) = channel();
            let made = std::thread::Builder::new().name("sounds".into()).spawn(move || {
                let _ = tx.send(Arc::new(Bank::new(rate as f32)));
            });
            match made {
                Ok(_) => self.making = Some((rate, rx)),
                Err(e) => log::warn!("no thread to make the sounds on: {e}"),
            }
        }
        None
    }
}

/// Seconds until the next try, after so many in a row have come to nothing. A
/// device that is there and will not open belongs to another program, for now.
fn patience(failed: u32) -> f32 {
    if failed < 3 { 4.0 } else { 30.0 }
}

/// The speakers, if there are any. Without them the game plays on in silence.
pub struct Speakers {
    tx: Option<Sender<Msg>>,
    stream: Option<cpal::Stream>,
    lost: Arc<AtomicBool>,
    tried: Instant,
    failed: u32,
    /// The log has been told that there is no sound.
    told: bool,
    /// Only waiting for the recordings to be made, at this rate.
    soon: Option<u32>,
    shelf: Shelf,
    pub about: String,
}

fn fill<T: cpal::SizedSample + cpal::FromSample<f32>>(
    dev: &cpal::Device,
    cfg: cpal::StreamConfig,
    bank: Arc<Bank>,
    rx: Receiver<Msg>,
    lost: Arc<AtomicBool>,
) -> Result<cpal::Stream, String> {
    let ch = cfg.channels as usize;
    let mut m = Mixer::with(cfg.sample_rate, bank);
    let mut buf: Vec<f32> = vec![0.0; 8192];
    dev.build_output_stream(
        cfg,
        move |out: &mut [T], _: &cpal::OutputCallbackInfo| {
            while let Ok(x) = rx.try_recv() {
                m.send(x);
            }
            let n = out.len() / ch * 2;
            if buf.len() < n {
                buf.resize(n, 0.0);
            }
            m.render(&mut buf[..n]);
            for (o, s) in out.chunks_exact_mut(ch).zip(buf.chunks_exact(2)) {
                for (i, v) in o.iter_mut().enumerate() {
                    *v = T::from_sample(match (ch, i) {
                        (1, _) => (s[0] + s[1]) * 0.5,
                        (_, 0) => s[0],
                        (_, 1) => s[1],
                        _ => 0.0,
                    });
                }
            }
        },
        move |e| {
            if !matches!(e.kind(), cpal::ErrorKind::Xrun | cpal::ErrorKind::RealtimeDenied) {
                log::warn!("sound: {e}");
                lost.store(true, Ordering::Relaxed);
            }
        },
        None,
    )
    .map_err(|e| e.to_string())
}

impl Speakers {
    pub fn silent() -> Speakers {
        Speakers { tx: None, stream: None, lost: Default::default(), tried: Instant::now(), failed: 0, told: false, soon: None, shelf: Shelf::default(), about: "no sound device".into() }
    }

    pub fn open() -> Speakers {
        let mut s = Speakers::silent();
        s.begin();
        s
    }

    fn begin(&mut self) {
        self.tried = Instant::now();
        self.soon = None;
        match self.start() {
            Ok(()) if self.stream.is_some() => (self.failed, self.told) = (0, false),
            Ok(()) => {}
            Err(e) => {
                // Once is enough to read about it.
                if !std::mem::replace(&mut self.told, true) {
                    log::warn!("no sound: {e}");
                }
                self.about = "no sound device".into();
            }
        }
    }

    fn start(&mut self) -> Result<(), String> {
        let dev = cpal::default_host().default_output_device().ok_or("no output device")?;
        let c = dev.default_output_config().map_err(|e| e.to_string())?;
        let cfg = c.config();
        self.about = format!("{} Hz, {} channels, {}", cfg.sample_rate, cfg.channels, c.sample_format());
        let Some(bank) = self.shelf.at(cfg.sample_rate) else {
            self.soon = Some(cfg.sample_rate);
            return Ok(());
        };
        // From here on it is a device that will not open, and not one that is not there.
        self.failed += 1;
        let (tx, rx) = channel();
        self.lost = Default::default();
        let lost = self.lost.clone();
        let st = match c.sample_format() {
            cpal::SampleFormat::F32 => fill::<f32>(&dev, cfg, bank, rx, lost),
            cpal::SampleFormat::I16 => fill::<i16>(&dev, cfg, bank, rx, lost),
            cpal::SampleFormat::U16 => fill::<u16>(&dev, cfg, bank, rx, lost),
            cpal::SampleFormat::I32 => fill::<i32>(&dev, cfg, bank, rx, lost),
            f => Err(format!("the device wants {f}, which is not supported")),
        }?;
        st.play().map_err(|e| e.to_string())?;
        log::info!("sound: {}", self.about);
        (self.tx, self.stream) = (Some(tx), Some(st));
        Ok(())
    }

    /// Headphones get unplugged. Try again now and then.
    pub fn tend(&mut self) {
        if self.stream.is_some() && !self.lost.load(Ordering::Relaxed) {
            return;
        }
        let now = match self.soon {
            Some(rate) => self.shelf.at(rate).is_some(),
            None => self.tried.elapsed().as_secs_f32() >= patience(self.failed),
        };
        if now {
            (self.tx, self.stream) = (None, None);
            self.begin();
        }
    }

    pub fn send(&self, m: Msg) {
        if let Some(t) = &self.tx {
            let _ = t.send(m);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec2;
    use spire_sim::level::Iso;
    use spire_sim::places;
    use spire_sim::player::{Input, Player};

    fn db(x: f32) -> f32 {
        20.0 * x.max(1e-9).log10()
    }
    /// Play the world from somewhere and measure it: average and peak, dB.
    fn listen(sim: &mut Sim, secs: f32, inp: Input) -> (f32, f32) {
        let mut m = Mixer::new(48_000);
        let mut out = vec![];
        let mut buf = [0.0f32; 1600];
        let warm = 180;
        for i in 0..warm + (secs * 60.0) as i32 {
            sim.tick(&if i < warm { Input::default() } else { inp });
            let ev = std::mem::take(&mut sim.events);
            // In the order the game sends them.
            m.send(Msg::Scene(scene(sim, 0.8, false)));
            for (c, at) in ev.iter().filter_map(|e| cue(sim, e)) {
                m.send(Msg::Play(c, at));
            }
            m.render(&mut buf);
            if i >= warm {
                out.extend_from_slice(&buf);
            }
        }
        let rms = (out.iter().map(|v| v * v).sum::<f32>() / out.len() as f32).sqrt();
        (db(rms), db(out.iter().fold(0.0, |m, v| m.max(v.abs()))))
    }
    /// Made once, on another thread, and handed out again and again.
    #[test]
    fn the_recordings_are_only_made_once() {
        let mut s = Shelf::default();
        let mut get = |rate: u32| {
            let (t, mut longest) = (Instant::now(), 0.0f32);
            loop {
                let one = Instant::now();
                let got = s.at(rate);
                longest = longest.max(one.elapsed().as_secs_f32());
                if let Some(b) = got {
                    return (b, t.elapsed().as_secs_f32(), longest);
                }
                assert!(t.elapsed().as_secs() < 60, "never made");
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
        };
        let (a, made, longest) = get(48_000);
        println!("made in {made:.2} s, and the longest anybody waited was {:.1} ms", longest * 1000.0);
        assert!(longest < made / 4.0, "the picture stood still for {longest:.2} s");
        assert!(Arc::ptr_eq(&a, &get(48_000).0));
        // Another device, another rate.
        assert!(!Arc::ptr_eq(&a, &get(44_100).0));
        assert!(patience(1) < 5.0 && patience(3) >= 30.0);
    }

    fn stand(sim: &mut Sim, area: usize, at: Vec3) {
        let a = &sim.world.areas[area];
        let d = a.bvh.ray(at, Vec3::NEG_Y, 400.0, true).expect("ground below").0;
        sim.player = Player::new(area, Iso::new(at - Vec3::Y * d, glam::Quat::IDENTITY));
        sim.prev = sim.player;
    }

    /// Heard under one's own feet, and apart from them, and never the louder.
    #[test]
    fn someone_a_little_behind() {
        let w = Arc::new(places::by_name("vestibule").unwrap());
        let mut sim = Sim::new(w.clone());
        sim.player = Player::new(w.area_named("lost-property").unwrap(), Iso::yaw(Vec3::new(-3.0, 0.05, -1.6), -std::f32::consts::FRAC_PI_2));
        sim.prev = sim.player;
        let mut m = Mixer::new(48_000);
        let (mut own, mut other, mut out) = (vec![], vec![], vec![]);
        let mut buf = [0.0f32; 1600];
        for t in 0..420usize {
            sim.tick(&Input { mv: if (60..155).contains(&t) { Vec2::Y } else { Vec2::ZERO }, ..Default::default() });
            for e in std::mem::take(&mut sim.events) {
                let Some((c, at)) = cue(&sim, &e) else { continue };
                match e {
                    Event::Step { .. } => own.push((t, at.gain)),
                    Event::Second { .. } => other.push((t, at.gain)),
                    _ => {}
                }
                m.send(Msg::Play(c, at));
            }
            m.send(Msg::Scene(scene(&sim, 0.8, false)));
            m.render(&mut buf);
            out.extend_from_slice(&buf);
        }
        let peak = |a: usize, b: usize| db(out[a * 1600..b * 1600].iter().fold(0.0, |m, v| m.max(v.abs())));
        println!("own {own:.2?}, other {other:.2?}");
        assert!(own.len() >= 3 && other.len() >= 2, "too few to tell");
        for (t, g) in &other {
            // Against the hush just before it falls.
            let (hush, foot) = (peak(t - 2, *t), peak(*t, t + 3));
            println!("at {t}: {hush:.0} dB, then {foot:.0} dB");
            assert!(foot > hush + 6.0, "lost under one's own at {t}");
            assert!(own.iter().all(|o| *g < o.1 * 0.7), "as loud as one's own");
        }
        let yours = own.iter().map(|o| peak(o.0, o.0 + 3)).fold(-99.0, f32::max);
        let theirs = other.iter().map(|o| peak(o.0, o.0 + 3)).fold(-99.0, f32::max);
        println!("loudest: own {yours:.1} dB, other {theirs:.1} dB");
        assert!(theirs < yours - 3.0);
    }

    /// There is weather at the top of the sea, and none of it down in the street.
    #[test]
    fn wind_and_water_at_the_top_of_the_sea() {
        let w = Arc::new(places::by_name("porch").unwrap());
        let on = |area: &str, at: Vec3, flags: &[&str]| {
            let mut s = Sim::new(w.clone());
            s.flags.extend(flags.iter().map(|f| f.to_string()));
            let a = w.area_named(area).unwrap();
            stand(&mut s, a, at);
            (scene(&s, 0.8, false), listen(&mut s, 20.0, Input::default()))
        };
        let (deck, top) = on("above-the-exchange", Vec3::new(0.0, 1.5, 0.0), &[]);
        let (_, street) = on("exchange-porch", Vec3::new(0.0, -1.0, 60.0), &[]);
        println!("on the deck {top:.0?}, in the street {street:.0?} (average, peak dB)");
        assert!(deck.wind > 0.3 && deck.water > 0.5 && deck.hush == 0.0);
        assert!(top.0 > -44.0 && top.0 < -24.0 && top.1 < -3.0, "{top:?}");
        assert!(street.0 < top.0 - 12.0, "{street:?} against {top:?}");
    }

    /// The bird over the wind, the bees near their stands, and night with
    /// crickets in it: all of it heard, and none of it loud.
    #[test]
    fn the_wood_can_be_heard() {
        let w = Arc::new(places::by_name("greenwood").unwrap());
        let on = |area: &str, at: Vec3, flags: &[&str]| {
            let mut s = Sim::new(w.clone());
            s.flags.extend(flags.iter().map(|f| f.to_string()));
            stand(&mut s, w.area_named(area).unwrap(), at);
            (0..240).for_each(|_| s.tick(&Input::default()));
            s.events.clear();
            let sc = scene(&s, 0.8, false);
            (sc, listen(&mut s, 28.0, Input::default()))
        };
        let green = Vec3::new(0.0, 1.5, 9.0);
        let (_, day) = on("the-green", green, &[]);
        let (_, night) = on("the-green", green, &["evening", "night"]);
        let stand_at = w.drones.iter().find(|d| d.drone == Drone::Bees).expect("bees").pos;
        let (hive, bees) = on("orchard", stand_at + Vec3::new(0.0, 1.2, 1.6), &["orchard-blade"]);
        let (far, _) = on("orchard", Vec3::new(0.0, 1.5, 12.0), &["orchard-blade"]);
        let (still, nothing) = on("orchard", Vec3::new(0.0, 1.5, 12.0), &[]);
        println!("green {day:.0?}, by night {night:.0?}, by the bees {bees:.0?}, no time at all {nothing:.0?} (average, peak dB)");
        assert!(day.1 > day.0 + 14.0 && day.1 < -3.0, "the bird is lost in the wind: {day:?}");
        assert!(night.1 > night.0 + 10.0 && night.1 < -3.0, "{night:?}");
        assert!(hive.bees > 0.35 && hive.bees > far.bees * 2.0, "{:.2} by the stand and {:.2} at the gate", hive.bees, far.bees);
        println!("{still:?}");
        assert!(still.bees == 0.0 && still.wind < 0.01 && nothing.0 < day.0 - 15.0, "{nothing:?}");
    }

    #[test]
    fn the_places_sound_as_they_should() {
        let w = Arc::new(places::by_name("approach").unwrap());
        let mut s = Sim::new(w.clone());
        let pass = listen(&mut s, 6.0, Input::default());
        let mut s = Sim::new(w.clone());
        let walk = listen(&mut s, 6.0, Input { mv: Vec2::Y, ..Default::default() });
        let mut s = Sim::new(w.clone());
        let hall = w.areas.iter().position(|a| a.name == "threshold").unwrap();
        stand(&mut s, hall, w.areas[hall].spawn.p + Vec3::Y * 1.5);
        let inside = listen(&mut s, 6.0, Input::default());
        let fire = w.wicks.iter().find(|k| matches!(k.fuel, Fuel::Campfire)).unwrap();
        let mut s = Sim::new(w.clone());
        stand(&mut s, fire.area, fire.pos + Vec3::new(1.6, 40.0, 1.0));
        let camp = listen(&mut s, 6.0, Input::default());
        println!("pass {pass:.0?}, walking {walk:.0?}, hall {inside:.0?}, by a fire {camp:.0?} (average, peak dB)");
        assert!(pass.0 > -44.0 && pass.0 < -26.0, "wind in the pass");
        assert!(walk.1 > pass.1 + 3.0, "footsteps are lost in the wind");
        assert!(inside.0 < pass.0 - 8.0, "the hall is no quieter than the pass");
        assert!(camp.0 > pass.0 - 3.0, "a fire at arm's length cannot be heard");
        for p in [pass, walk, inside, camp] {
            assert!(p.1 < -1.0, "too loud: {p:?}");
        }
        // The bell carries a long way, and fades.
        let near = hear(&s, fire.area, s.player.eye() + Vec3::X * 3.0, 28.0);
        let far = hear(&s, fire.area, s.player.eye() + Vec3::X * 200.0, 28.0);
        assert!(near.gain > 0.8 && far.gain > 0.02 && far.gain < 0.15 && far.dull > 0.5);
        assert!(near.pan > 0.9, "a sound on the right is heard at {}", near.pan);
    }
}
