//! What a frame shows, worked out from the simulation.

use glam::{Quat, Vec2, Vec3};
use spire_sim::level::*;
use spire_sim::sim::Sim;
use spire_sim::world::World;

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub area: usize,
    pub pose: Iso,
    /// Vertical field of view, radians.
    pub fov: f32,
}

#[derive(Clone, Debug)]
pub struct DynLight {
    pub area: usize,
    pub pos: Vec3,
    pub color: Vec3,
    /// Its colour without the flicker; nothing if it is too brief to light a room.
    pub steady: Vec3,
    pub radius: f32,
    pub shadow: bool,
}

#[derive(Clone, Copy, Debug)]
pub enum Fx {
    Flame { size: f32, big: f32, seed: f32, bright: f32 },
    Glow { size: f32, color: Vec3 },
    Ember { size: f32 },
}

pub struct Frame<'a> {
    pub world: &'a World,
    pub cam: Camera,
    pub time: f32,
    pub things: Vec<(usize, Iso, usize)>,
    pub lights: Vec<DynLight>,
    pub fx: Vec<(usize, Vec3, Fx)>,
    pub exposure: f32,
    /// 0 clear, 1 black.
    pub fade: f32,
    pub bob: Vec3,
}

fn wobble(t: f32, seed: f32) -> f32 {
    let a = (t * 9.1 + seed * 5.3).sin() * 0.5 + (t * 14.7 + seed * 2.1).sin() * 0.3 + (t * 23.3 + seed).sin() * 0.2;
    1.0 + a * 0.10
}

impl<'a> Frame<'a> {
    pub fn empty(world: &'a World, cam: Camera, time: f32) -> Frame<'a> {
        let mut f = Frame { world, cam, time, things: vec![], lights: vec![], fx: vec![], exposure: 1.0, fade: 0.0, bob: Vec3::ZERO };
        for (area, a) in world.areas.iter().enumerate() {
            for (i, l) in a.lights.iter().enumerate() {
                let k = 1.0 + (wobble(time, i as f32) - 1.0) * l.flicker;
                f.lights.push(DynLight { area, pos: l.pos, color: l.color * k, steady: l.color, radius: l.radius, shadow: l.shadow });
            }
        }
        f.exposure = f.exposure_at(cam.area, cam.pose.p);
        f
    }

    /// Eyes open a little wider in dim rooms.
    pub fn exposure_at(&self, area: usize, p: Vec3) -> f32 {
        let a = &self.world.areas[area];
        let mut sky = 1.0f32;
        for z in &a.zones {
            if z.contains(p) {
                sky = z.sky;
            }
        }
        a.env.exposure * (1.0 + 0.55 * (1.0 - sky).max(0.0))
    }

    /// Everything as it stands `t` of the way (0..1) from the last tick to this.
    /// `look` is mouse movement that no tick has used yet, so that turning is
    /// as smooth as the screen allows.
    pub fn of(sim: &'a Sim, t: f32, fov: f32, bob: Vec3, look: Vec2) -> Frame<'a> {
        let p = &sim.prev;
        let mut now = sim.player;
        now.yaw += look.x;
        now.pitch = (now.pitch + look.y).clamp(-1.55, 1.55);
        let q = &now;
        let world = &*sim.world;
        let up = p.up().lerp(q.up(), t).normalize_or(q.up());
        let feet = p.pos.lerp(q.pos, t);
        let h = (p.height() + p.ease) * (1.0 - t) + (q.height() + q.ease) * t - 0.14;
        let rot = q.sway * q.look_rot();
        let want = feet + up * h + rot * bob;
        // The eye may still be on the near side of a doorway just crossed.
        let path = world.trace(q.area, q.eye(), want);
        let cam = Camera { area: path.area, pose: Iso::new(path.pos, (path.via.q * rot).normalize()), fov };
        let time = sim.time as f32 - (1.0 - t) / 60.0;
        let mut f = Frame::empty(world, cam, time);
        let mix = |i: usize| {
            let (a, b) = (&sim.prev_bodies[i], &sim.bodies[i]);
            if a.area != b.area { b.iso() } else { Iso::new(a.pos.lerp(b.pos, t), a.rot.slerp(b.rot, t)) }
        };
        for (i, b) in sim.bodies.iter().enumerate() {
            let iso = mix(i);
            f.things.push((b.area, iso, world.bodies[i].mesh));
            // Half-way through a doorway, a thing is in both places.
            let r = world.bodies[i].half.length();
            for p in &world.areas[b.area].portals {
                let l = p.local(iso.p);
                if p.to_area != usize::MAX && l.z.abs() < r && p.inside(l, 0.0) {
                    f.things.push((p.to_area, iso.then(&p.xf), world.bodies[i].mesh));
                }
            }
        }
        for (n, s) in world.nodes.iter().zip(&sim.swings) {
            let q = n.pose.q * Quat::from_axis_angle(n.axis, s.angle);
            f.things.push((n.area, Iso::new(n.pose.p, q), n.mesh));
        }
        for (i, w) in sim.wicks.iter().enumerate() {
            if !w.lit {
                continue;
            }
            let d = &world.wicks[i];
            let (area, pos) = match d.body {
                Some(b) => (sim.bodies[b].area, mix(b).point(d.pos)),
                None => (d.area, d.pos),
            };
            let (color, radius, size) = d.fuel.light();
            let seed = (i as f32 * 0.618).fract() * 10.0;
            let grow = (w.age * 1.6).min(1.0);
            let k = wobble(time, seed) * grow;
            f.lights.push(DynLight { area, pos: pos + Vec3::Y * size * 0.55, color: color * k, steady: color, radius, shadow: d.shadow });
            let big = if matches!(d.fuel, Fuel::Candle) { 0.0 } else { 1.0 };
            f.fx.push((area, pos, Fx::Flame { size: size * (0.4 + 0.6 * grow), big, seed, bright: 1.0 }));
            f.fx.push((area, pos + Vec3::Y * size * 0.6, Fx::Glow { size: size * 6.0 + 0.08, color: color * 0.030 * k }));
        }
        for (area, a) in world.areas.iter().enumerate() {
            for b in &a.beacons {
                if sim.flags.contains(b.flag) {
                    let k = 0.85 + 0.15 * (time * 0.9).sin() * (time * 0.37).cos();
                    f.fx.push((area, b.pos, Fx::Glow { size: b.size, color: b.color * k }));
                }
            }
        }
        for e in &sim.embers {
            f.lights.push(DynLight { area: e.area, pos: e.pos, color: Vec3::new(1.0, 0.5, 0.18) * 2.2, steady: Vec3::ZERO, radius: 8.0, shadow: false });
            f.fx.push((e.area, e.pos, Fx::Ember { size: 0.05 }));
            f.fx.push((e.area, e.pos, Fx::Glow { size: 0.45, color: Vec3::new(1.0, 0.42, 0.12) * 0.12 }));
        }
        f
    }
}
