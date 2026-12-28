const SCALE = array<f32, 30>(3.20000, 1.60000, 1.52000, 2.20000, 2.11000, 3.15000, 3.50000, 2.40000, 2.00000, 1.60000, 0.80000, 0.70000, 0.42000, 1.50000, 2.80000, 0.50000, 0.90000, 0.50000, 3.20000, 2.40000, 1.50000, 0.36000, 1.00000, 1.20000, 0.90000, 1.20000, 2.40000, 1.00000, 1.00000, 1.00000);
const RELIEF = array<f32, 30>(0.02201, 0.00372, 0.03203, 0.03063, 0.03300, 0.05816, 0.26258, 0.00992, 0.04983, 0.00143, 0.00055, 0.00192, 0.00241, 0.00414, 0.00772, 0.00062, 0.01539, 0.00027, 0.00502, 0.00068, 0.00169, 0.00081, 0.00365, 0.09741, 0.00284, 0.00653, 0.00420, 0.01960, 0.00000, 0.00000);
const METAL = array<f32, 30>(0.00000, 0.00000, 0.00000, 0.00000, 0.00000, 0.00000, 0.00000, 0.00000, 0.00000, 0.90000, 1.00000, 0.75000, 0.00000, 0.00000, 0.00000, 0.00000, 0.00000, 0.00000, 0.00000, 0.00000, 0.00000, 0.00000, 0.00000, 0.00000, 0.00000, 0.00000, 1.00000, 0.00000, 0.00000, 0.00000);
const STONE = array<f32, 30>(1.00000, 0.90000, 1.00000, 0.25000, 0.00000, 0.00000, 0.50000, 0.00000, 0.00000, 0.35000, 0.00000, 0.00000, 0.00000, 0.20000, 0.60000, 0.00000, 0.00000, 0.00000, 0.00000, 0.00000, 0.00000, 0.00000, 0.00000, 0.90000, 0.00000, 0.00000, 0.00000, 0.00000, 0.00000, 0.00000);
const GRAIN = array<f32, 30>(1.00000, 1.00000, 1.00000, 1.00000, 1.00000, 1.00000, 1.00000, 0.55000, 1.00000, 1.00000, 1.00000, 1.00000, 0.30000, 0.30000, 0.55000, 0.15000, 1.00000, 0.06000, 0.55000, 0.15000, 0.15000, 0.15000, 0.30000, 1.00000, 0.30000, 0.06000, 0.30000, 0.06000, 0.06000, 1.00000);
const EARTH = 4u;
const GRASS = 5u;
const ROCK = 6u;
const COBBLE = 3u;
const GLASS = 25u;
const GLOW = 28u;
const GROUND = 29u;
const CLOTH = 12u;
const WAX = 17u;
const PLASTER = 14u;
const RUBBLE = 2u;
const BARK = 8u;
const BROCADE = 24u;
const LEAVES = 27u;
struct Zone { c: vec4f, h: vec4f, p: vec4f, fill: vec4f }
// A doorway. sun_dir.w: 1 where it leads back into the same place. sun_col.w: how far below
// the sill the sun from beyond it gets, and a little; 0 if none comes in.
struct Gate { r: vec4f, u: vec4f, n: vec4f, o: vec4f, sun_dir: vec4f, sun_col: vec4f }
struct View {
    vp: mat4x4f,
    cam: vec4f,        // position, time
    right: vec4f,      // camera axes; w: tan of half the field of view
    up: vec4f,
    back: vec4f,       // w: near plane
    clip: vec4f,       // keep points on the positive side
    sun_dir: vec4f,    // w: strength of visible beams
    sun_col: vec4f,    // w: first shadow layer, or -1
    zenith: vec4f,     // w: cloud cover
    horizon: vec4f,    // w: weathering
    glow: vec4f,       // w: wind
    ground: vec4f,     // w: 1 when there is a sky
    cloud_lit: vec4f,  // w: how far beams are traced
    cloud_dark: vec4f, // w: height of the mist's floor
    amb_up: vec4f,
    amb_down: vec4f,
    mist: vec4f,       // w: density
    air: vec4f,        // mist height, air distance, air power, motes
    casc: array<mat4x4f, 4>,
    splits: vec4f,
    texel: vec4f,
    zones: array<Zone, 8>,
    gates: array<Gate, 4>,
    counts: vec4u,     // zones, gates, first light, first cluster
    screen: vec4f,     // width, height, beam steps, shadow map size
    prev: mat4x4f,     // from this frame's view of things to the last one's
    prev_t: vec4f,     // last frame's half field of view x and y; z: 1 when there was one; w: 1 if stone has depth up close
    probe_o: vec4f,    // corner of the probes' box; w: 1 when there are any
    probe_s: vec4f,    // one over their spacing; w: first layer
    probe_d: vec4f,    // how many each way; w: the smallest spacing
    probe_n: vec4f,    // size of the shared texture; w: how many panes
    panes: array<Pane, 4>,
    pulse: vec4f,      // where a note began, and how far it has spread
    pulse_c: vec4f,    // its colour, already faded
    heaven: vec4f,     // how bright the stars are; height of a sea of cloud, and 1 if there is one; how far it is an ordinary night
    deep: vec4f,       // height of the sea overhead, and 1 if there is one
    rings: array<vec4f, 4>, // where the sea was struck (x, z), how long ago, how hard
}
struct Pane { o: vec4f, r: vec4f, u: vec4f }
// gate: which doorway it comes through, or below nothing; 1 if from this side; how broad it is, squared;
// 1 under a silk shade.
struct Light { pos: vec4f, col: vec4f, gate: vec4f }

@group(0) @binding(0) var<uniform> V: View;
@group(0) @binding(1) var<storage, read> lights: array<Light>;
@group(0) @binding(2) var<storage, read> clusters: array<u32>;
@group(0) @binding(3) var sun_map: texture_depth_2d_array;
@group(0) @binding(4) var point_map: texture_depth_cube_array;
@group(0) @binding(5) var samp_cmp: sampler_comparison;
@group(0) @binding(6) var samp: sampler;
@group(0) @binding(7) var tex_albedo: texture_2d_array<f32>;
@group(0) @binding(8) var tex_surface: texture_2d_array<f32>;
@group(0) @binding(9) var tex_noise: texture_2d<f32>;
@group(0) @binding(10) var tex_glyph: texture_2d<f32>;
@group(0) @binding(11) var samp_clamp: sampler;
@group(0) @binding(12) var probe_r: texture_3d<f32>;
@group(0) @binding(13) var probe_g: texture_3d<f32>;
@group(0) @binding(14) var probe_b: texture_3d<f32>;
@group(0) @binding(15) var last_color: texture_2d<f32>;
@group(0) @binding(16) var last_depth: texture_2d<f32>;

const PI = 3.14159265;
const CX = 16u; const CY = 9u; const CZ = 24u;

fn sq(x: f32) -> f32 { return x * x; }
fn ign(p: vec2f) -> f32 { return fract(52.9829189 * fract(dot(p, vec2f(0.06711056, 0.00583715)))); }
fn hash21(p: vec2f) -> f32 { return fract(sin(dot(p, vec2f(127.1, 311.7))) * 43758.547); }

/// Light gathered by moving water: a wandering net of bright threads. Two slow
/// noises cross each other, and it is brightest where they agree.
fn net_of_light(p: vec2f, blur: f32) -> f32 {
    let t = V.cam.w;
    let w = textureSampleLevel(tex_noise, samp, p * 0.017 + vec2f(t * 0.0031, -t * 0.0023), blur).gb - 0.5;
    let a = textureSampleLevel(tex_noise, samp, p * 0.034 + w * 0.10 + vec2f(t * 0.0060, t * 0.0021), blur).b;
    let b = textureSampleLevel(tex_noise, samp, p.yx * 0.029 - w * 0.09 + vec2f(-t * 0.0043, t * 0.0051) + 0.37, blur).b;
    let k = saturate(1.0 - abs(a - b) * (9.0 - blur));
    return k * k * k;
}

/// How the sea overhead stands up in rings after a bell.
fn rung(p: vec2f) -> f32 {
    var s = 0.0;
    for (var i = 0; i < 4; i++) {
        let r = V.rings[i];
        if (r.w <= 0.0) { continue; }
        let d = distance(p, r.xy);
        let front = r.z * 11.0;
        let b = front - d;
        s += sin(b * 1.25) * exp(-abs(b - 5.0) * 0.14) * smoothstep(-2.0, 1.5, b) * r.w * exp(-r.z * 0.16);
    }
    return s;
}

/// The underside of the sea, looking up at it.
fn overhead(p: vec3f, dir: vec3f, dist: f32) -> vec3f {
    let q = p.xz;
    let t = V.cam.w;
    let e = 0.9;
    let far = smoothstep(20.0, 160.0, dist);
    let h = vec3f(
        textureSampleLevel(tex_noise, samp, q * 0.011 + vec2f(t * 0.0016, t * 0.0009), 1.0).b,
        textureSampleLevel(tex_noise, samp, (q + vec2f(e, 0.0)) * 0.011 + vec2f(t * 0.0016, t * 0.0009), 1.0).b,
        textureSampleLevel(tex_noise, samp, (q + vec2f(0.0, e)) * 0.011 + vec2f(t * 0.0016, t * 0.0009), 1.0).b);
    let rr = vec3f(rung(q), rung(q + vec2f(e, 0.0)), rung(q + vec2f(0.0, e)));
    let tilt = (h.yz - h.x) * 5.0 + (rr.yz - rr.x) * 0.55;
    // Straight up you see out through it. Lower down it is a mirror for the dark.
    let n = normalize(vec3f(-tilt.x, 1.0, -tilt.y));
    let up = saturate(dot(dir, n));
    let window = smoothstep(0.42, 0.86, up);
    let threads = net_of_light(q * 0.42 + tilt * 3.0, 0.0) * (1.0 - 0.65 * far) + 0.22 * far;
    let fine = net_of_light(q * 1.3 + tilt * 5.0 + 40.0, 0.0) * smoothstep(80.0, 20.0, dist);
    let sun = max(dot(normalize(dir + vec3f(tilt.x, 0.0, tilt.y) * 0.8), V.sun_dir.xyz), 0.0);
    var c = mix(vec3f(0.10, 0.215, 0.235), vec3f(0.30, 0.53, 0.55), window);
    c += vec3f(0.62, 0.92, 0.94) * (threads * (0.25 + 0.55 * window) + fine * 0.16);
    c += vec3f(1.0, 1.0, 0.92) * (pow(sun, 260.0) * 3.0 + pow(sun, 26.0) * 0.42);
    c += vec3f(0.62, 0.92, 0.94) * max(rr.x, 0.0) * 0.55;
    return c;
}

