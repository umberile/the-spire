//! From the gate at the end of the Lodging's roof, down the street under the
//! sea, to a boat on top of it. Three bells, and nobody taken by the arm.
use glam::Vec3;
use spire_sim::bot::Bot;
use spire_sim::geo::v3;
use spire_sim::level::Art;
use spire_sim::sim::Focus;
use spire_sim::watch::{Mood, EYES};

use super::lodging::plate;

fn area(b: &Bot) -> String {
    b.sim.world.areas[b.sim.player.area].name.to_string()
}
pub fn here(b: &Bot, want: &str) -> Result<(), String> {
    if area(b) == want { Ok(()) } else { Err(format!("this should be {want}: {}", b.place())) }
}

/// The nearest of them that is about to do something about it.
fn onto_us(s: &spire_sim::sim::Sim) -> Option<usize> {
    (0..s.watchers.len())
        .filter(|&i| s.world.auditors[i].area == s.player.area)
        .filter(|&i| matches!(s.watchers[i].mood, Mood::Coming(_)) && s.watchers[i].pos.distance(s.player.pos) < 9.0)
        .min_by(|a, b| s.watchers[*a].pos.distance(s.player.pos).total_cmp(&s.watchers[*b].pos.distance(s.player.pos)))
}

/// Walk somewhere, and remind anybody who comes over of their ledger.
pub fn go(b: &mut Bot, pts: &[Vec3]) -> Result<(), String> {
    let held = b.sim.held;
    for p in pts {
        for turn in 0.. {
            if let Err(e) = b.walk(*p, 0.3, 40.0, |s| onto_us(s).is_some()) {
                // One of them standing in the way with its nose in a book is
                // something to walk round, on whichever side there is room.
                let me = b.sim.player.pos;
                let there = (0..b.sim.watchers.len()).any(|i| b.sim.world.auditors[i].area == b.sim.player.area && b.sim.watchers[i].pos.distance(me) < 1.5);
                if !there || turn > 12 {
                    return Err(e);
                }
                let on = (*p - me).with_y(0.0).normalize_or_zero();
                let side = Vec3::new(on.z, 0.0, -on.x) * if turn % 2 == 0 { 1.5 } else { -1.5 };
                for q in [me - on * 0.3 + side, me + on * 1.4 + side] {
                    let _ = b.walk(q, 0.3, 3.0, |s| onto_us(s).is_some());
                }
                continue;
            }
            if b.sim.led.is_some() {
                return Err(format!("seen out, on the way to {p:.2}"));
            }
            if let (Some(h), None) = (held, b.sim.held) {
                return Err(format!("dropped {} at {} on the way to {p:.2}", b.sim.world.bodies[h.0].id, b.sim.bodies[h.0].pos));
            }
            let Some(i) = onto_us(&b.sim) else { break };
            if turn > 12 {
                return Err(format!("there is no getting past {} to {p:.2}", b.sim.world.auditors[i].id));
            }
            let at = b.sim.watchers[i].pos + Vec3::Y * EYES * 0.7;
            b.look_at(at)?;
            b.choose(Art::Vox)?;
            b.press_cast();
            b.wait(0.5);
        }
    }
    Ok(())
}

/// Stand there for a while, and do the same.
pub fn linger(b: &mut Bot, secs: f32) -> Result<(), String> {
    for _ in 0..(secs * 60.0) as u32 {
        if let Some(i) = onto_us(&b.sim) {
            let at = b.sim.watchers[i].pos + Vec3::Y * EYES * 0.7;
            b.look_at(at)?;
            b.choose(Art::Vox)?;
            b.press_cast();
            b.wait(0.4);
        }
        b.wait(1.0 / 60.0);
    }
    if b.sim.led.is_some() { Err("seen out, while waiting".into()) } else { Ok(()) }
}

/// Out of the market, until whoever goes round it is well away from a place,
/// and then back in to there. The place to wait is out of sight of the one who
/// goes round the ship, and of the one further up: a note at either of those
/// puts this one's nose in its ledger too, and it never goes anywhere.
fn in_when_clear(b: &mut Bot, to: Vec3) -> Result<(), String> {
    let out = v3(-0.6, 0.0, 66.5);
    if b.sim.player.pos.distance(out) > 1.5 && b.sim.player.pos.x > 8.0 {
        go(b, &[v3(11.0, 0.0, 61.0), v3(5.0, 0.0, 61.0)])?;
    }
    if b.sim.player.pos.distance(out) > 1.5 {
        go(b, &[out])?;
    }
    let i = b.sim.world.auditors.iter().position(|a| a.id == "market").unwrap();
    for _ in 0..90 {
        let w = &b.sim.watchers[i];
        if w.pos.distance(to) > 7.5 && w.pos.z > 66.0 && w.pos.x > 14.0 {
            return go(b, &[v3(5.0, 0.0, 61.0), v3(11.0, 0.0, 61.0), to]);
        }
        linger(b, 0.5)?;
    }
    Err(format!("it is never out of the way: {:?} at {}", b.sim.watchers[i].mood, b.sim.watchers[i].pos))
}

