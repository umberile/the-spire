//! What a frame shows, worked out from the simulation.

use glam::{Quat, Vec2, Vec3};
use spire_sim::level::*;
use spire_sim::sim::Sim;
use spire_sim::watch::Watcher;
use spire_sim::works::{far_corner, Aim, EARSHOT, SHOWN};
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
    /// Under a silk shade: more of it goes up and down than out.
    pub shade: bool,
}

/// How far from a point a light is, squared. A bright one is a big one: a
/// flame in a shade or a glass, or a fire, and it does not burn the wall white.
pub fn breadth(color: Vec3) -> f32 {
    let i = color.max_element();
    0.75 * (1.0 - (-(i * i + 1.2) / 6.0).exp())
}

#[derive(Clone, Copy, Debug)]
pub enum Fx {
    Flame { size: f32, big: f32, seed: f32, bright: f32 },
    /// `floor`: the height of what it stands over, if it is big enough to reach it.
    Glow { size: f32, color: Vec3, floor: Option<f32> },
    Ember { size: f32 },
    /// A shaft of light from here to `to`.
    Beam { to: Vec3, width: f32, color: Vec3 },
}

/// Something drawn where it happens to be.
#[derive(Clone, Copy, Debug)]
pub struct Thing {
    pub area: usize,
    pub iso: Iso,
    pub mesh: usize,
    /// Burning: where from (in the place's own terms) and how far it has got.
    pub burn: Option<(Vec3, f32)>,
    /// It never moves, and this is the mesh that throws its shadow.
    pub cast: Option<usize>,
}

pub struct Frame<'a> {
    pub world: &'a World,
    pub cam: Camera,
    pub time: f32,
    pub things: Vec<Thing>,
    pub lights: Vec<DynLight>,
    pub fx: Vec<(usize, Vec3, Fx)>,
    /// Sung writing on show: place, number, how clearly.
    pub sung: Vec<(usize, usize, f32)>,
    /// Writing that is there for the time being: place and number.
    pub told: Vec<(usize, usize, Iso)>,
    /// A note spreading through a place: from where, how far, how loud.
    pub pulse: Option<(usize, Vec3, f32, f32)>,
    /// Doorways covered from this side, by place and number.
    pub shut: Vec<(usize, usize)>,
    pub exposure: f32,
    /// 0 clear, 1 black.
    pub fade: f32,
    pub bob: Vec3,
    /// Fish, drawn a shoal at a time.
    pub shoals: Vec<Fish>,
    /// Where the sea overhead has been struck, how long ago and how hard.
    pub rings: Vec<(Vec3, f32, f32)>,
    /// Places where it is some hour or other: which, what hour, and the sky then.
    pub skies: Vec<(usize, f32, Env)>,
    /// Leaves on things that move: which place, which grove, and where. Nowhere,
    /// if what they grow on is not there.
    pub borne: Vec<(usize, usize, Option<Iso>)>,
}

/// One shoal: where each of them is and how big, and the box they are all in.
#[derive(Clone, Debug)]
pub struct Fish {
    pub area: usize,
    pub mesh: usize,
    pub fish: Vec<(Iso, f32)>,
    pub lo: Vec3,
    pub hi: Vec3,
}

/// From 0 to 1 without a corner at either end.
fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// A point on a smooth closed way, `u` in stops from the first.
fn along(way: &[Vec3], u: f32) -> Vec3 {
    let n = way.len();
    let k = u.floor();
    let t = u - k;
    let p = |i: i32| way[(k as i32 + i).rem_euclid(n as i32) as usize];
    let (a, b, c, d) = (p(-1), p(0), p(1), p(2));
    (b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t + (b * 3.0 - a - c * 3.0 + d) * t * t * t) * 0.5
}

