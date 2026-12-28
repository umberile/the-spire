struct Zone {
    float4 c;
    float4 h;
    float4 p;
    float4 fill;
};

struct Gate {
    float4 r;
    float4 u;
    float4 n;
    float4 o;
    float4 sun_dir;
    float4 sun_col;
};

struct Pane {
    float4 o;
    float4 r;
    float4 u;
};

struct View {
    row_major float4x4 vp;
    float4 cam;
    float4 right;
    float4 up;
    float4 back;
    float4 clip_;
    float4 sun_dir;
    float4 sun_col;
    float4 zenith;
    float4 horizon;
    float4 glow;
    float4 ground;
    float4 cloud_lit;
    float4 cloud_dark;
    float4 amb_up;
    float4 amb_down;
    float4 mist;
    float4 air;
    row_major float4x4 casc[4];
    float4 splits;
    float4 texel;
    Zone zones[8];
    Gate gates[4];
    uint4 counts;
    float4 screen;
    row_major float4x4 prev;
    float4 prev_t;
    float4 probe_o;
    float4 probe_s;
    float4 probe_d;
    float4 probe_n;
    Pane panes[4];
    float4 pulse;
    float4 pulse_c;
    float4 heaven;
    float4 deep;
    float4 rings[4];
};

struct Light {
    float4 pos;
    float4 col;
    float4 gate;
};

struct Within {
    float3 white;
    float over;
};

struct Sea {
    float3 col;
    float far;
};

struct Round {
    float4 r;
    float4 g;
    float4 b;
};

struct Amb {
    float sky;
    int _pad1_0;
    int _pad1_1;
    int _pad1_2;
    float3 fill;
    int _end_pad_0;
};

struct Air {
    float through;
    int _pad1_0;
    int _pad1_1;
    int _pad1_2;
    float3 add;
    int _end_pad_0;
};

struct SOut {
    float4 clip_ : SV_Position;
    float2 ndc : LOC0;
};

struct GIn {
    float3 pos : LOC0;
};

struct GOut {
    float4 clip_ : SV_Position;
    float3 to : LOC0;
    float far : LOC1;
};

static const uint CX = 16u;
static const uint CY = 9u;
static const uint CZ = 24u;

cbuffer V : register(b0) { View V; }
ByteAddressBuffer lights : register(t1);
ByteAddressBuffer clusters : register(t2);
Texture2DArray<float> sun_map : register(t3);
TextureCubeArray<float> point_map : register(t4);
SamplerState nagaSamplerHeap[2048]: register(s0, space0);
SamplerComparisonState nagaComparisonSamplerHeap[2048]: register(s0, space1);
StructuredBuffer<uint> nagaGroup0SamplerIndexArray : register(t0, space255);
static const SamplerComparisonState samp_cmp = nagaComparisonSamplerHeap[nagaGroup0SamplerIndexArray[5]];
static const SamplerState samp = nagaSamplerHeap[nagaGroup0SamplerIndexArray[6]];
Texture2DArray<float4> tex_albedo : register(t7);
Texture2DArray<float4> tex_surface : register(t8);
Texture2D<float4> tex_noise : register(t9);
Texture2D<float4> tex_glyph : register(t10);
static const SamplerState samp_clamp = nagaSamplerHeap[nagaGroup0SamplerIndexArray[11]];
Texture3D<float4> probe_r : register(t12);
Texture3D<float4> probe_g : register(t13);
Texture3D<float4> probe_b : register(t14);
Texture2D<float4> last_color : register(t15);
Texture2D<float4> last_depth : register(t16);
static bool hazy = false;

struct VertexOutput_vs_sky {
    float2 ndc : LOC0;
    float4 clip_ : SV_Position;
};

struct FragmentInput_fs_sky {
    float2 ndc_1 : LOC0;
    float4 clip_1 : SV_Position;
};

struct VertexOutput_vs_gate {
    float3 to : LOC0;
    float far_1 : LOC1;
    float4 clip_2 : SV_Position;
};

struct VertexOutput_vs_brink {
    float3 to_1 : LOC0;
    float far_2 : LOC1;
    float4 clip_3 : SV_Position;
};

struct FragmentInput_fs_gate {
    float3 to_2 : LOC0;
    float far_3 : LOC1;
    float4 clip_4 : SV_Position;
};

struct FragmentInput_fs_brink {
    float3 to_3 : LOC0;
    float far_4 : LOC1;
    float4 clip_5 : SV_Position;
};

float sq(float x)
{
    return (x * x);
}

float ign(float2 p)
{
    return frac((52.982918 * frac(dot(p, float2(0.06711056, 0.00583715)))));
}

float hash21_(float2 p_1)
{
    return frac((sin(dot(p_1, float2(127.1, 311.7))) * 43758.547));
}

float net_of_light(float2 p_2, float blur)
{
    float t_2 = V.cam.w;
    float4 _e17 = tex_noise.SampleLevel(samp, ((p_2 * 0.017) + float2((t_2 * 0.0031), (-(t_2) * 0.0023))), blur);
    float2 w = (_e17.yz - (0.5).xx);
    float4 _e35 = tex_noise.SampleLevel(samp, (((p_2 * 0.034) + (w * 0.1)) + float2((t_2 * 0.006), (t_2 * 0.0021))), blur);
    float a_2 = _e35.z;
    float4 _e55 = tex_noise.SampleLevel(samp, ((((p_2.yx * 0.029) - (w * 0.09)) + float2((-(t_2) * 0.0043), (t_2 * 0.0051))) + (0.37).xx), blur);
    float b = _e55.z;
    float k_6 = saturate((1.0 - (abs((a_2 - b)) * (9.0 - blur))));
    return ((k_6 * k_6) * k_6);
}

float rung(float2 p_3)
{
    float s = 0.0;
    int i_4 = int(0);

    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            int _e48 = i_4;
            i_4 = asint(asuint(_e48) + asuint(int(1)));
        }
        loop_init = false;
        int _e5 = i_4;
        if ((_e5 < int(4))) {
        } else {
            break;
        }
        {
            int _e10 = i_4;
            float4 r_1 = V.rings[_e10];
            if ((r_1.w <= 0.0)) {
                continue;
            }
            float d_13 = distance(p_3, r_1.xy);
            float front = (r_1.z * 11.0);
            float b_1 = (front - d_13);
            float _e22 = s;
            s = (_e22 + ((((sin((b_1 * 1.25)) * exp((-(abs((b_1 - 5.0))) * 0.14))) * smoothstep(-2.0, 1.5, b_1)) * r_1.w) * exp((-(r_1.z) * 0.16))));
        }
    }
    float _e50 = s;
    return _e50;
}

