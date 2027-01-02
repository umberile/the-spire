//! Pictures of any place from anywhere, with no window.

use glam::{Quat, Vec3};
use spire_render::scene::{Camera, Frame};
use spire_render::{gpu, wgpu, Quality, Renderer};
use spire_sim::level::Iso;
use std::path::Path;

pub fn save_png(path: &Path, w: u32, h: u32, px: &[u8]) -> Result<(), String> {
    let f = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut e = png::Encoder::new(std::io::BufWriter::new(f), w, h);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    let mut wr = e.write_header().map_err(|e| e.to_string())?;
    wr.write_image_data(px).map_err(|e| e.to_string())
}

pub fn renderer(q: Quality) -> Result<Renderer, String> {
    let mut why = String::from("No graphics card was found.");
    for (b, soft) in crate::app::ways() {
        match gpu::Gpu::new(gpu::instance(b), b, None, soft) {
            Ok(g) => return Ok(Renderer::new(g, wgpu::TextureFormat::Rgba8UnormSrgb, q)),
            Err(e) if e.starts_with("No graphics card") => {}
            Err(e) => why = e,
        }
    }
    Err(why)
}

pub struct View {
    pub name: String,
    pub area: usize,
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub fov: f32,
    pub roll: f32,
}

/// `name:area:x,y,z:yaw:pitch[:fov[:roll]]`, angles in degrees. Yaw 0 looks along -z
/// and grows to the left.
///
/// A height written `+1.6` is measured from the ground there, and an x written
/// `r3` is measured from the middle of the Approach's road.
pub fn parse(s: &str, w: &spire_sim::world::World) -> Result<View, String> {
    let p: Vec<&str> = s.split(':').collect();
    if p.len() < 5 {
        return Err(format!("expected name:area:x,y,z:yaw:pitch[:fov[:roll]], got {s}"));
    }
    let n = |v: &str| v.parse::<f32>().map_err(|e| format!("{v}: {e}"));
    let c: Vec<&str> = p[2].split(',').collect();
    if c.len() != 3 {
        return Err(format!("three coordinates are needed, got {}", p[2]));
    }
    let area: usize = p[1].parse().map_err(|e| format!("{}: {e}", p[1]))?;
    let place = w.areas.get(area).ok_or_else(|| format!("there is no place number {area}"))?;
    let z = n(c[2])?;
    let x = match c[0].strip_prefix('r') {
        Some(u) => n(u)? + spire_sim::places::approach::axis(z),
        None => n(c[0])?,
    };
    let y = match c[1].strip_prefix('+') {
        Some(h) => n(h)? + 400.0 - place.bvh.ray(Vec3::new(x, 400.0, z), Vec3::NEG_Y, 900.0, true).map_or(0.0, |h| h.0),
        None => n(c[1])?,
    };
    Ok(View {
        // Some flags have a colon in them, which would end the name.
        name: p[0].replace('~', ":"),
        area,
        pos: Vec3::new(x, y, z),
        yaw: n(p[3])?,
        pitch: n(p[4])?,
        fov: p.get(5).map_or(Ok(62.0), |v| n(v))?,
        roll: p.get(6).map_or(Ok(0.0), |v| n(v))?,
    })
}

