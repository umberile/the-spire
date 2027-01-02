//! The places of the game.
pub mod approach;
pub mod camp;
pub mod ascent;
pub mod chamber;
pub mod cliff;
pub mod exchange;
pub mod felling;
pub mod figures;
pub mod angel;
pub mod emblem;
pub mod front;
pub mod gothic;
pub mod greenwood;
pub mod lab;
pub mod laboratory;
pub mod land;
pub mod landing;
pub mod library;
pub mod lodging;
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
        let rooms = [vestibule::build, library::build, laboratory::build, chamber::build, lodging::room::build, lodging::corridor::build, lodging::service::build, lodging::atrium::build, lodging::chapel::build, lodging::porch::build, greenwood::build].map(|f| s.spawn(f));
        (approach::build(), rooms.map(|r| r.join().unwrap()))
    });
    w.rules.push(Rule { flag: "signed-in", when: vec![When::Read("register")], text: "Behind the inner doors a lock turns over, twice. A coat falls.", keeps: true });
    let [hall, lib, lab, up, room, seventh, stair, well, chapel, porch, _] = rooms.map(|r| {
        let n = w.areas.len();
        w.absorb(r);
        n
    });
    w.link((1, "vestibule"), (hall, "porter"));
    w.link((hall, "warm gate"), (lib, "warm gate"));
    w.link((lib, "laboratory"), (lab, "library"));
    w.link((lib, "upper door"), (lab, "gallery"));
    w.link((lib, "great door"), (up, "library"));
    w.link((up + 4, "712"), (room, "door"));
    w.link((room + 1, "door"), (seventh, "712"));
    w.link((seventh, "service"), (stair, "corridor"));
    w.link((stair, "hall"), (well, "baize"));
    w.link((well, "chapel"), (chapel, "well"));
    w.link((well, "exchange"), (porch, "roof"));
    launch(&mut w);
    w
}

/// From the top of the Exchange to the Greenwood.
fn launch(w: &mut World) {
    let at = |name| w.areas.iter().position(|a| a.name == name).unwrap();
    let (sea, ride) = (at("above-the-exchange"), at("the-ride"));
    w.link((sea, "sea gate"), (ride, "sea"));
}

/// The two cities, without the tower they are in.
pub fn crossing() -> World {
    let mut w = lodging::porch::build();
    w.absorb(greenwood::build());
    launch(&mut w);
    w
}

pub fn by_name(name: &str) -> Option<World> {
    match name {
        "lab" => Some(lab::build()),
        "valley" => Some(approach::build()),
        "vestibule" => Some(vestibule::build()),
        "laboratory" => Some(laboratory::build()),
        "library" => Some(library::build()),
        "chamber" => Some(chamber::build()),
        "rooms" => Some(lodging::room::build()),
        "corridor" => Some(lodging::corridor::build()),
        "service" => Some(lodging::service::build()),
        "atrium" => Some(lodging::atrium::build()),
        "chapel" => Some(lodging::chapel::build()),
        "auditors" => Some(exchange::showing()),
        "porch" => Some(lodging::porch::build()),
        "felling" => Some(felling::build()),
        "greenwood" => Some(greenwood::build()),
        "crossing" => Some(crossing()),
        "approach" => Some(tower()),
        _ => None,
    }
}
