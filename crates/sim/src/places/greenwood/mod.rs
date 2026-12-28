//! The Greenwood: a town in a wood that sold its time, and has been at four in
//! the afternoon ever since. `docs/GREENWOOD.md` says what is meant to be here.

pub mod green;
pub mod heard;
pub mod homes;
pub mod houses;
pub mod kit;
pub mod loft;
pub mod night;
pub mod oak;
pub mod orchard;
pub mod porter;
pub mod ride;
pub mod trees;
pub mod water;
pub mod well;

use crate::dials::Dial;
use crate::geo::*;
use crate::level::*;
use crate::rng::{mix, smooth};
use crate::world::World;
use glam::Vec3;
use std::f32::consts::PI;

/// Which way noon's shadow lies in every one of these places, turned from -z.
/// All of them share it, so that the sun does not jump at a gate. At four it is
/// ahead of whoever comes up from the water, and a little to the right.
pub const NORTH: f32 = -2.40;

/// The hour it has been since the bargain.
pub const FOUR: f32 = 16.0;

/// A dial in the middle of a place, at this height.
pub fn dial(id: &'static str, area: usize, p: Vec3, reach: f32, blade: &'static str, rest: &'static [(&'static str, f32)]) -> Dial {
    Dial { id, area, pose: Iso::yaw(p, NORTH), reach, blade, rest, pace: 3.0, deaf: "evening" }
}

/// What a garden's own dial goes back to. The sun is only the largest light:
/// once that has been let go, there is nothing left for them to disagree with.
pub const REST: &[(&str, f32)] = &[("", FOUR), ("evening", 18.4), ("night", 21.5)];

/// What the light does through a whole day. Hour, zenith, horizon, glow, light
/// from above, light from below, exposure, night.
type Key = (f32, [f32; 3], [f32; 3], [f32; 3], [f32; 3], [f32; 3], f32, f32);
const DAY: [Key; 13] = [
    (0.0, [0.0045, 0.0085, 0.024], [0.014, 0.022, 0.044], [0.010, 0.016, 0.028], [0.020, 0.031, 0.060], [0.0090, 0.012, 0.020], 3.0, 1.0),
    (3.6, [0.0045, 0.0085, 0.024], [0.016, 0.024, 0.046], [0.012, 0.018, 0.030], [0.020, 0.031, 0.060], [0.0090, 0.012, 0.020], 3.0, 1.0),
    (5.0, [0.045, 0.080, 0.180], [0.260, 0.200, 0.220], [0.240, 0.110, 0.080], [0.070, 0.085, 0.140], [0.040, 0.038, 0.045], 1.8, 0.15),
    (6.2, [0.120, 0.200, 0.400], [0.620, 0.450, 0.380], [0.560, 0.280, 0.130], [0.173, 0.207, 0.300], [0.1039, 0.1055, 0.0839], 1.25, 0.0),
    (8.0, [0.145, 0.290, 0.560], [0.640, 0.620, 0.580], [0.260, 0.190, 0.110], [0.304, 0.386, 0.511], [0.1974, 0.2148, 0.143], 1.05, 0.0),
    (12.0, [0.120, 0.290, 0.620], [0.520, 0.640, 0.760], [0.160, 0.150, 0.110], [0.359, 0.455, 0.607], [0.2303, 0.2639, 0.158], 0.95, 0.0),
    (14.5, [0.130, 0.290, 0.590], [0.600, 0.630, 0.640], [0.300, 0.220, 0.120], [0.331, 0.414, 0.538], [0.2138, 0.2366, 0.1505], 0.98, 0.0),
    (16.0, [0.160, 0.300, 0.520], [0.720, 0.590, 0.420], [0.560, 0.320, 0.130], [0.276, 0.345, 0.442], [0.1974, 0.2038, 0.1279], 1.0, 0.0),
    (17.3, [0.165, 0.240, 0.440], [0.780, 0.500, 0.310], [0.760, 0.350, 0.120], [0.255, 0.283, 0.386], [0.1809, 0.1729, 0.1129], 1.08, 0.0),
    (18.5, [0.110, 0.145, 0.320], [0.640, 0.320, 0.230], [0.700, 0.250, 0.095], [0.151, 0.157, 0.248], [0.0929, 0.0852, 0.0705], 1.35, 0.0),
    (19.6, [0.034, 0.052, 0.140], [0.180, 0.125, 0.180], [0.180, 0.075, 0.070], [0.058, 0.068, 0.125], [0.030, 0.029, 0.038], 2.0, 0.45),
    (21.0, [0.0050, 0.0092, 0.026], [0.016, 0.024, 0.048], [0.014, 0.018, 0.030], [0.022, 0.033, 0.064], [0.010, 0.013, 0.022], 3.0, 1.0),
    (24.0, [0.0045, 0.0085, 0.024], [0.014, 0.022, 0.044], [0.010, 0.016, 0.028], [0.020, 0.031, 0.060], [0.0090, 0.012, 0.020], 3.0, 1.0),
];
const RISES: f32 = 5.4;
const SETS: f32 = 18.7;

