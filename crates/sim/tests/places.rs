//! The mistakes from last time, looked for by machine in every place.
use spire_sim::bvh::{Bvh, Tri};
use spire_sim::geo::{v3, Mat};
use spire_sim::glam::{Quat, Vec2, Vec3};
use spire_sim::level::{Area, Drive, Interact, Iso, Motion, Support, Verb};
use spire_sim::places::{self, approach};
use spire_sim::player::Input;
use spire_sim::rng::Rng;
use spire_sim::sim::{Focus, Sim};
use spire_sim::words;
use spire_sim::world::World;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, OnceLock};

fn worlds() -> &'static [Arc<World>] {
    static W: OnceLock<Vec<Arc<World>>> = OnceLock::new();
    // SPIRE_PLACES=porch looks at one part alone, while it is being built.
    let only = std::env::var("SPIRE_PLACES").unwrap_or("lab,felling,approach".into());
    W.get_or_init(|| only.split(',').map(|n| Arc::new(places::by_name(n).unwrap())).collect())
}
/// The whole tower. When only some places are looked at, the second of them.
fn tower() -> &'static Arc<World> {
    worlds().iter().find(|w| w.name == "approach").unwrap_or_else(|| &worlds()[1])
}
/// The Auditors would walk a tester back to the harbour. Once the city has its
/// voice again they have nothing left to audit.
fn nobody_minds(s: &mut Sim) {
    s.flags.insert(spire_sim::watch::VOICE.into());
}
fn alone() -> bool {
    std::env::var_os("SPIRE_PLACES").is_some()
}
fn areas() -> impl Iterator<Item = (&'static World, &'static Area)> {
    worlds().iter().flat_map(|w| w.areas.iter().map(move |a| (&**w, a)))
}
fn report(what: &str, bad: Vec<String>) {
    assert!(bad.is_empty(), "{} {what}:\n  {}", bad.len(), bad.iter().take(if alone() { 400 } else { 60 }).cloned().collect::<Vec<_>>().join("\n  "));
}

/// Split a place into separate lumps of touching triangles, then follow the
/// contacts between lumps back to the floor or the walls. Whatever cannot be
/// reached that way is hanging in the air.
#[test]
fn everything_rests_hangs_or_is_fixed() {
    let mut bad = vec![];
    for (w, a) in areas() {
        let m = &a.mesh;
        let mut root: Vec<u32> = (0..m.verts.len() as u32).collect();
        fn find(r: &mut [u32], mut i: u32) -> u32 {
            while r[i as usize] != i {
                r[i as usize] = r[r[i as usize] as usize];
                i = r[i as usize];
            }
            i
        }
        let mut tris: Vec<([u32; 3], usize)> = vec![];
        for (pi, p) in a.pieces.iter().enumerate() {
            if p.support == Support::Floats {
                continue;
            }
            let mut at: HashMap<[i32; 3], u32> = HashMap::new();
            for t in m.idx[p.first as usize..(p.first + p.count) as usize].chunks_exact(3) {
                for &i in t {
                    let k = m.verts[i as usize].p().to_array().map(|x| (x * 1000.0).round() as i32);
                    let j = *at.entry(k).or_insert(i);
                    let (x, y) = (find(&mut root, i), find(&mut root, j));
                    root[x as usize] = y;
                }
                let r = t.iter().map(|&i| find(&mut root, i)).collect::<Vec<_>>();
                root[r[0] as usize] = r[1];
                let r1 = find(&mut root, r[1]);
                let r2 = find(&mut root, r[2]);
                root[r1 as usize] = r2;
                tris.push(([t[0], t[1], t[2]], pi));
            }
        }
        let mut lump: HashMap<u32, usize> = HashMap::new();
        let mut of: Vec<(usize, Vec<[Vec3; 3]>)> = vec![];
        let mut all = vec![];
        for (t, pi) in &tris {
            let r = find(&mut root, t[0]);
            let k = *lump.entry(r).or_insert_with(|| {
                of.push((*pi, vec![]));
                of.len() - 1
            });
            let v = t.map(|i| m.verts[i as usize].p());
            of[k].1.push(v);
            all.extend(Tri::new(v[0], v[1], v[2], k as u32, 0, false));
        }
        let bvh = Bvh::build(all);
        // Does lump `k` touch any of the lumps that `want` names?
        let touches = |k: usize, want: &(dyn Fn(usize) -> bool + Sync)| -> Option<usize> {
            let ts = &of[k].1;
            let step = (ts.len() / 2500).max(1);
            for t in ts.iter().step_by(step) {
                for i in 0..3 {
                    let (p, q) = (t[i], t[(i + 1) % 3]);
                    let mut met = None;
                    bvh.overlap(p - Vec3::splat(0.03), p + Vec3::splat(0.03), |o| {
                        if met.is_none() && o.piece != k as u32 && want(o.piece as usize) && o.closest(p).distance(p) < 0.03 {
                            met = Some(o.piece as usize);
                        }
                    });
                    let d = q - p;
                    let l = d.length();
                    if l > 1e-4 && met.is_none() {
                        bvh.overlap(p.min(q), p.max(q), |o| {
                            if met.is_none() && o.piece != k as u32 && want(o.piece as usize) && o.ray(p, d / l, l, true).is_some() {
                                met = Some(o.piece as usize);
                            }
                        });
                    }
                    if met.is_some() {
                        return met;
                    }
                }
            }
            None
        };
        // Start from floors and walls, and work outwards through whatever
        // touches what is already held up.
        let mut held: Vec<bool> = of.iter().map(|l| a.pieces[l.0].support == Support::Shell).collect();
        // Trees stand by themselves, and hold up what hangs in them.
        let bounds: Vec<(Vec3, Vec3)> = of.iter().map(|l| l.1.iter().flatten().fold((Vec3::MAX, Vec3::MIN), |b, v| (b.0.min(*v), b.1.max(*v)))).collect();
        let trees = bark(w, a, &(0..of.len()).filter(|&k| a.pieces[of[k].0].support == Support::Hangs).map(|k| bounds[k]).collect::<Vec<_>>());
        for k in 0..of.len() {
            held[k] |= !trees.tris.is_empty() && of[k].1.iter().flatten().any(|v| {
                let mut met = false;
                trees.overlap(*v - 0.03, *v + 0.03, |o| met |= o.closest(*v).distance(*v) < 0.03);
                met
            });
        }
        let sweep = |of_these: &[usize], f: &(dyn Fn(usize) -> Option<usize> + Sync)| -> Vec<usize> {
            std::thread::scope(|s| {
                (0..4)
                    .map(|n| s.spawn(move || of_these.iter().skip(n).step_by(4).filter_map(|&k| f(k)).collect::<Vec<_>>()))
                    .collect::<Vec<_>>()
                    .into_iter()
                    .flat_map(|h| h.join().unwrap())
                    .collect()
            })
        };
        loop {
            let loose: Vec<usize> = (0..of.len()).filter(|&k| !held[k]).collect();
            // Things that lean on what is held...
            let mut more = sweep(&loose, &|k| touches(k, &|o| held[o]).map(|_| k));
            if more.is_empty() {
                // ...and things that what is held is stuck into.
                let by: Vec<usize> = (0..of.len())
                    .filter(|&k| held[k] && loose.iter().any(|&o| bounds[k].0.cmple(bounds[o].1 + 0.05).all() && bounds[k].1.cmpge(bounds[o].0 - 0.05).all()))
                    .collect();
                more = sweep(&by, &|k| touches(k, &|o| !held[o]));
            }
            if more.is_empty() {
                break;
            }
            for k in more {
                held[k] = true;
            }
        }
        let mut seen: BTreeMap<&str, (usize, Vec3, Vec3)> = BTreeMap::new();
        for (k, (pi, ts)) in of.iter().enumerate() {
            if !held[k] {
                let c = ts.iter().flatten().copied().reduce(Vec3::min).unwrap();
                let e = ts.iter().flatten().copied().reduce(Vec3::max).unwrap() - c;
                if std::env::var_os("SPIRE_LOOSE").is_some() {
                    println!("loose {} {} at {c:.2} size {e:.2}", a.name, a.pieces[*pi].name);
                }
                seen.entry(&a.pieces[*pi].name).or_insert((0, c, e)).0 += 1;
            }
        }
        bad.extend(seen.into_iter().map(|(n, (c, p, e))| format!("{}/{}: {c} loose part(s) of \"{n}\", first at {p:.2}, {e:.2} big", w.name, a.name)));
    }
    report("things touch nothing that stands", bad);
}