/// Which way one size of wave leans.
fn chop(p: vec2f, f: f32, pace: f32, dist: f32) -> vec2f {
    let q = p * f + vec2f(0.0042, -0.0031) * V.cam.w * pace;
    let e = 0.012;
    let lod = clamp(log2(max(dist * f, 0.25)) - 1.0, 0.0, 6.0);
    let h = textureSampleLevel(tex_noise, samp, q, lod).b;
    return vec2f(textureSampleLevel(tex_noise, samp, q + vec2f(e, 0.0), lod).b - h, textureSampleLevel(tex_noise, samp, q + vec2f(0.0, e), lod).b - h);
}

/// The top of the same sea, from above it, on a fine afternoon.
fn open_water(p: vec3f, dir: vec3f, dist: f32) -> vec3f {
    let near = smoothstep(90.0, 8.0, dist);
    let tilt = (chop(p.xz, 0.013, 1.0, dist) * 0.55 + chop(p.xz, 0.047, 2.2, dist) * 0.30 + chop(p.xz, 0.16, 4.5, dist) * 0.16 * near + chop(p.xz, 0.62, 7.0, dist) * 0.17 * smoothstep(14.0, 3.0, dist)) * 1.5;
    let n = normalize(vec3f(-tilt.x, 1.0, -tilt.y));
    let c = saturate(-dot(dir, n));
    let f = 0.03 + 0.97 * pow(1.0 - c, 5.0);
    var r = reflect(dir, n);
    r.y = abs(r.y) + 0.02;
    let s = max(dot(normalize(r), V.sun_dir.xyz), 0.0);
    // As much light in it as there is over it: none to speak of by night.
    let deep = mix(vec3f(0.012, 0.055, 0.058), vec3f(0.03, 0.115, 0.105), pow(c, 1.5)) * clamp(V.amb_up.z / 0.30, 0.10, 1.0);
    return mix(deep, sky_soft(normalize(r)), f) + V.sun_col.rgb * (pow(s, 420.0) * 1.6 + pow(s, 40.0) * 0.035);
}

/// How much more or less of the sun gets down to a point on the bottom.
fn dappled(p: vec3f) -> f32 {
    if (V.deep.y < 0.5) { return 1.0; }
    let up = max(V.deep.x - p.y, 0.0);
    let q = p.xz + V.sun_dir.xz / max(V.sun_dir.y, 0.2) * up;
    let d = distance(p, V.cam.xyz);
    let k = net_of_light(q * 0.95, clamp(log2(max(d, 1.0) * 0.07), 0.0, 4.0));
    return mix(0.62 + 1.45 * k + 0.5 * rung(q), 1.0, smoothstep(50.0, 130.0, d) * 0.7);
}

fn cloud_density(q: vec2f) -> f32 {
    let t = V.cam.w * V.glow.w * 0.0009;
    let a = textureSampleLevel(tex_noise, samp, q * 0.021 + vec2f(t, t * 0.4), 0.0).r;
    let b = textureSampleLevel(tex_noise, samp, q * 0.067 + vec2f(t * 1.8, -t) + a * 0.11, 0.0).g;
    let c = textureSampleLevel(tex_noise, samp, q * 0.19 + vec2f(-t * 1.4, t * 2.2) + b * 0.09, 0.0).b;
    let d = textureSampleLevel(tex_noise, samp, q * 0.53 + b * 0.05, 0.0).a;
    return a * 0.52 + b * 0.27 + c * 0.14 + d * 0.07;
}

/// Stars all round, and the pale river of them.
fn starlight(d: vec3f) -> vec3f {
    let a = abs(d);
    var uv = d.xy / a.z;
    var f = 4.0 + f32(d.z > 0.0);
    if (a.x >= a.y && a.x >= a.z) { uv = d.yz / a.x; f = f32(d.x > 0.0); }
    else if (a.y >= a.z) { uv = d.xz / a.y; f = 2.0 + f32(d.y > 0.0); }
    let px = V.right.w * 2.0 / V.screen.x;
    let pole = vec3f(0.36, 0.62, -0.70);
    let e1 = normalize(cross(pole, vec3f(0.0, 1.0, 0.0)));
    let e2 = cross(pole, e1);
    let round = atan2(dot(d, e1), dot(d, e2)) / 6.2831853;
    let off = dot(d, pole);
    let n1 = textureSampleLevel(tex_noise, samp, vec2f(round * 3.0, off * 0.45), 0.0);
    let n2 = textureSampleLevel(tex_noise, samp, vec2f(round * 9.0, off * 1.7 + 0.3), 0.0);
    let river = exp(-sq((off + (n1.r - 0.5) * 0.16) * 4.2));
    let dust = smoothstep(0.42, 0.68, n2.g * 0.6 + n1.b * 0.4) * exp(-sq(off * 8.0));
    var c = vec3f(0.0022, 0.0030, 0.0062) + river * (0.35 + n2.r) * vec3f(0.030, 0.031, 0.044) * (1.0 - 0.75 * dust);
    c += vec3f(0.018, 0.006, 0.014) * sq(max(n1.g - 0.45, 0.0) * 3.0) * river;
    for (var l = 0; l < 4; l++) {
        let n = 13.0 * pow(2.15, f32(l));
        let q = uv * n;
        let i = floor(q);
        let h = hash21(i + f * 71.3 + f32(l) * 17.7);
        let h2 = fract(h * 57.31);
        let h3 = fract(h * 913.7);
        let r = length(q - i - 0.15 - 0.7 * vec2f(h2, h3)) / n;
        let mag = pow(fract(h * 331.1), 24.0 - 6.0 * river) * (0.7 + river * f32(l) * 0.35);
        let fine = 0.00055 + 0.0008 * mag;
        let size = max(px * 0.62, fine);
        let blink = 0.86 + 0.14 * sin(V.cam.w * (0.7 + 2.0 * h2) + h3 * 6.28);
        let tone = mix(vec3f(1.0, 0.74, 0.50), vec3f(0.66, 0.80, 1.0), smoothstep(0.1, 0.7, h3));
        c += tone * exp(-sq(r / size)) * mag * blink * sq(fine / size) * vec4f(7.0, 4.5, 3.0, 2.2)[l];
        c += tone * exp(-r / 0.004) * sq(mag) * 0.05 * f32(l == 0);
    }
    return c;
}

fn swell(p: vec2f) -> f32 {
    let t = V.cam.w * V.glow.w;
    let a = textureSampleLevel(tex_noise, samp, p * 0.00052 + vec2f(t * 0.00006, 0.0), 2.0).r;
    let b = textureSampleLevel(tex_noise, samp, p * 0.0021 + vec2f(t * 0.00018, a * 0.1), 3.0).g;
    let c = textureSampleLevel(tex_noise, samp, p * 0.0083 + vec2f(-t * 0.0006, b * 0.1), 4.0).b;
    return smoothstep(0.22, 0.80, a * 0.46 + b * 0.40 + c * 0.14);
}
fn tops(p: vec2f, t: f32, amp: f32) -> f32 {
    return V.heaven.y - amp * mix(0.45, 1.0 - swell(p), exp(-t / 1100.0));
}
struct Sea { col: vec3f, far: f32 }
/// Looking down on cloud: follow the ray until it goes in. Far away the tops
/// are drawn level, as they are too thin there to find by stepping.
fn sea_of_cloud(d: vec3f) -> Sea {
    let amp = 34.0;
    let floor_y = V.heaven.y - amp;
    let from0 = max((V.heaven.y - V.cam.y) / d.y, 0.0);
    let to = min((floor_y - V.cam.y) / d.y, from0 + 5000.0);
    let n = 30;
    var t0 = from0;
    var t1 = from0;
    var got = 0.0;
    for (var k = 1; k <= n; k++) {
        let u = f32(k) / f32(n);
        t1 = from0 + (to - from0) * u * mix(u, 1.0, 0.35);
        let p = V.cam.xyz + d * t1;
        if (p.y < tops(p.xz, t1, amp)) { got = 1.0; break; }
        t0 = t1;
    }
    for (var k = 0; k < 5 && got > 0.5; k++) {
        let m = (t0 + t1) * 0.5;
        let p = V.cam.xyz + d * m;
        if (p.y < tops(p.xz, m, amp)) { t1 = m; } else { t0 = m; }
    }
    let p = V.cam.xyz + d * t1;
    let h = swell(p.xz);
    let e = 5.0 + t1 * 0.012;
    let g = vec2f(swell(p.xz + vec2f(e, 0.0)) - h, swell(p.xz + vec2f(0.0, e)) - h) * amp / e;
    let nrm = normalize(vec3f(-g.x, 0.55, -g.y));
    let fine = textureSampleLevel(tex_noise, samp, p.xz * 0.031 + h, 0.0).a - 0.5;
    let lit = clamp(dot(nrm, V.sun_dir.xyz) * 0.75 + 0.35 + fine * 0.22, 0.0, 1.0) * smoothstep(-0.35, 0.65, h);
    let s = max(dot(d, V.sun_dir.xyz), 0.0);
    var c = mix(mix(V.cloud_dark.rgb, V.mist.rgb, 0.40), V.cloud_lit.rgb, lit);
    c += V.glow.rgb * pow(s, 5.0) * 0.5 * (0.3 + h);
    let away = 1.0 - exp(-pow(t1 / 2600.0, 1.3));
    return Sea(mix(c, V.horizon.rgb + V.glow.rgb * pow(s, 4.0) * 0.6, away), t1);
}

