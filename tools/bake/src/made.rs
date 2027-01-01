//! What every surface is made of. Lengths are in metres; `u` runs along a
//! wall and `v` down it. Stone that builders tint is kept pale and neutral.

use crate::skin::*;
use matsynth::preset::Preset;
use std::f32::consts::TAU;

pub struct Recipe {
    pub name: &'static str,
    pub make: fn() -> Skin,
    /// The average colour everything built with it was tuned to.
    pub mean: Option<C>,
    /// Below 1 keeps more detail in the file.
    pub fine: f32,
}

pub fn all() -> Vec<Recipe> {
    let r = |name, make, mean, fine| Recipe { name, make, mean, fine };
    vec![
        r("ashlar", ashlar as fn() -> Skin, Some([0.655, 0.640, 0.600]), 0.9),
        r("carved", carved, Some([0.684, 0.671, 0.633]), 0.9),
        r("rubble", rubble, Some([0.413, 0.390, 0.359]), 1.0),
        r("cobble", cobble, Some([0.350, 0.316, 0.270]), 0.9),
        r("earth", earth, Some([0.270, 0.205, 0.140]), 1.1),
        r("grass", litter, Some([0.125, 0.112, 0.056]), 1.1),
        r("rock", rock, Some([0.361, 0.334, 0.301]), 1.0),
        r("wood", || wood(12, 2.4, false), Some([0.640, 0.560, 0.465]), 1.0),
        r("bark", bark, Some([0.333, 0.293, 0.256]), 1.1),
        r("bronze", bronze, Some([0.140, 0.112, 0.066]), 1.0),
        r("gilt", gilt, Some([0.806, 0.776, 0.718]), 1.0),
        r("iron", iron, Some([0.298, 0.258, 0.246]), 1.0),
        r("cloth", cloth, Some([0.620, 0.620, 0.620]), 1.1),
        r("slate", slate, Some([0.747, 0.776, 0.835]), 1.0),
        r("plaster", plaster, Some([0.806, 0.791, 0.761]), 1.0),
        r("paper", paper, Some([0.789, 0.745, 0.648]), 1.0),
        r("ash", ash, Some([0.541, 0.511, 0.492]), 1.2),
        r("wax", wax, Some([0.925, 0.925, 0.925]), 1.0),
        r("tile", tile, Some([0.560, 0.540, 0.505]), 0.9),
        r("marble", marble, Some([0.660, 0.650, 0.630]), 0.9),
        r("panel", || wood(5, 1.5, true), Some([0.560, 0.450, 0.350]), 1.0),
        r("leather", leather, Some([0.560, 0.540, 0.520]), 1.0),
        r("rug", rug, None, 1.2),
        r("frieze", frieze, Some([0.690, 0.675, 0.635]), 0.8),
        r("brocade", brocade, Some([0.560, 0.560, 0.560]), 1.0),
        r("glass", glass, None, 0.9),
        r("firmament", firmament, None, 1.0),
        r("leaves", leaves, None, 0.7),
        r("boughs", boughs, None, 0.7),
        r("hedge", hedge, Some([0.400, 0.440, 0.290]), 0.9),
        r("lawn", lawn, Some([0.150, 0.215, 0.062]), 0.9),
        r("litter", || photo("dry_decay_leaves", 1.05, 0.022), Some([0.345, 0.150, 0.066]), 1.2),
        r("beech", beech, Some([0.330, 0.322, 0.298]), 1.1),
        r("cliff", cliff, Some([0.300, 0.255, 0.205]), 1.1),
        r("brick", brick, Some([0.390, 0.205, 0.135]), 0.9),
    ]
}

fn dot(h: f32, c: C, r: f32) -> Dot {
    Dot { h, c, r }
}
fn mix(a: C, b: C, t: f32) -> C {
    lerp3(a, b, t)
}
/// 1 along the lines of a wandering network, 0 away from it. `w` is how wide.
fn thread(u: f32, v: f32, p: i32, oct: u32, w: f32, s: u32) -> f32 {
    smooth(w, 0.0, fbm(u, v, p, oct, 0.9, s).abs())
}

/// Where a point lies in a wall of blocks.
struct Block {
    row: i32,
    id: i32,
    /// From its middle, and half its size.
    x: f32,
    y: f32,
    hw: f32,
    hh: f32,
}
impl Block {
    fn r(&self, s: u32) -> f32 {
        rnd(self.id, self.row, s)
    }
    /// Distance in from its edge, with the corners cut round.
    fn edge(&self, corner: f32) -> f32 {
        let (dx, dy) = (self.hw - self.x.abs(), self.hh - self.y.abs());
        let (qx, qy) = ((corner - dx).max(0.0), (corner - dy).max(0.0));
        if qx > 0.0 && qy > 0.0 { corner - (qx * qx + qy * qy).sqrt() } else { dx.min(dy) }
    }
}

/// `rows` are shares of the height; blocks average `long` metres.
fn lay(u: f32, v: f32, metres: f32, rows: &[f32], long: f32, uneven: f32, s: u32) -> Block {
    let total: f32 = rows.iter().sum();
    let (u, v) = (u.rem_euclid(1.0), v.rem_euclid(1.0) * total);
    let (mut acc, mut row) = (0.0, rows.len() - 1);
    for (i, h) in rows.iter().enumerate() {
        if v < acc + h {
            row = i;
            break;
        }
        acc += h;
    }
    if row == rows.len() - 1 {
        acc = total - rows[row];
    }
    let k = metres / total;
    let hh = rows[row] * 0.5 * k;
    let y = (v - acc) * k - hh;
    let row = row as i32;
    let n = (metres / long * (1.0 + uneven * 0.7 * (rnd(row, 1, s) - 0.5))).round().max(1.0) as i32;
    let x = u * n as f32 + rnd(row, 2, s) + 0.5 * row as f32;
    let at = |i: i32| i as f32 + (rnd(i.rem_euclid(n), row, s + 3) - 0.5) * uneven;
    let mut i = x.floor() as i32;
    if x < at(i) {
        i -= 1;
    } else if x >= at(i + 1) {
        i += 1;
    }
    let (a, b) = (at(i), at(i + 1));
    let w = metres / n as f32;
    Block { row, id: i.rem_euclid(n), x: (x - (a + b) * 0.5) * w, y, hw: (b - a) * 0.5 * w, hh }
}

/// Limestones out of one quarry are never quite one colour.
fn limestone(t: f32, v: f32) -> C {
    const Q: [C; 6] = [[1.0, 0.955, 0.86], [0.95, 0.93, 0.89], [1.0, 0.92, 0.77], [0.90, 0.895, 0.88], [0.98, 0.96, 0.93], [0.93, 0.88, 0.80]];
    let i = (t * 5.999) as usize;
    mul(Q[i], 0.58 + 0.34 * v)
}

/// Dressed stone in courses, laid with thin joints and four centuries old.
fn ashlar() -> Skin {
    let m = 3.2;
    let rows = [0.13, 0.115, 0.14, 0.12, 0.105, 0.135, 0.12, 0.135];
    let s = Skin::paint(m, |u, v| {
        let (wx, wy) = (fbm(u, v, 24, 3, 0.8, 5) * 0.0011, fbm(u, v, 24, 3, 0.8, 6) * 0.0011);
        let b = lay(u + wx, v + wy, m, &rows, 0.72, 0.42, 1);
        let old = smooth(0.62, 0.95, b.r(10));
        // Arrises are struck off here and there, some more than others.
        let bite = (fbm(u, v, 22, 4, 0.7, 7) * 1.7 - 0.30 + 0.35 * old).max(0.0) * 0.030;
        let flake = {
            let c = worley(u * 26.0, v * 26.0, 26, 26, 1.0, 1.0, 1.0, 8);
            smooth(0.50, 0.10, c.f1 + 0.5 * fbm(u, v, 60, 3, 0.6, 29)) * smooth(0.80, 0.92, rnd(c.id as i32, 0, 9)) * 0.020
        };
        let d = b.edge(0.010) - 0.0022 - (bite + flake) * smooth(0.040, 0.0, b.edge(0.01));
        let round = 0.007 + 0.010 * old;
        let k = (d / round).clamp(0.0, 1.0);
        let face = (1.0 - (1.0 - k) * (1.0 - k)).sqrt();
        let grain = fbm(u, v, 128, 3, 0.5, 11);
        let lump = fbm(u, v, 10, 5, 0.9, 12);
        // The mason's strokes, still plain on some and gone from others.
        let kind = b.r(13);
        let a = (0.6 + 0.9 * b.r(14)) * if b.r(15) < 0.5 { 1.0 } else { -1.0 };
        let across = b.x * a.cos() + b.y * a.sin();
        let along = b.y * a.cos() - b.x * a.sin();
        let stroke = ((across + 0.004 * gnoise(along * 9.0 + 50.0, across * 24.0 + 50.0, 512, 16)) * TAU / 0.0165).sin();
        let gone = smooth(-0.15, 0.45, fbm(u, v, 9, 3, 0.8, 17) + 0.55 * old);
        let tool = if kind < 0.62 { stroke * 0.00075 * (1.0 - gone) } else { 0.0 };
        // Others have a smooth margin and a pecked middle.
        let peck = if kind > 0.80 { smooth(0.026, 0.034, b.edge(0.004)) * (fbm(u, v, 170, 2, 0.4, 18) * 0.0022 + 0.0012) * (1.0 - gone * 0.6) } else { 0.0 };
        // Rot: the soft beds eaten out into little cells.
        let rot = smooth(0.20, 0.50, fbm(u, v, 5, 4, 0.9, 19) + 0.42 * old - 0.10);
        let c = worley(u * 88.0, v * 110.0, 88, 110, 1.0, 1.0, 0.9, 20);
        let hole = rot * smooth(0.10, 0.42, c.f2 - c.f1) * (0.35 + 0.65 * rnd(c.id as i32, 1, 21));
        let bed = fbm_aniso(u, v, 3, 60, 3, 0.7, 22 + (b.r(23) * 8.0) as u32);
        let mut h = b.x * (b.r(24) - 0.5) * 0.010 + b.y * (b.r(25) - 0.5) * 0.012 + (b.r(26) - 0.5) * 0.005;
        h += lump * 0.0035 + grain * 0.0007 + tool + peck + bed * 0.0008 * (0.4 + old) - hole * 0.0075 - rot * 0.0025;
        // Mortar: gritty, a little shrunk, lost altogether in places.
        let lost = smooth(0.05, 0.40, fbm(u, v, 7, 4, 0.8, 27));
        let mortar = -0.0075 - 0.012 * lost + fbm(u, v, 180, 2, 0.3, 28) * 0.0016;
        let z = (h - (1.0 - face) * 0.016).max(mortar);
        let on = smooth(0.0, 0.0022, h - (1.0 - face) * 0.016 - mortar);
        let mut c = limestone(b.r(30), b.r(31));
        let cloud = fbm(u, v, 6, 5, 0.8, 32);
        c = mul(c, 1.0 + 0.13 * cloud + 0.09 * grain + 0.07 * bed);
        let iron = smooth(0.25, 0.60, fbm(u, v, 7, 4, 0.8, 33) + 0.10 * bed);
        c = mix(c, [0.78, 0.60, 0.40], iron * 0.30);
        c = mul(c, 1.0 - 0.34 * hole - 0.06 * (1.0 - gone) * (0.5 - 0.5 * stroke) * (kind < 0.62) as i32 as f32);
        let m = mul(mix([0.80, 0.76, 0.68], [0.36, 0.33, 0.29], lost), 0.72 + 0.30 * fbm(u, v, 128, 2, 0.4, 34));
        dot(z, mix(m, c, on), 0.90 - 0.10 * b.r(35) * (1.0 - rot))
    });
    age(s, 0.0045, 0.9)
}

