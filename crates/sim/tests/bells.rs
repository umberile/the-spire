//! The three bells of the Exchange, had in any order and in no other way than
//! they are meant to be.
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::glam::{Vec2, Vec3};
use spire_sim::level::{Art, Iso};
use spire_sim::places;
use spire_sim::player::{Input, Player};
use spire_sim::sim::{Event, Sim};
use spire_sim::world::World;
use std::sync::{Arc, OnceLock};

mod scripts;
use scripts::exchange;

fn world() -> Arc<World> {
    static W: OnceLock<Arc<World>> = OnceLock::new();
    W.get_or_init(|| Arc::new(places::by_name("porch").unwrap())).clone()
}

fn at(area: &str, p: Vec3) -> Bot {
    let w = world();
    let mut sim = Sim::new(w.clone());
    for art in Art::ALL {
        sim.flags.insert(art.flag().into());
    }
    sim.chosen = Some(Art::Ignis);
    sim.player = Player::new(w.area_named(area).unwrap(), Iso::yaw(p, 0.0));
    sim.prev = sim.player;
    let mut b = Bot::new(sim);
    b.wait(0.3);
    b
}

/// Back to the clerk's end of the street, from wherever the last bell left you.
fn home(b: &mut Bot) -> Result<(), String> {
    if b.sim.world.areas[b.sim.player.area].name == "custom-house" {
        exchange::out_of_custom(b)?;
        exchange::go(b, &[v3(7.0, 0.0, 100.8), v3(2.4, 0.0, 100.8), v3(2.0, 0.0, 95.0), v3(1.0, 0.0, 86.0), v3(3.6, 0.0, 70.0), v3(4.4, 0.0, 62.0)])?;
    } else if b.sim.player.pos.z > 20.0 {
        exchange::go(b, &[v3(11.0, 0.0, 61.0), v3(4.4, 0.0, 61.0)])?;
    } else {
        return Ok(());
    }
    exchange::go(b, &[v3(5.4, 0.0, 54.0), v3(6.6, 0.0, 47.0), v3(6.9, 0.0, 30.0), v3(2.6, 0.0, 22.0), v3(0.0, 0.0, 15.6), v3(0.6, 0.0, 7.6)])
}

fn ring(b: &mut Bot, which: usize) -> Result<(), String> {
    home(b)?;
    match which {
        1 => exchange::market(b),
        2 => {
            exchange::go(b, &[v3(0.0, 0.0, 15.6), v3(2.6, 0.0, 22.0), v3(6.9, 0.0, 30.0), v3(6.6, 0.0, 47.0), v3(5.4, 0.0, 56.0), v3(6.6, 0.0, 61.0)])?;
            exchange::store(b)?;
            exchange::carry(b)
        }
        _ => exchange::custom(b),
    }
}

/// Each of the six ways round, from the gate to the boat.
fn round(order: [usize; 3]) {
    let mut b = at("exchange-porch", v3(0.0, 0.0, 0.8));
    let r = (|| {
        exchange::gate(&mut b)?;
        for (k, which) in order.into_iter().enumerate() {
            ring(&mut b, which).map_err(|e| format!("bell {which}: {e}"))?;
            // The bolts take their time.
            exchange::linger(&mut b, 4.0)?;
            if b.flag("vault-open") != (k == 2) {
                return Err(format!("the vault after {} bells", k + 1));
            }
        }
        exchange::to_the_hall(&mut b)?;
        exchange::vault(&mut b)?;
        exchange::belfry(&mut b)
    })();
    if let Err(e) = r {
        panic!("{order:?}: {e}\nafter {:?}", &b.seen[b.seen.len().saturating_sub(8)..]);
    }
    assert!(b.seen.iter().any(|e| matches!(e, Event::Finished)), "{order:?}: the boat did not finish it");
    assert!(!b.seen.iter().any(|e| matches!(e, Event::Led)), "{order:?}: seen out on the way");
    println!("{order:?} in {:.1} minutes", b.ticks as f32 / 3600.0);
}