/// `spire shots <world> <folder> <WxH> [q0|q1|q2] view...`
pub fn run(args: &[String]) -> Result<(), String> {
    let [world, dir, size, rest @ ..] = args else {
        return Err("usage: spire shots <world> <folder> <WxH> [q0|q1|q2] name:area:x,y,z:yaw:pitch[:fov[:roll]] ...".into());
    };
    let (w, h) = size.split_once('x').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).ok_or("size must look like 1280x720")?;
    let (q, rest) = match rest.first().map(|s| s.as_str()) {
        Some("q0") => (0, &rest[1..]),
        Some("q1") => (1, &rest[1..]),
        Some("q2") => (2, &rest[1..]),
        _ => (2, rest),
    };
    let t = std::time::Instant::now();
    let world = std::sync::Arc::new(spire_sim::places::by_name(world).ok_or_else(|| format!("no world called {world}"))?);
    eprintln!("world built in {:.2}s", t.elapsed().as_secs_f32());
    let t = std::time::Instant::now();
    let mut r = renderer(Quality::level(q))?;
    r.set_world(&world);
    eprintln!("renderer ready in {:.2}s on {}", t.elapsed().as_secs_f32(), r.gpu.info.name);
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut sim = spire_sim::sim::Sim::new(world.clone());
    for _ in 0..90 {
        sim.tick(&Default::default());
    }
    let n = |v: &str| v.parse::<f32>().map_err(|e| format!("{v}: {e}"));
    for v in rest {
        let v = parse(v, &world)?;
        let t = std::time::Instant::now();
        // `name@candle` brings a movable thing along, `name@some-wick` lights it,
        // `name@some-part=0.4` puts a part there, `name@some-dial=21` makes it nine
        // at night by that dial, and `name@some-flag` sets a flag.
        for with in v.name.split('@').skip(1) {
            if let Some(i) = world.bodies.iter().position(|b| b.id == with) {
                let q = Quat::from_rotation_y(v.yaw.to_radians());
                sim.bodies[i].area = v.area;
                sim.bodies[i].pos = v.pos + q * Vec3::new(0.32, -0.30, -0.62);
                sim.bodies[i].rot = q;
                sim.prev_bodies[i] = sim.bodies[i];
            } else if let Some(i) = world.wicks.iter().position(|k| k.id == with) {
                sim.wicks[i].lit = true;
                sim.wicks[i].age = 3f32.min(world.wicks[i].fuel.life() * 0.4);
            } else if let Some((id, x)) = with.split_once('=') {
                if world.dials.iter().any(|d| d.id == id) {
                    sim.set_hour(id, n(x)?);
                } else {
                    let k = world.part(id).ok_or_else(|| format!("no part or dial called {id}"))?;
                    sim.put_part(k, n(x)?);
                }
            } else {
                sim.flags.insert(with.to_string());
                // Long enough for what waits on it to notice.
                for _ in 0..3 {
                    sim.tick(&Default::default());
                }
            }
        }
        sim.shine();
        let mut f = Frame::of(&sim, 1.0, v.fov.to_radians(), Vec3::ZERO, glam::Vec2::ZERO);
        let q = Quat::from_rotation_y(v.yaw.to_radians()) * Quat::from_rotation_x(v.pitch.to_radians()) * Quat::from_rotation_z(v.roll.to_radians());
        f.seen_from(Camera { area: v.area, pose: Iso::new(v.pos, q), fov: v.fov.to_radians() });
        f.exposure = f.meter();
        // Reflections come from the picture before.
        r.snapshot(w, h, Some(&f));
        let px = r.snapshot(w, h, Some(&f));
        let path = Path::new(dir).join(format!("{}.png", v.name.split('@').next().unwrap()));
        save_png(&path, w, h, &px)?;
        let s = r.stats;
        eprintln!(
            "{}: eyes {:.2}, {} draws, {}k tris, {} shadow draws, {}k shadow tris, {} lights, {} views, {:.0} MB, {:.1}s",
            path.display(), f.exposure, s.draws, s.tris / 1000, s.shadow_draws, s.shadow_tris / 1000, s.lights, s.views, s.vram_mb, t.elapsed().as_secs_f32()
        );
    }
    Ok(())
}

/// `spire film <world> <folder> <WxH> [q0|q1|q2] <pictures> view view...`: a walk from
/// each view to the next, that many pictures to a stretch and a sixtieth of a second apart,
/// with everything kept from one picture to the next as it is in play. Shimmer, popping and
/// shadows that jump are only to be seen like this.
pub fn film(args: &[String]) -> Result<(), String> {
    let [world, dir, size, rest @ ..] = args else {
        return Err("usage: spire film <world> <folder> <WxH> [q0|q1|q2] <pictures> view view ...".into());
    };
    let (w, h) = size.split_once('x').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).ok_or("size must look like 1280x720")?;
    let (q, rest) = match rest.first().map(|s| s.as_str()) {
        Some("q0") => (0, &rest[1..]),
        Some("q1") => (1, &rest[1..]),
        Some("q2") => (2, &rest[1..]),
        _ => (2, rest),
    };
    let n: usize = rest.first().and_then(|n| n.parse().ok()).ok_or("how many pictures to a stretch?")?;
    let world = std::sync::Arc::new(spire_sim::places::by_name(world).ok_or_else(|| format!("no world called {world}"))?);
    let mut r = renderer(Quality::level(q))?;
    r.set_world(&world);
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let views = rest[1..].iter().map(|v| parse(v, &world)).collect::<Result<Vec<_>, _>>()?;
    let mut k = 0;
    walk(&world, &mut r, (w, h), n, &views, |px| {
        k += 1;
        save_png(&Path::new(dir).join(format!("{:04}.png", k - 1)), w, h, &px)
    })
}

