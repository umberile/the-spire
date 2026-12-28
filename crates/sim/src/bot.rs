//! A scripted player. It has a mouse and a keyboard like anyone else and no
//! other way to touch the world.

use crate::level::Art;
use crate::player::Input;
use crate::sim::{Event, Focus, Sim, PUT_BACK};
use glam::{Vec2, Vec3};

pub struct Bot {
    pub sim: Sim,
    pub seen: Vec<Event>,
    pub ticks: u32,
    pub sprint: bool,
    pub crouch: bool,
    /// Everything it has pressed, tick by tick.
    pub did: Vec<Input>,
    /// How long the ticks took in each area: how many, all of them, and the longest with where it was.
    pub took: Vec<(u32, f32, f32, Vec3)>,
}

type Res = Result<(), String>;

impl Bot {
    pub fn new(sim: Sim) -> Bot {
        Bot { sim, seen: vec![], ticks: 0, sprint: false, crouch: false, did: vec![], took: vec![] }
    }

    pub fn tick(&mut self, i: Input) {
        self.did.push(i);
        let (area, at, t) = (self.sim.player.area, self.sim.player.pos, std::time::Instant::now());
        self.sim.tick(&i);
        let ms = t.elapsed().as_secs_f32() * 1000.0;
        if self.took.len() <= area {
            self.took.resize(area + 1, Default::default());
        }
        let k = &mut self.took[area];
        (k.0, k.1) = (k.0 + 1, k.1 + ms);
        if ms > k.2 {
            (k.2, k.3) = (ms, at);
        }
        self.seen.append(&mut self.sim.events);
        self.ticks += 1;
    }

    pub fn wait(&mut self, secs: f32) {
        for _ in 0..(secs * 60.0) as u32 {
            self.tick(Input::default());
        }
    }

    pub fn place(&self) -> String {
        let p = &self.sim.player;
        format!("{} at {:.2}, up {:.2}", self.sim.world.areas[p.area].name, p.pos, p.up())
    }

    /// The mouse movement that would turn the view towards a point.
    fn aim(&self, at: Vec3) -> Vec2 {
        let p = &self.sim.player;
        let d = p.frame.inverse() * (at - p.eye());
        let yaw = (-d.x).atan2(-d.z);
        let pitch = d.y.atan2(Vec2::new(d.x, d.z).length());
        let mut dy = (yaw - p.yaw).rem_euclid(std::f32::consts::TAU);
        if dy > std::f32::consts::PI {
            dy -= std::f32::consts::TAU;
        }
        Vec2::new(dy, pitch - p.pitch)
    }

    /// Turn, at a human speed, until looking at a point.
    pub fn look_at(&mut self, at: Vec3) -> Res {
        for _ in 0..240 {
            let a = self.aim(at);
            if a.length() < 0.004 {
                return Ok(());
            }
            self.tick(Input { look: a.clamp_length_max(0.09), crouch: self.crouch, ..Default::default() });
        }
        Err(format!("could not look at {at:.2} from {}", self.place()))
    }

    /// Walk in a straight line to a point in the current place.
    pub fn walk_to(&mut self, to: Vec3, near: f32) -> Res {
        self.walk(to, near, 30.0, |_| false)
    }

    /// Walk towards a point until close to it or until `done`.
    pub fn walk(&mut self, to: Vec3, near: f32, secs: f32, done: impl Fn(&Sim) -> bool) -> Res {
        let mut best = f32::MAX;
        let mut stuck = 0;
        let area = self.sim.player.area;
        for _ in 0..(secs * 60.0) as u32 {
            let p = &self.sim.player;
            if done(&self.sim) {
                return Ok(());
            }
            if p.area != area {
                return Err(format!("wandered into another place on the way to {to:.2}: {}", self.place()));
            }
            let up = p.up();
            let d = to - p.pos;
            let flat = d - up * d.dot(up);
            if flat.length() < near {
                return Ok(());
            }
            if flat.length() < best - 0.02 {
                best = flat.length();
                stuck = 0;
            } else {
                stuck += 1;
                if stuck > 150 {
                    return Err(format!("stuck {:.2} short of {to:.2}: {}", flat.length(), self.place()));
                }
            }
            // Eyes level, on the horizon in front.
            let a = self.aim(p.eye() + flat);
            let go = if a.x.abs() < 0.5 { 1.0 } else { 0.0 };
            self.tick(Input { mv: Vec2::new(0.0, go), look: a.clamp_length_max(0.10), sprint: self.sprint, crouch: self.crouch, ..Default::default() });
        }
        Err(format!("ran out of time walking to {to:.2}: {}", self.place()))
    }

    pub fn path(&mut self, pts: &[Vec3]) -> Res {
        for p in pts {
            self.walk_to(*p, 0.25)?;
        }
        Ok(())
    }

