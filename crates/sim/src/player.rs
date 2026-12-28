//! The traveller: a solid body with its own idea of which way is up.

use crate::bvh::{sweep_ball, Tri};
use crate::geo::Mat;
use crate::level::Iso;
use crate::world::World;
use glam::{Quat, Vec2, Vec3};

pub const RADIUS: f32 = 0.32;
pub const STAND: f32 = 1.78;
pub const CROUCH: f32 = 1.12;
pub const STEP: f32 = 0.44;
const PROBE: f32 = 0.17;
const GRAVITY: f32 = 12.5;
/// Seconds the view takes to come round when "up" changes by a quarter turn.
/// More of a turn takes longer, so that it never becomes a spin.
const TIPPING: f32 = 0.62;
/// How quickly the eye makes up what a step has cost it, per second.
const CATCH_UP: f32 = 21.0;
/// Steeper than this (cosine) and you slide.
pub const WALKABLE: f32 = 0.66;

#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Input {
    /// x: right, y: forward.
    pub mv: Vec2,
    /// Change of heading and pitch this tick, radians.
    pub look: Vec2,
    pub jump: bool,
    pub sprint: bool,
    pub crouch: bool,
    pub use_: bool,
    pub cast: bool,
    /// A discipline's second use; throws what is carried in the hands.
    pub throw: bool,
    /// Choose a discipline: 1 to 4, or 0 for no change.
    pub pick: u8,
    /// Notches of the wheel.
    pub wheel: i8,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Player {
    pub area: usize,
    /// Soles of the feet.
    pub pos: Vec3,
    /// Turns the traveller's own axes into the world's: y is their up.
    pub frame: Quat,
    pub yaw: f32,
    pub pitch: f32,
    pub vel: Vec3,
    pub grounded: bool,
    pub crouch: f32,
    /// How fast the knees are bending.
    #[serde(default)]
    pub crouch_v: f32,
    /// Eye height still to be caught up after a step, and how fast it is coming.
    pub ease: f32,
    #[serde(default)]
    pub ease_v: f32,
    /// Where the eye still is, and which way it is still turned, after "up"
    /// changed all at once: for the camera only. It catches up as `tip` goes
    /// from 0 to 1.
    pub sway: Quat,
    #[serde(default)]
    pub lag: Vec3,
    #[serde(default)]
    pub tip: f32,
    /// Seconds that takes, this time.
    #[serde(default = "tipping")]
    pub turn: f32,
    pub stride: f32,
    pub ground: u8,
    /// The loose thing or moving part underfoot, or `u32::MAX`.
    #[serde(skip, default = "nothing")]
    pub on: u32,
    /// Has let go of a plumb plate and not yet stepped off it, so that the
    /// slate underfoot does not have them back.
    #[serde(default)]
    pub loose: bool,
}

fn nothing() -> u32 {
    u32::MAX
}

fn tipping() -> f32 {
    TIPPING
}

pub struct Moved {
    pub landed: Option<f32>,
    pub step: bool,
    pub jumped: bool,
    pub crossed: Option<Iso>,
    /// Bodies leaned on: index, direction.
    pub pushed: Vec<(u32, Vec3)>,
}

impl Player {
    pub fn new(area: usize, at: Iso) -> Player {
        let f = at.q * Vec3::NEG_Z;
        Player {
            area,
            pos: at.p,
            frame: Quat::IDENTITY,
            yaw: (-f.x).atan2(-f.z),
            pitch: 0.0,
            vel: Vec3::ZERO,
            grounded: true,
            crouch: 0.0,
            crouch_v: 0.0,
            ease: 0.0,
            ease_v: 0.0,
            sway: Quat::IDENTITY,
            lag: Vec3::ZERO,
            tip: 1.0,
            turn: TIPPING,
            stride: 0.0,
            ground: Mat::Earth as u8,
            on: u32::MAX,
            loose: false,
        }
    }
    pub fn up(&self) -> Vec3 {
        self.frame * Vec3::Y
    }
    pub fn heading(&self) -> Vec3 {
        self.frame * (Quat::from_rotation_y(self.yaw) * Vec3::NEG_Z)
    }
    pub fn look_rot(&self) -> Quat {
        self.frame * Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(self.pitch)
    }
    pub fn look(&self) -> Vec3 {
        self.look_rot() * Vec3::NEG_Z
    }
    pub fn height(&self) -> f32 {
        STAND + (CROUCH - STAND) * self.crouch
    }
    /// How far the eyes are above the feet.
    pub fn eye_height(&self) -> f32 {
        self.height() - 0.14 + self.ease
    }
    /// Bend the knees or straighten them: starting and stopping gently, and just
    /// as gently if the traveller thinks better of it half-way.
    fn bend(&mut self, want: f32, dt: f32) {
        const PUSH: f32 = 100.0;
        let far = want - self.crouch;
        // As fast as can still be stopped in time.
        let v = far.signum() * ((2.0 * PUSH * far.abs() + (0.5 * PUSH * dt).powi(2)).sqrt() - 0.5 * PUSH * dt);
        self.crouch_v += (v - self.crouch_v).clamp(-PUSH * dt, PUSH * dt);
        let to = self.crouch + self.crouch_v * dt;
        let there = (want - to) * far <= 1e-6 && self.crouch_v * far >= 0.0;
        self.crouch = if there { want } else { to.clamp(0.0, 1.0) };
        if there || self.crouch != to {
            self.crouch_v = 0.0;
        }
    }
    pub fn eye(&self) -> Vec3 {
        self.pos + self.up() * self.eye_height()
    }
    /// All of it numbers, and a frame that is a turn and nothing else.
    pub fn sound(&self) -> bool {
        let v = [self.yaw, self.pitch, self.crouch, self.crouch_v, self.ease, self.ease_v, self.tip, self.turn, self.stride];
        self.pos.is_finite() && self.vel.is_finite() && self.lag.is_finite() && self.frame.is_normalized() && self.sway.is_normalized() && v.iter().all(|x| x.is_finite())
    }

