//! The Approach: a valley at storm-dusk, and what stands at the end of it.
//!
//! The door is at the origin of x and z. The road comes to it from +z, over a
//! pass about 560 m away. Nothing here is placed by height: everything asks
//! the ground.

use super::figures::{self, ball, boulder};
use super::land::{spread, Land};
use super::{camp, cliff, emblem, front, nods, props, tower};
use crate::geo::*;
use crate::level::*;
use crate::plainer::{plainer, Plainer};
use crate::rng::{fbm2, fbm3, mix, noise2, noise3, smooth, Rng};
use crate::words;
use crate::world::World;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, SQRT_2, TAU};

/// Paved ground before the steps, and the terrace above them.
const PAD: f32 = 6.0;
const STEPS: usize = 14;
const RISE: f32 = 0.17;
const DOOR_Y: f32 = PAD + STEPS as f32 * RISE;
const STAIR_Z: f32 = 42.0;
const TREAD: f32 = 0.55;
pub const START_Z: f32 = 556.0;
const STONE: [f32; 3] = [0.74, 0.70, 0.64];

/// The road's wandering middle line.
pub fn axis(z: f32) -> f32 {
    20.0 * ((z - 90.0) * 0.0105).sin() * smooth(80.0, 200.0, z) * (1.0 - 0.6 * smooth(440.0, 560.0, z))
}

/// Height of the road.
fn grade(z: f32) -> f32 {
    PAD - 3.0 * smooth(90.0, 180.0, z) + 2.5 * smooth(230.0, 330.0, z) + 7.0 * smooth(340.0, 410.0, z) + 36.0 * smooth(395.0, 545.0, z)
}

/// Half-width of the valley floor. `u` only says which side.
pub fn width(u: f32, z: f32) -> f32 {
    let side = if u < 0.0 { 11 } else { 23 };
    let open = 74.0 + 13.0 * noise2(v2(z / 47.0, 0.0), side);
    let w = mix(open, 13.0 + 2.0 * noise2(v2(z / 13.0, 5.0), side), smooth(438.0, 536.0, z));
    mix(41.0, w, smooth(62.0, 150.0, z))
}

/// Level places for things to stand: sideways offset, z, radius.
const LEVEL: &[(f32, f32, f32)] = &[(-47.0, 165.0, 18.0), (-21.0, 126.0, 11.0), (22.0, 122.0, 11.0), (30.0, 215.0, 9.0), (12.0, 196.0, 5.0), (0.0, 552.0, 6.0)];

/// Height of the valley's lip above its floor.
fn lip(u: f32, z: f32) -> f32 {
    let near = smooth(130.0, 60.0, z);
    if u < 0.0 { mix(21.0 + 6.0 * noise2(v2(z / 38.0, 2.0), 31), 30.0, near) } else { mix(64.0 + 22.0 * noise2(v2(z / 52.0, 7.0), 32), 40.0, near) }
}

fn height(u: f32, z: f32) -> f32 {
    let x = u + axis(z);
    let p = v2(x, z);
    let a = u.abs();
    let mut h = grade(z);
    h += fbm2(p / 17.0, 3, 3) * 1.0 * smooth(3.2, 11.0, a) + fbm2(p / 58.0, 9, 3) * 2.6 * smooth(7.0, 30.0, a);
    h -= 0.10 * smooth(3.0, 2.2, a);
    let mut w = width(u, z);
    h += 3.0 * ((a - (w - 12.0)).max(0.0) / 12.0).powi(2).min(1.0);
    for &(lu, lz, r) in LEVEL {
        let d = v2(u - lu, z - lz).length();
        h = mix(grade(lz) + 0.05, h, smooth(r, r + 7.0, d));
    }
    // Sides: steeper than anyone can climb, all the way to the lip.
    let lip = lip(u, z);
    // Buttresses and clefts, which only ever make it steeper.
    let sd = if u < 0.0 { 3.0 } else { 8.0 };
    w += 4.6 * noise2(v2(z / 11.0, sd), 51) + 1.7 * noise2(v2(z / 4.3, sd), 52) + 2.4 * noise2(p / 12.5, 57);
    let d = a - w;
    let run = (d * 1.95).max(0.0);
    // Beds of rock: a steep face, then a slope still too steep to stand on.
    let bed = 6.4;
    let tilt = 2.6 * noise2(v2(z / 41.0, sd), 53) + 0.9 * noise2(p / 7.0, 54);
    let t = (run + tilt) / bed;
    let ledges = run + 0.30 * bed / TAU * (t * TAU).sin() * smooth(0.0, 4.0, run);
    // The crest is broken into crags, never a smooth line.
    let crag = 6.5 * noise2(p / 13.0, 55).abs() + 3.2 * noise2(p / 5.6, 56);
    let side = crate::sdf::smin(ledges, lip + crag * smooth(0.0, 8.0, d) + (run - lip).max(0.0) * 0.06, 2.5).max(0.0);
    let back = ((z - 575.0) * 1.95).clamp(0.0, 27.0);
    h += side.max(back);
    // Country beyond, seen but never reached.
    let far = (d - lip / 1.95).max(z - 600.0).max(0.0);
    if far > 0.0 {
        let hills = fbm2(p / 340.0, 41, 4);
        h += fbm2(p / 60.0, 43, 3) * 7.0 * smooth(0.0, 40.0, far) + (hills * 0.5 + 0.42).max(0.0) * 260.0 * smooth(80.0, 1500.0, far) - 6.0 * smooth(0.0, 120.0, far);
    }
    // Flat behind and before the doors.
    if z < 84.0 {
        let flat = smooth(84.0, 70.0, z) * smooth(w + 0.5, w - 6.0, a);
        h = mix(h, PAD - 0.35, flat);
    }
    h
}

/// How paved, grassy and rocky the ground is.
fn cover(x: f32, z: f32, slope: f32) -> [f32; 3] {
    let u = x - axis(z);
    let p = v2(x, z);
    let rock = smooth(0.50, 0.95, slope + 0.15 * fbm2(p / 5.0, 71, 2));
    let mut grass = 0.62 + 0.55 * fbm2(p / 21.0, 72, 3);
    let edge = 2.9 + 0.7 * noise2(p / 3.0, 73);
    let mut pave = smooth(edge + 0.5, edge - 0.6, u.abs()) * (0.80 + 0.55 * fbm2(p / 6.5, 74, 2)).clamp(0.0, 1.0);
    grass *= 1.0 - 0.8 * smooth(5.5, 2.5, u.abs());
    // Worn bare where people live.
    for (cu, cz, r) in [(-21.0f32, 126.0f32, 13.0f32), (22.0, 122.0, 13.0), (-34.0, 165.0, 6.0)] {
        grass *= mix(0.12, 1.0, smooth(r * 0.55, r * 1.3, v2(u - cu, z - cz).length()));
    }
    let court = smooth(88.0, 70.0, z) * smooth(44.0, 36.0, u.abs());
    pave = pave.max(court * (0.72 + 0.5 * fbm2(p / 8.0, 75, 2)).clamp(0.0, 1.0));
    [(grass * (1.0 - rock) * (1.0 - court * 0.8)).clamp(0.0, 1.0), rock, pave * (1.0 - rock)]
}

fn underfoot(x: f32, z: f32) -> Mat {
    let [grass, rock, pave] = cover(x, z, 0.0);
    if pave > 0.45 || rock > 0.5 {
        Mat::Cobble
    } else if grass > 0.55 {
        Mat::Grass
    } else {
        Mat::Earth
    }
}

struct Site {
    b: AreaBuilder,
    land: Land,
    /// Ground already spoken for: x, z, radius.
    taken: Vec<(f32, f32, f32)>,
}

impl Site {
    /// World position of an offset from the road.
    fn on(&self, u: f32, z: f32) -> Vec3 {
        let x = axis(z) + u;
        v3(x, self.land.at(x, z), z)
    }
    /// A standing thing whose footprint fits in radius `r`, set `sink` into
    /// the lowest ground beneath it.
    fn stand(&mut self, name: &str, u: f32, z: f32, yaw: f32, r: f32, sink: f32, f: impl FnOnce(&mut Geo)) -> Iso {
        let at = self.spot(u, z, yaw, r, sink);
        self.b.solid(name, Support::Rests, |g| g.place(at.p, at.q, f));
        at
    }
    /// Where such a thing would stand. Nothing else is put there afterwards.
    fn spot(&mut self, u: f32, z: f32, yaw: f32, r: f32, sink: f32) -> Iso {
        let x = axis(z) + u;
        self.taken.push((x, z, r + 0.5));
        Iso::yaw(v3(x, self.land.low(x, z, r) - sink, z), yaw)
    }
    fn free(&self, x: f32, z: f32, r: f32) -> bool {
        (x - axis(z)).abs() > r + 3.4 && self.taken.iter().all(|(a, b, q)| v2(x - a, z - b).length() > q + r)
    }
    fn say(&mut self, id: &'static str, prompt: &'static str, pos: Vec3, size: f32, reach: f32, lines: &'static [&'static str]) {
        self.b.a.interacts.push(Interact { id, verb: Verb::Listen(lines), prompt, pos, size, reach, dark: false, when: "", until: "", side: Vec3::ZERO });
    }
    fn read(&mut self, id: &'static str, prompt: &'static str, pos: Vec3, size: f32, reach: f32, dark: bool) {
        self.b.a.interacts.push(Interact { id, verb: Verb::Read(id), prompt, pos, size, reach, dark, when: "", until: "", side: Vec3::ZERO });
    }
    fn sign(&mut self, text: &'static str, pose: Iso, w: f32, h: f32, size: f32) {
        self.b.a.signs.push(Sign { text, pose, w, h, size, ink: [0.20, 0.19, 0.20], ..Default::default() });
    }
}

pub fn build() -> World {
    // Eleven people take longer than the rest of the valley together, so they
    // are made alongside it.
    let folk = std::thread::spawn(camp::folk);
    let fallen = std::thread::spawn(Fallen::new);
    let mut zs = vec![-24.0f32];
    while *zs.last().unwrap() < 606.0 {
        zs.push(zs.last().unwrap() + 1.5);
    }
    let mut step = 1.5;
    while *zs.last().unwrap() < 2800.0 {
        step *= 1.2;
        zs.push(zs.last().unwrap() + step);
    }
    let (mut z, mut step) = (-24.0f32, 1.5);
    let mut front_z = vec![];
    while z > -2400.0 {
        step *= 1.2;
        z -= step;
        front_z.push(z);
    }
    front_z.reverse();
    front_z.extend(zs);
    let land = Land::new(spread(96.0, 2700.0, 1.5), front_z, axis, height);

    let mut b = AreaBuilder::new("approach", "The Approach");
    b.a.open_sky = true;
    b.a.floor = -20.0;
    b.a.underfoot = Some(underfoot);
    b.a.env = Env {
        sun_dir: v3(-0.80, 0.27, 0.54).normalize(),
        sun: v3(1.0, 0.52, 0.22) * 8.0,
        sky: true,
        zenith: v3(0.034, 0.052, 0.084),
        horizon: v3(0.135, 0.150, 0.182),
        glow: v3(1.0, 0.43, 0.14) * 0.72,
        ground: v3(0.06, 0.056, 0.056),
        cloud_lit: v3(0.70, 0.36, 0.20),
        cloud_dark: v3(0.046, 0.057, 0.082),
        cloud_cover: 0.58,
        ambient_up: v3(0.27, 0.31, 0.41),
        ambient_down: v3(0.14, 0.115, 0.095),
        mist: v3(0.115, 0.118, 0.140),
        mist_density: 0.0020,
        mist_height: 16.0,
        mist_base: 3.0,
        air: 3400.0,
        air_pow: 1.45,
        shafts: 0.0007,
        shaft_range: 120.0,
        exposure: 1.45,
        shadow_range: 260.0,
        wind: 0.9,
        water: 0.0,
        echo: 0.10,
        weather: 0.85,
        motes: 0.5,
        night: 0.0,
        stars: 0.0,
        sea: None,
        under: None,
    };
    let mut s = Site { b, land, taken: vec![(0.0, 20.0, 46.0)] };
    {
        let l = &s.land;
        s.b.solid("ground", Support::Shell, |g| l.mesh(g, cover));
        for (side, rows) in [(-1.0f32, 50), (1.0, 84)] {
            s.b.solid("rock face", Support::Shell, |g| cliff::faces(g, l, axis, width, |u, z| lip(u, z) / 1.95 + 9.0, -22.0, 592.0, side, rows));
        }
    }

    the_front(&mut s);
    let mut w = World { name: "approach", ..Default::default() };
    pass_and_road(&mut s);
    aqueduct(&mut s);
    colossus(&mut s, fallen.join().unwrap());
    chapel(&mut s, &mut w);
    camps(&mut s, &mut w, &folk.join().unwrap());
    asides(&mut s);
    graves(&mut s);
    wild(&mut s, &mut w);

    let start = s.on(0.0, START_Z);
    let ahead = v3(0.0, 0.0, 0.0) - start;
    s.b.a.spawn = Iso::yaw(start, (-ahead.x).atan2(-ahead.z));
    triggers(&mut s);
    let mut road = vec![];
    let mut z = START_Z;
    while z > 54.0 {
        road.push(s.on(0.0, z));
        z -= 12.0;
    }
    road.push(v3(0.0, PAD, 52.0));
    road.push(v3(0.0, DOOR_Y, 38.0));
    road.push(v3(0.0, DOOR_Y, 6.0));
    s.b.opening("the road", &road);

    let (inside, wicks) = front::threshold();
    w.wicks.extend(wicks);
    w.areas = vec![s.b.finish(), inside.finish()];
    grow_grass(&mut w, &s.land, &s.taken);
    w.link((0, "door"), (1, "door"));
    w
}

