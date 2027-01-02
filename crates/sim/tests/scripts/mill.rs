//! The mill, over the river, up, through, up again, and a long way down.
use super::felling::{force, touch};
use glam::Vec3;
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::places::felling::mill::*;

type Res = Result<(), String>;

/// Across what will not always be a floor.
pub fn over(b: &mut Bot) -> Res {
    b.path(&[on(0.0, 31.0), on(1.4, 24.6)])?;
    b.use_thing("mill-river")?;
    b.path(&[on(0.4, 22.0), v3(1.0, 0.0, 18.0), v3(2.5, 0.0, 10.4), v3(2.5, 0.40, 8.4), v3(2.5, FLOOR, 5.2), v3(1.4, FLOOR, 3.2)])?;
    b.use_thing("mill-book")
}

/// Onto the sacks' way up, and ask the river for it.
pub fn hoist(b: &mut Bot) -> Res {
    b.path(&[v3(3.2, FLOOR, 1.6), HOIST])?;
    b.sing()?;
    b.need("river")?;
    b.wait(1.6);
    if b.sim.player.pos.y < LOFT - 0.1 {
        return Err(format!("not up: {}", b.place()));
    }
    b.path(&[v3(3.0, LOFT, -0.6), v3(2.0, LOFT, -1.0), v3(2.0, LOFT, -4.6)])
}

/// The belt on, and the rope off.
pub fn saw(b: &mut Bot) -> Res {
    b.path(&[on(-1.5, -7.2)])?;
    b.use_thing("mill-saw")?;
    b.path(&[on(0.3, -8.0)])?;
    force(b, BELT + v3(-0.8, -0.62, 0.85), "belt")?;
    b.wait(0.6);
    b.need("turning")?;
    b.burn(LOG + v3(0.34, 0.45, 0.45))?;
    b.need("log-loose")?;
    b.wait(1.8);
    b.need("sawn")?;
    b.wait(1.0);
    b.path(&[on(0.0, -9.6), v3(0.0, LOFT + 0.1, LOG.z), on(0.0, -14.1)])
}

/// Into the punt, and shut the door.
pub fn lock(b: &mut Bot) -> Res {
    b.path(&[on(0.9, -13.5), on(2.0, -13.3)])?;
    b.use_thing("mill-lock")?;
    b.path(&[v3(0.4, LOFT, -13.8), v3(0.0, LOFT, -14.4), v3(0.0, LOFT, -15.3), PUNT + v3(0.0, 0.0, 0.8)])?;
    force(b, v3(0.0, LOFT + 2.3, LOCK[1] + 0.6), "lock")?;
    b.wait(2.9);
    if b.sim.player.pos.y < HIGH - 0.2 {
        return Err(format!("not up: {}", b.place()));
    }
    b.path(&[PUNT + v3(0.0, HIGH - LOFT, -2.5), on(0.0, -25.0), on(2.2, -26.6)])
}

/// Mend it, get in, and keep your arms in.
pub fn ride(b: &mut Bot) -> Res {
    b.use_thing("mill-flume")?;
    b.path(&[on(1.8, -28.2), v3(1.8, HIGH + 0.40, -30.0)])?;
    let way = flume();
    touch(b, way.point(0.0) + v3(-0.2, 0.0, 0.3))?;
    if b.flag("boat") {
        return Err("it went with a piece missing".into());
    }
    b.path(&[on(1.8, -27.4), on(-2.4, -27.6), on(-3.6, -33.0)])?;
    let k = b.sim.world.parts.iter().position(|p| p.id == "flume span").unwrap();
    let at = b.sim.poses[k].p;
    force(b, at + Vec3::Y * 0.1, "span")?;
    b.wait(1.2);
    b.path(&[on(-2.4, -27.6), on(1.8, -27.4), v3(1.8, HIGH + 0.40, -30.0), v3(1.6, HIGH + 0.40, -30.4), way.point(0.0)])?;
    touch(b, way.point(1.2) + Vec3::Y * 0.05)?;
    b.need("boat")?;
    let k = b.sim.world.parts.iter().position(|p| p.id == "log boat").unwrap();
    for _ in 0..170 {
        b.wait(0.1);
        let (p, q) = (b.sim.player.pos, b.sim.poses[k].p);
        if p.distance(q) > 2.2 {
            return Err(format!("fell out at {q:.2}, and is at {p:.2}"));
        }
    }
    if b.sim.player.pos.z > FOOT + 2.0 {
        return Err(format!("left behind: {}", b.place()));
    }
    b.path(&[v3(1.7, 1.75, FOOT), on(1.7, FOOT - 3.4), on(0.0, OUT + 3.4)])
}

pub fn all(b: &mut Bot) -> Res {
    over(b)?;
    hoist(b)?;
    saw(b)?;
    lock(b)?;
    ride(b)
}
