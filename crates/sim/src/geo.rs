//! Shape building. Every shape is described once here; what is drawn and what
//! is collided with are both read from the same triangles.

use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};

/// Materials. The number is also the layer in the renderer's texture arrays.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mat {
    Ashlar = 0,
    Carved = 1,
    Rubble = 2,
    Cobble = 3,
    Earth = 4,
    Grass = 5,
    Rock = 6,
    Wood = 7,
    Bark = 8,
    Bronze = 9,
    Gilt = 10,
    Iron = 11,
    Cloth = 12,
    Slate = 13,
    Plaster = 14,
    Paper = 15,
    Ash = 16,
    Wax = 17,
    Tile = 18,
    Marble = 19,
    /// Furniture: oak, close-grained and waxed.
    Panel = 20,
    Leather = 21,
    /// One whole carpet, laid once: its picture runs 0..1.
    Rug = 22,
    /// Carved mouldings, four runs of them one under another. See `Geo::frieze`.
    Frieze = 23,
    Brocade = 24,
    /// Leaded window, lit from behind.
    Glass = 25,
    /// A painted night, for ceilings.
    Firmament = 26,
    /// Sprigs, four to the sheet, cut out along their outlines. No mesh is made
    /// of these: they are for what grows in a grove, see `Leaf`.
    Leaves = 27,
    /// The same again, but whole boughs: lime, birch, oak and yew.
    Boughs = 28,
    /// Mown grass from straight above.
    Lawn = 29,
    /// Old garden brick.
    Brick = 30,
    /// The face of a clipped yew.
    Hedge = 31,
    /// Fallen beech leaves, a great many deep.
    Litter = 32,
    /// Grey and smooth, with lichen on it.
    Beech = 33,
    /// Sandstone in beds, upright.
    Cliff = 34,
    /// Unlit glow: colour is emitted as it stands.
    Glow = 35,
    /// Open ground. Tint is a recipe: red grass, green bare rock, blue paving;
    /// what is left over is earth.
    Ground = 36,
}

impl Mat {
    pub const COUNT: usize = 37;
    /// How many have a texture of their own.
    pub const LAYERS: usize = 35;
    pub fn from_u32(v: u32) -> Mat {
        assert!((v as usize) < Self::COUNT);
        // Safe: repr(u32), contiguous, range checked above.
        unsafe { std::mem::transmute(v) }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    /// xyz: normal. w: how far wind moves this vertex.
    pub normal: [i16; 4],
    pub uv: [f32; 2],
    /// rgb: tint. a: how open to the sky's light this point is.
    pub color: [u8; 4],
    pub mat: u32,
}

impl Vertex {
    pub fn p(&self) -> Vec3 {
        Vec3::from(self.pos)
    }
    pub fn n(&self) -> Vec3 {
        Vec3::new(self.normal[0] as f32, self.normal[1] as f32, self.normal[2] as f32) / 32767.0
    }
    /// How far the wind moves it.
    pub fn sway(&self) -> f32 {
        self.normal[3] as f32 / 32767.0
    }
}

/// Set in a vertex's material when its texture is laid on from three sides
/// instead of by its texture coordinates. Only for things that never move.
pub const FROM_SIDES: u32 = 0x100;
/// Added to a vertex's material: rubbed, never polished.
pub const DULL: u32 = 0x200;
/// Added to a vertex's material: lets light through, and so throws no shadow.
pub const CLEAR: u32 = 0x400;
/// Added to `Glow`: the underside of a sea.
pub const OVERHEAD: u32 = 0x800;
/// Added to a vertex's material: part of something that swims, nose along +x.
pub const SWIM: u32 = 0x1000;
/// Added to a vertex's material: blown glass, with the tint of what is in it.
/// One sees into it, though not what stands behind.
pub const BLOWN: u32 = 0x2000;
/// Added to `Glow`: the top of a pond, which hardly stirs and shows what stands
/// round it.
pub const STILL: u32 = 0x4000;

pub fn pack_n(n: Vec3, w: f32) -> [i16; 4] {
    let q = |v: f32| (v.clamp(-1.0, 1.0) * 32767.0) as i16;
    [q(n.x), q(n.y), q(n.z), q(w)]
}

#[derive(Clone, Default, Debug)]
pub struct Mesh {
    pub verts: Vec<Vertex>,
    pub idx: Vec<u32>,
}

impl Mesh {
    pub fn tris(&self) -> usize {
        self.idx.len() / 3
    }
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let mut lo = Vec3::splat(f32::MAX);
        let mut hi = Vec3::splat(f32::MIN);
        for v in &self.verts {
            lo = lo.min(v.p());
            hi = hi.max(v.p());
        }
        (lo, hi)
    }
}

/// One sprig or bough: a flat square with its picture on it, stalk at the
/// bottom, cut out along the outline. These are the only things in the game
/// drawn with holes in them. The card makes its four corners out of this.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Leaf {
    /// The foot of the stalk, and how long it is.
    pub at: [f32; 3],
    pub l: f32,
    /// xyz: which way it grows. w: how far the wind moves it.
    along: [i8; 4],
    /// xyz: which way its broad side looks. w: how far its end droops.
    face: [i8; 4],
    /// xyz: which way what it is part of faces, which is how it is lit.
    /// w: its picture, 0 to 3 a sprig and 4 to 7 a bough; less than 0 mirrored.
    n: [i8; 4],
    /// rgb: tint. a: how open to the sky's light.
    pub tint: [u8; 4],
}

impl Leaf {
    /// Pictures from here on are boughs and not sprigs.
    pub const BOUGH: usize = 4;
    fn dir(v: [i8; 4]) -> Vec3 {
        Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32) / 127.0
    }
    pub fn foot(&self) -> Vec3 {
        self.at.into()
    }
    pub fn tip(&self) -> Vec3 {
        self.foot() + Leaf::dir(self.along) * self.l
    }
    pub fn lit(&self) -> Vec3 {
        Leaf::dir(self.n)
    }
}

