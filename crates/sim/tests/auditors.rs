//! The Auditors walk their rounds, go round what is in the way and never over
//! it, look at whoever they have caught, and can be got past.
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::glam::Vec3;
use spire_sim::level::{Art, Iso};
use spire_sim::places;
use spire_sim::player::{Input, Player};
use spire_sim::sim::{Event, Sim};
use spire_sim::watch::Mood;
use spire_sim::world::World;
use std::sync::{Arc, OnceLock};

mod scripts;
use scripts::exchange;

const TICK: f32 = 1.0 / 60.0;

fn world() -> Arc<World> {
    static W: OnceLock<Arc<World>> = OnceLock::new();
    W.get_or_init(|| Arc::new(places::by_name("porch").unwrap())).clone()
}

fn at(area: &str, p: Vec3, yaw: f32) -> Bot {
    let w = world();
    let mut sim = Sim::new(w.clone());
    for art in Art::ALL {
        sim.flags.insert(art.flag().into());
    }
    sim.chosen = Some(Art::Ignis);
    sim.player = Player::new(w.area_named(area).unwrap(), Iso::yaw(p, yaw));
    sim.prev = sim.player;
    Bot::new(sim)
}

fn auditor(id: &str) -> usize {
    world().auditors.iter().position(|a| a.id == id).unwrap()
}

/// How far up or down from its round one of them is.
fn off_the_floor(b: &Bot, k: usize) -> f32 {
    let (y, round) = (b.sim.watchers[k].pos.y, &b.sim.world.auditors[k].round);
    let lo = round.iter().map(|r| r.0.y).fold(f32::MAX, f32::min);
    let hi = round.iter().map(|r| r.0.y).fold(f32::MIN, f32::max);
    (y - hi).max(lo - y)
}

/// Left alone for four minutes, every one of them gets to every stop it has,
/// and stands nowhere for longer than it stops.
#[test]
fn they_walk_their_rounds() {
    let w = world();
    let mut b = at("exchange-porch", v3(0.0, 0.0, 0.8), 0.0);
    let n = w.auditors.len();
    let mut been: Vec<Vec<bool>> = w.auditors.iter().map(|d| vec![false; d.round.len()]).collect();
    let (mut still, mut most) = (vec![0.0f32; n], vec![0.0f32; n]);
    for _ in 0..60 * 240 {
        let was: Vec<Vec3> = b.sim.watchers.iter().map(|a| a.pos).collect();
        b.tick(Input::default());
        for (k, d) in w.auditors.iter().enumerate() {
            let a = &b.sim.watchers[k];
            still[k] = if a.pos == was[k] { still[k] + TICK } else { 0.0 };
            most[k] = most[k].max(still[k]);
            for (i, s) in d.round.iter().enumerate() {
                been[k][i] |= s.0.with_y(0.0).distance(a.pos.with_y(0.0)) < 0.3;
            }
            assert!(off_the_floor(&b, k) < 0.25, "{} has climbed on something at {}", d.id, a.pos);
        }
    }
    let mut walked = 0;
    for (k, d) in w.auditors.iter().enumerate().filter(|(_, d)| d.round.len() > 1) {
        // Only where there is somebody to walk for.
        if d.area != b.sim.player.area && !w.areas[b.sim.player.area].portals.iter().any(|p| p.to_area == d.area) {
            continue;
        }
        walked += 1;
        assert!(been[k].iter().all(|x| *x), "{} never got round: {:?}, now at {}", d.id, been[k], b.sim.watchers[k].pos);
        assert!(most[k] < 7.0, "{} stood for {:.1} s", d.id, most[k]);
    }
    assert!(walked >= 4, "only {walked} of them walk anywhere");
}

