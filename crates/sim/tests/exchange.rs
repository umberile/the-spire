//! Milestone 6, played by a scripted player with the real controls: the
//! Drowned Exchange, from its gate to the boat.
use spire_sim::bot::Bot;
use spire_sim::level::{Art, Iso};
use spire_sim::places;
use spire_sim::player::Player;
use spire_sim::geo::v3;
use spire_sim::sim::{Event, Sim};
use spire_sim::watch::Mood;
use spire_sim::world::World;
use std::sync::{Arc, OnceLock};

mod scripts;
use scripts::exchange;

fn tower() -> Arc<World> {
    static TOWER: OnceLock<Arc<World>> = OnceLock::new();
    TOWER.get_or_init(|| Arc::new(places::tower())).clone()
}

/// At a spot in a named place, knowing what somebody would know by then.
fn at(area: &str, p: glam::Vec3, yaw: f32) -> Bot {
    let w = tower();
    let mut sim = Sim::new(w.clone());
    for art in Art::ALL {
        sim.flags.insert(art.flag().into());
    }
    sim.chosen = Some(Art::Ignis);
    let a = w.areas.iter().position(|a| a.name == area).unwrap();
    sim.player = Player::new(a, Iso::yaw(p, yaw));
    sim.prev = sim.player;
    Bot::new(sim)
}

fn ok(b: &Bot, r: Result<(), String>) {
    if let Err(e) = r {
        panic!("{e}\nafter {:?}", &b.seen[b.seen.len().saturating_sub(8)..]);
    }
}

#[test]
fn the_exchange_can_be_finished() {
    let mut b = at("exchange-porch", v3(0.0, 0.0, 0.8), 0.0);
    let r = exchange::play(&mut b);
    ok(&b, r);
    assert!(b.seen.iter().any(|e| matches!(e, Event::Finished)), "the boat did not finish it");
    println!("finished in {:.1} minutes of play", b.ticks as f32 / 3600.0);
}

/// The player's own save, made at the gate when that was as far as it went.
#[test]
fn a_game_saved_at_the_gate_goes_on() {
    let old = serde_json::from_str(include_str!("saves/exchange-gate.json")).unwrap();
    let mut b = Bot::new(Sim::load(tower(), &old).unwrap());
    assert_eq!(b.sim.world.areas[b.sim.player.area].name, "exchange-porch");
    b.wait(0.5);
    assert!(b.sim.flags.contains(Art::Gravitas.flag()));
    let r = exchange::play(&mut b);
    ok(&b, r);
    assert!(b.seen.iter().any(|e| matches!(e, Event::Finished)), "the boat did not finish it");
}

/// The save the next floor will start from.
#[test]
fn a_game_saved_at_the_boat_still_opens() {
    let old = serde_json::from_str(include_str!("saves/exchange-boat.json")).unwrap();
    let mut b = Bot::new(Sim::load(tower(), &old).unwrap());
    b.wait(1.0);
    assert_eq!(b.sim.world.areas[b.sim.player.area].name, "above-the-exchange");
    assert!(b.sim.flags.contains(spire_sim::watch::VOICE), "the city has lost its voice again");
    assert!(b.sim.journal.iter().any(|j| j == "charter"), "the Charter is not in the journal: {:?}", b.sim.journal);
}

fn again(b: &Bot) -> Bot {
    let json = serde_json::to_string(&b.sim.save()).unwrap();
    let back = Sim::load(b.sim.world.clone(), &serde_json::from_str(&json).unwrap()).unwrap();
    assert_eq!(b.sim.digest(), back.digest(), "a saved game came back different");
    Bot::new(back)
}

/// Put down and picked up again between every two stretches of it.
#[test]
fn it_can_be_left_and_come_back_to() {
    let mut b = at("exchange-porch", v3(0.0, 0.0, 0.8), 0.0);
    for stretch in [exchange::gate, exchange::market, exchange::store, exchange::carry, exchange::custom, exchange::to_the_hall, exchange::vault, exchange::belfry] {
        let r = stretch(&mut b);
        ok(&b, r);
        b = again(&b);
    }
}

/// Which of them is which.
fn auditor(b: &Bot, id: &str) -> usize {
    b.sim.world.auditors.iter().position(|a| a.id == id).unwrap()
}

