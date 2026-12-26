//! The whole of what there is, in one sitting: from the pass, with nothing in
//! your hands, to the only door on the First Landing.
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::places;
use spire_sim::sim::{Event, Sim};
use std::sync::Arc;

mod scripts;
use scripts::{approach, ascent, vestibule, wing};

fn play(b: &mut Bot) -> Result<(), String> {
    approach::play(b)?;
    // The chapel's candle has come all this way in the hand. Leave it here.
    b.walk_to(v3(1.6, 0.0, -2.4), 0.3)?;
    b.look_at(v3(1.6, 0.0, -4.4))?;
    b.press_use();
    b.wait(1.0);
    vestibule::play(b)?;
    b.go_through("warm gate")?;
    wing::play(b)?;
    b.go_through("great door")?;
    ascent::wake(b)?;
    ascent::into_the_car(b)?;
    ascent::ride(b, true)?;
    ascent::arrive(b)
}

#[test]
fn it_can_be_played_from_one_end_to_the_other() {
    let mut b = Bot::new(Sim::new(Arc::new(places::tower())));
    if let Err(e) = play(&mut b) {
        panic!("{e}\nafter {:?}", &b.seen[b.seen.len().saturating_sub(6)..]);
    }
    assert!(b.seen.iter().any(|e| matches!(e, Event::Finished)), "the last door did not finish it");
    println!("finished in {:.0} minutes of play", b.ticks as f32 / 3600.0);
    let json = serde_json::to_string(&b.sim.save()).unwrap();
    let back = Sim::load(b.sim.world.clone(), &serde_json::from_str(&json).unwrap()).unwrap();
    assert_eq!(b.sim.digest(), back.digest(), "a saved game came back different");
}