/// Somebody stands there until something is done about it, and then is gone.
/// Whatever it did in between, it gets itself back to work.
#[test]
fn they_get_back_to_work() {
    let w = world();
    let hall = [v3(0.0, 0.0, -0.8), v3(0.0, 0.0, -1.4), v3(-1.0, 0.0, -1.2), v3(1.5, 0.0, -1.2), v3(-6.4, 0.0, -7.2), v3(6.4, 0.0, -8.8), v3(0.0, 0.0, -12.0), v3(-3.2, 0.0, -10.4)];
    let room = [v3(-4.6, 0.0, -1.2), v3(-2.0, 0.0, -5.3), v3(3.4, 0.0, -4.5), v3(7.6, 0.0, -5.4)];
    for (area, p, sings) in hall.iter().flat_map(|p| [("exchange-hall", *p, false), ("exchange-hall", *p, true)]).chain(room.iter().map(|p| ("custom-house", *p, false))) {
        let mut b = at(area, p, 0.0);
        let here = b.sim.player.area;
        let near = |b: &Bot, r: f32| (0..w.auditors.len()).any(|k| w.auditors[k].area == b.sim.player.area && matches!(b.sim.watchers[k].mood, Mood::Coming(_)) && b.sim.watchers[k].pos.distance(b.sim.player.pos) < r);
        for _ in 0..60 * 25 {
            if sings && near(&b, 2.4) {
                b.choose(Art::Vox).unwrap();
                b.press_cast();
            }
            b.tick(Input::default());
        }
        // Out of sight, and the same room still walked.
        for t in 0..60 * 50 {
            b.sim.player = Player::new(here, Iso::yaw(v3(400.0, 0.0, 0.0), 0.0));
            let was: Vec<Vec3> = b.sim.watchers.iter().map(|a| a.pos).collect();
            b.tick(Input::default());
            for (k, d) in w.auditors.iter().enumerate().filter(|(_, d)| d.area == here) {
                assert!(off_the_floor(&b, k) < 0.25, "{} has climbed on something at {}, after {p}", d.id, b.sim.watchers[k].pos);
                if t > 60 * 40 && d.round.len() == 1 {
                    assert!(b.sim.watchers[k].pos.distance(d.round[0].0) < 0.5, "{} is not back at its desk but at {}, after {p}", d.id, was[k]);
                }
            }
        }
        for (k, d) in w.auditors.iter().enumerate().filter(|(_, d)| d.area == here) {
            assert_eq!(b.sim.watchers[k].mood, Mood::Round, "{} is at {}, after {p}, sung to: {sings}", d.id, b.sim.watchers[k].pos);
        }
    }
}

/// Into the hall at every point of its round, by somebody who has been told
/// what to do when one of them comes over: straight in, after a look round, or
/// up the middle. None of them is seen out.
#[test]
fn the_hall_can_be_crossed() {
    let w = world();
    let k = auditor("hall");
    let by_the_wall = [v3(4.0, 0.0, -2.6), v3(4.0, 0.0, -10.4), v3(0.4, 0.0, -12.2), v3(0.4, 0.0, -14.8)];
    let the_middle = [v3(0.0, 0.0, -4.0), v3(0.0, 0.0, -11.4), v3(0.4, 0.0, -12.4), v3(0.4, 0.0, -14.8)];
    let mut met = 0;
    let mut street = at("exchange-porch", v3(0.0, -3.0, 125.0), std::f32::consts::PI);
    for f in ["bell-1", "bell-2", "bell-3", "hall-open"] {
        street.sim.flags.insert(f.into());
    }
    // The one in the street is somewhere else.
    for (i, a) in street.sim.watchers.iter_mut().enumerate().filter(|(i, _)| *i != k) {
        a.mood = if w.auditors[i].area == 0 { Mood::Ledger(600.0) } else { a.mood };
    }
    street.wait(8.0);
    for phase in 0..10 {
        street.wait(3.5);
        for (way, route, look) in [("up the side", by_the_wall, 0.0), ("after a look round", by_the_wall, 6.0), ("up the middle", the_middle, 0.0)] {
            let mut b = Bot::new(Sim::load(w.clone(), &street.sim.save()).unwrap());
            let r = b.go_through("exchange hall").and_then(|_| exchange::linger(&mut b, look)).and_then(|_| exchange::go(&mut b, &route));
            if let Err(e) = r {
                panic!("{way}, {phase}: {e}");
            }
            assert!(!b.seen.iter().any(|e| matches!(e, Event::Led)), "{way}, {phase}: seen out");
            met += b.seen.iter().any(|e| matches!(e, Event::Coming { .. })) as u32;
        }
    }
    println!("it came over in {met} of 30");
    assert!(met >= 5, "there is nobody in the hall to get past: {met}");
}

/// Whoever it catches, it faces, and bows to, until they are gone; and it does
/// not catch anybody in the same breath as noticing them.
#[test]
fn it_faces_whoever_it_has_caught() {
    let k = auditor("ship");
    let mut b = at("exchange-porch", v3(-8.5, -3.3, 34.0), 0.0);
    let (mut came, mut led) = (None, 0.0f32);
    for t in 0..60 * 60 {
        b.seen.clear();
        b.tick(Input::default());
        if b.seen.iter().any(|e| matches!(e, Event::Coming { .. })) {
            came = Some(t);
        }
        if b.seen.iter().any(|e| matches!(e, Event::Led)) {
            assert!(t - came.unwrap() >= 60, "caught {} ticks after it started over", t - came.unwrap());
        }
        let Some(l) = b.sim.led else {
            if led > 0.0 { break } else { continue };
        };
        led = l;
        if l > 0.1 && l < 1.25 {
            let a = &b.sim.watchers[k];
            let to = (b.sim.player.pos - a.pos).with_y(0.0).normalize();
            assert!(a.gaze().dot(to) > 0.9, "looking away {l:.2} s after taking an arm: {:.2}", a.gaze().dot(to));
            if l > 0.6 {
                assert!(a.bow > 0.4, "it has not bowed: {:.2}", a.bow);
            }
        }
    }
    assert!(led > 1.2, "nobody was caught");
}

