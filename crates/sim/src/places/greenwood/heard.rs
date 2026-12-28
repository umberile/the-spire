//! What there is to hear in the Greenwood. All afternoon it is one blackbird,
//! saying one thing. It has been saying it since the bargain.

use super::oak;
use crate::geo::*;
use crate::harbour::{Drone, Droning, Life, Wild};
use crate::world::World;
use glam::Vec3;

/// Which area is which.
pub struct Where {
    pub porter: usize,
    pub green: usize,
    pub water: usize,
    pub orchard: usize,
    pub night: usize,
    pub loft: usize,
    pub street: usize,
    pub ride: usize,
}

pub fn build(w: &mut World, a: &Where) {
    let mut put = |area: usize, pos: Vec3, life: Life, every: f32, late: f32, when: &'static [&'static str], until: &'static str| w.wild.push(Wild { area, pos, life, every, late, when, until });
    let top = oak::AT + v3(1.5, 13.5, 1.0);
    put(a.green, top, Life::Blackbird { new: false }, 14.0, 0.0, &[], "evening");
    // The first thing it has had to say about anything since. It goes on until
    // somebody is down to hear it, and a little after.
    put(a.green, top, Life::Blackbird { new: true }, 6.4, 0.35, &["evening"], "well-open");
    put(a.green, v3(-31.0, 15.0, 22.0), Life::Pigeon, 41.0, 0.0, &[], "evening");
    put(a.ride, v3(16.0, 14.0, -16.0), Life::Pigeon, 33.0, 0.0, &[], "evening");

    // One to a yard or two of long grass, and none of them together.
    let mut crickets = |area: usize, when: &'static [&'static str], at: &[(f32, f32, f32)]| {
        for (i, (x, y, z)) in at.iter().enumerate() {
            put(area, v3(*x, y + 0.08, *z), Life::Cricket, [1.13, 0.94, 1.31, 1.02, 1.21][i % 5], [0.12, 0.30, 0.06, 0.22, 0.16][i % 5], when, "");
        }
    };
    crickets(a.green, &["green:night"], &[(-9.0, 0.0, 6.5), (10.5, 0.0, 9.0), (-12.5, 0.0, -8.0), (3.0, 0.0, 13.5), (14.5, 0.0, -3.0)]);
    crickets(a.porter, &["porter:night"], &[(-5.5, 0.0, 3.5), (5.8, 0.0, -4.0), (4.4, 0.0, 6.5)]);
    crickets(a.orchard, &["orchard:sleep", "orchard-blade"], &[(-8.5, 0.0, 8.0), (6.0, 0.0, 9.5), (10.5, 0.0, -9.0), (-3.0, 0.0, -10.5)]);
    crickets(a.night, &["night:dark"], &[(9.3, 0.0, 8.0), (-9.0, 0.0, 4.6), (0.5, 0.0, -9.3), (5.6, 0.0, -5.6), (13.0, 0.0, -11.5)]);
    crickets(a.water, &["night"], &[(-9.5, 0.0, 9.0), (9.0, 0.0, 8.5), (-6.5, 0.0, -12.0)]);
    crickets(a.ride, &["night"], &[(-6.0, 0.9, -3.0), (6.5, 1.0, -13.0), (-5.0, 1.0, -24.0), (3.5, 0.6, 6.5)]);

    // On the hedge, where it can be seen; and another, a long way into the trees.
    put(a.night, v3(2.1, 2.75, -3.78), Life::Owl, 27.0, 0.55, &["night:dark"], "");
    put(a.green, v3(38.0, 12.0, -30.0), Life::Owl, 36.0, 0.70, &["green:night"], "");
    put(a.ride, v3(-22.0, 11.0, -20.0), Life::Owl, 31.0, 0.70, &["night"], "");

    // Rope and boards, over the sky.
    let up = super::loft::hatch().p;
    let (x, y, z) = (up.x, super::loft::OVER, up.z);
    put(a.loft, v3(x + 6.0, y + 3.0, z + 3.0), Life::Timber, 23.0, 0.8, &[], "");
    put(a.loft, v3(x - 7.0, y + 4.0, z - 4.0), Life::Rigging, 31.0, 0.8, &[], "");

    // Everybody is at home in the street, with the lamps lit.
    for (k, (x, z)) in [(-5.4f32, -14.0f32), (5.4, -27.0), (-5.4, -41.0)].into_iter().enumerate() {
        put(a.street, v3(x, -13.0, z), Life::Talk([1, 0, 0][k]), 21.0 + 4.0 * k as f32, 0.85, &[], "");
    }

    w.drones.push(Droning { area: a.water, pos: v3(6.65, 0.1, -14.4), drone: Drone::Race, near: 6.0, when: &["water:runs"], until: "" });
}
