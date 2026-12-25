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
    let g = gpu::Gpu::new(gpu::instance(wgpu::Backends::PRIMARY), None)?;
    Ok(Renderer::new(g, wgpu::TextureFormat::Rgba8UnormSrgb, q))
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
