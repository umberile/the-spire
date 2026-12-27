//! From what happened in the world to what is heard, and out to the speakers.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use glam::Vec3;
use spire_audio::{At, Cue, Mixer, Msg, Scene, Surface};
use spire_sim::geo::Mat;
use spire_sim::level::{Fuel, Motion, Noise};
use spire_sim::sim::{Event, Sim};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Instant;

pub fn surface(m: Mat) -> Surface {
    match m {
        Mat::Earth | Mat::Ground | Mat::Ash => Surface::Earth,
        Mat::Grass => Surface::Grass,
        Mat::Wood | Mat::Bark | Mat::Panel => Surface::Wood,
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
        Event::Bell { area, pos, note } => (Cue::Bell(*note), hear(sim, *area, *pos, 28.0)),
        Event::Tinkle { area, pos, note } => (Cue::Chime(*note), hear(sim, *area, *pos, 3.5)),
        Event::Crossed => (Cue::Cross, here(0.6)),
        Event::PickedUp => (Cue::Take, here(1.0)),
        Event::PutDown => (Cue::Put, here(1.0)),
        Event::Cast => (Cue::Cast, here(0.9)),
        Event::Starts { area, pos, noise } => (if *noise == Noise::Wood { Cue::Hinge } else { return None }, hear(sim, *area, *pos, 5.0)),
        Event::Stops { area, pos, noise } => match noise {
            Noise::Iron => (Cue::Clank, hear(sim, *area, *pos, 6.0)),
            Noise::Stone => (Cue::Land(Surface::Stone), hear(sim, *area, *pos, 6.0)),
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
    let mut wind = a.env.wind.max(sea) * (0.2 + 0.8 * sky);
    // A windy place is heard through its doorway, and so is a wet one.
    let mut water = a.env.water;
    for d in &a.portals {
        if let Some(b) = sim.world.areas.get(d.to_area) {
            let l = p.eye().distance(d.pose.p + d.pose.dir(Vec3::Y));
            wind = wind.max(b.env.wind * 0.55 / (1.0 + (l / 3.0).powi(2)));
            water = water.max(b.env.water * 0.45 / (1.0 + (l / 4.0).powi(2)));
        }
    }
    let (mut fire, mut lean) = (0.0f32, 0.0f32);
    for (i, k) in sim.wicks.iter().enumerate() {
        let loud = match sim.world.wicks[i].fuel {
            Fuel::Candle | Fuel::Taper | Fuel::Lamp | Fuel::Shaded => continue,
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
    Scene { waltz: waltz.gain, waltz_pan: waltz.pan, waltz_dull: waltz.dull, grind, chain, engine, wind, water, echo, fire: fire.min(1.3), fire_pan: lean / fire.max(1e-3), hush: sim.hush(), volume, paused }
}

/// The speakers, if there are any. Without them the game plays on in silence.
pub struct Speakers {
    tx: Option<Sender<Msg>>,
    stream: Option<cpal::Stream>,
    lost: Arc<AtomicBool>,
    tried: Instant,
    pub about: String,
}

fn fill<T: cpal::SizedSample + cpal::FromSample<f32>>(
    dev: &cpal::Device,
    cfg: cpal::StreamConfig,
    rx: Receiver<Msg>,
    lost: Arc<AtomicBool>,
) -> Result<cpal::Stream, String> {
    let ch = cfg.channels as usize;
    let mut m = Mixer::new(cfg.sample_rate);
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
        Speakers { tx: None, stream: None, lost: Default::default(), tried: Instant::now(), about: "no sound device".into() }
    }

    pub fn open() -> Speakers {
        let mut s = Speakers::silent();
        if let Err(e) = s.start() {
            log::warn!("no sound: {e}");
        }
        s
    }

    fn start(&mut self) -> Result<(), String> {
        self.tried = Instant::now();
        let dev = cpal::default_host().default_output_device().ok_or("no output device")?;
        let c = dev.default_output_config().map_err(|e| e.to_string())?;
        let (tx, rx) = channel();
        self.lost = Default::default();
        let (cfg, lost) = (c.config(), self.lost.clone());
        self.about = format!("{} Hz, {} channels, {}", cfg.sample_rate, cfg.channels, c.sample_format());
        let st = match c.sample_format() {
            cpal::SampleFormat::F32 => fill::<f32>(&dev, cfg, rx, lost),
            cpal::SampleFormat::I16 => fill::<i16>(&dev, cfg, rx, lost),
            cpal::SampleFormat::U16 => fill::<u16>(&dev, cfg, rx, lost),
            cpal::SampleFormat::I32 => fill::<i32>(&dev, cfg, rx, lost),
            f => Err(format!("the device wants {f}, which is not supported")),
        }?;
        st.play().map_err(|e| e.to_string())?;
        log::info!("sound: {}", self.about);
        (self.tx, self.stream) = (Some(tx), Some(st));
        Ok(())
    }

    /// Headphones get unplugged. Try again now and then.
    pub fn tend(&mut self) {
        if (self.stream.is_none() || self.lost.load(Ordering::Relaxed)) && self.tried.elapsed().as_secs() >= 4 {
            (self.tx, self.stream) = (None, None);
            if self.start().is_err() {
                self.about = "no sound device".into();
            }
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
            for (c, at) in ev.iter().filter_map(|e| cue(sim, e)) {
                m.send(Msg::Play(c, at));
            }
            m.send(Msg::Scene(scene(sim, 0.8, false)));
            m.render(&mut buf);
            if i >= warm {
                out.extend_from_slice(&buf);
            }
        }
        let rms = (out.iter().map(|v| v * v).sum::<f32>() / out.len() as f32).sqrt();
        (db(rms), db(out.iter().fold(0.0, |m, v| m.max(v.abs()))))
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