/// Through the gate and down to the clerk.
pub fn gate(b: &mut Bot) -> Result<(), String> {
    here(b, "exchange-porch")?;
    b.walk_to(v3(0.0, 0.0, 1.2), 0.3)?;
    let w = b.wick("lashing");
    let at = b.sim.wick_pos(w).1;
    b.burn(at)?;
    b.wait(5.0);
    b.need("gate-open")?;
    if b.sim.hush() > 0.01 {
        return Err("it is silent on this side of the gate already".into());
    }
    b.path(&[v3(0.0, 0.0, 6.0)])?;
    if b.sim.hush() < 0.99 {
        return Err(format!("it is not silent out here: {}", b.sim.hush()));
    }
    b.path(&[v3(3.2, 0.0, 6.2)])?;
    b.use_thing("tide-book")?;
    b.use_thing("clerk-hello")?;
    b.wait(1.0);
    b.need("met-clerk")?;
    b.use_thing("clerk-0")
}

/// The market: shut the flap, burn the net, and lean on the bell.
pub fn market(b: &mut Bot) -> Result<(), String> {
    b.path(&[v3(0.6, 0.0, 7.6), v3(0.0, 0.0, 14.8)])?;
    go(b, &[v3(2.6, 0.0, 22.0), v3(6.9, 0.0, 30.0), v3(6.6, 0.0, 47.0), v3(5.4, 0.0, 56.0), v3(0.0, 0.0, 61.0)])?;
    let stand = v3(12.3, -3.3, 64.6);
    in_when_clear(b, stand)?;
    let bell = b.sim.world.nodes.iter().position(|n| n.name == "market bell").unwrap();
    let net = b.sim.world.nodes[bell].pose.p - Vec3::Y * 0.9;
    if !b.flag("louvre-shut") {
        // Wet, it only hisses.
        b.burn(net)?;
        b.wait(1.0);
        if b.flag("burnt:net") {
            return Err("the net burned while it was wet".into());
        }
    }
    // A note meant for somebody else may have worked the flap already.
    for _ in 0..3 {
        if !b.flag("louvre-shut") {
            b.look_at(net)?;
            b.sing()?;
        }
    }
    b.need("louvre-shut")?;
    in_when_clear(b, stand)?;
    linger(b, 0.5)?;
    b.need("net-dry")?;
    b.burn(net)?;
    in_when_clear(b, stand)?;
    b.need("burnt:net")?;
    b.choose(Art::Manus)?;
    b.look_at(net + Vec3::Y * 0.3)?;
    b.press_throw();
    b.wait(1.0);
    b.need("bell-1")
}