    /// Carry everything about the traveller through a doorway.
    pub fn transform(&mut self, xf: &Iso, area: usize) {
        self.pos = xf.point(self.pos);
        self.vel = xf.dir(self.vel);
        self.frame = (xf.q * self.frame).normalize();
        self.sway = (xf.q * self.sway * xf.q.inverse()).normalize();
        self.lag = xf.dir(self.lag);
        self.area = area;
        // Doorways between upright places leave a pure turn about y in the
        // frame; fold it into the heading so it never builds up.
        if self.up().dot(Vec3::Y) > 0.99999 {
            let f = self.heading();
            self.frame = Quat::IDENTITY;
            self.yaw = (-f.x).atan2(-f.z);
        }
    }

    /// Lean "up" a little way over. The heading is kept as nearly as possible.
    fn lean(&mut self, up: Vec3) {
        let turn = Quat::from_rotation_arc(self.up(), up);
        self.frame = (turn * self.frame).normalize();
    }

    /// How much of the last change of "up" the camera has yet to make: which
    /// way it is turned, and how far off it is.
    pub fn behind(&self) -> (Quat, Vec3) {
        let t = self.tip.clamp(0.0, 1.0);
        let k = t * t * (3.0 - 2.0 * t);
        (self.sway.slerp(Quat::IDENTITY, k), self.lag * (1.0 - k))
    }

    /// Change which way is up, all at once, turning about the middle of the
    /// body. The gaze stays on what it was on, as nearly as a neck allows.
    /// Says no, and does nothing, if there is not the room to stand that way.
    pub fn upend(&mut self, up: Vec3, tris: &[Tri]) -> bool {
        let old = self.up();
        let long = self.height();
        let mid = self.pos + old * (long * 0.5);
        // Room above and below the middle, that way up.
        let r = RADIUS * 0.94;
        let need = long * 0.5 - RADIUS;
        let clear = |d: Vec3| sweep_ball(tris, mid, d, long, r).map_or(long, |h| h.0);
        let (above, below) = (clear(up), clear(-up));
        if above + below < need * 2.0 {
            return false;
        }
        let off = (need - below).max(0.0) - (need - above).max(0.0);
        let (eye, rot) = (self.eye(), self.look_rot());
        let (q, l) = self.behind();
        let (was, at) = ((q * rot).normalize(), eye + l);
        let gaze = rot * Vec3::NEG_Z;
        // The new heading: along the gaze if that is not straight up or down,
        // and otherwise wherever tipping the old one over would leave it.
        let flat = gaze - up * gaze.dot(up);
        let axis = old.cross(up).normalize_or(self.heading());
        let tipped = Quat::from_axis_angle(axis, old.angle_between(up)) * self.heading();
        let tipped = tipped - up * tipped.dot(up);
        let k = ((flat.length() - 0.15) / 0.35).clamp(0.0, 1.0);
        let ahead = (tipped.normalize_or_zero() * (1.0 - k) + flat.normalize_or_zero() * k).normalize_or(up.any_orthonormal_vector());
        self.frame = Quat::from_mat3(&glam::Mat3::from_cols(ahead.cross(up), up, -ahead)).normalize();
        self.yaw = 0.0;
        self.pitch = gaze.dot(up).clamp(-1.0, 1.0).asin().clamp(-0.62, 1.2);
        self.pos = mid + up * (off - long * 0.5);
        (self.ease, self.ease_v) = (0.0, 0.0);
        self.grounded = false;
        self.sway = (was * self.look_rot().inverse()).normalize();
        let round = 2.0 * self.sway.w.abs().min(1.0).acos();
        self.turn = (TIPPING * round / std::f32::consts::FRAC_PI_2).clamp(0.45, 0.95);
        self.lag = at - self.eye();
        self.tip = 0.0;
        true
    }

