//! The plainer copies that stand in for people and Auditors far off: near to,
//! nothing may change; far off, they must be cheap and the same shape.
use glam::Vec3;
use spire_sim::geo::Mesh;
use spire_sim::places;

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
    let w = places::tower();
    let mut seen = vec![];
    for p in &w.people {
        seen.push(("person", p.body));
        seen.push(("person's head", p.head));
    }
    for d in &w.auditors {
        seen.extend([("auditor", d.body), ("auditor's head", d.head), ("dark head", d.dark)]);
    }
    assert!(seen.len() > 6, "nobody about");
    for (name, mesh) in seen {
        let own = &w.meshes[mesh];
        assert_eq!(w.mesh_from(mesh, || 0.0), mesh, "{name}");
        assert_eq!(w.mesh_from(mesh, || 7.5), mesh, "{name} is spoken to nearer than this");
        let mut last = own.idx.len();
        let mut steps: Vec<_> = w.plainer.iter().filter(|p| p.mesh == mesh).collect();
        steps.sort_by(|a, b| a.from.total_cmp(&b.from));
        assert_eq!(steps.len(), 2, "{name}");
        for s in steps {
            assert_eq!(w.mesh_from(mesh, || s.from + 0.1), s.far, "{name}");
            // And back again.
            assert_eq!(w.mesh_from(s.far, || 1.0), mesh, "{name}");
            let m = &w.meshes[s.far];
            println!("{name} from {} m: {} of {} triangles, torn {:.3} against {:.3}", s.from, m.idx.len() / 3, own.idx.len() / 3, torn(m), torn(own));
            assert!(m.idx.len() * 5 < last * 3, "{name} is hardly plainer from {} m", s.from);
            last = m.idx.len();
            // Nothing of it is out by more than somebody could see from there:
            // at a thousand lines and an ordinary width of view, a dot is a
            // seven-hundredth of the way off.
            let dot = s.from / 700.0;
            let ((a0, a1), (b0, b1)) = (bounds(own), bounds(m));
            assert!((a0 - b0).abs().max_element() < dot * 1.6 && (a1 - b1).abs().max_element() < dot * 1.6, "{name} from {} m has shrunk: {a0} {a1} to {b0} {b1}", s.from);
            assert!(torn(m) < torn(own) + 0.02, "{name} has come apart");
        }
    }
}

#[test]
fn it_goes_by_how_far_off_somebody_looks_through_a_doorway() {
    let w = places::tower();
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