/// The wood and the boughs of whichever trees have something hanging inside
/// their reach.
fn bark(w: &World, a: &Area, hung: &[(Vec3, Vec3)]) -> Bvh {
    let mut all = vec![];
    for g in a.groves.iter().filter(|g| g.on.is_none()) {
        let Some([m, _]) = g.wood else { continue };
        let m = &w.meshes[m];
        let wide = m.verts.iter().map(|v| v.p().length()).fold(0.0, f32::max);
        for (at, size, _) in &g.inst {
            let r = wide * size;
            if !hung.iter().any(|(lo, hi)| at.p.clamp(*lo, *hi).distance(at.p) < r) {
                continue;
            }
            for t in m.idx.chunks_exact(3) {
                let [x, y, z] = [t[0], t[1], t[2]].map(|i| at.point(m.verts[i as usize].p() * *size));
                all.extend(Tri::new(x, y, z, 0, 0, false));
            }
            // And its boughs, as far out as they are more wood than leaf.
            for l in &w.leaves[g.leaves.0..g.leaves.0 + g.leaves.1] {
                let (p, q) = (at.point(l.foot() * *size), at.point(l.foot().lerp(l.tip(), 0.8) * *size));
                let side = (q - p).normalize_or(Vec3::Y).any_orthonormal_vector() * 0.02;
                all.extend(Tri::new(p - side, p + side, q, 0, 0, false));
            }
        }
    }
    Bvh::build(all)
}

/// Made ground: built things that other things are set into.
const BASES: [&str; 5] = ["terrace", "chapel floor", "plinth", "fallen plinth", "foot of the spire"];

/// The whole underside of a thing that rests must be on or in what is below
/// it, not just one corner.
#[test]
fn nothing_floats_above_uneven_ground() {
    let mut bad = vec![];
    for (w, a) in areas() {
        for (pi, p) in a.pieces.iter().enumerate() {
            // The tower's own footing is what the terrace is built against.
            if p.support != Support::Rests || !p.solid || p.name == "foot of the spire" {
                continue;
            }
            let vs = || a.mesh.idx[p.first as usize..(p.first + p.count) as usize].iter().map(|&i| a.mesh.verts[i as usize].p());
            let low = vs().map(|v| v.y).fold(f32::MAX, f32::min);
            let mut worst = (0.0f32, Vec3::ZERO);
            for v in vs().filter(|v| v.y < low + 0.03) {
                let gap = a.bvh.ray_if(v + Vec3::Y * 0.02, Vec3::NEG_Y, 40.0, true, |t, _| t.piece != pi as u32 && t.n.y > 0.2).map_or(f32::MAX, |h| h.0 - 0.02);
                // Under the ground? Then the ground's top is above it.
                let sunk = a.bvh.ray_if(v, Vec3::Y, 60.0, true, |t, _| t.n.y > 0.0 && (a.pieces[t.piece as usize].support == Support::Shell || BASES.contains(&&*a.pieces[t.piece as usize].name))).is_some();
                if gap > 0.05 && !sunk && gap > worst.0 {
                    worst = (gap, v);
                }
            }
            if worst.0 > 0.0 {
                bad.push(format!("{}/{}: \"{}\" is {:.2} m clear of the ground at {:.2}", w.name, a.name, p.name, worst.0.min(99.0), worst.1));
            }
        }
    }
    report("things float", bad);
}

/// From every place you can stand, look every way: there must be a surface,
/// seen from its front, or a doorway, or sky where sky is allowed.
/// Leaves are only looked at, and so is the tree they are on: whatever stands
/// near a way through has to have been given a trunk as well.
#[test]
fn every_tree_in_reach_has_a_trunk() {
    let mut bad = vec![];
    let mut met = 0;
    for (w, a) in areas() {
        let ways: Vec<Vec3> = a.openings.iter().flat_map(|o| o.path.iter().copied()).chain([a.spawn.p]).collect();
        for g in a.groves.iter().filter(|g| g.wood.is_some() && g.on.is_none()) {
            for (at, _, _) in &g.inst {
                let foot = at.p + Vec3::Y * 1.0;
                let near = ways.iter().any(|p| {
                    let from = Vec3::new(p.x, foot.y, p.z);
                    let to = foot - from;
                    let l = to.length();
                    // Somewhere to stand beside it, and nothing between.
                    (1.0..16.0).contains(&l) && (p.y - at.p.y).abs() < 2.2 && !a.portals.iter().any(|q| q.crossing(from, foot).is_some()) && a.bvh.ray(from, to / l, l - 0.8, true).is_none()
                });
                if !near {
                    continue;
                }
                met += 1;
                let hit = [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].iter().all(|d| a.bvh.ray(foot + *d * 1.3, -*d, 1.3, true).is_some());
                if !hit {
                    bad.push(format!("{}/{}: one of the {} at {:.1} can be walked through", w.name, a.name, g.name, at.p));
                }
            }
        }
    }
    println!("{met} trees in reach");
    report("trees", bad);
}

#[test]
fn no_way_to_see_the_void() {
    let mut bad: BTreeMap<String, usize> = BTreeMap::new();
    for w in worlds() {
        for (ai, a) in w.areas.iter().enumerate() {
            let mut eyes: Vec<(Vec3, Vec3)> = a.openings.iter().flat_map(|o| o.path.iter().map(|p| (*p, o.up))).collect();
            eyes.push((a.spawn.p, Vec3::Y));
            eyes.extend(a.interacts.iter().map(|i| (i.pos - Vec3::Y * 1.2, Vec3::Y)));
            let mut r = Rng::new(3);
            for (e, up) in eyes {
                // The far side of a doorway belongs to the other place.
                if a.portals.iter().any(|p| p.local(e).z < 0.05 && p.local(e).z > -3.0 && p.inside(p.local(e + up).with_y(1.0), 0.0)) {
                    continue;
                }
                let Some((d, _)) = a.bvh.ray(e + up * 1.3, -up, 6.0, true) else { continue };
                let eye = e + up * (1.3 - d + 1.64);
                if d < 0.02 || a.bvh.ray(e + up * (1.3 - d + 0.1), up, 1.6, true).is_some() {
                    continue;
                }
                for _ in 0..500 {
                    let dir = v3(r.s(), r.s(), r.s()).normalize_or(Vec3::Y);
                    let reach = a.bvh.ray(eye, dir, 6000.0, true);
                    let far = reach.map_or(6000.0, |h| h.0);
                    if w.first_crossing(ai, eye, eye + dir * far).is_some() {
                        continue;
                    }
                    let what = match reach {
                        // The test room's window is high in the air.
                        None if (a.open_sky || w.name == "lab") && (dir.y > -0.02 || w.name == "lab") => continue,
                        // Down is a sea of cloud, drawn wherever there is nothing else.
                        None if a.env.sea.is_some() && a.open_sky => continue,
                        // And where the street is overhead, down is the sky.
                        None if a.open_sky && a.openings.iter().any(|o| o.up.y < 0.0) => continue,
                        None => format!("nothing at all, looking {dir:.2}"),
                        Some((_, t)) if t.n.dot(dir) < 1e-3 => continue,
                        // Cloth and leaves have two faces in the same place.
                        Some((d, _)) if a.bvh.ray(eye, dir, d + 0.002, false).is_some() => continue,
                        // The mill's windows are dark from the yard, and from in
                        // there one looks out of them, as one does by day.
                        Some((d, t)) if a.pieces[t.piece as usize].name == "mill" && t.mat == Mat::Slate as u8 && a.bvh.ray(eye + dir * (d + 0.01), dir, 6000.0, true).is_none_or(|(_, o)| o.n.dot(dir) < 1e-3) => continue,
                        // A ray can slip through the very edge where two faces
                        // meet. A real gap is still there a hair to one side.
                        Some((d, _)) if [Vec3::X, Vec3::Y, Vec3::Z].into_iter().any(|o| {
                            let near = (dir + o * (3e-4 / d.max(0.1))).normalize();
                            a.bvh.ray(eye, near, 6000.0, true).is_some_and(|(_, t)| t.n.dot(near) < 1e-3)
                        }) => continue,
                        Some((d, t)) => format!("the inside of \"{}\" at {:.2}", a.pieces[t.piece as usize].name, eye + dir * d),
                    };
                    *bad.entry(format!("{}/{} from {:.1}: {what}", w.name, a.name, eye)).or_default() += 1;
                }
            }
        }
    }
    report("ways to see the void", bad.into_iter().map(|(k, n)| format!("{k} ({n} of 500)")).collect());
}

