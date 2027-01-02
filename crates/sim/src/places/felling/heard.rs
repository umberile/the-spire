//! What there is to hear in the Greenwood, which all afternoon is nothing: no
//! bird, no branch, no leaf. Only what somebody has set going makes a noise.
//! Then there is an evening, and everything that had been about to sing sings.

use super::{fair, train};
use crate::geo::*;
use crate::harbour::{Drone, Droning, Life, Wild};
use crate::world::World;
use glam::Vec3;

pub fn build(w: &mut World) {
    let at = |n: &str| w.area_named(n).unwrap();
    let (glade, crown, mill, green, ghosts, street, shore) = (0, at("the-crown"), at("the-mill"), at("the-fair"), at("the-ghost-train"), at("under-the-well"), at("the-landing"));
    let mut put = |area: usize, pos: Vec3, life: Life, every: f32, late: f32, when: &'static [&'static str]| w.wild.push(Wild { area, pos, life, every, late, when, until: "" });
    const LATE: &[&str] = &["evening"];
    // It has had four hours to think of something.
    put(green, v3(-11.0, fair::BROW + 9.0, -50.0), Life::Blackbird { new: true }, 6.4, 0.35, LATE);
    put(glade, v3(9.0, 11.0, -6.0), Life::Blackbird { new: true }, 8.1, 0.35, LATE);
    for (area, p) in [(green, v3(26.0, 14.0, -66.0)), (shore, v3(-20.0, 13.0, -26.0)), (crown, v3(24.0, 16.0, -30.0))] {
        put(area, p, Life::Owl, 33.0, 0.70, LATE);
    }
    // One to a yard or two of bracken, and none of them together.
    for (area, spots) in [
        (green, [v3(-9.0, fair::BROW, -46.0), v3(9.6, fair::BROW, -44.5), v3(3.0, fair::BROW, -53.0), v3(-10.5, 0.2, 9.0)]),
        (glade, [v3(-8.0, 0.2, 8.0), v3(7.5, 0.2, 14.0), v3(-6.0, 0.2, -26.0), v3(9.0, 0.2, -31.0)]),
        (crown, [v3(-6.0, 6.2, 2.0), v3(5.0, 6.2, -8.0), v3(-4.0, 6.2, -20.0), v3(6.5, 6.2, -25.0)]),
        (shore, [v3(-4.6, 4.0, -19.0), v3(4.8, 4.2, -24.0), v3(-4.4, 4.0, -28.0), v3(6.0, 3.6, -11.0)]),
    ] {
        for (i, p) in spots.into_iter().enumerate() {
            put(area, p, Life::Cricket, [1.13, 0.94, 1.31, 1.02][i], [0.12, 0.30, 0.06, 0.22][i], LATE);
        }
    }
    // Lath and canvas, in the dark.
    for (k, s) in [9.0f32, 24.0, 41.0].into_iter().enumerate() {
        put(ghosts, train::by(s, 1.9, 2.4), Life::Timber, 19.0 + 6.0 * k as f32, 0.8, &[]);
    }
    // Everybody is at home in the street, with the lamps lit.
    for (k, (x, z)) in [(-5.4f32, -14.0f32), (5.4, -27.0), (-5.4, -41.0)].into_iter().enumerate() {
        put(street, v3(x, -13.0, z), Life::Talk([1, 0, 0][k]), 21.0 + 4.0 * k as f32, 0.85, &[]);
    }
    w.drones.push(Droning { area: mill, pos: v3(-2.4, -0.6, 1.0), drone: Drone::Race, near: 7.0, when: &["river"], until: "" });
}
