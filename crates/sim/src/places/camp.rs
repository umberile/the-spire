//! The people in the valley's two camps. Anybody who will talk is met at arm's
//! length, so each has a face, hands and clothes of their own; the rest are
//! seen from the road, or from behind. Flesh is sculpted; cloaks and hoods are
//! cloth, laid over whoever is inside and let hang.

use super::exchange::clerk::{blend, fold, hand, hollow, paint, SKIN};
use super::figures::ball;
use super::props;
use crate::geo::*;
use crate::rng::{fbm3, mix, noise3, smooth, Rng};
use crate::sdf::*;
use glam::{Affine3A, Mat3, Quat, Vec3};
use std::f32::consts::{PI, TAU};

type C3 = [f32; 3];

/// Somebody, facing +z with the ground at y = 0, and where their face is.
pub struct Soul {
    pub mesh: Mesh,
    pub face: Vec3,
}

/// What makes one face different from the next. The sizes are what is added
/// to an ordinary one, in metres.
struct Look {
    skin: C3,
    flush: C3,
    iris: C3,
    seed: f32,
    /// Lines, bags and slack: 0 at twenty, 1 at seventy.
    old: f32,
    /// How far the cheeks and temples have gone in.
    thin: f32,
    jaw: f32,
    long: f32,
    nose: f32,
    hook: f32,
    /// How wide the eyes are open. 1 is wide awake.
    lids: f32,
    /// Where they look: across and up, in radians.
    gaze: (f32, f32),
    /// Corners of the mouth, up or down, and how far the lips are parted.
    smile: f32,
    lips: f32,
    /// Shadow of a beard, and of a head that was shaved last week.
    stubble: f32,
    crop: f32,
    hair: C3,
}

const PLAIN: Look = Look {
    skin: [0.40, 0.245, 0.170],
    flush: [0.47, 0.18, 0.125],
    iris: [0.13, 0.10, 0.06],
    seed: 1.0,
    old: 0.3,
    thin: 0.3,
    jaw: 0.0,
    long: 0.0,
    nose: 0.0,
    hook: 0.0,
    lids: 0.8,
    gaze: (0.0, 0.0),
    smile: 0.0,
    lips: 0.0,
    stubble: 0.0,
    crop: 0.0,
    hair: [0.06, 0.045, 0.035],
};

const EYE: Vec3 = Vec3::new(0.0315, 0.1690, 0.0690);

impl Look {
    /// The opening of an eye seen from in front: how far outside it.
    fn slit(&self, e: Vec3) -> f32 {
        let x = (e.x / 0.0140).clamp(-1.0, 1.0);
        let k = 1.0 - x * x;
        let (hi, lo) = (0.0046 * self.lids * k.powf(0.70), -0.0034 * (0.5 + 0.5 * self.lids) * k.powf(0.85));
        (e.y - hi).max(lo - e.y).max(e.x.abs() - 0.0140)
    }

    /// From the middle of the nearer eye, as if it were the one at +x.
    fn eye(p: Vec3) -> Vec3 {
        v3(p.x.abs() - EYE.x, p.y - EYE.y, p.z - EYE.z)
    }

    /// The head and neck, from the base of the neck. Chin to crown is about
    /// 0.23 and the eyes are level at 0.169.
    fn skull(&self, p: Vec3) -> f32 {
        // Nobody is the same on both sides.
        let p = p + v3(0.0016 * (p.y * 31.0 + self.seed).sin(), 0.0012 * (p.x * 27.0 + self.seed * 2.0).sin(), 0.0);
        let q = v3(p.x.abs(), p.y, p.z);
        let (old, thin) = (self.old, self.thin);
        let mut d = ellipsoid(q, v3(0.0, 0.194, -0.006), v3(0.0735, 0.090, 0.0920));
        d = smin(d, ellipsoid(q, v3(0.0, 0.226, -0.014), v3(0.0680, 0.0560, 0.0830)), 0.030);
        if d > 0.14 {
            return d;
        }
        // Jaw and chin.
        d = smin(d, ellipsoid(q, v3(0.0, 0.118, 0.020), v3(0.050 + self.jaw, 0.056, 0.060)), 0.032);
        let chin = 0.071 - self.long;
        d = smin(d, limb(q, v3(0.0545 + self.jaw, 0.128, -0.006), v3(0.017, chin, 0.066), 0.0150, 0.0120), 0.026);
        d = smin(d, ellipsoid(q, v3(0.0, chin, 0.0745), v3(0.0170, 0.0125, 0.0130)), 0.016);
        // Neck, with the cords in it.
        d = smin(d, limb(q, v3(0.0, 0.11, -0.022), v3(0.0, -0.03, -0.022), 0.049 - 0.004 * thin, 0.055), 0.018);
        d = smin(d, limb(q, v3(0.052, 0.120, -0.022), v3(0.012, -0.012, 0.026), 0.0075, 0.0085), 0.016);
        d = smin(d, ellipsoid(q, v3(0.0, 0.040, 0.026), v3(0.0085, 0.013, 0.010 + 0.004 * thin)), 0.012);
        // Temples, sockets and the hollows of the cheeks.
        d = smax(d, -ellipsoid(q, v3(0.092 - 0.004 * thin, 0.196, 0.045), v3(0.022, 0.034, 0.036)), 0.022);
        d = smax(d, -ellipsoid(q, v3(0.0325, 0.1685, 0.1005 - 0.002 * thin), v3(0.0232, 0.0165, 0.0232)), 0.016);
        d = smax(d, -ellipsoid(q, v3(0.0760 - 0.0080 * thin, 0.1140, 0.0480), v3(0.0170, 0.0260, 0.0300)), 0.024);
        if p.z < 0.030 {
            return self.ear(q, d) - 0.0007 * (fbm3(p * 120.0, 2) - 0.5);
        }
        // Brow and cheekbones, and what has slid off them.
        d = smin(d, limb(q, v3(0.010, 0.1885, 0.0812), v3(0.046, 0.1900, 0.0640), 0.0072, 0.0060), 0.014);
        d = smin(d, ellipsoid(q, v3(0.0460, 0.1455, 0.0530), v3(0.0190, 0.0115, 0.0195)), 0.018);
        d = smin(d, ellipsoid(q, v3(0.0340, 0.1200 - 0.004 * old, 0.0555 - 0.006 * thin), v3(0.0170, 0.0230, 0.0190)), 0.022);
        // Nose.
        let tip = v3(0.0, 0.1395 - 0.004 * self.hook, 0.1035 + self.nose);
        let bridge = v3(0.0, 0.1600, 0.0955 + 0.5 * self.nose + 0.0030 * self.hook);
        d = smin(d, limb(q, v3(0.0, 0.1795, 0.0840), bridge, 0.0066, 0.0070), 0.012);
        d = smin(d, limb(q, bridge, tip, 0.0068, 0.0092), 0.008);
        d = smin(d, ellipsoid(q, v3(0.0108, 0.1360, 0.0930 + 0.6 * self.nose), v3(0.0068, 0.0062, 0.0098)), 0.007);
        d = smax(d, -ellipsoid(q, v3(0.0064, 0.1288, 0.0980 + 0.7 * self.nose), v3(0.0034, 0.0036, 0.0052)), 0.003);
        // From the nose to the corner of the mouth, deeper every year.
        let line = limb(q, v3(0.0165, 0.1380, 0.0895 + 0.002 * (1.0 - old)), v3(0.0300, 0.1040, 0.0790 + 0.002 * (1.0 - old)), 0.0016, 0.0012);
        d = smax(d, -line, 0.008);
        // The mouth: what is under it, two lips, and the line between.
        d = smin(d, ellipsoid(q, v3(0.0, 0.1030, 0.0735), v3(0.0235, 0.0170, 0.0165)), 0.016);
        let corner = 0.1035 + self.smile;
        let full = 1.0 - 0.45 * old;
        d = smin(d, limb(q, v3(0.0035, 0.1075, 0.0885), v3(0.0205, corner + 0.0010, 0.0800), 0.0042 * full, 0.0018), 0.0050);
        d = smin(d, limb(q, v3(0.0, 0.0985 - self.lips, 0.0878), v3(0.0185, corner - 0.0015, 0.0800), 0.0050 * full, 0.0020), 0.0050);
        let gape = 0.0010 + self.lips * smooth(0.020, 0.0, q.x);
        d = smax(d, -limb(q, v3(0.0, 0.1033 - 0.5 * self.lips, 0.0945), v3(0.0235, corner, 0.0815), gape, 0.0008), 0.0024);
        d = smax(d, -ellipsoid(q, v3(0.0, 0.0885, 0.0960), v3(0.0160, 0.0036, 0.0075)), 0.009);
        d = smax(d, -limb(q, v3(0.0, 0.1240, 0.0975), v3(0.0, 0.1140, 0.0955), 0.0018, 0.0022), 0.005);
        // Lids, the crease above them and the bags below.
        let e = Self::eye(p);
        d = smin(d, ellipsoid(e, v3(0.001, -0.0125, 0.0066), v3(0.0130, 0.0040, 0.0040 + 0.0016 * old)), 0.011);
        let lid = smax(sphere(e, Vec3::ZERO, 0.0150), -self.slit(e).max(-e.z), 0.0012);
        d = smin(d, lid, 0.0032);
        let over = (v3(e.x / 0.0165, (e.y - 0.0015) / 0.0085, 0.0).length() - 1.0) * 0.0085;
        d += 0.0012 * smooth(0.0018, 0.0, over.abs()) * smooth(0.0, 0.004, e.y) * smooth(0.0, 0.006, e.z);
        if old > 0.15 {
            let (r, a) = (v3(e.x - 0.0150, e.y, 0.0).length(), e.y.atan2(e.x - 0.0150));
            d += 0.0011 * old * smooth(0.6, 1.0, (a * 6.5).cos()) * smooth(0.0, 0.004, r) * smooth(0.024, 0.012, r) * smooth(1.25, 0.95, a.abs());
            let brow = p.y + 0.0020 * (p.x * 70.0 + self.seed).sin() + 0.12 * p.x * p.x;
            d += 0.0011 * old * smooth(0.45, 1.0, (brow * TAU / 0.0085).cos()) * smooth(0.202, 0.207, p.y) * smooth(0.232, 0.224, p.y) * smooth(0.055, 0.035, q.x) * smooth(0.02, 0.05, p.z);
        }
        self.ear(q, d) - 0.0007 * (fbm3(p * 120.0, 2) - 0.5)
    }

    /// A leaf with a rolled edge and a hollow in it.
    fn ear(&self, q: Vec3, mut d: f32) -> f32 {
        if q.x > 0.055 {
            let turn = Quat::from_rotation_y(-0.42) * Quat::from_rotation_x(-0.18);
            let k = turn.inverse() * (q - v3(0.0775, 0.1590, -0.0100));
            let lobe = 1.0 - 0.25 * smooth(0.0, -0.03, k.y);
            let leaf = ellipsoid(k, Vec3::ZERO, v3(0.0048, 0.0315, 0.0185 * lobe));
            let ring = v3(k.x - 0.0030, (v3(0.0, k.y / 0.0275, k.z / (0.0150 * lobe)).length() - 1.0) * 0.0170, 0.0).length() - 0.0030;
            let ear = smin(leaf, ring, 0.003);
            let ear = smax(ear, -ellipsoid(k, v3(0.0080, -0.0030, 0.0030), v3(0.0065, 0.0130, 0.0075)), 0.004);
            d = smin(d, ear, 0.005);
        }
        d
    }

    fn head(&self, g: &mut Geo, cell: f32, hidden: impl Fn(Vec3) -> bool) {
        let f = |p: Vec3| self.skull(p);
        let mut m = sculpt_near(v3(-0.096, -0.030, -0.106), v3(0.096, 0.302, 0.124), cell, 1.3, Mat::Wax, self.skin, &f);
        trim(&mut m, |p| p.y < -0.012 || hidden(p));
        for v in &mut m.verts {
            let (p, n) = (v.p(), v.n());
            let q = v3(p.x.abs(), p.y, p.z);
            let e = Self::eye(p);
            let near = |c: Vec3, r: f32| smooth(r, r * 0.25, q.distance(c));
            let blood = (0.45 * near(v3(0.043, 0.143, 0.071), 0.036)).max(0.95 * near(v3(0.0, 0.141, 0.110), 0.024)).max(0.8 * near(v3(0.083, 0.16, -0.01), 0.034));
            let mut c = blend(self.skin, self.flush, blood * (0.45 + 0.6 * fbm3(p * 55.0, 3)));
            let spots = smooth(0.62, 0.70, noise3(p * 190.0)) * smooth(0.45, 0.62, fbm3(p * 40.0, 2)) * 0.45 * self.old;
            c = blend(c, self.skin.map(|k| k * 0.55), spots);
            // A beard coming, or one that has been scraped at.
            let beard = smooth(0.128, 0.112, q.y - 0.35 * (q.x - 0.03).max(0.0)) * smooth(0.030, 0.055, q.y) * smooth(-0.012, 0.016, p.z);
            let lip = smooth(0.0040, 0.0005, limb(q, v3(0.0, 0.1030, 0.0890), v3(0.0195, 0.1035 + self.smile, 0.0790), 0.0062, 0.0020));
            let grain = 0.80 + 0.4 * noise3(p * 330.0);
            c = blend(c, self.hair, (self.stubble * beard * (1.0 - lip) * grain).clamp(0.0, 0.85));
            let scalp = smooth(0.205, 0.235, p.y + 0.55 * (0.045 - p.z).max(0.0) - 0.010 * noise3(p * 30.0)) * smooth(0.11, 0.13, p.y);
            c = blend(c, self.hair, self.crop * scalp);
            c = blend(c, blend(self.skin, self.flush, 0.85).map(|k| k * 0.80), 0.50 * lip);
            // Thin skin round the eyes; the wet edge, and the lashes on it.
            c = blend(c, blend(self.skin, [0.16, 0.075, 0.075], 0.55), 0.60 * smooth(0.0240, 0.0140, e.length()));
            if e.z > 0.0 {
                let edge = self.slit(e);
                c = blend(c, [0.340, 0.130, 0.100], 0.7 * smooth(0.0016, 0.0004, edge));
                if e.y > 0.0 {
                    c = blend(c, [0.045, 0.034, 0.028], 0.85 * smooth(0.0024, 0.0010, edge));
                }
            }
            // Brows are hairs, but there is something under the hairs.
            let brow = smooth(0.0055, 0.0015, (p.y - Self::brow(q.x)).abs()) * smooth(0.008, 0.014, q.x) * smooth(0.052, 0.042, q.x) * smooth(0.03, 0.05, p.z);
            c = blend(c, self.hair, 0.45 * brow);
            let tone = mix(0.88 + 0.24 * fbm3(p * 70.0, 3), 1.0, (scalp * self.crop * 1.6).min(1.0)) * (1.0 - 0.60 * hollow(&f, p, n));
            paint(v, c.map(|c| c * tone));
            v.mat |= DULL;
        }
        thin(&mut m, 0.00028);
        g.add(&m);
        for s in [-1.0f32, 1.0] {
            let at = EYE * v3(s, 1.0, 1.0);
            g.at(at, |g| {
                g.mat(Mat::Wax, [1.0; 3]);
                let first = g.mesh.verts.len();
                let ring: Vec<_> = (0..=22)
                    .map(|i| {
                        let a = i as f32 / 22.0 * 1.65;
                        // The clear part stands out in front of the iris.
                        let r = 0.0131 + 0.0007 * smooth(0.55, 0.0, a);
                        v2(a.sin() * r, a.cos() * r)
                    })
                    .rev()
                    .collect();
                let look = Quat::from_rotation_y(self.gaze.0 - 0.02 * s) * Quat::from_rotation_x(-self.gaze.1);
                g.place(Vec3::ZERO, look * Quat::from_rotation_x(PI * 0.5), |g| g.lathe(&ring, 28));
                let back = (g.xf() * Affine3A::from_quat(look)).inverse();
                let upright = g.xf().inverse();
                for v in &mut g.mesh.verts[first..] {
                    let (p, w) = (back.transform_point3(v.p()), upright.transform_point3(v.p()));
                    let (r, a) = (v2(p.x, p.y).length(), p.y.atan2(p.x));
                    let white = blend([0.45, 0.415, 0.370], [0.42, 0.25, 0.20], smooth(0.008, 0.013, w.x.abs()) * 0.8);
                    let rays = 0.72 + 0.55 * noise3(v3(a.cos() * 9.0, a.sin() * 9.0, r * 260.0));
                    let mut k = blend(self.iris.map(|c| c * rays), white, smooth(0.0056, 0.0064, r));
                    k = blend(k, [0.030, 0.034, 0.036], 0.85 * smooth(0.0013, 0.0, (r - 0.0057).abs()));
                    k = blend([0.004, 0.004, 0.005], k, smooth(0.0021, 0.0027, r));
                    let shade = 1.0 - 0.66 * smooth(-0.0010, 0.0044 * self.lids, w.y) - 0.20 * smooth(-0.0020, -0.0046, w.y);
                    paint(v, k.map(|c| c * shade));
                }
            });
        }
        self.brows(g, 150);
    }