/// Every doorway, gap and path can really be walked, both ways.
#[test]
fn every_opening_is_clear() {
    let mut bad = vec![];
    for w in worlds() {
        for (ai, a) in w.areas.iter().enumerate() {
            for o in &a.openings {
                let n = o.path.len();
                let crosses = w.trace(ai, o.path[n - 2] + o.up, o.path[n - 1] + o.up).area != ai;
                for back in [false, true] {
                    // The way back through a doorway starts in the other place.
                    if back && crosses {
                        continue;
                    }
                    let mut path = o.path.clone();
                    if back {
                        path.reverse();
                    }
                    let mut b = spire_sim::bot::Bot::new(Sim::new(w.clone()));
                    b.sim.open_all();
                    nobody_minds(&mut b.sim);
                    b.sprint = true;
                    b.crouch = o.name.contains("sleeve");
                    let at = path[0];
                    let h = if b.crouch { 0.6 } else { 1.0 };
                    let lift = a.bvh.ray(at + o.up * h, -o.up, 8.0, true).map_or(0.0, |x| h - x.0);
                    b.sim.player = spire_sim::player::Player::new(ai, Iso::yaw(at + o.up * (lift + 0.02), 0.0));
                    b.sim.player.frame = glam::Quat::from_rotation_arc(Vec3::Y, o.up);
                    b.sim.prev = b.sim.player;
                    b.wait(0.3);
                    for p in &path[1..] {
                        let from = b.sim.player.area;
                        if from != ai {
                            break;
                        }
                        if let Err(e) = b.walk(*p, 0.35, 25.0, |s| s.player.area != from) {
                            bad.push(format!("{}/{} \"{}\"{}: {e}", w.name, a.name, o.name, if back { " backwards" } else { "" }));
                            break;
                        }
                    }
                }
            }
        }
    }
    report("openings are blocked", bad);
}

/// A prompt must be on something, and that something must be in plain view of
/// somewhere you can stand.
#[test]
fn prompts_are_on_things_you_can_see() {
    let mut bad = vec![];
    for w in worlds() {
        for (ai, a) in w.areas.iter().enumerate() {
            for t in &a.interacts {
                if let Verb::Read(d) | Verb::Finish(d) = t.verb {
                    if words::doc(d).is_none() {
                        bad.push(format!("{}: there is no text called {d}", t.id));
                    }
                }
                let mut near = f32::MAX;
                a.bvh.overlap(t.pos - Vec3::splat(0.6), t.pos + Vec3::splat(0.6), |k| near = near.min(k.closest(t.pos).distance(t.pos)));
                // Fruit, and rope, and whatever else one can put a hand through.
                for q in a.pieces.iter().filter(|q| !q.solid) {
                    for k in a.mesh.idx[q.first as usize..(q.first + q.count) as usize].chunks_exact(3) {
                        let [x, y, z] = [k[0], k[1], k[2]].map(|i| a.mesh.verts[i as usize].p());
                        if x.distance(t.pos) < 1.0 {
                            near = Tri::new(x, y, z, 0, 0, false).map_or(near, |k| near.min(k.closest(t.pos).distance(t.pos)));
                        }
                    }
                }
                for p in w.parts.iter().filter(|p| p.area == ai || a.portals.iter().any(|q| q.to_area == p.area && q.pose.p.distance(t.pos) < 3.0)) {
                    // Words for something that has moved are where it has moved to.
                    let out = !t.when.is_empty() && p.by == Drive::Flag(t.when);
                    // And something one rides in has two places to be.
                    let ends: &[f32] = if out { &[1.0] } else if p.motion.rides() { &[0.0, 1.0] } else { &[0.0] };
                    let m = &w.meshes[p.mesh];
                    let at = if p.area == ai { t.pos } else { a.portals.iter().find(|q| q.to_area == p.area).unwrap().xf.point(t.pos) };
                    for x in ends {
                        let l = p.pose_at(*x).inv().point(at);
                        for k in m.idx.chunks_exact(3) {
                            let v = [k[0], k[1], k[2]].map(|i| m.verts[i as usize].p());
                            if let Some(tri) = Tri::new(v[0], v[1], v[2], 0, 0, false) {
                                near = near.min(tri.closest(l).distance(l));
                            }
                        }
                    }
                }
                let moving = w.nodes.iter().any(|n| n.area == ai && n.pose.p.distance(t.pos) < 1.0);
                if near > 0.30 && !moving {
                    bad.push(format!("{}/{}: \"{}\" is {near:.2} m from anything", w.name, a.name, t.id));
                }
                // With Gravitas any side of a room can be the one you stand on.
                let mut ok = false;
                for up in [Vec3::Y, Vec3::NEG_Y, Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
                    let turn = glam::Quat::from_rotation_arc(Vec3::Y, up);
                    for i in 0..48 {
                        let ang = i as f32 * std::f32::consts::TAU / 16.0;
                        let r = [0.35, 0.6, 0.8][i / 16] * t.reach;
                        let p = t.pos + turn * v3(ang.cos() * r, 0.0, ang.sin() * r) + up * 0.5;
                        let Some((d, g)) = a.bvh.ray(p, -up, t.reach.max(4.0), true) else { continue };
                        if g.n.dot(up) < 0.7 {
                            continue;
                        }
                        for h in [1.64, 0.98] {
                            let eye = p - up * (d - h);
                            let to = t.pos - eye;
                            let l = to.length();
                            let clear = a.bvh.ray(p - up * (d - 0.15), up, h, true).is_none();
                            ok |= l < t.reach && clear && a.bvh.ray(eye, to / l, l, true).is_none_or(|x| x.0 > l - t.size.min(0.4) - 0.05);
                        }
                    }
                }
                if !ok {
                    bad.push(format!("{}/{}: \"{}\" at {:.2} cannot be seen from anywhere you can stand", w.name, a.name, t.id, t.pos));
                }
            }
        }
    }
    report("prompts are out of place", bad);
}

/// Texture laid on from three sides stays put in the room, so on a thing that
/// moves it would crawl.
#[test]
fn nothing_that_moves_has_a_crawling_surface() {
    let mut bad = vec![];
    for w in worlds() {
        let moving = w.bodies.iter().map(|b| (&b.id[..], b.mesh)).chain(w.parts.iter().map(|p| (&p.id[..], p.mesh))).chain(w.nodes.iter().map(|n| ("something that swings", n.mesh)));
        for (id, m) in moving {
            if w.meshes[m].verts.iter().any(|v| v.mat & spire_sim::geo::FROM_SIDES != 0) {
                bad.push(format!("{}: {id}", w.name));
            }
        }
    }
    bad.sort();
    bad.dedup();
    report("things whose surface would crawl", bad);
}