float3 overhead(float3 p_4, float3 dir, float dist)
{
    float3 c = (float3)0;

    float2 q_1 = p_4.xz;
    float t_3 = V.cam.w;
    float far_5 = smoothstep(20.0, 160.0, dist);
    float4 _e23 = tex_noise.SampleLevel(samp, ((q_1 * 0.011) + float2((t_3 * 0.0016), (t_3 * 0.0009))), 1.0);
    float4 _e39 = tex_noise.SampleLevel(samp, (((q_1 + float2(0.9, 0.0)) * 0.011) + float2((t_3 * 0.0016), (t_3 * 0.0009))), 1.0);
    float4 _e55 = tex_noise.SampleLevel(samp, (((q_1 + float2(0.0, 0.9)) * 0.011) + float2((t_3 * 0.0016), (t_3 * 0.0009))), 1.0);
    float3 h = float3(_e23.z, _e39.z, _e55.z);
    const float _e58 = rung(q_1);
    const float _e62 = rung((q_1 + float2(0.9, 0.0)));
    const float _e66 = rung((q_1 + float2(0.0, 0.9)));
    float3 rr = float3(_e58, _e62, _e66);
    float2 tilt = (((h.yz - (h.x).xx) * 5.0) + ((rr.yz - (rr.x).xx) * 0.55));
    float3 n_4 = normalize(float3(-(tilt.x), 1.0, -(tilt.y)));
    float up = saturate(dot(dir, n_4));
    float window = smoothstep(0.42, 0.86, up);
    const float _e99 = net_of_light(((q_1 * 0.42) + (tilt * 3.0)), 0.0);
    float threads = ((_e99 * (1.0 - (0.65 * far_5))) + (0.22 * far_5));
    const float _e117 = net_of_light((((q_1 * 1.3) + (tilt * 5.0)) + (40.0).xx), 0.0);
    float fine = (_e117 * smoothstep(80.0, 20.0, dist));
    float4 _e132 = V.sun_dir;
    float sun = max(dot(normalize((dir + (float3(tilt.x, 0.0, tilt.y) * 0.8))), _e132.xyz), 0.0);
    c = lerp(float3(0.1, 0.215, 0.235), float3(0.3, 0.53, 0.55), window);
    float3 _e147 = c;
    c = (_e147 + (float3(0.62, 0.92, 0.94) * ((threads * (0.25 + (0.55 * window))) + (fine * 0.16))));
    float3 _e162 = c;
    c = (_e162 + (float3(1.0, 1.0, 0.92) * ((pow(sun, 260.0) * 3.0) + (pow(sun, 26.0) * 0.42))));
    float3 _e178 = c;
    c = (_e178 + ((float3(0.62, 0.92, 0.94) * max(rr.x, 0.0)) * 0.55));
    float3 _e190 = c;
    return _e190;
}

float2 chop(float2 p_5, float f, float pace, float dist_1)
{
    float _e11 = V.cam.w;
    float2 q_2 = ((p_5 * f) + ((float2(0.0042, -0.0031) * _e11) * pace));
    float lod = clamp((log2(max((dist_1 * f), 0.25)) - 1.0), 0.0, 6.0);
    float4 _e27 = tex_noise.SampleLevel(samp, q_2, lod);
    float h_1 = _e27.z;
    float4 _e34 = tex_noise.SampleLevel(samp, (q_2 + float2(0.012, 0.0)), lod);
    float4 _e42 = tex_noise.SampleLevel(samp, (q_2 + float2(0.0, 0.012)), lod);
    return float2((_e34.z - h_1), (_e42.z - h_1));
}

Within ConstructWithin(float3 arg0, float arg1) {
    Within ret = (Within)0;
    ret.white = arg0;
    ret.over = arg1;
    return ret;
}

