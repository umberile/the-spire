//! From what happened in the world to what is heard, and out to the speakers.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use glam::Vec3;
use spire_audio::{At, Cue, Mixer, Msg, Scene, Surface};
use spire_sim::geo::Mat;
use spire_sim::level::Fuel;
use spire_sim::sim::{Event, Sim};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Instant;

pub fn surface(m: Mat) -> Surface {
    match m {
        Mat::Earth | Mat::Ground | Mat::Ash => Surface::Earth,
        Mat::Grass => Surface::Grass,
        Mat::Wood | Mat::Bark => Surface::Wood,
        Mat::Bronze | Mat::Gilt | Mat::Iron => Surface::Metal,
        Mat::Cloth | Mat::Paper => Surface::Cloth,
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
        Event::Crossed => (Cue::Cross, here(0.6)),
        Event::PickedUp => (Cue::Take, here(1.0)),
        Event::PutDown => (Cue::Put, here(1.0)),
        Event::Cast => (Cue::Cast, here(0.9)),
        Event::Say(_) | Event::Checkpoint | Event::Finished => return None,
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
    let mut wind = a.env.wind * (0.2 + 0.8 * sky);
    // A windy place is heard through its doorway.
    for d in &a.portals {
        if let Some(b) = sim.world.areas.get(d.to_area) {
            let l = p.eye().distance(d.pose.p + d.pose.dir(Vec3::Y));
            wind = wind.max(b.env.wind * 0.55 / (1.0 + (l / 3.0).powi(2)));
        }
    }
    let (mut fire, mut lean) = (0.0f32, 0.0f32);
    for (i, k) in sim.wicks.iter().enumerate() {
        let loud = match sim.world.wicks[i].fuel {
            Fuel::Candle => continue,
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
    Scene { wind, echo, fire: fire.min(1.3), fire_pan: lean / fire.max(1e-3), volume, paused }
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