/// Fire thrown at one of them goes no further.
#[test]
fn an_ember_stops_at_one() {
    let k = auditor("street");
    for side in [0.0f32, 0.9] {
        let mut b = at("exchange-porch", v3(-2.6, -3.3, 91.0), 0.0);
        b.sim.watchers[k].pos = v3(-2.6, b.sim.watchers[k].pos.y, 85.0);
        b.sim.watchers[k].mood = Mood::Ledger(60.0);
        b.wait(0.5);
        let it = b.sim.watchers[k].pos;
        b.look_at(it + v3(side, 1.6, 0.0)).unwrap();
        b.press_cast();
        let (mut thrown, mut far) = (false, f32::MAX);
        for _ in 0..180 {
            b.tick(Input::default());
            for e in &b.sim.embers {
                (thrown, far) = (true, far.min(e.pos.z));
            }
        }
        assert!(thrown);
        if side == 0.0 {
            assert!(far > it.z, "it went through, to {far:.1}");
        } else {
            assert!(far < it.z - 1.0, "one thrown past it did not go past: {far:.1}");
        }
    }
}

/// A game saved with one of them up on the furniture, from before they were
/// told not to, opens with it back on the floor.
#[test]
fn one_left_on_the_furniture_comes_down() {
    let k = auditor("hall");
    let mut b = at("exchange-hall", v3(0.4, 0.0, -14.8), 0.0);
    b.sim.watchers[k].pos = v3(-2.53, 1.0, -5.96);
    let json = serde_json::to_string(&b.sim.save()).unwrap();
    let back = Bot::new(Sim::load(world(), &serde_json::from_str(&json).unwrap()).unwrap());
    assert!(off_the_floor(&back, k) < 0.25, "still up there, at {}", back.sim.watchers[k].pos);
}

/// Up the middle of the street from the tide office without a note, at one
/// moment of their rounds or another: whether an arm was taken.
fn up_the_street(from: &spire_sim::sim::Saved, when: f32, sprint: bool) -> bool {
    let mut b = Bot::new(Sim::load(world(), from).unwrap());
    b.wait(when);
    for to in [v3(0.0, 0.0, 14.8), v3(3.0, 0.0, 22.0), v3(6.6, 0.0, 30.0), v3(6.6, 0.0, 47.0), v3(5.4, 0.0, 56.0), v3(1.0, 0.0, 70.0), v3(0.0, 0.0, 95.0), v3(0.0, 0.0, 122.0)] {
        for t in 0.. {
            let p = b.sim.player;
            let d = (to - p.pos).with_y(0.0);
            if b.sim.led.is_some() {
                return true;
            }
            if d.length() < 0.6 {
                break;
            }
            assert!(t < 60 * 40, "stuck at {}", b.place());
            let off = ((-d.x).atan2(-d.z) - p.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            let mv = v3(0.0, if off.abs() < 0.6 { 1.0 } else { 0.0 }, 0.0).truncate();
            b.tick(Input { mv, look: v3(off.clamp(-0.08, 0.08), 0.0, 0.0).truncate(), sprint, ..Default::default() });
        }
    }
    false
}

/// Running is no way round the disciplines, nor is it always punished.
#[test]
fn they_notice_running() {
    let mut b = at("exchange-porch", v3(0.0, 0.0, 0.8), 0.0);
    exchange::gate(&mut b).unwrap();
    b.path(&[v3(0.6, 0.0, 7.6)]).unwrap();
    let from = b.sim.save();
    let caught = std::thread::scope(|s| {
        let all: Vec<_> = (0..12).map(|k| { let from = &from; s.spawn(move || up_the_street(from, k as f32 * 4.9, true)) }).collect();
        all.into_iter().filter_map(|t| t.join().unwrap().then_some(())).count()
    });
    println!("{caught} of 12 runners were caught");
    assert!((3..=10).contains(&caught), "{caught} of 12 runners were caught");
}
