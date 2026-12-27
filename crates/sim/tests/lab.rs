//! Milestone 0, played from start to finish with nobody watching.
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::glam::Vec3;
use spire_sim::places::lab;
use spire_sim::sim::Sim;
use std::sync::Arc;

fn play() -> Result<Bot, String> {
    let mut b = Bot::new(Sim::new(Arc::new(lab::build())));
    b.wait(1.0);
    // The crates settle where they were stacked.
    for id in ["crate-1", "crate-2", "crate-3"] {
        let i = b.body(id);
        let d = b.sim.world.bodies[i].pose.p.distance(b.sim.bodies[i].pos);
        if d > 0.08 {
            return Err(format!("{id} moved {d:.3} m on its own"));
        }
    }
    // Take the lit candle and light the stand, then the cell.
    b.walk_to(v3(3.6, 0.0, 2.6), 0.2)?;
    b.lift("candle")?;
    b.walk_to(v3(-2.9, 0.0, 3.6), 0.2)?;
    b.kindle("stand")?;
    b.walk_to(v3(-1.5, 0.0, 3.6), 0.15)?;
    b.walk_to(v3(-1.5, 0.0, 7.0), 0.15)?;
    b.kindle("cell-0")?;
    b.kindle("cell-1")?;
    b.press_use(); // set the candle down
    b.wait(1.5);
    if b.sim.held.is_some() {
        return Err("the candle would not be put down".into());
    }
    b.use_thing("cell-plaque")?;
    // Carry a crate into the other place.
    b.walk_to(v3(-1.5, 0.0, 3.8), 0.15)?;
    b.walk_to(v3(2.2, 0.0, 2.2), 0.2)?;
    b.lift("crate-3")?;
    b.walk_to(v3(1.6, 0.0, 2.4), 0.2)?;
    b.go_through("arch")?;
    let c = b.body("crate-3");
    b.wait(0.5);
    if b.sim.held.is_none() || b.sim.bodies[c].area != 1 {
        return Err(format!("the crate did not come through: area {} held {:?}", b.sim.bodies[c].area, b.sim.held));
    }
    b.press_throw();
    b.wait(2.5);
    if b.sim.bodies[c].pos.y > 0.4 || b.sim.bodies[c].area != 1 {
        return Err(format!("the crate landed oddly at {:.2}", b.sim.bodies[c].pos));
    }
    b.walk_to(v3(1.8, 0.0, 4.6), 0.3)?;
    b.walk_to(v3(0.0, 0.0, 3.4), 0.3)?;
    b.go_through("gate")?;
    // From the first room, cast through the doorway into the second.
    let w = b.sim.world.clone();
    let arch = w.areas[0].portals[0].clone();
    b.walk_to(arch.pose.point(v3(0.0, 0.0, 2.6)), 0.15)?;
    let target = b.wick("court");
    let seen = arch.xf.inv().point(w.wicks[target].pos + Vec3::Y * 0.05);
    b.look_at(seen)?;
    for k in 0..5 {
        b.look_at(seen + Vec3::Y * 0.12 * k as f32)?;
        b.press_cast();
        b.wait(1.4);
        if b.sim.wicks[target].lit {
            break;
        }
    }
    if !b.sim.wicks[target].lit {
        return Err("no ember thrown through the doorway lit the brazier beyond".into());
    }
    // Up the wall and onto the ceiling.
    b.walk_to(v3(-2.0, 0.0, 0.8), 0.2)?;
    b.walk_to(v3(-2.6, 0.0, lab::STRIP_Z), 0.15)?;
    b.walk(v3(-60.0, 0.0, lab::STRIP_Z), 0.1, 6.0, |s| s.player.up().x > 0.95)?;
    let high = v3(-7.0, 60.0, lab::STRIP_Z);
    b.walk(high, 0.1, 8.0, |s| s.player.up().y < -0.99)?;
    b.walk_to(v3(-1.6, lab::H, lab::STRIP_Z), 0.2)?;
    b.walk_to(v3(2.0, lab::H, 1.2), 0.2)?;
    if b.sim.player.up().y > -0.99 || (b.sim.player.pos.y - lab::H).abs() > 0.05 || !b.sim.player.grounded {
        return Err(format!("not standing on the ceiling: {}", b.place()));
    }
    b.use_thing("ceiling-note")?;
    if !b.read("lab-ceiling") || !b.read("lab-plaque") {
        return Err("the notes were not read".into());
    }
    Ok(b)
}

#[test]
fn the_test_room_can_be_finished() {
    let a = play().unwrap_or_else(|e| panic!("{e}"));
    println!("finished in {:.0} seconds of play", a.ticks as f32 / 60.0);
    // Exactly the same again.
    let b = play().unwrap();
    assert_eq!(a.sim.digest(), b.sim.digest(), "two identical runs ended differently");
    // Saving and loading changes nothing.
    let json = serde_json::to_string(&a.sim.save()).unwrap();
    let back = Sim::load(a.sim.world.clone(), &serde_json::from_str(&json).unwrap()).unwrap();
    assert_eq!(a.sim.digest(), back.digest(), "a saved game came back different");
    assert_eq!(a.sim.journal, back.journal);
}

#[test]
fn a_slate_wall_becomes_the_floor_and_stops_being_it() {
    let mut b = Bot::new(Sim::new(Arc::new(lab::build())));
    b.wait(0.5);
    b.sim.flags.insert("knows:gravitas".into());
    b.walk_to(v3(-1.0, 0.0, 1.0), 0.2).unwrap();
    // A wall with nothing in it says so, and nothing else happens.
    b.choose(spire_sim::level::Art::Gravitas).unwrap();
    b.look_at(v3(-6.9, 1.6, 2.6)).unwrap();
    b.press_cast();
    assert!(b.sim.player.up().y > 0.999, "a plain wall answered");
    // The slate half way up the wall. The view must not jump as it turns.
    let at = v3(-6.98, 2.4, lab::STRIP_Z);
    b.look_at(at).unwrap();
    let before = b.sim.player.eye();
    b.press_cast();
    let p = b.sim.player;
    assert!(p.up().x > 0.99, "the wall did not become the floor: {}", b.place());
    let (turn, off) = p.behind();
    assert!((p.eye() + off).distance(before) < 0.25, "the view jumped {:.2} m", (p.eye() + off).distance(before));
    let gaze = turn * p.look_rot() * Vec3::NEG_Z;
    assert!(gaze.dot((at - before).normalize()) > 0.99, "the view swung to {gaze:.2}");
    b.land().unwrap();
    assert!(b.sim.player.pos.x < -6.8, "landed at {}", b.place());
    // Still looking more or less at the plate, not over a shoulder.
    // Walking about on a wall is walking, and jumping comes back to it.
    b.walk_to(v3(-7.0, 1.6, 1.5), 0.2).unwrap();
    b.tick(spire_sim::player::Input { jump: true, ..Default::default() });
    b.wait(1.2);
    assert!(b.sim.player.grounded && b.sim.player.up().x > 0.99);
    b.upright().unwrap();
    assert!(b.sim.player.pos.y < 0.05, "did not come down: {}", b.place());
    // From here to the ceiling and home again.
    b.walk_to(v3(-0.5, 0.0, -0.6), 0.2).unwrap();
    b.plumb(v3(-3.0, lab::H, lab::STRIP_Z)).unwrap();
    assert!(b.sim.player.up().y < -0.99 && b.sim.player.pos.y > lab::H - 0.1, "{}", b.place());
    b.upright().unwrap();
}
