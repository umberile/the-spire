//! Things that turn up in more than one place.

use crate::geo::*;
use glam::Vec3;

pub const BRASS: [f32; 3] = [0.95, 0.74, 0.40];
pub const OAK: [f32; 3] = [0.50, 0.36, 0.25];
pub const TALLOW: [f32; 3] = [0.86, 0.79, 0.62];

/// A tallow candle standing on its base; the wick's tip is at the returned height.
pub fn candle(g: &mut Geo, r: f32, h: f32) -> f32 {
    g.mat(Mat::Wax, TALLOW);
    g.lathe(&[v2(0.0, 0.0), v2(r * 1.15, 0.0), v2(r * 1.05, h * 0.2), v2(r, h * 0.94), v2(r * 0.8, h), v2(0.0, h * 0.985)], 12);
    g.mat(Mat::Ash, [0.05; 3]);
    g.bar(v3(0.0, h * 0.97, 0.0), v3(0.0, h + r * 0.9, 0.0), 0.0022, 0.0016, 5);
    h + r * 0.9
}

/// Candle in a small brass chamberstick, centred on its own middle.
pub fn chamberstick() -> Mesh {
    let mut g = Geo::new(Mat::Gilt);
    g.at(v3(0.0, -0.10, 0.0), |g| {
        g.mat(Mat::Gilt, BRASS);
        g.lathe(
            &[v2(0.0, 0.0), v2(0.062, 0.0), v2(0.076, 0.014), v2(0.070, 0.014), v2(0.056, 0.006), v2(0.020, 0.008), v2(0.020, 0.040), v2(0.026, 0.044), v2(0.0, 0.044)],
            24,
        );
        let ring: Vec<Vec3> = (0..12)
            .map(|i| {
                let a = std::f32::consts::TAU * i as f32 / 12.0;
                v3(0.088 + a.cos() * 0.020, 0.022 + a.sin() * 0.020, 0.0)
            })
            .collect();
        let sec: Vec<_> = ngon(6, 0.0045, 0.0);
        g.sweep(&sec, &ring, Vec3::Z, true, false);
        g.at(v3(0.0, 0.040, 0.0), |g| {
            candle(g, 0.0155, 0.13);
        });
    });
    g.mesh
}
/// Wick tip of `chamberstick`, from the middle of the body.
pub const STICK_WICK: Vec3 = Vec3::new(0.0, -0.10 + 0.040 + 0.13 + 0.014, 0.0);

/// A nailed crate, centred.
pub fn crate_box(s: f32) -> Mesh {
    let mut g = Geo::new(Mat::Wood);
    let h = s * 0.5;
    g.mat(Mat::Wood, OAK);
    let t = s * 0.05;
    g.boxy(Vec3::splat(-h + t), Vec3::splat(h - t));
    g.mat(Mat::Wood, OAK.map(|c| c * 0.80));
    let b = s * 0.13;
    for a in 0..3 {
        for su in [-1.0f32, 1.0] {
            for sv in [-1.0f32, 1.0] {
                let (mut lo, mut hi) = (Vec3::splat(-h), Vec3::splat(h));
                for (ax, sg) in [((a + 1) % 3, su), ((a + 2) % 3, sv)] {
                    if sg > 0.0 {
                        lo[ax] = h - b;
                    } else {
                        hi[ax] = -h + b;
                    }
                }
                g.bevel(lo, hi, s * 0.012);
            }
        }
    }
    g.mesh
}

pub fn table(g: &mut Geo, w: f32, d: f32, h: f32) {
    g.mat(Mat::Wood, OAK);
    g.bevel(v3(-w * 0.5, h - 0.06, -d * 0.5), v3(w * 0.5, h, d * 0.5), 0.01);
    g.mat(Mat::Wood, OAK.map(|c| c * 0.8));
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            let (x, z) = (sx * (w * 0.5 - 0.08), sz * (d * 0.5 - 0.08));
            g.boxy(v3(x - 0.035, 0.0, z - 0.035), v3(x + 0.035, h - 0.06, z + 0.035));
        }
        let x = sx * (w * 0.5 - 0.08);
        g.boxy(v3(x - 0.02, h - 0.16, -d * 0.5 + 0.08), v3(x + 0.02, h - 0.06, d * 0.5 - 0.08));
    }
    for sz in [-1.0f32, 1.0] {
        let z = sz * (d * 0.5 - 0.08);
        g.boxy(v3(-w * 0.5 + 0.08, h - 0.16, z - 0.02), v3(w * 0.5 - 0.08, h - 0.06, z + 0.02));
    }
}

