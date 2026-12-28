struct FIn {
    @location(0) a: vec4f, // position, size
    @location(1) b: vec4f, // colour, seed
    @location(2) c: vec4f, // kind, height, ...
}
struct FOut {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
    @location(1) color: vec4f,
    @location(2) @interpolate(flat) kind: vec4f,
    @location(3) pos: vec3f,
    @location(4) @interpolate(flat) at: vec4f,
}
fn corner(i: u32) -> vec2f {
    // A square in two triangles. Worked out and not looked up: see `no_shader_keeps_a_table`.
    return vec2f(select(-1.0, 1.0, i == 1u || i == 2u || i == 4u), select(-1.0, 1.0, i == 2u || i == 4u || i == 5u));
}

// kind 0: flame. 1: glow. 2: ember. 3: cloud veil. 4: mote.
@vertex fn vs_fx(@builtin(vertex_index) vi: u32, f: FIn) -> FOut {
    var o: FOut;
    let q = corner(vi);
    o.uv = q;
    o.color = f.b;
    o.kind = f.c;
    o.at = f.a;
    let to = f.a.xyz - V.cam.xyz;
    var p = f.a.xyz;
    if (f.c.x < 0.5) {
        // Flames always rise against the place's own down.
        let side = normalize(cross(vec3f(0.0, 1.0, 0.0), to) + vec3f(1e-5, 0.0, 0.0));
        let up = normalize(mix(vec3f(0.0, 1.0, 0.0), normalize(cross(to, side)), 0.25));
        p += side * q.x * f.a.w * 0.62 + up * (q.y * 0.5 + 0.44) * f.a.w * 2.0;
        p -= normalize(to) * f.a.w * 0.3;
    } else if (f.c.x < 2.5) {
        p += (V.right.xyz * q.x + V.up.xyz * q.y) * f.a.w - normalize(to) * f.a.w * 0.15;
    } else if (f.c.x > 4.5) {
        // A shaft of light: a ribbon that keeps its face to the eye.
        let e = f.c.yzw;
        let l = normalize(e - f.a.xyz);
        let m = mix(f.a.xyz, e, q.x * 0.5 + 0.5);
        p = m + normalize(cross(l, m - V.cam.xyz) + vec3f(1e-5, 0.0, 0.0)) * q.y * f.a.w;
        o.uv = vec2f(distance(f.a.xyz, m), q.y);
    } else {
        // Cloud turns about its length to face the eye. Stood upright, it was
        // a streak to anyone looking up from below.
        let along = vec3f(cos(f.c.w), 0.0, -sin(f.c.w));
        p += along * q.x * f.a.w + normalize(cross(along, to)) * q.y * f.c.y;
    }
    o.pos = p;
    o.clip = V.vp * vec4f(p - V.cam.xyz, 1.0);
    return o;
}

