//! The Greenwood, from the boat to the bottom of the well.
use glam::Vec3;
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::Art;
use spire_sim::player::Input;
use spire_sim::sim::Focus;

pub use super::exchange::here;

type Res = Result<(), String>;

/// Have a light of one's own at hand, and not somewhere else.
pub fn call(b: &mut Bot) -> Res {
    b.choose(Art::Ignis)?;
    if b.sim.wisp.is_none_or(|l| l.away.is_some()) {
        b.press_throw();
    }
    b.wait(0.4);
    match b.sim.wisp {
        Some(l) if l.away.is_none() => Ok(()),
        l => Err(format!("no light came: {l:?}, {}", b.place())),
    }
}
/// And send it to whatever one sees in this direction.
pub fn send(b: &mut Bot, to: Vec3) -> Res {
    call(b)?;
    b.look_at(to)?;
    b.press_throw();
    b.wait(0.4);
    match b.sim.wisp.and_then(|l| l.away) {
        Some(p) if p.distance(to) < 0.9 => Ok(()),
        p => Err(format!("the light went to {p:?} and not {to:.2}: {}", b.place())),
    }
}
/// Wait until a dial says something, or not.
pub fn until(b: &mut Bot, flag: &str, on: bool, secs: f32) -> Res {
    for _ in 0..(secs * 60.0) as u32 {
        if b.flag(flag) == on {
            return Ok(());
        }
        b.wait(1.0 / 60.0);
    }
    Err(format!("{flag} never became {on}: {}; hours {:?}", b.place(), b.sim.hours.iter().map(|h| h.now).collect::<Vec<_>>()))
}
pub fn hour(b: &Bot, dial: &str) -> f32 {
    b.sim.hour_of(dial)
}
/// Jump on the way to somewhere, from a run.
pub fn leap(b: &mut Bot, to: Vec3) -> Res {
    use spire_sim::player::Input;
    b.look_at(to.with_y(b.sim.player.eye().y))?;
    let from = b.sim.player.pos;
    let far = (to - from).with_y(0.0).length();
    let mut off = false;
    for _ in 0..240 {
        let p = &b.sim.player;
        let gone = (p.pos - from).with_y(0.0).length();
        // A step or two to get going, and no further than the middle of it.
        b.tick(Input { mv: if gone < far - 0.15 { glam::Vec2::Y } else { glam::Vec2::ZERO }, jump: gone > 0.30 && far - gone < 2.6 && p.grounded && !off, ..Default::default() });
        off |= !b.sim.player.grounded;
        if off && b.sim.player.grounded && (b.sim.player.pos - from).with_y(0.0).length() > far - 0.7 {
            b.wait(0.2);
            // Then to the middle, to have room for the next.
            b.walk_to(to, 0.2)?;
            let high = b.sim.player.pos.y - to.y;
            return if high.abs() < 0.35 { Ok(()) } else { Err(format!("landed {high:.2} off the height of {to:.2}: {}", b.place())) };
        }
    }
    Err(format!("did not land on {to:.2}: {}", b.place()))
}

/// Into the boat, wherever it is, and over.
pub fn over(b: &mut Bot, middle: Vec3, push: &str, to: &str) -> Res {
    b.walk_to(middle, 0.12)?;
    b.wait(0.4);
    b.use_thing(push)?;
    b.wait(0.6);
    if !b.flag("ferry:sea-moves") && !b.flag("ferry:wood-moves") {
        return Err(format!("the boat did not go: {}", b.place()));
    }
    // Trying all the way to get out of it.
    for k in 0..60 * 29 {
        let way = [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z][k / 150 % 4];
        let h = b.sim.player.heading();
        let mv = glam::Vec2::new(way.dot(h.cross(Vec3::Y)), way.dot(h));
        b.tick(Input { mv, jump: k % 90 == 0, ..Default::default() });
    }
    b.wait(4.0);
    here(b, to)
}

