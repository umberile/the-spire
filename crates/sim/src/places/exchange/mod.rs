//! The Drowned Exchange: a merchant port on a dry seabed, with the sea still
//! overhead.

pub mod above;
pub mod bell;
pub mod clerk;
pub mod custom;
pub mod edges;
pub mod fittings;
pub mod hall;
pub mod people;
pub mod store;
pub mod street;
pub mod town;
pub mod voices;

use crate::geo::*;
use crate::level::*;
use crate::world::World;
use glam::Vec3;

/// The light at the bottom of the sea.
pub fn deep() -> Env {
    Env {
        sun_dir: v3(0.34, 0.86, 0.36).normalize(),
        sun: v3(0.62, 0.90, 0.92) * 2.6,
        sky: true,
        zenith: v3(0.10, 0.23, 0.26),
        horizon: v3(0.15, 0.30, 0.31),
        glow: v3(0.06, 0.12, 0.12),
        ground: v3(0.05, 0.08, 0.07),
        ambient_up: v3(0.10, 0.19, 0.20),
        ambient_down: v3(0.05, 0.075, 0.07),
        mist: v3(0.13, 0.25, 0.25),
        mist_density: 0.006,
        mist_height: 12.0,
        air: 150.0,
        air_pow: 1.4,
        exposure: 1.9,
        shadow_range: 60.0,
        shafts: 0.0022,
        shaft_range: 70.0,
        echo: 0.35,
        motes: 1.0,
        weather: 0.9,
        under: Some(34.0),
        ..Default::default()
    }
}

/// Three Auditors on a floor, to be looked at: going its rounds, coming for
/// somebody, and off duty. `spire shots auditors ...`.
pub fn showing() -> World {
    let mut w = World { name: "auditors", ..Default::default() };
    let mut b = AreaBuilder::new("auditors", "Auditors");
    b.a.open_sky = true;
    b.a.env = deep();
    b.solid("floor", Support::Shell, |g| {
        g.mat(Mat::Cobble, [0.62, 0.62, 0.56]);
        g.boxy(v3(-14.0, -0.4, -10.0), v3(14.0, 0.0, 10.0));
        g.mat(Mat::Rubble, [0.46, 0.44, 0.40]);
        g.boxy(v3(-14.0, 0.0, -10.4), v3(14.0, 9.0, -10.0));
    });
    w.meshes.extend([people::auditor_body(), people::auditor_head(true), people::auditor_head(false)]);
    for x in [-3.2f32, 0.0, 3.2] {
        w.auditors.push(Auditor { id: "shown", area: 0, round: vec![(v3(x, 0.0, 0.0), 1e9)], ring: false, face: Vec3::Z, leash: (Vec3::splat(-9.0), Vec3::splat(9.0)), keen: 0.0, done: v3(x, 0.0, 9.0), body: 0, head: 1, dark: 2 });
    }
    b.a.spawn = Iso::new(v3(0.0, 0.0, 6.0), glam::Quat::IDENTITY);
    w.areas.push(b.finish());
    w
}
