//! One frame, start to finish.
//!
//! Doorways are drawn with the stencil buffer in a single pass: draw this
//! place, mark the pixels where the doorway shows, wipe their depth, draw the
//! place beyond from where the eye would be standing there, then put the
//! doorway's own depth back. Nothing is copied, so nothing is blurred, and the
//! two places can have entirely different suns.

use crate::gpu::*;
use crate::probes::Probes;
use crate::scene::{breadth, Frame, Fx, Thing};
use crate::text::{Atlas, Face, Fonts};
use crate::textures;
use crate::ui::{Ui, UiVert};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3, Vec4};
use spire_sim::geo::{Geo, Mat, Mesh, Vertex, CLEAR, OVERHEAD, STILL};
use spire_sim::level::*;
use spire_sim::world::World;
use wgpu::*;

const NEAR: f32 = 0.05;
const MAX_VIEWS: usize = 12;
const MAX_LEVEL: u32 = 4;
const SLOT: u64 = 4096;
const SLOTS: usize = 64;
const MAX_LIGHTS: usize = 1024;
const MAX_INDEX: usize = 1 << 17;
const CX: usize = 16;
const CY: usize = 9;
const CZ: usize = 24;
const POINT_SHADOWS: usize = 4;
const POINT_RES: u32 = 512;
const BLOOM: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quality {
    pub msaa: u32,
    pub shadow: u32,
    pub beams: u32,
    pub scale: f32,
    pub ao: bool,
    pub grass: f32,
    /// Half-size surfaces. Takes effect at the next start.
    pub coarse: bool,
    /// Smooth floors show the room.
    pub mirrors: bool,
}

impl Quality {
    pub fn level(n: u32) -> Quality {
        match n {
            0 => Quality { msaa: 1, shadow: 1024, beams: 0, scale: 0.75, ao: false, grass: 0.45, coarse: true, mirrors: false },
            1 => Quality { msaa: 4, shadow: 1536, beams: 12, scale: 0.85, ao: true, grass: 0.75, coarse: false, mirrors: false },
            _ => Quality { msaa: 4, shadow: 2048, beams: 22, scale: 1.0, ao: true, grass: 1.0, coarse: false, mirrors: true },
        }
    }
    /// How much further off than usual trees keep all of their leaves.
    fn leaves(&self) -> f32 {
        0.4 + 0.6 * self.grass
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    pub draws: u32,
    pub tris: u64,
    pub shadow_draws: u32,
    pub shadow_tris: u64,
    /// Slices of sun shadow laid down from the kept copy, so that only what moves was drawn.
    pub shadow_copies: u32,
    pub lights: u32,
    pub views: u32,
    pub vram_mb: f32,
    /// Shadows, world, finish: milliseconds on the card, if it can say. The last it said.
    pub gpu_ms: Option<[f32; 3]>,
    /// The number of this picture, and what the card has said since the one before:
    /// each answer once, with the number of the picture it is about.
    pub frame: u64,
    pub answers: [Option<(u64, [f32; 3])>; ANSWERS],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ZoneU {
    c: Vec4,
    h: Vec4,
    p: Vec4,
    fill: Vec4,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GateU {
    r: Vec4,
    u: Vec4,
    n: Vec4,
    o: Vec4,
    sun_dir: Vec4,
    sun_col: Vec4,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ViewU {
    vp: Mat4,
    cam: Vec4,
    right: Vec4,
    up: Vec4,
    back: Vec4,
    clip: Vec4,
    sun_dir: Vec4,
    sun_col: Vec4,
    zenith: Vec4,
    horizon: Vec4,
    glow: Vec4,
    ground: Vec4,
    cloud_lit: Vec4,
    cloud_dark: Vec4,
    amb_up: Vec4,
    amb_down: Vec4,
    mist: Vec4,
    air: Vec4,
    casc: [Mat4; 4],
    splits: Vec4,
    texel: Vec4,
    zones: [ZoneU; 8],
    gates: [GateU; 4],
    counts: [u32; 4],
    screen: Vec4,
    prev: Mat4,
    prev_t: Vec4,
    probes: [Vec4; 3],
    probe_n: Vec4,
    panes: [[Vec4; 3]; 4],
    pulse: Vec4,
    pulse_c: Vec4,
    heaven: Vec4,
    deep: Vec4,
    rings: [Vec4; 4],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LightU {
    pos: Vec4,
    col: Vec4,
    gate: Vec4,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Inst {
    m: [Vec4; 3],
    extra: Vec4,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct FxU {
    a: Vec4,
    b: Vec4,
    c: Vec4,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SignV {
    pos: [f32; 3],
    uv: [f32; 2],
    ink: [f32; 3],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PostU {
    proj: Vec4,
    size: Vec4,
    look: Vec4,
    misc: Vec4,
}

/// The place itself, five hundred things, and some fish.
const INSTANCES: usize = 2048;
/// Moving things in one picture.
const MOVERS: usize = 1023;

fn inst(iso: &Iso, scale: f32, extra: Vec4) -> Inst {
    let m = iso.mat4() * Mat4::from_scale(Vec3::splat(scale));
    Inst { m: [m.row(0), m.row(1), m.row(2)], extra }
}

/// Whether this is the material of a pond's top, or of a sea from above or below.
fn water(mat: u32) -> bool {
    mat & 0xff == Mat::Glow as u32 && mat & (STILL | OVERHEAD) != 0
}

struct Chunk {
    first: u32,
    count: u32,
    lo: Vec3,
    hi: Vec3,
    far: bool,
    casts: bool,
    /// Holds something the wind moves.
    sways: bool,
    /// Nothing but the top of a pond or the face of a sea, and drawn as that.
    water: bool,
}

struct GpuMesh {
    vb: Buffer,
    ib: Buffer,
    count: u32,
    /// How many of those come before any water there is in it.
    dry: u32,
    radius: f32,
    /// Whether any of it stops light: not falling water, nor glass by itself.
    casts: bool,
}

struct GpuGrove {
    /// Where each is, for its wood and for its leaves.
    inst: [Buffer; 2],
    /// How large each is, and the box all of it is in.
    at: Vec<(f32, Vec3, Vec3)>,
    wood: Option<[usize; 2]>,
    bare: f32,
    leaves: (u32, u32),
    reach: f32,
    /// The box one of full size is in.
    lo: Vec3,
    hi: Vec3,
    /// Where they stand now, and on whatever carries them, if anything does.
    now: Vec<(Iso, f32, f32)>,
    home: Vec<(Iso, f32, f32)>,
}

/// What share of a tree's leaves each slice of the sun's shadow is drawn with.
const SHADING: [f32; 4] = [0.20, 0.15, 0.09, 0.06];

impl GpuGrove {
    /// Stand them here.
    fn stand(&mut self, q: &Queue, all: Vec<(Iso, f32, f32)>) {
        let wood: Vec<Inst> = all.iter().map(|(iso, k, tone)| inst(iso, *k, Vec4::new(*tone, *tone, *tone, 0.0))).collect();
        let leaf: Vec<Inst> = all.iter().map(|(iso, k, tone)| inst(iso, *k, Vec4::new(*tone, self.leaves.0 as f32, self.leaves.1 as f32, self.reach))).collect();
        for (b, v) in self.inst.iter().zip([wood, leaf]) {
            q.write_buffer(b, 0, bytemuck::cast_slice(&v));
        }
        let corners: [Vec3; 8] = std::array::from_fn(|i| Vec3::select(glam::BVec3::new(i & 1 > 0, i & 2 > 0, i & 4 > 0), self.hi, self.lo));
        self.at = all
            .iter()
            .map(|(iso, k, _)| {
                let c = corners.map(|c| iso.point(c * *k));
                (*k, c.iter().copied().fold(Vec3::MAX, Vec3::min), c.iter().copied().fold(Vec3::MIN, Vec3::max))
            })
            .collect();
        self.now = all;
    }
    /// How many leaves there are to draw of one whose nearest is so far off.
    fn left(&self, far: f32, reach: f32) -> u32 {
        // The same as in `leaves.wgsl`.
        let f = 1.25 * (self.reach * reach / far.max(1e-3)).powf(1.7);
        (self.leaves.1 as f32 * f.clamp(0.12, 1.0)).ceil() as u32
    }
}

struct GpuScatter {
    /// Which mesh it is, where each stands, and from how near to how far off
    /// any of them is to be seen: the near copy and then the plainer one.
    copies: Vec<(usize, Buffer, f32, f32)>,
    /// First, how many, and the box they are in.
    cells: Vec<(u32, u32, Vec3, Vec3)>,
    dense: bool,
    /// All of it green, and drawn as that.
    green: bool,
}

struct GpuArea {
    vb: Buffer,
    ib: Buffer,
    chunks: Vec<Chunk>,
    scatter: Vec<GpuScatter>,
    groves: Vec<GpuGrove>,
    signs: Option<(Buffer, u32)>,
    /// Writing that has to be sung to, kept back until it is.
    sung: Vec<(usize, Vec<SignV>)>,
    /// For each doorway, how much sun stands in it on this side: 0..1, and how
    /// far below its sill that sun gets in the place beyond.
    /// Once for a place that never changes, else for every half-hour.
    gate_sun: Vec<Vec<(f32, f32)>>,
    /// What stands in the doorways to keep the sun out where there is a roof
    /// beyond. Only the sun ever meets it.
    lids: Option<(Buffer, Buffer, u32)>,
}

/// A slice of sun shadow, drawn once and kept until the traveller has walked
/// (or, for the two near ones, looked) out of the middle of it.
#[derive(Clone, Copy)]
struct Kept {
    area: usize,
    /// Where the sun was.
    sun: Vec3,
    /// Where the eye was, and how far it may stray.
    at: Vec3,
    slack: f32,
    reach: f32,
    vp: Mat4,
    texel: f32,
    /// Movable things as they lay.
    things: u32,
    drawn: u32,
    /// The kept copy holds this same slice with only what never moves.
    still: bool,
}

/// What a slice of sun shadow needs before this picture.
#[derive(Clone, Copy, PartialEq)]
enum Fresh {
    /// Nothing: it is as it was.
    No,
    /// All of it. Nothing in it moves, so no copy is kept.
    All,
    /// What moves, over the kept copy of the rest; `true` if the copy itself must be drawn first.
    Movers(bool),
}

/// What a page of the lamp shadow map holds: one flame, seen six ways.
#[derive(Clone, Copy)]
struct Lamp {
    area: usize,
    pos: Vec3,
    /// How the movable things each way lay when that way was last drawn; 0 if it never was.
    things: [u32; 6],
    drawn: [u32; 6],
    /// The last picture that needed it.
    used: u32,
}

/// Which way each side of a lamp's shadow map looks, and what is up in it.
const SIDES: [(Vec3, Vec3); 6] = [(Vec3::X, Vec3::Y), (Vec3::NEG_X, Vec3::Y), (Vec3::Y, Vec3::NEG_Z), (Vec3::NEG_Y, Vec3::Z), (Vec3::Z, Vec3::Y), (Vec3::NEG_Z, Vec3::Y)];
/// When something moves, no more than this many sides are drawn again in one
/// picture. The rest wait their turn: a hinge or two late, which nobody sees.
const SIDES_AT_ONCE: usize = 4;

/// A number that changes when any of these things moves or turns.
fn lie_of<'a>(things: impl Iterator<Item = &'a Thing>) -> u32 {
    things.filter(|t| t.burn.is_none()).fold(1u32, |h, t| {
        let (q, r) = ((t.iso.p * 200.0).round().as_ivec3(), (t.iso.q.xyz() * 200.0).round().as_ivec3());
        h.wrapping_mul(31).wrapping_add((q.x ^ q.y << 9 ^ q.z << 18 ^ r.x << 4 ^ r.y << 13 ^ r.z << 22 ^ (t.cast.unwrap_or(t.mesh) as i32) << 7) as u32)
    }).max(1)
}

/// Which of the things in a page of shadow are to be drawn into it.
#[derive(Clone, Copy)]
enum Part {
    Whole,
    /// Only what never moves; what sways in the wind is left out as well if it moves here.
    Still { sways: bool },
    /// Only what does, over a copy of the rest: from one layer of the kept map to one of the real one.
    Moving { sways: bool, from: u32, to: u32 },
}
struct ShadowJob {
    /// Its settings, the page, the place, what the page covers, and the lamp's ball.
    slot: usize,
    view: TextureView,
    area: usize,
    planes: Vec<Vec4>,
    ball: Vec4,
    sun: bool,
    part: Part,
    /// How much of a tree is drawn in it.
    share: f32,
}

struct GpuWorld {
    areas: Vec<GpuArea>,
    meshes: Vec<GpuMesh>,
    /// Every leaf there is, and corners enough for the most any tree has.
    leaves: Buffer,
    quads: Buffer,
    glyphs: TextureView,
    bytes: u64,
}

struct Targets {
    w: u32,
    h: u32,
    color: Option<TextureView>,
    resolve: TextureView,
    depth: TextureView,
    depth_read: TextureView,
    /// Light shafts at half size, rough and then smooth.
    beams: [TextureView; 2],
    ao: TextureView,
    ao_size: (u32, u32),
    bloom: Vec<(TextureView, u32, u32)>,
    /// The last picture at half size, and blurrier and blurrier; then its depth.
    last: Vec<(TextureView, u32, u32)>,
    last_all: TextureView,
    last_deep: TextureView,
    bytes: u64,
}

struct Pipes {
    shape: RenderPipeline,
    shape_clip: RenderPipeline,
    bough: RenderPipeline,
    bough_clip: RenderPipeline,
    bough_lit: RenderPipeline,
    fern: RenderPipeline,
    fern_clip: RenderPipeline,
    fern_lit: RenderPipeline,
    opaque: RenderPipeline,
    water: RenderPipeline,
    burning: RenderPipeline,
    leaf: RenderPipeline,
    leaf_clip: RenderPipeline,
    blade: RenderPipeline,
    blade_clip: RenderPipeline,
    sky: RenderPipeline,
    open: RenderPipeline,
    brink: RenderPipeline,
    wipe: RenderPipeline,
    close: RenderPipeline,
    fx: RenderPipeline,
    mote: RenderPipeline,
    sign: RenderPipeline,
    sung: RenderPipeline,
    ao: RenderPipeline,
    beams: RenderPipeline,
    deep: RenderPipeline,
}

struct View {
    area: usize,
    cam: Iso,
    clip: Vec4,
    planes: Vec<Vec4>,
    level: u32,
    kids: Vec<usize>,
    /// Its doorway's triangles in the shared buffer.
    gate: (u32, u32),
    /// The eye is all but in the opening.
    brink: bool,
    shadow: i32,
    scissor: [u32; 4],
    lights: (u32, u32),
    fx: (u32, u32),
    sung: (u32, u32),
    told: (u32, u32),
}

pub struct Renderer {
    pub gpu: Gpu,
    pub ui: Ui,
    clock: Option<crate::gpu::Clock>,
    pub stats: Stats,
    pub quality: Quality,
    /// For pictures: wait until bounced light has settled.
    pub careful: bool,
    out: TextureFormat,
    view_buf: Buffer,
    light_buf: Buffer,
    cluster_buf: Buffer,
    inst_buf: Buffer,
    fx_buf: Buffer,
    sung_buf: Buffer,
    gate_buf: Buffer,
    post_buf: Buffer,
    ui_buf: Buffer,
    ui_size: Buffer,
    layout: BindGroupLayout,
    post_layout: BindGroupLayout,
    ao_layout: BindGroupLayout,
    ui_layout: BindGroupLayout,
    samp: Sampler,
    samp_cmp: Sampler,
    samp_clamp: Sampler,
    albedo: TextureView,
    surface: TextureView,
    noise: TextureView,
    kept: [[Option<Kept>; 4]; 2],
    /// The flame each page of the lamp shadow map was drawn for.
    lamps: [Option<Lamp>; POINT_SHADOWS],
    frame: u32,
    sun_map: Texture,
    sun_view: TextureView,
    /// The three nearer slices of each set without anything that moves, made
    /// when something first does. Houses are then not drawn again for a passer-by.
    still_map: Option<Texture>,
    point_map: Texture,
    point_view: TextureView,
    null_sun: TextureView,
    null_point: TextureView,
    ui_tex: Texture,
    pipes: Pipes,
    shadow_pipe: RenderPipeline,
    leaf_shadow_pipe: RenderPipeline,
    post_pipes: [RenderPipeline; 5],
    ui_pipe: RenderPipeline,
    targets: Option<Targets>,
    world: Option<GpuWorld>,
    bind: Option<(BindGroup, BindGroup)>,
    /// Each material's average colour.
    mean: Vec<Vec3>,
    probes: Option<Probes>,
    /// Where the last picture was taken from: place, pose, half its field of view.
    from: Option<(usize, Iso, f32, f32)>,
}

const VERT: &[VertexAttribute] = &vertex_attr_array![0 => Float32x3, 1 => Snorm16x4, 2 => Float32x2, 3 => Unorm8x4, 4 => Uint32];
const INST: &[VertexAttribute] = &vertex_attr_array![5 => Float32x4, 6 => Float32x4, 7 => Float32x4, 8 => Float32x4];
const FXV: &[VertexAttribute] = &vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4];
const SIGN: &[VertexAttribute] = &vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Float32x3];
const POS: &[VertexAttribute] = &vertex_attr_array![0 => Float32x3];
const UIV: &[VertexAttribute] = &vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x4];

fn vbl<'a>(stride: usize, mode: VertexStepMode, at: &'a [VertexAttribute]) -> Option<VertexBufferLayout<'a>> {
    Some(VertexBufferLayout { array_stride: stride as u64, step_mode: mode, attributes: at })
}

/// What nearly everything is drawn with.
pub fn world_shader() -> String {
    format!("{}{}\n{}\n{}", textures::prelude(), include_str!("shaders/common.wgsl"), include_str!("shaders/world.wgsl"), include_str!("shaders/leaves.wgsl"))
}

fn module(d: &Device, name: &str, src: String) -> ShaderModule {
    d.create_shader_module(ShaderModuleDescriptor { label: Some(name), source: ShaderSource::Wgsl(src.into()) })
}

fn face(compare: CompareFunction, pass: StencilOperation) -> StencilFaceState {
    StencilFaceState { compare, fail_op: StencilOperation::Keep, depth_fail_op: StencilOperation::Keep, pass_op: pass }
}

fn stencil(pass: StencilOperation) -> StencilState {
    let f = face(CompareFunction::Equal, pass);
    StencilState { front: f, back: f, read_mask: 0xff, write_mask: 0xff }
}

struct PipeSpec<'a> {
    name: &'a str,
    vs: (&'a ShaderModule, &'a str),
    fs: Option<(&'a ShaderModule, &'a str)>,
    buffers: &'a [Option<VertexBufferLayout<'a>>],
    cull: Option<Face3>,
    write: bool,
    compare: CompareFunction,
    pass: StencilOperation,
    blend: Option<BlendState>,
    color: bool,
}
type Face3 = wgpu::Face;

fn world_pipe(d: &Device, layout: &PipelineLayout, samples: u32, s: PipeSpec) -> RenderPipeline {
    let targets = [Some(ColorTargetState {
        format: HDR,
        blend: s.blend,
        write_mask: if s.color { ColorWrites::ALL } else { ColorWrites::empty() },
    })];
    d.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some(s.name),
        layout: Some(layout),
        vertex: VertexState { module: s.vs.0, entry_point: Some(s.vs.1), compilation_options: Default::default(), buffers: s.buffers },
        primitive: PrimitiveState { cull_mode: s.cull, ..Default::default() },
        depth_stencil: Some(DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(s.write),
            depth_compare: Some(s.compare),
            stencil: stencil(s.pass),
            bias: DepthBiasState::default(),
        }),
        multisample: MultisampleState { count: samples, ..Default::default() },
        fragment: s.fs.map(|(module, e)| FragmentState { module, entry_point: Some(e), compilation_options: Default::default(), targets: &targets }),
        multiview_mask: None,
        cache: None,
    })
}