/// One corner that is not a number is a black hole that swallows the picture.
#[test]
fn every_corner_is_somewhere() {
    let mut bad = vec![];
    for w in worlds() {
        let of = w.areas.iter().map(|a| (a.name, &a.mesh)).chain(w.meshes.iter().map(|m| ("a thing that moves", m)));
        for (n, m) in of {
            let k = m.verts.iter().filter(|v| !v.p().is_finite() || v.uv.iter().any(|x| !x.is_finite())).count();
            if k > 0 {
                bad.push(format!("{}/{n}: {k} corners", w.name));
            }
        }
    }
    report("meshes with corners nowhere", bad);
}

/// Two different surfaces in one plane flicker through each other as you walk.
#[test]
fn no_two_surfaces_share_a_plane() {
    struct Face {
        t: [Vec3; 3],
        n: Vec3,
        look: (u32, [u8; 3]),
        piece: usize,
    }
    /// The part of one triangle that lies over another, in their plane.
    fn over(a: &Face, b: &Face) -> Vec<Vec3> {
        let mut poly = a.t.to_vec();
        for k in 0..3 {
            let (p, q) = (b.t[k], b.t[(k + 1) % 3]);
            let inward = b.n.cross(q - p);
            let side = |v: Vec3| (v - p).dot(inward);
            let mut next = vec![];
            for i in 0..poly.len() {
                let (u, v) = (poly[i], poly[(i + 1) % poly.len()]);
                let (su, sv) = (side(u), side(v));
                if su >= 0.0 {
                    next.push(u);
                }
                if (su >= 0.0) != (sv >= 0.0) {
                    next.push(u + (v - u) * (su / (su - sv)));
                }
            }
            poly = next;
            if poly.len() < 3 {
                return vec![];
            }
        }
        poly
    }
    // The same stuff, a shade apart: nobody would see it.
    let alike = |a: &Face, b: &Face| a.look.0 == b.look.0 && a.look.1.iter().zip(b.look.1).map(|(p, q)| p.abs_diff(q) as u32).sum::<u32>() < 20;
    let mut bad = vec![];
    // Every place, and then everything that moves or can be carried, by itself.
    let mut looked: Vec<(String, &spire_sim::geo::Mesh, Vec<(&str, u32, u32)>)> = vec![];
    for (w, a) in areas() {
        let pieces = a.pieces.iter().filter(|q| !q.unseen && !q.far).map(|q| (&q.name[..], q.first, q.count)).collect();
        looked.push((format!("{}/{}", w.name, a.name), &a.mesh, pieces));
    }
    for w in worlds() {
        let mut done = std::collections::HashSet::new();
        for (id, m) in w.bodies.iter().map(|b| (&b.id[..], b.mesh)).chain(w.parts.iter().map(|p| (&p.id[..], p.mesh))) {
            if done.insert(m) {
                looked.push((format!("{}: the thing", w.name), &w.meshes[m], vec![(id, 0, w.meshes[m].idx.len() as u32)]));
            }
        }
    }
    for (place, mesh, pieces) in looked {
        let (mut faces, mut all) = (vec![], vec![]);
        for (k, q) in pieces.iter().enumerate() {
            for t in mesh.idx[q.1 as usize..(q.1 + q.2) as usize].chunks_exact(3) {
                let v = [t[0], t[1], t[2]].map(|i| &mesh.verts[i as usize]);
                let t = [v[0].p(), v[1].p(), v[2].p()];
                let n = (t[1] - t[0]).cross(t[2] - t[0]);
                all.extend(Tri::new(t[0], t[1], t[2], 0, 0, false));
                if n.length() > 4e-4 {
                    faces.push(Face { t, n: n.normalize(), look: (v[0].mat & 0xff, [v[0].color[0], v[0].color[1], v[0].color[2]]), piece: k });
                }
            }
        }
        // Faces that could share a plane fall in the same or the next drawer.
        let key = |f: &Face| (f.t[0].dot(f.n) * 500.0).floor() as i32;
        let mut drawers: HashMap<([i32; 3], i32), Vec<usize>> = HashMap::new();
        for (i, f) in faces.iter().enumerate() {
            drawers.entry(((f.n * 50.0).round().as_ivec3().to_array(), key(f))).or_default().push(i);
        }
        let seen = Bvh::build(all);
        let mut told: HashMap<(usize, usize), f32> = HashMap::new();
        let mut at: HashMap<(usize, usize), (f32, Vec3, usize, usize)> = HashMap::new();
        for ((n, d), list) in &drawers {
            let mut near: Vec<usize> = list.clone();
            near.extend(drawers.get(&(*n, d + 1)).into_iter().flatten());
            let lo = |i: usize| faces[i].t[0].min(faces[i].t[1]).min(faces[i].t[2]);
            let hi = |i: usize| faces[i].t[0].max(faces[i].t[1]).max(faces[i].t[2]);
            near.sort_by(|i, j| lo(*i).x.total_cmp(&lo(*j).x));
            let first: std::collections::HashSet<usize> = list.iter().copied().collect();
            for (o, &i) in near.iter().enumerate() {
                for &j in near[o + 1..].iter().take_while(|j| lo(**j).x < hi(i).x + 0.001) {
                    if !(first.contains(&i) || first.contains(&j)) || alike(&faces[i], &faces[j]) || faces[i].n.dot(faces[j].n) < 0.9999 {
                        continue;
                    }
                    if (lo(i).max(lo(j)) - hi(i).min(hi(j))).max_element() > 0.0 || faces[j].t.iter().any(|v| (*v - faces[i].t[0]).dot(faces[i].n).abs() > 0.0004) {
                        continue;
                    }
                    let poly = over(&faces[i], &faces[j]);
                    let size: f32 = (1..poly.len().max(2) - 1).map(|k| (poly[k] - poly[0]).cross(poly[k + 1] - poly[0]).length() * 0.5).sum();
                    if size < 0.0004 {
                        continue;
                    }
                    // Only where there is air in front of it: looking out from it,
                    // whatever is seen first has to be seen from its right side.
                    let m = poly.iter().sum::<Vec3>() / poly.len() as f32;
                    let n = faces[i].n;
                    // Inside something solid, more is left behind on the way up than met.
                    let from = m + n * 0.002;
                    let mut inside = 0;
                    seen.overlap(from - v3(0.001, 0.0, 0.001), from + v3(0.02, 500.0, 0.02), |t| {
                        let d = v3(0.00003, 1.0, 0.00002).normalize();
                        if t.ray(from, d, 500.0, true).is_some() {
                            inside += (t.b - t.a).cross(t.c - t.a).dot(d).signum() as i32;
                        }
                    });
                    if inside > 0 {
                        continue;
                    }
                    let (u, v) = n.any_orthonormal_pair();
                    let open = [Vec3::ZERO, u, -u, v, -v].into_iter().filter(|s| {
                        let d = (n + *s * 0.9).normalize();
                        let first = |back: bool| seen.ray_if(m + n * 0.002, d, 60.0, true, |t, _| ((t.b - t.a).cross(t.c - t.a).dot(d) > 0.0) == back).map_or(60.0, |h| h.0);
                        let (front, back) = (first(false), first(true));
                        front > 0.03 && front < 60.0 && front + 0.001 < back
                    }).count();
                    if open >= 3 {
                        let (i, j) = if faces[i].piece <= faces[j].piece { (i, j) } else { (j, i) };
                        let k = (faces[i].piece, faces[j].piece);
                        *told.entry(k).or_default() += size;
                        let worst = at.entry(k).or_insert((0.0, m, i, j));
                        if size > worst.0 {
                            *worst = (size, m, i, j);
                        }
                    }
                }
            }
        }
        for (k, size) in told.into_iter().filter(|t| t.1 > 0.0020) {
            let (_, m, i, j) = at[&k];
            let look = |i: usize| format!("{:?} {:?}", Mat::from_u32(faces[i].look.0), faces[i].look.1);
            bad.push(format!("{place}: {:.0} square cm of \"{}\" ({}) and \"{}\" ({}), worst at {m:.2} facing {:.1}", size * 1e4, pieces[k.0].0, look(i), pieces[k.1].0, look(j), faces[i].n));
        }
    }
    bad.sort();
    report("places where two surfaces share a plane", bad);
}

