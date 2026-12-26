//! Milestone 3, played by a scripted player with the real controls: light six
//! lamps, load a plate, find a voice, and send a beam the length of a library.
use glam::Vec3;
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::{Art, Iso};
use spire_sim::player::Player;
use spire_sim::places::{self, laboratory as lab, library as lib};
use spire_sim::sim::{Event, Sim};
use std::sync::Arc;

fn area(b: &Bot, name: &str) -> usize {
    b.sim.world.areas.iter().position(|a| a.name == name).unwrap()
}

/// Starts just inside the library, able to throw fire.
pub fn play(b: &mut Bot) -> Result<(), String> {
    b.walk_to(v3(0.0, 0.0, -4.0), 0.3)?;
    b.walk_to(v3(3.2, 0.0, -2.0), 0.3)?;
    b.use_thing("readers")?;
    b.wait(1.0);

    // ---- Six lamps out of seven ----
    b.walk_to(v3(0.4, 0.0, -11.0), 0.3)?;
    let seen: Vec<usize> = lib::SEVEN.iter().map(|id| b.wick(id)).collect();
    // All seven first, as most people would.
    for i in &seen {
        let at = b.sim.wick_pos(*i).1;
        b.burn(at)?;
    }
    for (k, i) in seen.iter().enumerate() {
        if !b.sim.wicks[*i].lit {
            return Err(format!("lamp {k} did not take"));
        }
    }
    b.wait(1.0);
    if b.flag("lamp-door") {
        return Err("the door opened to seven".into());
    }
    if !b.seen.iter().any(|e| matches!(e, Event::Say(s) if s.contains("All seven are burning"))) {
        return Err("nothing was said about there being seven".into());
    }
    b.walk_to(v3(-7.6, 0.0, -12.9), 0.3)?;
    b.use_thing("star-chart")?;
    b.wait(1.0);
    // Put the one out that is not on the chart.
    let at = b.sim.wick_pos(seen[lib::STRUCK]).1;
    b.walk_to(v3(at.x - 0.9, 0.0, at.z), 0.25)?;
    b.look_at(at)?;
    b.press_use();
    b.wait(1.5);
    b.need("lamp-door")?;
    b.wait(3.0);

    // ---- The laboratory ----
    b.go_through("laboratory")?;
    let room = area(b, "laboratory");
    if b.sim.player.area != room {
        return Err("the lamp door does not lead to the laboratory".into());
    }
    b.walk_to(v3(1.2, 0.0, -3.4), 0.3)?;
    b.learn("primer-manus", "ring-manus", Art::Manus)?;
    b.walk_to(v3(2.2, 0.0, -8.6), 0.3)?;
    b.choose(Art::Manus)?;
    let spots = [v3(-0.55, 0.0, 0.1), v3(0.45, 0.0, 0.5), v3(0.2, 0.0, -0.6)];
    for (id, off) in lab::IRON_IDS.into_iter().zip(spots) {
        b.move_to(id, lab::PLATE + off + Vec3::Y * 0.55)?;
    }
    b.wait(4.0);
    b.need("gallery-gate")?;
    b.wait(3.0);
    b.walk_to(v3(3.4, 0.0, -11.6), 0.3)?;
    b.walk_to(v3(7.8, 0.0, -12.3), 0.3)?;
    b.walk_to(v3(10.95, 0.0, -12.6), 0.25)?;
    b.walk_to(v3(10.95, lib::GY, -1.6), 0.3)?;
    b.walk_to(v3(7.5, lib::GY, -1.3), 0.3)?;
    b.go_through("gallery")?;

    // ---- A voice ----
    b.walk_to(v3(-8.6, lib::GY, -18.0), 0.3)?;
    b.walk_to(v3(-8.6, lib::GY, lib::BRIDGE), 0.3)?;
    b.walk_to(v3(0.6, lib::GY, lib::BRIDGE + 0.6), 0.3)?;
    b.learn("primer-vox", "ring-vox", Art::Vox)?;

    // ---- The lamp, its shutter, and three glasses ----
    b.walk_to(v3(-8.6, lib::GY, lib::BRIDGE), 0.3)?;
    b.walk_to(v3(-8.75, lib::GY, -4.6), 0.25)?;
    b.use_thing("lamp-note")?;
    b.wait(1.0);
    b.choose(Art::Ignis)?;
    let at = b.sim.wick_pos(b.wick("great-lamp")).1;
    b.burn(at)?;
    b.choose(Art::Vox)?;
    b.sing()?;
    b.wait(2.0);
    b.need("shutter")?;
    if b.sim.beams.is_empty() {
        return Err("no beam from the great lamp".into());
    }
    let turned = lib::turned();
    // The first, by hand.
    b.walk_to(v3(-8.65, lib::GY, -34.4), 0.3)?;
    b.sing()?;
    b.wait(1.0);
    turn(b, lib::GLASS_IDS[0], turned[0].1, false)?;
    // The second, over the bridge and down the other side.
    for p in [v3(-8.65, lib::GY, lib::BRIDGE), v3(8.6, lib::GY, lib::BRIDGE), v3(8.65, lib::GY, -34.4)] {
        b.walk_to(p, 0.3)?;
    }
    turn(b, lib::GLASS_IDS[1], turned[1].1, false)?;
    // The third hangs where nobody can reach it.
    b.walk_to(v3(8.6, lib::GY, lib::BRIDGE), 0.3)?;
    b.walk_to(v3(0.4, lib::GY, lib::BRIDGE - 0.4), 0.3)?;
    b.choose(Art::Manus)?;
    turn(b, lib::GLASS_IDS[2], turned[2].1, true)?;
    b.wait(5.0);
    b.need("eye-open")?;
    b.need("great-door")?;

    // ---- Down by the corner stair ----
    b.walk_to(v3(8.6, lib::GY, lib::BRIDGE), 0.3)?;
    b.walk_to(v3(8.45, lib::GY, -39.8), 0.3)?;
    stair(b, false)?;
    b.use_thing("stair-bolt")?;
    b.wait(2.0);
    b.walk_to(v3(5.6, 0.0, -42.35), 0.3)?;
    b.walk_to(v3(1.4, 0.0, -41.0), 0.3)?;
    b.walk_to(v3(0.0, 0.0, -43.0), 0.3)?;
    Ok(())
}

