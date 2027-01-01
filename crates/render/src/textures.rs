//! Every surface in the game. They are grown in the workshop (`tools/bake`),
//! kept in our own format, and unpacked here at start-up.

use crate::pack::Surface;
use spire_sim::geo::Mat;

pub const SIZE: usize = 1024;

pub struct Layer {
    /// Mip chains. Albedo (display-encoded) with height in alpha.
    pub albedo: Vec<Vec<u8>>,
    /// Normal x, normal y, roughness, cavity.
    pub surface: Vec<Vec<u8>>,
}

macro_rules! packed {
    ($($m:ident $f:literal,)*) => {
        const PACKED: [&[u8]; Mat::LAYERS] = [$(include_bytes!(concat!("../surfaces/", $f, ".spm"))),*];
        const ORDER: [Mat; Mat::LAYERS] = [$(Mat::$m),*];
    };
}
packed! {
    Ashlar "ashlar", Carved "carved", Rubble "rubble", Cobble "cobble", Earth "earth", Grass "grass", Rock "rock",
    Wood "wood", Bark "bark", Bronze "bronze", Gilt "gilt", Iron "iron", Cloth "cloth", Slate "slate", Plaster "plaster",
    Paper "paper", Ash "ash", Wax "wax", Tile "tile", Marble "marble", Panel "panel", Leather "leather", Rug "rug",
    Frieze "frieze", Brocade "brocade", Glass "glass", Firmament "firmament", Leaves "leaves",
    Boughs "boughs", Lawn "lawn", Brick "brick", Hedge "hedge",
    Litter "litter", Beech "beech", Cliff "cliff",
}

/// How much a material shines like metal, and how much weather and soot take to it.
fn nature(m: Mat) -> (f32, f32) {
    match m {
        Mat::Bronze => (0.9, 0.35),
        Mat::Gilt | Mat::Firmament => (1.0, 0.0),
        Mat::Iron => (0.75, 0.0),
        Mat::Ashlar | Mat::Rubble => (0.0, 1.0),
        Mat::Brick => (0.0, 0.7),
        Mat::Carved | Mat::Frieze => (0.0, 0.9),
        Mat::Cobble => (0.0, 0.25),
        Mat::Rock => (0.0, 0.5),
        Mat::Slate => (0.0, 0.2),
        Mat::Plaster => (0.0, 0.6),
        _ => (0.0, 0.0),
    }
}

/// What the shaders need to know about each material, written out for them.
pub fn prelude() -> String {
    let mut s = String::new();
    let mut list = |name: &str, f: &dyn Fn(usize) -> f32| {
        let v: Vec<String> = (0..Mat::COUNT).map(|i| format!("{:.5}", f(i))).collect();
        s += &format!("const {name} = array<f32, {}>({});\n", Mat::COUNT, v.join(", "));
    };
    let head = |i: usize, at: usize| if i < Mat::LAYERS { f32::from_le_bytes(PACKED[i][at..at + 4].try_into().unwrap()) } else { 1.0 };
    list("SCALE", &|i| if matches!(ORDER.get(i), Some(Mat::Rug | Mat::Leaves | Mat::Boughs)) { 1.0 } else { head(i, 8) });
    // Blades of grass are not something to look down into.
    list("RELIEF", &|i| if i < Mat::LAYERS && i != Mat::Lawn as usize && i != Mat::Hedge as usize { head(i, 12) } else { 0.0 });
    list("METAL", &|i| nature(Mat::from_u32(i as u32)).0);
    list("STONE", &|i| nature(Mat::from_u32(i as u32)).1);
    // How much of the last fine grain it takes, right under the nose. What has
    // been planed, polished, painted or tanned should not look like sandstone.
    list("GRAIN", &|i| match Mat::from_u32(i as u32) {
        Mat::Wax | Mat::Glass | Mat::Glow | Mat::Leaves | Mat::Boughs | Mat::Hedge => 0.06,
        Mat::Leather | Mat::Marble | Mat::Panel | Mat::Paper => 0.15,
        Mat::Brocade | Mat::Cloth | Mat::Rug | Mat::Firmament | Mat::Slate => 0.30,
        Mat::Wood | Mat::Tile | Mat::Plaster => 0.55,
        _ => 1.0,
    });
    for (n, m) in [("EARTH", Mat::Earth), ("GRASS", Mat::Grass), ("ROCK", Mat::Rock), ("COBBLE", Mat::Cobble), ("GLASS", Mat::Glass), ("GLOW", Mat::Glow), ("GROUND", Mat::Ground), ("CLOTH", Mat::Cloth), ("WAX", Mat::Wax), ("PLASTER", Mat::Plaster), ("RUBBLE", Mat::Rubble), ("BARK", Mat::Bark), ("BROCADE", Mat::Brocade), ("LEAVES", Mat::Leaves), ("LAWN", Mat::Lawn), ("HEDGE", Mat::Hedge)] {
        s += &format!("const {n} = {}u;\n", m as u32);
    }
    s
}

