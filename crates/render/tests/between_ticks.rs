//! What a fast screen shows between two ticks of the simulation, and that
//! nothing on it jumps.
use glam::*;
use spire_render::scene::{Frame, Fx};
use spire_sim::level::{Iso, Motion};
use spire_sim::player::{Input, Player};
use spire_sim::sim::{Ember, Sim};
use spire_sim::{bot::Bot, places};
use std::sync::Arc;

fn frame(s: &Sim, t: f32) -> Frame<'_> {
    Frame::of(s, t, 1.0, Vec3::ZERO, Vec2::ZERO)
}

/// At 144 pictures a second everything that moves goes on by even steps, and
/// does not stand still in some of them and hop in the others.
#[test]
fn everything_moves_evenly_on_a_fast_screen() {
    let w = Arc::new(places::by_name("porch").unwrap());
    let mut s = Sim::new(w.clone());
    // Until an Auditor is well under way.
    let far = |s: &Sim, was: Vec3| s.watchers[0].pos.distance(was);
    for _ in 0..3000 {
        let was = s.watchers[0].pos;
        s.tick(&Input::default());
        if far(&s, was) > 0.008 {
            break;
        }
    }
    s.swings[0].vel = 2.0;
    s.embers.push(Ember { area: 0, pos: vec3(0.0, 2.0, 20.0), vel: vec3(0.0, 3.0, 4.0), life: 3.0 });
    for _ in 0..3 {
        s.tick(&Input::default());
    }
    let mut left = 0.0f32;
    let mut was: Option<[Vec3; 3]> = None;
    let mut steps: [Vec<f32>; 3] = Default::default();
    for _ in 0..30 {
        left += 60.0 / 144.0;
        while left >= 1.0 {
            left -= 1.0;
            s.tick(&Input::default());
        }
        let f = frame(&s, left);
        // Far off he is drawn more plainly.
        let his = |m: usize| m == w.auditors[0].body || w.plainer.iter().any(|p| (p.mesh, p.far) == (w.auditors[0].body, m));
        let auditor = f.things.iter().find(|t| his(t.mesh)).unwrap().iso.p.with_y(0.0);
        let bell = f.things.iter().find(|t| t.mesh == w.nodes[0].mesh).unwrap().iso.point(Vec3::NEG_Y);
        let ember = f.fx.iter().find(|x| matches!(x.2, Fx::Ember { .. })).unwrap().1;
        let now = [auditor, bell, ember];
        if let Some(was) = was {
            (0..3).for_each(|i| steps[i].push(now[i].distance(was[i])));
        }
        was = Some(now);
    }
    for (what, v) in ["the Auditor", "the bell", "the ember"].iter().zip(&steps) {
        // Its pace may change, but not from one picture to the next.
        let mean = v.iter().sum::<f32>() / v.len() as f32;
        let jolt = v.windows(2).map(|p| (p[1] - p[0]).abs()).fold(0.0, f32::max);
        println!("{what}: {mean:.4} m a picture, changing by {jolt:.4} at most");
        assert!(mean > 1e-4, "{what} never moved");
        assert!(jolt < mean * 0.6, "{what} goes by fits and starts: {v:?}");
    }
}

/// Behind the counter one can walk round behind the tide clerk. Her head
/// follows as far as a neck goes and then turns back to the work, slowly.
#[test]
fn the_clerks_head_never_whips_round() {
    let w = Arc::new(places::by_name("porch").unwrap());
    let her = &w.people[0];
    let c = her.pose.p;
    let mut b = Bot::new(Sim::new(w.clone()));
    b.sim.player = Player::new(0, Iso::yaw(vec3(3.0, c.y, 4.5), 0.0));
    b.sim.prev = b.sim.player;
    b.wait(0.5);
    let gaze = |s: &Sim| {
        let f = frame(s, 1.0);
        let d = her.pose.inv().q * (f.things.iter().find(|t| t.mesh == her.head).unwrap().iso.q * Vec3::Z);
        d.x.atan2(d.z).to_degrees()
    };
    // In front of her she still looks up at whoever is there.
    let front = c + her.pose.q * vec3(0.9, 0.0, 1.2);
    let mut before = Sim::new(w.clone());
    before.player = Player::new(0, Iso::yaw(front, 0.0));
    before.prev = before.player;
    assert!(gaze(&before) > 15.0, "she does not look at somebody at the counter: {:.0} degrees", gaze(&before));

    b.path(&[vec3(3.3, c.y, 4.48), vec3(5.2, c.y, 4.48), vec3(6.4, c.y, 4.95), vec3(6.55, c.y, 5.2)]).expect("the way in behind the counter");
    let (mut last, mut worst, mut round) = (gaze(&b.sim), 0.0f32, vec![]);
    for n in 0..200 {
        let to = vec3(6.55, c.y, if n < 60 { 6.6 } else { 5.0 }) - b.sim.player.pos;
        let v = if to.with_y(0.0).length() < 0.1 { Vec3::ZERO } else { to.with_y(0.0).normalize() };
        let ahead = b.sim.player.heading();
        b.tick(Input { mv: vec2(v.dot(ahead.cross(Vec3::Y)), v.dot(ahead)), ..Default::default() });
        let now = gaze(&b.sim);
        worst = worst.max((now - last).abs());
        last = now;
        let at = her.pose.inv().point(b.sim.player.pos);
        round.push(at.x.atan2(at.z).to_degrees());
    }
    assert!(round.iter().any(|a| *a > 150.0) && round.iter().any(|a| *a < -150.0), "nobody went round behind her");
    println!("her head turns by {worst:.1} degrees in a tick at most");
    assert!(worst < 8.0, "her head jumps {worst:.0} degrees in one tick");
}

