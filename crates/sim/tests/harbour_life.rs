//! Once the Exchange has its voice back, somebody is using it.
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::Iso;
use spire_sim::places;
use spire_sim::player::Player;
use spire_sim::sim::{Event, Sim};
use spire_sim::watch::VOICE;
use spire_sim::world::World;
use std::sync::{Arc, OnceLock};

fn porch() -> Arc<World> {
    static W: OnceLock<Arc<World>> = OnceLock::new();
    W.get_or_init(|| Arc::new(places::by_name("porch").unwrap())).clone()
}

fn stand(area: &str, p: glam::Vec3) -> Bot {
    let w = porch();
    let mut sim = Sim::new(w.clone());
    sim.player = Player::new(w.area_named(area).unwrap(), Iso::yaw(p, 0.0));
    sim.prev = sim.player;
    Bot::new(sim)
}

/// What stirs in so many seconds: when, where and what.
fn stirs(b: &mut Bot, secs: f32) -> Vec<(f32, String)> {
    let mut v = vec![];
    for _ in 0..(secs * 60.0) as i32 {
        b.sim.tick(&Default::default());
        for e in std::mem::take(&mut b.sim.events) {
            if let Event::Stir { pos, life, .. } = e {
                v.push((b.sim.time as f32, format!("{life:?} at {pos:.1}")));
            }
        }
    }
    v
}

#[test]
fn the_street_is_lived_in_and_never_twice_the_same() {
    let street = v3(2.0, -3.3, 60.0);
    let mut b = stand("exchange-porch", street);
    assert!(stirs(&mut b, 60.0).is_empty(), "somebody spoke in the silence");
    b.sim.flags.insert(VOICE.into());
    assert!(stirs(&mut b, 14.0).is_empty(), "somebody talked over the great bell");
    // Then everybody at once, and fewer and fewer of them.
    let cry = stirs(&mut b, 26.0);
    let half = cry.iter().filter(|c| c.0 < 60.0 + 14.0 + 13.0).count();
    println!("{} remarks, {half} of them in the first half", cry.len());
    assert!(cry.len() >= 40 && half > cry.len() * 6 / 10);
    assert!(cry.windows(2).all(|w| w[0].1 != w[1].1 && w[1].0 - w[0].0 < 2.0));
    let all = stirs(&mut b, 600.0);
    println!("{} in ten minutes", all.len());
    for (t, w) in all.iter().take(20) {
        println!("  {t:>6.1}  {w}");
    }
    assert!((50..130).contains(&all.len()), "{} in ten minutes", all.len());
    let gaps: Vec<f32> = all.windows(2).map(|w| w[1].0 - w[0].0).collect();
    let most = gaps.iter().copied().fold(0.0, f32::max);
    assert!(most < 26.0, "nothing at all for {most:.0} s");
    for k in ["Talk(0)", "Talk(1)", "Timber", "Rigging", "Bell"] {
        assert!(all.iter().any(|a| a.1.starts_with(k)), "never any {k}");
    }
    // Nobody but a bell says a thing twice running, and no stretch of it comes round again.
    assert!(all.windows(2).all(|w| w[0].1 != w[1].1 || w[0].1.starts_with("Bell")), "the same twice running");
    let run: Vec<&String> = all.iter().map(|a| &a.1).collect();
    for i in 0..run.len() - 6 {
        assert!((i + 1..run.len() - 5).all(|j| run[i..i + 6] != run[j..j + 6]), "it repeats itself from number {i}");
    }
}

#[test]
fn the_same_game_always_sounds_the_same() {
    let go = || {
        let mut b = stand("exchange-porch", v3(4.0, -3.3, 100.0));
        b.sim.flags.insert(VOICE.into());
        b.sim.tick(&Default::default());
        b
    };
    let (mut a, mut b) = (go(), go());
    let whole = stirs(&mut a, 120.0);
    assert_eq!(whole, stirs(&mut b, 120.0));
    // Saved and come back to, it goes on from there.
    let mut c = go();
    stirs(&mut c, 60.0);
    let mut c = Bot::new(Sim::load(porch(), &c.sim.save()).unwrap());
    let rest = stirs(&mut c, 59.0);
    let whole: Vec<_> = whole.into_iter().filter(|w| w.0 > 61.0).collect();
    assert!(!rest.is_empty());
    assert!(whole.ends_with(&rest) || rest.iter().all(|r| whole.contains(r)), "{rest:?}\n{whole:?}");
}

/// Indoors it comes in by the door; on top of the tower it comes up from below.
#[test]
fn it_is_heard_from_everywhere_in_the_city() {
    for (area, p) in [("bonded-store", v3(0.0, 0.0, -6.0)), ("custom-house", v3(-9.2, 0.0, -3.0)), ("exchange-hall", v3(0.0, 0.0, -3.0)), ("above-the-exchange", v3(0.0, 0.0, 0.8))] {
        let mut b = stand(area, p);
        b.sim.flags.insert(VOICE.into());
        stirs(&mut b, 40.0);
        let n = stirs(&mut b, 180.0);
        println!("{area}: {} in three minutes", n.len());
        assert!(n.len() >= 8, "{area}: {} in three minutes", n.len());
        assert!(n.iter().any(|a| a.1.starts_with("Talk")), "{area}: nobody to be heard");
    }
}

/// The great bell is rung from where it hangs, wherever there is a way to it.
#[test]
fn the_great_bell_rings_from_its_tower() {
    for (area, p, by) in [("exchange-porch", v3(2.0, -3.3, 60.0), "exchange-porch"), ("bonded-store", v3(0.0, 0.0, -6.0), "exchange-porch"), ("exchange-hall", v3(0.0, 0.0, -13.0), "exchange-hall"), ("above-the-exchange", v3(0.0, 0.0, 0.8), "exchange-hall")] {
        let mut b = stand(area, p);
        b.sim.flags.insert(VOICE.into());
        b.sim.tick(&Default::default());
        let from = b.sim.events.iter().find_map(|e| if let Event::Bell { area, pos, .. } = e { Some((*area, *pos)) } else { None }).expect("no bell");
        assert_eq!(b.sim.world.areas[from.0].name, by, "heard in {area}");
        assert!(from.1.y > 20.0, "it hangs high: {}", from.1);
    }
}