    fn brow(x: f32) -> f32 {
        let t = (x - 0.0105) / 0.0390;
        0.1895 + 0.0060 * (t * 2.4).sin() - 0.0050 * t * t
    }

    /// On to the skin from somewhere outside it.
    fn onto(&self, mut p: Vec3, dir: Vec3) -> Vec3 {
        for _ in 0..24 {
            p += dir * self.skull(p).clamp(-0.02, 0.03) * 0.8;
        }
        p
    }

    fn brows(&self, g: &mut Geo, n: usize) {
        let mut r = Rng::new(9 + self.seed as u64);
        for i in 0..n {
            let s = if i % 2 == 0 { 1.0f32 } else { -1.0 };
            let t = r.f();
            let x = 0.0105 + 0.0390 * t;
            let root = self.onto(v3(s * x, Self::brow(x) + r.range(-0.0030, 0.0030) * (1.15 - 0.7 * t), 0.115), Vec3::NEG_Z);
            let wild = 0.6 + 0.6 * self.old;
            let l = r.range(0.007, 0.0125) * (1.0 - 0.25 * t) * wild;
            let dir = v3(s * (0.55 + 0.75 * t), 0.60 - 0.95 * t + r.range(-0.2, 0.2), 0.10 + 0.22 * self.old - 0.45 * t).normalize();
            let end = root + dir * l;
            g.mat(Mat::Cloth, self.hair.map(|h| h * r.range(0.6, 1.1)));
            hair(g, [root - Vec3::Z * 0.001, root + v3(0.0, 0.0008, 0.0016), root.lerp(end, 0.6) + Vec3::Z * 0.0010, end], 0.00055);
        }
    }

    /// Hair that lies on the head: as thick as `thick` says at each place, and
    /// combed along lines of equal `comb`.
    fn pelt(&self, g: &mut Geo, cell: f32, lo: Vec3, hi: Vec3, thick: &(dyn Fn(Vec3) -> f32 + Sync), comb: &(dyn Fn(Vec3) -> f32 + Sync)) {
        let f = |p: Vec3| {
            let t = thick(p);
            let d = self.skull(p) - t;
            let c = comb(p) + 0.8 * noise3(p * 24.0);
            d + 0.30 * t.max(0.0) * (1.0 - fold(c)) + 0.0011 * (c * 9.0 * PI + 3.0 * noise3(p * 60.0)).sin()
        };
        let mut m = sculpt_near(lo, hi, cell, 1.3, Mat::Cloth, self.hair, &f);
        for v in &mut m.verts {
            let (p, n) = (v.p(), v.n());
            let c = comb(p) + 0.8 * noise3(p * 24.0);
            let streak = 0.72 + 0.5 * noise3(v3(c * 5.0, 0.0, self.seed)) + 0.18 * (c * 9.0 * PI).sin();
            paint(v, self.hair.map(|h| h * streak * (1.0 - 0.6 * hollow(&f, p, n))));
            v.mat |= DULL;
        }
        thin(&mut m, 0.0007);
        g.add(&m);
    }

    fn hand(&self, g: &mut Geo, m: &Mesh, side: f32, at: Vec3, fingers: Vec3, back: Vec3) {
        // The pattern is the hand at -x, thumb inwards; the other is its mirror.
        let first = g.mesh.verts.len();
        g.place(at, facing(fingers, back), |g| g.with(Affine3A::from_scale(v3(-side, 1.0, 1.0)), |g| g.add(m)));
        for v in &mut g.mesh.verts[first..] {
            for k in 0..3 {
                v.color[k] = (v.color[k] as f32 * (self.skin[k] / SKIN[k])).min(255.0) as u8;
            }
        }
    }
}

/// Leave out what nobody will ever see: what is inside a hat or under a cloak.
fn trim(m: &mut Mesh, hidden: impl Fn(Vec3) -> bool) {
    let gone: Vec<bool> = m.verts.iter().map(|v| hidden(v.p())).collect();
    m.idx = m.idx.chunks_exact(3).filter(|t| !t.iter().all(|i| gone[*i as usize])).flatten().copied().collect();
    let mut to = vec![u32::MAX; m.verts.len()];
    let mut kept = vec![];
    for i in &mut m.idx {
        let k = &mut to[*i as usize];
        if *k == u32::MAX {
            *k = kept.len() as u32;
            kept.push(m.verts[*i as usize]);
        }
        *i = *k;
    }
    m.verts = kept;
}

/// The turn that points +z along `z` and leaves +y as near `y` as it can be.
fn facing(z: Vec3, y: Vec3) -> Quat {
    let z = z.normalize();
    let x = y.cross(z).normalize();
    Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z))
}

/// Hands, sculpted once: flat together, lying open, and round something.
pub struct Hands {
    flat: Mesh,
    slack: Mesh,
    grip: Mesh,
}

impl Hands {
    fn new() -> Self {
        let made = |bend: [[f32; 3]; 4], pinch: bool| {
            let mut g = Geo::default();
            hand(&mut g, Vec3::ZERO, Quat::IDENTITY, 1.0, bend, pinch.then_some(-1.0));
            // Nobody here is writing anything.
            let m = &mut g.mesh;
            m.idx = m.idx.chunks_exact(3).filter(|t| m.verts[t[0] as usize].mat != Mat::Slate as u32).flatten().copied().collect();
            // And the wrist is up a sleeve.
            trim(m, |p| p.z < -0.085);
            thin(m, 0.00028);
            g.mesh
        };
        std::thread::scope(|s| {
            let a = s.spawn(|| made([[0.03, 0.10, 0.06], [0.02, 0.10, 0.06], [0.03, 0.10, 0.06], [0.05, 0.12, 0.08]], false));
            let b = s.spawn(|| made([[0.22, 0.40, 0.22], [0.30, 0.48, 0.26], [0.36, 0.52, 0.30], [0.40, 0.55, 0.32]], false));
            let c = made([[0.55, 1.05, 0.75], [0.62, 1.15, 0.85], [0.66, 1.18, 0.85], [0.62, 1.20, 0.90]], true);
            Hands { flat: a.join().unwrap(), slack: b.join().unwrap(), grip: c }
        })
    }
}

/// One hair, or a lock of them, coming to a point.
fn hair(g: &mut Geo, at: [Vec3; 4], r: f32) {
    let point = |t: f32| {
        let s = 1.0 - t;
        at[0] * s * s * s + at[1] * 3.0 * s * s * t + at[2] * 3.0 * s * t * t + at[3] * t * t * t
    };
    const N: usize = 3;
    g.sheet(3, N, |i, j| {
        let t = j as f32 / N as f32;
        let along = (point((t + 0.02).min(1.0)) - point((t - 0.02).max(0.0))).normalize_or(Vec3::Y);
        let x = along.any_orthonormal_vector();
        let y = along.cross(x);
        let (s, c) = (i as f32 / 3.0 * TAU).sin_cos();
        let n = x * c + y * s;
        (point(t) + n * r * (1.0 - t * t * 0.94), n, v2(i as f32 * 0.002, t * 0.06))
    });
}

/// Cloth given as rows of points, `w` to a row, its face on the side `out`
/// points to. Darker in the folds; `thick` through, with a lining.
fn cloth(g: &mut Geo, w: usize, p: &[Vec3], shut: bool, thick: f32, lining: C3, dye: impl Fn(Vec3) -> C3, out: impl Fn(Vec3) -> Vec3) {
    let h = p.len() / w;
    let at = |i: isize, j: isize| {
        let i = if shut { i.rem_euclid(w as isize - 1) } else { i.clamp(0, w as isize - 1) };
        p[j.clamp(0, h as isize - 1) as usize * w + i as usize]
    };
    let mut nor = Vec::with_capacity(p.len());
    let mut deep = Vec::with_capacity(p.len());
    for j in 0..h as isize {
        for i in 0..w as isize {
            let c = at(i, j);
            let n = (at(i + 1, j) - at(i - 1, j)).cross(at(i, j + 1) - at(i, j - 1)).normalize_or(Vec3::Y);
            let n = if n.dot(out(c)) < 0.0 { -n } else { n };
            nor.push(n);
            let rise = ((at(i - 2, j) + at(i + 2, j)) * 0.5 - c).dot(n) / (at(i - 2, j).distance(at(i + 2, j)) + 1e-4);
            deep.push((rise * 5.0).clamp(-0.25, 1.0));
        }
    }
    let wide = (1..w).map(|i| p[(h / 2) * w + i].distance(p[(h / 2) * w + i - 1])).sum::<f32>();
    let tall = (1..h).map(|j| p[j * w + w / 3].distance(p[(j - 1) * w + w / 3])).sum::<f32>();
    let uv = |i: usize, j: usize| v2(wide * i as f32 / (w - 1) as f32, tall * j as f32 / (h - 1) as f32);
    g.mat(Mat::Cloth, [1.0; 3]);
    // Rolled up on itself, nobody sees the back of it, nor an edge.
    let rolled = thick < 0.002;
    for side in [1.0f32, -1.0].into_iter().take(if rolled { 1 } else { 2 }) {
        let first = g.mesh.verts.len();
        g.sheet(w - 1, h - 1, |i, j| {
            let k = j * w + i;
            (p[k] - nor[k] * if side < 0.0 { thick } else { 0.0 }, nor[k] * side, uv(i, j))
        });
        for k in 0..p.len() {
            let v = &mut g.mesh.verts[first + k];
            let shade = 1.0 - 0.62 * deep[k] * side;
            paint(v, if side > 0.0 { dye(p[k]) } else { lining }.map(|c| c * shade * if side < 0.0 { 0.7 } else { 1.0 }));
            v.mat |= DULL;
        }
    }
    if rolled {
        return;
    }
    // Turned over at every edge, so that it is seen to have a thickness.
    let mut edge = |line: Vec<usize>, ring: bool| {
        let path: Vec<Vec3> = line.iter().map(|k| p[*k] - nor[*k] * thick * 0.5).collect();
        let first = g.mesh.verts.len();
        g.sweep(&ngon(5, thick * 0.62, 0.0), &path, Vec3::Y, ring, !ring);
        for v in &mut g.mesh.verts[first..] {
            paint(v, dye(v.p()).map(|c| c * 0.82));
            v.mat |= DULL;
        }
    };
    let near = |k: usize| p[k].distance(p[k + 1]) > 1e-4;
    if near(0) {
        edge((0..w - shut as usize).collect(), shut);
    }
    edge(((h - 1) * w..h * w - shut as usize).collect(), shut);
    if !shut {
        edge((0..h).map(|j| j * w).collect(), false);
        edge((0..h).map(|j| j * w + w - 1).collect(), false);
    }
}

/// How a cloak is cut and how it falls.
struct Fall<'a> {
    /// What is under it.
    over: &'a (dyn Fn(Vec3) -> f32 + Sync),
    /// The middle it hangs round.
    about: Vec3,
    /// From this angle to that, 0 in front and round by the left hand.
    from: f32,
    to: f32,
    /// The neck: how wide, and how high at an angle.
    neck: f32,
    top: &'a dyn Fn(f32) -> f32,
    /// Where the hem is, at an angle.
    hem: &'a dyn Fn(f32) -> f32,
    gap: f32,
    /// Folds all the way round, how deep at the hem, and their seed.
    folds: f32,
    deep: f32,
    seed: f32,
}

/// Let it drop from the neck: each thread goes straight down until something
/// holds it out, and comes back in only as fast as cloth will.
fn fall(f: &Fall, nu: usize, nv: usize) -> Vec<Vec3> {
    let w = nu + 1;
    let mut r = vec![0f32; w * (nv + 1)];
    let mut y = r.clone();
    let mut a = vec![0f32; w];
    for i in 0..w {
        a[i] = mix(f.from, f.to, i as f32 / nu as f32);
        let out = v3(a[i].sin(), 0.0, a[i].cos());
        let (top, hem) = ((f.top)(a[i]), (f.hem)(a[i]));
        for j in 0..=nv {
            let v = j as f32 / nv as f32;
            let k = j * w + i;
            y[k] = mix(top, hem, v.powf(1.12));
            let mut d = 0.62;
            for _ in 0..22 {
                let s = (f.over)(f.about.with_y(y[k]) + out * d);
                d -= s.clamp(-0.01, 0.12) * 0.9;
                if d < 0.02 {
                    break;
                }
            }
            r[k] = d.max(f.neck * if j == 0 { 1.0 } else { 0.8 }) + f.gap;
            if j > 0 {
                r[k] = r[k].max(r[k - w] - 0.16 * (y[k - w] - y[k]));
            }
        }
    }
    // Cloth bridges what is narrow.
    let body = r.clone();
    for _ in 0..3 {
        let old = r.clone();
        for j in 1..=nv {
            for i in 0..w {
                let k = j * w + i;
                let side = |o: isize| old[j * w + (i as isize + o).clamp(0, nu as isize) as usize];
                let low = old[(j + 1).min(nv) * w + i];
                r[k] = body[k].max((side(-2) + side(-1) + old[k] + side(1) + side(2) + old[k - w] + low) / 7.0);
            }
        }
    }
    (0..r.len())
        .map(|k| {
            let (i, v) = (k % w, (k / w) as f32 / nv as f32);
            let out = v3(a[i].sin(), 0.0, a[i].cos());
            let t = a[i] * f.folds / TAU + 0.45 * (a[i] * 2.0 + f.seed).sin() + 0.25 * (a[i] * 5.0 + f.seed * 2.0 + v * 1.4).sin();
            let big = 0.55 + 0.45 * (t.floor() * 2.4 + f.seed).sin();
            let wave = fold(t) * f.deep * v.powf(1.3) * big + 0.004 * noise3(v3(a[i] * 7.0, y[k] * 9.0, f.seed));
            f.about.with_y(y[k]) + out * (r[k] + wave)
        })
        .collect()
}

/// A hood over a head whose neck is at the origin: rows from its edge to where
/// it hangs behind. `drawn` is how far forward it has been pulled, and `loose`
/// how much room there is in it.
fn hood(nu: usize, nv: usize, drawn: f32, loose: f32, peak: f32, seed: f32) -> Vec<Vec3> {
    let mut p = vec![];
    for j in 0..=nv {
        let v = j as f32 / nv as f32;
        for i in 0..=nu {
            let u = i as f32 / nu as f32 * 2.0 - 1.0;
            // Open under the chin; behind the ears its two edges have met.
            let a = u * mix(2.45, PI, smooth(0.28, 0.58, v));
            let (s, c) = a.sin_cos();
            let t = (v * 1.50).min(1.5);
            let k = if j == nv { 0.04 } else { t.cos().max(0.0).powf(0.62) };
            // Slack that runs from under the chin up over the ears.
            let slack = 0.0065 * (1.0 - fold(v * 3.4 + 0.5 * u.abs() + 0.3 * (u * 5.0 + seed).sin())) * smooth(0.02, 0.2, v) * k;
            let sag = 0.0045 * (u * 9.0 + seed).sin() * smooth(0.0, 0.4, v) * k;
            let r = v3(0.101 * k - slack + sag, 0.132 * k - slack + sag, 0.0) * loose;
            let low = smooth(0.3, -0.9, c);
            let front = 0.088 + drawn - 0.030 * low - 0.018 * (s * s);
            let mut q = v3(s * r.x, 0.178 + c * r.y + 0.012 * v, front - (front + 0.120) * t.sin());
            // The point of it, drooping.
            let tail = smooth(0.55, 1.0, v);
            q += v3(0.012 * (seed * 3.0).sin(), 0.02 - 0.03 * v, -1.0) * peak * tail;
            // And down the nape into the collar, so that nobody can look in from behind.
            let nape = smooth(-0.35, -0.95, c) * smooth(0.34, 0.56, v) * smooth(1.0, 0.80, v);
            q.y = mix(q.y, 0.030, nape);
            p.push(q);
        }
    }
    p
}