/// Dirt in what is sunk, bare stone on what stands proud, and lichen.
fn age(s: Skin, deep: f32, much: f32) -> Skin {
    s.worn(14, move |d, up, u, v| {
        let dirt = smooth(0.0, 1.0, -up / deep) * much;
        d.c = mix(d.c, [d.c[0] * 0.40, d.c[1] * 0.36, d.c[2] * 0.32], dirt * 0.75);
        let bare = smooth(0.15, 1.0, up / deep) * much;
        d.c = mix(d.c, mul(mix(d.c, [0.95, 0.93, 0.88], 0.5), 1.06), bare * 0.45);
        // Lichen comes in coins, pale at the rim.
        let c = worley(u * 13.0, v * 13.0, 13, 13, 1.0, 1.0, 1.0, 901);
        let has = smooth(0.70, 0.78, rnd(c.id as i32, 3, 902));
        let size = 0.12 + 0.24 * rnd(c.id as i32, 4, 903);
        let e = c.f1 / size + 0.55 * fbm(u, v, 60, 3, 0.6, 904);
        let coin = smooth(1.0, 0.86, e) * has * smooth(0.0, 0.3, 0.35 + fbm(u, v, 80, 2, 0.4, 905));
        let rim = smooth(0.62, 0.9, e);
        let tone = if rnd(c.id as i32, 5, 906) < 0.7 { mix([0.62, 0.62, 0.56], [0.86, 0.86, 0.80], rim) } else { mix([0.62, 0.47, 0.20], [0.80, 0.66, 0.34], rim) };
        d.c = mix(d.c, tone, coin * 0.55 * much);
        d.h += coin * 0.0005;
        d.r = lerp(d.r, 0.96, coin.max(dirt));
    })
}

/// Fine-grained stone, for anything cut to a shape.
fn carved() -> Skin {
    let m = 1.6;
    let s = Skin::paint(m, |u, v| {
        let lump = fbm(u, v, 5, 5, 0.9, 41);
        let grain = fbm(u, v, 160, 3, 0.4, 42);
        let rasp = fbm_aniso(u + 0.02 * lump, v, 40, 300, 2, 0.4, 43) * smooth(-0.1, 0.4, fbm(u, v, 5, 3, 0.8, 44));
        let c = worley(u * 60.0, v * 60.0, 60, 60, 1.0, 1.0, 1.0, 45);
        let big = 0.10 + 0.30 * rnd(c.id as i32, 2, 55).powi(3);
        let pit = smooth(big, big * 0.4, c.f1 + 0.2 * fbm(u, v, 150, 2, 0.5, 56)) * smooth(0.82, 0.95, rnd(c.id as i32, 0, 46));
        let soft = smooth(0.28, 0.60, fbm(u, v, 6, 4, 0.8, 47));
        let c2 = worley(u * 120.0, v * 120.0, 120, 120, 1.0, 1.0, 1.0, 48);
        let eaten = soft * smooth(0.05, 0.40, c2.f2 - c2.f1);
        let shell = smooth(0.75, 0.9, rnd(worley(u * 70.0, v * 110.0, 70, 110, 1.0, 1.0, 1.0, 49).id as i32, 1, 50));
        let vein = thread(u, v, 3, 5, 0.012, 51) * smooth(0.0, 0.3, fbm(u, v, 4, 2, 0.8, 52));
        let h = lump * 0.0030 + grain * 0.00045 + rasp * 0.00055 - pit * 0.0016 - eaten * 0.0016 - vein * 0.0009;
        let mut c = mul([1.0, 0.965, 0.895], 0.74 + 0.11 * fbm(u, v, 3, 6, 0.8, 53) + 0.05 * grain + 0.035 * rasp);
        c = mix(c, [0.94, 0.92, 0.88], shell * 0.25);
        c = mix(c, [0.78, 0.62, 0.42], smooth(0.22, 0.65, fbm(u, v, 5, 4, 0.8, 54)) * 0.26);
        c = mul(c, 1.0 - 0.30 * pit - 0.22 * eaten - 0.30 * vein);
        dot(h, c, 0.80 + 0.08 * soft - 0.05 * shell)
    });
    age(s, 0.0016, 0.55)
}

fn grown(name: &str, metres: Option<f32>, n: usize) -> Skin {
    let mut p: Preset = matsynth::presets::all().into_iter().find(|p| p.name == name).expect(name);
    if let Some(m) = metres {
        let before = p.sizes();
        *p.size_m() = m;
        let _ = before;
    }
    Skin::of(&p.grow(n))
}

fn rock() -> Skin {
    let mut s = grown("rock_wall_08", None, N);
    let k = 3.5 / s.metres;
    s.metres *= k;
    // Greyer, with the beds stained and the loose bits toned in.
    s = s.worn(20, |d, up, u, v| {
        let g = (d.c[0] + d.c[1] + d.c[2]) / 3.0;
        d.c = mix(d.c, [g * 1.05, g, g * 0.93], 0.55);
        let stain = smooth(0.05, 0.5, fbm_aniso(u, v, 3, 9, 5, 0.8, 61));
        d.c = mix(d.c, [g * 1.12, g * 0.86, g * 0.60], stain * 0.55);
        let pale = smooth(0.1, 0.5, fbm_aniso(u, v, 4, 6, 5, 0.8, 62));
        d.c = mix(d.c, mul([1.0, 0.98, 0.94], g * 1.35), pale * 0.5);
        d.c = mul(d.c, 1.0 + (up * 26.0).clamp(-0.45, 0.35));
    });
    for d in &mut s.d {
        d.h *= k;
    }
    s
}

fn earth() -> Skin {
    let s = grown("forest_ground_06", None, N);
    s.worn(12, |d, up, u, v| {
        let g = (d.c[0] + d.c[1] + d.c[2]) / 3.0;
        d.c = mix(d.c, [g * 1.22, g, g * 0.74], 0.75);
        // Small stones, half trodden in.
        let c = worley(u * 34.0, v * 34.0, 34, 34, 1.0, 1.0, 1.0, 64);
        let big = 0.16 + 0.34 * rnd(c.id as i32, 1, 65).powi(2);
        let e = c.f1 / big + 0.35 * fbm(u, v, 70, 2, 0.6, 66);
        let on = smooth(1.0, 0.80, e) * (rnd(c.id as i32, 2, 67) > 0.72) as i32 as f32;
        let tone = 1.0 + 0.9 * rnd(c.id as i32, 3, 68);
        d.c = mix(d.c, [g * tone * 1.04, g * tone, g * tone * 0.93], on * 0.85);
        d.h += on * (1.0 - e * e).max(0.0).sqrt() * big * 0.030;
        d.c = mul(d.c, 1.0 + (up * 60.0).clamp(-0.3, 0.3));
        d.r = 0.95 - 0.18 * on;
    })
}

fn litter() -> Skin {
    grown("forest_ground_04", None, N)
}

