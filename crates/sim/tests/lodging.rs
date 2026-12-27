//! Milestone 5, played by a scripted player with the real controls: a night
//! in Room 712, the corridor that comes round, and the way out over the roof.
use spire_sim::bot::Bot;
use spire_sim::level::{Art, Iso};
use spire_sim::places::{self, landing};
use spire_sim::player::Player;
use spire_sim::geo::v3;
use spire_sim::sim::{Event, Sim};
use spire_sim::world::World;
use std::sync::{Arc, OnceLock};

mod scripts;
use scripts::lodging;

/// Outside the door of 712, knowing what somebody would know by then.
fn start() -> Bot {
    static TOWER: OnceLock<Arc<World>> = OnceLock::new();
    let w = TOWER.get_or_init(|| Arc::new(places::tower())).clone();
    let mut sim = Sim::new(w.clone());
    let a = w.areas.iter().position(|a| a.portals.iter().any(|p| p.name == "712") && a.name != "seventh-floor").unwrap();
    for art in [Art::Ignis, Art::Manus, Art::Vox] {
        sim.flags.insert(art.flag().into());
    }
    sim.chosen = Some(Art::Ignis);
    sim.player = Player::new(a, Iso::yaw(landing::DOOR - v3(0.0, 0.0, 1.0), 0.0));
    sim.prev = sim.player;
    Bot::new(sim)
}

fn ok(b: &Bot, r: Result<(), String>) {
    if let Err(e) = r {
        panic!("{e}\nafter {:?}", &b.seen[b.seen.len().saturating_sub(6)..]);
    }
}

#[test]
fn the_lodging_can_be_finished() {
    let mut b = start();
    let r = lodging::play(&mut b);
    ok(&b, r);
    assert!(b.seen.iter().any(|e| matches!(e, Event::Finished)), "the gate did not finish it");
    println!("finished in {:.1} minutes of play", b.ticks as f32 / 3600.0);
}

/// In the Atrium by the chapel's door, with the key and what the chapel teaches.
fn after_chapel() -> Bot {
    let mut b = start();
    let w = b.sim.world.clone();
    let a = w.areas.iter().position(|a| a.name == "atrium").unwrap();
    for f in [Art::Gravitas.flag(), "exchange-key"] {
        b.sim.flags.insert(f.into());
    }
    b.sim.player = Player::new(a, Iso::yaw(v3(11.0, 0.02, 0.0), 0.0));
    b.sim.prev = b.sim.player;
    b
}

#[test]
fn there_is_another_way_up() {
    let mut b = after_chapel();
    let r = lodging::on_to_the_wall(&mut b).and_then(|_| lodging::by_the_south_wall(&mut b)).and_then(|_| lodging::to_the_gate(&mut b));
    ok(&b, r);
}

/// Left as it is found, the slate drops you on the painted night, which is
/// the wrong side of the roof. Nothing is lost by it.
#[test]
fn the_slate_as_you_found_it() {
    let mut b = after_chapel();
    let r = lodging::on_to_the_wall(&mut b).and_then(|_| {
        let slate = lodging::plate(&b, 2);
        b.path(&[v3(-13.0, 14.0, 4.2), v3(-13.0, 13.2, 0.4), v3(-13.0, 13.4, -2.35)])?;
        b.plumb_to(slate)
    });
    ok(&b, r);
    assert!(b.sim.player.up().y < -0.99 && b.sim.player.pos.y > 37.0, "{}", b.place());
    let r = b.upright();
    ok(&b, r);
    assert!(b.sim.player.up().y > 0.99, "{}", b.place());
    let r = b.walk_to(v3(-9.9, 0.0, 5.0), 0.4);
    ok(&b, r);
}

/// Let go over the Well and you are put back where you last stood firm.
#[test]
fn nobody_is_lost_down_the_well() {
    let mut b = after_chapel();
    let r = lodging::on_to_the_wall(&mut b).and_then(|_| lodging::by_the_stair(&mut b));
    ok(&b, r);
    let r = b.path(&[v3(4.0, 35.0, 6.9)]).and_then(|_| b.look_at(v3(4.0, 30.0, 0.0)));
    ok(&b, r);
    // Over the rail, and away.
    for _ in 0..90 {
        b.tick(spire_sim::player::Input { mv: spire_sim::glam::Vec2::Y, sprint: true, jump: true, ..Default::default() });
    }
    b.press_throw();
    b.wait(14.0);
    assert!(b.sim.player.grounded && b.sim.player.pos.y > -4.0, "{}", b.place());
}

/// A game saved on a wall opens again on the same wall.
#[test]
fn saved_on_a_wall() {
    let mut b = after_chapel();
    let r = lodging::on_to_the_wall(&mut b);
    ok(&b, r);
    let json = serde_json::to_string(&b.sim.save()).unwrap();
    let back = Sim::load(b.sim.world.clone(), &serde_json::from_str(&json).unwrap()).unwrap();
    assert_eq!(b.sim.digest(), back.digest(), "a saved game came back different");
    let mut b = Bot::new(back);
    let r = lodging::by_the_stair(&mut b).and_then(|_| lodging::to_the_gate(&mut b));
    ok(&b, r);
}

/// A game saved by the version before the Lodging was built, on the landing
/// with everything done, goes on from there.
#[test]
fn a_game_saved_before_the_lodging_was_built_goes_on() {
    let w = start().sim.world.clone();
    let old = serde_json::from_str(include_str!("saves/first-landing.json")).unwrap();
    let mut b = Bot::new(Sim::load(w, &old).unwrap());
    // The card on the door has been read already, so by now the room is ready.
    b.wait(1.0);
    assert!(b.flag("room-ready"));
    let r = lodging::play(&mut b);
    ok(&b, r);
    assert!(b.seen.iter().any(|e| matches!(e, Event::Finished)), "the gate did not finish it");
}
