//! The plainer copies that stand in for people and Auditors far off: near to,
//! nothing may change; far off, they must be cheap and the same shape.
use glam::Vec3;
use spire_sim::geo::Mesh;
use spire_sim::places;
use spire_sim::world::World;
use std::sync::{Arc, OnceLock};

/// One for all of these: it is over a gigabyte, and they run side by side.
fn tower() -> Arc<World> {
    static W: OnceLock<Arc<World>> = OnceLock::new();
    W.get_or_init(|| Arc::new(places::tower())).clone()
}

fn bounds(m: &Mesh) -> (Vec3, Vec3) {
    m.verts.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), v| (a.min(v.p()), b.max(v.p())))
}

/// Edges with only one triangle on them, by where they are and not by which
/// corners they join: how much of a thing is torn open.
fn torn(m: &Mesh) -> f32 {
    use std::collections::HashMap;
    let k = |i: u32| (m.verts[i as usize].p() * 20000.0).round().as_ivec3().to_array();
    let mut n: HashMap<_, i32> = HashMap::new();
    for t in m.idx.chunks_exact(3) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (a, b) = (k(a), k(b));
            *n.entry((a.min(b), a.max(b))).or_default() += 1;
        }
    }
    n.values().filter(|c| **c == 1).count() as f32 / n.len() as f32
}

#[test]
fn far_off_they_are_plainer_and_near_to_they_are_not() {
    let w = tower();
    let mut seen = vec![];
    for p in &w.people {
        seen.push(("person", p.body));
        seen.push(("person's head", p.head));
    }
    for d in &w.auditors {
        seen.extend([("auditor", d.body), ("auditor's head", d.head), ("dark head", d.dark)]);
    }
    let about = seen.len();
    seen.extend(w.statues.iter().map(|s| ("somebody in the camps", s.mesh)));
    assert!(about > 6 && seen.len() > about + 12, "nobody about");
    for (name, mesh) in seen {
        let own = &w.meshes[mesh];
        assert_eq!(w.mesh_from(mesh, || 0.0), mesh, "{name}");
        assert_eq!(w.mesh_from(mesh, || 7.5), mesh, "{name} is spoken to nearer than this");
        let mut last = own.idx.len();
        let mut steps: Vec<_> = w.plainer.iter().filter(|p| p.mesh == mesh).collect();
        steps.sort_by(|a, b| a.from.total_cmp(&b.from));
        assert!(steps.len() >= 2, "{name}");
        for s in steps {
            assert_eq!(w.mesh_from(mesh, || s.from + 0.1), s.far, "{name}");
            // And back again.
            assert_eq!(w.mesh_from(s.far, || 1.0), mesh, "{name}");
            let m = &w.meshes[s.far];
            println!("{name} from {} m: {} of {} triangles, torn {:.3} against {:.3}", s.from, m.idx.len() / 3, own.idx.len() / 3, torn(m), torn(own));
            assert!(m.idx.len() * 3 < last * 2, "{name} is hardly plainer from {} m", s.from);
            last = m.idx.len();
            // Nothing of it is out by more than somebody could see from there:
            // at a thousand lines and an ordinary width of view, a dot is a
            // seven-hundredth of the way off.
            let dot = s.from / 700.0;
            let ((a0, a1), (b0, b1)) = (bounds(own), bounds(m));
            assert!((a0 - b0).abs().max_element() < dot * 1.6 && (a1 - b1).abs().max_element() < dot * 1.6, "{name} from {} m has shrunk: {a0} {a1} to {b0} {b1}", s.from);
            // A cloak's edge is a thread wide by the time it is that far off.
            assert!(torn(m) < torn(own) + if s.from < 50.0 { 0.02 } else { 0.03 }, "{name} has come apart");
        }
    }
}

#[test]
fn it_goes_by_how_far_off_somebody_looks_through_a_doorway() {
    let w = tower();
    let find = |n: &str| w.areas.iter().position(|a| a.name == n).unwrap();
    let street = w.people[0].area;
    let feet = w.people[0].pose.p;
    assert_eq!(w.apart((street, feet), (street, feet)), 0.0);
    // Standing in any doorway out of her street is as far from her as the
    // doorway is, from either side of it.
    let mut n = 0;
    for p in w.areas[street].portals.iter() {
        let here = w.apart((street, p.pose.p), (street, feet));
        let there = w.apart((p.to_area, p.xf.point(p.pose.p)), (street, feet));
        assert!((here - there).abs() < 0.01, "{here} and {there}");
        n += 1;
    }
    assert!(n > 0, "her street has no doorways");
    // Two places off is out of sight.
    assert!(w.apart((find("approach"), Vec3::ZERO), (street, feet)) > 1000.0);
}

