// Trees and hedges: thousands of flat cards, each with a picture of a sprig or
// a bough on it. The card makes the corners itself out of one short record, so
// that every one of them can be dealt with by itself: how many are drawn, and
// how large, goes by how far off each is, and there is no distance at which a
// tree changes from one shape into another.

struct Leaf { at: vec3f, l: f32, along: u32, face: u32, n: u32, tint: u32 }
@group(0) @binding(17) var<storage, read> sprigs: array<Leaf>;

struct LeafIn {
    @builtin(vertex_index) corner: u32,
    @location(5) m0: vec4f,
    @location(6) m1: vec4f,
    @location(7) m2: vec4f,
    @location(8) extra: vec4f, // how light its green, its first leaf, how many, and how near all are there
}
struct LeafOut {
    @builtin(position) @invariant clip: vec4f,
    @location(0) @interpolate(perspective, centroid) pos: vec3f,
    @location(1) @interpolate(perspective) uv: vec2f,
    @location(2) @interpolate(perspective, centroid) n: vec3f,
    @location(3) @interpolate(flat) tint: vec4f,
    @location(4) @interpolate(flat) side: vec3f,
    @location(5) @interpolate(flat) along: vec3f,
    // Which layer, and how long it is.
    @location(6) @interpolate(flat) kind: vec2f,
}

/// The least of a tree's leaves that are ever drawn, and the most any is
/// enlarged. The same numbers are in `renderer.rs`, `leaves_left`.
const LEAST = 0.12;

@vertex fn vs_leaf(v: LeafIn) -> LeafOut {
    var o: LeafOut;
    let i = v.corner >> 2u;
    let f = sprigs[i];
    let turn = mat3x3f(vec3f(v.m0.x, v.m1.x, v.m2.x), vec3f(v.m0.y, v.m1.y, v.m2.y), vec3f(v.m0.z, v.m1.z, v.m2.z));
    let size = length(turn[1]);
    let a4 = unpack4x8snorm(f.along);
    let f4 = unpack4x8snorm(f.face);
    let n4 = unpack4x8snorm(f.n);
    let along = normalize(turn * a4.xyz);
    var side = cross(along, turn * f4.xyz);
    side = normalize(select(side, cross(along, vec3f(0.31, 0.83, 0.46)), dot(side, side) < 1e-6));
    let up = cross(side, along);
    let foot = vec3f(v.m0.w, v.m1.w, v.m2.w) + turn * f.at;
    let mid = foot + along * f.l * size * 0.5;

    // Fewer and larger, the further off.
    let to = mid - V.cam.xyz;
    let far = length(to) / size;
    let reach = v.extra.w * V.deep.z;
    // In a shadow it is one and the same share wherever the eye is, or the
    // shade under a tree would change as one walked.
    let shade = V.deep.w > 0.5;
    let left = select(clamp(1.25 * pow(reach / max(far, 1e-3), 1.7), LEAST, 1.25), 1.25 * V.deep.z, shade);
    let rank = (f32(i) - v.extra.y + 0.5) / v.extra.z;
    var l = f.l * size * min(select(pow(max(far / reach, 1.0), 0.70), pow(V.deep.z, -0.18), shade), 2.0);
    // The last fifth of those that are left are on their way out.
    l *= saturate((1.0 - rank / left) * 5.0);
    // One that is seen edge on is only a spike. The sun does not mind.
    // And one right before the eye draws back, for somebody walking through low
    // boughs would see nothing else.
    if (!shade) { l *= smoothstep(0.03, 0.24, abs(dot(up, to)) / max(length(to), 1e-3)) * smoothstep(0.30, 1.25, length(to) / max(l, 0.35)); }

    // The picture: which quarter of which sheet, and the mirrored ones.
    let pic = i32(round(abs(n4.w) * 127.0)) - 1;
    let c = v.corner & 3u;
    let q = vec2f(f32(c == 1u || c == 2u) - 0.5, f32(c >> 1u));
    let flip = select(-1.0, 1.0, n4.w > 0.0);
    o.uv = vec2f(f32(pic & 1), f32((pic >> 1u) & 1)) * 0.5 + vec2f(q.x * flip + 0.5, q.y) * 0.5;
    o.kind = vec2f(f32(LEAVES + u32(pic >> 2u)), l);

    // It droops, and its two sides lift. It turns about its middle as it grows.
    var p = mid + (side * q.x + along * (q.y - 0.5) - up * f4.w * q.y * q.y) * l;
    let sway = a4.w;
    if (sway > 0.0) {
        let t = V.cam.w;
        let g = V.glow.w * sway;
        let gust = 0.6 + 0.4 * sin(t * 0.7 + mid.x * 0.05 + mid.z * 0.03);
        p.x += g * gust * (0.10 + 0.07 * sin(t * 2.3 + mid.x * 0.6 + mid.z * 0.9));
        p.z += g * gust * 0.06 * sin(t * 1.9 + mid.x * 0.8 - mid.z * 0.5);
        // And each has a tremble of its own.
        p += up * (g * q.y * l * 0.10 * sin(t * 3.7 + f32(i & 255u) * 0.7));
    }
    o.pos = p;
    o.clip = V.vp * vec4f(p - V.cam.xyz * f32(!shade), 1.0);
    // Rounded, or every card would be one flat patch of light.
    o.n = normalize(turn * n4.xyz) + side * q.x * 0.55 + along * (q.y - 0.5) * 0.35;
    o.side = side * flip;
    o.along = along;
    let tint = unpack4x8unorm(f.tint);
    o.tint = vec4f(tint.rgb * v.extra.x, tint.a);
    return o;
}