/// Over from High Water, a look about on the way up, and into the garden.
pub fn crossing(b: &mut Bot) -> Res {
    here(b, "above-the-exchange")?;
    over(b, v3(2.12, -2.4, 8.12), "to-the-greenwood", "the-ride")?;
    b.need("ferry:wood-tied")?;
    b.path(&[v3(-2.12, -0.9, 20.15), v3(-0.3, -0.6, 20.0), v3(-0.2, -0.6, 17.0), v3(-1.6, 0.0, 15.2)])?;
    b.need("greenwood-landing")?;
    b.use_thing("ferry-book")?;
    b.path(&[v3(-1.6, 0.0, 12.0), v3(-2.0, 0.0, 7.0), v3(-3.4, 0.0, 2.0), v3(-1.2, 0.5, -3.4)])?;
    b.use_thing("wood-lamp-post")?;
    b.path(&[v3(-5.2, 0.0, -6.0), v3(-5.4, 0.0, -12.0), v3(-4.2, 0.0, -22.0), v3(-3.0, 0.0, -33.0), v3(-3.0, 0.0, -36.4)])?;
    b.need("angler-looked")?;
    let from = b.sim.player.area;
    b.walk(v3(-3.0, 0.0, -39.5), 0.05, 10.0, |s| s.player.area != from)?;
    b.wait(0.3);
    here(b, "porters-garden")
}

/// All of it, from High Water to the rail at the end of the street.
pub fn play(b: &mut Bot) -> Res {
    crossing(b)?;
    b.walk_to(v3(0.0, 0.0, 10.1), 0.2)?;
    agreed(b)?;
    b.wait(14.0);
    end_house(b)?;
    lampman(b)?;
    oak(b)?;
    loft(b)?;
    down(b)?;
    well(b)
}

/// Throw a spark at a wick.
pub fn set_light(b: &mut Bot, id: &str) -> Res {
    let i = b.sim.world.wicks.iter().position(|w| w.id == id).ok_or(format!("there is no {id}"))?;
    for _ in 0..3 {
        let at = b.sim.wick_pos(i).1;
        b.burn(at)?;
        if b.sim.wicks[i].lit {
            return Ok(());
        }
    }
    Err(format!("{id} did not catch, from {}", b.place()))
}

/// Push something round to a mark, by whichever of its handles goes that way.
pub fn turn_to(b: &mut Bot, id: &str, mark: f32, handles: &[Vec3]) -> Res {
    let k = b.sim.world.part(id).ok_or(format!("there is no {id}"))?;
    for _ in 0..30 {
        let far = mark - b.sim.parts[k].to;
        if far.abs() < 0.5 {
            return Ok(());
        }
        let pose = b.sim.poses[k];
        let arm = |h: &Vec3| {
            let at = pose.point(*h);
            (at - pose.p).cross((at - b.sim.player.eye()).normalize()).y
        };
        let h = *handles.iter().max_by(|x, y| (arm(x) * far).total_cmp(&(arm(y) * far))).unwrap();
        b.use_at(pose.point(h), |f| matches!(f, Focus::Turn(i) if i == k))?;
        b.wait(0.7);
        if (mark - b.sim.parts[k].to).abs() > far.abs() {
            return Err(format!("{id} went the wrong way: {}", b.place()));
        }
    }
    Err(format!("{id} never got to {mark}: {}", b.sim.parts[k].to))
}

/// The lesson, up to the Green, with the light left behind.
pub fn porter(b: &mut Bot) -> Res {
    here(b, "porters-garden")?;
    b.use_thing("gate-book").or_else(|_| {
        b.path(&[v3(-2.4, 0.0, 1.8), v3(-2.4, 0.0, -1.8), v3(0.0, 0.0, -4.2), v3(4.6, 0.0, -7.6)])?;
        b.use_thing("gate-book")
    })?;
    // With the light at one's shoulder it is some other time, for as long as
    // one stands there.
    b.path(&[v3(1.2, 0.0, -3.4), v3(1.2, 0.0, -2.6)])?;
    call(b)?;
    let w = b.sim.world.clone();
    let d = w.dials.iter().find(|d| d.id == "porter").unwrap();
    send(b, d.at(10.0, 1.2).with_y(0.05))?;
    until(b, "porter:open", true, 6.0)?;
    b.path(&[v3(0.0, 0.0, -4.0), v3(0.0, 0.0, -8.6)])?;
    b.wait(1.5);
    b.go_through("green")?;
    b.path(&[v3(0.6, 0.02, 22.4)])?;
    b.use_thing("wedge")?;
    call(b)?;
    b.wait(4.0);
    if b.flag("porter:open") {
        return Err("it is still morning in the porter's garden".into());
    }
    b.need("porter-wedge")
}
/// And back, to leave it at five.
pub fn porter_five(b: &mut Bot) -> Res {
    here(b, "the-green")?;
    b.path(&[v3(0.0, 0.0, 22.0)])?;
    b.go_through("porter")?;
    b.path(&[v3(0.0, 0.0, -4.0), v3(-1.7, 0.0, -2.2)])?;
    set_light(b, "porter-lamp")?;
    b.wait(2.5);
    for _ in 0..12 {
        if b.flag("porter:five") {
            break;
        }
        // Round after it, and lean on the lantern.
        let k = b.sim.world.part("porter-arm").unwrap();
        let at = b.sim.poses[k].point(v3(0.86, 1.50, 0.0));
        let out = (at.with_y(0.0)).normalize();
        let side = Vec3::new(out.z, 0.0, -out.x);
        // It has to go back four hours, which is the way the shadow does not.
        let to = b.sim.parts[k].to;
        let from = if to > -2.0 { -side } else { side };
        b.walk_to(out * 1.9 + from * 1.0, 0.25)?;
        b.use_at(at, |f| matches!(f, Focus::Turn(i) if i == k))?;
        b.wait(2.5);
    }
    b.need("porter:five")?;
    b.path(&[v3(2.2, 0.0, -1.9), v3(0.0, 0.0, -4.0), v3(0.0, 0.0, -9.6)])?;
    b.go_through("green")?;
    // By the lamp, and not by whatever light came along.
    b.path(&[v3(0.0, 0.02, 20.0)])?;
    b.wait(3.0);
    b.need("porter:five")
}

