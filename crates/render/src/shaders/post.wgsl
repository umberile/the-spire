struct Post { proj: vec4f, size: vec4f, look: vec4f, misc: vec4f }
// proj: tan x, tan y, near, time. size: full w,h, target w,h.
// look: exposure, bloom, ao strength, vignette. misc: fade, desaturate, 1 when there are light shafts, their steps
@group(0) @binding(0) var<uniform> P: Post;
@group(0) @binding(1) var src: texture_2d<f32>;
@group(0) @binding(2) var bl: sampler;
@group(0) @binding(3) var aux: texture_2d<f32>;
@group(0) @binding(4) var aux2: texture_2d<f32>;
@group(0) @binding(5) var aux3: texture_2d<f32>;

struct PO { @builtin(position) clip: vec4f, @location(0) uv: vec2f }
@vertex fn vs_post(@builtin(vertex_index) i: u32) -> PO {
    var o: PO;
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    o.uv = vec2f(p.x, 1.0 - p.y);
    o.clip = vec4f(p * 2.0 - 1.0, 0.0, 1.0);
    return o;
}

/// One bad number would spread to everything near it, so it counts for nothing.
fn sound(uv: vec2f) -> vec3f {
    let c = textureSampleLevel(src, bl, uv, 0.0).rgb;
    return select(vec3f(0.0), min(c, vec3f(64.0)), all(c >= vec3f(0.0)));
}
fn blur13(uv: vec2f, t: vec2f) -> vec3f {
    var c = sound(uv) * 0.125;
    for (var k = 0; k < 4; k++) {
        let s = vec2f(f32(k & 1) * 2.0 - 1.0, f32(k >> 1u) * 2.0 - 1.0);
        c += sound(uv + s * t) * 0.125;
        c += sound(uv + s * t * 2.0) * 0.03125;
    }
    c += sound(uv + vec2f(2.0, 0.0) * t) * 0.0625;
    c += sound(uv - vec2f(2.0, 0.0) * t) * 0.0625;
    c += sound(uv + vec2f(0.0, 2.0) * t) * 0.0625;
    c += sound(uv - vec2f(0.0, 2.0) * t) * 0.0625;
    return c;
}
@fragment fn fs_first(i: PO) -> @location(0) vec4f {
    let c = min(blur13(i.uv, P.size.xy), vec3f(24.0)) * P.look.x;
    let l = max(c.r, max(c.g, c.b));
    return vec4f(c * max(l - 0.75, 0.0) / max(l, 1e-4), 1.0);
}
@fragment fn fs_down(i: PO) -> @location(0) vec4f { return vec4f(blur13(i.uv, P.size.xy), 1.0); }
@fragment fn fs_up(i: PO) -> @location(0) vec4f {
    var c = vec3f(0.0);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let w = f32((2 - abs(x)) * (2 - abs(y))) / 16.0;
            c += textureSampleLevel(src, bl, i.uv + vec2f(f32(x), f32(y)) * P.size.xy, 0.0).rgb * w;
        }
    }
    return vec4f(c, 1.0);
}

/// Smooth the light shafts, but not across the edges of things.
@fragment fn fs_calm(i: PO) -> @location(0) vec4f {
    let q = vec2i(i.clip.xy);
    let top = vec2i(textureDimensions(src)) - 1;
    let c = textureLoad(src, q, 0);
    var s = c.rgb * 0.02; var w = 0.02;
    for (var y = -3; y <= 3; y++) {
        for (var x = -3; x <= 3; x++) {
            let t = textureLoad(src, clamp(q + vec2i(x, y), vec2i(0), top), 0);
            let k = exp(-f32(x * x + y * y) * 0.14) * max(1.0 - abs(t.a - c.a) / (0.06 * c.a + 0.1), 0.0);
            s += t.rgb * k; w += k;
        }
    }
    return vec4f(s / w, c.a);
}

fn tone(x: vec3f) -> vec3f {
    // Filmic curve with a soft shoulder; keeps amber from going to yellow.
    let m = mat3x3f(0.59719, 0.076, 0.0284, 0.35458, 0.90834, 0.13383, 0.04823, 0.01566, 0.83777);
    let n = mat3x3f(1.60475, -0.10208, -0.00327, -0.53108, 1.10813, -0.07276, -0.07367, -0.00605, 1.07602);
    let v = m * x;
    let a = v * (v + 0.0245786) - 0.000090537;
    let b = v * (0.983729 * v + 0.4329510) + 0.238081;
    return clamp(n * (a / b), vec3f(0.0), vec3f(1.0));
}

@fragment fn fs_final(i: PO) -> @location(0) vec4f {
    let s = textureSampleLevel(src, bl, i.uv, 0.0);
    let px = vec2i(i.clip.xy);
    // Smooth the ambient shadowing over its dither pattern.
    var ao = 0.0;
    let at = 1.0 / vec2f(textureDimensions(aux));
    for (var y = 0; y < 4; y++) {
        for (var x = 0; x < 4; x++) {
            ao += textureSampleLevel(aux, bl, i.uv + (vec2f(f32(x), f32(y)) - 1.5) * at, 0.0).r;
        }
    }
    ao = mix(1.0, ao / 16.0, P.look.z);
    var c = s.rgb * (1.0 - clamp(s.a, 0.0, 1.0) * (1.0 - ao)) * mix(1.0, ao, 0.18);
    if (P.misc.z > 0.5) { c += textureSampleLevel(aux3, bl, i.uv, 0.0).rgb; }
    c *= P.look.x;
    c += textureSampleLevel(aux2, bl, i.uv, 0.0).rgb * P.look.y;
    let q = (i.uv - 0.5) * vec2f(1.0, 0.8);
    c *= 1.0 - P.look.w * smoothstep(0.18, 0.85, dot(q, q) * 2.4);
    c = tone(c * 1.15);
    let g = dot(c, vec3f(0.3, 0.55, 0.15));
    c = mix(c, vec3f(g), P.misc.y);
    c = mix(c, vec3f(0.0), P.misc.x);
    // Grain hides banding in the long sky gradients.
    let n = fract(sin(dot(i.clip.xy + fract(P.proj.w) * 91.7, vec2f(12.9898, 78.233))) * 43758.547) - 0.5;
    let e = pow(c, vec3f(1.0 / 2.2)) + n * 0.011;
    return vec4f(pow(max(e, vec3f(0.0)), vec3f(2.2)), 1.0);
}