/// Sprigs and boughs being hung on something.
#[derive(Clone, Debug)]
pub struct Foliage {
    pub all: Vec<Leaf>,
    pub tint: [f32; 3],
    pub open: f32,
    pub sway: f32,
}

impl Default for Foliage {
    fn default() -> Foliage {
        Foliage { all: vec![], tint: [1.0; 3], open: 1.0, sway: 0.0 }
    }
}

impl Foliage {
    /// One `l` long standing out from `at` along `along`, its broad side to
    /// `face`, lit as if it were part of something facing `n`.
    #[allow(clippy::too_many_arguments)]
    pub fn hang(&mut self, at: Vec3, along: Vec3, face: Vec3, n: Vec3, l: f32, droop: f32, picture: usize) {
        let q = |v: Vec3, w: f32| [v.x, v.y, v.z, w].map(|v| (v.clamp(-1.0, 1.0) * 127.0).round() as i8);
        let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        let mut n = q(n.normalize_or(Vec3::Y), 0.0);
        // Every other one the other way round, so that there are twice as many.
        n[3] = if self.all.len() % 2 == 0 { picture as i8 + 1 } else { -(picture as i8) - 1 };
        self.all.push(Leaf {
            at: at.into(),
            l,
            along: q(along.normalize_or(Vec3::Y), self.sway),
            face: q(face.normalize_or(Vec3::Y), droop),
            n,
            tint: [b(self.tint[0]), b(self.tint[1]), b(self.tint[2]), b(self.open)],
        });
    }
}

pub fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
pub fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// One opening in a wall, in wall coordinates (x along, y up).
#[derive(Clone, Copy, Debug)]
pub struct Hole {
    pub x: f32,
    pub w: f32,
    pub sill: f32,
    /// Height where the arch begins.
    pub spring: f32,
    /// Arch height divided by half-width: 0 flat, 1 round, about 1.7 Gothic.
    pub rise: f32,
}

impl Hole {
    pub fn top(&self) -> f32 {
        self.spring + self.rise * self.w * 0.5
    }
}

/// Points along an arch from left springing to right springing, centred on x=0.
/// `rise` above 1 gives the pointed Gothic arch made of two arcs.
pub fn arch_points(w: f32, spring: f32, rise: f32, seg: usize) -> Vec<Vec2> {
    let h = w * 0.5;
    if rise <= 0.001 {
        return vec![v2(-h, spring), v2(h, spring)];
    }
    let top = rise * h;
    let seg = seg.max(2) / 2 * 2;
    let mut out = Vec::with_capacity(seg + 1);
    if rise <= 1.0 {
        for i in 0..=seg {
            let a = std::f32::consts::PI * (1.0 - i as f32 / seg as f32);
            out.push(v2(a.cos() * h, spring + a.sin() * top));
        }
        return out;
    }
    // Radius r of an arc centred on the springing line passing through both the
    // springing point and the apex: (r-h)^2 + top^2 = r^2.
    let r = (h * h + top * top) / (2.0 * h);
    let end = (top / r).clamp(-1.0, 1.0).asin();
    let half = seg / 2;
    for i in 0..=half {
        let a = end * i as f32 / half as f32;
        out.push(v2(-h + r - r * a.cos(), spring + r * a.sin()));
    }
    for i in (0..half).rev() {
        let p: Vec2 = out[i];
        out.push(v2(-p.x, p.y));
    }
    out
}

/// Builds triangles with a transform stack, current material and tint.
#[derive(Clone)]
pub struct Geo {
    pub mesh: Mesh,
    xf: Affine3A,
    pub mat: Mat,
    pub tint: [f32; 3],
    pub open: f32,
    pub sway: f32,
    /// Large flat faces are split until no edge is longer than this.
    pub split: f32,
    pub uv_scale: f32,
    /// Set while one long piece of timber is being made: see `timber`.
    lay: Option<Lay>,
}

/// How the grain lies on a post, a rail or a plank.
#[derive(Clone, Copy)]
struct Lay {
    /// Which of x, y and z is along it.
    along: usize,
    mid: Vec3,
    /// Across it, for each of the three: how much the picture is squeezed, and
    /// moved over, to come out at whole boards.
    squeeze: Vec3,
    over: Vec3,
    /// Where in the picture of the wood this piece was cut.
    cut: Vec2,
}

impl Default for Geo {
    fn default() -> Self {
        Self::new(Mat::Ashlar)
    }
}

impl Geo {
    pub fn new(mat: Mat) -> Self {
        Geo {
            mesh: Mesh::default(),
            xf: Affine3A::IDENTITY,
            mat,
            tint: [1.0; 3],
            open: 1.0,
            sway: 0.0,
            split: 1e9,
            uv_scale: 1.0,
            lay: None,
        }
    }

    pub fn with(&mut self, xf: Affine3A, f: impl FnOnce(&mut Geo)) {
        let old = self.xf;
        self.xf = old * xf;
        f(self);
        self.xf = old;
    }
    pub fn at(&mut self, p: Vec3, f: impl FnOnce(&mut Geo)) {
        self.with(Affine3A::from_translation(p), f)
    }
    pub fn turn(&mut self, yaw: f32, f: impl FnOnce(&mut Geo)) {
        self.with(Affine3A::from_rotation_y(yaw), f)
    }
    pub fn place(&mut self, p: Vec3, q: Quat, f: impl FnOnce(&mut Geo)) {
        self.with(Affine3A::from_rotation_translation(q, p), f)
    }
    pub fn mat(&mut self, m: Mat, t: [f32; 3]) -> &mut Self {
        self.mat = m;
        self.tint = t;
        self
    }
    pub fn xf(&self) -> Affine3A {
        self.xf
    }

    fn col(&self) -> [u8; 4] {
        let c = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
        [c(self.tint[0]), c(self.tint[1]), c(self.tint[2]), c(self.open)]
    }

