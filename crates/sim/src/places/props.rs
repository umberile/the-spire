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

const BLACK_IRON: [f32; 3] = [0.24, 0.225, 0.215];

/// A fire-bowl of radius `r` with a deep moulded lip and its bed of coals. The
/// underside is at y = 0; the flame stands at the returned height.
pub fn fire_bowl(g: &mut Geo, r: f32, deep: f32) -> f32 {
    g.mat(Mat::Iron, BLACK_IRON);
    g.lathe(
        &[
            v2(0.0, 0.0), v2(r * 0.30, 0.01), v2(r * 0.72, deep * 0.22), v2(r * 0.92, deep * 0.55), v2(r * 0.97, deep * 0.86), v2(r * 1.05, deep * 0.90), v2(r * 1.07, deep * 0.97),
            v2(r * 1.02, deep), v2(r * 0.93, deep * 0.98), v2(r * 0.90, deep * 0.80), v2(r * 0.80, deep * 0.45), v2(0.0, deep * 0.35),
        ],
        36,
    );
    // A band of studs, and four handles.
    for k in 0..24 {
        let a = std::f32::consts::TAU * k as f32 / 24.0;
        g.at(v3(a.cos() * r * 0.965, deep * 0.72, a.sin() * r * 0.965), |g| g.with(glam::Affine3A::from_scale(Vec3::splat(r * 0.045)), |g| super::figures::ball(g, 8)));
    }
    let coals = deep * 0.50;
    let mut rnd = crate::rng::Rng::new(77);
    for k in 0..34 {
        let (a, q) = (2.4 * k as f32, r * 0.74 * (k as f32 / 34.0).sqrt());
        let s = r * rnd.range(0.10, 0.17);
        g.mat(Mat::Ash, [0.10 + 0.10 * rnd.f(), 0.09, 0.085]);
        g.place(v3(a.cos() * q, coals + (1.0 - q / r) * deep * 0.12, a.sin() * q), glam::Quat::from_euler(glam::EulerRot::XYZ, rnd.f() * 3.0, rnd.f() * 3.0, rnd.f()), |g| g.bevel(v3(-s, -s * 0.7, -s * 0.8), v3(s, s * 0.7, s * 0.8), s * 0.35));
    }
    coals + deep * 0.22
}

/// The same bowl on three clawed legs, its lip about `h` off the floor.
/// Returns the height of the flame.
pub fn brazier(g: &mut Geo, r: f32, h: f32) -> f32 {
    let deep = r * 0.62;
    let mut top = 0.0;
    g.at(v3(0.0, h - deep, 0.0), |g| top = h - deep + fire_bowl(g, r, deep));
    g.mat(Mat::Iron, BLACK_IRON);
    for k in 0..3 {
        g.turn(std::f32::consts::TAU * k as f32 / 3.0, |g| {
            let p = [v3(0.0, h - deep * 0.35, r * 0.96), v3(0.0, h - deep * 0.9, r * 1.06), v3(0.0, h * 0.42, r * 0.62), v3(0.0, h * 0.14, r * 0.78), v3(0.0, 0.035, r * 1.12)];
            for w in p.windows(2) {
                g.bar(w[0], w[1], r * 0.055, r * 0.055, 8);
            }
            for q in &p[1..4] {
                g.at(*q, |g| g.with(glam::Affine3A::from_scale(Vec3::splat(r * 0.075)), |g| super::figures::ball(g, 8)));
            }
            g.at(v3(0.0, 0.0, r * 1.13), |g| g.lathe(&[v2(0.0, 0.0), v2(r * 0.13, 0.0), v2(r * 0.13, 0.02), v2(r * 0.06, 0.06), v2(0.0, 0.07)], 10));
            g.bar(v3(0.0, h * 0.42, r * 0.62), v3(0.0, h * 0.42, 0.0), r * 0.030, r * 0.030, 6);
        });
    }
    g.at(v3(0.0, h * 0.42, 0.0), |g| g.with(glam::Affine3A::from_scale(Vec3::splat(r * 0.10)), |g| super::figures::ball(g, 10)));
    top
}