fn make_pipes(d: &Device, layout: &BindGroupLayout, ao_layout: &BindGroupLayout, samples: u32) -> Pipes {
    let common = include_str!("shaders/common.wgsl");
    let world = module(d, "world", world_shader());
    let sky = module(d, "sky", format!("{common}\n{}", include_str!("shaders/sky.wgsl")));
    let fx = module(d, "fx", format!("{common}\n{}", include_str!("shaders/fx.wgsl")));
    let dep = if samples > 1 { "texture_depth_multisampled_2d" } else { "texture_depth_2d" };
    let ao = module(d, "ao", include_str!("shaders/ao.wgsl").replace("DEPTH_TYPE", dep));
    let pl = d.create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(layout)], immediate_size: 0 });
    let apl = d.create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(ao_layout)], immediate_size: 0 });
    let vb = [vbl(size_of::<Vertex>(), VertexStepMode::Vertex, VERT), vbl(size_of::<Inst>(), VertexStepMode::Instance, INST)];
    let gb = [vbl(12, VertexStepMode::Vertex, POS)];
    let fb = [vbl(size_of::<FxU>(), VertexStepMode::Instance, FXV)];
    let sb = [vbl(size_of::<SignV>(), VertexStepMode::Vertex, SIGN)];
    let keep = StencilOperation::Keep;
    let premul = Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING);
    let plus = Some(BlendState {
        color: BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
        alpha: BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
    });
    let times = Some(BlendState {
        color: BlendComponent { src_factor: BlendFactor::Dst, dst_factor: BlendFactor::Zero, operation: BlendOperation::Add },
        alpha: BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
    });
    let solid = |name: &str, fs: &str, cull, compare| {
        world_pipe(d, &pl, samples, PipeSpec {
            name,
            vs: (&world, "vs"),
            fs: Some((&world, fs)),
            buffers: &vb,
            cull,
            write: compare != CompareFunction::Equal,
            compare,
            pass: keep,
            blend: None,
            color: true,
        })
    };
    let deep = |name: &str, fs: &str, cull| {
        world_pipe(d, &pl, samples, PipeSpec {
            name,
            vs: (&world, "vs_deep"),
            fs: Some((&world, fs)),
            buffers: &vb,
            cull,
            write: true,
            compare: CompareFunction::GreaterEqual,
            pass: keep,
            blend: None,
            color: false,
        })
    };
    // Leaves have no corners of their own, only where their tree stands.
    let lb = [None, vbl(size_of::<Inst>(), VertexStepMode::Instance, INST)];
    let bough = |name: &str, fs: &str, lit: bool| {
        world_pipe(d, &pl, samples, PipeSpec {
            name,
            vs: (&world, "vs_leaf"),
            fs: Some((&world, fs)),
            buffers: &lb,
            cull: None,
            write: !lit,
            compare: if lit { CompareFunction::Equal } else { CompareFunction::GreaterEqual },
            pass: keep,
            blend: None,
            color: lit,
        })
    };
    let gate = |name: &str, vs: &str, fs: &str, bufs: &[Option<VertexBufferLayout>], write, compare, pass| {
        world_pipe(d, &pl, samples, PipeSpec {
            name,
            vs: (&sky, vs),
            fs: Some((&sky, fs)),
            buffers: bufs,
            cull: None,
            write,
            compare,
            pass,
            blend: None,
            color: false,
        })
    };
    let soft = |name: &str, vs: &str, fs: &str, bufs: &[Option<VertexBufferLayout>], blend| {
        world_pipe(d, &pl, samples, PipeSpec {
            name,
            vs: (&fx, vs),
            fs: Some((&fx, fs)),
            buffers: bufs,
            cull: None,
            write: false,
            compare: CompareFunction::GreaterEqual,
            pass: keep,
            blend,
            color: true,
        })
    };
    let shafts = module(d, "beams", format!("{common}\n{}", include_str!("shaders/beams.wgsl").replace("DEPTH_TYPE", dep)));
    let bpl = d.create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(layout), Some(ao_layout)], immediate_size: 0 });
    let flat = |fs: &str, format: TextureFormat| {
        let (ao, vs, apl) = if fs == "fs_beams" { (&shafts, "vs_beams", &bpl) } else { (&ao, "vs_ao", &apl) };
        d.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(fs),
            layout: Some(apl),
            vertex: VertexState { module: ao, entry_point: Some(vs), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(FragmentState { module: ao, entry_point: Some(fs), compilation_options: Default::default(), targets: &[Some(format.into())] }),
            multiview_mask: None,
            cache: None,
        })
    };
    Pipes {
        shape: deep("shapes", "fs_deep", Some(wgpu::Face::Back)),
        shape_clip: deep("shapes beyond", "fs_deep_clip", Some(wgpu::Face::Back)),
        bough: bough("boughs", "fs_leaf_deep", false),
        bough_clip: bough("boughs beyond", "fs_leaf_deep_clip", false),
        bough_lit: bough("boughs lit", "fs_leaf", true),
        fern: deep("ferns", "fs_deep", None),
        fern_clip: deep("ferns beyond", "fs_deep_clip", None),
        opaque: solid("opaque", "fs", Some(wgpu::Face::Back), CompareFunction::Equal),
        water: solid("water", "fs_water", Some(wgpu::Face::Back), CompareFunction::Equal),
        fern_lit: solid("ferns lit", "fs", None, CompareFunction::Equal),
        burning: solid("burning", "fs_clip", Some(wgpu::Face::Back), CompareFunction::GreaterEqual),
        leaf: solid("leaf", "fs", None, CompareFunction::GreaterEqual),
        leaf_clip: solid("leaf beyond", "fs_clip", None, CompareFunction::GreaterEqual),
        blade: solid("blade", "fs_blade", None, CompareFunction::GreaterEqual),
        blade_clip: solid("blade beyond", "fs_blade_clip", None, CompareFunction::GreaterEqual),
        sky: world_pipe(d, &pl, samples, PipeSpec {
            name: "sky",
            vs: (&sky, "vs_sky"),
            fs: Some((&sky, "fs_sky")),
            buffers: &[],
            cull: None,
            write: false,
            compare: CompareFunction::GreaterEqual,
            pass: keep,
            blend: None,
            color: true,
        }),
        open: gate("open", "vs_gate", "fs_gate", &gb, false, CompareFunction::GreaterEqual, StencilOperation::IncrementClamp),
        brink: gate("brink", "vs_brink", "fs_brink", &gb, false, CompareFunction::GreaterEqual, StencilOperation::IncrementClamp),
        wipe: gate("wipe", "vs_sky", "fs_none", &[], true, CompareFunction::Always, keep),
        close: gate("close", "vs_brink", "fs_none", &gb, false, CompareFunction::Always, StencilOperation::DecrementClamp),
        fx: soft("fx", "vs_fx", "fs_fx", &fb, premul),
        mote: soft("motes", "vs_mote", "fs_mote", &[], premul),
        sign: soft("signs", "vs_sign", "fs_sign", &sb, times),
        sung: soft("sung writing", "vs_sign", "fs_sung", &sb, plus),
        ao: flat("fs_ao", TextureFormat::R8Unorm),
        beams: flat("fs_beams", HDR),
        deep: flat("fs_deep", TextureFormat::R16Float),
    }
}

fn entry(binding: u32, vis: ShaderStages, ty: BindingType) -> BindGroupLayoutEntry {
    BindGroupLayoutEntry { binding, visibility: vis, ty, count: None }
}
fn tex(sample: TextureSampleType, dim: TextureViewDimension, ms: bool) -> BindingType {
    BindingType::Texture { sample_type: sample, view_dimension: dim, multisampled: ms }
}
const FLOAT: TextureSampleType = TextureSampleType::Float { filterable: true };

fn ao_layout(d: &Device, ms: bool) -> BindGroupLayout {
    d.create_bind_group_layout(&BindGroupLayoutDescriptor {
        label: Some("ao"),
        entries: &[
            entry(0, ShaderStages::FRAGMENT, BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: true, min_binding_size: None }),
            entry(1, ShaderStages::FRAGMENT, tex(TextureSampleType::Depth, TextureViewDimension::D2, ms)),
        ],
    })
}

fn sun_map(g: &Gpu, res: u32) -> (Texture, TextureView) {
    let t = g.target("sun shadows", res, res, 8, 1, TextureFormat::Depth32Float, TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST);
    let v = t.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..Default::default() });
    (t, v)
}