/// A sheet or short stack of paper lying flat, with a little curl.
pub fn papers(g: &mut Geo, w: f32, d: f32, n: usize) {
    for i in 0..n {
        let k = i as f32;
        g.mat(Mat::Paper, [0.86 - 0.05 * (k % 3.0), 0.80 - 0.04 * (k % 2.0), 0.66]);
        g.at(v3(0.012 * (k * 2.1).sin(), 0.002 + 0.0025 * k, 0.014 * (k * 1.7).cos()), |g| {
            g.turn(0.16 * (k * 1.3).sin(), |g| {
                g.boxy(v3(-w * 0.5, 0.0, -d * 0.5), v3(w * 0.5, 0.0018, d * 0.5));
            })
        });
    }
}

/// A freestanding pointed doorway around the opening `o`: two piers and a
/// moulded arch, standing on y = 0 and `t` thick.
pub fn stone_arch(g: &mut Geo, o: Hole, pier: f32, t: f32, tint: [f32; 3]) {
    let (w, spring) = (o.w, o.spring);
    let hw = w * 0.5 + pier;
    let peak = o.top() + pier * 0.9;
    let shoulder = spring + 0.25 * w;
    g.mat(Mat::Ashlar, tint);
    let top = move |x: f32| peak - (peak - shoulder) * (x.abs() / hw).powf(1.3);
    g.wall_top(-hw, hw, 0.0, t, &[o], &top, 14);
    g.mat(Mat::Carved, tint);
    for s in [-1.0f32, 1.0] {
        g.with(glam::Affine3A::from_scale(v3(1.0, 1.0, s)), |g| {
            g.arch_trim(o, t * 0.5, &trim_section(0.02, pier * 0.42, t * 0.16), 14);
        });
        let x = s * (w * 0.5 + pier * 0.5);
        g.bevel_block(v3(x, 0.0, 0.0), pier * 1.25, 0.22, t * 1.35, 0.03);
    }
}

/// A torch: a stave with a pitch-soaked head, centred on its middle.
pub fn torch() -> Mesh {
    let mut g = Geo::new(Mat::Wood);
    g.mat(Mat::Wood, OAK.map(|c| c * 0.9));
    g.bar(v3(0.0, -0.24, 0.0), v3(0.0, 0.15, 0.0), 0.018, 0.023, 8);
    g.mat(Mat::Cloth, [0.16, 0.12, 0.09]);
    g.lathe(&[v2(0.0, 0.08), v2(0.030, 0.09), v2(0.045, 0.13), v2(0.043, 0.19), v2(0.028, 0.235), v2(0.0, 0.24)], 9);
    g.mat(Mat::Iron, [0.32, 0.29, 0.27]);
    g.lathe(&[v2(0.024, 0.075), v2(0.034, 0.08), v2(0.034, 0.10), v2(0.024, 0.105)], 9);
    g.mesh
}
pub const TORCH_WICK: Vec3 = Vec3::new(0.0, 0.22, 0.0);

/// Somebody's left shoe, lying along z.
pub fn shoe() -> Mesh {
    use crate::sdf::*;
    let f = |p: Vec3| {
        let sole = boxd(p, v3(0.0, -0.040, 0.0), v3(0.036, 0.008, 0.118), 0.008);
        let toe = ellipsoid(p, v3(0.0, -0.018, 0.055), v3(0.038, 0.030, 0.068));
        let heel = ellipsoid(p, v3(0.0, 0.0, -0.066), v3(0.034, 0.050, 0.050));
        let d = smin(smin(toe, heel, 0.03), sole, 0.012);
        smax(d, -ellipsoid(p, v3(0.0, 0.042, -0.058), v3(0.024, 0.052, 0.042)), 0.006)
    };
    let mut g = Geo::new(Mat::Cloth);
    g.uv_scale = 0.4;
    g.mat(Mat::Cloth, [0.30, 0.21, 0.15]);
    sculpt_into(&mut g, v3(-0.06, -0.06, -0.14), v3(0.06, 0.07, 0.14), 0.008, &f);
    g.mesh
}
