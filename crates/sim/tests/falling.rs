//! Nobody is ever trapped: not by a fall, nor by one that was saved half-way
//! down, nor by letting go in the wrong place.
use glam::{Vec2, Vec3};
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::{Art, Iso};
use spire_sim::places::{self, chamber::TOP};
use spire_sim::player::{Input, Player};
use spire_sim::rng::Rng;
use spire_sim::sim::{Event, Saved, Sim};
use spire_sim::world::World;
use std::sync::{Arc, OnceLock};

mod scripts;
use scripts::lodging;

fn tower() -> Arc<World> {
    static TOWER: OnceLock<Arc<World>> = OnceLock::new();
    TOWER.get_or_init(|| Arc::new(places::tower())).clone()
}

/// Somewhere in a named place, knowing everything.
fn at(area: &str, p: Vec3, yaw: f32) -> Bot {
    let w = tower();
    let a = w.area_named(area).unwrap();
    let mut sim = Sim::new(w);
    for art in Art::ALL {
        sim.flags.insert(art.flag().into());
    }
    sim.flags.insert("exchange-key".into());
    sim.chosen = Some(Art::Gravitas);
    sim.player = Player::new(a, Iso::yaw(p, yaw));
    sim.prev = sim.player;
    let mut b = Bot::new(sim);
    b.wait(1.0);
    b
}

/// Left and come back to. `old` is a save from before it said where the
/// traveller had last stood.
fn again(b: &Bot, old: bool) -> Bot {
    let mut s: Saved = serde_json::from_str(&serde_json::to_string(&b.sim.save()).unwrap()).unwrap();
    if old {
        s.firm = None;
    }
    let back = Sim::load(b.sim.world.clone(), &s).unwrap();
    assert_eq!(b.sim.digest(), back.digest(), "a saved game came back different");
    Bot::new(back)
}

fn area(b: &Bot) -> &'static str {
    b.sim.world.areas[b.sim.player.area].name
}

fn run(b: &mut Bot, i: Input, secs: f32) {
    for _ in 0..(secs * 60.0) as u32 {
        b.tick(i);
    }
}

/// On its feet for a whole second, before long.
fn comes_to_rest(b: &mut Bot, secs: f32) -> bool {
    let mut stood = 0;
    for _ in 0..(secs * 60.0) as u32 {
        b.tick(Input::default());
        stood = if b.sim.player.grounded { stood + 1 } else { 0 };
        if stood >= 60 {
            return true;
        }
    }
    false
}

/// Saved at one moment after another of a fall, a game always comes back to
/// solid ground, and to the same ground as if it had never been saved.
fn fall_and_save(what: &str, b: &Bot, bad: &mut Vec<String>) {
    let mut on = again(b, false);
    if !comes_to_rest(&mut on, 25.0) {
        bad.push(format!("{what}: never landed at all: {}", on.place()));
        return;
    }
    let mut b = again(b, false);
    for n in 0..5 {
        if b.sim.player.grounded {
            break;
        }
        for old in [false, true] {
            let mut c = again(&b, old);
            if !comes_to_rest(&mut c, 25.0) {
                bad.push(format!("{what}, save {n}, old {old}: still falling, {}", c.place()));
            } else if !old && (c.sim.player.area != on.sim.player.area || c.sim.player.pos.distance(on.sim.player.pos) > 0.6) {
                bad.push(format!("{what}, save {n}: came down {}, and unsaved {}", c.place(), on.place()));
            }
        }
        b.wait(0.45);
    }
}

/// Over the rail in the Lodging, with nothing underneath.
fn off_the_lobby() -> Bot {
    let mut b = at("atrium", v3(10.4, 0.02, 5.0), 0.0);
    let p = b.sim.rose(lodging::plate(&b, 0)).p;
    b.look_at(p).unwrap();
    for _ in 0..240 {
        track(&mut b, p, LEAP);
        if b.sim.player.pos.y < -0.6 {
            return b;
        }
    }
    panic!("never got over the rail: {}", b.place())
}

