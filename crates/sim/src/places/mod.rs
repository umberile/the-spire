//! The places of the game.
pub mod approach;
pub mod ascent;
pub mod chamber;
pub mod cliff;
pub mod figures;
pub mod angel;
pub mod emblem;
pub mod front;
pub mod gothic;
pub mod lab;
pub mod laboratory;
pub mod land;
pub mod landing;
pub mod library;
pub mod nods;
pub mod props;
pub mod stacks;
pub mod tower;
pub mod vestibule;

use crate::level::{Rule, When};
use crate::world::World;

/// Everything from the pass upwards, joined doorway to doorway.
pub fn tower() -> World {
    let (mut w, rooms) = std::thread::scope(|s| {
        let rooms = [vestibule::build, library::build, laboratory::build, chamber::build].map(|f| s.spawn(f));
        (approach::build(), rooms.map(|r| r.join().unwrap()))
    });
    w.rules.push(Rule { flag: "signed-in", when: vec![When::Read("register")], text: "Behind the inner doors a lock turns over, twice. A coat falls.", keeps: true });
    let [hall, lib, lab, up] = rooms.map(|r| {
        let n = w.areas.len();
        w.absorb(r);
        n
    });
    w.link((1, "vestibule"), (hall, "porter"));
    w.link((hall, "warm gate"), (lib, "warm gate"));
    w.link((lib, "laboratory"), (lab, "library"));
    w.link((lib, "upper door"), (lab, "gallery"));
    w.link((lib, "great door"), (up, "library"));
    w
}

pub fn by_name(name: &str) -> Option<World> {
    match name {
        "lab" => Some(lab::build()),
        "vestibule" => Some(vestibule::build()),
        "laboratory" => Some(laboratory::build()),
        "library" => Some(library::build()),
        "chamber" => Some(chamber::build()),
        "approach" => Some(tower()),
        _ => None,
    }
}
