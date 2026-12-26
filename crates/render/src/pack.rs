//! How surfaces are kept on disk: a small picture format of our own.
//!
//! Each channel is cut into 8 by 8 blocks, turned into waves, rounded, and
//! written with an adaptive coder that learns as it goes. Height is kept much
//! more finely than colour, because the way a surface catches the light is
//! worked out from it. The bake tool writes these and the game reads them.

const MAGIC: &[u8; 4] = b"SPM1";
const HALF: u16 = 1 << 11;

/// One square channel, 0..1.
pub struct Plane {
    pub n: usize,
    pub v: Vec<f32>,
}

/// One surface as it is kept.
pub struct Surface {
    pub n: usize,
    /// Metres across one repeat, and metres from its lowest point to its highest.
    pub metres: f32,
    pub relief: f32,
    /// Brightness and two colour differences, display-encoded; the last two are half size.
    pub y: Plane,
    pub cb: Plane,
    pub cr: Plane,
    pub height: Plane,
    /// Half size.
    pub rough: Plane,
}

struct Enc {
    low: u64,
    range: u32,
    cache: u8,
    pending: u64,
    out: Vec<u8>,
}
impl Enc {
    fn new() -> Enc {
        Enc { low: 0, range: u32::MAX, cache: 0, pending: 1, out: vec![] }
    }
    fn shift(&mut self) {
        if self.low < 0xFF00_0000 || self.low > 0xFFFF_FFFF {
            let carry = (self.low >> 32) as u8;
            let mut c = self.cache;
            while self.pending > 0 {
                self.out.push(c.wrapping_add(carry));
                c = 0xFF;
                self.pending -= 1;
            }
            self.cache = (self.low >> 24) as u8;
        }
        self.pending += 1;
        self.low = (self.low & 0x00FF_FFFF) << 8;
    }
    fn bit(&mut self, p: &mut u16, b: bool) {
        let bound = (self.range >> 12) * *p as u32;
        if b {
            self.low += bound as u64;
            self.range -= bound;
            *p -= *p >> 5;
        } else {
            self.range = bound;
            *p += (4096 - *p) >> 5;
        }
        while self.range < 1 << 24 {
            self.range <<= 8;
            self.shift();
        }
    }
    fn finish(mut self) -> Vec<u8> {
        for _ in 0..5 {
            self.shift();
        }
        self.out
    }
}

struct Dec<'a> {
    code: u32,
    range: u32,
    src: &'a [u8],
    at: usize,
}
impl<'a> Dec<'a> {
    fn new(src: &'a [u8]) -> Dec<'a> {
        let mut d = Dec { code: 0, range: u32::MAX, src, at: 1 };
        for _ in 0..4 {
            d.code = d.code << 8 | d.next();
        }
        d
    }
    #[inline]
    fn next(&mut self) -> u32 {
        let b = self.src.get(self.at).copied().unwrap_or(0);
        self.at += 1;
        b as u32
    }
    #[inline]
    fn bit(&mut self, p: &mut u16) -> bool {
        let bound = (self.range >> 12) * *p as u32;
        let b = self.code >= bound;
        if b {
            self.code -= bound;
            self.range -= bound;
            *p -= *p >> 5;
        } else {
            self.range = bound;
            *p += (4096 - *p) >> 5;
        }
        while self.range < 1 << 24 {
            self.range <<= 8;
            self.code = self.code << 8 | self.next();
        }
        b
    }
}

/// Either end of the same conversation, so that the two can never disagree.
trait Coder {
    fn bit(&mut self, p: &mut u16, b: bool) -> bool;
}
impl Coder for Enc {
    fn bit(&mut self, p: &mut u16, b: bool) -> bool {
        Enc::bit(self, p, b);
        b
    }
}
impl Coder for Dec<'_> {
    #[inline]
    fn bit(&mut self, p: &mut u16, _: bool) -> bool {
        Dec::bit(self, p)
    }
}

/// What the coder has learnt about one channel.
struct Model {
    end: Box<[[u16; 64]; 3]>,
    zero: Box<[[[u16; 3]; 16]; 3]>,
    more: Box<[[u16; 18]; 16]>,
    low: [[u16; 16]; 16],
    sign: u16,
}
impl Model {
    fn new() -> Model {
        Model { end: Box::new([[HALF; 64]; 3]), zero: Box::new([[[HALF; 3]; 16]; 3]), more: Box::new([[HALF; 18]; 16]), low: [[HALF; 16]; 16], sign: HALF }
    }
}

const ZIG: [u8; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];
fn band(k: usize) -> usize {
    match k {
        0..=7 => k,
        8..=9 => 8,
        10..=14 => 9,
        15..=20 => 10,
        21..=27 => 11,
        28..=35 => 12,
        36..=44 => 13,
        45..=54 => 14,
        _ => 15,
    }
}

