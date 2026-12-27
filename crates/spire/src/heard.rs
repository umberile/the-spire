//! What comes out of the speakers while the game itself is played: the real
//! pages and keys, the real order of messages, and the real mixer.

use super::*;
use crate::scripts;
use spire_audio::{Bank, Mixer};
use spire_sim::bot::Bot;
use spire_sim::player::Player;
use spire_sim::watch::VOICE;
use std::sync::OnceLock;

const RATE: u32 = 48_000;

fn game(name: &str) -> Game {
    let d = std::env::temp_dir().join(format!("spire-heard-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let mut g = Game::new(Store::open(d).unwrap());
    // Nothing here waits for the tower.
    g.loaders.clear();
    g
}

fn porch() -> Arc<World> {
    static W: OnceLock<Arc<World>> = OnceLock::new();
    W.get_or_init(|| Arc::new(places::by_name("porch").unwrap())).clone()
}

fn mixer() -> Mixer {
    static B: OnceLock<Arc<Bank>> = OnceLock::new();
    Mixer::with(RATE, B.get_or_init(|| Arc::new(Bank::new(RATE as f32))).clone())
}

fn stand(area: &str, p: Vec3) -> Sim {
    let w = porch();
    let mut s = Sim::new(w.clone());
    s.player = Player::new(w.area_named(area).unwrap(), Iso::yaw(p, 0.0));
    s.prev = s.player;
    for a in Art::ALL {
        s.flags.insert(a.flag().into());
    }
    s
}

fn play(g: &mut Game, s: Sim) {
    g.sim = Some(s);
    g.playing = true;
    g.pages.clear();
}

fn db(x: &[f32]) -> f32 {
    20.0 * x.iter().fold(1e-9f32, |m, v| m.max(v.abs())).log10()
}
fn average(x: &[f32]) -> f32 {
    10.0 * (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).max(1e-18).log10()
}

/// One frame of the game, heard.
fn hear(g: &mut Game, m: &mut Mixer, out: &mut Vec<f32>) {
    for x in g.sounds.drain(..) {
        m.send(x);
    }
    let n = out.len();
    out.resize(n + RATE as usize / 60 * 2, 0.0);
    m.render(&mut out[n..]);
}

/// The Charter read by the scripted player with the real controls, and what is heard of it.
#[test]
fn the_great_bell_is_heard_from_its_first_stroke() {
    let start = || {
        let mut s = stand("exchange-hall", spire_sim::geo::v3(0.0, 0.0, -3.0));
        for f in ["met-clerk", "bell-1", "tide-hung", "bell-2", "bell-3", "vault-open"] {
            s.flags.insert(f.into());
        }
        s
    };
    let mut b = Bot::new(start());
    scripts::exchange::vault(&mut b).unwrap();
    b.wait(60.0);

    let mut g = game("bell");
    play(&mut g, start());
    let (mut m, mut out, mut voice) = (mixer(), vec![], None);
    for i in &b.did {
        g.tick(*i);
        g.pass(DT, true);
        hear(&mut g, &mut m, &mut out);
        // The Charter is read, and put down.
        g.pages.clear();
        if voice.is_none() && g.sim.as_ref().unwrap().flags.contains(VOICE) {
            voice = Some(out.len() - RATE as usize / 60 * 2);
        }
    }
    let at = voice.expect("no voice");
    let sec = RATE as usize * 2;
    let quiet = db(&out[at - 2 * sec..at]);
    let soon = db(&out[at..at + sec / 10]);
    let strokes: Vec<f32> = (0..12).map(|k| at + (k as f32 * spire_sim::watch::STROKE * sec as f32) as usize).map(|a| db(&out[a..a + sec])).collect();
    // Between the strokes, and through the doors, everybody is talking.
    let level = |from: f32, to: f32| average(&out[at + (from * sec as f32) as usize..at + (to * sec as f32) as usize]);
    println!("between the second and third strokes {:.1} dB, between the fifth and sixth {:.1}", level(8.0, 9.0), level(21.9, 22.9));
    assert!(level(21.9, 22.9) > level(8.0, 9.0) + 5.0, "the city has nothing to say to it");
    let jump = out[at..].windows(3).fold(0.0f32, |a, w| a.max((w[2] - w[0]).abs()));
    println!("before {quiet:.0} dB; first tenth of a second {soon:.1}; strokes {strokes:.1?}; loudest {:.1}, furthest between samples {jump:.3}", db(&out[at..]));
    assert_eq!(quiet, -180.0, "something was heard before the bell");
    assert!(soon > -20.0, "the first stroke is lost: {soon:.0} dB");
    assert!(strokes.iter().all(|s| *s > -16.0), "a stroke went missing: {strokes:.0?}");
    assert!((strokes[0] - strokes[1]).abs() < 4.0, "the first is not like the rest: {strokes:.1?}");
    assert!(db(&out[at..]) < -0.2 && jump < 0.35);
    let _ = std::fs::remove_dir_all(&g.store.dir);
}

/// Two minutes in the street from the first stroke, and two more a good while later.
#[test]
fn the_city_has_something_to_say() {
    for (what, area, p) in [
        ("street, by the ship", "exchange-porch", spire_sim::geo::v3(0.0, -3.0, 45.0)),
        ("street, by the market", "exchange-porch", spire_sim::geo::v3(2.0, -3.3, 70.0)),
        ("street, by the hall", "exchange-porch", spire_sim::geo::v3(4.0, -3.3, 118.0)),
        ("store", "bonded-store", spire_sim::geo::v3(0.0, 0.0, -6.0)),
        ("custom house", "custom-house", spire_sim::geo::v3(-9.2, 0.0, -3.0)),
        ("top of the sea", "above-the-exchange", spire_sim::geo::v3(0.0, 0.0, 0.8)),
    ] {
        let mut g = game("city");
        let mut s = stand(area, p);
        s.flags.insert(VOICE.into());
        play(&mut g, s);
        let (mut m, mut out, mut heard) = (mixer(), vec![], vec![]);
        for t in 0..60 * 180 {
            g.tick(Input::default());
            g.pass(DT, true);
            for x in &g.sounds {
                if let Msg::Play(c, a) = x {
                    if t > 60 * 60 && !matches!(c, Cue::Bell(98.0)) {
                        heard.push((t, *c, a.gain));
                    }
                }
            }
            hear(&mut g, &mut m, &mut out);
        }
        let sec = RATE as usize * 2;
        let bell = db(&out[..sec * 55]);
        println!("{what}: second by second from the first stroke {:.0?}", out[..sec * 56].chunks(sec).map(average).collect::<Vec<_>>());
        let after = &out[sec * 80..];
        // How far the liveliest quarter second stands above the bed under it.
        let mut q: Vec<f32> = after.chunks(sec / 4).map(average).collect();
        q.sort_by(f32::total_cmp);
        let (bed, top) = (q[q.len() / 4], q[q.len() * 98 / 100]);
        println!("{what}: great bell {bell:.1} dB; after it {} sounds, average {:.1}, peak {:.1}, bed {bed:.1}, liveliest {top:.1}", heard.len(), average(after), db(after));
        for h in heard.iter().take(8) {
            println!("    {:>5.1} s {:?} at {:.2}", h.0 as f32 / 60.0, h.1, h.2);
        }
        assert!(bell > -20.0 && bell < -0.2, "{what}: the great bell at {bell:.1} dB");
        assert!(heard.len() >= 8, "{what}: {} sounds in two minutes", heard.len());
        assert!(area == "above-the-exchange" || top > bed + 5.0, "{what}: lost in the wind, {top:.1} over {bed:.1}");
        assert!(average(after) < -26.0 && db(after) < -9.0, "{what}: not quiet, {:.1} and {:.1} dB", average(after), db(after));
        let _ = std::fs::remove_dir_all(&g.store.dir);
    }
}

/// The volume, set from the pause menu with the keys, in the middle of the silence.
#[test]
fn the_volume_can_be_judged_from_the_pause_menu() {
    let mut g = game("volume");
    play(&mut g, stand("exchange-porch", spire_sim::geo::v3(2.0, -3.3, 60.0)));
    let (mut m, mut out) = (mixer(), vec![]);
    let mut tap = |g: &mut Game, k: K| {
        out.clear();
        g.press(Btn::Key(k), false);
        g.release(Btn::Key(k));
        for _ in 0..30 {
            g.update(DT);
            hear(g, &mut m, &mut out);
        }
        db(&out)
    };
    // It takes a moment to close over you.
    for _ in 0..6 {
        tap(&mut g, K::F3);
    }
    assert_eq!(tap(&mut g, K::Escape), -180.0);
    let row = |g: &Game, n: &str| g.rows().iter().position(|r| r.0 == n).unwrap();
    while g.sel != row(&g, "Settings") {
        assert!(tap(&mut g, K::ArrowDown) > -30.0, "a silent menu");
    }
    tap(&mut g, K::Enter);
    while g.sel != row(&g, "Volume") {
        tap(&mut g, K::ArrowDown);
    }
    let was = g.set.volume;
    let down: Vec<f32> = (0..8).map(|_| tap(&mut g, K::ArrowLeft)).collect();
    println!("from {was:.2} to {:.2}: {down:.1?} dB", g.set.volume);
    assert!((g.set.volume - (was - 0.4)).abs() < 0.01);
    assert!(down.windows(2).all(|w| w[1] < w[0] - 0.3) && down[0] > -24.0, "{down:?}");
    // A book in the silence is as silent as everything else.
    g.pages.clear();
    g.update(DT);
    g.sounds.clear();
    g.open(Page::Reader { doc: "tide-book", leaf: 0 });
    g.leaves = 3;
    assert_eq!(tap(&mut g, K::ArrowRight), -180.0);
    let _ = std::fs::remove_dir_all(&g.store.dir);
}

/// The window's cross, with nowhere to save to: it asks once, and then it goes.
#[test]
fn closing_the_window_warns_before_it_loses_anything() {
    let mut g = game("cross");
    play(&mut g, stand("exchange-porch", spire_sim::geo::v3(2.0, -3.3, 60.0)));
    // A folder where the new save would be written.
    let block = g.store.dir.join("save-porch.json.new");
    std::fs::create_dir_all(&block).unwrap();
    g.close_window();
    assert!(g.wants.is_empty(), "left without a word");
    let Some(Page::Ask { text, .. }) = g.pages.last() else { panic!("nothing was said") };
    assert!(text.contains("could not be saved"), "{text}");
    // Back to the game, and it asks again next time.
    g.press(Btn::Key(K::Escape), false);
    assert!(g.in_hand());
    g.close_window();
    assert!(g.wants.is_empty() && !g.in_hand());
    g.close_window();
    assert_eq!(g.wants, [Want::Quit]);
    // With somewhere to save to it saves and goes.
    std::fs::remove_dir(&block).unwrap();
    (g.wants, g.pages) = (vec![], vec![]);
    g.close_window();
    assert_eq!(g.wants, [Want::Quit]);
    assert!(g.store.has_save("porch"));
    let _ = std::fs::remove_dir_all(&g.store.dir);
}

/// Which screen: the main one until another is chosen, and the main one again if that is gone.
#[test]
fn the_main_screen_is_the_one_to_begin_on() {
    let mut g = game("screens");
    (g.monitors, g.main) = (vec!["1: side".into(), "2: main".into(), "3: other".into()], 1);
    assert_eq!((g.set.monitor, g.screen()), (None, 1));
    g.change(1, 1, false);
    assert_eq!((g.set.monitor, g.screen()), (Some(2), 2));
    assert_eq!(g.wants, [Want::Display]);
    g.change(1, 1, false);
    assert_eq!(g.screen(), 0);
    g.set.monitor = Some(7);
    assert_eq!((g.screen(), g.settings()[1].value.as_str()), (1, "2: main"));
    // An older settings file has a plain number.
    let old: Settings = serde_json::from_str("{\"monitor\":2}").unwrap();
    assert_eq!(old.monitor, Some(2));
    let _ = std::fs::remove_dir_all(&g.store.dir);
}