/// The pond, the wheel and the miller's lamp.
pub fn water(b: &mut Bot) -> Res {
    here(b, "water-garden")?;
    // Four. The lilies are on the mud, and the far step is a long way up.
    if (hour(b, "water") - 16.0).abs() > 0.1 {
        return Err(format!("it is {} here", hour(b, "water")));
    }
    b.walk_to(v3(-0.4, 0.0, 8.6), 0.2)?;
    let w = b.sim.world.clone();
    let d = w.dials.iter().find(|d| d.id == "water").unwrap();
    send(b, d.at(9.0, 1.7).with_y(0.25))?;
    b.wait(4.5);
    let h = hour(b, "water");
    if !(8.2..10.2).contains(&h) {
        return Err(format!("the light by the dial makes it {h}"));
    }
    b.need("water:runs")?;
    b.path(&[v3(-1.5, 0.0, 7.6), v3(-1.5, 0.0, 6.0), v3(-3.85, 0.0, 4.4), v3(-3.6, -1.0, 2.1)])?;
    for p in [v3(-1.6, -1.0, 1.0), v3(0.8, -1.0, -0.5), v3(-1.1, -1.0, -2.45), v3(0.9, -1.0, -4.5), v3(0.9, -0.5, -6.9)] {
        leap(b, p)?;
    }
    b.path(&[v3(0.9, 0.0, -9.0), v3(0.9, 0.0, -20.95), v3(3.0, 0.0, -20.95), v3(6.6, 1.2, -20.95)])?;
    let wheel = w.part("mill-wheel").unwrap();
    let plates: Vec<usize> = (0..w.roses.len()).filter(|&i| w.roses[i].part == Some(wheel)).collect();
    // One of the two faces the stage as it comes up.
    b.choose(Art::Gravitas)?;
    let mut mine = None;
    for _ in 0..3000 {
        b.wait(1.0 / 60.0);
        if let Some(&i) = plates.iter().find(|&&i| { let n = b.sim.rose(i).dir(Vec3::Z); n.z < -0.98 && n.y < 0.0 }) {
            mine = Some(i);
            break;
        }
    }
    let i = mine.ok_or("no plate ever came round")?;
    b.plumb_to(i)?;
    // Up it goes. Call the light home so that it stops with the plate on top.
    b.choose(Art::Ignis)?;
    let mut up = 0.0;
    for _ in 0..1800 {
        b.wait(1.0 / 60.0);
        up = b.sim.player.up().y;
        if up > 0.93 {
            break;
        }
    }
    if up <= 0.93 {
        return Err(format!("the wheel did not take anybody up: {}", b.place()));
    }
    b.press_throw();
    until(b, "water:runs", false, 6.0)?;
    b.wait(2.5);
    b.upright()?;
    b.path(&[v3(7.7, 5.6, -14.4), v3(9.2, 5.55, -14.4)])?;
    b.use_thing("mill-book")?;
    // Swing the lamp round, light it, and ask the shutters.
    let lamp = w.part("mill-lamp").unwrap();
    b.walk_to(v3(11.3, 5.55, -12.7), 0.2)?;
    turn_to(b, "mill-lamp", -3.0, &[v3(0.15, 0.10, 0.39), v3(-0.15, 0.10, 0.39)])?;
    if b.sim.parts[lamp].to != -3.0 {
        return Err(format!("the lamp is at {}", b.sim.parts[lamp].to));
    }
    set_light(b, "mill-lamp")?;
    b.sing()?;
    b.need("mill-shutter")?;
    until(b, "water:five", true, 8.0)?;
    // Down the stair and out by the door.
    b.path(&[v3(11.9, 5.55, -13.4), v3(12.4, 5.55, -11.35), v3(13.6, 5.55, -11.35), v3(13.6, 0.03, -17.4), v3(12.0, 0.03, -17.4), v3(11.7, 0.03, -11.9)])?;
    b.use_thing("mill-bar")?;
    b.wait(1.4);
    b.path(&[v3(11.9, 0.02, -9.4), v3(6.7, 0.07, -8.45), v3(0.9, 0.02, -8.9), v3(0.9, -0.5, -6.9)])?;
    // Over the bottom of the pond, a leaf at a time. The first is only a step
    // down: whoever jumps at it from up here goes over it and into the mud.
    b.walk_to(v3(0.9, -2.6, -4.6), 0.2)?;
    b.land()?;
    for p in [v3(-1.1, -2.6, -2.5), v3(0.8, -2.6, -0.55), v3(-1.5, -2.6, 0.9), v3(-3.7, -2.4, 0.4)] {
        leap(b, p)?;
    }
    b.path(&[v3(-3.85, 0.0, 4.4), v3(-1.5, 0.02, 5.6), v3(-1.5, 0.0, 7.8), v3(0.0, 0.02, 10.0)])?;
    b.need("water:five")
}

