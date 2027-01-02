//! Talking to the graphics driver.

use wgpu::*;

pub struct Gpu {
    pub instance: Instance,
    pub adapter: Adapter,
    pub device: Device,
    pub queue: Queue,
    pub info: AdapterInfo,
    /// Bytes handed over and not yet sent.
    waiting: std::sync::atomic::AtomicUsize,
}

pub const DEPTH: TextureFormat = TextureFormat::Depth32FloatStencil8;
/// Timing the card is nice to have, not needed.
const CLOCK: Features = Features::TIMESTAMP_QUERY.union(Features::TIMESTAMP_QUERY_INSIDE_ENCODERS);
pub const HDR: TextureFormat = TextureFormat::Rgba16Float;

pub fn instance(backends: Backends) -> Instance {
    let mut d = InstanceDescriptor::new_without_display_handle();
    d.backends = backends;
    Instance::new(d)
}

/// Asks the card itself how long each part of a frame took. The answers come
/// back a few frames later, without anyone waiting for them.
pub struct Clock {
    set: QuerySet,
    gather: Buffer,
    /// Each with the number of the picture it was last used for.
    slots: Vec<(Buffer, std::sync::Arc<std::sync::atomic::AtomicU8>, u64)>,
    using: Option<usize>,
    period: f32,
}
const MARKS: u32 = 4;
/// Answers that may be waited for at one time.
pub const ANSWERS: usize = 4;

impl Clock {
    pub fn new(g: &Gpu) -> Option<Clock> {
        if !g.device.features().contains(CLOCK) {
            return None;
        }
        let size = MARKS as u64 * 8;
        let buf = |usage| g.device.create_buffer(&BufferDescriptor { label: Some("clock"), size, usage, mapped_at_creation: false });
        Some(Clock {
            set: g.device.create_query_set(&QuerySetDescriptor { label: Some("clock"), ty: QueryType::Timestamp, count: MARKS }),
            gather: buf(BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC),
            slots: (0..ANSWERS).map(|_| (buf(BufferUsages::MAP_READ | BufferUsages::COPY_DST), Default::default(), 0)).collect(),
            using: None,
            period: g.queue.get_timestamp_period(),
        })
    }
    /// Start a frame, of this number, if a slot is free. Returns every answer that has
    /// come, with the number of the frame it is about.
    pub fn begin(&mut self, enc: &mut CommandEncoder, frame: u64) -> [Option<(u64, [f32; 3])>; ANSWERS] {
        use std::sync::atomic::Ordering::*;
        let mut out = [None; ANSWERS];
        for ((b, st, about), out) in self.slots.iter().zip(&mut out) {
            if st.load(Acquire) == 2 {
                if let Ok(m) = b.get_mapped_range(..) {
                    let t: Vec<u64> = m.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
                    let ms = |i: usize| t[i + 1].saturating_sub(t[i]) as f32 * self.period * 1e-6;
                    *out = Some((*about, [ms(0), ms(1), ms(2)]));
                }
                b.unmap();
                st.store(0, Release);
            }
        }
        self.using = self.slots.iter().position(|s| s.1.load(Acquire) == 0);
        if let Some(i) = self.using {
            self.slots[i].2 = frame;
        }
        self.mark(enc, 0);
        out
    }
    pub fn mark(&self, enc: &mut CommandEncoder, i: u32) {
        if self.using.is_some() {
            enc.write_timestamp(&self.set, i);
        }
    }
    pub fn end(&self, enc: &mut CommandEncoder) {
        if let Some(i) = self.using {
            self.mark(enc, MARKS - 1);
            enc.resolve_query_set(&self.set, 0..MARKS, &self.gather, 0);
            enc.copy_buffer_to_buffer(&self.gather, 0, &self.slots[i].0, 0, MARKS as u64 * 8);
        }
    }
    /// After the frame has been handed over.
    pub fn sent(&mut self) {
        use std::sync::atomic::Ordering::*;
        if let Some(i) = self.using.take() {
            let st = self.slots[i].1.clone();
            st.store(1, Release);
            self.slots[i].0.map_async(MapMode::Read, .., move |r| st.store(if r.is_ok() { 2 } else { 3 }, Release));
        }
    }
}