impl Renderer {
    pub fn new(gpu: Gpu, out: TextureFormat, quality: Quality) -> Renderer {
        let d = &gpu.device;
        let buf = |l: &str, size: u64, usage: BufferUsages| {
            d.create_buffer(&BufferDescriptor { label: Some(l), size, usage: usage | BufferUsages::COPY_DST, mapped_at_creation: false })
        };
        let vf = ShaderStages::VERTEX_FRAGMENT;
        let fr = ShaderStages::FRAGMENT;
        let ro = BindingType::Buffer { ty: BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None };
        let un = BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: true, min_binding_size: None };
        let layout = d.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("world"),
            entries: &[
                entry(0, vf, un),
                entry(1, fr, ro),
                entry(2, fr, ro),
                entry(3, vf, tex(TextureSampleType::Depth, TextureViewDimension::D2Array, false)),
                entry(4, fr, tex(TextureSampleType::Depth, TextureViewDimension::CubeArray, false)),
                entry(5, vf, BindingType::Sampler(SamplerBindingType::Comparison)),
                entry(6, vf, BindingType::Sampler(SamplerBindingType::Filtering)),
                entry(7, fr, tex(FLOAT, TextureViewDimension::D2Array, false)),
                entry(8, fr, tex(FLOAT, TextureViewDimension::D2Array, false)),
                entry(9, vf, tex(FLOAT, TextureViewDimension::D2, false)),
                entry(10, fr, tex(FLOAT, TextureViewDimension::D2, false)),
                entry(11, fr, BindingType::Sampler(SamplerBindingType::Filtering)),
                entry(12, fr, tex(FLOAT, TextureViewDimension::D3, false)),
                entry(13, fr, tex(FLOAT, TextureViewDimension::D3, false)),
                entry(14, fr, tex(FLOAT, TextureViewDimension::D3, false)),
                entry(15, fr, tex(FLOAT, TextureViewDimension::D2, false)),
                entry(16, fr, tex(FLOAT, TextureViewDimension::D2, false)),
                entry(17, ShaderStages::VERTEX, ro),
            ],
        });
        let post_layout = d.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("post"),
            entries: &[
                entry(0, fr, un),
                entry(1, fr, tex(FLOAT, TextureViewDimension::D2, false)),
                entry(2, fr, BindingType::Sampler(SamplerBindingType::Filtering)),
                entry(3, fr, tex(FLOAT, TextureViewDimension::D2, false)),
                entry(4, fr, tex(FLOAT, TextureViewDimension::D2, false)),
                entry(5, fr, tex(FLOAT, TextureViewDimension::D2, false)),
            ],
        });
        let ui_layout = d.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("ui"),
            entries: &[
                entry(0, vf, BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }),
                entry(1, fr, tex(FLOAT, TextureViewDimension::D2, false)),
                entry(2, fr, BindingType::Sampler(SamplerBindingType::Filtering)),
            ],
        });
        let aol = ao_layout(d, quality.msaa > 1);
        let samp = d.create_sampler(&SamplerDescriptor {
            address_mode_u: AddressMode::Repeat,
            address_mode_v: AddressMode::Repeat,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: MipmapFilterMode::Linear,
            anisotropy_clamp: 8,
            ..Default::default()
        });
        let samp_clamp = d.create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..Default::default() });
        let samp_cmp = d.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            compare: Some(CompareFunction::LessEqual),
            ..Default::default()
        });

        // Materials.
        let layers = textures::all();
        // On the lowest setting the largest size is left on disk.
        let skip = quality.coarse as u32;
        let n = textures::SIZE as u32 >> skip;
        let mips = n.ilog2() + 1;
        let array = |label: &str, format: TextureFormat| {
            d.create_texture(&TextureDescriptor {
                label: Some(label),
                size: Extent3d { width: n, height: n, depth_or_array_layers: layers.len() as u32 },
                mip_level_count: mips,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format,
                usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
        };
        let (ta, ts) = (array("albedo", TextureFormat::Rgba8UnormSrgb), array("surface", TextureFormat::Rgba8Unorm));
        let put = |t: &Texture, layer: u32, mip: u32, size: u32, data: &[u8]| {
            gpu.queue.write_texture(
                TexelCopyTextureInfo { texture: t, mip_level: mip, origin: Origin3d { x: 0, y: 0, z: layer }, aspect: TextureAspect::All },
                data,
                TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(size * 4), rows_per_image: Some(size) },
                Extent3d { width: size, height: size, depth_or_array_layers: 1 },
            );
            gpu.wrote(data.len());
        };
        for (i, l) in layers.iter().enumerate() {
            for m in 0..mips {
                put(&ta, i as u32, m, n >> m, &l.albedo[(m + skip) as usize]);
                put(&ts, i as u32, m, n >> m, &l.surface[(m + skip) as usize]);
            }
        }
        let mean = layers
            .iter()
            .map(|l| {
                let c = l.albedo.last().unwrap();
                Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32).map(|v| (v / 255.0).powf(2.2))
            })
            .collect();
        let arr = |t: &Texture| t.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..Default::default() });
        let tn = d.create_texture(&TextureDescriptor {
            label: Some("noise"),
            size: Extent3d { width: 256, height: 256, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8Unorm,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        put(&tn, 0, 0, 256, &textures::noise_tile(256));

        let (sun_tex, sun_view) = sun_map(&gpu, quality.shadow);
        let dt = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
        let point_map = gpu.target("lamp shadows", POINT_RES, POINT_RES, POINT_SHADOWS as u32 * 6, 1, TextureFormat::Depth32Float, dt);
        let cube = |t: &Texture| t.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::CubeArray), ..Default::default() });
        let point_view = cube(&point_map);
        let null_sun = arr(&gpu.target("none", 1, 1, 1, 1, TextureFormat::Depth32Float, dt));
        let null_point = cube(&gpu.target("none", 1, 1, 6, 1, TextureFormat::Depth32Float, dt));

        // Shadow drawing.
        let world = module(d, "world", world_shader());
        let pl = d.create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let shadow = |name: &str, vs: &str, fs: Option<&str>, buffers: &[Option<VertexBufferLayout>]| {
            d.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(name),
                layout: Some(&pl),
                vertex: VertexState { module: &world, entry_point: Some(vs), compilation_options: Default::default(), buffers },
                primitive: PrimitiveState { cull_mode: None, ..Default::default() },
                depth_stencil: Some(DepthStencilState {
                    format: TextureFormat::Depth32Float,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(CompareFunction::Less),
                    stencil: Default::default(),
                    bias: DepthBiasState { constant: 2, slope_scale: 1.8, clamp: 0.0 },
                }),
                multisample: Default::default(),
                fragment: fs.map(|fs| FragmentState { module: &world, entry_point: Some(fs), compilation_options: Default::default(), targets: &[] }),
                multiview_mask: None,
                cache: None,
            })
        };
        let of = vbl(size_of::<Inst>(), VertexStepMode::Instance, INST);
        let shadow_pipe = shadow("shadow", "vs_shadow", None, &[vbl(size_of::<Vertex>(), VertexStepMode::Vertex, VERT), of.clone()]);
        let leaf_shadow_pipe = shadow("leaf shadow", "vs_leaf", Some("fs_leaf_shadow"), &[None, of]);

        // Finishing passes.
        let post = module(d, "post", include_str!("shaders/post.wgsl").into());
        let ppl = d.create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&post_layout)], immediate_size: 0 });
        let add = Some(BlendState {
            color: BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
            alpha: BlendComponent::REPLACE,
        });
        let pp = |fs: &str, format: TextureFormat, blend: Option<BlendState>| {
            d.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(fs),
                layout: Some(&ppl),
                vertex: VertexState { module: &post, entry_point: Some("vs_post"), compilation_options: Default::default(), buffers: &[] },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(FragmentState {
                    module: &post,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(ColorTargetState { format, blend, write_mask: ColorWrites::ALL })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let post_pipes = [pp("fs_first", HDR, None), pp("fs_down", HDR, None), pp("fs_up", HDR, add), pp("fs_final", out, None), pp("fs_calm", HDR, None)];
        let uim = module(d, "ui", include_str!("shaders/ui.wgsl").into());
        let upl = d.create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&ui_layout)], immediate_size: 0 });
        let ui_pipe = d.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("ui"),
            layout: Some(&upl),
            vertex: VertexState {
                module: &uim,
                entry_point: Some("vs_ui"),
                compilation_options: Default::default(),
                buffers: &[vbl(size_of::<UiVert>(), VertexStepMode::Vertex, UIV)],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(FragmentState {
                module: &uim,
                entry_point: Some("fs_ui"),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState { format: out, blend: Some(BlendState::ALPHA_BLENDING), write_mask: ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let pipes = make_pipes(d, &layout, &aol, quality.msaa);
        let ui = Ui::new();
        let ui_tex = d.create_texture(&TextureDescriptor {
            label: Some("letters"),
            size: Extent3d { width: ui.atlas.n as u32, height: ui.atlas.n as u32, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::R8Unorm,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        Renderer {
            clock: crate::gpu::Clock::new(&gpu),
            view_buf: buf("views", SLOT * SLOTS as u64, BufferUsages::UNIFORM),
            light_buf: buf("lights", (MAX_LIGHTS * size_of::<LightU>()) as u64, BufferUsages::STORAGE),
            cluster_buf: buf("clusters", (MAX_INDEX * 4) as u64, BufferUsages::STORAGE),
            inst_buf: buf("instances", (INSTANCES * size_of::<Inst>()) as u64, BufferUsages::VERTEX),
            sung_buf: buf("sung writing", (6 * 1024 * size_of::<SignV>()) as u64, BufferUsages::VERTEX),
            fx_buf: buf("fx", (2048 * size_of::<FxU>()) as u64, BufferUsages::VERTEX),
            gate_buf: buf("doorways", (MAX_VIEWS * 512 * 12) as u64, BufferUsages::VERTEX),
            post_buf: buf("post", 256 * 24, BufferUsages::UNIFORM),
            ui_buf: buf("ui", (65536 * size_of::<UiVert>()) as u64, BufferUsages::VERTEX),
            ui_size: buf("ui size", 16, BufferUsages::UNIFORM),
            albedo: arr(&ta),
            surface: arr(&ts),
            noise: tn.create_view(&Default::default()),
            kept: Default::default(),
            lamps: [None; POINT_SHADOWS],
            frame: 0,
            sun_map: sun_tex,
            still_map: None,
            sun_view,
            point_map,
            point_view,
            null_sun,
            null_point,
            samp,
            samp_cmp,
            samp_clamp,
            layout,
            post_layout,
            ao_layout: aol,
            ui_layout,
            pipes,
            shadow_pipe,
            leaf_shadow_pipe,
            post_pipes,
            ui_pipe,
            ui_tex,
            targets: None,
            world: None,
            bind: None,
            mean,
            probes: None,
            from: None,
            stats: Stats::default(),
            quality,
            careful: false,
            out,
            ui,
            gpu,
        }
    }

    pub fn set_quality(&mut self, q: Quality) {
        let q = Quality { coarse: self.quality.coarse, ..q };
        if q == self.quality {
            return;
        }
        if q.msaa != self.quality.msaa {
            self.ao_layout = ao_layout(&self.gpu.device, q.msaa > 1);
            self.pipes = make_pipes(&self.gpu.device, &self.layout, &self.ao_layout, q.msaa);
        }
        if q.shadow != self.quality.shadow {
            (self.sun_map, self.sun_view) = sun_map(&self.gpu, q.shadow);
            self.still_map = None;
            self.kept = Default::default();
            self.bind = None;
        }
        self.quality = q;
        self.targets = None;
    }

    pub fn out_format(&self) -> TextureFormat {
        self.out
    }

    fn upload_mesh(&self, m: &Mesh) -> GpuMesh {
        let r = m.verts.iter().map(|v| v.p().length()).fold(0.0, f32::max);
        // Water last, as it is lit by means of its own.
        let (mut idx, wet): (Vec<[u32; 3]>, Vec<_>) = m.idx.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).partition(|t| !water(m.verts[t[0] as usize].mat));
        let dry = idx.len() as u32 * 3;
        idx.extend(wet);
        GpuMesh {
            vb: self.gpu.buffer("mesh", BufferUsages::VERTEX, bytemuck::cast_slice(&m.verts)),
            ib: self.gpu.buffer("mesh", BufferUsages::INDEX, bytemuck::cast_slice(&idx)),
            count: m.idx.len() as u32,
            dry,
            radius: r,
            casts: m.verts.iter().any(|v| v.mat != Mat::Glass as u32 && v.mat & CLEAR == 0),
        }
    }

    /// Send a whole world to the graphics card.
    pub fn set_world(&mut self, w: &std::sync::Arc<World>) {
        self.probes = Some(Probes::new(&self.gpu, w, &self.mean));
        self.from = None;
        self.kept = Default::default();
        self.lamps = [None; POINT_SHADOWS];
        let mut bytes = 0u64;
        let fonts = Fonts::new();
        let mut atlas = Atlas::roomy(2048);
        let mut areas = vec![];
        for a in &w.areas {
            // Group triangles into blocks of space so whole blocks can be skipped.
            let mut cells: std::collections::BTreeMap<(bool, bool, bool, i32, i32, i32), Vec<u32>> = Default::default();
            for p in a.pieces.iter().filter(|p| !p.unseen) {
                for t in a.mesh.idx[p.first as usize..(p.first + p.count) as usize].chunks_exact(3) {
                    let c = t.iter().map(|&i| a.mesh.verts[i as usize].p()).sum::<Vec3>() / 3.0;
                    let out = c.x.abs().max(c.z - 480.0).max(-c.z + 80.0);
                    let size = if p.far { Vec3::splat(1400.0) } else if out > 130.0 { Vec3::splat(600.0) } else if a.probes.is_some() { Vec3::new(6.5, 5.5, 6.5) } else { Vec3::new(26.0, 90.0, 26.0) };
                    let c = c / size;
                    // Coloured glass is dealt with where the light lands.
                    let m = a.mesh.verts[t[0] as usize].mat;
                    let glass = m == Mat::Glass as u32 || m & CLEAR != 0;
                    cells.entry((water(m), p.far, !p.far && !glass && !p.shadowless, c.x.floor() as i32, c.y.floor() as i32, c.z.floor() as i32)).or_default().extend(t);
                }
            }
            let mut idx: Vec<u32> = Vec::with_capacity(a.mesh.idx.len());
            let mut chunks = vec![];
            for ((water, far, casts, ..), v) in cells {
                let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
                for &i in &v {
                    lo = lo.min(a.mesh.verts[i as usize].p());
                    hi = hi.max(a.mesh.verts[i as usize].p());
                }
                let sways = v.iter().any(|&i| a.mesh.verts[i as usize].sway() > 0.001);
                chunks.push(Chunk { first: idx.len() as u32, count: v.len() as u32, lo, hi, far, casts, sways, water });
                idx.extend(v);
            }
            let scatter = a
                .scatter
                .iter()
                .map(|s| {
                    // Each is changed for the plainer one at a distance of its own.
                    let turn = |k: usize, d: f32| d * (0.80 + 0.45 * (k as f32 * 0.618_034).fract());
                    let side = (s.range * 0.25).clamp(6.0, 14.0);
                    let mut cells: std::collections::BTreeMap<(i32, i32), Vec<(Inst, f32)>> = Default::default();
                    for (k, [p, e]) in s.inst.iter().enumerate() {
                        let q = glam::Quat::from_rotation_y(p.w) * glam::Quat::from_rotation_x(e.y) * glam::Quat::from_rotation_z(e.z);
                        let i = inst(&Iso::new(p.truncate(), q), e.x, Vec4::new(e.w, 0.0, 1e9, s.range));
                        cells.entry(((p.x / side).floor() as i32, (p.z / side).floor() as i32)).or_default().push((i, s.far.map_or(1e9, |f| turn(k, f.1))));
                    }
                    let r = w.meshes[s.mesh].verts.iter().map(|v| v.p().length()).fold(0.0, f32::max) * 2.0;
                    let mut all = vec![];
                    let mut out = vec![];
                    for (_, v) in cells {
                        let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
                        for (i, _) in &v {
                            let p = Vec3::new(i.m[0].w, i.m[1].w, i.m[2].w);
                            lo = lo.min(p - r);
                            hi = hi.max(p + r);
                        }
                        out.push((all.len() as u32, v.len() as u32, lo, hi));
                        all.extend(v);
                    }
                    let mut copy = |mesh: usize, near: f32, far: f32, set: &dyn Fn(&mut Vec4, f32)| {
                        let all: Vec<Inst> = all.iter().map(|(i, t)| { let mut i = *i; set(&mut i.extra, *t); i }).collect();
                        bytes += (all.len() * size_of::<Inst>()) as u64;
                        (mesh, self.gpu.buffer("scatter", BufferUsages::VERTEX, bytemuck::cast_slice(&all)), near, far)
                    };
                    let copies = match s.far {
                        None => vec![copy(s.mesh, 0.0, s.range, &|_, _| {})],
                        Some((plain, d)) => vec![copy(s.mesh, 0.0, d * 1.25, &|e, t| e.z = t), copy(plain, d * 0.80, s.range, &|e, t| e.y = t)],
                    };
                    let green = w.meshes[s.mesh].verts.iter().all(|v| v.mat == Mat::Grass as u32);
                    GpuScatter { copies, cells: out, dense: s.dense, green }
                })
                .collect();
            let groves = a
                .groves
                .iter()
                .map(|g| {
                    let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
                    for l in &w.leaves[g.leaves.0..][..g.leaves.1] {
                        // They grow a little, further off.
                        lo = lo.min(l.foot().min(l.tip()) - l.l);
                        hi = hi.max(l.foot().max(l.tip()) + l.l);
                    }
                    for v in g.wood.iter().flat_map(|m| &w.meshes[m[0]].verts) {
                        lo = lo.min(v.p());
                        hi = hi.max(v.p());
                    }
                    let room = vec![0u8; (g.inst.len().max(1)) * size_of::<Inst>()];
                    let mut gg = GpuGrove {
                        inst: [0, 1].map(|_| self.gpu.buffer("grove", BufferUsages::VERTEX, &room)),
                        at: vec![],
                        wood: g.wood,
                        bare: g.bare,
                        leaves: (g.leaves.0 as u32, g.leaves.1 as u32),
                        reach: g.reach,
                        lo,
                        hi,
                        now: vec![],
                        home: if g.on.is_some() { g.inst.clone() } else { vec![] },
                    };
                    gg.stand(&self.gpu.queue, g.inst.clone());
                    gg
                })
                .collect();
            let mut sv: Vec<SignV> = vec![];
            let mut sung = vec![];
            for (si, s) in a.signs.iter().enumerate() {
                let mut one: Vec<SignV> = vec![];
                layout_sign(s, &fonts, |c, px, x, y, k| {
                    let g = atlas.glyph(&fonts, Face::Bold, px, c);
                    if g.size[0] <= 0.0 {
                        return;
                    }
                    let (x0, y0) = (x + g.off[0] * k, y - g.off[1] * k);
                    let (x1, y1) = (x0 + g.size[0] * k, y0 - g.size[1] * k);
                    let v = |x: f32, y: f32, u: f32, w: f32| SignV { pos: s.pose.point(Vec3::new(x, y, 0.004)).into(), uv: [u, w], ink: s.ink };
                    let [u0, w0, u1, w1] = g.uv;
                    let q = [v(x0, y1, u0, w1), v(x1, y1, u1, w1), v(x1, y0, u1, w0), v(x0, y0, u0, w0)];
                    one.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
                });
                if s.sung || s.loose() {
                    sung.push((si, one));
                } else {
                    sv.extend(one);
                }
            }
            let gate_sun = a
                .portals
                .iter()
                .map(|p| {
                    let far = w.areas.get(p.to_area);
                    match a.day {
                        // Every half-hour, and nobody will see it step.
                        Some((_, day)) => (0..48).map(|h| sun_in(a, p, far, &day(h as f32 * 0.5 + 0.25))).collect(),
                        None => vec![sun_in(a, p, far, &a.env)],
                    }
                })
                .collect();
            let mut g = Geo::default();
            for p in a.portals.iter().filter(|p| p.lid) {
                // Set back, so that no bias lets a line of light in along the
                // edge, and wide enough that nothing slants in round it.
                let x = p.w * 0.5 + 0.6;
                g.place(p.pose.p, p.pose.q, |g| g.boxy(Vec3::new(-x, -0.6, -0.6), Vec3::new(x, p.h + 0.6, -0.12)));
            }
            let lids = (!g.mesh.idx.is_empty()).then(|| {
                let vb = self.gpu.buffer("lids", BufferUsages::VERTEX, bytemuck::cast_slice(&g.mesh.verts));
                (vb, self.gpu.buffer("lids", BufferUsages::INDEX, bytemuck::cast_slice(&g.mesh.idx)), g.mesh.idx.len() as u32)
            });
            bytes += (a.mesh.verts.len() * size_of::<Vertex>() + idx.len() * 4) as u64;
            areas.push(GpuArea {
                vb: self.gpu.buffer("area", BufferUsages::VERTEX, bytemuck::cast_slice(&a.mesh.verts)),
                ib: self.gpu.buffer("area", BufferUsages::INDEX, bytemuck::cast_slice(&idx)),
                chunks,
                scatter,
                groves,
                signs: (!sv.is_empty()).then(|| (self.gpu.buffer("signs", BufferUsages::VERTEX, bytemuck::cast_slice(&sv)), sv.len() as u32)),
                sung,
                gate_sun,
                lids,
            });
        }
        let t = self.gpu.device.create_texture(&TextureDescriptor {
            label: Some("inscriptions"),
            size: Extent3d { width: atlas.n as u32, height: atlas.n as u32, depth_or_array_layers: 1 },
            mip_level_count: Atlas::SIZES as u32,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::R8Unorm,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        for (i, (n, px)) in atlas.shrunk().iter().enumerate() {
            write_r8(&self.gpu.queue, &t, i as u32, *n as u32, px);
        }
        let mut meshes: Vec<GpuMesh> = w.meshes.iter().map(|m| self.upload_mesh(m)).collect();
        w.bright.iter().for_each(|&m| meshes[m].casts = false);
        let most = w.areas.iter().flat_map(|a| &a.groves).map(|g| g.leaves.1).max().unwrap_or(1) as u32;
        let quads: Vec<u32> = (0..most).flat_map(|i| [0, 1, 2, 0, 2, 3].map(|c| i * 4 + c)).collect();
        bytes += (w.leaves.len() * size_of::<spire_sim::geo::Leaf>() + quads.len() * 4) as u64;
        let leaves = self.gpu.buffer("leaves", BufferUsages::STORAGE, if w.leaves.is_empty() { &[0; 32] } else { bytemuck::cast_slice(&w.leaves) });
        let quads = self.gpu.buffer("quads", BufferUsages::INDEX, bytemuck::cast_slice(&quads));
        self.world = Some(GpuWorld { areas, meshes, leaves, quads, glyphs: t.create_view(&Default::default()), bytes });
        self.bind = None;
    }

    fn make_bind(&mut self) {
        let w = self.world.as_ref().expect("a world is loaded");
        let pr = self.probes.as_ref().unwrap().tex.each_ref().map(|t| t.create_view(&Default::default()));
        let t = self.targets.as_ref().expect("targets are made first");
        let mk = |sun: &TextureView, point: &TextureView| {
            let r = |b| BindingResource::TextureView(b);
            self.gpu.device.create_bind_group(&BindGroupDescriptor {
                label: Some("world"),
                layout: &self.layout,
                entries: &[
                    BindGroupEntry {
                        binding: 0,
                        resource: BindingResource::Buffer(BufferBinding { buffer: &self.view_buf, offset: 0, size: std::num::NonZeroU64::new(SLOT) }),
                    },
                    BindGroupEntry { binding: 1, resource: self.light_buf.as_entire_binding() },
                    BindGroupEntry { binding: 2, resource: self.cluster_buf.as_entire_binding() },
                    BindGroupEntry { binding: 3, resource: r(sun) },
                    BindGroupEntry { binding: 4, resource: r(point) },
                    BindGroupEntry { binding: 5, resource: BindingResource::Sampler(&self.samp_cmp) },
                    BindGroupEntry { binding: 6, resource: BindingResource::Sampler(&self.samp) },
                    BindGroupEntry { binding: 7, resource: r(&self.albedo) },
                    BindGroupEntry { binding: 8, resource: r(&self.surface) },
                    BindGroupEntry { binding: 9, resource: r(&self.noise) },
                    BindGroupEntry { binding: 10, resource: r(&w.glyphs) },
                    BindGroupEntry { binding: 11, resource: BindingResource::Sampler(&self.samp_clamp) },
                    BindGroupEntry { binding: 12, resource: r(&pr[0]) },
                    BindGroupEntry { binding: 13, resource: r(&pr[1]) },
                    BindGroupEntry { binding: 14, resource: r(&pr[2]) },
                    BindGroupEntry { binding: 15, resource: r(&t.last_all) },
                    BindGroupEntry { binding: 16, resource: r(&t.last_deep) },
                    BindGroupEntry { binding: 17, resource: w.leaves.as_entire_binding() },
                ],
            })
        };
        self.bind = Some((mk(&self.sun_view, &self.point_view), mk(&self.null_sun, &self.null_point)));
    }

    fn make_targets(&mut self, w: u32, h: u32) {
        let g = &self.gpu;
        let (rw, rh) = (((w as f32 * self.quality.scale) as u32).max(1), ((h as f32 * self.quality.scale) as u32).max(1));
        let ms = self.quality.msaa;
        let at = TextureUsages::RENDER_ATTACHMENT;
        let bi = TextureUsages::TEXTURE_BINDING;
        let v = |t: &Texture| t.create_view(&Default::default());
        let resolve = v(&g.target("hdr", rw, rh, 1, 1, HDR, at | bi));
        let color = (ms > 1).then(|| v(&g.target("hdr ms", rw, rh, 1, ms, HDR, at)));
        let depth = g.target("depth", rw, rh, 1, ms, DEPTH, at | bi);
        if ms > 1 {
            // The world is drawn into `color`, and the first thing ever done to `resolve` would
            // be to have that smoothed into it. DirectX does not allow this on memory nobody has
            // filled yet (a card may keep notes about it that are still rubbish), so fill it.
            let mut e = g.device.create_command_encoder(&Default::default());
            drop(e.begin_render_pass(&RenderPassDescriptor {
                label: Some("fill"),
                color_attachments: &[Some(RenderPassColorAttachment { view: &resolve, depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Clear(Color::BLACK), store: StoreOp::Store } })],
                ..Default::default()
            }));
            g.queue.submit([e.finish()]);
        }
        let ao_size = (rw.div_ceil(2), rh.div_ceil(2));
        let ao = v(&g.target("ao", ao_size.0, ao_size.1, 1, 1, TextureFormat::R8Unorm, at | bi));
        let beams = [0, 1].map(|_| v(&g.target("beams", ao_size.0, ao_size.1, 1, 1, HDR, at | bi)));
        let mut bloom = vec![];
        let (mut bw, mut bh) = (rw / 2, rh / 2);
        for _ in 0..BLOOM {
            bloom.push((v(&g.target("bloom", bw, bh, 1, 1, HDR, at | bi)), bw.max(1), bh.max(1)));
            bw /= 2;
            bh /= 2;
        }
        let lt = g.device.create_texture(&TextureDescriptor {
            label: Some("last picture"),
            size: Extent3d { width: (rw / 2).max(16), height: (rh / 2).max(16), depth_or_array_layers: 1 },
            mip_level_count: 5,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: HDR,
            usage: at | bi,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let last = (0..5u32)
            .map(|m| (lt.create_view(&TextureViewDescriptor { base_mip_level: m, mip_level_count: Some(1), ..Default::default() }), ((rw / 2).max(16) >> m).max(1), ((rh / 2).max(16) >> m).max(1)))
            .collect();
        let last_deep = v(&g.target("last depth", ao_size.0, ao_size.1, 1, 1, TextureFormat::R16Float, at | bi));
        self.bind = None;
        self.from = None;
        let px = rw as u64 * rh as u64;
        self.targets = Some(Targets {
            w: rw,
            h: rh,
            color,
            resolve,
            depth: v(&depth),
            depth_read: depth.create_view(&TextureViewDescriptor { aspect: TextureAspect::DepthOnly, ..Default::default() }),
            beams,
            ao,
            ao_size,
            bloom,
            last,
            last_all: v(&lt),
            last_deep,
            bytes: px * 13 / 4 + px * (8 + if ms > 1 { 8 * ms as u64 } else { 0 } + 8 * ms as u64 + 1) + px * 8 / 3 + px * 4,
        });
    }

    /// Draw a frame, and the interface over it, into `out`.
    pub fn render(&mut self, out: &TextureView, w: u32, h: u32, frame: Option<&Frame>) {
        let mut enc = self.gpu.device.create_command_encoder(&Default::default());
        self.stats = Stats { gpu_ms: self.stats.gpu_ms, frame: self.stats.frame + 1, ..Default::default() };
        if let Some(c) = &mut self.clock {
            self.stats.answers = c.begin(&mut enc, self.stats.frame);
            self.stats.gpu_ms = self.stats.answers.iter().flatten().max_by_key(|a| a.0).map(|a| a.1).or(self.stats.gpu_ms);
        }
        let has = frame.is_some() && self.world.is_some();
        if let (true, Some(f)) = (has, frame) {
            let (rw, rh) = (((w as f32 * self.quality.scale) as u32).max(1), ((h as f32 * self.quality.scale) as u32).max(1));
            if self.targets.as_ref().is_none_or(|t| t.w != rw || t.h != rh) {
                self.make_targets(w, h);
            }
            if self.bind.is_none() {
                self.make_bind();
            }
            self.world_passes(&mut enc, f);
            if let Some(c) = &self.clock {
                c.mark(&mut enc, 2);
            }
            self.post_passes(&mut enc, out, w, h, f);
        } else if let Some(c) = &self.clock {
            c.mark(&mut enc, 1);
            c.mark(&mut enc, 2);
        }
        self.ui_pass(&mut enc, out, w, h, !has);
        if let Some(c) = &self.clock {
            c.end(&mut enc);
        }
        self.gpu.queue.submit([enc.finish()]);
        if let Some(c) = &mut self.clock {
            c.sent();
        }
        let t = self.targets.as_ref().map_or(0, |t| t.bytes);
        let s = self.quality.shadow as u64;
        let side = textures::SIZE as u64 >> self.quality.coarse as u32;
        let fixed = side * side * 4 * 2 * 27 * 4 / 3 + s * s * 4 * if self.still_map.is_some() { 14 } else { 8 } + (POINT_RES as u64).pow(2) * 4 * 24 + 4 * 2048 * 2048;
        self.stats.vram_mb = (t + fixed + self.world.as_ref().map_or(0, |w| w.bytes) + self.probes.as_ref().map_or(0, |p| p.bytes())) as f32 / 1048576.0;
    }

    fn world_passes(&mut self, enc: &mut CommandEncoder, f: &Frame) {
        let t = self.targets.as_ref().unwrap();
        for (area, i, at) in &f.borne {
            let g = &mut self.world.as_mut().unwrap().areas[*area].groves[*i];
            let all: Vec<(Iso, f32, f32)> = at.map_or(vec![], |at| g.home.iter().map(|(h, k, tone)| (h.then(&at), *k, *tone)).collect());
            if all.len() != g.now.len() || all.iter().zip(&g.now).any(|(a, b)| a.0.p != b.0.p || a.0.q != b.0.q) {
                g.stand(&self.gpu.queue, all);
            }
        }
        let gw = self.world.as_ref().unwrap();
        let w = f.world;
        let aspect = t.w as f32 / t.h as f32;
        let ty = (f.cam.fov * 0.5).tan();
        let tx = ty * aspect;

        // Which places are in sight, and through which doorways.
        let mut views: Vec<View> = vec![View {
            area: f.cam.area,
            cam: f.cam.pose,
            clip: Vec4::new(0.0, 0.0, 0.0, 1.0),
            planes: frustum(&f.cam.pose, tx, ty),
            level: 0,
            kids: vec![],
            gate: (0, 0),
            brink: false,
            shadow: -1,
            scissor: [0, 0, t.w, t.h],
            lights: (0, 0),
            fx: (0, 0),
            sung: (0, 0),
            told: (0, 0),
        }];
        let mut gate_verts: Vec<[f32; 3]> = vec![];
        let mut i = 0;
        while i < views.len() {
            if views[i].level >= MAX_LEVEL {
                i += 1;
                continue;
            }
            let (area, cam, level) = (views[i].area, views[i].cam, views[i].level);
            for (pi, p) in w.areas[area].portals.iter().enumerate() {
                if p.to_area == usize::MAX || views.len() >= MAX_VIEWS || f.shut.contains(&(area, pi)) {
                    continue;
                }
                let l = p.local(cam.p);
                if l.z <= 0.0 || l.z > 400.0 {
                    continue;
                }
                // Not the doorway we are looking out of.
                if views[i].clip.truncate() != Vec3::ZERO && p.pose.p.dot(views[i].clip.truncate()) + views[i].clip.w < 0.01 && p.normal().dot(views[i].clip.truncate()) > 0.99 {
                    continue;
                }
                let c = p.corners();
                // In it or all but, and not only level with it a long way along the
                // same wall: two doors in one row of houses are that.
                let close = l.z < 0.7 && l.x.abs() < p.w * 0.5 + 0.7 && (-0.7..p.h + 0.7).contains(&l.y);
                if !close && views[i].planes.iter().any(|pl| c.iter().all(|q| pl.truncate().dot(*q) + pl.w < 0.0)) {
                    continue;
                }
                let sc = if close { views[i].scissor } else { screen_box(&cam, tx, ty, &c, t.w, t.h, views[i].scissor) };
                if sc[2] == 0 || sc[3] == 0 {
                    continue;
                }
                let q = &w.areas[p.to_area].portals[p.to_portal];
                let n = q.normal();
                let cam2 = cam.then(&p.xf);
                let mut planes = frustum(&cam2, tx, ty);
                if !close {
                    let qc = c.map(|v| p.xf.point(v));
                    let mid = qc.iter().copied().sum::<Vec3>() / 4.0;
                    for k in 0..4 {
                        let nn = (qc[k] - cam2.p).cross(qc[(k + 1) % 4] - cam2.p).normalize_or_zero();
                        let nn = if nn.dot(mid - cam2.p) < 0.0 { -nn } else { nn };
                        planes.push(nn.extend(-nn.dot(cam2.p) + 0.02));
                    }
                }
                planes.push(n.extend(-n.dot(q.pose.p)));
                // A door shut on the far side: only its back is to be seen.
                if f.shut.contains(&(p.to_area, p.to_portal)) {
                    planes.push((-n).extend(n.dot(q.pose.p) + 2.0));
                }
                let k = views.len();
                views[i].kids.push(k);
                views.push(View {
                    area: p.to_area,
                    cam: cam2,
                    clip: n.extend(-n.dot(q.pose.p) + 0.002),
                    planes,
                    level: level + 1,
                    kids: vec![],
                    gate: (0, 0),
                    // Out to the corners of a very wide view.
                    brink: close && l.z < NEAR * 5.0,
                    shadow: -1,
                    scissor: sc,
                    lights: (0, 0),
                    fx: (0, 0),
                    sung: (0, 0),
            told: (0, 0),
                });
                let mut c = p.outline();
                let n = c.len();
                // A shade too big, tucked in behind the stone all round, or
                // what is behind this place shows along the edge as a hair of sky.
                let mid = c.iter().copied().sum::<Vec3>() / n as f32;
                for v in &mut c {
                    *v += (*v - mid).normalize_or_zero() * 0.008;
                }
                let first = gate_verts.len() as u32;
                for k in 1..n - 1 {
                    gate_verts.extend([c[0], c[k], c[k + 1]].map(|v| v.to_array()));
                }
                views.last_mut().unwrap().gate = (first, gate_verts.len() as u32);
            }
            i += 1;
        }
        self.gpu.fill(&self.gate_buf, bytemuck::cast_slice(&gate_verts));

        // Bounced light in the places in sight.
        let mut near: Vec<usize> = views.iter().map(|v| v.area).collect();
        near.sort_unstable();
        near.dedup();
        let pr = self.probes.as_mut().unwrap();
        if self.careful {
            pr.settle(&self.gpu.queue, &near, &f.lights, f.time);
        } else {
            pr.tend(&self.gpu.queue, &near, &f.lights, f.time);
        }
        // Where things stood in the last picture. Walking through a doorway
        // changes the place's coordinates, not the picture.
        let (mut prev, mut prev_t) = (Mat4::IDENTITY, Vec4::ZERO);
        if let Some((area, pose, px, py)) = self.from.filter(|_| self.quality.mirrors) {
            let mut old = (area == f.cam.area).then_some(pose);
            if old.is_none_or(|o| o.p.distance(f.cam.pose.p) > 2.0) {
                old = w.areas[area].portals.iter().filter(|p| p.to_area == f.cam.area).map(|p| pose.then(&p.xf)).find(|o| o.p.distance(f.cam.pose.p) < 2.0);
            }
            if let Some(o) = old {
                prev = f.cam.pose.then(&o.inv()).mat4();
                prev_t = Vec4::new(px, py, 1.0, 0.0);
            }
        }
        self.from = Some((f.cam.area, f.cam.pose, tx, ty));

        // Sun shadows for the two places with a sun that fill the most of the picture.
        let mut slots: Vec<ViewU> = vec![];
        let mut sun_sets: [Option<(usize, [Mat4; 4], Vec4, Vec4)>; 2] = [None; 2];
        self.frame = self.frame.wrapping_add(1);
        // Which slices of the shadow map must be drawn again.
        let mut stale = [[Fresh::All; 4]; 2];
        let mut order: Vec<usize> = (0..views.len()).collect();
        order.sort_by_key(|i| std::cmp::Reverse(if *i == 0 { u64::MAX } else { views[*i].scissor[2] as u64 * views[*i].scissor[3] as u64 }));
        let wants: Vec<usize> = order.iter().map(|i| views[*i].area).collect();
        for (n, i) in order.into_iter().enumerate() {
            let v = &mut views[i];
            let env = f.env(v.area);
            if env.sun == Vec3::ZERO || env.sun_dir.y <= 0.0 {
                continue;
            }
            // The same place seen twice (a loop) needs its own slices.
            let free = || (0..2).filter(|s| sun_sets[*s].is_none());
            let of = |s: usize| self.kept[s][0].map(|k| k.area);
            // A place goes on with the slices it had. Taken in order of size, two
            // places would swap theirs at every doorway and have all eight drawn again.
            let mine = free().find(|s| of(*s) == Some(v.area));
            if let Some(si) = mine.or_else(|| free().find(|s| of(*s).is_none_or(|a| !wants[n..].contains(&a)))).or_else(|| free().next()) {
                v.shadow = si as i32 * 4;
                let r = env.shadow_range;
                let splits = Vec4::new((r * 0.045).max(3.5), (r * 0.15).max(12.0), r * 0.42, r);
                let (mut m, mut texel) = ([Mat4::IDENTITY; 4], Vec4::ZERO);
                // The two near ones are fitted to what is in sight, with a little
                // over, and drawn again when the eye strays past that or
                // something near by moves.
                let mut near = 0.05;
                for i in [0usize, 1] {
                    let (c, r) = ball_round(&v.cam, tx, ty, near, splits[i]);
                    near = splits[i];
                    let slack = r * 0.10;
                    let aside = |p: Vec3| ((p - c) - env.sun_dir * (p - c).dot(env.sun_dir)).length();
                    let mut movers = f.things.iter().filter(|t| t.area == v.area && t.cast.is_none() && gw.meshes[t.mesh].casts && aside(t.iso.p) < r + slack + gw.meshes[t.mesh].radius).peekable();
                    let any = movers.peek().is_some();
                    let things = lie_of(movers);
                    let old = self.kept[si][i].filter(|k| k.area == v.area && k.reach == r && k.at.distance(c) < k.slack && k.sun.distance(env.sun_dir) < 0.002);
                    let stirs = |vp: &Mat4| {
                        let planes = box_planes(vp);
                        env.wind > 0.0 && gw.areas[v.area].chunks.iter().any(|c| c.sways && c.casts && sees(&planes, c.lo, c.hi))
                    };
                    if let Some(k) = old {
                        // Grass in a wind never lies still. Hangings indoors only
                        // stir, and every third picture is enough for those.
                        stale[si][i] = if k.things == things && (env.wind < 0.3 && self.frame.wrapping_sub(k.drawn) < 3 || !stirs(&k.vp)) { Fresh::No } else { Fresh::Movers(!k.still) };
                        if stale[si][i] != Fresh::No {
                            self.kept[si][i] = Some(Kept { things, drawn: self.frame, still: true, ..k });
                        }
                    } else {
                        let (vp, t) = slice(c, r + slack, env.sun_dir, self.quality.shadow);
                        let still = any || stirs(&vp);
                        stale[si][i] = if still { Fresh::Movers(true) } else { Fresh::All };
                        self.kept[si][i] = Some(Kept { area: v.area, sun: env.sun_dir, at: c, slack, reach: r, vp, texel: t, things, drawn: self.frame, still });
                    }
                    let k = self.kept[si][i].unwrap();
                    m[i] = k.vp;
                    texel[i] = k.texel;
                }
                let mut busy = false;
                for i in [2usize, 3] {
                    // Wide enough for every way the eye could turn.
                    let need = splits[i] * (1.0 + tx * tx + ty * ty).sqrt();
                    let slack = (need * 0.06).max(2.0);
                    // Things close by are in the near slices; things far off are too small to see.
                    let things = if i == 3 { 0 } else { f.things.iter().filter(|t| t.area == v.area && t.cast.is_none() && gw.meshes[t.mesh].casts && t.iso.p.distance(v.cam.p) > splits[1] * 0.8).fold(0u32, |h, t| {
                        let q = (t.iso.p * 40.0).round().as_ivec3();
                        h.wrapping_mul(31).wrapping_add((q.x ^ q.y << 9 ^ q.z << 18) as u32)
                    }) };
                    let old = self.kept[si][i];
                    let fits = old.is_some_and(|k| k.area == v.area && k.reach == need && k.at.distance(v.cam.p) < k.slack && k.sun.distance(env.sun_dir) < 0.006);
                    let tired = old.is_some_and(|k| k.things != things && self.frame.wrapping_sub(k.drawn) > 4);
                    // Look ahead a little so that both never fall due at once.
                    let soon = old.is_some_and(|k| k.at.distance(v.cam.p) > k.slack * 0.7) && !busy;
                    if !fits || soon {
                        let (vp, t) = slice(v.cam.p, need + slack, env.sun_dir, self.quality.shadow);
                        let still = things != 0;
                        stale[si][i] = if still { Fresh::Movers(true) } else { Fresh::All };
                        self.kept[si][i] = Some(Kept { area: v.area, sun: env.sun_dir, at: v.cam.p, slack, reach: need, vp, texel: t, things, drawn: self.frame, still });
                        busy = true;
                    } else if let (Some(k), true) = (old, tired) {
                        stale[si][i] = Fresh::Movers(!k.still);
                        self.kept[si][i] = Some(Kept { things, drawn: self.frame, still: true, ..k });
                    } else {
                        stale[si][i] = Fresh::No;
                    }
                    let k = self.kept[si][i].unwrap();
                    m[i] = k.vp;
                    texel[i] = k.texel;
                }
                sun_sets[si] = Some((v.area, m, splits, texel));
            }
        }

        // Movable things.
        let mut insts = vec![inst(&Iso::ID, 1.0, Vec4::new(1.0, 1.0, 1.0, 0.0))];
        // Only those in a place that is in sight: there are more in the tower
        // than there is room for, and most of them are floors away.
        let movers: Vec<&Thing> = f.things.iter().filter(|t| views.iter().any(|v| v.area == t.area)).take(MOVERS).collect();
        for th in &movers {
            // A negative last number says it burns, and from where.
            insts.push(inst(&th.iso, 1.0, th.burn.map_or(Vec4::new(1.0, 1.0, 1.0, 0.0), |(p, r)| p.extend(-r - 0.001))));
        }
        for s in &f.shoals {
            insts.extend(s.fish.iter().map(|(iso, k)| inst(iso, *k, Vec4::new(1.0, 1.0, 1.0, 0.0))));
        }
        insts.truncate(INSTANCES);
        self.gpu.fill(&self.inst_buf, bytemuck::cast_slice(&insts));

        // Lamps with shadows: the nearest few that are in sight.
        let mut casters: Vec<(f32, usize)> = f
            .lights
            .iter()
            .enumerate()
            .filter(|(_, l)| l.shadow)
            .filter_map(|(i, l)| {
                views
                    .iter()
                    .filter(|v| v.area == l.area && sees(&v.planes, l.pos - l.radius, l.pos + l.radius))
                    .map(|v| v.cam.p.distance(l.pos))
                    .min_by(f32::total_cmp)
                    // Further off, nobody can tell.
                    .filter(|d| *d < l.radius * 4.0 + 8.0)
                    .map(|d| (d, i))
            })
            .collect();
        casters.sort_by(|a, b| a.0.total_cmp(&b.0));
        casters.truncate(POINT_SHADOWS);
        // Each keeps its own page of the map for as long as it can, and the page
        // is only drawn again when the flame or something near it has moved.
        let mut pages: [Option<usize>; POINT_SHADOWS] = [None; POINT_SHADOWS];
        let mut new = vec![];
        for (_, i) in &casters {
            let l = &f.lights[*i];
            match (0..POINT_SHADOWS).find(|p| pages[*p].is_none() && self.lamps[*p].is_some_and(|k| k.area == l.area && k.pos == l.pos)) {
                Some(p) => pages[p] = Some(*i),
                None => new.push(*i),
            }
        }
        for i in new {
            let p = (0..POINT_SHADOWS).filter(|p| pages[*p].is_none()).min_by_key(|p| self.lamps[*p].map_or(0, |k| 1 + k.used)).unwrap();
            pages[p] = Some(i);
            self.lamps[p] = None;
        }
        let mut redraw = [[false; 6]; POINT_SHADOWS];
        let mut waiting = vec![];
        for (p, i) in pages.iter().enumerate() {
            let Some(l) = i.map(|i| &f.lights[i]) else { continue };
            let near: Vec<&Thing> = f.things.iter().filter(|t| t.area == l.area && gw.meshes[t.mesh].casts && t.iso.p.distance(l.pos) < l.radius + gw.meshes[t.mesh].radius).collect();
            let now: [u32; 6] = std::array::from_fn(|k| {
                let planes = side_planes(&cube_face(l.pos, SIDES[k].0, SIDES[k].1, 0.03, l.radius));
                lie_of(near.iter().copied().filter(|t| sees(&planes, t.iso.p - gw.meshes[t.mesh].radius, t.iso.p + gw.meshes[t.mesh].radius)))
            });
            let k = self.lamps[p].get_or_insert(Lamp { area: l.area, pos: l.pos, things: [0; 6], drawn: [0; 6], used: 0 });
            k.used = self.frame;
            for s in 0..6 {
                // A side nobody is looking into can wait until somebody does.
                let seen = || views.iter().any(|v| v.area == l.area && side_seen(&v.planes, l.pos, SIDES[s], l.radius));
                if k.things[s] == now[s] || !seen() {
                    continue;
                }
                if k.things[s] == 0 {
                    (k.things[s], k.drawn[s], redraw[p][s]) = (now[s], self.frame, true);
                } else {
                    waiting.push((k.drawn[s], p, s, now[s]));
                }
            }
        }
        waiting.sort();
        for (_, p, s, now) in waiting.into_iter().take(SIDES_AT_ONCE) {
            let k = self.lamps[p].as_mut().unwrap();
            (k.things[s], k.drawn[s], redraw[p][s]) = (now, self.frame, true);
        }
        let cube_of = |i: usize| pages.iter().position(|c| *c == Some(i)).map_or(-1.0, |v| v as f32);

        // Per-view tables: doorways, lights, light grid, glows.
        let mut lights: Vec<LightU> = vec![];
        let mut clusters: Vec<u32> = vec![];
        let mut fx: Vec<FxU> = vec![];
        let mut sung: Vec<SignV> = vec![];
        let many = views.len();
        for (vi, v) in views.iter_mut().enumerate() {
            let a = &w.areas[v.area];
            let e = f.env(v.area);
            let cam = v.cam;
            let (rx, ry, rz) = (cam.q * Vec3::X, cam.q * Vec3::Y, cam.q * Vec3::Z);
            let rot = Mat4::from_quat(cam.q.inverse());
            let proj = Mat4::from_cols(
                Vec4::new(1.0 / tx, 0.0, 0.0, 0.0),
                Vec4::new(0.0, 1.0 / ty, 0.0, 0.0),
                Vec4::new(0.0, 0.0, 0.0, -1.0),
                Vec4::new(0.0, 0.0, NEAR, 0.0),
            );
            let mut u = ViewU::zeroed();
            u.vp = proj * rot;
            u.cam = cam.p.extend(f.time);
            u.right = rx.extend(tx);
            u.up = ry.extend(ty);
            u.back = rz.extend(NEAR);
            u.clip = v.clip;
            u.sun_dir = e.sun_dir.extend(e.shafts);
            // Without shadows the sun would come through the roof.
            let shone_on = v.shadow >= 0 || a.open_sky;
            u.sun_col = (e.sun * shone_on as u8 as f32).extend(v.shadow as f32);
            u.zenith = e.zenith.extend(e.cloud_cover);
            u.horizon = e.horizon.extend(e.weather);
            u.glow = e.glow.extend(e.wind);
            u.ground = e.ground.extend(e.sky as u32 as f32);
            u.cloud_lit = e.cloud_lit.extend(e.shaft_range);
            u.cloud_dark = e.cloud_dark.extend(e.mist_base);
            u.amb_up = e.ambient_up.extend(0.0);
            u.amb_down = e.ambient_down.extend(0.0);
            u.mist = e.mist.extend(e.mist_density);
            u.air = Vec4::new(e.mist_height, e.air, e.air_pow, e.motes);
            u.heaven = Vec4::new(e.stars, e.sea.unwrap_or(0.0), e.sea.is_some() as u32 as f32, e.night);
            u.deep = Vec4::new(e.under.unwrap_or(0.0), e.under.is_some() as u32 as f32, self.quality.leaves(), 0.0);
            for (i, (p, age, hard)) in f.rings.iter().take(4).enumerate() {
                u.rings[i] = Vec4::new(p.x, p.z, *age, *hard);
            }
            if let Some(s) = (v.shadow >= 0).then(|| sun_sets[v.shadow as usize / 4].as_ref().unwrap()) {
                u.casc = s.1;
                u.splits = s.2;
                u.texel = s.3;
            }
            let mut zs: Vec<&Zone> = a.zones.iter().collect();
            zs.sort_by(|p, q| {
                let d = |z: &Zone| (z.local(cam.p).abs() - z.half).max(Vec3::ZERO).length();
                d(p).total_cmp(&d(q))
            });
            zs.truncate(8);
            // Drawn in the order they were written, so later ones nest inside.
            zs.sort_by_key(|z| (*z as *const Zone) as usize);
            for (i, z) in zs.iter().enumerate() {
                u.zones[i] = ZoneU {
                    c: z.center.extend(0.0),
                    h: z.half.extend(z.soft),
                    p: Vec4::new(z.sky, z.yaw.sin(), z.yaw.cos(), 0.0),
                    fill: z.fill.extend(0.0),
                };
            }
            let first_light = lights.len();
            let mut push = |l: LightU| {
                if lights.len() < MAX_LIGHTS && sees(&v.planes, l.pos.truncate() - l.pos.w, l.pos.truncate() + l.pos.w) {
                    lights.push(l);
                }
            };
            for (i, l) in f.lights.iter().enumerate() {
                if l.area == v.area {
                    push(LightU { pos: l.pos.extend(l.radius), col: l.color.extend(cube_of(i)), gate: Vec4::new(-1.0, 0.0, breadth(l.color), l.shade as u8 as f32) });
                }
            }
            // Light that comes in from the places beyond.
            let mut ng = 0;
            // The nearest of them, where there are more doors than there is room for.
            let mut gates: Vec<(usize, &Portal)> = a.portals.iter().enumerate().filter(|(_, p)| p.to_area != usize::MAX).collect();
            gates.sort_by(|(_, p), (_, q)| p.pose.p.distance(cam.p).total_cmp(&q.pose.p.distance(cam.p)));
            for (pi, p) in gates {
                // A shut door keeps light in, except on the side it is seen from.
                let entered = v.clip.truncate() != Vec3::ZERO && (p.pose.p.dot(v.clip.truncate()) + v.clip.w).abs() < 0.01;
                let shut = f.shut.contains(&(v.area, pi)) || f.shut.contains(&(p.to_area, p.to_portal));
                if shut && !entered {
                    continue;
                }
                if ng >= 4 || p.pose.p.distance(cam.p) > 90.0 {
                    continue;
                }
                let (o, oe) = (&w.areas[p.to_area], f.env(p.to_area));
                let back = o.portals[p.to_portal].xf;
                let suns = &gw.areas[p.to_area].gate_sun[p.to_portal];
                let (lit, down) = suns[f.hour(p.to_area).map_or(0, |h| (h * suns.len() as f32 / 24.0) as usize % suns.len())];
                let g = GateU {
                    r: (p.pose.q * Vec3::X).extend(p.w * 0.5),
                    u: (p.pose.q * Vec3::Y).extend(p.h),
                    n: p.normal().extend(if p.rise > 0.9 { p.spring } else { 0.0 }),
                    o: p.pose.p.extend(p.w * 0.25 * (1.0 + p.rise * p.rise)),
                    sun_dir: back.dir(oe.sun_dir).extend((p.to_area == v.area) as u8 as f32),
                    sun_col: (oe.sun * lit).extend(if lit > 0.0 { down + 0.3 } else { 0.0 }),
                };
                // Rays towards the far sun leave through the front of the door
                // from this side's floor: flip the test plane to match.
                u.gates[ng] = g;
                for (i, l) in f.lights.iter().enumerate() {
                    if l.area == p.to_area && o.portals[p.to_portal].pose.p.distance(l.pos) < l.radius + p.w {
                        let _ = i;
                        push(LightU { pos: back.point(l.pos).extend(l.radius), col: l.color.extend(-1.0), gate: Vec4::new(ng as f32, 0.0, breadth(l.color), l.shade as u8 as f32) });
                    }
                }
                let sky = (oe.ambient_up * 0.7 + oe.ambient_down * 0.3) * if o.open_sky || oe.sky { 1.0 } else { 0.6 };
                let mid = p.pose.point(Vec3::new(0.0, p.h * 0.55, -0.35));
                // A place joined to itself already has all of its own light.
                if !shut && p.to_area != v.area {
                    push(LightU { pos: mid.extend(9.0), col: (sky * p.w * p.h * 0.32).extend(-1.0), gate: Vec4::new(ng as f32, 1.0, 0.0, 0.0) });
                }
                ng += 1;
            }
            let count = lights.len() - first_light;
            v.lights = (first_light as u32, count as u32);

            // Sort lights into a grid of cells in front of the eye.
            let first_cell = clusters.len();
            let mut grid: Vec<Vec<u8>> = vec![vec![]; CX * CY * CZ];
            for (li, l) in lights[first_light..].iter().take(255).enumerate() {
                let q = cam.q.inverse() * (l.pos.truncate() - cam.p);
                let r = l.pos.w;
                let (z0, z1) = ((-q.z - r).max(0.05), -q.z + r);
                if z1 < 0.05 {
                    continue;
                }
                let zi = |z: f32| (((z.max(0.25) * 4.0).log2() * 2.4).clamp(0.0, CZ as f32 - 1.0)) as usize;
                let span = |c: f32, t: f32, n: usize| {
                    let lo = ((c - r) / z0).min((c - r) / z1) / t;
                    let hi = ((c + r) / z0).max((c + r) / z1) / t;
                    let f = |v: f32| ((v * 0.5 + 0.5) * n as f32).clamp(0.0, n as f32 - 1.0) as usize;
                    (f(lo), f(hi), lo < 1.0 && hi > -1.0)
                };
                let (x0, x1, okx) = span(q.x, tx, CX);
                let (y0, y1, oky) = span(-q.y, ty, CY);
                if !okx || !oky {
                    continue;
                }
                for z in zi(z0)..=zi(z1) {
                    for y in y0..=y1 {
                        for x in x0..=x1 {
                            let c = &mut grid[(z * CY + y) * CX + x];
                            if c.len() < 48 {
                                c.push(li as u8);
                            }
                        }
                    }
                }
            }
            clusters.resize(first_cell + CX * CY * CZ, 0);
            // Neighbours are mostly lit by the same lamps, so they share a list. Every
            // view still to come keeps room for its own grid.
            let room = MAX_INDEX - (many - vi - 1) * CX * CY * CZ;
            let mut same: (usize, u32) = (usize::MAX, 0);
            for (i, c) in grid.iter().enumerate() {
                if same.0 == usize::MAX || grid[same.0] != *c {
                    if clusters.len() + c.len() > room {
                        // Rather a neighbour's lamps than none.
                        clusters[first_cell + i] = same.1;
                        continue;
                    }
                    same = (i, (clusters.len() as u32) << 8 | c.len() as u32);
                    clusters.extend(c.iter().map(|&b| b as u32));
                }
                clusters[first_cell + i] = same.1;
            }
            u.counts = [zs.len() as u32, ng as u32, first_light as u32, first_cell as u32];
            u.prev = prev;
            u.prev_t = prev_t.truncate().extend((self.quality.beams > 0) as u8 as f32);
            let pr = self.probes.as_ref().unwrap();
            u.probes = pr.table(v.area);
            // Only glass between here and the sun matters.
            let panes: Vec<&Pane> = a.panes.iter().filter(|g| (g.pose.q * Vec3::Z).dot(e.sun_dir).abs() > 0.05).take(4).collect();
            u.probe_n = pr.size.extend(panes.len() as f32);
            for (k, g) in panes.iter().enumerate() {
                u.panes[k] = [g.pose.p.extend(0.0), (g.pose.q * Vec3::X).extend(g.half.x), (g.pose.q * Vec3::Y).extend(g.half.y)];
            }
            u.pulse = Vec4::new(0.0, 0.0, 0.0, -1.0);
            if let Some((_, p, r, k)) = f.pulse.filter(|p| p.0 == v.area) {
                u.pulse = p.extend(r);
                u.pulse_c = Vec4::new(0.30, 0.62, 0.46, 0.0) * k;
            }
            u.screen = Vec4::new(t.w as f32, t.h as f32, if vi == 0 { 0.0 } else { self.quality.beams as f32 }, self.quality.shadow as f32);

            // Glows, back to front.
            let first_fx = fx.len();
            for (area, p, k) in &f.fx {
                if *area != v.area {
                    continue;
                }
                fx.push(match *k {
                    Fx::Flame { size, big, seed, bright } => FxU { a: p.extend(size), b: Vec4::new(1.0, 1.0, 1.0, seed), c: Vec4::new(0.0, bright, big, 0.0) },
                    Fx::Glow { size, color, floor } => FxU { a: p.extend(size), b: color.extend(0.0), c: Vec4::new(1.0, floor.unwrap_or(0.0), if floor.is_some() { 1.0 } else { 0.0 }, 0.0) },
                    Fx::Beam { to, width, color } => FxU { a: p.extend(width), b: color.extend(p.x * 0.37 + p.z), c: Vec4::new(5.0, to.x, to.y, to.z) },
                    Fx::Ember { size } => FxU { a: p.extend(size), b: Vec4::ONE, c: Vec4::new(2.0, 0.0, 0.0, 0.0) },
                });
            }
            for vl in &a.veils {
                fx.push(FxU {
                    a: vl.center.extend(vl.size.x),
                    b: Vec4::new(vl.density, vl.round.y, vl.round.z, vl.seed),
                    c: Vec4::new(3.0, vl.size.y, vl.round.x, vl.yaw),
                });
            }
            fx[first_fx..].sort_by(|p, q| q.a.truncate().distance_squared(cam.p).total_cmp(&p.a.truncate().distance_squared(cam.p)));
            fx.truncate(2048);
            v.fx = (first_fx as u32, fx.len() as u32);
            v.sung.0 = sung.len() as u32;
            for &(_, i, k) in f.sung.iter().filter(|s| s.0 == v.area) {
                if let Some((_, vs)) = gw.areas[v.area].sung.iter().find(|s| s.0 == i) {
                    if sung.len() + vs.len() <= 6 * 1024 {
                        sung.extend(vs.iter().map(|v| SignV { ink: v.ink.map(|c| c * k), ..*v }));
                    }
                }
            }
            v.sung.1 = sung.len() as u32;
            for &(_, i, at) in f.told.iter().filter(|s| s.0 == v.area) {
                if let Some((_, vs)) = gw.areas[v.area].sung.iter().find(|s| s.0 == i) {
                    if sung.len() + vs.len() <= 6 * 1024 {
                        sung.extend(vs.iter().map(|q| SignV { pos: at.point(q.pos.into()).into(), ..*q }));
                    }
                }
            }
            v.told = (v.sung.1, sung.len() as u32);
            slots.push(u);
        }
        self.stats.views = views.len() as u32;
        self.stats.lights = lights.len() as u32;
        self.gpu.fill(&self.light_buf, bytemuck::cast_slice(&lights));
        self.gpu.fill(&self.cluster_buf, bytemuck::cast_slice(&clusters));
        self.gpu.fill(&self.sung_buf, bytemuck::cast_slice(&sung));
        self.gpu.fill(&self.fx_buf, bytemuck::cast_slice(&fx));

        // Shadow views share the same table of settings.
        let mut shadow_jobs: Vec<ShadowJob> = vec![];
        let layer = |t: &Texture, n: usize| {
            t.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2), base_array_layer: n as u32, array_layer_count: Some(1), ..Default::default() })
        };
        if self.still_map.is_none() && stale.iter().flatten().any(|s| matches!(s, Fresh::Movers(_))) {
            let n = self.quality.shadow;
            self.still_map = Some(self.gpu.target("sun shadows of what stays put", n, n, 6, 1, TextureFormat::Depth32Float, TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC));
        }
        for (si, set) in sun_sets.iter().enumerate() {
            let Some((area, m, _, _)) = set else { continue };
            for (k, vp) in m.iter().enumerate() {
                if stale[si][k] == Fresh::No {
                    continue;
                }
                let mut u = slots[views.iter().position(|v| v.shadow == si as i32 * 4).unwrap()];
                u.vp = *vp;
                // The wider the slice, the less there is to be seen of any one leaf.
                let share = SHADING[k];
                (u.deep.z, u.deep.w) = (share, 1.0);
                let view = layer(&self.sun_map, si * 4 + k);
                let job = |view, part| ShadowJob { slot: slots.len(), view, area: *area, planes: box_planes(vp), ball: Vec4::new(0.0, 0.0, 0.0, 1e9), sun: true, part, share };
                // Only the two near ones follow what the wind does.
                let sways = k < 2 && f.env(*area).wind > 0.0;
                match (stale[si][k], &self.still_map) {
                    (Fresh::Movers(first), Some(still)) => {
                        if first {
                            shadow_jobs.push(job(layer(still, si * 3 + k), Part::Still { sways }));
                        }
                        shadow_jobs.push(job(view, Part::Moving { sways, from: (si * 3 + k) as u32, to: (si * 4 + k) as u32 }));
                    }
                    _ => shadow_jobs.push(job(view, Part::Whole)),
                }
                slots.push(u);
            }
        }
        for (ci, li) in pages.iter().enumerate() {
            let Some(l) = li.map(|i| &f.lights[i]) else { continue };
            for (fi, (d, up)) in SIDES.into_iter().enumerate().filter(|s| redraw[ci][s.0]) {
                let p = cube_face(l.pos, d, up, 0.03, l.radius);
                let mut u = slots[views.iter().position(|v| v.area == l.area).unwrap()];
                u.vp = p;
                let share = SHADING[1];
                (u.deep.z, u.deep.w) = (share, 1.0);
                let view = self.point_map.create_view(&TextureViewDescriptor {
                    dimension: Some(TextureViewDimension::D2),
                    base_array_layer: (ci * 6 + fi) as u32,
                    array_layer_count: Some(1),
                    ..Default::default()
                });
                shadow_jobs.push(ShadowJob { slot: slots.len(), view, area: l.area, planes: side_planes(&p), ball: l.pos.extend(l.radius), sun: false, part: Part::Whole, share });
                slots.push(u);
            }
        }
        assert!(slots.len() <= SLOTS, "too many views in one frame");
        let mut raw = vec![0u8; slots.len() * SLOT as usize];
        for (i, s) in slots.iter().enumerate() {
            raw[i * SLOT as usize..][..size_of::<ViewU>()].copy_from_slice(bytemuck::bytes_of(s));
        }
        self.gpu.fill(&self.view_buf, &raw);
        let (bind, bind_null) = self.bind.as_ref().unwrap();

        let mut st = self.stats;
        for ShadowJob { slot, view, area, planes, ball, sun, part, share } in &shadow_jobs {
            let mut load = LoadOp::Clear(1.0);
            if let (Part::Moving { from, to, .. }, Some(still)) = (part, &self.still_map) {
                let at = |texture, z| TexelCopyTextureInfo { texture, mip_level: 0, origin: Origin3d { x: 0, y: 0, z }, aspect: TextureAspect::All };
                let n = self.quality.shadow;
                enc.copy_texture_to_texture(at(still, *from), at(&self.sun_map, *to), Extent3d { width: n, height: n, depth_or_array_layers: 1 });
                st.shadow_copies += 1;
                load = LoadOp::Load;
            }
            let mut p = enc.begin_render_pass(&RenderPassDescriptor {
                label: Some("shadow"),
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view,
                    depth_ops: Some(Operations { load, store: StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            p.set_pipeline(&self.shadow_pipe);
            p.set_bind_group(0, bind_null, &[*slot as u32 * SLOT as u32]);
            let ga = &gw.areas[*area];
            p.set_vertex_buffer(0, ga.vb.slice(..));
            p.set_vertex_buffer(1, self.inst_buf.slice(..));
            p.set_index_buffer(ga.ib.slice(..), IndexFormat::Uint32);
            let mut run: Option<(u32, u32)> = None;
            for c in &ga.chunks {
                let near = ball.truncate().clamp(c.lo, c.hi).distance(ball.truncate()) < ball.w;
                let turn = match part {
                    Part::Whole => true,
                    Part::Still { sways } => !(*sways && c.sways),
                    Part::Moving { sways, .. } => *sways && c.sways,
                };
                let vis = c.casts && turn && near && sees(planes, c.lo, c.hi);
                if vis {
                    st.shadow_tris += c.count as u64 / 3;
                }
                match (&mut run, vis) {
                    (Some(r), true) if r.1 == c.first => r.1 += c.count,
                    (r, _) => {
                        if let Some((a, b)) = r.take() {
                            p.draw_indexed(a..b, 0, 0..1);
                            st.shadow_draws += 1;
                        }
                        if vis {
                            *r = Some((c.first, c.first + c.count));
                        }
                    }
                }
            }
            if let Some((a, b)) = run {
                p.draw_indexed(a..b, 0, 0..1);
                st.shadow_draws += 1;
            }
            if let Some((vb, ib, n)) = ga.lids.as_ref().filter(|_| *sun && !matches!(part, Part::Moving { .. })) {
                p.set_vertex_buffer(0, vb.slice(..));
                p.set_index_buffer(ib.slice(..), IndexFormat::Uint32);
                p.draw_indexed(0..*n, 0, 0..1);
            }
            if !matches!(part, Part::Moving { .. }) && !ga.groves.is_empty() {
                let near = |lo: Vec3, hi: Vec3| ball.truncate().clamp(lo, hi).distance(ball.truncate()) < ball.w && sees(planes, lo, hi);
                for g in &ga.groves {
                    let Some([_, m]) = g.wood else { continue };
                    let gm = &gw.meshes[m];
                    p.set_vertex_buffer(0, gm.vb.slice(..));
                    p.set_vertex_buffer(1, g.inst[0].slice(..));
                    p.set_index_buffer(gm.ib.slice(..), IndexFormat::Uint32);
                    for (i, _) in g.at.iter().enumerate().filter(|(_, (_, lo, hi))| near(*lo, *hi)) {
                        p.draw_indexed(0..gm.count, 0, i as u32..i as u32 + 1);
                        st.shadow_draws += 1;
                        st.shadow_tris += gm.count as u64 / 3;
                    }
                }
                p.set_pipeline(&self.leaf_shadow_pipe);
                p.set_index_buffer(gw.quads.slice(..), IndexFormat::Uint32);
                for g in &ga.groves {
                    p.set_vertex_buffer(1, g.inst[1].slice(..));
                    let n = (g.leaves.1 as f32 * (share * 1.25).min(1.0)).ceil() as u32;
                    for (i, _) in g.at.iter().enumerate().filter(|(_, (_, lo, hi))| near(*lo, *hi)) {
                        p.draw_indexed(0..n * 6, g.leaves.0 as i32 * 4, i as u32..i as u32 + 1);
                        st.shadow_draws += 1;
                        st.shadow_tris += n as u64 * 2;
                    }
                }
                p.set_pipeline(&self.shadow_pipe);
            }
            p.set_vertex_buffer(1, self.inst_buf.slice(..));
            for (i, Thing { area: ar, iso, mesh, burn, cast }) in movers.iter().enumerate() {
                let gm = &gw.meshes[cast.unwrap_or(*mesh)];
                let turn = match part {
                    Part::Whole => true,
                    Part::Still { .. } => cast.is_some(),
                    Part::Moving { .. } => cast.is_none(),
                };
                if ar == area && gm.casts && burn.is_none() && turn && sees(planes, iso.p - gm.radius, iso.p + gm.radius) {
                    p.set_vertex_buffer(0, gm.vb.slice(..));
                    p.set_index_buffer(gm.ib.slice(..), IndexFormat::Uint32);
                    p.draw_indexed(0..gm.count, 0, i as u32 + 1..i as u32 + 2);
                    st.shadow_draws += 1;
                    st.shadow_tris += gm.count as u64 / 3;
                }
            }
        }

        if let Some(c) = &self.clock {
            c.mark(enc, 1);
        }
        {
            let (view, resolve, store) = match &t.color {
                Some(c) => (c, Some(&t.resolve), StoreOp::Discard),
                None => (&t.resolve, None, StoreOp::Store),
            };
            let mut p = enc.begin_render_pass(&RenderPassDescriptor {
                label: Some("world"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: resolve,
                    ops: Operations { load: LoadOp::Clear(Color::BLACK), store },
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &t.depth,
                    depth_ops: Some(Operations { load: LoadOp::Clear(0.0), store: StoreOp::Store }),
                    stencil_ops: Some(Operations { load: LoadOp::Clear(0), store: StoreOp::Discard }),
                }),
                ..Default::default()
            });
            let cx = Draw { r: self, gw, f, movers: &movers, views: &views, bind };
            cx.view(&mut p, 0, &mut st);
        }
        self.stats = st;
    }

    fn post_passes(&self, enc: &mut CommandEncoder, out: &TextureView, w: u32, h: u32, f: &Frame) {
        let t = self.targets.as_ref().unwrap();
        let ty = (f.cam.fov * 0.5).tan();
        let tx = ty * t.w as f32 / t.h as f32;
        let proj = Vec4::new(tx, ty, NEAR, f.time);
        let look = Vec4::new(f.exposure, 0.085, if self.quality.ao { 1.0 } else { 0.0 }, 0.42);
        let e = f.env(f.cam.area);
        let shafts = self.quality.beams > 0 && e.shafts > 0.0 && e.sun != Vec3::ZERO;
        let misc = Vec4::new(f.fade, 0.0, shafts as u32 as f32, self.quality.beams as f32);
        let mut us: Vec<PostU> = vec![];
        let size = |a: u32, b: u32, c: u32, d: u32| Vec4::new(1.0 / a as f32, 1.0 / b as f32, 1.0 / c as f32, 1.0 / d as f32);
        us.push(PostU { proj, size: Vec4::new(t.w as f32, t.h as f32, t.ao_size.0 as f32, t.ao_size.1 as f32), look, misc });
        let n = t.bloom.len();
        us.push(PostU { proj, size: size(t.w, t.h, 1, 1), look, misc });
        for i in 1..n {
            us.push(PostU { proj, size: size(t.bloom[i - 1].1, t.bloom[i - 1].2, 1, 1), look, misc });
        }
        for i in (0..n - 1).rev() {
            us.push(PostU { proj, size: size(t.bloom[i + 1].1, t.bloom[i + 1].2, 1, 1), look, misc });
        }
        us.push(PostU { proj, size: size(t.w, t.h, w, h), look, misc });
        let (end, last_at) = (us.len() - 1, us.len());
        for l in &t.last[..t.last.len() - 1] {
            us.push(PostU { proj, size: size(l.1, l.2, 1, 1), look, misc });
        }
        let mut raw = vec![0u8; us.len() * 256];
        for (i, u) in us.iter().enumerate() {
            raw[i * 256..][..size_of::<PostU>()].copy_from_slice(bytemuck::bytes_of(u));
        }
        self.gpu.fill(&self.post_buf, &raw);
        let ub = || BindingResource::Buffer(BufferBinding { buffer: &self.post_buf, offset: 0, size: std::num::NonZeroU64::new(size_of::<PostU>() as u64) });
        let bg4 = |src: &TextureView, a: &TextureView, b: &TextureView, c: &TextureView| {
            self.gpu.device.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout: &self.post_layout,
                entries: &[
                    BindGroupEntry { binding: 0, resource: ub() },
                    BindGroupEntry { binding: 1, resource: BindingResource::TextureView(src) },
                    BindGroupEntry { binding: 2, resource: BindingResource::Sampler(&self.samp_clamp) },
                    BindGroupEntry { binding: 3, resource: BindingResource::TextureView(a) },
                    BindGroupEntry { binding: 4, resource: BindingResource::TextureView(b) },
                    BindGroupEntry { binding: 5, resource: BindingResource::TextureView(c) },
                ],
            })
        };
        let bg = |src: &TextureView, a: &TextureView, b: &TextureView| bg4(src, a, b, &self.noise);
        let look_deep = |what| {
            self.gpu.device.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout: &self.ao_layout,
                entries: &[BindGroupEntry { binding: 0, resource: ub() }, BindGroupEntry { binding: 1, resource: BindingResource::TextureView(what) }],
            })
        };
        if shafts {
            let g = look_deep(&t.depth_read);
            let mut p = enc.begin_render_pass(&RenderPassDescriptor {
                label: Some("beams"),
                color_attachments: &[Some(RenderPassColorAttachment { view: &t.beams[0], depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Clear(Color::BLACK), store: StoreOp::Store } })],
                ..Default::default()
            });
            p.set_pipeline(&self.pipes.beams);
            p.set_bind_group(0, &self.bind.as_ref().unwrap().0, &[0]);
            p.set_bind_group(1, &g, &[0]);
            p.draw(0..3, 0..1);
        }
        let mut pass = |to: &TextureView, load: LoadOp<Color>, pipe: &RenderPipeline, g: &BindGroup, slot: usize| {
            let mut p = enc.begin_render_pass(&RenderPassDescriptor {
                label: Some("post"),
                color_attachments: &[Some(RenderPassColorAttachment { view: to, depth_slice: None, resolve_target: None, ops: Operations { load, store: StoreOp::Store } })],
                ..Default::default()
            });
            p.set_pipeline(pipe);
            p.set_bind_group(0, g, &[slot as u32 * 256]);
            p.draw(0..3, 0..1);
        };
        let clear = LoadOp::Clear(Color::WHITE);
        let g = look_deep(&t.depth_read);
        if self.quality.ao {
            pass(&t.ao, clear, &self.pipes.ao, &g, 0);
            if self.quality.mirrors {
                pass(&t.last_deep, clear, &self.pipes.deep, &g, 0);
            }
        }
        let nz = &self.noise;
        if self.quality.mirrors {
            pass(&t.last[0].0, clear, &self.post_pipes[1], &bg(&t.resolve, nz, nz), 1);
            for i in 1..t.last.len() {
                pass(&t.last[i].0, clear, &self.post_pipes[1], &bg(&t.last[i - 1].0, nz, nz), last_at + i - 1);
            }
        }
        pass(&t.bloom[0].0, clear, &self.post_pipes[0], &bg(&t.resolve, nz, nz), 1);
        for i in 1..n {
            pass(&t.bloom[i].0, clear, &self.post_pipes[1], &bg(&t.bloom[i - 1].0, nz, nz), 1 + i);
        }
        for (k, i) in (0..n - 1).rev().enumerate() {
            pass(&t.bloom[i].0, LoadOp::Load, &self.post_pipes[2], &bg(&t.bloom[i + 1].0, nz, nz), 1 + n + k);
        }
        if shafts {
            pass(&t.beams[1], clear, &self.post_pipes[4], &bg(&t.beams[0], nz, nz), 0);
        }
        let ao = if self.quality.ao { &t.ao } else { nz };
        pass(out, clear, &self.post_pipes[3], &bg4(&t.resolve, ao, &t.bloom[0].0, &t.beams[1]), end);
    }

    fn ui_pass(&mut self, enc: &mut CommandEncoder, out: &TextureView, w: u32, h: u32, clear: bool) {
        if self.ui.atlas.dirty {
            write_r8(&self.gpu.queue, &self.ui_tex, 0, self.ui.atlas.n as u32, &self.ui.atlas.px);
            self.ui.atlas.dirty = false;
        }
        let n = self.ui.verts.len().min(65536 / 6 * 6);
        self.gpu.fill(&self.ui_buf, bytemuck::cast_slice(&self.ui.verts[..n]));
        self.gpu.fill(&self.ui_size, bytemuck::cast_slice(&[w as f32, h as f32, 0.0, 0.0]));
        let g = self.gpu.device.create_bind_group(&BindGroupDescriptor {
            label: Some("ui"),
            layout: &self.ui_layout,
            entries: &[
                BindGroupEntry { binding: 0, resource: self.ui_size.as_entire_binding() },
                BindGroupEntry { binding: 1, resource: BindingResource::TextureView(&self.ui_tex.create_view(&Default::default())) },
                BindGroupEntry { binding: 2, resource: BindingResource::Sampler(&self.samp_clamp) },
            ],
        });
        let load = if clear { LoadOp::Clear(Color { r: 0.004, g: 0.004, b: 0.005, a: 1.0 }) } else { LoadOp::Load };
        let mut p = enc.begin_render_pass(&RenderPassDescriptor {
            label: Some("ui"),
            color_attachments: &[Some(RenderPassColorAttachment { view: out, depth_slice: None, resolve_target: None, ops: Operations { load, store: StoreOp::Store } })],
            ..Default::default()
        });
        if n > 0 {
            p.set_pipeline(&self.ui_pipe);
            p.set_bind_group(0, &g, &[]);
            p.set_vertex_buffer(0, self.ui_buf.slice(..));
            p.draw(0..n as u32, 0..1);
        }
    }

    /// Draw a frame straight to pixels, with no window anywhere.
    pub fn snapshot(&mut self, w: u32, h: u32, frame: Option<&Frame>) -> Vec<u8> {
        let t = self.gpu.target("snapshot", w, h, 1, 1, self.out, TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC);
        let was = std::mem::replace(&mut self.careful, true);
        self.render(&t.create_view(&Default::default()), w, h, frame);
        self.careful = was;
        let row = (w * 4).next_multiple_of(256);
        let b = self.gpu.device.create_buffer(&BufferDescriptor {
            label: Some("read back"),
            size: (row * h) as u64,
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut e = self.gpu.device.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(
            t.as_image_copy(),
            TexelCopyBufferInfo { buffer: &b, layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(h) } },
            Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        self.gpu.queue.submit([e.finish()]);
        b.map_async(MapMode::Read, .., |r| r.expect("the picture can be read back"));
        self.gpu.device.poll(PollType::Wait { submission_index: None, timeout: None }).expect("the graphics card finishes");
        let m = b.get_mapped_range(..).expect("the picture is mapped");
        let mut px = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            px.extend_from_slice(&m[(y * row) as usize..][..(w * 4) as usize]);
        }
        if matches!(self.out, TextureFormat::Bgra8UnormSrgb | TextureFormat::Bgra8Unorm) {
            px.chunks_exact_mut(4).for_each(|p| p.swap(0, 2));
        }
        px.chunks_exact_mut(4).for_each(|p| p[3] = 255);
        px
    }
}

struct Draw<'a> {
    r: &'a Renderer,
    gw: &'a GpuWorld,
    f: &'a Frame<'a>,
    /// Whatever can move and is somewhere in sight, in the order of its numbers.
    movers: &'a [&'a Thing],
    views: &'a [View],
    bind: &'a BindGroup,
}

impl Draw<'_> {
    fn view(&self, p: &mut RenderPass<'_>, i: usize, st: &mut Stats) {
        let v = &self.views[i];
        let ga = &self.gw.areas[v.area];
        let pipes = &self.r.pipes;
        let slot = i as u32 * SLOT as u32;
        let beyond = v.level > 0;
        p.set_scissor_rect(v.scissor[0], v.scissor[1], v.scissor[2], v.scissor[3]);
        p.set_stencil_reference(v.level);
        p.set_bind_group(0, self.bind, &[slot]);
        p.set_vertex_buffer(1, self.r.inst_buf.slice(..));
        // Whether all of a box is on the far side of the doorway.
        let past = |lo: Vec3, hi: Vec3| {
            let n = v.clip.truncate();
            n.dot(Vec3::select(n.cmpge(Vec3::ZERO), lo, hi)) + v.clip.w > 0.0
        };
        let mut order: Vec<(f32, &Chunk)> = ga
            .chunks
            .iter()
            .filter(|c| sees(&v.planes, c.lo, c.hi))
            .map(|c| (if c.far { 1e9 } else { 0.0 } + v.cam.p.clamp(c.lo, c.hi).distance(v.cam.p), c))
            .collect();
        order.sort_by(|a, b| a.1.water.cmp(&b.1.water).then(a.0.total_cmp(&b.0)));
        let things = |p: &mut RenderPass<'_>, st: &mut Stats, on_fire: bool, of: fn(&GpuMesh) -> std::ops::Range<u32>| {
            for (k, Thing { area: ar, iso, mesh, burn, .. }) in self.movers.iter().enumerate() {
                let gm = &self.gw.meshes[*mesh];
                let part = of(gm);
                if *ar == v.area && burn.is_some() == on_fire && !part.is_empty() && sees(&v.planes, iso.p - gm.radius, iso.p + gm.radius) {
                    p.set_vertex_buffer(0, gm.vb.slice(..));
                    p.set_index_buffer(gm.ib.slice(..), IndexFormat::Uint32);
                    p.draw_indexed(part.clone(), 0, k as u32 + 1..k as u32 + 2);
                    st.draws += 1;
                    st.tris += part.len() as u64 / 3;
                }
            }
        };
        let fish = |p: &mut RenderPass<'_>, st: &mut Stats| {
            let mut at = 1 + self.movers.len() as u32;
            for s in &self.f.shoals {
                let (from, n) = (at, s.fish.len() as u32);
                at += n;
                if s.area != v.area || n == 0 || at as usize > INSTANCES || !sees(&v.planes, s.lo, s.hi) {
                    continue;
                }
                let gm = &self.gw.meshes[s.mesh];
                p.set_vertex_buffer(0, gm.vb.slice(..));
                p.set_index_buffer(gm.ib.slice(..), IndexFormat::Uint32);
                p.draw_indexed(0..gm.count, 0, from..at);
                st.draws += 1;
                st.tris += (gm.count / 3 * n) as u64;
            }
        };
        let leaves = |p: &mut RenderPass<'_>, st: &mut Stats, dense: bool, green: bool, whole: &RenderPipeline, parted: &RenderPipeline| {
            let mut cut = beyond;
            p.set_pipeline(if beyond { parted } else { whole });
            for s in ga.scatter.iter().filter(|s| s.dense == dense && (dense || s.green == green)) {
                let range = s.copies.last().unwrap().3;
                let mut cells: Vec<_> = s.cells.iter().map(|c| (v.cam.p.clamp(c.2, c.3).distance(v.cam.p), c)).filter(|(d, c)| *d < range && sees(&v.planes, c.2, c.3)).collect();
                cells.sort_by(|a, b| a.0.total_cmp(&b.0));
                for (mesh, inst, from, to) in &s.copies {
                    let gm = &self.gw.meshes[*mesh];
                    p.set_vertex_buffer(0, gm.vb.slice(..));
                    p.set_vertex_buffer(1, inst.slice(..));
                    p.set_index_buffer(gm.ib.slice(..), IndexFormat::Uint32);
                    for (d, (first, n, lo, hi)) in &cells {
                        // The furthest of them may be far enough though the nearest is not.
                        if (*lo - v.cam.p).abs().max((*hi - v.cam.p).abs()).length() < *from || d >= to {
                            continue;
                        }
                        if beyond && cut == past(*lo, *hi) {
                            cut = !cut;
                            p.set_pipeline(if cut { parted } else { whole });
                        }
                        let n = ((*n as f32 * self.r.quality.grass).ceil() as u32).max(1);
                        p.draw_indexed(0..gm.count, 0, *first..*first + n);
                        st.draws += 1;
                        st.tris += (gm.count / 3 * n) as u64;
                    }
                }
            }
            p.set_vertex_buffer(1, self.r.inst_buf.slice(..));
        };
        // Wood is like anything else that is solid; leaves are not.
        let groves = |p: &mut RenderPass<'_>, st: &mut Stats, wood: bool, whole: &RenderPipeline, parted: &RenderPipeline| {
            let mut cut = beyond;
            p.set_pipeline(if beyond { parted } else { whole });
            if !wood {
                p.set_index_buffer(self.gw.quads.slice(..), IndexFormat::Uint32);
            }
            for g in ga.groves.iter().filter(|g| !wood || g.wood.is_some()) {
                let mut seen: Vec<(f32, u32, bool)> = vec![];
                for (i, (k, lo, hi)) in g.at.iter().enumerate() {
                    // None of it on this side of the doorway, all of it on the far side, or both.
                    if sees(&v.planes, *lo, *hi) && (!beyond || v.clip.truncate().dot(Vec3::select(v.clip.truncate().cmpge(Vec3::ZERO), *hi, *lo)) + v.clip.w > 0.0) {
                        seen.push((v.cam.p.clamp(*lo, *hi).distance(v.cam.p) / k, i as u32, beyond && !past(*lo, *hi)));
                    }
                }
                if seen.is_empty() {
                    continue;
                }
                seen.sort_by(|a, b| a.0.total_cmp(&b.0));
                p.set_vertex_buffer(1, g.inst[!wood as usize].slice(..));
                let mut laid = usize::MAX;
                for (d, i, parts) in seen {
                    if cut != parts {
                        cut = parts;
                        p.set_pipeline(if cut { parted } else { whole });
                    }
                    let n = if let (true, Some(w)) = (wood, g.wood) {
                        let m = w[(d > g.bare) as usize];
                        let gm = &self.gw.meshes[m];
                        if m != laid {
                            laid = m;
                            p.set_vertex_buffer(0, gm.vb.slice(..));
                            p.set_index_buffer(gm.ib.slice(..), IndexFormat::Uint32);
                        }
                        p.draw_indexed(0..gm.count, 0, i..i + 1);
                        gm.count
                    } else {
                        let n = g.left(d, self.r.quality.leaves()) * 6;
                        p.draw_indexed(0..n, g.leaves.0 as i32 * 4, i..i + 1);
                        n
                    };
                    st.draws += 1;
                    st.tris += n as u64 / 3;
                }
            }
            p.set_vertex_buffer(1, self.r.inst_buf.slice(..));
        };
        // Lighting a surface is dear and most of them are behind another, so
        // the shapes go down first and then only what shows is lit.
        for lit in [false, true] {
            let mut cut = beyond && !lit;
            p.set_pipeline(if lit { &pipes.opaque } else if cut { &pipes.shape_clip } else { &pipes.shape });
            groves(p, st, true, if lit { &pipes.opaque } else { &pipes.shape }, if lit { &pipes.opaque } else { &pipes.shape_clip });
            p.set_pipeline(if lit { &pipes.opaque } else if cut { &pipes.shape_clip } else { &pipes.shape });
            things(p, st, false, if lit { |m| 0..m.dry } else { |m| 0..m.count });
            fish(p, st);
            p.set_vertex_buffer(0, ga.vb.slice(..));
            p.set_index_buffer(ga.ib.slice(..), IndexFormat::Uint32);
            let mut wet = false;
            for (_, c) in &order {
                // Only what stands in the doorway itself needs cutting off at it.
                if beyond && !lit && cut == past(c.lo, c.hi) {
                    cut = !cut;
                    p.set_pipeline(if cut { &pipes.shape_clip } else { &pipes.shape });
                }
                // The water comes last.
                if lit && c.water && !wet {
                    wet = true;
                    p.set_pipeline(&pipes.water);
                }
                p.draw_indexed(c.first..c.first + c.count, 0, 0..1);
                st.draws += 1;
                st.tris += c.count as u64 / 3;
            }
            if lit {
                p.set_pipeline(&pipes.water);
                things(p, st, false, |m| m.dry..m.count);
                leaves(p, st, true, true, &pipes.fern_lit, &pipes.fern_lit);
                groves(p, st, false, &pipes.bough_lit, &pipes.bough_lit);
            } else {
                leaves(p, st, true, true, &pipes.fern, &pipes.fern_clip);
                groves(p, st, false, &pipes.bough, &pipes.bough_clip);
            }
        }
        p.set_pipeline(&pipes.burning);
        things(p, st, true, |m| 0..m.count);
        leaves(p, st, false, false, &pipes.leaf, &pipes.leaf_clip);
        leaves(p, st, false, true, &pipes.blade, &pipes.blade_clip);
        p.set_pipeline(&pipes.sky);
        p.draw(0..3, 0..1);
        st.draws += 1;

        for k in &v.kids {
            let kid = &self.views[*k];
            let verts = kid.gate.0..kid.gate.1;
            p.set_scissor_rect(kid.scissor[0], kid.scissor[1], kid.scissor[2], kid.scissor[3]);
            p.set_stencil_reference(v.level);
            p.set_bind_group(0, self.bind, &[slot]);
            p.set_vertex_buffer(0, self.r.gate_buf.slice(..));
            p.set_pipeline(if kid.brink { &pipes.brink } else { &pipes.open });
            p.draw(verts.clone(), 0..1);
            p.set_stencil_reference(v.level + 1);
            p.set_pipeline(&pipes.wipe);
            p.draw(0..3, 0..1);
            self.view(p, *k, st);
            p.set_scissor_rect(kid.scissor[0], kid.scissor[1], kid.scissor[2], kid.scissor[3]);
            p.set_stencil_reference(v.level + 1);
            p.set_bind_group(0, self.bind, &[slot]);
            p.set_vertex_buffer(0, self.r.gate_buf.slice(..));
            p.set_pipeline(&pipes.close);
            p.draw(verts, 0..1);
            st.draws += 3;
        }
        p.set_scissor_rect(v.scissor[0], v.scissor[1], v.scissor[2], v.scissor[3]);
        p.set_stencil_reference(v.level);
        p.set_bind_group(0, self.bind, &[slot]);
        if let Some((b, n)) = &ga.signs {
            p.set_pipeline(&pipes.sign);
            p.set_vertex_buffer(0, b.slice(..));
            p.draw(0..*n, 0..1);
            st.draws += 1;
        }
        if v.told.1 > v.told.0 {
            p.set_pipeline(&pipes.sign);
            p.set_vertex_buffer(0, self.r.sung_buf.slice(..));
            p.draw(v.told.0..v.told.1, 0..1);
            st.draws += 1;
        }
        if v.sung.1 > v.sung.0 {
            p.set_pipeline(&pipes.sung);
            p.set_vertex_buffer(0, self.r.sung_buf.slice(..));
            p.draw(v.sung.0..v.sung.1, 0..1);
            st.draws += 1;
        }
        if v.fx.1 > v.fx.0 {
            p.set_pipeline(&pipes.fx);
            p.set_vertex_buffer(0, self.r.fx_buf.slice(..));
            p.draw(0..6, v.fx.0..v.fx.1);
            st.draws += 1;
        }
        if self.f.env(v.area).motes > 0.0 && v.level < 2 {
            p.set_pipeline(&pipes.mote);
            p.draw(0..6, 0..420);
            st.draws += 1;
        }
    }
}

