//! Milestone 1, walked from the pass to the porter's desk by a scripted
//! player with a keyboard and a mouse and nothing else.
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::places::{self, approach};
use spire_sim::sim::Sim;
use std::sync::Arc;

mod scripts;
use scripts::approach::{play, road};

#[test]
fn the_approach_can_be_finished() {
    let mut a = Bot::new(Sim::new(Arc::new(places::tower())));
    play(&mut a).unwrap_or_else(|e| panic!("{e}"));
    println!("finished in {:.0} seconds of play", a.ticks as f32 / 60.0);
    let json = serde_json::to_string(&a.sim.save()).unwrap();
    let back = Sim::load(a.sim.world.clone(), &serde_json::from_str(&json).unwrap()).unwrap();
    assert_eq!(a.sim.digest(), back.digest(), "a saved game came back different");
}

/// Straight down the road without touching anything, which is how plenty of
/// people will play it.
#[test]
fn the_door_can_be_reached_without_reading_anything() {
    let mut b = Bot::new(Sim::new(Arc::new(approach::build())));
    b.sprint = true;
    road(&mut b, 56.0).unwrap();
    b.walk_to(v3(0.0, 0.0, 38.0), 0.4).unwrap();
    b.go_through("door").unwrap();
    println!("walked in {:.0} seconds", b.ticks as f32 / 60.0);
}