/// From a photograph, which has to be fetched first: `DEVELOPMENT.md` says how,
/// and `ASSET_CREDITS.md` whose it is. `relief` is from its lowest dot to its
/// highest.
fn photo(name: &str, metres: f32, relief: f32) -> Skin {
    let of = |what: &str| {
        let p = format!("{}/photos/{name}_{what}.png", env!("CARGO_MANIFEST_DIR"));
        image::open(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
    };
    let (c, h, r) = (of("diff").to_rgb8(), of("disp").to_luma16(), of("rough").to_luma16());
    assert_eq!((c.width(), c.height()), (N as u32, N as u32));
    let (lo, hi) = h.pixels().fold((u16::MAX, 0), |(a, b), p| (a.min(p[0]), b.max(p[0])));
    let at = |i: usize| ((i % N) as u32, (i / N) as u32);
    let d = (0..N * N)
        .map(|i| {
            let (x, y) = at(i);
            let up = (h.get_pixel(x, y)[0] - lo) as f32 / (hi - lo).max(1) as f32;
            dot(up * relief, c.get_pixel(x, y).0.map(|v| matsynth::material::from_srgb(v as f32 / 255.0)), r.get_pixel(x, y)[0] as f32 / 65535.0)
        })
        .collect();
    Skin { n: N, metres, d }
}

/// Smooth and grey. The one in the photograph has more yellow on it than a
/// beech would put up with.
fn beech() -> Skin {
    let mut k = photo("japanese_hackberry_bark", 1.9, 0.012);
    for d in &mut k.d {
        let grey = d.c[0] * 0.30 + d.c[1] * 0.60 + d.c[2] * 0.10;
        d.c = mix(d.c, [grey * 1.02, grey * 1.01, grey * 0.94], 0.72);
    }
    k
}

/// Sandstone in beds, with most of the orange taken out of it: the leaves are
/// to be the brightest thing in the wood.
fn cliff() -> Skin {
    let mut k = photo("cliff_side", 3.1, 0.11);
    for d in &mut k.d {
        let grey = d.c[0] * 0.30 + d.c[1] * 0.60 + d.c[2] * 0.10;
        d.c = mix(d.c, [grey * 1.10, grey, grey * 0.84], 0.68);
    }
    k
}

/// An old oak's: long ridges that run up it, part, and run together again, with
/// the splits between them as deep as a thumb. Up is along v.
fn bark() -> Skin {
    let m = 1.2;
    Skin::paint(m, |u, v| {
        let sway = fbm(u, v, 3, 3, 0.55, 991) * 0.030 + fbm(u, v, 11, 3, 0.6, 992) * 0.010;
        let slip = fbm(u, v, 4, 3, 0.6, 993) * 0.09;
        // Two nets of long meshes, one laid over the other.
        let a = worley((u + sway) * 15.0, (v + slip) * 4.0, 15, 4, 1.0, 1.0, 0.95, 994);
        let b = worley((u + sway * 1.3) * 26.0, (v - slip) * 9.0, 26, 9, 1.0, 1.0, 0.95, 995);
        // Broad between two side by side, and narrow where one stands on another.
        let over = |dx: f32, dy: f32| lerp(1.0, 0.22, (dy.abs() / (dx.abs() + dy.abs() + 1e-4)).powi(2));
        let wide = smooth(0.0, 0.34 * over(a.dx as f32, a.dy as f32), a.f2 - a.f1);
        let fine = smooth(0.0, 0.26 * over(b.dx as f32, b.dy as f32), b.f2 - b.f1);
        let id = a.id as i32;
        let grain = fbm(u * 5.0, v, 26, 4, 0.6, 996);
        let grit = fbm(u, v, 90, 3, 0.6, 997);
        // Each ridge is broken across here and there, and flakes at the break.
        let y = v * 17.0 + 0.55 * fbm(u, v, 24, 3, 0.7, 998) + 9.0 * rnd(id, 1, 999);
        let snap = smooth(0.09, 0.0, y.fract()) * smooth(0.45, 0.85, rnd(id, y.floor() as i32, 1000));
        let h = wide * 0.021 * (0.8 + 0.4 * rnd(id, 2, 999)) + fine * 0.0065 * wide + grain * 0.0030 + grit * 0.0012 - snap * 0.006 * wide;
        let up = (h / 0.030).clamp(0.0, 1.0);
        let c = mix([0.16, 0.12, 0.09], [0.60, 0.54, 0.46], up.powf(0.8));
        let c = mix(c, [0.74, 0.70, 0.62], smooth(0.72, 1.0, up) * 0.6);
        // Weather has greyed some ridges more than others.
        let c = mix(c, mul(c, 1.25), rnd(id, 3, 999) - 0.3);
        let green = smooth(0.12, 0.42, fbm(u, v, 5, 4, 0.6, 1001)) * up * 0.35;
        let c = mix(c, [0.50, 0.53, 0.37], green);
        dot(h, mul(c, 0.86 + 0.30 * grain + 0.16 * grit), 0.90 - 0.05 * up)
    })
}

fn rubble() -> Skin {
    let mut s = grown("rustic_stone_wall", None, N);
    s = s.worn(10, |d, up, _, _| {
        let g = (d.c[0] + d.c[1] + d.c[2]) / 3.0;
        d.c = mul(mix(d.c, [g * 1.05, g, g * 0.92], 0.5), 1.0 + (up * 30.0).clamp(-0.4, 0.2));
    });
    s
}

/// Paving for a road: flat stones of all shapes, hollowed and polished by feet,
/// with the ground coming up between them.
fn cobble() -> Skin {
    let m = 2.2;
    let s = Skin::paint(m, |u, v| {
        let (wx, wy) = (fbm(u, v, 14, 3, 0.8, 71) * 0.012, fbm(u, v, 14, 3, 0.8, 72) * 0.012);
        let p = 7;
        let c = worley((u + wx) * p as f32, (v + wy) * p as f32, p, p, 1.0, 1.0, 0.72, 73);
        let id = c.id as i32;
        let cell = m / p as f32;
        let grain = fbm(u, v, 128, 3, 0.5, 74);
        let chip = (fbm(u, v, 30, 4, 0.7, 75) * 1.6 - 0.25).max(0.0) * 0.03;
        let d = (c.f2 - c.f1) * 0.5 * cell - 0.006 - chip * 0.5;
        let k = (d / 0.030).clamp(0.0, 1.0);
        let dome = (1.0 - (1.0 - k).powi(3)).max(0.0);
        // Some have broken right across.
        let a = rnd(id, 1, 76) * TAU;
        let line = (c.dx * a.cos() + c.dy * a.sin()) * cell + 0.012 * fbm(u, v, 18, 3, 0.8, 77);
        let broke = smooth(0.0045, 0.0, line.abs()) * (rnd(id, 2, 78) > 0.72) as i32 as f32 * smooth(0.0, 0.01, d);
        let tilt = (c.dx * (rnd(id, 3, 79) - 0.5) + c.dy * (rnd(id, 4, 80) - 0.5)) * cell * 0.09;
        let scar = smooth(0.15, 0.5, fbm(u, v, 20, 4, 0.7, 81));
        let stone = dome * 0.020 + tilt + (rnd(id, 5, 82) - 0.5) * 0.007 + fbm(u, v, 12, 4, 0.9, 83) * 0.0042 + grain * 0.0006 - scar * 0.0016 - broke * 0.007;
        // Earth and grit in the joints.
        let g = worley(u * 120.0, v * 120.0, 120, 120, 1.0, 1.0, 1.0, 84);
        let grit = smooth(0.42, 0.10, g.f1) * rnd(g.id as i32, 1, 85);
        let soil = 0.0035 + fbm(u, v, 9, 5, 0.8, 86) * 0.0065 + grit * 0.0035;
        let on = smooth(-0.0006, 0.0014, stone - soil);
        const T: [C; 4] = [[0.86, 0.80, 0.71], [0.78, 0.76, 0.73], [0.92, 0.84, 0.70], [0.70, 0.69, 0.68]];
        let mut col = mul(T[(rnd(id, 6, 87) * 3.99) as usize], 0.46 + 0.36 * rnd(id, 7, 88));
        col = mul(col, 1.0 + 0.16 * fbm(u, v, 8, 5, 0.7, 89) + 0.10 * grain - 0.16 * scar - 0.5 * broke);
        let e = mul([0.40, 0.31, 0.22], 0.50 + 0.30 * fbm(u, v, 40, 4, 0.5, 90) + 0.65 * grit * rnd(g.id as i32, 2, 91));
        let polish = smooth(0.35, 0.95, k) * (1.0 - scar);
        dot(stone.max(soil), mix(e, col, on), lerp(0.95, 0.80 - 0.32 * polish, on))
    });
    age(s, 0.006, 0.55)
}

/// Great square flags, rubbed smooth, for the floors of halls.
fn tile() -> Skin {
    let m = 3.2;
    Skin::paint(m, |u, v| {
        let (wx, wy) = (fbm(u, v, 20, 3, 0.8, 101) * 0.0006, fbm(u, v, 20, 3, 0.8, 102) * 0.0006);
        let b = lay(u + wx, v + wy, m, &[1.0; 4], 0.80, 0.0, 103);
        let id = b.id * 7 + b.row;
        let chip = (fbm(u, v, 34, 4, 0.6, 104) * 1.7 - 0.30).max(0.0) * 0.030;
        let d = b.edge(0.004) - 0.0016 - chip * smooth(0.03, 0.0, b.edge(0.004));
        let k = (d / 0.006).clamp(0.0, 1.0);
        let face = (1.0 - (1.0 - k) * (1.0 - k)).sqrt();
        let hollow = fbm(u, v, 6, 3, 1.0, 105);
        let fine = fbm(u, v, 150, 2, 0.4, 106);
        // Each flag was cut from the bed at its own turn.
        let q = (rnd(id, 1, 107) * 4.0) as i32;
        let (a, c) = if q % 2 == 0 { (u, v) } else { (v, u) };
        let cloud = fbm(a + 0.06 * fbm(u, v, 5, 3, 0.8, 108), c, 4, 6, 0.75, 109 + (q as u32) * 31);
        let vein = thread(a, c, 4, 6, 0.016, 140 + (q as u32) * 17) * smooth(-0.1, 0.35, cloud);
        let f = worley(u * 52.0, v * 52.0, 52, 52, 1.0, 1.0, 1.0, 111);
        let fossil = smooth(0.06, 0.0, (f.f1 - 0.20 * rnd(f.id as i32, 1, 112)).abs()) * smooth(0.80, 0.9, rnd(f.id as i32, 2, 113));
        let crack = thread(u, v, 2, 6, 0.0045, 114) * smooth(0.10, 0.3, fbm(u, v, 3, 2, 0.8, 115)) * smooth(0.0, 0.004, d);
        let scuff = smooth(0.0, 0.5, fbm_aniso(u, v, 9, 14, 4, 0.5, 116));
        let mut col = mul(mix([0.95, 0.91, 0.84], [0.86, 0.85, 0.83], rnd(id, 3, 117)), 0.66 + 0.20 * rnd(id, 4, 118));
        col = mul(col, 1.0 + 0.24 * cloud + 0.05 * fine);
        col = mix(col, [0.93, 0.90, 0.84], vein * 0.45);
        col = mix(col, [0.96, 0.93, 0.88], fossil * 0.45);
        col = mul(col, 1.0 - 0.55 * crack);
        let joint = mul([0.34, 0.30, 0.25], 0.8 + 0.4 * fine);
        let h = (rnd(id, 5, 119) - 0.5) * 0.0014 + hollow * 0.0016 + fine * 0.00006 - crack * 0.0012 - (1.0 - face) * 0.004;
        let on = smooth(0.0, 0.5, face);
        let rough = 0.24 + 0.16 * scuff + 0.10 * rnd(id, 6, 120) + 0.10 * fine.abs() + 0.3 * crack;
        dot(h.max(-0.0036 + fine * 0.0004), mix(joint, col, on), lerp(0.92, rough, on))
    })
}

/// Polished, without a joint, veined in two directions.
fn marble() -> Skin {
    Skin::paint(2.4, |u, v| {
        let w1 = fbm(u, v, 2, 5, 0.8, 131);
        let w2 = fbm(u, v, 3, 5, 0.8, 132);
        let (a, b) = (u + 0.10 * w1, v + 0.10 * w2);
        let big = thread(a, b, 2, 7, 0.035, 133) * smooth(-0.25, 0.25, fbm(u, v, 3, 3, 0.8, 134));
        let mid = thread(a + 0.02 * w2, b, 5, 6, 0.030, 135) * smooth(-0.1, 0.35, w2);
        let fine = thread(a, b + 0.02 * w1, 11, 5, 0.028, 136) * smooth(0.0, 0.4, w1);
        let cloud = fbm(a, b, 3, 7, 0.7, 137);
        let crystal = fbm(u, v, 200, 2, 0.2, 138);
        let mut c = mul([0.97, 0.955, 0.93], 0.86 + 0.15 * cloud + 0.02 * crystal);
        c = mix(c, [0.36, 0.34, 0.33], big * 0.70);
        c = mix(c, [0.50, 0.46, 0.42], mid * 0.50);
        c = mix(c, [0.62, 0.52, 0.38], fine * 0.45);
        dot(fbm(u, v, 5, 3, 1.0, 139) * 0.0005 - big * 0.00015, c, 0.13 + 0.05 * crystal.abs() + 0.08 * smooth(0.1, 0.5, fbm(u, v, 7, 4, 0.6, 140)))
    })
}

/// Boards along `u`: rings, rays, knots and pores. `fine` is furniture;
/// otherwise it is a floor, a beam or a box that has been left out.
fn wood(boards: i32, metres: f32, fine: bool) -> Skin {
    let wide = metres / boards as f32;
    let s0: u32 = if fine { 700 } else { 200 };
    Skin::paint(metres, |u, v| {
        let i = (v * boards as f32).floor() as i32;
        let id = i.rem_euclid(boards);
        let seed = s0 + id as u32 * 13;
        let y = (v * boards as f32 - i as f32 - 0.5) * wide;
        // Each board starts the log's wander somewhere else.
        let uu = u + rnd(id, 1, s0);
        let wander = fbm(uu, 0.5, 2, 3, 1.0, seed) * 0.6;
        // Distance from the heart of the tree, which wanders along the board.
        let cy = (rnd(id, 2, s0) - 0.5) * wide * 1.7 + wander * 0.12;
        let cz = 0.02 + 0.07 * rnd(id, 3, s0) + 0.075 * fbm(uu, 0.2, 2, 2, 1.0, seed + 1);
        // Knots push the rings aside.
        let nk = 4;
        let kc = worley(uu * nk as f32, 0.5, nk, 1, 1.0, 0.0, 0.9, seed + 2);
        let has = (rnd(kc.id as i32, 4, s0) > if fine { 0.85 } else { 0.45 }) as i32 as f32;
        let ky = (rnd(kc.id as i32, 5, s0) - 0.5) * wide * 0.7;
        let (kx, dy) = (kc.dx * metres / nk as f32, y - ky);
        let kr = 0.007 + 0.013 * rnd(kc.id as i32, 6, s0);
        let kd = ((kx * 0.75).powi(2) + dy * dy).sqrt();
        let push = has * kr * 1.5 * (-(kd / (kr * 2.6)).powi(2)).exp() * dy.signum() * smooth(0.0, kr, dy.abs());
        let r = ((y - cy - push).powi(2) + cz * cz).sqrt() + 0.0016 * fbm_aniso(uu, v, 5, boards * 6, 3, 0.7, seed + 3);
        let ring = 0.0095 * (0.70 + 0.6 * rnd(id, 7, s0));
        let t = r / ring + 0.5 * gnoise(r / ring * 0.31, 3.3, 4096, seed + 4);
        let f = t - t.floor();
        // Pale at the start of a year, dark and hard at its end.
        let late = smooth(0.25, 0.92, f) * smooth(1.0, 0.95, f) * (0.55 + 0.45 * rnd(t.floor() as i32, id, s0 + 8));
        let fibre = fbm_aniso(uu, v, 14, 420, 3, 0.35, s0 + 9);
        let pore = smooth(0.30, 0.62, fbm_aniso(uu, v, 36, 500, 2, 0.4, s0 + 10)) * (1.0 - 0.6 * late);
        let ray = smooth(0.35, 0.7, fbm_aniso(uu, v, 30, 110, 2, 0.5, s0 + 11)) * smooth(0.05, 0.0, cz) * 0.6;
        let knot = has * smooth(kr, kr * 0.75, kd);
        let kring = 0.5 + 0.5 * (kd / 0.0016).sin();
        let split = if fine { 0.0 } else { smooth(0.0011, 0.0, (y - cy * 0.25 - wander * 0.012 + 0.006 * fbm(uu, 0.7, 6, 3, 0.8, seed + 12)).abs()) * smooth(0.12, 0.35, fbm(uu, 0.9, 3, 2, 0.8, seed + 13)) };
        let gap = wide * 0.5 - y.abs() - if fine { 0.0004 } else { 0.0012 + 0.0016 * fbm(uu, id as f32 / boards as f32, 8, 3, 0.8, s0 + 14).abs() };
        let k = (gap / if fine { 0.0022 } else { 0.0055 }).clamp(0.0, 1.0);
        let edge = (1.0 - (1.0 - k) * (1.0 - k)).sqrt();
        let tone = rnd(id, 15, s0);
        let base = mix([0.92, 0.76, 0.57], [0.80, 0.64, 0.47], tone);
        let mut c = mul(base, 0.92 + 0.16 * fibre);
        c = mix(c, mul([0.46, 0.29, 0.17], 0.9 + 0.3 * tone), late * if fine { 0.70 } else { 0.95 });
        c = mul(c, 1.0 - 0.30 * pore);
        c = mix(c, [0.98, 0.84, 0.64], ray * 0.4);
        c = mix(c, mul([0.36, 0.22, 0.13], 0.8 + 0.4 * kring), knot * 0.85);
        c = mul(c, 1.0 - 0.7 * split);
        let rub = fbm(u, v, 5, 5, 0.6, s0 + 16);
        let mut rough = if fine { 0.34 + 0.10 * rub + 0.10 * pore } else { 0.74 + 0.12 * rub + 0.08 * pore - 0.08 * late };
        let mut h = late * if fine { 0.00008 } else { 0.0007 } + fibre * if fine { 0.00005 } else { 0.0005 } - pore * 0.0002 - knot * 0.0003 - split * 0.004;
        if !fine {
            // Greyed, bruised, and dished by boots.
            c = mix(c, mul([0.74, 0.70, 0.64], 0.62 + 0.45 * fibre + 0.2 * late), 0.20 + 0.26 * smooth(-0.2, 0.5, rub));
            h += (rnd(id, 17, s0) - 0.5) * 0.0022 - (y / wide * 2.0).powi(2) * 0.0012 + fbm(u, v, 9, 4, 0.8, s0 + 18) * 0.0009;
            let dent = worley(u * 40.0, v * 40.0, 40, 40, 1.0, 1.0, 1.0, s0 + 19);
            h -= smooth(0.16, 0.0, dent.f1) * smooth(0.93, 0.97, rnd(dent.id as i32, 1, s0 + 20)) * 0.0012;
        }
        c = mix([0.055, 0.040, 0.030], c, smooth(0.0, 0.45, edge));
        rough = lerp(0.95, rough, edge);
        dot(h - (1.0 - edge) * if fine { 0.0016 } else { 0.006 }, c, rough)
    })
}

fn bronze() -> Skin {
    Skin::paint(1.6, |u, v| {
        let c = worley(u * 34.0, v * 34.0, 34, 34, 1.0, 1.0, 0.9, 301);
        let beat = 0.5 - c.f1 * c.f1 * 1.2;
        let cloud = fbm(u, v, 5, 6, 0.7, 302);
        let fine = fbm(u, v, 110, 3, 0.4, 303);
        let run = fbm_aniso(u, v, 26, 3, 4, 0.7, 304);
        let green = smooth(0.02, 0.42, cloud + 0.45 * run + 0.16 * fine - 0.20 * beat);
        let crust = green * smooth(0.0, 0.5, fbm(u, v, 60, 3, 0.5, 305) + 0.25);
        let mut col = mul([0.50, 0.37, 0.21], 0.85 + 0.25 * fine + 0.2 * cloud);
        col = mix(col, [0.20, 0.13, 0.09], smooth(0.1, -0.4, cloud) * 0.6);
        col = mix(col, [0.19, 0.33, 0.27], green * 0.72);
        col = mix(col, [0.36, 0.52, 0.42], crust * 0.45);
        dot(beat * 0.0010 + fine * 0.00008 + crust * 0.0005, col, 0.34 + 0.46 * green + 0.08 * fine)
    })
}

fn gilt() -> Skin {
    Skin::paint(0.8, |u, v| {
        // Leaf laid in squares, lapped, and rubbed through to the red clay.
        let b = lay(u + 0.002 * fbm(u, v, 9, 3, 0.8, 311), v + 0.002 * fbm(u, v, 9, 3, 0.8, 312), 0.8, &[1.0; 9], 0.089, 0.12, 313);
        let lap = smooth(0.0016, 0.0, b.edge(0.0) - 0.0006);
        let wrinkle = thread(u, v, 16, 4, 0.020, 314) * smooth(0.1, 0.4, fbm(u, v, 6, 3, 0.8, 315));
        let rub = smooth(0.26, 0.42, fbm(u, v, 7, 6, 0.55, 316) + 0.06 * lap);
        let fine = fbm(u, v, 100, 3, 0.5, 317);
        let mut c = mul([1.0, 0.985, 0.95], 0.90 + 0.10 * b.r(318) + 0.05 * fine);
        c = mix(c, [0.50, 0.30, 0.22], rub * 0.75);
        dot(lap * 0.00006 + wrinkle * 0.00012 + fine * 0.00003 - rub * 0.00008 + fbm(u, v, 12, 4, 0.8, 319) * 0.0005, c, 0.24 + 0.05 * b.r(320) + 0.42 * rub + 0.08 * fine + 0.06 * wrinkle)
    })
}

fn iron() -> Skin {
    Skin::paint(0.7, |u, v| {
        let c = worley(u * 22.0, v * 22.0, 22, 22, 1.0, 1.0, 1.0, 331);
        let beat = 0.5 - c.f1 * c.f1 * 1.5;
        let cloud = fbm(u, v, 6, 6, 0.6, 332);
        let fine = fbm(u, v, 100, 3, 0.4, 333);
        let rust = smooth(0.02, 0.32, cloud + 0.10 * fine - 0.12 * beat);
        let deep = smooth(0.25, 0.5, cloud + 0.12 * fine);
        let mut col = mul([0.33, 0.335, 0.35], 0.85 + 0.3 * fine + 0.15 * beat);
        col = mix(col, [0.32, 0.17, 0.085], rust * 0.75);
        col = mix(col, [0.45, 0.22, 0.09], deep * 0.5);
        dot(beat * 0.0011 + rust * fine * 0.0006 + rust * 0.0001, col, 0.44 + 0.44 * rust + 0.08 * fine)
    })
}

/// A plain wool weave: threads over and under, uneven, with a little fluff.
fn cloth() -> Skin {
    let m = 0.42;
    let n = 230.0;
    Skin::paint(m, |u, v| {
        let (wu, wv) = (fbm(u, v, 9, 3, 0.8, 341) * 0.0022, fbm(u, v, 9, 3, 0.8, 342) * 0.0022);
        let (x, y) = ((u + wu) * n, (v + wv) * n);
        let (i, j) = (x.floor() as i32, y.floor() as i32);
        let (fx, fy) = (x - x.floor() - 0.5, y - y.floor() - 0.5);
        let ni = n as i32;
        // Two over, two under, stepping one each row.
        let up = (i.rem_euclid(ni) + j.rem_euclid(ni)).rem_euclid(4) < 2;
        let fat = |k: i32, s: u32| 0.40 + 0.16 * gnoise_xy(if s == 1 { v } else { u } * 36.0, k as f32 + 0.5, 36, ni, 343 + s);
        let (wa, we) = (fat(i, 1), fat(j, 2));
        let warp = (1.0 - (fx / wa).powi(2)).max(0.0).sqrt() * wa;
        let weft = (1.0 - (fy / we).powi(2)).max(0.0).sqrt() * we;
        let (a, b) = if up { (warp + 0.16, weft - 0.10) } else { (warp - 0.10, weft + 0.16) };
        let z = a.max(b);
        let is_warp = a > b;
        let twist = if is_warp { ((fx * 2.0 + y * 0.9) * TAU).sin() } else { ((fy * 2.0 + x * 0.9) * TAU).sin() };
        let tone = if is_warp { rnd(i.rem_euclid(ni), 1, 345) } else { rnd(j.rem_euclid(ni), 2, 346) };
        let fluff = fbm(u, v, 160, 3, 0.3, 347);
        let soil = fbm(u, v, 4, 5, 0.7, 348);
        let k = 0.50 + 0.26 * (z + 0.1).max(0.0) + 0.12 * (tone - 0.5) + 0.05 * twist + 0.10 * fluff + 0.16 * soil;
        dot(z * 0.00055 + fluff * 0.00020 + fbm(u, v, 5, 4, 0.9, 349) * 0.0022, [k, k * 0.995, k * 0.985], 0.93)
    })
}

/// Silk with a pattern woven in: leaves in pointed frames, a fruit at the heart.
fn brocade() -> Skin {
    let m = 0.9;
    Skin::paint(m, |u, v| {
        // Two repeats across, one and a half times as tall, every other row shifted.
        let figure = |u: f32, v: f32| -> f32 {
            let (x, y) = (u * 3.0, v * 2.0);
            let half = |x: f32, y: f32| -> f32 {
                let (px, py) = (x - x.round(), y - y.round());
                let (ax, ay) = (px.abs(), py);
                // The frame: a net of wavy lines that meet and part.
                let edge = 0.25 * (1.0 + (y * TAU).cos()) - ax;
                let frame = smooth(0.034, 0.022, edge.abs()).max(smooth(0.012, 0.006, (edge.abs() - 0.052).abs()));
                // The fruit.
                let e = ((ax / 0.115).powi(2) + ((ay + 0.02) / 0.105).powi(2)).sqrt();
                let scale = ((ax * 62.0).cos() * ((ay + ax * 0.6) * 58.0).cos()).abs();
                let fruit = smooth(1.0, 0.95, e) * if e > 0.80 { 1.0 } else { smooth(0.25, 0.4, scale) };
                // Leaves about it, five a side.
                let mut leaf = 0.0f32;
                for k in 0..5 {
                    let a = -1.35 + 0.66 * k as f32;
                    let (cx, cy) = (0.115 * a.cos() * 0.9, 0.12 * a.sin());
                    let (dx, dy) = (ax - cx, ay - cy);
                    let (l, w) = (dx * a.cos() + dy * a.sin(), dy * a.cos() - dx * a.sin());
                    let t = l / 0.13;
                    if (0.0..1.0).contains(&t) {
                        let half = 0.034 * (t * 3.14159).sin().powf(0.8) * (1.0 + 0.25 * (t * 22.0).sin());
                        leaf = leaf.max(smooth(half, half - 0.006, w.abs()) * smooth(0.0015, 0.004, w.abs()));
                    }
                }
                let inside = smooth(0.06, 0.08, edge);
                frame.max(fruit.max(leaf * smooth(0.98, 1.06, e)) * inside)
            };
            half(x, y).max(half(x + 0.5, y + 0.5))
        };
        let f = figure(u, v);
        let n = 420.0;
        let (x, y) = (u * n, v * n);
        // The ground is satin, lying along the warp; the figure is woven across it.
        let sat = (x * TAU * 0.5).sin().abs();
        let ribs = (y * TAU * 0.5).sin().abs();
        let fine = fbm(u, v, 120, 3, 0.4, 361);
        let worn = smooth(0.15, 0.5, fbm(u, v, 5, 6, 0.6, 362));
        let k = lerp(0.36 + 0.10 * sat, 0.74 + 0.14 * ribs, f) + 0.06 * fine + 0.10 * worn;
        let h = f * 0.0007 + lerp(sat, ribs, f) * 0.00015 + fbm(u, v, 4, 4, 0.9, 363) * 0.002;
        dot(h, [k, k, k], lerp(0.52, 0.66, f) + 0.2 * worn)
    })
}

fn slate() -> Skin {
    Skin::paint(1.5, |u, v| {
        let w = fbm(u, v, 4, 5, 0.8, 371);
        let split = fbm_aniso(u + 0.03 * w, v, 4, 26, 5, 0.6, 372);
        let step = (split * 5.0 + w * 2.0).floor() * 0.2;
        let fine = fbm(u, v, 110, 3, 0.4, 373);
        let k = 0.78 + 0.12 * w + 0.06 * fine + 0.14 * step;
        let rust = smooth(0.25, 0.55, fbm(u, v, 6, 5, 0.7, 374));
        dot(step * 0.0030 + split * 0.0012 + fine * 0.0003, mix(mul([0.97, 1.0, 1.05], k), [0.80, 0.66, 0.50], rust * 0.3), 0.55 + 0.2 * w + 0.1 * fine)
    })
}

/// Limewash over lime over stone, trowelled by hand, cracked, coming off.
/// Something with no repeat of its own, cut to a square `metres` wide whose
/// edges are laid over each other so that it runs on.
fn seamless(metres: f32, f: impl Fn(f32, f32) -> Dot + Sync) -> Skin {
    const LAP: f32 = 0.14;
    Skin::paint(metres, |u, v| {
        let (a, b) = (smooth(0.0, LAP, u), smooth(0.0, LAP, v));
        let mut o = Dot::default();
        let mut c = [0.0; 3];
        for (du, dv, k) in [(0.0, 0.0, a * b), (1.0, 0.0, (1.0 - a) * b), (0.0, 1.0, a * (1.0 - b)), (1.0, 1.0, (1.0 - a) * (1.0 - b))] {
            if k > 0.0 {
                let d = f((u + du) * metres, (v + dv) * metres);
                o.h += d.h * k;
                o.r += d.r * k;
                for i in 0..3 {
                    c[i] += d.c[i] * k;
                }
            }
        }
        o.c = c;
        o
    })
}

/// Matsynth's old leather: pads, creases and the wrinkles of use.
fn leather() -> Skin {
    use matsynth::hide::{hide, skin};
    let h = hide("old leather").unwrap();
    let m = 0.36;
    seamless(m, |x, y| {
        let s = skin(&h, [x, y, 0.0], 5, m / N as f32, 0.25);
        let (u, v) = (x / m, y / m);
        let rub = smooth(0.10, 0.50, fbm(u, v, 3, 5, 0.6, 437));
        let c = mix(mul([1.0, 0.98, 0.95], 0.62 * s.tone), [0.95, 0.80, 0.62], rub * 0.22);
        dot(s.height * 1.6 + fbm(u, v, 5, 3, 0.9, 438) * 0.0006, c, s.rough)
    })
}

fn plaster() -> Skin {
    let s = Skin::paint(2.8, |u, v| {
        let lump = fbm(u, v, 4, 5, 0.9, 381);
        let sweep = fbm_aniso(u + 0.04 * lump, v + 0.05 * fbm(u, v, 3, 3, 0.9, 382), 9, 22, 4, 0.6, 383);
        let brush = fbm_aniso(u, v, 220, 26, 2, 0.4, 384);
        let fine = fbm(u, v, 170, 2, 0.4, 385);
        let c = worley(u * 5.0 + 0.4 * lump, v * 5.0, 5, 5, 1.0, 1.0, 1.0, 386);
        let craze = smooth(0.030, 0.004, c.f2 - c.f1 + 0.02 * fbm(u, v, 40, 3, 0.6, 387).abs()) * smooth(0.0, 0.35, fbm(u, v, 4, 4, 0.8, 388));
        let off = smooth(0.30, 0.325, fbm(u, v, 5, 6, 0.62, 389));
        let under = fbm(u, v, 60, 4, 0.5, 390);
        let mut col = mul([1.0, 0.98, 0.94], 0.84 + 0.07 * lump + 0.05 * sweep + 0.03 * brush);
        col = mix(col, [0.80, 0.70, 0.55], smooth(0.12, 0.55, fbm(u, v, 3, 6, 0.7, 391)) * 0.35);
        col = mul(col, 1.0 - 0.45 * craze);
        col = mix(col, mul([0.72, 0.62, 0.50], 0.88 + 0.35 * under), off);
        dot(lump * 0.004 + sweep * 0.0014 + brush * 0.00012 + fine * 0.00010 - craze * 0.0012 - off * 0.0045 + off * under * 0.0014, col, 0.90)
    });
    s.worn(8, |d, up, _, _| d.c = mul(d.c, 1.0 + (up * 90.0).clamp(-0.35, 0.10)))
}

fn paper() -> Skin {
    Skin::paint(0.5, |u, v| {
        let f = fbm(u, v, 140, 3, 0.4, 401);
        let laid = (v * 260.0 * TAU).sin();
        let fox = smooth(0.30, 0.55, fbm(u, v, 9, 5, 0.6, 402));
        let fold = fbm(u, v, 4, 4, 0.9, 403);
        let c = mix(mul([1.0, 0.96, 0.87], 0.88 + 0.05 * f + 0.012 * laid + 0.05 * fold), [0.72, 0.54, 0.34], fox * 0.30);
        dot(f * 0.00006 + laid * 0.00001 + fold * 0.0006, c, 0.92)
    })
}

fn ash() -> Skin {
    Skin::paint(0.9, |u, v| {
        let g = fbm(u, v, 6, 7, 0.65, 411);
        let c = worley(u * 40.0 + 1.4 * g, v * 40.0, 40, 40, 1.0, 1.0, 1.0, 412);
        let r = 0.15 + 0.30 * rnd(c.id as i32, 1, 413);
        let e = c.f1 / r + 0.7 * fbm(u, v, 70, 3, 0.6, 415);
        let bit = smooth(1.0, 0.7, e) * (rnd(c.id as i32, 2, 414) > 0.80) as i32 as f32;
        let coal = rnd(c.id as i32, 3, 416) > 0.45;
        let fine = fbm(u, v, 150, 3, 0.3, 417);
        let col = mul([1.0, 0.97, 0.94], 0.60 + 0.34 * g + 0.10 * fine);
        let tone = if coal { [0.05, 0.045, 0.04] } else { [0.86, 0.84, 0.80] };
        dot(g * 0.012 + fine * 0.0012 + bit * (1.0 - e * e).max(0.0).sqrt() * 0.007, mix(col, tone, bit * 0.85), 0.97)
    })
}

fn wax() -> Skin {
    Skin::paint(0.5, |u, v| {
        let g = fbm(u, v, 5, 4, 0.9, 421);
        let run = fbm_aniso(u, v, 30, 4, 3, 0.7, 422);
        let k = 0.92 + 0.02 * g;
        dot(g * 0.00022 + run * 0.00008, [k; 3], 0.44 + 0.05 * g)
    })
}

/// One whole carpet, square; the floor is laid with it once, not over and over.
fn rug() -> Skin {
    use matsynth::carpet::{Design, weave};
    let size = [2.2f32, 3.2];
    let w = weave(Design::Medallion, size, 11);
    let (sx, sy) = (size[0] + 0.02, size[1] + 0.13);
    let mut s = Skin::paint(2.2, |u, v| {
        let mut c = [0.0; 3];
        let mut h = 0.0;
        // Several looks per dot, because the knots are finer than the picture.
        for k in 0..4 {
            let (a, b) = ((k % 2) as f32 * 0.5 - 0.25, (k / 2) as f32 * 0.5 - 0.25);
            let p = [(u + a / N as f32 - 0.5) * sx, (v + b / N as f32 - 0.5) * sy];
            let d = w.look(p, sx / N as f32);
            let on = d.cover;
            for i in 0..3 {
                c[i] += (d.albedo[i] * on + 0.10 * (1.0 - on)) * 0.25;
            }
            h += d.height * 0.25;
        }
        let worn = smooth(0.12, 0.5, fbm(u, v, 5, 6, 0.6, 441));
        let g = (c[0] + c[1] + c[2]) / 3.0;
        let c = mix(mul(c, 1.35), [g * 1.7 + 0.05, g * 1.5 + 0.04, g * 1.2 + 0.03], 0.18 + 0.35 * worn);
        dot(h * 0.4 - worn * 0.001 + fbm(u, v, 160, 2, 0.4, 442) * 0.0008, c, 0.95)
    });
    s.metres = 2.2;
    s
}

/// Four runs of carved moulding, one under another: rope, vine, balls, roses.
fn frieze() -> Skin {
    use matsynth::carve::Band;
    let m = 1.2;
    let runs = [(Band::Rope, 0.0f32, 0.125f32), (Band::Vine, 0.125, 0.5), (Band::Balls, 0.5, 0.6875), (Band::Roses, 0.6875, 1.0)];
    let s = Skin::paint(m, |u, v| {
        let (b, a, e) = *runs.iter().find(|r| v < r.2).unwrap_or(&runs[3]);
        let wide = (e - a) * m;
        let d = ((v - a) / (e - a) - 0.5) * wide;
        let fillet = wide * 0.5 - d.abs();
        let inner = wide * 0.86;
        let n = (m / b.pitch(inner)).round();
        let wob = 0.0012 * fbm(u, v, 30, 3, 0.8, 451);
        let mut h = if d.abs() < inner * 0.5 { b.height(d + wob, u * m + wob, inner, m / n) } else { 0.0 };
        h = h.max(smooth(0.0, 0.004, fillet) * smooth(wide * 0.075, wide * 0.06, fillet) * 0.016);
        let grain = fbm(u, v, 150, 3, 0.4, 452);
        let nick = (fbm(u, v, 24, 4, 0.7, 453) * 1.5 - 0.62).max(0.0);
        let k = 0.80 + 0.08 * fbm(u, v, 5, 5, 0.7, 454) + 0.05 * grain;
        dot(h - nick * h.max(0.0) * 1.2 + grain * 0.0006 + fbm(u, v, 9, 3, 0.9, 455) * 0.002, mul([1.0, 0.965, 0.90], k), 0.82)
    });
    s.worn(16, |d, up, _, _| {
        d.c = mul(d.c, (1.0 + up * 34.0).clamp(0.30, 1.14));
    })
}

/// A window: small panes in lead, a border, and rounds of deep colour.
/// Its colour is what comes through it.
fn glass() -> Skin {
    let m = 1.2;
    Skin::paint(m, |u, v| {
        let (x, y) = ((u - 0.5) * m, v * m);
        let ax = x.abs();
        let lead = 0.0045;
        let mut line = f32::MAX;
        let mut keep = |d: f32| line = line.min(d.abs());
        let id: i32;
        let kind: usize;
        let edge = m * 0.5 - ax;
        // Rounds, two to the repeat, with a flower in each.
        let cy = (y / 0.6).floor() * 0.6 + 0.3;
        let (rx, ry) = (x, y - cy);
        let rr = (rx * rx + ry * ry).sqrt();
        let a = ry.atan2(rx);
        if edge < 0.085 {
            // Border: turned squares between beads.
            let k = (y / 0.075).floor();
            keep(edge - 0.085);
            keep(edge - 0.016);
            keep((y / 0.075 - k).min(1.0 - (y / 0.075 - k)) * 0.075);
            id = k as i32 + if x > 0.0 { 100 } else { 0 };
            kind = if edge < 0.016 { 5 } else if k as i32 % 2 == 0 { 1 } else { 2 };
        } else if rr < 0.235 {
            keep(rr - 0.235);
            keep(rr - 0.205);
            if rr > 0.205 {
                let t = a / TAU * 20.0;
                keep((t - t.round()).abs() * TAU / 20.0 * rr);
                id = t.floor() as i32 + 300;
                kind = if (t.floor() as i32).rem_euclid(2) == 0 { 3 } else { 5 };
            } else if rr < 0.055 {
                keep(rr - 0.055);
                id = 400;
                kind = 3;
            } else {
                // Eight petals.
                let t = a / TAU * 8.0;
                let c = ((t - t.floor()) - 0.5) * TAU / 8.0;
                let (px, py) = (rr * c.cos() - 0.055, (rr * c.sin()).abs());
                let q = px / 0.138;
                let half = 0.047 * (q.clamp(0.0, 1.0) * 3.14159).sin().powf(0.6);
                let d = if (0.0..1.0).contains(&q) { half - py } else { -0.02 };
                keep(d);
                keep(rr - 0.055);
                if d > 0.0 {
                    id = 500 + t.floor() as i32;
                    kind = if (t.floor() as i32).rem_euclid(2) == 0 { 4 } else { 1 };
                } else {
                    let c2 = (t - t.round()) * TAU / 8.0 * rr;
                    keep(c2);
                    id = 520 + t.round() as i32;
                    kind = 2;
                }
            }
        } else {
            // Quarries: pale diamonds, a few of them tinted.
            let (p, q) = ((x / 0.115 + y / 0.15), (x / 0.115 - y / 0.15));
            let (i, j) = (p.floor(), q.floor());
            let e = (p - i).min(1.0 - (p - i)).min((q - j).min(1.0 - (q - j)));
            keep(e * 0.115 * 0.79);
            id = i as i32 * 57 + j as i32 * 131 + 700;
            kind = if rnd(id, 1, 461) > 0.90 { 5 } else { 0 };
        }
        const T: [C; 6] = [[0.74, 0.76, 0.66], [0.10, 0.20, 0.62], [0.60, 0.055, 0.040], [0.95, 0.62, 0.12], [0.09, 0.38, 0.19], [0.92, 0.72, 0.30]];
        let seeds = worley(u * 90.0, v * 90.0, 90, 90, 1.0, 1.0, 1.0, 462);
        let bubble = smooth(0.12, 0.05, seeds.f1) * (rnd(seeds.id as i32, 1, 463) > 0.90) as i32 as f32;
        let streak = fbm(u, v, 14, 5, 0.7, 464);
        let grime = smooth(0.030, 0.004, line) * 0.45 + 0.20 * smooth(0.0, 0.5, fbm(u, v, 5, 5, 0.7, 465));
        let mut c = mul(T[kind], (0.78 + 0.34 * rnd(id, 2, 466) + 0.22 * streak + 0.3 * bubble) * (1.0 - grime));
        let on = smooth(lead + 0.0008, lead - 0.0008, line);
        c = mix(c, [0.012, 0.012, 0.014], on);
        let bead = (1.0 - (line / lead).powi(2)).max(0.0).sqrt();
        let tilt = (rnd(id, 3, 467) - 0.5) * 0.004;
        dot(bead * 0.004 + tilt * (1.0 - on) + streak * 0.0008, c, lerp(0.10 + 0.05 * streak.abs(), 0.55, on))
    })
}

/// A painted night for a ceiling: blue ground, gold stars in rows, and cracks.
fn firmament() -> Skin {
    Skin::paint(2.4, |u, v| {
        let lump = fbm(u, v, 5, 5, 0.9, 471);
        let brush = fbm_aniso(u, v, 40, 90, 3, 0.5, 472);
        let cloud = fbm(u, v, 3, 6, 0.7, 473);
        // Rows of stars, not quite in line, of two sizes.
        let (x, y) = (u * 8.0, v * 8.0);
        let mut star = 0.0f32;
        let mut ring = 0.0f32;
        for (dx, dy, big) in [(0.0, 0.0, 1.0f32), (0.5, 0.5, 0.52)] {
            let (i, j) = ((x + dx).floor(), (y + dy).floor());
            let k = (i as i32).rem_euclid(8) + (j as i32).rem_euclid(8) * 8 + (big < 0.9) as i32 * 100;
            let (px, py) = (x + dx - i - 0.5 + 0.06 * (rnd(k, 1, 474) - 0.5), y + dy - j - 0.5 + 0.06 * (rnd(k, 2, 475) - 0.5));
            let r = (px * px + py * py).sqrt() / big;
            let a = py.atan2(px) + rnd(k, 3, 476);
            // Eight points, long and short by turns.
            let t = (a / TAU * 8.0).rem_euclid(2.0);
            let p = (t - 1.0).abs();
            let reach = lerp(0.055, lerp(0.15, 0.24, (p > 0.5) as i32 as f32), (2.0 * (p - 0.5).abs()).powi(3));
            star = star.max(smooth(reach, reach - 0.012, r));
            if big > 0.9 && rnd(k, 4, 477) > 0.7 {
                ring = ring.max(smooth(0.010, 0.004, (r - 0.30).abs()));
            }
        }
        let flake = smooth(0.24, 0.27, fbm(u, v, 9, 6, 0.55, 478));
        let gold = star.max(ring) * (1.0 - flake);
        let craze = thread(u, v, 5, 5, 0.006, 479) * smooth(0.0, 0.3, cloud);
        let mut c = mul(mix([0.018, 0.045, 0.150], [0.035, 0.100, 0.260], smooth(-0.4, 0.4, cloud)), 1.0 + 0.35 * brush);
        c = mix(c, [0.40, 0.36, 0.30], flake * 0.55 * (1.0 - star * 0.5));
        c = mix(c, [1.0, 0.72, 0.32], gold);
        c = mul(c, 1.0 - 0.6 * craze);
        dot(lump * 0.003 + brush * 0.0002 + gold * 0.0008 - flake * 0.0009 - craze * 0.0012, c, lerp(0.86, 0.30 + 0.1 * brush.abs(), gold))
    })
}

/// Four sprigs, two by two, each with its stalk at the top edge of its square:
/// two of broad leaves, one of oak and one of box. The height is how far
/// inside the outline a dot is, and stands half way up at the edge itself, so
/// that the game can cut them out by it.
fn leaves() -> Skin {
    struct Leaf {
        at: (f32, f32),
        to: (f32, f32),
        l: f32,
        fat: f32,
        lobed: bool,
        id: i32,
    }
    let sprig = |t: i32| {
        let mut out: Vec<Leaf> = vec![];
        let r = |a: i32, b: i32| rnd(a + t * 100, b, 901);
        let (twigs, each, l, fat) = [(12, 11, 0.112f32, 0.66f32), (13, 10, 0.120, 0.54), (11, 10, 0.132, 0.68), (15, 17, 0.070, 0.46)][t as usize];
        let mut leaf = |at: (f32, f32), a: f32, l: f32| out.push(Leaf { at, to: (a.sin(), a.cos()), l, fat, lobed: t == 2, id: out.len() as i32 + t * 1000 });
        for k in 0..=twigs {
            let f = k as f32 / twigs as f32;
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let end = k == twigs;
            let mid = 1.0 - (2.0 * f - 0.8).abs() * 0.25;
            let from = (0.02 * (f * 5.0 + t as f32).sin(), 0.07 + 0.52 * f);
            let a = if end { 0.0 } else { side * (1.12 - 0.42 * f + 0.25 * (r(k, 1) - 0.5)) };
            let long = if end { 0.26 } else { 0.42 * mid * (0.85 + 0.25 * r(k, 2)) };
            for j in 0..each {
                let g = (j as f32 + 0.6) / each as f32;
                let s = if j % 2 == 0 { 1.0 } else { -1.0 };
                let p = (from.0 + a.sin() * long * g, from.1 + a.cos() * long * g + 0.02 * g * g);
                let b = a + if j + 1 == each { 0.1 } else { s * (0.95 - 0.35 * g) } + 0.5 * (r(k * 20 + j, 3) - 0.5);
                let size = l * (0.72 + 0.45 * r(k * 20 + j, 4)) * (1.0 - 0.18 * g);
                // Nothing may reach the edge of its square.
                let tip = (p.0 + b.sin() * size, p.1 + b.cos() * size);
                if tip.0.abs() < 0.475 && tip.1 < 0.985 && tip.1 > 0.015 {
                    leaf(p, b, size);
                }
            }
        }
        out
    };
    let all: Vec<Vec<Leaf>> = (0..4).map(sprig).collect();
    Skin::paint(2.0, |u, v| {
        let t = (u * 2.0) as usize + 2 * (v * 2.0) as usize;
        let (x, y) = ((u * 2.0).fract() - 0.5, (v * 2.0).fract());
        // The stalk and what hangs from it, as one outline.
        let bend = |y: f32| 0.02 * ((y - 0.07) / 0.52 * 5.0 + t as f32).sin();
        let mut out = if y < 0.62 { (x - bend(y)).abs() - lerp(0.0070, 0.0030, y / 0.62) } else { 1.0 };
        let mut c = [0.46, 0.36, 0.22];
        let mut dome = 0.6;
        for l in &all[t] {
            let (dx, dy) = (x - l.at.0, y - l.at.1);
            let s = (dx * l.to.0 + dy * l.to.1) / l.l;
            if !(-0.05..1.03).contains(&s) {
                continue;
            }
            let w = (dy * l.to.0 - dx * l.to.1) / l.l;
            let q = s.clamp(0.0, 1.0);
            let mut half = l.fat * 1.06 * q.powf(0.62) * (1.0 - q).powf(0.70);
            if l.lobed {
                half *= 0.80 + 0.22 * (q * 19.0 + 0.6).sin();
            }
            // The stem it stands on.
            let half = half.max(if q < 0.12 { 0.020 } else { 0.0 });
            let d = (w.abs() - half) * l.l * 0.86;
            if d < 0.0 {
                // What lies under others is in their shade.
                let order = (l.id % 1000) as f32 / all[t].len() as f32;
                let tone = (0.42 + 0.58 * order) * (0.70 + 0.56 * rnd(l.id, 5, 902));
                let gold = rnd(l.id, 6, 903);
                let rib = smooth(0.022, 0.006, w.abs());
                let vein = smooth(0.80, 0.97, ((s * 9.0 - w.abs() * 7.0) * TAU).cos()) * smooth(0.0, 0.05, w.abs());
                // Each half of a leaf leans its own way.
                let lean = if w > 0.0 { 1.06 } else { 0.94 };
                let k = tone * lean * (1.0 + 0.22 * rib + 0.07 * vein) * (0.90 + 0.14 * q);
                c = mul([0.70 + 0.18 * gold, 0.78, 0.60 - 0.12 * gold], k);
                dome = 0.58 + 0.42 * smooth(0.0, 0.034, -d) - 0.10 * rib - 0.04 * vein;
                out = out.min(d);
            } else {
                out = out.min(d);
            }
        }
        let reach = 0.010;
        let h = if out < 0.0 { reach * dome } else { -out.min(reach) };
        if out > 0.0 {
            // What a far-off copy averages in with the leaves.
            c = [0.62, 0.62, 0.42];
        }
        dot(h, c, 0.62)
    })
}

/// What stands on a bough: a leaf, or a needle.
struct Blade {
    at: (f32, f32),
    to: (f32, f32),
    l: f32,
    fat: f32,
    id: i32,
    /// How light the twig it is on is, among the others.
    tone: f32,
}

/// Four boughs, two by two, laid out as `leaves` are and cut out the same way,
/// but each a yard of branch with some hundreds of leaves and daylight between
/// its twigs: lime, birch, oak and yew. What trees and hedges are covered with.
fn boughs() -> Skin {
    struct Sort {
        twigs: i32,
        long: f32,
        subs: i32,
        each: i32,
        l: f32,
        fat: f32,
        /// How far along a twig the first leaf stands.
        bare: f32,
        splay: f32,
    }
    const SORTS: [Sort; 4] = [
        Sort { twigs: 9, long: 0.50, subs: 4, each: 4, l: 0.066, fat: 0.92, bare: 0.30, splay: 1.05 },
        Sort { twigs: 10, long: 0.48, subs: 5, each: 5, l: 0.048, fat: 0.78, bare: 0.25, splay: 0.95 },
        Sort { twigs: 8, long: 0.50, subs: 4, each: 5, l: 0.078, fat: 0.66, bare: 0.42, splay: 1.08 },
        Sort { twigs: 17, long: 0.44, subs: 6, each: 13, l: 0.036, fat: 0.25, bare: 0.0, splay: 1.10 },
    ];
    type Stroke = ((f32, f32), (f32, f32), f32);
    let grow = |t: i32| -> (Vec<Stroke>, Vec<Blade>) {
        let k = &SORTS[t as usize];
        let mut n = 0;
        let mut r = || {
            n += 1;
            rnd(n, t, 951)
        };
        let (mut wood, mut out): (Vec<Stroke>, Vec<Blade>) = (vec![], vec![]);
        let inside = |p: (f32, f32)| p.0.abs() < 0.478 && p.1 > 0.012 && p.1 < 0.985;
        // One twig: from where, which way, how long, and whether it has its own.
        let mut todo: Vec<((f32, f32), f32, f32, i32, f32)> = vec![((0.0, 0.0), 0.0, 0.80, 2, 0.75)];
        while let Some((from, way, long, rank, tone)) = todo.pop() {
            let steps = 12;
            let bow = (r() - 0.5) * if rank == 2 { 0.35 } else { 0.9 };
            let mut line = vec![(from, way)];
            for i in 0..steps {
                let (p, a) = line[i];
                // Twigs lift their ends towards the light, which is up the bough.
                let a = a + bow / steps as f32 - if rank < 2 { a * 0.035 } else { 0.0 };
                let d = long / steps as f32;
                line.push(((p.0 + a.sin() * d, p.1 + a.cos() * d), a));
            }
            let w = [0.0013, 0.0022, 0.0040][rank as usize];
            for (i, q) in line.windows(2).enumerate() {
                if inside(q[1].0) {
                    wood.push((q[0].0, q[1].0, w * (1.0 - 0.6 * i as f32 / steps as f32)));
                }
            }
            let at = |f: f32| {
                let x = f * steps as f32;
                let i = (x as usize).min(steps - 1);
                let g = x - i as f32;
                let (a, b) = (line[i], line[i + 1]);
                ((lerp(a.0.0, b.0.0, g), lerp(a.0.1, b.0.1, g)), a.1)
            };
            if rank > 0 {
                let many = if rank == 2 { k.twigs } else { k.subs };
                for j in 0..many {
                    let f = if rank == 2 { 0.045 + 0.92 * (j as f32 + 0.5 * r()) / many as f32 } else { k.bare + (0.95 - k.bare) * (j as f32 + 0.6 * r()) / many as f32 };
                    let (p, a) = at(f);
                    let s = if j % 2 == 0 { 1.0 } else { -1.0 };
                    // Longest a third of the way out, and never two alike.
                    let share = if rank == 2 { k.long * (1.0 - (1.9 * f - 0.65).abs().powf(1.6) * 0.62) } else { long * (0.52 - 0.26 * f) };
                    todo.push((p, a + s * k.splay * (1.12 - 0.45 * f + 0.4 * (r() - 0.5)), share * (0.62 + 0.62 * r()), rank - 1, if rank == 2 { 0.50 + 0.75 * r() } else { tone * (0.88 + 0.24 * r()) }));
                }
            }
            // Leaves by turns to either side, and one at the end.
            let each = if rank == 2 { k.each * 2 } else if rank == 1 { k.each * 2 } else { k.each };
            for j in 0..=each {
                let f = if j == each { 1.0 } else { lerp(k.bare.max((rank as f32) * 0.18), 0.98, (j as f32 + 0.5 * r()) / each as f32) };
                let (p, a) = at(f);
                let s = if j % 2 == 0 { 1.0 } else { -1.0 };
                let a = a + if j == each { 0.0 } else { s * lerp(1.15, 0.60, f) } + 0.7 * (r() - 0.5) * (1.0 - 0.6 * (t == 3) as i32 as f32);
                let l = k.l * (0.66 + 0.50 * r());
                // Seldom seen flat on.
                let fat = k.fat * (0.45 + 0.60 * r());
                if inside((p.0 + a.sin() * l, p.1 + a.cos() * l)) && inside(p) {
                    out.push(Blade { at: p, to: (a.sin(), a.cos()), l, fat, id: out.len() as i32, tone });
                }
            }
        }
        // Whichever lies on top has nothing to do with which grew first.
        out.sort_by(|a, b| (rnd(a.id, t, 952) * 0.6 + a.tone).total_cmp(&(rnd(b.id, t, 952) * 0.6 + b.tone)));
        out.iter_mut().enumerate().for_each(|(i, b)| b.id = i as i32);
        (wood, out)
    };
    let all: Vec<_> = (0..4).map(grow).collect();
    Skin::paint(2.0, |u, v| {
        let t = (u * 2.0) as usize + 2 * (v * 2.0) as usize;
        let (x, y) = ((u * 2.0).fract() - 0.5, (v * 2.0).fract());
        let (wood, leaves) = &all[t];
        let mut out = 1.0f32;
        for (a, b, w) in wood {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let q = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            out = out.min(((x - a.0 - dx * q).powi(2) + (y - a.1 - dy * q).powi(2)).sqrt() - w);
        }
        let mut c = [0.40, 0.33, 0.24];
        let mut dome = 0.45;
        for l in leaves {
            let (dx, dy) = (x - l.at.0, y - l.at.1);
            let s = (dx * l.to.0 + dy * l.to.1) / l.l;
            if !(-0.25..1.25).contains(&s) {
                continue;
            }
            let w = (dy * l.to.0 - dx * l.to.1) / l.l;
            let q = s.clamp(0.0, 1.0);
            let half = l.fat
                * match t {
                    // A heart on a stalk, a kite, an oak leaf, a needle.
                    0 => 0.95 * ((q - 0.14) / 0.86).max(0.0).powf(0.42) * (1.0 - q).powf(0.72),
                    1 => 1.02 * ((q - 0.12) / 0.88).max(0.0).powf(0.55) * (1.0 - q).powf(0.80),
                    2 => 0.98 * q.powf(0.95) * (1.0 - q).powf(0.45) * (0.82 + 0.24 * (q * 21.0 + 0.4).sin()) * 1.25,
                    _ => (4.0 * q * (1.0 - q)).powf(0.35) * 0.5,
                };
            let half = half.max(if q < 0.2 { 0.018 } else { 0.0 });
            let side = (w.abs() - half) * 0.86;
            let d = if s == q { side } else { side.max(0.0).hypot(s - q) } * l.l;
            out = out.min(d);
            if d < 0.0 {
                let order = l.id as f32 / leaves.len() as f32;
                let (a, gold) = (rnd(l.id, 5, 953), rnd(l.id, 6, 954));
                let rib = smooth(0.030, 0.008, w.abs()) * (t != 3) as i32 as f32;
                let vein = smooth(0.80, 0.97, ((s * 7.0 - w.abs() * 6.0) * TAU).cos()) * smooth(0.0, 0.05, w.abs()) * (t != 3) as i32 as f32;
                // A leaf bends down its middle, and one half of it takes the light.
                let lean = if (w > 0.0) == (a > 0.5) { 1.10 } else { 0.90 };
                let k = l.tone * (0.55 + 0.45 * order.powf(0.8)) * (0.74 + 0.52 * a) * lean * (1.0 + 0.20 * rib + 0.06 * vein) * (0.88 + 0.16 * q);
                c = mul([0.68 + 0.20 * gold, 0.78, 0.60 - 0.14 * gold], k);
                dome = 0.52 + 0.40 * order * smooth(0.0, 0.020, -d) - 0.08 * rib - 0.03 * vein + if w > 0.0 { 0.06 } else { -0.06 };
            }
        }
        let reach = 0.010;
        let h = if out < 0.0 { reach * dome.clamp(0.05, 1.0) } else { -out.min(reach) };
        if out > 0.0 {
            c = [0.42, 0.45, 0.30];
        }
        dot(h, c, 0.62)
    })
}

/// A lawn cut that morning, from straight above: short blades lying every way.
fn lawn() -> Skin {
    let m = 1.1;
    Skin::paint(m, |u, v| {
        let tuft = fbm(u, v, 9, 4, 0.6, 961);
        let mut top = 0.0f32;
        let mut c = mul([0.30, 0.27, 0.16], 0.30);
        // Three storeys of blades, each over the one before.
        for (layer, (cells, long, wide)) in [(46i32, 0.050f32, 0.0019f32), (52, 0.042, 0.0018), (58, 0.034, 0.0017)].into_iter().enumerate() {
            let side = m / cells as f32;
            let (gx, gy) = (u * cells as f32, v * cells as f32);
            let reach = (long * 1.15 / side).ceil() as i32;
            for j in -reach..=reach {
                for i in -reach..=reach {
                    let (ci, cj) = (gx.floor() as i32 + i, gy.floor() as i32 + j);
                    let (wi, wj) = (ci.rem_euclid(cells), cj.rem_euclid(cells));
                    for b in 0..3 {
                        let id = wi * 211 + wj * 7919 + b * 104_729 + layer as i32 * 1_299_709;
                        let r = |k: i32| rnd(id, k, 962);
                        let (px, py) = ((ci as f32 + r(1) - gx) * side, (cj as f32 + r(2) - gy) * side);
                        let l = long * (0.55 + 0.6 * r(3));
                        if px * px + py * py > l * l {
                            continue;
                        }
                        // Neighbours lean the same way, more or less.
                        let lean = 5.0 * rnd(wi / 4, wj / 4, 963 + layer as u32) + 2.6 * (r(4) - 0.5);
                        let (dx, dy) = (lean.cos(), lean.sin());
                        let s = -(px * dx + py * dy) / l;
                        if !(0.0..1.0).contains(&s) {
                            continue;
                        }
                        let curl = (r(5) - 0.5) * 0.30 * l * s * s;
                        let w = -(py * dx - px * dy) - curl;
                        let half = wide * (0.7 + 0.6 * r(6)) * (1.0 - s * s * 0.75);
                        if w.abs() > half {
                            continue;
                        }
                        let h = (0.005 + 0.006 * layer as f32) * (0.4 + s * (1.3 - 0.7 * s)) + 0.004 * r(7) + 0.0008 * (1.0 - (w / half).abs());
                        if h > top {
                            top = h;
                            let dry = smooth(0.90, 0.97, r(8));
                            let g = mix([0.50, 0.74, 0.17], [0.72, 0.84, 0.28], r(9));
                            let g = mix(g, [0.88, 0.76, 0.42], dry * 0.8);
                            c = mul(g, (0.26 + 0.15 * layer as f32 + 0.40 * s) * (0.80 + 0.35 * r(10)) * (1.0 + if w > 0.0 { 0.10 } else { -0.10 }));
                        }
                    }
                }
            }
        }
        dot(top + tuft * 0.004, mul(c, 1.0 + 0.30 * tuft), 0.80)
    })
}

/// The face of a yew hedge that has been clipped for a hundred years: the ends
/// of a great many short sprays, one over another, and the dark behind them.
fn hedge() -> Skin {
    let m = 0.90;
    Skin::paint(m, |u, v| {
        let lump = fbm(u, v, 7, 3, 0.6, 981);
        let mut top = 0.0f32;
        let mut c = [0.050f32, 0.050, 0.035];
        for (layer, (cells, long)) in [(15i32, 0.120f32), (18, 0.105), (21, 0.090), (24, 0.076)].into_iter().enumerate() {
            let side = m / cells as f32;
            let (gx, gy) = (u * cells as f32, v * cells as f32);
            let reach = (long * 1.2 / side).ceil() as i32;
            for j in -reach..=reach {
                for i in -reach..=reach {
                    let (ci, cj) = (gx.floor() as i32 + i, gy.floor() as i32 + j);
                    let (wi, wj) = (ci.rem_euclid(cells), cj.rem_euclid(cells));
                    let id = wi * 211 + wj * 7919 + layer as i32 * 1_299_709;
                    let r = |k: i32| rnd(id, k, 982);
                    let (px, py) = ((ci as f32 + r(1) - gx) * side, (cj as f32 + r(2) - gy) * side);
                    let l = long * (0.60 + 0.5 * r(3));
                    if px * px + py * py > l * l * 1.2 {
                        continue;
                    }
                    // They come out every way, but more of them upwards.
                    let lean = (r(4) - 0.5) * 5.2;
                    let (dx, dy) = (lean.sin(), -lean.cos());
                    let s = -(px * dx + py * dy) / l;
                    if !(-0.02..1.06).contains(&s) {
                        continue;
                    }
                    let w = -(py * dx - px * dy) - (r(5) - 0.5) * 0.35 * l * s * s;
                    // Two rows of needles, sloping forward from the stalk.
                    let far = 0.0185 * (0.75 + 0.5 * r(6)) * (1.0 - (s * 1.25 - 0.35).abs().powi(3)).max(0.0);
                    let gap = 0.0068;
                    let q = (s * l - w.abs() * 0.62) / gap + if w > 0.0 { 0.5 } else { 0.0 };
                    let n = q.floor();
                    let f = (q - n - 0.5).abs() * gap;
                    let e = w.abs() / far.max(1e-4);
                    let half = 0.0024 * (1.0 - e.powi(4)).max(0.0);
                    let stalk = w.abs() < 0.0008 && s < 0.96;
                    if (e >= 1.0 || f > half) && !stalk {
                        continue;
                    }
                    let h = 0.006 * layer as f32 + 0.012 * s + 0.004 * r(7) + 0.0014 * (1.0 - f / half.max(1e-5)).clamp(0.0, 1.0) + 0.006 * lump;
                    if h > top {
                        top = h;
                        let young = smooth(0.55, 1.0, s) * r(8);
                        let g = mix([0.58, 0.68, 0.46], [0.86, 0.90, 0.52], young);
                        let g = if stalk { [0.52, 0.42, 0.30] } else { g };
                        let own = rnd(n as i32, id, 983);
                        c = mul(g, (0.20 + 0.14 * layer as f32 + 0.38 * s) * (0.60 + 0.65 * r(9)) * (0.80 + 0.40 * own) * (1.0 + if w > 0.0 { 0.08 } else { -0.08 }));
                    }
                }
            }
        }
        dot(top, mul(c, 1.0 + 0.35 * lump), 0.72)
    })
}

/// Old garden brick in Flemish bond, soft and orange, the odd end burnt blue
/// in the kiln, the lime weathered back from its edges and lichen on it all.
fn brick() -> Skin {
    let (m, courses, pairs) = (2.7f32, 36i32, 8i32);
    let s = Skin::paint(m, |u, v| {
        let (wx, wy) = (fbm(u, v, 40, 3, 0.8, 971) * 0.0011, fbm(u, v, 40, 3, 0.8, 972) * 0.0011);
        let (u1, v1) = (u + wx, v + wy);
        let y = v1 * courses as f32;
        let row = y.floor() as i32;
        let hh = m / courses as f32 * 0.5;
        let pair = m / pairs as f32;
        // A long one and a short one by turns, and the courses half a turn out.
        let x = u1 * pairs as f32 + if row.rem_euclid(2) == 0 { 0.0 } else { 0.5 };
        let i = x.floor() as i32;
        let f = x - i as f32;
        let (id, mid, hw) = if f < 0.667 { (i.rem_euclid(pairs) * 2, 0.3335, 0.3335 * pair) } else { (i.rem_euclid(pairs) * 2 + 1, 0.8335, 0.1665 * pair) };
        let row = row.rem_euclid(courses);
        let r = |k: u32| rnd(id, row, 973 + k);
        let (bx, by) = ((f - mid) * pair + (r(1) - 0.5) * 0.004, (y - y.floor() - 0.5) * hh * 2.0 + (r(2) - 0.5) * 0.004 + (f - mid) * pair * (r(3) - 0.5) * 0.02);
        let chip = (fbm(u, v, 60, 4, 0.7, 974) * 1.7 - 0.30).max(0.0) * 0.020;
        let corner = 0.007;
        let (dx, dy) = (hw - 0.0045 - bx.abs(), hh - 0.0045 - by.abs());
        let (qx, qy) = ((corner - dx).max(0.0), (corner - dy).max(0.0));
        let d = if qx > 0.0 && qy > 0.0 { corner - (qx * qx + qy * qy).sqrt() } else { dx.min(dy) } - chip * smooth(0.02, 0.0, dx.min(dy)) - 0.001;
        let k = (d / 0.007).clamp(0.0, 1.0);
        let face = (1.0 - (1.0 - k) * (1.0 - k)).sqrt();
        // Some have lost their face to the frost.
        let blown = smooth(0.72, 0.80, r(4)) * smooth(-0.15, 0.10, fbm(u, v, 18, 4, 0.7, 975));
        let grain = fbm(u, v, 150, 3, 0.6, 976);
        let fold = fbm(u, v, 44, 3, 0.6, 977);
        let stone = face * (0.0095 + 0.004 * (r(5) - 0.5)) + grain * 0.0007 + fold * 0.0010 - blown * (0.0040 + 0.0025 * fold);
        let lime = 0.0035 + fbm(u, v, 30, 5, 0.8, 978) * 0.0028 + grain * 0.0006;
        let on = smooth(-0.0005, 0.0010, stone - lime);
        const T: [C; 6] = [[0.66, 0.29, 0.17], [0.72, 0.35, 0.20], [0.60, 0.24, 0.15], [0.74, 0.40, 0.25], [0.55, 0.23, 0.16], [0.68, 0.33, 0.22]];
        let mut c = mul(T[(r(6) * 5.99) as usize], 0.62 + 0.46 * r(7));
        // The short ends that faced the fire.
        if id % 2 == 1 && r(8) > 0.72 {
            c = mix(c, [0.17, 0.14, 0.16], 0.72);
        }
        c = mul(c, 1.0 + 0.20 * fold + 0.16 * grain + 0.14 * fbm(u, v, 12, 4, 0.7, 979));
        c = mix(c, mul(c, 1.28), blown * 0.6);
        let mortar = mul([0.62, 0.54, 0.43], 0.72 + 0.22 * fbm(u, v, 26, 4, 0.7, 980) + 0.12 * grain);
        let mut c = mix(mortar, c, on);
        // Lichen, in rounds, and a bloom of salt.
        let l = worley(u * 26.0, v * 26.0, 26, 26, 1.0, 1.0, 0.95, 981);
        let spot = smooth(0.34, 0.26, l.f1 + 0.16 * fbm(u, v, 60, 3, 0.6, 982)) * smooth(0.80, 0.84, rnd(l.id as i32, 1, 983));
        c = mix(c, mix([0.58, 0.57, 0.44], [0.70, 0.50, 0.16], (rnd(l.id as i32, 2, 984) > 0.78) as i32 as f32), spot * 0.62);
        c = mix(c, [0.70, 0.63, 0.56], smooth(0.18, 0.50, fbm(u, v, 7, 5, 0.6, 985)) * 0.24);
        dot(stone.max(lime) + spot * 0.0004, c, lerp(0.93, 0.80, on))
    });
    age(s, 0.004, 0.40)
}