    pub fn tick(&mut self, w: &World, inp: &Input, extra: &[Tri], dt: f32) -> Moved {
        let mut out = Moved { landed: None, step: false, jumped: false, crossed: None, pushed: vec![] };
        self.yaw = (self.yaw + inp.look.x).rem_euclid(std::f32::consts::TAU);
        self.pitch = (self.pitch + inp.look.y).clamp(-1.55, 1.55);
        let up = self.up();

        // Near triangles, gathered once for the whole tick.
        let reach = RADIUS + 0.35 + self.vel.length() * dt * 1.5;
        let mid = self.pos + up * (STAND * 0.5);
        let half = up.abs() * (STAND * 0.5) + Vec3::splat(reach + STEP);
        let mut tris = Vec::with_capacity(64);
        w.gather(self.area, self.eye(), mid - half, mid + half, &mut tris);
        tris.extend_from_slice(extra);

        // Crouch, and only stand again when there is room.
        let want = if inp.crouch { 1.0 } else { 0.0 };
        if want < self.crouch || self.crouch_v < 0.0 {
            let top = self.pos + up * (self.height() - RADIUS);
            let need = (STAND - self.height()).max(0.0) + 0.02;
            if sweep_ball(&tris, top, up, need, RADIUS * 0.9).is_none() {
                self.bend(want, dt);
            } else {
                self.crouch_v = 0.0;
            }
        } else {
            self.bend(want, dt);
        }

        // Wanted velocity along the floor.
        let fwd = self.heading();
        let right = fwd.cross(up);
        let mv = inp.mv.clamp_length_max(1.0);
        let speed = if self.crouch > 0.5 {
            1.5
        } else if inp.sprint && mv.y > 0.1 {
            6.2
        } else {
            3.3
        };
        let wish = (fwd * mv.y + right * mv.x) * speed;
        let mut vu = self.vel.dot(up);
        let mut flat = self.vel - up * vu;
        let rate = if self.grounded { if mv.length_squared() > 0.0 { 11.0 } else { 13.0 } } else { 2.2 };
        if self.grounded || mv.length_squared() > 0.0 {
            flat += (wish - flat) * (1.0 - (-rate * dt).exp());
        }
        if self.grounded && inp.jump && self.crouch < 0.3 {
            vu = 5.0;
            self.grounded = false;
            out.jumped = true;
        }
        if self.grounded {
            vu = 0.0;
        } else {
            vu = (vu - GRAVITY * dt).max(-30.0);
        }
        self.vel = flat + up * vu;

        // Move in short steps so nothing thin is ever jumped over.
        let was_grounded = self.grounded;
        let fall = -vu;
        let (start, start_eye) = (self.pos, self.eye());
        let dist = self.vel.length() * dt;
        let n = (dist / 0.08).ceil().max(1.0);
        for _ in 0..n as usize {
            self.pos += self.vel * (dt / n);
            self.push_out(&tris, up, &mut out.pushed);
        }
        self.find_floor(&tris, up, was_grounded, start, dt);
        if !self.grounded {
            // Shouldered up by a corner, and maybe let down again: the eye does
            // not rattle. It is never left behind up in a ceiling.
            let shoved = (self.pos - start).dot(up) + fall * dt;
            if shoved > 0.02 {
                self.ease = (self.ease - shoved).max(-0.75);
            } else if shoved < -0.02 && self.ease < 0.0 {
                self.ease = (self.ease - shoved).min(0.0);
            }
        }
        if self.grounded && !was_grounded && fall > 1.5 {
            out.landed = Some(fall);
        }

        // Stride, for footsteps and head bob.
        if self.grounded {
            let v = self.vel - up * self.vel.dot(up);
            let before = self.stride;
            self.stride += v.length() * dt / if self.crouch > 0.5 { 1.0 } else if speed > 5.0 { 2.1 } else { 1.45 };
            out.step = before.floor() != self.stride.floor() && v.length() > 0.4;
        }
        // A step moves the feet at once. The eye sets off after them from the
        // speed it was going at, so that a stair is a slope and not a ratchet.
        let (e, v, k) = (self.ease, self.ease_v + CATCH_UP * self.ease, (-CATCH_UP * dt).exp());
        self.ease = (e + v * dt) * k;
        self.ease_v = (v - CATCH_UP * (e + v * dt)) * k;
        self.tip = (self.tip + dt / self.turn.max(0.1)).min(1.0);

        // Doorways are crossed by the eye, because that is what sees.
        let end_eye = self.eye();
        if let Some((_, i)) = w.first_crossing(self.area, start_eye, end_eye) {
            let p = &w.areas[self.area].portals[i];
            let (xf, to) = (p.xf, p.to_area);
            self.transform(&xf, to);
            out.crossed = Some(xf);
        }
        out
    }

