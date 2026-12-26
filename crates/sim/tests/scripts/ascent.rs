//! Three fires, three stones and one voice, then the ride and the landing.
use glam::Vec3;
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::Art;
use spire_sim::places::chamber::{plate_at, C, DECK, FIRE_IDS, RIDE, STONE_IDS, TOP};
use spire_sim::places::landing;

pub fn area(b: &Bot) -> String {
    b.sim.world.areas[b.sim.player.area].name.to_string()
}

/// Wakes the engine from just inside the great door.
pub fn wake(b: &mut Bot) -> Result<(), String> {
    b.walk_to(v3(0.0, 0.0, -4.2), 0.3)?;
    if b.flag("engine") {
        return Err("the engine was running already".into());
    }
    // The horn takes no notice yet.
    b.choose(Art::Ignis)?;
    for (i, id) in FIRE_IDS.into_iter().enumerate() {
        let at = b.sim.wick_pos(b.wick(id)).1;
        // Somewhere with a clear view of it.
        let from = [v3(-3.4, 0.0, -8.0), v3(3.6, 0.0, -9.5), v3(3.0, 0.0, -17.0)][i];
        b.walk_to(from, 0.3)?;
        b.burn(at)?;
        b.wait(1.0);
        b.need(["fire-1", "fire-2", "fire-3"][i])?;
    }
    b.choose(Art::Manus)?;
    for (i, id) in STONE_IDS.into_iter().enumerate() {
        let from = [v3(4.0, 0.0, -6.6), v3(4.4, 0.0, -14.4), v3(-4.6, 0.0, -9.5)][i];
        if i == 2 {
            // Round the front of the railing.
            b.walk_to(v3(4.4, 0.0, -7.6), 0.3)?;
            b.walk_to(v3(-3.6, 0.0, -7.4), 0.3)?;
        }
        b.walk_to(from, 0.3)?;
        b.move_to(id, plate_at(i) + Vec3::Y * 0.60)?;
        b.wait(2.0);
    }
    b.wait(2.0);
    b.need("engine")
}

pub fn into_the_car(b: &mut Bot) -> Result<(), String> {
    b.walk_to(v3(0.0, 0.0, -8.4), 0.25)?;
    b.walk_to(C + v3(0.0, DECK, 0.3), 0.25)
}

/// Rides from one end to the other, looking about, and says what was passed.
pub fn ride(b: &mut Bot, up: bool) -> Result<Vec<String>, String> {
    b.choose(Art::Vox)?;
    b.sing()?;
    b.wait(0.6);
    let mut seen = vec![area(b)];
    let (mut yaw, mut most) = (0.0f32, 0.0f32);
    let k = b.sim.world.part("car-0").unwrap();
    for i in 0..((RIDE + 12.0) * 60.0) as usize {
        yaw += 0.011;
        let e = b.sim.player.eye();
        let _ = b.look_at(e + v3(yaw.sin(), (yaw * 0.3).sin() * 0.7, yaw.cos()) * 4.0);
        let p = b.sim.player.pos;
        // Nobody falls through the floor, or is left behind by it.
        if (p - C).with_y(0.0).length() > 1.7 {
            return Err(format!("carried out of the car: {}", b.place()));
        }
        // In the last tick alone.
        most = most.max((p.y - b.sim.prev.pos.y).abs());
        let a = area(b);
        if seen.last() != Some(&a) {
            seen.push(a);
        }
        if i > 600 && b.sim.parts[k].x == if up { 1.0 } else { 0.0 } {
            break;
        }
    }
    b.wait(3.0);
    let want = if up { TOP } else { 0.0 } + DECK;
    let y = b.sim.player.pos.y;
    if (y - want).abs() > 0.05 {
        return Err(format!("came to rest at {y:.2} and not {want:.2}: {}", b.place()));
    }
    // No jolts: the fastest it goes is a little over the whole way in a minute.
    if most > TOP / RIDE * 1.6 / 60.0 {
        return Err(format!("moved {most:.3} m at one go"));
    }
    Ok(seen)
}

/// From the car to the only door there is.
pub fn arrive(b: &mut Bot) -> Result<(), String> {
    b.walk_to(v3(0.0, TOP, -8.6), 0.3)?;
    b.walk_to(v3(-1.6, TOP, 4.4), 0.3)?;
    b.use_thing("landing-card")?;
    b.wait(0.5);
    b.walk_to(v3(3.2, TOP, 6.0), 0.3)?;
    b.walk_to(v3(3.0, TOP, 8.6), 0.3)?;
    b.walk_to(v3(0.4, TOP, 9.2), 0.3)?;
    b.use_thing("back-of-door")?;
    b.walk_to(v3(3.0, TOP, 8.6), 0.3)?;
    b.walk_to(v3(3.2, TOP, 5.2), 0.3)?;
    b.walk_to(landing::DOOR - v3(0.0, 0.0, 1.0), 0.25)?;
    b.use_thing("seven-twelve")?;
    b.wait(0.5);
    Ok(())
}
