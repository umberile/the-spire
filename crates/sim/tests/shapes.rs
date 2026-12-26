//! Every shape must face outwards: that is what makes it both visible and solid.
use spire_sim::geo::*;
use spire_sim::glam::{Affine3A, Vec3};
use spire_sim::sdf;

fn check(name: &str, m: &Mesh, volume: Option<f32>) {
    let mut vol = 0.0;
    for t in m.idx.chunks_exact(3) {
        let v = [t[0], t[1], t[2]].map(|i| m.verts[i as usize]);
        let (a, b, c) = (v[0].p(), v[1].p(), v[2].p());
        vol += a.dot(b.cross(c)) / 6.0;
        let n = (b - a).cross(c - a);
        if n.length() > 1e-5 {
            for q in v {
                assert!(n.normalize().dot(q.n()) > -0.3, "{name}: lighting disagrees with facing at {a}");
            }
        }
    }
    assert!(vol > 0.0, "{name}: inside out ({vol})");
    if let Some(want) = volume {
        assert!((vol - want).abs() < want * 0.03, "{name}: volume {vol}, expected {want}");
    }
}

fn made(f: impl Fn(&mut Geo)) -> Mesh {
    let mut g = Geo::new(Mat::Ashlar);
    f(&mut g);
    g.mesh
}

#[test]
fn shapes_face_outwards() {
    check("box", &made(|g| g.boxy(v3(-1.0, 0.0, -1.0), v3(1.0, 3.0, 1.0))), Some(12.0));
    check("bevel", &made(|g| g.bevel(v3(-1.0, 0.0, -1.0), v3(1.0, 3.0, 1.0), 0.02)), Some(12.0));
    check("cylinder", &made(|g| g.cylinder(Vec3::ZERO, 1.0, 2.0, 48)), Some(6.283));
    check("prism", &made(|g| g.prism(&ngon(6, 1.0, 0.2), 0.0, 1.0)), Some(2.598));
    check("taper", &made(|g| g.taper(&ngon(4, 1.0, 0.0), 0.0, 3.0, 0.0, v2(0.0, 0.0))), Some(2.0));
    check("bar", &made(|g| g.bar(v3(1.0, 2.0, 3.0), v3(-2.0, 1.0, 0.5), 0.2, 0.2, 32)), None);
    let sq = [v2(-0.5, -0.5), v2(0.5, -0.5), v2(0.5, 0.5), v2(-0.5, 0.5)];
    check("sweep", &made(|g| g.sweep(&sq, &[Vec3::ZERO, v3(0.0, 0.0, 5.0)], Vec3::Y, false, true)), Some(5.0));
    check("wall", &made(|g| g.wall(0.0, 6.0, 0.0, 4.0, 0.5, &[])), Some(12.0));
    let hole = Hole { x: 3.0, w: 1.0, sill: 1.0, spring: 2.0, rise: 0.0 };
    check("window", &made(|g| g.wall(0.0, 6.0, 0.0, 4.0, 0.5, &[hole])), Some(11.5));
    check("gothic", &made(|g| g.wall(0.0, 6.0, 0.0, 4.0, 0.5, &[Hole { rise: 1.7, ..hole }])), None);
    check("trim", &made(|g| g.arch_trim(Hole { rise: 1.7, ..hole }, 0.25, &trim_section(0.0, 0.2, 0.15), 12)), None);
    let flipped = made(|g| {
        g.with(Affine3A::from_scale(v3(-1.0, 1.0, 1.0)), |g| g.boxy(Vec3::ZERO, Vec3::ONE));
    });
    check("mirrored", &flipped, Some(1.0));
    let ball = sdf::sculpt(Vec3::splat(-1.3), Vec3::splat(1.3), 0.08, Mat::Rock, [1.0; 3], &|p| p.length() - 1.0);
    check("sculpted ball", &ball, Some(4.188));
}