impl Gpu {
    /// The strongest card that can do what the game needs and agrees to start.
    ///
    /// Laptops often have two, and drivers can be broken, so each is tried in turn.
    /// Cards drawn in software are only looked at when `soft` is set.
    pub fn new(instance: Instance, backends: Backends, surface: Option<&Surface<'_>>, soft: bool) -> Result<Gpu, String> {
        let rank = |t: DeviceType| match t {
            DeviceType::DiscreteGpu => 0,
            DeviceType::IntegratedGpu => 1,
            DeviceType::VirtualGpu => 2,
            DeviceType::Other => 3,
            DeviceType::Cpu => 4,
        };
        let mut cards = pollster::block_on(instance.enumerate_adapters(backends));
        cards.retain(|a| (a.get_info().device_type == DeviceType::Cpu) == soft);
        cards.sort_by_key(|a| rank(a.get_info().device_type));
        let mut why = vec![];
        for adapter in cards {
            let info = adapter.get_info();
            let mut no = |m: String| {
                log::warn!("\"{}\" ({:?}) passed over: {m}", info.name, info.backend);
                why.push(format!("\"{}\" {m}", info.name));
            };
            if surface.is_some_and(|s| !adapter.is_surface_supported(s)) {
                no("cannot draw to this screen.".into());
                continue;
            }
            if !adapter.features().contains(Features::DEPTH32FLOAT_STENCIL8) {
                no("cannot do 32-bit depth with stencil, which this game's doorways need.".into());
                continue;
            }
            let made = pollster::block_on(adapter.request_device(&DeviceDescriptor {
                label: Some("spire"),
                required_features: Features::DEPTH32FLOAT_STENCIL8 | (adapter.features() & CLOCK),
                required_limits: Limits::default(),
                ..Default::default()
            }));
            match made {
                Ok((device, queue)) => return Ok(Gpu { instance, adapter, device, queue, info, waiting: Default::default() }),
                Err(e) => no(format!("refused to start: {e}")),
            }
        }
        Err(if why.is_empty() { "No graphics card was found.".into() } else { why.join("\n") })
    }

