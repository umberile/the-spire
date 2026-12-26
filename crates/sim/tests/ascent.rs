//! Milestone 4, played by a scripted player with the real controls: three
//! fires, three stones and one voice, then the ride, the landing, and back.
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::Art;
use spire_sim::places::chamber::{C, DECK, TOP};
use spire_sim::places;
use spire_sim::player::Player;
use spire_sim::sim::Sim;
use spire_sim::world::World;
use std::sync::{Arc, OnceLock};

mod scripts;
use scripts::ascent::{area, arrive, into_the_car, ride, wake};

fn start() -> Bot {
    // Built once and shared: it is big.
    static TOWER: OnceLock<Arc<World>> = OnceLock::new();
    let w = TOWER.get_or_init(|| Arc::new(places::tower())).clone();
    let mut sim = Sim::new(w.clone());
    let a = w.areas.iter().position(|a| a.name == "chamber").unwrap();
    for art in [Art::Ignis, Art::Manus, Art::Vox] {
        sim.flags.insert(art.flag().into());
    }
    sim.chosen = Some(Art::Ignis);
    sim.player = Player::new(a, w.areas[a].spawn);
    sim.prev = sim.player;
    Bot::new(sim)
}

fn or_say<T>(b: &Bot, r: Result<T, String>) -> T {
    r.unwrap_or_else(|e| panic!("{e}\nafter {:?}", &b.seen[b.seen.len().saturating_sub(6)..]))
}

#[test]
fn the_engine_can_be_woken_and_ridden_both_ways() {
    let mut b = start();
    let r = wake(&mut b);
    or_say(&b, r);
    let r = into_the_car(&mut b);
    or_say(&b, r);
    let up = ride(&mut b, true);
    let up = or_say(&b, up);
    assert_eq!(up, ["chamber", "shaft", "stars", "landing"], "the way up");
    // Every light in the corridor has gone out behind the car.
    for (i, k) in b.sim.world.clone().wicks.iter().enumerate().filter(|(_, k)| k.id.starts_with("corridor-")) {
        assert!(!b.sim.wicks[i].lit, "{} is still lit", k.id);
    }
    let r = arrive(&mut b);
    or_say(&b, r);
    let r = b.walk_to(v3(0.0, TOP, -8.6), 0.3).and_then(|_| b.walk_to(C + v3(0.0, TOP + DECK, 0.3), 0.25));
    or_say(&b, r);
    let down = ride(&mut b, false);
    let down = or_say(&b, down);
    assert_eq!(down, ["landing", "stars", "shaft", "chamber"], "the way down");
    let r = b.walk_to(v3(0.0, 0.0, -8.2), 0.3);
    or_say(&b, r);
    assert_eq!(area(&b), "chamber");
}

/// Sent up empty, it can be called down again: nobody is ever left behind.
#[test]
fn it_comes_when_it_is_called() {
    let mut b = start();
    let r = wake(&mut b).and_then(|_| b.walk_to(v3(3.4, 0.0, -9.6), 0.3)).and_then(|_| b.walk_to(v3(3.4, 0.0, -14.4), 0.3)).and_then(|_| b.walk_to(v3(0.4, 0.0, -14.9), 0.3));
    or_say(&b, r);
    let k = b.sim.world.part("car-0").unwrap();
    let r = b.choose(Art::Vox).and_then(|_| b.sing());
    or_say(&b, r);
    b.wait(80.0);
    assert_eq!(b.sim.parts[k].x, 1.0, "it went without the traveller");
    let r = b.sing();
    or_say(&b, r);
    b.wait(80.0);
    assert_eq!(b.sim.parts[k].x, 0.0, "and came back");
    let r = b.walk_to(v3(3.4, 0.0, -14.4), 0.3).and_then(|_| b.walk_to(v3(3.4, 0.0, -8.0), 0.3)).and_then(|_| into_the_car(&mut b));
    or_say(&b, r);
}

/// The horn wants the other two first.
#[test]
fn it_will_not_go_before_it_is_ready() {
    let mut b = start();
    or_say(&b, Ok(()));
    let r = b.walk_to(v3(0.0, 0.0, -8.6), 0.3).and_then(|_| b.choose(Art::Vox)).and_then(|_| b.look_at(C + v3(0.0, 1.4, -1.0))).and_then(|_| b.sing());
    or_say(&b, r);
    b.wait(3.0);
    assert!(!b.flag("ascend") && !b.flag("engine"));
    let k = b.sim.world.part("car-0").unwrap();
    assert_eq!(b.sim.parts[k].x, 0.0);
}

/// Leaving in the middle of the ride, and coming back to it.
#[test]
fn a_ride_can_be_saved_half_way() {
    let mut b = start();
    let r = wake(&mut b).and_then(|_| into_the_car(&mut b)).and_then(|_| b.choose(Art::Vox)).and_then(|_| b.sing());
    or_say(&b, r);
    for secs in [9.0, 15.0, 22.0, 12.0] {
        b.wait(secs);
        let at = b.sim.player.pos;
        let bytes = b.sim.save();
        b.sim = Sim::load(b.sim.world.clone(), &bytes).unwrap();
        b.wait(0.2);
        assert!((b.sim.player.pos - at).length() < 2.5, "{at} became {}", b.sim.player.pos);
        assert!((b.sim.player.pos - C).with_y(0.0).length() < 1.7, "no longer in the car: {}", b.place());
    }
    b.wait(20.0);
    assert!((b.sim.player.pos.y - TOP - DECK).abs() < 0.05, "{}", b.place());
    assert_eq!(area(&b), "landing");
}
