//! The rules and the edges of the Exchange's street: what the tide clerk says
//! in every order of the bells, and that the street is the only way to go.
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::glam::{Quat, Vec2, Vec3};
use spire_sim::level::{Art, Iso, Verb};
use spire_sim::places;
use spire_sim::player::{Input, Player};
use spire_sim::sim::{Event, Sim};
use spire_sim::watch::VOICE;
use spire_sim::world::World;
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

#[allow(dead_code)]
mod scripts;
use scripts::exchange;

fn city() -> Arc<World> {
    static CITY: OnceLock<Arc<World>> = OnceLock::new();
    CITY.get_or_init(|| Arc::new(places::by_name("porch").unwrap())).clone()
}

fn at(area: &str, p: Vec3, yaw: f32) -> Bot {
    let w = city();
    let mut sim = Sim::new(w.clone());
    for art in Art::ALL {
        sim.flags.insert(art.flag().into());
    }
    sim.player = Player::new(w.areas.iter().position(|a| a.name == area).unwrap(), Iso::yaw(p, yaw));
    sim.prev = sim.player;
    Bot::new(sim)
}

fn ok(b: &Bot, r: Result<(), String>) {
    if let Err(e) = r {
        panic!("{e}\nafter {:?}", &b.seen[b.seen.len().saturating_sub(8)..]);
    }
}

/// What is on her slate, and what can be asked or said, each of which there
/// must be exactly one of.
fn clerk(s: &Sim) -> (&'static str, &'static str, &'static [&'static str]) {
    let a = &s.world.areas[0];
    let there = |when: &str, until: &str| (when.is_empty() || s.flags.contains(when)) && (until.is_empty() || !s.flags.contains(until));
    let on = a.signs.iter().find(|s| s.text.contains("enquire within")).unwrap().pose.p;
    let slate: Vec<_> = a.signs.iter().filter(|t| t.pose.p.distance(on) < 0.02 && there(t.when, t.until)).map(|t| t.text).collect();
    let says: Vec<_> = a.interacts.iter().filter(|t| t.id.starts_with("clerk") && there(t.when, t.until)).collect();
    assert_eq!(slate.len(), 1, "on the slate at once: {slate:?}, with {:?}", s.flags);
    assert_eq!(says.len(), 1, "to be said at once: {:?}, with {:?}", says.iter().map(|t| t.id).collect::<Vec<_>>(), s.flags);
    let lines = if let Verb::Listen(l) = says[0].verb { l } else { &[][..] };
    (slate[0], says[0].id, lines)
}

