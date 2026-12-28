//! What grows in the Greenwood grows where it could, and what hangs there
//! hangs clear.
use spire_sim::bvh::Tri;
use spire_sim::geo::Mat;
use spire_sim::glam::{Quat, Vec3};
use spire_sim::level::Area;
use spire_sim::places;
use spire_sim::world::World;
use std::sync::OnceLock;

fn floor() -> &'static World {
    static W: OnceLock<World> = OnceLock::new();
    W.get_or_init(|| places::by_name("greenwood").unwrap())
}
fn area(name: &str) -> &'static Area {
    floor().areas.iter().find(|a| a.name == name).unwrap_or_else(|| panic!("no {name}"))
}
fn report(what: &str, bad: Vec<String>) {
    assert!(bad.is_empty(), "{} {what}:\n  {}", bad.len(), bad.iter().take(40).cloned().collect::<Vec<_>>().join("\n  "));
}
fn mat(t: &Tri) -> Mat {
    Mat::from_u32(t.mat as u32)
}
fn earth(t: &Tri) -> bool {
    matches!(mat(t), Mat::Lawn | Mat::Grass | Mat::Earth | Mat::Ground)
}

/// No flower comes up through paving, out of a wall or inside a post.
#[test]
fn nothing_sown_grows_through_anything_built() {
    let w = floor();
    let (mut bad, mut n) = (vec![], 0);
    for a in &w.areas {
        for s in &a.scatter {
            let tall = w.meshes[s.mesh].verts.iter().map(|v| v.pos[1]).fold(0.0, f32::max);
            for i in &s.inst {
                n += 1;
                let foot = i[0].truncate();
                let h = tall * i[1].x;
                // What it comes up out of is ground, and is where its foot is.
                let under = a.bvh.ray_if(foot + Vec3::Y * h.max(0.10), Vec3::NEG_Y, h.max(0.10) + 0.10, false, |_, _| true);
                match under {
                    // Reeds stand in the shallows, and grass in a little snow.
                    Some((_, t)) if matches!(mat(t), Mat::Glow | Mat::Wax) && a.name == "the-ride" => {}
                    Some((_, t)) if !earth(t) => bad.push(format!("{}: {} at {foot:.2} comes up through {:?}", a.name, s.name, mat(t))),
                    None => bad.push(format!("{}: {} at {foot:.2} has no ground under it", a.name, s.name)),
                    _ => {}
                }
                // Nor does it stand inside anything, or right against it.
                for k in 0..4 {
                    let d = Quat::from_rotation_y(i[0].w + std::f32::consts::FRAC_PI_2 * k as f32) * Vec3::X;
                    if let Some((l, t)) = a.bvh.ray_if(foot + Vec3::Y * (h * 0.5).max(0.05), d, 0.30, true, |t, _| !earth(t)) {
                        if l < 0.08 || t.n.dot(d) > 0.0 {
                            bad.push(format!("{}: {} at {foot:.2} is in some {:?}", a.name, s.name, mat(t)));
                            break;
                        }
                    }
                }
            }
        }
    }
    println!("{n} plants");
    assert!(n > 10_000);
    report("plants are where nothing could grow", bad);
}

/// The strings of lanterns go from hook to hook and touch nothing on the way.
#[test]
fn the_lanterns_hang_clear() {
    let a = area("the-green");
    let k = a.pieces.iter().position(|p| p.name == "lantern strings").expect("the lanterns");
    let p = &a.pieces[k];
    let mut bad = vec![];
    for t in a.mesh.idx[p.first as usize..(p.first + p.count) as usize].chunks_exact(3) {
        let v = [t[0], t[1], t[2]].map(|i| &a.mesh.verts[i as usize]);
        // The hooks do go into the wood.
        if Mat::from_u32(v[0].mat & 0xff) == Mat::Iron {
            continue;
        }
        for i in 0..3 {
            let (from, to) = (v[i].p(), v[(i + 1) % 3].p());
            let l = from.distance(to);
            if l < 1e-4 {
                continue;
            }
            if let Some((_, t)) = a.bvh.ray_if(from, (to - from) / l, l, true, |t, _| t.piece != k as u32) {
                bad.push(format!("through \"{}\" at {from:.2}", a.pieces[t.piece as usize].name));
            }
        }
    }
    report("lanterns or strings go through things", bad);
}

/// A peach still on its tree is at the end of a bough.
#[test]
fn fruit_hangs_on_something() {
    let (w, a) = (floor(), area("orchard"));
    let mut twigs: Vec<Vec3> = vec![];
    for g in a.groves.iter().filter(|g| g.name == "young trees") {
        for (at, size, _) in &g.inst {
            for l in &w.leaves[g.leaves.0..g.leaves.0 + g.leaves.1] {
                twigs.extend([0.3f32, 0.65, 1.0].map(|t| at.point(l.foot().lerp(l.tip(), t) * *size)).into_iter().filter(|p| p.y < 3.6));
            }
        }
    }
    let (mut bad, mut n) = (vec![], 0);
    for p in a.pieces.iter().filter(|p| p.name.starts_with("fruit ")) {
        for &i in a.mesh.idx[p.first as usize..(p.first + p.count) as usize].iter().step_by(97) {
            let v = a.mesh.verts[i as usize].p();
            n += 1;
            let near = twigs.iter().map(|t| t.distance_squared(v)).fold(f32::MAX, f32::min).sqrt();
            if near > 0.16 {
                bad.push(format!("{}: {near:.2} m from any leaf at {v:.2}", p.name));
            }
        }
    }
    println!("{n} places on the fruit, {} leaves", twigs.len());
    assert!(n > 1000);
    report("peaches hang on nothing", bad);
}