fn the_front(s: &mut Site) {
    let sill = v3(0.0, DOOR_Y, 0.0);
    let b = &mut s.b;
    b.solid("terrace", Support::Rests, |g| {
        g.split = 4.0;
        g.mat(Mat::Carved, STONE.map(|c| c * 0.92));
        // Solid at the back and out to the sides; the rest is a bed for flags.
        g.boxy(v3(-62.0, PAD - 4.0, -6.0), v3(62.0, DOOR_Y, PAVED.2));
        for x in [-1.0f32, 1.0] {
            let (p, q) = (PAVED.0 * x, 62.0 * x);
            g.boxy(v3(p.min(q), PAD - 4.0, PAVED.2), v3(p.max(q), DOOR_Y, STAIR_Z));
        }
        g.boxy(v3(-PAVED.0, PAD - 4.0, PAVED.2), v3(PAVED.0, DOOR_Y - 0.2, STAIR_Z));
        g.mat(Mat::Earth, [0.17, 0.145, 0.115]);
        g.boxy(v3(-PAVED.0, DOOR_Y - 0.3, PAVED.2), v3(PAVED.0, DOOR_Y - BED, STAIR_Z - 0.3));
        g.split = 1e9;
        pave(g);
    });
    b.solid("steps", Support::Rests, |g| {
        g.mat(Mat::Carved, STONE);
        let hw = 21.0;
        let n = 21;
        // Two of them are below the paving's own level, because the ground in
        // front has worn down to there.
        for i in -2..STEPS as i32 - 1 {
            let top = PAD + RISE * (i + 1) as f32;
            let (z1, z0) = (STAIR_Z + TREAD * (STEPS as i32 - 1 - i) as f32, STAIR_Z - 0.2);
            // Hollowed in the middle by all the people who went up to knock.
            let worn = |x: f32| top - 0.045 * (-(x / 3.2).powi(2)).exp();
            for k in 0..n {
                let (a, c) = (-hw + 2.0 * hw * k as f32 / n as f32, -hw + 2.0 * hw * (k + 1) as f32 / n as f32);
                g.quad(v3(a, worn(a), z1), v3(c, worn(c), z1), v3(c, worn(c), z0), v3(a, worn(a), z0));
                g.quad(v3(a, PAD - 1.0, z1), v3(c, PAD - 1.0, z1), v3(c, worn(c), z1), v3(a, worn(a), z1));
            }
            for x in [-hw, hw] {
                let (p, q) = (if x < 0.0 { z0 } else { z1 }, if x < 0.0 { z1 } else { z0 });
                g.quad(v3(x, PAD - 1.0, p), v3(x, PAD - 1.0, q), v3(x, top, q), v3(x, top, p));
            }
        }
    });
    b.ghost("leaves", Support::Rests, litter);
    b.solid("candle ends", Support::Rests, |g| {
        // Left by people who had asked, and thought it might help.
        let mut r = Rng::new(812);
        for (x, z, n) in [(-15.9f32, 23.0f32, 5usize), (15.7, 31.5, 4), (9.5, 7.2, 4), (-5.6, 5.2, 3)] {
            for i in 0..n {
                let (h, w) = (r.range(0.02, 0.09), r.range(0.022, 0.034));
                g.at(v3(x + 0.14 * i as f32 * (0.5 + r.f()), DOOR_Y - 0.004, z + 0.16 * r.s()), |g| {
                    g.mat(Mat::Wax, [0.62, 0.55, 0.42]);
                    g.lathe(&[v2(0.0, 0.0), v2(w * 2.1, 0.0), v2(w * 1.9, 0.006), v2(w * 1.05, 0.012), v2(w, h), v2(w * 0.7, h - 0.008), v2(0.0, h - 0.010)], 11);
                    g.mat(Mat::Ash, [0.03, 0.03, 0.03]);
                    g.bar(v3(0.0, h - 0.012, 0.0), v3(0.003, h + 0.010, 0.002), 0.0022, 0.0016, 5);
                });
            }
        }
    });
    for x in [-22.4f32, 22.4] {
        b.solid("stair wall", Support::Rests, |g| {
            g.mat(Mat::Carved, STONE);
            g.bevel(v3(x - 1.4, PAD - 2.0, STAIR_Z - 1.0), v3(x + 1.4, DOOR_Y + 1.1, STAIR_Z + 8.8), 0.10);
            g.bevel(v3(x - 1.6, DOOR_Y + 1.1, STAIR_Z - 1.2), v3(x + 1.6, DOOR_Y + 1.45, STAIR_Z + 9.0), 0.08);
            // A dead brazier at the foot.
            g.at(v3(x, DOOR_Y + 1.45, STAIR_Z + 7.4), |g| {
                g.mat(Mat::Iron, [0.34, 0.27, 0.22]);
                g.lathe(&[v2(0.0, 0.0), v2(0.55, 0.0), v2(0.50, 0.12), v2(0.16, 0.25), v2(0.14, 0.9), v2(0.72, 1.25), v2(0.90, 1.75), v2(0.82, 1.75), v2(0.62, 1.35), v2(0.0, 1.28)], 16);
                g.mat(Mat::Ash, [0.16, 0.15, 0.14]);
                g.lathe(&[v2(0.70, 1.45), v2(0.4, 1.62), v2(0.0, 1.68)], 10);
            });
        });
    }
    b.solid("great doors", Support::Rests, |g| g.at(sill, |g| front::doors(g, 32.0, 61.95, false, STONE)));
    b.solid("porch", Support::Rests, |g| g.at(sill, |g| front::porch(g, STONE)));
    // Walls either side, running into the rock.
    for x in [-1.0f32, 1.0] {
        b.solid("curtain wall", Support::Rests, |g| g.at(sill, |g| {
            g.mat(Mat::Ashlar, STONE.map(|c| c * 0.95));
            g.split = 6.0;
            let holes: Vec<Hole> = (0..3).map(|k| Hole { x: x * (35.5 + 7.0 * k as f32), w: 2.2, sill: 9.0, spring: 19.0, rise: 1.7 }).collect();
            let (a, c) = if x < 0.0 { (-60.0, -26.0) } else { (26.0, 60.0) };
            g.at(v3(0.0, 0.0, -1.0), |g| g.wall(a, c, -4.0, 27.0, 5.0, &holes));
            g.split = 1e9;
            g.mat(Mat::Wax, tower::DARK);
            for o in &holes {
                g.quad(v3(o.x - 1.1, o.sill, -2.6), v3(o.x + 1.1, o.sill, -2.6), v3(o.x + 1.1, o.top(), -2.6), v3(o.x - 1.1, o.top(), -2.6));
            }
            g.mat(Mat::Carved, STONE);
            for o in &holes {
                g.arch_trim(*o, 1.5, &trim_section(0.0, 0.35, 0.3), 10);
            }
            g.boxy(v3(a, 26.2, -3.6), v3(c, 27.4, 2.1));
            let mut q = a + 1.0;
            while q < c - 1.6 {
                g.boxy(v3(q, 27.4, 0.9), v3(q + 1.7, 29.4, 2.0));
                q += 3.0;
            }
        }));
    }
    // The tower. Its foot is solid; the rest is only ever looked at.
    let ts = tower::tiers(62.0);
    let mid = v3(0.0, DOOR_Y, -103.0);
    b.solid("foot of the spire", Support::Rests, |g| {
        g.mat(Mat::Ashlar, STONE);
        g.at(mid, |g| tower::tier(g, &ts[0], 0, true));
        // What it all stands on, out of sight.
        g.boxy(v3(-118.0, PAD - 24.0, mid.z - 118.0), v3(118.0, DOOR_Y - 0.03, -5.5));
    });
    let far = b.ghost("the spire", Support::Floats, |g| {
        g.at(mid, |g| {
            for (i, t) in ts.iter().enumerate().skip(1) {
                tower::tier(g, t, i, false);
            }
        })
    });
    far.far = true;

    // The two who stand either side of the door.
    let k = 4.2;
    let fig = figures::hooded(0.066);
    for x in [-1.0f32, 1.0] {
        let at = v3(x * 25.0, DOOR_Y, 27.0);
        b.solid("plinth", Support::Rests, |g| g.at(at, |g| {
            g.mat(Mat::Ashlar, STONE);
            g.split = 5.0;
            g.boxy(v3(-8.2, -1.0, -8.4), v3(8.2, 4.2, 12.4));
            g.split = 1e9;
            g.mat(Mat::Carved, STONE);
            g.bevel(v3(-8.8, -0.5, -9.0), v3(8.8, 0.9, 13.0), 0.18);
            g.bevel(v3(-9.3, 4.0, -9.3), v3(9.3, 5.0, 13.0), 0.2);
        }));
        b.solid("colossus", Support::Rests, |g| g.at(at + v3(0.0, 4.85, 0.0), |g| {
            g.with(Affine3A::from_scale(Vec3::splat(k)), |g| {
                g.mat(Mat::Carved, STONE);
                g.add_dyed(&fig);
                figures::hood_shade(g);
            });
            // A measuring rod, headed with the sun.
            g.mat(Mat::Bronze, [0.36, 0.33, 0.28]);
            let z = 2.42 * k;
            g.at(v3(0.0, 0.0, z), |g| {
                g.lathe(&[v2(0.0, 0.0), v2(1.0, 0.0), v2(0.9, 0.5), v2(0.42, 0.9), v2(0.36, 45.6), v2(0.6, 46.0), v2(0.0, 46.4)], 10);
                for h in 1..11 {
                    g.at(v3(0.0, 4.1 * h as f32, 0.0), |g| g.lathe(&[v2(0.37, -0.2), v2(0.55, 0.0), v2(0.37, 0.2)], 10));
                }
                g.at(v3(0.0, 49.0, 0.0), sun_ring);
            });
        }));
    }
    // The petition, on its own stone.
    let at = Iso::yaw(v3(8.6, DOOR_Y, 6.6), -0.45);
    b.solid("petition stone", Support::Rests, |g| g.place(at.p, at.q, |g| {
        g.mat(Mat::Carved, STONE);
        g.bevel(v3(-0.62, -0.1, -0.28), v3(0.62, 0.28, 0.28), 0.04);
        g.bevel(v3(-0.50, 0.28, -0.16), v3(0.50, 1.95, 0.16), 0.04);
        g.mat(Mat::Bronze, [0.50, 0.38, 0.24]);
        g.bevel(v3(-0.37, 1.02, 0.14), v3(0.37, 1.80, 0.20), 0.015);
        g.mat(Mat::Paper, [0.80, 0.74, 0.60]);
        g.boxy(v3(-0.31, 1.08, 0.19), v3(0.31, 1.74, 0.206));
        g.mat(Mat::Ash, [0.16, 0.13, 0.12]);
        for i in 0..13 {
            let y = 1.68 - 0.034 * i as f32;
            let l = [0.50, 0.53, 0.47, 0.52, 0.30][i % 5];
            g.quad(v3(-0.26, y - 0.010, 0.2075), v3(-0.26 + l, y - 0.010, 0.2075), v3(-0.26 + l, y, 0.2075), v3(-0.26, y, 0.2075));
        }
        g.mat(Mat::Ash, [0.30, 0.08, 0.06]);
        for i in 0..2 {
            let y = 1.18 - 0.045 * i as f32;
            g.quad(v3(-0.20, y - 0.014, 0.2075), v3(0.24 - 0.12 * i as f32, y - 0.008, 0.2075), v3(0.24 - 0.12 * i as f32, y + 0.006, 0.2075), v3(-0.20, y, 0.2075));
        }
    }));
    b.a.interacts.push(Interact { id: "petition", verb: Verb::Read("petition"), prompt: "Read the petition", pos: at.point(v3(0.0, 1.41, 0.21)), size: 0.38, reach: 2.5, dark: false, when: "", until: "", side: Vec3::ZERO });
    b.solid("fallen blocks", Support::Rests, |g| {
        g.at(v3(-14.0, DOOR_Y, 8.0), |g| front::fallen_blocks(g, 5, 7, 2.6, STONE));
        g.at(v3(15.0, DOOR_Y, 15.0), |g| front::fallen_blocks(g, 8, 5, 2.2, STONE));
    });
    let (pose, o) = front::gate_pose(sill, false);
    b.portal("door", pose, o);
    b.opening("great door", &[pose.point(v3(0.0, 0.0, 5.0)), pose.point(v3(0.0, 0.0, 1.0)), pose.point(v3(0.0, 0.0, -1.6))]);

    // Cloud crossing it, and one window.
    for (h, x, size, yaw, d, seed) in [
        (520.0, 60.0, v2(560.0, 70.0), 0.25, 0.75, 0.13),
        (930.0, -120.0, v2(760.0, 110.0), -0.2, 0.85, 0.47),
        (1750.0, 90.0, v2(1300.0, 190.0), 0.1, 0.8, 0.71),
        (2900.0, -200.0, v2(2100.0, 330.0), 0.0, 0.75, 0.29),
    ] {
        let r = tower::radius(h - DOOR_Y);
        let round = v3(mid.z, r, (tower::radius(h - DOOR_Y + 40.0) - r) / 40.0);
        b.a.veils.push(Veil { center: v3(x, h, 30.0 + h * 0.05), round, size, yaw, density: d, seed });
    }
    b.a.beacons.push(Beacon { flag: "chapel-lit", pos: v3(17.0, 815.0, -12.0), size: 15.0, color: v3(1.0, 0.62, 0.26) * 1.3, reach: 0.0 });
}

/// The sun that heads each colossus's rod.
/// The paved part of the terrace: how far out to each side, how thick the
/// roundel's square is round the middle line, and how near the wall.
const PAVED: (f32, f32, f32) = (40.0, 4.5, 0.8);
/// How deep the joints are.
const BED: f32 = 0.032;

/// One stone of a pavement, given by its corners in x and z. Its edges are
/// knocked off, and sit down in the joint.
fn flag(g: &mut Geo, y: f32, gap: f32, corners: &[Vec2]) {
    let n = corners.len();
    let mut corners = corners.to_vec();
    if (0..n).map(|i| corners[i].perp_dot(corners[(i + 1) % n])).sum::<f32>() < 0.0 {
        corners.reverse();
    }
    let inset = |by: f32| -> Vec<Vec2> {
        (0..n)
            .map(|i| {
                let (a, p, c) = (corners[(i + n - 1) % n], corners[i], corners[(i + 1) % n]);
                let (d, e) = ((p - a).normalize_or(Vec2::X), (c - p).normalize_or(Vec2::X));
                let (m, k) = (v2(-d.y, d.x), v2(-e.y, e.x));
                p + (m + k) * by / (1.0 + m.dot(k)).max(0.3)
            })
            .collect()
    };
    let (low, top) = (inset(gap), inset(gap + 0.014));
    let at = |p: Vec2, h: f32| v3(p.x, h, p.y);
    // Cut up from the corners inwards, since not every stone is square.
    let mut left: Vec<Vec2> = top.clone();
    while left.len() > 2 {
        let m = left.len();
        let ear = (0..m).find(|&i| {
            let (a, b, c) = (left[(i + m - 1) % m], left[i], left[(i + 1) % m]);
            (b - a).perp_dot(c - b) > 0.0 && !left.iter().any(|p| (b - a).perp_dot(*p - a) > 1e-6 && (c - b).perp_dot(*p - b) > 1e-6 && (a - c).perp_dot(*p - c) > 1e-6)
        });
        let i = ear.unwrap_or(0);
        g.tri(at(left[(i + m - 1) % m], y), at(left[(i + 1) % m], y), at(left[i], y));
        left.remove(i);
    }
    for i in 0..n {
        let j = (i + 1) % n;
        g.quad(at(low[j], y - BED), at(low[i], y - BED), at(top[i], y), at(top[j], y));
    }
}

/// The terrace: a way of big square flags up the middle to the doors, with the
/// sun let into it, and whatever came out of the quarry to either side.
fn pave(g: &mut Geo) {
    let mut r = Rng::new(4242);
    let (side, half, back) = PAVED;
    let front = STAIR_Z;
    let rect = |x0: f32, z0: f32, x1: f32, z1: f32| [v2(x0, z0), v2(x1, z0), v2(x1, z1), v2(x0, z1)];
    let stone = |r: &mut Rng, k: f32| {
        let (l, warm) = (k * r.range(0.80, 1.06), r.range(-0.03, 0.03));
        [STONE[0] * l * (1.0 + warm), STONE[1] * l, STONE[2] * l * (1.0 - warm)]
    };
    const DARK: [f32; 3] = [0.27, 0.25, 0.235];
    // The edge that the steps come up to.
    let mut x = -side;
    while x < side - 0.01 {
        let to = if side - x < 3.4 { side } else { x + r.range(1.6, 2.4) };
        g.mat(Mat::Carved, stone(&mut r, 1.0));
        // Square at the very edge: a foot catches on anything sloped.
        flag(g, DOOR_Y, 0.004, &rect(x, front - 0.62, to, front - 0.020));
        g.boxy(v3(x + 0.004, DOOR_Y - 0.25, front - 0.036), v3(to - 0.004, DOOR_Y, front - 0.001));
        x = to;
    }
    let front = front - 0.62;
    // Up the middle, square on, with a dark line down each side.
    let (sun0, sun1) = (24.0 - half, 24.0 + half);
    for (z0, z1) in [(back, sun0), (sun1, front)] {
        let rows = ((z1 - z0) / 1.5).round() as usize;
        let deep = (z1 - z0) / rows as f32;
        for j in 0..rows {
            let z = z0 + deep * j as f32;
            // Each row breaks its joints over the last.
            let mut cuts = vec![-half];
            let first = if j % 2 == 0 { 1.5 } else { 0.75 };
            let mut x = -half + first;
            while x < half - 0.1 {
                cuts.push(x);
                x += 1.5;
            }
            cuts.push(half);
            for w in cuts.windows(2) {
                // Paler where they have been walked on the most.
                let mid = 1.0 + 0.10 * (-((w[0] + w[1]) * 0.5 / 1.6).powi(2)).exp();
                g.mat(Mat::Carved, stone(&mut r, 1.04 * mid));
                flag(g, DOOR_Y, 0.005, &rect(w[0], z, w[1], z + deep));
            }
        }
    }
    for s in [-1.0f32, 1.0] {
        let n = ((front - back) / 1.9).round() as usize;
        for j in 0..n {
            let (a, c) = (mix(back, front, j as f32 / n as f32), mix(back, front, (j + 1) as f32 / n as f32));
            g.mat(Mat::Carved, DARK.map(|c| c * r.range(0.85, 1.15)));
            let (p, q) = (s * half, s * (half + 0.42));
            flag(g, DOOR_Y, 0.004, &rect(p.min(q), a, p.max(q), c));
        }
    }
    sun(g, v2(0.0, 24.0), half, &mut r);
    // Either side: courses that were laid by eye, and have moved since.
    let step = half + 0.42;
    for s in [-1.0f32, 1.0] {
        let mut z = back;
        while z < front - 0.01 {
            let to = if front - z < 1.6 { front } else { z + r.range(0.72, 1.25) };
            let mut x = step;
            while x < side - 0.01 {
                let out = if side - x < 2.4 { side } else { x + r.range(0.75, 1.95) };
                // Not where a plinth is already standing.
                let under = x > 16.8 && out < 33.2 && z > 18.8 && to < 39.2;
                if !under {
                    one(g, &mut r, [s * x, s * out], [z, to], stone);
                }
                x = out;
            }
            z = to;
        }
    }

    /// One flag of the rough sort: whole, sunk or cracked across.
    fn one(g: &mut Geo, r: &mut Rng, x: [f32; 2], z: [f32; 2], stone: impl Fn(&mut Rng, f32) -> [f32; 3]) {
        let (x0, x1) = (x[0].min(x[1]), x[0].max(x[1]));
        let what = r.f();
        g.mat(Mat::Carved, stone(r, 0.93));
        let y = DOOR_Y + r.range(-0.007, 0.003) - if what < 0.07 { 0.012 } else { 0.0 };
        let gap = r.range(0.005, 0.012);
        if what < 0.18 {
            let (a, c) = (mix(x0, x1, r.range(0.25, 0.75)), mix(x0, x1, r.range(0.25, 0.75)));
            let m = v2((a + c) * 0.5 + 0.06 * r.s(), mix(z[0], z[1], r.range(0.35, 0.65)));
            flag(g, y, gap * 0.6, &[v2(x0, z[0]), v2(a, z[0]), m, v2(c, z[1]), v2(x0, z[1])]);
            flag(g, y - 0.005, gap * 0.6, &[v2(x1, z[1]), v2(c, z[1]), m, v2(a, z[0]), v2(x1, z[0])]);
        } else {
            flag(g, y, gap, &[v2(x0, z[0]), v2(x1, z[0]), v2(x1, z[1]), v2(x0, z[1])]);
        }
    }
}