fn none(bad: Vec<String>) {
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

const LEAP: Input = Input { mv: Vec2::Y, look: Vec2::ZERO, jump: true, sprint: true, crouch: false, use_: false, cast: false, throw: false, pick: 0, wheel: 0 };

#[test]
fn over_the_landing_balustrade() {
    let mut bad = vec![];
    let mut over = 0;
    for k in 0..12 {
        let mut b = at("landing", v3(3.0, TOP, -6.0), k as f32 * 0.5236);
        for n in 0..400 {
            let slow = b.sim.player.vel.length() < 4.5;
            b.tick(Input { jump: n > 20 && slow && n % 2 == 0, ..LEAP });
            if b.sim.player.pos.y < TOP - 0.5 {
                break;
            }
        }
        if b.sim.player.pos.y < TOP - 0.5 && area(&b) == "landing" {
            over += 1;
            fall_and_save(&format!("the landing, way {k}"), &b, &mut bad);
        }
    }
    none(bad);
    println!("over it {over} ways of 12");
}

#[test]
fn over_the_rail_of_the_well() {
    let mut bad = vec![];
    let b = off_the_lobby();
    fall_and_save("from the lobby", &b, &mut bad);
    // From under the roof, letting go on the way.
    let mut b = at("atrium", v3(11.0, 0.02, 0.0), 0.0);
    lodging::on_to_the_wall(&mut b).and_then(|_| lodging::by_the_stair(&mut b)).unwrap();
    b.walk_to(v3(4.0, 35.0, 6.9), 0.25).unwrap();
    b.look_at(v3(4.0, 34.0, 0.0)).unwrap();
    for go in [20, 34, 50, 66, 80] {
        let mut c = again(&b, false);
        c.wait(1.0);
        run(&mut c, LEAP, go as f32 / 60.0);
        c.press_throw();
        c.wait(0.3);
        fall_and_save(&format!("from the roof, {go}"), &c, &mut bad);
    }
    none(bad);
}

/// Off the top of a wall that was a floor.
#[test]
fn sideways_off_the_store() {
    let mut b = at("exchange-porch", v3(-7.0, -3.3, 91.75), 0.0);
    let r = lodging::plate(&b, 0);
    b.plumb_to(r).unwrap();
    let _ = b.walk(v3(-10.4, 30.0, 91.75), 0.5, 12.0, |s| !s.player.grounded && s.player.pos.y > 6.0);
    b.wait(0.4);
    assert!(!b.sim.player.grounded && b.sim.player.up().y < 0.5, "{}", b.place());
    let mut bad = vec![];
    fall_and_save("off the store", &b, &mut bad);
    none(bad);
}

/// Catching yourself on the way down the Well puts you on a wall between two
/// galleries nobody can get out from between. Letting go has to get you out.
#[test]
fn caught_half_way_down_the_well() {
    let mut bad = vec![];
    let mut caught = 0;
    for rose in 0..2usize {
        for wait in [0.0f32, 0.1, 0.3, 0.5, 0.8, 1.1, 1.4] {
            let mut b = at("atrium", v3(10.4, 0.02, 5.0), 0.0);
            let p = b.sim.rose(lodging::plate(&b, rose)).p;
            b.look_at(p).unwrap();
            for _ in 0..240 {
                track(&mut b, p, LEAP);
                if b.sim.player.pos.y < -0.4 {
                    break;
                }
            }
            for _ in 0..(wait * 60.0) as u32 {
                track(&mut b, p, Input::default());
            }
            b.press_cast();
            if !comes_to_rest(&mut b, 12.0) {
                bad.push(format!("{rose}, {wait}: never came to rest"));
                continue;
            }
            if b.sim.player.up().y > 0.9 {
                continue;
            }
            caught += 1;
            for old in [false, true] {
                let mut c = again(&b, old);
                // Whatever was tried first.
                run(&mut c, LEAP, 1.0);
                c.choose(Art::Gravitas).unwrap();
                c.press_throw();
                if !comes_to_rest(&mut c, 12.0) || c.sim.player.pos.y < -0.1 {
                    bad.push(format!("{rose}, {wait}, old {old}: let go, and still {}", c.place()));
                }
            }
        }
    }
    println!("caught {caught} times of 14");
    none(bad);
}

/// Keep the eyes on a point, as a hand on a mouse would.
fn track(b: &mut Bot, at: Vec3, i: Input) {
    let p = &b.sim.player;
    let d = p.frame.inverse() * (at - p.eye());
    let (yaw, pitch) = ((-d.x).atan2(-d.z), d.y.atan2(Vec2::new(d.x, d.z).length()));
    let pi = std::f32::consts::PI;
    let dy = (yaw - p.yaw + pi).rem_euclid(2.0 * pi) - pi;
    b.tick(Input { look: Vec2::new(dy, pitch - p.pitch).clamp_length_max(0.15), ..i });
}

/// Down the back of an armchair on the lounge wall: neither standing nor
/// falling, and nothing to be done about it.
#[test]
fn down_the_back_of_a_chair() {
    let mut bad = vec![];
    let mut hung = 0;
    let start = at("atrium", v3(11.0, 0.02, 0.0), 0.0);
    // Everywhere behind the chairs would be 48 places. One in three, as a rule.
    let few = if std::env::var("SPIRE_FUZZ").is_ok() { 1 } else { 3 };
    for iy in 0..4 {
        for iz in (iy % few..12).step_by(few) {
            let mut b = again(&start, false);
            let p = &mut b.sim.player;
            p.pos = v3(-12.99, 25.4 + iy as f32 * 0.4, -6.6 + iz as f32 * 0.3);
            p.frame = glam::Quat::from_rotation_arc(Vec3::Y, Vec3::X);
            b.sim.prev = b.sim.player;
            b.wait(0.4);
            if !b.sim.player.grounded {
                continue;
            }
            b.tick(Input { look: Vec2::new(1.57, 0.0), ..Default::default() });
            b.press_throw();
            run(&mut b, Input { mv: Vec2::Y, ..Default::default() }, 1.0);
            b.wait(1.0);
            hung += !b.sim.player.grounded as u32;
            for old in [false, true] {
                let mut c = again(&b, old);
                if !comes_to_rest(&mut c, 8.0) {
                    bad.push(format!("{iy} {iz}, old {old}: {}", c.place()));
                }
            }
        }
    }
    // And in the very spot where somebody was once found.
    let mut b = at("atrium", v3(11.0, 0.02, 0.0), 0.0);
    b.sim.player.pos = v3(-12.66, 24.34, -4.20);
    b.sim.prev = b.sim.player;
    if !comes_to_rest(&mut b, 8.0) {
        bad.push(format!("left hanging at {}", b.place()));
    }
    println!("hung {hung} times");
    none(bad);
}

/// The natural thing to press as the floor goes, whatever the moment.
#[test]
fn letting_go_in_the_loading_door() {
    let mut b = at("exchange-porch", v3(-7.0, -3.3, 91.75), 0.0);
    let r = lodging::plate(&b, 0);
    b.plumb_to(r).unwrap();
    b.walk_to(v3(-10.4, 2.5, 90.6), 0.3).unwrap();
    b.look_at(b.sim.player.eye() + (v3(-10.4, 2.5, 89.0) - b.sim.player.pos)).unwrap();
    let street = b.sim.player.area;
    let on = Input { mv: Vec2::Y, ..Default::default() };
    let mut n = 0;
    let mut c = again(&b, false);
    while c.sim.player.area == street && n < 200 {
        c.tick(on);
        n += 1;
    }
    assert_eq!(area(&c), "bonded-store");
    let mut bad = vec![];
    for k in n - 40..n + 8 {
        let mut c = again(&b, false);
        for _ in 0..k {
            c.tick(on);
        }
        c.press_throw();
        c.wait(3.0);
        let p = c.sim.player.pos;
        // Behind the front there is nothing but the back of it, and no way out.
        if !c.sim.player.grounded || (area(&c) == "exchange-porch" && p.x < -11.0 && p.y < 1.0) {
            bad.push(format!("{} ticks before the doorway: {}", n - k, c.place()));
        }
    }
    none(bad);
}

/// Letting go under the roof with one foot in the door of the Exchange. From
/// the back of the lintel one could walk in on the ceiling, out at the gate, and
/// up through the sea.
#[test]
fn nobody_goes_in_at_the_exchange_on_their_head() {
    let mut b = at("atrium", v3(11.0, 0.02, 0.0), 0.0);
    lodging::on_to_the_wall(&mut b).and_then(|_| lodging::by_the_stair(&mut b)).unwrap();
    b.path(&[v3(4.0, 35.0, 11.2), v3(-5.2, 35.0, 11.2)]).unwrap();
    b.use_thing("exchange-open").unwrap();
    b.wait(9.0);
    let a = b.sim.player.area;
    let w = b.sim.world.clone();
    let p = w.areas[a].portals.iter().find(|p| p.name == "exchange").unwrap();
    b.look_at(p.pose.point(v3(0.0, 1.64, -3.0))).unwrap();
    let mut bad = vec![];
    for want in [0.5f32, 0.4, 0.35, 0.3, 0.25, 0.2, 0.15, 0.1, 0.05, 0.0, -0.1, -0.25] {
        let mut c = again(&b, false);
        for _ in 0..500 {
            let q = &c.sim.player;
            let eye = if q.area == a { q.eye() } else { p.xf.inv().point(q.eye()) };
            if p.local(eye).z <= want {
                break;
            }
            c.tick(Input { mv: Vec2::new(0.0, 0.25), ..Default::default() });
        }
        c.press_throw();
        c.wait(3.0);
        for _ in 0..240 {
            c.tick(Input { mv: Vec2::Y, ..Default::default() });
            if area(&c) == "exchange-porch" && c.sim.player.up().y < 0.0 {
                bad.push(format!("{want} before the door: on their head, {}", c.place()));
                break;
            }
        }
        if !comes_to_rest(&mut c, 10.0) {
            bad.push(format!("{want} before the door: never came down, {}", c.place()));
        }
    }
    none(bad);
}

/// Anything at all: plates, letting go, leaping about, and leaving off and
/// coming back in the middle of it, all over the tower. It always ends on
/// solid ground, the ordinary way up, with somewhere to go.
#[test]
fn nobody_is_ever_trapped() {
    let w = tower();
    let runs: u64 = std::env::var("SPIRE_FUZZ").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let mut starts = vec![];
    for (ai, a) in w.areas.iter().enumerate() {
        // Where there are plates, more often.
        let n = if w.roses.iter().any(|r| r.area == ai) { runs * 4 } else { runs };
        let mut from = vec![a.spawn.p];
        from.extend(a.openings.iter().filter(|o| o.up == Vec3::Y).map(|o| o.path[0]));
        starts.extend((0..n).map(|k| (a.name, from[k as usize % from.len()], k)));
    }
    let starts = &starts;
    let bad: Vec<String> = std::thread::scope(|s| {
        let hands: Vec<_> = (0..4).map(|n| s.spawn(move || starts.iter().skip(n).step_by(4).filter_map(|(a, p, k)| at_random(a, *p, *k).err()).collect::<Vec<_>>())).collect();
        hands.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    println!("{} goes at it", starts.len());
    none(bad);
}

fn at_random(name: &str, from: Vec3, seed: u64) -> Result<(), String> {
    let mut r = Rng::new(seed * 7919 + from.x.to_bits() as u64 + from.z.to_bits() as u64);
    let mut b = at(name, from + Vec3::Y * 0.05, r.f() * 6.28);
    // Whatever is locked is open, and nobody is there to mind.
    b.sim.open_all();
    b.sim.flags.insert(spire_sim::watch::VOICE.into());
    let mut said = String::new();
    for turn in 0..40 {
        let p = b.sim.player;
        let roses: Vec<usize> = (0..b.sim.world.roses.len()).filter(|&i| b.sim.world.roses[i].area == p.area).collect();
        if !roses.is_empty() && r.chance(0.6) {
            let to = b.sim.rose(roses[(r.f() * 0.999 * roses.len() as f32) as usize]).p;
            for _ in 0..30 {
                track(&mut b, to, Input::default());
            }
        } else {
            b.tick(Input { look: Vec2::new(r.range(-3.0, 3.0), r.range(-0.5, 0.5)), ..Default::default() });
        }
        for _ in 0..1 + r.int(3) {
            let i = Input { mv: Vec2::new(r.range(-0.4, 0.4), r.range(-0.2, 1.0)), look: Vec2::new(r.range(-0.03, 0.03), 0.0), jump: r.chance(0.5), sprint: r.chance(0.7), crouch: r.chance(0.1), ..Default::default() };
            for _ in 0..10 + r.int(60) {
                b.tick(i);
            }
            if r.chance(0.35) {
                b.press_cast();
            } else if r.chance(0.3) {
                b.press_throw();
            }
            if r.chance(0.25) {
                b = again(&b, r.chance(0.5));
            }
        }
        let p = &b.sim.player;
        if !p.pos.is_finite() {
            return Err(format!("{name} {seed}: nowhere, on turn {turn}"));
        }
        said = b.place();
    }
    // Now let go of everything, and be somewhere.
    if b.sim.asleep.is_some() || b.sim.rapt.is_some() {
        b.wait(60.0);
    }
    b.choose(Art::Gravitas)?;
    let lost = |b: &Bot, how: &str| Err(format!("{name} {seed}: {how}: {}, after {said}", b.place()));
    for _ in 0..3 {
        if b.sim.player.up().y < 0.999 {
            b.press_throw();
        }
        if !comes_to_rest(&mut b, 25.0) {
            return lost(&b, "never at rest");
        }
    }
    let p = b.sim.player;
    let a = &b.sim.world.areas[p.area];
    // In a street that is overhead, letting go only drops one into the sky, and
    // being put back in the road is as right a way up as there is.
    let road = a.open_sky && a.openings.iter().any(|o| o.up.y < -0.999) && p.up().y < -0.999;
    if p.up().y < 0.999 && !road || p.pos.y < a.floor.max(a.deep) {
        return lost(&b, "not the right way up, or too far down");
    }
    if a.name == "exchange-porch" && p.pos.x < -11.0 && p.pos.y < 1.0 && (80.0..94.0).contains(&p.pos.z) {
        return lost(&b, "shut in behind the front of the store");
    }
    // One way or another there is a way on from there.
    let mut most = 0.0f32;
    for k in 0..16 {
        let mut c = again(&b, k % 2 == 1);
        c.tick(Input { look: Vec2::new(k as f32 * 0.785, 0.0), ..Default::default() });
        for n in 0..120 {
            c.tick(Input { mv: Vec2::Y, sprint: k < 8, jump: n % 30 == 5, ..Default::default() });
            most = most.max(if c.sim.player.area != p.area { 9.0 } else { c.sim.player.pos.distance(p.pos) });
        }
        if most > 2.0 {
            return Ok(());
        }
    }
    lost(&b, &format!("got no further than {most:.2} m"))
}

#[test]
fn a_put_back_is_said_and_not_said_again() {
    let mut c = again(&off_the_lobby(), true);
    c.wait(30.0);
    let n = c.seen.iter().filter(|e| matches!(e, Event::Say(s) if s.contains("thinks better"))).count();
    assert!((1..=2).contains(&n) && c.sim.player.grounded, "put back {n} times: {}", c.place());
}
