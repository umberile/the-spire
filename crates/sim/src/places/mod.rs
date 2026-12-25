//! The places of the game.
pub mod lab;
pub mod props;
pub mod tower;

use crate::world::World;

pub fn by_name(name: &str) -> Option<World> {
    match name {
        "lab" => Some(lab::build()),
        _ => None,
    }
}