/// A roll of cloth round a neck: a hood that is down, or a turn of scarf.
/// `line` is its middle once round, with half its height and thickness.
fn roll(g: &mut Geo, dye: C3, seed: f32, creases: f32, line: impl Fn(f32) -> (Vec3, f32, f32)) {
    let (nu, nv) = (72, 26);
    let mut p = vec![];
    for j in 0..=nv {
        for i in 0..=nu {
            let (a, b) = (i as f32 / nu as f32, j as f32 / nv as f32);
            let (c, tall, thick) = line(a);
            let out = v3(c.x, 0.0, c.z).normalize_or(Vec3::Z);
            let (s, k) = (b * TAU).sin_cos();
            let q = b * creases + 0.55 * (a * TAU * 2.0 + seed).sin() + 0.30 * (a * TAU * 3.0 - seed * 1.7).sin();
            let body = 1.0 - (1.0 - fold(q)) * (0.30 + 0.20 * (a * TAU * 2.0 + seed * 3.0).sin());
            p.push(c + out * (k * thick * body) + Vec3::Y * (s.signum() * s.abs().powf(0.85) * tall * body));
        }
    }
    let mid = |q: Vec3| {
        let a = q.x.atan2(q.z) / TAU;
        q - line(a - a.floor()).0
    };
    cloth(g, nu + 1, &p, true, 0.001, dye, |q| dye.map(|c| c * (0.85 + 0.3 * noise3(q * 30.0))), mid);
}

// ---- What they wear.

const MUD: C3 = [0.105, 0.080, 0.055];
const ASH: C3 = [0.27, 0.26, 0.25];

/// Worn cloth: uneven in the dye, and muddy where it trails.
fn worn(c: C3, p: Vec3) -> C3 {
    let c = c.map(|k| k * (0.80 + 0.40 * fbm3(p * 9.0, 3)));
    blend(c, MUD, 0.75 * smooth(0.20, 0.0, p.y + 0.10 * noise3(p * 13.0)))
}

/// Ash rubbed into the shoulders, which is how the Ashen tell each other.
fn ashen(c: C3, p: Vec3, over: f32) -> C3 {
    blend(c, ASH, 0.60 * smooth(over - 0.14, over, p.y) * smooth(0.42, 0.62, fbm3(p * 13.0, 3)))
}

/// Something sculpted out of cloth, darker the further in.
fn sewn(g: &mut Geo, lo: Vec3, hi: Vec3, cell: f32, mat: Mat, f: &(dyn Fn(Vec3) -> f32 + Sync), hidden: impl Fn(Vec3) -> bool, dye: impl Fn(Vec3) -> C3) {
    let mut m = sculpt_near(lo, hi, cell, 1.3, mat, [1.0; 3], f);
    trim(&mut m, hidden);
    for v in &mut m.verts {
        let (p, n) = (v.p(), v.n());
        paint(v, dye(p).map(|c| c * (1.0 - 0.68 * hollow(f, p, n))));
        v.uv = v.uv.map(|k| k * 0.5);
        v.mat |= DULL;
    }
    thin(&mut m, 0.0015);
    g.add(&m);
}

/// How far round from straight ahead, whichever way.
fn round(p: Vec3, z: f32) -> f32 {
    p.x.atan2(p.z - z).abs()
}

/// From outside something, along `dir`, on to it.
fn upon(f: &dyn Fn(Vec3) -> f32, mut p: Vec3, dir: Vec3) -> Vec3 {
    for _ in 0..28 {
        p += dir * f(p).clamp(-0.02, 0.06) * 0.85;
    }
    p
}

/// A hand taking hold of an upper arm `t` of the way down it, coming across
/// from side `s`: where its wrist is, its palm, its fingers and its back.
fn hug([sh, el]: [Vec3; 2], t: f32, r: f32, s: f32) -> (Vec3, Vec3, Vec3, Vec3) {
    let along = (el - sh).normalize();
    let back = v3(-s * 0.95, 0.10, 0.74);
    let back = (back - along * back.dot(along)).normalize();
    let mut fingers = along.cross(back);
    if fingers.x * s > 0.0 {
        fingers = -fingers;
    }
    let palm = sh.lerp(el, t) + back * (r + 0.016) - fingers * 0.030;
    (palm - fingers * 0.075 + back * 0.004, palm, fingers, back)
}

/// Creases with no reason to them, from being slept in.
fn crumple(p: Vec3) -> f32 {
    0.0034 * (0.7 - fold(noise3(p * 10.0 + 3.0) * 1.7 + 0.6 * noise3(p * 23.0)))
}

/// A sleeve with an arm in it, bunched where it bends.
fn sleeve(p: Vec3, at: [Vec3; 3], r: [f32; 3], seed: f32) -> f32 {
    let [sh, el, wr] = at;
    let up = limb(p, sh, el, r[0], r[1]);
    // Cut off square at the wrist.
    let fore = smax(limb(p, el, wr, r[1], r[2]), (p - wr).dot((wr - el).normalize_or_zero()) - if wr == el { 1.0 } else { 0.0 }, 0.006);
    let d = smin(up, fore, 0.030);
    if d > 0.05 {
        return d;
    }
    let along = if up < fore { (p - sh).dot((el - sh).normalize()) - el.distance(sh) } else { (p - el).dot((wr - el).normalize_or_zero()) };
    let turn = (p - el).dot(v3(0.0, 0.7, 0.7));
    let near = smooth(0.135, 0.015, along.abs());
    let hand = smooth(0.09, 0.0, (p - wr).length() - 0.05);
    let t = along * 27.0 + 0.55 * (turn * 26.0 + seed).sin() + 0.7 * noise3(p * 7.0 + seed);
    d + 0.0115 * (1.0 - fold(t)) * near.max(0.65 * hand).max(0.20) + crumple(p)
}

/// The end of a sleeve, with the dark up it.
fn cuff(g: &mut Geo, el: Vec3, wr: Vec3, r: f32, dye: C3) {
    g.place(wr, facing(wr - el, Vec3::Y), |g| {
        let (nu, nv) = (30, 5);
        let mut p = vec![];
        for j in 0..=nv {
            for i in 0..=nu {
                let (a, v) = (TAU * i as f32 / nu as f32, j as f32 / nv as f32);
                let q = r * (1.0 + 0.10 * v + 0.05 * (a * 3.0 + r * 90.0).sin() + 0.03 * (a * 5.0).sin());
                p.push(v3(a.cos() * q, a.sin() * q * 0.88, -0.030 + 0.052 * v + 0.004 * (a * 2.0 + 1.0).sin()));
            }
        }
        cloth(g, nu + 1, &p, true, 0.005, dye.map(|c| c * 0.35), |q| dye.map(|c| c * (0.8 + 0.4 * noise3(q * 40.0))), |q| q.with_z(0.0));
    });
}

/// A cord or strap round the middle, at a height that may dip.
fn girdle(g: &mut Geo, f: &dyn Fn(Vec3) -> f32, about: Vec3, y: impl Fn(f32) -> f32, section: &[glam::Vec2], n: usize) {
    let ring: Vec<Vec3> = (0..n)
        .map(|i| {
            let a = TAU * i as f32 / n as f32;
            let out = v3(a.sin(), 0.0, a.cos());
            upon(f, about.with_y(y(a)) + out * 0.5, -out) + out * 0.001
        })
        .collect();
    g.sweep(section, &ring, Vec3::Y, true, false);
}

/// What anybody wears under the rest when they sit back on their heels: the
/// lap, and as much of it as lies on the grass.
fn lap(p: Vec3, seed: f32) -> f32 {
    let a = p.x.atan2(p.z + 0.06);
    let hang = a * 12.0 / TAU + 0.35 * (a * 2.0 + seed).sin() + 0.5 * noise3(v3(a * 1.2, p.y * 4.0, seed));
    let mut d = ellipsoid(p, v3(0.0, 0.17, -0.12), v3(0.215, 0.165, 0.215));
    for s in [-1.0f32, 1.0] {
        d = smin(d, limb(p, v3(s * 0.085, 0.165, -0.08), v3(s * 0.120, 0.110, 0.27), 0.100, 0.082), 0.06);
    }
    d = smin(d, ellipsoid(p, v3(0.0, 0.02, -0.03), v3(0.29, 0.070, 0.40)), 0.09);
    // Pulled tight from the hip to the knee.
    let tight = (p.x.abs() * 7.0 + p.z * 3.0 + 0.5 * noise3(p * 7.0 + seed)) * 1.4;
    d += 0.010 * (1.0 - fold(tight)) * smooth(0.10, 0.17, p.y) * smooth(0.36, 0.26, p.y);
    d + 0.034 * (1.0 - fold(hang)) * smooth(0.22, 0.02, p.y)
}

/// Bent forward from the hips by `b`.
fn bent(b: f32) -> Affine3A {
    let hip = v3(0.0, 0.20, -0.12);
    Affine3A::from_translation(hip) * Affine3A::from_rotation_x(b) * Affine3A::from_translation(-hip)
}

/// Chest and shoulders of somebody on their knees, upright; `broad` is added.
fn chest(q: Vec3, broad: f32, seed: f32) -> f32 {
    let a = q.x.atan2(q.z);
    let mut d = limb(q, v3(0.0, 0.24, -0.09), v3(0.0, 0.60, -0.01), 0.142 + broad * 0.5, 0.128 + broad * 0.5);
    d = smin(d, ellipsoid(q, v3(0.0, 0.692, -0.005), v3(0.178 + broad, 0.066, 0.098)), 0.07);
    let rolls = q.y * 15.0 + 0.8 * noise3(v3(q.x * 6.0, seed, q.z * 6.0)) + 0.35 * (a * 3.0 + seed).sin();
    d += 0.012 * (1.0 - fold(rolls)) * smooth(0.17, 0.05, (q.y - 0.33).abs());
    let fallen = a * 9.0 / TAU + 0.4 * (a * 3.0 + seed).sin() + 0.4 * noise3(v3(a, q.y * 5.0, seed));
    d + 0.010 * (1.0 - fold(fallen)) * smooth(0.70, 0.55, q.y) * smooth(0.30, 0.42, q.y) + crumple(q)
}

/// The soles of two boots, sticking out behind.
fn soles(p: Vec3) -> f32 {
    let mut d = f32::MAX;
    for s in [-1.0f32, 1.0] {
        let k = Quat::from_rotation_y(s * 0.16).inverse() * (p - v3(s * 0.085, 0.052, -0.415));
        let foot = smin(ellipsoid(k, v3(0.0, 0.0, 0.0), v3(0.044, 0.044, 0.115)), sphere(k, v3(0.0, 0.008, 0.075), 0.044), 0.03);
        // The welt, and the nails somebody has kept replacing.
        let sole = boxd(k, v3(0.0, 0.030, -0.030), v3(0.041, 0.009, 0.088), 0.008);
        d = d.min(smin(foot, sole, 0.004));
    }
    d
}

const BOOT: C3 = [0.075, 0.058, 0.045];

fn head_at(g: &mut Geo, neck: Vec3, q: Quat, f: impl FnOnce(&mut Geo)) -> Vec3 {
    g.place(neck, q, f);
    neck + q * v3(0.0, 0.155, 0.085)
}

fn new() -> Geo {
    let mut g = Geo::default();
    g.uv_scale = 0.5;
    g
}

// ---- The Kneelers.

/// Wystan, Prior: upright on bad knees, in a cloak older than the novice, with
/// a beard he has stopped apologising for.
fn prior(h: &Hands) -> Soul {
    let who = Look { skin: [0.42, 0.265, 0.195], flush: [0.50, 0.17, 0.13], iris: [0.16, 0.21, 0.23], seed: 3.0, old: 1.0, thin: 0.75, nose: 0.004, hook: 1.0, lids: 0.72, gaze: (0.0, 0.05), hair: [0.50, 0.48, 0.44], ..PLAIN };
    let (cloak, gown) = ([0.225, 0.175, 0.115], [0.130, 0.095, 0.062]);
    let up = bent(0.05).inverse();
    let arm = |s: f32| [v3(s * 0.170, 0.680, 0.010), v3(s * 0.225, 0.455, 0.130), v3(s * 0.060, 0.565, 0.262)];
    let f = move |p: Vec3| {
        let q = up.transform_point3(p);
        let mut d = smin(lap(p, 1.0), chest(q, 0.0, 2.0), 0.08);
        for s in [-1.0f32, 1.0] {
            d = smin(d, sleeve(p, arm(s), [0.062, 0.062, 0.052], s), 0.016);
        }
        d.max(-0.05 - p.y)
    };
    let mut g = new();
    sewn(&mut g, v3(-0.34, -0.06, -0.46), v3(0.34, 0.78, 0.44), 0.0145, Mat::Cloth, &f, |p| round(p, -0.03) > 1.05, |p| worn(gown, p));
    sewn(&mut g, v3(-0.16, -0.01, -0.56), v3(0.16, 0.12, -0.28), 0.0085, Mat::Leather, &soles, |_| false, |_| BOOT);
    let under = |p: Vec3| f(p).min(soles(p));
    let hem = |a: f32| 0.012 + 0.010 * (a * 3.0).sin();
    let p = fall(&Fall { over: &under, about: v3(0.0, 0.0, -0.03), from: 0.66, to: TAU - 0.66, neck: 0.082, top: &|a| 0.795 - 0.012 * a.cos(), hem: &hem, gap: 0.013, folds: 17.0, deep: 0.052, seed: 1.3 }, 120, 34);
    cloth(&mut g, 121, &p, false, 0.007, cloak.map(|c| c * 0.6), |p| worn(cloak, p), |p| v3(p.x, 0.10, p.z + 0.03));
    // The hood is down: he likes to be seen to be here.
    let neck = v3(0.0, 0.765, 0.030);
    roll(&mut g, cloak, 1.0, 2.0, |a| {
        let (s, c) = (a * TAU).sin_cos();
        let back = smooth(0.2, -0.9, c);
        (neck + v3(s * (0.088 + 0.012 * back), 0.030 + 0.012 * back - 0.012 * c.max(0.0), c * 0.082 - 0.022 - 0.040 * back), 0.030 + 0.016 * back, 0.022 + 0.018 * back)
    });
    // A clasp, and the rope that has gone round him forty years.
    g.mat(Mat::Bronze, [0.40, 0.31, 0.19]);
    let c = neck + v3(0.0, 0.004, 0.090);
    g.place(c, Quat::from_rotation_x(PI * 0.5 - 0.25), |g| g.lathe(&[v2(0.0, -0.004), v2(0.021, -0.004), v2(0.022, 0.001), v2(0.016, 0.004), v2(0.006, 0.003), v2(0.0, 0.006)], 18));
    g.mat(Mat::Cloth, [0.30, 0.25, 0.17]);
    girdle(&mut g, &|p| smin(lap(p, 1.0), chest(up.transform_point3(p), 0.0, 2.0), 0.08), v3(0.0, 0.0, -0.05), |a| 0.315 + 0.02 * a.cos(), &ngon(7, 0.010, 0.0), 60);
    for s in [-1.0f32, 1.0] {
        let [_, el, wr] = arm(s);
        cuff(&mut g, el, wr, 0.053, gown);
        let fingers = v3(-s * 0.05, 0.90, 0.42).normalize();
        who.hand(&mut g, &h.flat, s, v3(s * 0.0205, wr.y + 0.078, wr.z + 0.040), fingers, v3(s, 0.0, 0.0));
    }
    // Beads, over the thumbs and down, worn smooth at the near end.
    let at = |t: f32| {
        let a = PI * t;
        v3(0.034 * a.cos(), 0.600 - 0.170 * (a.sin().max(0.0)).powf(0.55), 0.335 + 0.012 * a.sin())
    };
    for i in 0..=30 {
        g.mat(Mat::Panel, if i % 6 == 3 { [0.30, 0.20, 0.10] } else { [0.14, 0.075, 0.045] });
        g.at(at(i as f32 / 30.0), |g| g.with(Affine3A::from_scale(Vec3::splat(if i % 6 == 3 { 0.0078 } else { 0.0058 })), |g| ball(g, 8)));
    }
    let face = head_at(&mut g, neck, Quat::from_rotation_x(-0.06), |g| {
        who.head(g, 0.0031, |_| false);
        // White, and only where a hood would rub it off last.
        fringe(g, &who, 0.0075, 0.192);
        beard(g, &who, 0.135, 0.050, 500);
    });
    // His stick, in reach, for when it is over.
    g.mat(Mat::Bark, [0.26, 0.19, 0.13]);
    g.bar(v3(0.33, 0.020, 0.46), v3(0.42, 0.024, -0.52), 0.015, 0.012, 8);
    g.sweep(&ngon(7, 0.014, 0.0), &[v3(0.42, 0.024, -0.50), v3(0.425, 0.030, -0.56), v3(0.40, 0.034, -0.60), v3(0.365, 0.030, -0.585)], Vec3::Y, false, true);
    Soul { mesh: g.mesh, face }
}

