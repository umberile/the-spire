//! Places: what they are made of, how they are lit, and how they join.

use crate::bvh::{Bvh, Tri};
use crate::geo::{Geo, Mat, Mesh};
use glam::{Mat4, Quat, Vec2, Vec3, Vec4};

/// A rigid move: turn, then shift.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Iso {
    pub q: Quat,
    pub p: Vec3,
}

impl Default for Iso {
    fn default() -> Self {
        Iso::ID
    }
}

impl Iso {
    pub const ID: Iso = Iso { q: Quat::IDENTITY, p: Vec3::ZERO };
    pub fn new(p: Vec3, q: Quat) -> Iso {
        Iso { q, p }
    }
    pub fn yaw(p: Vec3, a: f32) -> Iso {
        Iso { q: Quat::from_rotation_y(a), p }
    }
    pub fn point(&self, v: Vec3) -> Vec3 {
        self.q * v + self.p
    }
    pub fn dir(&self, v: Vec3) -> Vec3 {
        self.q * v
    }
    pub fn inv(&self) -> Iso {
        let q = self.q.inverse();
        Iso { q, p: -(q * self.p) }
    }
    pub fn then(&self, next: &Iso) -> Iso {
        Iso { q: (next.q * self.q).normalize(), p: next.point(self.p) }
    }
    pub fn mat4(&self) -> Mat4 {
        Mat4::from_rotation_translation(self.q, self.p)
    }
}

/// What a piece of the world stands on. Checked automatically.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Support {
    /// Rests on whatever is beneath it.
    Rests,
    /// Hangs from whatever is above it.
    Hangs,
    /// Fixed to something beside it.
    Fixed,
    /// Meant to float.
    Floats,
    /// The ground, a wall or a shell: holds other things up.
    Shell,
}

#[derive(Clone, Debug)]
pub struct Piece {
    pub name: String,
    pub support: Support,
    /// False only where someone wrote `ghost`: grass, smoke, distant towers.
    pub solid: bool,
    pub first: u32,
    pub count: u32,
    pub lo: Vec3,
    pub hi: Vec3,
    pub plumb: bool,
    /// Distant scenery: drawn in one go and given no shadow.
    pub far: bool,
    /// Near enough flat, or tucked into something that already throws a shadow.
    pub shadowless: bool,
    /// Never drawn: the plain shape that stands in for something too finely
    /// made to bump into.
    pub unseen: bool,
}

/// A doorway onto somewhere else. Stands at `pose.p` (middle of its threshold),
/// faces along +z of `pose`, and is `w` wide and `h` high.
#[derive(Clone, Debug)]
pub struct Portal {
    pub name: String,
    pub pose: Iso,
    pub w: f32,
    pub h: f32,
    /// Where its arch springs from and how steeply it rises (0: square-headed).
    pub spring: f32,
    pub rise: f32,
    pub to_area: usize,
    pub to_portal: usize,
    /// Moves points of this place into the other.
    pub xf: Iso,
    /// The part on this side that covers it while at rest: from here nothing
    /// shows until that has moved. Empty if it always stands open.
    pub door: &'static str,
    /// The place beyond is roofed, so this place's sun can't come in by it.
    /// Neither side can see the other's walls; this is how it knows.
    pub lid: bool,
}

impl Portal {
    pub fn local(&self, p: Vec3) -> Vec3 {
        self.pose.inv().point(p)
    }
    pub fn normal(&self) -> Vec3 {
        self.pose.q * Vec3::Z
    }
    pub fn inside(&self, l: Vec3, grow: f32) -> bool {
        l.x.abs() < self.w * 0.5 + grow && l.y > -grow && l.y < self.h + grow
    }
    /// Where a move from a to b passes through from the front: 0..1.
    pub fn crossing(&self, a: Vec3, b: Vec3) -> Option<f32> {
        let inv = self.pose.inv();
        let (la, lb) = (inv.point(a), inv.point(b));
        if la.z < 0.0 || lb.z >= 0.0 {
            return None;
        }
        let t = la.z / (la.z - lb.z).max(1e-9);
        self.inside(la.lerp(lb, t), 0.0).then_some(t)
    }
    /// Its outline, for drawing.
    pub fn outline(&self) -> Vec<Vec3> {
        let h = self.w * 0.5;
        let mut v = vec![Vec2::new(-h, 0.0), Vec2::new(h, 0.0)];
        let mut top = crate::geo::arch_points(self.w, self.spring, self.rise, 14);
        top.reverse();
        v.extend(top);
        v.into_iter().map(|p| self.pose.point(p.extend(0.0))).collect()
    }
    pub fn corners(&self) -> [Vec3; 4] {
        let h = self.w * 0.5;
        [(-h, 0.0), (h, 0.0), (h, self.h), (-h, self.h)].map(|(x, y)| self.pose.point(Vec3::new(x, y, 0.0)))
    }
}

