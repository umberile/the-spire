//! The tide bell can be thrown a long way. Wherever it comes down it can be
//! fetched from there, or it goes back to where it was.
use glam::{Quat, Vec3};
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::{Art, Iso};
use spire_sim::places::{self, exchange::street::in_reach};
use spire_sim::player::{Input, Player};
use spire_sim::rng::Rng;
use spire_sim::sim::{Saved, Sim};
use spire_sim::works::Aim;
use spire_sim::world::World;
use std::sync::{Arc, OnceLock};

fn porch() -> Arc<World> {
    static PORCH: OnceLock<Arc<World>> = OnceLock::new();
    PORCH.get_or_init(|| Arc::new(places::by_name("porch").unwrap())).clone()
}

/// In the street, with the bell set down a step ahead.
fn out_with_it(p: Vec3, yaw: f32) -> (Bot, usize) {
    let mut sim = Sim::new(porch());
    for art in Art::ALL {
        sim.flags.insert(art.flag().into());
    }
    // Nobody comes over about it.
    sim.flags.insert(spire_sim::watch::VOICE.into());
    sim.flags.insert("cage-up".into());
    sim.chosen = Some(Art::Manus);
    sim.player = Player::new(0, Iso::yaw(p, yaw.to_radians()));
    sim.prev = sim.player;
    let mut b = Bot::new(sim);
    b.wait(6.0);
    let i = b.body("tide-bell");
    let at = b.sim.player.pos + Quat::from_rotation_y(yaw.to_radians()) * v3(0.0, 0.5, -1.6);
    put(&mut b, i, at);
    b.wait(1.0);
    (b, i)
}

fn put(b: &mut Bot, i: usize, at: Vec3) {
    let c = &mut b.sim.bodies[i];
    (c.area, c.pos, c.vel, c.spin, c.still) = (0, at, Vec3::ZERO, Vec3::ZERO, 0.0);
    b.sim.prev_bodies = b.sim.bodies.clone();
}

fn home(b: &Bot, i: usize) -> bool {
    let d = &b.sim.world.bodies[i];
    b.sim.bodies[i].area == d.area && b.sim.bodies[i].pos.distance(d.pose.p) < 0.4
}

/// Taken hold of, and wheeled out overhead.
fn lift(from: Vec3, yaw: f32, up: f32) -> Option<(Bot, usize)> {
    let (mut b, i) = out_with_it(from, yaw);
    b.look_at(b.sim.bodies[i].pos).ok()?;
    b.press_cast();
    b.sim.mind?;
    for _ in 0..24 {
        b.look_at(far(&b, yaw, up)).ok()?;
        b.tick(Input { wheel: 1, ..Default::default() });
        b.tick(Input::default());
    }
    b.wait(0.8);
    b.sim.mind.is_some().then_some((b, i))
}

fn far(b: &Bot, yaw: f32, up: f32) -> Vec3 {
    b.sim.player.eye() + Quat::from_rotation_y(yaw.to_radians()) * Quat::from_rotation_x(up.to_radians()) * Vec3::NEG_Z * 30.0
}

#[test]
fn thrown_where_nobody_can_get_at_it() {
    let mut r = Rng::new(17);
    let more = std::env::var("SPIRE_FUZZ").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    // From, which way, how high it was held, and how high it was pushed.
    let mut tries = vec![(v3(6.0, -3.2, 30.0), 91.0f32, 67.0f32, 47.0f32), (v3(0.6, -3.1, 110.5), 221.0, 58.0, 48.0)];
    for _ in 0..12 * more {
        tries.push((v3(r.range(-9.0, 9.0), -0.08, r.range(7.6, 9.0)), r.range(-40.0, 40.0), r.range(45.0, 78.0), r.range(35.0, 60.0)));
        tries.push((v3(r.range(-6.0, 6.0), -3.1, r.range(14.0, 122.0)), r.range(0.0, 360.0), r.range(30.0, 75.0), r.range(15.0, 70.0)));
    }
    let (mut went, mut threw) = (0, 0);
    for (from, yaw, up, push) in tries {
        let Some((mut b, i)) = lift(from, yaw, up) else { continue };
        b.look_at(far(&b, yaw, push)).unwrap();
        b.press_throw();
        b.wait(25.0);
        threw += 1;
        let c = b.sim.bodies[i];
        assert!(home(&b, i) || c.area != 0 || (in_reach(c.pos) && c.still >= 0.5), "from {from}, {yaw} {up} {push}: left at {:.2}", c.pos);
        went += home(&b, i) as u32;
    }
    println!("{threw} thrown, {went} came home");
    assert!(threw > 6 && went > 0);
}

