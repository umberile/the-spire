struct VIn {
    @location(0) pos: vec3f,
    @location(1) normal: vec4f,
    @location(2) uv: vec2f,
    @location(3) color: vec4f,
    @location(4) mat: u32,
    @location(5) m0: vec4f,
    @location(6) m1: vec4f,
    @location(7) m2: vec4f,
    // Its tint, and 0; or for what is on fire, from where, and less than 0; or
    // for what is sown by the thousand, how light it is, how near and how far
    // off this copy of it is the one to be seen, and the reach at which it
    // shrinks away.
    @location(8) extra: vec4f,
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
        let far = distance(o, V.cam.xyz);
        let k = 1.0 - smoothstep(v.extra.w * 0.65, v.extra.w, far);
        // Each has its own distance at which it is changed for a plainer one,
        // so that they never change by the bedful.
        p = vec4f(v.pos * k * f32(far >= v.extra.y && far < v.extra.z), 1.0);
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
    let tone = select(select(v.extra.rgb, v.extra.xxx, v.extra.w > 0.0), vec3f(1.0), v.extra.w < 0.0);
    o.color = vec4f(v.color.rgb * tone, v.color.a);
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

@vertex fn vs_shadow(v: VIn) -> @builtin(position) vec4f {
    return V.vp * vec4f(place(v), 1.0);
}
@vertex fn vs_cube(v: VIn) -> @builtin(position) vec4f {
    return V.vp * vec4f(place(v), 1.0);
}

// SCALE, RELIEF, METAL, STONE and GRAIN are written out from the materials themselves.




/// What a surface is made of. The second half follows from the first and is
/// worked out once by `ready`, as `brdf` is asked again for every lamp.
struct Surf {
    base: vec3f, n: vec3f, v: vec3f, rough: f32, metal: f32, flat_n: vec3f,
    a: f32, k: f32, nv: f32, f0: vec3f, edge: vec3f, diff: vec3f, keep: f32, lose: f32,
}

fn ready(s: ptr<function, Surf>) {
    let nv = dot((*s).n, (*s).v);
    (*s).nv = max(nv, 1e-3);
    (*s).a = max((*s).rough * (*s).rough, 0.02);
    (*s).k = (*s).a * 0.5;
    (*s).f0 = mix(vec3f(0.035), (*s).base, (*s).metal);
    // Nothing rough turns to a mirror for being looked along.
    (*s).edge = max(vec3f(1.0 - (*s).rough), (*s).f0) - (*s).f0;
    (*s).diff = (*s).base * (1.0 - (*s).metal) / PI;
    // What is rough shades its own shine where the eye or the light comes along
    // it. Without this a roof with a low sun in its plane is all white grit, as
    // its shadow there comes and goes from one dot to the next.
    let dull = smoothstep(0.35, 0.60, (*s).rough);
    (*s).keep = 1.0 - dull;
    (*s).lose = dull * saturate(nv * 4.5);
}

fn brdf(s: Surf, l: vec3f, rad: vec3f) -> vec3f {
    let nl = max(dot(s.n, l), 0.0);
    let h = normalize(l + s.v);
    let nh = max(dot(s.n, h), 0.0);
    let d = sq(s.a / (nh * nh * (s.a * s.a - 1.0) + 1.0)) / PI;
    let g = 0.25 / ((nl * (1.0 - s.k) + s.k) * (s.nv * (1.0 - s.k) + s.k));
    let f = s.f0 + s.edge * pow(saturate(1.0 - dot(s.v, h)), 5.0);
    let faces = s.keep + s.lose * saturate(dot(s.flat_n, l) * 6.0);
    return (s.diff + min(d * g, 40.0) * f * faces) * rad * nl;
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
    let trees = smoothstep(0.62, 0.36, r.y + 0.10 * textureSampleLevel(tex_noise, samp, vec2f(atan2(r.x, r.z) * 1.3, 0.4), 0.0).b);
    var up = mix(sky_soft(r), V.amb_up.rgb * vec3f(0.20, 0.27, 0.09), trees * 0.85);
    // Four dots share what they find, and it is a little blurred: leaves with
    // sky between them would otherwise lie on the water as white grit.
    var seen = mirrored(p, r, 0.09, frag);
    let odd = floor(frag) - floor(frag * 0.5) * 2.0;
    seen += dpdxFine(seen) * (0.5 - odd.x);
    seen += dpdyFine(seen) * (0.5 - odd.y);
    seen = clamp(seen, vec4f(0.0), vec4f(12.0, 12.0, 12.0, 1.0));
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
    if (m == PLASTER || m == RUBBLE || m == LAWN) {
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
    let blade = m == GRASS;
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
        let laid = lay_on(uv, m, lie);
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
    if (m == LAWN) {
        // Its tint is the colour it comes out as. Where that is not green the
        // turf is worn through, to earth or to sand.
        let q = textureSampleLevel(tex_noise, samp, i.pos.xz * 0.63, 0.0) - 0.5;
        let k = smoothstep(1.02, 1.18, tint.g / max(tint.r, 1e-3) + (q.g * 0.6 + q.b * 0.7 + al.g - 0.215) * 0.55);
        base = tint * mix(vec3f(1.0 + (q.r * 0.5 + q.a * 0.7) * smoothstep(30.0, 4.0, dist)), al.rgb * vec3f(7.0, 4.9, 16.8), k);
        n = normalize(mix(geo_n, n, 0.55 * k));
        su = vec4f(0.5, 0.5, 0.86, mix(1.0, su.w, k));
    }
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
    // A hair longer than one, so that no light can cancel it out to nothing.
    s.v = dir * -1.000001;
    s.flat_n = geo_n;
    s.rough = sqrt(sqrt(min(sq(sq(clamp(rough, 0.08, 1.0))) + turns, 1.0)));
    s.metal = METAL[m] * (1.0 - smoothstep(0.58, 0.80, rough));
    // Blown glass: hardly anything of its own to light, and very smooth.
    let blown = (i.mat & 0x2000u) != 0u;
    if (blown) { s.base = tint * 0.05; s.rough = 0.10; s.metal = 0.0; s.n = normalize(mix(geo_n, n, 0.15)); }
    ready(&s);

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
    var ambient = s.base * (1.0 - s.metal * 0.85) * hemi * cav;
    // Metals and wet stone need something to reflect.
    let f0 = s.f0;
    let facing = saturate(dot(n, -dir));
    let fr = f0 + s.edge * pow(1.0 - facing, 5.0);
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
        if (b > 0.0) { lit += V.pulse_c.rgb * (exp(-b * 1.5) * smoothstep(0.0, 0.12, b)) * (0.10 + 0.55 * fr.g + 0.5 * dot(al.rgb, vec3f(0.33)) + 0.35 * pow(1.0 - facing, 3.0)); }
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