    /// Add a vertex in local coordinates.
    pub fn vert(&mut self, p: Vec3, n: Vec3, uv: Vec2) -> u32 {
        let wp = self.xf.transform_point3(p);
        let wn = self.normal_matrix().mul_vec3(n).normalize_or(Vec3::Y);
        let i = self.mesh.verts.len() as u32;
        self.mesh.verts.push(Vertex {
            pos: wp.into(),
            normal: pack_n(wn, self.sway),
            uv: (uv * self.uv_scale).into(),
            color: self.col(),
            mat: self.mat as u32,
        });
        i
    }

    fn normal_matrix(&self) -> Mat3 {
        let m = Mat3::from(self.xf.matrix3);
        // Cofactor matrix: right for any scale, mirrored ones included.
        let s = m.determinant().signum();
        Mat3::from_cols(m.y_axis.cross(m.z_axis), m.z_axis.cross(m.x_axis), m.x_axis.cross(m.y_axis)) * s
    }

    pub fn index3(&mut self, a: u32, b: u32, c: u32) {
        if self.xf.matrix3.determinant() < 0.0 {
            self.mesh.idx.extend([a, c, b]);
        } else {
            self.mesh.idx.extend([a, b, c]);
        }
    }

    /// Flat texture coordinates in metres, projected along the face's main axis.
    fn planar_uv(p: Vec3, n: Vec3) -> Vec2 {
        let a = n.abs();
        if a.y >= a.x && a.y >= a.z {
            v2(p.x, p.z)
        } else if a.x >= a.z {
            v2(p.z, -p.y)
        } else {
            v2(p.x, -p.y)
        }
    }

    /// The pictures of wood are boards lying along u, one above another. How
    /// wide one is, if this is wood.
    fn board(&self) -> Option<f32> {
        match self.mat {
            Mat::Wood => Some(0.2 / self.uv_scale),
            Mat::Panel => Some(0.3 / self.uv_scale),
            _ => None,
        }
    }

    /// Which board of the picture a piece is cut from, and how far along. It
    /// goes by where the piece is, so that no two neighbours are alike.
    fn cut(&self, board: f32, at: Vec3) -> Vec2 {
        let p = self.xf.transform_point3(at);
        let h = (p.x * 12.9898 + p.y * 4.1414 + p.z * 78.233).sin() * 437.585;
        let f = h - h.floor();
        v2(f * 7.0 * board, ((f * 60.0).floor() + 0.5) * board)
    }

    /// For a box of wood much longer than it is wide: one timber, with the
    /// grain along it and no joint across it. Anything broader is boarding, and
    /// lies as `planar_uv` has it.
    fn timber(&self, l: Vec3, h: Vec3) -> Option<Lay> {
        let board = self.board()?;
        let e = h - l;
        let along = (0..3).max_by(|&a, &b| e[a].total_cmp(&e[b])).unwrap();
        let wide = e[(along + 1) % 3].max(e[(along + 2) % 3]);
        if wide > 3.0 * board || wide * 2.0 > e[along] {
            return None;
        }
        let mid = (l + h) * 0.5;
        let whole = |w: f32| (w / board * 0.7).round().max(1.0);
        Some(Lay {
            along,
            mid,
            squeeze: Vec3::from_array(e.to_array().map(|w| (whole(w) * board * 0.93 / w.max(1e-4)).min(1.0))),
            over: Vec3::from_array(e.to_array().map(|w| if whole(w) as i32 % 2 == 0 { board * 0.5 } else { 0.0 })),
            cut: self.cut(board, mid),
        })
    }

