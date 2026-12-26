//! Milestone 3, played by a scripted player with the real controls: light six
//! lamps, load a plate, find a voice, and send a beam the length of a library.
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::{Art, Iso};
use spire_sim::places::{self, library as lib};
use spire_sim::player::Player;
use spire_sim::sim::Sim;
use std::sync::Arc;

mod scripts;
use scripts::wing::{play, stair};

#[test]
fn the_wing_can_be_finished() {
    let w = Arc::new(places::tower());
    let mut sim = Sim::new(w.clone());
    let a = w.areas.iter().position(|a| a.name == "library").unwrap();
    sim.flags.insert(Art::Ignis.flag().into());
    sim.chosen = Some(Art::Ignis);
    sim.player = Player::new(a, w.areas[a].spawn);
    sim.prev = sim.player;
    let mut b = Bot::new(sim);
    if let Err(e) = play(&mut b) {
        panic!("{e}\nafter {:?}", &b.seen[b.seen.len().saturating_sub(6)..]);
    }
}

#[test]
fn the_corner_stair_goes_both_ways() {
    let w = Arc::new(places::by_name("library").unwrap());
    let mut b = Bot::new(Sim::new(w));
    b.sim.player = Player::new(0, Iso::yaw(v3(8.45, lib::GY + 0.02, -40.2), 0.0));
    b.sim.prev = b.sim.player;
    b.wait(0.3);
    stair(&mut b, false).unwrap();
    stair(&mut b, true).unwrap();
}