/// Every set of bells, rung or hung or read about, before and after meeting
/// her: one message on the slate, and it is the right one.
#[test]
fn the_slate_says_one_thing() {
    let mut s = at("exchange-porch", v3(3.2, -0.1, 6.2), 0.0).sim;
    // Learned, and nothing else that could be left over from the time before.
    let plain = s.flags.clone();
    for k in 0..128u32 {
        let on = |i: u32| k >> i & 1 == 1;
        let rung = (k & 7).count_ones();
        let (met, hung, open, voice) = (on(3), on(4), on(5), on(6));
        // A bell that has not been hung cannot have been rung, the vault waits
        // for all three, and the voice is in the vault.
        if (on(1) && !hung) || (open && rung < 3) || (voice && !open) {
            continue;
        }
        // Twice over: with what the last state left lying about, and without.
        for clean in [false, true] {
            if clean {
                s.flags = plain.clone();
            }
            for (f, so) in [("bell-1", on(0)), ("bell-2", on(1)), ("bell-3", on(2)), ("met-clerk", met), ("clerk-waves", met), ("tide-hung", hung), ("vault-ready", rung == 3), ("vault-open", open), (VOICE, voice)] {
                if so { s.flags.insert(f.into()); } else { s.flags.remove(f); }
            }
            s.tick(&Default::default());
            let (slate, id, lines) = clerk(&s);
            let want = if voice {
                "HIGH WATER"
            } else if open {
                "Read it ALL"
            } else if hung && !on(1) {
                "THERE she is"
            } else {
                [if met { "3 bells" } else { "TIDES" }, "ONE", "TWO", "THREE"][rung as usize]
            };
            assert!(slate.contains(want), "{rung} rung, met {met}, hung {hung}: {slate:?}");
            assert_eq!(id == "clerk-hello", !met && !voice, "{id}, met {met}");
            if id == "clerk-hello" {
                continue;
            }
            // She sends nobody after a bell that has been rung.
            let said = lines.join(" ");
            let nets = said.contains("net on it");
            let store = said.contains("loading door") || said.contains("locked in his store");
            let custom = said.contains("seen one of them look at a ceiling") || said.contains("The third is in the Custom House");
            let waiting = hung && !on(1);
            let left = !voice && rung < 3 && !waiting;
            assert_eq!(nets, left && !on(0), "rung {:03b}: {said}", k & 7);
            assert_eq!(store, left && !on(1), "rung {:03b}: {said}", k & 7);
            // With only the market's rung she leaves the last until it is wanted.
            assert_eq!(custom, left && !on(2) && k & 7 != 1, "rung {:03b}: {said}", k & 7);
            assert_eq!(said.contains("Nobody has rung anything"), rung == 0 && !waiting && !voice);
        }
    }
}

/// From the harbour to her counter, and one question.
fn ask(b: &mut Bot) -> Result<(&'static str, &'static str), String> {
    b.walk_to(v3(3.2, 0.0, 6.2), 0.3)?;
    if clerk(&b.sim).1 == "clerk-hello" {
        b.use_thing("clerk-hello")?;
        b.wait(0.2);
    }
    let (slate, id, lines) = clerk(&b.sim);
    b.wait(0.5);
    b.seen.clear();
    b.use_thing(id)?;
    let heard: Vec<_> = b.seen.iter().filter_map(|e| if let Event::Say(t) = e { Some(*t) } else { None }).collect();
    if !heard.contains(&lines[0]) {
        return Err(format!("asked {id} and heard {:?}", b.seen));
    }
    Ok((slate, lines[0]))
}
fn to_the_street(b: &mut Bot) -> Result<(), String> {
    exchange::go(b, &[v3(0.6, 0.0, 7.6), v3(0.0, 0.0, 14.8), v3(2.6, 0.0, 22.0), v3(6.9, 0.0, 30.0), v3(6.6, 0.0, 47.0), v3(5.4, 0.0, 56.0), v3(0.0, 0.0, 61.0)])
}
fn back_to_her(b: &mut Bot) -> Result<(), String> {
    exchange::go(b, &[v3(5.4, 0.0, 54.0), v3(6.6, 0.0, 47.0), v3(6.9, 0.0, 30.0), v3(2.6, 0.0, 22.0), v3(0.0, 0.0, 15.6), v3(0.0, 0.0, 8.0)])
}

