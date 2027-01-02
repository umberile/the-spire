//! What the scripted players do, a stretch at a time. Each test file uses the
//! part it needs, and `whole.rs` plays them one after another.
#![allow(dead_code)]
pub mod approach;
pub mod ascent;
pub mod exchange;
pub mod felling;
pub mod crown;
pub mod haul;
pub mod mill;
pub mod fair;
pub mod house;
pub mod shore;
pub mod slip;
pub mod town;
pub mod greenwood;
pub mod lodging;
pub mod vestibule;
pub mod wing;

use spire_sim::bot::Bot;
use spire_sim::geo::v3;

/// From the pass, with nothing in your hands, to the top of the first city.
pub fn whole(b: &mut Bot) -> Result<(), String> {
    approach::play(b)?;
    // The chapel's candle has come all this way in the hand. Leave it here.
    b.walk_to(v3(1.6, 0.0, -2.4), 0.3)?;
    b.look_at(v3(1.6, 0.0, -4.4))?;
    b.press_use();
    b.wait(1.0);
    vestibule::play(b)?;
    b.go_through("warm gate")?;
    wing::play(b)?;
    b.go_through("great door")?;
    ascent::wake(b)?;
    ascent::into_the_car(b)?;
    ascent::ride(b, true)?;
    ascent::arrive(b)?;
    lodging::play(b)?;
    exchange::play(b)?;
    greenwood::play(b)
}