fn number<C: Coder>(c: &mut C, m: &mut Model, b: usize, v: i32) -> i32 {
    // Size in unary, then the bits below the top one, then the sign.
    let a = v.unsigned_abs();
    let bits = 32 - a.leading_zeros();
    let mut n = 1u32;
    while n < 18 && c.bit(&mut m.more[b][n as usize - 1], n < bits) {
        n += 1;
    }
    let mut x = 1u32;
    for i in (0..n - 1).rev() {
        let half = &mut m.low[b][i.min(15) as usize];
        x = x << 1 | c.bit(half, a >> i & 1 == 1) as u32;
    }
    let neg = c.bit(&mut m.sign, v < 0);
    // Signs are a coin toss: never let the model drift.
    m.sign = HALF;
    if neg { -(x as i32) } else { x as i32 }
}

/// Send one block across. `near` says how busy the neighbours were.
fn block<C: Coder>(c: &mut C, m: &mut Model, q: &mut [i32; 64], near: usize) -> usize {
    let last = q.iter().rposition(|v| *v != 0).map_or(0, |k| k + 1);
    let mut busy = 0;
    let mut before = 0usize;
    let mut k = 0;
    while k < 64 {
        // After a zero there is always more to come.
        if (k == 0 || before > 0) && !c.bit(&mut m.end[near][k], k < last) {
            break;
        }
        if c.bit(&mut m.zero[near][band(k)][before.min(2)], q[k] != 0) {
            q[k] = number(c, m, band(k), q[k]);
            before = if q[k].abs() > 1 { 2 } else { 1 };
            busy += 1;
        } else {
            before = 0;
        }
        k += 1;
    }
    busy
}

fn cosines() -> [[f32; 8]; 8] {
    std::array::from_fn(|k| {
        std::array::from_fn(|x| {
            let s = if k == 0 { (0.125f32).sqrt() } else { 0.5 };
            s * (std::f32::consts::PI * (2 * x + 1) as f32 * k as f32 / 16.0).cos()
        })
    })
}

/// Coarser steps for finer waves, `lean` times over at the far corner.
fn steps(step: f32, lean: f32) -> [f32; 64] {
    std::array::from_fn(|k| {
        let (x, y) = (ZIG[k] as usize % 8, ZIG[k] as usize / 8);
        step * (1.0 + (lean - 1.0) * (x + y) as f32 / 14.0)
    })
}

impl Plane {
    fn write(&self, out: &mut Vec<u8>, step: f32, lean: f32) {
        let cs = cosines();
        let st = steps(step, lean);
        let w = self.n / 8;
        let mut e = Enc::new();
        let mut m = Model::new();
        let mut above = vec![0usize; w];
        let mut dc_up = vec![0i32; w];
        for by in 0..w {
            let (mut left, mut dc) = (0usize, dc_up[0]);
            for bx in 0..w {
                let mut t = [0f32; 64];
                for y in 0..8 {
                    for k in 0..8 {
                        t[y * 8 + k] = (0..8).map(|x| (self.v[(by * 8 + y) * self.n + bx * 8 + x] - 0.5) * cs[k][x]).sum();
                    }
                }
                let mut q = [0i32; 64];
                for (k, v) in q.iter_mut().enumerate() {
                    let (x, y) = (ZIG[k] as usize % 8, ZIG[k] as usize / 8);
                    let f: f32 = (0..8).map(|i| t[i * 8 + x] * cs[y][i]).sum::<f32>() / st[k];
                    // Lean towards nothing: a wave barely there is not worth its keep.
                    *v = if k == 0 { f.round() as i32 } else { (f.abs() + 0.36).floor().copysign(f) as i32 };
                }
                let own = q[0];
                q[0] -= dc;
                dc = own;
                if bx + 1 < w && bx == 0 {
                    dc_up[0] = own;
                }
                let near = [0, 1, 1, 1, 1, 1, 1, 2][((left + above[bx]) / 3).min(7)];
                left = block(&mut e, &mut m, &mut q, near);
                above[bx] = left;
            }
        }
        let b = e.finish();
        out.extend((b.len() as u32).to_le_bytes());
        out.extend(step.to_le_bytes());
        out.extend(lean.to_le_bytes());
        out.extend(b);
    }

