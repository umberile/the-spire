//! From the pass to the porter's desk, and through the doors behind it.
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::Iso;
use spire_sim::places::approach::axis;
use spire_sim::sim::Event;

/// Along the middle of the road from wherever this is to `z`.
pub fn road(b: &mut Bot, z: f32) -> Result<(), String> {
    loop {
        let at = b.sim.player.pos.z;
        let left = z - at;
        if left.abs() < 0.6 {
            return Ok(());
        }
        let to = at + left.clamp(-10.0, 10.0);
        b.walk_to(v3(axis(to), 0.0, to), 0.5)?;
    }
}
/// To a point beside the road.
fn off(b: &mut Bot, u: f32, z: f32) -> Result<(), String> {
    b.walk_to(v3(axis(z) + u, 0.0, z), 0.3)
}
fn beside(b: &mut Bot, id: &str) -> Result<(), String> {
    let z = b.sim.world.areas[0].interacts.iter().find(|i| i.id == id).unwrap().pos.z;
    road(b, z + 1.4)?;
    b.use_thing(id)?;
    b.wait(0.4);
    road(b, z)
}

pub fn play(b: &mut Bot) -> Result<(), String> {
    b.wait(1.0);
    b.sprint = true;
    beside(b, "milestone")?;
    beside(b, "milestone-2")?;
    for id in ["grave-isolt", "grave-tarrant", "grave-anse", "grave-carrow", "grave-sea", "grave-jory", "grave-pellow", "grave-t"] {
        beside(b, id)?;
    }
    // Between the head and the shoulders of the fallen one.
    road(b, 215.0)?;
    off(b, 5.0, 209.0)?;
    b.sprint = false;
    b.use_thing("plinth").or_else(|_| {
        off(b, 18.0, 206.0)?;
        b.use_thing("plinth")
    })?;
    // In under the sleeve on hands and knees.
    off(b, 5.0, 205.0)?;
    off(b, 4.6, 196.0)?;
    b.crouch = true;
    off(b, 8.2, 196.0)?;
    b.use_thing("odile")?;
    b.wait(0.4);
    off(b, 4.6, 196.0)?;
    b.crouch = false;
    b.wait(0.4);
    b.sprint = true;
    // The camps.
    road(b, 118.0)?;
    off(b, -7.0, 118.0)?;
    b.sprint = false;
    b.use_thing("prior")?;
    b.use_thing("novice")?;
    off(b, -18.4, 118.4)?;
    b.use_thing("lorn")?;
    b.use_thing("rule")?;
    // Take their candle up to the chapel.
    let c = b.body("candle");
    let at = b.sim.bodies[c].pos;
    b.walk_to(v3(at.x - 0.1, 0.0, at.z - 1.35), 0.2)?;
    b.lift("candle")?;
    off(b, -9.0, 119.0)?;
    off(b, -9.0, 140.0)?;
    let here = Iso::yaw(v3(axis(165.0) - 46.0, 0.0, 165.0), std::f32::consts::FRAC_PI_2);
    b.walk_to(here.point(v3(0.0, 0.0, 14.0)), 0.3)?;
    b.walk_to(here.point(v3(0.0, 0.0, 6.5)), 0.2)?;
    b.walk_to(here.point(v3(0.0, 0.0, -5.6)), 0.2)?;
    for i in 0..3 {
        b.kindle(&format!("altar-{i}"))?;
        b.wait(0.2);
    }
    b.wait(1.0);
    if !b.sim.flags.contains("chapel-lit") {
        return Err("three lit candles, and no window".into());
    }
    b.walk_to(here.point(v3(2.95, 0.0, -5.6)), 0.15)?;
    b.walk_to(here.point(v3(2.75, 0.0, -10.9)), 0.15)?;
    if b.sim.held.is_none() {
        return Err(format!("the candle is at {:.2}, not in the hand, at {}", b.sim.bodies[c].pos, b.place()));
    }
    b.use_thing("sexton")?;
    b.wait(0.4);
    b.walk_to(here.point(v3(2.95, 0.0, -10.4)), 0.15)?;
    b.walk_to(here.point(v3(2.95, 0.0, -5.6)), 0.15)?;
    b.walk_to(here.point(v3(0.0, 0.0, -4.0)), 0.2)?;
    b.walk_to(here.point(v3(-0.9, 0.0, 6.4)), 0.2)?;
    b.use_thing("bell")?;
    b.use_thing("bell-ring")?;
    if !b.seen.iter().any(|e| matches!(e, Event::Bell { .. })) {
        return Err("the bell did not ring".into());
    }
    b.walk_to(here.point(v3(0.0, 0.0, 7.0)), 0.2)?;
    b.walk_to(here.point(v3(0.0, 0.0, 14.0)), 0.3)?;
    off(b, -9.0, 140.0)?;
    road(b, 128.0)?;
    // The Ashen.
    off(b, 9.0, 119.8)?;
    b.use_thing("marrable")?;
    off(b, 14.6, 119.4)?;
    b.use_thing("wages")?;
    b.use_thing("sitter")?;
    off(b, 16.8, 115.4)?;
    b.use_thing("counter")?;
    off(b, 9.0, 112.0)?;
    beside(b, "milestone-3")?;
    b.sprint = true;
    road(b, 56.0)?;
    b.walk_to(v3(0.0, 0.0, 38.0), 0.4)?;
    b.walk_to(v3(3.0, 0.0, 14.0), 0.4)?;
    b.sprint = false;
    b.use_thing("petition")?;
    b.walk_to(v3(0.0, 0.0, 6.0), 0.4)?;
    b.go_through("door")?;
    b.walk_to(v3(0.0, 0.0, -9.0), 0.4)?;
    b.use_thing("keys")?;
    b.use_thing("bed")?;
    b.use_thing("inner-doors")?;
    b.use_thing("register")?;
    b.wait(0.5);
    for d in ["milestone", "milestone-2", "milestone-3", "plinth", "odile", "rule", "sexton", "bell", "wages", "petition", "register"] {
        if !b.read(d) {
            return Err(format!("{d} was never read"));
        }
    }
    b.use_thing("inner-doors-open")?;
    b.wait(4.0);
    b.go_through("vestibule")?;
    Ok(())
}