/// The sun, let into a square of paving in dark and light stone.
fn sun(g: &mut Geo, c: Vec2, half: f32, r: &mut Rng) {
    let on = |a: f32, k: f32| c + v2(a.cos(), a.sin()) * k;
    let light = |r: &mut Rng| STONE.map(|c| c * r.range(0.98, 1.12));
    let dark = |r: &mut Rng| [0.27f32, 0.25, 0.235].map(|c| c * r.range(0.85, 1.15));
    let edge = half - 0.10;
    // The corners, each in one piece with the arc cut out of it.
    for k in 0..4 {
        let a = TAU * k as f32 / 4.0;
        let turn = Vec2::from_angle(a);
        let mut p = vec![c + turn.rotate(v2(half, half))];
        p.push(c + turn.rotate(v2(0.0, half)));
        p.extend((0..=8).rev().map(|i| on(a + TAU * i as f32 / 32.0, edge)));
        p.push(c + turn.rotate(v2(half, 0.0)));
        g.mat(Mat::Carved, light(r).map(|c| c * 0.92));
        flag(g, DOOR_Y, 0.004, &p);
    }
    let ring = |g: &mut Geo, r0: f32, r1: f32, n: usize, m: Mat, tint: &mut dyn FnMut(usize) -> [f32; 3]| {
        for i in 0..n {
            let (a, b) = (TAU * i as f32 / n as f32, TAU * (i + 1) as f32 / n as f32);
            g.mat(m, tint(i));
            let mut p: Vec<Vec2> = (0..=3).map(|j| on(mix(a, b, j as f32 / 3.0), r1)).collect();
            p.extend((0..=3).rev().map(|j| on(mix(a, b, j as f32 / 3.0), r0)));
            flag(g, DOOR_Y, 0.004, &p);
        }
    };
    ring(g, edge - 0.62, edge, 24, Mat::Carved, &mut |_| light(r));
    ring(g, edge - 0.84, edge - 0.62, 16, Mat::Carved, &mut |_| dark(r));
    let (tip, root) = (edge - 0.84, 1.30);
    // Sixteen rays, long and short, and the pale stone between them.
    let n = 16;
    let reach = |i: usize| if i % 2 == 0 { tip - 0.10 } else { tip - 0.85 };
    for i in 0..n {
        let (a, w) = (TAU * i as f32 / n as f32, TAU * 0.5 / n as f32);
        g.mat(Mat::Carved, dark(r));
        flag(g, DOOR_Y, 0.003, &[on(a, root), on(a + w * 0.92, root), on(a, reach(i)), on(a - w * 0.92, root)]);
        // Between this ray and the next.
        g.mat(Mat::Carved, light(r));
        let b = a + 2.0 * w;
        let mut p = vec![on(a + w, root), on(b, reach(i + 1))];
        p.extend((0..=3).rev().map(|j| on(mix(a, b, j as f32 / 3.0), tip)));
        p.push(on(a, reach(i)));
        flag(g, DOOR_Y, 0.003, &p);
    }
    ring(g, 1.02, root, 12, Mat::Carved, &mut |_| light(r));
    // Yellow stone, not metal: metal only shows the dark sky from here.
    g.mat(Mat::Carved, [0.66, 0.47, 0.22]);
    let p: Vec<Vec2> = (0..28).map(|i| on(TAU * i as f32 / 28.0, 1.02)).collect();
    flag(g, DOOR_Y, 0.004, &p);
}

/// Dead leaves, blown into the corners and staying there.
fn litter(g: &mut Geo) {
    let mut r = Rng::new(77);
    g.mat(Mat::Cloth, [1.0; 3]);
    for _ in 0..620 {
        // Up against the plinths, the stair walls and the doors, and a few out in the open.
        let s = if r.chance(0.5) { 1.0f32 } else { -1.0 };
        let near = r.f().powi(3);
        let (x, z) = match r.int(6) {
            0 | 1 => (15.98 - 2.2 * near, r.range(18.4, 39.8)),
            2 => (r.range(16.4, 21.0), 41.0 - 0.8 * near),
            3 => (r.range(6.5, 15.0), 1.0 + 1.6 * near),
            4 => (r.range(17.0, 33.0), 17.8 - 1.4 * near),
            _ => (r.range(0.0, 15.0), r.range(2.0, 41.0)),
        };
        let (l, a) = (r.range(0.022, 0.045), r.f() * TAU);
        let d = v3(a.cos(), 0.0, a.sin()) * l;
        let e = v3(-a.sin(), 0.0, a.cos()) * l * r.range(0.45, 0.7);
        let c = v3(s * x, DOOR_Y - 0.004, z);
        let curl = r.range(0.2, 0.6) * l;
        let c = c - Vec3::Y * curl * 0.5;
        let k = r.range(0.6, 1.2);
        g.mat(Mat::Cloth, [0.26 * k, r.range(0.12, 0.18) * k, 0.06 * k]);
        let (tip, foot) = (c + d + Vec3::Y * curl, c - d + Vec3::Y * curl * 0.5);
        for (p, m, n) in [(c + e + Vec3::Y * curl * 0.8, tip, foot), (c - e + Vec3::Y * curl * 0.6, foot, tip)] {
            g.tri(m, n, p);
            g.tri(n, m, p);
        }
    }
}

fn sun_ring(g: &mut Geo) {
    let ring: Vec<Vec3> = (0..24).map(|i| {
        let a = TAU * i as f32 / 24.0;
        v3(a.cos() * 2.7, a.sin() * 2.7, 0.0)
    }).collect();
    g.sweep(&ngon(6, 0.30, 0.0), &ring, Vec3::Z, true, false);
    for i in 0..8 {
        let a = TAU * i as f32 / 8.0;
        let d = v3(a.cos(), a.sin(), 0.0);
        g.bar(d * 0.7, d * 2.7, 0.16, 0.16, 5);
    }
    g.with(Affine3A::from_scale(v3(0.95, 0.95, 0.4)), |g| ball(g, 14));
}

fn milestone(s: &mut Site, id: &'static str, u: f32, z: f32, yaw: f32) {
    let at = s.stand("milestone", u, z, yaw, 0.35, 0.25, |g| {
        g.mat(Mat::Carved, STONE);
        g.bevel(v3(-0.52, 0.0, -0.24), v3(0.52, 0.45, 0.24), 0.03);
        g.at(v3(0.0, 0.45, 0.0), |g| g.wall_top(-0.44, 0.44, 0.0, 0.30, &[], &|x| 0.98 + 0.17 * (1.0 - (x / 0.44f32).powi(2)).max(0.0).sqrt(), 10));
    });
    s.sign("TO THE SPIRE\nONE HOUR", Iso::new(at.point(v3(0.0, 1.03, 0.152)), at.q), 0.86, 0.44, 0.115);
    s.read(id, "Read the milestone", at.point(v3(0.0, 1.0, 0.16)), 0.42, 2.6, false);
}

fn pass_and_road(s: &mut Site) {
    // The way back is under a landslide.
    let rocks: Vec<Mesh> = (0..6).map(|i| boulder(100 + i)).collect();
    let mut r = Rng::new(77);
    for i in 0..26 {
        let u = -15.0 + 30.0 * (i % 9) as f32 / 8.0 + r.s() * 1.2;
        let z = 566.0 + 4.2 * (i / 9) as f32 + r.s();
        let size = r.range(3.2, 5.6);
        let m = &rocks[r.int(6)];
        let q = Quat::from_rotation_y(r.f() * TAU) * Quat::from_rotation_x(r.s() * 0.5);
        s.stand("landslide", u, z, 0.0, size * 0.35, 0.3, |g| {
            g.with(Affine3A::from_scale_rotation_translation(Vec3::splat(size), q, v3(0.0, size * 0.30, 0.0)), |g| {
                g.mat(Mat::Rock, [1.0; 3]);
                g.add_dyed(m)
            })
        });
    }
    milestone(s, "milestone", 4.0, 538.0, -0.35);
    milestone(s, "milestone-2", -4.4, 352.0, 0.35);
    milestone(s, "milestone-3", 4.6, 92.0, -0.35);

    // Kerbs, heaved slabs and stones along the road.
    s.b.solid("kerb", Support::Rests, |g| {
        let mut r = Rng::new(15);
        let mut z = 540.0;
        while z > 90.0 {
            for side in [-1.0f32, 1.0] {
                if r.chance(0.42) {
                    let u = side * (3.05 + 0.12 * r.s());
                    let x = axis(z) + u;
                    let (l, h) = (r.range(0.45, 0.75), r.range(0.16, 0.30));
                    let y = s.land.low(x, z, 0.4);
                    g.mat(Mat::Carved, STONE.map(|c| c * r.range(0.70, 0.85)));
                    let turn = ((axis(z + 1.0) - axis(z - 1.0)) * 0.5).atan();
                    g.place(v3(x, y - 0.14, z), Quat::from_rotation_y(turn + 0.12 * r.s()) * Quat::from_rotation_z(0.10 * r.s()), |g| g.bevel(v3(-0.16, 0.0, -l), v3(0.16, 0.14 + h, l), 0.035));
                }
            }
            z -= 1.9;
        }
    });

    // Saints of the road, or what is left of them.
    let small = figures::hooded(0.10);
    let bare = figures::hooded_part(0.10, -1.0, 7.3);
    for (i, (u, z, state)) in [(-6.6f32, 500.0f32, 1u8), (6.8, 478.0, 0), (-7.0, 456.0, 2), (7.2, 436.0, 1), (-7.4, 384.0, 2), (7.6, 372.0, 1)].into_iter().enumerate() {
        let yaw = if u < 0.0 { FRAC_PI_2 - 0.5 } else { -FRAC_PI_2 + 0.5 };
        s.stand("saint's plinth", u, z, yaw, 0.9, 0.35, |g| {
            g.mat(Mat::Carved, STONE);
            g.bevel(v3(-0.95, 0.0, -0.95), v3(0.95, 0.75, 0.95), 0.05);
            g.bevel(v3(-0.72, 0.75, -0.72), v3(0.72, 1.50, 0.72), 0.05);
            if state < 2 {
                g.at(v3(0.0, 1.47, -0.1), |g| g.with(Affine3A::from_scale(Vec3::splat(0.31)), |g| {
                    figures::set(g, if state == 0 { &small } else { &bare }, [0.86, 0.80, 0.72]);
                    if state == 0 {
                        figures::hood_shade(g);
                    }
                }));
            }
        });
        if state == 2 {
            let lie = Quat::from_rotation_y(0.7 + i as f32) * Quat::from_rotation_x(-FRAC_PI_2) * Quat::from_rotation_y(0.5);
            s.stand("fallen saint", u + u.signum() * 3.2, z - 2.6, 0.0, 0.9, 0.18, |g| {
                g.with(Affine3A::from_scale_rotation_translation(Vec3::splat(0.31), lie, v3(0.0, 0.46, 0.0)), |g| {
                    g.mat(Mat::Carved, STONE);
                    g.at(v3(0.0, -4.0, 0.0), |g| g.add_dyed(&small))
                })
            });
        }
    }
    // A cart that got this far.
    s.stand("cart", 5.6, 420.0, 0.5, 2.2, 0.10, |g| {
        let wood = [0.38, 0.30, 0.23];
        g.place(v3(0.0, 0.62, 0.0), Quat::from_rotation_z(-0.22), |g| {
            g.mat(Mat::Wood, wood);
            g.boxy(v3(-0.75, 0.0, -1.5), v3(0.75, 0.07, 1.3));
            for x in [-0.75f32, 0.70] {
                g.boxy(v3(x, 0.07, -1.5), v3(x + 0.05, 0.42, 1.3));
            }
            g.boxy(v3(-0.75, 0.07, 1.25), v3(0.75, 0.42, 1.3));
            g.bar(v3(-1.0, -0.03, 0.0), v3(1.0, -0.03, 0.0), 0.05, 0.05, 7);
            for x in [-0.55f32, 0.55] {
                g.bar(v3(x, 0.03, -1.4), v3(x * 0.8, -0.75, -3.3), 0.045, 0.035, 6);
            }
            wheel(g, v3(-0.95, -0.03, 0.0), Quat::from_rotation_z(FRAC_PI_2));
        });
    });
    s.stand("cart wheel", 7.3, 419.2, 0.0, 0.6, 0.06, |g| wheel(g, v3(0.0, 0.10, 0.0), Quat::IDENTITY));
}

fn wheel(g: &mut Geo, at: Vec3, q: Quat) {
    g.place(at, q, |g| {
        g.mat(Mat::Wood, [0.34, 0.27, 0.21]);
        let ring: Vec<Vec3> = (0..18).map(|i| {
            let a = TAU * i as f32 / 18.0;
            v3(a.cos() * 0.56, 0.0, a.sin() * 0.56)
        }).collect();
        g.sweep(&[v2(-0.035, -0.04), v2(0.035, -0.04), v2(0.035, 0.04), v2(-0.035, 0.04)], &ring, Vec3::Y, true, false);
        for i in 0..8 {
            let a = TAU * i as f32 / 8.0;
            g.bar(Vec3::ZERO, v3(a.cos() * 0.55, 0.0, a.sin() * 0.55), 0.022, 0.022, 5);
        }
        g.at(v3(0.0, -0.09, 0.0), |g| g.lathe(&[v2(0.0, 0.0), v2(0.08, 0.0), v2(0.08, 0.18), v2(0.0, 0.18)], 8));
    });
}

