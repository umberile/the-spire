//! Nobody can hear anything here, so the sound is measured instead.
use spire_audio::*;

const RATE: u32 = 48_000;

fn run(m: &mut Mixer, secs: f32) -> Vec<f32> {
    let mut out = vec![0.0; (secs * RATE as f32) as usize * 2];
    for c in out.chunks_mut(960) {
        m.render(c);
    }
    out
}
fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0.0, |m, v| m.max(v.abs()))
}
fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}
fn db(x: f32) -> f32 {
    20.0 * x.max(1e-9).log10()
}
fn quiet() -> Scene {
    Scene { echo: 0.2, volume: 1.0, ..Default::default() }
}

#[test]
fn every_recording_is_sound() {
    let b = Bank::new(RATE as f32);
    for c in b.cues() {
        let (a, n) = b.find(c);
        for (i, clip) in b.clips[a..a + n].iter().enumerate() {
            assert!(clip.iter().all(|v| v.is_finite()), "{c:?} {i} has a broken number in it");
            let mean = clip.iter().sum::<f32>() / clip.len() as f32;
            assert!(mean.abs() < 0.004, "{c:?} {i} leans to one side by {mean}");
            assert!((0.05..0.75).contains(&peak(clip)), "{c:?} {i} peaks at {:.2}", peak(clip));
            assert!(clip[0].abs() < 0.01 && clip[clip.len() - 1].abs() < 0.001, "{c:?} {i} starts or ends with a click");
            println!("{c:?} {i}: {:.2} s, peak {:.0} dB, average {:.0} dB", clip.len() as f32 / RATE as f32, db(peak(clip)), db(rms(clip)));
        }
    }
}

#[test]
fn every_cue_is_heard_and_then_stops() {
    let b = Bank::new(RATE as f32);
    let cues = b.cues();
    std::thread::scope(|s| {
        for part in cues.chunks(cues.len().div_ceil(4)) {
            s.spawn(move || {
                for &c in part {
                    let mut m = Mixer::new(RATE);
                    m.send(Msg::Scene(quiet()));
                    run(&mut m, 0.5);
                    m.send(Msg::Play(match c { Cue::Bell(_) => Cue::Bell(196.0), Cue::Chime(_) => Cue::Chime(440.0), c => c }, At::HERE));
                    // The faint ring swells slowly.
                    let on = run(&mut m, 4.0);
                    assert!(db(peak(&on)) > -32.0, "{c:?} only reaches {:.0} dB", db(peak(&on)));
                    let rest = run(&mut m, 12.0);
                    let tail = &rest[rest.len() - RATE as usize..];
                    assert!(db(peak(tail)) < -60.0, "{c:?} is still at {:.0} dB after 16 seconds", db(peak(tail)));
                    assert_eq!(m.voices(), 0);
                }
            });
        }
    });
}

#[test]
fn the_balance_is_right() {
    let level = |s: Scene| {
        let mut m = Mixer::new(RATE);
        m.send(Msg::Scene(s));
        run(&mut m, 3.0);
        db(rms(&run(&mut m, 14.0)))
    };
    let wind = level(Scene { wind: 0.9, ..quiet() });
    let fire = level(Scene { fire: 1.0, ..quiet() });
    let still = level(quiet());
    println!("wind {wind:.0} dB, fire {fire:.0} dB, stillness {still:.0} dB");
    assert!((-38.0..-22.0).contains(&wind), "wind at {wind:.0} dB");
    assert!((-42.0..-22.0).contains(&fire), "fire at {fire:.0} dB");
    let (stone, chain, engine) = (level(Scene { grind: 1.0, ..quiet() }), level(Scene { chain: 1.0, ..quiet() }), level(Scene { engine: 1.0, ..quiet() }));
    println!("stone {stone:.0} dB, chain {chain:.0} dB, engine {engine:.0} dB");
    for (n, v) in [("stone", stone), ("chain", chain), ("engine", engine)] {
        assert!((-40.0..-18.0).contains(&v), "{n} at {v:.0} dB");
    }
    let bees = level(Scene { bees: 1.0, ..quiet() });
    println!("bees {bees:.0} dB");
    assert!((-40.0..-22.0).contains(&bees), "bees at {bees:.0} dB");
    assert!(still < -80.0, "silence is not silent: {still:.0} dB");
}

#[test]
fn a_crowd_of_sounds_never_clips_or_blows_up() {
    let mut m = Mixer::new(RATE);
    m.send(Msg::Scene(Scene { wind: 1.0, echo: 1.0, fire: 1.0, volume: 1.0, ..quiet() }));
    let cues = Bank::new(RATE as f32).cues();
    let mut top = 0.0f32;
    for i in 0..600 {
        let c = cues[i % cues.len()];
        let c = match c { Cue::Bell(_) => Cue::Bell(150.0 + i as f32), Cue::Chime(_) => Cue::Chime(400.0 + i as f32), c => c };
        m.send(Msg::Play(c, At { gain: 1.0, pan: (i as f32).sin(), dull: 0.0 }));
        let x = run(&mut m, 0.02);
        assert!(x.iter().all(|v| v.is_finite()));
        top = top.max(peak(&x));
    }
    assert!(top <= 0.981, "peaked at {top}");
    // And the echo dies away afterwards.
    m.send(Msg::Scene(Scene { echo: 1.0, ..quiet() }));
    run(&mut m, 24.0);
    assert!(db(peak(&run(&mut m, 0.5))) < -40.0);
}

#[test]
fn changing_the_scene_does_not_click() {
    let mut m = Mixer::new(RATE);
    let mut worst = 0.0f32;
    let mut last = [0.0f32; 2];
    for i in 0..60 {
        let on = i % 2 == 0;
        m.send(Msg::Scene(Scene { wind: if on { 1.0 } else { 0.0 }, echo: if on { 0.9 } else { 0.1 }, volume: if i % 3 == 0 { 0.2 } else { 1.0 }, paused: i % 5 == 0, ..quiet() }));
        for f in run(&mut m, 0.1).chunks(2) {
            for k in 0..2 {
                worst = worst.max((f[k] - last[k]).abs());
                last[k] = f[k];
            }
        }
    }
    assert!(worst < 0.08, "a jump of {worst:.2} between two samples");
}

/// It comes and goes, as water does, and never all at once.
#[test]
fn water_swells_and_runs_off() {
    let mut m = Mixer::new(RATE);
    m.send(Msg::Scene(Scene { water: 1.0, echo: 0.0, volume: 1.0, ..Default::default() }));
    run(&mut m, 2.0);
    let x = run(&mut m, 40.0);
    assert!(x.iter().all(|v| v.is_finite()) && db(peak(&x)) < -3.0, "peaks at {:.0} dB", db(peak(&x)));
    // Quarter by quarter of a second.
    let mut by: Vec<f32> = x.chunks(RATE as usize / 2).map(|c| db(rms(c))).collect();
    by.sort_by(f32::total_cmp);
    let (low, high) = (by[by.len() / 10], by[by.len() * 9 / 10]);
    println!("water from {low:.0} to {high:.0} dB, average {:.0}, peak {:.0}", db(rms(&x)), db(peak(&x)));
    assert!(low < high - 6.0, "a steady hiss");
    assert!((-42.0..-20.0).contains(&db(rms(&x))), "{:.0} dB", db(rms(&x)));
}