/// How much of a dot is leaf: its four parts, as softly as the picture's own
/// dots allow.
fn covered(i: LeafOut) -> f32 {
    let dx = dpdx(i.uv) * 0.6; let dy = dpdy(i.uv) * 0.6;
    let a = textureSampleGrad(tex_albedo, samp, i.uv, u32(i.kind.x), dx, dy).a;
    // Shrunk copies of the outline run together: far off, what counts is how
    // much of the square was leaf.
    let big = max(length(dx), length(dy)) * 1024.0;
    let edge = 0.5 - 0.022 * clamp(log2(big + 1e-6) - 1.0, 0.0, 5.0);
    let soft = clamp(big * 0.08, 0.05, 0.5);
    return clamp((a - edge) / soft + 0.5, 0.0, 1.0);
}
fn parts_of(i: LeafOut) -> u32 {
    let n = u32(covered(i) * 4.0 + 0.5);
    let odd = (u32(i.clip.x) + u32(i.clip.y)) & 1u;
    if (n == 0u) { return 0u; }
    if (n == 1u) { return select(8u, 4u, odd == 1u); }
    if (n == 2u) { return select(9u, 5u, odd == 1u); }
    if (n == 3u) { return select(11u, 7u, odd == 1u); }
    return 0xfu;
}
struct Kept { @builtin(sample_mask) mask: u32 }
@fragment fn fs_leaf_deep(i: LeafOut) -> Kept {
    let c = parts_of(i);
    if (c == 0u) { discard; }
    return Kept(c);
}
@fragment fn fs_leaf_deep_clip(i: LeafOut) -> Kept {
    let c = parts_of(i);
    if (this_side(i.pos) || c == 0u) { discard; }
    return Kept(c);
}
/// In a shadow only whether there is leaf or not: one dot of the picture, read
/// as it is from the copy of about the right size. The edge is softened later,
/// and there are millions of these.
@fragment fn fs_leaf_shadow(i: LeafOut) {
    let big = max(length(dpdx(i.uv)), length(dpdy(i.uv))) * f32(textureDimensions(tex_albedo).x);
    let copy = clamp(log2(big + 1e-6), 0.0, 6.0);
    let size = vec2f(textureDimensions(tex_albedo, i32(copy)));
    let a = textureLoad(tex_albedo, clamp(vec2i(i.uv * size), vec2i(0), vec2i(size) - 1), i32(i.kind.x), i32(copy)).a;
    if (a < 0.5 - 0.022 * max(copy - 1.0, 0.0)) { discard; }
}