/// The harbour's own bell first, then the Custom House, then the market.
#[test]
fn the_bells_can_be_rung_backwards() {
    let mut b = at("exchange-porch", v3(0.0, 0.0, 0.8), 0.0);
    let r = (|| {
        exchange::gate(&mut b)?;
        to_the_street(&mut b)?;
        exchange::store(&mut b)?;
        exchange::carry(&mut b)?;
        let (slate, line) = ask(&mut b)?;
        if !slate.contains("ONE") || !line.contains("OURS") {
            return Err(format!("after the harbour's: {slate:?}, {line:?}"));
        }
        b.walk_to(v3(0.6, 0.0, 7.6), 0.3)?;
        // It ends by looking for the vault, which has a bell to wait for yet.
        let _ = exchange::custom(&mut b);
        b.need("bell-3")?;
        b.path(&[v3(6.0, 6.4, -7.4), v3(2.0, 6.4, -7.6), v3(-2.0, 6.4, -7.0), v3(-4.0, 6.4, -5.3), v3(-7.0, 6.4, -5.3), v3(-9.2, 6.4, -4.6)])?;
        b.upright()?;
        b.go_through("street")?;
        exchange::go(&mut b, &[v3(2.4, 0.0, 100.8), v3(2.0, 0.0, 95.0), v3(1.0, 0.0, 86.0), v3(3.6, 0.0, 70.0)])?;
        back_to_her(&mut b)?;
        let (slate, line) = ask(&mut b)?;
        if !slate.contains("TWO") || !line.contains("Two!") {
            return Err(format!("after the Custom House: {slate:?}, {line:?}"));
        }
        exchange::market(&mut b)?;
        exchange::linger(&mut b, 4.0)?;
        b.need("vault-open")?;
        exchange::go(&mut b, &[v3(11.2, 0.0, 61.0), v3(6.6, 0.0, 61.0)])?;
        back_to_her(&mut b)?;
        let (slate, _) = ask(&mut b)?;
        if slate.contains("Read it ALL") { Ok(()) } else { Err(format!("after the market: {slate:?}")) }
    })();
    ok(&b, r);
}

/// Somebody who goes straight past her to the market, and says good morning
/// with a bell already rung.
#[test]
fn a_bell_can_be_rung_before_good_morning() {
    let mut b = at("exchange-porch", v3(0.0, -0.1, 6.0), 0.0);
    let r = (|| {
        b.wait(0.1);
        exchange::market(&mut b)?;
        exchange::go(&mut b, &[v3(11.2, 0.0, 61.0), v3(6.6, 0.0, 61.0)])?;
        back_to_her(&mut b)?;
        if clerk(&b.sim) != ("I felt that in\nthe counter.\nThat's ONE.", "clerk-hello", &[][..]) {
            return Err(format!("{:?}", clerk(&b.sim)));
        }
        let (slate, line) = ask(&mut b)?;
        if slate.contains("ONE") && line.contains("That was a bell") { Ok(()) } else { Err(format!("{slate:?}, {line:?}")) }
    })();
    ok(&b, r);
}

/// Every place that can be got to by running and jumping, from the quay and
/// from the wreck's rigging, with nothing putting anybody back; and from which
/// of the others. Crates are where they were left, not heaped up into steps:
/// for whoever does that there is `beyond`. A step at a time, all of them together, so that it comes out
/// the same however the work is shared.
fn on_foot() -> Vec<(Vec3, usize)> {
    let mut w = places::by_name("porch").unwrap();
    let beyond = std::mem::take(&mut w.areas[0].beyond);
    assert!(!beyond.is_empty());
    let w = Arc::new(w);
    let key = |p: Vec3| (p / v3(1.8, 1.2, 1.8)).round().as_ivec3().to_array();
    let mut met = BTreeSet::new();
    let mut been: Vec<(Vec3, usize)> = [v3(0.0, -0.1, 6.0), v3(0.0, -3.3, 60.0), v3(-1.9, 2.3, 41.7), v3(0.4, 5.0, 42.7)].map(|p| (p, usize::MAX)).to_vec();
    // The same evening for every one of them: the shutters open, nobody about.
    let mut evening = Sim::new(w.clone());
    evening.flags.insert(VOICE.into());
    for _ in 0..1800 {
        evening.tick(&Default::default());
    }
    let evening = evening.save();
    let mut from = 0;
    while from < been.len() && been.len() < 6000 {
        let (next, all) = (AtomicUsize::new(from), &been);
        let mut found: Vec<(usize, usize, Vec3)> = std::thread::scope(|s| {
            let hands: Vec<_> = (0..4).map(|_| s.spawn(|| {
                let mut found = vec![];
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(p, _)) = all.get(i) else { return found };
                    let mut sim = Sim::load(w.clone(), &evening).unwrap();
                    for way in 0..8 {
                        // Run, and jump at whatever there is.
                        sim.player = Player::new(0, Iso::yaw(p + Vec3::Y * 0.02, way as f32 * std::f32::consts::FRAC_PI_4));
                        sim.prev = sim.player;
                        for t in 0..36 {
                            sim.tick(&Input { mv: Vec2::Y, sprint: true, jump: t == 14, ..Default::default() });
                        }
                        for _ in 0..90 {
                            if sim.player.grounded { break }
                            sim.tick(&Input { mv: Vec2::Y, ..Default::default() });
                        }
                        sim.events.clear();
                        let q = sim.player;
                        if q.area == 0 && q.grounded && q.up().y > 0.999 {
                            found.push((i, way, q.pos));
                        }
                    }
                }
            })).collect();
            hands.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        found.sort_by_key(|f| (f.0, f.1));
        from = been.len();
        been.extend(found.into_iter().filter(|f| met.insert(key(f.2))).map(|f| (f.2, f.0)));
    }
    been
}

