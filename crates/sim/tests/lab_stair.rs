//! The stair behind the laboratory's gate is earned: nobody gets over the wall
//! beside it, whatever they stand on and whenever they jump.
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::glam::{Quat, Vec2, Vec3};
use spire_sim::level::Iso;
use spire_sim::places::{self, laboratory::PLATE, library::GY};
use spire_sim::player::{Input, Player};
use spire_sim::sim::Sim;
use spire_sim::world::World;
use std::sync::Arc;

/// The face of the wall is at 9.6 and the stair begins at 9.9.
const OVER: f32 = 9.75;

fn stand(w: &Arc<World>, at: Vec3) -> Bot {
    let mut b = Bot::new(Sim::new(w.clone()));
    b.sim.player = Player::new(0, Iso::yaw(at, 0.0));
    b.sim.prev = b.sim.player;
    b
}

/// Run at the wall from here and jump: every sixth tick is tried, tapped and
/// held, walking and running. Comes back with how it was done, if it was.
fn try_it(w: &Arc<World>, crates: &[Vec3], from: Vec3, aim: Vec3) -> Option<String> {
    for sprint in [false, true] {
        for held in [false, true] {
            for hop in (0..52).step_by(6) {
                let mut b = stand(w, from);
                for (k, at) in crates.iter().enumerate() {
                    let i = b.body(["lab-crate-1", "lab-crate-2", "lab-crate-3"][k]);
                    b.sim.bodies[i].pos = *at;
                    b.sim.bodies[i].rot = Quat::IDENTITY;
                }
                let e = b.sim.player.eye();
                b.look_at(v3(aim.x, e.y, aim.z)).unwrap();
                for t in 0..110 {
                    let jump = if held { t >= hop } else { (hop..hop + 3).contains(&t) };
                    b.tick(Input { mv: Vec2::Y, sprint, jump, ..Default::default() });
                    if b.sim.player.pos.x > OVER && b.sim.player.pos.z > -11.3 {
                        return Some(format!("from {from:.2}, sprint {sprint}, held {held}, jump at {hop}: {}", b.place()));
                    }
                }
            }
        }
    }
    None
}

#[test]
fn nobody_hops_over_to_the_stair() {
    let w = Arc::new(places::by_name("laboratory").unwrap());
    // From the floor, all along the low end, straight and slantwise.
    for k in 0..5 {
        let z = -11.0 + 0.9 * k as f32;
        for slant in [-1.2f32, 0.0, 1.2] {
            assert_eq!(try_it(&w, &[], v3(8.2, 0.02, z), v3(12.0, 0.0, z + slant)), None);
        }
    }
    // From the plate, from the box the chain goes into, and off the notice beside it.
    for from in [PLATE + v3(0.95, 0.1, 0.0), v3(9.2, 0.18, -11.05), v3(7.62, 1.22, -8.35)] {
        for z in [-10.6f32, -8.8] {
            assert_eq!(try_it(&w, &[], from, v3(12.0, 0.0, z)), None);
        }
    }
}

/// All three crates in one pile is as high as anybody can get without Manus.
#[test]
fn nor_from_the_top_of_all_the_crates() {
    let w = Arc::new(places::by_name("laboratory").unwrap());
    for z in [-10.6f32, -9.7, -8.8, -7.9, -7.0] {
        for x in [9.33f32, 8.9] {
            let pile = [0.262f32, 0.784, 1.306].map(|y| v3(x, y, z));
            let mut b = stand(&w, v3(x, 1.6, z));
            for (k, at) in pile.iter().enumerate() {
                let i = b.body(["lab-crate-1", "lab-crate-2", "lab-crate-3"][k]);
                b.sim.bodies[i].pos = *at;
                b.sim.bodies[i].rot = Quat::IDENTITY;
            }
            b.wait(0.5);
            assert!(b.sim.player.pos.y > 1.5, "the pile does not hold: {}", b.place());
            assert_eq!(try_it(&w, &pile, v3(x, 1.6, z), v3(12.0, 0.0, z)), None);
        }
    }
}

/// Nor by way of the lamp that hangs over them. From wherever the crates put
/// somebody, no jump ends on it.
#[test]
fn nor_by_way_of_the_lamp() {
    let w = Arc::new(places::by_name("laboratory").unwrap());
    let lamp = w.wicks.iter().filter(|k| k.id.starts_with("lab-sconce")).map(|k| k.pos).find(|p| p.x > 9.0 && (p.z + 6.6).abs() < 0.4).expect("the lamp has gone");
    // As they are found, and in one pile, close under it and a run-up away.
    let mut tries = vec![(vec![], v3(8.66, 1.1, -5.45))];
    for (x, z) in [(9.2f32, -6.3f32), (9.0, -5.9), (8.7, -6.6), (8.6, -7.3)] {
        tries.push(([0.262f32, 0.784, 1.306].map(|y| v3(x, y, z)).to_vec(), v3(x, 1.6, z)));
    }
    for (pile, top) in tries {
        for z in [-7.0f32, -6.6, -6.3] {
            assert_eq!(try_it(&w, &pile, top, v3(12.0, 0.0, z)), None);
            for hop in (0..40).step_by(4) {
                let mut b = stand(&w, top);
                for (k, at) in pile.iter().enumerate() {
                    let i = b.body(["lab-crate-1", "lab-crate-2", "lab-crate-3"][k]);
                    (b.sim.bodies[i].pos, b.sim.bodies[i].rot) = (*at, Quat::IDENTITY);
                }
                let e = b.sim.player.eye();
                b.look_at(v3(lamp.x, e.y, z)).unwrap();
                for t in 0..110 {
                    b.tick(Input { mv: Vec2::Y, sprint: true, jump: t >= hop, ..Default::default() });
                    assert!(!b.sim.player.grounded || b.sim.player.pos.y < 2.2, "up on the lamp from {top}, jumping at {hop}: {}", b.place());
                }
            }
        }
    }
}

/// Somebody who got over while it could still be done, and saved there, is not
/// shut in: the door at the top is open and the corner stair goes down.
#[test]
fn the_stair_itself_is_no_trap() {
    let w = Arc::new(places::by_name("laboratory").unwrap());
    let mut b = stand(&w, v3(10.95, 0.02, -10.8));
    b.wait(0.3);
    b.walk_to(v3(10.95, GY, -1.6), 0.3).unwrap();
    b.walk_to(v3(7.5, GY, -1.3), 0.3).unwrap();
    assert!((b.sim.player.pos.y - GY).abs() < 0.05, "{}", b.place());
}