fn swim(s: &Shoal, time: f32, near: Vec3) -> Fish {
    let round: f32 = (0..s.path.len()).map(|i| s.path[i].distance(s.path[(i + 1) % s.path.len()])).sum();
    let each = s.path.len() as f32 / round;
    let mut r = spire_sim::rng::Rng::new((s.seed * 97.0) as u64 + 5);
    let mut out = Fish { area: s.area, mesh: s.mesh, fish: Vec::with_capacity(s.count), lo: Vec3::MAX, hi: Vec3::MIN };
    for _ in 0..s.count {
        let (behind, a, q, size) = (r.f().powf(1.4) * s.long, r.f() * 6.28, r.f().sqrt() * s.wide, r.range(0.72, 1.25) * s.size);
        let own = r.f() * 40.0;
        // Each keeps its own small time, and drifts about its place in the shoal.
        let lag = (time * 0.23 + own).sin() * 0.35 + (time * 0.11 + own * 2.0).sin() * 0.6;
        let at = |t: f32| {
            let u = (t * s.pace - behind + lag) * each;
            let (p, ahead) = (along(&s.path, u), along(&s.path, u + 0.02));
            let d = (ahead - p).normalize_or(Vec3::X);
            let side = d.cross(Vec3::Y).normalize_or(Vec3::Z);
            let a = a + (t * 0.17 + own).sin() * 0.6;
            let p = p + side * a.cos() * q + Vec3::Y * a.sin() * q * 0.7;
            // They make room for people.
            let off = p - near;
            let l = off.length();
            p + off / l.max(0.05) * 0.9 * (1.0 - l / 2.2).max(0.0).powi(2) * 1.6
        };
        let p = at(time);
        let d = (at(time + 0.12) - p).normalize_or(Vec3::X);
        let z = d.cross(Vec3::Y).normalize_or(Vec3::Z);
        let q = Quat::from_mat3(&glam::Mat3::from_cols(d, z.cross(d), z));
        out.lo = out.lo.min(p - size * 1.6);
        out.hi = out.hi.max(p + size * 1.6);
        out.fish.push((Iso::new(p, q), size));
    }
    out
}

/// An Auditor `t` of the way from where it stood a tick ago to where it stands now.
fn midway(was: &Watcher, now: &Watcher, t: f32) -> Watcher {
    let mut a = now.clone();
    // Put somewhere else altogether, it does not glide there.
    if was.pos.distance(now.pos) < 0.5 {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        a.pos = was.pos.lerp(now.pos, t);
        (a.yaw, a.turn, a.bow, a.gone) = (mix(was.yaw, now.yaw), mix(was.turn, now.turn), mix(was.bow, now.bow), mix(was.gone, now.gone));
    }
    a
}

fn wobble(t: f32, seed: f32) -> f32 {
    let a = (t * 9.1 + seed * 5.3).sin() * 0.5 + (t * 14.7 + seed * 2.1).sin() * 0.3 + (t * 23.3 + seed).sin() * 0.2;
    1.0 + a * 0.10
}

/// What Vox shows of a thing that answers to each discipline, in their order:
/// fire, force, sound and weight. The names on the page wear the same colours.
pub const ANSWERS: [Vec3; 4] = [Vec3::new(1.0, 0.42, 0.10), Vec3::new(0.30, 0.52, 1.0), Vec3::new(0.40, 1.0, 0.62), Vec3::new(0.78, 0.44, 1.0)];

/// Light that eyes take in without narrowing.
const EASY: f32 = 0.45;

/// How wide eyes open at a place: a little wider in dim rooms.
fn exposure_at(world: &World, env: &Env, area: usize, p: Vec3) -> f32 {
    let a = &world.areas[area];
    let mut sky = 1.0f32;
    for z in &a.zones {
        if z.contains(p) {
            sky = z.sky;
        }
    }
    env.exposure * (1.0 + 0.55 * (1.0 - sky).max(0.0))
}