/// A cake knife, a bean, a lantern and some bees.
pub fn orchard(b: &mut Bot) -> Res {
    here(b, "the-green")?;
    b.path(&[v3(4.6, 0.02, 6.6), v3(7.6, 0.02, 9.6)])?;
    b.lift("cake-knife")?;
    b.path(&[v3(4.6, 0.02, 6.6), v3(4.6, 0.02, 2.4), v3(17.6, 0.02, 0.0)])?;
    b.go_through("orchard")?;
    b.path(&[v3(-6.0, 0.02, 0.2)])?;
    b.look_at(v3(-4.0, 1.25, 0.0))?;
    b.walk(v3(-4.0, 0.0, 0.0), 0.6, 6.0, |s| s.flags.contains("orchard-blade"))?;
    b.need("orchard-blade")?;
    b.wait(3.0);
    // Up on the leaf, and night from there.
    b.path(&[v3(-4.0, 0.02, 2.3), v3(-1.0, 0.02, 0.6), v3(7.4, 0.02, 0.2), v3(8.6, 0.02, 3.4), v3(8.6, 0.15, 5.7)])?;
    send(b, v3(-1.4, 0.15, 1.5))?;
    until(b, "orchard:sleep", true, 6.0)?;
    b.wait(6.0);
    if b.sim.player.pos.y < 5.0 {
        return Err(format!("the bean did not take anybody up: {}, {}", b.place(), hour(b, "orchard")));
    }
    b.path(&[v3(10.4, 5.2, 5.7), v3(11.5, 5.2, 5.3)])?;
    b.use_thing("corin-list")?;
    b.lift("orchard-lantern")?;
    // Down again with it the quick way, and leave the night where it is.
    b.path(&[v3(10.4, 5.2, 5.7), v3(8.6, 5.2, 5.7), v3(6.9, 0.0, 5.7)])?;
    b.land()?;
    b.path(&[v3(6.6, 0.0, 1.4), v3(3.65, 0.02, -2.0), v3(3.65, 0.02, -6.95), v3(0.9, 0.0, -6.95)])?;
    b.look_at(v3(-0.46, 2.4, -5.56))?;
    b.walk(v3(-0.46, 0.0, -5.56), 0.3, 6.0, |s| s.flags.contains("lantern-hung"))?;
    b.need("lantern-hung")?;
    b.wait(0.8);
    set_light(b, "orchard-lantern")?;
    b.path(&[v3(0.9, 0.0, -6.95), v3(3.65, 0.02, -6.95), v3(3.65, 0.02, -2.0), v3(-1.0, 0.02, 0.4)])?;
    call(b)?;
    b.path(&[v3(-1.2, 0.0, 2.8), v3(-6.2, 0.0, 2.6), v3(-13.4, 0.0, 0.0)])?;
    until(b, "orchard:five", true, 8.0)?;
    b.go_through("green")
}

