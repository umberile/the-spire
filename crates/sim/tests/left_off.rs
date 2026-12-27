//! A game goes on from where it was left: what was burning burns, what was
//! waiting waits, and what has been said has been said.
use glam::Vec3;
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::{Art, Fuel, Iso};
use spire_sim::places;
use spire_sim::player::Player;
use spire_sim::sim::{Event, Focus, Saved, Sim};
use spire_sim::watch::VOICE;
use spire_sim::world::World;
use std::sync::{Arc, OnceLock};

fn world(name: &'static str) -> Arc<World> {
    static MADE: [OnceLock<Arc<World>>; 2] = [const { OnceLock::new() }; 2];
    let k = ["vestibule", "porch"].iter().position(|n| *n == name).unwrap();
    MADE[k].get_or_init(|| Arc::new(places::by_name(name).unwrap())).clone()
}

fn at(w: &'static str, area: &str, p: Vec3) -> Bot {
    let w = world(w);
    let a = w.area_named(area).unwrap();
    let mut sim = Sim::new(w);
    for art in Art::ALL {
        sim.flags.insert(art.flag().into());
    }
    sim.chosen = Some(Art::Ignis);
    sim.player = Player::new(a, Iso::yaw(p, 0.0));
    sim.prev = sim.player;
    let mut b = Bot::new(sim);
    b.wait(0.5);
    b
}

fn saved(b: &Bot) -> Saved {
    serde_json::from_str(&serde_json::to_string(&b.sim.save()).unwrap()).unwrap()
}

fn again(b: &Bot) -> Bot {
    Bot::new(Sim::load(b.sim.world.clone(), &saved(b)).unwrap())
}

fn said(b: &Bot, s: &str) -> usize {
    b.seen.iter().filter(|e| matches!(e, Event::Say(t) if t.contains(s))).count()
}

fn alight() -> Bot {
    let mut b = at("vestibule", "vestibule", v3(-2.6, 0.0, -24.6));
    let at = b.sim.wick_pos(b.wick("cord-2")).1;
    b.burn(at).unwrap();
    b
}

#[test]
fn a_burning_cord_goes_on_burning() {
    let mut b = alight();
    for wait in [0.5f32, 2.5, 3.0, 2.0, 1.0, 0.5, 0.5, 0.3, 0.3] {
        b.wait(wait);
        assert!(b.sim.wicks.iter().zip(&b.sim.world.wicks).any(|(s, d)| s.lit && d.fuel == Fuel::Cord), "burnt out too soon to tell");
        let mut c = again(&b);
        c.wait(16.0);
        assert!(c.flag("warm:high"), "left {:.1} s after lighting it, it went out", b.ticks as f32 / 60.0);
        if b.flag("warm:high") {
            break;
        }
    }
    b.wait(4.0);
    assert!(b.flag("warm:high"));
}

/// The version before this one put the fire out on loading, and near the end
/// of the cord there was then no way of ever lighting the bowl.
#[test]
fn a_cord_put_out_by_an_older_version() {
    let mut b = alight();
    b.wait(4.0);
    let mut saved_by = 0;
    while !b.flag("warm:high") {
        b.wait(0.2);
        let mut s = saved(&b);
        for (id, l) in s.lit.iter_mut().filter(|x| x.0.starts_with("cord-")) {
            if std::mem::take(l) {
                s.spent.insert(id.clone());
            }
        }
        s.flags.remove("warm:high");
        s.lit.insert("warm-high".into(), false);
        let mut c = Bot::new(Sim::load(b.sim.world.clone(), &s).unwrap());
        let left = c.sim.wicks.iter().zip(&c.sim.world.wicks).filter(|(s, d)| !s.spent && d.fuel == Fuel::Cord && d.area == 0).count();
        c.wait(1.0);
        println!("dead with {left} lengths left: bowl {}", c.flag("warm:high"));
        // With more than this left there is plenty of it to throw a light at.
        assert!(c.flag("warm:high") || left > 9, "{left} lengths left, and none of them any use");
        assert!(!c.flag("warm:high") || left < 20, "lit for nothing");
        saved_by += c.flag("warm:high") as u32;
    }
    assert!(saved_by > 0);
}

#[test]
fn the_net_dries_once() {
    let line = "Up in the lantern";
    let mut b = at("porch", "exchange-porch", v3(0.0, 0.0, 14.8));
    b.sim.flags.insert("louvre-shut".into());
    b.wait(1.0);
    // Left while it was still dripping: it is said, and once.
    b = again(&b);
    b.wait(6.0);
    assert_eq!(said(&b, line), 1);
    for _ in 0..3 {
        b = again(&b);
        b.wait(6.0);
        assert!(b.flag("net-dry"));
        assert_eq!(said(&b, line), 0, "said again after a load");
    }
}