/// Inside a sea of cloud it is white all round, a little more so towards the
/// sun. `over`: 0 while in it, 1 once out of the top.
struct Within { white: vec3f, over: f32 }
fn within(d: vec3f) -> Within {
    // It thins overhead first.
    let up = smoothstep(0.0, 0.40, d.y);
    let over = smoothstep(-1.0 - 15.0 * up, 7.0 - 8.0 * up, V.cam.y - V.heaven.y);
    if (over >= 1.0) { return Within(vec3f(0.0), 1.0); }
    // Thicker and thinner patches go by, near ones faster than far ones.
    let w = d * d;
    var n = 0.0;
    for (var k = 0; k < 2; k++) {
        let q = (V.cam.xyz + d * vec2f(11.0, 38.0)[k] + vec3f(V.cam.w * 0.3, 0.0, 0.0)) * vec2f(0.013, 0.0061)[k];
        n += textureSampleLevel(tex_noise, samp, q.zy, 0.0).r * w.x + textureSampleLevel(tex_noise, samp, q.xz, 0.0).r * w.y + textureSampleLevel(tex_noise, samp, q.xy, 0.0).r * w.z;
    }
    let s = max(dot(d, V.sun_dir.xyz), 0.0);
    return Within(V.mist.rgb * (0.62 + 0.38 * n) + V.glow.rgb * (0.34 * pow(s, 4.0) * (0.55 + 0.45 * n)), over);
}

/// The sky in a direction, without mist. Distant things fade to exactly this.
/// Set while working out haze: what is in front of the sun hides it, however
/// far off it is.
var<private> hazy: bool = false;
fn sky(d: vec3f) -> vec3f {
    var w = Within(vec3f(0.0), 1.0);
    if (V.heaven.z >= 0.5) {
        w = within(d);
        if (w.over <= 0.0) { return w.white; }
    }
    return mix(w.white, sky_over(d), w.over);
}
fn sky_over(d: vec3f) -> vec3f {
    let y = d.y;
    let night = V.heaven.w;
    var stars = vec3f(0.0);
    if (V.heaven.x > 0.0 || (night > 0.0 && y > 0.0)) { stars = starlight(d); }
    if (V.heaven.x > 0.0) { return stars * V.heaven.x + mix(V.horizon.rgb, V.zenith.rgb, abs(y)); }
    if (V.heaven.z > 0.5 && y < -0.002) { return sea_of_cloud(d).col; }
    let up = clamp(y, 0.0, 1.0);
    let s = max(dot(d, V.sun_dir.xyz), 0.0);
    var c = mix(V.horizon.rgb, V.zenith.rgb, pow(up, 0.42));
    // The low light gathers along the horizon beneath the sun.
    let flat_d = normalize(vec2f(d.x, d.z) + vec2f(1e-5));
    let flat_s = normalize(vec2f(V.sun_dir.x, V.sun_dir.z) + vec2f(1e-5));
    let side = max(dot(flat_d, flat_s), 0.0);
    let band = exp(-abs(y - V.sun_dir.y * 0.35) * 5.5);
    c += V.glow.rgb * (pow(side, 3.0) * band * 0.75 + pow(s, 6.0) * 0.30 + pow(s, 48.0) * 0.55);
    if (V.zenith.w > 0.001 && y > 0.0) {
        let q = d.xz / (y + 0.16) * 6.0;
        let n = cloud_density(q);
        let edge = 1.0 - V.zenith.w;
        let m = smoothstep(edge - 0.10, edge + 0.16, n);
        let toward = flat_s * 1.1;
        let n2 = cloud_density(q + toward);
        let lit = clamp(0.5 + (n - n2) * 4.5, 0.0, 1.0);
        let warm = pow(s, 2.0) * 0.75 + 0.25 * side * (1.0 - up);
        var cc = mix(V.cloud_dark.rgb, V.cloud_lit.rgb, clamp(lit * (0.09 + warm), 0.0, 1.0));
        cc *= 0.80 + 0.45 * (1.0 - smoothstep(edge, edge + 0.35, n));
        c = mix(c, cc, m * smoothstep(0.0, 0.16, y) * 0.94);
    }
    if (night > 0.0 && y > 0.0) {
        // Stars go out towards the horizon and round the moon.
        let clear = smoothstep(0.02, 0.35, y) * (1.0 - 0.85 * pow(s, 60.0));
        c += stars * night * clear;
    }
    if (hazy) {
    } else if (night < 0.5) {
        let disc = smoothstep(0.99985, 0.99994, dot(d, V.sun_dir.xyz));
        c += V.sun_col.rgb * disc * 2.2 * smoothstep(-0.01, 0.02, y);
    } else if (s > 0.999) {
        // The moon: a face, with the seas on it, and lit from one side.
        let e1 = normalize(cross(V.sun_dir.xyz, vec3f(0.0, 1.0, 0.0)));
        let q = vec2f(dot(d, e1), dot(d, cross(V.sun_dir.xyz, e1))) / 0.0215;
        let r = length(q);
        let seas = textureSampleLevel(tex_noise, samp, q * 0.11 + 0.37, 2.0).r;
        let full = sqrt(max(1.0 - r * r, 0.0));
        let lit = smoothstep(-0.12, 0.30, dot(vec3f(q, full), normalize(vec3f(-0.62, -0.30, 0.72))));
        let face = vec3f(1.0, 0.95, 0.84) * (0.42 + 0.75 * smoothstep(0.34, 0.60, seas)) * lit;
        let on = smoothstep(1.0, 0.965, r);
        c = mix(c, face * 1.1 + c * 0.2, on * smoothstep(-0.01, 0.02, y) * smoothstep(0.5, 0.9, night));
    }
    if (V.heaven.z > 0.5) { return c; }
    c = mix(c, V.ground.rgb, smoothstep(0.0, -0.10, y));
    return c;
}

/// Sky without clouds or fine detail, for reflections and nearby haze.
fn sky_soft(d: vec3f) -> vec3f {
    let up = clamp(d.y, 0.0, 1.0);
    let s = max(dot(d, V.sun_dir.xyz), 0.0);
    var c = mix(V.horizon.rgb, V.zenith.rgb, pow(up, 0.42));
    c = mix(c, V.cloud_dark.rgb * 1.3, V.zenith.w * 0.7 * smoothstep(0.0, 0.3, up));
    c += V.glow.rgb * (pow(s, 6.0) * 0.4);
    if (V.heaven.x > 0.0) { return V.zenith.rgb + vec3f(0.006, 0.007, 0.011) * V.heaven.x; }
    if (V.heaven.z > 0.5) {
        let w = within(d);
        return mix(w.white, mix(c, V.ground.rgb, smoothstep(0.05, -0.15, d.y)), w.over);
    }
    return mix(c, V.ground.rgb, smoothstep(0.05, -0.15, d.y));
}

fn sun_shadow_tap(p: vec3f, layer: i32, i: i32) -> f32 {
    let q = V.casc[i] * vec4f(p, 1.0);
    let uv = q.xy * vec2f(0.5, -0.5) + 0.5;
    if (any(uv < vec2f(0.0)) || any(uv > vec2f(1.0)) || q.z > 1.0) { return 1.0; }
    return textureSampleCompareLevel(sun_map, samp_cmp, uv, layer + i, q.z);
}

fn cascade_of(depth: f32) -> i32 {
    var i = 3;
    if (depth < V.splits.x) { i = 0; } else if (depth < V.splits.y) { i = 1; } else if (depth < V.splits.z) { i = 2; }
    return i;
}

/// How much sun reaches a point: 0..1, softened.
fn sun_shadow(p: vec3f, n: vec3f, depth: f32, frag: vec2f) -> f32 {
    if (V.sun_col.w < 0.0) { return 1.0; }
    if (depth > V.splits.w) { return 1.0; }
    let i = cascade_of(depth);
    let texel = V.texel[i];
    let slope = clamp(1.0 - dot(n, V.sun_dir.xyz), 0.0, 1.0);
    let q = V.casc[i] * vec4f(p + n * texel * (1.0 + 2.2 * slope), 1.0);
    let uv = q.xy * vec2f(0.5, -0.5) + 0.5;
    let layer = i32(V.sun_col.w) + i;
    let a = ign(frag) * 6.2831;
    let rot = mat2x2f(cos(a), sin(a), -sin(a), cos(a));
    var s = 0.0;
    let r = (1.35 + 0.35 * f32(i == 0)) / V.screen.w;
    for (var k = 0; k < 8; k++) {
        let t = (f32(k) + 0.5) / 8.0;
        let b = f32(k) * 2.39996;
        let o = rot * (vec2f(cos(b), sin(b)) * sqrt(t)) * r;
        s += textureSampleCompareLevel(sun_map, samp_cmp, uv + o, layer, q.z - 0.00004);
    }
    return mix(s / 8.0, 1.0, smoothstep(V.splits.w * 0.85, V.splits.w, depth));
}

/// Slow patches of shade from clouds passing over.
fn cloud_shade(p: vec3f) -> f32 {
    if (V.zenith.w < 0.001) { return 1.0; }
    let t = V.cam.w * V.glow.w * 0.0022;
    let q = (p.xz - V.sun_dir.xz / max(V.sun_dir.y, 0.15) * p.y) * 0.0011 + vec2f(t, t * 0.3);
    let n = textureSampleLevel(tex_noise, samp, q, 0.0).r;
    return mix(1.0, smoothstep(0.30, 0.58, n), clamp(V.zenith.w * 0.8, 0.0, 0.75));
}

struct Round { r: vec4f, g: vec4f, b: vec4f }
/// Light arriving at a point from all round, bounced off everything.
fn round_at(p: vec3f, n: vec3f) -> Round {
    let q = clamp((p + n * V.probe_d.w * 0.35 - V.probe_o.xyz) * V.probe_s.xyz, vec3f(0.0), V.probe_d.xyz - 1.0);
    let at = (q + 0.5 + vec3f(0.0, 0.0, V.probe_s.w)) / V.probe_n.xyz;
    return Round(textureSampleLevel(probe_r, samp_clamp, at, 0.0), textureSampleLevel(probe_g, samp_clamp, at, 0.0), textureSampleLevel(probe_b, samp_clamp, at, 0.0));
}
fn towards(s: Round, n: vec3f, k: f32) -> vec3f {
    let l = vec4f(1.0, n * k);
    return max(vec3f(dot(s.r, l), dot(s.g, l), dot(s.b, l)), vec3f(0.0));
}