fn aqueduct(s: &mut Site) {
    let z = 408.0;
    let x0 = axis(z);
    let deck = grade(z) + 24.0;
    let base = grade(z) - 5.0;
    let pitch = 14.5;
    for side in [-1.0f32, 1.0] {
        s.b.solid("aqueduct", Support::Rests, |g| {
            let stone = STONE.map(|c| c * 0.92);
            g.mat(Mat::Ashlar, stone);
            g.split = 5.0;
            let first = 8.6;
            let half = 1.8;
            let spring = deck - 8.6;
            let holes: Vec<Hole> = (1..6)
                .map(|k| Hole { x: side * (first + pitch * (k as f32 + 0.5)), w: pitch - half * 2.0, sill: base, spring, rise: 1.0 })
                .collect();
            let (a, b) = (first + pitch - half, first + pitch * 6.0 + half);
            let (a, b) = if side < 0.0 { (-b, -a) } else { (a, b) };
            g.at(v3(x0, 0.0, z), |g| {
                g.wall_top(a, b, base, 2.6, &holes, &|_| deck, 1);
                // The pier by the road, standing on its own.
                let x = side * first;
                let snag = |q: f32| spring + 1.4 + 1.5 * noise2(v2(q * 1.1, side * 7.0), 5) - side * (q - x) * 0.55;
                g.wall_top(x - half, x + half, base, 2.6, &[], &snag, 7);
                // Broken ribs that still reach for each other.
                g.mat(Mat::Carved, stone);
                let r = pitch * 0.5 - half;
                for (from, dir, n) in [(side * (first + pitch - half), -side, 9), (side * (first + half), side, 5), (side * (first - half), -side, 4)] {
                    let path: Vec<Vec3> = (0..n)
                        .map(|i| {
                            let t = i as f32 * 0.115;
                            v3(from + dir * (r - (r + 0.6) * t.cos()), spring - 0.2 + (r + 0.6) * t.sin(), 0.0)
                        })
                        .collect();
                    g.sweep(&[v2(-0.65, -1.28), v2(0.65, -1.28), v2(0.65, 1.28), v2(-0.65, 1.28)], &path, Vec3::Z, false, true);
                }
                g.mat(Mat::Carved, STONE);
                for zz in [-1.55f32, 1.0] {
                    g.boxy(v3(a, deck - 0.9, zz), v3(b, deck + 1.1, zz + 0.55));
                }
                for k in 0..=6 {
                    let x = side * (first + pitch * k as f32);
                    g.mat(Mat::Carved, STONE);
                    g.bevel(v3(x - half - 0.3, spring - 0.6, -1.65), v3(x + half + 0.3, spring, 1.65), 0.08);
                    g.mat(Mat::Ashlar, stone);
                    for zs in [-1.0f32, 1.0] {
                        g.at(v3(x, base, zs * 1.6), |g| g.taper(&[v2(-1.1, -0.9), v2(1.1, -0.9), v2(1.1, 0.9), v2(-1.1, 0.9)], 0.0, spring - 3.0 - base, 0.55, v2(0.0, 0.6 * zs)));
                    }
                }
            });
        });
    }
    // What used to join them.
    let mut r = Rng::new(31);
    for (u, dz, w) in [(-5.6f32, 3.0f32, 2.6f32), (6.4, -2.6, 3.0), (5.0, 5.2, 1.6), (-6.6, -4.4, 2.0), (8.8, 5.5, 2.2), (-9.4, 4.8, 1.7), (-4.9, 7.6, 1.2)] {
        let q = Quat::from_rotation_y(r.f() * TAU) * Quat::from_rotation_z(r.s() * 0.35) * Quat::from_rotation_x(r.s() * 0.25);
        s.stand("fallen span", u, z + dz, 0.0, w * 0.4, 0.25, |g| {
            g.mat(Mat::Ashlar, STONE.map(|c| c * 0.88));
            let (h, d) = (w * 0.62, w * 0.72);
            g.place(v3(0.0, h * 0.42, 0.0), q, |g| g.bevel(v3(-w, -h, -d) * 0.5, v3(w, h, d) * 0.5, 0.09));
        });
    }
    for k in 0..7 {
        for side in [-1.0f32, 1.0] {
            s.taken.push((x0 + side * (8.6 + pitch * k as f32), z, 3.2));
        }
    }
}

/// The third of them, who fell across the road.
/// The big pieces of the one that came down, and of the saints on the road,
/// which take a while.
struct Fallen {
    skirt: Mesh,
    chest: Mesh,
    head: Mesh,
    shards: Vec<Mesh>,
}

/// How wide each of the smaller pieces is, and where: from the road, and from
/// the middle of it all.
const SHARDS: [(f32, f32, f32); 7] = [(-4.9, 9.5, 1.5), (5.4, 10.5, 1.3), (-5.6, -5.2, 2.0), (24.0, 12.5, 2.4), (5.2, -8.6, 1.7), (19.0, -11.5, 2.2), (-17.5, -4.0, 1.8)];

impl Fallen {
    fn new() -> Self {
        std::thread::scope(|t| {
            let head = t.spawn(|| figures::fallen_head(0.044));
            let rest = t.spawn(|| (figures::hooded_part(0.075, -1.0, 4.4), SHARDS.map(|(_, _, w)| figures::shard(300 + (w * 10.0) as u64)).to_vec()));
            let chest = figures::hooded_part(0.052, 4.5, 7.5);
            let (skirt, shards) = rest.join().unwrap();
            Fallen { skirt, chest, head: head.join().unwrap(), shards }
        })
    }
}

fn colossus(s: &mut Site, f: Fallen) {
    let z = 215.0;
    let k = 4.2;
    let scorched = STONE.map(|c| c * 0.93);
    // Fresh inside: greyer than the face of it, and rough.
    let rough = [0.86, 0.80, 0.72];
    let pl = s.stand("fallen plinth", 31.0, z, -FRAC_PI_2, 7.0, 0.6, |g| {
        g.mat(Mat::Ashlar, STONE);
        g.split = 5.0;
        g.boxy(v3(-8.0, 0.0, -8.0), v3(8.0, 3.6, 8.0));
        g.split = 1e9;
        g.mat(Mat::Carved, STONE);
        g.bevel(v3(-8.5, 0.0, -8.5), v3(8.5, 1.2, 8.5), 0.15);
        g.bevel(v3(-8.5, 3.4, -8.5), v3(8.5, 4.2, 8.5), 0.15);
        g.at(v3(0.0, 4.1, -1.2), |g| g.with(Affine3A::from_scale(Vec3::splat(k)), |g| figures::set(g, &f.skirt, rough)));
        // A smoother panel for the dedication.
        g.bevel(v3(-3.0, 1.35, 7.9), v3(3.0, 3.2, 8.14), 0.06);
    });
    s.sign("GIVEN IN GRATITUDE\nBY THE CITY OF\n", Iso::new(pl.point(v3(0.0, 2.28, 8.145)), pl.q), 5.8, 1.7, 0.44);
    s.read("plinth", "Read the dedication", pl.point(v3(0.0, 2.2, 8.2)), 1.5, 5.5, false);

    let gx = axis(z);
    // The shoulders came down in one piece and went in deep.
    let (cx, cz) = (gx + 13.5, z + 1.0);
    let ground = s.land.low(cx, cz, 5.0);
    s.b.solid("fallen shoulders", Support::Rests, |g| {
        let q = Quat::from_rotation_y(-0.5) * Quat::from_rotation_z(0.95) * Quat::from_rotation_x(0.35);
        g.with(Affine3A::from_scale_rotation_translation(Vec3::splat(k), q, v3(cx, ground + 3.4, cz)), |g| {
            g.mat(Mat::Carved, scorched);
            g.at(v3(0.0, -6.5, -0.2), |g| figures::set(g, &f.chest, rough))
        });
    });
    s.taken.push((cx, cz, 9.0));
    // The head came down on the other side of the road, and looks up it.
    let (hx, hz) = (gx - 11.4, z + 3.0);
    let ground = s.land.low(hx, hz, 4.0);
    s.b.solid("fallen head", Support::Rests, |g| {
        let q = Quat::from_rotation_y(0.38) * Quat::from_rotation_z(0.42) * Quat::from_rotation_x(-0.20);
        g.with(Affine3A::from_scale_rotation_translation(Vec3::splat(k), q, v3(hx, ground + 1.7, hz)), |g| {
            g.at(v3(0.0, -8.15, 0.0), |g| {
                g.mat(Mat::Carved, scorched);
                figures::set(g, &f.head, rough);
            })
        });
    });
    s.taken.push((hx, hz, 7.5));
    // Its rod, in two lengths, and the sun that was on the end of it.
    s.b.solid("fallen rod", Support::Rests, |g| {
        g.mat(Mat::Bronze, [0.36, 0.33, 0.28]);
        for (a, b) in [((8.4f32, 229.0f32), (30.0f32, 236.5f32)), ((-6.4, 224.5), (-24.0, 230.0))] {
            let end = |(u, zz): (f32, f32)| {
                let x = axis(zz) + u;
                v3(x, s.land.at(x, zz) + 0.22, zz)
            };
            g.bar(end(a), end(b), 0.40, 0.40, 10);
        }
        let (rx, rz) = (axis(231.0) - 27.0, 231.0);
        g.place(v3(rx, s.land.low(rx, rz, 2.0) + 1.3, rz), Quat::from_rotation_y(0.4) * Quat::from_rotation_x(-0.75), |g| sun_ring(g));
    });
    for (u, zz) in [(12.0f32, 230.5f32), (18.0, 232.5), (24.0, 234.5), (29.0, 236.0), (-10.0, 225.8), (-15.0, 227.3), (-20.0, 228.8), (-27.0, 231.0)] {
        s.taken.push((axis(zz) + u, zz, 2.6));
    }
    // Pieces.
    let mut r = Rng::new(12);
    for ((u, dz, w), m) in SHARDS.into_iter().zip(&f.shards) {
        let q = Quat::from_rotation_y(r.f() * TAU) * Quat::from_rotation_x(r.s() * 0.4);
        s.stand("shard", u, z + dz, 0.0, w * 0.5, 0.25, |g| {
            g.with(Affine3A::from_scale_rotation_translation(Vec3::splat(w * 1.5), q, v3(0.0, w * 0.42, 0.0)), |g| {
                g.mat(Mat::Carved, scorched);
                figures::set(g, m, rough)
            })
        });
    }

    // The sleeve, hollow, with room for one. You have to go in on your knees.
    let at = s.stand("fallen sleeve", 9.6, 196.0, -FRAC_PI_2, 1.6, 0.12, |g| {
        // Mouth at +z, running back along -z. A torn end of cloth, in stone.
        let f = |p: Vec3| {
            let t = (0.5 - p.z / 4.6).clamp(0.0, 1.0);
            let q = v2(p.x, p.y);
            let a = q.y.atan2(q.x);
            // Folds run its length, deeper towards the hem, and wander.
            let lean = 0.35 * noise2(v2(p.z * 0.5, 1.0), 77);
            let fold = (a * 7.0 + lean).sin() * 0.6 + (a * 12.0 - lean * 2.0 + 1.0).sin() * 0.4;
            let out = v2(2.25 - 0.55 * t, 2.05 - 0.45 * t);
            let inn = v2(1.55 - 0.35 * t, 1.42 - 0.12 * t);
            let oval = |r: Vec2| ((q / r).length() - 1.0) * r.min_element();
            let shell = oval(out) - fold * (0.11 - 0.05 * t);
            let hollow = oval(inn) - fold * 0.03;
            // A rolled hem at the mouth; a broken end behind.
            let hem = 2.18 + 0.10 * (a * 3.0 + 0.6).sin();
            let ends = (p.z - hem).max(-2.45 + 0.16 * fbm3(p * 2.3, 2) - p.z);
            let d = crate::sdf::smax(shell, ends, 0.16);
            let d = crate::sdf::smax(d, -hollow.max(-1.95 - p.z), 0.10);
            d.max(-0.45 - p.y)
        };
        g.mat(Mat::Carved, scorched);
        // The mouth has lost a piece, and the far end never was an end.
        let off = |p: Vec3| {
            let q = p - v3(-1.62, 1.62, 2.35);
            0.80 - q.length() + figures::chipped(v2(q.x + q.y * 0.6, q.z - q.y * 0.5), 0.42, 9.0) * 0.55
        };
        let whole = |p: Vec3| crate::sdf::smax(f(p), off(p) * 0.8, 0.02);
        let mut m = crate::sdf::sculpt(v3(-2.6, -0.5, -2.75), v3(2.6, 2.4, 2.5), 0.075, Mat::Carved, [1.0; 3], &whole);
        // Rough only where something has come away: inside what used to be the skin.
        crate::sdf::inlay(&mut m, Mat::Rock, |p, n| (f(p) + 0.030 + 0.02 * noise3(p * 6.0)).max(-0.25 - off(p)).min((p.z + 2.12).max(n.z + 0.2)));
        for v in &mut m.verts {
            let p = v.p();
            let mut c = 0.86 + 0.24 * fbm2(v2(p.x * 1.3 + p.z * 0.4, p.z * 0.5 + p.y), 87, 3);
            if v.mat == Mat::Rock as u32 {
                c *= 0.95;
            }
            v.mat |= FROM_SIDES;
            v.color[..3].fill((c * 255.0).min(255.0) as u8);
        }
        crate::sdf::thin(&mut m, 0.004);
        figures::set(g, &m, [0.86, 0.80, 0.72]);
    });
    s.b.solid("sleeve floor", Support::Rests, |g| g.place(at.p, at.q, |g| {
        // Earth that has blown and been trodden in, and goes out at the mouth
        // to nothing under the turf.
        let (nx, nz) = (24, 40);
        let bed = |x: f32, z: f32| {
            let p = v2(x, z);
            let lip = 2.45 + 0.45 * noise2(v2(x * 1.3, 4.0), 78) - 0.10 * x * x;
            let out = smooth(lip - 0.75, lip + 0.35, z);
            0.160 + 0.016 * fbm2(p * 2.6, 79, 3) + 0.05 * smooth(0.95, 1.6, x.abs()) - 0.30 * out
        };
        g.mat = Mat::Ground;
        let base = g.mesh.verts.len() as u32;
        for j in 0..=nz {
            for i in 0..=nx {
                let (x, z) = (mix(-1.72, 1.72, i as f32 / nx as f32), mix(-2.3, 3.3, j as f32 / nz as f32));
                let e = 0.05;
                let n = v3(bed(x - e, z) - bed(x + e, z), 2.0 * e, bed(x, z - e) - bed(x, z + e)).normalize();
                let w = at.point(v3(x, bed(x, z), z));
                let out = cover(w.x, w.z, 0.0);
                // Bare inside, and whatever is growing outside by the time it gets there.
                g.tint = [out[0] * smooth(1.6, 2.9, z + 0.5 * noise2(v2(x, z) * 2.0, 80)), out[1], 0.0];
                g.vert(v3(x, bed(x, z), z), n, v2(w.x, w.z));
            }
        }
        for j in 0..nz as u32 {
            for i in 0..nx as u32 {
                let a = base + j * (nx as u32 + 1) + i;
                let d = a + nx as u32 + 1;
                g.index3(a, d + 1, a + 1);
                g.index3(a, d, d + 1);
            }
        }
    }));
    // Slept in by two people, though never at the same time.
    s.b.solid("blanket", Support::Rests, |g| g.place(at.p, at.q, |g| g.at(v3(0.0, 0.160, 0.0), camp::blanket)));
    s.b.solid("bowl and candle", Support::Rests, |g| g.place(at.p, at.q, |g| {
        g.at(v3(0.98, 0.166, -0.30), camp::supper);
    }));
    s.b.solid("letter and stone", Support::Rests, |g| g.place(at.point(v3(0.55, 0.16, -1.2)), at.q, |g| {
        props::papers(g, 0.20, 0.14, 2);
        g.mat(Mat::Rock, [0.5, 0.48, 0.45]);
        g.at(v3(0.05, 0.025, 0.0), |g| g.with(Affine3A::from_scale(v3(0.05, 0.032, 0.042)), |g| ball(g, 8)));
    }));
    s.read("odile", "Read the letter", at.point(v3(0.55, 0.19, -1.2)), 0.20, 2.2, false);
    s.b.opening("the sleeve", &[at.point(v3(0.0, 0.1, 4.0)), at.point(v3(0.2, 0.16, -0.6))]);
}