/// Nine, midnight, three, nine, three and midnight again, each from the one
/// place that can see in; and then five, and leave it.
pub fn night(b: &mut Bot) -> Res {
    here(b, "night-garden")?;
    let dial = v3(0.0, 1.05, 0.0);
    b.path(&[v3(13.2, 0.0, 0.0)])?;
    if b.sim.wisp.is_none() {
        call(b)?;
    }
    send(b, dial)?;
    until(b, "night:nine", true, 6.0)?;
    b.path(&[v3(13.2, 0.0, 7.6), v3(14.1, 0.0, 8.0), v3(14.1, 0.0, 10.4), v3(13.2, 0.0, 13.2), v3(-4.0, 0.0, 13.2)])?;
    call(b)?;
    until(b, "night:midnight", true, 6.0)?;
    b.path(&[v3(-6.35, 0.0, 13.0), v3(-6.35, 0.0, 9.4), v3(0.0, 0.0, 9.3)])?;
    send(b, dial)?;
    until(b, "night:three", true, 6.0)?;
    b.path(&[v3(-8.0, 0.0, 9.3), v3(-10.3, 0.0, 8.0), v3(-10.3, 0.0, 4.6), v3(-9.4, 0.0, 0.0)])?;
    call(b)?;
    send(b, dial)?;
    until(b, "night:morning", true, 6.0)?;
    b.path(&[v3(-10.3, 0.0, -4.6), v3(-10.3, 0.0, -8.0), v3(-9.0, 0.0, -9.4), v3(0.0, 0.0, -9.4)])?;
    call(b)?;
    send(b, dial)?;
    until(b, "night:afternoon", true, 6.0)?;
    b.path(&[v3(3.65, 0.0, -9.2), v3(3.65, 0.0, -5.7), v3(-5.6, 0.0, -5.6), v3(-5.6, 0.0, 5.6), v3(-2.55, 0.0, 5.6)])?;
    call(b)?;
    until(b, "night:midnight", true, 6.0)?;
    b.path(&[v3(-2.55, 0.0, 2.4)])?;
    b.use_thing("night-book")?;
    b.use_thing("night-letter")?;
    set_five(b, "night", v3(0.0, 0.0, 0.0), 1.25)?;
    b.path(&[v3(1.6, 0.0, 1.9), v3(3.0, 0.0, 0.25), v3(12.4, 0.0, 0.25)])?;
    b.need("night:five")?;
    b.go_through("green")
}

/// Leave a light on the ground near a dial, where the shadow says five.
fn set_five(b: &mut Bot, dial: &str, at: Vec3, off: f32) -> Res {
    let w = b.sim.world.clone();
    let d = w.dials.iter().find(|d| d.id == dial).unwrap();
    let p = at + d.way(17.0) * off;
    b.path(&[at + d.way(13.5) * 2.4])?;
    send(b, p + Vec3::Y * 0.02)?;
    until(b, "night:five", true, 8.0)
}

/// Every garden in turn, and the porter's last, until the clock strikes.
pub fn agreed(b: &mut Bot) -> Res {
    porter(b)?;
    b.path(&[v3(4.6, 0.02, 20.0), v3(22.7, 0.02, 20.0), v3(22.7, 0.02, 0.0), v3(4.6, 0.02, 0.0)])?;
    orchard(b)?;
    b.path(&[v3(17.6, 0.02, 0.0), v3(4.6, 0.02, 0.0), v3(0.0, 0.02, -4.6), v3(0.0, 0.02, -20.0)])?;
    b.go_through("water")?;
    water(b)?;
    b.path(&[v3(0.0, 0.02, 12.0)])?;
    b.go_through("green")?;
    b.path(&[v3(0.0, 0.02, -4.6), v3(-4.6, 0.02, 0.0), v3(-20.0, 0.02, 0.0)])?;
    b.go_through("night")?;
    night(b)?;
    b.path(&[v3(-4.6, 0.02, 0.0), v3(0.0, 0.02, 4.6)])?;
    porter_five(b)?;
    b.need("five")
}