/// A book lying open, `w` across, its spine along z, resting on y = 0.
pub fn open_book(g: &mut Geo, w: f32, cover: [f32; 3], lines: usize) {
    let (h, d) = (w * 0.5, w * 0.36);
    g.mat(Mat::Leather, cover);
    g.bevel(v3(-h - 0.012, 0.0, -d - 0.012), v3(h + 0.012, 0.010, d + 0.012), 0.003);
    let rise = |t: f32| 0.012 + w * 0.052 * (t * std::f32::consts::PI * 0.62 + 0.42).sin().max(0.0) * (1.0 - t * t * t).max(0.0).powf(0.4);
    for s in [-1.0f32, 1.0] {
        g.mat(Mat::Paper, [0.90, 0.85, 0.72]);
        g.sheet(10, 1, |i, j| {
            let t = i as f32 / 10.0;
            let e = 0.02;
            let slope = (rise((t + e).min(1.0)) - rise((t - e).max(0.0))) / (2.0 * e * h);
            (v3(s * t * h, rise(t), if j == 0 { d } else { -d }), v3(-s * slope, 1.0, 0.0).normalize(), v2(t * h, if j == 0 { d } else { -d }))
        });
        // The edges of the leaves.
        g.mat(Mat::Paper, [0.74, 0.67, 0.53]);
        for i in 0..10 {
            let (a, b) = (i as f32 / 10.0, (i + 1) as f32 / 10.0);
            for z in [-d, d] {
                let (p, q) = (v3(s * a * h, 0.0, z), v3(s * b * h, 0.0, z));
                let (pp, qq) = (p + Vec3::Y * rise(a), q + Vec3::Y * rise(b));
                if (s > 0.0) == (z > 0.0) { g.quad(p, q, qq, pp) } else { g.quad(q, p, pp, qq) }
            }
        }
        let x = s * h;
        if s > 0.0 { g.quad(v3(x, 0.0, d), v3(x, 0.0, -d), v3(x, rise(1.0), -d), v3(x, rise(1.0), d)) } else { g.quad(v3(x, 0.0, -d), v3(x, 0.0, d), v3(x, rise(1.0), d), v3(x, rise(1.0), -d)) }
        // Writing.
        g.mat(Mat::Ash, [0.13, 0.11, 0.11]);
        for k in 0..lines {
            let z = -d * 0.78 + d * 1.56 * k as f32 / (lines - 1).max(1) as f32;
            let end = 0.70 + 0.16 * ((k * 7 + 3) % 5) as f32 / 5.0;
            for i in 0..4 {
                let (a, b) = (0.13 + (end - 0.13) * i as f32 / 4.0, 0.13 + (end - 0.13) * (i as f32 + 0.86) / 4.0);
                let (l, r) = if s > 0.0 { (a, b) } else { (b, a) };
                g.quad(v3(s * l * h, rise(l) + 0.0012, z + 0.0022), v3(s * r * h, rise(r) + 0.0012, z + 0.0022), v3(s * r * h, rise(r) + 0.0012, z - 0.0022), v3(s * l * h, rise(l) + 0.0012, z - 0.0022));
            }
        }
    }
}

/// How the desk of a `lectern` slopes, and where its middle is.
pub const LECTERN_TIP: f32 = 0.42;
pub const LECTERN_TOP: Vec3 = Vec3::new(0.0, 1.20, 0.0);

/// A reading desk on a turned pillar; the reader stands at +z.
pub fn lectern(g: &mut Geo) {
    g.mat(Mat::Panel, [0.62, 0.50, 0.40]);
    g.prism(&ngon(8, 0.40, 0.3927), 0.0, 0.07);
    g.prism(&ngon(8, 0.32, 0.3927), 0.07, 0.13);
    g.lathe(
        &[
            v2(0.26, 0.13), v2(0.27, 0.16), v2(0.20, 0.20), v2(0.12, 0.23), v2(0.095, 0.27), v2(0.135, 0.33), v2(0.150, 0.40), v2(0.125, 0.48), v2(0.075, 0.55), v2(0.066, 0.60),
            v2(0.085, 0.63), v2(0.085, 0.66), v2(0.060, 0.69), v2(0.055, 0.88), v2(0.090, 0.93), v2(0.095, 0.96), v2(0.070, 0.99), v2(0.14, 1.09), v2(0.0, 1.13),
        ],
        20,
    );
    g.place(LECTERN_TOP, glam::Quat::from_rotation_x(LECTERN_TIP), |g| {
        g.bevel(v3(-0.40, -0.055, -0.29), v3(0.40, 0.0, 0.29), 0.012);
        g.bevel(v3(-0.40, 0.0, 0.255), v3(0.40, 0.045, 0.29), 0.008);
        g.mat(Mat::Gilt, BRASS);
        for s in [-1.0f32, 1.0] {
            g.at(v3(s * 0.40, -0.027, 0.0), |g| g.with(glam::Affine3A::from_scale(v3(0.012, 0.018, 0.10)), |g| super::figures::ball(g, 10)));
        }
    });
}

