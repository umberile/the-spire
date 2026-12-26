//! The places of the game.
pub mod approach;
pub mod cliff;
pub mod figures;
pub mod colossus;
pub mod front;
pub mod gothic;
pub mod lab;
pub mod land;
pub mod props;
pub mod tower;
pub mod vestibule;

use crate::level::{Rule, When};
use crate::world::World;

/// Everything from the pass upwards, joined doorway to doorway.
pub fn tower() -> World {
    let (mut w, v) = std::thread::scope(|s| {
        let v = s.spawn(vestibule::build);
        (approach::build(), v.join().unwrap())
    });
    w.rules.push(Rule { flag: "signed-in", when: vec![When::Read("register")], text: "Behind the inner doors a lock turns over, twice. A coat falls.", keeps: true });
    let n = w.areas.len();
    w.absorb(v);
    w.link((1, "vestibule"), (n, "porter"));
    w
}

pub fn by_name(name: &str) -> Option<World> {
    match name {
        "lab" => Some(lab::build()),
        "vestibule" => Some(vestibule::build()),
        "approach" => Some(tower()),
        _ => None,
    }
}