struct Amb { sky: f32, fill: vec3f }
/// Indoors, less of the sky gets in.
fn zones_at(p: vec3f) -> Amb {
    var a = Amb(1.0, vec3f(0.0));
    for (var i = 0u; i < V.counts.x; i++) {
        let z = V.zones[i];
        let d = p - z.c.xyz;
        let l = vec3f(d.x * z.p.z - d.z * z.p.y, d.y, d.x * z.p.y + d.z * z.p.z);
        let e = z.h.xyz - abs(l);
        let m = smoothstep(-z.h.w, z.h.w * 0.2, min(e.x, min(e.y, e.z)));
        a.sky = mix(a.sky, z.p.x, m);
        a.fill += z.fill.rgb * m;
    }
    return a;
}

struct Air { through: f32, add: vec3f }

/// What the air does to light over a distance: ground mist, then the long haze
/// that swallows the tower into whatever sky is behind it.
/// How far along a view ray this place begins: seen through a doorway, it is
/// only there from the doorway on.
fn begins(d: vec3f) -> f32 {
    let k = dot(V.clip.xyz, d);
    if (k < 1e-4) { return 0.0; }
    return max(-(dot(V.clip.xyz, V.cam.xyz) + V.clip.w) / k, 0.0);
}
fn air(pos: vec3f, d: vec3f, whole: f32, behind: vec3f) -> Air {
    let t0 = min(begins(d), whole);
    let dist = whole - t0;
    let h0 = V.cam.y + d.y * t0 - V.cloud_dark.w;
    let k = 1.0 / V.air.x;
    let e0 = exp(-clamp(h0 * k, -4.0, 40.0));
    let dy = d.y * k;
    var opt = dist;
    if (abs(dy) > 1e-5) { opt = (1.0 - exp(-clamp(dy * dist, -30.0, 60.0))) / dy; }
    let tm = exp(-clamp(V.mist.w * e0 * opt, 0.0, 30.0));
    let ta = exp(-pow(dist / V.air.y, V.air.z));
    let s = max(dot(d, V.sun_dir.xyz), 0.0);
    var mc = V.mist.rgb + V.glow.rgb * (0.34 * pow(s, 4.0) + 0.42 * pow(s, 24.0)) * smoothstep(-0.12, 0.10, d.y + 0.08);
    if (V.heaven.z > 0.5) {
        // In cloud there is no horizon for the glow to stop at.
        let w = within(d);
        mc = mix(w.white, mc, w.over);
    }
    var a: Air;
    a.through = ta * tm;
    a.add = behind * (1.0 - ta) * tm + mc * (1.0 - tm);
    return a;
}

/// Sunbeams made visible by dust: march the view ray through the shadow map.
fn beams(d: vec3f, dist: f32, frag: vec2f, steps: f32) -> vec3f { return beams_from(d, dist, ign(frag + 13.7), steps); }
/// The same where nothing can smooth it afterwards, in a place seen through a
/// doorway. Every four dots share the work: each starts its steps a quarter
/// further on than the last, and all of them show what the four found together.
fn beams_calm(d: vec3f, dist: f32, frag: vec2f, steps: f32) -> vec3f {
    let q = floor(frag * 0.5);
    let o = floor(frag) - q * 2.0;
    var v = beams_from(d, dist, (ign(q + 13.7) + o.x + o.y * 2.0) * 0.25, steps);
    v += dpdxFine(v) * (0.5 - o.x);
    v += dpdyFine(v) * (0.5 - o.y);
    return max(v, vec3f(0.0));
}
fn beams_from(d: vec3f, dist: f32, j: f32, steps: f32) -> vec3f {
    if (V.sun_dir.w <= 0.0 || V.sun_col.w < 0.0 || steps < 1.0) { return vec3f(0.0); }
    let n = i32(steps);
    let from0 = begins(d);
    let far = min(dist - from0, V.cloud_lit.w);
    if (far <= 0.0) { return vec3f(0.0); }
    var s = 0.0;
    let fwd = max(-dot(d, V.back.xyz), 0.05);
    for (var k = 0; k < n; k++) {
        let t = from0 + far * (f32(k) + j) / f32(n);
        let p = V.cam.xyz + d * t;
        let i = cascade_of(t * fwd);
        s += sun_shadow_tap(p, i32(V.sun_col.w), i);
    }
    let c = dot(d, V.sun_dir.xyz);
    let g = 0.62;
    let haze = (1.0 - g * g) / pow(1.0 + g * g - 2.0 * g * c, 1.5) * 0.25 + 0.012;
    // Straight up the beam that is thirty times what it is from the side, which
    // whites the window out. Let it be brighter there, but not blinding.
    let phase = haze / (1.0 + haze);
    return V.sun_col.rgb * (s / f32(n)) * (1.0 - exp(-far * V.sun_dir.w)) * phase;
}

fn gate_hit(g: Gate, p: vec3f, d: vec3f, soft: f32) -> f32 {
    let dn = dot(d, g.n.xyz);
    let past = dot(g.o.xyz - p, g.n.xyz);
    var t = past / select(dn, 1e-6, abs(dn) < 1e-6);
    // A hair past the sill still counts as on it, or it shows as a dark line.
    if (past > 0.0 && past < 0.03 && dn < 0.0) { t = 0.0; } else if (t <= 0.0) { return 0.0; }
    let q = p + d * t - g.o.xyz;
    let x = abs(dot(q, g.r.xyz));
    let y = dot(q, g.u.xyz);
    var e = min(g.r.w - x, min(y, g.u.w - y));
    // Pointed head: each side is an arc centred beyond the middle.
    if (g.n.w > 0.0 && y > g.n.w) { e = min(e, g.o.w - length(vec2f(x + g.o.w - g.r.w, y - g.n.w))); }
    return smoothstep(-soft, soft, e);
}
/// How far off an open doorway stands, looking this way: whatever is in this
/// place but further than that is hidden by what shows through it.
fn way_out(d: vec3f) -> f32 {
    var far = 1e9;
    for (var i = 0u; i < V.counts.y; i++) {
        let g = V.gates[i];
        let h = dot(V.cam.xyz - g.o.xyz, g.n.xyz);
        let t = h / max(-dot(d, g.n.xyz), 1e-6);
        if (h > 0.0 && t < far && gate_hit(g, V.cam.xyz, d, 0.001) > 0.5) { far = t; }
    }
    return far;
}

struct VIn {
    @location(0) pos: vec3f,
    @location(1) normal: vec4f,
    @location(2) uv: vec2f,
    @location(3) color: vec4f,
    @location(4) mat: u32,
    @location(5) m0: vec4f,
    @location(6) m1: vec4f,
    @location(7) m2: vec4f,
    @location(8) extra: vec4f, // tint, reach at which it shrinks away (0: never)
}
struct VOut {
    @builtin(position) @invariant clip: vec4f,
    @location(0) @interpolate(perspective, centroid) pos: vec3f,
    @location(1) @interpolate(perspective, centroid) normal: vec3f,
    @location(2) @interpolate(perspective, centroid) uv: vec2f,
    @location(3) @interpolate(perspective, centroid) color: vec4f,
    @location(4) @interpolate(flat) mat: u32,
    @location(5) @interpolate(flat) burn: vec4f, // from where, how far (0: not at all)
}

fn place(v: VIn) -> vec3f {
    var p = vec4f(v.pos, 1.0);
    let o = vec3f(v.m0.w, v.m1.w, v.m2.w);
    if (v.extra.w > 0.0) {
        let k = 1.0 - smoothstep(v.extra.w * 0.65, v.extra.w, distance(o, V.cam.xyz));
        p = vec4f(v.pos * k, 1.0);
    }
    if ((v.mat & 0x1000u) != 0u) {
        // Something that swims, nose along x: it bends more towards the tail.
        let back = 0.45 - p.x;
        p.z += sin(V.cam.w * 7.0 + p.x * 4.2 + o.x * 0.9 + o.z * 1.3 + o.y * 3.0) * back * back * 0.10;
    }
    var w = vec3f(dot(v.m0, p), dot(v.m1, p), dot(v.m2, p));
    if (v.normal.w > 0.001) {
        let t = V.cam.w;
        let g = V.glow.w * v.normal.w;
        let gust = 0.6 + 0.4 * sin(t * 0.7 + w.x * 0.05 + w.z * 0.03);
        w.x += g * gust * (0.10 + 0.07 * sin(t * 2.3 + w.x * 0.6 + w.z * 0.9));
        w.z += g * gust * 0.06 * sin(t * 1.9 + w.x * 0.8 - w.z * 0.5);
    }
    return w;
}

@vertex fn vs(v: VIn) -> VOut {
    var o: VOut;
    o.pos = place(v);
    o.clip = V.vp * vec4f(o.pos - V.cam.xyz, 1.0);
    let n = v.normal.xyz;
    o.normal = vec3f(dot(v.m0.xyz, n), dot(v.m1.xyz, n), dot(v.m2.xyz, n));
    o.uv = v.uv;
    o.burn = vec4f(v.extra.xyz, max(-v.extra.w, 0.0));
    o.color = vec4f(v.color.rgb * select(v.extra.rgb, vec3f(1.0), v.extra.w < 0.0), v.color.a);
    o.mat = v.mat;
    return o;
}

// Depth alone, laid down first so that only what is seen gets lit. The place on
// the screen has to come out the same to the last bit as it does above.
struct Deep {
    @builtin(position) @invariant clip: vec4f,
    @location(0) @interpolate(perspective, centroid) pos: vec3f,
}
@vertex fn vs_deep(v: VIn) -> Deep {
    var o: Deep;
    o.pos = place(v);
    o.clip = V.vp * vec4f(o.pos - V.cam.xyz, 1.0);
    return o;
}
@fragment fn fs_deep() {}
/// Through a doorway, nothing on this side of it belongs to the view.
// Whether this belongs to the near side of the doorway it is seen through. The
// question is asked once for a whole pixel, so the ones the sill runs through
// must count as beyond it, or the sky under the far floor shows as bright dots.
fn this_side(p: vec3f) -> bool {
    let d = dot(vec4f(p, 1.0), V.clip);
    return d < -fwidth(d);
}
@fragment fn fs_deep_clip(i: Deep) {
    if (this_side(i.pos)) { discard; }
}

