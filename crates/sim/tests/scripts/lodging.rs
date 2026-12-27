//! A night in Room 712, once or twice round the seventh floor, out through the
//! wall, and up to the underside of the roof.
use glam::Vec3;
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::Art;
use spire_sim::sim::Focus;

fn area(b: &Bot) -> String {
    b.sim.world.areas[b.sim.player.area].name.to_string()
}
fn here(b: &Bot, want: &str) -> Result<(), String> {
    if area(b) == want { Ok(()) } else { Err(format!("this should be {want}: {}", b.place())) }
}
/// The number of a plate in the place the traveller is in.
pub fn plate(b: &Bot, n: usize) -> usize {
    (0..b.sim.world.roses.len()).filter(|&i| b.sim.world.roses[i].area == b.sim.player.area).nth(n).unwrap()
}

/// From in front of the door on the landing to the morning after.
pub fn stay(b: &mut Bot) -> Result<(), String> {
    if !b.flag("room-ready") {
        b.use_thing("seven-twelve")?;
        b.wait(1.0);
    }
    b.need("room-ready")?;
    b.use_thing("open-712")?;
    b.wait(2.5);
    b.go_through("712")?;
    here(b, "room-night")?;
    b.walk_to(v3(1.2, 0.0, 1.5), 0.3)?;
    b.use_thing("pillow-card")?;
    b.sleep("bed-night")?;
    here(b, "room")?;
    b.use_thing("pillow-card")?;
    b.walk_to(v3(1.2, 0.0, 1.5), 0.3)?;
    b.walk_to(v3(0.85, 0.0, 1.3), 0.3)?;
    b.use_thing("out")?;
    b.wait(2.5);
    b.go_through("door")?;
    here(b, "seventh-floor")
}

/// Out of the door, two corners to the right, and back to the same door.
pub fn lap(b: &mut Bot) -> Result<(), String> {
    b.path(&[v3(19.7, 0.0, 0.1), v3(19.8, 0.0, 19.4), v3(3.0, 0.0, 19.5)])?;
    b.walk(v3(-1.5, 0.0, 19.5), 0.05, 20.0, |s| s.player.pos.z < 10.0)?;
    if b.sim.player.pos.z > 2.0 {
        return Err(format!("the corridor did not come round: {}", b.place()));
    }
    b.walk_to(v3(4.0, 0.0, 0.2), 0.3)
}

/// The place where a lamp is missing, and what is behind it.
pub fn behind_the_paper(b: &mut Bot) -> Result<(), String> {
    b.path(&[v3(19.7, 0.0, 0.1), v3(19.6, 0.0, 11.05)])?;
    b.use_thing("no-lamp")?;
    b.sing()?;
    b.wait(2.5);
    b.need("papered-door")?;
    b.walk_to(v3(19.3, 0.0, 9.85), 0.15)?;
    b.go_through("service")?;
    here(b, "service")?;
    b.walk_to(v3(0.0, 0.0, 4.4), 0.3)?;
    b.walk_to(v3(0.0, -3.2, 10.6), 0.3)?;
    b.use_thing("baize")?;
    b.wait(2.5);
    b.go_through("hall")?;
    here(b, "atrium")
}

/// Reads the register, finds the hook empty, and goes where the drops go.
pub fn reception(b: &mut Bot) -> Result<(), String> {
    b.path(&[v3(-10.0, 0.0, -11.0), v3(-9.9, 0.0, 0.0)])?;
    b.use_thing("guest-ledger")?;
    b.use_thing("desk-bell")?;
    b.path(&[v3(-10.0, 0.0, 3.4), v3(-12.2, 0.0, 3.0), v3(-12.1, 0.0, 1.2)])?;
    b.need("tea")?;
    b.use_thing("empty-hook")?;
    b.use_thing("directory")?;
    b.path(&[v3(-12.2, 0.0, 3.2), v3(-10.0, 0.0, 3.4), v3(-9.9, 0.0, 0.0), v3(-3.0, 0.0, 0.2), v3(-0.4, 0.0, 2.75), v3(3.0, 0.0, 0.4), v3(11.0, 0.0, 0.0)])?;
    b.go_through("chapel")?;
    here(b, "chapel")
}

/// Learns to fall, and fishes the key out of the font.
pub fn chapel(b: &mut Bot) -> Result<(), String> {
    b.walk_to(v3(0.2, 0.0, 5.4), 0.3)?;
    b.learn("primer-gravitas", "ring-gravitas", Art::Gravitas)?;
    // A wall first, since it is nearer.
    b.walk_to(v3(0.3, 0.0, 5.2), 0.3)?;
    b.plumb_to(plate(b, 1))?;
    b.plumb_to(plate(b, 2))?;
    let up = b.sim.player.up();
    if up.y > -0.99 {
        return Err(format!("not on the ceiling: {}", b.place()));
    }
    b.walk_to(v3(0.0, 9.0, 7.7), 0.2)?;
    b.use_thing("wet-key")?;
    b.need("exchange-key")?;
    b.walk_to(v3(1.6, 9.0, 5.0), 0.3)?;
    b.upright()?;
    b.walk_to(v3(0.2, 0.0, 4.4), 0.3)?;
    b.go_through("well")?;
    here(b, "atrium")
}