impl<'a> Frame<'a> {
    pub fn empty(world: &'a World, cam: Camera, time: f32) -> Frame<'a> {
        let mut f = Frame { world, cam, time, things: vec![], lights: vec![], fx: vec![], sung: vec![], told: vec![], pulse: None, shut: vec![], exposure: 1.0, fade: 0.0, bob: Vec3::ZERO, shoals: vec![], rings: vec![], skies: vec![], borne: vec![] };
        f.things = world.statues.iter().map(|s| Thing { area: s.area, iso: s.pose, mesh: s.mesh, burn: None, cast: Some(s.cast) }).collect();
        f.shoals = world.shoals.iter().map(|s| swim(s, time, if s.area == cam.area { cam.pose.p } else { Vec3::splat(1e6) })).collect();
        for (area, a) in world.areas.iter().enumerate() {
            for (i, l) in a.lights.iter().enumerate() {
                let k = 1.0 + (wobble(time, i as f32) - 1.0) * l.flicker;
                f.lights.push(DynLight { area, pos: l.pos, color: l.color * k, steady: l.color, radius: l.radius, shadow: l.shadow, shade: false });
            }
        }
        f.exposure = exposure_at(world, f.env(cam.area), cam.area, cam.pose.p);
        f
    }

    /// Sun, sky and air of a place as they are now.
    pub fn env(&self, area: usize) -> &Env {
        self.skies.iter().find(|s| s.0 == area).map_or(&self.world.areas[area].env, |s| &s.2)
    }

    /// And the hour there, if it has any.
    pub fn hour(&self, area: usize) -> Option<f32> {
        self.skies.iter().find(|s| s.0 == area).map(|s| s.1)
    }

    /// Look from here, and draw whoever is far enough off more plainly.
    pub fn seen_from(&mut self, cam: Camera) {
        self.cam = cam;
        for t in &mut self.things {
            t.mesh = self.world.mesh_from(t.mesh, || self.world.apart((cam.area, cam.pose.p), (t.area, t.iso.p)));
        }
    }

    /// The Auditors, and the light behind their eyes; and whoever else is about.
    fn watchmen(&mut self, sim: &Sim, time: f32, t: f32) {
        let done = sim.flags.contains(spire_sim::watch::VOICE);
        let now = sim.prev_watchers.iter().zip(&sim.watchers).map(|(a, b)| midway(a, b, t));
        for (k, (d, a)) in self.world.auditors.iter().zip(now).enumerate() {
            // They do not so much walk as arrive.
            let s = a.gone * 2.1;
            let bob = Vec3::Y * (0.022 * (s * 2.0).cos() - 0.022);
            let lean = Quat::from_rotation_z(0.012 * s.sin());
            let at = Iso::new(a.pos + bob, a.iso().q * lean);
            self.things.push(Thing { area: d.area, iso: at, mesh: d.body, burn: None, cast: None });
            let neck = Iso::new(at.point(Vec3::Y * Auditor::NECK), at.q * Quat::from_rotation_y(a.turn) * Quat::from_rotation_x(a.bow));
            self.things.push(Thing { area: d.area, iso: neck, mesh: if done { d.dark } else { d.head }, burn: None, cast: None });
            let hot = if done { 0.0 } else if matches!(a.mood, spire_sim::watch::Mood::Ledger(_)) { 0.35 } else { 0.62 + 0.75 * a.sure };
            let hot = hot * (1.0 + (wobble(time, 4.0 + k as f32) - 1.0) * 0.5);
            if hot <= 0.0 {
                continue;
            }
            let c = Vec3::new(1.0, 0.66, 0.30);
            for x in [-1.0f32, 1.0] {
                let eye = neck.point(Vec3::new(x * 0.098, 0.355, 0.262));
                self.fx.push((d.area, eye, Fx::Glow { size: 0.050 + 0.035 * hot, color: c * 0.16 * hot, floor: None }));
            }
            // What they look at is lit by their looking.
            let ahead = neck.point(Vec3::new(0.0, 0.05, 1.7));
            self.lights.push(DynLight { area: d.area, pos: ahead, color: c * 1.1 * hot, steady: c * 0.55, radius: 6.5, shadow: false, shade: false });
        }
        for p in &self.world.people {
            let breath = (time * 1.35).sin();
            let at = Iso::new(p.pose.p, p.pose.q * Quat::from_rotation_x(0.004 * breath));
            self.things.push(Thing { area: p.area, iso: at, mesh: p.body, burn: None, cast: None });
            let neck = at.point(p.neck);
            // Looks up from the work when somebody is near, and at them.
            let to = p.pose.inv().dir(sim.player.eye() - neck);
            let far = if sim.player.area == p.area { sim.player.eye().distance(neck) } else { 1e9 };
            // The nearer you are the more it is you being looked at.
            let k = 1.0 - ((far / p.near - 0.7) / 0.3).clamp(0.0, 1.0);
            let k = k * k * (3.0 - 2.0 * k);
            // Nobody can look behind them. Once you are well round she goes back
            // to her work, before her head would have to whip across.
            let round = to.x.atan2(to.z).abs() - 1.9;
            let k = k * (1.0 - smooth(round));
            let (mut yaw, mut tip) = (0.05 * (time * 0.31).sin(), 0.30 + 0.03 * (time * 0.23).sin());
            yaw += (to.x.atan2(to.z).clamp(-1.05, 1.05) - yaw) * k;
            tip += ((-(to.y) / Vec2::new(to.x, to.z).length().max(0.2)).atan().clamp(-0.35, 0.45) - tip) * k;
            let q = at.q * Quat::from_rotation_y(yaw) * Quat::from_rotation_x(tip);
            self.things.push(Thing { area: p.area, iso: Iso::new(neck, q), mesh: p.head, burn: None, cast: None });
        }
    }

    /// How wide eyes would open on this view: as wide as the place asks for,
    /// and narrower when what they rest on is brightly lit.
    pub fn meter(&self) -> f32 {
        let (cam, a) = (&self.cam, &self.world.areas[self.cam.area]);
        let env = self.env(cam.area);
        let open = exposure_at(self.world, env, cam.area, cam.pose.p);
        let ty = (cam.fov * 0.5).tan();
        let white = |c: Vec3| c.dot(Vec3::new(0.30, 0.55, 0.15));
        let (mut sum, mut n) = (0.0, 0.0);
        for k in 0..21 {
            let at = Vec2::new((k % 7) as f32 - 3.0, (k / 7) as f32 - 1.0) * Vec2::new(0.45, 0.6) * ty;
            let d = (cam.pose.q * Vec3::new(at.x, at.y, -1.0)).normalize();
            // The middle of the view counts for most.
            let w = 1.0 / (1.0 + at.length_squared() * 2.0);
            n += w;
            // Walls out of anyone's reach may not be solid: suppose one close by.
            let (r, wall) = match a.bvh.ray(cam.pose.p, d, 40.0, true) {
                Some((r, t)) => (r, t.n),
                None if env.sky => continue,
                None => (2.5, -d),
            };
            if a.portals.iter().any(|p| p.to_area != usize::MAX && {
                let (u, v) = (p.local(cam.pose.p), p.local(cam.pose.p + d * r));
                u.z > 0.0 && v.z < 0.0 && p.inside(u.lerp(v, u.z / (u.z - v.z)), 0.0)
            }) {
                continue;
            }
            let p = cam.pose.p + d * r;
            let face = if wall.dot(d) > 0.0 { -wall } else { wall };
            let mut lit = 0.0;
            for l in self.lights.iter().filter(|l| l.area == cam.area) {
                let v = l.pos - p;
                let q = v.length_squared();
                let edge = (1.0 - (q / (l.radius * l.radius)).powi(2)).max(0.0).powi(2);
                if edge > 0.0 {
                    // Some comes round by way of the walls, whichever way this faces.
                    let round = if env.sky { 0.0 } else { 0.35 / (q + 2.0) };
                    lit += white(l.color) * edge * ((face.dot(v) / q.sqrt().max(0.01)).max(0.0) / (q + 0.16) + round);
                }
            }
            let up = face.dot(env.sun_dir);
            if white(env.sun) > 0.0 && up > 0.0 && a.bvh.ray(p + face * 0.03, env.sun_dir, 200.0, true).is_none()
                && !a.portals.iter().any(|g| g.lid && g.crossing(p + face * 0.03, p + env.sun_dir * 200.0).is_some())
            {
                lit += white(env.sun) * up / std::f32::consts::PI;
            }
            // The sun of the place beyond an opening, falling in through it.
            for g in a.portals.iter().filter(|g| g.to_area != usize::MAX) {
                let (o, oe) = (&self.world.areas[g.to_area], self.env(g.to_area));
                let sun = o.portals[g.to_portal].xf.dir(oe.sun_dir);
                let (u, v) = (g.local(p + face * 0.03), g.local(p + sun));
                if white(oe.sun) > 0.0 && face.dot(sun) > 0.0 && u.z > 0.0 && v.z < u.z {
                    let far = u.z / (u.z - v.z);
                    if g.inside(u.lerp(v, far), 0.0) && a.bvh.ray(p + face * 0.03, sun, far * 0.98, true).is_none() {
                        lit += white(oe.sun) * face.dot(sun) / std::f32::consts::PI;
                    }
                }
            }
            // No one spot, however bright, decides it alone.
            sum += w * (lit * 0.45 * open).min(6.0);
        }
        let glare = sum / n;
        open * (EASY / glare.max(EASY)).powf(0.8)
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
        let h = p.eye_height() * (1.0 - t) + q.eye_height() * t;
        let ((sa, la), (sb, lb)) = (p.behind(), q.behind());
        let rot = sa.slerp(sb, t) * q.look_rot();
        let want = feet + up * h + la.lerp(lb, t) + rot * bob;
        // The eye may still be on the near side of a doorway just crossed.
        let path = world.trace(q.area, q.eye(), want);
        let mut cam = Camera { area: path.area, pose: Iso::new(path.pos, (path.via.q * rot).normalize()), fov };
        // On the way down to a pillow, or up from one.
        let (shut, down) = sim.drowse();
        if let (Some((i, _)), true) = (sim.asleep, down > 0.0) {
            let b = &world.beds[i].head;
            cam.pose = Iso::new(cam.pose.p.lerp(b.p, down), cam.pose.q.slerp(b.q, down));
        }
        if let Some((eye, k)) = sim.lounging(t) {
            cam.pose.p = cam.pose.p.lerp(eye, k);
        }
        let time = sim.time as f32 - (1.0 - t) / 60.0;
        let mut f = Frame::empty(world, cam, time);
        f.skies = (0..world.areas.len()).filter_map(|a| sim.sky_at(a, t).map(|(h, e)| (a, h, e))).collect();
        f.fade = shut.max(sim.led_away());
        f.watchmen(sim, time, t);
        f.seen_from(cam);
        for t in world.tolls.iter().filter(|t| sim.flags.contains(t.flag)) {
            // It goes on feeling them, more faintly.
            f.rings.push((t.over, time.rem_euclid(9.0), 0.45));
        }
        if let Some((p, age)) = sim.tolled {
            f.rings.insert(0, (p, age, 1.6));
        }
        for (area, a) in world.areas.iter().enumerate() {
            for (i, s) in a.signs.iter().enumerate().filter(|(_, s)| !s.sung && s.loose()) {
                if (s.when.is_empty() || sim.flags.contains(s.when)) && (s.until.is_empty() || !sim.flags.contains(s.until)) {
                    let at = s.on.map_or(Iso::ID, |k| {
                        let (a, b) = (&sim.prev_poses[k], &sim.poses[k]);
                        Iso::new(a.p.lerp(b.p, t), a.q.slerp(b.q, t))
                    });
                    f.told.push((area, i, at));
                }
            }
        }
        let mix = |i: usize| {
            let (a, b) = (&sim.prev_bodies[i], &sim.bodies[i]);
            if a.area != b.area { b.iso() } else { Iso::new(a.pos.lerp(b.pos, t), a.rot.slerp(b.rot, t)) }
        };
        for (i, b) in sim.bodies.iter().enumerate() {
            let iso = mix(i);
            f.things.push(Thing { area: b.area, iso, mesh: world.bodies[i].mesh, burn: None, cast: None });
            // Half-way through a doorway, a thing is in both places.
            let r = world.bodies[i].half.length();
            for p in &world.areas[b.area].portals {
                let l = p.local(iso.p);
                if p.to_area != usize::MAX && l.z.abs() < r && p.inside(l, 0.0) {
                    f.things.push(Thing { area: p.to_area, iso: iso.then(&p.xf), mesh: world.bodies[i].mesh, burn: None, cast: None });
                }
            }
        }
        for (n, (a, b)) in world.nodes.iter().zip(sim.prev_swings.iter().zip(&sim.swings)) {
            let q = n.pose.q * Quat::from_axis_angle(n.axis, a.angle + (b.angle - a.angle) * t);
            f.things.push(Thing { area: n.area, iso: Iso::new(n.pose.p, q), mesh: n.mesh, burn: None, cast: None });
        }
        for (area, a) in world.areas.iter().enumerate() {
            for (i, p) in a.portals.iter().enumerate().filter(|(_, p)| !p.door.is_empty()) {
                if world.parts.iter().zip(&sim.parts).any(|(d, m)| d.id == p.door && d.covers(m.x)) {
                    f.shut.push((area, i));
                }
            }
        }
        for (k, p) in world.parts.iter().enumerate() {
            let (a, b) = (&sim.prev_poses[k], &sim.poses[k]);
            let iso = Iso::new(a.p.lerp(b.p, t), a.q.slerp(b.q, t));
            let m = &sim.parts[k];
            if p.motion == Motion::Here && m.x < 0.5 || sim.nowhere(k) {
                continue;
            }
            let mut burn = None;
            if let Motion::Burn { half } = p.motion {
                if m.x >= 1.0 {
                    continue;
                }
                if m.lit {
                    let far = far_corner(half, m.at);
                    let r = m.x * far;
                    let from = iso.point(m.at.extend(0.0));
                    burn = Some((from, r));
                    // Flames stand along the edge of the hole.
                    let mut heart = Vec3::ZERO;
                    let mut n = 0.0;
                    // Its light comes up with the fire, and goes with the last of it.
                    let caught = smooth(m.x * 10.0);
                    for i in 0..26 {
                        let a = i as f32 * 2.399 + (time * 1.7 + i as f32).sin() * 0.05;
                        let q = m.at + Vec2::from_angle(a) * (r + 0.05);
                        if q.abs().cmple(half).all() {
                            let at = iso.point(q.extend(0.02));
                            let size = 0.22 + 0.16 * (i as f32 * 1.37).fract();
                            f.fx.push((p.area, at, Fx::Flame { size, big: 1.0, seed: i as f32 * 0.73, bright: 0.9 }));
                            f.fx.push((p.area, at, Fx::Glow { size: size * 4.0, color: Vec3::new(1.0, 0.42, 0.12) * 0.05, floor: None }));
                            // Each counts for less as it runs out of cloth.
                            let left = ((half - q.abs()).min_element() / 0.25).min(1.0);
                            heart += at * left;
                            n += left;
                        }
                    }
                    if n > 0.0 {
                        let c = Vec3::new(1.0, 0.46, 0.15) * ((n / 3.0).min(1.0) * 3.0 + n * 0.45) * caught;
                        f.lights.push(DynLight { area: p.area, pos: heart / n + iso.dir(Vec3::Z) * 0.45, color: c * wobble(time, 3.1), steady: Vec3::ZERO, radius: 15.0, shadow: false, shade: false });
                    }
                }
            }
            f.things.push(Thing { area: p.area, iso, mesh: p.mesh, burn, cast: None });
        }
        for (area, a) in world.areas.iter().enumerate() {
            for (i, k) in a.groves.iter().enumerate().filter_map(|(i, g)| Some((i, g.on?))) {
                let there = world.parts[k].motion != Motion::Here || sim.parts[k].x >= 0.5;
                let (a, b) = (&sim.prev_poses[k], &sim.poses[k]);
                f.borne.push((area, i, there.then(|| Iso::new(a.p.lerp(b.p, t), a.q.slerp(b.q, t)))));
            }
        }
        for (d, w) in world.wicks.iter().zip(&sim.wicks) {
            if let (Some((mesh, iso)), false) = (d.mesh, w.spent) {
                f.things.push(Thing { area: d.area, iso, mesh, burn: None, cast: None });
            }
        }
        for (i, w) in sim.wicks.iter().enumerate() {
            if !w.lit {
                continue;
            }
            let d = &world.wicks[i];
            if d.part.is_some_and(|k| sim.nowhere(k)) {
                continue;
            }
            let (area, pos) = match (d.body, d.part) {
                (Some(b), _) => (sim.bodies[b].area, mix(b).point(d.pos)),
                (_, Some(k)) => (d.area, sim.prev_poses[k].point(d.pos).lerp(sim.poses[k].point(d.pos), t)),
                _ => (d.area, d.pos),
            };
            let (color, radius, size) = d.fuel.light();
            let seed = (i as f32 * 0.618).fract() * 10.0;
            let grow = (w.age * 1.6).min(1.0) * if d.fuel == Fuel::Cord { 1.0 - (w.age / d.fuel.life() - 0.7).max(0.0) * 2.0 } else { 1.0 };
            let k = wobble(time, seed) * grow;
            f.lights.push(DynLight { area, pos: pos + Vec3::Y * size * if d.fuel == Fuel::Brazier { 0.95 } else { 0.55 }, color: color * k, steady: color, radius, shadow: d.shadow, shade: d.fuel == Fuel::Shaded });
            let big = if matches!(d.fuel, Fuel::Candle | Fuel::Taper | Fuel::Lamp | Fuel::Shaded | Fuel::Vigil) { 0.0 } else { 1.0 };
            // A big halo would be cut in a line by the floor it stands on.
            let floor = (d.fuel == Fuel::Brazier).then(|| world.areas[area].bvh.ray_if(pos, Vec3::NEG_Y, 4.0, true, |t, r| t.n.y > 0.9 && r > 0.5)).flatten().map(|h| pos.y - h.0);
            f.fx.push((area, pos, Fx::Flame { size: size * (0.4 + 0.6 * grow), big, seed, bright: 1.0 }));
            f.fx.push((area, pos + Vec3::Y * size * 0.6, Fx::Glow { size: size * 6.0 + 0.08, color: color * 0.030 * k, floor }));
        }
        for (area, a) in world.areas.iter().enumerate() {
            for (n, s) in a.steam.iter().enumerate() {
                if (s.when.is_empty() || sim.flags.contains(s.when)) && (s.until.is_empty() || !sim.flags.contains(s.until)) {
                    for i in 0..9 {
                        // Each wisp starts low and close, and thins as it climbs.
                        let life = (time * 0.32 + i as f32 / 9.0 + n as f32 * 0.37).fract();
                        let turn = i as f32 * 2.4 + time * 0.35;
                        let r = s.size * (0.30 + 1.0 * life);
                        let at = s.pos + Vec3::new(turn.sin() * r * 0.6, s.size * 4.2 * life, (turn * 1.3).cos() * r * 0.5);
                        let k = (life * 6.0).min(1.0) * (1.0 - life).powi(2);
                        f.fx.push((area, at, Fx::Glow { size: s.size * (0.55 + 1.5 * life), color: Vec3::new(1.0, 0.70, 0.42) * 0.50 * k, floor: None }));
                    }
                }
            }
            for b in &a.beacons {
                if b.flag.is_empty() || sim.flags.contains(b.flag) {
                    let k = 0.85 + 0.15 * (time * 0.9).sin() * (time * 0.37).cos();
                    f.fx.push((area, b.pos, Fx::Glow { size: b.size, color: b.color * k, floor: None }));
                    if b.reach > 0.0 {
                        f.lights.push(DynLight { area, pos: b.pos, color: b.color * k * 8.0, steady: b.color * 8.0, radius: b.reach, shadow: false, shade: false });
                    }
                }
            }
        }
        let same = sim.beams.len() == sim.prev_beams.len();
        for (i, b) in sim.beams.iter().enumerate() {
            let mut b = *b;
            if let Some(was) = sim.prev_beams.get(i).filter(|w| same && w.area == b.area && w.a.distance(b.a) < 0.5) {
                (b.a, b.b) = (was.a.lerp(b.a, t), was.b.lerp(b.b, t));
            }
            // These rooms are dim and eyes wide open in them: more than this is a white bar.
            f.fx.push((b.area, b.a, Fx::Beam { to: b.b, width: 0.16, color: Vec3::new(1.0, 0.80, 0.48) * 0.17 }));
            f.fx.push((b.area, b.b, Fx::Glow { size: 0.55, color: Vec3::new(1.0, 0.76, 0.42) * 0.10, floor: None }));
            // What it adds of its own beside a polished mirror has to be small, or the mirror burns.
            f.lights.push(DynLight { area: b.area, pos: b.b - (b.b - b.a).normalize_or(Vec3::Y) * 0.25, color: Vec3::new(1.0, 0.78, 0.46) * 0.6, steady: Vec3::new(1.0, 0.78, 0.46) * 1.6, radius: 7.0, shadow: false, shade: false });
        }
        if let Some(l) = &sim.wisp {
            // Between ticks it goes on the way it was going.
            let pos = l.pos - l.vel * (1.0 - t) / 60.0;
            let c = Vec3::new(1.0, 0.80, 0.52) * (l.age * 2.0).min(1.0);
            f.lights.push(DynLight { area: l.area, pos, color: c * 3.0 * wobble(time * 0.5, 1.7), steady: c * 1.4, radius: 12.0, shadow: true, shade: false });
            f.fx.push((l.area, pos, Fx::Ember { size: 0.045 }));
            f.fx.push((l.area, pos, Fx::Glow { size: 0.36, color: c * 0.16, floor: None }));
        }
        for q in &sim.pulses {
            f.pulse = Some((q.area, q.pos, q.r + 17.0 * t / 60.0, (1.0 - q.r / EARSHOT).powf(1.3)));
        }
        for (&(area, i), &age) in &sim.shown {
            f.sung.push((area, i, (age * 1.6).min(1.0) * ((SHOWN - age) / 3.0).min(1.0)));
        }
        let blue = ANSWERS[1];
        let hold = |i: usize, k: f32, f: &mut Frame| {
            let r = world.bodies[i].half.max_element();
            f.fx.push((sim.bodies[i].area, mix(i).p, Fx::Glow { size: r * 2.2 + 0.12, color: blue * k, floor: None }));
        };
        match (sim.held, sim.mind, sim.aimed) {
            (Some((i, _)), Some(_), _) => hold(i, 0.11, &mut f),
            (None, _, Aim::Body(i)) => hold(i, 0.035, &mut f),
            (None, _, Aim::Part(k)) if sim.stopped(k).is_some() => {
                if let Some(h) = sim.aim().1 {
                    f.fx.push((world.parts[k].area, h.pos - sim.player.look() * 0.06, Fx::Glow { size: 0.34 + h.dist * 0.035, color: blue * 0.13, floor: None }));
                }
            }
            (_, _, Aim::Rose(Some(i))) => {
                // The plate that would answer shows that it has noticed.
                let (r, at) = (&world.roses[i], sim.rose(i));
                f.fx.push((r.area, at.point(Vec3::Z * 0.06), Fx::Glow { size: r.r * 2.1, color: Vec3::new(1.0, 0.72, 0.34) * 0.10, floor: None }));
            }
            _ => {}
        }
        if let Some(age) = sim.sensed {
            // What each thing would answer to, by colour.
            let k = (age * 3.0).min(1.0) * ((6.0 - age) / 1.5).min(1.0);
            let me = sim.player.eye();
            let area = sim.player.area;
            let mut mark = |a: usize, p: Vec3, art: Art, much: f32| {
                let d = p.distance(me);
                if a == area && d < 22.0 && age * 16.0 > d {
                    let (size, c) = (0.20 + d * 0.022, ANSWERS[art as usize] * k * 0.5 * much);
                    let mut glow = |size: f32, color: Vec3| f.fx.push((a, p, Fx::Glow { size, color, floor: None }));
                    // Each has a manner of its own too, for those who cannot tell the colours.
                    match art {
                        Art::Ignis => glow(size * (0.85 + 0.15 * wobble(age * 1.6, p.x + p.z)), c * (0.5 + 5.0 * (wobble(age * 1.4, p.x - p.z) - 0.9)).clamp(0.2, 1.4)),
                        Art::Manus => glow(size, c),
                        Art::Vox => {
                            // It swells and sinks, as a note held for a long time does.
                            let swell = 0.5 + 0.5 * (age * std::f32::consts::TAU / 1.2).sin();
                            glow(size * (0.65 + 0.65 * swell), c * (1.15 - 0.35 * swell));
                        }
                        Art::Gravitas => {
                            glow(size * 0.7, c);
                            let up = Vec3::Y * size * 1.5;
                            f.fx.push((a, p - up, Fx::Beam { to: p + up, width: 0.012 + d * 0.0015, color: c * 1.2 }));
                        }
                    }
                }
            };
            for (i, w) in sim.wicks.iter().enumerate().filter(|w| !w.1.lit && !w.1.spent) {
                if world.wicks[i].fuel != Fuel::Cord || i % 4 == 0 {
                    let (a, p) = sim.wick_pos(i);
                    mark(a, p, Art::Ignis, 0.7 + 0.3 * w.heat);
                }
            }
            for (i, b) in sim.bodies.iter().enumerate().filter(|b| sim.penned(b.0).is_none()) {
                mark(b.area, mix(i).p, Art::Manus, 1.0);
            }
            // Bells that have still to be rung, just under the lip, where the
            // bell itself is not in the way.
            for n in world.nodes.iter().filter(|n| !n.ring.is_empty() && !sim.flags.contains(n.ring) && (n.when.is_empty() || sim.flags.contains(n.when))) {
                let lip = world.meshes[n.mesh].verts.iter().map(|v| v.p().y).fold(0.0, f32::min);
                mark(n.area, n.pose.point(Vec3::Y * (lip - 0.06)), Art::Manus, 1.0);
            }
            for (k, p) in world.parts.iter().enumerate() {
                match p.by {
                    Drive::Hand => mark(p.area, sim.poses[k].p, Art::Manus, 1.0),
                    Drive::Heat if !sim.parts[k].lit => mark(p.area, sim.poses[k].p, Art::Ignis, 1.0),
                    _ => {}
                }
            }
            for s in world.stopped.iter().filter(|s| s.until.is_empty() || !sim.flags.contains(s.until)) {
                if let Some(&k) = s.parts.iter().find(|&&k| !sim.nowhere(k)) {
                    let p = &world.parts[k];
                    let (lo, hi) = world.meshes[p.hull.unwrap_or(p.mesh)].bounds();
                    mark(p.area, sim.poses[k].point((lo + hi) * 0.5), Art::Manus, 1.0);
                }
            }
            for q in world.tuned.iter().filter(|q| sim.listens(q)) {
                mark(q.area, q.pos, Art::Vox, 1.0);
            }
            for q in &world.echoes {
                mark(q.area, q.pos, Art::Vox, 0.7);
            }
            for (i, r) in world.roses.iter().enumerate() {
                mark(r.area, sim.rose(i).point(Vec3::Z * 0.05), Art::Gravitas, 1.0);
            }
        }
        if let Some((area, a, b, age)) = sim.line {
            // A plumb line, drawn tight, and then not there.
            let k = (1.0 - age / 0.7).powi(2);
            let c = Vec3::new(1.0, 0.80, 0.46);
            f.fx.push((area, a, Fx::Beam { to: b, width: 0.03, color: c * 0.9 * k }));
            f.fx.push((area, b, Fx::Glow { size: 1.5, color: c * 0.35 * k, floor: None }));
        }
        for e in &sim.embers {
            let pos = e.pos - e.vel * (1.0 - t) / 60.0;
            f.lights.push(DynLight { area: e.area, pos, color: Vec3::new(1.0, 0.5, 0.18) * 2.2, steady: Vec3::ZERO, radius: 8.0, shadow: false, shade: false });
            f.fx.push((e.area, pos, Fx::Ember { size: 0.05 }));
            f.fx.push((e.area, pos, Fx::Glow { size: 0.45, color: Vec3::new(1.0, 0.42, 0.12) * 0.12, floor: None }));
        }
        f
    }
}