/// The pictures of such a walk, one by one.
fn walk(world: &std::sync::Arc<spire_sim::world::World>, r: &mut Renderer, (w, h): (u32, u32), n: usize, views: &[View], mut each: impl FnMut(Vec<u8>) -> Result<(), String>) -> Result<(), String> {
    let mut sim = spire_sim::sim::Sim::new(world.clone());
    for _ in 0..90 {
        sim.tick(&Default::default());
    }
    let mut eyes = None;
    for (a, b) in views.iter().zip(&views[1..]) {
        for i in 0..n {
            let t = i as f32 / n as f32;
            sim.tick(&Default::default());
            sim.shine();
            let mix = |x: f32, y: f32| x + (y - x) * t;
            let mut f = Frame::of(&sim, 1.0, mix(a.fov, b.fov).to_radians(), Vec3::ZERO, glam::Vec2::ZERO);
            let q = Quat::from_rotation_y(mix(a.yaw, b.yaw).to_radians()) * Quat::from_rotation_x(mix(a.pitch, b.pitch).to_radians());
            f.seen_from(Camera { area: a.area, pose: Iso::new(a.pos.lerp(b.pos, t), q), fov: mix(a.fov, b.fov).to_radians() });
            let first = eyes.is_none();
            f.exposure = *eyes.get_or_insert_with(|| f.meter());
            if first {
                // What is kept from before, and what comes a little late, is all there.
                for _ in 0..8 {
                    r.snapshot(w, h, Some(&f));
                }
            }
            let t = std::time::Instant::now();
            each(r.snapshot(w, h, Some(&f)))?;
            let s = r.stats;
            println!("{}k triangles, {} shadow draws of {}k, {:.2} s", s.tris / 1000, s.shadow_draws, s.shadow_tris / 1000, t.elapsed().as_secs_f32());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the graphics library says while the tests draw. In a build with debug assertions
    /// the system's own checker is heard too, if it is installed: the Khronos layer for Vulkan
    /// through the library, "Graphics Tools" for DirectX through `oops::watch`.
    struct Said(std::sync::Mutex<Vec<(log::Level, String, String)>>);
    static SAID: Said = Said(std::sync::Mutex::new(vec![]));
    const MISSING: &[&str] = &["VALIDATION requested, but", "debug interface"];
    impl log::Log for Said {
        fn enabled(&self, _: &log::Metadata) -> bool {
            true
        }
        fn log(&self, m: &log::Record) {
            let (level, from, text) = (m.level(), m.target(), m.args().to_string());
            // Other tests damage saves on purpose, and the game says so in the same log.
            if from == "directx" || from.starts_with("wgpu") && (level == log::Level::Error || MISSING.iter().any(|s| text.contains(s))) {
                self.0.lock().unwrap_or_else(|e| e.into_inner()).push((level, from.into(), text));
            }
        }
        fn flush(&self) {}
    }
    fn listen() {
        crate::oops::watch();
        let _ = log::set_logger(&SAID);
        // The library only whispers that a checker is missing.
        log::set_max_level(log::LevelFilter::Debug);
    }
    /// Complaints about the way of drawing that was used; the other may not even be installed.
    fn complaints(used: wgpu::Backend) -> Vec<String> {
        let all = SAID.0.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let directx = used == wgpu::Backend::Dx12;
        let ours: Vec<_> = all
            .iter()
            .filter(|(_, from, text)| !text.contains("(planted)") && !from.contains(if directx { "vulkan" } else { "dx" }) && (directx || from != "directx"))
            .collect();
        // GitHub's machines set this, so that a missing or a mute checker cannot pass for a content one.
        let must = std::env::var_os("SPIRE_CHECKED").is_some();
        let mut bad: Vec<String> = ours
            .iter()
            .filter(|(level, from, _)| *level == log::Level::Error || must && from != "directx")
            .map(|(_, _, text)| format!("the graphics library says: {text}"))
            .collect();
        // DirectX always has some small remark, such as which clears could be quicker.
        if must && directx && !ours.iter().any(|(_, from, _)| from == "directx") {
            bad.push("DirectX's checker never said a word, so it cannot have been listening".into());
        }
        bad.sort();
        bad.dedup();
        bad
    }

    #[cfg(windows)]
    #[test]
    fn directx_is_overheard() {
        #[link(name = "kernel32")]
        extern "system" {
            fn OutputDebugStringA(text: *const u8);
        }
        listen();
        // SAFETY: both texts end in a zero.
        unsafe {
            OutputDebugStringA(c"D3D12 ERROR: something wrong (planted)\n".as_ptr().cast());
            OutputDebugStringA(c"D3D12 WARNING: something slow (planted)\n".as_ptr().cast());
        }
        let all = SAID.0.lock().unwrap().clone();
        for want in [(log::Level::Error, "D3D12 ERROR: something wrong (planted)"), (log::Level::Debug, "D3D12 WARNING: something slow (planted)")] {
            assert!(!cfg!(debug_assertions) || all.iter().any(|(l, f, t)| (*l, &**f, &**t) == (want.0, "directx", want.1)), "{want:?} was not heard");
        }
    }

    /// Whether the darkness at `from` is a spot by itself, and not part of a
    /// thin shadow line that runs on across the picture. `dark` is darker than
    /// what is round about.
    fn spot(from: (u32, u32), w: u32, h: u32, dark: i32, at: &dyn Fn(u32, u32) -> i32) -> bool {
        let mut seen = vec![from];
        let mut next = 0;
        while next < seen.len() && seen.len() <= 60 {
            let (x, y) = seen[next];
            next += 1;
            for (dx, dy) in [(-1i32, -1i32), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                let p = ((x as i32 + dx).clamp(0, w as i32 - 1) as u32, (y as i32 + dy).clamp(0, h as i32 - 1) as u32);
                if at(p.0, p.1) < dark && !seen.contains(&p) {
                    seen.push(p);
                }
            }
        }
        seen.len() <= 60
    }

    #[test]
    fn a_dead_pixel_is_told_from_a_thin_line() {
        let dot = |x: u32, y: u32| if (x, y) == (20, 20) { 0 } else { 300 };
        let blot = |x: u32, y: u32| if x.abs_diff(20) < 2 && y.abs_diff(20) < 2 { 0 } else { 300 };
        let line = |x: u32, y: u32| if x == y || x == y + 1 { 40 * (x % 2) as i32 } else { 300 };
        assert!(spot((20, 20), 64, 64, 60, &dot) && spot((20, 20), 64, 64, 60, &blot));
        assert!(!spot((20, 20), 64, 64, 60, &line));
    }

    /// One at a time: each holds the whole tower and all its pictures.
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// Draw a world from many places and look for faults a person would see at once:
    /// a blank picture, a black one, or single dead pixels in a lit surface (which is
    /// what arithmetic gone wrong in a shader looks like).
    fn look_over(name: &str, quality: u32, (w, h): (u32, u32), views: &[(usize, [f32; 3], &[(f32, f32)])]) {
        listen();
        let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
        let world = std::sync::Arc::new(spire_sim::places::by_name(name).unwrap());
        let mut r = match renderer(Quality::level(quality)) {
            Ok(r) => r,
            Err(e) if std::env::var_os("SPIRE_NO_GPU").is_some() => return eprintln!("NOT CHECKED, no graphics here: {e}"),
            Err(e) => panic!("{e} (set SPIRE_NO_GPU=1 to leave this check out)"),
        };
        println!("{name}: drawing with {} {} ({:?})", r.gpu.info.name, r.gpu.info.driver, r.gpu.info.backend);
        if let Ok(v) = std::env::var("SPIRE_DRIVER") {
            assert!(r.gpu.info.driver.contains(&v), "this should have been driver {v}, not {}", r.gpu.info.driver);
        }
        r.set_world(&world);
        let mut sim = spire_sim::sim::Sim::new(world.clone());
        for _ in 0..60 {
            sim.tick(&Default::default());
        }
        let mut bad = vec![];
        for (area, p, looks) in views {
            let road = if name == "approach" && *area == 0 { spire_sim::places::approach::axis(p[2]) } else { 0.0 };
            let top = Vec3::new(p[0] + road, if road == 0.0 && name == "lab" { 2.0 } else { 300.0 }, p[2]);
            let y = if *area == 0 && name == "approach" {
                top.y - world.areas[0].bvh.ray(top, Vec3::NEG_Y, 900.0, true).unwrap().0 + p[1]
            } else {
                p[1]
            };
            for (yaw, pitch) in *looks {
                let mut f = Frame::of(&sim, 1.0, 80f32.to_radians(), Vec3::ZERO, glam::Vec2::ZERO);
                let q = Quat::from_rotation_y(yaw.to_radians()) * Quat::from_rotation_x(pitch.to_radians());
                let pos = Vec3::new(top.x, y, p[2]);
                f.seen_from(Camera { area: *area, pose: Iso::new(pos, q), fov: 80f32.to_radians() });
                f.exposure = f.meter();
                let px = r.snapshot(w, h, Some(&f));
                let at = |x: u32, y: u32| {
                    let i = ((y * w + x) * 4) as usize;
                    px[i] as i32 + px[i + 1] as i32 + px[i + 2] as i32
                };
                let say = format!("{name} area {area} at {p:?} looking {yaw}, {pitch}");
                let all: Vec<i32> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| at(x, y)).collect();
                let mean = all.iter().sum::<i32>() as f32 / all.len() as f32 / 3.0;
                let spread = (all.iter().map(|v| (*v as f32 / 3.0 - mean).powi(2)).sum::<f32>() / all.len() as f32).sqrt();
                if mean < 4.0 || spread < 3.0 {
                    bad.push(format!("{say}: nothing to see (brightness {mean:.0}, contrast {spread:.0})"));
                }
                let mut dead = vec![];
                for y in 3..h - 3 {
                    for x in 3..w - 3 {
                        let near = [at(x - 3, y), at(x + 3, y), at(x, y - 3), at(x, y + 3)];
                        if at(x, y) < 9 && near.iter().all(|v| *v > 150) {
                            dead.push((x, y));
                        }
                    }
                }
                if !dead.is_empty() {
                    // Drawn larger, a thin shadow is plainly a line.
                    let k = 2560 / w;
                    let px = r.snapshot(w * k, h * k, Some(&f));
                    let big = |x: u32, y: u32| {
                        let i = ((y * w * k + x) * 4) as usize;
                        px[i] as i32 + px[i + 1] as i32 + px[i + 2] as i32
                    };
                    for (x, y) in dead {
                        let seed = (0..k * k).map(|i| (x * k + i % k, y * k + i / k)).min_by_key(|p| big(p.0, p.1)).unwrap();
                        if spot(seed, w * k, h * k, 60, &big) {
                            bad.push(format!("{say}: a dead pixel at {x},{y}"));
                        }
                    }
                }
            }
        }
        bad.extend(complaints(r.gpu.info.backend));
        assert!(bad.is_empty(), "{} faults:\n  {}", bad.len(), bad.join("\n  "));
    }

    /// Two millimetres before a doorway and two after it the same picture is to be seen,
    /// whichever way one looks: no wall flashing up, and no light changing its mind.
    /// Leaves and flowers are drawn plainer and fewer the further off they are.
    /// Walking towards them, the picture may never jump from one to the next.
    #[test]
    fn leaves_do_not_pop_as_one_walks() {
        listen();
        let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
        let world = std::sync::Arc::new(spire_sim::places::by_name("felling").unwrap());
        let mut r = match renderer(Quality::level(2)) {
            Ok(r) => r,
            Err(e) if std::env::var_os("SPIRE_NO_GPU").is_some() => return eprintln!("NOT CHECKED, no graphics here: {e}"),
            Err(e) => panic!("{e} (set SPIRE_NO_GPU=1 to leave this check out)"),
        };
        r.set_world(&world);
        let mut bad = vec![];
        for (name, a, b) in [
            ("the clearing", "a:0:0,+1.66,16:0:2", "b:0:0,+1.66,15:0:2"),
            ("the haul", "a:1:0,+1.66,20:0:0", "b:1:0,+1.66,19:0:0"),
            ("the road up", "a:11:0,+1.66,-24:-20:2", "b:11:0.4,+1.66,-24.9:-20:2"),
        ] {
            let views = [parse(a, &world).unwrap(), parse(b, &world).unwrap()];
            let mut all: Vec<Vec<u8>> = vec![];
            walk(&world, &mut r, (320, 180), 14, &views, |px| { all.push(px); Ok(()) }).unwrap();
            // Of a hundred dots, how many are quite another colour in the next picture.
            let step: Vec<f32> = all.windows(2).map(|w| {
                let n = w[0].chunks_exact(4).zip(w[1].chunks_exact(4)).filter(|(p, q)| (0..3).any(|i| p[i].abs_diff(q[i]) > 40)).count();
                n as f32 * 100.0 / (320.0 * 180.0)
            }).collect();
            let mut by = step.clone();
            by.sort_by(f32::total_cmp);
            let usual = by[by.len() / 2];
            println!("{name}: {usual:.2} in a hundred change at every step, {:.2} at most", by[by.len() - 1]);
            assert!(usual > 0.05, "{name}: nothing moved");
            bad.extend(step.iter().enumerate().filter(|(_, s)| **s > usual * 1.5 + 0.5).map(|(i, s)| format!("{name}: {s:.2} at step {i}, where {usual:.2} is usual")));
        }
        assert!(bad.is_empty(), "something pops:\n  {}", bad.join("\n  "));
    }

    #[test]
    fn nothing_flashes_up_in_a_doorway() {
        let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
        // SPIRE_PLACES=felling looks at one part alone, and SPIRE_FAULTS=folder
        // keeps both pictures of any doorway where they differ.
        let only = std::env::var("SPIRE_PLACES").unwrap_or("approach".into());
        let world = std::sync::Arc::new(spire_sim::places::by_name(&only).unwrap());
        let mut r = match renderer(Quality { mirrors: false, ..Quality::level(1) }) {
            Ok(r) => r,
            Err(e) if std::env::var_os("SPIRE_NO_GPU").is_some() => return eprintln!("NOT CHECKED, no graphics here: {e}"),
            Err(e) => panic!("{e} (set SPIRE_NO_GPU=1 to leave this check out)"),
        };
        r.set_world(&world);
        let mut sim = spire_sim::sim::Sim::new(world.clone());
        for p in world.areas.iter().flat_map(|a| &a.portals).filter(|p| !p.door.is_empty()) {
            let k = world.part(p.door).unwrap();
            sim.put_part(k, world.parts[k].away());
        }
        sim.shine();
        let (w, h) = (192, 108);
        let mut shoot = |area: usize, pose: Iso, exposure: Option<f32>| {
            let mut f = Frame::of(&sim, 1.0, 80f32.to_radians(), Vec3::ZERO, glam::Vec2::ZERO);
            f.seen_from(Camera { area, pose, fov: 80f32.to_radians() });
            f.exposure = exposure.unwrap_or_else(|| f.meter());
            (r.snapshot(w, h, Some(&f)), f.exposure)
        };
        let mut bad = vec![];
        for (ai, a) in world.areas.iter().enumerate() {
            // The forest is only ever seen from the lift.
            for p in a.portals.iter().filter(|p| p.to_area != usize::MAX && !p.name.contains("side") && !p.name.contains("ahead")) {
                for yaw in [90f32, -40.0] {
                    let q = p.pose.q * Quat::from_rotation_y(yaw.to_radians());
                    // In the middle of a hatch, and not with one's eye in the edge of it.
                    let eye = if p.h < 1.7 { p.h * 0.6 } else { 1.64 };
                    let stand = |z: f32| p.pose.point(Vec3::new(0.1, eye, z));
                    let (one, e) = shoot(ai, Iso::new(stand(0.002), q), None);
                    let there = p.to_area;
                    let (two, _) = shoot(there, Iso::new(p.xf.point(stand(-0.002)), p.xf.q * q), Some(e));
                    let off = one.chunks(4).zip(two.chunks(4)).filter(|(a, b)| (0..3).map(|i| a[i].abs_diff(b[i]) as u32).sum::<u32>() > 100).count();
                    let part = 100.0 * off as f32 / (w * h) as f32;
                    println!("{} / {} looking {yaw}: {part:.1}% differs", a.name, p.name);
                    if part > 4.0 {
                        bad.push(format!("{} / {} looking {yaw}: {part:.0}% of the picture changes", a.name, p.name));
                        if let Some(to) = std::env::var_os("SPIRE_FAULTS") {
                            for (n, px) in [("here", &one), ("there", &two)] {
                                save_png(&std::path::Path::new(&to).join(format!("{}-{}{yaw}-{n}.png", a.name, p.name)), w, h, px).unwrap();
                            }
                        }
                    }
                }
            }
        }
        if only != "approach" {
            return assert!(bad.is_empty(), "{} faults:\n  {}", bad.len(), bad.join("\n  "));
        }
        // Where the seventh floor is joined to itself, straight overhead: one ceiling, no line.
        let up = Quat::from_rotation_y(90f32.to_radians()) * Quat::from_rotation_x(60f32.to_radians());
        let (px, _) = shoot(13, Iso::new(Vec3::new(0.6, 1.64, 0.0), up), None);
        let row = |y: u32| (w * 3 / 8..w * 5 / 8).map(|x| px[((y * w + x) * 4 + 1) as usize] as f32).sum::<f32>() / (w / 4) as f32;
        let steps: Vec<f32> = (h / 4..h * 3 / 4).map(|y| (row(y) - row(y + 1)).abs()).collect();
        let worst = steps.iter().copied().fold(0.0, f32::max);
        println!("the seventh floor's join: the ceiling changes by {worst:.2} from one row to the next at most");
        if worst > 1.2 {
            bad.push(format!("the seventh floor's join shows: a step of {worst:.1}"));
        }
        assert!(bad.is_empty(), "{} faults:\n  {}", bad.len(), bad.join("\n  "));
    }

    const ROUND: &[(f32, f32)] = &[(0.0, 0.0), (90.0, 0.0), (180.0, 0.0), (-90.0, 0.0), (-130.0, -10.0), (45.0, 30.0)];

    #[test]
    fn the_test_room_draws_cleanly() {
        // Full size: the first fault this was written for showed at one spot in one view.
        look_over("lab", 2, (1280, 720), &[(0, [3.5, 1.64, 2.6], ROUND), (0, [0.0, 1.64, 0.0], ROUND)]);
    }
    #[test]
    fn the_valley_draws_cleanly() {
        look_over("approach", 2, (640, 360), &[(0, [0.0, 1.64, 480.0], &[(0.0, 5.0), (0.0, 45.0), (180.0, 0.0)]), (0, [-46.0, 1.64, 165.0], ROUND), (0, [0.0, 1.64, 120.0], &[(0.0, 10.0), (90.0, 0.0), (-90.0, 0.0)])]);
    }
    #[test]
    fn the_first_floor_draws_cleanly() {
        const TWO: &[(f32, f32)] = &[(0.0, 4.0), (140.0, -4.0)];
        look_over("approach", 2, (640, 360), &[
            (2, [0.0, 1.64, -6.0], TWO), (2, [5.0, 1.64, -20.0], &[(80.0, 10.0)]),
            (4, [0.0, 1.64, -4.0], TWO), (4, [-8.6, 7.04, -30.0], &[(-60.0, 0.0)]),
            (5, [0.0, 1.64, -2.0], TWO),
            (6, [0.0, 1.64, -3.0], TWO), (7, [0.0, 30.0, -12.0], TWO), (7, [0.0, 140.0, -12.0], &[(0.0, 60.0)]),
            (8, [0.0, 30.0, -12.0], TWO), (9, [0.0, 230.0, -12.0], TWO), (10, [0.0, 328.0, -12.0], TWO), (10, [0.0, 341.64, -8.0], TWO),
        ]);
    }
    #[test]
    fn the_lodging_draws_cleanly() {
        const TWO: &[(f32, f32)] = &[(0.0, 4.0), (140.0, -4.0)];
        look_over("approach", 2, (640, 360), &[
            (11, [1.2, 1.64, 1.5], TWO), (12, [1.2, 1.64, 1.5], TWO),
            (13, [4.0, 1.64, 0.2], &[(-90.0, 0.0), (90.0, 0.0)]), (14, [0.0, 1.64, 4.6], &[(180.0, -10.0)]), (14, [0.0, -1.56, 10.5], &[(-65.0, 0.0)]),
            (15, [-8.0, 1.64, -8.0], &[(-135.0, 20.0), (-135.0, -40.0)]), (15, [6.5, 33.4, 6.5], &[(35.0, -50.0)]), (15, [-11.0, 14.0, -9.8], TWO),
            (16, [0.4, 1.64, 7.6], TWO), (17, [0.0, 1.64, 3.0], &[(180.0, -10.0)]),
        ]);
    }
    #[test]
    fn the_greenwood_draws_cleanly() {
        const TWO: &[(f32, f32)] = &[(0.0, 4.0), (140.0, -4.0)];
        look_over("felling", 2, (640, 360), &[
            (0, [0.0, 1.66, 12.0], TWO), (1, [0.0, 1.66, 20.0], TWO), (3, [0.0, 7.7, 0.0], &[(0.0, -4.0), (100.0, 0.0)]), (4, [0.0, 1.5, -6.0], &[(0.0, 0.0)]),
            (6, [0.0, 1.66, 10.0], TWO), (7, [6.0, 1.6, -1.0], &[(90.0, 0.0)]), (8, [0.0, 1.66, 24.0], TWO), (9, [4.2, 1.6, -13.4], &[(-80.0, 0.0)]), (9, [15.6, 1.5, -14.6], &[(-95.0, 4.0)]),
            (11, [0.0, 1.1, 18.6], TWO), (11, [0.0, 4.66, -6.0], &[(0.0, 0.0), (-170.0, 0.0)]),
        ]);
    }
    /// Shadows are kept from one picture to the next. After walking, turning and
    /// moving things about they must be what they would be drawn from nothing.
    fn keeps_up(area: usize, eyes: f32, from: Vec3, to: Vec3, at: Vec3, crates: impl Fn(&spire_sim::sim::Sim, f32, usize) -> Vec3) {
        let world = std::sync::Arc::new(spire_sim::places::by_name("lab").unwrap());
        let mut r = renderer(Quality::level(2)).unwrap();
        r.set_world(&world);
        let mut sim = spire_sim::sim::Sim::new(world.clone());
        for _ in 0..90 {
            sim.tick(&Default::default());
        }
        let (w, h) = (640, 360);
        // `k` goes from 0 to 1 on the way there, and to 2 while standing still.
        let look = |sim: &mut spire_sim::sim::Sim, k: f32, r: &mut Renderer| {
            for i in 0..3 {
                (sim.bodies[i].area, sim.bodies[i].pos) = (area, crates(sim, k, i));
                sim.prev_bodies[i] = sim.bodies[i];
            }
            sim.shine();
            let mut f = Frame::of(sim, 1.0, 1.2, Vec3::ZERO, glam::Vec2::ZERO);
            // Begins with its back to them, and ends face to face.
            let (k, d) = (k.min(1.0), at - to);
            let q = Quat::from_rotation_y((-d.x).atan2(-d.z) + (1.0 - k) * 2.6) * Quat::from_rotation_x((d.y / d.with_y(0.0).length()).atan());
            f.seen_from(Camera { area, pose: Iso::new(from.lerp(to, k), q), fov: 1.2 });
            f.exposure = eyes;
            r.snapshot(w, h, Some(&f))
        };
        for i in 0..=36 {
            look(&mut sim, i as f32 / 24.0 + (i as f32 / 24.0 - 1.0).max(0.0), &mut r);
        }
        // What is late may take a few pictures to catch up.
        let kept = (0..8).map(|_| look(&mut sim, 2.0, &mut r)).last().unwrap();
        assert_eq!(r.stats.shadow_tris, 0, "shadows are still being drawn with nothing moving");
        r.set_world(&world);
        let fresh = (0..3).map(|_| look(&mut sim, 2.0, &mut r)).last().unwrap();
        if let Some(d) = std::env::var_os("SPIRE_KEEP") {
            for (n, px) in [("kept", &kept), ("fresh", &fresh)] {
                save_png(&Path::new(&d).join(format!("{area}-{}-{n}.png", to.z)), w, h, px).unwrap();
            }
        }
        let far = kept.chunks_exact(4).zip(fresh.chunks_exact(4)).filter(|(a, b)| (0..3).any(|i| a[i].abs_diff(b[i]) > 30)).count();
        assert!(far * 4000 < (w * h) as usize, "{far} dots of {} differ from shadows drawn afresh", w * h);
    }
    #[test]
    fn shadows_keep_up_with_the_traveller() {
        // In the yard, in the sun, crates being shoved about.
        let (from, to) = (Vec3::new(3.0, 1.64, -5.0), Vec3::new(-1.0, 1.64, 1.5));
        keeps_up(1, 0.8, from, to, Vec3::new(-1.0, 0.35, -0.8), |_, k, i| Vec3::new(-2.0 + i as f32 + 0.8 * (2.0 - k), 0.35, -0.6 - 0.5 * (i % 2) as f32));
        // The same yard with nothing in it that moves, so that only the walk tells.
        keeps_up(1, 0.8, from, Vec3::new(-1.6, 1.64, -3.2), Vec3::new(-2.6, 0.4, -5.0), |_, _, i| Vec3::new(300.0 + i as f32, -90.0, 0.0));
        // Indoors, carried round a candle.
        let candle = spire_sim::places::by_name("lab").unwrap().bodies.iter().find(|b| b.id == "candle").unwrap().pose.p;
        keeps_up(0, 3.0, Vec3::new(0.0, 1.64, 2.0), Vec3::new(0.0, 1.64, 1.0), candle, |sim, k, i| {
            let c = sim.world.bodies.iter().position(|b| b.id == "candle").unwrap();
            sim.bodies[c].pos + Quat::from_rotation_y(k + i as f32 * 2.1) * Vec3::new(0.0, 0.1, 0.9)
        });
    }
    /// In a street where somebody is always walking and something always swaying,
    /// what stays put is drawn once, and its shadows are still right.
    #[test]
    fn a_busy_street_keeps_its_shadows() {
        let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
        let world = std::sync::Arc::new(spire_sim::places::by_name("porch").unwrap());
        let mut r = match renderer(Quality::level(2)) {
            Ok(r) => r,
            Err(e) if std::env::var_os("SPIRE_NO_GPU").is_some() => return eprintln!("NOT CHECKED, no graphics here: {e}"),
            Err(e) => panic!("{e} (set SPIRE_NO_GPU=1 to leave this check out)"),
        };
        let (w, h) = (480, 270);
        for (n, at) in [Vec3::new(0.0, -1.75, 40.0), Vec3::new(0.05, -1.75, 60.95)].into_iter().enumerate() {
            r.set_world(&world);
            let mut sim = spire_sim::sim::Sim::new(world.clone());
            for _ in 0..90 {
                sim.tick(&Default::default());
            }
            let look = |sim: &spire_sim::sim::Sim, k: f32, r: &mut Renderer| {
                let mut f = Frame::of(sim, 1.0, 1.2, Vec3::ZERO, glam::Vec2::ZERO);
                f.cam = Camera { area: 0, pose: Iso::new(at + Vec3::X * k, Quat::from_rotation_y(std::f32::consts::PI - 0.6 * n as f32)), fov: 1.2 };
                f.exposure = 2.0;
                let px = r.snapshot(w, h, Some(&f));
                (px, r.stats.shadow_tris)
            };
            let mut drawn = vec![];
            for i in 0..26 {
                sim.tick(&Default::default());
                drawn.push(look(&sim, i as f32 * 0.03, &mut r).1);
            }
            // The first few have everything to do.
            let mean = drawn[10..].iter().sum::<u64>() / 16;
            println!("{at}: {:.2}M triangles of shadow a picture, {:.2}M at most", mean as f64 / 1e6, *drawn[10..].iter().max().unwrap() as f64 / 1e6);
            assert!(mean < 800_000, "{mean} triangles of shadow are drawn for every picture at {at}");
            let kept = (0..8).map(|_| look(&sim, 1.2, &mut r).0).last().unwrap();
            r.set_world(&world);
            let fresh = (0..8).map(|_| look(&sim, 1.2, &mut r).0).last().unwrap();
            if let Some(d) = std::env::var_os("SPIRE_KEEP") {
                for (what, px) in [("kept", &kept), ("fresh", &fresh)] {
                    save_png(&Path::new(&d).join(format!("street{n}-{what}.png")), w, h, px).unwrap();
                }
            }
            let far = kept.chunks_exact(4).zip(fresh.chunks_exact(4)).filter(|(a, b)| (0..3).any(|i| a[i].abs_diff(b[i]) > 30)).count();
            println!("{far} dots differ from shadows drawn afresh");
            assert!(far * 2000 < (w * h) as usize, "{far} dots of {} differ from shadows drawn afresh at {at}", w * h);
        }
    }

    /// Going through a door between two sunlit places, the side one comes from
    /// has had its shadows all along. Neither is to be begun again.
    #[test]
    fn a_doorway_does_not_begin_the_shadows_again() {
        let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
        let world = std::sync::Arc::new(spire_sim::places::by_name("approach").unwrap());
        let mut r = match renderer(Quality { shadow: 256, mirrors: false, ..Quality::level(1) }) {
            Ok(r) => r,
            Err(e) if std::env::var_os("SPIRE_NO_GPU").is_some() => return eprintln!("NOT CHECKED, no graphics here: {e}"),
            Err(e) => panic!("{e} (set SPIRE_NO_GPU=1 to leave this check out)"),
        };
        r.set_world(&world);
        let mut sim = spire_sim::sim::Sim::new(world.clone());
        for p in world.areas.iter().flat_map(|a| &a.portals).filter(|p| !p.door.is_empty()) {
            let k = world.part(p.door).unwrap();
            sim.put_part(k, world.parts[k].away());
        }
        sim.shine();
        let mut n = 0;
        for (ai, a) in world.areas.iter().enumerate() {
            for p in a.portals.iter().filter(|p| p.to_area != usize::MAX && p.to_area != ai && a.env.sun != Vec3::ZERO && world.areas[p.to_area].env.sun != Vec3::ZERO) {
                let mut drawn = vec![];
                for i in -14..6 {
                    let z = 0.02 - i as f32 * 0.05;
                    let here = Iso::new(p.pose.point(Vec3::new(0.0, p.h.min(1.64), z)), p.pose.q);
                    let mut f = Frame::of(&sim, 1.0, 0.92, Vec3::ZERO, glam::Vec2::ZERO);
                    let (area, pose) = if z > 0.0 { (ai, here) } else { (p.to_area, Iso::new(p.xf.point(here.p), p.xf.q * here.q)) };
                    f.cam = Camera { area, pose, fov: 0.92 };
                    r.snapshot(160, 90, Some(&f));
                    drawn.push(r.stats.shadow_tris);
                }
                let most = *drawn[10..].iter().max().unwrap();
                println!("{} / {}: {:.2}M at most", a.name, p.name, most as f64 / 1e6);
                assert!(most < 1_500_000, "{} / {}: {most} triangles of shadow in one picture ({drawn:?})", a.name, p.name);
                n += 1;
            }
        }
        assert!(n >= 4, "only {n} such doorways");
    }
    #[test]
    fn low_quality_draws_cleanly() {
        look_over("approach", 0, (640, 360), &[(0, [0.0, 1.64, 480.0], &[(0.0, 5.0)]), (0, [-15.0, 1.64, 130.0], &[(60.0, -3.0), (-40.0, 0.0)]), (0, [0.0, 1.64, 12.0], &[(0.0, 10.0), (180.0, 0.0)])]);
    }
}
