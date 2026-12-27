// Dust in the light, at half size. The marks its few steps leave are smoothed
// away afterwards, before it goes over the picture.
struct Post { proj: vec4f, size: vec4f, look: vec4f, misc: vec4f }
@group(1) @binding(0) var<uniform> P: Post;
@group(1) @binding(1) var dep: DEPTH_TYPE;

@vertex fn vs_beams(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0, 0.0, 1.0);
}
@fragment fn fs_beams(@builtin(position) c: vec4f) -> @location(0) vec4f {
    let q = clamp(vec2i(c.xy / P.size.zw * P.size.xy), vec2i(0), vec2i(P.size.xy) - 1);
    let z = P.proj.z / max(textureLoad(dep, q, 0), 1e-6);
    let n = (vec2f(q) + 0.5) / P.size.xy * 2.0 - 1.0;
    let r = V.right.xyz * (n.x * P.proj.x) - V.up.xyz * (n.y * P.proj.y) - V.back.xyz;
    let l = length(r);
    return vec4f(beams(r / l, min(z * l, min(way_out(r / l), 1e6)), c.xy, P.misc.w), min(z, 2000.0));
}
