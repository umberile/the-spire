//! What a silence, a pause and a volume do to a sound, and what they must not.
use spire_audio::*;
use std::sync::Arc;

const RATE: u32 = 48_000;

fn run(m: &mut Mixer, secs: f32) -> Vec<f32> {
    let mut out = vec![0.0; (secs * RATE as f32) as usize * 2];
    // A sixtieth of a second at a time, as the game sends its messages.
    for c in out.chunks_mut(1600) {
        m.render(c);
    }
    out
}
fn peak(x: &[f32]) -> f32 {
    20.0 * x.iter().fold(1e-9f32, |m, v| m.max(v.abs())).log10()
}
fn rms(x: &[f32]) -> f32 {
    10.0 * (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).max(1e-18).log10()
}
/// The furthest one ear goes between two samples.
fn jump(x: &[f32]) -> f32 {
    x.windows(3).fold(0.0, |m, w| m.max((w[2] - w[0]).abs()))
}

#[test]
fn the_sound_that_ends_a_silence_is_heard_from_its_beginning() {
    let bank = Arc::new(Bank::new(RATE as f32));
    let after = |hush: f32| {
        let mut m = Mixer::with(RATE, bank.clone());
        m.send(Msg::Scene(Scene { wind: 0.3, hush, ..Default::default() }));
        let before = run(&mut m, 4.0);
        m.send(Msg::Scene(Scene { wind: 0.3, hush: 0.0, ..Default::default() }));
        m.send(Msg::Play(Cue::Bell(98.0), At { gain: 0.8, pan: 0.0, dull: 0.2 }));
        (before, run(&mut m, 2.0))
    };
    let (quiet, rung) = after(1.0);
    let (_, plain) = after(0.0);
    assert_eq!(peak(&quiet[quiet.len() / 2..]), -180.0, "the silence before it was not complete");
    let tenth = RATE as usize / 5;
    println!("first tenth of a second {:.1} dB out of a silence, {:.1} otherwise; first fiftieth {:.1} and {:.1}", peak(&rung[..tenth]), peak(&plain[..tenth]), peak(&rung[..tenth / 5]), peak(&plain[..tenth / 5]));
    assert!(peak(&rung[..tenth]) > -20.0);
    assert!(peak(&rung[..tenth]) > peak(&plain[..tenth]) - 1.0, "its beginning was swallowed");
    assert!(jump(&rung) < jump(&plain) * 1.05 + 0.01, "the silence ends with a click: {} against {}", jump(&rung), jump(&plain));
}

#[test]
fn a_menu_is_as_loud_over_a_pause_or_a_silence_and_follows_the_volume() {
    let bank = Arc::new(Bank::new(RATE as f32));
    let tick = |s: Scene, c: Cue| {
        let mut m = Mixer::with(RATE, bank.clone());
        m.send(Msg::Scene(Scene { volume: 0.8, ..s }));
        run(&mut m, 2.0);
        // The volume and the sound to judge it by arrive together.
        m.send(Msg::Scene(s));
        m.send(Msg::Menu(c, At::HERE));
        peak(&run(&mut m, 0.5))
    };
    let at = |volume: f32| Scene { volume, ..Default::default() };
    let title = tick(at(0.8), Cue::Tick);
    let paused = tick(Scene { paused: true, ..at(0.8) }, Cue::Tick);
    let hushed = tick(Scene { hush: 1.0, ..at(0.8) }, Cue::Tick);
    println!("tick: title {title:.1} dB, paused {paused:.1}, in the silence {hushed:.1}");
    assert!((title - paused).abs() < 0.5 && (title - hushed).abs() < 0.5);
    let put: Vec<f32> = [1.0, 0.5, 0.25].map(|v| tick(Scene { paused: true, ..at(v) }, Cue::Put)).to_vec();
    println!("volume at 100, 50 and 25%: {put:.1?} dB");
    assert!(put[0] > -20.0 && (put[0] - put[1] - 12.0).abs() < 0.5 && (put[1] - put[2] - 12.0).abs() < 0.5, "{put:?}");
    assert!(tick(at(0.0), Cue::Put) < -80.0);
    // The world itself is still turned down, and still refused.
    let mut m = Mixer::with(RATE, bank.clone());
    m.send(Msg::Scene(Scene { hush: 1.0, ..Default::default() }));
    m.send(Msg::Play(Cue::Page, At::HERE));
    assert_eq!(m.voices(), 0);
}

/// Changing headphones must not mean making every sound again.
#[test]
fn a_second_mixer_shares_the_recordings() {
    let t = std::time::Instant::now();
    let bank = Arc::new(Bank::new(RATE as f32));
    let made = t.elapsed();
    let t = std::time::Instant::now();
    let mut a = Mixer::with(RATE, bank.clone());
    let shared = t.elapsed();
    println!("recordings {made:.2?}, another mixer {shared:.2?}");
    assert!(shared < made / 20);
    let mut b = Mixer::new(RATE);
    for m in [&mut a, &mut b] {
        m.send(Msg::Scene(Scene { wind: 0.5, water: 0.5, fire: 0.4, ..Default::default() }));
        m.send(Msg::Play(Cue::Timber, At::HERE));
    }
    assert!(run(&mut a, 1.0) == run(&mut b, 1.0));
}

#[test]
fn water_comes_and_goes_and_never_clicks() {
    let bank = Arc::new(Bank::new(RATE as f32));
    let mut m = Mixer::with(RATE, bank);
    m.send(Msg::Scene(Scene { water: 0.8, volume: 1.0, echo: 0.0, ..Default::default() }));
    run(&mut m, 3.0);
    let x = run(&mut m, 60.0);
    let secs: Vec<f32> = x.chunks(RATE as usize).map(rms).collect();
    println!("water: average {:.1} dB, peak {:.1}, by the half second {secs:.0?}", rms(&x), peak(&x));
    assert!((-44.0..-26.0).contains(&rms(&x)), "water at {:.1} dB", rms(&x));
    assert!(peak(&x) < -10.0);
    let (lo, hi) = secs.iter().fold((0.0f32, -99.0f32), |a, v| (a.0.min(*v), a.1.max(*v)));
    assert!(hi - lo > 5.0, "it does not rise and fall: {lo:.0} to {hi:.0}");
    assert!(jump(&x) < 0.05, "a click of {}", jump(&x));
    let (l, r): (Vec<f32>, Vec<f32>) = x.chunks(2).map(|f| (f[0], f[1])).unzip();
    let same = l.iter().zip(&r).map(|(a, b)| a * b).sum::<f32>() / (l.iter().map(|v| v * v).sum::<f32>() * r.iter().map(|v| v * v).sum::<f32>()).sqrt();
    assert!(same < 0.8, "the same in both ears");
    m.send(Msg::Scene(Scene { volume: 1.0, ..Default::default() }));
    run(&mut m, 8.0);
    assert!(rms(&run(&mut m, 1.0)) < -70.0, "it does not stop");
}