// Leaves are cut out along their outlines, as softly as the picture's own dots
// allow: each dot is kept in as many parts as the leaf covers of it.
struct Sprig {
    @builtin(position) @invariant clip: vec4f,
    @location(0) @interpolate(perspective, centroid) pos: vec3f,
    @location(1) @interpolate(perspective) uv: vec2f,
    @location(2) @interpolate(flat) mat: u32,
}
@vertex fn vs_sprig(v: VIn) -> Sprig {
    var o: Sprig;
    o.pos = place(v);
    o.clip = V.vp * vec4f(o.pos - V.cam.xyz, 1.0);
    o.uv = v.uv;
    o.mat = v.mat;
    return o;
}
fn covered(i: Sprig) -> u32 {
    let dx = dpdx(i.uv); let dy = dpdy(i.uv);
    if ((i.mat & 0xffu) != LEAVES) { return 0xfu; }
    let a = textureSampleGrad(tex_albedo, samp, i.uv, LEAVES, dx, dy).a;
    // Shrunk copies of the outline run together: far off, what counts is how
    // much of the square was leaf.
    let small = log2(max(length(dx), length(dy)) * 1024.0 + 1e-6);
    let edge = 0.5 - 0.045 * clamp(small - 2.0, 0.0, 5.0);
    let soft = clamp(max(length(dx), length(dy)) * 1024.0 * 0.08, 0.05, 0.5);
    let n = u32(clamp((a - edge) / soft + 0.5, 0.0, 1.0) * 4.0 + 0.5);
    let odd = (u32(i.clip.x) + u32(i.clip.y)) & 1u;
    if (n == 0u) { return 0u; }
    if (n == 1u) { return select(8u, 4u, odd == 1u); }
    if (n == 2u) { return select(9u, 5u, odd == 1u); }
    if (n == 3u) { return select(11u, 7u, odd == 1u); }
    return 0xfu;
}
struct Kept { @builtin(sample_mask) mask: u32 }
@fragment fn fs_sprig(i: Sprig) -> Kept {
    let c = covered(i);
    if (c == 0u) { discard; }
    return Kept(c);
}
@fragment fn fs_sprig_clip(i: Sprig) -> Kept {
    let c = covered(i);
    if (this_side(i.pos) || c == 0u) { discard; }
    return Kept(c);
}

@vertex fn vs_shadow(v: VIn) -> @builtin(position) vec4f {
    return V.vp * vec4f(place(v), 1.0);
}
@vertex fn vs_cube(v: VIn) -> @builtin(position) vec4f {
    return V.vp * vec4f(place(v), 1.0);
}

// SCALE, RELIEF, METAL, STONE and GRAIN are written out from the materials themselves.




struct Surf { base: vec3f, n: vec3f, v: vec3f, rough: f32, metal: f32 }

fn brdf(s: Surf, l: vec3f, rad: vec3f) -> vec3f {
    let nl = dot(s.n, l);
    if (nl <= 0.0) { return vec3f(0.0); }
    let h = normalize(l + s.v);
    let nv = max(dot(s.n, s.v), 1e-3);
    let nh = max(dot(s.n, h), 0.0);
    let vh = max(dot(s.v, h), 0.0);
    let a = max(s.rough * s.rough, 0.02);
    let d = sq(a / (nh * nh * (a * a - 1.0) + 1.0)) / PI;
    let k = a * 0.5;
    let g = 0.25 / ((nl * (1.0 - k) + k) * (nv * (1.0 - k) + k));
    let f0 = mix(vec3f(0.035), s.base, s.metal);
    let f = f0 + (1.0 - f0) * pow(saturate(1.0 - vh), 5.0);
    let diff = s.base * (1.0 - s.metal) / PI;
    return (diff + min(d * g, 40.0) * f) * rad * nl;
}

fn point_shadow(l: Light, p: vec3f, n: vec3f) -> f32 {
    if (l.col.w < 0.0) { return 1.0; }
    let v = p + n * 0.025 - l.pos.xyz;
    let a = abs(v);
    let z = max(a.x, max(a.y, a.z));
    let near = 0.03;
    let far = l.pos.w;
    let ref_d = far / (far - near) - far * near / ((far - near) * max(z - 0.012 - z * 0.006, near));
    let t = normalize(cross(v, vec3f(0.31, 0.83, 0.46)));
    let b = normalize(cross(v, t));
    let r = length(v) * 0.0065;
    var s = 0.0;
    for (var i = 0; i < 4; i++) {
        let o = vec2f(f32(i & 1) - 0.5, f32(i >> 1u) - 0.5) * 2.0 * r;
        s += textureSampleCompareLevel(point_map, samp_cmp, v + t * o.x + b * o.y, i32(l.col.w), ref_d);
    }
    return s * 0.25;
}

struct Look { al: vec4f, su: vec4f }
/// Rock and ground never show where they repeat: two copies, shifted by a slow
/// noise, trade places wherever one stands higher than the other.
fn loose(uv: vec2f, m: u32, dx: vec2f, dy: vec2f) -> Look {
    let l = textureSampleLevel(tex_noise, samp, uv * 0.117, 0.0).r * 11.0;
    let k = floor(l);
    let f = l - k;
    let a = uv + sin(vec2f(3.1, 7.7) * k) * 3.0;
    let b = uv + sin(vec2f(3.1, 7.7) * (k + 1.0)) * 3.0;
    var o: Look;
    if (f < 0.68) {
        o.al = textureSampleGrad(tex_albedo, samp, a, m, dx, dy);
        o.su = textureSampleGrad(tex_surface, samp, a, m, dx, dy);
        if (f < 0.32) { return o; }
    }
    var q: Look;
    q.al = textureSampleGrad(tex_albedo, samp, b, m, dx, dy);
    q.su = textureSampleGrad(tex_surface, samp, b, m, dx, dy);
    if (f >= 0.68) { return q; }
    let w = smoothstep(0.40, 0.60, f + (q.al.a - o.al.a) * 0.22);
    return Look(mix(o.al, q.al, w), mix(o.su, q.su, w));
}
fn plain(uv: vec2f, m: u32, dx: vec2f, dy: vec2f) -> Look {
    return Look(textureSampleGrad(tex_albedo, samp, uv, m, dx, dy), textureSampleGrad(tex_surface, samp, uv, m, dx, dy));
}
fn pick(uv: vec2f, m: u32, dx: vec2f, dy: vec2f) -> Look {
    if (m == ROCK || m == PLASTER || m == RUBBLE) { return loose(uv, m, dx, dy); }
    return plain(uv, m, dx, dy);
}

struct Tex { al: vec4f, su: vec4f, bend: vec3f }
/// Sun that came through leaded glass brings its colours along.
fn stained(p: vec3f) -> vec3f {
    let l = V.sun_dir.xyz;
    for (var i = 0u; i < u32(V.probe_n.w); i++) {
        let g = V.panes[i];
        let n = cross(g.r.xyz, g.u.xyz);
        let dn = dot(l, n);
        if (abs(dn) < 1e-3) { continue; }
        let t = dot(g.o.xyz - p, n) / dn;
        if (t <= 0.0) { continue; }
        let q = p + l * t - g.o.xyz;
        let at = vec2f(dot(q, g.r.xyz), dot(q, g.u.xyz));
        if (abs(at.x) > g.r.w || abs(at.y) > g.u.w) { continue; }
        // Edges soften with distance, as the sun is not a point.
        let c = textureSampleLevel(tex_albedo, samp, vec2f(at.x, -at.y) / SCALE[GLASS], GLASS, clamp(log2(1.0 + t * 0.9) + 1.0, 0.0, 6.0)).rgb;
        return pow(c, vec3f(1.25)) * 1.5;
    }
    return vec3f(1.0);
}

/// How clear a spot of the last picture is of anything nearer that hides what
/// lies beside it: 0 at such an edge, 1 well away from one.
fn clear_of(at: vec2f, size: vec2f, far: f32, j: f32) -> f32 {
    let ways = array<vec2f, 4>(vec2f(1.0, 0.0), vec2f(-1.0, 0.0), vec2f(0.0, 1.0), vec2f(0.0, -1.0));
    let top = vec2i(size) - 1;
    var least = 1.0;
    for (var w = 0; w < 4; w++) {
        var from0 = far;
        var fell = 0.0;
        for (var k = 0; k < 5; k++) {
            let r = (f32(k) + 0.4 + 0.6 * j) / 5.0;
            let q = clamp(vec2i(at * size + ways[w] * r * size.y * 0.045), vec2i(0), top);
            let z = textureLoad(last_depth, q, 0).r;
            // A floor comes nearer too, but by even steps.
            if (from0 - z > 0.05 + from0 * 0.10 + fell * 2.0) { least = min(least, r); break; }
            fell = max(from0 - z, 0.0);
            from0 = z;
        }
    }
    return smoothstep(0.05, 0.95, least);
}
/// A pond with a wood round it: brown where one looks down into it, and from
/// further off whatever stands on the other side.
fn pond(p: vec3f, dir: vec3f, dist: f32, frag: vec2f) -> vec3f {
    // From underneath it is a green light with no edges.
    if (dir.y > 0.0) { return V.amb_up.rgb * vec3f(0.16, 0.24, 0.10); }
    let tilt = chop(p.xz, 0.05, 1.6, dist) * 0.085 + chop(p.xz, 0.33, 3.0, dist) * 0.050 * smoothstep(45.0, 5.0, dist) + chop(p.xz, 1.1, 4.0, dist) * 0.030 * smoothstep(9.0, 1.0, dist);
    let n = normalize(vec3f(-tilt.x, 1.0, -tilt.y));
    let c = saturate(-dot(dir, n));
    let f = 0.035 + 0.965 * pow(1.0 - c, 5.0);
    var r = reflect(dir, n);
    r.y = max(abs(r.y), 0.008);
    r = normalize(r);
    let trees = smoothstep(0.42, 0.20, r.y + 0.10 * textureSampleLevel(tex_noise, samp, vec2f(atan2(r.x, r.z) * 1.3, 0.4), 0.0).b);
    var up = mix(sky_soft(r), V.amb_up.rgb * vec3f(0.20, 0.27, 0.09), trees * 0.85);
    let seen = mirrored(p, r, 0.05, frag);
    up = up * (1.0 - seen.a) + seen.rgb;
    let bed = V.amb_up.rgb * mix(vec3f(0.045, 0.062, 0.026), vec3f(0.115, 0.120, 0.050), pow(c, 1.4));
    let s = max(dot(r, V.sun_dir.xyz), 0.0);
    return mix(bed, up, f) + V.sun_col.rgb * (pow(s, 900.0) * 0.9 + pow(s, 60.0) * 0.03) * (1.0 - trees * 0.7);
}

