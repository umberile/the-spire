//! Mrs Aske's: the wardrobe on the stairs, a key that was not caught, and out.
use super::felling::{force, touch};
use glam::Vec3;
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::places::felling::house::*;

type Res = Result<(), String>;

pub fn stairs(b: &mut Bot) -> Res {
    b.path(&[v3(2.8, UP, 0.2), v3(5.0, UP, 0.9), v3(6.6, UP, 0.5), v3(8.2, UP, 0.5), v3(8.6, UP, -2.4)])?;
    b.use_thing("house-sums")?;
    b.path(&[v3(8.2, UP, 0.5), v3(6.4, UP, 0.6), v3(5.5, UP, 1.72)])?;
    force(b, BIG + v3(-0.2, 1.72, 0.05), "wardrobe")?;
    b.wait(2.2);
    b.path(&[v3(3.1, UP, 1.2), v3(3.0, UP, 2.7), v3(HEAD + 0.3, UP - 0.25, 2.7), v3(FOOT, 0.02, 2.7), v3(8.1, 0.02, 2.4), v3(8.2, 0.02, 1.0)])
}

pub fn key(b: &mut Bot) -> Res {
    b.path(&[v3(8.6, 0.02, -0.4)])?;
    touch(b, GUARD + v3(-0.4, 0.0, 0.1))?;
    b.need("guard")?;
    b.wait(0.7);
    touch(b, KEY)?;
    b.need("key")?;
    b.wait(0.8);
    b.use_thing("take-key")?;
    b.need("has-key")
}

pub fn agreement(b: &mut Bot) -> Res {
    b.path(&[v3(7.6, 0.02, -0.9), v3(5.3, 0.02, -0.6), v3(3.9, 0.02, -0.6), v3(3.35, 0.02, -0.75)])?;
    b.use_thing("house-deed")?;
    b.use_thing("house-book")?;
    b.path(&[v3(3.9, 0.02, -0.6), v3(5.3, 0.02, -0.6), v3(BACK, 0.02, -2.4)])?;
    b.use_thing("back-unlock")?;
    b.wait(1.0);
    b.path(&[v3(BACK + 0.05, 0.02, -3.4), on(BACK, -5.2), on(BACK, -10.0), on(BACK, -15.0)])?;
    b.use_thing("house-gate")?;
    b.path(&[on(BACK, -16.0), on(BACK, -19.0), on(BACK, OUT + 2.6)])
}
