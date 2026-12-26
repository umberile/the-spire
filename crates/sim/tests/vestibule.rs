//! Milestone 2, played by a scripted player: learn to throw fire, light three
//! braziers and walk out through the Warm Gate.
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::Art;
use spire_sim::places;
use spire_sim::sim::Sim;
use std::sync::Arc;

mod scripts;
use scripts::vestibule::play;

#[test]
fn the_vestibule_can_be_finished() {
    let mut b = Bot::new(Sim::new(Arc::new(places::by_name("vestibule").unwrap())));
    b.wait(1.0);
    play(&mut b).unwrap_or_else(|e| panic!("{e}"));
    b.walk_to(v3(0.0, 0.0, -36.2), 0.3).unwrap();
    println!("finished in {:.0} seconds of play", b.ticks as f32 / 60.0);
    let json = serde_json::to_string(&b.sim.save()).unwrap();
    let back = Sim::load(b.sim.world.clone(), &serde_json::from_str(&json).unwrap()).unwrap();
    assert_eq!(b.sim.digest(), back.digest(), "a saved game came back different");
}

/// Fire thrown at the high bowl from the floor must not light it: that would
/// make the cord pointless.
#[test]
fn the_high_bowl_needs_the_cord() {
    let w = Arc::new(places::by_name("vestibule").unwrap());
    let mut b = Bot::new(Sim::new(w));
    b.sim.flags.insert("art:ignis".into());
    if !b.sim.knows(Art::Ignis) {
        b.sim.flags.insert(Art::Ignis.flag().into());
    }
    b.wait(0.5);
    let bowl = b.sim.wick_pos(b.wick("warm-high")).1;
    for (x, z) in [(0.0f32, -24.0f32), (1.2, -27.3), (4.3, -24.5), (-3.2, -22.5), (0.4, -31.0)] {
        b.sim.player = spire_sim::player::Player::new(0, spire_sim::level::Iso::yaw(v3(x, 0.05, z), 0.0));
        b.sim.prev = b.sim.player;
        b.wait(0.3);
        for up in [0.0f32, 0.5, 1.0, 1.6, 2.4] {
            b.burn(bowl + v3(0.0, up, 0.0)).unwrap();
            b.wait(1.0);
        }
        assert!(!b.flag("warm:high"), "lit from {x}, {z}");
    }
}
