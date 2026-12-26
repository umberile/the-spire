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
        name: p[0].into(),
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
    for v in rest {
        let v = parse(v, &world)?;
        let t = std::time::Instant::now();
        // `name@candle` brings a movable thing along; `name@some-flag` sets a flag.
        if let Some((_, with)) = v.name.split_once('@') {
            if let Some(i) = world.bodies.iter().position(|b| b.id == with) {
                let q = Quat::from_rotation_y(v.yaw.to_radians());
                sim.bodies[i].area = v.area;
                sim.bodies[i].pos = v.pos + q * Vec3::new(0.32, -0.30, -0.62);
                sim.bodies[i].rot = q;
                sim.prev_bodies[i] = sim.bodies[i];
            } else {
                sim.flags.insert(with.to_string());
            }
        }
        let mut f = Frame::of(&sim, 1.0, v.fov.to_radians(), Vec3::ZERO, glam::Vec2::ZERO);
        let q = Quat::from_rotation_y(v.yaw.to_radians()) * Quat::from_rotation_x(v.pitch.to_radians()) * Quat::from_rotation_z(v.roll.to_radians());
        f.cam = Camera { area: v.area, pose: Iso::new(v.pos, q), fov: v.fov.to_radians() };
        f.exposure = f.exposure_at(v.area, v.pos);
        let px = r.snapshot(w, h, Some(&f));
        let path = Path::new(dir).join(format!("{}.png", v.name));
        save_png(&path, w, h, &px)?;
        let s = r.stats;
        eprintln!(
            "{}: {} draws, {}k tris, {} shadow draws, {}k shadow tris, {} lights, {} views, {:.0} MB, {:.1}s",
            path.display(), s.draws, s.tris / 1000, s.shadow_draws, s.shadow_tris / 1000, s.lights, s.views, s.vram_mb, t.elapsed().as_secs_f32()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Draw a world from many places and look for faults a person would see at once:
    /// a blank picture, a black one, or single dead pixels in a lit surface (which is
    /// what arithmetic gone wrong in a shader looks like).
    fn look_over(name: &str, quality: u32, (w, h): (u32, u32), views: &[(usize, [f32; 3], &[(f32, f32)])]) {
        crate::oops::watch();
        let world = std::sync::Arc::new(spire_sim::places::by_name(name).unwrap());
        let mut r = match renderer(Quality::level(quality)) {
            Ok(r) => r,
            Err(e) if std::env::var_os("SPIRE_NO_GPU").is_some() => return eprintln!("NOT CHECKED, no graphics here: {e}"),
            Err(e) => panic!("{e} (set SPIRE_NO_GPU=1 to leave this check out)"),
        };
        println!("{name}: drawing with {} ({:?})", r.gpu.info.name, r.gpu.info.backend);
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
                f.cam = Camera { area: *area, pose: Iso::new(pos, q), fov: 80f32.to_radians() };
                f.exposure = f.exposure_at(*area, pos);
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
                for y in 3..h - 3 {
                    for x in 3..w - 3 {
                        let near = [at(x - 3, y), at(x + 3, y), at(x, y - 3), at(x, y + 3)];
                        if at(x, y) < 9 && near.iter().all(|v| *v > 150) {
                            bad.push(format!("{say}: a dead pixel at {x},{y}"));
                        }
                    }
                }
            }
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
    fn low_quality_draws_cleanly() {
        look_over("approach", 0, (640, 360), &[(0, [0.0, 1.64, 480.0], &[(0.0, 5.0)]), (0, [-15.0, 1.64, 130.0], &[(60.0, -3.0), (-40.0, 0.0)]), (0, [0.0, 1.64, 12.0], &[(0.0, 10.0), (180.0, 0.0)])]);
    }

    /// Open and close the graphics card over and over from several threads at once, the way
    /// the game looks for a card when it starts: every way in turn, hardware before software.
    fn come_and_go(threads: usize, times: usize, whole: bool) {
        crate::oops::watch();
        std::thread::scope(|s| {
            for n in 0..threads {
                s.spawn(move || {
                    for i in 0..times {
                        if whole {
                            let mut r = renderer(Quality::level(0)).unwrap();
                            assert_eq!(r.snapshot(64, 64, None).len(), 64 * 64 * 4);
                        } else {
                            for soft in [false, true] {
                                for b in wgpu::Instance::enabled_backend_features().iter() {
                                    drop(gpu::Gpu::new(gpu::instance(b), b, None, soft));
                                }
                            }
                        }
                        if i % 10 == 9 {
                            println!("thread {n}: {} times", i + 1);
                        }
                    }
                });
            }
        });
    }
    #[test]
    #[ignore]
    fn cards_come_and_go() {
        come_and_go(4, 100, false);
    }
    #[test]
    #[ignore]
    fn one_card_at_a_time_comes_and_goes() {
        come_and_go(1, 200, false);
    }
    #[test]
    #[ignore]
    fn renderers_come_and_go() {
        come_and_go(3, 10, true);
    }
    /// The least a graphics card can be asked to do: fill a small picture and read it back.
    #[test]
    #[ignore]
    fn a_plain_colour() {
        use wgpu::*;
        let g = crate::app::ways().into_iter().find_map(|(b, soft)| gpu::Gpu::new(gpu::instance(b), b, None, soft).ok()).unwrap();
        for _ in 0..50 {
            let t = g.target("plain", 64, 64, 1, 1, TextureFormat::Rgba8UnormSrgb, TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC);
            let view = t.create_view(&Default::default());
            let b = g.device.create_buffer(&BufferDescriptor { label: None, size: 64 * 256, usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST, mapped_at_creation: false });
            let mut e = g.device.create_command_encoder(&Default::default());
            drop(e.begin_render_pass(&RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(RenderPassColorAttachment { view: &view, depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Clear(Color::WHITE), store: StoreOp::Store } })],
                ..Default::default()
            }));
            e.copy_texture_to_buffer(
                t.as_image_copy(),
                TexelCopyBufferInfo { buffer: &b, layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(256), rows_per_image: None } },
                Extent3d { width: 64, height: 64, depth_or_array_layers: 1 },
            );
            g.queue.submit([e.finish()]);
            b.map_async(MapMode::Read, .., |r| r.unwrap());
            g.device.poll(PollType::Wait { submission_index: None, timeout: None }).unwrap();
            assert!(b.get_mapped_range(..).unwrap().iter().all(|p| *p == 255));
        }
    }
}
