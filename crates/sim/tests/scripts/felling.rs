//! The clearing in the Felling, from the gate to the chair.
use glam::Vec3;
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::Art;
use spire_sim::places::felling::{folly, tree, wood};
use spire_sim::sim::Focus;

type Res = Result<(), String>;

pub fn on(x: f32, z: f32) -> Vec3 {
    v3(x, wood::lie(x, z), z)
}
/// By hand.
pub fn touch(b: &mut Bot, at: Vec3) -> Res {
    b.use_at(at, |f| matches!(f, Focus::Stop(_)))?;
    b.wait(0.1);
    Ok(())
}
/// From a way off.
pub fn force(b: &mut Bot, at: Vec3, flag: &str) -> Res {
    b.choose(Art::Manus)?;
    b.look_at(at)?;
    let was = b.flag(flag);
    b.press_cast();
    b.wait(0.1);
    if b.flag(flag) == was {
        return Err(format!("force did nothing to the {flag} at {at:.1} from {}; aimed at {:?} {}", b.place(), b.sim.aim().0, match b.sim.aim().0 { spire_sim::works::Aim::Part(k) => b.sim.world.parts[k].id, _ => "" }));
    }
    Ok(())
}

pub fn lane(b: &mut Bot) -> Res {
    b.path(&[on(wood::lane(35.0), 35.0), on(wood::lane(28.3), 28.3)])?;
    touch(b, on(wood::lane(26.2), 26.2) + Vec3::Y * 1.2)?;
    b.wait(1.0);
    b.path(&[on(wood::lane(24.0), 24.0), on(1.2, 17.6)])?;
    b.use_thing("orders")
}

/// Burn the rope, and let the tree down across the cut.
pub fn bridge(b: &mut Bot) -> Res {
    b.path(&[on(0.4, 11.0), on(1.5, 8.4)])?;
    b.use_thing("his-note")?;
    b.path(&[on(3.4, 11.6)])?;
    b.burn(v3(5.72, wood::lie(6.6, 13.4) + 1.9, 13.12))?;
    b.wait(1.6);
    b.need("rope-gone")?;
    climb(b)?;
    touch(b, tree::on(1.3, 0.0))?;
    b.wait(2.2);
    b.need("tree")
}
pub fn climb(b: &mut Bot) -> Res {
    b.path(&[on(0.0, 9.9), v3(0.0, 1.96, 6.1), v3(0.0, 1.96, 4.9)])
}

/// Over, and in by the gap that the tree is stopping up.
pub fn gap(b: &mut Bot) -> Res {
    b.path(&[tree::on(4.0, 1.0), tree::on(10.0, 1.0), tree::on(15.6, 1.0), v3(-1.7, 1.2, -12.35)])?;
    touch(b, tree::on(16.0, 1.0) - v3(0.6, 0.3, 0.0))?;
    b.wait(2.2);
    if b.flag("tree") {
        return Err("it would not go back up".into());
    }
    b.path(&[v3(-1.7, 0.4, -13.8), on(-0.9, -14.5), on(0.0, -15.0), on(0.0, -17.6), on(2.7, -20.0), on(2.7, -26.8)])
}

/// Down it comes, down come the leaves, and up goes the traveller.
pub fn ride(b: &mut Bot) -> Res {
    force(b, tree::on(26.0, 0.0) - Vec3::Y * 1.2, "tree")?;
    b.wait(2.2);
    force(b, folly::FOOT + v3(0.9, 0.3, 0.0), "gust")?;
    b.wait(1.6);
    b.path(&[on(1.7, -26.2), v3(1.5, 1.1, -20.4), v3(1.2, 1.2, -19.6), tree::on(23.0, 1.0)])?;
    touch(b, tree::on(24.4, 1.0))?;
    b.wait(2.4);
    if b.sim.player.pos.y < 9.0 {
        return Err(format!("left behind: {}", b.place()));
    }
    force(b, v3(folly::AT.x - 2.5, folly::DECK - 0.25, folly::IN), "gust")?;
    b.wait(1.4);
    b.path(&[tree::on(25.1, 0.0), folly::FOOT + v3(0.5, 0.3, 0.0), v3(4.6, folly::DECK, folly::IN), v3(5.3, folly::DECK, -20.3)])
}

pub fn seat(b: &mut Bot) -> Res {
    b.use_thing("seat")?;
    b.wait(7.0);
    b.need("seated")?;
    b.need("tree")?;
    if b.sim.seat.is_none() || (b.sim.player.yaw - folly::FACING).cos() < 0.99 {
        return Err(format!("not in the chair, looking at the view: {:?}, {}", b.sim.seat, b.sim.player.yaw));
    }
    // And up again.
    b.walk(v3(5.3, folly::DECK, -21.4), 0.4, 6.0, |_| false).ok();
    if b.sim.seat.is_some() {
        return Err("stuck in the chair".into());
    }
    b.use_thing("card")
}

/// Off the top of the folly, and out at the end of the court.
pub fn out(b: &mut Bot) -> Res {
    b.path(&[v3(4.8, folly::DECK, folly::IN)])?;
    b.walk(v3(2.2, 0.0, folly::IN), 0.8, 9.0, |s| s.player.pos.y < 2.0).ok();
    b.wait(1.5);
    b.path(&[on(-2.4, -22.0), on(-2.8, -30.0), on(-4.0, -35.2), on(-4.0, -38.6)])?;
    b.go_through("on")
}

pub fn all(b: &mut Bot) -> Res {
    lane(b)?;
    bridge(b)?;
    gap(b)?;
    ride(b)?;
    seat(b)?;
    out(b)
}
