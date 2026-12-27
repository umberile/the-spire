//! TEMPORARY: how fast does this card take each kind of upload?
use spire_render::gpu;
use std::time::Instant;
use wgpu::*;

fn main() {
    let b = if cfg!(windows) { Backends::DX12 } else { Backends::VULKAN };
    let g = gpu::Gpu::new(gpu::instance(b), b, None, true).unwrap();
    println!("{} {}", g.info.name, g.info.driver_info);
    let wait = || {
        g.queue.submit([]);
        g.device.poll(PollType::Wait { submission_index: None, timeout: None }).unwrap();
    };
    let say = |what: &str, bytes: usize, f: &mut dyn FnMut()| {
        wait();
        let t = Instant::now();
        f();
        let asked = t.elapsed().as_secs_f64();
        wait();
        let s = t.elapsed().as_secs_f64();
        println!("{s:9.3} s ({asked:.3} asking) {:10.1} MB/s  {what}", bytes as f64 / 1e6 / s);
    };
    let mb = 1 << 20;
    let data: Vec<u8> = (0..64 * mb).map(|i| (i * 7 + i / 251) as u8).collect();
    let buf = |size: usize| {
        g.device.create_buffer(&BufferDescriptor { label: None, size: size as u64, usage: BufferUsages::VERTEX | BufferUsages::COPY_DST | BufferUsages::COPY_SRC, mapped_at_creation: false })
    };
    for size in [mb / 16, mb, 8 * mb, 64 * mb] {
        let b = buf(size);
        say(&format!("buffer, {} KB, first time", size / 1024), size, &mut || g.queue.write_buffer(&b, 0, &data[..size]));
        say(&format!("buffer, {} KB, again", size / 1024), size, &mut || g.queue.write_buffer(&b, 0, &data[..size]));
    }
    let b = buf(8 * mb);
    say("buffer, 8 MB less 4 bytes, from 4", 8 * mb - 4, &mut || g.queue.write_buffer(&b, 4, &data[..8 * mb - 4]));
    let b = buf(8 * mb);
    say("buffer, 8 MB in pieces of 64 KB", 8 * mb, &mut || for i in 0..128 { g.queue.write_buffer(&b, (i * mb / 16) as u64, &data[i * mb / 16..][..mb / 16]) });
    let tex = |n: u32, layers: u32, mips: u32, format: TextureFormat, dimension: TextureDimension, extra: TextureUsages| {
        g.device.create_texture(&TextureDescriptor {
            label: None,
            size: Extent3d { width: n, height: n, depth_or_array_layers: layers },
            mip_level_count: mips,
            sample_count: 1,
            dimension,
            format,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | extra,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    };
    let none = TextureUsages::empty();
    let put = |t: &Texture, mip: u32, z: u32, n: u32, deep: u32, rows: u32, texel: u32| {
        let mut y = 0;
        while y < n {
            let h = rows.min(n - y);
            g.queue.write_texture(
                TexelCopyTextureInfo { texture: t, mip_level: mip, origin: Origin3d { x: 0, y, z }, aspect: TextureAspect::All },
                &data[..(n * h * deep * texel) as usize],
                TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(n * texel), rows_per_image: Some(h) },
                Extent3d { width: n, height: h, depth_or_array_layers: deep },
            );
            y += h;
        }
    };
    use TextureFormat::*;
    for (f, texel) in [(Rgba8UnormSrgb, 4u32), (Rgba8Unorm, 4), (R8Unorm, 1), (Rgba16Float, 8), (Bgra8Unorm, 4), (R32Float, 4)] {
        for n in [256u32, 1024, 2048] {
            let t = tex(n, 1, 1, f, TextureDimension::D2, none);
            say(&format!("{f:?} {n} across, one layer"), (n * n * texel) as usize, &mut || put(&t, 0, 0, n, 1, n, texel));
        }
    }
    let t = tex(1024, 27, 11, Rgba8Unorm, TextureDimension::D2, none);
    say("Rgba8Unorm 1024, layer 0 of 27, largest size", 4 * mb, &mut || put(&t, 0, 0, 1024, 1, 1024, 4));
    say("Rgba8Unorm 1024, layer 0 of 27, smaller sizes", 4 * mb / 3, &mut || for m in 1..11 { put(&t, m, 0, 1024 >> m, 1, 1024, 4) });
    say("Rgba8Unorm 1024, layer 1 of 27, all sizes", 16 * mb / 3, &mut || for m in 0..11 { put(&t, m, 1, 1024 >> m, 1, 1024, 4) });
    say("Rgba8Unorm 1024, layer 2 of 27, 64 rows at a time", 4 * mb, &mut || put(&t, 0, 2, 1024, 1, 64, 4));
    say("Rgba8Unorm 1024, layer 3 of 27, 1 row at a time", 4 * mb, &mut || put(&t, 0, 3, 1024, 1, 1, 4));
    let t = tex(1024, 27, 11, Rgba8Unorm, TextureDimension::D2, TextureUsages::RENDER_ATTACHMENT);
    say("the same, also drawn to: layer 0, all sizes", 16 * mb / 3, &mut || for m in 0..11 { put(&t, m, 0, 1024 >> m, 1, 1024, 4) });
    let t = tex(64, 64, 1, Rgba16Float, TextureDimension::D3, none);
    say("Rgba16Float 64 x 64 x 64, whole", 2 * mb, &mut || put(&t, 0, 0, 64, 64, 64, 8));
    let t = tex(64, 64, 1, Rgba16Float, TextureDimension::D3, none);
    say("Rgba16Float 64 x 64 x 64, by slices", 2 * mb, &mut || for z in 0..64 { put(&t, 0, z, 64, 1, 64, 8) });
}
