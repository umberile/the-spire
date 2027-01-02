//! The Slip, from the yard to the far side of the leap.
use super::felling::{force, touch};
use glam::Vec3;
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::places::felling::slip::*;

type Res = Result<(), String>;

/// Let it go off, go in by the hole, and have it back in the air from inside.
pub fn shot(b: &mut Bot) -> Res {
    b.path(&[on(0.0, 32.0), on(-2.6, 29.0)])?;
    b.use_thing("slip-book")?;
    b.path(&[on(1.6, 27.6)])?;
    b.use_thing("slip-orders")?;
    b.path(&[on(0.2, 27.0)])?;
    force(b, v3(0.0, 1.6, BAR + 1.1), "shot")?;
    b.wait(1.2);
    b.path(&[on(0.0, 23.0), on(0.0, 16.8), on(2.6, 13.8)])?;
    force(b, v3(0.0, 2.0, BAR - 1.1), "shot").or_else(|_| {
        // Nothing is left there to aim at: one of the stones will do.
        let k = b.sim.world.parts.iter().position(|p| p.id == "shot-3").unwrap();
        let at = b.sim.poses[k].p;
        force(b, at - Vec3::Y * 0.1, "shot")
    })?;
    b.wait(1.2);
    if b.flag("shot") {
        return Err("it would not go back".into());
    }
    b.path(&[on(0.2, 17.6)])?;
    for i in 0..STAIR {
        b.walk_to(stair(i), 0.45)?;
    }
    b.path(&[on(0.9, 3.0)])
}

/// One rock up, and the other down, and the fin between them.
pub fn fin(b: &mut Bot) -> Res {
    b.path(&[on(1.4, -1.6)])?;
    b.use_thing("slip-rocks")?;
    b.path(&[on(-1.4, -3.6), LIFT[0].0])?;
    touch(b, LIFT[0].0 + v3(0.0, 0.0, -0.9))?;
    b.wait(1.9);
    b.need("rock-up")?;
    b.path(&[LIFT[0].1 + v3(0.9, 0.0, -0.6), LIFT[1].1 + v3(0.0, 0.0, 0.2)])?;
    touch(b, LIFT[1].1 + v3(0.0, 0.0, -1.0))?;
    b.wait(1.9);
    b.need("rock-down")?;
    b.path(&[on(0.0, -16.4)])
}

/// The last to land goes back first.
pub fn pile(b: &mut Bot) -> Res {
    b.path(&[on(-1.9, -15.8)])?;
    b.use_thing("slip-pile")?;
    b.path(&[on(0.0, -17.0)])?;
    force(b, PILE[0].0 + v3(0.0, -0.5, 0.7), "pile-first-up").err().ok_or("the bottom one came out first")?;
    for (i, flag) in [(2, "pile-third-up"), (1, "pile-second-up"), (0, "pile-first-up")] {
        force(b, PILE[i].0 + v3(0.0, -0.4, 0.7), flag)?;
        b.wait(0.4);
    }
    b.wait(1.0);
    b.path(&[on(0.0, -21.0), on(0.0, -25.4)])
}

/// Down the hill, over the edge, and no hands.
pub fn ride(b: &mut Bot) -> Res {
    b.path(&[on(1.3, -25.8)])?;
    b.use_thing("slip-last")?;
    b.path(&[on(0.0, -26.8), leap().point(0.0)])?;
    touch(b, leap().point(0.0) + v3(0.0, 0.0, -1.1))?;
    b.wait(4.4);
    if b.sim.player.pos.z > -55.0 {
        return Err(format!("left behind: {}", b.place()));
    }
    b.path(&[on(0.4, -60.0), on(0.0, -63.2)])
}

pub fn all(b: &mut Bot) -> Res {
    shot(b)?;
    fin(b)?;
    pile(b)?;
    ride(b)
}
