struct SOut { @builtin(position) clip: vec4f, @location(0) ndc: vec2f }
fn full(i: u32) -> vec2f { return vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0; }

@vertex fn vs_sky(@builtin(vertex_index) i: u32) -> SOut {
    var o: SOut;
    o.ndc = full(i);
    o.clip = vec4f(o.ndc, 0.0, 1.0);
    return o;
}
@fragment fn fs_sky(i: SOut) -> @location(0) vec4f {
    let d = normalize(V.right.xyz * i.ndc.x * V.right.w + V.up.xyz * i.ndc.y * V.up.w - V.back.xyz);
    if (V.ground.w < 0.5) { return vec4f(V.mist.rgb * 0.2, 0.0); }
    let far = 1e6;
    let w = ahead(d);
    let c = sky(d, w.cloud);
    // The sea of cloud brings its own haze.
    if (V.heaven.z > 0.5 && d.y < -0.002) { return vec4f(c, 0.0); }
    let a = air(d, w, far, c);
    return vec4f(a.add + beams_calm(d, w, 1e6, i.clip.xy, V.screen.z), 0.0);
}

// Doorway shapes, written to the stencil. The depth of what is beyond is left
// as it is afterwards: the flat of the opening would pass for a wall.
struct GIn { @location(0) pos: vec3f }
struct GOut { @builtin(position) clip: vec4f, @location(0) to: vec3f, @location(1) far: f32 }
fn gate_at(p: vec3f) -> GOut {
    var o: GOut;
    o.to = p - V.cam.xyz;
    o.clip = V.vp * vec4f(o.to, 1.0);
    o.far = o.clip.w;
    return o;
}
@vertex fn vs_gate(v: GIn) -> GOut { return gate_at(v.pos); }
/// For an eye right in the opening: not cut off by the near plane.
@vertex fn vs_brink(v: GIn) -> GOut {
    var o = gate_at(v.pos);
    o.clip.z = o.clip.w * 0.5;
    return o;
}
/// One doorway may stand behind another.
fn hidden(i: GOut) -> bool { return way_out(normalize(i.to)) < length(i.to) - 0.02; }
@fragment fn fs_gate(i: GOut) { if (hidden(i)) { discard; } }
@fragment fn fs_brink(i: GOut) -> @builtin(frag_depth) f32 {
    if (hidden(i)) { discard; }
    return min(V.back.w / max(i.far, 1e-6), 1.0);
}
@fragment fn fs_none() {}