fn chapel(s: &mut Site, w: &mut World) {
    let (u, z) = (-46.0, 165.0);
    let c = s.on(u, z);
    let at = Iso::yaw(v3(c.x, c.y, z), FRAC_PI_2);
    let tint = [0.70, 0.66, 0.59];
    s.taken.push((c.x - 1.0, z, 15.0));
    let wood = [0.36, 0.28, 0.21];
    let (hx, hz, t) = (4.2f32, 8.5f32, 0.9f32);
    let b = &mut s.b;
    b.solid("chapel floor", Support::Rests, |g| g.place(at.p, at.q, |g| {
        g.split = 3.0;
        g.mat(Mat::Tile, [0.52, 0.48, 0.44]);
        g.boxy(v3(-hx - t + 0.02, -1.2, -hz - 4.6), v3(hx + t - 0.02, 0.06, hz + 0.88));
        g.split = 1e9;
        g.mat(Mat::Carved, tint);
        g.boxy(v3(-hx, 0.0, -hz), v3(1.9, 0.22, -5.0));
    }));
    let side_holes: Vec<Hole> = (0..4).map(|i| Hole { x: -5.7 + 3.8 * i as f32, w: 1.35, sill: 1.7, spring: 3.7, rise: 1.65 }).collect();
    for sd in [-1.0f32, 1.0] {
        b.solid("chapel side", Support::Rests, |g| g.place(at.p, at.q, |g| {
            g.mat(Mat::Ashlar, tint);
            g.split = 3.0;
            let top = |x: f32| {
                let n = noise2(v2(x * 0.55, sd * 3.0), 61);
                let bite = if sd > 0.0 { smooth(2.4, 5.0, x) * 3.6 } else { smooth(-1.5, 1.0, x) * smooth(5.5, 3.0, x) * 2.6 };
                6.6 + 0.8 * n - bite
            };
            // Wall x runs along the nave.
            g.place(v3(sd * (hx + t * 0.5), 0.0, 0.0), Quat::from_rotation_y(-sd * FRAC_PI_2), |g| {
                g.wall_top(-hz - t, hz + t, -1.0, t, &side_holes, &|x| top(x * sd), 34);
                g.split = 1e9;
                g.mat(Mat::Carved, tint);
                for o in &side_holes {
                    if top((o.x + 0.7) * sd).min(top((o.x - 0.7) * sd)) > o.top() + 0.5 {
                        g.arch_trim(*o, t * 0.5, &trim_section(0.0, 0.16, 0.09), 10);
                    }
                }
                g.mat(Mat::Ashlar, tint);
                for k in 0..5 {
                    let x = -7.6 + 3.8 * k as f32;
                    g.at(v3(x, -1.0, -t * 0.5 - 0.35), |g| {
                        g.taper(&[v2(-0.38, -0.55), v2(0.38, -0.55), v2(0.38, 0.55), v2(-0.38, 0.55)], 0.0, 4.6, 0.62, v2(0.0, -0.55));
                    });
                }
            });
        }));
    }
    let vest = Hole { x: 2.95, w: 1.15, sill: 0.0, spring: 1.72, rise: 1.35 };
    let east = Hole { x: -0.9, w: 3.0, sill: 3.1, spring: 5.2, rise: 1.6 };
    b.solid("chapel altar wall", Support::Rests, |g| g.place(at.p, at.q, |g| {
        g.mat(Mat::Ashlar, tint);
        g.split = 3.0;
        g.at(v3(0.0, 0.0, -hz - t * 0.5), |g| {
            g.wall_top(-hx, hx, -1.0, t, &[Hole { sill: -1.0, ..vest }, east], &|x| 10.9 - 0.95 * (x + 0.2).abs() + 0.35 * noise2(v2(x * 1.3, 0.0), 62), 18);
            g.split = 1e9;
            g.mat(Mat::Carved, tint);
            g.arch_trim(east, t * 0.5, &trim_section(0.0, 0.26, 0.14), 14);
            g.arch_trim(vest, t * 0.5, &trim_section(0.0, 0.15, 0.09), 10);
            for k in [-0.5f32, 0.5] {
                g.boxy(v3(east.x + k - 0.07, east.sill, -0.1), v3(east.x + k + 0.07, east.spring + 1.35, 0.1));
            }
        });
    }));
    let door = Hole { x: 0.0, w: 1.9, sill: 0.0, spring: 2.3, rise: 1.6 };
    b.solid("chapel front", Support::Rests, |g| g.place(at.p, at.q, |g| {
        g.mat(Mat::Ashlar, tint);
        g.split = 3.0;
        g.at(v3(0.0, 0.0, hz + t * 0.5), |g| {
            g.wall_top(-hx, hx, -1.0, t, &[Hole { sill: -1.0, ..door }], &|x| (8.8 - 0.6 * (x - 1.0).abs() - 2.6 * smooth(0.6, -3.0, x) + 0.4 * noise2(v2(x * 1.7, 4.0), 63)).max(4.4), 18);
            g.split = 1e9;
            g.mat(Mat::Carved, tint);
            g.arch_trim(door, t * 0.5, &trim_section(0.0, 0.34, 0.20), 14);
            g.arch_trim(door, t * 0.5, &trim_section(0.34, 0.26, 0.34), 14);
        });
        // One course of the threshold.
        g.bevel(v3(-1.3, -0.4, hz + 0.8), v3(1.3, 0.05, hz + 1.7), 0.03);
    }));
    b.opening("chapel door", &[at.point(v3(0.0, 0.0, hz + 4.0)), at.point(v3(0.0, 0.1, 3.6))]);
    b.opening("sexton's door", &[at.point(v3(2.95, 0.1, -5.0)), at.point(v3(2.95, 0.1, -11.0))]);

    // The sexton's room: roofed, windowless, black.
    b.solid("sexton's room", Support::Rests, |g| g.place(at.p, at.q, |g| {
        let (x0, x1, z0, z1, h) = (0.9, 4.2, -12.8, -hz - t, 2.75);
        g.mat(Mat::Plaster, [0.62, 0.58, 0.50]);
        g.boxy(v3(x0 - 0.5, -1.0, z0 - 0.5), v3(x0, h, z1));
        g.boxy(v3(x1, -1.0, z0 - 0.5), v3(x1 + 0.5, h, z1));
        g.boxy(v3(x0, -1.0, z0 - 0.5), v3(x1, h, z0));
        g.mat(Mat::Slate, [0.30, 0.31, 0.33]);
        g.place(v3(0.0, h, 0.0), Quat::IDENTITY, |g| {
            g.boxy(v3(x0 - 0.6, 0.0, z0 - 0.6), v3(x1 + 0.6, 0.22, z1 + 0.05));
            g.boxy(v3(x0 - 0.28, 0.22, z0 - 0.3), v3(x1 + 0.3, 0.42, z1 + 0.05));
        });
        g.mat(Mat::Wood, wood);
        for k in 0..3 {
            let zz = z0 + 0.5 + 1.1 * k as f32;
            g.boxy(v3(x0, h - 0.20, zz), v3(x1, h, zz + 0.16));
        }
    }));
    b.solid("sexton's cot", Support::Rests, |g| g.place(at.point(v3(3.55, 0.06, -11.7)), at.q, |g| {
        g.mat(Mat::Wood, wood);
        for (x, zz) in [(-0.4f32, -0.9f32), (0.4, -0.9), (-0.4, 0.9), (0.4, 0.9)] {
            g.boxy(v3(x - 0.035, 0.0, zz - 0.035), v3(x + 0.035, 0.42, zz + 0.035));
        }
        g.boxy(v3(-0.45, 0.26, -0.95), v3(0.45, 0.34, 0.95));
        g.mat(Mat::Cloth, [0.44, 0.40, 0.34]);
        g.bevel(v3(-0.44, 0.34, -0.93), v3(0.44, 0.46, 0.93), 0.045);
        g.mat(Mat::Cloth, [0.26, 0.22, 0.20]);
        g.bevel(v3(-0.46, 0.44, -0.2), v3(0.46, 0.51, 0.94), 0.03);
    }));
    let wall = Iso::new(at.point(v3(2.0, 1.5, -12.796)), at.q);
    for (y, size, text) in [
        (0.62f32, 0.085f32, "NINTH OF THE MONTH"),
        (0.36, 0.066, "SAT UP WITH MY BACK\nA LITTLE AFTER SEVEN I SAW\nTHE GREAT DOOR OPEN"),
        (0.02, 0.066, "HAD NOT HEARD IT\nNOBODY HAS OILED THEM\nSINCE THEY WERE HUNG"),
        (-0.30, 0.066, "ON HIS SIDE\nTHE FLOOR HAD BEEN SWEPT"),
    ] {
        b.a.signs.push(Sign { text, pose: Iso::new(wall.point(v3(0.0, y, 0.0)), wall.q), w: 1.9, h: 0.34, size, ink: [0.10, 0.10, 0.10], ..Default::default() });
    }
    b.solid("sexton's shelf", Support::Fixed, |g| g.place(at.p, at.q, |g| {
        g.mat(Mat::Wood, wood);
        g.bevel(v3(0.88, 1.02, -11.6), v3(1.16, 1.07, -10.4), 0.01);
        for zz in [-11.4f32, -10.6] {
            g.boxy(v3(0.89, 0.84, zz - 0.02), v3(1.10, 1.02, zz + 0.02));
        }
        g.at(v3(1.02, 1.07, -11.2), |g| { props::candle(g, 0.03, 0.12); });
        g.at(v3(1.02, 1.07, -10.75), |g| {
            g.mat(Mat::Wood, [0.45, 0.35, 0.26]);
            g.lathe(&[v2(0.0, 0.0), v2(0.05, 0.0), v2(0.09, 0.06), v2(0.082, 0.06), v2(0.045, 0.015), v2(0.0, 0.015)], 14);
        });
    }));
    b.a.interacts.push(Interact { id: "sexton", verb: Verb::Read("sexton"), prompt: "Read the wall", pos: at.point(v3(2.0, 1.55, -12.75)), size: 0.70, reach: 2.8, dark: true, when: "", until: "", side: Vec3::ZERO });

    // Altar and its three candles.
    b.solid("altar", Support::Rests, |g| g.place(at.point(v3(-0.9, 0.22, -6.9)), at.q, |g| {
        g.mat(Mat::Carved, tint);
        g.bevel(v3(-1.05, 0.0, -0.45), v3(1.05, 0.14, 0.45), 0.02);
        g.bevel(v3(-0.92, 0.14, -0.36), v3(0.92, 0.86, 0.36), 0.03);
        g.bevel(v3(-1.12, 0.86, -0.50), v3(1.12, 0.99, 0.50), 0.03);
        for (x, h) in ALTAR {
            g.at(v3(x, 0.99, 0.0), |g| {
                g.mat(Mat::Iron, [0.30, 0.28, 0.26]);
                g.lathe(&[v2(0.0, 0.0), v2(0.07, 0.0), v2(0.075, 0.015), v2(0.0, 0.015)], 12);
                g.at(v3(0.0, 0.015, 0.0), |g| { props::candle(g, 0.034, h); });
            });
        }
    }));
    for (i, (x, h)) in ALTAR.into_iter().enumerate() {
        w.wicks.push(WickDef { part: None, id: format!("altar-{i}"), area: 0, pos: at.point(v3(-0.9 + x, 0.22 + 0.99 + 0.015 + h + 0.031, -6.9)), body: None, fuel: Fuel::Candle, lit: false, shadow: i == 1, mesh: None });
    }
    w.wicks.push(WickDef { part: None, id: "shelf".into(), area: 0, pos: at.point(v3(1.02, 1.07 + 0.147, -11.2)), body: None, fuel: Fuel::Candle, lit: false, shadow: false, mesh: None });
    w.rules.push(Rule {
        flag: "chapel-lit",
        keeps: true,
        when: vec![When::Lit("altar-0"), When::Lit("altar-1"), When::Lit("altar-2")],
        text: "Three candles, out of the wind. High on the tower, well past where you stopped counting, somebody lights a window.",
    });

    // The bell, taken down from the gable and hung where one man can reach it.
    let bell_at = v3(-2.75, 0.06, 4.6);
    b.solid("bell frame", Support::Rests, |g| g.place(at.point(bell_at), at.q, |g| {
        g.mat(Mat::Wood, wood);
        for x in [-0.78f32, 0.78] {
            for zz in [-0.45f32, 0.45] {
                g.bar(v3(x, 0.0, zz), v3(x, 2.32, zz * 0.12), 0.06, 0.055, 6);
            }
            g.boxy(v3(x - 0.05, 0.55, -0.40), v3(x + 0.05, 0.65, 0.40));
            g.bevel(v3(x - 0.08, 2.24, -0.13), v3(x + 0.08, 2.36, 0.13), 0.015);
        }
        g.mat(Mat::Ashlar, tint);
        g.bevel(v3(-0.62, 0.0, -0.40), v3(0.62, 0.92, 0.40), 0.04);
    }));
    let mut g = Geo::new(Mat::Bronze);
    g.mat(Mat::Wood, wood);
    g.bevel(v3(-0.86, -0.07, -0.07), v3(0.86, 0.07, 0.07), 0.015);
    g.mat(Mat::Bronze, [0.55, 0.42, 0.26]);
    g.lathe(&[v2(0.44, -1.00), v2(0.47, -0.97), v2(0.40, -0.84), v2(0.31, -0.62), v2(0.28, -0.40), v2(0.24, -0.29), v2(0.12, -0.22), v2(0.0, -0.21)], 26);
    g.lathe(&[v2(0.0, -0.27), v2(0.22, -0.33), v2(0.26, -0.42), v2(0.29, -0.62), v2(0.38, -0.84), v2(0.44, -1.00)], 26);
    g.bar(v3(0.0, -0.23, 0.0), v3(0.0, -0.05, 0.0), 0.05, 0.05, 8);
    g.mat(Mat::Iron, [0.30, 0.28, 0.27]);
    g.bar(v3(0.0, -0.27, 0.0), v3(0.0, -0.95, 0.0), 0.018, 0.022, 6);
    g.at(v3(0.0, -0.97, 0.0), |g| g.with(Affine3A::from_scale(Vec3::splat(0.06)), |g| ball(g, 10)));
    w.meshes.push(g.mesh);
    let pivot = at.point(bell_at + v3(0.0, 2.43, 0.0));
    w.nodes.push(Node { name: "bell", area: 0, pose: Iso::new(pivot, at.q), axis: Vec3::X, mesh: w.meshes.len() - 1, every: 0.0, note: 196.0, ring: "", when: "", ..Default::default() });
    let mouth = pivot - Vec3::Y * 0.65;
    b.a.interacts.push(Interact { id: "bell-ring", verb: Verb::Ring { node: 0, note: 196.0 }, prompt: "Ring the bell", pos: mouth, size: 0.46, reach: 2.4, dark: false, when: "", until: "", side: Vec3::ZERO });
    b.a.interacts.push(Interact { id: "bell", verb: Verb::Read("bell"), prompt: "Read the stone under the bell", pos: at.point(bell_at + v3(0.0, 0.55, 0.41)), size: 0.34, reach: 2.4, dark: false, when: "", until: "", side: Vec3::ZERO });
    b.a.signs.push(Sign { text: "TOBIAH CRANE MADE ME\nI WAKE THE BAKER\nI BURY THE REST", pose: Iso::new(at.point(bell_at + v3(0.0, 0.52, 0.402)), at.q), w: 1.12, h: 0.5, size: 0.082, ink: [0.22, 0.20, 0.20], ..Default::default() });

    // Pews and a roof beam that came down.
    for (i, (x, zz, yaw)) in [(2.55f32, 5.6f32, 0.0f32), (2.5, 4.1, 0.05), (2.6, 2.5, -0.08), (-2.6, 1.0, 0.03), (2.45, 0.8, 0.22), (-2.5, -0.8, -0.04)].into_iter().enumerate() {
        b.solid("pew", Support::Rests, |g| g.place(at.point(v3(x, 0.06, zz)), at.q * Quat::from_rotation_y(yaw + PI), |g| {
            g.mat(Mat::Wood, wood.map(|c| c * (0.9 + 0.03 * i as f32)));
            g.bevel(v3(-1.15, 0.42, -0.20), v3(1.15, 0.47, 0.22), 0.01);
            g.bevel(v3(-1.15, 0.47, -0.24), v3(1.15, 0.95, -0.19), 0.01);
            for q in [-1.1f32, 1.05] {
                g.boxy(v3(q, 0.0, -0.22), v3(q + 0.05, 0.42, 0.20));
            }
        }));
    }
    b.solid("fallen beam", Support::Rests, |g| g.place(at.p, at.q, |g| {
        g.mat(Mat::Wood, wood.map(|c| c * 0.8));
        g.sweep(&[v2(-0.13, -0.15), v2(0.13, -0.15), v2(0.13, 0.15), v2(-0.13, 0.15)], &[v3(-4.0, 0.0, -2.0), v3(-4.55, 4.9, -3.6)], Vec3::Z, false, true);
    }));
    for (center, half, sky, echo, name) in [
        (v3(0.0, 3.4, 0.0), v3(hx + 0.4, 3.6, hz + 0.4), 0.62, 0.35, "chapel"),
        (v3(2.55, 1.35, -11.05), v3(1.75, 1.5, 1.95), 0.0, 0.30, "sexton's room"),
    ] {
        b.a.zones.push(Zone { name, center: at.point(center), half, yaw: FRAC_PI_2, sky, echo, fill: Vec3::splat(0.0035), soft: 0.5, hush: 0.0 });
    }
}

