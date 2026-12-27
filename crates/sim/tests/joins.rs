//! The seventh floor is joined to itself. A thing seen round the join is four
//! metres off to look at and twenty in the plan, and Manus goes by looking.
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::glam::Vec3;
use spire_sim::level::{Art, Iso};
use spire_sim::places;
use spire_sim::player::Player;
use spire_sim::sim::Sim;
use std::sync::Arc;

#[test]
fn manus_holds_what_it_sees_through_a_join() {
    let w = Arc::new(places::tower());
    let a = w.area_named("seventh-floor").unwrap();
    let mut joins = 0;
    for q in w.areas[a].portals.iter().filter(|p| p.to_area == a) {
        joins += 1;
        for d in [1.0f32, 2.5] {
            let mut sim = Sim::new(w.clone());
            for art in Art::ALL {
                sim.flags.insert(art.flag().into());
            }
            sim.player = Player::new(a, Iso::yaw(q.pose.point(v3(0.0, 0.0, 2.2)), 0.0));
            sim.prev = sim.player;
            let mut b = Bot::new(sim);
            // Somebody has carried the chapel's candle up here and put it down.
            let k = b.body("candle");
            let c = &mut b.sim.bodies[k];
            (c.area, c.pos, c.vel) = (a, q.xf.point(q.pose.point(v3(0.3, 0.3, -d))), Vec3::ZERO);
            b.wait(1.0);
            let from = b.sim.bodies[k].pos;
            b.choose(Art::Manus).unwrap();
            b.look_at(q.xf.inv().point(from)).unwrap();
            b.wait(0.1);
            b.press_cast();
            assert!(b.sim.held.is_some_and(|h| h.0 == k), "not taken, {d} m past the join");
            b.wait(1.0);
            assert!(b.sim.held.is_some(), "dropped, {d} m past the join");
            // And it goes where it is looked.
            b.look_at(q.xf.inv().point(from + Vec3::Y * 0.8)).unwrap();
            b.wait(1.0);
            assert!(b.sim.held.is_some() && b.sim.bodies[k].pos.y > from.y + 0.4, "held, and only risen {:.2}", b.sim.bodies[k].pos.y - from.y);
        }
    }
    assert!(joins >= 2, "the floor is not joined to itself any more");
}
