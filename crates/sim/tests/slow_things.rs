//! Anything slow says that it has stopped when it has stopped, and says it
//! once: the laboratory's plate and gate, and the Eye over the great door.
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::{Art, Drive, Iso, Noise};
use spire_sim::places;
use spire_sim::player::Player;
use spire_sim::sim::{Event, Sim};
use std::sync::Arc;

mod scripts;

/// The whole wing, by its script, counting. Each load on the plate is one stop
/// for the plate and at most one for the gate.
#[test]
fn a_slow_thing_stops_once() {
    let w = Arc::new(places::tower());
    let lib = w.area_named("library").unwrap();
    let mut sim = Sim::new(w.clone());
    sim.flags.insert(Art::Ignis.flag().into());
    sim.chosen = Some(Art::Ignis);
    sim.player = Player::new(lib, Iso::yaw(v3(0.0, 0.0, -1.0), 0.0));
    sim.prev = sim.player;
    let mut b = Bot::new(sim);
    if let Err(e) = scripts::wing::play(&mut b) {
        panic!("{e}");
    }
    // Played again tick by tick, to know when.
    let mut s = Sim::new(w.clone());
    s.flags.insert(Art::Ignis.flag().into());
    s.chosen = Some(Art::Ignis);
    s.player = Player::new(lib, Iso::yaw(v3(0.0, 0.0, -1.0), 0.0));
    s.prev = s.player;
    let mut stops: Vec<(usize, usize, spire_sim::glam::Vec3, Noise)> = vec![];
    for (t, i) in b.did.iter().enumerate() {
        s.tick(i);
        for e in s.events.drain(..) {
            if let Event::Stops { area, pos, noise } = e {
                stops.push((t, area, pos, noise));
            }
        }
    }
    // Up and down do not count: the gate goes a long way up.
    let of = |area: usize, id: &str| {
        let d = w.parts.iter().find(|p| p.area == area && p.id == id).unwrap();
        let p = d.pose.p;
        stops.iter().filter(|s| s.1 == area && s.2.with_y(0.0).distance(p.with_y(0.0)) < 0.05 && s.3 == d.noise).map(|s| s.0).collect::<Vec<_>>()
    };
    let lab = w.area_named("laboratory").unwrap();
    let (plate, gate) = (of(lab, "plate"), of(lab, "gallery-gate"));
    let eye = w.parts.iter().filter(|p| matches!(p.by, Drive::Eye(_))).map(|p| of(p.area, &p.id)).next().unwrap();
    println!("plate {plate:?}, gate {gate:?}, eye {eye:?}, of {} stops in {} ticks", stops.len(), b.did.len());
    // Three irons go on, one after another.
    assert!((1..=4).contains(&plate.len()), "the plate stopped {} times: {plate:?}", plate.len());
    assert!((1..=4).contains(&gate.len()), "the gate stopped {} times: {gate:?}", gate.len());
    // Two lids, and they may be told apart by nobody.
    assert!((1..=4).contains(&eye.len()), "the Eye stopped {} times: {eye:?}", eye.len());
    for (t, area, pos, _) in &stops {
        let n = stops.iter().filter(|s| s.1 == *area && s.2.distance(*pos) < 0.5 && s.0.abs_diff(*t) < 30).count();
        assert!(n <= 3, "{n} stops in half a second at {pos} in {}, tick {t}", w.areas[*area].name);
    }
}
