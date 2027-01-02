//! The town: over the wall by the washing, up by the fire, and down by the tree.
use super::felling::{force, touch};
use glam::Vec3;
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::places::felling::town::*;

type Res = Result<(), String>;

pub fn washing(b: &mut Bot) -> Res {
    b.path(&[on(0.0, 36.0), on(-1.4, 33.8)])?;
    b.use_thing("town-washing")?;
    b.path(&[on(-0.8, 31.0), on(-1.4, 27.6)])?;
    force(b, v3(LINE.x + 0.5, 0.62, 26.8), "sheet-two")?;
    b.wait(0.6);
    b.path(&[on(-1.6, 31.5), on(-3.4, 33.0), on(LINE.x, 32.0), LINE + v3(0.0, 0.0, 0.4), NEXT + v3(0.0, 0.0, 0.4), LAST + v3(0.0, 0.0, 0.5), v3(LAST.x, WALK, WALL)])?;
    b.path(&[v3(4.0, WALK, WALL - 0.2), v3(4.9, WALK - 0.3, WALL - 1.55), v3(9.6, 0.1, WALL - 1.55), v3(8.6, 0.03, 15.0)])
}

pub fn ascent(b: &mut Bot) -> Res {
    b.path(&[v3(1.0, 0.03, 9.0), v3(-4.0, 0.03, 3.0), v3(-4.3, 0.03, 0.2)])?;
    b.use_thing("town-balloon")?;
    b.path(&[v3(-6.4, 0.03, -3.2), v3(-7.1, 0.2, -4.6), BASKET])?;
    b.burn(BASKET + Vec3::Y * 2.34)?;
    b.burn(BASKET + v3(1.2, -0.08, 0.72))?;
    b.need("cast-off")?;
    b.wait(8.6);
    if b.sim.player.pos.y < GALLERY - 0.1 {
        return Err(format!("not up: {}", b.place()));
    }
    b.path(&[v3(-10.4, GALLERY, BASKET.z), v3(-10.4, GALLERY, -6.1)])?;
    b.use_thing("town-weight")
}

pub fn turned(b: &mut Bot) -> Res {
    b.path(&[v3(-10.2, GALLERY, -7.6)])?;
    // It is no use asking the tree first.
    touch(b, HOOK)?;
    b.need("hitched")?;
    b.wait(0.6);
    touch(b, WEIGHT)?;
    b.need("weight")?;
    b.wait(2.0);
    b.need("tree-aside")?;
    force(b, WAGGON + Vec3::Y * 1.4, "waggon")?;
    b.wait(3.2);
    b.need("waggon")
}

pub fn down(b: &mut Bot) -> Res {
    let k = b.sim.world.parts.iter().position(|p| p.id == "the tree").unwrap();
    let at = b.sim.poses[k].point(Vec3::Y * 9.0);
    force(b, at, "tree-down")?;
    b.wait(1.6);
    b.need("tree-down")?;
    b.path(&[v3(-10.3, GALLERY, BASKET.z), BASKET.with_y(GALLERY)])?;
    b.need("aloft-stays")?;
    b.use_thing("vent")?;
    b.wait(8.6);
    b.path(&[v3(-7.1, 0.2, -4.6), v3(-3.0, 0.03, -5.4), v3(3.4, 0.03, -6.2)])?;
    b.use_thing("town-tree").or_else(|_| b.path(&[v3(6.3, 0.03, -5.7)]).and_then(|_| b.use_thing("town-tree")))?;
    let s = along(2.6);
    b.path(&[v3(5.4, 0.03, -7.6), s.with_y(0.03) + v3(-1.55, 0.0, 2.3), s, along(8.0), along(14.0), along(18.2), v3(-7.0, LEADS, -24.4)])?;
    b.path(&[v3(-5.4, LEADS, -26.2), WINDOW - Vec3::X * 0.7])
}

pub fn all(b: &mut Bot) -> Res {
    washing(b)?;
    ascent(b)?;
    turned(b)?;
    down(b)
}
