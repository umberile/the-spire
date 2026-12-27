//! The valley underfoot, with a keyboard and a mouse: the great stair, the
//! paving before the doors, and getting near enough to people to hear them.
use spire_sim::bot::Bot;
use spire_sim::geo::{v2, v3};
use spire_sim::places::approach::{self, axis};
use spire_sim::player::Input;
use spire_sim::sim::Sim;
use spire_sim::world::World;
use std::sync::{Arc, LazyLock};

static VALLEY: LazyLock<Arc<World>> = LazyLock::new(|| Arc::new(approach::build()));

/// Everybody's first arrival. The bottom step used to be higher than anyone
/// can step, so you were held against it and then thrown up on to it.
#[test]
fn the_great_stair_is_climbed_without_a_jolt() {
    let mut bad = vec![];
    for sprint in [false, true] {
        for x in [-18.0f32, -14.0, -9.0, -5.0, -2.0, -0.7, 0.0, 1.0, 3.0, 6.0, 12.0, 18.0] {
            let mut b = Bot::new(Sim::new(VALLEY.clone()));
            b.sim.player.pos = v3(x, 5.9, 56.0);
            b.sim.player.yaw = 0.0;
            b.wait(0.5);
            let (mut worst, mut air, mut longest, mut n) = (0.0f32, 0, 0, 0);
            // As far as the plinths, which is over a good deal of the paving.
            while b.sim.player.pos.z > 19.0 {
                let eye = b.sim.player.eye().y;
                b.tick(Input { mv: v2(0.0, 1.0), sprint, ..Default::default() });
                worst = worst.max((b.sim.player.eye().y - eye).abs());
                air = if b.sim.player.grounded { 0 } else { air + 1 };
                longest = longest.max(air);
                n += 1;
                if n > 2400 || x.abs() > 15.0 && b.sim.player.pos.z < 41.0 {
                    break;
                }
            }
            println!("x {x:5.1} sprint {sprint:5}: {n} ticks, {longest} at most in the air, worst rise {worst:.3}");
            if longest > 0 || worst > 0.09 || b.sim.player.pos.z > 41.0 {
                bad.push(format!("x {x} sprint {sprint}: {longest} ticks in the air, {worst:.3} m in one, got to {:.1}", b.sim.player.pos));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// All six who have something to say can be walked up to from in front and
/// spoken to, and nobody has to be spoken to from inside their coat.
#[test]
fn everybody_in_the_camps_can_be_spoken_to() {
    let mut b = Bot::new(Sim::new(VALLEY.clone()));
    for (id, u, z) in [("prior", -9.2f32, 109.6f32), ("novice", -14.9, 110.8), ("lorn", -16.0, 113.9), ("marrable", 10.4, 119.7), ("counter", 17.2, 115.2), ("sitter", 19.8, 121.9)] {
        let at = v3(axis(z) + u, 0.0, z);
        // Round by the road, as somebody would who had just come down it.
        b.sim.player.pos = b.sim.world.areas[0].spawn.p.with_x(axis(140.0)).with_z(140.0).with_y(6.0);
        b.wait(0.8);
        if u < 0.0 {
            b.walk_to(v3(axis(108.0) - 5.5, 0.0, 108.0), 0.5).unwrap();
        } else {
            b.walk_to(v3(axis(121.0) + 7.0, 0.0, 121.0), 0.5).unwrap();
        }
        b.walk_to(at, 0.35).unwrap_or_else(|e| panic!("{id}: {e}"));
        b.use_thing(id).unwrap_or_else(|e| panic!("{id}: {e}"));
        b.wait(0.3);
    }
}