/// Lay a sign's lines out, centred. Calls back with each letter's pen position
/// in metres and the metres per pixel.
pub fn layout_sign(s: &Sign, fonts: &Fonts, mut put: impl FnMut(char, f32, f32, f32, f32)) -> (f32, f32) {
    let px = 64.0;
    let k = s.size / px;
    let lines: Vec<&str> = s.text.split('\n').collect();
    let lead = s.size * 1.18;
    let total = lead * lines.len() as f32;
    let mut widest = 0.0f32;
    for (i, l) in lines.iter().enumerate() {
        let w = fonts.width(Face::Bold, px, l) * k;
        widest = widest.max(w);
        let mut x = -w * 0.5;
        let y = total * 0.5 - lead * (i as f32 + 0.76);
        let mut prev = None;
        for c in l.chars() {
            if let Some(q) = prev {
                x += fonts.font(Face::Bold).horizontal_kern(q, c, px).unwrap_or(0.0) * k;
            }
            put(c, px, x, y, k);
            x += fonts.font(Face::Bold).metrics(c, px).advance_width * k;
            prev = Some(c);
        }
    }
    (widest, total)
}

fn write_r8(q: &Queue, t: &Texture, mip_level: u32, n: u32, px: &[u8]) {
    q.write_texture(
        TexelCopyTextureInfo { mip_level, ..t.as_image_copy() },
        px,
        TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(n), rows_per_image: Some(n) },
        Extent3d { width: n, height: n, depth_or_array_layers: 1 },
    );
}

