//! One clearing of the Felling, played by a scripted player with the real
//! controls.
use spire_sim::bot::Bot;
use spire_sim::places;
use spire_sim::sim::{Event, Sim};
use std::sync::Arc;

mod scripts;
use scripts::felling;

fn start() -> Bot {
    Bot::new(Sim::new(Arc::new(places::by_name("felling").unwrap())))
}
fn ok(b: &Bot, what: &str, r: Result<(), String>) {
    if let Err(e) = r {
        panic!("{what}: {e}\nafter {:?}", &b.seen[b.seen.len().saturating_sub(8)..]);
    }
    assert_eq!(b.rescued(), 0, "{what}: somebody had to be put back");
    println!("{what}: {:.1} minutes", b.ticks as f32 / 3600.0);
}

#[test]
fn the_clearing_can_be_finished() {
    let mut b = start();
    for (what, f) in [("lane", felling::lane as fn(&mut Bot) -> _), ("bridge", felling::bridge), ("gap", felling::gap), ("ride", felling::ride), ("seat", felling::seat)] {
        let r = f(&mut b);
        ok(&b, what, r);
    }
    assert!(b.seen.iter().any(|e| matches!(e, Event::Finished)), "nothing said that it was over");
}
