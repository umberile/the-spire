//! Who and what is heard in the Exchange once it can be heard at all.

use super::above::WATER;
use super::town::BED;
use crate::geo::v3;
use crate::harbour::{Haunt, Life};
use crate::world::World;
use glam::Vec3;

/// `street` and `above` are the numbers of those two places in `w`.
pub fn build(w: &mut World, street: usize, above: usize) {
    // Behind every window with somebody at it, whoever that sounds like.
    for (n, p) in w.areas[street].pieces.iter().filter(|p| p.name.starts_with("onlooker")).enumerate() {
        w.haunts.push(Haunt { area: street, pos: (p.lo + p.hi) * 0.5, life: Life::Talk([0, 1, 0, 1, 2, 1, 0][n % 7]) });
    }
    let mut put = |area: usize, pos: Vec3, life: Life| w.haunts.push(Haunt { area, pos, life });
    // The ship in the street, and the boats.
    for p in [v3(-4.2, BED + 2.0, 38.0), v3(1.4, BED + 1.4, 42.0), v3(5.2, BED + 0.4, 18.6), v3(-6.0, BED + 0.4, 60.0), v3(4.6, BED + 0.4, 82.0)] {
        put(street, p, Life::Timber);
    }
    // Her two masts, and others behind the houses.
    for p in [v3(1.85, BED + 10.0, 42.9), v3(4.0, BED + 11.7, 36.7), v3(-34.0, BED + 14.0, 74.0), v3(36.0, BED + 13.0, 104.0)] {
        put(street, p, Life::Rigging);
    }
    // Over the roofs, and past the end of the street, there is more harbour than anybody sees.
    for (p, hz) in [(v3(-62.0, 6.0, 34.0), 440.0), (v3(70.0, 9.0, 72.0), 523.3), (v3(-55.0, 12.0, 128.0), 392.0), (v3(24.0, 6.0, -52.0), 587.3)] {
        put(street, p, Life::Bell(hz));
    }
    // Up in the air, the boat, her rope, and the city coming up through the water.
    put(above, v3(2.1, WATER + 0.3, 8.0), Life::Timber);
    put(above, v3(1.0, WATER + 1.4, 6.8), Life::Rigging);
    for (p, who) in [(v3(-14.0, WATER - 12.0, -16.0), 0), (v3(11.0, WATER - 12.0, -20.0), 1), (v3(3.0, WATER - 13.0, -24.0), 2)] {
        put(above, p, Life::Talk(who));
    }
    for (p, hz) in [(v3(-40.0, WATER - 14.0, -60.0), 392.0), (v3(52.0, WATER - 14.0, -48.0), 523.3)] {
        put(above, p, Life::Bell(hz));
    }
}