    fn read(src: &[u8], at: &mut usize, n: usize) -> Option<Plane> {
        let word = |at: &mut usize| -> Option<[u8; 4]> {
            let b = src.get(*at..*at + 4)?.try_into().ok()?;
            *at += 4;
            Some(b)
        };
        let len = u32::from_le_bytes(word(at)?) as usize;
        let (step, lean) = (f32::from_le_bytes(word(at)?), f32::from_le_bytes(word(at)?));
        let mut d = Dec::new(src.get(*at..*at + len)?);
        *at += len;
        let cs = cosines();
        let st = steps(step, lean);
        let w = n / 8;
        let mut v = vec![0f32; n * n];
        let mut m = Model::new();
        let mut above = vec![0usize; w];
        let mut first = 0;
        for by in 0..w {
            let (mut left, mut dc) = (0usize, first);
            for bx in 0..w {
                let mut q = [0i32; 64];
                let near = [0, 1, 1, 1, 1, 1, 1, 2][((left + above[bx]) / 3).min(7)];
                left = block(&mut d, &mut m, &mut q, near);
                above[bx] = left;
                q[0] = q[0].wrapping_add(dc);
                dc = q[0];
                if bx == 0 {
                    first = dc;
                }
                // Columns with nothing in them are common; skip them.
                let mut f = [0f32; 64];
                let mut used = 0u8;
                for k in 0..64 {
                    if q[k] != 0 {
                        f[ZIG[k] as usize] = q[k] as f32 * st[k];
                        used |= 1 << (ZIG[k] % 8);
                    }
                }
                let mut t = [0f32; 64];
                for x in 0..8 {
                    if used >> x & 1 == 0 {
                        continue;
                    }
                    for k in 0..8 {
                        let c = f[k * 8 + x];
                        if c != 0.0 {
                            for y in 0..8 {
                                t[y * 8 + x] += c * cs[k][y];
                            }
                        }
                    }
                }
                for y in 0..8 {
                    let row = &mut v[(by * 8 + y) * n + bx * 8..][..8];
                    for k in 0..8 {
                        let c = t[y * 8 + k];
                        for x in 0..8 {
                            row[x] += c * cs[k][x];
                        }
                    }
                    for p in row {
                        *p += 0.5;
                    }
                }
            }
        }
        Some(Plane { n, v })
    }
}

impl Surface {
    /// `fine` below 1 keeps more; above 1 keeps less.
    pub fn write(&self, fine: f32) -> Vec<u8> {
        let mut out = MAGIC.to_vec();
        out.extend((self.n as u32).to_le_bytes());
        out.extend(self.metres.to_le_bytes());
        out.extend(self.relief.to_le_bytes());
        // Height is rounded by how steep it can make the surface look, not by
        // how high it is.
        let texel = self.metres / self.n as f32;
        let h = (0.16 * texel / self.relief.max(1e-6)).clamp(0.0006, 0.05);
        self.y.write(&mut out, 0.055 * fine, 2.2);
        self.cb.write(&mut out, 0.060 * fine, 2.5);
        self.cr.write(&mut out, 0.060 * fine, 2.5);
        self.height.write(&mut out, h * fine, 1.6);
        self.rough.write(&mut out, 0.10 * fine, 2.5);
        out
    }

    pub fn read(src: &[u8]) -> Option<Surface> {
        if src.get(..4)? != MAGIC {
            return None;
        }
        let f = |i: usize| -> Option<[u8; 4]> { src.get(i..i + 4)?.try_into().ok() };
        let n = u32::from_le_bytes(f(4)?) as usize;
        if !n.is_multiple_of(16) || n > 4096 || n == 0 {
            return None;
        }
        let (metres, relief) = (f32::from_le_bytes(f(8)?), f32::from_le_bytes(f(12)?));
        let mut at = 16;
        let y = Plane::read(src, &mut at, n)?;
        let cb = Plane::read(src, &mut at, n / 2)?;
        let cr = Plane::read(src, &mut at, n / 2)?;
        let height = Plane::read(src, &mut at, n)?;
        let rough = Plane::read(src, &mut at, n / 2)?;
        Some(Surface { n, metres, relief, y, cb, cr, height, rough })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_goes_in_comes_out() {
        let n = 128;
        let f = |n: usize, k: f32| Plane {
            n,
            v: (0..n * n)
                .map(|i| {
                    let (x, y) = ((i % n) as f32 / n as f32, (i / n) as f32 / n as f32);
                    0.5 + 0.22 * (x * 40.0 * k).sin() * (y * 23.0).cos() + if x > 0.5 { 0.2 } else { -0.1 } + 0.05 * (x * 900.0 + y * 700.0).sin()
                })
                .collect(),
        };
        let s = Surface { n, metres: 1.0, relief: 0.02, y: f(n, 1.0), cb: f(n / 2, 0.4), cr: f(n / 2, 0.6), height: f(n, 1.3), rough: f(n / 2, 0.8) };
        let b = s.write(1.0);
        assert!(b.len() < n * n * 3, "{} bytes", b.len());
        let r = Surface::read(&b).unwrap();
        for (a, b, tol) in [(&s.y, &r.y, 0.03), (&s.cb, &r.cb, 0.035), (&s.cr, &r.cr, 0.035), (&s.height, &r.height, 0.02), (&s.rough, &r.rough, 0.05)] {
            let e = a.v.iter().zip(&b.v).map(|(a, b)| (a - b) * (a - b)).sum::<f32>() / a.v.len() as f32;
            assert!(e.sqrt() < tol, "off by {}", e.sqrt());
        }
        // Damaged files are refused or come out wrong, but never crash.
        for cut in [3, 10, 40, b.len() / 2] {
            let _ = Surface::read(&b[..cut]);
        }
        let mut bad = b.clone();
        for i in (16..bad.len()).step_by(37) {
            bad[i] ^= 0x5A;
        }
        let _ = Surface::read(&bad);
    }
}