/// Something thin and green at `p`: a leaf, or a blade of grass. Light goes
/// round it and through it, and very little of it shines. `among`: how much of
/// the light it stands in has been through others.
fn green(p: vec3f, clip: vec4f, n: vec3f, geo_n: vec3f, base: vec3f, open: f32, thick: f32, among: f32) -> vec4f {
    let to = p - V.cam.xyz;
    let dist = length(to);
    let dir = to / dist;
    let depth = -dot(to, V.back.xyz);
    let z = zones_at(p);
    var hemi = mix(V.amb_down.rgb, V.amb_up.rgb, n.y * 0.5 + 0.5) * z.sky * open + z.fill;
    if (V.probe_o.w > 0.5) { hemi = towards(round_at(p, geo_n), n, 0.667) * mix(1.0, open, 0.6) + z.fill; }
    hemi = mix(hemi, dot(hemi, vec3f(0.33)) * vec3f(1.02, 1.12, 0.66), among);
    // What light there is in there has been from leaf to leaf.
    var ambient = base * hemi * 1.25;
    var direct = vec3f(0.0);
    let through = base * vec3f(1.12, 1.06, 0.62);
    if (V.sun_col.r > 0.0) {
        let l = V.sun_dir.xyz;
        // Asked a little way out, or each would stand in its own shadow.
        let sh = sun_shadow(p + l * thick, geo_n, depth, clip.xy) * cloud_shade(p);
        if (sh > 0.0) {
            let nl = dot(n, l);
            let on = saturate((nl + 0.35) / 1.35);
            let toward = max(dot(dir, l), 0.0);
            let h = max(dot(n, normalize(l - dir)), 0.0);
            direct += V.sun_col.rgb * sh * (base * on * 0.36 + through * (0.10 + 0.42 * pow(toward, 3.0)) * smoothstep(-0.9, 0.3, nl) + vec3f(0.018) * pow(h, 18.0) * on);
        }
    }
    for (var g = 0u; g < V.counts.y; g++) {
        let ga = V.gates[g];
        if (ga.sun_col.w > 0.0 && dot(p - ga.o.xyz, ga.u.xyz) > -ga.sun_col.w) {
            direct += base * ga.sun_col.rgb * gate_hit(ga, p, ga.sun_dir.xyz, 0.03) * (0.10 + 0.32 * max(dot(n, ga.sun_dir.xyz), 0.0));
        }
    }
    let cz = u32(clamp(log2(max(depth, 0.25) * 4.0) * 2.4, 0.0, f32(CZ - 1u)));
    let cx = u32(clamp(clip.x / V.screen.x * f32(CX), 0.0, f32(CX - 1u)));
    let cy = u32(clamp(clip.y / V.screen.y * f32(CY), 0.0, f32(CY - 1u)));
    let cell = clusters[V.counts.w + (cz * CY + cy) * CX + cx];
    for (var k = 0u; k < (cell & 0xffu); k++) {
        let l = lights[V.counts.z + clusters[(cell >> 8u) + k]];
        let d = l.pos.xyz - p;
        let q = dot(d, d);
        let rad = l.pos.w;
        if (q > rad * rad) { continue; }
        let ld = d / sqrt(q);
        var att = sq(clamp(1.0 - sq(q / (rad * rad)), 0.0, 1.0)) / (q + 0.02 + 0.42 * exp(-q * 2.4) + l.gate.z);
        if (l.gate.w > 0.5) { att *= 0.45 + 0.55 * smoothstep(0.15, 0.85, abs(ld.y)); }
        if (l.gate.x >= 0.0) {
            let ga = V.gates[u32(l.gate.x)];
            if (l.gate.y > 0.5) { att *= clamp(dot(-ld, ga.n.xyz) * 1.2, 0.0, 1.0); } else { att *= gate_hit(ga, p, ld, 0.02); }
        }
        if (att <= 0.0) { continue; }
        att *= point_shadow(l, p + ld * min(thick, sqrt(q) * 0.3), geo_n);
        let nl = dot(n, ld);
        direct += l.col.rgb * att * (base * saturate((nl + 0.35) / 1.35) + through * 0.22 * smoothstep(0.4, -0.6, nl));
        ambient += base * l.col.rgb * att * 0.045;
    }
    var lit = ambient + direct;
    if (V.pulse.w >= 0.0) {
        let b = V.pulse.w - distance(p, V.pulse.xyz);
        if (b > 0.0) { lit += V.pulse_c.rgb * (exp(-b * 1.5) * smoothstep(0.0, 0.12, b)) * 0.35; }
    }
    hazy = true;
    let w = ahead(dir);
    var behind = sky_soft(dir, w.cloud);
    if (dist > V.air.y * 0.04) { behind = sky(dir, w.cloud); }
    let a = air(dir, w, dist, behind);
    let share = dot(ambient, vec3f(0.33)) / max(dot(lit, vec3f(0.33)), 1e-5) * a.through;
    lit = lit * a.through + a.add + beams_calm(dir, w, dist, clip.xy, V.screen.z);
    return vec4f(sane(lit), clamp(share, 0.0, 1.0) * f32(dist < 120.0));
}

@fragment fn fs_leaf(i: LeafOut) -> @location(0) vec4f {
    // A little sharper than it should be, or it is all daubs from halfway off.
    let dx = dpdx(i.uv) * 0.6; let dy = dpdy(i.uv) * 0.6;
    let al = textureSampleGrad(tex_albedo, samp, i.uv, u32(i.kind.x), dx, dy);
    let su = textureSampleGrad(tex_surface, samp, i.uv, u32(i.kind.x), dx, dy);
    let sm = su.xy * 2.0 - 1.0;
    let geo_n = normalize(i.n);
    let n = normalize(geo_n + (i.side * sm.x + i.along * sm.y) * 0.8);
    let hue = textureSampleLevel(tex_noise, samp, (i.pos.xz + i.pos.y * vec2f(0.61, 0.37)) * 0.013, 0.0);
    // Pale on the sheet, so that one sheet does for every green.
    let base = al.rgb * i.tint.rgb * (1.55 + 0.7 * hue.r);
    return green(i.pos, i.clip, n, geo_n, base, i.tint.a * mix(0.55, 1.0, su.w), min(i.kind.y * 0.30, 0.45), 0.55);
}

/// Grass and flowers, which are shapes of their own and not cut out.
fn blade(i: VOut) -> vec4f {
    let n = normalize(i.normal);
    let hue = textureSampleLevel(tex_noise, samp, (i.pos.xz + i.pos.y * vec2f(0.61, 0.37)) * 0.013, 0.0);
    return green(i.pos, i.clip, n, n, i.color.rgb * (0.86 + 0.42 * hue.r), i.color.a, 0.02, 0.0);
}
@fragment fn fs_blade(i: VOut) -> @location(0) vec4f { return blade(i); }
@fragment fn fs_blade_clip(i: VOut) -> @location(0) vec4f {
    if (this_side(i.pos)) { discard; }
    return blade(i);
}