/// Whoever walks is tried against every triangle within reach, sixty times a
/// second. Nothing they can walk up to may be so finely made that it tells.
#[test]
fn nothing_is_too_fine_to_walk_past() {
    let w = tower();
    let mut worst = vec![];
    for a in &w.areas {
        let mut whose = std::collections::HashMap::new();
        let mut most = (0, Vec3::ZERO, String::new());
        for p in &a.pieces {
            // About every step along whatever is there.
            let n = ((p.hi - p.lo) / 1.5).ceil().max(Vec3::ONE).min(Vec3::splat(24.0));
            for k in 0..(n.x * n.y * n.z).min(2000.0) as u32 {
                let i = Vec3::new((k % n.x as u32) as f32, (k / n.x as u32 % n.y as u32) as f32, (k / (n.x * n.y) as u32) as f32);
                let at = p.lo + (p.hi - p.lo) * (i + 0.5) / n;
                // With something to stand on, whichever step of a stair this is.
                let Some((down, on)) = a.bvh.ray(at, Vec3::NEG_Y, 2.2, true) else { continue };
                // Nobody can get up on to those.
                if ["chained statue", "statue's chains"].contains(&&a.pieces[on.piece as usize].name[..]) {
                    continue;
                }
                let mid = at - Vec3::Y * (down - 0.85);
                let reach = Vec3::new(1.25, 1.65, 1.25);
                let mut near = 0;
                a.bvh.overlap(mid - reach, mid + reach, |t| {
                    near += 1;
                    *whose.entry(t.piece).or_insert(0) += 1;
                });
                if near > most.0 {
                    let (piece, n) = whose.iter().max_by_key(|x| x.1).unwrap();
                    most = (near, mid, format!("{n} of them {}", a.pieces[*piece as usize].name));
                }
                whose.clear();
            }
        }
        worst.push((most, &a.name));
    }
    worst.sort_by_key(|x| std::cmp::Reverse(x.0.0));
    for ((n, at, piece), place) in worst.iter().take(12) {
        println!("{n} triangles within reach of {at:.1} in {place}, {piece}");
    }
    let ((n, at, piece), place) = &worst[0];
    assert!(*n < 60_000, "{n} triangles within reach of {at:.1} in {place}, {piece}");
}

/// What there is to bump into is closed, faces outwards, and has the person in
/// it as far up as the shoulders.
#[test]
fn nobody_in_the_camps_can_be_walked_through() {
    let w = places::by_name("approach").unwrap();
    let a = &w.areas[0];
    for s in &w.statues {
        let (lo, hi) = bounds(&w.meshes[s.mesh]);
        let mut n = 0;
        for k in 0..16 {
            let d = glam::Quat::from_rotation_y(k as f32 * std::f32::consts::TAU / 16.0) * Vec3::Z;
            // From outside, at a third of the way up.
            let mid = s.pose.point(Vec3::new((lo.x + hi.x) * 0.5, lo.y + (hi.y - lo.y).min(1.2) * 0.33, (lo.z + hi.z) * 0.5));
            let far = 2.5;
            let hit = a.bvh.ray(mid + d * far, -d, far, true);
            n += hit.is_some_and(|(_, t)| a.pieces[t.piece as usize].unseen && t.n.dot(d) > 0.0) as u32;
        }
        assert!(n >= 8, "{n} of 16 ways towards the one at {:.1} are blocked", s.pose.p);
    }
}

/// The same for what moves: a door, a lift, a wheel. Nothing sorts their
/// triangles beforehand, so every glance and every step tries them all.
#[test]
fn nothing_that_moves_is_too_fine_to_bump_into() {
    let w = tower();
    let s = spire_sim::sim::Sim::new(w.clone());
    let mut all: Vec<_> = w.parts.iter().zip(&s.shapes).map(|(p, s)| (s.tris(), p.id, &w.areas[p.area].name)).collect();
    all.sort_by_key(|x| std::cmp::Reverse(x.0));
    for (n, id, place) in all.iter().take(20) {
        println!("{n} triangles to bump into in {id}, {place}");
    }
    let (n, id, place) = all[0];
    assert!(n < 8_000, "{n} triangles to bump into in {id}, {place}");
}
