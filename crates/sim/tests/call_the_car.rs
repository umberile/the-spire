//! The car of the Ascension Chamber answers a note sung where anybody would
//! sing one: in front of its own shut gate, below and above.
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::glam::Vec2;
use spire_sim::level::{Art, Iso};
use spire_sim::places::{self, chamber::TOP};
use spire_sim::player::{Input, Player};
use spire_sim::sim::Sim;
use std::sync::Arc;

mod scripts;
use scripts::ascent::{area, wake};

#[test]
fn the_car_hears_you_from_its_gate() {
    let w = Arc::new(places::by_name("chamber").unwrap());
    let mut sim = Sim::new(w.clone());
    for art in [Art::Ignis, Art::Manus, Art::Vox] {
        sim.flags.insert(art.flag().into());
    }
    sim.chosen = Some(Art::Ignis);
    let mut b = Bot::new(sim);
    let car = w.part("car-0").unwrap();
    // Woken, and sent up from behind the pen without the traveller.
    wake(&mut b)
        .and_then(|_| b.path(&[v3(3.4, 0.0, -9.6), v3(3.4, 0.0, -14.4), v3(0.4, 0.0, -14.9)]))
        .and_then(|_| b.sing())
        .unwrap_or_else(|e| panic!("{e}"));
    b.wait(80.0);
    assert_eq!(b.sim.parts[car].x, 1.0, "it did not go up");
    // Nose to the gate, and half a step back from it.
    b.path(&[v3(3.4, 0.0, -14.4), v3(3.4, 0.0, -8.0), v3(0.0, 0.0, -8.2)]).unwrap();
    let _ = b.walk(v3(0.0, 0.0, -10.5), 0.1, 2.0, |_| false);
    assert!((-9.6..-9.2).contains(&b.sim.player.pos.z), "not at the gate: {}", b.place());
    b.sing().unwrap();
    assert!(!b.flag("ascend"), "it did not hear, from {}", b.place());
    b.wait(80.0);
    assert_eq!(b.sim.parts[car].x, 0.0, "it did not come down");

    // The same at the top, a little further off.
    let top = w.areas.iter().position(|a| a.name == "landing").unwrap();
    b.sim.player = Player::new(top, Iso::yaw(v3(0.0, TOP + 0.02, -8.9), 0.0));
    b.sim.prev = b.sim.player;
    b.wait(0.5);
    assert_eq!(area(&b), "landing");
    b.look_at(v3(0.0, TOP + 1.4, -12.0)).unwrap();
    b.sing().unwrap();
    assert!(b.flag("ascend"), "it did not hear at the top, from {}", b.place());
}

/// Walking in at the top, at any pace and from either side, nobody's foot goes
/// down between the landing and the car.
#[test]
fn the_step_into_the_car_is_whole() {
    let w = Arc::new(places::by_name("chamber").unwrap());
    let car = w.part("car-3").unwrap();
    let top = w.areas.iter().position(|a| a.name == "landing").unwrap();
    let mut b = Bot::new(Sim::new(w.clone()));
    b.sim.flags.insert("ascend".into());
    // It goes up by itself, and the gates draw back.
    b.wait(80.0);
    assert_eq!(b.sim.parts[car].x, 1.0, "the car is not there");
    for x in [-0.4f32, 0.0, 0.3] {
        for from in [-8.6f32, -8.9, -9.13, -9.4] {
            for sprint in [false, true] {
                b.sim.player = Player::new(top, Iso::yaw(v3(x, TOP + 0.02, from), 0.0));
                b.sim.prev = b.sim.player;
                b.wait(0.3);
                for _ in 0..180 {
                    b.tick(Input { mv: Vec2::Y, sprint, ..Default::default() });
                    let p = b.sim.player.pos;
                    assert!(p.y > TOP - 0.06, "from {x}, {from}, running {sprint}: {}", b.place());
                    if p.z < -11.6 {
                        break;
                    }
                }
                assert!(b.sim.player.pos.z < -11.4, "stuck on the way in from {x}, {from}, running {sprint}: {}", b.place());
            }
        }
    }
}
