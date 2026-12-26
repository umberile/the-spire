//! Milestone 2, played by a scripted player: learn to throw fire, light three
//! braziers and walk out through the Warm Gate.
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::Art;
use spire_sim::places;
use spire_sim::sim::Sim;
use std::sync::Arc;

pub fn play(b: &mut Bot) -> Result<(), String> {
    b.walk_to(v3(0.2, 0.0, -7.6), 0.3)?;
    b.walk_to(v3(0.0, 0.0, -12.6), 0.3)?;
    b.use_thing("statue")?;
    b.walk_to(v3(0.6, 0.0, -9.0), 0.3)?;
    b.learn("primer-ignis", "ring-ignis", Art::Ignis)?;
    // The one in plain sight.
    b.walk_to(v3(3.8, 0.0, -14.0), 0.3)?;
    b.walk_to(v3(3.8, 0.0, -25.5), 0.3)?;
    let at = b.sim.wick_pos(b.wick("warm-near")).1;
    b.burn(at)?;
    b.need("warm:near")?;
    b.use_thing("warm-gate")?;
    // The one overhead, by way of the cord.
    b.walk_to(v3(-1.4, 0.0, -29.0), 0.3)?;
    b.walk_to(v3(-2.6, 0.0, -24.6), 0.3)?;
    let at = b.sim.wick_pos(b.wick("cord-2")).1;
    b.burn(at)?;
    b.wait(14.0);
    b.need("warm:high")?;
    // Behind the blue hanging.
    b.walk_to(v3(-6.2, 0.0, -24.5), 0.3)?;
    b.use_thing("tapestry-4")?;
    b.walk_to(v3(-5.6, 0.0, -24.5), 0.3)?;
    b.burn(v3(-9.8, 1.8, -24.5))?;
    b.wait(8.0);
    b.need("burnt:tapestry-4")?;
    b.go_through("cloakroom")?;
    let w = b.sim.world.clone();
    let path = &w.areas[b.sim.player.area].openings.iter().find(|o| o.name == "between the coats").unwrap().path;
    for p in &path[1..] {
        b.walk_to(*p, 0.25)?;
    }
    let at = b.sim.wick_pos(b.wick("warm-dark")).1;
    b.burn(at)?;
    b.need("warm:dark")?;
    b.use_thing("property-book")?;
    b.wait(1.0);
    b.use_thing("small-boots")?;
    b.need("warm-gate")?;
    for p in path[1..].iter().rev() {
        b.walk_to(*p, 0.25)?;
    }
    b.go_through("in")?;
    b.walk_to(v3(-7.6, 0.0, -24.5), 0.3)?;
    b.walk_to(v3(0.0, 0.0, -24.5), 0.3)?;
    b.walk_to(v3(0.0, 0.0, -32.0), 0.3)?;
    Ok(())
}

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
