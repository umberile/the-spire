//! Milestone 6, played by a scripted player with the real controls: the
//! Drowned Exchange, from its gate to the boat.
use spire_sim::bot::Bot;
use spire_sim::level::{Art, Iso};
use spire_sim::places;
use spire_sim::player::Player;
use spire_sim::geo::v3;
use spire_sim::sim::{Event, Sim};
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