    fn flat_uv(&self, p: Vec3, n: Vec3) -> Vec2 {
        let Some(lay) = self.lay else { return Self::planar_uv(p, n) };
        let a = n.abs();
        let out = if a.y >= a.x && a.y >= a.z { 1 } else if a.x >= a.z { 0 } else { 2 };
        // The sawn ends have no side of their own that is long.
        let (u, v) = if out == lay.along { ((out + 1) % 3, (out + 2) % 3) } else { (lay.along, 3 - out - lay.along) };
        let q = p - lay.mid;
        v2(q[u], q[v] * lay.squeeze[v] + lay.over[v]) + lay.cut
    }

    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3) {
        let n = (b - a).cross(c - a);
        if n.length_squared() < 1e-12 {
            return;
        }
        let n = n.normalize();
        let i = self.vert(a, n, self.flat_uv(a, n));
        let j = self.vert(b, n, self.flat_uv(b, n));
        let k = self.vert(c, n, self.flat_uv(c, n));
        self.index3(i, j, k);
    }

    /// Four corners, counter-clockwise seen from the front.
    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3) {
        let mut n = (c - a).cross(d - b);
        if n.length_squared() < 1e-12 {
            return;
        }
        n = n.normalize();
        let nu = ((a.distance(b).max(c.distance(d)) / self.split).ceil() as usize).clamp(1, 256);
        let nv = ((b.distance(c).max(a.distance(d)) / self.split).ceil() as usize).clamp(1, 256);
        let base = self.mesh.verts.len() as u32;
        for j in 0..=nv {
            let v = j as f32 / nv as f32;
            for i in 0..=nu {
                let u = i as f32 / nu as f32;
                let p = a.lerp(b, u).lerp(d.lerp(c, u), v);
                self.vert(p, n, self.flat_uv(p, n));
            }
        }
        let w = nu as u32 + 1;
        for j in 0..nv as u32 {
            for i in 0..nu as u32 {
                let q = base + j * w + i;
                self.index3(q, q + 1, q + w + 1);
                self.index3(q, q + w + 1, q + w);
            }
        }
    }

    /// A smooth sheet of `nu` by `nv` cells: `f` gives each corner's place, the
    /// way it faces and where the texture lies there.
    pub fn sheet(&mut self, nu: usize, nv: usize, f: impl Fn(usize, usize) -> (Vec3, Vec3, Vec2)) {
        let base = self.mesh.verts.len() as u32;
        let mut at = Vec::with_capacity((nu + 1) * (nv + 1));
        for j in 0..=nv {
            for i in 0..=nu {
                let (p, n, uv) = f(i, j);
                self.vert(p, n, uv);
                at.push((p, n));
            }
        }
        let w = nu + 1;
        for j in 0..nv {
            for i in 0..nu {
                let q = j * w + i;
                for t in [[q, q + 1, q + w + 1], [q, q + w + 1, q + w]] {
                    let [a, b, c] = t.map(|k| at[k].0);
                    let nn = (b - a).cross(c - a);
                    if nn.length_squared() < 1e-14 {
                        continue;
                    }
                    let [a, b, c] = t.map(|k| base + k as u32);
                    if nn.dot(at[t[0]].1 + at[t[1]].1 + at[t[2]].1) > 0.0 {
                        self.index3(a, b, c);
                    } else {
                        self.index3(a, c, b);
                    }
                }
            }
        }
    }

    /// A run of carved moulding from `a` to `b`, `h` high along `up`, facing
    /// (b - a) x up. Bands: 0 rope, 1 vine, 2 balls, 3 roses.
    pub fn frieze(&mut self, a: Vec3, b: Vec3, up: Vec3, h: f32, band: usize) {
        let (v0, v1) = [(0.0, 0.15), (0.15, 0.60), (0.60, 0.825), (0.825, 1.20)][band];
        let k = (v1 - v0) / h;
        let l = a.distance(b);
        let n = (b - a).cross(up).normalize_or(Vec3::Y);
        let old = std::mem::replace(&mut self.mat, Mat::Frieze);
        self.sheet(1, 1, |i, j| {
            let (i, j) = (i as f32, j as f32);
            (a.lerp(b, i) + up * h * j, n, v2(l * i * k, v0 + (v1 - v0) * (1.0 - j)))
        });
        self.mat = old;
    }

    pub fn boxy(&mut self, lo: Vec3, hi: Vec3) {
        let (l, h) = (lo.min(hi), lo.max(hi));
        let p = |x: bool, y: bool, z: bool| {
            v3(if x { h.x } else { l.x }, if y { h.y } else { l.y }, if z { h.z } else { l.z })
        };
        self.lay = self.timber(l, h);
        let (o, i) = (false, true);
        self.quad(p(o, o, i), p(i, o, i), p(i, i, i), p(o, i, i));
        self.quad(p(i, o, o), p(o, o, o), p(o, i, o), p(i, i, o));
        self.quad(p(i, o, i), p(i, o, o), p(i, i, o), p(i, i, i));
        self.quad(p(o, o, o), p(o, o, i), p(o, i, i), p(o, i, o));
        self.quad(p(o, i, i), p(i, i, i), p(i, i, o), p(o, i, o));
        self.quad(p(o, o, o), p(i, o, o), p(i, o, i), p(o, o, i));
        self.lay = None;
    }

    /// A box standing on y = base.y, centred on x and z.
    pub fn block(&mut self, base: Vec3, w: f32, h: f32, d: f32) {
        self.boxy(base - v3(w * 0.5, 0.0, d * 0.5), base + v3(w * 0.5, h, d * 0.5));
    }

    /// A box with its edges cut off, so stone catches light along them.
    pub fn bevel(&mut self, lo: Vec3, hi: Vec3, b: f32) {
        let (l, h) = (lo.min(hi), lo.max(hi));
        let c = (l + h) * 0.5;
        let e = (h - l) * 0.5;
        let b = b.min(e.min_element() * 0.8);
        let i = e - Vec3::splat(b);
        let ax = [Vec3::X, Vec3::Y, Vec3::Z];
        self.lay = self.timber(l, h);
        for a in 0..3 {
            let (u, v) = (ax[(a + 1) % 3], ax[(a + 2) % 3]);
            for s in [-1.0f32, 1.0] {
                let n = ax[a] * s;
                let f = c + n * e[a];
                let du = u * i[(a + 1) % 3] * s;
                let dv = v * i[(a + 2) % 3];
                self.quad(f - du - dv, f + du - dv, f + du + dv, f - du + dv);
            }
        }
        // Edges along each axis.
        for a in 0..3 {
            let (iu, iv) = ((a + 1) % 3, (a + 2) % 3);
            let (u, v) = (ax[iu], ax[iv]);
            for (su, sv) in [(1.0f32, 1.0f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
                let p0 = c + u * su * e[iu] + v * sv * i[iv];
                let p1 = c + u * su * i[iu] + v * sv * e[iv];
                let d = ax[a] * i[a];
                if su * sv > 0.0 {
                    self.quad(p0 - d, p1 - d, p1 + d, p0 + d);
                } else {
                    self.quad(p1 - d, p0 - d, p0 + d, p1 + d);
                }
            }
        }
        for sx in [-1.0f32, 1.0] {
            for sy in [-1.0f32, 1.0] {
                for sz in [-1.0f32, 1.0] {
                    let s = v3(sx, sy, sz);
                    let px = c + v3(e.x, i.y, i.z) * s;
                    let py = c + v3(i.x, e.y, i.z) * s;
                    let pz = c + v3(i.x, i.y, e.z) * s;
                    if sx * sy * sz > 0.0 {
                        self.tri(px, py, pz);
                    } else {
                        self.tri(px, pz, py);
                    }
                }
            }
        }
        self.lay = None;
    }
    pub fn bevel_block(&mut self, base: Vec3, w: f32, h: f32, d: f32, b: f32) {
        self.bevel(base - v3(w * 0.5, 0.0, d * 0.5), base + v3(w * 0.5, h, d * 0.5), b);
    }

    /// Spin a profile (radius, height), listed from bottom to top, around y.
    /// Corners sharper than about 30 degrees stay crisp.
    pub fn lathe(&mut self, profile: &[Vec2], seg: usize) {
        self.lathe_arc(profile, seg, 0.0, std::f32::consts::TAU);
    }

    pub fn lathe_arc(&mut self, profile: &[Vec2], seg: usize, a0: f32, a1: f32) {
        // Wood is turned with the grain along it. A pole is one stick: the same
        // board goes half way round it and back, so that nothing meets anywhere.
        // Only something as thick as a barrel shows joints, and those are staves.
        // A hoop, far wider than it is high, is bent and has its grain round it.
        let (low, high) = profile.iter().fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.y), h.max(p.y)));
        let hoop = high - low < profile.iter().map(|p| p.x).fold(0.0, f32::max) * (a1 - a0).abs() * 0.15;
        let grain = self.board().map(|board| {
            let round = profile.iter().map(|p| p.x).fold(0.0, f32::max) * (a1 - a0).abs();
            let cut = self.cut(board, Vec3::ZERO);
            (move |t: f32| if round < board * 5.0 { ((2.0 * t - 1.0).abs() - 0.5) * (round * 0.5).min(board * 0.92) } else { round * t }, cut)
        });
        let widest = profile.iter().map(|p| p.x).fold(0.0, f32::max);
        let pole = self.board().is_some_and(|b| widest < b * 0.75) && high - low > widest * 2.0;
        let mut len = 0.0;
        for (k, w) in profile.windows(2).enumerate() {
            let (p, q) = (w[0], w[1]);
            let d = q - p;
            if d.length() < 1e-6 {
                continue;
            }
            let nn = |d: Vec2| v2(d.y, -d.x).normalize_or(Vec2::X);
            let n = nn(d);
            let soft = |m: Vec2| if n.dot(m) > 0.86 { (n + m).normalize() } else { n };
            let n0 = if k > 0 { soft(nn(profile[k] - profile[k - 1])) } else { n };
            let n1 = if k + 2 < profile.len() { soft(nn(profile[k + 2] - profile[k + 1])) } else { n };
            let r = p.x.max(q.x).max(0.05);
            let base = self.mesh.verts.len() as u32;
            for i in 0..=seg {
                let t = i as f32 / seg as f32;
                let a = a0 + (a1 - a0) * t;
                let (s, c) = a.sin_cos();
                let u = a * r;
                let (up, uq) = match &grain {
                    Some((_, cut)) if hoop && d.y.abs() > d.x.abs() => (v2(u, (low + high) * 0.5 - p.y) + *cut, v2(u, (low + high) * 0.5 - q.y) + *cut),
                    Some((round, cut)) if d.y.abs() > d.x.abs() => (v2(-len, round(t)) + *cut, v2(-len - d.length(), round(t)) + *cut),
                    // The end of a pole has its rings; a lid is boards, sawn round.
                    Some((_, cut)) if pole => (v2(u, p.x) + *cut, v2(u, q.x) + *cut),
                    Some((_, cut)) => (v2(c, s) * p.x + *cut, v2(c, s) * q.x + *cut),
                    None => (v2(u, -len), v2(u, -len - d.length())),
                };
                self.vert(v3(c * p.x, p.y, s * p.x), v3(c * n0.x, n0.y, s * n0.x), up);
                self.vert(v3(c * q.x, q.y, s * q.x), v3(c * n1.x, n1.y, s * n1.x), uq);
            }
            for i in 0..seg as u32 {
                let b = base + i * 2;
                if p.x > 1e-5 {
                    self.index3(b, b + 1, b + 2);
                }
                if q.x > 1e-5 {
                    self.index3(b + 1, b + 3, b + 2);
                }
            }
            len += d.length();
        }
    }

    pub fn cylinder(&mut self, base: Vec3, r: f32, h: f32, seg: usize) {
        self.at(base, |g| g.lathe(&[v2(0.0, 0.0), v2(r, 0.0), v2(r, h), v2(0.0, h)], seg));
    }

    /// A round bar between two points, with ends closed.
    pub fn bar(&mut self, a: Vec3, b: Vec3, r0: f32, r1: f32, seg: usize) {
        let d = b - a;
        let l = d.length();
        if l < 1e-5 {
            return;
        }
        let q = Quat::from_rotation_arc(Vec3::Y, d / l);
        self.place(a, q, |g| g.lathe(&[v2(0.0, 0.0), v2(r0, 0.0), v2(r1, l), v2(0.0, l)], seg));
    }

    /// A flat polygon (counter-clockwise, star-shaped about its centre) raised
    /// from y0 to y1.
    pub fn prism(&mut self, poly: &[Vec2], y0: f32, y1: f32) {
        self.taper(poly, y0, y1, 1.0, Vec2::ZERO);
    }

    /// Like `prism`, with the top scaled about `about`.
    pub fn taper(&mut self, poly: &[Vec2], y0: f32, y1: f32, top: f32, about: Vec2) {
        let n = poly.len();
        let c = poly.iter().copied().sum::<Vec2>() / n as f32;
        let up = |p: Vec2| about + (p - about) * top;
        let t = |p: Vec2| v3(up(p).x, y1, -up(p).y);
        let b = |p: Vec2| v3(p.x, y0, -p.y);
        for i in 0..n {
            let (p, q) = (poly[i], poly[(i + 1) % n]);
            self.quad(b(p), b(q), t(q), t(p));
            if top > 1e-4 {
                self.tri(t(c), t(p), t(q));
            }
            self.tri(b(c), b(q), b(p));
        }
    }

    /// Sweep a closed cross-section along a path. Looking along the path, the
    /// section's x is to the right and y is `up`; list it counter-clockwise.
    pub fn sweep(&mut self, section: &[Vec2], path: &[Vec3], up: Vec3, closed: bool, caps: bool) {
        self.loft(path.len(), up, closed, caps, section.len(), |i| path[i], |_, k| section[k]);
    }

    /// Sweep whose cross-section can change along the way.
    #[allow(clippy::too_many_arguments)]
    pub fn loft(
        &mut self,
        n: usize,
        up: Vec3,
        closed: bool,
        caps: bool,
        m: usize,
        path: impl Fn(usize) -> Vec3,
        section: impl Fn(usize, usize) -> Vec2,
    ) {
        if n < 2 {
            return;
        }
        let ring = |i: usize| -> Vec<Vec3> {
            let p = path(i);
            let prev = if i > 0 { path(i - 1) } else if closed { path(n - 1) } else { p };
            let next = if i + 1 < n { path(i + 1) } else if closed { path(0) } else { p };
            let (d0, d1) = ((p - prev).normalize_or_zero(), (next - p).normalize_or_zero());
            let t = (d0 + d1).normalize_or(Vec3::Z);
            let mut side = t.cross(up);
            if side.length_squared() < 1e-6 {
                side = t.any_orthonormal_vector();
            }
            let side = side.normalize();
            let u = side.cross(t).normalize();
            // Mitre, so a moulding keeps its width round corners.
            let co = d0.dot(d1);
            let mitre = if d0 == Vec3::ZERO || d1 == Vec3::ZERO {
                1.0
            } else {
                (1.0 / ((1.0 + co) * 0.5).max(0.12).sqrt()).min(2.8)
            };
            let bend = (d1 - d0).normalize_or_zero();
            (0..m)
                .map(|k| {
                    let s = section(i, k);
                    let o = side * s.x + u * s.y;
                    p + o + bend * o.dot(bend) * (mitre - 1.0)
                })
                .collect()
        };
        let rings: Vec<Vec<Vec3>> = (0..n).map(ring).collect();
        let last = if closed { n } else { n - 1 };
        // Which way each face looks; neighbours that nearly agree are blended.
        let face = |i: usize, k: usize| -> Vec3 {
            let (a, b) = (&rings[i], &rings[(i + 1) % n]);
            let k2 = (k + 1) % m;
            let (p, q, r, s) = (a[k], a[k2], b[k2], b[k]);
            let nn = (s - p).cross(q - p);
            let nn = if nn.length_squared() < 1e-12 { (s - q).cross(r - q) } else { nn };
            nn.normalize_or_zero()
        };
        let faces: Vec<Vec3> = (0..last).flat_map(|i| (0..m).map(move |k| (i, k))).map(|(i, k)| face(i, k)).collect();
        let soft = |i: usize, k: usize, di: isize, dk: isize| -> Vec3 {
            let nn = faces[i * m + k];
            let ks = (k as isize + dk).rem_euclid(m as isize) as usize;
            let along = i as isize + di;
            let is = if closed { Some(along.rem_euclid(last as isize) as usize) } else { (0..last as isize).contains(&along).then_some(along as usize) };
            let mut sum = nn;
            for f in [Some(i * m + ks), is.map(|i| i * m + k), is.map(|i| i * m + ks)].into_iter().flatten() {
                if faces[f].dot(nn) > 0.80 {
                    sum += faces[f];
                }
            }
            sum.normalize_or(nn)
        };
        let mut len = 0.0;
        for i in 0..last {
            let (a, b) = (&rings[i], &rings[(i + 1) % n]);
            let step = path(i).distance(path((i + 1) % n));
            let mut around = 0.0;
            for k in 0..m {
                let k2 = (k + 1) % m;
                let (p, q, r, s) = (a[k], a[k2], b[k2], b[k]);
                let w = p.distance(q);
                if faces[i * m + k] != Vec3::ZERO {
                    // Bark has its grain up its picture and not across.
                    let bark = matches!(self.mat, Mat::Bark | Mat::Beech);
                    let uv = |a: f32, b: f32| if bark { v2(b, a) } else { v2(a, b) };
                    let i0 = self.vert(p, soft(i, k, -1, -1), uv(len, around));
                    let i1 = self.vert(q, soft(i, k, -1, 1), uv(len, around + w));
                    let i2 = self.vert(r, soft(i, k, 1, 1), uv(len + step, around + w));
                    let i3 = self.vert(s, soft(i, k, 1, -1), uv(len + step, around));
                    self.index3(i0, i2, i1);
                    self.index3(i0, i3, i2);
                }
                around += w;
            }
            len += step;
        }
        if caps && !closed {
            for (r, flip) in [(&rings[0], false), (&rings[n - 1], true)] {
                let i = if flip { n - 1 } else { 0 };
                for [a, b, c] in ears(&(0..m).map(|k| section(i, k)).collect::<Vec<_>>()) {
                    if flip {
                        self.tri(r[a], r[c], r[b]);
                    } else {
                        self.tri(r[a], r[b], r[c]);
                    }
                }
            }
        }
    }

    /// A wall in the x-y plane from x0 to x1 and y0 to y1, with thickness `t`
    /// centred on z = 0, pierced by openings. Faces, reveals, ends and top.
    pub fn wall(&mut self, x0: f32, x1: f32, y0: f32, y1: f32, t: f32, holes: &[Hole]) {
        let top = |_: f32| y1;
        self.wall_top(x0, x1, y0, t, holes, &top, 1);
    }

    /// A front with openings one above another as well as side by side.
    /// Openings in a column may differ in width but columns may not overlap.
    pub fn front(&mut self, x0: f32, x1: f32, y0: f32, y1: f32, t: f32, holes: &[Hole]) {
        let h = t * 0.5;
        let mut hs = holes.to_vec();
        hs.sort_by(|a, b| a.x.total_cmp(&b.x));
        let ways: Vec<(f32, f32)> = hs.iter().filter(|o| o.sill < y0).map(|o| (o.x - o.w * 0.5, o.x + o.w * 0.5)).collect();
        let mut cols: Vec<(f32, f32, Vec<Hole>)> = vec![];
        for o in hs {
            let (l, r) = (o.x - o.w * 0.5, o.x + o.w * 0.5);
            match cols.last_mut() {
                Some(c) if l < c.1 => {
                    c.0 = c.0.min(l);
                    c.1 = c.1.max(r);
                    c.2.push(o);
                }
                _ => cols.push((l, r, vec![o])),
            }
        }
        let face = |g: &mut Geo, a: f32, b: f32, y0: f32, y1: f32| {
            if b - a > 1e-4 && y1 - y0 > 1e-4 {
                g.quad(v3(a, y0, h), v3(b, y0, h), v3(b, y1, h), v3(a, y1, h));
                g.quad(v3(b, y0, -h), v3(a, y0, -h), v3(a, y1, -h), v3(b, y1, -h));
            }
        };
        let mut x = x0;
        for (cl, cr, mut col) in cols {
            face(self, x, cl, y0, y1);
            col.sort_by(|a, b| a.sill.total_cmp(&b.sill));
            let mut y = y0;
            for (k, o) in col.iter().enumerate() {
                let top = col.get(k + 1).map_or(y1, |n| (o.top() + n.sill) * 0.5);
                let (l, r) = (o.x - o.w * 0.5, o.x + o.w * 0.5);
                face(self, cl, l, y, top);
                face(self, r, cr, y, top);
                face(self, l, r, y, o.sill);
                for w in arch_points(o.w, o.spring, o.rise, 12).windows(2) {
                    let (a, b) = (v2(w[0].x + o.x, w[0].y), v2(w[1].x + o.x, w[1].y));
                    if b.x - a.x < 1e-4 {
                        continue;
                    }
                    self.quad(v3(a.x, a.y, h), v3(b.x, b.y, h), v3(b.x, top, h), v3(a.x, top, h));
                    self.quad(v3(b.x, b.y, -h), v3(a.x, a.y, -h), v3(a.x, top, -h), v3(b.x, top, -h));
                    self.quad(v3(a.x, a.y, -h), v3(b.x, b.y, -h), v3(b.x, b.y, h), v3(a.x, a.y, h));
                }
                self.quad(v3(l, o.sill, h), v3(r, o.sill, h), v3(r, o.sill, -h), v3(l, o.sill, -h));
                self.quad(v3(l, o.sill, h), v3(l, o.sill, -h), v3(l, o.spring, -h), v3(l, o.spring, h));
                self.quad(v3(r, o.sill, -h), v3(r, o.sill, h), v3(r, o.spring, h), v3(r, o.spring, -h));
                y = top;
            }
            x = cr;
        }
        face(self, x, x1, y0, y1);
        self.quad(v3(x0, y0, -h), v3(x0, y0, h), v3(x0, y1, h), v3(x0, y1, -h));
        self.quad(v3(x1, y0, h), v3(x1, y0, -h), v3(x1, y1, -h), v3(x1, y1, h));
        self.quad(v3(x0, y1, h), v3(x1, y1, h), v3(x1, y1, -h), v3(x0, y1, -h));
        // Underneath, but not across an opening that goes lower than the wall does.
        let mut a = x0;
        for o in ways {
            self.quad(v3(a, y0, -h), v3(o.0, y0, -h), v3(o.0, y0, h), v3(a, y0, h));
            a = o.1;
        }
        self.quad(v3(a, y0, -h), v3(x1, y0, -h), v3(x1, y0, h), v3(a, y0, h));
    }

    /// Wall whose top edge follows `top(x)`; used for gables and ruins.
    #[allow(clippy::too_many_arguments)]
    pub fn wall_top(
        &mut self,
        x0: f32,
        x1: f32,
        y0: f32,
        t: f32,
        holes: &[Hole],
        top: &dyn Fn(f32) -> f32,
        steps: usize,
    ) {
        let h = t * 0.5;
        let mut hs: Vec<Hole> = holes.to_vec();
        hs.sort_by(|a, b| a.x.total_cmp(&b.x));
        let mut strip = |g: &mut Geo, a: Vec2, b: Vec2, ta: f32, tb: f32| {
            // From lower edge a..b up to ta..tb, both faces.
            if ta - a.y < 1e-4 && tb - b.y < 1e-4 {
                return;
            }
            let (ta, tb) = (ta.max(a.y), tb.max(b.y));
            g.quad(v3(a.x, a.y, h), v3(b.x, b.y, h), v3(b.x, tb, h), v3(a.x, ta, h));
            g.quad(v3(b.x, b.y, -h), v3(a.x, a.y, -h), v3(a.x, ta, -h), v3(b.x, tb, -h));
        };
        let solid = |g: &mut Geo, a: f32, b: f32, strip: &mut dyn FnMut(&mut Geo, Vec2, Vec2, f32, f32)| {
            if b - a < 1e-4 {
                return;
            }
            let n = if steps <= 1 { 1 } else { (((b - a) / (x1 - x0)) * steps as f32).ceil().max(1.0) as usize };
            for i in 0..n {
                let p = a + (b - a) * i as f32 / n as f32;
                let q = a + (b - a) * (i + 1) as f32 / n as f32;
                let (tp, tq) = (top(p + 1e-4), top(q - 1e-4));
                strip(g, v2(p, y0), v2(q, y0), tp, tq);
                g.quad(v3(p, tp, h), v3(q, tq, h), v3(q, tq, -h), v3(p, tp, -h));
                // Step between neighbouring tops, for broken walls.
                if i + 1 < n {
                    let tn = top(q + 1e-4);
                    if tn < tq - 1e-4 {
                        g.quad(v3(q, tn, h), v3(q, tn, -h), v3(q, tq, -h), v3(q, tq, h));
                    } else if tn > tq + 1e-4 {
                        g.quad(v3(q, tq, -h), v3(q, tq, h), v3(q, tn, h), v3(q, tn, -h));
                    }
                }
            }
        };
        let mut x = x0;
        for o in &hs {
            let (l, r) = (o.x - o.w * 0.5, o.x + o.w * 0.5);
            solid(self, x, l, &mut strip);
            let pts = arch_points(o.w, o.spring, o.rise, if o.w < 2.4 { 12 } else { 24 });
            let clip = |p: Vec2| v2(p.x, p.y.min(top(o.x + p.x * 0.999)));
            for w in pts.windows(2) {
                let (a, b) = (clip(w[0]), clip(w[1]));
                let (a, b) = (v2(a.x + o.x, a.y), v2(b.x + o.x, b.y));
                let (ta, tb) = (top(a.x + 1e-4), top(b.x - 1e-4));
                if a.y >= ta - 1e-3 && b.y >= tb - 1e-3 {
                    continue; // broken away down into the opening
                }
                strip(self, a, b, ta, tb);
                self.quad(v3(a.x, ta, h), v3(b.x, tb, h), v3(b.x, tb, -h), v3(a.x, ta, -h));
                // Underside of the arch.
                self.quad(v3(a.x, a.y, -h), v3(b.x, b.y, -h), v3(b.x, b.y, h), v3(a.x, a.y, h));
            }
            if o.sill > y0 + 1e-4 {
                strip(self, v2(l, y0), v2(r, y0), o.sill, o.sill);
                self.quad(v3(l, o.sill, h), v3(r, o.sill, h), v3(r, o.sill, -h), v3(l, o.sill, -h));
            }
            let (sl, sr) = (o.spring.min(top(l + 1e-4)), o.spring.min(top(r - 1e-4)));
            self.quad(v3(l, o.sill, h), v3(l, o.sill, -h), v3(l, sl, -h), v3(l, sl, h));
            self.quad(v3(r, o.sill, -h), v3(r, o.sill, h), v3(r, sr, h), v3(r, sr, -h));
            x = r;
        }
        solid(self, x, x1, &mut strip);
        let (tl, tr) = (top(x0 + 1e-4), top(x1 - 1e-4));
        self.quad(v3(x0, y0, -h), v3(x0, y0, h), v3(x0, tl, h), v3(x0, tl, -h));
        self.quad(v3(x1, y0, h), v3(x1, y0, -h), v3(x1, tr, -h), v3(x1, tr, h));
    }

    /// Moulding following an arch and its jambs, standing proud of a wall face.
    pub fn arch_trim(&mut self, o: Hole, z: f32, section: &[Vec2], seg: usize) {
        let mut path = vec![v3(o.x - o.w * 0.5, o.sill, z)];
        path.extend(arch_points(o.w, o.spring, o.rise, seg).iter().map(|p| v3(p.x + o.x, p.y, z)));
        path.push(v3(o.x + o.w * 0.5, o.sill, z));
        // An arch that springs from its own sill would start with a point twice.
        path.dedup_by(|a, b| a.distance(*b) < 1e-3);
        self.sweep(section, &path, Vec3::Z, false, true);
    }

    /// The same, dyed with the current tint, for shapes sculpted in white and
    /// shaded grey. Texture is laid on from the sides.
    pub fn add_dyed(&mut self, m: &Mesh) {
        let first = self.mesh.verts.len();
        self.add(m);
        let t = self.tint;
        for v in &mut self.mesh.verts[first..] {
            for (c, k) in v.color.iter_mut().zip(t) {
                *c = (*c as f32 * k) as u8;
            }
            v.mat = self.mat as u32 | FROM_SIDES;
        }
    }

    /// Copy another mesh in under the current transform.
    pub fn add(&mut self, m: &Mesh) {
        let nm = self.normal_matrix();
        let base = self.mesh.verts.len() as u32;
        for v in &m.verts {
            let mut w = *v;
            w.pos = self.xf.transform_point3(v.p()).into();
            w.normal = pack_n(nm.mul_vec3(v.n()).normalize_or(Vec3::Y), v.normal[3] as f32 / 32767.0);
            self.mesh.verts.push(w);
        }
        for t in m.idx.chunks_exact(3) {
            self.index3(base + t[0], base + t[1], base + t[2]);
        }
    }
}