fn frustum(cam: &Iso, tx: f32, ty: f32) -> Vec<Vec4> {
    [Vec3::new(1.0, 0.0, -tx), Vec3::new(-1.0, 0.0, -tx), Vec3::new(0.0, 1.0, -ty), Vec3::new(0.0, -1.0, -ty)]
        .into_iter()
        .map(|n| {
            let n = cam.q * n.normalize();
            n.extend(-n.dot(cam.p))
        })
        .collect()
}

fn sees(planes: &[Vec4], lo: Vec3, hi: Vec3) -> bool {
    planes.iter().all(|p| {
        let n = p.truncate();
        let v = Vec3::select(n.cmpge(Vec3::ZERO), hi, lo);
        n.dot(v) + p.w >= 0.0
    })
}

/// Planes of a clip box (0..1 deep), pointing inwards. The near one is left
/// out so that things between the lamp and the box still cast.
fn box_planes(m: &Mat4) -> Vec<Vec4> {
    let (r0, r1, r2, r3) = (m.row(0), m.row(1), m.row(2), m.row(3));
    vec![r3 + r0, r3 - r0, r3 + r1, r3 - r1, r3 - r2]
}

/// Moves the world so that the viewer sits at the origin with these axes.
fn axes(x: Vec3, y: Vec3, z: Vec3, eye: Vec3) -> Mat4 {
    Mat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), Vec4::W).transpose() * Mat4::from_translation(-eye)
}

