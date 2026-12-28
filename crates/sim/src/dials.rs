//! Sundials, and gardens that believe them.
//!
//! A dial says whatever hour its shadow lies on. The shadow points away from
//! the nearest light, and when nobody brings one it lies where the sun has
//! left it. The sky over the place, and whatever is driven by the hour, follow.

use crate::level::*;
use crate::sim::{Sim, DT};
use crate::works::Moving;
use glam::{Vec2, Vec3};

#[derive(Clone, Debug)]
pub struct Dial {
    pub id: &'static str,
    pub area: usize,
    /// Middle of its plate. The shadow lies along -z at noon, and goes round
    /// from there with the hands of a clock, a whole turn to the day.
    pub pose: Iso,
    /// How near a flame has to be to be believed.
    pub reach: f32,
    /// Without this flag it has no blade, and no hour. (It has, if empty.)
    pub blade: &'static str,
    /// The hour it goes back to: the last of these whose flag is set, an empty
    /// one being always set.
    pub rest: &'static [(&'static str, f32)],
    /// Hours it can go through in a second.
    pub pace: f32,
    /// Once this is set (never, if empty) no flame is believed any more: there
    /// is an evening, and it goes by that.
    pub deaf: &'static str,
}

/// Set while a dial says something from one hour up to another, and not
/// otherwise. It may go round past midnight.
#[derive(Clone, Copy, Debug)]
pub struct Span {
    pub dial: &'static str,
    pub from: f32,
    pub to: f32,
    pub flag: &'static str,
}

/// What a dial says.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Hour {
    pub now: f32,
    /// Where it is going.
    pub to: f32,
    /// 0 where nothing has an hour, 1 where everything does.
    pub life: f32,
    /// By a flame, and not only by the sun.
    pub told: bool,
}

/// The shorter way round from one hour to another: -12..12.
pub fn gap(from: f32, to: f32) -> f32 {
    (to - from + 12.0).rem_euclid(24.0) - 12.0
}

pub fn within(h: f32, from: f32, to: f32) -> bool {
    if from <= to { h >= from && h < to } else { h >= from || h < to }
}

/// Read off a table of hours and values, in order, that goes round.
pub fn read(table: &[(f32, f32)], h: f32) -> f32 {
    debug_assert!(table.windows(2).all(|t| t[0].0 < t[1].0), "a table of hours goes by the clock");
    let n = table.len();
    if n == 0 {
        return 0.0;
    }
    let i = table.iter().rposition(|t| t.0 <= h).unwrap_or(n - 1);
    let (a, b) = (table[i], table[(i + 1) % n]);
    let long = (b.0 - a.0).rem_euclid(24.0);
    if long < 1e-4 { a.1 } else { a.1 + (b.1 - a.1) * ((h - a.0).rem_euclid(24.0) / long).min(1.0) }
}

impl Dial {
    /// Where a light has to stand for the shadow to lie on this hour: the way
    /// to it from the dial, flat.
    pub fn way(&self, hour: f32) -> Vec3 {
        let a = (hour - 12.0) * std::f32::consts::PI / 12.0;
        self.pose.dir(-Vec3::new(a.sin(), 0.0, -a.cos()))
    }
    /// And the hour, with the light that way.
    pub fn hour(&self, way: Vec3) -> f32 {
        let s = -self.pose.inv().dir(way);
        (12.0 + s.x.atan2(-s.z) * 12.0 / std::f32::consts::PI).rem_euclid(24.0)
    }
    fn at_rest(&self, sim: &Sim) -> f32 {
        self.rest.iter().rev().find(|r| r.0.is_empty() || sim.flags.contains(r.0)).map_or(16.0, |r| r.1)
    }
}

impl Sim {
    pub fn hours_of(w: &crate::world::World) -> Vec<Hour> {
        w.dials
            .iter()
            .map(|d| {
                let h = d.rest.first().map_or(16.0, |r| r.1);
                Hour { now: h, to: h, life: d.blade.is_empty() as u8 as f32, told: false }
            })
            .collect()
    }

    /// The hour at a place, if it has one.
    pub fn hour_at(&self, area: usize) -> Option<Hour> {
        let (id, _) = self.world.areas[area].day?;
        self.world.dials.iter().position(|d| d.id == id).map(|i| self.hours[i])
    }

    /// How much of the time there is any in a place: all of it, where nobody
    /// has a dial to say otherwise.
    pub fn life_in(&self, area: usize) -> f32 {
        self.hour_at(area).map_or(1.0, |h| h.life)
    }

    pub fn hour_of(&self, dial: &str) -> f32 {
        self.world.dials.iter().position(|d| d.id == dial).map_or(16.0, |i| self.hours[i].now)
    }

