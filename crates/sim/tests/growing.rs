//! What grows in the Greenwood grows where it could.
use spire_sim::bvh::Tri;
use spire_sim::geo::Mat;
use spire_sim::glam::{Quat, Vec3};
use spire_sim::places;
use spire_sim::world::World;
use std::sync::OnceLock;

fn floor() -> &'static World {
    static W: OnceLock<World> = OnceLock::new();
    W.get_or_init(|| places::by_name("felling").unwrap())
}
fn report(what: &str, bad: Vec<String>) {
    assert!(bad.is_empty(), "{} {what}:\n  {}", bad.len(), bad.iter().take(40).cloned().collect::<Vec<_>>().join("\n  "));
}
fn mat(t: &Tri) -> Mat {
    Mat::from_u32(t.mat as u32)
}
fn earth(t: &Tri) -> bool {
    matches!(mat(t), Mat::Lawn | Mat::Grass | Mat::Earth | Mat::Ground | Mat::Litter | Mat::Cliff)
}

/// No flower comes up through paving, out of a wall or inside a post.
#[test]
fn nothing_sown_grows_through_anything_built() {
    let w = floor();
    let (mut bad, mut n) = (vec![], 0);
    for a in &w.areas {
        // Leaves that have come off are wherever they had got to.
        for s in a.scatter.iter().filter(|s| s.name != "loose leaves") {
            let tall = w.meshes[s.mesh].verts.iter().map(|v| v.pos[1]).fold(0.0, f32::max);
            for i in &s.inst {
                n += 1;
                let foot = i[0].truncate();
                let h = tall * i[1].x;
                // What it comes up out of is ground, and is where its foot is.
                let under = a.bvh.ray_if(foot + Vec3::Y * h.max(0.10), Vec3::NEG_Y, h.max(0.10) + 0.10, false, |_, _| true);
                match under {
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