/// The crank, off a floor with nothing going up to it, by way of the wall.
pub fn lampman(b: &mut Bot) -> Res {
    here(b, "the-green")?;
    b.wait(3.0);
    b.go_through("lampman")?;
    b.path(&[v3(1.6, 0.0, 1.6)])?;
    b.use_thing("corin-letter")?;
    b.path(&[v3(3.0, 0.0, 1.6)])?;
    let w = b.sim.world.clone();
    let area = b.sim.player.area;
    let i = (0..w.roses.len()).find(|&i| w.roses[i].area == area).unwrap();
    b.plumb_to(i)?;
    b.path(&[v3(4.8, 4.5, 1.55), v3(4.8, 4.5, 4.4)])?;
    b.upright()?;
    if b.sim.player.pos.y < 2.6 {
        return Err(format!("not on the upper floor: {}", b.place()));
    }
    b.path(&[v3(3.1, 2.8, 4.9)])?;
    b.use_thing("lamp-log")?;
    b.use_thing("lamp-rules")?;
    b.path(&[v3(2.2, 2.8, 4.9)])?;
    b.lift("crank")?;
    b.path(&[v3(-0.1, 2.8, 4.4), v3(-0.1, 0.0, 2.0)])?;
    b.land()?;
    b.path(&[v3(0.0, 0.0, 1.5)])?;
    b.go_through("green")
}

/// Who has been waiting for his bedtime.
pub fn end_house(b: &mut Bot) -> Res {
    here(b, "the-green")?;
    b.go_through("end-house")?;
    b.path(&[v3(-2.0, 0.0, 2.4), v3(-3.6, 0.0, 3.2)])?;
    b.use_thing("aske-book")?;
    b.use_thing("aske-deed")?;
    b.path(&[v3(-2.0, 0.0, 3.4)])?;
    b.use_thing("in-bed")?;
    b.use_thing("blind")?;
    b.path(&[v3(0.0, 0.0, 1.5)])?;
    b.go_through("green")
}

/// Hang the crank on its shaft, let the stair down, and go up the oak by the
/// trunk, along under the limb, and off the end on to the afternoon.
pub fn oak(b: &mut Bot) -> Res {
    here(b, "the-green")?;
    use spire_sim::places::greenwood::oak::{AT, HATCH, SHAFT};
    b.path(&[v3(-8.0, 0.0, -14.5), v3(-1.6, 0.0, -8.6), v3(0.6, 0.0, SHAFT.z)])?;
    b.look_at(SHAFT)?;
    b.walk(SHAFT.with_y(0.0) + v3(-1.0, 0.0, 0.0), 0.15, 5.0, |s| s.flags.contains("crank-on"))?;
    b.look_at(SHAFT)?;
    b.wait(0.6);
    if b.sim.held.is_some() {
        b.press_use();
        b.wait(1.5);
    }
    b.need("crank-on")?;
    b.use_thing("wind")?;
    b.need("oak-down")?;
    b.wait(5.0);
    let w = b.sim.world.clone();
    let area = b.sim.player.area;
    let on = |i: &usize| w.roses[*i].area == area;
    let foot = (0..w.roses.len()).filter(on).find(|&i| w.roses[i].part == w.part("oak-stair")).unwrap();
    let limb = (0..w.roses.len()).filter(on).find(|&i| w.roses[i].part.is_none() && b.sim.rose(i).p.y > 10.0).unwrap();
    b.path(&[AT + v3(0.0, 0.0, 6.4)])?;
    b.plumb_to(foot)?;
    b.path(&[AT + v3(0.0, 5.0, 2.6), AT + v3(0.0, 9.4, 2.6)])?;
    b.use_thing("oak-cord")?;
    b.wait(1.6);
    b.plumb_to(limb)?;
    b.path(&[AT + v3(0.0, 11.35, 8.0), AT + v3(0.0, 11.35, 11.6)])?;
    // Off the end of it, the way a Lampman went to work.
    b.walk(AT + v3(0.0, 11.35, 14.0), 0.3, 12.0, |s| !s.player.grounded)?;
    b.land()?;
    if b.sim.player.pos.y < 31.0 {
        return Err(format!("not on the sky: {}", b.place()));
    }
    b.path(&[HATCH.with_z(HATCH.z + 2.6)])
}

