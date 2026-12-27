//! Bounced light indoors. A lattice of probes hangs in every room that asks
//! for one. Each looks out in many directions once, at loading, and remembers
//! what it saw: where, facing which way, what colour, and how much sun or sky
//! was on it. When a flame is lit, those remembered spots are lit again on a
//! thread of their own, a few bounces deep, and the drawing thread eases
//! towards the answer. Nothing is spent while nothing changes.

use crate::gpu::Gpu;
use crate::scene::{breadth, DynLight};
use glam::{Quat, Vec3, Vec4};
use spire_sim::geo::Mat;
use spire_sim::level::Env;
use spire_sim::world::World;
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use wgpu::*;

const RAYS: usize = 72;
const WIDE: usize = 40;
const HIGH: usize = 20;
const BOUNCES: usize = 7;

/// Red, green and blue; each a mean and a lean towards x, y and z.
type Sh = [Vec4; 3];

#[derive(Clone, Copy)]
struct Spot {
    p: Vec3,
    n: Vec3,
    /// How much of the light that lands here goes on.
    al: Vec3,
    /// Light that comes from here whatever the flames do.
    own: Vec3,
    /// False where this probe looked through a doorway or a window.
    here: bool,
}

pub struct Field {
    lo: Vec3,
    step: Vec3,
    dims: [usize; 3],
    spots: Vec<Spot>,
    /// Probes that ended up inside something borrow from their neighbours.
    lend: Vec<Option<usize>>,
    /// Where a place is joined to itself, a probe at the join and the one that
    /// hangs in the same spot at the other end, and how to turn from that one's
    /// directions into this one's. They must agree, or the join shows.
    same: Vec<(usize, usize, Quat)>,
    dirs: Vec<Vec3>,
    /// First layer in the shared texture.
    pub z0: u32,
}

fn sky(e: &Env, d: Vec3) -> Vec3 {
    if !e.sky {
        return Vec3::ZERO;
    }
    let up = d.y.clamp(0.0, 1.0);
    let s = d.dot(e.sun_dir).max(0.0);
    let mut c = e.horizon.lerp(e.zenith, up.powf(0.42));
    c = c.lerp((e.cloud_dark + e.cloud_lit * 0.12) * 1.3, e.cloud_cover * 0.7 * (up / 0.3).min(1.0));
    c += e.glow * (s.powi(6) * 0.5);
    c.lerp(e.ground, ((0.05 - d.y) / 0.2).clamp(0.0, 1.0))
}

