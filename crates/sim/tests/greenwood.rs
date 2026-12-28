//! Milestone 7, played by a scripted player with the real controls: the
//! Greenwood, a garden at a time and then all of it.
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::{Art, Iso};
use spire_sim::places;
use spire_sim::player::Player;
use spire_sim::sim::Sim;
use spire_sim::world::World;
use std::sync::{Arc, OnceLock};

mod scripts;
use scripts::greenwood;

fn wood() -> Arc<World> {
    static WOOD: OnceLock<Arc<World>> = OnceLock::new();
    WOOD.get_or_init(|| Arc::new(places::by_name("greenwood").unwrap())).clone()
}

/// At a spot in a named place, knowing what somebody would know by then.
fn at(area: &str, p: glam::Vec3, yaw: f32) -> Bot {
    let w = wood();
    let mut sim = Sim::new(w.clone());
    for art in Art::ALL {
        sim.flags.insert(art.flag().into());
    }
    sim.chosen = Some(Art::Ignis);
    let a = w.areas.iter().position(|a| a.name == area).unwrap();
    sim.player = Player::new(a, Iso::yaw(p, yaw));
    sim.prev = sim.player;
    Bot::new(sim)
}

fn ok(b: &Bot, what: &str, r: Result<(), String>) {
    if let Err(e) = r {
        panic!("{what}: {e}\nafter {:?}", &b.seen[b.seen.len().saturating_sub(8)..]);
    }
    println!("{what}: {:.1} minutes", b.ticks as f32 / 3600.0);
}

#[test]
fn the_porters_garden_can_be_left_at_five() {
    let mut b = at("porters-garden", v3(0.0, 0.03, 10.1), 0.0);
    let r = greenwood::porter(&mut b).and_then(|_| greenwood::porter_five(&mut b));
    ok(&b, "porter's garden", r);
}

#[test]
fn the_water_garden_can_be_brought_to_five() {
    let mut b = at("water-garden", v3(0.0, 0.03, 12.6), 0.0);
    let r = greenwood::water(&mut b);
    ok(&b, "water garden", r);
}

#[test]
fn the_orchard_can_be_told_the_time() {
    let mut b = at("the-green", v3(0.0, 0.03, 12.6), 0.0);
    let r = greenwood::orchard(&mut b);
    ok(&b, "orchard", r);
}

/// What an hour does to things is looked up in order.
#[test]
fn hours_are_written_down_in_order() {
    use spire_sim::level::Drive;
    for p in &wood().parts {
        if let Drive::Hours(_, t) = p.by {
            assert!(t.windows(2).all(|k| k[0].0 < k[1].0) && t.iter().all(|k| (0.0..24.0).contains(&k.0)), "{} has its hours out of order", p.id);
        }
    }
}
/// A light sent along the ground at a kerb floats over it, and is not half
/// in it, where the dial keeps losing it.
#[test]
fn a_light_sent_at_a_kerb_stays_clear_of_the_ground() {
    let mut b = at("orchard", v3(8.6, 0.2, 5.7), 0.0);
    b.sim.flags.insert("orchard-blade".into());
    b.wait(3.0);
    let r = greenwood::send(&mut b, v3(-1.4, 0.15, 1.5));
    ok(&b, "a light at the kerb", r);
    for _ in 0..60 {
        b.wait(0.2);
        let l = b.sim.wisp.unwrap().pos;
        assert!(l.y > 0.18, "it has sunk to {l:.2}");
    }
}

#[test]
fn bees_let_nobody_in_by_day() {
    for blade in [false, true] {
        let mut b = at("orchard", v3(4.4, 0.03, -6.95), 1.57);
        if blade {
            b.sim.flags.insert("orchard-blade".into());
        }
        b.wait(2.0);
        assert!(b.walk(v3(0.9, 0.0, -6.95), 0.3, 6.0, |_| false).is_err(), "walked in past the bees, blade {blade}: {}", b.place());
    }
}