/// One face of a lamp's shadow cube, in the left-handed way cube maps are read.
fn cube_face(eye: Vec3, d: Vec3, up: Vec3, near: f32, far: f32) -> Mat4 {
    let x = up.cross(d);
    let a = far / (far - near);
    let proj = Mat4::from_cols(Vec4::X, Vec4::Y, Vec4::new(0.0, 0.0, a, 1.0), Vec4::new(0.0, 0.0, -near * a, 0.0));
    proj * axes(x, d.cross(x), d, eye)
}

fn screen_box(cam: &Iso, tx: f32, ty: f32, c: &[Vec3; 4], w: u32, h: u32, within: [u32; 4]) -> [u32; 4] {
    let inv = cam.inv();
    let (mut lo, mut hi) = (Vec2::splat(2.0), Vec2::splat(-2.0));
    // As much of it as is in front of the eye.
    const NEAREST: f32 = 0.05;
    let q = c.map(|v| inv.point(v));
    let mut take = |q: Vec3| {
        let n = Vec2::new(q.x / (-q.z * tx), q.y / (-q.z * ty));
        lo = lo.min(n);
        hi = hi.max(n);
    };
    for i in 0..4 {
        let (a, b) = (q[i], q[(i + 1) % 4]);
        let (da, db) = (-a.z - NEAREST, -b.z - NEAREST);
        if da >= 0.0 {
            take(a);
        }
        if (da < 0.0) != (db < 0.0) {
            take(a + (b - a) * (da / (da - db)));
        }
    }
    if lo.x > hi.x {
        return [within[0], within[1], 0, 0];
    }
    let px = |v: f32, n: u32| ((v * 0.5 + 0.5) * n as f32).clamp(0.0, n as f32);
    let (x0, x1) = ((px(lo.x, w) - 1.0).max(within[0] as f32) as u32, (px(hi.x, w) + 2.0).min((within[0] + within[2]) as f32) as u32);
    let (y0, y1) = ((px(-hi.y, h) - 1.0).max(within[1] as f32) as u32, (px(-lo.y, h) + 2.0).min((within[1] + within[3]) as f32) as u32);
    [x0, y0, x1.saturating_sub(x0), y1.saturating_sub(y0)]
}

