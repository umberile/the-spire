//! Milestone 1, walked from the pass to the porter's desk by a scripted
//! player with a keyboard and a mouse and nothing else.
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::Iso;
use spire_sim::places::approach::{self, axis};
use spire_sim::sim::{Event, Sim};
use std::sync::Arc;

/// Along the middle of the road from wherever this is to `z`.
fn road(b: &mut Bot, z: f32) -> Result<(), String> {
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

fn play() -> Result<Bot, String> {
    let mut b = Bot::new(Sim::new(Arc::new(approach::build())));
    b.wait(1.0);
    b.sprint = true;
    beside(&mut b, "milestone")?;
    beside(&mut b, "milestone-2")?;
    for id in ["grave-isolt", "grave-tarrant", "grave-anse", "grave-carrow", "grave-sea", "grave-jory", "grave-pellow", "grave-t"] {
        beside(&mut b, id)?;
    }
    // Between the head and the shoulders of the fallen one.
    road(&mut b, 215.0)?;
    off(&mut b, 5.0, 209.0)?;
    b.sprint = false;
    b.use_thing("plinth").or_else(|_| {
        off(&mut b, 18.0, 206.0)?;
        b.use_thing("plinth")
    })?;
    // In under the sleeve on hands and knees.
    off(&mut b, 5.0, 205.0)?;
    off(&mut b, 4.6, 196.0)?;
    b.crouch = true;
    off(&mut b, 8.2, 196.0)?;
    b.use_thing("odile")?;
    b.wait(0.4);
    off(&mut b, 4.6, 196.0)?;
    b.crouch = false;
    b.wait(0.4);
    b.sprint = true;
    // The camps.
    road(&mut b, 118.0)?;
    off(&mut b, -7.0, 118.0)?;
    b.sprint = false;
    b.use_thing("prior")?;
    b.use_thing("novice")?;
    off(&mut b, -18.4, 118.4)?;
    b.use_thing("lorn")?;
    b.use_thing("rule")?;
    // Take their candle up to the chapel.
    let c = b.body("candle");
    let at = b.sim.bodies[c].pos;
    b.walk_to(v3(at.x - 0.1, 0.0, at.z - 1.35), 0.2)?;
    b.lift("candle")?;
    off(&mut b, -9.0, 119.0)?;
    off(&mut b, -9.0, 140.0)?;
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
    off(&mut b, -9.0, 140.0)?;
    road(&mut b, 128.0)?;
    // The Ashen.
    off(&mut b, 9.0, 119.8)?;
    b.use_thing("marrable")?;
    off(&mut b, 14.6, 119.4)?;
    b.use_thing("wages")?;
    b.use_thing("sitter")?;
    off(&mut b, 16.8, 115.4)?;
    b.use_thing("counter")?;
    off(&mut b, 9.0, 112.0)?;
    beside(&mut b, "milestone-3")?;
    b.sprint = true;
    road(&mut b, 56.0)?;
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
    if !b.seen.iter().any(|e| matches!(e, Event::Finished)) {
        return Err("nothing says the walk is over".into());
    }
    Ok(b)
}

#[test]
fn the_approach_can_be_finished() {
    let a = play().unwrap_or_else(|e| panic!("{e}"));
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
