//! In off the sea: over a wave, past a cart, and through six yards of winter.
use super::felling::{force, touch};
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::places::felling::shore::*;

type Res = Result<(), String>;

/// From the boards to the top of the sea wall.
pub fn wave(b: &mut Bot) -> Res {
    b.path(&[v3(-0.2, DECK, 18.4)])?;
    b.use_thing("ferry-book")?;
    b.path(&[v3(0.0, DECK, 16.8), on(0.0, 14.6)])?;
    b.need("greenwood-landing")?;
    force(b, v3(0.0, 1.4, 7.1), "wave")?;
    b.wait(2.2);
    b.path(&[on(-3.6, 11.9)])?;
    b.use_thing("lacquer-box")?;
    b.path(&[on(0.0, 11.6), on(LOW.x, 10.6), LOW + v3(0.0, 0.205, 0.0)])?;
    touch(b, LOW + v3(1.20, 0.5, 0.0))?;
    b.wait(2.4);
    if b.flag("wave") || b.sim.player.pos.y < TOP - 0.1 {
        return Err(format!("not on the wave: {}", b.place()));
    }
    b.path(&[on(LOW.x, 2.0)])
}

pub fn road(b: &mut Bot) -> Res {
    b.path(&[on(0.0, 1.4), on(-4.6, 1.5)])?;
    b.use_thing("shore-card")?;
    b.path(&[on(-2.0, -1.6), on(1.9, -4.6)])?;
    b.use_thing("shore-toll")?;
    b.path(&[on(1.6, -6.3)])?;
    touch(b, BAR + v3(4.3, 0.42, 0.0))?;
    b.need("toll-up")?;
    b.wait(1.2);
    force(b, on(0.3, CART + 1.5) + v3(0.0, 1.2, 0.0), "cart")?;
    b.wait(2.8);
    b.path(&[on(1.9, -7.2), on(0.0, -9.6), on(0.0, -15.6)])
}

pub fn snow(b: &mut Bot) -> Res {
    b.use_thing("shore-snow")?;
    b.burn(on(FIRE.x + 0.12, FIRE.y) + v3(0.0, 0.84, 0.0))?;
    b.wait(0.4);
    b.need("thawed")?;
    b.wait(2.2);
    b.path(&[on(-0.3, -19.0), on(-0.2, -21.4)])?;
    b.use_thing("wood-lamp-post")?;
    b.path(&[on(-0.2, -25.0), on(1.2, -29.4), on(5.2, -34.0), on(9.9, -36.4)])?;
    b.go_through("on")
}
