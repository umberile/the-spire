//! Talking to the graphics driver.

use wgpu::*;

pub struct Gpu {
    pub instance: Instance,
    pub adapter: Adapter,
    pub device: Device,
    pub queue: Queue,
    pub info: AdapterInfo,
}

pub const DEPTH: TextureFormat = TextureFormat::Depth32FloatStencil8;
pub const HDR: TextureFormat = TextureFormat::Rgba16Float;

pub fn instance(backends: Backends) -> Instance {
    let mut d = InstanceDescriptor::new_without_display_handle();
    d.backends = backends;
    Instance::new(d)
}

impl Gpu {
    /// Ask for the strongest card that can do what the game needs.
    pub fn new(instance: Instance, surface: Option<&Surface<'_>>) -> Result<Gpu, String> {
        let opts = RequestAdapterOptions {
            power_preference: PowerPreference::HighPerformance,
            compatible_surface: surface,
            ..Default::default()
        };
        let adapter = pollster::block_on(instance.request_adapter(&opts))
            .map_err(|e| format!("No usable graphics card was found.\n\n{e}"))?;
        let info = adapter.get_info();
        if !adapter.features().contains(Features::DEPTH32FLOAT_STENCIL8) {
            return Err(format!(
                "The graphics card \"{}\" cannot do 32-bit depth with stencil, which this game's doorways need.",
                info.name
            ));
        }
        let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor {
            label: Some("spire"),
            required_features: Features::DEPTH32FLOAT_STENCIL8,
            required_limits: Limits::default(),
            ..Default::default()
        }))
        .map_err(|e| format!("The graphics driver for \"{}\" refused to start.\n\n{e}", info.name))?;
        Ok(Gpu { instance, adapter, device, queue, info })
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
            self.queue.write_buffer(&b, 0, &d);
        }
        b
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