#[test]
fn in_order() {
    round([1, 2, 3]);
}
#[test]
fn the_custom_house_second() {
    round([1, 3, 2]);
}
#[test]
fn the_tide_bell_first() {
    round([2, 1, 3]);
}
#[test]
fn the_market_last() {
    round([2, 3, 1]);
}
#[test]
fn the_custom_house_first() {
    round([3, 1, 2]);
}
#[test]
fn backwards() {
    round([3, 2, 1]);
}

/// Setting out at any other time finds all of the Auditors somewhere else, and
/// it can still be done.
#[test]
fn whenever_you_set_out() {
    std::thread::scope(|s| {
        for late in [4.0f32, 11.0, 19.0, 26.0, 37.0, 52.0] {
            s.spawn(move || {
                let mut b = at("exchange-porch", v3(0.0, 0.0, 0.8));
                b.wait(late);
                if let Err(e) = exchange::play(&mut b) {
                    panic!("{late} s late: {e}\nafter {:?}", &b.seen[b.seen.len().saturating_sub(8)..]);
                }
                assert!(!b.seen.iter().any(|e| matches!(e, Event::Led)), "{late} s late: seen out");
            });
        }
    });
}

/// All round the cage, by hand and by Manus, pulled and shoved, the bell stays
/// where it is until the cage has gone up; and somebody who tries is told why.
#[test]
fn the_caged_bell_stays_in_its_cage() {
    let cage = v3(-3.9, 0.0, -8.0);
    let (mut stands, mut told) = (0, 0);
    for k in 0..12 {
        for r in [1.45f32, 2.1] {
            let a = k as f32 * std::f32::consts::TAU / 12.0;
            let p = cage + v3(a.sin(), 0.0, a.cos()) * r;
            let mut b = at("bonded-store", p);
            if b.sim.player.pos.distance(p) > 0.4 {
                continue;
            }
            stands += 1;
            let i = b.body("tide-bell");
            let rest = b.sim.bodies[i].pos;
            b.look_at(rest).unwrap();
            for step in 0..3 {
                match step {
                    // By hand,
                    0 => b.press_use(),
                    // by Manus, drawn in,
                    1 => {
                        b.choose(Art::Manus).unwrap();
                        b.press_cast();
                        for _ in 0..14 {
                            b.tick(Input { wheel: -1, ..Default::default() });
                        }
                    }
                    // and shoved.
                    _ => b.press_throw(),
                }
                assert!(b.sim.held.is_none() && b.sim.mind.is_none(), "taken hold of from {p:.2}, step {step}");
                // Turn away and step back with whatever is in hand.
                for _ in 0..40 {
                    b.tick(Input { mv: Vec2::new(0.0, -1.0), look: Vec2::new(-0.02, 0.0), ..Default::default() });
                }
                let _ = b.walk_to(p, 0.2);
                let _ = b.look_at(rest);
            }
            assert!(b.sim.bodies[i].pos.distance(rest) < 0.05, "from {p:.2} it went to {}", b.sim.bodies[i].pos);
            assert!(!b.flag("cage-up"));
            told += b.seen.iter().any(|e| matches!(e, Event::Say(t) if t.contains("bars") || t.contains("cage"))) as u32;
        }
    }
    println!("{stands} places to stand, {told} of them told why");
    assert!(stands >= 12 && told * 2 > stands, "{stands} stands, {told} told");
}

/// Fire does not go through a lid. Opened with a note, the box burns as before,
/// which the six orders above do.
#[test]
fn the_shut_tin_keeps_its_cord() {
    for p in [v3(-3.4, 0.0, -5.6), v3(-1.0, 0.0, -5.0), v3(-4.6, 0.0, -4.2), v3(-2.0, 0.0, -3.0)] {
        let mut b = at("bonded-store", p);
        let cord = b.wick("weight-cord");
        let to = b.sim.wick_pos(cord).1;
        for _ in 0..3 {
            b.burn(to).unwrap();
            b.wait(1.0);
        }
        b.wait(3.0);
        assert!(!b.sim.wicks[cord].lit && !b.flag("cage-up"), "it burned through its lid from {p}");
        assert!(b.seen.iter().any(|e| matches!(e, Event::Say(t) if t.contains("tin"))), "nothing said, from {p}");
    }
}