/// Half-way through the city waking, the rest of it takes its time.
#[test]
fn the_shutters_go_on_opening() {
    let mut b = at("porch", "exchange-porch", v3(0.0, 0.0, 14.8));
    b.sim.flags.insert(VOICE.into());
    b.wait(9.0);
    let woken = |b: &Bot| (0..6).filter(|k| b.flag(&format!("wake-{k}"))).count();
    let n = woken(&b);
    assert_eq!(n, 2);
    let mut c = again(&b);
    c.wait(0.5);
    assert_eq!(woken(&c), n, "they all flew open at once");
    c.wait(3.5);
    assert_eq!(woken(&c), n + 1);
    c.wait(12.0);
    assert_eq!(woken(&c), 6);
    // Opening shutters is not worth a word, nor a save.
    assert!(b.seen.iter().chain(&c.seen).filter(|e| matches!(e, Event::Checkpoint)).count() <= 2);
}

/// Set down in a doorway, a thing can be picked up by looking at any of it.
#[test]
fn put_down_on_a_sill() {
    let mut bad = vec![];
    for (w, area, id, door) in [("porch", "exchange-porch", "tide-bell", "store"), ("porch", "bonded-store", "tide-bell", "street"), ("porch", "exchange-hall", "tide-bell", "street")] {
        let wd = world(w);
        let a = wd.area_named(area).unwrap();
        let p = wd.areas[a].portals.iter().find(|p| p.name == door).unwrap_or_else(|| panic!("{:?}", wd.areas[a].portals.iter().map(|p| &p.name).collect::<Vec<_>>()));
        for off in [0.05f32, 0.2, 0.35, 0.5] {
            for back in [1.1f32, 1.5, 1.9] {
                let mut b = at(w, area, p.pose.point(v3(0.0, 0.02, back)));
                b.sim.open_all();
                // Until its cage is out of the way nobody can lift it.
                b.sim.flags.insert("cage-up".into());
                b.wait(6.0);
                assert!(b.flag("cage-clear"));
                let i = b.body(id);
                let h = b.sim.world.bodies[i].half;
                let c = &mut b.sim.bodies[i];
                (c.area, c.pos, c.rot, c.still) = (a, p.pose.point(v3(0.0, h.y + 0.02, off)), glam::Quat::IDENTITY, 0.0);
                b.wait(1.0);
                let c = b.sim.bodies[i];
                for f in [-0.9f32, -0.5, 0.0, 0.5, 0.9] {
                    b.look_at(c.pos + Vec3::Y * h.y * f).unwrap();
                    b.wait(0.05);
                    if !matches!(b.sim.focus, Some((Focus::Lift(k), _, _)) if k == i) {
                        bad.push(format!("{area}, {off} from the doorway, from {back}, at {f}: {:?}", b.sim.focus.map(|f| f.0)));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

/// Boots in the dark are not writing.
#[test]
fn what_is_felt_in_the_dark() {
    let mut b = at("vestibule", "lost-property", v3(0.0, 0.0, -1.4));
    for w in &mut b.sim.wicks {
        w.lit = false;
    }
    let w = b.sim.world.clone();
    let a = &w.areas[b.sim.player.area];
    let mut felt = 0;
    for t in a.interacts.iter().filter(|t| t.dark) {
        let Some(from) = (0..16).map(|k| t.pos + glam::Quat::from_rotation_y(k as f32 * 0.3927) * v3(0.0, 0.0, 1.0)).find(|p| {
            let mut c = again(&b);
            c.sim.player.pos = p.with_y(0.01);
            c.wait(0.3);
            c.look_at(t.pos).is_ok() && c.sim.player.pos.distance(p.with_y(0.0)) < 0.1 && {
                c.wait(0.05);
                matches!(c.sim.focus, Some((Focus::Thing(i), _, _)) if a.interacts[i].id == t.id)
            }
        }) else { continue };
        let mut c = again(&b);
        c.sim.player.pos = from.with_y(0.01);
        c.wait(0.3);
        c.use_thing(t.id).unwrap();
        let writing = matches!(t.verb, spire_sim::level::Verb::Read(_));
        assert_eq!(said(&c, "There is writing here"), writing as usize, "{}", t.id);
        assert_eq!(said(&c, "There is something here"), !writing as usize, "{}", t.id);
        felt += 1;
    }
    assert!(felt >= 3, "only {felt} of them could be tried");
}