/// It was left up there by a version that did not mind.
#[test]
fn a_save_with_it_on_the_harbour_wall() {
    for p in [v3(3.51, 7.81, 0.92), v3(-15.05, 8.51, 30.47), v3(4.75, 7.81, -2.63), v3(-34.0, -2.2, 60.0)] {
        let (mut b, i) = out_with_it(v3(0.0, -0.1, 8.0), 0.0);
        put(&mut b, i, p);
        let mut s: Saved = serde_json::from_str(&serde_json::to_string(&b.sim.save()).unwrap()).unwrap();
        s.firm = None;
        let mut b = Bot::new(Sim::load(porch(), &s).unwrap());
        b.wait(14.0);
        assert!(home(&b, i), "still at {}", b.sim.bodies[i].pos);
    }
}

#[test]
fn it_is_not_taken_from_anybody() {
    // Held up in the air for a good while.
    let (mut b, i) = lift(v3(6.0, -3.2, 30.0), 91.0, 67.0).unwrap();
    b.wait(12.0);
    assert!(b.sim.held.is_some_and(|h| h.0 == i) && b.sim.bodies[i].pos.y > 3.0, "{} at {}", b.sim.held.is_some(), b.sim.bodies[i].pos);
    // And hung on its hook, which is higher than anybody could leave it.
    let (mut b, i) = out_with_it(v3(-5.7, -0.1, 8.4), 0.0);
    let n = b.sim.world.nodes.iter().position(|n| n.name == "tide bell").unwrap();
    let at = b.sim.world.nodes[n].pose.p;
    put(&mut b, i, at - Vec3::Y * 1.2);
    b.wait(20.0);
    assert!(b.flag("tide-hung") && b.sim.bodies[i].pos.distance(at) < 1.6, "{}", b.sim.bodies[i].pos);
}

/// Wherever it is left lying, it can be taken hold of from the ground.
#[test]
fn everywhere_it_stays_it_can_be_had() {
    let mut bad = vec![];
    let mut n = 0;
    let (mut b, i) = out_with_it(v3(0.0, -0.1, 8.0), 0.0);
    let w = b.sim.world.clone();
    let mut spots = vec![];
    for k in 0..46 {
        let z = 3.8 + 2.8 * k as f32;
        spots.extend((-4..=4).map(|j| v3(j as f32 * 2.45 + (k % 3) as f32 * 0.3 - 0.3, 0.0, z)));
        if (58.0..76.5).contains(&z) {
            spots.extend((0..5).map(|j| v3(10.4 + 2.6 * j as f32, 0.0, z)));
        }
    }
    // Not on to its own hook, where it stays.
    let hook = w.nodes.iter().find(|n| n.name == "tide bell").unwrap().pose.p;
    for s in spots.into_iter().filter(|s| s.with_y(hook.y).distance(hook) > 2.5) {
        // On to whatever is lowest there, and on to whatever is highest.
        for from in [2.9f32, -2.0] {
            let y = if s.z < 9.4 { from.max(0.5) } else { from };
            let up = w.areas[0].bvh.ray(s.with_y(y), Vec3::Y, 3.0, false);
            let down = w.areas[0].bvh.ray(s.with_y(y), Vec3::NEG_Y, 8.0, false);
            // Not started off inside a wall.
            if down.is_none_or(|h| h.0 < 0.35 || h.1.n.y < 0.0) || up.is_some_and(|h| h.0 < 0.35 || h.1.n.y > 0.0) {
                continue;
            }
            put(&mut b, i, s.with_y(y));
            for _ in 0..240 {
                b.tick(Input::default());
                if b.sim.bodies[i].still >= 0.5 {
                    break;
                }
            }
            let p = b.sim.bodies[i].pos;
            if b.sim.bodies[i].area != 0 || !in_reach(p) || b.sim.hung(i) {
                continue;
            }
            n += 1;
            if !can_be_had(&mut b, i) {
                bad.push(format!("{p:.2}, dropped from {:.2}", s.with_y(y)));
            }
        }
    }
    println!("{n} places tried");
    assert!(n > 200 && bad.is_empty(), "of {n}:\n{}", bad.join("\n"));
}