/// Walls, not only rules: on foot, nobody gets behind the houses or the market,
/// off the ends of the quay, round the Exchange, or on to a roof.
#[test]
fn the_street_is_shut() {
    let been = on_foot();
    let w = city();
    let (lo, hi) = been.iter().fold((Vec3::MAX, Vec3::MIN), |m, (p, _)| (m.0.min(*p), m.1.max(*p)));
    println!("{} places, from {lo:.1} to {hi:.1}", been.len());
    assert!(been.len() > 600, "only {} places were reached", been.len());
    assert!(hi.z > 130.0 && lo.z < 4.0 && hi.x > 20.0, "it did not get about: {lo:.1} to {hi:.1}");
    let out = |p: Vec3| w.areas[0].beyond.iter().any(|b| p.cmpge(b.0).all() && p.cmple(b.1).all());
    let first = been.iter().position(|b| out(b.0));
    // How they got there, last step first.
    let way: Vec<_> = std::iter::successors(first, |i| Some(been[*i].1).filter(|k| *k != usize::MAX)).map(|i| format!("{:.2}", been[i].0)).take(12).collect();
    assert!(first.is_none(), "{} places behind the scenery, the first by way of {way:?}", been.iter().filter(|b| out(b.0)).count());
}

/// Up the front of the store from the loading plate, over the top and on to
/// the slates, and then let go. The way down behind is shut now, so there has
/// to be a way back from up there.
#[test]
fn the_roofs_give_people_back() {
    let w = city();
    for along in [0.0f32, -9.0, 6.0] {
        let mut b = at("exchange-porch", v3(-7.0, -3.3, 91.75), 90.0f32.to_radians());
        b.sim.flags.insert(VOICE.into());
        let r = (|| {
            b.wait(1.0);
            let plate = (0..w.roses.len()).filter(|&i| w.roses[i].area == 0).min_by(|&i, &j| {
                let to = v3(-10.4, 0.0, 91.75);
                b.sim.rose(i).p.distance(to).total_cmp(&b.sim.rose(j).p.distance(to))
            }).unwrap();
            b.plumb_to(plate)?;
            b.wait(0.6);
            // Up is along the front now. Sideways a while first, and then over.
            for (to, secs) in [(v3(0.0, 0.0, along), along.abs() / 3.2), (v3(0.0, 24.0, 0.0), 9.0)] {
                for _ in 0..(secs * 60.0) as u32 {
                    let p = b.sim.player;
                    let _ = b.walk(p.pos + to, 0.2, 1.0 / 60.0, |_| false);
                    if b.sim.player.pos.y > 14.5 || (b.sim.player.up().y > 0.9 && b.sim.player.grounded) {
                        break;
                    }
                }
            }
            println!("up to {}", b.place());
            let _ = b.upright();
            b.seen.clear();
            b.wait(6.0);
            println!("and then {}", b.place());
            Ok(())
        })();
        ok(&b, r);
        let p = b.sim.player.pos;
        assert!(p.y < -2.0 && p.x > -11.0 && p.z > 70.0, "left at {p:.2}");
        let r = exchange::go(&mut b, &[v3(-4.0, 0.0, 91.0), v3(0.0, 0.0, 86.0)]);
        ok(&b, r);
    }
}