    /// The nearest light a dial can see, as the way to it.
    pub(crate) fn light_on(&self, d: &Dial) -> Option<Vec3> {
        let top = d.pose.point(Vec3::Y * 0.16);
        let mut best: Option<(f32, Vec3)> = None;
        let mut offer = |p: Vec3, far: f32, on: Option<usize>| {
            let flat = (p - top).with_y(0.0);
            if far < d.reach && flat.length() > 0.10 && best.is_none_or(|b| far < b.0) {
                let l = p.distance(top);
                // Not through a wall. The dial itself is not in its own light,
                // however low down the light is, and no more is a lamp that
                // hangs from something that moves.
                let (way, mut from, end) = ((top - p) / l, 0.0, l - 0.54);
                let own = on.map(|k| crate::works::PART + k as u32);
                let clear = loop {
                    match self.cast(d.area, p + way * from, way, end - from, false) {
                        Some(h) if Some(h.body) == own => from += h.dist + 1e-3,
                        h => break h.is_none(),
                    }
                    if from >= end {
                        break true;
                    }
                };
                if clear {
                    best = Some((far, flat));
                }
            }
        };
        if let Some(l) = self.wisp.filter(|l| l.area == d.area) {
            offer(l.pos, l.pos.distance(top), None);
        }
        for i in 0..self.wicks.len() {
            if self.wicks[i].lit {
                let (a, p) = self.wick_pos(i);
                if a == d.area {
                    offer(p, p.distance(top), self.world.wicks[i].part);
                }
            }
        }
        for b in self.beams.iter().filter(|b| b.area == d.area) {
            let along = b.b - b.a;
            let t = ((top - b.a).dot(along) / along.length_squared().max(1e-6)).clamp(0.0, 1.0);
            // As good as a lamp two paces off, wherever it comes from.
            if (b.a + along * t).distance(top) < 0.45 {
                let way = (-along).with_y(0.0);
                if best.is_none_or(|b| 2.0 < b.0) && way.length() > 0.01 {
                    best = Some((2.0, way));
                }
            }
        }
        best.map(|b| b.1)
    }

    pub(crate) fn tell(&mut self) {
        let w = self.world.clone();
        self.prev_hours.clone_from(&self.hours);
        for (i, d) in w.dials.iter().enumerate() {
            let alive = d.blade.is_empty() || self.flags.contains(d.blade);
            let way = if alive && (d.deaf.is_empty() || !self.flags.contains(d.deaf)) { self.light_on(d) } else { None };
            let rest = d.at_rest(self);
            let h = &mut self.hours[i];
            h.life += (alive as u8 as f32 - h.life).clamp(-0.6 * DT, 0.6 * DT);
            let to = way.map_or(rest, |v| d.hour(v));
            // A flame is never quite still, and the sun had better be.
            if way.is_none() || !h.told || gap(h.to, to).abs() > 0.22 {
                h.to = to;
            }
            h.told = way.is_some();
            let step = d.pace * DT;
            h.now = (h.now + gap(h.now, h.to).clamp(-step, step)).rem_euclid(24.0);
        }
        self.mark_hours();
    }

    /// What is so at these hours, and what is not.
    pub(crate) fn mark_hours(&mut self) {
        let w = self.world.clone();
        for s in &w.spans {
            let Some(i) = w.dials.iter().position(|d| d.id == s.dial) else { continue };
            if self.hours[i].life > 0.5 && within(self.hours[i].now, s.from, s.to) {
                self.flags.insert(s.flag.into());
            } else {
                self.flags.remove(s.flag);
            }
        }
    }

    /// Where the hour would put a part.
    pub(crate) fn by_the_hour(&self, dial: &str, table: &[(f32, f32)], m: &Moving) -> f32 {
        match self.world.dials.iter().position(|d| d.id == dial) {
            Some(i) if self.hours[i].life > 0.5 || m.x == 0.0 && m.to == 0.0 => read(table, self.hours[i].now),
            _ => m.to,
        }
    }

    /// Have it be this hour now, and everything that goes by it where it would be.
    /// For looking at, and for tests.
    pub fn set_hour(&mut self, dial: &str, hour: f32) {
        let w = self.world.clone();
        let Some(i) = w.dials.iter().position(|d| d.id == dial) else { return };
        self.hours[i] = Hour { now: hour, to: hour, life: 1.0, told: true };
        self.prev_hours[i] = self.hours[i];
        self.mark_hours();
        for (k, p) in w.parts.iter().enumerate() {
            match p.by {
                Drive::Hours(d, table) if d == dial => self.put_part(k, read(table, hour)),
                Drive::Shadow(d) if d == dial => self.put_part(k, hour),
                Drive::Flag(f) if w.spans.iter().any(|s| s.dial == dial && s.flag == f) => self.put_part(k, self.flags.contains(f) as u8 as f32),
                Drive::Any(fs) if w.spans.iter().any(|s| s.dial == dial && fs.contains(&s.flag)) => {
                    self.put_part(k, fs.iter().any(|f| self.flags.contains(*f)) as u8 as f32);
                }
                Drive::While(a, b) if w.spans.iter().any(|s| s.dial == dial && (s.flag == a || s.flag == b)) => {
                    let on = (a.is_empty() || self.flags.contains(a)) && (b.is_empty() || !self.flags.contains(b));
                    self.put_part(k, on as u8 as f32);
                }
                _ => {}
            }
        }
    }