/// Behind the sky: put the day away in the right order, and go down with it.
pub fn loft(b: &mut Bot) -> Res {
    use spire_sim::places::greenwood::loft::{BAGS, CHOCK, CORD, DECK, KNOCK, TIP, TRAY};
    use spire_sim::places::greenwood::oak::HATCH;
    // In by the hatch, feet towards the rafters.
    b.walk(HATCH.with_y(32.0), 0.3, 8.0, |s| !s.player.grounded || s.world.areas[s.player.area].name == "behind-the-sky")?;
    b.land()?;
    here(b, "behind-the-sky")?;
    b.wait(1.0);
    b.need("in-the-loft")?;
    let over = b.sim.player.pos.y;
    b.path(&[v3(1.0, over, 4.6), v3(-2.9, over, 4.6)])?;
    b.upright()?;
    b.path(&[v3(-2.9, DECK, 0.7)])?;
    b.use_thing("evenings-book")?;
    // The left half of the night, by fire.
    b.path(&[v3(-4.6, DECK, -0.6)])?;
    b.burn(CORD)?;
    b.wait(4.0);
    b.need("night-left")?;
    // The right, by weight.
    b.path(&[v3(-1.4, DECK, 4.6), v3(4.0, DECK, 4.6), v3(9.0, DECK, 1.8)])?;
    b.move_to("sky-bag-1", TRAY + Vec3::Y * 0.55)?;
    b.path(&[v3(12.0, DECK, 1.6)])?;
    let _ = BAGS;
    b.move_to("sky-bag-2", TRAY + v3(0.0, 0.25, 0.0))?;
    b.wait(2.0);
    b.need("night-right")?;
    until(b, "night-down", true, 14.0)?;
    // The stars, from where he stood to do them.
    b.path(&[v3(6.0, DECK, 6.4)])?;
    let w = b.sim.world.clone();
    let area = b.sim.player.area;
    let i = (0..w.roses.len()).find(|&i| w.roses[i].area == area).unwrap();
    b.plumb_to(i)?;
    b.path(&[v3(KNOCK.x, over, KNOCK.z + 0.8)])?;
    b.use_thing("star-knocker")?;
    b.wait(1.0);
    b.sing()?;
    b.wait(4.0);
    b.need("stars-out")?;
    b.path(&[v3(KNOCK.x, over, 5.4)])?;
    b.upright()?;
    // And the sun, from the end of the walk.
    b.path(&[v3(4.4, DECK, 2.6), v3(2.9, DECK, 0.0), v3(1.0, DECK, -0.6), v3(1.0, DECK, TIP + 0.8)])?;
    b.choose(Art::Manus)?;
    b.look_at(CHOCK)?;
    b.press_cast();
    for _ in 0..50 {
        b.tick(Input { wheel: -1, ..Default::default() });
    }
    if b.sim.held.is_some() {
        b.press_cast();
    }
    b.wait(1.0);
    b.need("chock-out")?;
    b.path(&[v3(1.0, DECK, -0.4), v3(3.3, DECK, 0.2), v3(3.3, DECK, 4.8), v3(1.0, DECK, 5.0)])?;
    b.wait(1.0);
    b.walk(HATCH.with_y(DECK + 0.1), 0.25, 6.0, |s| s.flags.contains("evening"))?;
    b.wait(0.6);
    b.need("evening")
}

/// Down with the sun, and out on to a green that has got its evening.
pub fn down(b: &mut Bot) -> Res {
    let from = b.sim.player.pos.y;
    for _ in 0..60 {
        b.wait(0.7);
        if b.sim.flags.contains("landed") {
            break;
        }
    }
    here(b, "the-green")?;
    b.need("landed")?;
    if from - b.sim.player.pos.y < 30.0 {
        return Err(format!("did not come down: {}", b.place()));
    }
    b.wait(1.5);
    b.need("green:night")?;
    b.path(&[v3(1.0, 0.0, 5.0)])
}

/// Down the well, and out at the bottom of it into a street that is the wrong
/// way up. Or somebody is.
pub fn well(b: &mut Bot) -> Res {
    use spire_sim::places::greenwood::well::{head, GATE, PLUMB};
    until(b, "well-open", true, 20.0)?;
    b.wait(3.0);
    let at = |x: f32, y: f32, z: f32| head().point(v3(x, y, z));
    b.path(&[at(0.0, 0.0, 2.9), at(0.0, 0.84, 1.15)])?;
    b.walk(at(0.0, 0.84, 0.0), 0.05, 4.0, |s| s.world.areas[s.player.area].name == "under-the-well")?;
    b.wait(2.0);
    here(b, "under-the-well")?;
    b.need("under-the-well")?;
    b.path(&[v3(0.0, -4.4, -2.9)])?;
    // The last rose there is.
    let n = b.sim.world.areas.iter().position(|a| a.name == "under-the-well").unwrap();
    let rose = b.sim.world.roses.iter().position(|r| r.area == n).unwrap();
    b.plumb_to(rose)?;
    b.wait(1.5);
    b.need("in-the-quarter")?;
    b.path(&[v3(0.0, -0.6, PLUMB - 2.6), v3(0.0, -0.6, GATE + 2.0)])?;
    b.use_thing("the-rail")
}

