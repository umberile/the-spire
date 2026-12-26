struct Post { proj: vec4f, size: vec4f, look: vec4f, misc: vec4f }
@group(0) @binding(0) var<uniform> P: Post;
@group(0) @binding(1) var dep: DEPTH_TYPE;

@vertex fn vs_ao(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0, 0.0, 1.0);
}
fn view_pos(p: vec2i) -> vec3f {
    let q = clamp(p, vec2i(0), vec2i(P.size.xy) - 1);
    let z = P.proj.z / max(textureLoad(dep, q, 0), 1e-7);
    let n = (vec2f(q) + 0.5) / P.size.xy * 2.0 - 1.0;
    return vec3f(n.x * P.proj.x * z, -n.y * P.proj.y * z, -z);
}
/// How far away everything is, for the next frame's reflections.
@fragment fn fs_deep(@builtin(position) c: vec4f) -> @location(0) vec4f {
    return vec4f(-view_pos(vec2i(c.xy / P.size.zw * P.size.xy)).z, 0.0, 0.0, 1.0);
}
@fragment fn fs_ao(@builtin(position) c: vec4f) -> @location(0) vec4f {
    let px = vec2i(c.xy / P.size.zw * P.size.xy);
    let p = view_pos(px);
    if (-p.z > 120.0) { return vec4f(1.0); }
    let r1 = view_pos(px + vec2i(1, 0)) - p; let r2 = p - view_pos(px - vec2i(1, 0));
    let u1 = view_pos(px + vec2i(0, 1)) - p; let u2 = p - view_pos(px - vec2i(0, 1));
    let dx = select(r2, r1, abs(r1.z) < abs(r2.z));
    let dy = select(u2, u1, abs(u1.z) < abs(u2.z));
    let n = normalize(cross(dy, dx));
    let world = 0.55;
    let rad = clamp(world / -p.z / P.proj.y * P.size.y * 0.5, 3.0, P.size.y * 0.16);
    let q = vec2f(vec2i(c.xy) % 4);
    let a0 = (q.x * 4.0 + q.y) / 16.0 * 6.2831;
    var o = 0.0;
    for (var i = 0; i < 12; i++) {
        let t = (f32(i) + 0.5 + q.y * 0.2) / 12.0;
        let a = a0 + f32(i) * 2.39996;
        let s = view_pos(px + vec2i(vec2f(cos(a), sin(a)) * rad * t));
        let v = s - p;
        let d2 = dot(v, v);
        let f = max(1.0 - d2 / (world * world * 1.6), 0.0);
        o += f * max(dot(n, v) / sqrt(d2 + 1e-5) - 0.10 - 0.0012 * -p.z, 0.0);
    }
    return vec4f(clamp(1.0 - o * 0.30, 0.0, 1.0));
}