/// Hair round the back from ear to ear, up to `top`, thinning as it goes.
fn fringe(g: &mut Geo, who: &Look, thick: f32, top: f32) {
    let t = move |p: Vec3| {
        let q = v3(p.x.abs(), p.y, p.z);
        // Behind the ears, not over them.
        let ear = v3(0.0, (q.y - 0.160) / 0.040, (q.z + 0.012) / 0.027).length() - 1.0;
        let edge = (top + 0.010 * noise3(p * 60.0) - q.y).min(q.y - 0.090 + 0.45 * (p.z + 0.05).max(0.0)).min(0.030 * ear).min(-0.030 - p.z);
        mix(-0.004, thick, smooth(0.0, 0.016, edge))
    };
    who.pelt(g, 0.0040, v3(-0.100, 0.070, -0.120), v3(0.100, top + 0.030, 0.020), &t, &|p| p.x.atan2(-p.z) * 9.0);
    let mut r = Rng::new(20 + who.seed as u64);
    for _ in 0..260 {
        let a = r.range(1.75, TAU - 1.75);
        let out = v3(a.sin(), 0.0, a.cos());
        let y = r.range(0.115, top + 0.006);
        let root = upon(&|p| who.skull(p) - t(p).max(0.0), v3(0.0, y, -0.006) + out * 0.17, -out);
        if root.z > -0.030 || root.x.abs() > 0.090 {
            continue;
        }
        let l = r.range(0.016, 0.034);
        let end = root - Vec3::Y * l + out * r.range(-0.002, 0.008) + v3(r.range(-0.006, 0.006), 0.0, 0.0);
        g.mat(Mat::Cloth, who.hair.map(|h| h * r.range(0.7, 1.15)));
        hair(g, [root + Vec3::Y * 0.004 - out * 0.002, root + out * 0.0025, root.lerp(end, 0.6) + out * 0.003, end], 0.0009);
    }
}

/// A full beard: a mass of it, combed by hand, and the hairs that got away.
fn beard(g: &mut Geo, who: &Look, long: f32, wide: f32, strays: usize) {
    let mass = |p: Vec3| {
        let q = v3(p.x.abs(), p.y, p.z);
        // Along the jaw, over the lip and down.
        let mut d = limb(q, v3(0.064 + who.jaw, 0.150, 0.004), v3(0.046 + who.jaw, 0.098, 0.042), 0.0085, 0.0165);
        d = smin(d, limb(q, v3(0.046 + who.jaw, 0.098, 0.042), v3(0.0, 0.074, 0.072), 0.0165, 0.0190), 0.018);
        d = smin(d, limb(q, v3(0.002, 0.1165, 0.0945), v3(0.0310, 0.0930, 0.0760), 0.0072, 0.0090), 0.006);
        d = smin(d, limb(q, v3(0.0, 0.066, 0.070), v3(0.0, 0.066 - long * 0.75, 0.090), 0.030 + wide * 0.35, 0.030), 0.022);
        d = smin(d, limb(q, v3(0.0, 0.066 - long * 0.6, 0.088), v3(0.006, 0.066 - long, 0.094), 0.026, 0.006), 0.020);
        // Room to say something.
        smax(d, -ellipsoid(q, v3(0.0, 0.1005, 0.0960), v3(0.0170, 0.0048, 0.0150)), 0.004)
    };
    let comb = |p: Vec3| p.x * 95.0 * (1.0 + 0.6 * smooth(0.10, 0.0, p.y)) + 1.1 * noise3(p * 26.0) + p.z * 20.0;
    let f = |p: Vec3| {
        let c = comb(p);
        mass(p) + 0.0052 * (1.0 - fold(c * 0.5)) + 0.0014 * (c * 5.0 * PI + 3.0 * noise3(p * 50.0)).sin()
    };
    let mut m = sculpt_near(v3(-0.10, 0.045 - long, -0.02), v3(0.10, 0.175, 0.150), 0.0034, 1.3, Mat::Cloth, who.hair, &f);
    for v in &mut m.verts {
        let (p, n) = (v.p(), v.n());
        let streak = 0.74 + 0.5 * noise3(v3(comb(p) * 3.0, p.y * 6.0, 1.0));
        // Yellower round the mouth.
        let c = blend(who.hair, who.hair.map(|h| h * 0.8), smooth(0.030, 0.010, p.distance(v3(0.0, 0.103, 0.095))));
        paint(v, c.map(|h| h * streak * (1.0 - 0.6 * hollow(&f, p, n))));
        v.mat |= DULL;
    }
    thin(&mut m, 0.0007);
    g.add(&m);
    let mut r = Rng::new(40 + who.seed as u64);
    for _ in 0..strays {
        let from = v3(r.range(-0.075, 0.075), r.range(0.066 - long * 0.9, 0.125), 0.170);
        let root = upon(&f, from, Vec3::NEG_Z);
        if root.z < 0.030 || f(root).abs() > 0.004 || root.distance(v3(0.0, 0.102, 0.095)) < 0.021 {
            continue;
        }
        let l = r.range(0.018, 0.040);
        let out = v3(root.x * 3.0 + r.range(-0.3, 0.3), -1.0, r.range(-0.05, 0.40)).normalize();
        let end = root + out * l + v3(r.range(-0.006, 0.006), 0.0, r.range(-0.006, 0.004));
        g.mat(Mat::Cloth, who.hair.map(|h| h * r.range(0.7, 1.15)));
        hair(g, [root - Vec3::Z * 0.002, root + out * l * 0.3 + Vec3::Z * 0.003, root.lerp(end, 0.7) + Vec3::Z * 0.002, end], 0.0008);
    }
}

/// The novice: forty days on bread, head shaved for it, and a knot in his cord
/// for each of them. He has forgotten what he was going to ask.
fn novice(h: &Hands) -> Soul {
    let who = Look { skin: [0.43, 0.29, 0.225], flush: [0.48, 0.20, 0.16], iris: [0.17, 0.13, 0.07], seed: 5.0, old: 0.08, thin: 1.25, jaw: -0.004, nose: 0.001, lids: 1.0, gaze: (0.06, -0.10), smile: -0.0012, lips: 0.0013, stubble: 0.12, crop: 0.55, hair: [0.10, 0.07, 0.045], ..PLAIN };
    let gown = [0.255, 0.235, 0.195];
    let up = bent(0.10).inverse();
    let arm = |s: f32| [v3(s * 0.155, 0.685, 0.030), v3(s * 0.215, 0.440, 0.010), v3(s * 0.150, 0.262, 0.130)];
    let torso = |p: Vec3, q: Vec3| smin(lap(p, 4.0), chest(q, -0.022, 5.0), 0.07);
    let middle = move |p: Vec3| torso(p, up.transform_point3(p));
    let f = move |p: Vec3| {
        let q = up.transform_point3(p);
        // Nothing much inside it.
        let mut d = torso(p, q);
        for s in [-1.0f32, 1.0] {
            d = smin(d, sleeve(p, arm(s), [0.050, 0.052, 0.056], s + 3.0), 0.014);
        }
        d.max(-0.05 - p.y)
    };
    let mut g = new();
    sewn(&mut g, v3(-0.34, -0.06, -0.46), v3(0.34, 0.80, 0.44), 0.0140, Mat::Cloth, &f, |_| false, |p| worn(gown, p));
    // Bare feet.
    let feet = |p: Vec3| {
        let mut d = f32::MAX;
        for s in [-1.0f32, 1.0] {
            let k = Quat::from_rotation_y(s * 0.16).inverse() * (p - v3(s * 0.080, 0.045, -0.420));
            let foot = smin(ellipsoid(k, v3(0.0, 0.0, -0.02), v3(0.036, 0.026, 0.080)), sphere(k, v3(0.0, 0.004, 0.065), 0.031), 0.03);
            d = d.min(foot);
            for i in 0..5 {
                let x = (i as f32 - 2.0) * 0.0135;
                d = smin(d, limb(k, v3(x, -0.004, -0.080), v3(x * 1.08, -0.014, -0.112 + 0.004 * (i as f32 - 1.0).abs()), 0.0085, 0.0078), 0.005);
            }
        }
        d
    };
    sewn(&mut g, v3(-0.15, -0.01, -0.56), v3(0.15, 0.09, -0.30), 0.0062, Mat::Wax, &feet, |_| false, |p| blend(who.skin, MUD, 0.35 + 0.35 * smooth(0.02, 0.07, p.y)));
    let cord = [0.33, 0.28, 0.19];
    g.mat(Mat::Cloth, cord);
    girdle(&mut g, &middle, v3(0.0, 0.0, -0.05), |a| 0.325 + 0.015 * a.cos(), &ngon(7, 0.0075, 0.0), 60);
    // Down over the lap and along the grass, with forty knots in it.
    let mut path = vec![];
    for i in 0..=26 {
        let t = i as f32 / 26.0;
        let (x, z) = (0.014 + 0.030 * (t * 7.0).sin(), 0.110 + 0.33 * t);
        path.push(upon(&|p| middle(p).min(p.y), v3(x, 0.36, z), Vec3::NEG_Y) + Vec3::Y * 0.006);
    }
    g.sweep(&ngon(6, 0.0058, 0.0), &path, Vec3::X, false, true);
    for i in 0..40 {
        let t = (i as f32 + 0.5) / 40.0 * 26.0;
        let (k, u) = (t as usize, t.fract());
        g.mat(Mat::Cloth, cord.map(|c| c * if i < 34 { 0.75 } else { 1.0 }));
        g.at(path[k].lerp(path[k + 1], u), |g| g.with(Affine3A::from_scale(v3(0.0100, 0.0088, 0.0066)), |g| ball(g, 7)));
    }
    let neck = v3(0.0, 0.755, 0.085);
    roll(&mut g, gown, 5.0, 1.0, |a| {
        let (s, c) = (a * TAU).sin_cos();
        let back = smooth(0.1, -0.9, c);
        (neck + v3(s * (0.074 + 0.020 * back), 0.002 + 0.010 * back - 0.020 * c.max(0.0), c * 0.070 - 0.022 - 0.046 * back), 0.016 + 0.018 * back, 0.013 + 0.022 * back)
    });
    for s in [-1.0f32, 1.0] {
        let [_, el, wr] = arm(s);
        cuff(&mut g, el, wr, 0.057, gown);
        // Open on his knees, and nothing in them.
        who.hand(&mut g, &h.slack, s, v3(s * 0.128, 0.236, 0.218), v3(-s * 0.30, -0.10, 1.0), v3(s * 0.28, -1.0, 0.0));
    }
    let face = head_at(&mut g, neck, Quat::from_rotation_y(0.10) * Quat::from_rotation_x(0.16), |g| who.head(g, 0.0031, |_| false));
    Soul { mesh: g.mesh, face }
}

/// Lorn: always cold, and won't say so. She left him her blanket, and it is
/// still where she left it.
fn cold(h: &Hands) -> Soul {
    let who = Look { skin: [0.37, 0.225, 0.160], seed: 8.0, old: 0.45, thin: 0.60, jaw: 0.004, long: 0.001, nose: 0.003, lids: 0.80, gaze: (0.0, 0.16), smile: -0.0018, stubble: 0.80, hair: [0.060, 0.046, 0.034], ..PLAIN };
    let (smock, wool) = ([0.150, 0.155, 0.125], [0.220, 0.120, 0.060]);
    let b = bent(0.34);
    let up = b.inverse();
    let place = |p: Vec3| b.transform_point3(p);
    let half = |s: f32| [v3(s * 0.170, 0.685, 0.020), v3(s * 0.215, 0.465, 0.115)].map(place);
    // Each hand has hold of the other arm, one above the other.
    let hold = move |s: f32| hug(half(-s), if s > 0.0 { 0.42 } else { 0.86 }, 0.060, s);
    let arm = move |s: f32| {
        let [sh, el] = half(s);
        [sh, el, hold(s).0]
    };
    let f = move |p: Vec3| {
        let q = up.transform_point3(p);
        let mut d = smin(lap(p, 9.0), chest(q, -0.006, 9.0), 0.08);
        // Shoulders up round his ears.
        d = smin(d, limb(q, v3(-0.150, 0.725, -0.01), v3(0.150, 0.725, -0.01), 0.050, 0.050), 0.05);
        for s in [-1.0f32, 1.0] {
            let [sh, el, wr] = arm(s);
            let up = sleeve(p, [sh, el, el], [0.060, 0.056, 0.056], s + 7.0);
            d = smin(d, up, 0.014);
            d = d.min(sleeve(p, [el, el.lerp(wr, 0.5), wr], [0.057, 0.052, 0.045], s + 8.0));
        }
        d.max(-0.05 - p.y)
    };
    // Mended with whatever there was.
    let patches = [(v3(0.13, 0.20, 0.26), 0.055, [0.19, 0.12, 0.07]), (v3(-0.19, 0.55, 0.12), 0.040, [0.20, 0.19, 0.17]), (v3(-0.06, 0.52, -0.16), 0.070, [0.09, 0.11, 0.14]), (v3(0.11, 0.34, -0.26), 0.055, [0.19, 0.12, 0.07])];
    let mut g = new();
    sewn(&mut g, v3(-0.34, -0.06, -0.46), v3(0.34, 0.82, 0.48), 0.0140, Mat::Cloth, &f, |_| false, |p| {
        let mut c = smock;
        for (at, r, dye) in patches {
            let k = p - at;
            let e = k.x.abs().max(k.y.abs()).max(k.z.abs() * 0.8) - r + 0.006 * noise3(p * 30.0);
            c = blend(c, dye, smooth(0.004, -0.004, e));
            c = blend(c, [0.34, 0.30, 0.22], 0.8 * smooth(0.004, 0.001, (e + 0.009).abs()) * smooth(0.0, 0.5, ((p.x + p.y + p.z) * 330.0).sin()));
        }
        worn(c, p)
    });
    sewn(&mut g, v3(-0.16, -0.01, -0.56), v3(0.16, 0.12, -0.28), 0.0085, Mat::Leather, &soles, |_| false, |_| BOOT);
    g.mat(Mat::Leather, [0.10, 0.07, 0.045]);
    girdle(&mut g, &|p| smin(lap(p, 9.0), chest(up.transform_point3(p), -0.006, 9.0), 0.08), v3(0.0, 0.0, -0.05), |a| 0.315 + 0.035 * a.cos(), &[v2(-0.002, -0.014), v2(0.004, -0.014), v2(0.004, 0.014), v2(-0.002, 0.014)], 60);
    let neck = place(v3(0.0, 0.765, 0.035));
    for k in 0..2 {
        roll(&mut g, wool, 3.0 + k as f32, 3.0, |a| {
            let (s, c) = (a * TAU).sin_cos();
            let y = 0.012 + 0.036 * k as f32;
            (neck + v3(s * (0.078 - 0.004 * k as f32), y - 0.022 * c + 0.005 * (a * TAU * 2.0 + k as f32).sin(), c * 0.076 - 0.008 + 0.012 * k as f32), 0.022, 0.016)
        });
    }
    for s in [-1.0f32, 1.0] {
        let [_, el, wr] = arm(s);
        cuff(&mut g, el, wr, 0.046, smock);
        let (_, palm, fingers, back) = hold(s);
        who.hand(&mut g, &h.slack, s, palm, fingers, back);
    }
    let face = head_at(&mut g, neck, Quat::from_rotation_z(0.05) * Quat::from_rotation_x(0.26), |g| {
        who.head(g, 0.0031, |p| p.z < -0.02 && p.y > 0.16 || p.y > 0.25);
        mop(g, &who, 0.017, 420);
    });
    Soul { mesh: g.mesh, face }
}