const ALTAR: [(f32, f32); 3] = [(-0.62, 0.20), (0.0, 0.28), (0.62, 0.17)];

/// Something to walk into in place of `m`: an upright block with eight sides
/// that just holds all of it, up to height `top`. Any finer and somebody could
/// climb it.
fn block(m: &Mesh, top: f32) -> Mesh {
    let way = |k: usize| Vec2::from_angle(k as f32 * PI / 4.0);
    let (mut wide, mut lo, mut hi) = ([f32::MIN; 8], f32::MAX, f32::MIN);
    for p in m.verts.iter().map(|v| v.p()).filter(|p| p.y < top) {
        (lo, hi) = (lo.min(p.y), hi.max(p.y));
        for (k, w) in wide.iter_mut().enumerate() {
            *w = w.max(way(k).dot(v2(p.x, p.z)));
        }
    }
    // Where one side meets the next.
    let at = |k: usize, y: f32| {
        let (a, b) = (wide[k % 8], wide[(k + 1) % 8]);
        let p = way(k) * a + way(k).perp() * (b * SQRT_2 - a);
        v3(p.x, y, p.y)
    };
    let mut g = Geo::default();
    g.mat(Mat::Cloth, [0.3; 3]);
    for k in 0..8 {
        g.quad(at(k + 1, lo), at(k, lo), at(k, hi), at(k + 1, hi));
    }
    for k in [1, 3, 5] {
        g.quad(at(0, hi), at(k + 2, hi), at(k + 1, hi), at(k, hi));
        g.quad(at(0, lo), at(k, lo), at(k + 1, lo), at(k + 2, lo));
    }
    g.mesh
}

/// Puts the people of the camps where they belong. There are a hundred thousand
/// triangles in some of them: enough to look at from an arm's length, far too
/// many to walk into, and wasted on anybody across the valley.
fn everybody(s: &mut Site, w: &mut World, folk: Vec<(&'static str, Iso, Mesh, f32, f32)>) {
    let made: Vec<_> = std::thread::scope(|t| {
        let all: Vec<_> = folk
            .into_iter()
            .map(|(name, at, m, k, face)| {
                t.spawn(move || {
                    let mut g = Geo::default();
                    g.with(Affine3A::from_scale(Vec3::splat(k)), |g| g.add(&m));
                    // The coat has nobody in it, and little to leave out.
                    let steps = [(0.0125, 10.0), (0.030, 26.0), (0.060, 80.0)];
                    let from = if g.mesh.idx.len() / 3 < 40_000 { 1 } else { 0 };
                    let far: Vec<_> = steps[from..].iter().map(|&(cell, from)| (plainer(&g.mesh, cell), from)).collect();
                    // Low enough to look them in the face over it.
                    let rough = block(&g.mesh, face * k - 0.12);
                    (name, at, g.mesh, far, rough)
                })
            })
            .collect();
        all.into_iter().map(|x| x.join().unwrap()).collect()
    });
    for (name, at, own, far, rough) in made {
        s.b.rough(name, Support::Rests, |g| g.place(at.p, at.q, |g| g.add(&rough)));
        let mesh = w.meshes.len();
        w.meshes.push(own);
        let cast = if far.len() == 3 { mesh + 1 } else { mesh };
        for (m, from) in far {
            w.plainer.push(Plainer { mesh, far: w.meshes.len(), from });
            w.meshes.push(m);
        }
        w.statues.push(Statue { area: 0, pose: at, mesh, cast });
    }
}

fn camps(s: &mut Site, w: &mut World, f: &camp::Folk) {
    let mut folk = vec![];
    // ---- The Kneelers, west of the road, out of the wind.
    let kneeling = [&f.prior, &f.praying, &f.shawled, &f.novice, &f.prostrate, &f.praying, &f.lorn];
    for (i, (u, z)) in [(-9.4f32, 112.0f32), (-11.6, 113.6), (-13.4, 111.4), (-15.6, 113.0), (-17.8, 111.6), (-12.4, 116.6), (-16.6, 116.2)].into_iter().enumerate() {
        let (x, zz) = (axis(z) + u, z);
        // Facing the door, more or less.
        let yaw = (0.0 - x).atan2(0.0 - zz) + [0.0, 0.06, -0.05, 0.03, 0.0, -0.12, 0.0][i];
        let k = [1.0, 0.97, 0.97, 1.0, 1.0, 1.05, 1.0][i];
        let mut m = kneeling[i].mesh.clone();
        if i == 5 {
            // Another cloak off the same bolt, washed more often.
            m.verts.iter_mut().for_each(|v| v.color = [scaled(v.color[0], 0.86), scaled(v.color[1], 0.96), v.color[2].saturating_add(v.color[2] / 7), v.color[3]]);
        }
        let at = s.spot(u, z, yaw, 0.35, 0.02);
        folk.push(("kneeler", at, m, k, if i == 4 { f32::MAX } else { kneeling[i].face.y }));
        if i == 4 {
            // As long as they are, face down. No grass comes up through anybody.
            for d in [-0.45f32, 0.45] {
                let p = at.point(v3(0.0, 0.0, d));
                s.taken.push((p.x, p.z, 1.15));
            }
        }
        let face = at.point(kneeling[i].face * k);
        match i {
            0 => s.say("prior", "Listen", face, 0.42, 2.8, words::PRIOR),
            3 => s.say("novice", "Listen", face, 0.42, 2.8, words::NOVICE),
            6 => s.say("lorn", "Listen", face, 0.42, 2.8, words::LORN),
            _ => {}
        }
    }
    let canvas = [[0.55, 0.49, 0.38], [0.50, 0.46, 0.38], [0.58, 0.50, 0.36]];
    for (i, (u, z, yaw)) in [(-25.5f32, 122.0f32, 1.2f32), (-26.5, 129.5, 1.55), (-20.0, 134.0, 2.6)].into_iter().enumerate() {
        s.stand("tent", u, z, yaw, 1.6, 0.05, |g| figures::tent(g, 2.6, 1.85, 3.2, canvas[i]));
    }
    // His face on a pole, and a table of candles before it.
    let ban = s.stand("banner", -14.4, 121.5, PI + 0.25, 0.3, 0.3, |g| {
        g.mat(Mat::Wood, [0.36, 0.27, 0.20]);
        g.bar(v3(0.0, 0.0, 0.0), v3(0.0, 4.7, 0.0), 0.05, 0.04, 8);
        g.bar(v3(-0.75, 4.35, 0.03), v3(0.75, 4.35, 0.03), 0.03, 0.03, 7);
        g.mat(Mat::Cloth, [0.085, 0.095, 0.150]);
        g.boxy(v3(-0.68, 2.0, 0.055), v3(0.68, 4.35, 0.075));
        g.mat(Mat::Cloth, [0.52, 0.42, 0.20]);
        g.boxy(v3(-0.685, 1.995, 0.050), v3(0.685, 2.10, 0.085));
        g.at(v3(0.0, 2.32, 0.075), |g| g.with(Affine3A::from_scale(v3(1.75, 1.75, 0.70)), |g| emblem::emblem(g, 0.005)));
    });
    let _ = ban;
    let tb = s.stand("candle table", -14.4, 119.6, PI, 0.5, 0.05, |g| {
        props::table(g, 1.7, 0.6, 0.74);
        for (i, (x, z, h)) in SHRINE.into_iter().enumerate() {
            g.at(v3(x, 0.74, z), |g| { props::candle(g, 0.028 + 0.004 * (i % 3) as f32, h); });
        }
    });
    for (i, (x, z, h)) in SHRINE.into_iter().enumerate() {
        let r = 0.028 + 0.004 * (i % 3) as f32;
        w.wicks.push(WickDef { part: None, id: format!("shrine-{i}"), area: 0, pos: tb.point(v3(x, 0.74 + h + r * 0.9, z)), body: None, fuel: Fuel::Candle, lit: i != 3, shadow: false, mesh: None });
    }
    // The rule, pinned to the tent pole.
    let pole = s.stand("notice post", -19.2, 121.2, 0.9, 0.2, 0.35, |g| {
        g.mat(Mat::Wood, [0.40, 0.31, 0.23]);
        g.bar(v3(0.0, 0.0, 0.0), v3(0.0, 2.1, 0.0), 0.055, 0.05, 8);
        g.bevel(v3(-0.26, 1.45, 0.04), v3(0.26, 2.02, 0.075), 0.01);
        g.mat(Mat::Paper, [0.80, 0.74, 0.58]);
        g.boxy(v3(-0.20, 1.50, 0.075), v3(0.20, 1.98, 0.079));
        g.mat(Mat::Ash, [0.17, 0.14, 0.13]);
        for i in 0..9 {
            let y = 1.93 - 0.045 * i as f32;
            let l = [0.33, 0.30, 0.34, 0.22][i % 4];
            g.quad(v3(-0.17, y - 0.012, 0.0795), v3(-0.17 + l, y - 0.012, 0.0795), v3(-0.17 + l, y, 0.0795), v3(-0.17, y, 0.0795));
        }
    });
    s.read("rule", "Read the notice", pole.point(v3(0.0, 1.74, 0.09)), 0.30, 2.5, false);
    campfire(s, w, "kneelers' fire", -20.4, 126.8, 41);
    for (u, z) in [(-18.2f32, 127.8f32), (-21.6, 129.2)] {
        log_seat(s, u, z, if u > -20.0 { 1.4 } else { -0.4 });
    }

    // ---- The Ashen, east of the road, on their feet.
    let standing = [&f.marrable, &f.laden, &f.counter, &f.wrapped, &f.laden];
    for (i, (u, z, yaw)) in [(9.8f32, 118.0f32, 0.35f32), (12.2, 116.2, -0.25), (17.0, 113.5, 0.1), (24.6, 116.6, -0.5), (14.8, 124.2, 2.35)].into_iter().enumerate() {
        let k = [1.0, 1.03, 1.0, 1.0, 0.95][i];
        let mut m = standing[i].mesh.clone();
        if i == 4 {
            m.verts.iter_mut().for_each(|v| v.color = [v.color[0], scaled(v.color[1], 0.88), scaled(v.color[2], 0.80), v.color[3]]);
        }
        // Backs to the tower.
        let at = s.spot(u, z, yaw, 0.3, 0.02);
        folk.push(("ashen", at, m, k, standing[i].face.y));
        let face = at.point(standing[i].face * k);
        match i {
            0 => s.say("marrable", "Listen", face, 0.40, 2.8, words::MARRABLE),
            2 => s.say("counter", "Listen", face, 0.40, 2.8, words::COUNTER),
            _ => {}
        }
    }
    campfire(s, w, "ashen fire", 20.6, 121.4, 43);
    let seat = log_seat(s, 18.3, 122.6, 1.95);
    let on = Iso::new(seat.point(v3(0.0, 0.04, 0.10)), seat.q);
    folk.push(("ashen sitter", on, f.sitter.mesh.clone(), 1.0, f.sitter.face.y));
    s.say("sitter", "Listen", on.point(f.sitter.face), 0.42, 2.8, words::SITTER);
    log_seat(s, 22.4, 123.8, -2.3);
    for (i, (u, z, yaw)) in [(27.5f32, 120.0f32, -1.4f32), (27.0, 127.5, -1.7), (20.0, 130.5, 3.0)].into_iter().enumerate() {
        s.stand("lean-to", u, z, yaw, 1.6, 0.05, |g| figures::tent(g, 2.4, 1.6, 2.8, [[0.27, 0.25, 0.24], [0.31, 0.28, 0.25], [0.24, 0.24, 0.26]][i]));
    }
    let bx = s.stand("ashen box", 16.4, 120.4, 0.4, 0.4, 0.04, |g| {
        g.at(v3(0.0, 0.29, 0.0), |g| g.add(&props::crate_box(0.58)));
        g.at(v3(0.10, 0.58, 0.02), |g| {
            g.mat(Mat::Iron, [0.42, 0.38, 0.34]);
            g.boxy(v3(-0.16, 0.0, -0.11), v3(0.16, 0.012, 0.11));
            for (a, b) in [(v3(-0.16, 0.0, -0.11), v3(0.16, 0.06, -0.10)), (v3(-0.16, 0.0, 0.10), v3(0.16, 0.06, 0.11)), (v3(-0.16, 0.0, -0.11), v3(-0.15, 0.06, 0.11)), (v3(0.15, 0.0, -0.11), v3(0.16, 0.06, 0.11))] {
                g.boxy(a, b);
            }
            g.at(v3(0.0, 0.012, 0.0), |g| props::papers(g, 0.24, 0.16, 3));
        });
    });
    s.read("wages", "Read the list", bx.point(v3(0.10, 0.62, 0.02)), 0.24, 2.4, false);
    // A pole with nothing on it but a coat.
    let mut coat = Geo::default();
    coat.with(Affine3A::from_rotation_z(0.035), |g| g.add(&f.coat));
    folk.push(("coat pole", s.spot(8.6, 121.6, 0.3, 0.2, 0.35), coat.mesh, 1.0, f32::MAX));
    everybody(s, w, folk);

    // ---- Things to pick up.
    w.meshes.push(props::chamberstick());
    let stick = w.meshes.len() - 1;
    let on = tb.point(v3(0.62, 0.74 + 0.10, 0.14));
    w.bodies.push(BodyDef { id: "candle", name: "candle", area: 0, pose: Iso::new(on, tb.q), half: v3(0.075, 0.10, 0.075), mass: 0.7, mesh: stick, sound: Mat::Gilt });
    w.wicks.push(WickDef { part: None, id: "candle".into(), area: 0, pos: props::STICK_WICK, body: Some(0), fuel: Fuel::Candle, lit: true, shadow: true, mesh: None });
    w.meshes.push(props::torch());
    let y = |s: &Site, u: f32, z: f32, r: f32| s.land.low(axis(z) + u, z, r);
    let tz = 119.2;
    w.bodies.push(BodyDef { id: "torch", name: "torch", area: 0, pose: Iso::new(v3(axis(tz) + 17.9, y(s, 17.9, tz, 0.3) + 0.12, tz), Quat::from_rotation_y(0.5) * Quat::from_rotation_z(FRAC_PI_2)), half: v3(0.045, 0.24, 0.045), mass: 0.8, mesh: w.meshes.len() - 1, sound: Mat::Wood });
    w.wicks.push(WickDef { part: None, id: "torch".into(), area: 0, pos: props::TORCH_WICK, body: Some(1), fuel: Fuel::Torch, lit: false, shadow: true, mesh: None });
    w.meshes.push(props::crate_box(0.52));
    let cm = w.meshes.len() - 1;
    for (i, (id, u, z)) in [("crate-a", 25.0f32, 124.4f32), ("crate-b", 25.3, 125.4)].into_iter().enumerate() {
        w.bodies.push(BodyDef { id, name: "crate", area: 0, pose: Iso::yaw(v3(axis(z) + u, y(s, u, z, 0.3) + 0.30, z), 0.3 + i as f32), half: Vec3::splat(0.26), mass: 10.0, mesh: cm, sound: Mat::Wood });
    }
    w.meshes.push(props::shoe());
    let sm = w.meshes.len() - 1;
    for (id, u, z) in [("shoe-a", 3.7f32, 90.6f32), ("shoe-b", 6.4, 88.8), ("shoe-c", 2.9, 61.0)] {
        w.bodies.push(BodyDef { id, name: "shoe", area: 0, pose: Iso::yaw(v3(axis(z) + u, y(s, u, z, 0.2) + 0.10, z), u * 2.0), half: v3(0.05, 0.05, 0.13), mass: 0.5, mesh: sm, sound: Mat::Cloth });
    }
}

fn scaled(c: u8, k: f32) -> u8 {
    (c as f32 * k) as u8
}

const SHRINE: [(f32, f32, f32); 7] = [(-0.70, -0.10, 0.16), (-0.48, 0.12, 0.09), (-0.24, -0.06, 0.20), (0.02, 0.10, 0.12), (0.20, -0.14, 0.07), (0.38, 0.06, 0.15), (0.55, -0.15, 0.11)];

fn campfire(s: &mut Site, w: &mut World, name: &str, u: f32, z: f32, seed: u64) {
    let at = s.stand(name, u, z, 0.0, 0.6, 0.06, |g| {
        let mut r = Rng::new(seed);
        g.mat(Mat::Ash, [0.13, 0.12, 0.11]);
        g.lathe(&[v2(0.62, 0.0), v2(0.55, 0.08), v2(0.2, 0.14), v2(0.0, 0.15)], 14);
        let m = boulder(seed);
        for i in 0..11 {
            let a = TAU * i as f32 / 11.0;
            let k = r.range(0.24, 0.34);
            g.with(Affine3A::from_scale_rotation_translation(Vec3::splat(k), Quat::from_rotation_y(r.f() * TAU), v3(a.cos() * 0.66, k * 0.24, a.sin() * 0.66)), |g| g.add(&m));
        }
        g.mat(Mat::Bark, [0.12, 0.10, 0.09]);
        for i in 0..5 {
            let a = TAU * i as f32 / 5.0 + 0.3;
            g.bar(v3(a.cos() * 0.42, 0.10, a.sin() * 0.42), v3(-a.cos() * 0.05, 0.36, -a.sin() * 0.05), 0.050, 0.040, 6);
        }
    });
    w.wicks.push(WickDef { part: None, id: name.into(), area: 0, pos: at.point(v3(0.0, 0.26, 0.0)), body: None, fuel: Fuel::Campfire, lit: true, shadow: true, mesh: None });
}

fn log_seat(s: &mut Site, u: f32, z: f32, yaw: f32) -> Iso {
    s.stand("log", u, z, yaw, 0.6, 0.05, |g| {
        g.mat(Mat::Bark, [0.40, 0.34, 0.28]);
        g.bar(v3(-0.85, 0.24, 0.0), v3(0.85, 0.24, 0.0), 0.24, 0.22, 10);
    })
}

struct Grave {
    text: &'static str,
    lines: &'static [&'static str],
    id: &'static str,
    at: (f32, f32),
    yaw: f32,
}