    /// Walk straight through a doorway of the current place.
    pub fn go_through(&mut self, portal: &str) -> Res {
        let from = self.sim.player.area;
        let w = self.sim.world.clone();
        let p = w.areas[from].portals.iter().find(|p| p.name == portal).ok_or(format!("no doorway {portal} here"))?;
        self.walk_to(p.pose.point(Vec3::new(0.0, 0.0, 1.6)), 0.12)?;
        self.walk(p.pose.point(Vec3::new(0.0, 0.0, -1.2)), 0.05, 10.0, |s| s.player.area != from)?;
        let to = p.to_area;
        for _ in 0..30 {
            self.tick(Input { mv: Vec2::Y, ..Default::default() });
        }
        if self.sim.player.area != to {
            return Err(format!("did not come out of {portal}: {}", self.place()));
        }
        Ok(())
    }

    pub fn press_use(&mut self) {
        self.tick(Input { use_: true, crouch: self.crouch, ..Default::default() });
        self.tick(Input::default());
    }
    pub fn press_cast(&mut self) {
        self.tick(Input { cast: true, ..Default::default() });
        self.tick(Input::default());
    }
    pub fn press_throw(&mut self) {
        self.tick(Input { throw: true, ..Default::default() });
        self.tick(Input::default());
    }

    /// Look at a point, check that the game offers what is expected there,
    /// and press E.
    pub fn use_at(&mut self, at: Vec3, want: impl Fn(Focus) -> bool) -> Res {
        self.look_at(at)?;
        self.tick(Input { crouch: self.crouch, ..Default::default() });
        match self.sim.focus {
            Some((f, _, _)) if want(f) => {
                self.press_use();
                Ok(())
            }
            f => Err(format!("looking at {at:.2} from {} offers {f:?}", self.place())),
        }
    }

    /// Walk up to a named thing and use it.
    pub fn use_thing(&mut self, id: &str) -> Res {
        let w = self.sim.world.clone();
        let a = &w.areas[self.sim.player.area];
        let i = a.interacts.iter().position(|t| t.id == id).ok_or(format!("nothing called {id} in {}", a.name))?;
        let t = &a.interacts[i];
        let near = (t.reach * 0.62).max(0.9);
        if (t.pos - self.sim.player.eye()).length() > t.reach * 0.8 {
            self.walk(t.pos, near, 40.0, |s| s.focus.is_some_and(|f| f.0 == Focus::Thing(i)) && s.player.eye().distance(t.pos) < t.reach * 0.8)?;
        }
        self.use_at(t.pos, |f| f == Focus::Thing(i)).map_err(|e| format!("{id}: {e}"))
    }

    pub fn body(&self, id: &str) -> usize {
        self.sim.world.bodies.iter().position(|b| b.id == id).unwrap_or_else(|| panic!("no body {id}"))
    }
    pub fn wick(&self, id: &str) -> usize {
        self.sim.world.wicks.iter().position(|b| b.id == id).unwrap_or_else(|| panic!("no wick {id}"))
    }
    pub fn lift(&mut self, id: &str) -> Res {
        let b = self.body(id);
        self.use_at(self.sim.bodies[b].pos, |f| f == Focus::Lift(b)).map_err(|e| format!("lifting {id}: {e}"))?;
        self.wait(0.5);
        if self.sim.held.is_none_or(|h| h.0 != b) {
            return Err(format!("{id} did not stay in the hand"));
        }
        Ok(())
    }

    // ---- The disciplines ----

