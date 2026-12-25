//! Every surface in the game, made from noise at start-up.

use spire_sim::geo::Mat;

pub const SIZE: usize = 512;

pub struct Layer {
    /// Albedo (display-encoded) with height in alpha.
    pub albedo: Vec<u8>,
    /// Normal x, normal y, roughness, cavity.
    pub surface: Vec<u8>,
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

/// Tiling cell noise: distance to nearest point, distance to the border, cell id.
fn cells(u: f32, v: f32, p: i32, s: i32, jitter: f32) -> (f32, f32, f32) {
    let (x, y) = (u * p as f32, v * p as f32);
    let (i, j) = (x.floor() as i32, y.floor() as i32);
    let (mut d1, mut d2, mut id) = (9.0f32, 9.0f32, 0.0);
    for b in -1..=1 {
        for a in -1..=1 {
            let (ci, cj) = ((i + a).rem_euclid(p), (j + b).rem_euclid(p));
            let px = (i + a) as f32 + 0.5 + (hash(ci, cj, s) - 0.5) * jitter;
            let py = (j + b) as f32 + 0.5 + (hash(ci, cj, s + 7) - 0.5) * jitter;
            let d = ((x - px).powi(2) + (y - py).powi(2)).sqrt();
            if d < d1 {
                d2 = d1;
                d1 = d;
                id = hash(ci, cj, s + 13);
            } else if d < d2 {
                d2 = d;
            }
        }
    }
    (d1, d2 - d1, id)
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What one point of a material looks like.
struct Texel {
    c: [f32; 3],
    h: f32,
    rough: f32,
}

fn t(c: [f32; 3], k: f32, h: f32, rough: f32) -> Texel {
    Texel { c: c.map(|v| v * k), h, rough }
}

/// Courses of dressed stone. Rows of differing heights, blocks of differing
/// lengths, chipped edges, thin mortar.
fn courses(u: f32, v: f32, rows: &[f32], cols: i32, joint: f32, s: i32) -> (f32, f32, f32) {
    let mut acc = 0.0;
    let mut row = 0;
    for (i, h) in rows.iter().enumerate() {
        if v < acc + h || i + 1 == rows.len() {
            row = i;
            break;
        }
        acc += h;
    }
    let dv = (v - acc).min(acc + rows[row] - v);
    let off = hash(row as i32, 0, s) + row as f32 * 0.5;
    let x = u * cols as f32 + off;
    let edge = |k: i32| k as f32 + (hash(k.rem_euclid(cols), row as i32, s + 3) - 0.5) * 0.5;
    let mut k = x.floor() as i32;
    if x < edge(k) {
        k -= 1;
    } else if x >= edge(k + 1) {
        k += 1;
    }
    let du = (x - edge(k)).min(edge(k + 1) - x) / cols as f32;
    let d = du.min(dv);
    let id = hash(k.rem_euclid(cols), row as i32, s + 9);
    (smooth(joint * 0.5, joint * 2.6, d), id, d)
}

fn texel(m: Mat, u: f32, v: f32) -> Texel {
    match m {
        Mat::Ashlar => {
            let w = (fbm(u, v, 16, 3, 5) - 0.5) * 0.008;
            let (e, id, _) = courses((u + w).rem_euclid(1.0), (v + w).rem_euclid(1.0), &[0.17, 0.15, 0.20, 0.16, 0.14, 0.18], 3, 0.0016, 1);
            let grain = fbm(u, v, 48, 3, 2);
            let pit = smooth(0.70, 0.86, fbm(u, v, 24, 3, 77));
            let stain = fbm(u, v, 4, 4, 9);
            let k = 0.72 + 0.10 * id + 0.14 * grain + 0.22 * (stain - 0.5);
            let k = k * (0.70 + 0.30 * e) * (1.0 - 0.20 * pit);
            t([0.98, 0.97, 0.94], k, e * 0.34 + id * 0.16 + grain * 0.12 - pit * 0.18, 0.86 - 0.08 * id)
        }
        Mat::Carved => {
            let g = fbm(u, v, 32, 4, 21);
            let s = fbm(u, v, 3, 4, 22);
            let pit = smooth(0.68, 0.85, fbm(u, v, 20, 3, 23));
            t([0.98, 0.97, 0.94], 0.76 + 0.14 * g + 0.18 * (s - 0.5) - 0.18 * pit, 0.5 + 0.16 * g - 0.2 * pit, 0.84)
        }
        Mat::Rubble => {
            let w = (fbm(u, v, 8, 3, 31) - 0.5) * 0.05;
            let (_, b, id) = cells((u + w).rem_euclid(1.0), (v * 1.0 + w).rem_euclid(1.0), 7, 32, 0.75);
            let e = smooth(0.03, 0.22, b);
            let g = fbm(u, v, 32, 3, 33);
            t([0.97, 0.94, 0.90], (0.50 + 0.30 * id + 0.18 * g) * (0.45 + 0.55 * e), e * 0.8 + id * 0.12 + g * 0.1, 0.92)
        }
        Mat::Cobble => {
            let w = (fbm(u, v, 6, 3, 41) - 0.5) * 0.03;
            let (d, b, id) = cells((u + w).rem_euclid(1.0), (v + w).rem_euclid(1.0), 10, 42, 0.62);
            let e = smooth(0.04, 0.26, b);
            let g = fbm(u, v, 40, 3, 43);
            let dirt = [0.40, 0.33, 0.25];
            let c = [0.80, 0.77, 0.72].map(|x| x * (0.55 + 0.35 * id + 0.18 * g));
            let c = [0, 1, 2].map(|i| dirt[i] * (0.6 + 0.4 * g) * (1.0 - e) + c[i] * e);
            Texel { c, h: e * (0.95 - 0.35 * d) + g * 0.05, rough: 0.82 - 0.12 * e * id }
        }
        Mat::Earth => {
            let g = fbm(u, v, 8, 6, 51);
            let f = fbm(u, v, 64, 2, 52);
            // Small stones, few, of all sizes, some half buried.
            let (d, _, id) = cells(u + f * 0.012, v + g * 0.02, 17, 53, 1.0);
            let big = 0.10 + 0.24 * ((id - 0.80) * 5.0).clamp(0.0, 1.0);
            let stone = smooth(big, big * 0.7, d) * smooth(0.80, 0.82, id) * (0.35 + 0.65 * smooth(0.4, 0.6, g));
            let k = 0.42 + 0.36 * g + 0.14 * f;
            let c = [0.80, 0.68, 0.54].map(|x| x * k);
            let s = 0.38 + 0.25 * ((id * 37.0).fract());
            Texel { c: [0, 1, 2].map(|i| c[i] * (1.0 - stone) + [0.80, 0.73, 0.64][i] * s * stone), h: g * 0.6 + f * 0.12 + stone * 0.35, rough: 0.96 }
        }
        Mat::Grass => {
            let g = fbm(u, v, 6, 5, 61);
            let blades = fbm(u * 1.0, v, 90, 2, 62);
            let c1 = [0.52, 0.47, 0.30];
            let c2 = [0.30, 0.31, 0.19];
            let m = smooth(0.35, 0.7, g);
            let k = 0.55 + 0.6 * blades;
            Texel { c: [0, 1, 2].map(|i| (c1[i] * m + c2[i] * (1.0 - m)) * k), h: blades * 0.7 + g * 0.3, rough: 0.97 }
        }
        Mat::Rock => {
            let w = fbm(u, v, 4, 4, 71);
            let strata = ((v * 9.0 + w * 2.4) * std::f32::consts::TAU).sin() * 0.5 + 0.5;
            let r = 1.0 - (fbm(u, v, 5, 5, 72) * 2.0 - 1.0).abs();
            let g = fbm(u, v, 40, 3, 73);
            let crack = smooth(0.95, 0.995, r);
            // Split into blocks along its beds, each lying at its own depth.
            let (near, next, id) = cells(u + w * 0.06, v * 2.0 + w * 0.10, 6, 74, 0.95);
            let joint = smooth(0.10, 0.0, next - near);
            let k = 0.44 + 0.18 * w + 0.13 * strata + 0.15 * g + 0.16 * (id - 0.5) - 0.07 * crack - 0.10 * joint;
            t([0.96, 0.92, 0.87], k, 0.30 * w + 0.16 * strata + 0.12 * g + 0.30 * id + 0.12 - 0.12 * crack - 0.16 * joint, 0.93)
        }
        Mat::Wood => {
            // Boards run along u, six to the tile.
            let b = 6.0;
            let i = (v * b).floor();
            let f = v * b - i;
            let id = hash(i as i32, 0, 81);
            let gap = smooth(0.012, 0.05, f.min(1.0 - f));
            let warp = fbm((u + id).fract(), v, 4, 3, 82 + i as i32) * 0.5;
            let ring = ((f * 5.0 + warp * 7.0 + id * 9.0) * 6.283).sin() * 0.5 + 0.5;
            let fibre = noise((u + id) * 12.0, v * 220.0, 220, 84).mul_add(0.5, noise(u * 30.0, v * 330.0, 330, 85) * 0.5);
            let knot = smooth(0.13, 0.03, cells((u + id).fract(), v, 3, 86, 0.9).0);
            let k = (0.52 + 0.24 * id + 0.16 * ring + 0.20 * fibre) * (0.40 + 0.60 * gap) * (1.0 - 0.45 * knot);
            t([1.0, 0.94, 0.86], k, gap * 0.6 + fibre * 0.22 + ring * 0.1, 0.74 + 0.12 * fibre)
        }
        Mat::Bark => {
            let w = fbm(u, v, 6, 3, 91);
            let r = noise(u * 26.0 + w * 5.0, v * 5.0, 26, 92);
            let g = fbm(u, v, 40, 2, 93);
            let e = smooth(0.25, 0.6, r);
            t([0.92, 0.86, 0.80], 0.42 + 0.13 * e + 0.18 * g, e * 0.8 + g * 0.15, 0.96)
        }
        Mat::Bronze => {
            let g = fbm(u, v, 6, 5, 101);
            let f = fbm(u, v, 50, 2, 102);
            let green = smooth(0.42, 0.78, g);
            let a = [0.46, 0.37, 0.26];
            let b = [0.27, 0.36, 0.31];
            let k = 0.70 + 0.3 * f;
            Texel { c: [0, 1, 2].map(|i| (a[i] * (1.0 - green) + b[i] * green) * k), h: 0.5 + 0.1 * f + 0.08 * green, rough: 0.42 + 0.34 * green + 0.1 * f }
        }
        Mat::Gilt => {
            let g = fbm(u, v, 5, 5, 111);
            let f = fbm(u, v, 60, 2, 112);
            let worn = smooth(0.60, 0.74, g);
            t([1.0, 0.98, 0.94], 0.90 - 0.45 * worn + 0.08 * f, 0.5 + 0.06 * f - 0.08 * worn, 0.30 + 0.30 * worn + 0.10 * f)
        }
        Mat::Iron => {
            let g = fbm(u, v, 8, 5, 121);
            let r = smooth(0.52, 0.70, g);
            let c1 = [0.62, 0.62, 0.64];
            let c2 = [0.60, 0.36, 0.22];
            let f = fbm(u, v, 60, 2, 122);
            Texel { c: [0, 1, 2].map(|i| (c1[i] * (1.0 - r) + c2[i] * r) * (0.7 + 0.3 * f)), h: 0.5 + 0.2 * r * f, rough: 0.5 + 0.35 * r }
        }
        Mat::Cloth => {
            let n = 96.0;
            let (x, y) = (u * n, v * n);
            let over = ((x.floor() + y.floor()) as i32).rem_euclid(2) == 0;
            let (a, b) = ((x.fract() * 3.1416).sin(), (y.fract() * 3.1416).sin());
            let wv = if over { a * 0.7 + 0.3 * b } else { b * 0.7 + 0.3 * a };
            let g = fbm(u, v, 5, 4, 131);
            t([1.0; 3], 0.60 + 0.24 * wv + 0.24 * (g - 0.4), wv * 0.5 + g * 0.5, 0.95)
        }
        Mat::Slate => {
            let g = fbm(u, v, 6, 5, 141);
            let lines = noise(u * 5.0, v * 60.0 + g * 6.0, 60, 142);
            t([0.98, 1.0, 1.04], 0.72 + 0.2 * g + 0.10 * lines, 0.4 + 0.2 * g + 0.12 * lines, 0.58 + 0.2 * g)
        }
        Mat::Plaster => {
            let g = fbm(u, v, 5, 5, 151);
            let f = fbm(u, v, 48, 2, 152);
            let r = 1.0 - (fbm(u, v, 4, 5, 153) * 2.0 - 1.0).abs();
            let crack = smooth(0.975, 0.999, r) * smooth(0.45, 0.7, g);
            t([1.0, 0.99, 0.97], 0.86 + 0.16 * (g - 0.5) + 0.06 * f - 0.10 * crack, 0.5 + 0.15 * g + 0.06 * f - 0.1 * crack, 0.92)
        }
        Mat::Paper => {
            let g = fbm(u, v, 4, 5, 161);
            let f = fbm(u, v, 90, 2, 162);
            t([1.0, 0.97, 0.90], 0.84 + 0.14 * (g - 0.5) + 0.08 * f, 0.5 + 0.1 * f, 0.95)
        }
        Mat::Ash => {
            let g = fbm(u, v, 10, 5, 171);
            let (_, b, id) = cells(u, v, 16, 172, 0.9);
            t([1.0, 0.97, 0.95], 0.45 + 0.4 * g + 0.15 * id * smooth(0.0, 0.2, b), g * 0.7 + 0.2 * id, 1.0)
        }
        Mat::Wax => {
            let g = fbm(u, v, 6, 4, 181);
            t([1.0; 3], 0.92 + 0.08 * g, 0.5 + 0.05 * g, 0.55)
        }
        Mat::Tile => {
            let (e, id, _) = courses(u, v, &[0.25, 0.25, 0.25, 0.25], 4, 0.0022, 191);
            let g = fbm(u, v, 5, 5, 192);
            let r = 1.0 - (fbm(u, v, 6, 5, 193) * 2.0 - 1.0).abs();
            let vein = smooth(0.93, 1.0, r);
            t([1.0, 0.98, 0.95], (0.62 + 0.22 * id + 0.2 * (g - 0.5) - 0.14 * vein) * (0.55 + 0.45 * e), e * 0.5 + id * 0.05, 0.55 + 0.2 * g)
        }
        Mat::Glow | Mat::Ground => t([1.0; 3], 1.0, 0.5, 1.0),
    }
}

/// Metres covered by one repeat of a material, and how deep its relief looks.
pub fn scale(m: Mat) -> (f32, f32) {
    match m {
        Mat::Ashlar => (3.2, 5.0),
        Mat::Carved => (1.6, 2.4),
        Mat::Rubble => (2.4, 7.0),
        Mat::Cobble => (2.0, 7.0),
        Mat::Earth => (3.0, 5.0),
        Mat::Grass => (2.6, 5.0),
        Mat::Rock => (6.0, 9.0),
        Mat::Wood => (1.2, 2.6),
        Mat::Bark => (1.4, 6.0),
        Mat::Bronze => (2.0, 1.4),
        Mat::Gilt => (0.8, 1.0),
        Mat::Iron => (0.7, 1.6),
        Mat::Cloth => (0.42, 2.0),
        Mat::Slate => (1.5, 2.0),
        Mat::Plaster => (2.8, 1.8),
        Mat::Paper => (0.5, 0.5),
        Mat::Ash => (0.9, 5.0),
        Mat::Wax => (0.5, 0.6),
        Mat::Tile => (3.0, 1.8),
        Mat::Glow | Mat::Ground => (1.0, 0.0),
    }
}

fn make(m: Mat) -> Layer {
    let n = SIZE;
    let mut albedo = vec![0u8; n * n * 4];
    let mut height = vec![0f32; n * n];
    let mut rough = vec![0f32; n * n];
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    for y in 0..n {
        for x in 0..n {
            let p = texel(m, x as f32 / n as f32, y as f32 / n as f32);
            let i = y * n + x;
            height[i] = p.h;
            rough[i] = p.rough;
            for k in 0..3 {
                albedo[i * 4 + k] = b(p.c[k].max(0.0).powf(0.85));
            }
            albedo[i * 4 + 3] = b(p.h);
        }
    }
    let (metres, relief) = scale(m);
    let mut surface = vec![0u8; n * n * 4];
    let at = |x: usize, y: usize| height[(y % n) * n + x % n];
    let k = relief * 0.01 / (metres / n as f32);
    for y in 0..n {
        for x in 0..n {
            let i = y * n + x;
            let dx = (at(x + 1, y) - at(x + n - 1, y)) * 0.5 * k;
            let dy = (at(x, y + 1) - at(x, y + n - 1)) * 0.5 * k;
            let l = (dx * dx + dy * dy + 1.0).sqrt();
            let around = (at(x + 4, y) + at(x + n - 4, y) + at(x, y + 4) + at(x, y + n - 4)) * 0.25;
            let cav = (1.0 - (around - height[i]).max(0.0) * 2.2).clamp(0.0, 1.0);
            surface[i * 4] = b(-dx / l * 0.5 + 0.5);
            surface[i * 4 + 1] = b(-dy / l * 0.5 + 0.5);
            surface[i * 4 + 2] = b(rough[i]);
            surface[i * 4 + 3] = b(cav);
        }
    }
    Layer { albedo, surface }
}

pub fn all() -> Vec<Layer> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out: Vec<std::sync::Mutex<Option<Layer>>> = (0..Mat::LAYERS).map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |v| v.get()).min(12) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if i >= Mat::LAYERS {
                    break;
                }
                *out[i].lock().unwrap() = Some(make(Mat::from_u32(i as u32)));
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

/// Halve an image, averaging. `srgb` channels are averaged as light.
pub fn half(src: &[u8], n: usize, srgb: bool) -> Vec<u8> {
    let m = (n / 2).max(1);
    let mut out = vec![0u8; m * m * 4];
    for y in 0..m {
        for x in 0..m {
            for k in 0..4 {
                let mut s = 0.0;
                for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let v = src[(((y * 2 + b) % n) * n + (x * 2 + a) % n) * 4 + k] as f32 / 255.0;
                    s += if srgb && k < 3 { v.powf(2.2) } else { v };
                }
                s *= 0.25;
                let s = if srgb && k < 3 { s.powf(1.0 / 2.2) } else { s };
                out[(y * m + x) * 4 + k] = (s * 255.0 + 0.5) as u8;
            }
        }
    }
    out
}
