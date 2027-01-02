//! The fair: round, up, over, down, up again, and a cup of tea.
use super::felling::{force, touch};
use glam::Vec3;
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::places::felling::fair::*;

type Res = Result<(), String>;

pub fn gallopers(b: &mut Bot) -> Res {
    b.path(&[on(0.0, 30.0), on(1.8, 24.6)])?;
    b.use_thing("fair-bill")?;
    b.path(&[on(0.0, 21.4), RIDE + v3(0.0, DECK, 3.2)])?;
    touch(b, RIDE + v3(0.1, 1.5, 0.9))?;
    b.need("gallop")?;
    b.wait(4.4);
    b.path(&[RIDE + v3(0.0, DECK, -4.2), on(0.0, 7.4)])
}

pub fn engine(b: &mut Bot) -> Res {
    b.path(&[on(-2.6, 3.0), on(-5.4, -5.6)])?;
    b.use_thing("fair-engine")?;
    force(b, BELT + v3(0.25, 0.42 + 0.60, 1.05), "belt-on")?;
    b.path(&[on(-9.0, -7.8), on(-13.2, -9.0), on(-13.2, -11.9)])?;
    b.burn(FIRE)?;
    b.wait(0.5);
    b.need("fair:engine")
}

pub fn wheel(b: &mut Bot) -> Res {
    b.path(&[on(-13.2, -9.0), on(-7.0, -6.6), on(0.0, -7.2), v3(0.0, 0.35, HUB.z + 0.1)])?;
    touch(b, v3(0.74, 1.0, HUB.z - 0.3))?;
    b.need("wheel")?;
    b.wait(11.6);
    if b.sim.player.pos.y < TOP - 0.1 {
        return Err(format!("not up: {}", b.place()));
    }
    b.path(&[v3(0.0, TOP, HUB.z - ARM), v3(0.0, TOP, SLIDE.z + 0.9), v3(0.0, TOP, SLIDE.z)])
}

pub fn slide(b: &mut Bot) -> Res {
    let at = |t: f32| chute(t).0(2.2);
    b.path(&[v3(0.2, TOP, SLIDE.z - 1.3), at(0.03), at(0.08), at(0.14), at(0.20), at(0.25)])?;
    force(b, chute(0.42).0(2.2) + FELL, "slide-whole")?;
    b.wait(2.2);
    for k in 5..=19 {
        b.path(&[at(0.05 * k as f32 + 0.02)])?;
    }
    b.path(&[on(0.0, -23.9)])
}

pub fn boats(b: &mut Bot) -> Res {
    b.path(&[on(1.3, -23.7)])?;
    b.use_thing("fair-swing")?;
    b.path(&[on(0.0, -24.4), BOAT])?;
    touch(b, BOAT + v3(0.62, 0.7, -0.5))?;
    b.need("swing")?;
    b.wait(2.8);
    b.path(&[v3(0.0, BROW, BANK - 1.0), on(0.0, -36.6)])
}

/// In at the front of the ghost train and out at the back.
pub fn train(b: &mut Bot) -> Res {
    use spire_sim::places::felling::train::{by, CANDLE, ONE, SPIDER, TWO};
    b.path(&[on(DOORS.0, -36.8)])?;
    b.go_through("train")?;
    b.path(&[v3(0.2, 0.0, -1.2)])?;
    b.use_thing("train-rules")?;
    b.path(&[by(1.9, 0.0, 0.0), by(ONE.0, 0.0, 0.22)])?;
    touch(b, by(ONE.0, 0.60, 0.7))?;
    b.need("train:one")?;
    b.wait(9.2);
    // Out at the back of it, and round.
    b.path(&[by(ONE.1 - 1.5, 0.0, 0.0), by(ONE.1 - 1.3, -1.3, 0.0), by(ONE.1 + 0.6, -1.3, 0.0)])?;
    b.use_thing("jaws")?;
    touch(b, SPIDER)?;
    b.need("train:spider")?;
    b.wait(1.6);
    b.path(&[by(ONE.1 + 1.5, -0.5, 0.0), by(ONE.1 + 4.6, -0.3, 0.0), v3(19.4, 0.0, -15.6)])?;
    b.use_thing("train-fire")?;
    b.burn(CANDLE)?;
    b.need("train:doors")?;
    b.wait(1.3);
    b.path(&[by(TWO.0 - 1.6, 0.0, 0.0), by(TWO.0, 0.0, 0.22)])?;
    touch(b, by(TWO.0, 0.60, 0.7))?;
    b.need("train:two")?;
    b.wait(10.4);
    b.path(&[by(TWO.1 - 1.5, 0.0, 0.0), by(TWO.1 - 1.4, -0.9, 0.0)])?;
    b.use_thing("gentleman")?;
    b.path(&[by(TWO.1 - 1.3, 1.3, 0.0), by(TWO.1 + 1.0, 1.3, 0.0), by(TWO.1 + 1.6, 0.0, 0.0)])?;
    b.go_through("out")
}

pub fn tea(b: &mut Bot) -> Res {
    b.path(&[on(DOORS.1, -42.8), on(-1.6, -44.7)])?;
    b.use_thing("fair-bench")?;
    touch(b, CUP)?;
    b.need("tea-down")?;
    b.wait(1.0);
    b.need("evening")?;
    b.wait(3.0);
    b.need("well-open")
}

pub fn well(b: &mut Bot) -> Res {
    use spire_sim::places::felling::well::{GATE, PLUMB};
    b.path(&[on(3.0, -45.1), WELL + v3(0.0, 0.06, 2.9), WELL + v3(0.0, 0.86, 1.15)])?;
    b.wait(1.5);
    b.walk(WELL + v3(0.0, 0.86, 0.0), 0.05, 4.0, |s| s.world.areas[s.player.area].name == "under-the-well")?;
    b.wait(2.0);
    b.need("under-the-well")?;
    b.path(&[v3(0.0, -4.4, -2.9)])?;
    // The last rose there is.
    let n = b.sim.world.areas.iter().position(|a| a.name == "under-the-well").unwrap();
    let rose = b.sim.world.roses.iter().position(|r| r.area == n).unwrap();
    b.plumb_to(rose)?;
    b.wait(1.5);
    b.need("in-the-quarter")?;
    b.path(&[v3(0.0, -0.6, PLUMB - 2.6), v3(0.0, -0.6, GATE + 2.0)])?;
    b.use_thing("the-rail")?;
    let _ = Vec3::ZERO;
    Ok(())
}