const NAMED: &[Grave] = &[
    Grave { id: "grave-isolt", text: "ISOLT\nOF THE FERRY\nWAITED 4 DAYS", lines: &["Isolt of the ferry. Waited four days."], at: (4.8, 334.0), yaw: -0.4 },
    Grave { id: "grave-tarrant", text: "HOB TARRANT\nWAITED 31 YEARS", lines: &["Hob Tarrant. Waited thirty-one years."], at: (-4.9, 322.0), yaw: 0.4 },
    Grave { id: "grave-anse", text: "BROTHER ANSE\nWAITED 52 YEARS\nFACING THE OTHER WAY\nAT HIS OWN REQUEST", lines: &["Brother Anse. Waited fifty-two years. Buried facing the other way, at his own request."], at: (5.0, 306.0), yaw: -0.4 },
    Grave { id: "grave-carrow", text: "THE WIDOW HADDOW\nCAME ABOUT\nA DEBT", lines: &["The widow Haddow. She came about a debt."], at: (-5.0, 292.0), yaw: 0.4 },
    Grave { id: "grave-sea", text: "A STRANGER\nASKED WHERE THE SEA\nHAD BEEN MOVED TO", lines: &["A stranger. Asked where the sea had been moved to."], at: (4.9, 278.0), yaw: -0.4 },
    Grave { id: "grave-jory", text: "JORY\nBORN HERE\nWAITED 6 YEARS", lines: &["Jory. Born here. Waited six years."], at: (-4.8, 264.0), yaw: 0.4 },
    Grave { id: "grave-pellow", text: "GILES PELLOW\nMASON\nCUT THIS HIMSELF\nAND LEFT THE DATE", lines: &["Giles Pellow, mason. He cut this himself and left the date for someone else. Nobody has filled it in."], at: (5.1, 248.0), yaw: -0.4 },
    Grave { id: "grave-t", text: "T. AND WIFE\nONE HOUR", lines: &["T., and wife. One hour."], at: (-4.9, 238.0), yaw: 0.4 },
];

fn headstone(g: &mut Geo, kind: usize, w: f32, h: f32) {
    let hw = w * 0.5;
    let t = 0.17;
    match kind {
        0 => g.wall_top(-hw, hw, 0.0, t, &[], &|x| h - hw * (1.0 - (1.0 - (x / hw).powi(2)).max(0.0).sqrt()), 12),
        1 => g.wall_top(-hw, hw, 0.0, t, &[], &|x| h - x.abs() * 0.9, 8),
        2 => g.bevel(v3(-hw, 0.0, -t * 0.6), v3(hw, h * 0.82, t * 0.6), 0.03),
        3 => {
            g.bevel(v3(-hw * 0.9, 0.0, -hw * 0.6), v3(hw * 0.9, h * 0.35, hw * 0.6), 0.03);
            g.at(v3(0.0, h * 0.35, 0.0), |g| g.taper(&[v2(-hw * 0.55, -hw * 0.45), v2(hw * 0.55, -hw * 0.45), v2(hw * 0.55, hw * 0.45), v2(-hw * 0.55, hw * 0.45)], 0.0, h * 0.95, 0.45, v2(0.0, 0.0)));
        }
        _ => {
            // Broken off across the middle.
            g.wall_top(-hw, hw, 0.0, t, &[], &|x| h * (0.52 + 0.22 * x / hw + 0.05 * (x * 31.0).sin()), 9)
        }
    }
}

fn graves(s: &mut Site) {
    for n in NAMED {
        named(s, n.id, n.text, n.lines, n.at, n.yaw, 1.0);
    }
    let mut r = Rng::new(404);
    let mut count = 0;
    for row in 0..11 {
        for col in 0..12 {
            for side in [-1.0f32, 1.0] {
                let (u, z) = (side * (8.0 + col as f32 * 2.7 + r.s() * 0.55), 336.0 - row as f32 * 8.6 + r.s() * 0.9);
                // Thinner towards the edges, where fewer people gave up.
                if r.f() < 0.22 + 0.035 * col as f32 {
                    continue;
                }
                let x = axis(z) + u;
                if !s.free(x, z, 0.6) || s.land.slope(x, z) > 0.42 {
                    continue;
                }
                let kind = [0, 0, 0, 1, 2, 2, 3, 4][r.int(8)];
                let (w, h) = (r.range(0.55, 0.85), r.range(0.85, 1.35));
                let lean = Quat::from_rotation_x(r.s() * 0.10) * Quat::from_rotation_z(r.s() * 0.13);
                let shade = r.range(0.72, 1.0);
                s.stand("gravestone", u, z, r.s() * 0.22, 0.4, 0.24, |g| {
                    g.mat(Mat::Carved, STONE.map(|c| c * shade));
                    g.place(Vec3::ZERO, lean, |g| headstone(g, kind, w, h));
                });
                count += 1;
            }
        }
    }
    debug_assert!(count > 80, "only {count} graves");
    // One dug and not used.
    let at = s.on(10.5, 243.0);
    s.b.solid("spare slab", Support::Rests, |g| g.place(at + v3(0.0, -0.10, 0.0), Quat::from_rotation_y(0.2), |g| {
        g.mat(Mat::Carved, STONE.map(|c| c * 0.95));
        g.bevel(v3(-0.55, 0.0, -1.05), v3(0.55, 0.26, 1.05), 0.03);
    }));
    s.taken.push((at.x, at.z, 1.4));
}

/// Things put there for anybody who wanders off the road.
fn asides(s: &mut Site) {
    // Three stones one behind another, each a good deal bigger than the last.
    for (id, text, lines, u, k) in [
        ("grave-young", "A YOUNG GENTLEMAN\nASKED IF WE KNEW\nWHO HIS FATHER WAS", &["A young gentleman. He asked if they knew who his father was."][..], 8.6f32, 0.92f32),
        ("grave-father", "HIS FATHER\nCAME TO SEE\nABOUT IT", &["His father. Came to see about it."][..], 11.4, 1.32),
        ("grave-old", "THE GRANDFATHER\nWOKEN SPECIALLY\nAFTER 3000 YEARS", &["The grandfather, woken specially, after three thousand years. There is a fourth plot marked out behind him with string, and it is enormous."][..], 14.8, 1.85),
    ] {
        named(s, id, text, lines, (u, 271.5), -0.75, k);
    }
    let plot = s.on(20.6, 274.6);
    s.b.solid("string", Support::Rests, |g| {
        let ring = |i: usize| -> Vec3 {
            let (x, z) = [(-2.6f32, -2.2f32), (2.6, -2.2), (2.6, 2.2), (-2.6, 2.2)][i % 4];
            let q = Quat::from_rotation_y(-0.75) * v3(x, 0.0, z);
            let p = v3(plot.x + q.x, 0.0, plot.z + q.z);
            v3(p.x, s.land.low(p.x, p.z, 0.1), p.z)
        };
        for i in 0..4 {
            let (a, c) = (ring(i), ring(i + 1));
            g.mat(Mat::Wood, [0.50, 0.40, 0.28]);
            g.bar(a - Vec3::Y * 0.2, a + Vec3::Y * 0.42, 0.028, 0.022, 7);
            g.mat(Mat::Cloth, [0.80, 0.74, 0.60]);
            let line: Vec<Vec3> = (0..=6).map(|k| { let t = k as f32 / 6.0; a.lerp(c, t) + Vec3::Y * (0.36 - 0.25 * t * (1.0 - t)) }).collect();
            g.sweep(&ngon(5, 0.008, 0.0), &line, Vec3::Y, false, true);
        }
    });
    s.taken.push((plot.x, plot.z, 3.6));
    // One who has been here before, and knows it.
    let at = named(s, "grave-twice", "DIED AGED 500\nTHEN AGED 15\nREGRETS NOTHING", &[
        "Died aged five hundred, then aged fifteen. Regrets nothing. The ground in front has never been dug.",
        "A cicada has hold of the top of the stone, months out of its season. One wing is green and the other is brown.",
        "You have read this stone before, and it went worse last time. You are quite certain of both.",
    ], (-9.8, 283.0), 0.5, 1.0);
    s.b.ghost("cicada", Support::Fixed, |g| g.place(at.point(v3(0.25, 1.36, 0.085)), at.q * Quat::from_rotation_z(0.35), |g| g.with(Affine3A::from_scale(Vec3::splat(1.35)), nods::cicada)));
    let at = named(s, "grave-bolt", "MAGDA STROUD\nSTRUCK BY LIGHTNING\n8 TIMES AND ALWAYS\nFELT BETTER FOR IT", &["Magda Stroud. Struck by lightning eight times, and always felt better for it.", "The stone is split from the top down, and the edges of the split have run like wax. Nine, then."], (-11.6, 299.0), 0.5, 1.0);
    s.b.solid("split in the stone", Support::Fixed, |g| g.place(at.p, at.q, |g| {
        g.mat(Mat::Ash, [0.035, 0.03, 0.03]);
        let zig = [(0.10f32, 1.615f32, 0.030f32), (0.045, 1.52, 0.024), (0.085, 1.44, 0.018), (0.04, 1.365, 0.004)];
        for w in zig.windows(2) {
            let ((x0, y0, r0), (x1, y1, r1)) = (w[0], w[1]);
            g.quad(v3(x1 - r1, y1, 0.0885), v3(x1 + r1, y1, 0.0885), v3(x0 + r0, y0, 0.0885), v3(x0 - r0, y0, 0.0885));
        }
        // Scorched turf, in a ring.
        for k in 0..13 {
            let (a, l) = (TAU * k as f32 / 13.0 + 0.2 * (k as f32 * 2.3).sin(), 0.62 + 0.34 * ((k * 5) % 7) as f32 / 7.0);
            let (c, d) = (Vec2::from_angle(a - 0.30) * 0.5, Vec2::from_angle(a + 0.30) * 0.5);
            let e = Vec2::from_angle(a) * l;
            g.mat(Mat::Ash, [0.085, 0.07, 0.055]);
            g.tri(v3(0.0, 0.285, 0.0), v3(d.x, 0.27, d.y), v3(c.x, 0.27, c.y));
            g.tri(v3(c.x, 0.27, c.y), v3(d.x, 0.27, d.y), v3(e.x, 0.235, e.y));
        }
    }));

    // A well, with a tenant.
    let mut wet = Vec3::ZERO;
    let at = s.stand("well", -24.0, 113.0, 0.35, 1.0, 0.03, |g| wet = nods::well(g));
    s.say("frog", "Look down the well", at.point(wet), 0.30, 2.6, &[
        "There is a frog at the bottom. It has the whole of the sky in there with it, which is round, and about a yard across.",
        "It looks at you as if you had come to sell it something.",
    ]);

    // Water, carried up to the door by somebody who wanted to learn to fly.
    let at = Iso::yaw(v3(7.2, DOOR_Y, STAIR_Z - 2.2), 0.22);
    let mut tag = Vec3::ZERO;
    s.b.solid("yoke and buckets", Support::Rests, |g| g.place(at.p, at.q, |g| tag = nods::yoke(g)));
    s.say("yoke", "Look at the buckets", at.point(tag), 0.42, 2.6, &[
        "A yoke and two buckets, full to the brim. The tag says ASKED TO BE TAUGHT TO FLY. TO CARRY THESE UP THE STEPS UNTIL TOLD TO STOP.",
        "There are three years of chalk marks down the side of the bucket. The steps are dry.",
    ]);

    // Under the cliff, where people land.
    let (u, z) = (54.5, 269.0);
    let den = Iso::yaw(v3(axis(z) + u, 0.0, z), -FRAC_PI_2);
    let rocks = [(-2.75f32, -0.9f32, 3.5f32, 201u64), (2.75, -1.2, 3.4, 203), (0.2, -4.2, 4.2, 204)];
    for (x, zz, k, seed) in rocks {
        let p = den.point(v3(x, 0.0, zz));
        let m = figures::boulder(seed);
        s.stand("den wall", p.x - axis(p.z), p.z, 0.6 * x, k * 0.4, 0.10, |g| g.with(Affine3A::from_scale_rotation_translation(v3(k, k * 1.15, k), Quat::IDENTITY, v3(0.0, k * 0.40, 0.0)), |g| {
            g.mat(Mat::Rock, [1.0; 3]);
            g.add_dyed(&m)
        }));
    }
    let floor = s.land.low(den.p.x, den.p.z, 0.6);
    let roof = den.point(v3(0.0, 0.0, -1.3)) + Vec3::Y * (floor + 2.62);
    let slab = figures::boulder(205);
    s.b.solid("den roof", Support::Fixed, |g| g.with(Affine3A::from_scale_rotation_translation(v3(6.2, 2.1, 6.0), Quat::from_rotation_y(0.12) * Quat::from_rotation_z(0.07), roof), |g| {
        g.mat(Mat::Rock, [1.0; 3]);
        g.add_dyed(&slab)
    }));
    s.taken.push((den.p.x, den.p.z, 6.4));
    let put = |s: &Site, x: f32, zz: f32, r: f32| -> Vec3 { let p = den.point(v3(x, 0.0, zz)); v3(p.x, s.land.low(p.x, p.z, r) - 0.015, p.z) };
    let p = put(s, -0.25, -0.55, 0.3);
    s.b.solid("straw cushion", Support::Rests, |g| g.at(p, nods::cushion));
    let p = put(s, 0.55, -0.75, 0.25);
    let q = den.q * Quat::from_rotation_y(-0.25);
    let mut lid = Iso::ID;
    s.b.solid("somebody's box", Support::Rests, |g| g.place(p, q, |g| lid = nods::box_of_nothing(g)));
    s.read("fallen-note", "Read the inside of the lid", p + q * lid.p, 0.30, 2.6, false);
    // Not everybody has to fall.
    let p = put(s, 1.0, 0.55, 0.25);
    let mut list = Vec3::ZERO;
    s.b.solid("coil of rope", Support::Rests, |g| g.place(p, q, |g| list = nods::rope(g)));
    s.say("rope", "Look at the rope", p + q * list, 0.26, 2.6, &[
        "Fifty fathoms of good rope, coiled and dry. Somebody knew exactly how long to cut it.",
        "There is a list on top, in a small neat hand. Manual, sword, pill, all ticked. The next line is a date, some years off yet, and the name of a village.",
    ]);
    // The tree that breaks the fall, and what it has kept.
    let (tu, tz) = (u + 1.0, z + 6.3);
    let (trunk, crown) = figures::dead_tree(77, 9.5);
    let x = axis(tz) + tu;
    let at = Iso::yaw(v3(x, s.land.low(x, tz, 0.5) - 0.12, tz), 0.4);
    s.b.solid("the tree that breaks the fall", Support::Rests, |g| g.place(at.p, at.q, |g| g.add(&trunk)));
    s.b.ghost("its branches", Support::Fixed, |g| g.place(at.p, at.q, |g| g.add(&crown)));
    s.taken.push((x, tz, 1.8));
    let mut r = Rng::new(31);
    let mut twigs: Vec<Vec3> = vec![];
    for _ in 0..4000 {
        let v = crown.verts[r.int(crown.verts.len())].p();
        if twigs.len() < 9 && (2.6..7.6).contains(&v.y) && twigs.iter().all(|t| t.distance(v) > 1.1) {
            twigs.push(v);
        }
    }
    s.b.ghost("scraps of silk", Support::Hangs, |g| g.place(at.p, at.q, |g| nods::silks(g, &twigs)));
    s.say("silk", "Look up into the tree", at.p + Vec3::Y * 1.9, 0.45, 3.0, &["Scraps of silk, all the way up, and none of it cheap. Several good coats have come down through this tree at some speed."]);
}

