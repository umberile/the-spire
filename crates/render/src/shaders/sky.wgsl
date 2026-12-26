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
    let c = sky(d);
    // The sea of cloud brings its own haze.
    if (V.heaven.z > 0.5 && d.y < -0.002) { return vec4f(c, 0.0); }
    let a = air(V.cam.xyz, d, far, c);
    return vec4f(a.add + beams(d, 1e6, i.clip.xy, V.screen.z), 0.0);
}

// Doorway shapes: written to the stencil, then to depth.
struct GIn { @location(0) pos: vec3f }
@vertex fn vs_gate(v: GIn) -> @builtin(position) vec4f {
    return V.vp * vec4f(v.pos - V.cam.xyz, 1.0);
}
@fragment fn fs_none() {}