    fn push_out(&mut self, tris: &[Tri], up: Vec3, pushed: &mut Vec<(u32, Vec3)>) {
        for _ in 0..5 {
            let lo = self.pos + up * (STEP + RADIUS);
            let hi = self.pos + up * (self.height() - RADIUS).max(STEP + RADIUS + 0.01);
            let mut worst = (0.0005, Vec3::ZERO, u32::MAX);
            for t in tris {
                let (s, q) = t.closest_segment(lo, hi);
                let d = s - q;
                let l = d.length();
                if l > RADIUS {
                    continue;
                }
                let side = t.n.dot((lo + hi) * 0.5 - t.a);
                // Pierced or touching: use the face, which points at open air.
                let (n, depth) = if l > 1e-4 && d.dot(t.n) > 0.0 {
                    (d / l, RADIUS - l)
                } else if l <= 1e-4 {
                    let sink = -t.n.dot(lo - t.a).min(t.n.dot(hi - t.a));
                    (t.n, RADIUS + sink.max(0.0))
                } else if side > 0.0 {
                    (d / l, RADIUS - l)
                } else {
                    continue;
                };
                if depth > worst.0 {
                    worst = (depth, n, t.body);
                }
            }
            if worst.1 == Vec3::ZERO {
                break;
            }
            let (depth, n, body) = worst;
            if body != u32::MAX {
                pushed.push((body, -n));
            }
            self.pos += n * depth.min(0.25);
            let into = self.vel.dot(n);
            if into < 0.0 {
                self.vel -= n * into;
            }
        }
    }

    fn find_floor(&mut self, tris: &[Tri], up: Vec3, was: bool, start: Vec3, dt: f32) {
        let rising = self.vel.dot(up) > 0.05;
        if rising {
            self.grounded = false;
            return;
        }
        let lift = STEP + PROBE;
        let reach = STEP + if was { 0.32 } else { 0.02 + (-self.vel.dot(up)).max(0.0) * dt };
        let from = self.pos + up * lift;
        self.grounded = false;
        // Prefer any walkable face touched at the nearest height; a stair's
        // edge belongs to both its tread and its riser.
        let Some((d, at, hit)) = sweep_ball(tris, from, -up, reach, PROBE) else { return };
        let mut best = *hit;
        for t in tris {
            if t.n.dot(up) > best.n.dot(up) && t.closest(at).distance_squared(at) < 4e-4 {
                best = *t;
            }
        }
        if best.n.dot(up) < WALKABLE {
            // Too steep: lean off it and slide.
            let n = (from - up * d - at).normalize_or(best.n);
            let foot = self.pos + up * PROBE;
            let gap = (foot - at).dot(n);
            if gap < PROBE {
                self.pos += n * (PROBE - gap).min(0.1);
                let into = self.vel.dot(n);
                if into < 0.0 {
                    self.vel -= n * into;
                }
            }
            return;
        }
        let floor = self.pos + up * (lift - d - PROBE);
        // From where the feet were, whatever has nudged them in between.
        let rise = (floor - start).dot(up);
        self.pos = floor;
        // Down on to it out of the air, the eye has come all the way with the
        // feet. Up on to it, off a jump, is a step like any other.
        if was || rise > 0.0 {
            self.ease = (self.ease - rise).clamp(-0.75, 0.5);
        }
        self.grounded = true;
        self.ground = best.mat;
        self.on = best.body;
        self.vel -= up * self.vel.dot(up);
        if !best.plumb {
            self.loose = false;
        } else if !self.loose {
            // This stone tells you which way is down.
            let turn = up.angle_between(best.n);
            if turn > 1e-3 {
                let t = (7.0 * dt / turn).min(1.0) * 0.35;
                let axis = up.cross(best.n).normalize_or(self.heading());
                let new = Quat::from_axis_angle(axis, turn * t) * up;
                self.lean(new);
                let u = self.up();
                self.vel -= u * self.vel.dot(u);
            }
        }
    }
}
