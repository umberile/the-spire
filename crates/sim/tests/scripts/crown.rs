//! The Bald Crown, and the old level under it.
use super::felling::{force, touch};
use glam::Vec3;
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::places::felling::crown::*;
use spire_sim::places::felling::level as under;

type Res = Result<(), String>;

fn cloud(b: &Bot) -> Vec3 {
    let k = b.sim.world.parts.iter().position(|p| p.id == "cloud").unwrap();
    b.sim.poses[k].p
}

/// Rain on it.
pub fn heath(b: &mut Bot) -> Res {
    b.path(&[on(0.0, 28.0), on(1.6, 24.8)])?;
    b.use_thing("crown-orders")?;
    b.path(&[on(0.0, 19.0), on(0.0, 15.6)])?;
    let at = cloud(b);
    force(b, at + v3(0.0, -7.5, 2.5), "rain")?;
    b.wait(0.9);
    b.need("heath-out")?;
    b.path(&[on(0.0, 12.0), on(0.0, 7.0), on(1.0, 2.0)])
}

/// The cloud over the oak, the rain out of the way, and then the lightning.
pub fn strike(b: &mut Bot) -> Res {
    b.path(&[on(3.3, -5.0)])?;
    b.use_thing("crown-oak")?;
    b.path(&[on(1.0, -1.0)])?;
    let at = cloud(b);
    force(b, at + v3(0.0, 1.0, -4.0), "cloud")?;
    b.wait(2.2);
    // Not in the wet.
    let bolt = cloud(b) + v3(0.6, -3.2, 6.05);
    force(b, bolt, "bolt").err().ok_or("it struck a wet oak")?;
    b.sing()?;
    if b.flag("rain") {
        return Err("the rain would not go back up".into());
    }
    force(b, bolt, "bolt")?;
    b.wait(0.9);
    b.need("struck")
}

/// Put it out, and go through the middle of it.
pub fn oak(b: &mut Bot) -> Res {
    b.sing()?;
    b.need("oak-out")?;
    b.path(&[on(0.0, -5.0), on(0.0, -9.6), on(0.0, -12.8), OAK, on(0.0, -18.6), on(-1.8, -19.4)])
}

/// Burn the knot, and let it go once more.
pub fn kite(b: &mut Bot) -> Res {
    b.use_thing("crown-kite")?;
    b.path(&[on(0.6, -20.4)])?;
    b.burn(on(PEG.x, PEG.z) + v3(0.15, 0.95, -0.12))?;
    b.need("kite-loose")?;
    force(b, KITE, "kite")?;
    b.wait(1.2);
    b.path(&[on(0.0, -25.0), on(0.0, -28.8)])?;
    b.go_through("down")
}

/// Down the shaft, by way of the wall.
pub fn shaft(b: &mut Bot) -> Res {
    b.path(&[v3(0.3, 0.0, -2.8)])?;
    b.use_thing("level-orders")?;
    b.path(&[v3(0.0, 0.0, -9.0), v3(0.0, 0.0, under::NEAR + 0.9)])?;
    b.plumb(under::PLATE)?;
    b.walk_to(v3(0.0, -5.2, under::FAR), 0.5)?;
    touch(b, v3(0.0, under::PLUG, -17.6))?;
    b.wait(1.4);
    b.need("plug")?;
    b.walk_to(v3(0.0, under::DOWN + 1.6, under::FAR), 0.6)?;
    b.upright()?;
    b.path(&[v3(0.0, under::DOWN, -16.6), v3(0.0, under::DOWN, -12.0)])
}

/// Let the roof come in, and go over it.
pub fn roof(b: &mut Bot) -> Res {
    b.path(&[v3(-0.1, under::DOWN, -9.6)])?;
    b.use_thing("level-roof")?;
    b.path(&[v3(0.0, under::DOWN, -8.6)])?;
    force(b, v3(0.1, under::DOWN + 1.1, under::FALL), "roof")?;
    b.wait(0.9);
    b.need("roof")?;
    b.path(&[v3(0.0, under::DOWN + 0.5, under::FALL), v3(0.0, under::DOWN, -1.0), v3(0.0, under::DOWN, 4.4)])
}

pub fn all(b: &mut Bot) -> Res {
    heath(b)?;
    strike(b)?;
    oak(b)?;
    kite(b)?;
    shaft(b)?;
    roof(b)
}