/// The corner stair, up or down, a tread at a time.
fn stair(b: &mut Bot, up: bool) -> Result<(), String> {
    let c = v3(8.45, 0.0, -42.35);
    let mut pts: Vec<Vec3> = (0..27)
        .map(|k| {
            let a = std::f32::consts::PI * (1.0 + 3.5 * (k as f32 + 0.2) / 27.0);
            c + v3(a.cos() * 0.88, lib::GY / 27.0 * (k + 1) as f32, a.sin() * 0.88)
        })
        .collect();
    pts.push(c + v3(0.0, lib::GY, 0.95));
    if !up {
        pts.reverse();
    }
    for p in pts {
        b.walk_to(p, 0.30)?;
        b.wait(0.05);
        let off = b.sim.player.pos.y - p.y;
        if off.abs() > 0.45 {
            return Err(format!("{off:.2} off the tread at {:.2}: {}", p - c, b.place()));
        }
    }
    Ok(())
}

/// Turn one of the glasses by so many notches, by hand or with a shove, and
/// find out by trying which edge sends it which way.
fn turn(b: &mut Bot, id: &str, by: f32, shove: bool) -> Result<(), String> {
    let w = b.sim.world.clone();
    let k = w.part(id).unwrap();
    let want = b.sim.parts[k].x.round() + by;
    let mut hand = 1.0;
    for _ in 0..30 {
        let now = b.sim.parts[k].x;
        if (now - want).abs() < 0.02 {
            return Ok(());
        }
        // Push on the left or the right of the pin, whichever sends it that way.
        let iso: Iso = b.sim.part_pose(k);
        let eye = b.sim.player.eye();
        let d = (iso.p - eye).normalize();
        let right = d.cross(Vec3::Y).normalize();
        let s = hand * if want > now { -1.0 } else { 1.0 };
        let face = iso.q * Vec3::X;
        // Somewhere on the plate, not the empty air beside it.
        let along = face * face.dot(right).signum();
        b.look_at(iso.p + along * s * 0.24)?;
        if shove { b.press_throw() } else { b.press_use() }
        b.wait(0.6);
        // Pushed the wrong edge: take the other.
        if (b.sim.parts[k].x - want).abs() > (now - want).abs() {
            hand = -hand;
        }
    }
    Err(format!("{id} is at {} and should be at {want}", b.sim.parts[k].x))
}

#[test]
fn the_wing_can_be_finished() {
    let w = Arc::new(places::tower());
    let mut sim = Sim::new(w.clone());
    let a = w.areas.iter().position(|a| a.name == "library").unwrap();
    sim.flags.insert(Art::Ignis.flag().into());
    sim.chosen = Some(Art::Ignis);
    sim.player = Player::new(a, w.areas[a].spawn);
    sim.prev = sim.player;
    let mut b = Bot::new(sim);
    if let Err(e) = play(&mut b) {
        panic!("{e}\nafter {:?}", &b.seen[b.seen.len().saturating_sub(6)..]);
    }
}

#[test]
fn the_corner_stair_goes_both_ways() {
    let w = Arc::new(places::by_name("library").unwrap());
    let mut b = Bot::new(Sim::new(w));
    b.sim.player = Player::new(0, Iso::yaw(v3(8.45, lib::GY + 0.02, -40.2), 0.0));
    b.sim.prev = b.sim.player;
    b.wait(0.3);
    stair(&mut b, false).unwrap();
    stair(&mut b, true).unwrap();
}