/// Shove the slate on its post until it faces `way`.
pub fn turn_slate(b: &mut Bot, way: Vec3) -> Result<(), String> {
    let k = b.sim.world.part("slate").unwrap();
    for _ in 0..5 {
        let at = b.sim.poses[k];
        if at.dir(Vec3::Z).dot(way) > 0.9 {
            return Ok(());
        }
        // Always the edge on the right, so that it keeps going the same way.
        let p = &b.sim.player;
        let mid = at.point(v3(0.0, 1.38, 0.0));
        let (face, right) = (at.dir(Vec3::X), (mid - p.eye()).cross(p.up()));
        let c = mid + face * 0.42 * face.dot(right).signum();
        b.use_at(c, |f| f == Focus::Turn(k))?;
        b.wait(1.6);
    }
    Err(format!("the slate will not face {way:.1}"))
}

/// From the chapel's door to standing on the west wall, beside the slate.
pub fn on_to_the_wall(b: &mut Bot) -> Result<(), String> {
    b.path(&[v3(3.0, 0.0, 0.4), v3(-0.4, 0.0, 2.75), v3(-3.0, 0.0, 0.2), v3(-9.7, 0.0, 0.0), v3(-9.9, 0.0, 5.0), v3(-10.3, 0.0, 6.5)])?;
    b.plumb_to(plate(b, 0))?;
    if b.sim.player.up().x < 0.99 {
        return Err(format!("not on the wall: {}", b.place()));
    }
    b.path(&[v3(-13.0, 8.0, 6.3), v3(-13.0, 13.0, 5.4), v3(-13.0, 16.5, 4.2), v3(-13.0, 16.5, 3.6)])
}

/// Across the dancing, up the stair that crosses the well, and down on to
/// the roof.
pub fn by_the_stair(b: &mut Bot) -> Result<(), String> {
    let slate = plate(b, 2);
    turn_slate(b, Vec3::Z)?;
    b.walk_to(v3(-13.0, 14.6, 4.4), 0.2)?;
    b.plumb_to(slate)?;
    if b.sim.player.up().z < 0.99 {
        return Err(format!("not on the dance floor: {}", b.place()));
    }
    b.path(&[v3(-11.0, 14.4, -13.0), v3(-9.85, 14.0, -13.0), v3(-9.85, 9.2, -13.0), v3(-7.8, 9.0, -13.0)])?;
    b.path(&[v3(-7.8, 24.9, -3.1), v3(7.3, 25.0, 6.8)])?;
    uncover(b)
}

/// The other way: the slate turned to face the window side, and a long drop
/// from high up in the lounge on to the wall that is closed for papering.
pub fn by_the_south_wall(b: &mut Bot) -> Result<(), String> {
    let slate = plate(b, 2);
    turn_slate(b, Vec3::NEG_Z)?;
    b.path(&[v3(-13.0, 19.6, 3.6), v3(-13.0, 23.4, 0.6)])?;
    b.plumb_to(slate)?;
    if b.sim.player.up().z > -0.99 {
        return Err(format!("not on the south wall: {}", b.place()));
    }
    b.path(&[v3(-4.0, 24.6, 13.0), v3(6.6, 26.6, 13.0)])?;
    uncover(b)
}

/// Burn the sheet off the plate under the roof, and fall up on to it.
fn uncover(b: &mut Bot) -> Result<(), String> {
    let sheet = b.sim.world.part("dust-sheet").unwrap();
    b.burn(b.sim.poses[sheet].p)?;
    b.wait(8.0);
    b.need("sheet-gone")?;
    b.plumb_to(plate(b, 3))?;
    if b.sim.player.up().y > -0.99 || b.sim.player.pos.y < 34.0 {
        return Err(format!("not under the roof: {}", b.place()));
    }
    Ok(())
}

/// Along the roof to the first of the seven doors, and through it.
pub fn to_the_gate(b: &mut Bot) -> Result<(), String> {
    b.path(&[v3(4.0, 35.0, 11.2), v3(-5.2, 35.0, 11.2)])?;
    b.use_thing("exchange-open")?;
    b.wait(9.0);
    b.need("well:12")?;
    b.go_through("exchange")?;
    here(b, "exchange-porch")?;
    if b.sim.player.up().y < 0.99 {
        return Err(format!("came through on the ceiling: {}", b.place()));
    }
    b.use_thing("exchange-gate")
}

pub fn play(b: &mut Bot) -> Result<(), String> {
    stay(b)?;
    b.walk_to(v3(4.0, 0.0, 0.2), 0.3)?;
    b.use_thing("news-0")?;
    lap(b)?;
    b.need("round:1")?;
    lap(b)?;
    behind_the_paper(b)?;
    reception(b)?;
    chapel(b)?;
    on_to_the_wall(b)?;
    by_the_stair(b)?;
    to_the_gate(b)
}