impl Field {
    fn build(w: &World, area: usize, albedo: &[Vec3], z0: u32) -> Option<Field> {
        let a = &w.areas[area];
        let (lo, hi, want) = a.probes?;
        let size = hi - lo;
        let most = [WIDE, HIGH, WIDE];
        let dims: [usize; 3] = std::array::from_fn(|i| ((size[i] / want).ceil() as usize + 1).clamp(2, most[i]));
        let step = Vec3::from_array(std::array::from_fn(|i| size[i] / (dims[i] - 1) as f32));
        let n = dims[0] * dims[1] * dims[2];
        let dirs: Vec<Vec3> = (0..RAYS)
            .map(|i| {
                let y = 1.0 - 2.0 * (i as f32 + 0.5) / RAYS as f32;
                let (s, c) = (i as f32 * 2.399_963_1).sin_cos();
                let r = (1.0 - y * y).sqrt();
                Vec3::new(r * c, y, r * s)
            })
            .collect();
        let mut spots = vec![Spot { p: Vec3::ZERO, n: Vec3::Y, al: Vec3::ZERO, own: Vec3::ZERO, here: false }; n * RAYS];
        let mut inside = vec![false; n];
        let next = Mutex::new(spots.chunks_mut(RAYS).zip(&mut inside).enumerate());
        std::thread::scope(|s| {
            for _ in 0..std::thread::available_parallelism().map_or(4, |v| v.get()) {
                s.spawn(|| loop {
                    let Some((i, (out, bad))) = next.lock().unwrap().next() else { break };
                    let o = lo + step * at(dims, i);
                    let turn = Quat::from_euler(glam::EulerRot::YXZ, i as f32 * 1.7, i as f32 * 2.9, 0.0);
                    let mut backs = 0;
                    for (d, spot) in dirs.iter().zip(out) {
                        let d = turn * *d;
                        let (hit, through) = w.light_ray(area, o, d, 400.0);
                        let glass = if through { albedo[Mat::Glass as usize] } else { Vec3::ONE };
                        let Some(h) = hit else {
                            let mut out_of = area;
                            // Out through a doorway into the open, perhaps.
                            if let Some((_, k)) = w.first_crossing(area, o, o + d * 400.0) {
                                out_of = a.portals[k].to_area;
                            }
                            *spot = Spot { p: o + d * 400.0, n: -d, al: Vec3::ZERO, own: sky(&w.areas[out_of].env, d) * glass, here: false };
                            continue;
                        };
                        let there = &w.areas[h.area];
                        let e = &there.env;
                        backs += h.back as usize;
                        let mat = h.mat as usize;
                        let mean = if mat < albedo.len() { albedo[mat] } else { Vec3::splat(0.3) };
                        let al = (mean * h.tint).min(Vec3::splat(0.9)) * if h.back { 0.0 } else { 1.0 };
                        let mut own = if h.mat == Mat::Glow { h.tint } else { Vec3::ZERO };
                        let face = h.normal.dot(e.sun_dir);
                        if e.sun != Vec3::ZERO && face > 0.0 && !h.back {
                            let (block, pane) = w.light_ray(h.area, h.pos + h.normal * 0.02, e.sun_dir, 900.0);
                            // A backdrop is only light, and lets light by.
                            if block.is_none_or(|b| b.mat == Mat::Glow) {
                                own += al * e.sun * face / std::f32::consts::PI * if pane { albedo[Mat::Glass as usize] } else { Vec3::ONE };
                            }
                        }
                        if h.area != area {
                            own += al * (e.ambient_up * 0.5 + e.ambient_down * 0.5);
                        }
                        *spot = Spot { p: h.pos, n: h.normal, al, own: own * glass, here: h.area == area };
                    }
                    *bad = backs * 4 > RAYS;
                });
            }
        });
        // Whoever is buried asks the nearest who is not.
        let lend = (0..n)
            .map(|i| {
                if !inside[i] {
                    return None;
                }
                let p = at(dims, i);
                (0..n).filter(|k| !inside[*k]).min_by(|a, b| at(dims, *a).distance_squared(p).total_cmp(&at(dims, *b).distance_squared(p)))
            })
            .collect();
        let mut same = vec![];
        for p in a.portals.iter().filter(|p| p.to_area == area) {
            for i in 0..n {
                let o = lo + step * at(dims, i);
                let l = p.local(o);
                if l.z.abs() > 0.05 || !p.inside(l, 0.0) {
                    continue;
                }
                let there = p.xf.point(o);
                if let Some(k) = (0..n).find(|k| (lo + step * at(dims, *k)).distance(there) < 0.1) {
                    same.push((i, k, p.xf.q.inverse()));
                }
            }
        }
        Some(Field { lo, step, dims, spots, lend, same, dirs, z0 })
    }

    fn count(&self) -> usize {
        self.lend.len()
    }

    /// Light falling at a spot, from the probes round it.
    fn falling(&self, sh: &[Sh], p: Vec3, n: Vec3) -> Vec3 {
        let q = (p + n * self.step * 0.45 - self.lo) / self.step;
        let top = Vec3::new(self.dims[0] as f32 - 1.001, self.dims[1] as f32 - 1.001, self.dims[2] as f32 - 1.001);
        let q = q.clamp(Vec3::ZERO, top);
        let f = q.floor();
        let t = q - f;
        let b = [f.x as usize, f.y as usize, f.z as usize];
        let mut s = [Vec4::ZERO; 3];
        for k in 0..8usize {
            let c = [k & 1, k >> 1 & 1, k >> 2];
            let w = (if c[0] == 1 { t.x } else { 1.0 - t.x }) * (if c[1] == 1 { t.y } else { 1.0 - t.y }) * (if c[2] == 1 { t.z } else { 1.0 - t.z });
            let e = &sh[((b[2] + c[2]) * self.dims[1] + b[1] + c[1]) * self.dims[0] + b[0] + c[0]];
            for (a, e) in s.iter_mut().zip(e) {
                *a += *e * w;
            }
        }
        let l = Vec4::new(1.0, n.x * 0.667, n.y * 0.667, n.z * 0.667);
        Vec3::new(s[0].dot(l), s[1].dot(l), s[2].dot(l)).max(Vec3::ZERO)
    }
}