/// What a smooth surface shows of the room, taken from the last picture drawn.
/// Already multiplied by how sure it is.
fn mirrored(pos: vec3f, r: vec3f, rough: f32, frag: vec2f) -> vec4f {
    if (V.prev_t.z < 0.5 || rough > 0.52) { return vec4f(0.0); }
    let d = pos - V.cam.xyz;
    let p = (V.prev * vec4f(dot(d, V.right.xyz), dot(d, V.up.xyz), dot(d, V.back.xyz), 1.0)).xyz;
    let q = (V.prev * vec4f(dot(r, V.right.xyz), dot(r, V.up.xyz), dot(r, V.back.xyz), 0.0)).xyz;
    let size = vec2f(textureDimensions(last_depth));
    let j = ign(frag + 3.1);
    var step = 0.05 - p.z * 0.012;
    var t = step * (0.6 + 0.8 * j);
    var before = 0.0;
    for (var i = 0; i < 26; i++) {
        let x = p + q * t;
        if (x.z > -0.07) { break; }
        let s = x.xy / (-x.z * V.prev_t.xy) * vec2f(0.5, -0.5) + 0.5;
        if (any(s < vec2f(0.0)) || any(s > vec2f(1.0))) { break; }
        let gap = -x.z - textureLoad(last_depth, vec2i(s * size), 0).r;
        if (gap > 0.0 && gap < step * 1.6 + 0.12) {
            var lo = before; var hi = t;
            var at = s;
            for (var k = 0; k < 5; k++) {
                let m = (lo + hi) * 0.5;
                let y = p + q * m;
                at = y.xy / (-y.z * V.prev_t.xy) * vec2f(0.5, -0.5) + 0.5;
                if (-y.z > textureLoad(last_depth, vec2i(at * size), 0).r) { hi = m; } else { lo = m; }
            }
            // Where it really meets something the gap has closed. Where it only
            // went behind an edge it has not, and it may come out further on.
            let z = -(p.z + q.z * hi);
            if (abs(z - textureLoad(last_depth, vec2i(at * size), 0).r) > 0.04 + z * 0.03) {
                before = t;
                step *= 1.21;
                t += step;
                continue;
            }
            let e = min(at, 1.0 - at);
            var sure = smoothstep(0.0, 0.10, min(e.x, e.y)) * smoothstep(0.52, 0.36, rough) * smoothstep(0.9, 0.5, q.z);
            // Twenty looks at the last picture, and wasted if this hardly shows.
            if (sure > 0.02) { sure *= clear_of(at, size, z, j); }
            let lod = clamp(log2(1.0 + rough * rough * hi / max(-p.z, 0.3) * size.y * 0.9), 0.0, 4.0);
            return vec4f(min(textureSampleLevel(last_color, samp_clamp, at, lod).rgb, vec3f(12.0)) * sure, sure);
        }
        before = t;
        step *= 1.21;
        t += step;
    }
    return vec4f(0.0);
}

/// A texture laid on from three sides, for shapes too curved to unwrap.
fn from_sides(p: vec3f, n: vec3f, m: u32, scale: f32, px: vec3f, py: vec3f) -> Tex {
    var w = pow(abs(n), vec3f(6.0));
    w /= w.x + w.y + w.z;
    w = max(w - 0.05, vec3f(0.0));
    w /= w.x + w.y + w.z;
    var t = Tex(vec4f(0.0), vec4f(0.0), vec3f(0.0));
    let q = p / scale; let dx = px / scale; let dy = py / scale;
    if (w.x > 0.0) {
        let s = pick(vec2f(q.z, -q.y), m, vec2f(dx.z, -dx.y), vec2f(dy.z, -dy.y));
        t.al += w.x * s.al;
        t.su += w.x * s.su;
        t.bend += w.x * vec3f(0.0, 1.0 - s.su.y * 2.0, s.su.x * 2.0 - 1.0);
    }
    if (w.y > 0.0) {
        let s = pick(q.xz, m, dx.xz, dy.xz);
        t.al += w.y * s.al;
        t.su += w.y * s.su;
        t.bend += w.y * vec3f(s.su.x * 2.0 - 1.0, 0.0, s.su.y * 2.0 - 1.0);
    }
    if (w.z > 0.0) {
        let s = pick(vec2f(q.x, -q.y), m, vec2f(dx.x, -dx.y), vec2f(dy.x, -dy.y));
        t.al += w.z * s.al;
        t.su += w.z * s.su;
        t.bend += w.z * vec3f(s.su.x * 2.0 - 1.0, 1.0 - s.su.y * 2.0, 0.0);
    }
    return t;
}

/// Where the eye really meets a surface with depth to it: follow the view
/// down through the relief. `v` points to the eye; its z is out of the surface.
/// `near` is how much of its full depth it has here: less of it takes fewer steps.
fn delve(uv: vec2f, m: u32, v: vec3f, depth: f32, near: f32, dx: vec2f, dy: vec2f) -> vec3f {
    let n = ceil(mix(22.0, 8.0, v.z) * mix(0.35, 1.0, near));
    let step = -v.xy / max(v.z, 0.14) * depth / n;
    var at = uv;
    var level = 1.0;
    var h = textureSampleGrad(tex_albedo, samp, at, m, dx, dy).a;
    var before = h;
    for (var i = 0; i < 24; i++) {
        if (h >= level) { break; }
        before = h - level;
        at += step;
        level -= 1.0 / n;
        h = textureSampleGrad(tex_albedo, samp, at, m, dx, dy).a;
    }
    if (level < 1.0) {
        let after = h - level;
        let t = clamp(after / max(after - before, 1e-4), 0.0, 1.0);
        at -= step * t;
        level += t / n;
    }
    return vec3f(at, level);
}
/// Rock lies in beds, and no two are quite one colour.
fn beds(p: vec3f) -> vec3f {
    let warp = textureSampleLevel(tex_noise, samp, p.xz * 0.0021, 0.0).b * 26.0 + textureSampleLevel(tex_noise, samp, p.xz * 0.021, 0.0).a * 2.2;
    let b = textureSampleLevel(tex_noise, samp, vec2f(0.37, (p.y + warp) * 0.0105), 0.0);
    let stain = textureSampleLevel(tex_noise, samp, vec2f((p.x + p.z) * 0.0137 + warp * 0.004, p.y * 0.0042), 0.0);
    let hue = mix(vec3f(0.55, 0.47, 0.40), vec3f(0.42, 0.44, 0.48), smoothstep(0.35, 0.65, b.b));
    return hue * (0.62 + 0.75 * b.g) * (0.84 + 0.24 * smoothstep(0.30, 0.62, stain.b));
}
/// How much of a light from direction `l` gets past the relief around a point.
fn relief_shade(at: vec3f, m: u32, l: vec3f, depth: f32, dx: vec2f, dy: vec2f) -> f32 {
    if (l.z < 0.02) { return 1.0; }
    let far = min((1.0 - at.z) * depth / l.z, 0.05);
    let n = 6.0;
    var s = 0.0;
    for (var i = 1.0; i <= n; i += 1.0) {
        let t = far * i / n;
        let h = textureSampleGrad(tex_albedo, samp, at.xy + l.xy * t, m, dx, dy).a;
        s = max(s, (h - at.z - l.z * t / depth) * (1.0 - 0.6 * i / n));
    }
    return clamp(1.0 - s * 5.0, 0.0, 1.0);
}

/// How a surface lies on the screen: its own two directions, the way to the
/// eye and to the sun among them, and how far off it is.
struct Lie { dx: vec2f, dy: vec2f, eye: vec3f, sun: vec3f, dist: f32, known: bool }
struct Laid { t: Look, sunk: f32 }
/// Up close, stone has depth.
fn lay(uv: vec2f, m: u32, l: Lie) -> Laid {
    let near = smoothstep(20.0, 9.0, l.dist);
    if (RELIEF[m] <= 0.004 || near <= 0.0 || !l.known || V.prev_t.w < 0.5) { return Laid(plain(uv, m, l.dx, l.dy), 1.0); }
    let depth = RELIEF[m] / SCALE[m] * near;
    let at = delve(uv, m, l.eye, depth, near, l.dx, l.dy);
    var sunk = 1.0;
    if (V.sun_col.w >= 0.0 && l.dist < 12.0) { sunk = relief_shade(at, m, l.sun, depth, l.dx, l.dy); }
    return Laid(plain(at.xy, m, l.dx, l.dy), sunk);
}
/// Plaster and rubble the same with no two stretches of wall alike, by the means `loose` has.
fn lay_on(uv: vec2f, m: u32, l: Lie) -> Laid {
    var one = uv;
    var two = uv;
    var f = 0.0;
    if (m == PLASTER || m == RUBBLE) {
        let u = textureSampleLevel(tex_noise, samp, uv * 0.117, 0.0).r * 11.0;
        let k = floor(u);
        f = u - k;
        one = uv + sin(vec2f(3.1, 7.7) * k) * 3.0;
        two = uv + sin(vec2f(3.1, 7.7) * (k + 1.0)) * 3.0;
    }
    // The one, the other, or both where they trade places.
    let first = select(0, 1, f >= 0.68);
    let last = select(1, 0, f < 0.32);
    var o: Laid;
    var q: Laid;
    for (var i = first; i <= last; i++) {
        q = lay(select(one, two, i == 1), m, l);
        if (i == 0) { o = q; }
    }
    if (first == last) { return q; }
    let w = smoothstep(0.40, 0.60, f + (q.t.al.a - o.t.al.a) * 0.22);
    return Laid(Look(mix(o.t.al, q.t.al, w), mix(o.t.su, q.t.su, w)), mix(o.sunk, q.sunk, w));
}