    pub fn choose(&mut self, a: Art) -> Res {
        self.tick(Input { pick: a as u8 + 1, ..Default::default() });
        self.tick(Input::default());
        if self.sim.chosen != Some(a) {
            return Err(format!("{} cannot be chosen yet", a.name()));
        }
        Ok(())
    }
    /// Loose an ember at a point, allowing for its fall.
    pub fn burn(&mut self, at: Vec3) -> Res {
        self.choose(Art::Ignis)?;
        let d = at.distance(self.sim.player.eye());
        let t = d / 15.0;
        self.look_at(at + Vec3::Y * (0.45 * t * t))?;
        self.press_cast();
        self.wait(t + 0.4);
        Ok(())
    }
    /// Take hold of a thing from afar, move it so that it hangs over a point,
    /// and let go. `back` is how near the traveller may end up to that point.
    pub fn move_to(&mut self, id: &str, over: Vec3) -> Res {
        self.choose(Art::Manus)?;
        let b = self.body(id);
        self.look_at(self.sim.bodies[b].pos)?;
        self.press_cast();
        if self.sim.held.is_none_or(|h| h.0 != b) || self.sim.mind.is_none() {
            return Err(format!("force did not take hold of {id} from {}: {:?}", self.place(), self.sim.aim().0));
        }
        // Draw it in, so that it does not swing into a wall on the way round.
        for _ in 0..90 {
            let far = self.sim.mind.ok_or(format!("{id} was lost while being drawn in"))?;
            if far < 3.0 && self.sim.bodies[b].pos.distance(self.sim.player.eye()) < 3.6 {
                break;
            }
            self.tick(Input { wheel: if far < 3.0 { 0 } else { -1 }, ..Default::default() });
        }
        for _ in 0..360 {
            let want = self.sim.player.eye().distance(over);
            let far = self.sim.mind.ok_or(format!("{id} was lost at {:.2} on the way to {over:.2}, from {}", self.sim.bodies[b].pos, self.place()))?;
            let w = if self.aim(over).length() > 0.12 { 0 } else if want > far + 0.3 { 1 } else if want < far - 0.3 { -1 } else { 0 };
            let look = self.aim(over).clamp_length_max(0.022);
            self.tick(Input { wheel: w, look, ..Default::default() });
            let off = self.sim.bodies[b].pos - over;
            if off.length() < 0.35 && self.sim.bodies[b].vel.length() < 0.4 {
                break;
            }
        }
        self.press_cast();
        self.wait(1.2);
        if self.sim.held.is_some() {
            return Err(format!("could not let go of {id}"));
        }
        Ok(())
    }
    /// Let the plumb line down at a point, fall, and land.
    pub fn plumb(&mut self, at: Vec3) -> Res {
        self.choose(Art::Gravitas)?;
        self.look_at(at)?;
        self.tick(Input::default());
        let up = self.sim.player.up();
        self.press_cast();
        if self.sim.player.up().dot(up) > 0.999 {
            return Err(format!("no plate answered at {at:.2}: {}, aiming at {:?}, {:?}", self.place(), self.sim.aimed, self.seen.last()));
        }
        self.land()
    }
    /// The same at a named number of plate.
    pub fn plumb_to(&mut self, rose: usize) -> Res {
        self.plumb(self.sim.rose(rose).p)
    }
    /// Let go of it again.
    pub fn upright(&mut self) -> Res {
        self.choose(Art::Gravitas)?;
        self.press_throw();
        if self.sim.player.up().y < 0.999 {
            return Err(format!("could not turn back: {}", self.place()));
        }
        self.land()
    }
    /// How often it has got nowhere, or fallen, and been set back on its feet.
    /// Whoever knows the way never needs to be.
    pub fn rescued(&self) -> usize {
        self.seen.iter().filter(|e| matches!(e, Event::Say(t) if *t == PUT_BACK)).count()
    }
    /// Wait until there is something underfoot again.
    pub fn land(&mut self) -> Res {
        for _ in 0..420 {
            self.tick(Input::default());
            if self.sim.player.grounded && self.sim.player.tip >= 1.0 {
                return Ok(());
            }
        }
        Err(format!("never landed: {}", self.place()))
    }
    /// Lie down, and wait to be up again.
    pub fn sleep(&mut self, bed: &str) -> Res {
        self.use_thing(bed)?;
        if self.sim.asleep.is_none() {
            return Err(format!("could not lie down in {bed}"));
        }
        for _ in 0..600 {
            self.tick(Input::default());
            if self.sim.asleep.is_none() {
                self.wait(0.3);
                return Ok(());
            }
        }
        Err(format!("never woke up in {bed}"))
    }
    pub fn sing(&mut self) -> Res {
        self.choose(Art::Vox)?;
        self.press_cast();
        self.wait(1.8);
        Ok(())
    }
    /// Read a text, sit in a circle, and get up knowing something.
    pub fn learn(&mut self, book: &str, circle: &str, a: Art) -> Res {
        self.use_thing(book)?;
        self.use_thing(circle)?;
        if self.sim.rapt.is_none() {
            return Err(format!("could not sit down in {circle}"));
        }
        for _ in 0..60 {
            self.wait(1.0);
            if self.sim.rapt.is_none() {
                break;
            }
        }
        if !self.sim.knows(a) {
            return Err(format!("nothing was learned from {circle}"));
        }
        Ok(())
    }
    pub fn flag(&self, f: &str) -> bool {
        self.sim.flags.contains(f)
    }
    pub fn need(&self, f: &str) -> Res {
        if self.flag(f) { Ok(()) } else { Err(format!("\"{f}\" has not happened; {}", self.place())) }
    }
    pub fn kindle(&mut self, id: &str) -> Res {
        let i = self.wick(id);
        self.use_at(self.sim.wick_pos(i).1, |f| f == Focus::Kindle(i)).map_err(|e| format!("lighting {id}: {e}"))?;
        if !self.sim.wicks[i].lit {
            return Err(format!("{id} did not catch"));
        }
        Ok(())
    }
    pub fn read(&self, doc: &str) -> bool {
        self.seen.iter().any(|e| matches!(e, Event::Read(d) if *d == doc))
    }
}
