//! Milestone 7, played by a scripted player with the real controls: the
//! Greenwood, a garden at a time and then all of it.
use spire_sim::bot::Bot;
use spire_sim::dials;
use spire_sim::geo::v3;
use spire_sim::level::{Art, Iso};
use spire_sim::places;
use spire_sim::player::{Input, Player};
use spire_sim::sim::{Event, Sim};
use spire_sim::works::Wisp;
use spire_sim::world::World;
use glam::Vec3;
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

#[test]
fn the_night_garden_can_be_let_out() {
    let mut b = at("night-garden", v3(13.6, 0.03, 0.0), 1.57);
    let r = greenwood::night(&mut b);
    ok(&b, "night garden", r);
}

/// All four, one after another, without going back over any of them; and what
/// opens then.
#[test]
fn it_is_five_when_all_four_are_agreed() {
    let mut b = at("porters-garden", v3(0.0, 0.03, 10.1), 0.0);
    let r = greenwood::agreed(&mut b);
    ok(&b, "all four gardens", r);
    b.wait(14.0);
    let n = b.seen.iter().filter(|e| matches!(e, Event::Bell { note, .. } if *note == 311.1)).count();
    assert_eq!(n, 5, "strokes");
    let r = greenwood::end_house(&mut b).and_then(|_| greenwood::lampman(&mut b));
    ok(&b, "and two houses", r);
}

/// A light can only be got to where five is from inside: looking in from the
/// arch, or from the next walk in, finds every other hour but not that one.
#[test]
fn the_front_way_is_not_opened_from_the_front() {
    let mut b = at("night-garden", v3(13.6, 0.03, 0.0), 1.57);
    let k = b.sim.world.dials.iter().position(|d| d.id == "night").unwrap();
    let mut nine = 0;
    for x in [13.9f32, 12.9, 12.0, 10.4, 9.4, 8.3] {
        for i in -8..=8 {
            for crouch in [false, true] {
                b.sim.player.pos = v3(x, 0.02, i as f32 * 0.14);
                b.sim.tick(&Input { crouch, ..Default::default() });
                for _ in 0..20 {
                    b.sim.tick(&Input { crouch, ..Default::default() });
                }
                for j in 0..36 {
                    let eye = b.sim.player.eye();
                    let to = v3(0.0, [0.7, 0.9, 1.0, 1.10, 1.14, 1.3][j % 6], -1.0 + 0.045 * j as f32) - eye;
                    b.sim.player.yaw = (-to.x).atan2(-to.z);
                    b.sim.player.pitch = (to.y / to.length()).asin();
                    b.sim.wisp = Some(Wisp { area: b.sim.player.area, pos: eye, vel: Vec3::ZERO, away: None, age: 1.0 });
                    b.sim.tick(&Input { crouch, throw: true, ..Default::default() });
                    let Some(l) = b.sim.wisp.as_mut() else { continue };
                    let Some(there) = l.away else { continue };
                    l.pos = there;
                    b.sim.tick(&Input { crouch, ..Default::default() });
                    let h = b.sim.hours[k];
                    nine += dials::within(h.to, 19.5, 22.4) as usize;
                    assert!(!dials::within(h.to, 16.0, 18.0), "a light at {there:.2}, sent from {eye:.2}, says {:.1}", h.to);
                }
            }
        }
    }
    println!("nine {nine} times");
    assert!(nine > 200, "and nine is not hard to find: {nine}");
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

/// Only the oak, for whoever has the crank.
#[test]
fn the_oak_can_be_climbed_to_the_sky() {
    let mut b = at("the-green", v3(-11.0, 0.03, -20.0), 0.0);
    b.sim.flags.insert("five".into());
    let r = greenwood::lampman(&mut b).and_then(|_| greenwood::oak(&mut b));
    ok(&b, "up the oak", r);
    let r = greenwood::loft(&mut b);
    ok(&b, "and the day put away", r);
    let r = greenwood::down(&mut b);
    ok(&b, "and down with the sun", r);
    let r = greenwood::well(&mut b);
    ok(&b, "and down the well", r);
}