/// Sun, sky and air of one place.
#[derive(Clone, Debug)]
pub struct Env {
    /// Towards the sun.
    pub sun_dir: Vec3,
    pub sun: Vec3,
    /// Whether there is a sky to see. Closed rooms use `ambient` alone.
    pub sky: bool,
    pub zenith: Vec3,
    pub horizon: Vec3,
    pub glow: Vec3,
    pub ground: Vec3,
    pub cloud_lit: Vec3,
    pub cloud_dark: Vec3,
    pub cloud_cover: f32,
    pub ambient_up: Vec3,
    pub ambient_down: Vec3,
    /// Mist lying on the ground: colour, density, height it fades over, base.
    pub mist: Vec3,
    pub mist_density: f32,
    pub mist_height: f32,
    pub mist_base: f32,
    /// Distance over which clear air swallows things into the sky, and how
    /// sharply. This is what hides the top of the tower.
    pub air: f32,
    pub air_pow: f32,
    /// Strength of visible sunbeams, and how far they are traced.
    pub shafts: f32,
    pub shaft_range: f32,
    pub exposure: f32,
    /// How far sun shadows reach.
    pub shadow_range: f32,
    pub wind: f32,
    /// Water moving against something near by, 0..1.
    pub water: f32,
    /// Echo of the place: 0 open field, 1 cathedral.
    pub echo: f32,
    /// How much rain, soot and moss the stone has taken.
    pub weather: f32,
    /// Dust or ash in the air.
    pub motes: f32,
    /// How bright the stars are, below as well as above.
    pub stars: f32,
    /// How far it is an ordinary night: stars over a horizon, and what stands
    /// for the sun is the moon.
    pub night: f32,
    /// Height of a sea of cloud that goes on to the horizon, if there is one.
    pub sea: Option<f32>,
    /// Height of the sea overhead, if this is the bottom of one.
    pub under: Option<f32>,
}