/// A head of hair that nobody has cut lately.
fn mop(g: &mut Geo, who: &Look, thick: f32, strays: usize) {
    let line = |p: Vec3| p.y - (0.128 + 0.090 * smooth(-0.045, 0.070, p.z) + 0.006 * (p.x * 90.0).sin());
    let t = move |p: Vec3| mix(-0.005, thick * (0.75 + 0.5 * noise3(p * 21.0)), smooth(-0.004, 0.016, line(p)));
    let comb = |p: Vec3| p.x.atan2(p.z + 0.02) * 5.5 + p.y * 14.0;
    who.pelt(g, 0.0042, v3(-0.118, 0.095, -0.130), v3(0.118, 0.330, 0.118), &t, &comb);
    let mut r = Rng::new(70 + who.seed as u64);
    let f = |p: Vec3| who.skull(p) - t(p);
    for i in 0..strays {
        let a = r.f() * TAU;
        let y = r.range(0.15, 0.30);
        let out = v3(a.sin(), 0.0, a.cos());
        let root = upon(&f, v3(0.0, y, -0.01) + out * 0.16, -out);
        if line(root) < 0.004 {
            continue;
        }
        let l = r.range(0.030, 0.062);
        let fall = v3(out.x * 0.55 + 0.35 * ((i / 9) as f32 * 2.1).sin(), -1.0, out.z * 0.55).normalize();
        // Down the side of the head, not out over it like thatch.
        let end = upon(&f, root + fall * l + out * 0.05, -out) + out * r.range(0.0, 0.007);
        g.mat(Mat::Cloth, who.hair.map(|h| h * r.range(0.6, 1.5)));
        hair(g, [root - out * 0.004, root + out * 0.005 + fall * l * 0.2, root.lerp(end, 0.65) + out * 0.004, end], 0.0014);
    }
}

/// One of the rest of them: cloaked, hood up, hands together, eyes shut.
fn praying(h: &Hands) -> Soul {
    let who = Look { seed: 21.0, old: 0.5, thin: 0.5, lids: 0.12, stubble: 0.5, ..PLAIN };
    let (cloak, gown) = ([0.200, 0.165, 0.115], [0.120, 0.105, 0.085]);
    let b = bent(0.20);
    let up = b.inverse();
    let arm = |s: f32| [v3(s * 0.170, 0.660, 0.090), v3(s * 0.220, 0.430, 0.170), v3(s * 0.060, 0.520, 0.310)];
    let f = move |p: Vec3| {
        let q = up.transform_point3(p);
        let mut d = smin(lap(p, 12.0), chest(q, 0.0, 12.0), 0.08);
        for s in [-1.0f32, 1.0] {
            d = smin(d, sleeve(p, arm(s), [0.062, 0.062, 0.052], s + 12.0), 0.016);
        }
        d.max(-0.05 - p.y)
    };
    let mut g = new();
    sewn(&mut g, v3(-0.34, -0.06, -0.46), v3(0.34, 0.80, 0.46), 0.0165, Mat::Cloth, &f, |p| round(p, 0.0) > 0.95, |p| worn(gown, p));
    sewn(&mut g, v3(-0.16, -0.01, -0.56), v3(0.16, 0.12, -0.28), 0.0095, Mat::Leather, &soles, |_| false, |_| BOOT);
    let under = |p: Vec3| f(p).min(soles(p));
    let neck = b.transform_point3(v3(0.0, 0.765, 0.030));
    let p = fall(&Fall { over: &under, about: v3(0.0, 0.0, neck.z - 0.05), from: 0.50, to: TAU - 0.50, neck: 0.085, top: &|a| neck.y + 0.040 - 0.02 * a.cos(), hem: &|a| 0.012 + 0.012 * (a * 3.0 + 1.0).sin(), gap: 0.013, folds: 15.0, deep: 0.055, seed: 4.0 }, 96, 28);
    cloth(&mut g, 97, &p, false, 0.007, cloak.map(|c| c * 0.6), |p| worn(cloak, p), |p| v3(p.x, 0.10, p.z - 0.05));
    for s in [-1.0f32, 1.0] {
        let [_, el, wr] = arm(s);
        cuff(&mut g, el, wr, 0.053, gown);
        who.hand(&mut g, &h.flat, s, v3(s * 0.0205, wr.y + 0.074, wr.z + 0.046), v3(-s * 0.05, 0.86, 0.50), v3(s, 0.0, 0.0));
    }
    let face = head_at(&mut g, neck, Quat::from_rotation_x(0.42), |g| {
        who.head(g, 0.0044, |p| p.z < 0.0);
        let p = hood(56, 30, 0.018, 1.0, 0.05, 2.0);
        cloth(g, 57, &p, false, 0.007, cloak.map(|c| c * 0.35), |q| worn(cloak, q + Vec3::Y * 0.6), |q| q - v3(0.0, 0.17, -0.03));
    });
    collar(&mut g, neck, cloak, 6.0);
    Soul { mesh: g.mesh, face }
}

/// Where a hood and a cloak are sewn together, bunched round the neck.
fn collar(g: &mut Geo, neck: Vec3, dye: C3, seed: f32) {
    roll(g, dye, seed, 2.0, |a| {
        let (s, c) = (a * TAU).sin_cos();
        (neck + v3(s * 0.090, 0.040 - 0.014 * c, c * 0.086 - 0.016), 0.022, 0.017)
    });
}

/// An old woman in a shawl, with her hands in her lap.
fn shawled(h: &Hands) -> Soul {
    let who = Look { skin: [0.42, 0.27, 0.20], flush: [0.48, 0.18, 0.14], iris: [0.15, 0.17, 0.15], seed: 26.0, old: 1.0, thin: 0.9, long: -0.002, jaw: -0.003, hook: 0.6, lids: 0.45, gaze: (0.0, -0.2), hair: [0.46, 0.45, 0.43], ..PLAIN };
    let (gown, shawl, scarf) = ([0.100, 0.085, 0.080], [0.235, 0.085, 0.055], [0.330, 0.300, 0.235]);
    let b = bent(0.26);
    let up = b.inverse();
    let arm = |s: f32| [v3(s * 0.155, 0.640, 0.110), v3(s * 0.215, 0.400, 0.120), v3(s * 0.085, 0.275, 0.255)];
    let f = move |p: Vec3| {
        let q = up.transform_point3(p);
        let mut d = smin(lap(p, 16.0), chest(q, -0.012, 16.0), 0.08);
        for s in [-1.0f32, 1.0] {
            d = smin(d, sleeve(p, arm(s), [0.056, 0.056, 0.048], s + 16.0), 0.016);
        }
        d.max(-0.05 - p.y)
    };
    let mut g = new();
    sewn(&mut g, v3(-0.34, -0.06, -0.46), v3(0.34, 0.80, 0.46), 0.0165, Mat::Cloth, &f, |p| p.y > 0.46 && round(p, 0.06) > 0.7, |p| worn(gown, p));
    sewn(&mut g, v3(-0.16, -0.01, -0.56), v3(0.16, 0.12, -0.28), 0.0095, Mat::Leather, &soles, |_| false, |_| BOOT);
    let neck = b.transform_point3(v3(0.0, 0.765, 0.030));
    // A square of it folded corner to corner: to a point behind, and short in front.
    let point = |a: f32| 0.40 - 0.24 * smooth(-0.2, -1.0, a.cos()) + 0.05 * a.cos().max(0.0);
    let p = fall(&Fall { over: &f, about: v3(0.0, 0.0, neck.z - 0.05), from: 0.30, to: TAU - 0.30, neck: 0.080, top: &|a| neck.y + 0.030 - 0.02 * a.cos(), hem: &point, gap: 0.012, folds: 13.0, deep: 0.030, seed: 8.0 }, 96, 24);
    let stripe = |p: Vec3, a: f32| {
        let up = p.y - point(a);
        if (0.030..0.044).contains(&up) || (0.058..0.066).contains(&up) { [0.33, 0.27, 0.17] } else { shawl }
    };
    let turn = |p: Vec3| p.x.atan2(p.z - neck.z + 0.05).rem_euclid(TAU);
    cloth(&mut g, 97, &p, false, 0.006, shawl.map(|c| c * 0.6), |p| worn(stripe(p, turn(p)), p), |p| v3(p.x, 0.10, p.z - 0.05));
    let mut r = Rng::new(55);
    for i in 0..97 {
        let a = p[24 * 97 + i];
        let d = |r: &mut Rng, y: f32| v3(r.range(-0.006, 0.006), -y, r.range(-0.004, 0.004));
        g.mat(Mat::Cloth, shawl.map(|c| c * r.range(0.7, 1.2)));
        let (b, c, e) = (a + d(&mut r, 0.012), a + d(&mut r, 0.028), a + d(&mut r, 0.044));
        hair(&mut g, [a, b, c, e], 0.0028);
    }
    for s in [-1.0f32, 1.0] {
        let [_, el, wr] = arm(s);
        cuff(&mut g, el, wr, 0.048, gown);
        let over = if s > 0.0 { 0.026 } else { 0.0 };
        who.hand(&mut g, &h.slack, s, v3(s * 0.034, 0.232 + over, 0.315), v3(-s * 0.95, -0.10, 0.42), v3(0.0, 1.0, 0.25));
    }
    let face = head_at(&mut g, neck, Quat::from_rotation_x(0.38), |g| {
        who.head(g, 0.0040, |p| p.z < -0.01 || p.y > 0.24);
        kerchief(g, scarf, true);
    });
    Soul { mesh: g.mesh, face }
}

/// A square of cloth tied over the hair, under the chin or behind.
fn kerchief(g: &mut Geo, dye: C3, chin: bool) {
    let f = move |p: Vec3| {
        let q = v3(p.x.abs(), p.y, p.z);
        let mut d = ellipsoid(p, v3(0.0, 0.198, -0.012), v3(0.0850, 0.1080, 0.1060));
        d = smin(d, ellipsoid(p, v3(0.0, 0.150, -0.085), v3(0.052, 0.050, 0.042)), 0.03);
        if !chin {
            // Her ears are under it.
            d = smin(d, ellipsoid(q, v3(0.079, 0.166, -0.012), v3(0.020, 0.040, 0.034)), 0.020);
        }
        if chin {
            d = smin(d, limb(q, v3(0.074, 0.180, 0.004), v3(0.040, 0.062, 0.030), 0.018, 0.018), 0.03);
            d = smin(d, limb(q, v3(0.040, 0.062, 0.030), v3(0.0, 0.040, 0.064), 0.018, 0.016), 0.02);
            d = smin(d, ellipsoid(p, v3(0.0, 0.10, -0.050), v3(0.066, 0.080, 0.055)), 0.03);
        }
        // Pulled back to where the knot is.
        let knot = if chin { v3(0.0, 0.04, 0.07) } else { v3(0.0, 0.105, -0.115) };
        let k = p - knot;
        let ray = k.y.atan2(k.x.abs() + 0.02) * 6.5 + 1.1 * noise3(p * 14.0);
        let far = k.length();
        d += 0.0062 * (1.0 - fold(ray)) * smooth(0.0, 0.03, far) * smooth(0.24, 0.08, far) + 0.0022 * (1.0 - fold(p.y * 26.0 + 2.0 * noise3(p * 12.0)));
        // Its front edge is folded under, and goes over the forehead and behind the ears.
        let cut = if chin { -ellipsoid(p, v3(0.0, 0.146, 0.100), v3(0.061, 0.087, 0.105)) } else { 0.048 + (p.z + 0.070) * 1.26 - p.y };
        smax(d, cut, 0.005)
    };
    sewn(g, v3(-0.115, 0.010, -0.145), v3(0.115, 0.330, 0.115), 0.0054, Mat::Cloth, &f, |_| false, |p| dye.map(|c| c * (0.82 + 0.36 * fbm3(p * 22.0, 3))));
    // The two ends of the knot.
    let (at, down) = if chin { (v3(0.0, 0.036, 0.080), v3(0.0, -1.0, 0.45)) } else { (v3(0.0, 0.112, -0.128), v3(0.0, -1.0, -0.35)) };
    g.mat(Mat::Cloth, dye.map(|c| c * 0.9));
    g.at(at, |g| g.with(Affine3A::from_scale(v3(0.017, 0.014, 0.013)), |g| ball(g, 12)));
    for s in [-1.0f32, 1.0] {
        let mut p = vec![];
        for j in 0..=8 {
            for i in 0..=5 {
                let (u, v) = (i as f32 / 5.0 - 0.5, j as f32 / 8.0);
                let along = (down + v3(s * 0.45, 0.0, 0.0)).normalize() * v * 0.085;
                p.push(at + along + v3(u * (0.012 + 0.050 * v), s * u * 0.02 * v, 0.006 * (u * 7.0 + v * 4.0).sin()) + Vec3::Z * 0.004 * s * v);
            }
        }
        let z = if chin { 1.0 } else { -1.0 };
        cloth(g, 6, &p, false, 0.003, dye.map(|c| c * 0.7), |_| dye, |_| Vec3::Z * z);
    }
}

/// Face down on the grass, with their hands out in front of them.
fn prostrate(h: &Hands) -> Soul {
    let who = Look { skin: [0.33, 0.20, 0.14], ..PLAIN };
    let cloak = [0.190, 0.170, 0.135];
    // Over the shoulders, coming to a point behind: how far in from its edge.
    let shawl = |p: Vec3| (p.z + 0.12 - 0.75 * p.x.abs() + 0.012 * (p.x * 30.0).sin()).min(0.40 - p.z).min(p.y - 0.10 + 0.02 * (p.z * 20.0).sin());
    let arm = |s: f32| [v3(s * 0.165, 0.300, 0.330), v3(s * 0.235, 0.105, 0.430), v3(s * 0.105, 0.060, 0.640)];
    let f = move |p: Vec3| {
        let a = p.x.atan2(p.y);
        let mut d = lap(p, 30.0);
        d = smin(d, limb(p, v3(0.0, 0.225, -0.10), v3(0.0, 0.300, 0.28), 0.160, 0.140), 0.08);
        d = smin(d, limb(p, v3(-0.120, 0.285, 0.33), v3(0.120, 0.285, 0.33), 0.085, 0.085), 0.06);
        // Down off the spine to either side.
        let rib = p.z * 9.0 + 0.6 * (a * 1.5).sin() + 0.8 * noise3(p * 5.0);
        d += 0.022 * (1.0 - fold(rib)) * smooth(0.15, 1.0, a.abs()) * smooth(-0.35, -0.10, p.z);
        // A cloak over all of it, spread out on the ground.
        d = smin(d, ellipsoid(p, v3(0.0, 0.0, 0.05), v3(0.345 + 0.03 * (p.z * 21.0).sin(), 0.055, 0.44)), 0.07);
        for s in [-1.0f32, 1.0] {
            d = smin(d, sleeve(p, arm(s), [0.070, 0.064, 0.055], s + 30.0), 0.03);
        }
        // The hood has slid forward over the head.
        let k = Quat::from_rotation_x(1.75).inverse() * (p - v3(0.0, 0.215, 0.42));
        let hood = smin(ellipsoid(k, v3(0.0, 0.100, 0.0), v3(0.098, 0.150, 0.112)), limb(k, v3(0.0, 0.16, -0.05), v3(0.02, 0.25, -0.12), 0.060, 0.012), 0.05);
        d = smin(d, hood + 0.007 * (1.0 - fold(k.y * 24.0 + 1.5 * noise3(p * 9.0))), 0.035);
        d.max(-0.05 - p.y) - 0.011 * smooth(-0.004, 0.004, shawl(p)) * smooth(0.03, 0.06, p.y)
    };
    let mut g = new();
    // Without the shawl, and a scarf round the head, they could be taken for a sheep.
    let dyed = |p: Vec3| {
        let s = shawl(p);
        if p.z > 0.415 && p.x.abs() < 0.150 && p.y > 0.07 {
            [0.400, 0.360, 0.280].map(|c| c * (0.8 + 0.4 * noise3(p * 40.0)))
        } else if s > 0.0 {
            let band = (0.012..0.024).contains(&s) || (0.036..0.044).contains(&s);
            if band { [0.420, 0.300, 0.130] } else { [0.300, 0.085, 0.050].map(|c| c * (0.75 + 0.5 * noise3(p * 26.0))) }
        } else {
            worn(cloak, p)
        }
    };
    sewn(&mut g, v3(-0.42, -0.06, -0.50), v3(0.42, 0.47, 0.78), 0.0105, Mat::Cloth, &f, |_| false, dyed);
    sewn(&mut g, v3(-0.16, -0.01, -0.56), v3(0.16, 0.12, -0.28), 0.0095, Mat::Leather, &soles, |_| false, |_| BOOT);
    for s in [-1.0f32, 1.0] {
        let [_, el, wr] = arm(s);
        cuff(&mut g, el, wr, 0.056, cloak);
        who.hand(&mut g, &h.flat, s, v3(s * 0.078, 0.034, 0.735), v3(-s * 0.18, -0.04, 1.0), Vec3::Y);
    }
    Soul { mesh: g.mesh, face: v3(0.0, 0.16, 0.60) }
}