/// The store: up its front, in at the loading door, and down for the bell.
pub fn store(b: &mut Bot) -> Result<(), String> {
    go(b, &[v3(11.2, 0.0, 61.0), v3(6.6, 0.0, 61.0), v3(0.0, 0.0, 70.0), v3(-7.0, 0.0, 78.0), v3(-7.4, 0.0, 83.4)])?;
    b.use_thing("store-try")?;
    go(b, &[v3(-7.0, 0.0, 91.75)])?;
    let r = plate(b, 0);
    b.plumb_to(r)?;
    // In over the sill, which from here is a hole in the floor.
    let from = b.sim.player.area;
    b.walk(v3(-10.4, 2.5, 89.0), 0.05, 10.0, |s| s.player.area != from)?;
    b.land()?;
    here(b, "bonded-store")?;
    b.upright()?;
    b.use_thing("store-list")?;
    b.path(&[v3(-1.2, 4.4, -9.4), v3(-1.2, 4.4, -7.0), v3(0.0, 4.4, -4.3), v3(4.5, 4.4, -4.05), v3(5.3, 4.4, -3.5), v3(6.3, 4.4, -3.3), v3(6.3, 0.0, -10.85), v3(4.8, 0.0, -10.4), v3(2.0, 0.0, -9.2), v3(-1.2, 0.0, -7.6)])?;
    if b.sim.player.pos.y > 0.3 {
        return Err(format!("not down the stair: {}", b.place()));
    }
    b.use_thing("bond-book")?;
    b.walk_to(v3(-3.4, 0.0, -5.6), 0.3)?;
    let cord = b.wick("weight-cord");
    let at = b.sim.wick_pos(cord).1;
    b.look_at(at)?;
    b.sing()?;
    b.need("tin-open")?;
    b.wait(1.0);
    b.burn(at)?;
    b.wait(5.0);
    b.need("cage-up")?;
    // A cage is not a lift, and has no draught to put the lamps out with.
    for l in ["store-lamp", "store-lamp-2"] {
        if !b.sim.wicks[b.wick(l)].lit {
            return Err(format!("{l} went out when the cage went up"));
        }
    }
    b.walk_to(v3(-2.2, 0.0, -6.4), 0.3)?;
    let r = b.use_thing("store-bar");
    r?;
    b.wait(3.0);
    b.need("store-swing")?;
    // Out of the cage from afar, and into the arms.
    b.walk_to(v3(-1.6, 0.0, -7.4), 0.3)?;
    b.move_to("tide-bell", v3(-1.0, 0.75, -5.2))
}

/// The harbour's bell goes back to the harbour.
pub fn carry(b: &mut Bot) -> Result<(), String> {
    b.walk_to(v3(-0.9, 0.0, -6.4), 0.2)?;
    b.lift("tide-bell")?;
    b.path(&[v3(1.6, 0.0, -3.4), v3(3.6, 0.0, -2.4)])?;
    b.go_through("street")?;
    go(b, &[v3(-4.5, 0.0, 83.4), v3(-0.5, 0.0, 74.0), v3(4.4, 0.0, 62.0), v3(5.4, 0.0, 54.0), v3(6.6, 0.0, 47.0), v3(6.9, 0.0, 30.0), v3(2.6, 0.0, 22.0), v3(0.0, 0.0, 15.6), v3(0.0, 0.0, 8.0)])?;
    b.walk(v3(-5.4, 0.0, 8.3), 0.2, 20.0, |s| s.flags.contains("tide-hung"))?;
    b.look_at(v3(-5.7, 2.2, 6.9))?;
    b.wait(2.0);
    if !b.flag("tide-hung") {
        let i = b.body("tide-bell");
        return Err(format!("the bell did not go up: {:?} at {}, hook at {}", b.sim.held.is_some(), b.sim.bodies[i].pos, b.sim.world.nodes[b.sim.world.cradles[0].node].pose.p));
    }
    b.use_thing("tide-ring")?;
    b.wait(1.0);
    b.need("bell-2")
}

/// The Custom House, by the only part of it that nobody audits.
pub fn custom(b: &mut Bot) -> Result<(), String> {
    b.path(&[v3(0.0, 0.0, 7.4), v3(0.0, 0.0, 15.0)])?;
    go(b, &[v3(2.6, 0.0, 22.0), v3(6.9, 0.0, 30.0), v3(6.6, 0.0, 47.0), v3(5.4, 0.0, 56.0), v3(3.6, 0.0, 70.0), v3(1.0, 0.0, 86.0), v3(2.0, 0.0, 95.0), v3(2.4, 0.0, 100.8), v3(7.4, 0.0, 100.8)])?;
    b.use_thing("custom-door")?;
    b.wait(3.0);
    b.go_through("custom")?;
    here(b, "custom-house")?;
    b.walk_to(v3(-9.2, 0.0, -2.6), 0.3)?;
    b.use_thing("declarations")?;
    b.walk_to(v3(-10.6, 0.0, -5.2), 0.3)?;
    b.burn(v3(-6.5, 5.1, -5.3))?;
    b.wait(6.0);
    b.need("burnt:gap-sheet")?;
    let r = plate(b, 0);
    b.walk_to(v3(-9.4, 0.0, -5.0), 0.3)?;
    b.plumb_to(r)?;
    b.path(&[v3(-7.0, 6.4, -5.3), v3(-4.0, 6.4, -5.3), v3(-2.0, 6.4, -7.0), v3(2.0, 6.4, -7.6), v3(6.0, 6.4, -7.4), v3(6.5, 6.4, -5.8)])?;
    if (0..b.sim.watchers.len()).any(|i| b.sim.world.auditors[i].area == b.sim.player.area && b.sim.watchers[i].sure > 0.3) {
        return Err("one of them has looked at the ceiling".into());
    }
    b.look_at(v3(8.2, 6.5, -5.4))?;
    b.sing()?;
    b.need("slats-open")?;
    b.wait(1.5);
    b.use_thing("third-bell")?;
    b.wait(4.0);
    b.need("bell-3")
}

