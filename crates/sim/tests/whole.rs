//! The whole of what there is, in one sitting: from the pass, with nothing in
//! your hands, to the bottom of the second city.
use spire_sim::bot::Bot;
use spire_sim::places;
use spire_sim::sim::{Event, Sim};
use std::sync::Arc;

mod scripts;

#[test]
fn it_can_be_played_from_one_end_to_the_other() {
    let mut b = Bot::new(Sim::new(Arc::new(places::tower())));
    if let Err(e) = scripts::whole(&mut b) {
        panic!("{e}\nafter {:?}", &b.seen[b.seen.len().saturating_sub(6)..]);
    }
    assert!(b.seen.iter().any(|e| matches!(e, Event::Finished)), "not at the end of the street");
    assert_eq!(b.rescued(), 0, "whoever knows the way had to be put back on it");
    println!("finished in {:.0} minutes of play", b.ticks as f32 / 3600.0);
    // Not a check: how fast this machine is, is not the game's doing.
    for (a, (n, all, worst, at)) in b.sim.world.areas.iter().zip(&b.took).filter(|x| x.1.0 > 0) {
        println!("{:>20}: {:.1} minutes, {:.2} ms a tick, {worst:.1} at most, at {at:.1}", a.name, *n as f32 / 3600.0, all / *n as f32);
    }
    let json = serde_json::to_string(&b.sim.save()).unwrap();
    // For the next floor to start from: SPIRE_SAVE=$PWD/crates/sim/tests/saves/next.json
    if let Some(to) = std::env::var_os("SPIRE_SAVE") {
        std::fs::write(to, &json).unwrap();
    }
    let back = Sim::load(b.sim.world.clone(), &serde_json::from_str(&json).unwrap()).unwrap();
    assert_eq!(b.sim.digest(), back.digest(), "a saved game came back different");
}