fn hash(x: i32, y: i32, s: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ (s as u32).wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / 16_777_216.0
}

/// Value noise that repeats every `p` cells. 0..1
fn noise(x: f32, y: f32, p: i32, s: i32) -> f32 {
    let (fx, fy) = (x.floor(), y.floor());
    let (i, j) = (fx as i32, fy as i32);
    let (u, v) = (x - fx, y - fy);
    let f = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (u, v) = (f(u), f(v));
    let c = |a: i32, b: i32| hash((i + a).rem_euclid(p), (j + b).rem_euclid(p), s);
    let a = c(0, 0) + (c(1, 0) - c(0, 0)) * u;
    let b = c(0, 1) + (c(1, 1) - c(0, 1)) * u;
    a + (b - a) * v
}

/// Tiling fractal noise over the unit square. 0..1
fn fbm(u: f32, v: f32, p: i32, oct: i32, s: i32) -> f32 {
    let (mut a, mut sum, mut n, mut f) = (0.5, 0.0, 0.0, p);
    for o in 0..oct {
        sum += noise(u * f as f32, v * f as f32, f, s + o * 31) * a;
        n += a;
        a *= 0.5;
        f *= 2;
    }
    sum / n
}


struct Curves {
    light: [f32; 256],
    shown: Vec<u8>,
}
impl Curves {
    fn new() -> Curves {
        Curves {
            light: std::array::from_fn(|i| {
                let c = i as f32 / 255.0;
                if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
            }),
            shown: (0..4097)
                .map(|i| {
                    let c = i as f32 / 4096.0;
                    let v = if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
                    (v * 255.0 + 0.5) as u8
                })
                .collect(),
        }
    }
}

fn b(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

/// The average of the `2r + 1` texels each way, wrapping round.
fn blur(src: &[f32], n: usize, r: usize) -> Vec<f32> {
    let k = 1.0 / (2 * r + 1) as f32;
    let mut mid = vec![0f32; n * n];
    for (row, out) in src.chunks_exact(n).zip(mid.chunks_exact_mut(n)) {
        let mut s: f32 = (0..=2 * r).map(|i| row[(i + n - r) % n]).sum();
        for x in 0..n {
            out[x] = s * k;
            s += row[(x + r + 1) % n] - row[(x + n - r) % n];
        }
    }
    let mut out = vec![0f32; n * n];
    let mut s = vec![0f32; n];
    for i in 0..=2 * r {
        let y = (i + n - r) % n;
        s.iter_mut().zip(&mid[y * n..][..n]).for_each(|(a, b)| *a += b);
    }
    for y in 0..n {
        out[y * n..][..n].iter_mut().zip(&s).for_each(|(o, s)| *o = s * k);
        let (add, sub) = ((y + r + 1) % n, (y + n - r) % n);
        for x in 0..n {
            s[x] += mid[add * n + x] - mid[sub * n + x];
        }
    }
    out
}

fn unpack(i: usize, curves: &Curves) -> Layer {
    let s = Surface::read(PACKED[i]).unwrap_or_else(|| panic!("the surface {:?} is damaged", ORDER[i]));
    let n = s.n;
    assert_eq!(n, SIZE);
    let m = n / 2;
    let mut albedo = vec![0u8; n * n * 4];
    let mut surface = vec![0u8; n * n * 4];
    let h = &s.height.v;
    // How steep one step of height is across one texel.
    let k = s.relief / (s.metres / n as f32);
    let (near, wide) = (blur(h, n, 4), blur(h, n, 18));
    for y in 0..n {
        let (up, down) = (((y + n - 1) % n) * n, ((y + 1) % n) * n);
        for x in 0..n {
            let i = y * n + x;
            // The half-size channels are spread smoothly between their dots.
            let (sx, sy) = (x as i32 - 1 + 2 * (x as i32 & 1), y as i32 - 1 + 2 * (y as i32 & 1));
            let at = |x: i32, y: i32| (y.rem_euclid(n as i32) as usize / 2) * m + x.rem_euclid(n as i32) as usize / 2;
            let (p, q, r, t) = (at(x as i32, y as i32), at(sx, y as i32), at(x as i32, sy), at(sx, sy));
            let soft = |v: &[f32]| v[p] * 0.5625 + (v[q] + v[r]) * 0.1875 + v[t] * 0.0625;
            let (l, cb, cr) = (s.y.v[i], soft(&s.cb.v) - 0.5, soft(&s.cr.v) - 0.5);
            let (red, blue) = (l + cr / 0.713, l + cb / 0.564);
            let o = &mut albedo[i * 4..][..4];
            o[0] = b(red);
            o[1] = b((l - 0.299 * red - 0.114 * blue) / 0.587);
            o[2] = b(blue);
            o[3] = b(h[i]);
            let row = y * n;
            let dx = (h[row + (x + 1) % n] - h[row + (x + n - 1) % n]) * 0.5 * k;
            let dy = (h[down + x] - h[up + x]) * 0.5 * k;
            let l = 1.0 / (dx * dx + dy * dy + 1.0).sqrt();
            let sunk = (near[i] - h[i]).max(0.0) * k * 0.30 + (wide[i] - h[i]).max(0.0) * k * 0.085;
            let o = &mut surface[i * 4..][..4];
            o[0] = b(-dx * l * 0.5 + 0.5);
            o[1] = b(-dy * l * 0.5 + 0.5);
            o[2] = b(soft(&s.rough.v));
            o[3] = b(1.0 / (1.0 + sunk * 1.6));
        }
    }
    let (mut a, mut f) = (vec![albedo], vec![surface]);
    let mut w = n;
    while w > 1 {
        a.push(half_seen(a.last().unwrap(), w, curves));
        f.push(half_felt(f.last().unwrap(), w));
        w /= 2;
    }
    Layer { albedo: a, surface: f }
}

pub fn all() -> Vec<Layer> {
    let curves = Curves::new();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out: Vec<std::sync::Mutex<Option<Layer>>> = (0..Mat::LAYERS).map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |v| v.get()).min(12) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if i >= Mat::LAYERS {
                    break;
                }
                debug_assert_eq!(ORDER[i] as usize, i);
                *out[i].lock().unwrap() = Some(unpack(i, &curves));
            });
        }
    });
    out.into_iter().map(|m| m.into_inner().unwrap().unwrap()).collect()
}