fn shade(i: VOut, front: bool) -> vec4f {
    let to = i.pos - V.cam.xyz;
    let dist = length(to);
    let dir = to / dist;
    let depth = -dot(to, V.back.xyz);
    let m = i.mat & 0xffu;
    let sides = (i.mat & 0x100u) != 0u;
    var n = normalize(i.normal);
    let dnx = dpdx(n); let dny = dpdy(n);
    // Blades of grass are lit alike from either side.
    let blade = m == GRASS || m == LEAVES;
    if (!front && !blade) { n = -n; }

    // Every call is written out in full wherever it stands, and there is a limit
    // to how long this may get (`no_shader_outgrows_the_software_driver`). So
    // whatever is long is called from as few places as will do.
    let soft = sky_soft(dir);
    if (m == GLOW) {
        let g = air(i.pos, dir, dist, soft);
        return vec4f(i.color.rgb * 6.0 * g.through + g.add, 0.0);
    }

    var uv = i.uv / SCALE[m];
    let dx = dpdx(uv); let dy = dpdy(uv);
    let px = dpdx(i.pos); let py = dpdy(i.pos);
    // Tangent frame from the way the texture lies on the screen.
    let c1 = cross(py, n); let c2 = cross(n, px);
    let tt = c1 * dx.x + c2 * dy.x;
    let bb = c1 * dx.y + c2 * dy.y;
    let mx = max(dot(tt, tt), dot(bb, bb));
    let im = select(0.0, inverseSqrt(mx), mx > 1e-20);
    let vt = vec3f(-dot(dir, tt) * im, -dot(dir, bb) * im, max(-dot(dir, n), 0.0));
    var bend = vec3f(0.0);
    var al: vec4f;
    var su: vec4f;
    var tint = i.color.rgb;
    var sunk = 1.0;
    var t = Tex(vec4f(0.0), vec4f(0.5, 0.5, 0.9, 1.0), vec3f(0.0));
    if ((sides && m != GROUND) || (m == GROUND && i.color.g > 0.02)) {
        let what = select(m, ROCK, m == GROUND);
        t = from_sides(i.pos, n, what, SCALE[what] * select(1.0, 1.35, m == GROUND), px, py);
    }
    if (m == GROUND) {
        // Ground: earth, grass, rock and paving, each showing through where
        // the one above it is thin.
        let lean = -vt.xy / max(vt.z, 0.35) * smoothstep(14.0, 5.0, dist);
        let ue = uv / SCALE[EARTH]; let ug = uv * 1.45 / SCALE[GRASS]; let uc = uv / SCALE[COBBLE];
        let ka = 1.0 / SCALE[EARTH]; let kg = 1.45 / SCALE[GRASS]; let kc = 1.0 / SCALE[COBBLE];
        var c = Look(vec4f(0.0), vec4f(0.0));
        if (i.color.b > 0.02) {
            let h = textureSampleGrad(tex_albedo, samp, uc, COBBLE, dx * kc, dy * kc).a;
            c = plain(uc + lean * (1.0 - h) * RELIEF[COBBLE] * kc, COBBLE, dx * kc, dy * kc);
        }
        let e = loose(ue, EARTH, dx * ka, dy * ka);
        var g = Look(vec4f(0.0), vec4f(0.0));
        if (i.color.r > 0.02) { g = loose(ug, GRASS, dx * kg, dy * kg); }
        let nz = textureSampleLevel(tex_noise, samp, i.pos.xz * 0.021, 0.0);
        let wob = (nz.b - 0.5) * 0.7 + (nz.a - 0.5) * 0.4;
        var w = vec4f(0.35 + e.al.a * 0.5, (i.color.r + wob * 0.5) * 1.7 + g.al.a * 0.35 - 0.25, i.color.g * 2.4 + t.al.a * 0.5 - 0.35, i.color.b * 2.1 + wob * 0.6 + c.al.a * 0.9 - 0.75);
        w = max(w - (max(max(w.x, w.y), max(w.z, w.w)) - 0.22), vec4f(0.0));
        w *= vec4f(1.0, f32(i.color.r > 0.02), f32(i.color.g > 0.02), f32(i.color.b > 0.02));
        w /= w.x + w.y + w.z + w.w;
        al = e.al * w.x + g.al * w.y + t.al * w.z + c.al * w.w;
        bend = t.bend * w.z;
        su = e.su * w.x + g.su * w.y + vec4f(0.5, 0.5, t.su.z, t.su.w) * w.z + c.su * w.w;
        tint = vec3f(0.80, 0.70, 0.60) * w.x + vec3f(1.25, 1.08, 0.80) * w.y + beds(i.pos) * w.z + vec3f(0.70, 0.66, 0.60) * w.w;
        let patches = textureSampleLevel(tex_noise, samp, i.pos.xz * 0.0045, 0.0);
        tint *= 0.72 + 0.56 * mix(patches.g, nz.r, 0.4);
        tint = mix(tint, tint * vec3f(0.85, 0.95, 0.80), patches.b);
    } else if (sides) {
        al = t.al;
        su = vec4f(0.5, 0.5, t.su.zw);
        bend = t.bend;
    } else {
        let l = V.sun_dir.xyz;
        let lie = Lie(dx, dy, vt, vec3f(dot(l, tt) * im, dot(l, bb) * im, dot(l, n)), dist, im > 0.0);
        let laid = Laid(plain(uv, m, dx, dy), 1.0);
        al = laid.t.al;
        su = laid.t.su;
        sunk = laid.sunk;
    }
    let sm = su.xy * 2.0 - 1.0;
    // Where the shape itself turns within a dot, as thin rails do, a sharp
    // glint would find it in one picture and miss it in the next.
    let turns = min(0.5 * (dot(dnx, dnx) + dot(dny, dny)), 0.3);
    let geo_n = n;
    n = normalize(n * sqrt(max(1.0 - dot(sm, sm), 0.05)) + tt * im * sm.x + bb * im * sm.y + bend);
    // The litter's bumps on a blade would bend it in and out of a low sun.
    if (m == GRASS) { n = geo_n; }
    if (m == LEAVES) { n = normalize(geo_n + (tt * im * sm.x + bb * im * sm.y) * 0.8); }
    // A last grain, for when a surface is right under the nose.
    let close = smoothstep(3.6, 0.8, dist);
    if (close > 0.0 && METAL[m] < 0.5) {
        let q = select(i.uv, i.pos.xz + i.pos.y * vec2f(0.71, 0.70), sides || m == GROUND);
        let f = textureSampleGrad(tex_noise, samp, q * 3.7, dpdx(q) * 3.7, dpdy(q) * 3.7) - 0.5;
        let much = close * GRAIN[m];
        al = vec4f(al.rgb * (1.0 + (f.a * 0.30 + f.b * 0.12) * much), al.a);
        n = normalize(n + (tt * f.b + bb * f.a) * im * 0.16 * much * f32(m != GLASS));
    }

    var base = al.rgb * tint;
    // A blade of grass is its own colour; the litter texture is for the ground.
    if (m == GRASS) { base = tint * (0.8 + al.g * 1.6); su = vec4f(0.5, 0.5, 0.72, 1.0); }
    // Pale on the sheet, so that one tint does for a blade and for a leaf.
    if (m == LEAVES) { base *= 1.9; }
    var rough = select(su.z, 0.60 + 0.30 * su.z, (i.mat & 0x200u) != 0u);
    let stone = STONE[m];
    let weather = V.horizon.w;
    // Large slow variation, so nothing repeats at a distance.
    let hue = textureSampleLevel(tex_noise, samp, (i.pos.xz + i.pos.y * vec2f(0.61, 0.37)) * 0.013, 0.0);
    // It goes by where things are, so where a place is joined to itself it has to die away.
    var drift = 1.0;
    for (var g = 0u; g < V.counts.y; g++) {
        let ga = V.gates[g];
        if (ga.sun_dir.w > 0.5) { drift = min(drift, smoothstep(0.0, 5.0, abs(dot(i.pos - ga.o.xyz, ga.n.xyz)))); }
    }
    base *= 0.80 + 0.40 * mix(0.5, hue.r, drift);
    if (stone > 0.0 && weather > 0.0) {
        let wall = 1.0 - abs(geo_n.y);
        // On a curved shape the direction along the wall turns with it, which
        // would draw contour lines like wood grain, so it is held fixed there.
        let along = select(dot(i.pos, normalize(vec3f(geo_n.z, 0.0, -geo_n.x) + vec3f(1e-4, 0.0, 0.0))), (i.pos.x - i.pos.z) * 0.75, sides);
        // Rain runs down in streaks; soot gathers in broad patches.
        let far_s = clamp(dist / 260.0, 0.0, 1.0);
        let s1 = textureSampleLevel(tex_noise, samp, vec2f(along * 0.085, i.pos.y * 0.0065), 0.0).g;
        let s2 = textureSampleLevel(tex_noise, samp, vec2f(along * 0.41, i.pos.y * 0.021), 0.0).b;
        let s3 = textureSampleLevel(tex_noise, samp, vec2f(along * 0.0105, i.pos.y * 0.0016), 0.0).g;
        let streak = smoothstep(0.42, 0.74, mix(s1 * 0.6 + s2 * 0.4, s3 * 0.55 + s1 * 0.45, far_s));
        let flat_s = i.pos.xz * 0.019;
        let soot = smoothstep(0.54, 0.78, textureSampleLevel(tex_noise, samp, select(vec2f(along * 0.017 + 0.3, i.pos.y * 0.012), flat_s, geo_n.y > 0.7), 0.0).r);
        let w = weather * stone;
        base *= 1.0 - w * wall * 0.52 * streak;
        base = mix(base, base * vec3f(0.30, 0.27, 0.25), w * soot * 0.72 * (0.35 + 0.65 * wall));
        // Moss and silt lie where water rests.
        let rest = smoothstep(0.45, 0.85, geo_n.y) * smoothstep(0.35, 0.62, hue.b + 0.25 * al.a);
        base = mix(base, vec3f(0.105, 0.110, 0.062) * (0.6 + al.a), w * rest * 0.62);
    }

    var s: Surf;
    s.base = base;
    s.n = n;
    s.v = -dir;
    s.rough = sqrt(sqrt(min(sq(sq(clamp(rough, 0.08, 1.0))) + turns, 1.0)));
    s.metal = METAL[m] * (1.0 - smoothstep(0.58, 0.80, rough));
    // Blown glass: hardly anything of its own to light, and very smooth.
    let blown = (i.mat & 0x2000u) != 0u;
    if (blown) { s.base = tint * 0.05; s.rough = 0.10; s.metal = 0.0; s.n = normalize(mix(geo_n, n, 0.15)); }

    let z = zones_at(i.pos);
    let open = i.color.a;
    let cav = su.w;
    let r = reflect(dir, n);
    var hemi = mix(V.amb_down.rgb, V.amb_up.rgb, n.y * 0.5 + 0.5) * z.sky * open + z.fill;
    var shine = sky_soft(r) * z.sky * open * V.ground.w;
    if (V.probe_o.w > 0.5) {
        let s = round_at(i.pos, geo_n);
        hemi = towards(s, n, 0.667) * mix(1.0, open, 0.6) + z.fill;
        shine = towards(s, r, 0.9) * open;
    }
    // Out of doors most of what a curved piece of metal would show is off the
    // screen, and what is on it ends in hard steps. The sky does better there.
    var seen = vec4f(0.0);
    if (V.probe_o.w > 0.5 || s.metal < 0.5 || z.sky < 0.5) { seen = mirrored(i.pos, r, s.rough, i.clip.xy); }
    // What stands round about is darker than the sky.
    else { shine *= mix(0.30, 1.0, smoothstep(-0.10, 0.55, r.y)); }
    // Four dots look for it, each from a little further on, and share what they find.
    let odd = floor(i.clip.xy) - floor(i.clip.xy * 0.5) * 2.0;
    seen += dpdxFine(seen) * (0.5 - odd.x);
    seen += dpdyFine(seen) * (0.5 - odd.y);
    seen = max(seen, vec4f(0.0));
    shine = shine * max(1.0 - seen.a, 0.0) + seen.rgb;
    if (m == LEAVES) {
        // Inside a tree the light has mostly been through other leaves, and
        // there is little of the sky left in it to shine.
        hemi = mix(hemi, dot(hemi, vec3f(0.33)) * vec3f(1.02, 1.12, 0.66), 0.7);
        shine *= 0.22;
    }
    var ambient = s.base * (1.0 - s.metal * 0.85) * hemi * cav;
    // Metals and wet stone need something to reflect.
    let f0 = mix(vec3f(0.035), s.base, s.metal);
    let fr = f0 + (max(vec3f(1.0 - s.rough), f0) - f0) * pow(saturate(1.0 - dot(n, -dir)), 5.0);
    ambient += shine * fr * cav * (1.0 - s.rough * 0.55);
    ambient += hemi * f0 * s.metal * 0.6 * (1.0 - seen.a);
    if (blown) {
        // The light of the room comes through it from the far side, bent, and
        // tinted twice over where one looks along the wall of it.
        let nv = saturate(dot(s.n, -dir));
        let bent = normalize(dir - s.n * 0.55 * nv);
        var past = sky_soft(bent) * z.sky * open * V.ground.w;
        if (V.probe_o.w > 0.5) { past = towards(round_at(i.pos, -geo_n), bent, 0.95); }
        // And where it can be seen in the picture, what is really behind.
        let back = mirrored(i.pos + bent * 0.17, bent, 0.10, i.clip.xy);
        past = mix(past * 0.6, back.rgb * 1.3, back.a);
        ambient += past * tint * mix(tint * 0.30, vec3f(0.75), smoothstep(0.05, 0.70, nv)) * 0.62;
        ambient += shine * 0.9 * pow(1.0 - nv, 3.0);
    }
    // Glass is lit from behind.
    if (m == GLASS) { ambient += pow(al.rgb, vec3f(1.2)) * (soft * 2.6 + V.sun_col.rgb * 0.035 + V.sun_col.rgb * pow(max(dot(dir, V.sun_dir.xyz), 0.0), 24.0) * 0.6) * V.ground.w; }

    var direct = vec3f(0.0);
    let ndl = dot(n, V.sun_dir.xyz);
    if ((ndl > 0.0 && dot(geo_n, V.sun_dir.xyz) > -0.15 || blade) && V.sun_col.r > 0.0) {
        let sh = sun_shadow(i.pos, geo_n, depth, i.clip.xy) * cloud_shade(i.pos) * sunk * dappled(i.pos);
        var tone = V.sun_col.rgb * sh;
        if (sh > 0.0 && V.probe_n.w > 0.5) { tone *= stained(i.pos); }
        direct += brdf(s, V.sun_dir.xyz, tone);
        // Light comes through a dry blade as well as off it.
        if (blade) { direct += s.base * V.sun_col.rgb * sh * (0.12 + 0.60 * pow(max(dot(dir, V.sun_dir.xyz), 0.0), 3.0) * smoothstep(-0.12, 0.06, ndl)); }
    }
    // Another place's sun, falling through a doorway onto this floor.
    for (var g = 0u; g < V.counts.y; g++) {
        let ga = V.gates[g];
        // No further down than it really falls: what is under the floor is dark.
        if (ga.sun_col.w > 0.0 && dot(n, ga.sun_dir.xyz) > 0.0 && dot(i.pos - ga.o.xyz, ga.u.xyz) > -ga.sun_col.w) {
            direct += brdf(s, ga.sun_dir.xyz, ga.sun_col.rgb * gate_hit(ga, i.pos, ga.sun_dir.xyz, 0.03));
        }
    }

    // Small lights near this pixel.
    let cz = u32(clamp(log2(max(depth, 0.25) * 4.0) * 2.4, 0.0, f32(CZ - 1u)));
    let cx = u32(clamp(i.clip.x / V.screen.x * f32(CX), 0.0, f32(CX - 1u)));
    let cy = u32(clamp(i.clip.y / V.screen.y * f32(CY), 0.0, f32(CY - 1u)));
    let cell = clusters[V.counts.w + (cz * CY + cy) * CX + cx];
    let first = cell >> 8u;
    let num = cell & 0xffu;
    for (var k = 0u; k < num; k++) {
        let l = lights[V.counts.z + clusters[first + k]];
        let d = l.pos.xyz - i.pos;
        let q = dot(d, d);
        let rad = l.pos.w;
        if (q > rad * rad) { continue; }
        let di = sqrt(q);
        let ld = d / di;
        // A flame is not a point: held against a wall it does not burn it white.
        var att = sq(clamp(1.0 - sq(q / (rad * rad)), 0.0, 1.0)) / (q + 0.02 + 0.14 * exp(-q * 5.0) + l.gate.z);
        // What the shade keeps in has no edge to it.
        if (l.gate.w > 0.5) { att *= 0.45 + 0.55 * smoothstep(0.15, 0.85, abs(ld.y)); }
        // Wax and silk let through what burns just behind them.
        if (m == WAX && l.gate.x < 0.0 && q < 0.075) {
            direct += s.base * l.col.rgb * (0.35 * smoothstep(0.075, 0.01, q) * smoothstep(0.15, -0.35, dot(ld, geo_n)));
        }
        if (l.gate.x >= 0.0) {
            let ga = V.gates[u32(l.gate.x)];
            if (l.gate.y > 0.5) {
                att *= clamp(dot(-ld, ga.n.xyz) * 1.2, 0.0, 1.0);
            } else {
                att *= gate_hit(ga, i.pos, ld, 0.02);
            }
        }
        if (att <= 0.0) { continue; }
        att *= point_shadow(l, i.pos, geo_n);
        direct += brdf(s, ld, l.col.rgb * att * PI);
        ambient += s.base * l.col.rgb * att * select(0.045, 0.012, V.probe_o.w > 0.5);
    }

    var lit = ambient + direct;
    // A note washing over things as it passes.
    if (V.pulse.w >= 0.0) {
        let b = V.pulse.w - distance(i.pos, V.pulse.xyz);
        if (b > 0.0) { lit += V.pulse_c.rgb * (exp(-b * 1.5) * smoothstep(0.0, 0.12, b)) * (0.10 + 0.55 * fr.g + 0.5 * dot(al.rgb, vec3f(0.33)) + 0.35 * pow(1.0 - max(dot(n, -dir), 0.0), 3.0)); }
    }
    hazy = true;
    var behind = soft;
    if (dist > V.air.y * 0.04) { behind = sky(dir); }
    let a = air(i.pos, dir, dist, behind);
    let share = dot(ambient, vec3f(0.33)) / max(dot(lit, vec3f(0.33)), 1e-5) * a.through;
    lit = lit * a.through + a.add + beams_calm(dir, dist, i.clip.xy, V.screen.z);
    return vec4f(lit, clamp(share, 0.0, 1.0) * f32(dist < 120.0));
}