/// The sun's view of a ball of the world.
/// How much of a doorway the sun of its own place falls through, and how far
/// down in the next it gets.
fn sun_in(a: &Area, p: &Portal, next: Option<&Area>, e: &Env) -> (f32, f32) {
    if e.sun == Vec3::ZERO || p.normal().dot(e.sun_dir) <= 0.0 {
        return (0.0, 0.0);
    }
    let (mut lit, mut down) = (0, 0.0f32);
    for i in 0..5 {
        for j in 0..5 {
            let l = Vec3::new((i as f32 / 4.0 - 0.5) * p.w * 0.9, p.h * (0.05 + 0.9 * j as f32 / 4.0), 0.05);
            if a.bvh.ray(p.pose.point(l), e.sun_dir, 800.0, true).is_none() {
                lit += 1;
                // Followed on in, to the first thing it meets there.
                if let Some(o) = next {
                    let (from, way) = (p.xf.point(p.pose.point(l.with_z(-0.05))), p.xf.dir(-e.sun_dir));
                    let far = o.bvh.ray(from, way, 60.0, true).map_or(60.0, |h| h.0);
                    let sill = &o.portals[p.to_portal].pose;
                    down = down.max(-sill.inv().point(from + way * far).y);
                }
            }
        }
    }
    (lit as f32 / 25.0, down)
}