/// Towards whatever stands on the far side of the dial at this hour.
fn toward(h: f32, high: f32) -> Vec3 {
    let a = (h - 12.0) * PI / 12.0;
    let flat = glam::Quat::from_rotation_y(NORTH) * v3(-a.sin(), 0.0, a.cos());
    flat * high.cos() + Vec3::Y * high.sin()
}

/// The sky at an hour. At -1 it is no time at all: light from nowhere, and no
/// colour to speak of.
pub fn sky(h: f32) -> Env {
    let base = Env { sky: true, air: 300.0, air_pow: 1.5, mist_density: 0.0011, mist_height: 7.0, mist_base: 0.0, shadow_range: 55.0, shaft_range: 45.0, wind: 0.30, echo: 0.05, motes: 0.5, weather: 0.35, ..Default::default() };
    if h < 0.0 {
        return Env {
            sun_dir: toward(FOUR, 0.4),
            zenith: v3(0.40, 0.41, 0.41),
            horizon: v3(0.46, 0.46, 0.44),
            ground: v3(0.20, 0.20, 0.19),
            ambient_up: v3(0.50, 0.51, 0.50),
            ambient_down: v3(0.34, 0.34, 0.32),
            exposure: 1.12,
            mist: v3(0.44, 0.44, 0.42),
            mist_density: 0.004,
            wind: 0.0,
            motes: 0.0,
            ..base
        };
    }
    let i = DAY.iter().rposition(|k| k.0 <= h).unwrap_or(0).min(DAY.len() - 2);
    let (a, b) = (&DAY[i], &DAY[i + 1]);
    let t = ((h - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    let c = |a: [f32; 3], b: [f32; 3]| Vec3::from(a).lerp(Vec3::from(b), t);
    let (horizon, night) = (c(a.2, b.2), mix(a.7, b.7, t));
    let up = (h - RISES) / (SETS - RISES);
    let (dir, sun) = if (0.0..=1.0).contains(&up) {
        let high = 0.98 * (PI * up).sin().powf(1.7);
        let warm = smooth(0.0, 0.42, high);
        let full = smooth(0.42, 0.85, high);
        let hue = v3(1.0, 0.40, 0.15).lerp(v3(1.0, 0.70, 0.40), warm).lerp(v3(1.0, 0.89, 0.72), full);
        (toward(h, high.max(0.004)), hue * smooth(0.0, 0.16, high) * mix(3.6, 4.9, full))
    } else {
        // The moon keeps hours of her own, seven behind.
        let up = (h - SETS).rem_euclid(24.0) / (24.0 - SETS + RISES);
        let high = 0.80 * (PI * up).sin().powf(0.7);
        (toward(h - 7.0, high.max(0.004)), v3(0.50, 0.66, 1.0) * 0.34 * smooth(0.0, 0.25, high) * night)
    };
    Env {
        sun_dir: dir.normalize(),
        sun,
        zenith: c(a.1, b.1),
        horizon,
        glow: c(a.3, b.3),
        ground: horizon * 0.55,
        ambient_up: c(a.4, b.4),
        ambient_down: c(a.5, b.5),
        mist: horizon,
        // It lies thicker before the sun is on it.
        mist_density: mix(0.0011, 0.010, smooth(3.0, 5.5, h) * smooth(8.0, 6.2, h)),
        exposure: mix(a.6, b.6, t),
        night,
        ..base
    }
}

/// All of it that there is so far, by itself.
pub fn build() -> World {
    let mut w = World { name: "greenwood", ..Default::default() };
    let kinds = trees::kinds(&mut w);
    let sown = kit::sown(&mut w);
    let porter = porter::build(&mut w, &kinds, &sown);
    let green = green::build(&mut w, &kinds, &sown);
    let water = water::build(&mut w, &kinds, &sown);
    let orchard = orchard::build(&mut w, &kinds, &sown);
    let night = night::build(&mut w, &kinds, &sown);
    let lampman = homes::lampman(&mut w);
    let end = homes::end_house(&mut w, &kinds, &sown);
    let loft = loft::build(&mut w);
    loft::cars(&mut w, loft, green);
    w.link((green, "sky"), (loft, "green"));
    let street = well::street(&mut w);
    w.link((green, "well"), (street, "green"));
    let ride = ride::build(&mut w, &kinds, &sown);
    w.link((ride, "porter"), (porter, "ride"));
    heard::build(&mut w, &heard::Where { porter, green, water, orchard, night, loft, street, ride });
    // To stay, and not only on the way past.
    w.rules.push(Rule {
        flag: "five",
        when: ["porter:five", "water:five", "orchard:five", "night:five"].map(|f| When::Since(f, 1.5)).to_vec(),
        text: "Over in the town a clock strikes. It has not had to for some time, and takes a run at it.",
        keeps: true,
    });
    w.link((green, "lampman"), (lampman, "green"));
    w.link((green, "end-house"), (end, "green"));
    w.link((porter, "green"), (green, "porter"));
    w.link((green, "night"), (night, "green"));
    w.link((green, "orchard"), (orchard, "green"));
    w.link((green, "water"), (water, "green"));
    w
}