/// Nothing is brighter than this, and what is not a number at all is black:
/// the bloom would make a white ball of one bad dot.
fn sane(c: vec3f) -> vec3f { return clamp(c, vec3f(0.0), vec3f(64.0)); }
@fragment fn fs(i: VOut, @builtin(front_facing) front: bool) -> @location(0) vec4f {
    let c = shade(i, front);
    return vec4f(sane(c.rgb), c.a);
}
/// Ponds, and the sea from above and from below. Nothing else needs any of this.
@fragment fn fs_water(i: VOut) -> @location(0) vec4f {
    let to = i.pos - V.cam.xyz;
    let dist = length(to);
    let dir = to / dist;
    var c: vec3f;
    var thick = dist;
    if ((i.mat & 0x4000u) != 0u) {
        c = pond(i.pos, dir, dist, i.clip.xy);
    } else if (dir.y < 0.0) {
        c = open_water(i.pos, dir, dist);
    } else {
        c = overhead(i.pos, dir, dist);
        thick = dist * 0.55;
    }
    let g = air(i.pos, dir, thick, sky_soft(dir));
    return vec4f(sane(c * i.color.rgb * g.through + g.add), 0.0);
}
/// For what has holes: grass and leaves through a doorway, and cloth on fire.
@fragment fn fs_clip(i: VOut, @builtin(front_facing) front: bool) -> @location(0) vec4f {
    if (this_side(i.pos)) { discard; }
    var e = 1e9;
    if (i.burn.w > 0.0) {
        // Cloth burns away from where it caught, black and then gone.
        let q = vec2f(i.pos.x + i.pos.z, i.pos.y);
        let ragged = (textureSampleLevel(tex_noise, samp, q * 0.13, 0.0).b - 0.5) * 0.9 + (textureSampleLevel(tex_noise, samp, q * 0.61, 0.0).a - 0.5) * 0.28;
        e = distance(i.pos, i.burn.xyz) + ragged * min(i.burn.w, 1.0) - i.burn.w;
        if (e < 0.0) { discard; }
    }
    let c = shade(i, front);
    return vec4f(sane(c.rgb) * mix(0.03, 1.0, smoothstep(0.05, 0.55, e)) + vec3f(1.0, 0.30, 0.05) * (7.0 * exp(-e * 34.0) + 0.5 * exp(-e * 9.0)), c.a);
}
