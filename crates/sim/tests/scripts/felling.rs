//! The clearing in the Felling, from the gate to the chair.
use super::{crown, fair, haul, house, mill, shore, slip, town};
pub use super::exchange::here;
use glam::Vec3;
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::Art;
use spire_sim::player::Input;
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

/// From the boat to the last rail there is, a stretch at a time.
pub type Step = fn(&mut Bot) -> Res;
pub const STEPS: &[(&str, Step)] = &[
    ("the wave", shore::wave),
    ("the road", shore::road),
    ("the snow", shore::snow),
    ("lane", lane),
    ("bridge", bridge),
    ("gap", gap),
    ("ride", ride),
    ("seat", seat),
    ("out of the court", out),
    ("the carriage", haul::carriage),
    ("the two loads", haul::loads),
    ("the plank", haul::plank),
    ("the jib", haul::jib_over),
    ("out of the haul", haul::out),
    ("into the slip", |b| b.go_through("on")),
    ("the shot", slip::shot),
    ("the fin", slip::fin),
    ("the pile", slip::pile),
    ("the leap", slip::ride),
    ("onto the crown", |b| b.go_through("on")),
    ("the heath", crown::heath),
    ("the strike", crown::strike),
    ("the oak", crown::oak),
    ("the kite", crown::kite),
    ("the shaft", crown::shaft),
    ("the roof", crown::roof),
    ("out of the level", |b| b.go_through("on")),
    ("over the river", mill::over),
    ("the hoist", mill::hoist),
    ("the saw", mill::saw),
    ("the lock", mill::lock),
    ("the flume", mill::ride),
    ("into the town", |b| b.go_through("on")),
    ("the washing", town::washing),
    ("the ascent", town::ascent),
    ("the weight", town::turned),
    ("the tree", town::down),
    ("in at the window", |b| b.go_through("window")),
    ("the stairs", house::stairs),
    ("the key", house::key),
    ("the agreement", house::agreement),
    ("up the lane", |b| b.go_through("on")),
    ("the gallopers", fair::gallopers),
    ("the engine", fair::engine),
    ("the wheel", fair::wheel),
    ("the slide", fair::slide),
    ("the boats", fair::boats),
    ("the ghost train", fair::train),
    ("the tea", fair::tea),
    ("down the well", fair::well),
];
pub fn all(b: &mut Bot) -> Res {
    STEPS.iter().try_for_each(|(what, f)| f(b).map_err(|e| format!("{what}: {e}")))
}

/// The same, from the top of the floor below.
pub fn play(b: &mut Bot) -> Res {
    crossing(b)?;
    all(b)
}

/// Into the boat, wherever it is, and over.
pub fn over(b: &mut Bot, middle: Vec3, push: &str, to: &str) -> Res {
    b.walk_to(middle, 0.12)?;
    b.wait(0.4);
    b.use_thing(push)?;
    b.wait(0.6);
    if !b.flag("ferry:sea-moves") && !b.flag("ferry:wood-moves") {
        return Err(format!("the boat did not go: {}", b.place()));
    }
    // Trying all the way to get out of it.
    for k in 0..60 * 29 {
        let way = [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z][k / 150 % 4];
        let h = b.sim.player.heading();
        let mv = glam::Vec2::new(way.dot(h.cross(Vec3::Y)), way.dot(h));
        b.tick(Input { mv, jump: k % 90 == 0, ..Default::default() });
    }
    b.wait(4.0);
    here(b, to)
}

/// Over from High Water, and out on to the boards.
pub fn crossing(b: &mut Bot) -> Res {
    here(b, "above-the-exchange")?;
    over(b, v3(2.12, -2.4, 8.12), "to-the-greenwood", "the-landing")?;
    b.need("ferry:wood-tied")?;
    b.path(&[v3(-2.12, -0.9, 20.15), v3(-0.3, -0.6, 20.0)])
}

/// From the rail back to the fair, by the well.
pub fn up_the_well(b: &mut Bot) -> Res {
    use spire_sim::places::felling::fair::{BROW, WELL};
    b.path(&[v3(0.0, -0.6, -8.0), v3(2.4, -0.6, -4.0), v3(2.6, -0.6, 0.0)])?;
    // A run, a jump on to the kerb, and in. Then hold still.
    b.look_at(v3(0.0, b.sim.player.eye().y, 0.0))?;
    for _ in 0..240 {
        let p = &b.sim.player;
        if b.sim.world.areas[p.area].name == "the-fair" {
            break;
        }
        let (off, on) = (p.pos.with_y(0.0).length(), p.grounded);
        let far = p.pos.x > 0.15;
        b.tick(Input { mv: glam::Vec2::Y * far as u8 as f32, jump: on && off < 2.1, ..Default::default() });
    }
    b.land()?;
    here(b, "the-fair")?;
    let y = b.sim.player.pos.y - BROW;
    if !(2.0..3.9).contains(&y) {
        return Err(format!("not in the roof of the well: {}", b.place()));
    }
    // To the front of it, over the steps.
    b.walk(WELL + v3(0.0, y, 1.0), 0.12, 4.0, |_| false)?;
    b.upright()?;
    b.path(&[WELL + v3(0.0, 0.06, 2.9)])
}
