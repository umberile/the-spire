//! For tea.

use crate::geo::*;
use crate::places::gothic::Tint;
use crate::rng::mix;
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

/// The outline of something thrown on a wheel, drawn smoothly through these
/// points: `n` steps from each to the next.
pub fn thrown(p: &[Vec2], n: usize) -> Vec<Vec2> {
    let at = |i: isize| p[i.clamp(0, p.len() as isize - 1) as usize];
    let mut out = vec![];
    for i in 0..p.len() as isize - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 0..n {
            let t = k as f32 / n as f32;
            let q = 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
            out.push(q.max(Vec2::ZERO));
        }
    }
    out.push(*p.last().unwrap());
    out
}

pub fn teacup(g: &mut Geo, full: bool) {
    g.mat(Mat::Marble, [0.90, 0.88, 0.82]);
    g.lathe(&[v2(0.0, 0.002), v2(0.030, 0.002), v2(0.070, 0.012), v2(0.072, 0.016), v2(0.030, 0.008), v2(0.0, 0.008)], 22);
    g.at(Vec3::Y * 0.008, |g| g.lathe(&[v2(0.0, 0.0), v2(0.020, 0.0), v2(0.022, 0.006)], 26));
    g.at(Vec3::Y * 0.008, |g| g.lathe(&thrown(&[v2(0.022, 0.006), v2(0.030, 0.014), v2(0.036, 0.030), v2(0.041, 0.052)], 4), 26));
    g.at(Vec3::Y * 0.008, |g| g.lathe(&[v2(0.041, 0.052), v2(0.039, 0.052), v2(0.034, 0.030), v2(0.0, 0.012)], 26));
    let ear: Vec<Vec3> = (0..=8).map(|i| { let a = -1.4 + 2.8 * i as f32 / 8.0; v3(0.036 + 0.018 * a.cos(), 0.036 + 0.017 * a.sin(), 0.0) }).collect();
    g.sweep(&ngon(5, 0.0035, 0.0), &ear, Vec3::Z, false, true);
    if full {
        g.mat(Mat::Leather, [0.36, 0.17, 0.06]);
        g.at(Vec3::Y * 0.049, |g| g.lathe(&[v2(0.0355, 0.0), v2(0.0, 0.0)], 18));
    }
}

/// Spout along +x.
pub fn teapot(g: &mut Geo, glaze: Tint) {
    g.mat(Mat::Marble, glaze);
    g.lathe(&[v2(0.0, 0.004), v2(0.062, 0.0), v2(0.064, 0.010)], 36);
    g.lathe(&thrown(&[v2(0.064, 0.010), v2(0.095, 0.036), v2(0.112, 0.082), v2(0.100, 0.128), v2(0.062, 0.152)], 5), 36);
    g.lathe(&thrown(&[v2(0.060, 0.154), v2(0.050, 0.163), v2(0.020, 0.174), v2(0.012, 0.184), v2(0.019, 0.197), v2(0.010, 0.208), v2(0.0, 0.210)], 4), 28);
    let spout: Vec<Vec3> = (0..=8).map(|i| { let t = i as f32 / 8.0; v3(0.088 + 0.105 * t, 0.060 + 0.105 * t.powf(1.6), 0.0) }).collect();
    g.loft(spout.len(), Vec3::Z, false, true, 10, |i| spout[i], |i, k| Vec2::from_angle(TAU * k as f32 / 10.0) * mix(0.026, 0.011, i as f32 / 8.0));
    let ear: Vec<Vec3> = (0..=12).map(|i| { let a = 1.15 + 3.98 * i as f32 / 12.0; v3(-0.108 + 0.055 * a.cos(), 0.085 + 0.052 * a.sin(), 0.0) }).collect();
    g.sweep(&ngon(7, 0.0085, 0.0), &ear, Vec3::Z, false, true);
}