/// They look first, for a good while; then they come over; then you are at the
/// harbour, with what you had done still done.
#[test]
fn they_take_their_time_and_then_your_arm() {
    let mut b = at("custom-house", v3(-4.6, 0.0, -1.2), 0.0);
    b.sim.flags.insert("bell-1".into());
    let (mut noticed, mut coming, mut led) = (None, None, None);
    for _ in 0..60 * 40 {
        b.wait(1.0 / 60.0);
        for e in &b.seen {
            match e {
                Event::Noticed { .. } => noticed = noticed.or(Some(b.ticks)),
                Event::Coming { .. } => coming = coming.or(Some(b.ticks)),
                Event::Led => led = led.or(Some(b.ticks)),
                _ => {}
            }
        }
        if led.is_some() {
            break;
        }
    }
    let (n, c, l) = (noticed.expect("never noticed"), coming.expect("never came"), led.expect("never took an arm"));
    println!("noticed at {:.1} s, came at {:.1} s, took an arm at {:.1} s", n as f32 / 60.0, c as f32 / 60.0, l as f32 / 60.0);
    assert!(c - n > 60, "no warning: {} ticks between looking and coming", c - n);
    assert!(l - c > 30, "no time to do anything about it");
    b.wait(4.0);
    assert_eq!(b.sim.world.areas[b.sim.player.area].name, "exchange-porch");
    assert!(b.sim.player.pos.distance(v3(0.6, -0.15, 7.2)) < 1.0, "{}", b.place());
    assert!(b.sim.led.is_none() && b.flag("bell-1"));
    assert!(b.sim.journal.iter().any(|j| j == "escort-slip"));
}

/// A note sends them back to the books, and the time it buys is enough to leave.
#[test]
fn a_note_puts_them_off() {
    let mut b = at("custom-house", v3(-4.6, 0.0, -1.2), 0.0);
    let r = b.walk(v3(-4.6, 0.0, -1.2), 0.0, 0.0, |_| false).or(Ok::<(), String>(()));
    ok(&b, r);
    let i = auditor(&b, "aisle");
    for _ in 0..60 * 20 {
        b.wait(1.0 / 60.0);
        if b.sim.watchers.iter().enumerate().any(|(k, w)| b.sim.world.auditors[k].area == b.sim.player.area && matches!(w.mood, Mood::Coming(_))) {
            break;
        }
    }
    let r = b.look_at(b.sim.watchers[i].eyes()).and_then(|_| b.sing());
    ok(&b, r);
    assert!(b.seen.iter().any(|e| matches!(e, Event::Lulled { .. })), "it was not put off: {:?}", b.sim.watchers[i].mood);
    let r = b.path(&[v3(-5.2, 0.0, -5.0), v3(-8.6, 0.0, -5.0), v3(-9.2, 0.0, -2.0)]);
    ok(&b, r);
    b.wait(3.0);
    assert!(b.sim.led.is_none() && !b.seen.iter().any(|e| matches!(e, Event::Led)));
}

/// There is not a sound anywhere in the city until it has its voice back, and
/// after that there is.
#[test]
fn nothing_makes_a_sound() {
    for (area, p) in [("exchange-porch", v3(0.0, -0.1, 7.5)), ("exchange-porch", v3(2.0, -3.3, 60.0)), ("exchange-porch", v3(4.0, -3.3, 124.0)), ("bonded-store", v3(0.0, 0.0, -6.0)), ("bonded-store", v3(0.0, 4.4, -4.3)), ("custom-house", v3(-9.2, 0.0, -3.0)), ("custom-house", v3(8.0, 0.0, -3.0)), ("exchange-hall", v3(0.0, 0.0, -3.0)), ("exchange-hall", v3(0.0, 0.0, -15.0))] {
        let mut b = at(area, p, 0.0);
        assert!(b.sim.hush() > 0.99, "{area} at {p}: {}", b.sim.hush());
        b.sim.flags.insert(spire_sim::watch::VOICE.into());
        assert_eq!(b.sim.hush(), 0.0);
    }
    let b = at("exchange-porch", v3(0.0, 0.0, 0.5), 0.0);
    assert_eq!(b.sim.hush(), 0.0, "indoors, on the Lodging's side of the gate, things may still be heard");
    let b = at("above-the-exchange", v3(0.0, 0.0, 0.5), 0.0);
    assert_eq!(b.sim.hush(), 0.0, "above the sea there is weather");
}