/// The light of a hanging on fire comes and goes with its flames, by no step
/// that would show on the wall.
#[test]
fn a_burning_cloth_does_not_go_out_like_a_lamp() {
    let w = Arc::new(places::by_name("vestibule").unwrap());
    let mut s = Sim::new(w.clone());
    let mut seen = 0;
    for k in (0..w.parts.len()).filter(|k| matches!(w.parts[*k].motion, Motion::Burn { .. })) {
        let (mut last, mut most) = (0.0f32, 0.0f32);
        for n in 0..=400 {
            s.put_part(k, n as f32 / 400.0);
            s.parts[k].at = vec2(0.1, -1.0);
            let f = frame(&s, 1.0);
            let now: f32 = f.lights.iter().filter(|l| l.radius == 15.0 && l.steady == Vec3::ZERO).map(|l| l.color.x).sum();
            assert!((now - last).abs() < 0.9, "{}: the light jumps from {last:.2} to {now:.2} with {:.0}% burnt", w.parts[k].id, n as f32 / 4.0);
            most = most.max(now);
            last = now;
        }
        assert!(most > 3.0 && last < 0.01, "{}: {most:.1} at the brightest and {last:.2} at the end", w.parts[k].id);
        s.put_part(k, 0.0);
        s.parts[k].lit = false;
        seen += 1;
    }
    assert!(seen > 0, "nothing here burns");
}

/// What lies beyond a doorway is left out while a door fills it. The door has
/// to be there, then: or there is a hole with the wrong things in it.
#[test]
fn only_a_door_that_is_there_shuts_a_doorway() {
    let w = Arc::new(places::tower());
    let mut n = 0;
    for (area, a) in w.areas.iter().enumerate() {
        for (i, p) in a.portals.iter().enumerate().filter(|x| !x.1.door.is_empty()) {
            let k = w.part(p.door).unwrap();
            let mut s = Sim::new(w.clone());
            for x in [0.0, 1.0] {
                s.put_part(k, x);
                let f = frame(&s, 1.0);
                let there = f.things.iter().any(|t| t.area == w.parts[k].area && t.mesh == w.parts[k].mesh && t.iso.p.distance(w.parts[k].pose.p) < 0.01);
                let shut = f.shut.contains(&(area, i));
                assert!(there || !shut, "{} in {}: nothing is there, and it is taken for shut", p.door, a.name);
                assert_eq!(shut, x != w.parts[k].away(), "{} in {}", p.door, a.name);
            }
            n += 1;
        }
    }
    assert!(n > 10, "{n} doors");
}

/// The renderer numbers whatever can move and is in a place in sight, and has
/// so many numbers. Nothing is to go missing for want of one.
#[test]
fn there_are_numbers_enough_for_everything_that_moves() {
    let w = Arc::new(places::by_name("approach").unwrap());
    let s = Sim::new(w.clone());
    let f = frame(&s, 1.0);
    let mut most = (0, "");
    for (i, a) in w.areas.iter().enumerate() {
        // From here through four doorways, as far as anybody can see.
        let mut near = vec![i];
        for _ in 0..4 {
            let more: Vec<usize> = near.iter().flat_map(|k| w.areas[*k].portals.iter().map(|p| p.to_area)).filter(|k| *k != usize::MAX && !near.contains(k)).collect();
            near.extend(more);
        }
        most = most.max((f.things.iter().filter(|t| near.contains(&t.area)).count(), a.name));
    }
    println!("{} things can move, and {} of them are within sight of {} at the very most", f.things.len(), most.0, most.1);
    assert!(most.0 <= 1023);
}
