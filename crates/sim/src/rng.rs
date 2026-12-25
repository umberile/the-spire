//! Repeatable randomness and noise. Nothing here reads a clock.

use glam::{Vec2, Vec3};

/// Small, fast, repeatable random numbers (splitmix64).
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03)
    }
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// 0..1
    pub fn f(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    /// -1..1
    pub fn s(&mut self) -> f32 {
        self.f() * 2.0 - 1.0
    }
    pub fn int(&mut self, n: usize) -> usize {
        (self.next_u64() % n.max(1) as u64) as usize
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
}

fn hash3(x: i32, y: i32, z: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8DA6_B343)
        ^ (y as u32).wrapping_mul(0xD816_3841)
        ^ (z as u32).wrapping_mul(0xCB1A_B31F);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5BD1_E995);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 14)
}

pub fn hash01(x: i32, y: i32, z: i32) -> f32 {
    (hash3(x, y, z) >> 8) as f32 / (1u32 << 24) as f32
}

fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// Value noise, -1..1.
pub fn noise3(p: Vec3) -> f32 {
    let f = p.floor();
    let (i, j, k) = (f.x as i32, f.y as i32, f.z as i32);
    let t = p - f;
    let (u, v, w) = (fade(t.x), fade(t.y), fade(t.z));
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let c = |a, b, c| hash01(i + a, j + b, k + c);
    let x00 = l(c(0, 0, 0), c(1, 0, 0), u);
    let x10 = l(c(0, 1, 0), c(1, 1, 0), u);
    let x01 = l(c(0, 0, 1), c(1, 0, 1), u);
    let x11 = l(c(0, 1, 1), c(1, 1, 1), u);
    l(l(x00, x10, v), l(x01, x11, v), w) * 2.0 - 1.0
}

pub fn noise2(p: Vec2, seed: i32) -> f32 {
    let f = p.floor();
    let (i, j) = (f.x as i32, f.y as i32);
    let t = p - f;
    let (u, v) = (fade(t.x), fade(t.y));
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let c = |a, b| hash01(i + a, j + b, seed);
    l(l(c(0, 0), c(1, 0), u), l(c(0, 1), c(1, 1), u), v) * 2.0 - 1.0
}

pub fn fbm2(mut p: Vec2, seed: i32, octaves: i32) -> f32 {
    let (mut a, mut s, mut n) = (0.5, 0.0, 0.0);
    for o in 0..octaves {
        s += noise2(p, seed + o * 17) * a;
        n += a;
        a *= 0.5;
        p = Vec2::new(p.x * 1.62 + p.y * 1.17, p.y * 1.62 - p.x * 1.17) + Vec2::splat(3.7);
    }
    s / n
}

pub fn fbm3(mut p: Vec3, octaves: i32) -> f32 {
    let (mut a, mut s, mut n) = (0.5, 0.0, 0.0);
    for _ in 0..octaves {
        s += noise3(p) * a;
        n += a;
        a *= 0.5;
        p = p * 2.03 + Vec3::new(5.1, 1.7, 9.2);
    }
    s / n
}

pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