impl Default for Env {
    fn default() -> Self {
        Env {
            sun_dir: Vec3::new(0.3, 0.8, 0.2).normalize(),
            sun: Vec3::ZERO,
            sky: false,
            zenith: Vec3::ZERO,
            horizon: Vec3::ZERO,
            glow: Vec3::ZERO,
            ground: Vec3::splat(0.05),
            cloud_lit: Vec3::ZERO,
            cloud_dark: Vec3::ZERO,
            cloud_cover: 0.0,
            ambient_up: Vec3::splat(0.05),
            ambient_down: Vec3::splat(0.03),
            mist: Vec3::ZERO,
            mist_density: 0.0,
            mist_height: 10.0,
            mist_base: 0.0,
            air: 5000.0,
            air_pow: 1.0,
            shafts: 0.0,
            shaft_range: 60.0,
            exposure: 1.0,
            shadow_range: 60.0,
            wind: 0.0,
            water: 0.0,
            echo: 0.2,
            weather: 0.0,
            motes: 0.3,
            stars: 0.0,
            night: 0.0,
            sea: None,
            under: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Light {
    pub pos: Vec3,
    pub color: Vec3,
    pub radius: f32,
    pub shadow: bool,
    pub flicker: f32,
}

/// A box, turned about y, where the light and echo differ (indoors, a cave).
#[derive(Clone, Debug)]
pub struct Zone {
    pub name: &'static str,
    pub center: Vec3,
    pub half: Vec3,
    pub yaw: f32,
    /// Share of the open sky's light that gets in.
    pub sky: f32,
    pub echo: f32,
    /// Light of its own, added inside.
    pub fill: Vec3,
    pub soft: f32,
    /// How completely nothing in it makes a sound, until it has its voice back.
    pub hush: f32,
}

impl Zone {
    pub fn local(&self, p: Vec3) -> Vec3 {
        Quat::from_rotation_y(-self.yaw) * (p - self.center)
    }
    pub fn contains(&self, p: Vec3) -> bool {
        self.local(p).abs().cmple(self.half).all()
    }
}

/// Words that come to you when you first enter a volume.
#[derive(Clone, Debug)]
pub struct Trigger {
    pub id: &'static str,
    pub center: Vec3,
    pub half: Vec3,
    pub text: &'static str,
    /// Saves the game too.
    pub checkpoint: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Verb {
    /// Opens a document from `text`.
    Read(&'static str),
    /// Someone or something says the next of these lines.
    Listen(&'static [&'static str]),
    /// Swings the node with this index and sounds its note.
    Ring { node: usize, note: f32 },
    /// Read this document, and that is the end of the milestone.
    Finish(&'static str),
    /// Sets this flag for good: opens a door, pulls a pin.
    Set(&'static str),
    /// Sets this flag, or takes it away again: sends something off, or calls it
    /// back. With a small bell, if `note` is more than nothing.
    Hail { flag: &'static str, note: f32 },
    /// Sit down in a learning circle.
    Sit(&'static str),
    /// Lie down in this bed.
    Sleep(&'static str),
}

/// Something you can look at and press E on.
#[derive(Clone, Debug)]
pub struct Interact {
    pub id: &'static str,
    pub verb: Verb,
    pub prompt: &'static str,
    /// The thing itself: where the prompt appears and what you must look at.
    pub pos: Vec3,
    pub size: f32,
    pub reach: f32,
    /// In the dark: there must be a flame near enough to see it, or read it, by.
    pub dark: bool,
    /// Offered only once this flag is set (always, if empty) ...
    pub when: &'static str,
    /// ... and only until this one is.
    pub until: &'static str,
    /// Offered only from this side of it (from anywhere, if zero).
    pub side: Vec3,
}

impl Interact {
    pub fn new(id: &'static str, prompt: &'static str, verb: Verb, pos: Vec3, size: f32, reach: f32) -> Interact {
        Interact { id, verb, prompt, pos, size, reach, dark: false, when: "", until: "", side: Vec3::ZERO }
    }
    /// On a shut door that faces +z of `at`. Looking anywhere at the door will do: nobody
    /// aims for the handle.
    pub fn on_door(id: &'static str, prompt: &'static str, verb: Verb, at: &Iso) -> Interact {
        Interact::new(id, prompt, verb, at.point(Vec3::new(0.10, 1.10, 0.0)), 0.72, 2.1).facing(at.dir(Vec3::Z))
    }
    pub fn facing(mut self, side: Vec3) -> Interact {
        self.side = side;
        self
    }
    pub fn after(self, when: &'static str) -> Interact {
        Interact { when, ..self }
    }
    pub fn until(self, until: &'static str) -> Interact {
        Interact { until, ..self }
    }
    pub fn dark(self) -> Interact {
        Interact { dark: true, ..self }
    }
}

/// A discipline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Art {
    Ignis,
    Manus,
    Vox,
    Gravitas,
}

impl Art {
    pub const ALL: [Art; 4] = [Art::Ignis, Art::Manus, Art::Vox, Art::Gravitas];
    pub fn name(self) -> &'static str {
        ["Ignis", "Manus", "Vox", "Gravitas"][self as usize]
    }
    /// The flag that says it has been learned.
    pub fn flag(self) -> &'static str {
        ["knows:ignis", "knows:manus", "knows:vox", "knows:gravitas"][self as usize]
    }
}

/// A ring on the floor where a discipline is learned, once its text is read.
#[derive(Clone, Debug)]
pub struct Circle {
    pub id: &'static str,
    pub area: usize,
    pub pos: Vec3,
    pub art: Art,
    /// The document that must have been read first.
    pub text: &'static str,
    /// What comes to mind while sitting, in order.
    pub thoughts: &'static [&'static str],
}

/// How a part moves as its measure `x` goes from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    Slide(Vec3),
    /// Along a line, turning with it, from a standing start to a stop. Like a
    /// climb it takes along whoever is in it.
    Along { way: &'static Way, soft: f32 },
    /// Round an axis through its origin, slowly at first and then not: the way
    /// a tree comes down. Whoever is standing on it goes too.
    Fall { axis: Vec3, angle: f32 },
    /// Swings about its own origin by this many radians.
    Turn { axis: Vec3, angle: f32 },
    /// Turned by hand in even steps; `x` counts them and never ends.
    Step { axis: Vec3, step: f32 },
    /// Turns for as long as it is driven, this many radians a second.
    Spin { axis: Vec3, rate: f32 },
    /// Runs on for as long as it is driven, like water: this far, and then the
    /// same again. What is made of it must look alike at both ends of that.
    Run { by: Vec3 },
    /// A long smooth journey; `soft` is the share spent gathering speed.
    Climb { by: Vec3, soft: f32 },
    /// A hanging cloth of this half-width and half-height, facing +z. It burns
    /// away from wherever it catches.
    Burn { half: Vec2 },
    /// There or not there, and nothing between. For things that are different
    /// when you come back.
    Here,
}

/// What a part answers to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Drive {
    /// All the way out while the flag is set.
    Flag(&'static str),
    /// As far as a plate is loaded, and for good once it is fully loaded.
    Plate(&'static str),
    /// As far as an eye is open.
    Eye(&'static str),
    /// Pushed round by a hand or by force.
    Hand,
    /// Heat.
    Heat,
    /// While the first flag is set (always, if empty) and the second is not.
    While(&'static str, &'static str),
    /// To wherever the hour on this dial puts it, by a table of hours.
    Hours(&'static str, &'static [(f32, f32)]),
    /// Goes round with the shadow on this dial, `x` being the hour.
    Shadow(&'static str),
    /// While any of these is set.
    Any(&'static [&'static str]),
}

/// What a moving part sounds like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Noise {
    None,
    Stone,
    Iron,
    Wood,
    Engine,
    /// Forty tons of timber, and what it lands on.
    Tree,
    /// A great many leaves at once.
    Leaves,
}

/// Something that moves as a whole and is solid while it does.
#[derive(Clone, Debug)]
pub struct Part {
    /// Fixed to this other part, listed before it, and goes where that goes.
    pub on: Option<usize>,
    pub id: &'static str,
    pub area: usize,
    pub pose: Iso,
    pub mesh: usize,
    /// A simpler shape to bump into; its own if absent.
    pub hull: Option<usize>,
    pub solid: bool,
    pub motion: Motion,
    pub by: Drive,
    /// How much of its journey it covers in a second.
    pub speed: f32,
    pub noise: Noise,
    /// The slate on it is a plumb plate, and goes on being one as it moves.
    pub plumb: bool,
    /// It is in the air and means to be: a bird, a bee.
    pub flies: bool,
}

/// A line for something to go along, in its place's own terms.
#[derive(Clone, Debug, PartialEq)]
pub struct Way {
    at: Vec<Vec3>,
    /// How far along each of them is.
    far: Vec<f32>,
    /// Whether what goes along it turns to face the way it is going.
    turns: bool,
}

impl Way {
    /// The same, for what keeps facing the way it did.
    pub fn carried(pts: &[Vec3]) -> &'static Way {
        let w = Way::through(pts);
        Box::leak(Box::new(Way { at: w.at.clone(), far: w.far.clone(), turns: false }))
    }
    /// Through these points, and round the corners.
    pub fn through(pts: &[Vec3]) -> &'static Way {
        let n = pts.len();
        let p = |i: isize| pts[i.clamp(0, n as isize - 1) as usize];
        let mut at = vec![];
        for i in 0..n as isize - 1 {
            let (a, b, c, d) = (p(i - 1), p(i), p(i + 1), p(i + 2));
            for k in 0..12 {
                let t = k as f32 / 12.0;
                at.push((b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t + (b * 3.0 - a - c * 3.0 + d) * t * t * t) * 0.5);
            }
        }
        at.push(pts[n - 1]);
        let mut far = vec![0.0f32];
        for q in at.windows(2) {
            far.push(far.last().unwrap() + q[0].distance(q[1]));
        }
        Box::leak(Box::new(Way { at, far, turns: true }))
    }
    pub fn long(&self) -> f32 {
        *self.far.last().unwrap()
    }
    pub fn points(&self) -> &[Vec3] {
        &self.at
    }
    /// So many metres along it: where that is.
    pub fn point(&self, s: f32) -> Vec3 {
        let s = s.clamp(0.0, self.long());
        let i = self.far.partition_point(|f| *f < s).clamp(1, self.far.len() - 1);
        self.at[i - 1].lerp(self.at[i], (s - self.far[i - 1]) / (self.far[i] - self.far[i - 1]).max(1e-6))
    }
    /// And which way it is going there: -z turned to face along it.
    pub fn turn(&self, s: f32) -> Quat {
        if !self.turns {
            return Quat::IDENTITY;
        }
        let d = self.point((s + 0.7).min(self.long())) - self.point((s - 0.7).max(0.0));
        let flat = d.with_y(0.0).length().max(1e-5);
        Quat::from_rotation_y((-d.x).atan2(-d.z)) * Quat::from_rotation_x(d.y.atan2(flat))
    }
}

/// Share of a journey done after `x` of the time: steady acceleration, a
/// steady middle, a steady stop.
fn eased(x: f32, soft: f32) -> f32 {
    let (x, s) = (x.clamp(0.0, 1.0), soft.clamp(0.01, 0.5));
    let v = 1.0 / (1.0 - s);
    if x < s {
        v * x * x / (2.0 * s)
    } else if x > 1.0 - s {
        1.0 - v * (1.0 - x) * (1.0 - x) / (2.0 * s)
    } else {
        v * (x - s * 0.5)
    }
}

impl Motion {
    /// Whoever is in it goes where it goes, standing or not.
    pub fn rides(&self) -> bool {
        matches!(self, Motion::Climb { .. } | Motion::Along { .. })
    }
}

impl Part {
    /// Whether it still fills the doorway it was made for, `x` of the way
    /// along. One that is only there or not there has gone when it is at 0.
    pub fn covers(&self, x: f32) -> bool {
        if self.motion == Motion::Here { x >= 0.5 } else { x < 0.001 }
    }

    /// How far along it is when it is out of the way.
    pub fn away(&self) -> f32 {
        if self.motion == Motion::Here { 0.0 } else { 1.0 }
    }

    pub fn pose_at(&self, x: f32) -> Iso {
        let ease = |x: f32| {
            let x = x.clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        let q = self.pose.q;
        match self.motion {
            Motion::Slide(v) => Iso::new(self.pose.p + v * ease(x), q),
            Motion::Turn { axis, angle } => Iso::new(self.pose.p, q * Quat::from_axis_angle(axis, angle * ease(x))),
            Motion::Fall { axis, angle } => {
                // It comes down faster and faster, and springs a little as it lands.
                let x = x.clamp(0.0, 1.0);
                let d = if x < 0.86 { (x / 0.86).powf(2.2) } else { 1.0 - 0.016 * (std::f32::consts::PI * (x - 0.86) / 0.14).sin() };
                Iso::new(self.pose.p, q * Quat::from_axis_angle(axis, angle * d))
            }
            Motion::Step { axis, step } => Iso::new(self.pose.p, q * Quat::from_axis_angle(axis, step * x)),
            Motion::Spin { axis, rate } => Iso::new(self.pose.p, q * Quat::from_axis_angle(axis, rate * x)),
            Motion::Run { by } => Iso::new(self.pose.p + by * (x - x.floor()), q),
            Motion::Climb { by, soft } => Iso::new(self.pose.p + by * eased(x, soft), q),
            Motion::Along { way, soft } => {
                let s = eased(x, soft) * way.long();
                Iso::new(way.point(s), way.turn(s) * q)
            }
            Motion::Burn { .. } | Motion::Here => self.pose,
        }
    }
}

/// Something that was stopped in the middle of what it was doing. Touched, by
/// hand or by force, it finishes; touched again, it goes back to where it was.
#[derive(Clone, Debug, Default)]
pub struct Stopped {
    /// What can be touched of it: any of these, anywhere on them.
    pub parts: Vec<usize>,
    /// Set while it is finished.
    pub flag: &'static str,
    /// What the prompt says: to have it finish, and to send it back.
    pub words: [&'static str; 2],
    /// Until this flag is set something else is holding it, and this is what
    /// is said about that.
    pub held: (&'static str, &'static str),
    /// Boxes nobody may be standing in when it finishes, unless it is what they
    /// are standing on; and what is said about that.
    pub under: Vec<(Vec3, Vec3)>,
    pub mind: &'static str,
    /// Once this is set it has done with being touched.
    pub until: &'static str,
    /// What has to be so, or not so, for it to move at all, either way; and
    /// what is said about it if it is not.
    pub needs: Vec<(&'static str, bool, &'static str)>,
    /// The same, but only for it to finish. It can always go back.
    pub lets: Vec<(&'static str, bool, &'static str)>,
    /// It only goes when the thing with this flag goes too, at the same moment.
    pub with: (&'static str, &'static str),
    /// Said to whoever is standing on it, if it will not go with them there.
    pub bears: &'static str,
    /// The same as `under`, for when it goes back.
    pub behind: Vec<(Vec3, Vec3)>,
    /// It hears a raised voice, and turns over with everything else that does.
    pub hears: bool,
}

/// What a part does to whoever is standing in a box of it, in its own terms,
/// when it comes up under them.
#[derive(Clone, Debug)]
pub struct Throw {
    pub part: usize,
    pub lo: Vec3,
    pub hi: Vec3,
    /// How fast they leave it, and which way.
    pub vel: Vec3,
}

/// Where weight counts. Anything heavy inside the box is felt.
#[derive(Clone, Debug)]
pub struct Plate {
    pub id: &'static str,
    pub area: usize,
    pub lo: Vec3,
    pub hi: Vec3,
    /// Kilograms.
    pub need: f32,
    /// Set, for good, once it has borne that much.
    pub flag: &'static str,
}

/// A flame put at the focus throws a beam from `pos` along `dir`.
#[derive(Clone, Debug)]
pub struct Lens {
    pub area: usize,
    /// Mounted on this part, and all the rest is in its terms.
    pub on: Option<usize>,
    pub focus: Vec3,
    pub pos: Vec3,
    pub dir: Vec3,
}

/// The polished face of a part.
#[derive(Clone, Debug)]
pub struct Mirror {
    pub part: &'static str,
    /// Middle of the face and its way out, in the part's own terms.
    pub at: Vec3,
    pub normal: Vec3,
    pub half: Vec2,
}

/// Opens to a beam that comes at it nearly straight on.
#[derive(Clone, Debug)]
pub struct Eye {
    pub id: &'static str,
    pub area: usize,
    pub pos: Vec3,
    pub axis: Vec3,
    pub radius: f32,
    pub flag: &'static str,
}

/// Something that answers a voice with its own note.
#[derive(Clone, Debug, Default)]
pub struct Tuned {
    pub id: &'static str,
    pub area: usize,
    pub pos: Vec3,
    pub note: f32,
    /// Turned on by being sung to; off again too, if `toggles`.
    pub flag: &'static str,
    pub toggles: bool,
    /// Deaf until this flag is set (never deaf, if empty) ...
    pub when: &'static str,
    /// ... saying this instead.
    pub deaf: &'static str,
    /// Hears only from this close.
    pub within: f32,
    /// What is said when somebody sings from further off than that. Nothing, if
    /// empty: it gives its note, and that is all.
    pub faint: &'static str,
    /// Nobody may be standing here when it does as it is told, and what is said
    /// if they are: a doorway that is about to leave without them.
    pub astride: Option<((Vec3, Vec3), &'static str)>,
}

impl Tuned {
    /// Somebody singing from here is in the way of what they are asking for.
    pub fn in_the_way(&self, eye: Vec3) -> Option<&'static str> {
        self.astride.filter(|((lo, hi), _)| eye.cmpge(*lo).all() && eye.cmple(*hi).all()).map(|a| a.1)
    }
}

/// Old speech left in a place. A voice wakes it.
#[derive(Clone, Debug)]
pub struct Echo {
    pub id: &'static str,
    pub area: usize,
    pub pos: Vec3,
    pub lines: &'static [&'static str],
}

/// A plumb plate: where it is and which way it faces, for whoever is aiming at
/// it. What makes it one is its stone, not this.
#[derive(Clone, Debug)]
pub struct Rose {
    pub area: usize,
    pub part: Option<usize>,
    /// Middle of its face, facing +z; on the part, if it has one.
    pub pose: Iso,
    pub r: f32,
}

/// Somewhere to sleep, and where you are when you wake up.
#[derive(Clone, Debug)]
pub struct Bed {
    pub id: &'static str,
    pub area: usize,
    /// Your eyes, with your head on the pillow.
    pub head: Iso,
    /// Your feet, once you are out of it again.
    pub stand: Iso,
    /// The bed you wake up in.
    pub wakes: &'static str,
    /// What comes to you on waking in that one.
    pub text: &'static str,
}

/// A chair worth sitting in, for what there is to see from it.
#[derive(Clone, Debug)]
pub struct Seat {
    /// Setting this by hand is how one sits down.
    pub flag: &'static str,
    /// Set once they have been in it long enough to be looking at the view.
    pub then: &'static str,
    pub area: usize,
    /// Your eyes, once you are in it.
    pub eye: Vec3,
    /// Your feet, before it, and the way it faces.
    pub stand: Vec3,
    pub yaw: f32,
}

/// Two ends of a place, neither in sight of the other. Coming to one having
/// last been at the other is one more time round: the `n`th sets `id:n`, which
/// may change whatever is at the end you have just left.
#[derive(Clone, Debug)]
pub struct Round {
    pub id: &'static str,
    pub area: usize,
    /// Middle and half-size of each. You begin at the first.
    pub ends: [(Vec3, Vec3); 2],
    /// What the last few set, once it has nothing new to do.
    pub flags: &'static [&'static str],
}

/// A band playing somewhere, for as long as `when` is set and `until` is not.
#[derive(Clone, Debug)]
pub struct Tune {
    pub area: usize,
    pub pos: Vec3,
    /// How far off it is half as loud, and how much wall is in the way.
    pub near: f32,
    pub wall: f32,
    pub when: &'static str,
    pub until: &'static str,
}

/// One thing that can be so or not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum When {
    Lit(&'static str),
    Out(&'static str),
    Flag(&'static str),
    Not(&'static str),
    /// This document has been read.
    Read(&'static str),
    /// This part has got exactly this far, and stopped.
    At(&'static str, f32),
    /// This part is on the move.
    Moves(&'static str),
    /// The traveller is standing on this part.
    Aboard(&'static str),
    /// The flag has been set for this many seconds.
    Since(&'static str, f32),
    /// The traveller is near this part and facing away from it.
    Unseen(&'static str),
    /// This loose thing is at least so far from where it was put.
    Away(&'static str, f32),
}

/// When everything in `when` is so at once, words come and a flag is set.
#[derive(Clone, Debug)]
pub struct Rule {
    pub flag: &'static str,
    pub when: Vec<When>,
    pub text: &'static str,
    /// Set for good, and worth saving. Otherwise it lapses when things change.
    pub keeps: bool,
}

/// A far-off light that shows once its flag is set.
#[derive(Clone, Debug)]
pub struct Beacon {
    pub flag: &'static str,
    pub pos: Vec3,
    pub size: f32,
    pub color: Vec3,
    /// How far off it lights things up: 0 for one that is only seen.
    pub reach: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Fuel {
    Candle,
    /// One of a bunch, which gives less light each.
    Taper,
    Torch,
    Brazier,
    Campfire,
    /// A lamp on a stand, behind glass. Fingers can put it out.
    Lamp,
    /// The same under a silk shade, which sends it up and down more than out.
    Shaded,
    /// One of his, which has been told to stay lit.
    Vigil,
    /// Tarred cord: burns along its length and is gone.
    Cord,
}

impl Fuel {
    /// Light colour, reach, flame height.
    pub fn light(self) -> (Vec3, f32, f32) {
        match self {
            Fuel::Candle => (Vec3::new(1.0, 0.56, 0.22) * 1.5, 7.0, 0.055),
            Fuel::Taper => (Vec3::new(1.0, 0.56, 0.22) * 0.26, 7.0, 0.050),
            Fuel::Torch => (Vec3::new(1.0, 0.50, 0.17) * 5.0, 13.0, 0.26),
            Fuel::Brazier => (Vec3::new(1.0, 0.48, 0.16) * 9.0, 17.0, 0.55),
            Fuel::Campfire => (Vec3::new(1.0, 0.44, 0.14) * 8.0, 16.0, 0.60),
            Fuel::Lamp => (Vec3::new(1.0, 0.62, 0.28) * 3.4, 11.0, 0.11),
            Fuel::Shaded => (Vec3::new(1.0, 0.62, 0.28) * 3.4, 11.0, 0.08),
            Fuel::Vigil => (Vec3::new(1.0, 0.72, 0.42) * 2.6, 10.0, 0.09),
            Fuel::Cord => (Vec3::new(1.0, 0.46, 0.15) * 1.6, 6.0, 0.16),
        }
    }
    /// How far its flame can kindle something else.
    pub fn reach(self) -> f32 {
        match self {
            Fuel::Candle | Fuel::Taper => 0.16,
            Fuel::Torch => 0.35,
            Fuel::Lamp | Fuel::Shaded | Fuel::Vigil => 0.14,
            Fuel::Cord => 0.48,
            Fuel::Brazier | Fuel::Campfire => 0.7,
        }
    }
    /// How fast it heats what it touches.
    pub fn eager(self) -> f32 {
        if self == Fuel::Cord { 7.0 } else { 2.5 }
    }
    /// Seconds until there is nothing left of it.
    pub fn life(self) -> f32 {
        if self == Fuel::Cord { 1.1 } else { f32::INFINITY }
    }
}

/// Something that can burn, fixed in place or riding on a movable body.
#[derive(Clone, Debug)]
pub struct WickDef {
    pub id: String,
    pub area: usize,
    pub pos: Vec3,
    pub body: Option<usize>,
    /// Or fixed to a part, `pos` being where on it.
    pub part: Option<usize>,
    pub fuel: Fuel,
    pub lit: bool,
    pub shadow: bool,
    /// Drawn until it has burnt up: a length of cord.
    pub mesh: Option<(usize, Iso)>,
}

/// A small movable thing.
#[derive(Clone, Debug)]
pub struct BodyDef {
    pub id: &'static str,
    pub name: &'static str,
    pub area: usize,
    pub pose: Iso,
    pub half: Vec3,
    pub mass: f32,
    pub mesh: usize,
    pub sound: Mat,
}

/// A part that moves by itself (a bell on its headstock).
#[derive(Clone, Debug, Default)]
pub struct Node {
    pub name: &'static str,
    pub area: usize,
    pub pose: Iso,
    /// Swing axis, local.
    pub axis: Vec3,
    pub mesh: usize,
    /// Rings itself this often, in seconds (never, if 0), on this note.
    pub every: f32,
    pub note: f32,
    /// Set when it is struck, by hand or by force ...
    pub ring: &'static str,
    /// ... once this flag is.
    pub when: &'static str,
    /// What is said when somebody close by sings to it, which only sways it, as
    /// long as it has not been struck.
    pub sung: &'static str,
}

/// One of his: goes a round of the streets with a ledger, looks about, and
/// shows out anybody who is not in it.
#[derive(Clone, Debug)]
pub struct Auditor {
    pub id: &'static str,
    pub area: usize,
    /// Where it goes, and how long it stays at each. There and back again,
    /// unless it is a ring.
    pub round: Vec<(Vec3, f32)>,
    pub ring: bool,
    /// Which way it faces when it has only one place to be.
    pub face: Vec3,
    /// It goes no further than this, whoever it is after.
    pub leash: (Vec3, Vec3),
    /// How far off it can make somebody out.
    pub keen: f32,
    /// Where it looks when it has been let off.
    pub done: Vec3,
    /// Everything up to the neck, and the head, which turns at (0, NECK, 0).
    pub body: usize,
    pub head: usize,
    /// The head with nobody's lamp in it.
    pub dark: usize,
}

impl Auditor {
    pub const NECK: f32 = 2.42;
}

/// Where something loose belongs: brought near enough, it hangs from the node
/// and stays there.
#[derive(Clone, Debug)]
pub struct Cradle {
    pub body: usize,
    pub node: usize,
    /// Its middle, from the node's pivot.
    pub at: Vec3,
    pub near: f32,
    pub flag: &'static str,
    pub text: &'static str,
    /// Whether it can be fetched from here, in the node's own place. Left lying
    /// anywhere else, it goes back to where it was.
    pub keep: fn(Vec3) -> bool,
    /// The other places it may be left lying in.
    pub among: &'static [&'static str],
}

/// A bell that the sea overhead can feel, and the place it feels it.
#[derive(Clone, Debug)]
pub struct Toll {
    pub flag: &'static str,
    pub over: Vec3,
}

/// A clock that strikes so many, once this flag is set. The whole town hears it.
#[derive(Clone, Debug)]
pub struct Strikes {
    pub flag: &'static str,
    pub count: u32,
    pub area: usize,
    pub pos: Vec3,
    pub note: f32,
}

impl Strikes {
    /// Seconds before the first, and between one and the next.
    pub const WAIT: f32 = 1.6;
    pub const EVERY: f32 = 2.2;
}

/// A loose thing shut in somewhere: neither hands nor force can have it until
/// this flag is set.
#[derive(Clone, Debug)]
pub struct Penned {
    pub body: usize,
    pub until: &'static str,
    /// What is said to force. Hands are never offered it.
    pub text: &'static str,
}

/// Too wet to burn, or too well shut in, until this flag says otherwise: the
/// name of a cloth or of a wick.
#[derive(Clone, Debug)]
pub struct Damp {
    pub part: &'static str,
    pub dry: &'static str,
    pub text: &'static str,
}

/// Fish that go round and round the same way, a little apart, and make room.
#[derive(Clone, Debug)]
pub struct Shoal {
    pub area: usize,
    /// Nose along +x.
    pub mesh: usize,
    /// A closed way, smoothed.
    pub path: Vec<Vec3>,
    pub pace: f32,
    pub count: usize,
    /// How far they string out, and how wide.
    pub long: f32,
    pub wide: f32,
    pub size: f32,
    pub seed: f32,
}

/// Living, and going nowhere: breathes, and looks round at whoever comes near.
#[derive(Clone, Debug)]
pub struct Person {
    pub area: usize,
    pub pose: Iso,
    pub body: usize,
    pub head: usize,
    /// Where the head turns, from the pose.
    pub neck: Vec3,
    /// Notices from this close.
    pub near: f32,
}

/// Somebody finely made who never stirs, not even to breathe. Kept out of the
/// place's own pieces so as to be drawn more plainly from further off.
#[derive(Clone, Debug)]
pub struct Statue {
    pub area: usize,
    pub pose: Iso,
    pub mesh: usize,
    /// Throws its shadow, from however far it is seen, so that the shadow
    /// keeps still too.
    pub cast: usize,
}

/// The same tree many times over, or one hedge: the only things that are drawn
/// with holes in them. All of its leaves are drawn close to, and fewer and
/// larger ones the further off they are, without any step in it anywhere.
#[derive(Clone, Debug)]
pub struct Grove {
    pub name: &'static str,
    /// What is wood of it: close to, and plainer from `bare` on.
    pub wood: Option<[usize; 2]>,
    pub bare: f32,
    /// Which of the world's leaves: the first, and how many. They are in no
    /// order, so that any number of them from the first on is all of it.
    pub leaves: (usize, usize),
    /// How near all of them are there, for one of full size.
    pub reach: f32,
    /// Where each stands, how large it is and how light its green.
    pub inst: Vec<(Iso, f32, f32)>,
    /// Growing on this part, going where it goes and gone when it is gone.
    pub on: Option<usize>,
}

/// A mesh repeated many times and never collided with: grass, papers, birds.
#[derive(Clone, Debug)]
pub struct Scatter {
    pub name: &'static str,
    pub mesh: usize,
    /// xyz, yaw / scale, lean x, lean z, tint
    pub inst: Vec<[Vec4; 2]>,
    pub range: f32,
    /// A plainer mesh to use beyond a distance.
    pub far: Option<(usize, f32)>,
    /// Whether it hides so much of itself that it is quicker to draw twice:
    /// broad leaves are, blades of grass are not.
    pub dense: bool,
}

/// Thin sheets of cloud that drift across the tower. Each lies along `yaw` and
/// turns about its length to keep its broad side to the eye.
#[derive(Clone, Debug)]
pub struct Veil {
    pub center: Vec3,
    /// What stands in it: something round and upright, by its middle (z; x is
    /// 0), its radius at the cloud's height, and how that grows going up. The
    /// cloud thins out where the two meet.
    pub round: Vec3,
    pub size: Vec2,
    pub yaw: f32,
    pub density: f32,
    pub seed: f32,
}

/// A way through that must stay clear. Checked by walking a player down it.
#[derive(Clone, Debug)]
pub struct Opening {
    pub name: String,
    pub path: Vec<Vec3>,
    /// Which way up whoever uses it is.
    pub up: Vec3,
}

/// Writing on something in the world: checked to fit its plate.
#[derive(Clone, Debug, Default)]
pub struct Sign {
    pub text: &'static str,
    /// Middle of the face it is written on, facing +z of the pose.
    pub pose: Iso,
    pub w: f32,
    pub h: f32,
    pub size: f32,
    /// How much of each colour it leaves of what it is on. Above one it lightens,
    /// for pale writing on something dark.
    pub ink: [f32; 3],
    /// Not there to be seen until a voice has passed over it.
    pub sung: bool,
    /// There only once this flag is set (always, if empty) ...
    pub when: &'static str,
    /// ... and only until this one is.
    pub until: &'static str,
    /// Fixed to this part, `pose` being where on it.
    pub on: Option<usize>,
}

impl Sign {
    /// Not always there, or not always in the same place.
    pub fn loose(&self) -> bool {
        !self.when.is_empty() || !self.until.is_empty() || self.on.is_some()
    }
}

#[derive(Clone, Debug, Default)]
pub struct Area {
    pub name: &'static str,
    pub title: &'static str,
    pub env: Env,
    /// The dial whose hour it is here, and the sky at any hour. `env` is then
    /// only how it is at first. Hour -1 is no hour at all.
    pub day: Option<(&'static str, fn(f32) -> Env)>,
    pub mesh: Mesh,
    pub pieces: Vec<Piece>,
    pub bvh: Bvh,
    pub lights: Vec<Light>,
    pub zones: Vec<Zone>,
    pub triggers: Vec<Trigger>,
    pub portals: Vec<Portal>,
    pub interacts: Vec<Interact>,
    pub scatter: Vec<Scatter>,
    pub groves: Vec<Grove>,
    pub veils: Vec<Veil>,
    pub openings: Vec<Opening>,
    pub signs: Vec<Sign>,
    pub beacons: Vec<Beacon>,
    pub spawn: Iso,
    /// Below this, things have fallen out of the world and are brought back.
    pub floor: f32,
    /// Below this there is nowhere to get back from: whoever lands is put back.
    pub deep: f32,
    /// Whoever comes in standing on their head is stood on their feet.
    pub upright: bool,
    /// Boxes, from one corner to the other, where nobody is meant to stand:
    /// roofs, and the backs of things. Whoever stands up there is put back.
    pub beyond: Vec<(Vec3, Vec3)>,
    /// So is whoever only falls through there on their side. Where down can be
    /// sideways by design, that is how one gets about, and this is left alone.
    pub edged: bool,
    /// And what is said about it.
    pub turned: &'static str,
    /// Roofless places let rays escape upwards.
    pub open_sky: bool,
    /// What blended ground is made of at a given x and z, for footsteps.
    pub underfoot: Option<fn(f32, f32) -> Mat>,
    /// Another pair of footsteps keeps this far behind the traveller here.
    pub second: Option<f32>,
    /// Rooms with bounced light: the box it is worked out in, and how far
    /// apart the points are at which it is.
    pub probes: Option<(Vec3, Vec3, f32)>,
    /// Coloured windows the sun falls through.
    pub panes: Vec<Pane>,
    pub steam: Vec<Steam>,
}

/// Steam off something hot, between one flag and another.
#[derive(Clone, Debug)]
pub struct Steam {
    pub pos: Vec3,
    /// How wide the thing is.
    pub size: f32,
    pub when: &'static str,
    pub until: &'static str,
}

/// One flat stretch of leaded glass, however many openings it fills.
#[derive(Clone, Debug)]
pub struct Pane {
    /// Middle of it, facing +z. The picture is measured from here in metres.
    pub pose: Iso,
    pub half: Vec2,
}

#[derive(Default)]
pub struct AreaBuilder {
    pub a: Area,
}

impl AreaBuilder {
    pub fn new(name: &'static str, title: &'static str) -> Self {
        AreaBuilder { a: Area { name, title, spawn: Iso::ID, floor: -50.0, deep: f32::MIN, ..Default::default() } }
    }

    fn push(&mut self, name: &str, support: Support, solid: bool, m: Mesh) -> &mut Piece {
        let base = self.a.mesh.verts.len() as u32;
        let first = self.a.mesh.idx.len() as u32;
        let (lo, hi) = m.bounds();
        let count = m.idx.len() as u32;
        self.a.mesh.verts.extend_from_slice(&m.verts);
        self.a.mesh.idx.extend(m.idx.iter().map(|i| i + base));
        self.a.pieces.push(Piece {
            name: name.to_string(),
            support,
            solid,
            first,
            count,
            lo,
            hi,
            plumb: false,
            far: false,
            shadowless: false,
            unseen: false,
        });
        self.a.pieces.last_mut().unwrap()
    }

    /// A solid piece: the same triangles are drawn and collided with.
    pub fn solid(&mut self, name: &str, support: Support, f: impl FnOnce(&mut Geo)) -> &mut Piece {
        let mut g = Geo::default();
        f(&mut g);
        self.push(name, support, true, g.mesh)
    }

    /// A piece you can walk through. Say so on purpose.
    pub fn ghost(&mut self, name: &str, support: Support, f: impl FnOnce(&mut Geo)) -> &mut Piece {
        let mut g = Geo::default();
        f(&mut g);
        self.push(name, support, false, g.mesh)
    }

    /// The plain shape to walk into, for a `ghost` that is finely made.
    pub fn rough(&mut self, name: &str, support: Support, f: impl FnOnce(&mut Geo)) -> &mut Piece {
        let p = self.solid(name, support, f);
        p.unseen = true;
        p
    }

    /// A doorway shaped like the opening `o`, whose own x is ignored.
    pub fn portal(&mut self, name: &str, pose: Iso, o: crate::geo::Hole) {
        self.a.portals.push(Portal {
            name: name.into(),
            pose,
            w: o.w,
            h: o.top(),
            spring: o.spring,
            rise: o.rise,
            to_area: usize::MAX,
            to_portal: usize::MAX,
            xf: Iso::ID,
            door: "",
            lid: false,
        });
    }

    /// The last doorway made is covered by this part until it moves.
    pub fn door(&mut self, part: &'static str) {
        self.a.portals.last_mut().unwrap().door = part;
    }

    pub fn interact(&mut self, i: Interact) {
        self.a.interacts.push(i);
    }

    pub fn opening(&mut self, name: &str, path: &[Vec3]) {
        self.opening_up(name, Vec3::Y, path);
    }

    /// The same, for somebody who is some other way up.
    pub fn opening_up(&mut self, name: &str, up: Vec3, path: &[Vec3]) {
        self.a.openings.push(Opening { name: name.into(), path: path.to_vec(), up });
    }

    pub fn finish(mut self) -> Area {
        let mut tris = Vec::new();
        for (pi, p) in self.a.pieces.iter().enumerate() {
            if !p.solid {
                continue;
            }
            for t in self.a.mesh.idx[p.first as usize..(p.first + p.count) as usize].chunks_exact(3) {
                let v = [t[0], t[1], t[2]].map(|i| self.a.mesh.verts[i as usize]);
                let c = v[0].color;
                tris.extend(Tri::new(v[0].p(), v[1].p(), v[2].p(), pi as u32, v[0].mat as u8, p.plumb).map(|t| Tri { tint: [c[0], c[1], c[2]], ..t }));
            }
        }
        tris.shrink_to_fit();
        self.a.bvh = Bvh::build(tris);
        self.a.mesh.verts.shrink_to_fit();
        self.a.mesh.idx.shrink_to_fit();
        self.a
    }
}