/// Up the well again, which from below is a matter of falling, and off the
/// inside of its roof.
pub fn up_the_well(b: &mut Bot) -> Res {
    use spire_sim::places::greenwood::well::head;
    b.path(&[v3(0.0, -0.6, -8.0), v3(2.4, -0.6, -4.0), v3(2.6, -0.6, 0.0)])?;
    // A run, a jump on to the kerb, and in. Then hold still.
    b.look_at(v3(0.0, b.sim.player.eye().y, 0.0))?;
    for _ in 0..240 {
        let p = &b.sim.player;
        if b.sim.world.areas[p.area].name == "the-green" {
            break;
        }
        let (off, on) = (p.pos.with_y(0.0).length(), p.grounded);
        let far = p.pos.x > 0.15;
        b.tick(Input { mv: glam::Vec2::Y * far as u8 as f32, jump: on && off < 2.1, ..Default::default() });
    }
    b.land()?;
    here(b, "the-green")?;
    let p = head().inv().point(b.sim.player.pos);
    if !(2.0..3.9).contains(&p.y) {
        return Err(format!("not in the roof of the well: {}", b.place()));
    }
    // To the front of it, over the steps.
    b.walk(head().point(v3(0.0, p.y, 1.0)), 0.12, 4.0, |_| false)?;
    b.upright()?;
    b.path(&[head().point(v3(0.0, 0.0, 2.9))])
}

/// Into each of the gardens after dark, some way about in it, and out again.
pub fn by_night(b: &mut Bot) -> Res {
    here(b, "the-green")?;
    b.path(&[v3(4.6, 0.02, 0.0), v3(17.6, 0.02, 0.0)])?;
    b.go_through("orchard")?;
    b.path(&[v3(-6.5, 0.03, 0.0), v3(-4.0, 0.03, 1.55), v3(-1.5, 0.03, 0.0), v3(-4.0, 0.03, 1.55), v3(-6.5, 0.03, 0.0)])?;
    b.go_through("green")?;
    b.path(&[v3(17.6, 0.02, 0.0), v3(4.6, 0.02, 0.0), v3(0.0, 0.02, -4.6), v3(0.0, 0.02, -20.0)])?;
    b.go_through("water")?;
    // Out between the yews, and back the same way.
    b.path(&[v3(0.0, 0.02, 8.43), v3(4.0, 0.02, 8.43), v3(6.0, 0.02, 7.0), v3(4.0, 0.02, 8.43), v3(0.0, 0.02, 8.43), v3(0.0, 0.02, 12.0)])?;
    b.go_through("green")?;
    b.path(&[v3(0.0, 0.02, -4.6), v3(-4.6, 0.02, 0.0), v3(-20.0, 0.02, 0.0)])?;
    b.go_through("night")?;
    b.path(&[v3(13.2, 0.0, 0.0), v3(13.2, 0.0, 7.6), v3(14.1, 0.0, 8.0), v3(14.1, 0.0, 10.4), v3(13.2, 0.0, 13.2), v3(-4.0, 0.0, 13.2), v3(13.2, 0.0, 13.2), v3(14.1, 0.0, 10.4), v3(14.1, 0.0, 8.0), v3(13.2, 0.0, 7.6), v3(13.2, 0.0, 0.0)])?;
    b.go_through("green")?;
    b.path(&[v3(-4.6, 0.02, 0.0), v3(0.0, 0.02, 4.6), v3(0.0, 0.02, 20.0)])?;
    b.go_through("porter")?;
    b.path(&[v3(0.0, 0.02, -2.6), v3(2.4, 0.02, 0.0), v3(0.0, 0.02, 2.6), v3(0.0, 0.02, 9.0)])?;
    b.go_through("ride")?;
    // And home, if anybody wants to go.
    b.path(&[v3(-3.0, 0.0, -36.4), v3(-3.0, 0.0, -33.0), v3(-4.2, 0.0, -22.0), v3(-5.4, 0.0, -12.0), v3(-5.2, 0.0, -6.0)])
}