    pub fn buffer(&self, label: &str, usage: BufferUsages, data: &[u8]) -> Buffer {
        let size = (data.len() as u64).max(16).next_multiple_of(4);
        let b = self.device.create_buffer(&BufferDescriptor {
            label: Some(label),
            size,
            usage: usage | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        if !data.is_empty() {
            let mut d = data.to_vec();
            d.resize(d.len().next_multiple_of(4), 0);
            // Microsoft's software driver.
            if self.info.device_type == DeviceType::Cpu && self.info.backend == Backend::Dx12 {
                self.load_wide(&b, &d);
            } else {
                self.queue.write_buffer(&b, 0, &d);
            }
            self.wrote(d.len());
        }
        b
    }

    /// So much more has been handed over. It is kept a second time until it is
    /// sent, and nothing would be sent before the first picture: a gigabyte.
    pub fn wrote(&self, bytes: usize) {
        use std::sync::atomic::Ordering::Relaxed;
        if self.waiting.fetch_add(bytes, Relaxed) + bytes > 64 << 20 {
            self.waiting.store(0, Relaxed);
            self.queue.submit([]);
            let _ = self.device.poll(PollType::Wait { submission_index: None, timeout: None });
        }
    }

    /// Fill a buffer by way of a texture. Without a graphics card, DirectX copies
    /// a buffer one byte at a time out of memory that is not cached. On AMD
    /// processors that is 7 MB a second, and the tower is 600 MB. Textures go a
    /// texel at a time, just as many a second, so these are the widest there are.
    fn load_wide(&self, b: &Buffer, data: &[u8]) {
        const ACROSS: usize = 2048;
        const ROW: usize = ACROSS * 16;
        let high = (data.len() / ROW).min(1024);
        if high > 0 {
            let t = self.target("on its way", ACROSS as u32, high as u32, 1, 1, TextureFormat::Rgba32Uint, TextureUsages::COPY_DST | TextureUsages::COPY_SRC);
            for (i, part) in data.chunks(ROW * high).enumerate() {
                let rows = part.len() / ROW;
                if rows == 0 {
                    break;
                }
                let size = Extent3d { width: ACROSS as u32, height: rows as u32, depth_or_array_layers: 1 };
                let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(ROW as u32), rows_per_image: None };
                self.queue.write_texture(t.as_image_copy(), &part[..rows * ROW], layout, size);
                let mut enc = self.device.create_command_encoder(&Default::default());
                let to = TexelCopyBufferInfo { buffer: b, layout: TexelCopyBufferLayout { offset: (i * ROW * high) as u64, ..layout } };
                enc.copy_texture_to_buffer(t.as_image_copy(), to, size);
                self.queue.submit([enc.finish()]);
            }
        }
        let rest = data.len() / ROW * ROW;
        if rest < data.len() {
            self.queue.write_buffer(b, rest as u64, &data[rest..]);
        }
    }

    /// Fill a buffer from its start. What does not fit is left out and written in
    /// the log: a corner of the picture may be wrong, but the game goes on.
    pub fn fill(&self, b: &Buffer, data: &[u8]) {
        let fits = data.len().min(b.size() as usize);
        if fits < data.len() {
            log::error!("a buffer of {} bytes was offered {}", b.size(), data.len());
        }
        self.queue.write_buffer(b, 0, &data[..fits]);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn target(&self, label: &str, w: u32, h: u32, layers: u32, samples: u32, format: TextureFormat, usage: TextureUsages) -> Texture {
        self.device.create_texture(&TextureDescriptor {
            label: Some(label),
            size: Extent3d { width: w.max(1), height: h.max(1), depth_or_array_layers: layers },
            mip_level_count: 1,
            sample_count: samples,
            dimension: TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_way_round_by_texture_loses_nothing() {
        let gpu = [false, true].into_iter().find_map(|soft| Gpu::new(instance(Backends::PRIMARY), Backends::PRIMARY, None, soft).ok());
        let gpu = match gpu {
            Some(g) => g,
            None if std::env::var_os("SPIRE_NO_GPU").is_some() => return eprintln!("NOT CHECKED, no graphics here"),
            None => panic!("no graphics here (set SPIRE_NO_GPU=1 to leave this check out)"),
        };
        const ROW: usize = 2048 * 16;
        for size in [4, ROW - 4, ROW, ROW + 4, 5 * ROW + 1000, 1024 * ROW, 1024 * ROW + 8, 2600 * ROW + 12] {
            let data: Vec<u8> = (0..size as u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 24) as u8).collect();
            let make = |usage| gpu.device.create_buffer(&BufferDescriptor { label: None, size: size as u64, usage, mapped_at_creation: false });
            let (b, back) = (make(BufferUsages::COPY_DST | BufferUsages::COPY_SRC), make(BufferUsages::COPY_DST | BufferUsages::MAP_READ));
            gpu.load_wide(&b, &data);
            let mut enc = gpu.device.create_command_encoder(&Default::default());
            enc.copy_buffer_to_buffer(&b, 0, &back, 0, size as u64);
            gpu.queue.submit([enc.finish()]);
            back.map_async(MapMode::Read, .., |r| r.unwrap());
            gpu.device.poll(PollType::Wait { submission_index: None, timeout: None }).unwrap();
            assert!(back.get_mapped_range(..).unwrap()[..] == data[..], "{size} bytes came out different");
        }
    }
}