fn at(d: [usize; 3], i: usize) -> Vec3 {
    Vec3::new((i % d[0]) as f32, (i / d[0] % d[1]) as f32, (i / (d[0] * d[1])) as f32)
}

#[derive(Clone, Copy, PartialEq)]
struct Lamp {
    p: Vec3,
    c: Vec3,
    r: f32,
}

#[derive(Default)]
struct Desk {
    job: Option<(u64, Vec<(usize, Vec<Lamp>)>)>,
    over: bool,
}

struct Answer {
    serial: u64,
    last: bool,
    area: usize,
    sh: Vec<Sh>,
}

pub struct Probes {
    pub fields: Arc<Vec<Option<Field>>>,
    desk: Arc<(Mutex<Desk>, Condvar)>,
    answers: Receiver<Answer>,
    shown: Vec<Vec<Sh>>,
    goal: Vec<Vec<Sh>>,
    /// False once what is shown has reached what is wanted.
    moving: Vec<bool>,
    pub tex: [Texture; 3],
    pub size: Vec3,
    serial: u64,
    asked: Vec<(usize, Vec<Lamp>)>,
    asked_at: f32,
    time: f32,
}

impl Drop for Probes {
    fn drop(&mut self) {
        self.desk.0.lock().unwrap().over = true;
        self.desk.1.notify_all();
    }
}