/// Things that can be picked up stay where they were put until someone does.
#[test]
fn loose_things_lie_still() {
    let mut bad = vec![];
    for w in worlds() {
        let mut s = Sim::new(w.clone());
        for b in &mut s.bodies {
            b.still = 0.0;
        }
        for _ in 0..240 {
            s.tick(&Input::default());
        }
        for (d, b) in w.bodies.iter().zip(&s.bodies) {
            // A scale pan goes down under what was put on it, and takes it along.
            let pan = w.parts.iter().enumerate().find(|(_, p)| p.area == d.area && matches!(p.by, Drive::Plate(id) if w.plates.iter().any(|q| q.id == id && d.pose.p.cmpge(q.lo).all() && d.pose.p.cmple(q.hi).all())));
            let sunk = pan.map_or(Vec3::ZERO, |(k, p)| s.part_pose(k).p - p.pose.p);
            let m = (d.pose.p + sunk).distance(b.pos);
            if m > 0.15 || b.vel.length() > 0.02 {
                bad.push(format!("{}: {} moved {m:.2} m by itself, from {:.2} to {:.2}", w.name, d.id, d.pose.p, b.pos));
            }
        }
    }
    report("loose things moved", bad);
}

/// Somebody who runs, jumps and leans on every wall, for a long time.
fn wander(w: &Arc<World>, seed: u64, at: (usize, Vec3), secs: u32) -> Result<(), String> {
    let mut r = Rng::new(seed);
    let mut s = Sim::new(w.clone());
    if seed % 2 == 0 {
        s.open_all();
    }
    s.player = spire_sim::player::Player::new(at.0, Iso::yaw(at.1 + Vec3::Y * 0.05, r.f() * 6.28));
    s.prev = s.player;
    let mut i = Input::default();
    let mut last = s.player.pos;
    for t in 0..secs * 60 {
        if t % 50 == 0 {
            // Mostly forwards, and often straight at the nearest edge.
            i = Input { mv: Vec2::new(r.s() * 0.6, if r.chance(0.9) { 1.0 } else { -1.0 }), sprint: r.chance(0.7), crouch: r.chance(0.1), look: Vec2::new(r.s() * 0.05, 0.0), ..Default::default() };
        } else if t % 50 == 20 {
            i.look = Vec2::ZERO;
        }
        i.jump = r.chance(0.05);
        i.use_ = r.chance(0.01);
        s.tick(&i);
        s.events.clear();
        let p = &s.player;
        let a = &w.areas[p.area];
        if !p.pos.is_finite() {
            return Err(format!("position lost after {last:.2}"));
        }
        if p.pos.y < a.floor {
            return Err(format!("fell out of {} from {last:.2}", a.name));
        }
        if w.name == "approach" && p.area == 0 {
            let u = p.pos.x - approach::axis(p.pos.z);
            // The front door is set back in its porch: they may be in that, and on their way out.
            let door = w.areas[0].portals.iter().any(|q| p.pos.z > q.pose.p.z - 0.4 && (p.pos - q.pose.p).with_z(0.0).length() < 1.6);
            if u.abs() > approach::width(u, p.pos.z) + 16.0 || p.pos.z > 590.0 || p.pos.z < -4.0 && !door {
                return Err(format!("climbed out of the valley at {:.2}", p.pos));
            }
        }
        if p.area == 1 && w.name == "approach" && (p.pos.x.abs() > 9.0 || p.pos.z < -22.1 || p.pos.z > 0.5) {
            return Err(format!("left the porter's hall at {:.2}", p.pos));
        }
        last = p.pos;
    }
    Ok(())
}

