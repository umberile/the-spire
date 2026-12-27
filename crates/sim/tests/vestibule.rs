//! Milestone 2, played by a scripted player: learn to throw fire, light three
//! braziers and walk out through the Warm Gate.
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::Art;
use spire_sim::places;
use spire_sim::sim::{Event, Sim};
use std::sync::Arc;

mod scripts;
use scripts::vestibule::play;

#[test]
fn the_vestibule_can_be_finished() {
    let mut b = Bot::new(Sim::new(Arc::new(places::by_name("vestibule").unwrap())));
    b.wait(1.0);
    play(&mut b).unwrap_or_else(|e| panic!("{e}"));
    b.walk_to(v3(0.0, 0.0, -36.2), 0.3).unwrap();
    println!("finished in {:.0} seconds of play", b.ticks as f32 / 60.0);
    // Whoever walks behind you among the coats does not come out after you.
    let last = |f: fn(&Event) -> bool| b.seen.iter().rposition(f).expect("never happened");
    let (theirs, door, yours) = (last(|e| matches!(e, Event::Second { .. })), last(|e| matches!(e, Event::Crossed)), last(|e| matches!(e, Event::Step { .. })));
    assert!(theirs < door && door < yours, "followed out of lost property");
    let json = serde_json::to_string(&b.sim.save()).unwrap();
    let back = Sim::load(b.sim.world.clone(), &serde_json::from_str(&json).unwrap()).unwrap();
    assert_eq!(b.sim.digest(), back.digest(), "a saved game came back different");
}

/// Somebody else's footsteps in lost property: always behind, always softer
/// than one's own, one more than were taken, and none past the door.
#[test]
fn the_second_pair_of_footsteps() {
    let w = Arc::new(places::by_name("vestibule").unwrap());
    let room = w.area_named("lost-property").unwrap();
    let mut b = Bot::new(Sim::new(w));
    b.sim.player = spire_sim::player::Player::new(room, spire_sim::level::Iso::yaw(v3(0.0, 0.05, -1.4), 0.0));
    b.sim.prev = b.sim.player;
    // When each fell, whose it was, where the traveller stood, and how loud.
    type Heard = Vec<(u32, bool, f32, f32)>;
    let mut heard: Heard = vec![];
    let go = |b: &mut Bot, heard: &mut Heard, to: Option<glam::Vec3>| {
        for _ in 0..240 {
            let far = to.map(|t| (t - b.sim.player.pos) * v3(1.0, 0.0, 1.0));
            if far.is_some_and(|f| f.length() < 0.3) || b.sim.player.area != room {
                return;
            }
            let mv = if far.is_some() { glam::Vec2::Y } else { glam::Vec2::ZERO };
            let turn = far.map_or(0.0, |f| {
                let d = (-f.x).atan2(-f.z) - b.sim.player.yaw;
                (d + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
            });
            b.tick(spire_sim::player::Input { mv, look: glam::vec2(turn.clamp(-0.1, 0.1), 0.0), ..Default::default() });
            for e in b.seen.drain(..) {
                match e {
                    Event::Step { loud, .. } => heard.push((b.ticks, true, 0.0, loud)),
                    Event::Second { area, pos, loud, .. } => {
                        assert_eq!(area, room);
                        heard.push((b.ticks, false, pos.distance(b.sim.player.pos), loud));
                    }
                    _ => {}
                }
            }
        }
    };
    // Round the ends of the first two rows, and stop.
    for p in [v3(3.55, 0.0, -2.0), v3(3.55, 0.0, -4.8), v3(-3.55, 0.0, -4.8), v3(-3.55, 0.0, -7.6)] {
        go(&mut b, &mut heard, Some(p));
    }
    go(&mut b, &mut heard, None);
    go(&mut b, &mut heard, None);
    let (yours, theirs) = (heard.iter().filter(|h| h.1).count(), heard.iter().filter(|h| !h.1).count());
    let first = heard.iter().position(|h| !h.1).expect("nobody followed");
    println!("{yours} steps, then {theirs} more, the first after {first}");
    assert!((2..=3).contains(&first), "it fell in after {first} steps");
    for k in first..heard.len() - 1 {
        if !heard[k].1 {
            let late = heard[k].0 - heard[k - 1].0;
            assert!(heard[k - 1].1 && (9..=15).contains(&late), "out of turn, {late} ticks on");
            assert!((0.9..1.9).contains(&heard[k].2) && heard[k].3 <= heard[k - 1].3, "{:?}", heard[k]);
        }
    }
    // The one more: well after both have stopped, no nearer, and the last.
    let end = &heard[heard.len() - 3..];
    assert!(end[0].1 && !end[1].1 && !end[2].1 && end[2].0 - end[1].0 > 15 && end[2].3 < end[0].3 && end[2].2 > 1.4, "{end:?}");
}

/// Fire thrown at the high bowl from the floor must not light it: that would
/// make the cord pointless.
#[test]
fn the_high_bowl_needs_the_cord() {
    let w = Arc::new(places::by_name("vestibule").unwrap());
    let mut b = Bot::new(Sim::new(w));
    b.sim.flags.insert("art:ignis".into());
    if !b.sim.knows(Art::Ignis) {
        b.sim.flags.insert(Art::Ignis.flag().into());
    }
    b.wait(0.5);
    let bowl = b.sim.wick_pos(b.wick("warm-high")).1;
    for (x, z) in [(0.0f32, -24.0f32), (1.2, -27.3), (4.3, -24.5), (-3.2, -22.5), (0.4, -31.0)] {
        b.sim.player = spire_sim::player::Player::new(0, spire_sim::level::Iso::yaw(v3(x, 0.05, z), 0.0));
        b.sim.prev = b.sim.player;
        b.wait(0.3);
        for up in [0.0f32, 0.5, 1.0, 1.6, 2.4] {
            b.burn(bowl + v3(0.0, up, 0.0)).unwrap();
            b.wait(1.0);
        }
        assert!(!b.flag("warm:high"), "lit from {x}, {z}");
    }
}