    /// The sky over a place `t` of the way from the last tick to this one, and
    /// the hour it is there. None where it never changes.
    pub fn sky_at(&self, area: usize, t: f32) -> Option<(f32, Env)> {
        let (id, day) = self.world.areas[area].day?;
        let i = self.world.dials.iter().position(|d| d.id == id)?;
        let (a, b) = (&self.prev_hours[i], &self.hours[i]);
        let h = (a.now + gap(a.now, b.now) * t).rem_euclid(24.0);
        let life = a.life + (b.life - a.life) * t;
        let e = day(h);
        Some((h, if life >= 1.0 { e } else { Env::mix(&day(-1.0), &e, life * life * (3.0 - 2.0 * life)) }))
    }
}

impl Env {
    /// Part of the way from one sky to another. The sun does not cross the
    /// ground on the way.
    pub fn mix(a: &Env, b: &Env, t: f32) -> Env {
        let v = |a: Vec3, b: Vec3| a.lerp(b, t);
        let f = |a: f32, b: f32| a + (b - a) * t;
        let near = if t < 0.5 { a } else { b };
        Env {
            sun_dir: v(a.sun_dir, b.sun_dir).normalize_or(near.sun_dir),
            sun: v(a.sun, b.sun),
            sky: near.sky,
            zenith: v(a.zenith, b.zenith),
            horizon: v(a.horizon, b.horizon),
            glow: v(a.glow, b.glow),
            ground: v(a.ground, b.ground),
            cloud_lit: v(a.cloud_lit, b.cloud_lit),
            cloud_dark: v(a.cloud_dark, b.cloud_dark),
            cloud_cover: f(a.cloud_cover, b.cloud_cover),
            ambient_up: v(a.ambient_up, b.ambient_up),
            ambient_down: v(a.ambient_down, b.ambient_down),
            mist: v(a.mist, b.mist),
            mist_density: f(a.mist_density, b.mist_density),
            mist_height: f(a.mist_height, b.mist_height),
            mist_base: f(a.mist_base, b.mist_base),
            air: f(a.air, b.air),
            air_pow: f(a.air_pow, b.air_pow),
            shafts: f(a.shafts, b.shafts),
            shaft_range: f(a.shaft_range, b.shaft_range),
            exposure: f(a.exposure, b.exposure),
            shadow_range: near.shadow_range,
            wind: f(a.wind, b.wind),
            water: f(a.water, b.water),
            echo: f(a.echo, b.echo),
            weather: f(a.weather, b.weather),
            motes: f(a.motes, b.motes),
            stars: near.stars,
            night: f(a.night, b.night),
            sea: near.sea,
            under: near.under,
        }
    }
}

/// How far round a flat vector points, for putting numbers round a plate.
pub fn round(hour: f32) -> Vec2 {
    let a = (hour - 12.0) * std::f32::consts::PI / 12.0;
    Vec2::new(a.sin(), -a.cos())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_light_on_one_side_puts_the_shadow_on_the_other() {
        let d = Dial { id: "d", area: 0, pose: Iso::yaw(Vec3::ZERO, 0.7), reach: 3.0, blade: "", rest: &[("", 16.0)], pace: 3.0, deaf: "" };
        for h in 0..48 {
            let h = h as f32 * 0.5;
            assert!(gap(d.hour(d.way(h)), h).abs() < 1e-3, "{h}: {}", d.hour(d.way(h)));
        }
        let d = Dial { pose: Iso::ID, ..d };
        // Noon's shadow lies to the north, so the light is in the south.
        assert!(d.way(12.0).z > 0.99 && d.way(18.0).x < -0.99);
    }

    #[test]
    fn hours_go_round() {
        assert_eq!(gap(23.0, 1.0), 2.0);
        assert_eq!(gap(1.0, 23.0), -2.0);
        assert!(within(23.5, 21.0, 4.0) && within(3.0, 21.0, 4.0) && !within(12.0, 21.0, 4.0));
        let t = [(5.0, 1.0), (17.0, 0.0), (20.0, 0.0)];
        assert!((read(&t, 11.0) - 0.5).abs() < 1e-5);
        assert!((read(&t, 0.5) - 0.5).abs() < 1e-5, "{}", read(&t, 0.5));
        assert!((read(&t, 19.0)).abs() < 1e-5);
    }
}
