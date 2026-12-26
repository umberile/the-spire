//! Learn to throw fire, light three braziers, and open the Warm Gate.
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::Art;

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
