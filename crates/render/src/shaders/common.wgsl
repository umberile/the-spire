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
    let up = normalize(r);
    return mix(deep, sky_soft(up, in_cloud(up)), f) + V.sun_col.rgb * (pow(s, 420.0) * 1.6 + pow(s, 40.0) * 0.035);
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
    let e = 5.0 + t1 * 0.012;
    var h = 0.0;
    var g = vec2f(0.0);
    for (var k = 0; k < 3; k++) {
        let o = vec2f(f32(k == 1), f32(k == 2));
        let high = swell(p.xz + o * e);
        if (k == 0) { h = high; } else { g += o * (high - h); }
    }
    g = g * amp / e;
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

/// What has to be known about a direction before its sky or its air can be
/// worked out. Both are asked for, and sometimes twice, so this is found once.
struct Ahead { cloud: Within, starts: f32 }
fn ahead(d: vec3f) -> Ahead { return Ahead(in_cloud(d), begins(d)); }
/// Only the cloud of it, which is all that a reflection asks about.
fn in_cloud(d: vec3f) -> Within {
    if (V.heaven.z > 0.5) { return within(d); }
    return Within(vec3f(0.0), 1.0);
}

/// The sky in a direction, without mist. Distant things fade to exactly this.
/// Set while working out haze: what is in front of the sun hides it, however
/// far off it is.
var<private> hazy: bool = false;
fn sky(d: vec3f, w: Within) -> vec3f {
    if (w.over <= 0.0) { return w.white; }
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
        // Here, and a little nearer the sun.
        var n = 0.0;
        var n2 = 0.0;
        for (var k = 0; k < 2; k++) {
            n = n2;
            n2 = cloud_density(q + flat_s * 1.1 * f32(k));
        }
        let edge = 1.0 - V.zenith.w;
        let m = smoothstep(edge - 0.10, edge + 0.16, n);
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
fn sky_soft(d: vec3f, w: Within) -> vec3f {
    let up = clamp(d.y, 0.0, 1.0);
    let s = max(dot(d, V.sun_dir.xyz), 0.0);
    var c = mix(V.horizon.rgb, V.zenith.rgb, pow(up, 0.42));
    c = mix(c, V.cloud_dark.rgb * 1.3, V.zenith.w * 0.7 * smoothstep(0.0, 0.3, up));
    c += V.glow.rgb * (pow(s, 6.0) * 0.4);
    if (V.heaven.x > 0.0) { return V.zenith.rgb + vec3f(0.006, 0.007, 0.011) * V.heaven.x; }
    return mix(w.white, mix(c, V.ground.rgb, smoothstep(0.05, -0.15, d.y)), w.over);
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

/// The same by one slice of the map. The higher up what stands in the way, the
/// softer the edge of its shade: a chair's is crisp, and a tree's is not.
fn sun_slice(p: vec3f, n: vec3f, i: i32, turn: f32) -> f32 {
    let m = V.casc[i];
    let texel = V.texel[i];
    let layer = i32(V.sun_col.w) + i;
    let away = clamp(dot(n, V.sun_dir.xyz), 0.0, 1.0);
    let tilt = sqrt(1.0 - away * away);
    let rot = mat2x2f(cos(turn), sin(turn), -sin(turn), cos(turn));
    // Looked for a little way round, and so from a little way off the surface.
    let look = 4.5;
    let f = m * vec4f(p + n * texel * (1.0 + look * tilt), 1.0);
    let at = (f.xy * vec2f(0.5, -0.5) + 0.5) * V.screen.w;
    var sum = 0.0;
    var hits = 0.0;
    for (var k = 0; k < 6; k++) {
        let b = f32(k) * 2.39996;
        let o = rot * vec2f(cos(b), sin(b)) * sqrt((f32(k) + 0.5) / 6.0) * look;
        let d = textureLoad(sun_map, clamp(vec2i(at + o), vec2i(0), vec2i(i32(V.screen.w) - 1)), layer, 0);
        if (d < f.z - 0.00004) { sum += f.z - d; hits += 1.0; }
    }
    let high = sum / max(hits, 1.0) / length(vec3f(m[0].z, m[1].z, m[2].z));
    let soft = clamp(high * 0.011 / texel, 1.35 + 0.35 * f32(i == 0), 5.0);
    let q = m * vec4f(p + n * texel * (1.0 + soft * tilt), 1.0);
    let uv = q.xy * vec2f(0.5, -0.5) + 0.5;
    let taps = select(8, 16, soft > 2.2);
    var s = 0.0;
    for (var k = 0; k < taps; k++) {
        let b = f32(k) * 2.39996;
        let o = rot * vec2f(cos(b), sin(b)) * sqrt((f32(k) + 0.5) / f32(taps)) * soft / V.screen.w;
        s += textureSampleCompareLevel(sun_map, samp_cmp, uv + o, layer, q.z - 0.00004);
    }
    return s / f32(taps);
}

/// How much sun reaches a point: 0..1, softened.
fn sun_shadow(p: vec3f, n: vec3f, depth: f32, frag: vec2f) -> f32 {
    if (V.sun_col.w < 0.0) { return 1.0; }
    if (depth > V.splits.w) { return 1.0; }
    let i = cascade_of(depth);
    let turn = ign(frag) * 6.2831;
    // One slice runs into the next, so that no line goes before the traveller.
    let end = V.splits[i];
    let over = smoothstep(end * 0.86, end, depth);
    let last = select(i, i + 1, over > 0.0 && i < 3);
    var s = 0.0;
    for (var k = i; k <= last; k++) {
        let t = sun_slice(p, n, k, turn);
        s = select(mix(s, t, over), t, k == i);
    }
    return mix(s, 1.0, smoothstep(V.splits.w * 0.85, V.splits.w, depth));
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
fn air(d: vec3f, w: Ahead, whole: f32, behind: vec3f) -> Air {
    let t0 = min(w.starts, whole);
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
    // In cloud there is no horizon for the glow to stop at.
    mc = mix(w.cloud.white, mc, w.cloud.over);
    var a: Air;
    a.through = ta * tm;
    a.add = behind * (1.0 - ta) * tm + mc * (1.0 - tm);
    return a;
}

/// Sunbeams made visible by dust: march the view ray through the shadow map.
fn beams(d: vec3f, dist: f32, frag: vec2f, steps: f32) -> vec3f { return beams_from(d, begins(d), dist, ign(frag + 13.7), steps); }
/// The same where nothing can smooth it afterwards, in a place seen through a
/// doorway. Every four dots share the work: each starts its steps a quarter
/// further on than the last, and all of them show what the four found together.
fn beams_calm(d: vec3f, w: Ahead, dist: f32, frag: vec2f, steps: f32) -> vec3f {
    let q = floor(frag * 0.5);
    let o = floor(frag) - q * 2.0;
    var v = beams_from(d, w.starts, dist, (ign(q + 13.7) + o.x + o.y * 2.0) * 0.25, steps);
    v += dpdxFine(v) * (0.5 - o.x);
    v += dpdyFine(v) * (0.5 - o.y);
    return max(v, vec3f(0.0));
}
fn beams_from(d: vec3f, from0: f32, dist: f32, j: f32, steps: f32) -> vec3f {
    if (V.sun_dir.w <= 0.0 || V.sun_col.w < 0.0 || steps < 1.0) { return vec3f(0.0); }
    let n = i32(steps);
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
