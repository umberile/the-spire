//! What the traveller sees by moves the way a head does: never all at once.
use glam::{Vec2, Vec3};
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::{Art, Iso};
use spire_sim::places;
use spire_sim::player::{Input, Player};
use spire_sim::rng::Rng;
use spire_sim::sim::{Sim, DT};

mod scripts;

fn at(world: &str, area: &str, p: Vec3, yaw: f32) -> Bot {
    let w = std::sync::Arc::new(places::by_name(world).unwrap());
    let a = w.area_named(area).unwrap();
    let mut sim = Sim::new(w);
    sim.flags.insert(Art::Gravitas.flag().into());
    sim.player = Player::new(a, Iso::yaw(p, yaw));
    sim.prev = sim.player;
    let mut b = Bot::new(sim);
    b.wait(1.0);
    b
}

/// How far the eye rose in one tick, which way up soever. Being put back does
/// not count.
fn rise(b: &mut Bot, i: Input) -> f32 {
    let q = b.sim.player;
    b.tick(i);
    let p = &b.sim.player;
    if p.area != q.area || p.pos.distance(q.pos) > 0.8 { 0.0 } else { (p.eye() - q.eye()).dot(q.up()) }
}

/// Jumping up on to a thing used to lift the eye the height of it in a tick.
#[test]
fn landing_on_something_higher() {
    let mut r = Rng::new(5);
    let start = at("porch", "exchange-porch", v3(4.7, 0.9, 6.1), 0.0);
    let (mut up, mut most, mut heaved) = (0, 0.0f32, 0);
    for k in 0..240 {
        let mut b = Bot::new(Sim::load(start.sim.world.clone(), &start.sim.save()).unwrap());
        let from = [v3(4.67, -0.05, 6.14), v3(0.0, -0.05, 8.0), v3(-4.0, -0.05, 8.0), v3(0.0, -3.1, 20.0), v3(12.0, -3.1, 66.0)][k % 5];
        let from = from + v3(r.range(-2.0, 2.0), 0.4, r.range(-1.0, 1.0));
        b.sim.player = Player::new(b.sim.player.area, Iso::yaw(from, r.f() * 6.28));
        b.wait(0.7);
        if b.sim.player.pos.y > from.y {
            continue; // That was the inside of something.
        }
        for n in 0..150 {
            let was = b.sim.player;
            let d = rise(&mut b, Input { mv: Vec2::Y, sprint: k % 2 == 0, jump: n % 25 == 3, ..Default::default() });
            let p = &b.sim.player;
            // Climbing further in a tick than it was going, on to something.
            up += (!was.grounded && p.grounded && (p.pos - was.pos).dot(p.up()) > 0.06) as u32;
            // Thrown up a heap of crates by the corners of them, faster than
            // any eye should follow: it is let off, and counted.
            if p.ease < -0.55 {
                heaved += 1;
                continue;
            }
            let d = d - was.vel.y.max(p.vel.y).max(0.0) * DT;
            most = most.max(d);
            assert!(d < 0.12, "the eye went up {d:.2} m at once at {:.2}", p.pos);
        }
    }
    println!("landed on something higher {up} times, and the eye never rose more than {most:.3} m in a tick. Heaved for {heaved} ticks");
    assert!(up > 10 && heaved < 20, "{up}, {heaved}");
}

/// Up the front steps at a run: a slope, not a ratchet.
#[test]
fn up_a_stair() {
    let mut b = at("approach", "approach", v3(0.0, 7.2, 50.5), 0.0);
    let mut seen = vec![];
    while b.sim.player.pos.z > 43.6 && b.ticks < 600 {
        let d = rise(&mut b, Input { mv: Vec2::Y, sprint: true, ..Default::default() });
        if b.sim.player.pos.z < 46.0 {
            seen.push(d);
        }
    }
    let (lo, hi) = seen.iter().fold((9.0f32, 0.0f32), |a, d| (a.0.min(*d), a.1.max(*d)));
    println!("the eye rose between {lo:.4} and {hi:.4} m a tick, {} of them", seen.len());
    assert!(seen.len() > 10 && lo > 0.018 && hi < 0.041, "{lo} to {hi}");
    b.wait(0.7);
    assert!(b.sim.player.ease.abs() < 0.01, "it never caught up: {}", b.sim.player.ease);
}

/// Knees do not start bending at full speed.
#[test]
fn crouching() {
    let mut b = at("porch", "exchange-porch", v3(0.0, -0.05, 8.0), 0.0);
    let (hi, mut last) = (b.sim.player.eye().y, 0.0);
    for down in [true, false] {
        for _ in 0..30 {
            let d = rise(&mut b, Input { crouch: down, ..Default::default() });
            assert!((d - last).abs() < 0.03, "from {last:.3} to {d:.3} m a tick");
            last = d;
        }
        let low = spire_sim::player::STAND - spire_sim::player::CROUCH;
        assert!((hi - b.sim.player.eye().y - if down { low } else { 0.0 }).abs() < 0.01);
    }
    // Nor do they turn round all at once when the key is only tapped.
    for held in [1, 2, 4, 5, 7, 10] {
        last = 0.0;
        for i in 0..40 {
            let d = rise(&mut b, Input { crouch: i < held, ..Default::default() });
            assert!((d - last).abs() < 0.03, "held for {held}: from {last:.3} to {d:.3} m a tick");
            last = d;
        }
        assert!((hi - b.sim.player.eye().y).abs() < 0.001 && b.sim.player.crouch == 0.0, "held for {held}: {}", b.sim.player.crouch);
    }
}

/// Which way the camera is turned.
fn seen(b: &Bot) -> glam::Quat {
    b.sim.player.behind().0 * b.sim.player.look_rot()
}

/// Half over is twice as far as a quarter, and must not be twice as fast.
#[test]
fn how_fast_the_world_goes_round() {
    let mut b = at("atrium", "atrium", v3(11.0, 0.02, 0.0), 0.0);
    let fast = |b: &mut Bot, what: &str| {
        let (mut q, mut most, mut n) = (seen(b), 0.0f32, 0);
        while b.sim.player.tip < 1.0 {
            b.tick(Input::default());
            let r = seen(b);
            most = most.max(q.angle_between(r).to_degrees() / DT);
            (q, n) = (r, n + 1);
        }
        println!("{what}: {most:.0} degrees a second at the most, over {n} ticks");
        assert!(most < 300.0 && n < 60, "{what}: {most}, {n}");
    };
    b.choose(Art::Gravitas).unwrap();
    let r = scripts::lodging::plate(&b, 0);
    b.look_at(b.sim.rose(r).p).unwrap();
    b.press_cast();
    fast(&mut b, "a quarter");
    b.wait(2.0);
    // On the ceiling, and let go.
    let mut b = at("atrium", "atrium", v3(11.0, 0.02, 0.0), 0.0);
    b.sim.player.frame = glam::Quat::from_rotation_x(std::f32::consts::PI);
    b.sim.player.pos = v3(11.0, 2.3, 0.0);
    b.press_throw();
    assert!(b.sim.player.tip < 1.0);
    fast(&mut b, "a half");
}