// ---- The Ashen, on their feet with their backs to it.

/// Chest and shoulders of somebody standing, 1.72 m to the crown.
fn trunk(p: Vec3, broad: f32, seed: f32) -> f32 {
    let a = p.x.atan2(p.z);
    let mut d = limb(p, v3(0.0, 1.02, -0.005), v3(0.0, 1.27, 0.0), 0.138 + broad * 0.6, 0.134 + broad * 0.6);
    d = smin(d, ellipsoid(p, v3(0.0, 1.360, -0.005), v3(0.186 + broad, 0.070, 0.102)), 0.075);
    let fallen = a * 9.0 / TAU + 0.4 * (a * 3.0 + seed).sin() + 0.5 * noise3(v3(a, p.y * 4.0, seed));
    d += 0.010 * (1.0 - fold(fallen)) * smooth(1.40, 1.25, p.y);
    let rolls = p.y * 15.0 + 0.8 * noise3(v3(p.x * 6.0, seed, p.z * 6.0)) + 0.35 * (a * 3.0 + seed).sin();
    d + 0.011 * (1.0 - fold(rolls)) * smooth(0.13, 0.03, (p.y - 1.10).abs()) + crumple(p)
}

/// Skirts of a coat or a gown, from a waist at `y1` down to `y0`.
fn skirts(p: Vec3, y0: f32, y1: f32, hem: glam::Vec2, waist: glam::Vec2, folds: f32, deep: f32, seed: f32) -> f32 {
    let a = p.x.atan2(p.z);
    let t = a * folds / TAU + 0.40 * (a * 2.0 + seed).sin() + 0.22 * (a * 5.0 + seed * 1.7).sin() + 0.25 * noise3(v3(a * 1.5, p.y * 2.5, seed));
    let big = 0.6 + 0.4 * (t.floor() * 2.4 + seed).sin();
    let h = smooth(y1, y0, p.y);
    let y0 = y0 + 0.008 * (a * 3.0 + seed).sin();
    robe(p, y0, y1, hem, waist) + deep * big * (1.0 - fold(t)) * (0.25 + 0.75 * h) + (y0 + 0.02 - p.y).max(0.0) * 0.2
}

fn boots(g: &mut Geo, boot: &Mesh, apart: f32, out: f32) {
    g.mat(Mat::Leather, [0.125, 0.095, 0.070]);
    for s in [-1.0f32, 1.0] {
        g.place(v3(s * apart, 0.0, 0.035), Quat::from_rotation_y(s * out), |g| g.with(Affine3A::from_scale(v3(1.05 * s, 0.95, 1.0)), |g| g.add_dyed(boot)));
    }
}

const STRAP: [glam::Vec2; 4] = [glam::Vec2::new(-0.002, -0.019), glam::Vec2::new(0.005, -0.019), glam::Vec2::new(0.005, 0.019), glam::Vec2::new(-0.002, 0.019)];

/// Marrable, whose brother went up to trim lamps: arms folded, coat belted, and
/// nothing in the valley is going to move her.
fn sister(h: &Hands, boot: &Mesh) -> Soul {
    let who = Look { skin: [0.35, 0.205, 0.140], flush: [0.44, 0.15, 0.10], iris: [0.10, 0.065, 0.035], seed: 11.0, old: 0.42, thin: 0.05, jaw: -0.004, long: -0.004, nose: -0.003, lids: 0.60, smile: -0.0022, hair: [0.075, 0.050, 0.035], ..PLAIN };
    let (coat, skirt, scarf) = ([0.135, 0.120, 0.105], [0.090, 0.060, 0.055], [0.105, 0.130, 0.175]);
    let hold = hug([v3(-0.176, 1.345, 0.0), v3(-0.250, 1.105, 0.090)], 0.70, 0.063, 1.0);
    let arm = |s: f32| {
        // Her right goes under; her left lies over it and has hold of the arm.
        let wr = if s < 0.0 { v3(0.130, 1.105, 0.165) } else { hold.0 };
        [v3(s * 0.176, 1.345, 0.0), v3(s * 0.250, 1.105, 0.090), wr]
    };
    let f = move |p: Vec3| {
        let mut d = smin(skirts(p, 0.36, 1.10, v2(0.262, 0.240), v2(0.146, 0.122), 13.0, 0.036, 2.0), trunk(p, -0.002, 2.0), 0.05);
        d = smin(d, limb(p, v3(-0.055, 1.215, 0.080), v3(0.055, 1.215, 0.080), 0.072, 0.072), 0.05);
        d = d.min(skirts(p, 0.085, 0.80, v2(0.232, 0.212), v2(0.130, 0.112), 19.0, 0.030, 5.0));
        // It buttons over to one side.
        let flap = (p.x - 0.045 - 0.02 * p.y).max(-0.30 - p.x).max(0.05 - p.z);
        d -= 0.0060 * smooth(0.006, -0.006, flap) * smooth(0.34, 0.38, p.y);
        for s in [-1.0f32, 1.0] {
            let [sh, el, wr] = arm(s);
            d = smin(d, sleeve(p, [sh, el, el], [0.066, 0.061, 0.061], s), 0.018);
            d = d.min(sleeve(p, [el, el.lerp(wr, 0.5), wr], [0.061, 0.055, 0.049], s + 1.0));
        }
        d
    };
    let mut g = new();
    boots(&mut g, boot, 0.092, 0.22);
    sewn(&mut g, v3(-0.36, 0.06, -0.30), v3(0.36, 1.46, 0.34), 0.0145, Mat::Cloth, &f, |_| false, |p| {
        let inner = skirts(p, 0.36, 1.10, v2(0.262, 0.240), v2(0.146, 0.122), 13.0, 0.036, 2.0);
        ashen(worn(if p.y < 0.40 && inner > 0.012 { skirt } else { coat }, p), p, 1.40)
    });
    g.mat(Mat::Leather, [0.085, 0.055, 0.035]);
    girdle(&mut g, &f, Vec3::ZERO, |a| 1.015 + 0.006 * a.cos(), &STRAP, 72);
    let at = upon(&f, v3(0.012, 1.020, 0.40), Vec3::NEG_Z);
    g.mat(Mat::Iron, [0.40, 0.37, 0.34]);
    g.at(at + v3(0.0, 0.0, 0.006), |g| {
        let ring = [v3(-0.024, -0.024, 0.0), v3(0.024, -0.024, 0.0), v3(0.024, 0.024, 0.0), v3(-0.024, 0.024, 0.0)];
        g.sweep(&ngon(6, 0.0035, 0.0), &ring, Vec3::Z, true, false);
        g.bar(v3(0.024, 0.0, 0.003), v3(-0.026, 0.002, 0.005), 0.0026, 0.0022, 5);
    });
    g.mat(Mat::Panel, [0.16, 0.10, 0.06]);
    for k in 0..4 {
        let y = [0.66f32, 0.80, 0.93, 1.27][k];
        let c = upon(&f, v3(0.020 + 0.02 * y, y, 0.40), Vec3::NEG_Z);
        g.place(c, Quat::from_rotation_x(PI * 0.5), |g| g.lathe(&[v2(0.0, -0.002), v2(0.0125, -0.002), v2(0.0135, 0.002), v2(0.0100, 0.0045), v2(0.0, 0.0030)], 14));
    }
    for s in [-1.0f32, 1.0] {
        let [_, el, wr] = arm(s);
        cuff(&mut g, el, wr, 0.050, coat);
        if s > 0.0 {
            who.hand(&mut g, &h.slack, s, hold.1, hold.2, hold.3);
        }
    }
    let neck = v3(0.0, 1.405, 0.010);
    let face = head_at(&mut g, neck, Quat::from_rotation_y(-0.08) * Quat::from_rotation_x(-0.03), |g| {
        let first = g.mesh.verts.len();
        who.head(g, 0.0031, |p| p.y > 0.245 || p.z < -0.02 && p.y > 0.12 || p.x.abs() > 0.076 && p.y > 0.12);
        smudge(g, first);
        // What has worked loose in front.
        let mut r = Rng::new(3);
        for i in 0..70 {
            let s = if i % 2 == 0 { 1.0f32 } else { -1.0 };
            let root = who.onto(v3(s * r.range(0.020, 0.066), 0.232 - 0.014 * r.f(), 0.13), Vec3::NEG_Z);
            let l = r.range(0.020, 0.060);
            let end = root + v3(s * (0.012 + 0.4 * l), -l, -0.010 - 0.25 * l);
            g.mat(Mat::Cloth, who.hair.map(|h| h * r.range(0.7, 1.6)));
            hair(g, [root + v3(0.0, 0.010, -0.004), root + v3(s * 0.004, 0.002, 0.006), root.lerp(end, 0.6) + v3(s * 0.006, 0.0, 0.006), end], 0.0008);
        }
        kerchief(g, scarf, false);
    });
    // A collar turned up, and wool inside it.
    roll(&mut g, [0.150, 0.130, 0.085], 2.0, 2.0, |a| {
        let (s, c) = (a * TAU).sin_cos();
        (neck + v3(s * 0.070, 0.012 - 0.022 * c, c * 0.070 - 0.012), 0.022, 0.014)
    });
    let mut p = vec![];
    for j in 0..=7 {
        for i in 0..=48 {
            let (u, v) = (i as f32 / 48.0, j as f32 / 7.0);
            let a = mix(0.30, TAU - 0.30, u);
            let (s, c) = a.sin_cos();
            let r = 0.080 + 0.004 * v + 0.004 * (a * 3.0).sin() * v;
            p.push(neck + v3(s * r * 1.05, -0.034 + 0.064 * v - 0.034 * c.max(0.0), c * r - 0.012));
        }
    }
    cloth(&mut g, 49, &p, false, 0.006, coat.map(|c| c * 0.6), |p| ashen(worn(coat, p), p, 1.42), |p| v3(p.x, 0.0, p.z));
    Soul { mesh: g.mesh, face }
}

/// Nobody in it: a coat hung through the sleeves on a pole, and the ash still
/// rubbed into its shoulders.
fn empty() -> Mesh {
    let coat = [0.095, 0.108, 0.145];
    let arm = |s: f32| [v3(s * 0.200, 1.615, 0.0), v3(s * 0.262, 1.375, 0.012), v3(s * 0.250, 1.120, 0.045)];
    let f = move |p: Vec3| {
        let a = p.x.atan2(p.z * 1.8);
        let low = smooth(1.55, 0.72, p.y);
        let turn = a * 9.0 / TAU + 0.35 * (a * 2.0 + 1.0).sin() + 0.35 * noise3(v3(a * 1.3, p.y * 2.6, 4.0));
        let folds = 0.052 * (1.0 - fold(turn)) * low;
        let body = robe(p, 0.68, 1.62, v2(0.268, 0.150), v2(0.178, 0.074));
        let mut d = smin(body + folds, limb(p, v3(-0.185, 1.630, 0.0), v3(0.185, 1.630, 0.0), 0.046, 0.046), 0.05);
        // It buttons over, and two of the buttons are done up wrong.
        let flap = (p.x - 0.030 - 0.03 * (p.y * 5.0).sin()).max(-0.30 - p.x).max(0.02 - p.z);
        d -= 0.0065 * smooth(0.006, -0.006, flap);
        // Empty, from underneath.
        d = smax(d, -(robe(p, 0.50, 1.05, v2(0.262, 0.146), v2(0.12, 0.03)) + folds + 0.020), 0.006);
        for s in [-1.0f32, 1.0] {
            d = smin(d, sleeve(p, arm(s), [0.057, 0.049, 0.050], s + 20.0), 0.014);
        }
        d + crumple(p * 0.8)
    };
    let mut g = new();
    g.mat(Mat::Wood, [0.36, 0.28, 0.21]);
    g.bar(Vec3::ZERO, v3(0.0, 1.88, 0.0), 0.046, 0.036, 9);
    g.bar(v3(-0.205, 1.640, 0.0), v3(0.205, 1.625, 0.0), 0.026, 0.024, 7);
    sewn(&mut g, v3(-0.36, 0.60, -0.24), v3(0.36, 1.72, 0.24), 0.0145, Mat::Cloth, &f, |_| false, |p| {
        let k = p - v3(-0.13, 0.93, 0.16);
        let e = k.x.abs().max(k.y.abs()).max(k.z.abs() * 0.6) - 0.060 + 0.006 * noise3(p * 30.0);
        let mut c = blend(coat, [0.150, 0.125, 0.090], smooth(0.004, -0.004, e));
        c = blend(c, [0.34, 0.30, 0.22], 0.8 * smooth(0.004, 0.001, (e + 0.009).abs()) * smooth(0.0, 0.5, ((p.x + p.y) * 330.0).sin()));
        // Muddy at the hem from when it was somebody's.
        ashen(blend(worn(c, p), MUD, 0.6 * smooth(0.86, 0.66, p.y + 0.10 * noise3(p * 13.0))), p, 1.66)
    });
    for s in [-1.0f32, 1.0] {
        let [_, el, wr] = arm(s);
        cuff(&mut g, el, wr, 0.050, coat);
    }
    g.mat(Mat::Panel, [0.16, 0.10, 0.06]);
    for y in [0.96f32, 1.10, 1.38, 1.50] {
        let c = upon(&f, v3(0.005, y, 0.40), Vec3::NEG_Z);
        g.place(c, Quat::from_rotation_x(PI * 0.5), |g| g.lathe(&[v2(0.0, -0.002), v2(0.0125, -0.002), v2(0.0135, 0.002), v2(0.0100, 0.0045), v2(0.0, 0.0030)], 14));
    }
    let mut p = vec![];
    for j in 0..=7 {
        for i in 0..=48 {
            let (u, v) = (i as f32 / 48.0, j as f32 / 7.0);
            let (s, c) = mix(0.25, TAU - 0.25, u).sin_cos();
            let open = 0.066 + 0.030 * smooth(0.25, 1.0, v) + 0.006 * (u * 17.0).sin() * v;
            p.push(v3(s * open * 1.15, 1.635 + 0.075 * (v * 1.9).sin() - 0.040 * c.max(0.0), c * open));
        }
    }
    cloth(&mut g, 49, &p, false, 0.006, coat.map(|c| c * 0.6), |p| ashen(worn(coat, p), p, 1.70), |p| v3(p.x, 0.0, p.z));
    g.mesh
}

/// A blanket somebody got out of in a hurry and never came back to straighten:
/// one end turned back over itself, and none of it flat.
pub fn blanket(g: &mut Geo) {
    let (nu, nv) = (40, 84);
    let wool = [0.340, 0.285, 0.200];
    let mut p = vec![];
    for j in 0..=nv {
        for i in 0..=nu {
            let (u, s) = (i as f32 / nu as f32, 1.28 * j as f32 / nv as f32);
            // Down its length, round the bend and some way back again.
            let bend = smooth(0.985, 1.03, s);
            let z = if s < 1.0 { -1.95 + 2.05 * s } else { 0.10 - 2.05 * (s - 1.0) * (0.8 + 0.5 * u) };
            let x = mix(-0.98, -0.12, u) + 0.05 * (z * 1.7).sin() + 0.02 * noise3(v3(u * 3.0, z * 4.0, 2.0)) + bend * 0.05;
            let q = v3(x, z, 0.0);
            let turn = 2.1 * noise3(v3(q.x * 2.2, q.y * 1.5, 7.0)) + 0.5 * q.x + 0.25 * noise3(q * 7.0);
            // Bunched where they pushed it down with their feet.
            let feet = 0.35 + 0.65 * smooth(-0.9, -1.7, z) + 0.35 * smooth(0.4, 0.0, (z + 0.35).abs());
            let up = 0.085 * fold(turn * 1.6 + 0.3).powi(2) * feet * smooth(0.0, 0.10, u.min(1.0 - u));
            p.push(v3(x, 0.012 + up + 0.018 * bend + 0.004 * noise3(q * 16.0), z));
        }
    }
    let stripe = |p: Vec3| smooth(0.025, 0.018, (p.z + 1.72).abs()).max(smooth(0.010, 0.005, (p.z + 1.66).abs()));
    cloth(g, nu + 1, &p, false, 0.009, wool.map(|c| c * 0.8), |p| blend(worn(wool, p + Vec3::Y), [0.090, 0.060, 0.050], stripe(p)), |_| Vec3::Y);
}