struct MOut { @builtin(position) clip: vec4f, @location(0) uv: vec2f, @location(1) c: vec4f }
/// Dust: a box of specks that wraps around the viewer.
@vertex fn vs_mote(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> MOut {
    let i = f32(ii);
    let box = 11.0;
    let r = vec3f(hash21(vec2f(i, 1.3)), hash21(vec2f(i, 7.7)), hash21(vec2f(i, 3.1)));
    let t = V.cam.w;
    var p = r * box + vec3f(t * 0.16 * (1.0 + V.glow.w * 3.0) + sin(t * 0.31 + i) * 0.5, -t * 0.05 + sin(t * 0.23 + i * 1.7) * 0.35, sin(t * 0.27 + i * 0.9) * 0.6);
    p = V.cam.xyz + (fract((p - V.cam.xyz) / box) - 0.5) * box;
    let to = p - V.cam.xyz;
    let d = length(to);
    let q = corner(vi);
    let size = 0.0035 + 0.0045 * r.x * r.x;
    var o: MOut;
    o.clip = V.vp * vec4f(to + (V.right.xyz * q.x + V.up.xyz * q.y) * size, 1.0);
    o.uv = q;
    let depth = -dot(to, V.back.xyz);
    var sun = 0.0;
    if (V.sun_col.w >= 0.0) { sun = sun_shadow_tap(p, i32(V.sun_col.w), cascade_of(depth)); }
    let z = zones_at(p);
    let lit = V.sun_col.rgb * sun * 0.09 + V.amb_up.rgb * z.sky * 0.16 + z.fill;
    let fade = smoothstep(0.3, 1.2, d) * smoothstep(box * 0.5, box * 0.3, d);
    o.c = vec4f(lit, fade * step(r.y, V.air.w) * step(d, way_out(to / d)));
    return o;
}
@fragment fn fs_mote(i: MOut) -> @location(0) vec4f {
    let a = smoothstep(1.0, 0.2, length(i.uv)) * i.c.a;
    return vec4f(i.c.rgb * a, 0.0);
}

/// How far along a ray it meets something round and upright that widens by
/// `grow` for every metre up. `o` is the start: x and z from its middle, and
/// in y the radius it has at that height.
fn behind(o: vec3f, d: vec3f, grow: f32) -> f32 {
    let k = grow * d.y;
    let a = d.x * d.x + d.z * d.z - k * k;
    let b = o.x * d.x + o.z * d.z - o.y * k;
    let c = o.x * o.x + o.z * o.z - o.y * o.y;
    let s = b * b - a * c;
    if (s < 0.0) { return 1e9; }
    // The nearer of the two that is ahead.
    let q = -b - select(-1.0, 1.0, b > 0.0) * sqrt(s);
    let t0 = q / select(a, 1e-9, abs(a) < 1e-9);
    let t1 = c / select(q, 1e-9, abs(q) < 1e-9);
    let near = min(t0, t1);
    let t = select(near, max(t0, t1), near < 0.0);
    return select(t, 1e9, t < 0.0);
}

@fragment fn fs_fx(i: FOut) -> @location(0) vec4f {
    let t = V.cam.w;
    let dist = distance(i.pos, V.cam.xyz);
    let dir = (i.pos - V.cam.xyz) / dist;
    let clipped = step(0.0, dot(vec4f(i.pos, 1.0), V.clip)) * step(dist, way_out(dir));
    let seed = i.color.w;
    if (i.kind.x < 0.5) {
        let y = i.uv.y * 0.5 + 0.5;
        let n = textureSampleLevel(tex_noise, samp, vec2f(i.uv.x * 0.10 + seed * 0.37, y * 0.16 - t * 0.55 + seed), 0.0).g - 0.5;
        let n2 = textureSampleLevel(tex_noise, samp, vec2f(i.uv.x * 0.22 - seed, y * 0.30 - t * 0.95), 0.0).b - 0.5;
        let big = i.kind.z;
        let x = i.uv.x + (n * 1.0 + n2 * 0.5 * big) * y * (0.35 + big * 0.7);
        let w = mix(0.40, 0.62, big) * sqrt(clamp(y * 5.0, 0.0, 1.0)) * pow(1.0 - y, 0.62 - 0.15 * big) * 1.25;
        let e = 1.0 - abs(x) / max(w, 0.001) + n2 * big * 0.9;
        let body = smoothstep(0.0, 0.55, e) * step(y, 0.985);
        let core = smoothstep(0.35, 1.0, e) * (1.0 - y * 0.8);
        let blue = smoothstep(0.20, 0.0, y) * 0.5 * (1.0 - big);
        var c = mix(vec3f(1.0, 0.28, 0.045), vec3f(1.0, 0.72, 0.30), core) * (2.2 + 5.0 * core);
        c = mix(c, vec3f(0.12, 0.22, 0.75), blue);
        let g = air(i.pos, dir, dist, vec3f(0.0));
        return vec4f(c * body * g.through * clipped * i.kind.y, 0.0);
    }
    if (i.kind.x < 1.5) {
        let r = length(i.uv);
        var a = pow(clamp(1.0 - r, 0.0, 1.0), 2.6);
        // It thins out towards the floor, which would otherwise cut it in a line.
        if (i.kind.z > 0.5) { a *= smoothstep(0.0, 0.9, i.pos.y - i.kind.y); }
        // An eye inside the halo would have it over the whole view like milk.
        a *= smoothstep(0.25, 1.0, distance(i.at.xyz, V.cam.xyz) / i.at.w);
        let g = air(i.pos, dir, dist, vec3f(0.0));
        return vec4f(i.color.rgb * a * g.through * clipped, 0.0);
    }
    if (i.kind.x < 2.5) {
        let r = length(i.uv);
        let a = smoothstep(1.0, 0.0, r);
        return vec4f(mix(vec3f(1.0, 0.35, 0.06), vec3f(1.0, 0.85, 0.5), a * a) * a * a * 9.0 * clipped, 0.0);
    }
    if (i.kind.x > 4.5) {
        let r = abs(i.uv.y);
        let dust = textureSampleLevel(tex_noise, samp, vec2f(i.uv.x * 0.11 - t * 0.010, i.uv.y * 0.07 + seed), 0.0).b;
        // Specks, not flakes; too close to be sharp they are left out.
        let motes = textureSampleLevel(tex_noise, samp, vec2f(i.uv.x * 7.0 + t * 0.03, i.uv.y * 1.1 - t * 0.012), 0.0).a * smoothstep(1.0, 3.0, dist);
        let core = smoothstep(1.0, 0.0, r);
        let near = smoothstep(0.1, 1.5, dist);
        return vec4f(i.color.rgb * (core * core * (0.45 + 0.9 * dust) + 0.7 * core * smoothstep(0.62, 0.85, motes)) * near * clipped, 0.0);
    }
    // Veil of cloud across the tower.
    let r = i.color.y + i.color.z * (V.cam.y - i.at.y);
    let gap = behind(vec3f(V.cam.x, r, V.cam.z - i.kind.z), dir, i.color.z) - dist;
    let soft = smoothstep(0.0, i.kind.y * 0.8, gap);
    let e = 1.0 - smoothstep(0.35, 1.0, length(i.uv * vec2f(1.0, 1.0)));
    let q = vec2f(i.uv.x * i.at.w / i.kind.y, i.uv.y) * vec2f(0.16, 0.13) + seed + vec2f(t * 0.0016 * V.glow.w, 0.0);
    let n = textureSampleLevel(tex_noise, samp, q, 0.0).r * 0.6 + textureSampleLevel(tex_noise, samp, q * 3.1 + 0.4, 0.0).g * 0.28 + textureSampleLevel(tex_noise, samp, q * 8.3, 0.0).b * 0.12;
    let a = smoothstep(0.34, 0.86, n * (0.55 + 0.45 * e) + 0.14 * e) * e * i.color.x * soft * clipped;
    let s = max(dot(dir, V.sun_dir.xyz), 0.0);
    let side = dot(normalize(dir.xz + vec2f(1e-5)), normalize(V.sun_dir.xz + vec2f(1e-5))) * 0.5 + 0.5;
    let col = mix(V.cloud_dark.rgb * 1.7, V.cloud_lit.rgb, clamp(0.20 + 0.35 * side * side + 0.5 * s * s, 0.0, 1.0));
    let g = air(i.pos, dir, dist, sky(dir));
    return vec4f((col * g.through + g.add) * a, a);
}

// Writing cut into stone or laid on it: multiplies what is already there.
fn shown(p: vec3f) -> f32 {
    let to = p - V.cam.xyz;
    let far = length(to);
    return step(0.0, dot(vec4f(p, 1.0), V.clip)) * step(far, way_out(to / far));
}
struct TOut { @builtin(position) clip: vec4f, @location(0) uv: vec2f, @location(1) ink: vec3f, @location(2) pos: vec3f }
@vertex fn vs_sign(@location(0) pos: vec3f, @location(1) uv: vec2f, @location(2) ink: vec3f) -> TOut {
    var o: TOut;
    o.pos = pos;
    let to = pos - V.cam.xyz;
    o.clip = V.vp * vec4f(to * (1.0 - 0.0015), 1.0);
    o.uv = uv;
    o.ink = ink;
    return o;
}
@fragment fn fs_sign(i: TOut) -> @location(0) vec4f {
    let c = shown(i.pos);
    let a = textureSample(tex_glyph, samp, i.uv).r * c;
    let far = 1.0 - smoothstep(30.0, 70.0, distance(i.pos, V.cam.xyz));
    return vec4f(mix(vec3f(1.0), i.ink, a * far), 1.0);
}

/// Writing that answered a voice: light, not ink.
@fragment fn fs_sung(i: TOut) -> @location(0) vec4f {
    let c = shown(i.pos);
    let a = textureSample(tex_glyph, samp, i.uv).r * c;
    let live = 0.75 + 0.45 * textureSampleLevel(tex_noise, samp, i.pos.xz * 0.21 + i.pos.y * 0.17 + V.cam.w * 0.03, 0.0).b;
    return vec4f(i.ink * a * live, 0.0);
}
