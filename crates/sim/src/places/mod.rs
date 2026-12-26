//! The places of the game.
pub mod approach;
pub mod cliff;
pub mod figures;
pub mod front;
pub mod lab;
pub mod land;
pub mod props;
pub mod tower;

use crate::world::World;

pub fn by_name(name: &str) -> Option<World> {
    match name {
        "lab" => Some(lab::build()),
        "approach" => Some(approach::build()),
        _ => None,
    }
}