/// A wooden bowl with the spoon still in it, and a candle burnt to the end on
/// a flat stone. Neither has been touched for some time.
pub fn supper(g: &mut Geo) {
    g.mat(Mat::Wood, [0.27, 0.185, 0.115]);
    g.lathe(&[v2(0.0, -0.012), v2(0.036, -0.012), v2(0.040, 0.004), v2(0.066, 0.026), v2(0.078, 0.052), v2(0.074, 0.055), v2(0.069, 0.050), v2(0.054, 0.024), v2(0.030, 0.012), v2(0.0, 0.010)], 24);
    g.sweep(&ngon(6, 0.0052, 0.0), &[v3(-0.020, 0.017, 0.010), v3(0.030, 0.034, 0.012), v3(0.072, 0.058, 0.020), v3(0.128, 0.086, 0.030)], Vec3::Y, false, true);
    g.mat(Mat::Rock, [0.50, 0.47, 0.43]);
    g.at(v3(-0.10, 0.0, -0.40), |g| {
        g.lathe(&[v2(0.0, -0.02), v2(0.085, -0.02), v2(0.090, 0.008), v2(0.074, 0.022), v2(0.0, 0.024)], 9);
        g.mat(Mat::Wax, [0.62, 0.55, 0.42]);
        g.lathe(&[v2(0.0, 0.020), v2(0.056, 0.022), v2(0.050, 0.030), v2(0.026, 0.036), v2(0.023, 0.058), v2(0.014, 0.051), v2(0.0, 0.050)], 16);
        g.mat(Mat::Ash, [0.03, 0.03, 0.03]);
        g.bar(v3(0.0, 0.046, 0.0), v3(0.005, 0.066, 0.002), 0.0022, 0.0015, 5);
    });
}

/// A thumb's width of ash across the brow and down each cheek.
fn smudge(g: &mut Geo, first: usize) {
    let back = g.xf().inverse();
    for v in &mut g.mesh.verts[first..] {
        let p = back.transform_point3(v.p());
        if p.z < 0.03 {
            continue;
        }
        let bar = smooth(0.012, 0.005, (p.y - 0.214 - 0.004 * (p.x * 60.0).sin()).abs()) * smooth(0.052, 0.036, p.x.abs());
        let k = 0.75 * bar * smooth(0.25, 0.60, fbm3(p * 60.0, 3));
        let c = [0, 1, 2].map(|i| v.color[i] as f32 / 255.0);
        paint(v, blend(c, ASH, k));
    }
}

/// The one who counted windows for a year. The hat is so as not to start again.
fn tally(h: &Hands, boot: &Mesh) -> Soul {
    let who = Look { skin: [0.205, 0.115, 0.075], flush: [0.27, 0.10, 0.07], iris: [0.07, 0.045, 0.03], seed: 14.0, old: 0.85, thin: 0.95, long: 0.004, nose: 0.003, hook: 0.5, lids: 0.62, gaze: (0.0, 0.0), stubble: 0.60, crop: 0.7, hair: [0.38, 0.37, 0.35], ..PLAIN };
    let (coat, cape, felt) = ([0.110, 0.115, 0.095], [0.130, 0.130, 0.110], [0.080, 0.068, 0.058]);
    let staff = (v3(-0.345, 0.0, 0.330), v3(-0.285, 1.93, 0.235));
    let held = staff.0.lerp(staff.1, 0.605);
    let arm = move |s: f32| {
        let (el, wr) = if s < 0.0 { (v3(-0.265, 1.080, 0.040), held + v3(0.022, -0.030, -0.105)) } else { (v3(0.245, 1.070, 0.030), v3(0.150, 1.055, 0.225)) };
        [v3(s * 0.172, 1.345, 0.0), el, wr]
    };
    let f = move |p: Vec3| {
        let mut d = smin(skirts(p, 0.155, 1.12, v2(0.245, 0.225), v2(0.142, 0.118), 11.0, 0.040, 7.0), trunk(p, -0.008, 7.0), 0.05);
        // Open down the front from the knee, for walking.
        let slit = p.x.abs() - 0.030 * smooth(0.62, 0.20, p.y);
        d = smax(d, -slit.max(0.10 - p.z).max(p.y - 0.62), 0.008);
        for s in [-1.0f32, 1.0] {
            d = smin(d, sleeve(p, arm(s), [0.062, 0.057, 0.050], s + 4.0), 0.016);
        }
        d
    };
    let mut g = new();
    boots(&mut g, boot, 0.095, 0.30);
    // Legs, as far as they show.
    let legs = |p: Vec3| {
        [-1.0f32, 1.0].map(|s| limb(p, v3(s * 0.095, 0.24, 0.0), v3(s * 0.090, 0.70, 0.0), 0.062, 0.075) + 0.005 * (p.y * 80.0 + p.x * 20.0).sin()).into_iter().fold(f32::MAX, f32::min)
    };
    sewn(&mut g, v3(-0.19, 0.16, -0.10), v3(0.19, 0.72, 0.10), 0.0165, Mat::Cloth, &|p| legs(p), |_| false, |p| worn([0.080, 0.070, 0.060], p));
    sewn(&mut g, v3(-0.36, 0.12, -0.30), v3(0.36, 1.46, 0.36), 0.0145, Mat::Cloth, &f, |p| p.y > 1.18 && round(p, 0.0) > 0.45, |p| ashen(worn(coat, p), p, 1.40));
    let neck = v3(0.0, 1.405, 0.012);
    let p = fall(&Fall { over: &f, about: v3(0.0, 0.0, -0.01), from: 0.22, to: TAU - 0.22, neck: 0.078, top: &|a| neck.y + 0.022 - 0.018 * a.cos(), hem: &|a| 1.105 + 0.030 * a.sin().abs() - 0.02 * a.cos().min(0.0), gap: 0.012, folds: 12.0, deep: 0.030, seed: 2.4 }, 110, 22);
    cloth(&mut g, 111, &p, false, 0.006, cape.map(|c| c * 0.55), |p| ashen(worn(cape, p), p, 1.42), |p| v3(p.x, 0.12, p.z));
    g.mat(Mat::Leather, [0.075, 0.050, 0.034]);
    girdle(&mut g, &f, Vec3::ZERO, |a| 1.005 + 0.010 * a.cos(), &STRAP, 72);
    // Bundles of tallies at the belt, one to the hundred.
    let mut r = Rng::new(17);
    for (a, n) in [(0.95f32, 7), (1.45, 6), (-0.75, 7)] {
        let out = v3(a.sin(), 0.0, a.cos());
        let c = upon(&f, v3(0.0, 0.905, 0.0) + out * 0.5, -out) + out * 0.022;
        for i in 0..n {
            let b = TAU * i as f32 / n as f32;
            let o = v3(b.cos() * 0.012, 0.0, b.sin() * 0.012);
            g.mat(Mat::Wood, [0.42, 0.33, 0.22].map(|c| c * r.range(0.6, 1.0)));
            let l = r.range(0.085, 0.11);
            g.bar(c + o + v3(0.0, 0.098, 0.0) - out * 0.012, c + o * 1.3 - Vec3::Y * l, 0.0055, 0.0050, 5);
        }
        g.mat(Mat::Cloth, [0.30, 0.25, 0.17]);
        for y in [0.052f32, -0.045] {
            g.at(c + v3(0.0, y, 0.0) - out * 0.004, |g| g.lathe(&[v2(0.0160, -0.005), v2(0.0195, 0.0), v2(0.0160, 0.005)], 12));
        }
    }
    // The staff, cut from top to bottom.
    g.mat(Mat::Wood, [0.34, 0.25, 0.165]);
    let along = (staff.1 - staff.0).normalize();
    let bend = |t: f32| staff.0.lerp(staff.1, t) + v3(0.010 * (t * 5.0).sin(), 0.0, 0.006 * (t * 9.0).sin());
    let line: Vec<Vec3> = (0..=16).map(|i| bend(i as f32 / 16.0)).collect();
    g.loft(17, Vec3::X, false, true, 9, |i| line[i], |i, k| {
        let a = TAU * k as f32 / 9.0;
        let r = 0.0125 + 0.0030 * smooth(0.6, 1.0, i as f32 / 16.0) + if i == 16 { 0.006 } else { 0.0 };
        v2(a.cos() * r, a.sin() * r)
    });
    let mut t = 0.640;
    for i in 0..46 {
        // Cut on different days, by different lights.
        t += r.range(0.0045, 0.0085) + if i % 10 == 0 { 0.006 } else { 0.0 };
        g.mat(Mat::Ash, [0.075, 0.055, 0.040]);
        // Every tenth goes all the way round.
        let (wide, deep) = if i % 10 == 9 { (0.0150, 0.0150) } else { (r.range(0.0050, 0.0085), 0.0040) };
        let at = bend(t) + if i % 10 == 9 { Vec3::ZERO } else { v3(0.0, 0.0, 0.0112) };
        g.place(at, Quat::from_rotation_arc(Vec3::Y, along) * Quat::from_rotation_z(0.16 * r.s()), |g| g.with(Affine3A::from_scale(v3(wide, 0.0016, deep)), |g| g.lathe(&[v2(0.0, -1.0), v2(1.0, -1.0), v2(1.0, 1.0), v2(0.0, 1.0)], 10)));
    }
    for s in [-1.0f32, 1.0] {
        let [_, el, wr] = arm(s);
        cuff(&mut g, el, wr, 0.050, coat);
    }
    // One hand round it: the stick lies across the palm, under the fingers.
    let (fingers, back) = (v3(0.45, 0.10, 0.90).normalize(), v3(-0.90, 0.0, 0.45));
    let q = facing(fingers, back);
    who.hand(&mut g, &h.grip, -1.0, held - q * v3(0.0, -0.0275, 0.0440), fingers, back);
    // And the book, for the ones that moved.
    let page = (v3(0.045, 1.128, 0.300), Quat::from_rotation_y(0.10) * Quat::from_rotation_x(0.34));
    g.place(page.0, page.1, |g| props::open_book(g, 0.25, [0.16, 0.065, 0.045], 9));
    who.hand(&mut g, &h.slack, 1.0, page.0 + page.1 * v3(0.060, -0.030, -0.005), page.1 * v3(-0.95, 0.0, 0.32), page.1 * v3(0.0, -1.0, 0.0));
    let face = head_at(&mut g, neck, Quat::from_rotation_y(0.06) * Quat::from_rotation_x(0.10), |g| {
        let first = g.mesh.verts.len();
        who.head(g, 0.0031, |p| p.y > 0.235);
        smudge(g, first);
        brimmed(g, felt);
    });
    roll(&mut g, [0.165, 0.150, 0.120], 9.0, 3.0, |a| {
        let (s, c) = (a * TAU).sin_cos();
        (neck + v3(s * 0.080, 0.026 - 0.020 * c + 0.004 * (a * TAU * 2.0).sin(), c * 0.078 - 0.012), 0.026, 0.019)
    });
    Soul { mesh: g.mesh, face }
}

/// A wide felt hat that has been slept in, pulled down in front.
fn brimmed(g: &mut Geo, felt: C3) {
    let (nu, nv) = (72, 34);
    let mut p = vec![];
    for j in 0..=nv {
        let v = j as f32 / nv as f32;
        for i in 0..=nu {
            let a = TAU * i as f32 / nu as f32;
            let (s, c) = a.sin_cos();
            let q = if v < 0.55 {
                // A plain round crown that has gone soft on one side.
                let k = v / 0.55;
                let out = (k * PI * 0.5).sin().powf(0.70);
                let up = (k * PI * 0.5).cos().max(0.0).powf(0.60);
                let soft = 0.014 * smooth(0.6, -0.9, s * out + 0.4 * c * out) * up;
                v3(s * 0.0865 * out, 0.088 * up - soft + 0.0035 * (a * 3.0 + 1.0).sin() * k * (1.0 - k) * 4.0, c * 0.1055 * out)
            } else {
                // The brim gave up years ago, and hangs.
                let k = (v - 0.55) / 0.45;
                let wide = 0.100 * k;
                let limp = 0.007 * (a * 3.0 + 0.5).sin() + 0.006 * (a * 5.0 + 1.0).sin();
                let drop = -0.012 * k - 0.026 * k * k + 0.012 * k * k * smooth(0.6, 1.0, c) + limp * k * k;
                v3(s * (0.0865 + wide), drop, c * (0.1055 + wide))
            };
            p.push(q);
        }
    }
    g.place(v3(0.0, 0.2160, -0.004), Quat::from_rotation_x(-0.05) * Quat::from_rotation_z(0.05), |g| {
        cloth(g, nu + 1, &p, true, 0.0045, felt.map(|c| c * 0.7), |q| blend(felt.map(|c| c * (0.75 + 0.5 * fbm3(q * 18.0, 3))), ASH, 0.35 * smooth(0.5, 0.7, fbm3(q * 11.0 + 3.0, 3))), |q| v3(q.x * 0.3, 1.0, q.z * 0.3));
        let band = |r: f32, y: f32| -> Vec<Vec3> { (0..48).map(|i| (TAU * i as f32 / 48.0).sin_cos()).map(|(s, c)| v3(s * (0.0865 + r), y, c * (0.1055 + r))).collect() };
        g.mat(Mat::Leather, [0.060, 0.042, 0.030]);
        g.sweep(&[v2(-0.002, -0.010), v2(0.002, -0.010), v2(0.002, 0.010), v2(-0.002, 0.010)], &band(0.0015, 0.012), Vec3::Y, true, false);
    });
}

