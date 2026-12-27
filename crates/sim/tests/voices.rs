//! What is said back to somebody who sings: one thing at a time, for long
//! enough to be read, and never that they are too far off when they are not.
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::glam::Vec3;
use spire_sim::level::{Art, Iso};
use spire_sim::places::{self, chamber, library as lib};
use spire_sim::player::{Input, Player};
use spire_sim::sim::{Event, Sim};
use spire_sim::watch::Mood;
use spire_sim::world::World;
use spire_sim::works;
use std::sync::Arc;

mod scripts;

fn at(w: &Arc<World>, area: usize, p: Vec3) -> Bot {
    let mut sim = Sim::new(w.clone());
    for art in Art::ALL {
        sim.flags.insert(art.flag().into());
    }
    sim.chosen = Some(Art::Vox);
    sim.player = Player::new(area, Iso::yaw(p, 0.0));
    sim.prev = sim.player;
    let mut b = Bot::new(sim);
    b.wait(0.5);
    b.seen.clear();
    b
}

/// Everything put up at the foot of the screen from now on, and for how long:
/// each new line takes the place of the last.
fn lines(b: &mut Bot, secs: f32) -> Vec<(&'static str, f32)> {
    let mut out: Vec<(&'static str, f32)> = vec![];
    for _ in 0..(secs * 60.0) as u32 {
        b.seen.clear();
        b.wait(1.0 / 60.0);
        if let Some(l) = out.last_mut() {
            l.1 += 1.0 / 60.0;
        }
        for e in &b.seen {
            if let Event::Say(t) | Event::Echo { text: t, .. } = e {
                out.push((t, 0.0));
            }
        }
    }
    out
}

/// One note, sung without waiting.
fn note(b: &mut Bot) {
    b.choose(Art::Vox).unwrap();
    b.press_cast();
}

/// Nothing is wiped off before anybody could have read it.
fn legible(l: &[(&'static str, f32)]) {
    for (k, (t, up)) in l.iter().enumerate() {
        assert!(k + 1 == l.len() || *up > works::reading(t) * 0.8, "\"{t}\" was up for {up:.2} s: {l:?}");
    }
}

#[test]
fn the_first_voice_in_the_library_is_heard_out() {
    let w = Arc::new(places::by_name("library").unwrap());
    let mut b = at(&w, 0, v3(0.0, lib::GY, lib::BRIDGE));
    note(&mut b);
    let l = lines(&mut b, 25.0);
    let corrow = w.echoes.iter().find(|e| e.id == "corrow").unwrap();
    assert!(l.first().is_some_and(|x| w.echoes.iter().any(|e| e.lines[0] == x.0)), "the first note ought to wake a voice: {l:?}");
    legible(&l);
    // Once there is nobody left here to listen to, a note gets a hint instead,
    // and whoever has been heard already waits until it has been read.
    for _ in 0..6 {
        note(&mut b);
        legible(&lines(&mut b, 25.0));
    }
    assert!(b.flag(&format!("heard:{}", corrow.id)));
    // Nor does the hint cut anybody off.
    while b.sim.speaking.is_some() {
        b.wait(0.2);
    }
    note(&mut b);
    let l = lines(&mut b, 25.0);
    let shutter = w.tuned.iter().find(|t| t.id == "shutter").unwrap();
    assert_eq!(l.first().map(|x| x.0), Some(shutter.faint), "{l:?}");
    legible(&l);
}

/// In the car, asleep: what the horn says stays up, and the car's own past
/// waits its turn. Sung to again at once, the same.
#[test]
fn the_horn_is_not_talked_over() {
    let w = Arc::new(places::by_name("chamber").unwrap());
    let horn = w.tuned.iter().find(|t| t.id == "horn").unwrap();
    let car = chamber::C + v3(0.0, chamber::DECK, 0.3);
    let mut b = at(&w, 0, car);
    for _ in 0..3 {
        note(&mut b);
        let l = lines(&mut b, 30.0);
        assert_eq!(l.first().map(|x| x.0), Some(horn.deaf), "{l:?}");
        assert!(l.len() > 1, "nobody else said anything: {l:?}");
        legible(&l);
    }
    note(&mut b);
    b.wait(2.0);
    note(&mut b);
    let l = lines(&mut b, 30.0);
    legible(&l);
}

/// At the top the horn does as it is told, and nothing says that it did not.
/// The sword on the rail only rings.
#[test]
fn a_note_that_worked_does_not_sound_like_one_that_failed() {
    let w = Arc::new(places::by_name("chamber").unwrap());
    let top = 4;
    let car = chamber::C + v3(0.0, chamber::TOP + chamber::DECK, 0.3);
    let start = |p: Vec3| {
        let mut b = at(&w, 0, v3(0.0, 0.0, -4.0));
        b.sim.flags.insert("engine".into());
        b.sim.flags.insert("ascend".into());
        b.wait(chamber::RIDE + 8.0);
        b.sim.player = Player::new(top, Iso::yaw(p, 0.0));
        b.sim.prev = b.sim.player;
        b.wait(0.5);
        b
    };
    let mut b = start(car);
    note(&mut b);
    let l = lines(&mut b, 2.5);
    assert!(!b.flag("ascend"), "the car has not been told to go down");
    assert!(l.is_empty(), "something was said: {l:?}");
    // From further off there is one hint, and it names what is hinting.
    let mut b = start(v3(3.2, chamber::TOP, 6.0));
    note(&mut b);
    let l: Vec<_> = lines(&mut b, 2.5).into_iter().map(|x| x.0).collect();
    let horn = w.tuned.iter().find(|t| t.id == "horn-top").unwrap();
    assert!(l.iter().filter(|t| **t == horn.faint).count() <= 1 && l.len() <= 1, "{l:?}");
    assert!(b.flag("ascend"), "it was not that near");
}

/// A note sung at an Auditor in the street works, and what is said about the
/// market says that it is about the market. Once the flap is shut, nothing is.
#[test]
fn a_note_in_the_street_is_about_the_market() {
    let w = Arc::new(places::by_name("porch").unwrap());
    let street = w.area_named("exchange-porch").unwrap();
    for p in [v3(5.0, -3.3, 60.0), v3(5.4, -3.3, 56.0), v3(6.6, -3.3, 47.0), v3(0.0, -3.3, 61.0)] {
        let mut b = at(&w, street, p);
        // Whatever has been heard here before.
        for e in w.echoes.iter().filter(|e| e.area == street) {
            b.sim.flags.insert(format!("heard:{}", e.id));
        }
        note(&mut b);
        let l = lines(&mut b, 3.0);
        if b.flag("louvre-shut") {
            assert!(!l.iter().any(|x| x.0.contains("faintly")), "{p}: {l:?}");
        } else {
            assert!(l.iter().any(|x| x.0.contains("roof of the market")), "{p}: {l:?}");
        }
        assert!(l.iter().all(|x| !x.0.contains("too far off")), "{p}: {l:?}");
        b.sim.flags.insert("louvre-shut".into());
        b.wait(8.0);
        note(&mut b);
        let l = lines(&mut b, 3.0);
        assert!(!l.iter().any(|x| x.0.contains("faintly")), "{p}, after the flap is shut: {l:?}");
    }
}

/// Sung to, the bared bell sways and says what it wants. Pushed, it rings, and
/// has no more to say about it.
#[test]
fn a_bell_that_has_only_swayed_says_so() {
    let w = Arc::new(places::by_name("porch").unwrap());
    let i = w.nodes.iter().position(|n| n.name == "market bell").unwrap();
    let bell = w.nodes[i].pose.p;
    let mut b = at(&w, w.nodes[i].area, v3(bell.x - 2.7, -3.3, bell.z - 2.4));
    let said = |l: &[(&'static str, f32)]| l.iter().filter(|x| x.0 == w.nodes[i].sung).count();
    b.sim.flags.insert("louvre-shut".into());
    note(&mut b);
    assert_eq!(said(&lines(&mut b, 3.0)), 0, "it is still under its net");
    b.sim.flags.insert("burnt:net".into());
    b.sim.flags.insert("net-gone".into());
    let k = w.part("net").unwrap();
    (b.sim.parts[k].x, b.sim.parts[k].lit) = (1.0, true);
    b.wait(8.0);
    note(&mut b);
    assert_eq!(said(&lines(&mut b, 3.0)), 1);
    assert!(!b.flag("bell-1"));
    b.choose(Art::Manus).unwrap();
    b.look_at(bell - Vec3::Y * 0.6).unwrap();
    b.press_throw();
    b.wait(1.0);
    assert!(b.flag("bell-1"), "a push did not ring it");
    note(&mut b);
    assert_eq!(said(&lines(&mut b, 3.0)), 0, "it has rung");
}

/// The well over the third bell hears nobody on the floor of the Long Room,
/// not at the top of a jump and not off the furniture; and says where it is.
#[test]
fn the_third_bell_is_not_to_be_had_from_the_floor() {
    let w = Arc::new(places::by_name("porch").unwrap());
    let room = w.area_named("custom-house").unwrap();
    let slats = w.tuned.iter().find(|t| t.id == "slats").unwrap();
    // The review's own way in: from the lobby on foot, and up the well.
    let mut b = at(&w, room, v3(-9.2, 0.0, -2.0));
    for p in [v3(-8.0, 0.0, -5.3), v3(-5.4, 0.0, -5.3), v3(-3.0, 0.0, -5.3), v3(1.5, 0.0, -4.4), v3(6.0, 0.0, -5.0), v3(7.6, 0.0, -5.4)] {
        scripts::exchange::go(&mut b, &[p]).unwrap();
    }
    let bell = w.nodes.iter().find(|n| n.name == "clearance bell").unwrap().pose.p;
    b.look_at(bell).unwrap();
    b.seen.clear();
    note(&mut b);
    b.wait(1.0);
    assert!(b.seen.iter().any(|e| matches!(e, Event::Say(t) if *t == slats.faint)), "{:?}", b.seen);
    b.choose(Art::Manus).unwrap();
    b.press_throw();
    b.wait(1.0);
    assert!(!b.flag("slats-open") && !b.flag("bell-3"), "rung from the floor");
    // At the top of a jump, right under it.
    b.sim.watchers.iter_mut().for_each(|a| a.mood = Mood::Ledger(60.0));
    b.choose(Art::Vox).unwrap();
    for wait in [14u32, 20, 24, 28] {
        b.wait(2.5);
        for t in 0..60 {
            b.tick(spire_sim::player::Input { jump: t < 3, cast: t == wait, ..Default::default() });
        }
    }
    assert!(!b.flag("slats-open"), "rung from a jump");
    // Off anything in the room that has a top to stand on, jump and all.
    let (lo, hi) = w.areas[room].bvh.bounds();
    let mut near = f32::MAX;
    for i in 0..60 {
        for k in 0..60 {
            let p = v3(lo.x + (hi.x - lo.x) * i as f32 / 60.0, 3.0, lo.z + (hi.z - lo.z) * k as f32 / 60.0);
            if let Some(h) = w.ray(room, p, Vec3::NEG_Y, 4.0).filter(|h| h.normal.y > 0.7) {
                near = near.min((h.pos + Vec3::Y * (1.64 + 0.97)).distance(slats.pos));
            }
        }
    }
    println!("the nearest a singer gets without the ceiling: {near:.2} m, and it hears from {:.2}", slats.within);
    assert!(near > slats.within, "{near}");
}

/// The papered door and the voice behind it hear the same note. The door has its
/// say, and then whoever is behind it is heard from the first word.
#[test]
fn the_papered_door_and_its_voice_take_turns() {
    let w = Arc::new(places::by_name("corridor").unwrap());
    let voice = w.echoes.iter().find(|e| e.id == "staff-door").unwrap();
    let mut b = at(&w, voice.area, Vec3::ZERO);
    for back in [1.2f32, 2.6] {
        b = at(&w, voice.area, Vec3::ZERO);
        // Out from the wall, on the floor.
        let door = w.parts.iter().find(|p| p.id == "papered-door").unwrap().pose;
        b.sim.player = Player::new(voice.area, Iso::yaw((voice.pos + door.q * Vec3::Z * back).with_y(0.02), 0.0));
        b.sim.prev = b.sim.player;
        note(&mut b);
        let l = lines(&mut b, 30.0);
        legible(&l);
        assert!(l.iter().any(|x| x.0 == voice.lines[0]), "its first words were never seen: {l:?}");
    }
    assert!(b.flag("papered-door"));
}

/// Everybody who sits in a ring has time to finish the thought they are given.
#[test]
fn thoughts_can_be_read() {
    for place in ["vestibule", "laboratory", "library", "chapel"] {
        let w = Arc::new(places::by_name(place).unwrap());
        for c in &w.circles {
            let mut b = Bot::new(Sim::new(w.clone()));
            b.sim.player = Player::new(c.area, Iso::yaw(c.pos, 0.0));
            b.sim.prev = b.sim.player;
            b.sim.journal.push(c.text.into());
            b.sim.rapt = Some((w.circles.iter().position(|o| o.id == c.id).unwrap(), 0.0));
            let mut met: Vec<(&str, f32)> = vec![];
            for _ in 0..60 * 60 {
                b.seen.clear();
                b.wait(1.0 / 60.0);
                assert!(b.sim.offer().is_none(), "offered something in the middle of a thought");
                for e in &b.seen {
                    if let Event::Think(t) = e {
                        met.push((t, 0.0));
                    }
                }
                if b.sim.rapt.is_none() {
                    break;
                }
                met.last_mut().unwrap().1 += 1.0 / 60.0;
            }
            assert!(b.sim.knows(c.art), "{place}: nothing was learned");
            assert_eq!(met.len(), c.thoughts.len(), "{place}");
            for (t, up) in &met {
                assert!(*up >= 3.3 && *up > works::reading(t) * 0.75, "{place}: \"{t}\" was up for {up:.2} s");
            }
        }
    }
}

/// Between the car's gate and the railing's, a note is not taken as an order:
/// the car would leave without whoever sang it, and the drop is a long one.
#[test]
fn the_car_does_not_leave_from_under_anybody() {
    let w = Arc::new(places::by_name("chamber").unwrap());
    for z in [1.5f32, 1.75, 2.0, 2.25, 2.5, 2.9] {
        let mut b = at(&w, 0, v3(0.0, 0.0, -4.0));
        b.sim.flags.insert("engine".into());
        b.sim.flags.insert("ascend".into());
        b.wait(chamber::RIDE + 8.0);
        b.sim.player = Player::new(4, Iso::yaw(chamber::C + v3(0.0, chamber::TOP + chamber::DECK, z), 0.0));
        b.sim.prev = b.sim.player;
        b.wait(0.5);
        b.seen.clear();
        note(&mut b);
        let l = lines(&mut b, 12.0);
        let y = b.sim.player.pos.y;
        if z < 2.5 {
            assert!(b.flag("ascend") && l.len() == 1 && l[0].0.starts_with("The horn waits"), "{z}: {l:?}");
        }
        assert!((y - chamber::TOP).abs() < 0.3, "{z}: let down to {y}");
    }
}

/// Sung to while the attendant is speaking, the horn does not answer over him.
#[test]
fn nobody_is_interrupted() {
    let w = Arc::new(places::by_name("library").unwrap());
    let mut b = at(&w, 0, v3(0.0, lib::GY, lib::BRIDGE));
    // Everybody here has been heard, so a note may get a hint for an answer.
    for e in w.echoes.iter() {
        b.sim.flags.insert(format!("heard:{}", e.id));
    }
    // What is said, and when, with a note every few seconds.
    let mut said: Vec<(&'static str, f32)> = vec![];
    b.choose(Art::Vox).unwrap();
    for t in 0..60 * 45 {
        b.seen.clear();
        b.tick(Input { cast: t % 140 < 2 && t < 60 * 30, ..Default::default() });
        for e in &b.seen {
            if let Event::Say(x) | Event::Echo { text: x, .. } = e {
                said.push((x, t as f32 / 60.0));
            }
        }
    }
    let l: Vec<(&str, f32)> = said.windows(2).map(|w| (w[0].0, w[1].1 - w[0].1)).collect();
    let voice = |t: &str| w.echoes.iter().any(|e| e.lines.contains(&t));
    assert!(l.iter().any(|x| voice(x.0)), "nobody spoke: {l:?}");
    for (k, x) in l.windows(2).enumerate() {
        assert!(!voice(x[0].0) || voice(x[1].0) || l[k].1 > works::reading(x[0].0) * 0.5, "cut off: {l:?}");
    }
}