/// Fill an outline that may be hollow in places, corner by corner. The
/// triangles go round the same way as the outline.
pub fn ears(p: &[Vec2]) -> Vec<[usize; 3]> {
    let turn = |a: usize, b: usize, c: usize| (p[b] - p[a]).perp_dot(p[c] - p[b]);
    let way = (0..p.len()).map(|k| p[k].perp_dot(p[(k + 1) % p.len()])).sum::<f32>().signum();
    let mut left: Vec<usize> = (0..p.len()).collect();
    let mut out = vec![];
    while left.len() > 3 {
        let n = left.len();
        let ear = (0..n).find(|&k| {
            let (a, b, c) = (left[(k + n - 1) % n], left[k], left[(k + 1) % n]);
            turn(a, b, c) * way > 0.0
                && left.iter().filter(|q| ![a, b, c].contains(q)).all(|&q| {
                    [(a, b), (b, c), (c, a)].into_iter().any(|(s, t)| (p[t] - p[s]).perp_dot(p[q] - p[s]) * way < 0.0)
                })
        });
        // Points in a line make no ear; any of them can go.
        let k = ear.unwrap_or_else(|| {
            (0..n).min_by(|&i, &j| {
                let bend = |k: usize| turn(left[(k + n - 1) % n], left[k], left[(k + 1) % n]).abs();
                bend(i).total_cmp(&bend(j))
            }).unwrap_or(0)
        });
        if ear.is_some() {
            out.push([left[(k + n - 1) % n], left[k], left[(k + 1) % n]]);
        }
        left.remove(k);
    }
    if let [a, b, c] = left[..] {
        out.push([a, b, c]);
    }
    out
}

/// A square-edged moulding section `w` wide and `d` proud, for `arch_trim`.
pub fn trim_section(inner: f32, w: f32, d: f32) -> Vec<Vec2> {
    // x is away from the opening's centre on the way up; y is out of the wall.
    // A hair inside the opening, or it would share a plane with the cut stone.
    let inner = inner - 0.003;
    vec![v2(-inner - w, -0.02), v2(-inner, -0.02), v2(-inner, d * 0.7), v2(-inner - w * 0.35, d), v2(-inner - w, d)]
}

pub fn ngon(n: usize, r: f32, phase: f32) -> Vec<Vec2> {
    (0..n)
        .map(|i| {
            let a = phase + std::f32::consts::TAU * i as f32 / n as f32;
            v2(a.cos() * r, a.sin() * r)
        })
        .collect()
}