/// By the fire on a log 0.44 m high: he winds the torches.
fn winder(h: &Hands, boot: &Mesh) -> Soul {
    let who = Look { skin: [0.38, 0.215, 0.145], flush: [0.50, 0.15, 0.10], iris: [0.14, 0.17, 0.12], seed: 17.0, old: 0.65, thin: -0.4, jaw: 0.006, nose: 0.004, hook: -0.6, lids: 0.70, smile: 0.0012, hair: [0.120, 0.095, 0.075], ..PLAIN };
    let (jacket, trousers, cap) = ([0.155, 0.110, 0.070], [0.085, 0.085, 0.080], [0.150, 0.055, 0.040]);
    let leg = |s: f32| [v3(s * 0.095, 0.535, -0.010), v3(s * 0.165, 0.520, 0.400), v3(s * 0.145, 0.160, 0.400)];
    let arm = |s: f32| [v3(s * 0.182, 0.985, 0.110), v3(s * 0.245, 0.720, 0.235), v3(s * 0.125, 0.640, 0.455)];
    let low = move |p: Vec3| {
        let mut d = ellipsoid(p, v3(0.0, 0.535, -0.05), v3(0.190, 0.120, 0.180));
        for s in [-1.0f32, 1.0] {
            let [hip, knee, foot] = leg(s);
            let (a, b) = (limb(p, hip, knee, 0.096, 0.078), limb(p, knee, foot, 0.076, 0.066));
            // Bagged at the knee and stuffed in at the boot.
            let along = (p - knee).dot(v3(0.0, 0.7, 0.7));
            let t = along * 26.0 + 0.7 * noise3(p * 8.0 + s) + 0.4 * (p.x * 40.0).sin();
            let l = smin(a, b, 0.03) + 0.010 * (1.0 - fold(t)) * smooth(0.20, 0.03, (p - knee).length() - 0.02).max(0.5 * smooth(0.30, 0.18, p.y));
            d = smin(d, l, 0.03);
        }
        d
    };
    let f = move |p: Vec3| {
        let a = p.x.atan2(p.z - 0.02);
        let mut d = limb(p, v3(0.0, 0.600, -0.030), v3(0.0, 0.900, 0.085), 0.172, 0.160);
        d = smin(d, ellipsoid(p, v3(0.0, 0.995, 0.110), v3(0.196, 0.072, 0.112)), 0.075);
        // A jacket that sits out round the hips.
        d = smin(d, skirts(p + v3(0.0, 0.0, 0.040), 0.475, 0.80, v2(0.232, 0.225), v2(0.150, 0.140), 9.0, 0.020, 3.0), 0.03);
        let rolls = p.y * 14.0 + 0.8 * noise3(v3(p.x * 6.0, 1.0, p.z * 6.0)) + 0.35 * (a * 3.0).sin();
        d += 0.012 * (1.0 - fold(rolls)) * smooth(0.16, 0.05, (p.y - 0.72).abs());
        for s in [-1.0f32, 1.0] {
            d = smin(d, sleeve(p, arm(s), [0.068, 0.063, 0.053], s + 5.0), 0.018);
        }
        let flap = (p.x - 0.030).abs() - 0.045;
        d - 0.0060 * smooth(0.006, -0.006, flap.max(0.06 - p.z))
    };
    let mut g = new();
    g.mat(Mat::Leather, [0.125, 0.095, 0.070]);
    for s in [-1.0f32, 1.0] {
        let ankle = leg(s)[2];
        g.place(v3(ankle.x, 0.0, ankle.z + 0.050), Quat::from_rotation_y(s * 0.25), |g| g.with(Affine3A::from_scale(v3(1.12 * s, 1.0, 1.05)), |g| g.add_dyed(boot)));
    }
    sewn(&mut g, v3(-0.28, 0.12, -0.28), v3(0.28, 0.68, 0.52), 0.0125, Mat::Cloth, &low, |p| p.y > 0.62 || p.z < -0.05 && p.y > 0.50, |p| worn(trousers, p + Vec3::Y * 0.1));
    sewn(&mut g, v3(-0.34, 0.44, -0.30), v3(0.34, 1.10, 0.52), 0.0145, Mat::Cloth, &f, |_| false, |p| ashen(worn(jacket, p), p, 1.03));
    g.mat(Mat::Panel, [0.14, 0.085, 0.050]);
    for k in 0..4 {
        let c = upon(&f, v3(0.030, 0.68 + 0.085 * k as f32, 0.50), v3(0.0, -0.25, -1.0).normalize());
        g.place(c, Quat::from_rotation_x(PI * 0.5 - 0.25), |g| g.lathe(&[v2(0.0, -0.002), v2(0.0125, -0.002), v2(0.0135, 0.002), v2(0.0100, 0.0045), v2(0.0, 0.0030)], 14));
    }
    // Tonight's: a stick across his knees, and a rag going round the end of it.
    let (a, c) = (v3(-0.255, 0.600, 0.520), v3(0.235, 0.612, 0.535));
    let d = (c - a).normalize();
    g.mat(Mat::Wood, [0.36, 0.27, 0.18]);
    g.bar(a, c, 0.0125, 0.0135, 9);
    g.mat(Mat::Cloth, [0.150, 0.120, 0.085]);
    let turns: Vec<Vec3> = (0..=70)
        .map(|i| {
            let t = i as f32 / 70.0;
            let b = t * TAU * 5.0;
            let r = 0.0150 + 0.0055 * (t * PI).sin();
            c - d * (0.012 + 0.090 * t) + v3(0.0, b.cos(), b.sin()) * r
        })
        .collect();
    g.sweep(&[v2(-0.010, -0.003), v2(0.010, -0.003), v2(0.010, 0.003), v2(-0.010, 0.003)], &turns, d, false, true);
    let last = turns[70];
    g.sweep(&[v2(-0.011, -0.0012), v2(0.011, -0.0012), v2(0.011, 0.0012), v2(-0.011, 0.0012)], &[last, last + v3(-0.004, -0.030, 0.010), last + v3(0.006, -0.080, 0.006), last + v3(-0.004, -0.130, 0.010)], Vec3::Z, false, true);
    for s in [-1.0f32, 1.0] {
        let [_, el, wr] = arm(s);
        cuff(&mut g, el, wr, 0.052, jacket);
        let grip = a.lerp(c, if s < 0.0 { 0.27 } else { 0.72 });
        let fingers = v3(-s * 0.30, -0.12, 0.92).normalize();
        let back = v3(0.0, 1.0, 0.0);
        let q = facing(fingers, back);
        who.hand(&mut g, &h.grip, s, grip - q * v3(0.0, -0.0275, 0.0440), fingers, back);
    }
    let neck = v3(0.0, 1.040, 0.140);
    let face = head_at(&mut g, neck, Quat::from_rotation_x(0.06), |g| {
        let first = g.mesh.verts.len();
        who.head(g, 0.0031, |p| p.y > 0.24);
        smudge(g, first);
        fringe(g, &who, 0.0085, 0.230);
        beard(g, &who, 0.040, 0.030, 360);
        watch_cap(g, cap);
    });
    roll(&mut g, [0.190, 0.165, 0.110], 4.0, 3.0, |a| {
        let (s, c) = (a * TAU).sin_cos();
        (neck + v3(s * 0.086, 0.012 - 0.024 * c, c * 0.084 - 0.018), 0.026, 0.019)
    });
    Soul { mesh: g.mesh, face }
}

/// Knitted, with its edge rolled up.
fn watch_cap(g: &mut Geo, wool: C3) {
    let (nu, nv) = (128, 24);
    let mut p = vec![];
    for j in 0..=nv {
        for i in 0..=nu {
            let (a, k) = (TAU * i as f32 / nu as f32, j as f32 / nv as f32);
            let (s, c) = a.sin_cos();
            let out = (k * PI * 0.5).sin().powf(0.80);
            let rib = 1.0 + 0.012 * (a * 32.0).cos() * smooth(0.0, 0.4, k);
            let slouch = 0.010 * (a * 2.0 + 1.0).sin() * (1.0 - k);
            p.push(v3(s * 0.0850 * out * rib, 0.100 * (k * PI * 0.5).cos().max(0.0).powf(0.75) + slouch, c * 0.1040 * out * rib - 0.018 * (1.0 - k)));
        }
    }
    g.place(v3(0.0, 0.2120, -0.006), Quat::from_rotation_x(-0.16), |g| {
        let knit = |q: Vec3| wool.map(|c| c * (0.75 + 0.5 * noise3(q * 90.0)));
        cloth(g, nu + 1, &p, true, 0.003, wool.map(|c| c * 0.6), knit, |q| q);
        let mut p = vec![];
        for j in 0..=10 {
            for i in 0..=nu {
                let (a, b) = (TAU * i as f32 / nu as f32, TAU * j as f32 / 10.0);
                let r = 0.0105 + 0.0016 * (a * 32.0).cos();
                let out = v3(a.sin(), 0.0, a.cos());
                p.push(v3(a.sin() * 0.0890, 0.004, a.cos() * 0.1080) + out * b.cos() * r + Vec3::Y * b.sin() * (0.021 + 0.0016 * (a * 32.0).cos()));
            }
        }
        cloth(g, nu + 1, &p, true, 0.001, wool, knit, |q| q - v3(q.x, 0.0, q.z).normalize_or(Vec3::Z) * 0.098);
    });
}

/// One who has just come, or is just going, and has not put the pack down.
fn laden(boot: &Mesh) -> Soul {
    let who = Look { skin: [0.30, 0.175, 0.115], seed: 33.0, old: 0.35, thin: 0.5, stubble: 0.7, lids: 0.7, ..PLAIN };
    let (cloak, under) = ([0.120, 0.120, 0.130], [0.100, 0.085, 0.070]);
    let f = move |p: Vec3| {
        let mut d = smin(skirts(p, 0.20, 1.10, v2(0.225, 0.205), v2(0.145, 0.120), 11.0, 0.030, 9.0), trunk(p, 0.0, 9.0), 0.05);
        for s in [-1.0f32, 1.0] {
            // Thumbs in the straps, under the cloak.
            d = smin(d, sleeve(p, [v3(s * 0.176, 1.345, 0.0), v3(s * 0.255, 1.090, 0.050), v3(s * 0.110, 1.215, 0.175)], [0.064, 0.060, 0.055], s + 9.0), 0.02);
        }
        d
    };
    let pack = |p: Vec3| {
        let q = p - v3(0.0, 1.150, -0.247);
        let mut d = boxd(q, Vec3::ZERO, v3(0.165, 0.205, 0.105), 0.075);
        d += 0.012 * (1.0 - fold(q.y * 13.0 + q.x * 5.0 + noise3(q * 9.0))) - 0.006;
        // A blanket rolled on top of it.
        let r = v3(0.0, q.y - 0.245, q.z - 0.010).length() - 0.066;
        let swirl = 0.004 * ((q.z - 0.010).atan2(q.y - 0.245) + 9.0 * v3(0.0, q.y - 0.245, q.z - 0.010).length() * 9.0).sin();
        smin(d, r.max(q.x.abs() - 0.215) + swirl, 0.012)
    };
    let mut g = new();
    boots(&mut g, boot, 0.098, 0.20);
    sewn(&mut g, v3(-0.33, 0.16, -0.30), v3(0.33, 1.46, 0.32), 0.0165, Mat::Cloth, &f, |p| p.y > 0.80 && (0.35..1.75).contains(&round(p, 0.0)), |p| worn(under, p));
    sewn(&mut g, v3(-0.24, 0.92, -0.40), v3(0.24, 1.50, -0.13), 0.0110, Mat::Cloth, &pack, |_| false, |p| if p.y > 1.335 { [0.235, 0.170, 0.095].map(|c| c * (0.8 + 0.4 * noise3(p * 20.0))) } else { worn([0.175, 0.145, 0.095], p) });
    g.mat(Mat::Leather, [0.075, 0.050, 0.034]);
    for s in [-1.0f32, 1.0] {
        let path: Vec<Vec3> = (0..=10).map(|i| {
            let a = -0.7 + 4.6 * i as f32 / 10.0;
            v3(s * 0.095, 1.150 + 0.222 * a.sin(), -0.247 - 0.121 * a.cos())
        }).collect();
        g.sweep(&[v2(-0.014, -0.003), v2(0.014, -0.003), v2(0.014, 0.003), v2(-0.014, 0.003)], &path, Vec3::X, false, true);
        g.bar(v3(s * 0.12, 1.36, -0.327), v3(s * 0.12, 1.36, -0.167), 0.006, 0.006, 5);
    }
    let neck = v3(0.0, 1.405, 0.012);
    // In front only: the pack is over the rest.
    let p = fall(&Fall { over: &f, about: v3(0.0, 0.0, -0.01), from: 0.10, to: TAU - 0.10, neck: 0.085, top: &|a| neck.y + 0.036 - 0.018 * a.cos(), hem: &|a| if a.cos() < -0.25 { 1.30 } else { 0.62 + 0.10 * (a * 2.0).cos() }, gap: 0.013, folds: 13.0, deep: 0.045, seed: 6.0 }, 100, 28);
    cloth(&mut g, 101, &p, false, 0.007, cloak.map(|c| c * 0.6), |p| ashen(worn(cloak, p), p, 1.42), |p| v3(p.x, 0.12, p.z));
    let face = head_at(&mut g, neck, Quat::from_rotation_y(0.18) * Quat::from_rotation_x(0.08), |g| {
        who.head(g, 0.0044, |p| p.z < 0.0);
        let p = hood(56, 30, 0.026, 0.90, 0.03, 5.0);
        cloth(g, 57, &p, false, 0.007, cloak.map(|c| c * 0.35), |q| ashen(worn(cloak, q + Vec3::Y * 0.6), q, 0.36), |q| q - v3(0.0, 0.17, -0.03));
    });
    collar(&mut g, neck, cloak, 3.0);
    Soul { mesh: g.mesh, face }
}

/// One wrapped to the eyes against the wind, in a cloak to the ankles.
fn wrapped(boot: &Mesh) -> Soul {
    let who = Look { skin: [0.25, 0.140, 0.092], seed: 37.0, old: 0.4, thin: 0.3, lids: 0.75, hair: [0.05, 0.04, 0.03], ..PLAIN };
    let (cloak, cloth_) = ([0.150, 0.110, 0.085], [0.265, 0.235, 0.185]);
    let f = move |p: Vec3| {
        let mut d = smin(skirts(p, 0.115, 1.10, v2(0.225, 0.205), v2(0.145, 0.120), 12.0, 0.030, 14.0), trunk(p, 0.004, 14.0), 0.05);
        for s in [-1.0f32, 1.0] {
            // Arms crossed inside it, for the warmth.
            d = smin(d, limb(p, v3(s * 0.176, 1.345, 0.0), v3(s * 0.240, 1.090, 0.080), 0.064, 0.062).min(limb(p, v3(s * 0.240, 1.090, 0.080), v3(-s * 0.06, 1.130, 0.190), 0.062, 0.056)), 0.02);
        }
        d
    };
    let mut g = new();
    boots(&mut g, boot, 0.090, 0.15);
    sewn(&mut g, v3(-0.33, 0.08, -0.30), v3(0.33, 1.42, 0.32), 0.0165, Mat::Cloth, &f, |p| p.y > 0.30 && !(-0.9..0.4).contains(&p.x.atan2(p.z)), |p| worn(cloak.map(|c| c * 0.6), p));
    let neck = v3(0.0, 1.405, 0.012);
    let p = fall(&Fall { over: &f, about: v3(0.0, 0.0, -0.01), from: 0.06, to: TAU - 0.42, neck: 0.085, top: &|a| neck.y + 0.030 - 0.018 * a.cos(), hem: &|a| 0.175 + 0.012 * (a * 3.0).sin(), gap: 0.013, folds: 14.0, deep: 0.062, seed: 9.0 }, 120, 38);
    cloth(&mut g, 121, &p, false, 0.007, cloak.map(|c| c * 0.6), |p| ashen(worn(cloak, p), p, 1.42), |p| v3(p.x, 0.12, p.z));
    let face = head_at(&mut g, neck, Quat::from_rotation_y(-0.15) * Quat::from_rotation_x(0.05), |g| {
        who.head(g, 0.0040, |p| p.z < 0.0 || p.y > 0.25 || p.y < 0.10);
        let bind = |g: &mut Geo, seed: f32, y: f32, r: f32, tilt: f32, tall: f32| {
            roll(g, cloth_, seed, 2.0, |a| {
                let (s, c) = (a * TAU).sin_cos();
                (v3(s * r * 0.86, y + tilt * c + 0.004 * (a * TAU * 2.0 + seed).sin(), c * r * 1.03 - 0.004), tall, 0.016)
            });
        };
        // Round the head, and over the nose.
        bind(g, 1.0, 0.232, 0.099, 0.004, 0.026);
        bind(g, 2.0, 0.262, 0.087, -0.010, 0.026);
        bind(g, 3.0, 0.118, 0.097, 0.006, 0.030);
        bind(g, 4.0, 0.080, 0.096, 0.000, 0.030);
        g.mat(Mat::Cloth, cloth_.map(|c| c * 0.8));
        g.at(v3(0.0, 0.258, -0.010), |g| g.with(Affine3A::from_scale(v3(0.076, 0.050, 0.090)), |g| ball(g, 20)));
        g.at(v3(0.0, 0.180, -0.060), |g| g.with(Affine3A::from_scale(v3(0.074, 0.070, 0.048)), |g| ball(g, 16)));
    });
    collar(&mut g, neck, cloth_, 7.0);
    Soul { mesh: g.mesh, face }
}

/// Everybody, in the order the camps are laid out in.
pub struct Folk {
    pub prior: Soul,
    pub novice: Soul,
    pub lorn: Soul,
    pub praying: Soul,
    pub shawled: Soul,
    pub prostrate: Soul,
    pub marrable: Soul,
    pub counter: Soul,
    pub sitter: Soul,
    pub laden: Soul,
    pub wrapped: Soul,
    /// On its pole, with nobody in it.
    pub coat: Mesh,
}

/// All made at once, side by side: it is the same work, and nobody waits for it.
pub fn folk() -> Folk {
    let (h, boot) = (Hands::new(), props::boot());
    let (h, boot) = (&h, &boot);
    std::thread::scope(|s| {
        let a = s.spawn(move || (prior(h), laden(boot), prostrate(h)));
        let b = s.spawn(move || (novice(h), sister(h, boot)));
        let c = s.spawn(move || (cold(h), tally(h, boot)));
        let d = s.spawn(move || (winder(h, boot), praying(h)));
        let (shawled, wrapped, coat) = (shawled(h), wrapped(boot), empty());
        let ((prior, laden, prostrate), (novice, marrable), (lorn, counter), (sitter, praying)) = (a.join().unwrap(), b.join().unwrap(), c.join().unwrap(), d.join().unwrap());
        Folk { prior, novice, lorn, praying, shawled, prostrate, marrable, counter, sitter, laden, wrapped, coat }
    })
}