/// Is there somewhere on the ground near by from which force takes hold of it?
fn can_be_had(b: &mut Bot, i: usize) -> bool {
    let w = b.sim.world.clone();
    let keep = b.sim.player;
    let p = b.sim.bodies[i].pos;
    let mut found = false;
    'out: for r in [1.8f32, 3.5, 6.0, 9.0] {
        for k in 0..16 {
            let q = p + Quat::from_rotation_y(k as f32 * 0.3927) * Vec3::Z * r;
            if !in_reach(q.with_y(0.0)) {
                continue;
            }
            let top = if q.z < 9.3 { 1.5 } else { -1.6 };
            let Some(h) = w.areas[0].bvh.ray(q.with_y(top), Vec3::NEG_Y, 4.0, false) else { continue };
            let feet = q.with_y(top - h.0 + 0.02);
            let side = |d: Vec3| w.areas[0].bvh.ray(feet + Vec3::Y * 0.9, d, 0.36, true).is_none();
            if h.1.n.y < 0.7 || !(side(Vec3::X) && side(Vec3::NEG_X) && side(Vec3::Z) && side(Vec3::NEG_Z)) {
                continue;
            }
            b.sim.player = Player::new(0, Iso::yaw(feet, 0.0));
            let d = (p - b.sim.player.eye()).normalize();
            for up in 0..4 {
                b.sim.player.yaw = (-d.x).atan2(-d.z);
                b.sim.player.pitch = d.y.asin() + 0.02 * up as f32;
                if b.sim.aim().0 == Aim::Body(i) {
                    found = true;
                    break 'out;
                }
            }
        }
    }
    b.sim.player = keep;
    found
}

/// Put down in the porch, it is at somebody's feet and stays there.
#[test]
fn it_can_be_put_down_in_the_porch() {
    for p in [v3(0.0, 0.0, 2.6), v3(0.8, 0.0, 1.6), v3(-0.6, 0.0, 3.9)] {
        let (mut b, i) = out_with_it(v3(0.0, -0.1, 8.0), 0.0);
        put(&mut b, i, p + Vec3::Y * 0.5);
        b.wait(12.0);
        let at = b.sim.bodies[i].pos;
        assert!(b.sim.bodies[i].area == 0 && at.with_y(0.0).distance(p) < 1.0, "put down at {p}, now at {at}");
        assert!(can_be_had(&mut b, i), "but not to be had at {at}");
    }
}

/// The door back to the Lodging comes out on its roof. What is dropped from
/// there is as good as lost, and comes home like anything else.
#[test]
fn it_comes_home_from_the_lodging() {
    let w = Arc::new(places::by_name("approach").unwrap());
    let (street, atrium) = (w.area_named("exchange-porch").unwrap(), w.area_named("atrium").unwrap());
    for p in [v3(3.27, 18.4, 9.86), v3(-6.88, 0.4, -9.66)] {
        let mut b = Bot::new(Sim::new(w.clone()));
        b.sim.player = Player::new(street, Iso::yaw(v3(0.0, -0.1, 8.0), 0.0));
        b.sim.prev = b.sim.player;
        let i = b.body("tide-bell");
        let c = &mut b.sim.bodies[i];
        (c.area, c.pos, c.vel, c.spin, c.still) = (atrium, p, Vec3::ZERO, Vec3::ZERO, 0.0);
        b.sim.prev_bodies = b.sim.bodies.clone();
        b.wait(12.0);
        assert!(home(&b, i), "still at {} in {}", b.sim.bodies[i].pos, w.areas[b.sim.bodies[i].area].name);
    }
}