/// The Greenwood is not to be walked to. Off the steps at the top of the sea,
/// in any direction, and one is back on them.
#[test]
fn nobody_walks_on_the_water() {
    let w = city();
    let wet = |p: &Player| w.areas[p.area].beyond.iter().any(|b| p.pos.cmpge(b.0).all() && p.pos.cmple(b.1).all());
    for yaw in (0..360).step_by(30) {
        let start = w.areas[w.area_named("above-the-exchange").unwrap()].spawn;
        let mut b = at("above-the-exchange", start.p, 0.0);
        b.sim.player.yaw = (yaw as f32).to_radians();
        let (mut on, mut worst, mut said) = (0u32, 0u32, 0);
        for t in 0..60 * 40 {
            b.sim.tick(&Input { mv: Vec2::Y, sprint: true, jump: t % 60 == 0, ..Default::default() });
            said += b.sim.events.drain(..).filter(|e| matches!(e, Event::Say(t) if *t == w.areas[b.sim.player.area].turned)).count();
            on = if b.sim.player.grounded && wet(&b.sim.player) { on + 1 } else { 0 };
            worst = worst.max(on);
        }
        println!("{yaw}: back {said} times, at {:.1}", b.sim.player.pos);
        assert!(worst < 3, "facing {yaw}, {worst} ticks on the water");
        b.wait(2.0);
        assert!(b.sim.player.grounded && !wet(&b.sim.player), "left at {}", b.place());
        assert!(b.sim.player.pos.distance(start.p) < 14.0, "out at {}", b.place());
    }
}

/// The shutters under the third bell say what they are made of, so that a note
/// is worth trying; and stop saying it once they are open.
#[test]
fn the_slats_can_be_asked_about() {
    let mut b = at("custom-house", v3(0.0, 0.0, -5.4), 0.0);
    b.sim.player.pos = v3(6.5, 6.4, -5.8);
    b.sim.player.frame = Quat::from_rotation_x(std::f32::consts::PI);
    b.sim.prev = b.sim.player;
    b.sim.flags.insert("met-clerk".into());
    b.wait(0.6);
    let r = (|| {
        b.use_thing("slats-look")?;
        if !b.seen.iter().any(|e| matches!(e, Event::Say(t) if t.contains("bronze behind them"))) {
            return Err("nothing was said".to_string());
        }
        b.sing()?;
        b.need("slats-open")?;
        b.wait(1.5);
        if b.use_thing("slats-look").is_ok() { Err("still shut, they say".into()) } else { b.use_thing("third-bell") }
    })();
    ok(&b, r);
}

/// Nothing in the store makes a sound until something in the city does.
#[test]
fn the_crate_is_quiet_until_it_can_be_heard() {
    let mut b = at("bonded-store", v3(-5.3, 4.42, -7.1), 0.0);
    b.wait(0.5);
    let heard = |b: &mut Bot, id: &str| {
        b.seen.clear();
        let r = b.use_thing(id);
        ok(b, r);
        b.seen.iter().filter_map(|e| if let Event::Say(t) = e { Some(*t) } else { None }).collect::<String>()
    };
    for _ in 0..4 {
        let said = heard(&mut b, "crate-holes");
        assert!(!said.contains("sound of") || said.contains("no sounds here"), "{said}");
    }
    b.sim.flags.insert(VOICE.into());
    b.wait(0.2);
    assert!(b.use_thing("crate-holes").is_err());
    let said = heard(&mut b, "crate-chewing");
    assert!(said.contains("chewing"), "{said}");
}