fn slice(c: Vec3, r: f32, sun: Vec3, res: u32) -> (Mat4, f32) {
    let up = if sun.y.abs() > 0.98 { Vec3::X } else { Vec3::Y };
    let side = (-sun).cross(up).normalize();
    let view = axes(side, side.cross(-sun), sun, Vec3::ZERO);
    let t = 2.0 * r / res as f32;
    let mut l = view.transform_point3(c);
    // Whole texels only, or shadow edges would crawl as you walk.
    l.x = (l.x / t).round() * t;
    l.y = (l.y / t).round() * t;
    let back = (r * 3.0).max(420.0);
    let proj = Mat4::from_cols(
        Vec4::new(1.0 / r, 0.0, 0.0, 0.0),
        Vec4::new(0.0, 1.0 / r, 0.0, 0.0),
        Vec4::new(0.0, 0.0, -1.0 / (back + r), 0.0),
        Vec4::new(-l.x / r, -l.y / r, (l.z + back) / (back + r), 1.0),
    );
    (proj * view, t)
}

/// Smallest ball round a slice of what the eye can see: it doesn't change size
/// as you turn, so shadow edges stay put.
fn ball_round(cam: &Iso, tx: f32, ty: f32, near: f32, far: f32) -> (Vec3, f32) {
    let k2 = tx * tx + ty * ty;
    let z = (0.5 * (near + far) * (1.0 + k2)).min(far);
    let r = ((far - z).powi(2) + far * far * k2).sqrt().max(((z - near).powi(2) + near * near * k2).sqrt());
    (cam.p + cam.q * Vec3::new(0.0, 0.0, -z), r)
}

/// Whether any of what one side of a lamp's shadow map covers may be in sight.
fn side_seen(eye: &[Vec4], lamp: Vec3, (d, up): (Vec3, Vec3), r: f32) -> bool {
    let x = up.cross(d);
    let far = [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)].map(|(a, b)| lamp + (d + x * a + up * b) * r);
    eye.iter().all(|p| far.iter().chain([&lamp]).any(|c| p.dot(c.extend(1.0)) >= 0.0))
}

/// What one side of a lamp's shadow map can see.
fn side_planes(m: &Mat4) -> Vec<Vec4> {
    let mut p = box_planes(m);
    p.truncate(5);
    p
}
