//! The things put there for people who wander off, found by a scripted player
//! on foot. None of them may be out of reach, and none may get in the way.
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::{Art, Iso};
use spire_sim::places::approach::axis;
use spire_sim::places::chamber::TOP;
use spire_sim::places::library::{GY, LONG};
use spire_sim::places;
use spire_sim::player::Player;
use spire_sim::sim::Sim;
use spire_sim::world::World;
use std::sync::{Arc, OnceLock};

fn at(area: &str, x: f32, y: f32, z: f32) -> Bot {
    // Built once and shared: it is big.
    static TOWER: OnceLock<Arc<World>> = OnceLock::new();
    let w = TOWER.get_or_init(|| Arc::new(places::tower())).clone();
    let a = w.areas.iter().position(|a| a.name == area).unwrap();
    let mut sim = Sim::new(w);
    for art in [Art::Ignis, Art::Manus, Art::Vox] {
        sim.flags.insert(art.flag().into());
    }
    sim.chosen = Some(Art::Vox);
    sim.player = Player::new(a, Iso::yaw(v3(x, y, z), 0.0));
    sim.prev = sim.player;
    let mut b = Bot::new(sim);
    b.wait(0.4);
    b
}

/// Walks there and has a look, as many times as there are things to be said.
fn see(b: &mut Bot, x: f32, z: f32, ids: &[&str]) {
    let y = b.sim.player.pos.y;
    b.walk_to(v3(x, y, z), 0.3).unwrap_or_else(|e| panic!("{ids:?}: {e}"));
    for id in ids {
        for _ in 0..3 {
            b.use_thing(id).unwrap_or_else(|e| panic!("{id}: {e}"));
            b.wait(0.3);
        }
    }
}

#[test]
fn what_is_off_the_road() {
    let road = |u: f32, z: f32| (axis(z) + u, z);
    let mut b = at("approach", axis(306.0), 8.0, 306.0);
    let mut go = |u: f32, z: f32, ids: &[&str]| {
        let (x, z) = road(u, z);
        see(&mut b, x, z, ids);
    };
    go(-9.6, 301.4, &["grave-bolt"]);
    go(-8.4, 285.2, &["grave-twice"]);
    go(0.0, 290.0, &[]);
    go(0.0, 274.6, &[]);
    go(6.6, 274.4, &["grave-young"]);
    go(9.0, 274.8, &["grave-father"]);
    go(12.4, 274.6, &["grave-old"]);
    go(24.0, 281.0, &[]);
    go(48.0, 269.4, &[]);
    go(53.4, 268.8, &["fallen-note", "rope"]);
    go(50.6, 272.0, &[]);
    go(53.6, 274.2, &["silk"]);
    assert!(b.read("fallen-note"));

    let mut b = at("approach", axis(118.0) - 6.0, 6.5, 118.0);
    let (x, z) = road(-19.6, 113.8);
    see(&mut b, axis(116.0) - 8.0, 115.6, &[]);
    see(&mut b, axis(109.4) - 8.0, 109.4, &[]);
    see(&mut b, axis(109.0) - 19.0, 109.0, &[]);
    see(&mut b, x, z, &[]);
    see(&mut b, axis(113.4) - 22.7, 113.4, &["frog"]);

    let mut b = at("approach", 3.0, 9.0, 38.0);
    see(&mut b, 7.2, 41.2, &["yoke"]);
}

#[test]
fn what_is_in_the_house() {
    let mut b = at("lost-property", 0.0, 0.05, -16.5);
    see(&mut b, -1.4, -16.9, &["saucer"]);
    // Too dark to read by, until the brazier is going.
    b.choose(Art::Ignis).unwrap();
    let fire = b.sim.wick_pos(b.wick("warm-dark")).1;
    b.burn(fire).unwrap();
    b.wait(1.0);
    see(&mut b, -2.2, -16.8, &["improve"]);
    assert!(b.read("improve"));
    let mut b = at("library", 0.0, 0.05, -2.2);
    see(&mut b, -4.9, -2.4, &["returns"]);
    assert!(b.read("returns"));
    let mut b = at("library", 5.95, 0.05, -14.0);
    see(&mut b, 6.0, -17.4, &[]);
    see(&mut b, 7.4, -17.6, &["slip"]);
    let mut b = at("laboratory", 0.0, 0.05, -2.0);
    see(&mut b, -1.6, -5.6, &[]);
    see(&mut b, -2.6, -5.6, &["pills", "reckoning", "skin"]);
    assert!(b.read("reckoning"));
    let mut b = at("library", -2.4, 0.05, -2.6);
    see(&mut b, -3.7, -2.0, &["exchanges"]);
    assert!(b.read("exchanges"));
    let mut b = at("library", -8.65, GY + 0.05, -36.0);
    see(&mut b, -8.5, -LONG + 1.8, &["wine"]);
    let mut b = at("chamber", 0.0, 0.05, -2.6);
    see(&mut b, -4.2, -4.6, &["seclusion"]);
}

/// It answers a voice, like anything else that rings, and will take a weight.
#[test]
fn what_is_leaning_on_the_rail() {
    let mut b = at("landing", 4.0, TOP + 0.02, -2.6);
    see(&mut b, 7.4, -2.6, &["sword-leaning"]);
    let k = b.sim.world.part("sword").unwrap();
    b.look_at(v3(8.7, TOP + 0.7, -1.5)).unwrap();
    b.sing().unwrap();
    b.wait(4.0);
    assert_eq!(b.sim.parts[k].x, 1.0, "it did not lie down");
    b.use_thing("sword-lying").unwrap();
    // Up on to it from the end, and there it stays.
    b.walk_to(v3(6.6, TOP, -1.5), 0.2).unwrap();
    b.walk_to(v3(7.9, TOP + 0.35, -1.5), 0.12).unwrap();
    b.wait(1.0);
    let y = b.sim.player.pos.y - TOP;
    assert!((0.28..0.45).contains(&y), "standing at {y:.2}");
}

/// Nobody is hurt, buried or flung over the rail by standing in its way.
#[test]
fn standing_where_it_comes_down() {
    for (x, z) in [(7.9f32, -1.5f32), (8.3, -1.5), (7.2, -1.4), (8.5, -1.9), (8.5, -1.1)] {
        let mut b = at("landing", x, TOP + 0.02, z);
        b.look_at(v3(8.75, TOP + 0.9, -1.5)).unwrap();
        b.sing().unwrap();
        b.wait(4.0);
        let k = b.sim.world.part("sword").unwrap();
        assert_eq!(b.sim.parts[k].x, 1.0, "stuck, from {x}, {z}");
        let p = b.sim.player.pos;
        assert!((p.y - TOP) < 0.5 && (p.y - TOP) > -0.05 && p.x < 8.75, "from {x}, {z} to {p}");
        b.walk_to(v3(5.0, TOP, -2.0), 0.3).unwrap_or_else(|e| panic!("from {x}, {z}: {e}"));
    }
}
