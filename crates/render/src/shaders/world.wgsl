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
    @builtin(position) clip: vec4f,
    @location(0) @interpolate(perspective, centroid) pos: vec3f,
    @location(1) @interpolate(perspective, centroid) normal: vec3f,
    @location(2) @interpolate(perspective, centroid) uv: vec2f,
    @location(3) @interpolate(perspective, centroid) color: vec4f,
    @location(4) @interpolate(flat) mat: u32,
}

fn place(v: VIn) -> vec3f {
    var p = vec4f(v.pos, 1.0);
    let o = vec3f(v.m0.w, v.m1.w, v.m2.w);
    if (v.extra.w > 0.0) {
        let k = 1.0 - smoothstep(v.extra.w * 0.65, v.extra.w, distance(o, V.cam.xyz));
        p = vec4f(v.pos * k, 1.0);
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
    o.color = vec4f(v.color.rgb * v.extra.rgb, v.color.a);
    o.mat = v.mat;
    return o;
}

@vertex fn vs_shadow(v: VIn) -> @builtin(position) vec4f {
    return V.vp * vec4f(place(v), 1.0);
}
@vertex fn vs_cube(v: VIn) -> @builtin(position) vec4f {
    return V.vp * vec4f(place(v), 1.0);
}

// Metres per repeat for each material; shininess of metals.
const SCALE = array<f32, 21>(3.2, 1.6, 2.4, 2.0, 3.0, 2.6, 6.0, 1.2, 1.4, 2.0, 0.8, 0.7, 0.42, 1.5, 2.8, 0.5, 0.9, 0.5, 3.0, 1.0, 1.0);
const METAL = array<f32, 21>(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.85, 1.0, 0.7, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
const STONE = array<f32, 21>(1.0, 0.9, 1.0, 0.25, 0.0, 0.0, 0.5, 0.0, 0.0, 0.35, 0.0, 0.0, 0.0, 0.2, 0.6, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);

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

struct Tex { al: vec4f, su: vec4f, bend: vec3f }
/// A texture laid on from three sides, for shapes too curved to unwrap.
fn from_sides(p: vec3f, n: vec3f, m: u32, scale: f32, px: vec3f, py: vec3f) -> Tex {
    var w = pow(abs(n), vec3f(5.0));
    w /= w.x + w.y + w.z;
    var t = Tex(vec4f(0.0), vec4f(0.0), vec3f(0.0));
    let q = p / scale; let dx = px / scale; let dy = py / scale;
    if (w.x > 0.02) {
        let s = textureSampleGrad(tex_surface, samp, vec2f(q.z, -q.y), m, vec2f(dx.z, -dx.y), vec2f(dy.z, -dy.y));
        t.al += w.x * textureSampleGrad(tex_albedo, samp, vec2f(q.z, -q.y), m, vec2f(dx.z, -dx.y), vec2f(dy.z, -dy.y));
        t.su += w.x * s;
        t.bend += w.x * vec3f(0.0, 1.0 - s.y * 2.0, s.x * 2.0 - 1.0);
    }
    if (w.y > 0.02) {
        let s = textureSampleGrad(tex_surface, samp, q.xz, m, dx.xz, dy.xz);
        t.al += w.y * textureSampleGrad(tex_albedo, samp, q.xz, m, dx.xz, dy.xz);
        t.su += w.y * s;
        t.bend += w.y * vec3f(s.x * 2.0 - 1.0, 0.0, s.y * 2.0 - 1.0);
    }
    if (w.z > 0.02) {
        let s = textureSampleGrad(tex_surface, samp, vec2f(q.x, -q.y), m, vec2f(dx.x, -dx.y), vec2f(dy.x, -dy.y));
        t.al += w.z * textureSampleGrad(tex_albedo, samp, vec2f(q.x, -q.y), m, vec2f(dx.x, -dx.y), vec2f(dy.x, -dy.y));
        t.su += w.z * s;
        t.bend += w.z * vec3f(s.x * 2.0 - 1.0, 1.0 - s.y * 2.0, 0.0);
    }
    return t;
}

fn shade(i: VOut, front: bool) -> vec4f {
    let to = i.pos - V.cam.xyz;
    let dist = length(to);
    let dir = to / dist;
    let depth = -dot(to, V.back.xyz);
    let m = i.mat & 0xffu;
    let sides = (i.mat & 0x100u) != 0u;
    var n = normalize(i.normal);
    // Blades of grass are lit alike from either side.
    if (!front && m != 5u) { n = -n; }

    if (m == 19u) {
        let g = air(i.pos, dir, dist, sky_soft(dir));
        return vec4f(i.color.rgb * 6.0 * g.through + g.add, 0.0);
    }

    let uv = i.uv / SCALE[m];
    let dx = dpdx(uv); let dy = dpdy(uv);
    let px = dpdx(i.pos); let py = dpdy(i.pos);
    var bend = vec3f(0.0);
    var al: vec4f;
    var su: vec4f;
    var tint = i.color.rgb;
    if (m == 20u) {
        // Ground: earth, grass, rock and paving, each showing through where
        // the one above it is thin.
        let far = smoothstep(18.0, 90.0, dist);
        let e = textureSampleGrad(tex_albedo, samp, uv / 3.0, 4u, dx / 3.0, dy / 3.0);
        let g = textureSampleGrad(tex_albedo, samp, uv / 2.6, 5u, dx / 2.6, dy / 2.6);
        var r = Tex(vec4f(0.5), vec4f(0.5, 0.5, 0.9, 1.0), vec3f(0.0));
        if (i.color.g > 0.02) { r = from_sides(i.pos, n, 6u, 7.0, px, py); }
        let c = textureSampleGrad(tex_albedo, samp, uv / 2.2, 3u, dx / 2.2, dy / 2.2);
        let nz = textureSampleLevel(tex_noise, samp, i.pos.xz * 0.021, 0.0);
        let wob = (nz.b - 0.5) * 0.7 + (nz.a - 0.5) * 0.4;
        var w = vec4f(0.35 + e.a * 0.5, (i.color.r + wob * 0.5) * 1.7 + g.a * 0.35 - 0.25, i.color.g * 2.4 + r.al.a * 0.5 - 0.35, i.color.b * 2.1 + wob * 0.6 + c.a * 0.9 - 0.75);
        w = max(w - (max(max(w.x, w.y), max(w.z, w.w)) - 0.28), vec4f(0.0));
        w /= w.x + w.y + w.z + w.w;
        al = e * w.x + g * w.y + r.al * w.z + c * w.w;
        bend = r.bend * w.z;
        su = textureSampleGrad(tex_surface, samp, uv / 3.0, 4u, dx / 3.0, dy / 3.0) * w.x
            + textureSampleGrad(tex_surface, samp, uv / 2.6, 5u, dx / 2.6, dy / 2.6) * w.y
            + vec4f(0.5, 0.5, r.su.z, r.su.w) * w.z
            + textureSampleGrad(tex_surface, samp, uv / 2.2, 3u, dx / 2.2, dy / 2.2) * w.w;
        tint = vec3f(0.74, 0.66, 0.57) * w.x + vec3f(1.05, 0.93, 0.66) * w.y + vec3f(0.47, 0.45, 0.45) * w.z + vec3f(0.66, 0.62, 0.56) * w.w;
        let patches = textureSampleLevel(tex_noise, samp, i.pos.xz * 0.0045, 0.0);
        tint *= 0.72 + 0.56 * mix(patches.g, nz.r, 0.4);
        tint = mix(tint, tint * vec3f(0.85, 0.95, 0.80), patches.b);
    } else if (sides) {
        let t = from_sides(i.pos, n, m, SCALE[m], px, py);
        al = t.al;
        su = vec4f(0.5, 0.5, t.su.zw);
        bend = t.bend;
    } else {
        al = textureSampleGrad(tex_albedo, samp, uv, m, dx, dy);
        su = textureSampleGrad(tex_surface, samp, uv, m, dx, dy);
    }
    // Tangent frame from the way the texture lies on the screen.
    let c1 = cross(py, n); let c2 = cross(n, px);
    let tt = c1 * dx.x + c2 * dy.x;
    let bb = c1 * dx.y + c2 * dy.y;
    let mx = max(dot(tt, tt), dot(bb, bb));
    let sm = su.xy * 2.0 - 1.0;
    let geo_n = n;
    if (mx > 1e-20) {
        let im = inverseSqrt(mx);
        n = normalize(n * sqrt(max(1.0 - dot(sm, sm), 0.05)) + tt * im * sm.x + bb * im * sm.y);
    }
    n = normalize(n + bend);

    var base = al.rgb * tint;
    if (m == 5u) { base *= 1.9; }
    var rough = su.z;
    let stone = STONE[m];
    let weather = V.horizon.w;
    // Large slow variation, so nothing repeats at a distance.
    let hue = textureSampleLevel(tex_noise, samp, (i.pos.xz + i.pos.y * vec2f(0.61, 0.37)) * 0.013, 0.0);
    base *= 0.80 + 0.40 * hue.r;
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
        let soot = smoothstep(0.54, 0.78, textureSampleLevel(tex_noise, samp, vec2f(along * 0.017 + 0.3, i.pos.y * 0.012), 0.0).r);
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
    s.rough = clamp(rough, 0.08, 1.0);
    s.metal = METAL[m] * (1.0 - smoothstep(0.62, 0.8, rough) * 0.8);

    let z = zones_at(i.pos);
    let open = i.color.a;
    let cav = su.w;
    let hemi = mix(V.amb_down.rgb, V.amb_up.rgb, n.y * 0.5 + 0.5) * z.sky * open + z.fill;
    var ambient = s.base * (1.0 - s.metal * 0.85) * hemi * cav;
    // Metals and wet stone need something to reflect.
    let r = reflect(dir, n);
    let f0 = mix(vec3f(0.035), s.base, s.metal);
    let fr = f0 + (max(vec3f(1.0 - s.rough), f0) - f0) * pow(saturate(1.0 - dot(n, -dir)), 5.0);
    ambient += sky_soft(r) * fr * z.sky * open * cav * (1.0 - s.rough * 0.55) * V.ground.w;
    ambient += hemi * f0 * s.metal * 0.6;

    var direct = vec3f(0.0);
    let ndl = dot(n, V.sun_dir.xyz);
    if (ndl > 0.0 && dot(geo_n, V.sun_dir.xyz) > -0.15 && V.sun_col.r > 0.0) {
        let sh = sun_shadow(i.pos, geo_n, depth, i.clip.xy) * cloud_shade(i.pos);
        direct += brdf(s, V.sun_dir.xyz, V.sun_col.rgb * sh);
        // Light comes through a dry blade as well as off it.
        if (m == 5u) { direct += s.base * V.sun_col.rgb * sh * (0.10 + 0.55 * pow(max(dot(dir, V.sun_dir.xyz), 0.0), 3.0)); }
    }
    // Another place's sun, falling through a doorway onto this floor.
    for (var g = 0u; g < V.counts.y; g++) {
        let ga = V.gates[g];
        if (ga.sun_col.w > 0.0 && dot(n, ga.sun_dir.xyz) > 0.0) {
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
        var att = sq(clamp(1.0 - sq(q / (rad * rad)), 0.0, 1.0)) / (q + 0.02 + 0.14 * exp(-q * 5.0));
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
        ambient += s.base * l.col.rgb * att * 0.045;
    }

    var lit = ambient + direct;
    let near_sky = select(sky_soft(dir), sky(dir), dist > V.air.y * 0.04);
    let a = air(i.pos, dir, dist, near_sky);
    let share = dot(ambient, vec3f(0.33)) / max(dot(lit, vec3f(0.33)), 1e-5) * a.through;
    lit = lit * a.through + a.add + beams(dir, dist, i.clip.xy);
    return vec4f(lit, clamp(share, 0.0, 1.0) * f32(dist < 120.0));
}

@fragment fn fs(i: VOut, @builtin(front_facing) front: bool) -> @location(0) vec4f {
    return shade(i, front);
}
@fragment fn fs_clip(i: VOut, @builtin(front_facing) front: bool) -> @location(0) vec4f {
    let c = shade(i, front);
    if (dot(vec4f(i.pos, 1.0), V.clip) < 0.0) { discard; }
    return c;
}
