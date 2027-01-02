//! The Greenwood, from the boat to the bottom of the well, played by a
//! scripted player with the real controls.
use glam::Vec3;
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::{Art, Iso, When};
use spire_sim::places::felling::{folly, tree};
use spire_sim::harbour::Life;
use spire_sim::player::{Input, Player};
use spire_sim::works::Aim;
use spire_sim::places;
use spire_sim::sim::{Event, Sim};
use spire_sim::world::World;
use std::collections::BTreeSet;
use std::sync::{Arc, OnceLock};

mod scripts;
use scripts::felling;

fn tower() -> Arc<World> {
    static T: OnceLock<Arc<World>> = OnceLock::new();
    T.get_or_init(|| Arc::new(places::by_name("approach").unwrap())).clone()
}
fn wood() -> Arc<World> {
    static W: OnceLock<Arc<World>> = OnceLock::new();
    W.get_or_init(|| Arc::new(places::by_name("felling").unwrap())).clone()
}
fn start() -> Bot {
    Bot::new(Sim::new(wood()))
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
    for (what, f) in felling::STEPS {
        let r = f(&mut b);
        ok(&b, what, r);
    }
}

/// At a spot in it, with some of it done.
fn at(p: Vec3, done: &[&str]) -> Bot {
    let mut sim = Sim::new(wood());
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

/// What sings in so many seconds, where somebody is.
fn sings(b: &mut Bot, secs: f32) -> Vec<Life> {
    let mut v = vec![];
    for _ in 0..(secs * 60.0) as i32 {
        b.sim.tick(&Input::default());
        v.extend(std::mem::take(&mut b.sim.events).into_iter().filter_map(|e| if let Event::Stir { life, .. } = e { Some(life) } else { None }));
    }
    v
}

#[test]
fn nothing_sings_until_the_evening() {
    let mut b = at(v3(0.0, 0.1, 10.0), &[]);
    let day = sings(&mut b, 90.0);
    assert!(day.is_empty(), "{day:?} in the afternoon");
    b.sim.flags.insert("evening".into());
    let late = sings(&mut b, 60.0);
    let n = |f: fn(&Life) -> bool| late.iter().filter(|l| f(l)).count();
    let (birds, crickets) = (n(|l| matches!(l, Life::Blackbird { new: true })), n(|l| matches!(l, Life::Cricket)));
    println!("{birds} remarks from the bird and {crickets} chirps in a minute");
    assert!((4..=12).contains(&birds) && crickets > 100);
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

/// On the boards over the Exchange, with the wood across the water.
fn waiting() -> Bot {
    static BOTH: OnceLock<Arc<World>> = OnceLock::new();
    let w = BOTH.get_or_init(|| Arc::new(places::by_name("crossing").unwrap())).clone();
    let mut sim = Sim::new(w.clone());
    for art in Art::ALL {
        sim.flags.insert(art.flag().into());
    }
    sim.chosen = Some(Art::Ignis);
    sim.player = Player::new(w.area_named("above-the-exchange").unwrap(), Iso::yaw(v3(0.3, -2.17, 8.2), 0.0));
    sim.prev = sim.player;
    Bot::new(sim)
}

/// One boat in two places: where it goes through, they lie on each other.
#[test]
fn the_two_boats_are_one_boat() {
    let b = waiting();
    let w = &b.sim.world;
    let (sea, wood) = (w.part("boat-sea").unwrap(), w.part("boat-wood").unwrap());
    let gate = w.areas[w.parts[sea].area].portals.iter().find(|p| p.name == "sea gate").unwrap();
    for k in 0..=20 {
        let x = k as f32 / 20.0;
        let (a, c) = (w.parts[sea].pose_at(x), w.parts[wood].pose_at(x));
        let there = a.then(&gate.xf);
        assert!(there.p.distance(c.p) < 0.002 && there.dir(Vec3::Z).distance(c.dir(Vec3::Z)) < 0.001, "at {x}: {:?} and {:?}", there.p, c.p);
    }
}

/// It goes both ways, comes when it is rung for, and can be left at any point.
#[test]
fn the_boat_can_be_had_back() {
    let mut b = waiting();
    let (sea, wood) = ((v3(2.12, -2.4, 8.12), "to-the-greenwood"), (v3(-2.12, -0.8, 20.15), "to-high-water"));
    let r = (|| {
        felling::over(&mut b, sea.0, sea.1, "the-landing")?;
        felling::over(&mut b, wood.0, wood.1, "above-the-exchange")?;
        felling::over(&mut b, sea.0, sea.1, "the-landing")?;
        // Pushed off, and out again before it has gone anywhere.
        b.walk_to(wood.0, 0.12)?;
        b.wait(0.4);
        b.use_thing(wood.1)?;
        b.sim.player.pos = v3(0.3, -0.57, 19.6);
        b.wait(33.0);
        b.need("ferry:wood-away")?;
        felling::here(&b, "the-landing")?;
        b.walk_to(v3(0.45, -0.57, 20.6), 0.1)?;
        b.use_thing("wood-bell")?;
        b.wait(33.0);
        felling::over(&mut b, wood.0, wood.1, "above-the-exchange")
    })();
    ok(&b, "there and back, twice", r);
}

/// The tower's own save from the end of the last floor, which goes on.
#[test]
fn a_game_left_at_the_boat_goes_on_to_the_end() {
    let old = serde_json::from_str(include_str!("saves/exchange-boat.json")).unwrap();
    let mut b = Bot::new(Sim::load(tower(), &old).unwrap());
    b.wait(0.5);
    felling::here(&b, "above-the-exchange").unwrap();
    let r = felling::play(&mut b);
    ok(&b, "the whole of the Greenwood", r);
    assert!(b.ticks as f32 / 3600.0 > 10.1, "no longer than the one it takes the place of");
    assert!(b.seen.iter().any(|e| matches!(e, Event::Finished)), "not at the end of the street");
    // To start the next floor from: SPIRE_SAVE=$PWD/crates/sim/tests/saves/next.json
    if let Some(to) = std::env::var_os("SPIRE_SAVE") {
        std::fs::write(to, serde_json::to_string(&b.sim.save()).unwrap()).unwrap();
    }
    let r = felling::up_the_well(&mut b);
    ok(&b, "up the well again", r);
}

/// A game from the Greenwood there was before this one, left at its far end.
#[test]
fn a_game_left_at_the_gate_can_be_gone_on_with() {
    let old = serde_json::from_str(include_str!("saves/greenwood-gate.json")).unwrap();
    let mut b = Bot::new(Sim::load(tower(), &old).unwrap());
    b.wait(0.5);
    felling::here(&b, "under-the-well").unwrap();
    assert!(b.sim.player.up().y < -0.999);
    b.use_thing("the-rail").unwrap();
    let r = felling::up_the_well(&mut b);
    ok(&b, "home by the well", r);
}

/// And one left in the middle of it, in a garden that is not there any more.
#[test]
fn a_game_left_in_the_old_wood_starts_at_the_landing() {
    for gone in ["the-ride", "the-green", "orchard", "behind-the-sky"] {
        let mut old: spire_sim::sim::Saved = serde_json::from_str(include_str!("saves/greenwood-gate.json")).unwrap();
        old.area = gone.into();
        old.player.area = 22;
        let mut b = Bot::new(Sim::load(tower(), &old).unwrap());
        b.wait(0.5);
        felling::here(&b, "the-landing").unwrap();
        assert!(!b.flag("evening") && b.rescued() == 0 && b.sim.player.grounded);
        if gone == "the-green" {
            let r = felling::all(&mut b);
            ok(&b, "the Greenwood, from an old game", r);
        }
    }
}

/// What one floor is waiting for, no other floor may set off: a flag that is
/// set below and used above would have things done before anybody came.
#[test]
fn nothing_below_sets_anything_off_up_here() {
    let all = tower();
    let n = all.area_named("the-felling").unwrap();
    let wood = wood();
    let ours: BTreeSet<&str> = wood.stopped.iter().map(|s| s.flag).chain(wood.rules.iter().map(|r| r.flag)).chain(wood.areas.iter().flat_map(|a| a.triggers.iter().map(|t| t.id))).chain(wood.strikes.iter().map(|s| s.flag)).collect();
    let below: BTreeSet<&str> = all.areas[..n].iter().flat_map(|a| a.triggers.iter().map(|t| t.id)).chain(all.rules[..all.rules.len() - wood.rules.len()].iter().map(|r| r.flag)).chain(all.stopped[..all.stopped.len() - wood.stopped.len()].iter().map(|s| s.flag)).collect();
    let both: Vec<_> = ours.intersection(&below).collect();
    assert!(both.is_empty(), "{both:?} mean two things");
    // And what it asks after by name is nowhere else.
    for c in wood.rules.iter().flat_map(|r| &r.when) {
        let (what, here, there) = match *c {
            When::At(p, _) | When::Moves(p) | When::Aboard(p) | When::Unseen(p) => (p, 1, all.parts.iter().filter(|k| k.id == p).count()),
            When::Lit(k) | When::Out(k) => (k, wood.wicks.iter().filter(|d| d.id == k).count(), all.wicks.iter().filter(|d| d.id == k).count()),
            _ => continue,
        };
        assert!(here == there, "there are {there} of \"{what}\", {here} of them in the wood");
    }
    for d in &all.dials {
        assert!(all.dials.iter().filter(|e| e.id == d.id).count() == 1, "two of \"{}\"", d.id);
    }
    for old in [include_str!("saves/exchange-boat.json"), include_str!("saves/greenwood-gate.json")] {
        let old: spire_sim::sim::Saved = serde_json::from_str(old).unwrap();
        let both: Vec<_> = ours.iter().filter(|f| old.flags.contains(**f)).collect();
        println!("in an old game already: {both:?}");
    }
}