impl Probes {
    /// `albedo` is each material's average colour.
    pub fn new(gpu: &Gpu, w: &Arc<World>, albedo: &[Vec3]) -> Probes {
        let mut z = 0;
        let mut fields = vec![];
        for i in 0..w.areas.len() {
            let f = Field::build(w, i, albedo, z);
            z += f.as_ref().map_or(0, |f| f.dims[2] as u32);
            fields.push(f);
        }
        let fields = Arc::new(fields);
        let size = [WIDE as u32, HIGH as u32, z.max(1)];
        let tex = ["red", "green", "blue"].map(|l| {
            gpu.device.create_texture(&TextureDescriptor {
                label: Some(l),
                size: Extent3d { width: size[0], height: size[1], depth_or_array_layers: size[2] },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D3,
                format: TextureFormat::Rgba16Float,
                usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
        });
        let desk: Arc<(Mutex<Desk>, Condvar)> = Default::default();
        let (send, answers) = channel();
        if fields.iter().any(|f| f.is_some()) {
            let (f, d, w) = (fields.clone(), desk.clone(), w.clone());
            std::thread::Builder::new().name("bounced light".into()).spawn(move || work(&f, &w, &d, &send)).expect("a thread can be started");
        }
        let none = |f: &Option<Field>| vec![[Vec4::ZERO; 3]; f.as_ref().map_or(0, |f| f.count())];
        Probes {
            shown: fields.iter().map(none).collect(),
            goal: fields.iter().map(none).collect(),
            moving: vec![false; fields.len()],
            fields,
            desk,
            answers,
            tex,
            size: Vec3::new(size[0] as f32, size[1] as f32, size[2] as f32),
            serial: 0,
            asked: vec![],
            asked_at: -1.0,
            time: 0.0,
        }
    }

    pub fn bytes(&self) -> u64 {
        (self.size.x * self.size.y * self.size.z) as u64 * 24
    }

    /// Where to find a place's probes: corner, steps, size, first layer.
    pub fn table(&self, area: usize) -> [Vec4; 3] {
        let Some(f) = self.fields.get(area).and_then(|f| f.as_ref()) else { return [Vec4::ZERO; 3] };
        [
            f.lo.extend(1.0),
            f.step.recip().extend(f.z0 as f32),
            Vec4::new(f.dims[0] as f32, f.dims[1] as f32, f.dims[2] as f32, f.step.min_element()),
        ]
    }

    fn ask(&mut self, areas: &[usize], lights: &[DynLight], time: f32) {
        let q = |v: Vec3, k: f32| (v * k).round() / k;
        let want: Vec<(usize, Vec<Lamp>)> = areas
            .iter()
            .filter(|a| self.fields[**a].is_some())
            .map(|a| (*a, lights.iter().filter(|l| l.area == *a && l.steady != Vec3::ZERO).map(|l| Lamp { p: q(l.pos, 5.0), c: q(l.steady, 32.0), r: l.radius }).collect()))
            .collect();
        if want.is_empty() || want == self.asked || (time - self.asked_at).abs() < 0.12 {
            return;
        }
        self.serial += 1;
        self.asked_at = time;
        self.asked = want.clone();
        self.desk.0.lock().unwrap().job = Some((self.serial, want));
        self.desk.1.notify_all();
    }

    fn take(&mut self, a: Answer) {
        let was_dark = self.shown[a.area].iter().all(|s| s[0].x == 0.0);
        if was_dark {
            // First sight of this place: no slow dawn.
            self.shown[a.area].clone_from(&a.sh);
        }
        self.goal[a.area] = a.sh;
        self.moving[a.area] = true;
    }

    /// Once a frame.
    pub fn tend(&mut self, queue: &Queue, areas: &[usize], lights: &[DynLight], time: f32) {
        self.ask(areas, lights, time);
        while let Ok(a) = self.answers.try_recv() {
            self.take(a);
        }
        let k = 1.0 - (-(time - self.time).clamp(0.0, 0.1) * 7.0).exp();
        self.time = time;
        for i in 0..self.fields.len() {
            if !self.moving[i] {
                continue;
            }
            let mut far = 0.0f32;
            for (s, g) in self.shown[i].iter_mut().zip(&self.goal[i]) {
                for (s, g) in s.iter_mut().zip(g) {
                    let d = *g - *s;
                    far = far.max(d.x.abs() / (g.x + 0.01));
                    *s += d * k;
                }
            }
            if far < 0.01 {
                self.shown[i].clone_from(&self.goal[i]);
                self.moving[i] = false;
            }
            self.send(queue, i);
        }
    }

    /// Wait for the whole answer: for pictures, which must not depend on luck.
    pub fn settle(&mut self, queue: &Queue, areas: &[usize], lights: &[DynLight], time: f32) {
        self.asked_at = -1.0;
        self.asked.clear();
        self.ask(areas, lights, time.max(1.0));
        if self.asked.is_empty() {
            return;
        }
        while let Ok(a) = self.answers.recv_timeout(std::time::Duration::from_secs(60)) {
            let done = a.last && a.serial == self.serial;
            self.take(a);
            if done {
                break;
            }
        }
        for i in 0..self.fields.len() {
            if self.moving[i] {
                self.shown[i].clone_from(&self.goal[i]);
                self.moving[i] = false;
                self.send(queue, i);
            }
        }
    }

    fn send(&self, queue: &Queue, i: usize) {
        let f = self.fields[i].as_ref().unwrap();
        for (c, t) in self.tex.iter().enumerate() {
            let px: Vec<[u16; 4]> = self.shown[i].iter().map(|s| s[c].to_array().map(half)).collect();
            queue.write_texture(
                TexelCopyTextureInfo { texture: t, mip_level: 0, origin: Origin3d { x: 0, y: 0, z: f.z0 }, aspect: TextureAspect::All },
                bytemuck::cast_slice(&px),
                TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(f.dims[0] as u32 * 8), rows_per_image: Some(f.dims[1] as u32) },
                Extent3d { width: f.dims[0] as u32, height: f.dims[1] as u32, depth_or_array_layers: f.dims[2] as u32 },
            );
        }
    }
}

/// A number in sixteen bits. Too small becomes nothing.
fn half(v: f32) -> u16 {
    let b = v.to_bits();
    let sign = (b >> 16 & 0x8000) as u16;
    let e = (b >> 23 & 0xff) as i32 - 112;
    if e <= 0 { sign } else if e >= 31 { sign | 0x7bff } else { sign | (e as u16) << 10 | (b >> 13 & 0x3ff) as u16 }
}

fn work(fields: &[Option<Field>], w: &World, desk: &(Mutex<Desk>, Condvar), send: &Sender<Answer>) {
    let mut now: Vec<Vec<Sh>> = fields.iter().map(|f| vec![[Vec4::ZERO; 3]; f.as_ref().map_or(0, |f| f.count())]).collect();
    // Which spots each flame can see. Worth keeping: flames mostly stay put.
    let mut seen: HashMap<(usize, [i32; 4]), Vec<bool>> = HashMap::new();
    loop {
        let (serial, places) = {
            let mut d = desk.0.lock().unwrap();
            loop {
                if d.over {
                    return;
                }
                if let Some(j) = d.job.take() {
                    break j;
                }
                d = desk.1.wait(d).unwrap();
            }
        };
        if seen.len() > 160 {
            seen.clear();
        }
        let lit: Vec<Vec<Vec3>> = places
            .iter()
            .map(|(a, lamps)| {
                let f = fields[*a].as_ref().unwrap();
                let bvh = &w.areas[*a].bvh;
                let mut out: Vec<Vec3> = f.spots.iter().map(|s| s.own).collect();
                for l in lamps {
                    let k = (l.p * 5.0).round().as_ivec3();
                    let see = seen.entry((*a, [k.x, k.y, k.z, (l.r * 10.0) as i32])).or_insert_with(|| {
                        f.spots
                            .iter()
                            .map(|s| {
                                let d = l.p - s.p;
                                let r = d.length();
                                s.here && r < l.r && r > 0.05 && d.dot(s.n) > 0.0 && bvh.ray_if(s.p + s.n * 0.03, d / r, r - 0.25, true, |t, _| t.mat != Mat::Glass as u8).is_none()
                            })
                            .collect()
                    });
                    for ((o, s), see) in out.iter_mut().zip(&f.spots).zip(see.iter()) {
                        if *see {
                            let d = l.p - s.p;
                            let q = d.length_squared();
                            let fall = (1.0 - (q / (l.r * l.r)).powi(2)).max(0.0).powi(2) / (q + 0.10 + breadth(l.c));
                            *o += s.al * l.c * (fall * d.normalize().dot(s.n).max(0.0));
                        }
                    }
                }
                out
            })
            .collect();
        'bounces: for b in 0..BOUNCES {
            for (i, (a, _)) in places.iter().enumerate() {
                let f = fields[*a].as_ref().unwrap();
                let old = &now[*a];
                let mut new: Vec<Sh> = Vec::with_capacity(old.len());
                for p in 0..f.count() {
                    let turn = Quat::from_euler(glam::EulerRot::YXZ, p as f32 * 1.7, p as f32 * 2.9, 0.0);
                    let mut s = [Vec4::ZERO; 3];
                    for (r, d) in f.dirs.iter().enumerate() {
                        let spot = &f.spots[p * RAYS + r];
                        let mut c = lit[i][p * RAYS + r];
                        if spot.here && spot.al != Vec3::ZERO {
                            c += spot.al * f.falling(old, spot.p, spot.n);
                        }
                        let l = (turn * *d * 3.0).extend(1.0);
                        let l = Vec4::new(1.0, l.x, l.y, l.z);
                        s[0] += l * c.x;
                        s[1] += l * c.y;
                        s[2] += l * c.z;
                    }
                    new.push(s.map(|v| v / RAYS as f32));
                }
                for (p, from) in f.lend.iter().enumerate() {
                    if let Some(k) = from {
                        new[p] = new[*k];
                    }
                }
                let own = new.clone();
                for (p, k, turn) in &f.same {
                    for (c, there) in own[*k].iter().enumerate() {
                        let lean = *turn * Vec3::new(there.y, there.z, there.w);
                        new[*p][c] = (own[*p][c] + Vec4::new(there.x, lean.x, lean.y, lean.z)) * 0.5;
                    }
                }
                now[*a] = new;
                // The first bounce alone would flash; wait for the second.
                let last = b + 1 == BOUNCES && i + 1 == places.len();
                if (b % 2 == 1 || b + 1 == BOUNCES) && send.send(Answer { serial, last, area: *a, sh: now[*a].clone() }).is_err() {
                    return;
                }
            }
            let d = desk.0.lock().unwrap();
            if d.over {
                return;
            }
            if d.job.is_some() {
                break 'bounces;
            }
        }
    }
}
