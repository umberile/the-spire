//! One clearing of the Felling, played by a scripted player with the real
//! controls.
use glam::Vec3;
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::{Art, Iso};
use spire_sim::places::felling::{folly, tree};
use spire_sim::player::Player;
use spire_sim::works::Aim;
use spire_sim::places;
use spire_sim::sim::{Event, Sim};
use std::sync::Arc;

mod scripts;
use scripts::{crown, fair, felling, haul, house, mill, shore, slip, town};

fn start() -> Bot {
    Bot::new(Sim::new(Arc::new(places::by_name("felling").unwrap())))
}
fn ok(b: &Bot, what: &str, r: Result<(), String>) {
    if let Err(e) = r {
        panic!("{what}: {e}\nafter {:?}", &b.seen[b.seen.len().saturating_sub(8)..]);
    }
    assert_eq!(b.rescued(), 0, "{what}: somebody had to be put back");
    println!("{what}: {:.1} minutes", b.ticks as f32 / 3600.0);
}

#[test]
fn the_felling_can_be_finished() {
    let mut b = start();
    let n = b.sim.world.areas.iter().position(|a| a.name == "the-ride").unwrap();
    b.sim.player = Player::new(n, b.sim.world.areas[n].spawn);
    for (what, f) in [
        ("the wave", shore::wave as fn(&mut Bot) -> _),
        ("the road", shore::road),
        ("the snow", shore::snow),
        ("lane", felling::lane),
        ("bridge", felling::bridge),
        ("gap", felling::gap),
        ("ride", felling::ride),
        ("seat", felling::seat),
        ("out of the court", felling::out),
        ("the carriage", haul::carriage),
        ("the two loads", haul::loads),
        ("the plank", haul::plank),
        ("the jib", haul::jib_over),
        ("out of the haul", haul::out),
        ("into the slip", |b| b.go_through("on")),
        ("the shot", slip::shot),
        ("the fin", slip::fin),
        ("the pile", slip::pile),
        ("the leap", slip::ride),
        ("onto the crown", |b| b.go_through("on")),
        ("the heath", crown::heath),
        ("the strike", crown::strike),
        ("the oak", crown::oak),
        ("the kite", crown::kite),
        ("the shaft", crown::shaft),
        ("the roof", crown::roof),
        ("out of the level", |b| b.go_through("on")),
        ("over the river", mill::over),
        ("the hoist", mill::hoist),
        ("the saw", mill::saw),
        ("the lock", mill::lock),
        ("the flume", mill::ride),
        ("into the town", |b| b.go_through("on")),
        ("the washing", town::washing),
        ("the ascent", town::ascent),
        ("the weight", town::turned),
        ("the tree", town::down),
        ("in at the window", |b| b.go_through("window")),
        ("the stairs", house::stairs),
        ("the key", house::key),
        ("the agreement", house::agreement),
        ("up the lane", |b| b.go_through("on")),
        ("the gallopers", fair::gallopers),
        ("the engine", fair::engine),
        ("the wheel", fair::wheel),
        ("the slide", fair::slide),
        ("the boats", fair::boats),
        ("the ghost train", fair::train),
        ("the tea", fair::tea),
        ("down the well", fair::well),
    ] {
        let r = f(&mut b);
        ok(&b, what, r);
    }
}

/// At a spot in it, with some of it done.
fn at(p: Vec3, done: &[&str]) -> Bot {
    let mut sim = Sim::new(Arc::new(places::by_name("felling").unwrap()));
    sim.flags.extend(done.iter().map(|f| f.to_string()));
    sim.player = Player::new(0, Iso::yaw(p, 0.0));
    sim.prev = sim.player;
    let mut b = Bot::new(sim);
    // Everything gets to where it is going, and then the traveller is put there.
    b.wait(2.5);
    b.sim.player = Player::new(0, Iso::yaw(p, 0.0));
    b.sim.prev = b.sim.player;
    b.seen.clear();
    b.wait(0.2);
    b
}
fn said(b: &Bot, what: &str) -> bool {
    b.seen.iter().any(|e| matches!(e, Event::Say(s) if s.contains(what)))
}

