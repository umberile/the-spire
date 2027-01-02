//! What is trained up a wall.

use crate::geo::*;
use crate::level::*;
use crate::places::gothic::Tint;
use crate::rng::Rng;
use crate::world::World;
use glam::{Quat, Vec3};

/// All of it is planted when it is done.
#[derive(Default)]
pub struct Hedges {
    /// Round what, and what grows there.
    all: Vec<(Vec3, Foliage)>,
}

impl Hedges {
    /// Leaves on something trained along a wall: so many to a place, about
    /// `r` round it, facing `n`.
    #[allow(clippy::too_many_arguments)]
    pub fn trained(&mut self, at: &[Vec3], n: Vec3, r: f32, l: f32, many: usize, sort: usize, green: Tint, seed: u64) {
        let mut q = Rng::new(seed);
        let c = at.iter().copied().sum::<Vec3>() / at.len() as f32;
        let mut g = Foliage { sway: 0.015, ..Default::default() };
        for p in at {
            for _ in 0..many {
                let tone = q.range(0.78, 1.22);
                g.tint = [green[0] * tone * q.range(0.9, 1.3), green[1] * tone, green[2] * tone];
                g.open = q.range(0.65, 1.0);
                let along = v3(q.s(), q.s() + 0.2, q.s()).normalize_or(Vec3::Y);
                let along = (along - n * along.dot(n) * 0.6 + n * 0.15).normalize_or(Vec3::Y);
                let p = *p + v3(q.s(), q.s(), q.s()) * r;
                // Never in the wall behind.
                let p = p + n * (0.03 - (p - at[0]).dot(n)).max(0.0);
                let lit = (n + Vec3::Y * 0.4 + v3(q.s(), q.s(), q.s()) * 0.35).normalize();
                let face = (n + v3(q.s(), q.s(), q.s()) * 0.45).normalize();
                g.hang(p - along * l * 0.45 - c, along, face, lit, l * q.range(0.75, 1.25), -0.08, sort);
            }
        }
        self.all.push((c, g));
    }

    pub fn plant(self, w: &mut World, area: usize) {
        for (c, g) in self.all {
            let seed = w.leaves.len() as u64;
            let leaves = w.grow(g, seed);
            w.areas[area].groves.push(Grove { name: "ivy", wood: None, bare: 0.0, leaves, reach: 9.0, inst: vec![(Iso::new(c, Quat::IDENTITY), 1.0, 1.0)], on: None });
        }
    }
}