/// A long settle with a panelled back, facing +z.
pub fn settle(g: &mut Geo, w: f32) {
    let h = w * 0.5;
    g.mat(Mat::Panel, [0.60, 0.47, 0.37]);
    g.bevel(v3(-h, 0.42, -0.23), v3(h, 0.47, 0.25), 0.012);
    g.bevel(v3(-h, 0.0, -0.27), v3(h, 0.08, -0.21), 0.01);
    g.bevel(v3(-h + 0.02, 0.08, -0.262), v3(h - 0.02, 1.28, -0.225), 0.006);
    g.bevel(v3(-h - 0.03, 1.26, -0.30), v3(h + 0.03, 1.33, -0.18), 0.014);
    let n = (w / 0.55).round().max(1.0) as usize;
    let pw = (w - 0.12) / n as f32;
    for k in 0..n {
        let x = -h + 0.06 + pw * k as f32;
        g.bevel(v3(x + 0.03, 0.56, -0.23), v3(x + pw - 0.03, 1.20, -0.208), 0.010);
    }
    for s in [-1.0f32, 1.0] {
        let x = s * (h - 0.03);
        g.bevel(v3(x - 0.035, 0.0, -0.27), v3(x + 0.035, 0.74, 0.25), 0.010);
        g.bevel(v3(x - 0.05, 0.74, -0.24), v3(x + 0.05, 0.79, 0.29), 0.014);
        g.bevel(v3(x - 0.035, 0.74, -0.27), v3(x + 0.035, 1.27, -0.21), 0.010);
    }
}

/// Somebody's coat on a peg: the peg end at the origin, hanging down, facing +z.
pub fn coat(seed: f32, long: f32) -> Mesh {
    use crate::sdf::*;
    let f = move |p: Vec3| {
        let y = p.y / long;
        let folds = ((p.x * 38.0 + seed * 3.0 + p.y * 1.5).sin() * 0.016 + (p.x * 71.0 + seed).sin() * 0.006) * crate::rng::smooth(-0.15, -0.9, y);
        let c = v3(0.0, 0.0, -0.02);
        let q = p - c;
        let w = 0.19 + 0.05 * crate::rng::smooth(-0.3, -1.0, y) + 0.01 * (seed * 7.0).sin();
        let mut d = boxd(q, v3(0.0, -0.56 * long, 0.0), v3(w, 0.46 * long, 0.052), 0.045) - folds;
        d = smin(d, limb(q, v3(-0.18, -0.15, 0.0), v3(0.18, -0.15, 0.0), 0.055, 0.055), 0.05);
        d = smin(d, ellipsoid(q, v3(0.0, -0.075, 0.0), v3(0.085, 0.065, 0.065)), 0.04);
        for s in [-1.0f32, 1.0] {
            let end = v3(s * (0.255 + 0.02 * (seed * 5.0 + s).sin()), -0.74, 0.03 + 0.02 * (seed + s).cos());
            d = smin(d, limb(q, v3(s * 0.185, -0.17, 0.0), end, 0.062, 0.055), 0.022);
        }
        // Where it buttons.
        d + 0.012 * crate::rng::smooth(0.010, 0.0, (p.x - 0.02).abs()) * (p.z > 0.0) as i32 as f32
    };
    sculpt(v3(-0.40, -long * 1.08, -0.14), v3(0.40, 0.02, 0.14), 0.030, Mat::Cloth, [1.0; 3], &f)
}

/// One boot, toe towards +z.
pub fn boot() -> Mesh {
    use crate::sdf::*;
    let f = |p: Vec3| {
        let foot = limb(p, v3(0.0, 0.055, -0.03), v3(0.0, 0.040, 0.135), 0.048, 0.044);
        let leg = limb(p, v3(0.0, 0.06, -0.045), v3(0.0, 0.30, -0.055), 0.050, 0.060);
        let hole = limb(p, v3(0.0, 0.22, -0.053), v3(0.0, 0.40, -0.056), 0.040, 0.052);
        let d = smax(smin(foot, leg, 0.05), -hole, 0.006) + 0.004 * (p.y * 70.0 + p.z * 20.0).sin();
        d.max(-p.y).min(boxd(p, v3(0.0, 0.010, 0.045), v3(0.048, 0.010, 0.130), 0.008)).max(p.y - 0.31)
    };
    sculpt(v3(-0.09, -0.02, -0.14), v3(0.09, 0.34, 0.21), 0.017, Mat::Leather, [1.0; 3], &f)
}