Within within(float3 d)
{
    float n = 0.0;
    int k = int(0);

    float up_1 = smoothstep(0.0, 0.4, d.y);
    float _e16 = V.cam.y;
    float _e20 = V.heaven.y;
    float over = smoothstep((-1.0 - (15.0 * up_1)), (7.0 - (8.0 * up_1)), (_e16 - _e20));
    if ((over >= 1.0)) {
        const Within within_1 = ConstructWithin((0.0).xxx, 1.0);
        return within_1;
    }
    float3 w_1 = (d * d);
    uint2 loop_bound_1 = uint2(4294967295u, 4294967295u);
    bool loop_init_1 = true;
    while(true) {
        if (all(loop_bound_1 == uint2(0u, 0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
        if (!loop_init_1) {
            int _e93 = k;
            k = asint(asuint(_e93) + asuint(int(1)));
        }
        loop_init_1 = false;
        int _e34 = k;
        if ((_e34 < int(2))) {
        } else {
            break;
        }
        {
            float4 _e39 = V.cam;
            int _e44 = k;
            float _e51 = V.cam.w;
            int _e61 = k;
            float3 q_3 = (((_e39.xyz + (d * float2(11.0, 38.0)[min(uint(_e44), 1u)])) + float3((_e51 * 0.3), 0.0, 0.0)) * float2(0.013, 0.0061)[min(uint(_e61), 1u)]);
            float _e64 = n;
            float4 _e69 = tex_noise.SampleLevel(samp, q_3.zy, 0.0);
            float4 _e77 = tex_noise.SampleLevel(samp, q_3.xz, 0.0);
            float4 _e86 = tex_noise.SampleLevel(samp, q_3.xy, 0.0);
            n = (_e64 + (((_e69.x * w_1.x) + (_e77.x * w_1.y)) + (_e86.x * w_1.z)));
        }
    }
    float4 _e97 = V.sun_dir;
    float s_4 = max(dot(d, _e97.xyz), 0.0);
    float4 _e104 = V.mist;
    float _e106 = n;
    float4 _e114 = V.glow;
    float _e120 = n;
    const Within within_2 = ConstructWithin(((_e104.xyz * (0.62 + (0.38 * _e106))) + (_e114.xyz * ((0.34 * pow(s_4, 4.0)) * (0.55 + (0.45 * _e120))))), over);
    return within_2;
}

float3 sky_soft(float3 d_1)
{
    float3 c_1 = (float3)0;

    float up_2 = clamp(d_1.y, 0.0, 1.0);
    float4 _e7 = V.sun_dir;
    float s_5 = max(dot(d_1, _e7.xyz), 0.0);
    float4 _e14 = V.horizon;
    float4 _e18 = V.zenith;
    c_1 = lerp(_e14.xyz, _e18.xyz, pow(up_2, 0.42));
    float3 _e24 = c_1;
    float4 _e27 = V.cloud_dark;
    float _e34 = V.zenith.w;
    c_1 = lerp(_e24, (_e27.xyz * 1.3), ((_e34 * 0.7) * smoothstep(0.0, 0.3, up_2)));
    float3 _e42 = c_1;
    float4 _e45 = V.glow;
    c_1 = (_e42 + (_e45.xyz * (pow(s_5, 6.0) * 0.4)));
    float _e56 = V.heaven.x;
    if ((_e56 > 0.0)) {
        float4 _e61 = V.zenith;
        float _e70 = V.heaven.x;
        return (_e61.xyz + (float3(0.006, 0.007, 0.011) * _e70));
    }
    float _e76 = V.heaven.z;
    if ((_e76 > 0.5)) {
        const Within _e79 = within(d_1);
        float3 _e81 = c_1;
        float4 _e84 = V.ground;
        return lerp(_e79.white, lerp(_e81, _e84.xyz, smoothstep(0.05, -0.15, d_1.y)), _e79.over);
    }
    float3 _e93 = c_1;
    float4 _e96 = V.ground;
    return lerp(_e93, _e96.xyz, smoothstep(0.05, -0.15, d_1.y));
}

float3 open_water(float3 p_6, float3 dir_1, float dist_2)
{
    float3 r = (float3)0;

    float near = smoothstep(90.0, 8.0, dist_2);
    const float2 _e9 = chop(p_6.xz, 0.013, 1.0, dist_2);
    const float2 _e15 = chop(p_6.xz, 0.047, 2.2, dist_2);
    const float2 _e22 = chop(p_6.xz, 0.16, 4.5, dist_2);
    const float2 _e30 = chop(p_6.xz, 0.62, 7.0, dist_2);
    float2 tilt_1 = (((((_e9 * 0.55) + (_e15 * 0.3)) + ((_e22 * 0.16) * near)) + ((_e30 * 0.17) * smoothstep(14.0, 3.0, dist_2))) * 1.5);
    float3 n_5 = normalize(float3(-(tilt_1.x), 1.0, -(tilt_1.y)));
    float c_5 = saturate(-(dot(dir_1, n_5)));
    float f_2 = (0.03 + (0.97 * pow((1.0 - c_5), 5.0)));
    r = reflect(dir_1, n_5);
    float _e62 = r.y;
    r.y = (abs(_e62) + 0.02);
    float3 _e66 = r;
    float4 _e70 = V.sun_dir;
    float s_6 = max(dot(normalize(_e66), _e70.xyz), 0.0);
    float _e89 = V.amb_up.z;
    float3 deep = (lerp(float3(0.012, 0.055, 0.058), float3(0.03, 0.115, 0.105), pow(c_5, 1.5)) * clamp((_e89 / 0.3), 0.1, 1.0));
    float3 _e96 = r;
    const float3 _e98 = sky_soft(normalize(_e96));
    float4 _e102 = V.sun_col;
    return (lerp(deep, _e98, f_2) + (_e102.xyz * ((pow(s_6, 420.0) * 1.6) + (pow(s_6, 40.0) * 0.035))));
}

float dappled(float3 p_7)
{
    float _e4 = V.deep.y;
    if ((_e4 < 0.5)) {
        return 1.0;
    }
    float _e11 = V.deep.x;
    float up_3 = max((_e11 - p_7.y), 0.0);
    float4 _e19 = V.sun_dir;
    float _e24 = V.sun_dir.y;
    float2 q_4 = (p_7.xz + ((_e19.xz / (max(_e24, 0.2)).xx) * up_3));
    float4 _e33 = V.cam;
    float d_14 = distance(p_7, _e33.xyz);
    const float _e46 = net_of_light((q_4 * 0.95), clamp(log2((max(d_14, 1.0) * 0.07)), 0.0, 4.0));
    const float _e51 = rung(q_4);
    return lerp(((0.62 + (1.45 * _e46)) + (0.5 * _e51)), 1.0, (smoothstep(50.0, 130.0, d_14) * 0.7));
}

float cloud_density(float2 q)
{
    float _e4 = V.cam.w;
    float _e8 = V.glow.w;
    float t_4 = ((_e4 * _e8) * 0.0009);
    float4 _e21 = tex_noise.SampleLevel(samp, ((q * 0.021) + float2(t_4, (t_4 * 0.4))), 0.0);
    float a_3 = _e21.x;
    float4 _e37 = tex_noise.SampleLevel(samp, (((q * 0.067) + float2((t_4 * 1.8), -(t_4))) + ((a_3 * 0.11)).xx), 0.0);
    float b_2 = _e37.y;
    float4 _e55 = tex_noise.SampleLevel(samp, (((q * 0.19) + float2((-(t_4) * 1.4), (t_4 * 2.2))) + ((b_2 * 0.09)).xx), 0.0);
    float c_6 = _e55.z;
    float4 _e66 = tex_noise.SampleLevel(samp, ((q * 0.53) + ((b_2 * 0.05)).xx), 0.0);
    float d_15 = _e66.w;
    return ((((a_3 * 0.52) + (b_2 * 0.27)) + (c_6 * 0.14)) + (d_15 * 0.07));
}

float3 starlight(float3 d_2)
{
    float2 uv = (float2)0;
    float f_1 = (float)0;
    bool local_1 = (bool)0;
    float3 c_2 = (float3)0;
    int l = int(0);

    float3 a_4 = abs(d_2);
    uv = (d_2.xy / (a_4.z).xx);
    f_1 = (4.0 + float((d_2.z > 0.0)));
    if ((a_4.x >= a_4.y)) {
        local_1 = (a_4.x >= a_4.z);
    } else {
        local_1 = false;
    }
    bool _e23 = local_1;
    if (_e23) {
        uv = (d_2.yz / (a_4.x).xx);
        f_1 = float((d_2.x > 0.0));
    } else {
        if ((a_4.y >= a_4.z)) {
            uv = (d_2.xz / (a_4.y).xx);
            f_1 = (2.0 + float((d_2.y > 0.0)));
        }
    }
    float _e48 = V.right.w;
    float _e54 = V.screen.x;
    float px = ((_e48 * 2.0) / _e54);
    float3 pole = float3(0.36, 0.62, -0.7);
    float3 e1_ = normalize(cross(pole, float3(0.0, 1.0, 0.0)));
    float3 e2_ = cross(pole, e1_);
    float round_ = (atan2(dot(d_2, e1_), dot(d_2, e2_)) / 6.2831855);
    float off = dot(d_2, pole);
    float4 n1_ = tex_noise.SampleLevel(samp, float2((round_ * 3.0), (off * 0.45)), 0.0);
    float4 n2_ = tex_noise.SampleLevel(samp, float2((round_ * 9.0), ((off * 1.7) + 0.3)), 0.0);
    const float _e101 = sq(((off + ((n1_.x - 0.5) * 0.16)) * 4.2));
    float river = exp(-(_e101));
    const float _e116 = sq((off * 8.0));
    float dust = (smoothstep(0.42, 0.68, ((n2_.y * 0.6) + (n1_.z * 0.4))) * exp(-(_e116)));
    c_2 = (float3(0.0022, 0.003, 0.0062) + (((river * (0.35 + n2_.x)) * float3(0.03, 0.031, 0.044)) * (1.0 - (0.75 * dust))));
    float3 _e140 = c_2;
    const float _e152 = sq((max((n1_.y - 0.45), 0.0) * 3.0));
    c_2 = (_e140 + ((float3(0.018, 0.006, 0.014) * _e152) * river));
    uint2 loop_bound_2 = uint2(4294967295u, 4294967295u);
    bool loop_init_2 = true;
    while(true) {
        if (all(loop_bound_2 == uint2(0u, 0u))) { break; }
        loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
        if (!loop_init_2) {
            int _e287 = l;
            l = asint(asuint(_e287) + asuint(int(1)));
        }
        loop_init_2 = false;
        int _e158 = l;
        if ((_e158 < int(4))) {
        } else {
            break;
        }
        {
            int _e161 = l;
            float n_6 = (13.0 * pow(2.15, float(_e161)));
            float2 _e167 = uv;
            float2 q_5 = (_e167 * n_6);
            float2 i_11 = floor(q_5);
            float _e170 = f_1;
            int _e175 = l;
            const float _e181 = hash21_(((i_11 + ((_e170 * 71.3)).xx) + ((float(_e175) * 17.7)).xx));
            float h2_ = frac((_e181 * 57.31));
            float h3_ = frac((_e181 * 913.7));
            float r_2 = (length((((q_5 - i_11) - (0.15).xx) - (0.7 * float2(h2_, h3_)))) / n_6);
            int _e206 = l;
            float mag = (pow(frac((_e181 * 331.1)), (24.0 - (6.0 * river))) * (0.7 + ((river * float(_e206)) * 0.35)));
            float fine_1 = (0.00055 + (0.0008 * mag));
            float size = max((px * 0.62), fine_1);
            float _e224 = V.cam.w;
            float blink = (0.86 + (0.14 * sin(((_e224 * (0.7 + (2.0 * h2_))) + (h3_ * 6.28)))));
            float3 tone = lerp(float3(1.0, 0.74, 0.5), float3(0.66, 0.8, 1.0), smoothstep(0.1, 0.7, h3_));
            float3 _e250 = c_2;
            const float _e252 = sq((r_2 / size));
            const float _e259 = sq((fine_1 / size));
            int _e266 = l;
            c_2 = (_e250 + (((((tone * exp(-(_e252))) * mag) * blink) * _e259) * float4(7.0, 4.5, 3.0, 2.2)[min(uint(_e266), 3u)]));
            float3 _e270 = c_2;
            const float _e276 = sq(mag);
            int _e280 = l;
            c_2 = (_e270 + ((((tone * exp((-(r_2) / 0.004))) * _e276) * 0.05) * float((_e280 == int(0)))));
        }
    }
    float3 _e289 = c_2;
    return _e289;
}

float swell(float2 p_8)
{
    float _e4 = V.cam.w;
    float _e8 = V.glow.w;
    float t_5 = (_e4 * _e8);
    float4 _e20 = tex_noise.SampleLevel(samp, ((p_8 * 0.00052) + float2((t_5 * 6e-5), 0.0)), 2.0);
    float a_5 = _e20.x;
    float4 _e33 = tex_noise.SampleLevel(samp, ((p_8 * 0.0021) + float2((t_5 * 0.00018), (a_5 * 0.1))), 3.0);
    float b_3 = _e33.y;
    float4 _e47 = tex_noise.SampleLevel(samp, ((p_8 * 0.0083) + float2((-(t_5) * 0.0006), (b_3 * 0.1))), 4.0);
    float c_7 = _e47.z;
    return smoothstep(0.22, 0.8, (((a_5 * 0.46) + (b_3 * 0.4)) + (c_7 * 0.14)));
}

float tops(float2 p_9, float t, float amp)
{
    float _e6 = V.heaven.y;
    const float _e7 = swell(p_9);
    return (_e6 - (amp * lerp(0.45, (1.0 - _e7), exp((-(t) / 1100.0)))));
}

Sea ConstructSea(float3 arg0, float arg1) {
    Sea ret = (Sea)0;
    ret.col = arg0;
    ret.far = arg1;
    return ret;
}

Sea sea_of_cloud(float3 d_3)
{
    float t0_ = (float)0;
    float t1_ = (float)0;
    float got = 0.0;
    int k_1 = int(1);
    int k_2 = int(0);
    bool local_2 = (bool)0;
    float3 c_3 = (float3)0;

    float _e5 = V.heaven.y;
    float floor_y = (_e5 - 34.0);
    float _e10 = V.heaven.y;
    float _e14 = V.cam.y;
    float from0_ = max(((_e10 - _e14) / d_3.y), 0.0);
    float _e23 = V.cam.y;
    float to_4 = min(((floor_y - _e23) / d_3.y), (from0_ + 5000.0));
    t0_ = from0_;
    t1_ = from0_;
    uint2 loop_bound_3 = uint2(4294967295u, 4294967295u);
    bool loop_init_3 = true;
    while(true) {
        if (all(loop_bound_3 == uint2(0u, 0u))) { break; }
        loop_bound_3 -= uint2(loop_bound_3.y == 0u, 1u);
        if (!loop_init_3) {
            int _e65 = k_1;
            k_1 = asint(asuint(_e65) + asuint(int(1)));
        }
        loop_init_3 = false;
        int _e37 = k_1;
        if ((_e37 <= int(30))) {
        } else {
            break;
        }
        {
            int _e39 = k_1;
            float u = (float(_e39) / float(int(30)));
            t1_ = (from0_ + (((to_4 - from0_) * u) * lerp(u, 1.0, 0.35)));
            float4 _e52 = V.cam;
            float _e54 = t1_;
            float3 p_17 = (_e52.xyz + (d_3 * _e54));
            float _e59 = t1_;
            const float _e60 = tops(p_17.xz, _e59, 34.0);
            if ((p_17.y < _e60)) {
                got = 1.0;
                break;
            }
            float _e63 = t1_;
            t0_ = _e63;
        }
    }
    uint2 loop_bound_4 = uint2(4294967295u, 4294967295u);
    bool loop_init_4 = true;
    while(true) {
        if (all(loop_bound_4 == uint2(0u, 0u))) { break; }
        loop_bound_4 -= uint2(loop_bound_4.y == 0u, 1u);
        if (!loop_init_4) {
            int _e95 = k_2;
            k_2 = asint(asuint(_e95) + asuint(int(1)));
        }
        loop_init_4 = false;
        int _e69 = k_2;
        if ((_e69 < int(5))) {
            float _e74 = got;
            local_2 = (_e74 > 0.5);
        } else {
            local_2 = false;
        }
        bool _e78 = local_2;
        if (_e78) {
        } else {
            break;
        }
        {
            float _e79 = t0_;
            float _e80 = t1_;
            float m = ((_e79 + _e80) * 0.5);
            float4 _e86 = V.cam;
            float3 p_18 = (_e86.xyz + (d_3 * m));
            const float _e92 = tops(p_18.xz, m, 34.0);
            if ((p_18.y < _e92)) {
                t1_ = m;
            } else {
                t0_ = m;
            }
        }
    }
    float4 _e99 = V.cam;
    float _e101 = t1_;
    float3 p_19 = (_e99.xyz + (d_3 * _e101));
    const float _e105 = swell(p_19.xz);
    float _e106 = t1_;
    float e_1 = (5.0 + (_e106 * 0.012));
    const float _e115 = swell((p_19.xz + float2(e_1, 0.0)));
    const float _e121 = swell((p_19.xz + float2(0.0, e_1)));
    float2 g_1 = ((float2((_e115 - _e105), (_e121 - _e105)) * 34.0) / (e_1).xx);
    float3 nrm = normalize(float3(-(g_1.x), 0.55, -(g_1.y)));
    float4 _e142 = tex_noise.SampleLevel(samp, ((p_19.xz * 0.031) + (_e105).xx), 0.0);
    float fine_2 = (_e142.w - 0.5);
    float4 _e148 = V.sun_dir;
    float lit_ = (clamp((((dot(nrm, _e148.xyz) * 0.75) + 0.35) + (fine_2 * 0.22)), 0.0, 1.0) * smoothstep(-0.35, 0.65, _e105));
    float4 _e167 = V.sun_dir;
    float s_7 = max(dot(d_3, _e167.xyz), 0.0);
    float4 _e174 = V.cloud_dark;
    float4 _e178 = V.mist;
    float4 _e184 = V.cloud_lit;
    c_3 = lerp(lerp(_e174.xyz, _e178.xyz, 0.4), _e184.xyz, lit_);
    float3 _e188 = c_3;
    float4 _e191 = V.glow;
    c_3 = (_e188 + (((_e191.xyz * pow(s_7, 5.0)) * 0.5) * (0.3 + _e105)));
    float _e202 = t1_;
    float away = (1.0 - exp(-(pow((_e202 / 2600.0), 1.3))));
    float3 _e211 = c_3;
    float4 _e214 = V.horizon;
    float4 _e218 = V.glow;
    float _e227 = t1_;
    const Sea sea = ConstructSea(lerp(_e211, (_e214.xyz + ((_e218.xyz * pow(s_7, 4.0)) * 0.6)), away), _e227);
    return sea;
}

float3 sky_over(float3 d_4)
{
    bool local_3 = (bool)0;
    float3 c_4 = (float3)0;
    bool local_4 = (bool)0;
    float3 cc = (float3)0;
    bool local_5 = (bool)0;

    float y = d_4.y;
    float _e5 = V.heaven.x;
    if ((_e5 > 0.0)) {
        const float3 _e8 = starlight(d_4);
        float _e12 = V.heaven.x;
        float4 _e16 = V.horizon;
        float4 _e20 = V.zenith;
        return ((_e8 * _e12) + lerp(_e16.xyz, _e20.xyz, abs(y)));
    }
    float _e28 = V.heaven.z;
    if ((_e28 > 0.5)) {
        local_3 = (y < -0.002);
    } else {
        local_3 = false;
    }
    bool _e36 = local_3;
    if (_e36) {
        const Sea _e37 = sea_of_cloud(d_4);
        return _e37.col;
    }
    float up_4 = clamp(y, 0.0, 1.0);
    float4 _e44 = V.sun_dir;
    float s_8 = max(dot(d_4, _e44.xyz), 0.0);
    float4 _e51 = V.horizon;
    float4 _e55 = V.zenith;
    c_4 = lerp(_e51.xyz, _e55.xyz, pow(up_4, 0.42));
    float2 flat_d = normalize((float2(d_4.x, d_4.z) + (1e-5).xx));
    float _e71 = V.sun_dir.x;
    float _e75 = V.sun_dir.z;
    float2 flat_s = normalize((float2(_e71, _e75) + (1e-5).xx));
    float side = max(dot(flat_d, flat_s), 0.0);
    float _e87 = V.sun_dir.y;
    float band = exp((-(abs((y - (_e87 * 0.35)))) * 5.5));
    float3 _e96 = c_4;
    float4 _e99 = V.glow;
    c_4 = (_e96 + (_e99.xyz * ((((pow(side, 3.0) * band) * 0.75) + (pow(s_8, 6.0) * 0.3)) + (pow(s_8, 48.0) * 0.55))));
    float _e121 = V.zenith.w;
    if ((_e121 > 0.001)) {
        local_4 = (y > 0.0);
    } else {
        local_4 = false;
    }
    bool _e129 = local_4;
    if (_e129) {
        float2 q_6 = ((d_4.xz / ((y + 0.16)).xx) * 6.0);
        const float _e137 = cloud_density(q_6);
        float _e141 = V.zenith.w;
        float edge = (1.0 - _e141);
        float m_1 = smoothstep((edge - 0.1), (edge + 0.16), _e137);
        float2 toward = (flat_s * 1.1);
        const float _e152 = cloud_density((q_6 + toward));
        float lit_1 = clamp((0.5 + ((_e137 - _e152) * 4.5)), 0.0, 1.0);
        float warm = ((pow(s_8, 2.0) * 0.75) + ((0.25 * side) * (1.0 - up_4)));
        float4 _e173 = V.cloud_dark;
        float4 _e177 = V.cloud_lit;
        cc = lerp(_e173.xyz, _e177.xyz, clamp((lit_1 * (0.09 + warm)), 0.0, 1.0));
        float3 _e187 = cc;
        cc = (_e187 * (0.8 + (0.45 * (1.0 - smoothstep(edge, (edge + 0.35), _e137)))));
        float3 _e198 = c_4;
        float3 _e199 = cc;
        c_4 = lerp(_e198, _e199, ((m_1 * smoothstep(0.0, 0.16, y)) * 0.94));
    }
    float night = V.heaven.w;
    if ((night > 0.0)) {
        local_5 = (y > 0.0);
    } else {
        local_5 = false;
    }
    bool _e218 = local_5;
    if (_e218) {
        float clear = (smoothstep(0.02, 0.35, y) * (1.0 - (0.85 * pow(s_8, 60.0))));
        float3 _e229 = c_4;
        const float3 _e230 = starlight(d_4);
        c_4 = (_e229 + ((_e230 * night) * clear));
    }
    bool _e235 = hazy;
    if (_e235) {
    } else {
        if ((night < 0.5)) {
            float4 _e240 = V.sun_dir;
            float disc = smoothstep(0.99985, 0.99994, dot(d_4, _e240.xyz));
            float3 _e246 = c_4;
            float4 _e249 = V.sun_col;
            c_4 = (_e246 + (((_e249.xyz * disc) * 2.2) * smoothstep(-0.01, 0.02, y)));
        } else {
            if ((s_8 > 0.999)) {
                float4 _e263 = V.sun_dir;
                float3 e1_1 = normalize(cross(_e263.xyz, float3(0.0, 1.0, 0.0)));
                float4 _e274 = V.sun_dir;
                float2 q_7 = (float2(dot(d_4, e1_1), dot(d_4, cross(_e274.xyz, e1_1))) / (0.0215).xx);
                float r_3 = length(q_7);
                float4 _e291 = tex_noise.SampleLevel(samp, ((q_7 * 0.11) + (0.37).xx), 2.0);
                float seas = _e291.x;
                float full_1 = sqrt(max((1.0 - (r_3 * r_3)), 0.0));
                float lit_2 = smoothstep(-0.12, 0.3, dot(float3(q_7, full_1), float3(-0.6222441, -0.3010859, 0.7226061)));
                float3 face = ((float3(1.0, 0.95, 0.84) * (0.42 + (0.75 * smoothstep(0.34, 0.6, seas)))) * lit_2);
                float on = smoothstep(1.0, 0.965, r_3);
                float3 _e324 = c_4;
                float3 _e327 = c_4;
                c_4 = lerp(_e324, ((face * 1.1) + (_e327 * 0.2)), ((on * smoothstep(-0.01, 0.02, y)) * smoothstep(0.5, 0.9, night)));
            }
        }
    }
    float _e343 = V.heaven.z;
    if ((_e343 > 0.5)) {
        float3 _e346 = c_4;
        return _e346;
    }
    float3 _e347 = c_4;
    float4 _e350 = V.ground;
    c_4 = lerp(_e347, _e350.xyz, smoothstep(0.0, -0.1, y));
    float3 _e356 = c_4;
    return _e356;
}

float3 sky(float3 d_5)
{
    float _e4 = V.heaven.z;
    if ((_e4 < 0.5)) {
        const float3 _e7 = sky_over(d_5);
        return _e7;
    }
    const Within _e8 = within(d_5);
    if ((_e8.over <= 0.0)) {
        return _e8.white;
    }
    const float3 _e14 = sky_over(d_5);
    return lerp(_e8.white, _e14, _e8.over);
}

float sun_shadow_tap(float3 p_10, int layer, int i_5)
{
    bool local_6 = (bool)0;
    bool local_7 = (bool)0;

    float4x4 _e6 = V.casc[i_5];
    float4 q_8 = mul(float4(p_10, 1.0), _e6);
    float2 uv_1 = ((q_8.xy * float2(0.5, -0.5)) + (0.5).xx);
    if (!(any((uv_1 < (0.0).xx)))) {
        local_6 = any((uv_1 > (1.0).xx));
    } else {
        local_6 = true;
    }
    bool _e30 = local_6;
    if (!(_e30)) {
        local_7 = (q_8.z > 1.0);
    } else {
        local_7 = true;
    }
    bool _e38 = local_7;
    if (_e38) {
        return 1.0;
    }
    float _e44 = sun_map.SampleCmpLevelZero(samp_cmp, float3(uv_1, asint(asuint(layer) + asuint(i_5))), q_8.z);
    return _e44;
}

int cascade_of(float depth)
{
    int i_6 = int(3);

    float _e6 = V.splits.x;
    if ((depth < _e6)) {
        i_6 = int(0);
    } else {
        float _e12 = V.splits.y;
        if ((depth < _e12)) {
            i_6 = int(1);
        } else {
            float _e18 = V.splits.z;
            if ((depth < _e18)) {
                i_6 = int(2);
            }
        }
    }
    int _e21 = i_6;
    return _e21;
}

int naga_f2i32(float value) {
    return int(clamp(value, -2147483600.0, 2147483500.0));
}

float sun_shadow(float3 p_11, float3 n_1, float depth_1, float2 frag)
{
    float s_1 = 0.0;
    int k_3 = int(0);

    float _e7 = V.sun_col.w;
    if ((_e7 < 0.0)) {
        return 1.0;
    }
    float _e14 = V.splits.w;
    if ((depth_1 > _e14)) {
        return 1.0;
    }
    const int _e17 = cascade_of(depth_1);
    float texel = V.texel[_e17];
    float4 _e24 = V.sun_dir;
    float slope = clamp((1.0 - dot(n_1, _e24.xyz)), 0.0, 1.0);
    float4x4 _e35 = V.casc[_e17];
    float4 q_9 = mul(float4((p_11 + ((n_1 * texel) * (1.0 + (2.2 * slope)))), 1.0), _e35);
    float2 uv_2 = ((q_9.xy * float2(0.5, -0.5)) + (0.5).xx);
    float _e57 = V.sun_col.w;
    int layer_1 = asint(asuint(naga_f2i32(_e57)) + asuint(_e17));
    const float _e60 = ign(frag);
    float a_6 = (_e60 * 6.2831);
    float2x2 rot = float2x2(float2(cos(a_6), sin(a_6)), float2(-(sin(a_6)), cos(a_6)));
    float _e83 = V.screen.w;
    float r_4 = ((1.35 + (0.35 * float((_e17 == int(0))))) / _e83);
    uint2 loop_bound_5 = uint2(4294967295u, 4294967295u);
    bool loop_init_5 = true;
    while(true) {
        if (all(loop_bound_5 == uint2(0u, 0u))) { break; }
        loop_bound_5 -= uint2(loop_bound_5.y == 0u, 1u);
        if (!loop_init_5) {
            int _e117 = k_3;
            k_3 = asint(asuint(_e117) + asuint(int(1)));
        }
        loop_init_5 = false;
        int _e87 = k_3;
        if ((_e87 < int(8))) {
        } else {
            break;
        }
        {
            int _e90 = k_3;
            float t_6 = ((float(_e90) + 0.5) / 8.0);
            int _e96 = k_3;
            float b_4 = (float(_e96) * 2.39996);
            float2 o_3 = (mul((float2(cos(b_4), sin(b_4)) * sqrt(t_6)), rot) * r_4);
            float _e107 = s_1;
            float _e114 = sun_map.SampleCmpLevelZero(samp_cmp, float3((uv_2 + o_3), layer_1), (q_9.z - 4e-5));
            s_1 = (_e107 + _e114);
        }
    }
    float _e119 = s_1;
    float _e125 = V.splits.w;
    float _e131 = V.splits.w;
    return lerp((_e119 / 8.0), 1.0, smoothstep((_e125 * 0.85), _e131, depth_1));
}

float cloud_shade(float3 p_12)
{
    float _e4 = V.zenith.w;
    if ((_e4 < 0.001)) {
        return 1.0;
    }
    float _e11 = V.cam.w;
    float _e15 = V.glow.w;
    float t_7 = ((_e11 * _e15) * 0.0022);
    float4 _e22 = V.sun_dir;
    float _e27 = V.sun_dir.y;
    float2 q_10 = (((p_12.xz - ((_e22.xz / (max(_e27, 0.15)).xx) * p_12.y)) * 0.0011) + float2(t_7, (t_7 * 0.3)));
    float4 _e44 = tex_noise.SampleLevel(samp, q_10, 0.0);
    float n_7 = _e44.x;
    float _e52 = V.zenith.w;
    return lerp(1.0, smoothstep(0.3, 0.58, n_7), clamp((_e52 * 0.8), 0.0, 0.75));
}

Round ConstructRound(float4 arg0, float4 arg1, float4 arg2) {
    Round ret = (Round)0;
    ret.r = arg0;
    ret.g = arg1;
    ret.b = arg2;
    return ret;
}

Round round_at(float3 p_13, float3 n_2)
{
    float _e5 = V.probe_d.w;
    float4 _e12 = V.probe_o;
    float4 _e17 = V.probe_s;
    float4 _e24 = V.probe_d;
    float3 q_11 = clamp((((p_13 + ((n_2 * _e5) * 0.35)) - _e12.xyz) * _e17.xyz), (0.0).xxx, (_e24.xyz - (1.0).xxx));
    float _e36 = V.probe_s.w;
    float4 _e43 = V.probe_n;
    float3 at = (((q_11 + (0.5).xxx) + float3(0.0, 0.0, _e36)) / _e43.xyz);
    float4 _e49 = probe_r.SampleLevel(samp_clamp, at, 0.0);
    float4 _e53 = probe_g.SampleLevel(samp_clamp, at, 0.0);
    float4 _e57 = probe_b.SampleLevel(samp_clamp, at, 0.0);
    const Round round_1 = ConstructRound(_e49, _e53, _e57);
    return round_1;
}

float3 towards(Round s_2, float3 n_3, float k_4)
{
    float4 l_1 = float4(1.0, (n_3 * k_4));
    return max(float3(dot(s_2.r, l_1), dot(s_2.g, l_1), dot(s_2.b, l_1)), (0.0).xxx);
}

Amb ConstructAmb(float arg0, float3 arg1) {
    Amb ret = (Amb)0;
    ret.sky = arg0;
    ret.fill = arg1;
    return ret;
}

Amb zones_at(float3 p_14)
{
    Amb a = ConstructAmb(1.0, (0.0).xxx);
    uint i_7 = 0u;

    uint2 loop_bound_6 = uint2(4294967295u, 4294967295u);
    bool loop_init_6 = true;
    while(true) {
        if (all(loop_bound_6 == uint2(0u, 0u))) { break; }
        loop_bound_6 -= uint2(loop_bound_6.y == 0u, 1u);
        if (!loop_init_6) {
            uint _e72 = i_7;
            i_7 = (_e72 + 1u);
        }
        loop_init_6 = false;
        uint _e8 = i_7;
        uint _e12 = V.counts.x;
        if ((_e8 < _e12)) {
        } else {
            break;
        }
        {
            uint _e16 = i_7;
            Zone z = V.zones[_e16];
            float3 d_16 = (p_14 - z.c.xyz);
            float3 l_2 = float3(((d_16.x * z.p.z) - (d_16.z * z.p.y)), d_16.y, ((d_16.x * z.p.y) + (d_16.z * z.p.z)));
            float3 e_2 = (z.h.xyz - abs(l_2));
            float m_2 = smoothstep(-(z.h.w), (z.h.w * 0.2), min(e_2.x, min(e_2.y, e_2.z)));
            float _e61 = a.sky;
            a.sky = lerp(_e61, z.p.x, m_2);
            float3 _e66 = a.fill;
            a.fill = (_e66 + (z.fill.xyz * m_2));
        }
    }
    Amb _e74 = a;
    const Amb amb = _e74;
    return amb;
}

float begins(float3 d_6)
{
    float4 _e3 = V.clip_;
    float k_7 = dot(_e3.xyz, d_6);
    if ((k_7 < 0.0001)) {
        return 0.0;
    }
    float4 _e11 = V.clip_;
    float4 _e15 = V.cam;
    float _e21 = V.clip_.w;
    return max((-((dot(_e11.xyz, _e15.xyz) + _e21)) / k_7), 0.0);
}

Air air(float3 pos, float3 d_7, float whole, float3 behind)
{
    float opt = (float)0;
    float3 mc = (float3)0;
    Air a_1 = (Air)0;

    const float _e4 = begins(d_7);
    float t0_1 = min(_e4, whole);
    float dist_6 = (whole - t0_1);
    float _e10 = V.cam.y;
    float _e17 = V.cloud_dark.w;
    float h0_ = ((_e10 + (d_7.y * t0_1)) - _e17);
    float _e22 = V.air.x;
    float k_8 = (1.0 / _e22);
    float e0_ = exp(-(clamp((h0_ * k_8), -4.0, 40.0)));
    float dy = (d_7.y * k_8);
    opt = dist_6;
    if ((abs(dy) > 1e-5)) {
        opt = ((1.0 - exp(-(clamp((dy * dist_6), -30.0, 60.0)))) / dy);
    }
    float _e49 = V.mist.w;
    float _e51 = opt;
    float tm = exp(-(clamp(((_e49 * e0_) * _e51), 0.0, 30.0)));
    float _e61 = V.air.y;
    float _e66 = V.air.z;
    float ta = exp(-(pow((dist_6 / _e61), _e66)));
    float4 _e72 = V.sun_dir;
    float s_9 = max(dot(d_7, _e72.xyz), 0.0);
    float4 _e79 = V.mist;
    float4 _e83 = V.glow;
    mc = (_e79.xyz + ((_e83.xyz * ((0.34 * pow(s_9, 4.0)) + (0.42 * pow(s_9, 24.0)))) * smoothstep(-0.12, 0.1, (d_7.y + 0.08))));
    float _e107 = V.heaven.z;
    if ((_e107 > 0.5)) {
        const Within _e110 = within(d_7);
        float3 _e112 = mc;
        mc = lerp(_e110.white, _e112, _e110.over);
    }
    a_1.through = (ta * tm);
    float3 _e123 = mc;
    a_1.add = (((behind * (1.0 - ta)) * tm) + (_e123 * (1.0 - tm)));
    Air _e128 = a_1;
    const Air air_1 = _e128;
    return air_1;
}

float3 beams_from(float3 d_8, float dist_3, float j, float steps)
{
    bool local_8 = (bool)0;
    bool local_9 = (bool)0;
    float s_3 = 0.0;
    int k_5 = int(0);

    float _e7 = V.sun_dir.w;
    if (!((_e7 <= 0.0))) {
        float _e16 = V.sun_col.w;
        local_8 = (_e16 < 0.0);
    } else {
        local_8 = true;
    }
    bool _e20 = local_8;
    if (!(_e20)) {
        local_9 = (steps < 1.0);
    } else {
        local_9 = true;
    }
    bool _e27 = local_9;
    if (_e27) {
        return (0.0).xxx;
    }
    int n_8 = naga_f2i32(steps);
    const float _e31 = begins(d_8);
    float _e36 = V.cloud_lit.w;
    float far_6 = min((dist_3 - _e31), _e36);
    if ((far_6 <= 0.0)) {
        return (0.0).xxx;
    }
    float4 _e46 = V.back;
    float fwd = max(-(dot(d_8, _e46.xyz)), 0.05);
    uint2 loop_bound_7 = uint2(4294967295u, 4294967295u);
    bool loop_init_7 = true;
    while(true) {
        if (all(loop_bound_7 == uint2(0u, 0u))) { break; }
        loop_bound_7 -= uint2(loop_bound_7.y == 0u, 1u);
        if (!loop_init_7) {
            int _e80 = k_5;
            k_5 = asint(asuint(_e80) + asuint(int(1)));
        }
        loop_init_7 = false;
        int _e54 = k_5;
        if ((_e54 < n_8)) {
        } else {
            break;
        }
        {
            int _e56 = k_5;
            float t_8 = (_e31 + ((far_6 * (float(_e56) + j)) / float(n_8)));
            float4 _e65 = V.cam;
            float3 p_20 = (_e65.xyz + (d_8 * t_8));
            const int _e70 = cascade_of((t_8 * fwd));
            float _e71 = s_3;
            float _e75 = V.sun_col.w;
            const float _e77 = sun_shadow_tap(p_20, naga_f2i32(_e75), _e70);
            s_3 = (_e71 + _e77);
        }
    }
    float4 _e84 = V.sun_dir;
    float c_8 = dot(d_8, _e84.xyz);
    float haze = ((((1.0 - (0.62 * 0.62)) / pow(((1.0 + (0.62 * 0.62)) - ((2.0 * 0.62) * c_8)), 1.5)) * 0.25) + 0.012);
    float phase = (haze / (1.0 + haze));
    float4 _e110 = V.sun_col;
    float _e112 = s_3;
    float _e120 = V.sun_dir.w;
    return (((_e110.xyz * (_e112 / float(n_8))) * (1.0 - exp((-(far_6) * _e120)))) * phase);
}

float3 beams(float3 d_9, float dist_4, float2 frag_1, float steps_1)
{
    const float _e7 = ign((frag_1 + (13.7).xx));
    const float3 _e8 = beams_from(d_9, dist_4, _e7, steps_1);
    return _e8;
}

float3 beams_calm(float3 d_10, float dist_5, float2 frag_2, float steps_2)
{
    float3 v_2 = (float3)0;

    float2 q_12 = floor((frag_2 * 0.5));
    float2 o_4 = (floor(frag_2) - (q_12 * 2.0));
    const float _e14 = ign((q_12 + (13.7).xx));
    const float3 _e23 = beams_from(d_10, dist_5, (((_e14 + o_4.x) + (o_4.y * 2.0)) * 0.25), steps_2);
    v_2 = _e23;
    float3 _e25 = v_2;
    float3 _e26 = v_2;
    float3 _e27 = ddx_fine(_e26);
    v_2 = (_e25 + (_e27 * (0.5 - o_4.x)));
    float3 _e33 = v_2;
    float3 _e34 = v_2;
    float3 _e35 = ddy_fine(_e34);
    v_2 = (_e33 + (_e35 * (0.5 - o_4.y)));
    float3 _e41 = v_2;
    return max(_e41, (0.0).xxx);
}

float gate_hit(Gate g, float3 p_15, float3 d_11, float soft)
{
    float t_1 = (float)0;
    bool local_10 = (bool)0;
    bool local_11 = (bool)0;
    float e = (float)0;
    bool local_12 = (bool)0;

    float dn = dot(d_11, g.n.xyz);
    float past = dot((g.o.xyz - p_15), g.n.xyz);
    t_1 = (past / ((abs(dn) < 1e-6) ? 1e-6 : dn));
    if ((past > 0.0)) {
        local_10 = (past < 0.03);
    } else {
        local_10 = false;
    }
    bool _e27 = local_10;
    if (_e27) {
        local_11 = (dn < 0.0);
    } else {
        local_11 = false;
    }
    bool _e33 = local_11;
    if (_e33) {
        t_1 = 0.0;
    } else {
        float _e35 = t_1;
        if ((_e35 <= 0.0)) {
            return 0.0;
        }
    }
    float _e39 = t_1;
    float3 q_13 = ((p_15 + (d_11 * _e39)) - g.o.xyz);
    float x_1 = abs(dot(q_13, g.r.xyz));
    float y_1 = dot(q_13, g.u.xyz);
    e = min((g.r.w - x_1), min(y_1, (g.u.w - y_1)));
    if ((g.n.w > 0.0)) {
        local_12 = (y_1 > g.n.w);
    } else {
        local_12 = false;
    }
    bool _e71 = local_12;
    if (_e71) {
        float _e72 = e;
        e = min(_e72, (g.o.w - length(float2(((x_1 + g.o.w) - g.r.w), (y_1 - g.n.w)))));
    }
    float _e89 = e;
    return smoothstep(-(soft), soft, _e89);
}

float way_out(float3 d_12)
{
    float far = 1000000000.0;
    uint i_8 = 0u;
    bool local_13 = (bool)0;
    bool local_14 = (bool)0;

    uint2 loop_bound_8 = uint2(4294967295u, 4294967295u);
    bool loop_init_8 = true;
    while(true) {
        if (all(loop_bound_8 == uint2(0u, 0u))) { break; }
        loop_bound_8 -= uint2(loop_bound_8.y == 0u, 1u);
        if (!loop_init_8) {
            uint _e54 = i_8;
            i_8 = (_e54 + 1u);
        }
        loop_init_8 = false;
        uint _e5 = i_8;
        uint _e9 = V.counts.y;
        if ((_e5 < _e9)) {
        } else {
            break;
        }
        {
            uint _e13 = i_8;
            Gate g_2 = V.gates[_e13];
            float4 _e18 = V.cam;
            float h_2 = dot((_e18.xyz - g_2.o.xyz), g_2.n.xyz);
            float t_9 = (h_2 / max(-(dot(d_12, g_2.n.xyz)), 1e-6));
            if ((h_2 > 0.0)) {
                float _e37 = far;
                local_13 = (t_9 < _e37);
            } else {
                local_13 = false;
            }
            bool _e40 = local_13;
            if (_e40) {
                float4 _e45 = V.cam;
                const float _e48 = gate_hit(g_2, _e45.xyz, d_12, 0.001);
                local_14 = (_e48 > 0.5);
            } else {
                local_14 = false;
            }
            bool _e52 = local_14;
            if (_e52) {
                far = t_9;
            }
        }
    }
    float _e56 = far;
    return _e56;
}

float2 full(uint i_9)
{
    return ((float2(float(((i_9 << 1u) & 2u)), float((i_9 & 2u))) * 2.0) - (1.0).xx);
}

GOut gate_at(float3 p_16)
{
    GOut o_2 = (GOut)0;

    float4 _e5 = V.cam;
    o_2.to = (p_16 - _e5.xyz);
    float4x4 _e11 = V.vp;
    float3 _e13 = o_2.to;
    o_2.clip_ = mul(float4(_e13, 1.0), _e11);
    float _e20 = o_2.clip_.w;
    o_2.far = _e20;
    GOut _e21 = o_2;
    const GOut gout = _e21;
    return gout;
}

bool hidden(GOut i_10)
{
    const float _e3 = way_out(normalize(i_10.to));
    return (_e3 < (length(i_10.to) - 0.02));
}

VertexOutput_vs_sky vs_sky(uint i : SV_VertexID)
{
    SOut o = (SOut)0;

    const float2 _e3 = full(i);
    o.ndc = _e3;
    float2 _e6 = o.ndc;
    o.clip_ = float4(_e6, 0.0, 1.0);
    SOut _e10 = o;
    const SOut sout = _e10;
    const VertexOutput_vs_sky sout_1 = { sout.ndc, sout.clip_ };
    return sout_1;
}

float4 fs_sky(FragmentInput_fs_sky fragmentinput_fs_sky) : SV_Target0
{
    SOut i_1 = { float4(fragmentinput_fs_sky.clip_1.xyz, 1.0 / fragmentinput_fs_sky.clip_1.w), fragmentinput_fs_sky.ndc_1 };
    bool local = (bool)0;

    float4 _e3 = V.right;
    float _e11 = V.right.w;
    float4 _e15 = V.up;
    float _e23 = V.up.w;
    float4 _e28 = V.back;
    float3 d_17 = normalize(((((_e3.xyz * i_1.ndc.x) * _e11) + ((_e15.xyz * i_1.ndc.y) * _e23)) - _e28.xyz));
    float _e35 = V.ground.w;
    if ((_e35 < 0.5)) {
        float4 _e40 = V.mist;
        return float4((_e40.xyz * 0.2), 0.0);
    }
    const float3 _e47 = sky(d_17);
    float _e51 = V.heaven.z;
    if ((_e51 > 0.5)) {
        local = (d_17.y < -0.002);
    } else {
        local = false;
    }
    bool _e60 = local;
    if (_e60) {
        return float4(_e47, 0.0);
    }
    float4 _e65 = V.cam;
    const Air _e67 = air(_e65.xyz, d_17, 1000000.0, _e47);
    float _e75 = V.screen.z;
    const float3 _e76 = beams_calm(d_17, 1000000.0, i_1.clip_.xy, _e75);
    return float4((_e67.add + _e76), 0.0);
}

VertexOutput_vs_gate vs_gate(GIn v)
{
    const GOut _e2 = gate_at(v.pos);
    const GOut gout_1 = _e2;
    const VertexOutput_vs_gate gout_1_ = { gout_1.to, gout_1.far, gout_1.clip_ };
    return gout_1_;
}

VertexOutput_vs_brink vs_brink(GIn v_1)
{
    GOut o_1 = (GOut)0;

    const GOut _e2 = gate_at(v_1.pos);
    o_1 = _e2;
    float _e8 = o_1.clip_.w;
    o_1.clip_.z = (_e8 * 0.5);
    GOut _e11 = o_1;
    const GOut gout_2 = _e11;
    const VertexOutput_vs_brink gout_2_ = { gout_2.to, gout_2.far, gout_2.clip_ };
    return gout_2_;
}

void fs_gate(FragmentInput_fs_gate fragmentinput_fs_gate)
{
    GOut i_2 = { float4(fragmentinput_fs_gate.clip_4.xyz, 1.0 / fragmentinput_fs_gate.clip_4.w), fragmentinput_fs_gate.to_2, fragmentinput_fs_gate.far_3 };
    const bool _e1 = hidden(i_2);
    if (_e1) {
        discard;
    } else {
        return;
    }
}

float fs_brink(FragmentInput_fs_brink fragmentinput_fs_brink) : SV_Depth
{
    GOut i_3 = { float4(fragmentinput_fs_brink.clip_5.xyz, 1.0 / fragmentinput_fs_brink.clip_5.w), fragmentinput_fs_brink.to_3, fragmentinput_fs_brink.far_4 };
    const bool _e1 = hidden(i_3);
    if (_e1) {
        discard;
    }
    float _e5 = V.back.w;
    return min((_e5 / max(i_3.far, 1e-6)), 1.0);
}

void fs_none()
{
    return;
}