/// Back out over their heads.
pub fn out_of_custom(b: &mut Bot) -> Result<(), String> {
    b.path(&[v3(6.0, 6.4, -7.4), v3(2.0, 6.4, -7.6), v3(-2.0, 6.4, -7.0), v3(-4.0, 6.4, -5.3), v3(-7.0, 6.4, -5.3), v3(-9.2, 6.4, -4.6)])?;
    b.upright()?;
    b.go_through("street")
}

/// With the last bell rung, whichever it was, up the street to the hall.
pub fn to_the_hall(b: &mut Bot) -> Result<(), String> {
    b.need("vault-open")?;
    if area(b) == "custom-house" {
        out_of_custom(b)?;
    } else {
        go(b, &[v3(0.0, 0.0, 15.6), v3(2.6, 0.0, 22.0), v3(6.9, 0.0, 30.0), v3(6.6, 0.0, 47.0), v3(5.4, 0.0, 56.0), v3(3.6, 0.0, 70.0), v3(1.0, 0.0, 86.0), v3(2.0, 0.0, 95.0), v3(2.4, 0.0, 100.8)])?;
    }
    go(b, &[v3(6.6, 0.0, 100.8), v3(6.4, 0.0, 108.0), v3(4.0, 0.0, 114.0), v3(0.0, 0.0, 125.0)])?;
    b.use_thing("hall-door")?;
    b.wait(3.0);
    b.go_through("exchange hall")?;
    here(b, "exchange-hall")
}

/// The Charter, and what comes of reading the back of it.
pub fn vault(b: &mut Bot) -> Result<(), String> {
    // Long enough to have a look round, and for whoever is in here to come over.
    linger(b, 6.0)?;
    go(b, &[v3(4.0, 0.0, -2.6), v3(4.0, 0.0, -10.4), v3(0.4, 0.0, -12.2), v3(0.4, 0.0, -14.8)])?;
    b.use_thing("jars")?;
    b.use_thing("charter")?;
    b.wait(3.0);
    b.need("voice")?;
    if b.sim.hush() > 0.0 {
        return Err("still not a sound".into());
    }
    b.wait(12.0);
    b.need("belfry-open")
}

/// Up past the great bell, and out into the air.
pub fn belfry(b: &mut Bot) -> Result<(), String> {
    b.path(&[v3(0.4, 0.0, -12.6), v3(0.1, 0.0, -11.4), v3(0.0, 0.0, -9.6), v3(0.0, 0.0, -8.2)])?;
    let r = plate(b, 0);
    b.path(&[v3(0.8, 0.0, -5.60)])?;
    b.plumb_to(r)?;
    if b.sim.player.pos.y < 38.0 {
        return Err(format!("not at the top of the shaft: {}", b.place()));
    }
    b.path(&[v3(1.4, 38.4, -8.0), v3(0.4, 38.4, -9.3)])?;
    b.upright()?;
    if b.sim.player.pos.y < 35.0 {
        return Err(format!("not on the gallery: {}", b.place()));
    }
    b.walk_to(v3(0.0, 35.3, -9.3), 0.1)?;
    let from = b.sim.player.area;
    b.walk(v3(0.0, 35.3, -11.4), 0.05, 10.0, |s| s.player.area != from)?;
    b.wait(0.2);
    here(b, "above-the-exchange")?;
    b.path(&[v3(-1.9, 0.0, -2.0), v3(-2.75, 0.0, -2.0), v3(-2.75, 0.0, -0.6), v3(0.0, 0.0, 0.8)])?;
    b.use_thing("lookout-book")?;
    b.path(&[v3(0.0, 0.0, 1.6), v3(0.0, 0.0, 4.0), v3(0.3, 0.0, 8.2), v3(2.12, 0.0, 8.12)])?;
    b.wait(0.4);
    b.need("ferry:sea-aboard")
}

pub fn play(b: &mut Bot) -> Result<(), String> {
    gate(b)?;
    market(b)?;
    store(b)?;
    carry(b)?;
    custom(b)?;
    to_the_hall(b)?;
    vault(b)?;
    belfry(b)?;
    let _ = Focus::Thing(0);
    Ok(())
}