#[test]
fn a_roped_tree_does_not_fall() {
    let mut b = at(v3(0.0, 1.98, 5.0), &[]);
    felling::touch(&mut b, tree::on(1.3, 0.0)).unwrap();
    assert!(!b.flag("tree") && said(&b, "roped"), "{:?}", b.seen);
}

#[test]
fn nobody_drops_a_tree_on_themselves() {
    let mut b = at(felling::on(0.3, -21.0), &["rope-gone"]);
    assert!(felling::force(&mut b, tree::on(22.0, 0.0) - Vec3::Y * 1.3, "tree").is_err());
    assert!(said(&b, "where it would land"), "{:?}", b.seen);
    // Nor leaves.
    let mut b = at(felling::on(2.2, -20.5), &["rope-gone"]);
    assert!(felling::force(&mut b, folly::FOOT + v3(1.2, 0.5, 0.0), "gust").is_err());
    assert!(said(&b, "where they would land"), "{:?}", b.seen);
}

/// Whichever way things are left, they can be put right from where one is.
#[test]
fn nothing_is_out_of_reach_from_the_court() {
    for (x, z) in [(-4.0f32, -21.0f32), (-6.0, -30.0), (2.7, -27.0), (5.0, -28.5)] {
        for down in [false, true] {
            let mut b = at(felling::on(x, z), if down { &["rope-gone", "tree", "gust"] } else { &["rope-gone"] });
            let x0 = down as u8 as f32;
            b.choose(Art::Manus).unwrap();
            // Some of it can be seen past the leaves from everywhere, and
            // touching that moves the tree and nothing else.
            let part = b.sim.world.part("beech").unwrap();
            let gust = b.flag("gust");
            let mark = (16..=30).map(|a| tree::on(a as f32, x0) - Vec3::Y * if down { 0.5 } else { 1.2 }).find(|m| {
                b.look_at(*m).is_ok() && matches!(b.sim.aim().0, Aim::Part(k) if k == part)
            });
            let mark = mark.unwrap_or_else(|| panic!("no seeing the tree from {}, down: {down}", b.place()));
            felling::force(&mut b, mark, "tree").unwrap_or_else(|e| panic!("{e}; {:?}", b.seen));
            assert_eq!(b.flag("gust"), gust, "the leaves went too, from {}", b.place());
        }
    }
}

#[test]
fn a_ride_can_be_left_off_half_way_and_taken_up_again() {
    let mut b = at(tree::on(22.5, 1.0) + Vec3::Y * 0.02, &["rope-gone", "tree", "gust"]);
    felling::touch(&mut b, tree::on(23.8, 1.0)).unwrap();
    b.wait(0.7);
    let y = b.sim.player.pos.y;
    assert!(y > 2.0 && y < 10.0, "not on the way: {y}");
    let s = serde_json::from_str(&serde_json::to_string(&b.sim.save()).unwrap()).unwrap();
    let mut c = Bot::new(Sim::load(b.sim.world.clone(), &s).unwrap());
    c.wait(3.0);
    assert!(c.sim.player.pos.y > 9.0, "fell off it: {}", c.place());
    felling::force(&mut c, v3(folly::AT.x - 2.5, folly::DECK - 0.25, folly::IN), "gust").unwrap();
}

#[test]
fn whoever_falls_in_the_cut_is_put_back() {
    let mut b = at(v3(-4.0, 0.3, -5.0), &[]);
    b.wait(4.0);
    assert!(b.sim.player.pos.y > -2.0 && b.rescued() == 1, "{}", b.place());
    b.choose(Art::Ignis).unwrap();
}

/// A chair is no use to anybody who has not got to it.
#[test]
fn there_is_only_one_way_up() {
    for p in [felling::on(3.3, -19.4), tree::on(23.0, 1.0) + Vec3::Y * 0.02] {
        let mut b = at(p, &["rope-gone", "tree"]);
        let _ = b.walk(v3(5.3, folly::DECK, -20.3), 0.5, 12.0, |_| false);
        assert!(b.sim.player.pos.y < 4.0, "{}", b.place());
    }
}
