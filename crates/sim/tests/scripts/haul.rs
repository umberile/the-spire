//! The Haul, from the lane to the far side of the split.
use super::felling::{force, touch};
use glam::Vec3;
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::places::felling::haul::*;

type Res = Result<(), String>;

/// Let the carriage finish, which opens the hurdle; then ride it back up.
pub fn carriage(b: &mut Bot) -> Res {
    b.path(&[on(0.0, 36.0)])?;
    force(b, CAR + v3(0.0, -0.1, 0.9), "carriage")?;
    b.wait(1.4);
    b.path(&[on(0.3, 31.0), on(0.4, 27.0), on(2.6, 25.9)])?;
    b.use_thing("haul-orders")?;
    b.path(&[on(0.6, 21.5), CAR + DOWN + v3(0.0, 0.0, 0.3)])?;
    touch(b, CAR + DOWN + v3(0.0, 0.0, -0.5))?;
    b.wait(1.4);
    if b.sim.player.pos.y < 2.2 {
        return Err(format!("the carriage went without them: {}", b.place()));
    }
    b.path(&[v3(2.0, DECK, 16.8), v3(2.0, DECK, 16.1), v3(2.0, STEPS[1], 13.6), on(2.0, 11.0)])
}

/// The voice turns everything over, and so does the second one.
pub fn loads(b: &mut Bot) -> Res {
    b.path(&[on(-2.2, 6.0), on(-3.2, 2.6)])?;
    b.use_thing("haul-book")?;
    b.path(&[on(0.0, 2.0), on(4.0, -8.4)])?;
    b.use_thing("haul-loads")?;
    b.path(&[on(3.3, -9.6), on(LOAD_X, -10.9), v3(LOAD_X, LOW, LOADS)])?;
    // By itself it goes nowhere.
    touch(b, v3(LOAD_X, LOW, LOADS - 0.7))?;
    if b.flag("up-load") {
        return Err("one load went without the other".into());
    }
    b.sing()?;
    b.wait(1.6);
    b.need("birch")?;
    if b.flag("up-load") {
        return Err("it went up through the birch".into());
    }
    b.sing()?;
    b.wait(2.2);
    if b.flag("birch") || !b.flag("up-load") || b.sim.player.pos.y < STEPS[2] - 0.1 {
        return Err(format!("not up: {}", b.place()));
    }
    b.path(&[v3(LOAD_X, STEPS[2], -14.3), on(2.6, -15.6)])
}

/// Stand on the marks, and drop half a ton on the other end.
pub fn plank(b: &mut Bot) -> Res {
    b.path(&[on(2.6, -16.4)])?;
    b.use_thing("haul-plank")?;
    b.path(&[on(2.4, -19.0), on(1.6, -22.4), on(0.0, -22.4), v3(0.0, STEPS[2] + 0.15, -21.3)])?;
    force(b, v3(0.0, STEPS[2] + 3.5, PLANK.z + LONG - 0.42), "butt")?;
    b.wait(2.2);
    if b.sim.player.pos.y < STEPS[3] - 0.2 {
        return Err(format!("not thrown far enough: {}", b.place()));
    }
    Ok(())
}

/// Up the jib on end, and over with it.
pub fn jib_over(b: &mut Bot) -> Res {
    b.path(&[on(2.0, -28.6)])?;
    b.use_thing("haul-jib")?;
    b.path(&[on(0.0, -29.3)])?;
    b.plumb(jib(HEEL + 1.45, 0.0))?;
    for a in [-1.0f32, 3.0, 7.0, 11.0, 13.4] {
        b.walk_to(jib(a, 0.0), 0.5)?;
    }
    touch(b, jib(14.6, 0.0))?;
    b.wait(2.4);
    b.need("jib")?;
    b.upright()?;
    b.wait(0.6);
    b.walk(on(0.0, -49.5), 0.6, 6.0, |_| false)?;
    if b.sim.player.pos.z > -47.0 {
        return Err(format!("not across: {}", b.place()));
    }
    Ok(())
}

pub fn out(b: &mut Bot) -> Res {
    b.path(&[on(0.0, -53.0), on(0.0, -55.5)])
}

pub fn all(b: &mut Bot) -> Res {
    carriage(b)?;
    loads(b)?;
    plank(b)?;
    jib_over(b)?;
    out(b)
}