#[test]
fn nobody_gets_out() {
    let mut starts = vec![];
    for w in worlds() {
        for (ai, a) in w.areas.iter().enumerate() {
            starts.push((w, ai, a.spawn.p));
            for o in &a.openings {
                let n = if o.path.len() > 20 { 3 } else { 1 };
                for p in o.path.iter().step_by((o.path.len() / n).max(1)).skip(1) {
                    if let Some((d, _)) = a.bvh.ray(*p + Vec3::Y * 1.0, Vec3::NEG_Y, 6.0, true) {
                        starts.push((w, ai, *p + Vec3::Y * (1.0 - d)));
                    }
                }
            }
        }
    }
    let starts = &starts;
    let bad: Vec<String> = std::thread::scope(|s| {
        (0..4)
            .map(|n| {
                s.spawn(move || {
                    let mut out = vec![];
                    for (k, (w, ai, p)) in starts.iter().enumerate().skip(n).step_by(4) {
                        for seed in 0..3 {
                            if let Err(e) = wander(w, 1001 * seed + k as u64, (*ai, *p), 60) {
                                out.push(format!("{} from {:.1}, seed {seed}: {e}", w.name, p));
                            }
                        }
                    }
                    out
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    });
    report("ways out", bad);
}

/// The valley walls hold against somebody who only wants to climb them.
#[test]
fn the_valley_walls_hold() {
    let w = tower();
    let bad: Vec<String> = std::thread::scope(|s| {
        (0..4)
            .map(|n| {
                s.spawn(move || {
                    let mut out = vec![];
                    for k in (n..44).step_by(4) {
                        let z = 70.0 + 11.3 * k as f32;
                        for side in [-1.0f32, 1.0] {
                            let u = side * (approach::width(side, z) - 8.0);
                            let x = approach::axis(z) + u;
                            let a = &w.areas[0];
                            let Some((d, _)) = a.bvh.ray(v3(x, 300.0, z), Vec3::NEG_Y, 600.0, true) else { continue };
                            let mut s = Sim::new(w.clone());
                            s.player = spire_sim::player::Player::new(0, Iso::yaw(v3(x, 300.05 - d, z), -side * std::f32::consts::FRAC_PI_2));
                            s.prev = s.player;
                            let mut top = f32::MIN;
                            for t in 0..1200 {
                                s.tick(&Input { mv: Vec2::new(((t / 90) as f32 * 2.1).sin(), 1.0), sprint: true, jump: t % 8 == 0, ..Default::default() });
                                // How far past the foot of the wall beside them.
                                let q = s.player.pos;
                                top = top.max((q.x - approach::axis(q.z)) * side - approach::width(side, q.z));
                            }
                            if top > 15.0 {
                                out.push(format!("side {side} at z {z:.0}: got {top:.1} m past the foot of it"));
                            }
                        }
                    }
                    out
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    });
    report("climbable walls", bad);
}

/// A sloping book is read from its low side, so that is where there has to be
/// room to stand: not a wall, and not a rail with a drop behind it.
#[test]
fn every_book_stand_faces_somebody() {
    let (mut bad, mut n) = (vec![], 0);
    for (w, a) in areas() {
        for t in a.interacts.iter().filter(|t| matches!(t.verb, Verb::Read(_))) {
            let Some((_, page)) = a.bvh.ray(t.pos + Vec3::Y * 0.25, Vec3::NEG_Y, 0.4, true) else { continue };
            let up = (page.b - page.a).cross(page.c - page.a).normalize_or(Vec3::Y);
            let up = up * up.y.signum();
            if !(0.80..0.97).contains(&up.y) || t.pos.y < 0.8 {
                continue;
            }
            n += 1;
            let to = Vec3::new(up.x, 0.0, up.z).normalize();
            let floor = t.pos + to * 0.8;
            let ground = a.bvh.ray(floor, Vec3::NEG_Y, 2.0, true).map_or(9.0, |h| h.0);
            // Waist high, from just clear of the desk.
            let from = t.pos + to * 0.45 - Vec3::Y * (ground - 0.7);
            if ground > 1.6 || a.bvh.ray(from, to, 0.85, true).is_some() {
                bad.push(format!("{} / {}: \"{}\" at {:.2} is read from {:.2}", w.name, a.name, t.id, t.pos, floor));
            }
        }
    }
    assert!(n >= 3, "only {n} book stands found");
    report("book stands with no room for a reader", bad);
}

/// `~` puts a whole paragraph in his hand. Anywhere else it would be printed.
#[test]
fn his_notes_are_paragraphs_of_their_own() {
    let mut bad = vec![];
    for d in words::DOCS {
        for p in d.text.split('\n') {
            if p.trim_start_matches('~').contains('~') || p.starts_with("~~") {
                bad.push(format!("{}: {p}", d.id));
            }
        }
    }
    report("stray marks in documents", bad);
}

/// Words nobody can see might as well not be there. From straight in front of
/// them there must be nothing in the way.
#[test]
fn all_writing_is_in_plain_view() {
    let (mut bad, mut n) = (vec![], 0);
    for (w, a) in areas() {
        for s in a.signs.iter().filter(|s| s.on.is_none()) {
            n += 1;
            let out = s.pose.dir(Vec3::Z);
            let far = if a.name == "approach" { 0.5 } else { 1.0 };
            let mut hid = BTreeMap::new();
            for i in 0..11 {
                for j in 0..3 {
                    let p = s.pose.point(v3((i as f32 / 10.0 - 0.5) * s.w * 0.8, (j as f32 - 1.0) * s.h * 0.3, 0.0));
                    if let Some((_, t)) = a.bvh.ray(p + out * far, -out, far - 0.02, true) {
                        *hid.entry(a.pieces[t.piece as usize].name.clone()).or_insert(0) += 1;
                    }
                }
            }
            let c: i32 = hid.values().sum();
            if c > 1 {
                bad.push(format!("{} / {}: {:?} at {:.2}: {c} of 33 behind {hid:?}", w.name, a.name, s.text, s.pose.p));
            }
        }
    }
    assert!(n > 60 || alone(), "only {n} signs found");
    report("signs with something in front of them", bad);
}

/// Where two separate things pass through each other, somebody has to have
/// looked and found it right: a bracket let into its wall, glass in its bars.
/// A board hung across an arch is not on the list.
const LET_IN: &[(&str, &str)] = &[
    // In the Lampman's house: joists let into posts, and a skirting run into
    // the side of the chimney.
    ("timbers", "deck"),
    ("timbers", "hearth"),
    // And over his head: what hangs from the trusses goes up into them.
    ("trusses", "the boards overhead"),
    ("trusses", "high shelf"),
    ("guides", "net to lean on"),
    // Beams under boards, a stair up through them, and a hoist down through them.
    ("upper floor", "beams"),
    ("upper floor", "stair"),
    ("upper floor", "hoist"),
    ("hoist", "weight shaft"),
    ("weight shaft", "tin box"),
    ("bell frame", "great bell, felt"),
    // Panelling run into what is built against it.
    ("partition", "panelling"),
    ("panelling", "lobby counter"),
    ("panelling", "pigeonholes"),
    ("panelling", "moons"),
    // Things let into the front of the vault, and shelves into its sides.
    ("columns", "vault wall"),
    ("west board", "vault wall"),
    ("east board", "vault wall"),
    ("vault wall", "door lamp"),
    ("vault wall", "bolt keeps"),
    ("vault wall", "bolt label 0"),
    ("vault wall", "bolt label 1"),
    ("vault wall", "bolt label 2"),
    ("vault wall", "jars"),
    ("vault lectern", "charter"),
    ("plumb strip", "strip haunches"),
    // Glass in its stone.
    ("vestibule mouldings", "vestibule glass"),
    ("library stonework", "library glass"),
    ("laboratory mouldings", "laboratory glass"),
    ("chamber ribs", "chamber glass"),
    // Irons bolted through mouldings, and chains round what they hold.
    ("vestibule mouldings", "statue's chains"),
    ("chained statue", "statue's chains"),
    ("statue plinth", "chained statue"),
    ("library stonework", "banner bracket"),
    ("library stonework", "sconces"),
    ("library stonework", "the eye"),
    ("bookcases", "sconces"),
    ("chamber ribs", "rollers"),
    ("chamber ribs", "hanging bowl"),
    ("furnace", "copper drum"),
    ("copper drum", "cast skin"),
    // Books lying on sloping stands, coats on their hangers, a foot between bars.
    ("lectern", "primer"),
    ("vox lectern", "vox primer"),
    ("manus lectern", "manus primer"),
    ("coat racks", "coats, to the touch"),
    ("brazier behind bars", "bars"),
    // Panelling is cut round whatever is fixed to the wall.
    ("wainscot and paper", "bedroom door frame"),
    ("wainscot and paper", "window"),
    ("corridor walls", "corridor ceiling"),
    ("corridor walls", "corridor doors"),
    ("corridor walls", "corridor lamps"),
    ("service dado", "service floors"),
    ("service dado", "service stair"),
    ("service dado", "baize door frame"),
    // Galleries run into what is built across them, plates are set in carpet,
    // and the foot of every baluster goes into its string.
    ("galleries", "gallery rails"),
    ("galleries", "shut doors"),
    ("galleries", "dais"),
    ("great stair", "great stair rails"),
    ("carpet all the way round", "plate in the left wall"),
    ("carpet all the way round", "plate in the right wall"),
    ("gravitas lectern", "gravitas primer"),
    // Standing on two shelves at once is what gives these their height.
    ("workbenches", "glassware"),
];

/// What hangs on something that moves, and what comes and goes behind your
/// back, touches the thing it hangs on or stands on.
#[test]
fn what_moves_with_something_touches_it() {
    let mut bad = vec![];
    let mesh_of = |w: &World, m: usize, at: Iso| -> Vec<Tri> {
        let m = &w.meshes[m];
        m.idx.chunks_exact(3).filter_map(|t| {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| at.point(m.verts[i as usize].p()));
            Tri::new(a, b, c, 0, 0, false)
        }).collect()
    };
    let mut n = 0;
    for w in worlds() {
        for p in w.parts.iter().filter(|p| p.on.is_some() || p.motion == Motion::Here) {
            n += 1;
            let a = &w.areas[p.area];
            let mine = mesh_of(w, p.mesh, p.pose);
            // Nothing to be seen of it, or it is on the wing.
            if mine.is_empty() || p.flies {
                continue;
            }
            // Some are made where they stand, with their middle a long way off.
            let (lo, hi) = mine.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), t| (l.min(t.a).min(t.b).min(t.c), h.max(t.a).max(t.b).max(t.c)));
            let near = |t: &Tri| (t.a.min(t.b).min(t.c) - hi).max(lo - t.a.max(t.b).max(t.c)).max_element() < 0.2;
            let seen: Vec<Tri> = match p.on.filter(|&j| !w.meshes[w.parts[j].mesh].idx.is_empty()) {
                Some(j) => mesh_of(w, w.parts[j].mesh, w.parts[j].pose),
                // The room, and whatever else goes about in it, where that
                // starts and where it ends up.
                None => a.pieces.iter().flat_map(|q| a.mesh.idx[q.first as usize..(q.first + q.count) as usize].chunks_exact(3)).filter_map(|t| {
                    let [x, y, z] = [t[0], t[1], t[2]].map(|i| a.mesh.verts[i as usize].p());
                    Tri::new(x, y, z, 0, 0, false)
                }).chain(w.parts.iter().filter(|q| q.area == p.area && q.id != p.id && q.motion != Motion::Here && q.on.is_none() && !q.flies).flat_map(|q| [0.0, 1.0].into_iter().flat_map(|x| mesh_of(w, q.mesh, q.pose_at(x))))).filter(near).collect(),
            };
            let under = Bvh::build(seen);
            // Between two flat faces no corner may be near, so look at both ways round.
            let gap = |of: &[Tri], to: &Bvh| of.iter().flat_map(|t| [t.a, t.b, t.c]).fold(f32::MAX, |g, v| {
                let mut g = g;
                to.overlap(v - 0.1, v + 0.1, |t| g = g.min(t.closest(v).distance(v)));
                g
            });
            let gap = gap(&mine, &under).min(gap(&under.tris, &Bvh::build(mine.clone())));
            // A gate needs room to run in; a thing that hangs or stands does not.
            if gap > if matches!(p.motion, Motion::Turn { .. }) { 0.03 } else { 0.012 } {
                bad.push(format!("{}/{}: \"{}\" at {:.2} is {gap:.3} m from anything", w.name, a.name, p.id, p.pose.p));
            }
        }
    }
    assert!(n > 20 || alone(), "only {n} were looked at");
    report("things hang on nothing", bad);
}

#[test]
fn nothing_cuts_through_anything() {
    let mut bad = vec![];
    for (w, a) in areas() {
        // Rocks and roots grow through each other out there.
        if a.open_sky {
            continue;
        }
        let mut met: BTreeMap<(u32, u32), (Vec3, Vec3)> = BTreeMap::new();
        for t in &a.bvh.tris {
            let me = &a.pieces[t.piece as usize];
            if me.support == Support::Shell || !me.solid {
                continue;
            }
            for (p, q) in [(t.a, t.b), (t.b, t.c), (t.c, t.a)] {
                let l = p.distance(q);
                if l < 1e-4 {
                    continue;
                }
                let d = (q - p) / l;
                a.bvh.overlap(p.min(q), p.max(q), |o| {
                    let it = &a.pieces[o.piece as usize];
                    if o.piece == t.piece || it.support == Support::Shell || !it.solid {
                        return;
                    }
                    if let Some(h) = o.ray(p, d, l, true) {
                        let at = p + d * h;
                        let e = met.entry((t.piece.min(o.piece), t.piece.max(o.piece))).or_insert((at, at));
                        *e = (e.0.min(at), e.1.max(at));
                    }
                });
            }
        }
        for ((i, k), (lo, hi)) in met {
            let (n, m) = (a.pieces[i as usize].name.as_str(), a.pieces[k as usize].name.as_str());
            // Standing a little way into what is underneath is only good footing.
            if hi.y - lo.y > 0.04 && !LET_IN.contains(&(n, m)) {
                bad.push(format!("{} / {}: (\"{n}\", \"{m}\"), {:.2} across and {:.2} high, about {:.2}", w.name, a.name, (hi - lo).with_y(0.0).length(), hi.y - lo.y, (lo + hi) * 0.5));
            }
        }
    }
    report("pairs of things pass through each other", bad);
}

/// Two surfaces in one plane, facing the same way, flicker as the eye moves.
/// A door that slides into a wall has to go all the way in.
#[test]
fn nothing_that_moves_stops_level_with_a_wall() {
    let mut bad = vec![];
    for w in worlds() {
        for p in &w.parts {
            let Some(area) = w.areas.get(p.area) else { continue };
            let mesh = &w.meshes[p.mesh];
            for x in [0.0f32, 1.0] {
                let at = p.pose_at(x);
                let mut hits: BTreeMap<String, (usize, Vec3)> = BTreeMap::new();
                for t in mesh.idx.chunks(3) {
                    let v = |i: usize| at.point(Vec3::from(mesh.verts[t[i] as usize].pos));
                    let (a, b, c) = (v(0), v(1), v(2));
                    let n = (b - a).cross(c - a);
                    if n.length() < 0.004 {
                        continue;
                    }
                    let n = n.normalize();
                    for (i, j) in [(1, 1), (1, 3), (3, 1), (2, 2), (1, 5), (5, 1)] {
                        let q = a + (b - a) * (i as f32 / 7.0) + (c - a) * (j as f32 / 7.0);
                        area.bvh.overlap(q - 0.002, q + 0.002, |o| {
                            if o.n.dot(n) > 0.9999 && o.closest(q).distance(q) < 0.0012 {
                                let e = hits.entry(area.pieces[o.piece as usize].name.clone()).or_insert((0, q));
                                e.0 += 1;
                            }
                        });
                    }
                }
                for (name, (k, q)) in hits {
                    bad.push(format!("{} / {}: {} at {x} lies in one plane with {name}, {k} places, e.g. {q:.2}", w.name, area.name, p.id));
                }
            }
        }
    }
    report("moving things stop level with something", bad);
}

/// The chamber cannot see the library's wall, and used to get its own sun in
/// through the doorway. Out in the valley the hall's door is another matter.
#[test]
fn no_sun_through_a_wall_next_door() {
    for (w, a) in areas() {
        for p in a.portals.iter().filter(|p| p.lid) {
            println!("{} / {}: {} keeps the sun out", w.name, a.name, p.name);
        }
    }
    let w = worlds().iter().find(|w| w.name == "approach").unwrap();
    let a = w.areas.iter().find(|a| a.name == "chamber").unwrap();
    // The library on one side, and the lift's shaft overhead.
    assert!(a.portals.iter().all(|p| p.lid));
}

/// One wrong number can send a sliver of something a hundred metres out
/// through the back wall, where nobody sees more than a hair of it.
#[test]
fn nothing_sticks_out_of_its_room() {
    let mut bad = vec![];
    for (w, a) in areas().filter(|(_, a)| !a.open_sky) {
        let shell: Vec<_> = a.pieces.iter().filter(|p| p.support == Support::Shell).collect();
        if shell.is_empty() || a.name == "lab" {
            continue;
        }
        let lo = shell.iter().fold(Vec3::MAX, |m, p| m.min(p.lo)) - 0.6;
        let hi = shell.iter().fold(Vec3::MIN, |m, p| m.max(p.hi)) + 0.6;
        for p in &a.pieces {
            if p.lo.cmplt(lo).any() || p.hi.cmpgt(hi).any() {
                bad.push(format!("{} / {}: {} runs from {:.1} to {:.1}, and the room from {lo:.1} to {hi:.1}", w.name, a.name, p.name, p.lo, p.hi));
            }
        }
    }
    report("things stick out of their rooms", bad);
}

/// Whoever has learned Gravitas can fall any way there is a slate for. From
/// every place that has one: fall at random for minutes on end, let go half
/// way, walk off things, and always come down on something.
#[test]
fn nobody_falls_for_ever() {
    let mut starts = vec![];
    for w in worlds() {
        for (ai, a) in w.areas.iter().enumerate() {
            // Near enough to a slate to call it: a street is longer than that.
            let far = |p: Vec3| w.roses.iter().filter(|r| r.area == ai).map(|r| r.part.map_or(r.pose.p, |k| w.parts[k].pose.point(r.pose.p)).distance(p)).fold(f32::MAX, f32::min);
            let from = a.openings.iter().flat_map(|o| o.path[..o.path.len() - 1].iter().copied()).min_by(|p, q| far(*p).total_cmp(&far(*q)));
            if far(a.spawn.p) < 15.0 {
                starts.extend((0..8u64).map(|seed| (w, ai, a.spawn.p, seed)));
            } else if let Some(p) = from.filter(|p| far(*p) < 40.0) {
                starts.extend((0..8u64).map(|seed| (w, ai, p, seed)));
            }
        }
    }
    assert!(starts.len() >= 16);
    let starts = &starts;
    let went: Vec<(String, Result<u32, String>)> = std::thread::scope(|s| {
        (0..4)
            .map(|n| s.spawn(move || starts.iter().skip(n).step_by(4).map(|(w, ai, p, seed)| (format!("{} {}", w.name, w.areas[*ai].name), tumble(w, *ai, *p, *seed).map_err(|e| format!("seed {seed}: {e}")))).collect::<Vec<_>>()))
            .collect::<Vec<_>>()
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    });
    let mut bad: Vec<String> = went.iter().filter_map(|(n, r)| r.as_ref().err().map(|e| format!("{n}, {e}"))).collect();
    // One may walk out of the door before a slate answers; not most of them.
    let mut fell: BTreeMap<&str, usize> = BTreeMap::new();
    for (n, r) in &went {
        *fell.entry(n).or_default() += r.as_ref().is_ok_and(|f| *f > 0) as usize;
    }
    bad.extend(fell.iter().filter(|x| *x.1 < 6).map(|(n, k)| format!("{n}: only {k} of 8 ever fell")));
    report("ways to fall for ever", bad);
}

fn tumble(w: &Arc<World>, area: usize, at: Vec3, seed: u64) -> Result<u32, String> {
    use spire_sim::level::Art;
    let mut r = Rng::new(seed * 77 + 5);
    let mut b = spire_sim::bot::Bot::new(Sim::new(w.clone()));
    b.sim.flags.insert(Art::Gravitas.flag().into());
    nobody_minds(&mut b.sim);
    b.sim.chosen = Some(Art::Gravitas);
    b.sim.player = spire_sim::player::Player::new(area, Iso::yaw(at + Vec3::Y * 0.05, r.f() * 6.28));
    b.sim.prev = b.sim.player;
    let shell = w.areas[area].pieces.iter().filter(|p| p.support == Support::Shell);
    let (lo, hi) = shell.fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(p.lo), h.max(p.hi)));
    // Out of doors there is no lid.
    let hi = if w.areas[area].open_sky { hi + Vec3::Y * 60.0 } else { hi };
    // Nor is there a floor, where the road is overhead.
    let (lo, hi) = if w.areas[area].openings.iter().any(|o| o.up.y < 0.0) && w.areas[area].open_sky { ((lo - 60.0).with_y(w.areas[area].floor), hi + v3(60.0, 0.0, 60.0)) } else { (lo, hi) };
    let roses: Vec<usize> = (0..w.roses.len()).filter(|&i| w.roses[i].area == area).collect();
    let (mut air, mut falls) = (0.0f32, 0);
    let mut last = at;
    for _ in 0..70 {
        let rose = b.sim.rose(roses[(r.f() * 0.999 * roses.len() as f32) as usize]).p;
        let mut up = b.sim.player.up();
        if b.look_at(rose).is_ok() && r.chance(0.8) {
            b.press_cast();
            falls += (b.sim.player.up().dot(up) < 0.9) as u32;
            up = b.sim.player.up();
        } else if r.chance(0.15) {
            b.press_throw();
        }
        for _ in 0..3 {
            let i = Input { mv: Vec2::new(r.s() * 0.8, if r.chance(0.8) { 1.0 } else { -1.0 }), sprint: r.chance(0.6), look: Vec2::new(r.s() * 0.04, 0.0), jump: r.chance(0.1), ..Default::default() };
            for t in 0..50 {
                b.sim.tick(&Input { look: if t < 20 { i.look } else { Vec2::ZERO }, ..i });
                b.sim.events.clear();
                let p = &b.sim.player;
                // It can take a moment to answer.
                if p.up().dot(up) < 0.9 {
                    falls += 1;
                    up = p.up();
                }
                if !p.pos.is_finite() {
                    return Err(format!("position lost after {last:.2}"));
                }
                air = if p.grounded { 0.0 } else { air + 1.0 / 60.0 };
                if air > 12.0 {
                    return Err(format!("still falling after twelve seconds, at {:.2}", p.pos));
                }
                if p.area != area {
                    return Ok(falls);
                }
                if p.pos.cmplt(lo - 0.1).any() || p.pos.cmpgt(hi + 0.1).any() {
                    return Err(format!("outside the walls at {:.2}, from {last:.2}", p.pos));
                }
                last = p.pos;
            }
        }
    }
    Ok(falls)
}

/// A shut door says what it does wherever on it you look, from anywhere in front of it.
/// Nobody aims at the handle: a player stood at 712 and was only ever offered a look at the
/// back of the wall, which is on the far side.
#[test]
fn a_door_answers_wherever_you_look_at_it() {
    let w = tower();
    let mut bad = vec![];
    let mut doors = 0;
    for (ai, a) in w.areas.iter().enumerate() {
        for (ti, t) in a.interacts.iter().enumerate().filter(|(_, t)| t.side != Vec3::ZERO && t.size == Interact::on_door("", "", Verb::Set(""), &Iso::ID).size) {
            let mut sim = Sim::new(w.clone());
            if !t.when.is_empty() {
                sim.flags.insert(t.when.to_string());
            }
            // Some of these doors are upside down.
            let wall = t.side;
            let up = if a.bvh.ray(t.pos + wall * 0.6, Vec3::NEG_Y, 1.3, true).is_some() { Vec3::Y } else { Vec3::NEG_Y };
            let along = up.cross(wall);
            let (floor, _) = a.bvh.ray(t.pos + wall * 0.6, -up, 1.3, true).unwrap_or_else(|| panic!("no floor before {}", t.id));
            doors += 1;
            for (back, off) in [(0.8f32, 0.0f32), (1.2, 0.0), (1.2, -0.5), (1.2, 0.5), (1.6, 0.0), (1.6, 0.3)] {
                sim.player.area = ai;
                sim.player.frame = if up.y > 0.0 { Quat::IDENTITY } else { Quat::from_rotation_z(std::f32::consts::PI) };
                sim.player.pos = t.pos + wall * back + along * off - up * floor;
                for (x, y) in [(0.0, 1.1), (-0.35, 1.1), (0.35, 1.1), (0.0, 1.55), (0.0, 0.7), (-0.3, 0.8), (0.3, 1.5)] {
                    // The middle of the door is a hand's breadth from the middle of the words.
                    let at = t.pos + along * x + up * (y - floor);
                    let l = sim.player.frame.inverse() * (at - sim.player.eye()).normalize();
                    sim.player.yaw = (-l.x).atan2(-l.z);
                    sim.player.pitch = l.y.asin();
                    let f = sim.find_focus().map(|f| f.0);
                    if f != Some(Focus::Thing(ti)) {
                        let other = match f {
                            Some(Focus::Thing(i)) => w.areas.iter().map(|a| a.interacts.get(i).map_or("?", |t| t.id)).nth(ai).unwrap().to_string(),
                            f => format!("{f:?}"),
                        };
                        bad.push(format!("{}/{} from {back} m, {off} to the side, looking {x}, {y}: {other}", a.name, t.id));
                    }
                }
            }
        }
    }
    assert!(doors >= 17, "only {doors} doors were tried");
    // And the back of the wall is still there to be read, from the back.
    let ai = w.areas.iter().position(|a| a.name == "landing").unwrap();
    let ti = w.areas[ai].interacts.iter().position(|t| t.id == "back-of-door").unwrap();
    let t = &w.areas[ai].interacts[ti];
    let mut sim = Sim::new(w.clone());
    for (side, seen) in [(1.0, true), (-1.0, false)] {
        sim.player.area = ai;
        sim.player.pos = t.pos + t.side * side * 1.5 - Vec3::Y * 1.4;
        let l = (t.pos - sim.player.eye()).normalize();
        (sim.player.yaw, sim.player.pitch) = ((-l.x).atan2(-l.z), l.y.asin());
        assert_eq!(sim.find_focus().is_some_and(|f| f.0 == Focus::Thing(ti)), seen, "the back of the wall, from side {side}");
    }
    report("doors do not answer", bad);
}
