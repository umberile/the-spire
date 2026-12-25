struct U { size: vec4f }
@group(0) @binding(0) var<uniform> S: U;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var sm: sampler;
struct UI {
    @location(0) pos: vec2f,
    @location(1) uv: vec2f,
    @location(2) color: vec4f,
    @location(3) box: vec4f, // half width, half height, corner, feather
}
struct UO { @builtin(position) clip: vec4f, @location(0) uv: vec2f, @location(1) color: vec4f, @location(2) box: vec4f }
@vertex fn vs_ui(v: UI) -> UO {
    var o: UO;
    o.clip = vec4f(v.pos.x / S.size.x * 2.0 - 1.0, 1.0 - v.pos.y / S.size.y * 2.0, 0.0, 1.0);
    o.uv = v.uv;
    o.color = v.color;
    o.box = v.box;
    return o;
}
@fragment fn fs_ui(i: UO) -> @location(0) vec4f {
    var a = i.color.a;
    let t = textureSampleLevel(atlas, sm, i.uv, 0.0).r;
    if (i.box.x > 0.0) {
        let q = abs(i.uv) - i.box.xy + i.box.z;
        let d = length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - i.box.z;
        a *= 1.0 - smoothstep(-i.box.w, 0.5, d);
        // Blending happens in linear light, where three quarters black over white is
        // still a mid grey. This makes a plate as dark as its number says to the eye.
        a = 1.0 - pow(1.0 - clamp(a, 0.0, 1.0), 2.2);
    } else {
        a *= pow(t, 0.85);
    }
    return vec4f(i.color.rgb, a);
}