/// Four unrelated tiling noises in one texture, for the shaders.
pub fn noise_tile(n: usize) -> Vec<u8> {
    let mut v = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let (u, w) = (x as f32 / n as f32, y as f32 / n as f32);
            for (k, p) in [8, 8, 16, 32].into_iter().enumerate() {
                let f = fbm(u, w, p, 4, 300 + k as i32 * 50);
                v[(y * n + x) * 4 + k] = (((f - 0.5) * 1.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
    }
    v
}

/// Halve a picture, averaging its colour as light.
fn half_seen(src: &[u8], n: usize, c: &Curves) -> Vec<u8> {
    let m = n / 2;
    let mut out = vec![0u8; m * m * 4];
    for y in 0..m {
        let (r0, r1) = (&src[y * 2 * n * 4..][..n * 4], &src[(y * 2 + 1) * n * 4..][..n * 4]);
        for x in 0..m {
            let o = &mut out[(y * m + x) * 4..][..4];
            for k in 0..4 {
                let v = [r0[x * 8 + k], r0[x * 8 + 4 + k], r1[x * 8 + k], r1[x * 8 + 4 + k]];
                o[k] = if k < 3 {
                    c.shown[(v.iter().map(|v| c.light[*v as usize]).sum::<f32>() * 1024.0 + 0.5) as usize]
                } else {
                    ((v.iter().map(|v| *v as u32).sum::<u32>() + 2) / 4) as u8
                };
            }
        }
    }
    out
}

/// Halve a surface. Bumps that become too small to see turn into roughness,
/// or everything far away would glitter.
fn half_felt(src: &[u8], n: usize) -> Vec<u8> {
    let m = n / 2;
    let mut out = vec![0u8; m * m * 4];
    for y in 0..m {
        let (r0, r1) = (&src[y * 2 * n * 4..][..n * 4], &src[(y * 2 + 1) * n * 4..][..n * 4]);
        for x in 0..m {
            let s = |k: usize| (r0[x * 8 + k] as u32 + r0[x * 8 + 4 + k] as u32 + r1[x * 8 + k] as u32 + r1[x * 8 + 4 + k] as u32) as f32 / 1020.0;
            let q = |k: usize| [r0[x * 8 + k], r0[x * 8 + 4 + k], r1[x * 8 + k], r1[x * 8 + 4 + k]].map(|v| v as f32 / 127.5 - 1.0);
            let (a, b2) = (q(0), q(1));
            let (ma, mb) = (a.iter().sum::<f32>() * 0.25, b2.iter().sum::<f32>() * 0.25);
            let spread = a.iter().map(|v| (v - ma).powi(2)).sum::<f32>() * 0.25 + b2.iter().map(|v| (v - mb).powi(2)).sum::<f32>() * 0.25;
            let r = s(2);
            let r2 = (r * r + spread * 0.5).min(1.0);
            let o = &mut out[(y * m + x) * 4..][..4];
            o[0] = b(ma * 0.5 + 0.5);
            o[1] = b(mb * 0.5 + 0.5);
            o[2] = b(r2.sqrt());
            o[3] = b(s(3));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_surface_unpacks_and_starts_quickly() {
        let t = std::time::Instant::now();
        let l = all();
        println!("unpacked in {:?}", t.elapsed());
        for (i, l) in l.iter().enumerate() {
            assert_eq!(l.albedo.len(), 11);
            assert_eq!(l.surface[10].len(), 4);
            // The smallest mip is the average: neither black nor blown out.
            let a = &l.albedo[10];
            let lum = (a[0] as u32 + a[1] as u32 + a[2] as u32) / 3;
            assert!((20..=252).contains(&lum), "{:?} averages {a:?}", ORDER[i]);
        }
    }
}