/// A stone with somebody's name on it, `k` times the usual size.
fn named(s: &mut Site, id: &'static str, text: &'static str, lines: &'static [&'static str], at: (f32, f32), yaw: f32, k: f32) -> Iso {
    let at = s.stand("named stone", at.0, at.1, yaw, 0.5 * k, 0.22, |g| {
        g.mat(Mat::Carved, STONE);
        g.with(Affine3A::from_scale(v3(k, k, k.sqrt())), |g| headstone(g, 0, 1.12, 1.62));
    });
    s.sign(text, Iso::new(at.point(v3(0.0, 1.02 * k, 0.085 * k.sqrt() + 0.002)), at.q), 1.06 * k, 0.62 * k, 0.080 * k);
    s.say(id, "Read the stone", at.point(v3(0.0, 1.0 * k.min(1.4), 0.1 * k.sqrt())), 0.46 * k.min(1.3), 2.6, lines);
    at
}

fn wild(s: &mut Site, _w: &mut World) {
    let trees: Vec<(Mesh, Mesh)> = (0..5).map(|i| figures::dead_tree(500 + i * 7, 9.0 + i as f32 * 0.8)).collect();
    let mut r = Rng::new(909);
    let put = |s: &mut Site, r: &mut Rng, x: f32, z: f32, k: f32| {
        let (t, c) = &trees[r.int(5)];
        let at = Affine3A::from_scale_rotation_translation(Vec3::splat(k), Quat::from_rotation_y(r.f() * TAU), v3(x, s.land.low(x, z, 0.5 * k).min(s.land.low(x, z, 1.15 * k)) - 0.12, z));
        s.b.solid("dead tree", Support::Rests, |g| g.with(at, |g| g.add(t)));
        s.b.ghost("dead branches", Support::Fixed, |g| g.with(at, |g| g.add(c)));
        s.taken.push((x, z, 1.6 * k));
    };
    // Two that frame the first sight of it, then wherever there is room.
    let p = s.on(-9.5, 531.0);
    put(s, &mut r, p.x, p.z, 0.85);
    let p = s.on(10.5, 516.0);
    put(s, &mut r, p.x, p.z, 1.0);
    let mut n = 0;
    for _ in 0..900 {
        if n >= 30 {
            break;
        }
        let z = r.range(90.0, 500.0);
        let u = r.s() * 66.0;
        let x = axis(z) + u;
        if u.abs() > width(u, z) - 5.0 || !s.free(x, z, 2.6) || s.land.slope(x, z) > 0.5 {
            continue;
        }
        let k = r.range(0.62, 1.15);
        put(s, &mut r, x, z, k);
        n += 1;
    }
    // Skeletons of trees along the western lip, against the light.
    for i in 0..12 {
        let z = 470.0 - 29.0 * i as f32 + r.s() * 7.0;
        let u = -(width(-1.0, z) + 17.0 + r.f() * 7.0);
        put(s, &mut r, axis(z) + u, z, 0.9);
    }
    let rocks: Vec<Mesh> = (0..6).map(|i| boulder(200 + i)).collect();
    let mut n = 0;
    for _ in 0..1500 {
        if n >= 70 {
            break;
        }
        let z = r.range(84.0, 520.0);
        let side = if r.chance(0.5) { -1.0f32 } else { 1.0 };
        let edge = width(side, z);
        let u = side * if r.chance(0.65) { edge - r.range(1.0, 9.0) } else { r.range(6.0, edge) };
        let x = axis(z) + u;
        let k = r.range(0.7, 2.6);
        if !s.free(x, z, k * 0.6) {
            continue;
        }
        let q = Quat::from_rotation_y(r.f() * TAU) * Quat::from_rotation_x(r.s() * 0.4);
        let m = &rocks[r.int(6)];
        s.stand("boulder", u, z, 0.0, k * 0.3, 0.08 * k, |g| {
            g.with(Affine3A::from_scale_rotation_translation(Vec3::splat(k), q, v3(0.0, k * 0.24, 0.0)), |g| {
                g.mat(Mat::Rock, [1.0; 3]);
                g.add_dyed(m)
            })
        });
        n += 1;
    }
}

fn triggers(s: &mut Site) {
    for (id, z, half, text, checkpoint) in [
        ("start", START_Z, 9.0, "The road goes down to it. You looked for the top on the first day out, and then you stopped looking.", true),
        ("aqueduct", 408.0, 5.0, "", true),
        ("graves", 338.0, 5.0, "They are buried in the order they gave up.", true),
        ("fallen", 224.0, 5.0, "There were three of these. The other two are still standing.", true),
        ("camps", 138.0, 6.0, "Smoke, and somebody coughing. Two fires, with the road kept clear between them.", true),
        ("steps", 56.0, 5.0, "The steps are worn hollow by people going up to knock.", true),
        ("gap", 1.5, 4.0, "The air from inside is warmer than you expected. Beeswax, ink, something with onions.", true),
    ] {
        let c = v3(axis(z), if z < 40.0 { DOOR_Y } else { s.land.at(axis(z), z) }, z);
        s.b.a.triggers.push(Trigger { id, center: c + Vec3::Y * 2.0, half: v3(if z < 60.0 && z > 40.0 { 21.0 } else if z < 10.0 { 6.0 } else { 26.0 }, 6.0, half), text, checkpoint });
    }
}

/// A tuft of `n` blades spread over `wide`, up to `tall`. Colours run from
/// `root` to `tip`. Blades bend over under their own weight.
#[allow(clippy::too_many_arguments)]
pub fn tuft(seed: u64, n: usize, rings: usize, wide: f32, tall: (f32, f32), thick: f32, root: [f32; 3], tip: [f32; 3], seeds: bool) -> Mesh {
    let mut g = Geo::new(Mat::Grass);
    let mut r = Rng::new(seed);
    for _ in 0..n {
        let (a, d) = (r.f() * TAU, wide * r.f().sqrt());
        let foot = v3(a.cos() * d, -0.05, a.sin() * d);
        let b = a + r.s() * 1.3;
        let lean = v3(b.cos(), 0.0, b.sin());
        let h = r.range(tall.0, tall.1) * (1.0 - 0.35 * d / wide);
        let bend = h * r.range(0.15, 0.75);
        let side = v3(-lean.z, 0.0, lean.x) * thick * r.range(0.7, 1.25);
        let n = (lean * 0.35 + Vec3::Y).normalize();
        let shade = r.range(0.78, 1.18);
        let at = |t: f32| foot + lean * bend * t * t + v3(0.0, h * (t - 0.18 * t * t * bend / h), 0.0);
        let base = g.mesh.verts.len() as u32;
        for k in 0..=rings {
            let t = k as f32 / rings as f32;
            g.open = mix(0.40, 1.0, (t * 1.6).min(1.0));
            g.sway = t * t;
            g.tint = std::array::from_fn(|c| mix(root[c], tip[c], t) * shade);
            let w = side * (1.0 - t * t * 0.55);
            if k == rings && !seeds {
                g.vert(at(t), n, v2(0.0, h));
            } else {
                g.vert(at(t) - w, n, v2(0.0, h * t));
                g.vert(at(t) + w, n, v2(thick, h * t));
            }
        }
        for k in 0..rings as u32 {
            let q = base + k * 2;
            if k + 1 == rings as u32 && !seeds {
                g.index3(q, q + 1, q + 2);
            } else {
                g.index3(q, q + 1, q + 3);
                g.index3(q, q + 3, q + 2);
            }
        }
        if seeds {
            // A feathery head.
            g.tint = [0.40, 0.29, 0.17].map(|c| c * shade);
            let (top, up) = (at(1.0), (at(1.0) - at(0.85)).normalize());
            for w in [side.normalize(), lean] {
                let q = g.mesh.verts.len() as u32;
                g.vert(top - up * 0.02, n, v2(0.0, 0.0));
                g.vert(top + up * 0.05 + w * 0.006, n, v2(0.0, 0.0));
                g.vert(top + up * 0.05 - w * 0.006, n, v2(0.0, 0.0));
                g.vert(top + up * 0.14, n, v2(0.0, 0.0));
                g.index3(q, q + 1, q + 2);
                g.index3(q + 1, q + 3, q + 2);
            }
        }
    }
    g.mesh
}

/// Grass, tall stems and pebbles, wherever nothing else stands. Never
/// collided with.
fn grow_grass(w: &mut World, land: &Land, taken: &[(f32, f32, f32)]) {
    let turf = |n: f32, wide: f32, rings: usize| [
        tuft(6, (30.0 * n) as usize, rings, 0.40, (0.14, 0.36), 0.0080 * wide, [0.085, 0.085, 0.036], [0.360, 0.330, 0.145], false),
        tuft(7, (30.0 * n) as usize, rings, 0.40, (0.18, 0.48), 0.0075 * wide, [0.100, 0.088, 0.040], [0.500, 0.400, 0.195], false),
        tuft(8, (18.0 * n) as usize, rings, 0.26, (0.40, 0.85), 0.0046 * wide, [0.110, 0.095, 0.045], [0.500, 0.390, 0.200], rings > 1),
    ];
    let first = w.meshes.len();
    w.meshes.extend(turf(1.0, 1.0, 3));
    w.meshes.extend(turf(0.40, 2.1, 1));
    let bvh = &w.areas[0].bvh;
    let clear = |x: f32, z: f32| taken.iter().all(|(a, b, q)| v2(x - a, z - b).length() > (q - 0.75).max(0.2));
    // Rows of the valley are sown separately, so several can be sown at once.
    let rows = 64;
    let next = std::sync::atomic::AtomicUsize::new(0);
    let sown: Vec<std::sync::Mutex<[Vec<[glam::Vec4; 2]>; 3]>> = (0..rows).map(|_| Default::default()).collect();
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |v| v.get()).min(8) {
            s.spawn(|| loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if k >= rows {
                    break;
                }
                let mut r = Rng::new(8181 + k as u64);
                let mut out: [Vec<[glam::Vec4; 2]>; 3] = Default::default();
                let (z0, dz) = (68.0 + 500.0 * k as f32 / rows as f32, 500.0 / rows as f32);
                for _ in 0..4200 {
                    let z = z0 + dz * r.f();
                    // Thicker near the road, where it is looked at.
                    let u = r.s() * r.f().powf(0.35) * (width(1.0, z).max(width(-1.0, z)) + 1.0);
                    let x = axis(z) + u;
                    let c = cover(x, z, land.slope(x, z));
                    if r.f() > c[0] * 1.5 - 0.12 || c[2] > 0.35 || c[1] > 0.5 || !clear(x, z) {
                        continue;
                    }
                    let y = land.at(x, z);
                    // Not under anything.
                    if bvh.ray(v3(x, y + 6.0, z), Vec3::NEG_Y, 5.8, true).is_some() {
                        continue;
                    }
                    let patch = noise2(v2(x / 9.0, z / 9.0), 83) + 0.5 * noise2(v2(x / 2.7, z / 2.7), 84);
                    let kind = if patch > 0.35 && r.chance(0.5) { 2 } else { (patch + r.s() * 0.5 > 0.0) as usize };
                    // Lie along the slope.
                    let e = 0.4;
                    let n = v3(land.at(x - e, z) - land.at(x + e, z), 2.0 * e, land.at(x, z - e) - land.at(x, z + e)).normalize();
                    let yaw = r.f() * TAU;
                    let m = Quat::from_rotation_y(-yaw) * n;
                    let size = r.range(0.75, 1.25) * (1.0 + 0.25 * patch);
                    out[kind].push([v3(x, y, z).extend(yaw), glam::Vec4::new(size, m.z.atan2(m.y), (-m.x).asin(), r.range(0.70, 1.0))]);
                }
                *sown[k].lock().unwrap() = out;
            });
        }
    });
    let mut all: [Vec<[glam::Vec4; 2]>; 3] = Default::default();
    for m in sown {
        for (a, b) in all.iter_mut().zip(m.into_inner().unwrap()) {
            a.extend(b);
        }
    }
    for (i, inst) in all.into_iter().enumerate() {
        w.areas[0].scatter.push(Scatter { name: ["short grass", "grass", "tall grass"][i], mesh: first + i, inst, range: [46.0, 58.0, 80.0][i], far: Some((first + 3 + i, 17.0)), dense: false });
    }

    let mut m = figures::pebble();
    m.verts.iter_mut().for_each(|v| v.color = [150, 143, 134, 255]);
    w.meshes.push(m);
    let peb = w.meshes.len() - 1;
    let mut inst = vec![];
    let mut r = Rng::new(8182);
    for i in 0..9000 {
        let z = r.range(56.0, 566.0);
        // Along the road, and fallen under the cliffs.
        let u = if i < 3200 { r.s() * 13.0 } else {
            let side = if r.chance(0.5) { -1.0f32 } else { 1.0 };
            side * (width(side, z) + 2.0 - 11.0 * r.f() * r.f())
        };
        let x = axis(z) + u;
        if !clear(x, z) && z > 70.0 {
            continue;
        }
        let k = 0.05 + if i < 3200 { 0.16 } else { 0.42 } * r.f().powi(3);
        inst.push([v3(x, land.at(x, z) + k * 0.12, z).extend(r.f() * TAU), glam::Vec4::new(k, r.s() * 0.5, r.s() * 0.5, r.range(0.6, 1.0))]);
    }
    w.areas[0].scatter.push(Scatter { name: "pebbles", mesh: peb, inst, range: 34.0, far: None, dense: false });
}
