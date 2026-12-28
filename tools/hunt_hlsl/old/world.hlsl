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

struct VIn {
    float3 pos : LOC0;
    float4 normal : LOC1;
    float2 uv : LOC2;
    float4 color : LOC3;
    uint mat : LOC4;
    float4 m0_ : LOC5;
    float4 m1_ : LOC6;
    float4 m2_ : LOC7;
    float4 extra : LOC8;
};

struct VOut {
    precise float4 clip_ : SV_Position;
    centroid float3 pos : LOC0;
    centroid float3 normal : LOC1;
    centroid float2 uv : LOC2;
    centroid float4 color : LOC3;
    nointerpolation uint mat : LOC4;
    nointerpolation float4 burn : LOC5;
};

struct Deep {
    precise float4 clip_ : SV_Position;
    centroid float3 pos : LOC0;
};

struct Sprig {
    precise float4 clip_ : SV_Position;
    centroid float3 pos : LOC0;
    float2 uv : LOC1;
    nointerpolation uint mat : LOC2;
};

struct Kept {
    uint mask : SV_Coverage;
};

struct Surf {
    float3 base;
    int _pad1_0;
    float3 n;
    int _pad2_0;
    float3 v;
    float rough;
    float metal;
    int _end_pad_0;
    int _end_pad_1;
    int _end_pad_2;
};

struct Look {
    float4 al;
    float4 su;
};

struct Tex {
    float4 al;
    float4 su;
    float3 bend;
    int _end_pad_0;
};

struct Lie {
    float2 dx;
    float2 dy;
    float3 eye;
    int _pad3_0;
    float3 sun;
    float dist;
    bool known;
    int _end_pad_0;
    int _end_pad_1;
    int _end_pad_2;
};

struct Laid {
    Look t;
    float sunk;
    int _end_pad_0;
    int _end_pad_1;
    int _end_pad_2;
};

typedef float ret_Constructarray30_float_[30];
ret_Constructarray30_float_ Constructarray30_float_(float arg0, float arg1, float arg2, float arg3, float arg4, float arg5, float arg6, float arg7, float arg8, float arg9, float arg10, float arg11, float arg12, float arg13, float arg14, float arg15, float arg16, float arg17, float arg18, float arg19, float arg20, float arg21, float arg22, float arg23, float arg24, float arg25, float arg26, float arg27, float arg28, float arg29) {
    float ret[30] = { arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26, arg27, arg28, arg29 };
    return ret;
}

static const float SCALE[30] = Constructarray30_float_(3.2, 1.6, 1.52, 2.2, 2.11, 3.15, 3.5, 2.4, 2.0, 1.6, 0.8, 0.7, 0.42, 1.5, 2.8, 0.5, 0.9, 0.5, 3.2, 2.4, 1.5, 0.36, 1.0, 1.2, 0.9, 1.2, 2.4, 1.0, 1.0, 1.0);
static const float RELIEF[30] = Constructarray30_float_(0.02201, 0.00372, 0.03203, 0.03063, 0.033, 0.05816, 0.26258, 0.00992, 0.04983, 0.00143, 0.00055, 0.00192, 0.00241, 0.00414, 0.00772, 0.00062, 0.01539, 0.00027, 0.00502, 0.00068, 0.00169, 0.00081, 0.00365, 0.09741, 0.00284, 0.00653, 0.0042, 0.0196, 0.0, 0.0);
static const float METAL[30] = Constructarray30_float_(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.9, 1.0, 0.75, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0);
static const float STONE[30] = Constructarray30_float_(1.0, 0.9, 1.0, 0.25, 0.0, 0.0, 0.5, 0.0, 0.0, 0.35, 0.0, 0.0, 0.0, 0.2, 0.6, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.9, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
static const float GRAIN[30] = Constructarray30_float_(1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.55, 1.0, 1.0, 1.0, 1.0, 0.3, 0.3, 0.55, 0.15, 1.0, 0.06, 0.55, 0.15, 0.15, 0.15, 0.3, 1.0, 0.3, 0.06, 0.3, 0.06, 0.06, 1.0);
static const uint EARTH = 4u;
static const uint GRASS = 5u;
static const uint ROCK = 6u;
static const uint COBBLE = 3u;
static const uint GLASS = 25u;
static const uint GLOW = 28u;
static const uint GROUND = 29u;
static const uint CLOTH = 12u;
static const uint WAX = 17u;
static const uint PLASTER = 14u;
static const uint RUBBLE = 2u;
static const uint BARK = 8u;
static const uint BROCADE = 24u;
static const uint LEAVES = 27u;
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

struct VertexOutput_vs {
    centroid float3 pos_2 : LOC0;
    centroid float3 normal : LOC1;
    centroid float2 uv_8 : LOC2;
    centroid float4 color : LOC3;
    nointerpolation uint mat : LOC4;
    nointerpolation float4 burn : LOC5;
    precise float4 clip_ : SV_Position;
};

struct VertexOutput_vs_deep {
    centroid float3 pos_3 : LOC0;
    precise float4 clip_1 : SV_Position;
};

struct FragmentInput_fs_deep_clip {
    centroid float3 pos_4 : LOC0;
    precise float4 clip_2 : SV_Position;
};

struct VertexOutput_vs_sprig {
    centroid float3 pos_5 : LOC0;
    float2 uv_9 : LOC1;
    nointerpolation uint mat_1 : LOC2;
    precise float4 clip_3 : SV_Position;
};

struct FragmentInput_fs_sprig {
    centroid float3 pos_6 : LOC0;
    float2 uv_10 : LOC1;
    nointerpolation uint mat_2 : LOC2;
    precise float4 clip_4 : SV_Position;
};

struct FragmentInput_fs_sprig_clip {
    centroid float3 pos_7 : LOC0;
    float2 uv_11 : LOC1;
    nointerpolation uint mat_3 : LOC2;
    precise float4 clip_5 : SV_Position;
};

struct FragmentInput_fs {
    centroid float3 pos_8 : LOC0;
    centroid float3 normal_1 : LOC1;
    centroid float2 uv_12 : LOC2;
    centroid float4 color_1 : LOC3;
    nointerpolation uint mat_4 : LOC4;
    nointerpolation float4 burn_1 : LOC5;
    precise float4 clip_6 : SV_Position;
    bool front_3 : SV_IsFrontFace;
};

struct FragmentInput_fs_clip {
    centroid float3 pos_9 : LOC0;
    centroid float3 normal_2 : LOC1;
    centroid float2 uv_13 : LOC2;
    centroid float4 color_2 : LOC3;
    nointerpolation uint mat_5 : LOC4;
    nointerpolation float4 burn_2 : LOC5;
    precise float4 clip_7 : SV_Position;
    bool front_4 : SV_IsFrontFace;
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
    float t_5 = V.cam.w;
    float4 _e17 = tex_noise.SampleLevel(samp, ((p_2 * 0.017) + float2((t_5 * 0.0031), (-(t_5) * 0.0023))), blur);
    float2 w_4 = (_e17.yz - (0.5).xx);
    float4 _e35 = tex_noise.SampleLevel(samp, (((p_2 * 0.034) + (w_4 * 0.1)) + float2((t_5 * 0.006), (t_5 * 0.0021))), blur);
    float a_2 = _e35.z;
    float4 _e55 = tex_noise.SampleLevel(samp, ((((p_2.yx * 0.029) - (w_4 * 0.09)) + float2((-(t_5) * 0.0043), (t_5 * 0.0051))) + (0.37).xx), blur);
    float b = _e55.z;
    float k_9 = saturate((1.0 - (abs((a_2 - b)) * (9.0 - blur))));
    return ((k_9 * k_9) * k_9);
}

float rung(float2 p_3)
{
    float s = 0.0;
    int i_5 = int(0);

    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            int _e48 = i_5;
            i_5 = asint(asuint(_e48) + asuint(int(1)));
        }
        loop_init = false;
        int _e5 = i_5;
        if ((_e5 < int(4))) {
        } else {
            break;
        }
        {
            int _e10 = i_5;
            float4 r_4 = V.rings[_e10];
            if ((r_4.w <= 0.0)) {
                continue;
            }
            float d_13 = distance(p_3, r_4.xy);
            float front_5 = (r_4.z * 11.0);
            float b_1 = (front_5 - d_13);
            float _e22 = s;
            s = (_e22 + ((((sin((b_1 * 1.25)) * exp((-(abs((b_1 - 5.0))) * 0.14))) * smoothstep(-2.0, 1.5, b_1)) * r_4.w) * exp((-(r_4.z) * 0.16))));
        }
    }
    float _e50 = s;
    return _e50;
}

float3 overhead(float3 p_4, float3 dir, float dist)
{
    float3 c = (float3)0;

    float2 q_2 = p_4.xz;
    float t_6 = V.cam.w;
    float far_2 = smoothstep(20.0, 160.0, dist);
    float4 _e23 = tex_noise.SampleLevel(samp, ((q_2 * 0.011) + float2((t_6 * 0.0016), (t_6 * 0.0009))), 1.0);
    float4 _e39 = tex_noise.SampleLevel(samp, (((q_2 + float2(0.9, 0.0)) * 0.011) + float2((t_6 * 0.0016), (t_6 * 0.0009))), 1.0);
    float4 _e55 = tex_noise.SampleLevel(samp, (((q_2 + float2(0.0, 0.9)) * 0.011) + float2((t_6 * 0.0016), (t_6 * 0.0009))), 1.0);
    float3 h_1 = float3(_e23.z, _e39.z, _e55.z);
    const float _e58 = rung(q_2);
    const float _e62 = rung((q_2 + float2(0.9, 0.0)));
    const float _e66 = rung((q_2 + float2(0.0, 0.9)));
    float3 rr = float3(_e58, _e62, _e66);
    float2 tilt = (((h_1.yz - (h_1.x).xx) * 5.0) + ((rr.yz - (rr.x).xx) * 0.55));
    float3 n_7 = normalize(float3(-(tilt.x), 1.0, -(tilt.y)));
    float up_1 = saturate(dot(dir, n_7));
    float window = smoothstep(0.42, 0.86, up_1);
    const float _e99 = net_of_light(((q_2 * 0.42) + (tilt * 3.0)), 0.0);
    float threads = ((_e99 * (1.0 - (0.65 * far_2))) + (0.22 * far_2));
    const float _e117 = net_of_light((((q_2 * 1.3) + (tilt * 5.0)) + (40.0).xx), 0.0);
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
    float2 q_3 = ((p_5 * f) + ((float2(0.0042, -0.0031) * _e11) * pace));
    float lod = clamp((log2(max((dist_1 * f), 0.25)) - 1.0), 0.0, 6.0);
    float4 _e27 = tex_noise.SampleLevel(samp, q_3, lod);
    float h_2 = _e27.z;
    float4 _e34 = tex_noise.SampleLevel(samp, (q_3 + float2(0.012, 0.0)), lod);
    float4 _e42 = tex_noise.SampleLevel(samp, (q_3 + float2(0.0, 0.012)), lod);
    return float2((_e34.z - h_2), (_e42.z - h_2));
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

    float up_2 = smoothstep(0.0, 0.4, d.y);
    float _e16 = V.cam.y;
    float _e20 = V.heaven.y;
    float over = smoothstep((-1.0 - (15.0 * up_2)), (7.0 - (8.0 * up_2)), (_e16 - _e20));
    if ((over >= 1.0)) {
        const Within within_1 = ConstructWithin((0.0).xxx, 1.0);
        return within_1;
    }
    float3 w_5 = (d * d);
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
            float3 q_4 = (((_e39.xyz + (d * float2(11.0, 38.0)[min(uint(_e44), 1u)])) + float3((_e51 * 0.3), 0.0, 0.0)) * float2(0.013, 0.0061)[min(uint(_e61), 1u)]);
            float _e64 = n;
            float4 _e69 = tex_noise.SampleLevel(samp, q_4.zy, 0.0);
            float4 _e77 = tex_noise.SampleLevel(samp, q_4.xz, 0.0);
            float4 _e86 = tex_noise.SampleLevel(samp, q_4.xy, 0.0);
            n = (_e64 + (((_e69.x * w_5.x) + (_e77.x * w_5.y)) + (_e86.x * w_5.z)));
        }
    }
    float4 _e97 = V.sun_dir;
    float s_8 = max(dot(d, _e97.xyz), 0.0);
    float4 _e104 = V.mist;
    float _e106 = n;
    float4 _e114 = V.glow;
    float _e120 = n;
    const Within within_2 = ConstructWithin(((_e104.xyz * (0.62 + (0.38 * _e106))) + (_e114.xyz * ((0.34 * pow(s_8, 4.0)) * (0.55 + (0.45 * _e120))))), over);
    return within_2;
}

float3 sky_soft(float3 d_1)
{
    float3 c_1 = (float3)0;

    float up_3 = clamp(d_1.y, 0.0, 1.0);
    float4 _e7 = V.sun_dir;
    float s_9 = max(dot(d_1, _e7.xyz), 0.0);
    float4 _e14 = V.horizon;
    float4 _e18 = V.zenith;
    c_1 = lerp(_e14.xyz, _e18.xyz, pow(up_3, 0.42));
    float3 _e24 = c_1;
    float4 _e27 = V.cloud_dark;
    float _e34 = V.zenith.w;
    c_1 = lerp(_e24, (_e27.xyz * 1.3), ((_e34 * 0.7) * smoothstep(0.0, 0.3, up_3)));
    float3 _e42 = c_1;
    float4 _e45 = V.glow;
    c_1 = (_e42 + (_e45.xyz * (pow(s_9, 6.0) * 0.4)));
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

    float near_1 = smoothstep(90.0, 8.0, dist_2);
    const float2 _e9 = chop(p_6.xz, 0.013, 1.0, dist_2);
    const float2 _e15 = chop(p_6.xz, 0.047, 2.2, dist_2);
    const float2 _e22 = chop(p_6.xz, 0.16, 4.5, dist_2);
    const float2 _e30 = chop(p_6.xz, 0.62, 7.0, dist_2);
    float2 tilt_1 = (((((_e9 * 0.55) + (_e15 * 0.3)) + ((_e22 * 0.16) * near_1)) + ((_e30 * 0.17) * smoothstep(14.0, 3.0, dist_2))) * 1.5);
    float3 n_8 = normalize(float3(-(tilt_1.x), 1.0, -(tilt_1.y)));
    float c_7 = saturate(-(dot(dir_1, n_8)));
    float f_2 = (0.03 + (0.97 * pow((1.0 - c_7), 5.0)));
    r = reflect(dir_1, n_8);
    float _e62 = r.y;
    r.y = (abs(_e62) + 0.02);
    float3 _e66 = r;
    float4 _e70 = V.sun_dir;
    float s_10 = max(dot(normalize(_e66), _e70.xyz), 0.0);
    float _e89 = V.amb_up.z;
    float3 deep = (lerp(float3(0.012, 0.055, 0.058), float3(0.03, 0.115, 0.105), pow(c_7, 1.5)) * clamp((_e89 / 0.3), 0.1, 1.0));
    float3 _e96 = r;
    const float3 _e98 = sky_soft(normalize(_e96));
    float4 _e102 = V.sun_col;
    return (lerp(deep, _e98, f_2) + (_e102.xyz * ((pow(s_10, 420.0) * 1.6) + (pow(s_10, 40.0) * 0.035))));
}

float dappled(float3 p_7)
{
    float _e4 = V.deep.y;
    if ((_e4 < 0.5)) {
        return 1.0;
    }
    float _e11 = V.deep.x;
    float up_4 = max((_e11 - p_7.y), 0.0);
    float4 _e19 = V.sun_dir;
    float _e24 = V.sun_dir.y;
    float2 q_5 = (p_7.xz + ((_e19.xz / (max(_e24, 0.2)).xx) * up_4));
    float4 _e33 = V.cam;
    float d_14 = distance(p_7, _e33.xyz);
    const float _e46 = net_of_light((q_5 * 0.95), clamp(log2((max(d_14, 1.0) * 0.07)), 0.0, 4.0));
    const float _e51 = rung(q_5);
    return lerp(((0.62 + (1.45 * _e46)) + (0.5 * _e51)), 1.0, (smoothstep(50.0, 130.0, d_14) * 0.7));
}

float cloud_density(float2 q)
{
    float _e4 = V.cam.w;
    float _e8 = V.glow.w;
    float t_7 = ((_e4 * _e8) * 0.0009);
    float4 _e21 = tex_noise.SampleLevel(samp, ((q * 0.021) + float2(t_7, (t_7 * 0.4))), 0.0);
    float a_3 = _e21.x;
    float4 _e37 = tex_noise.SampleLevel(samp, (((q * 0.067) + float2((t_7 * 1.8), -(t_7))) + ((a_3 * 0.11)).xx), 0.0);
    float b_2 = _e37.y;
    float4 _e55 = tex_noise.SampleLevel(samp, (((q * 0.19) + float2((-(t_7) * 1.4), (t_7 * 2.2))) + ((b_2 * 0.09)).xx), 0.0);
    float c_8 = _e55.z;
    float4 _e66 = tex_noise.SampleLevel(samp, ((q * 0.53) + ((b_2 * 0.05)).xx), 0.0);
    float d_15 = _e66.w;
    return ((((a_3 * 0.52) + (b_2 * 0.27)) + (c_8 * 0.14)) + (d_15 * 0.07));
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
    float px_1 = ((_e48 * 2.0) / _e54);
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
            float n_9 = (13.0 * pow(2.15, float(_e161)));
            float2 _e167 = uv;
            float2 q_6 = (_e167 * n_9);
            float2 i_17 = floor(q_6);
            float _e170 = f_1;
            int _e175 = l;
            const float _e181 = hash21_(((i_17 + ((_e170 * 71.3)).xx) + ((float(_e175) * 17.7)).xx));
            float h2_ = frac((_e181 * 57.31));
            float h3_ = frac((_e181 * 913.7));
            float r_5 = (length((((q_6 - i_17) - (0.15).xx) - (0.7 * float2(h2_, h3_)))) / n_9);
            int _e206 = l;
            float mag = (pow(frac((_e181 * 331.1)), (24.0 - (6.0 * river))) * (0.7 + ((river * float(_e206)) * 0.35)));
            float fine_1 = (0.00055 + (0.0008 * mag));
            float size_1 = max((px_1 * 0.62), fine_1);
            float _e224 = V.cam.w;
            float blink = (0.86 + (0.14 * sin(((_e224 * (0.7 + (2.0 * h2_))) + (h3_ * 6.28)))));
            float3 tone_1 = lerp(float3(1.0, 0.74, 0.5), float3(0.66, 0.8, 1.0), smoothstep(0.1, 0.7, h3_));
            float3 _e250 = c_2;
            const float _e252 = sq((r_5 / size_1));
            const float _e259 = sq((fine_1 / size_1));
            int _e266 = l;
            c_2 = (_e250 + (((((tone_1 * exp(-(_e252))) * mag) * blink) * _e259) * float4(7.0, 4.5, 3.0, 2.2)[min(uint(_e266), 3u)]));
            float3 _e270 = c_2;
            const float _e276 = sq(mag);
            int _e280 = l;
            c_2 = (_e270 + ((((tone_1 * exp((-(r_5) / 0.004))) * _e276) * 0.05) * float((_e280 == int(0)))));
        }
    }
    float3 _e289 = c_2;
    return _e289;
}

float swell(float2 p_8)
{
    float _e4 = V.cam.w;
    float _e8 = V.glow.w;
    float t_8 = (_e4 * _e8);
    float4 _e20 = tex_noise.SampleLevel(samp, ((p_8 * 0.00052) + float2((t_8 * 6e-5), 0.0)), 2.0);
    float a_5 = _e20.x;
    float4 _e33 = tex_noise.SampleLevel(samp, ((p_8 * 0.0021) + float2((t_8 * 0.00018), (a_5 * 0.1))), 3.0);
    float b_3 = _e33.y;
    float4 _e47 = tex_noise.SampleLevel(samp, ((p_8 * 0.0083) + float2((-(t_8) * 0.0006), (b_3 * 0.1))), 4.0);
    float c_9 = _e47.z;
    return smoothstep(0.22, 0.8, (((a_5 * 0.46) + (b_3 * 0.4)) + (c_9 * 0.14)));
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
    float from0_1 = max(((_e10 - _e14) / d_3.y), 0.0);
    float _e23 = V.cam.y;
    float to = min(((floor_y - _e23) / d_3.y), (from0_1 + 5000.0));
    t0_ = from0_1;
    t1_ = from0_1;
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
            t1_ = (from0_1 + (((to - from0_1) * u) * lerp(u, 1.0, 0.35)));
            float4 _e52 = V.cam;
            float _e54 = t1_;
            float3 p_23 = (_e52.xyz + (d_3 * _e54));
            float _e59 = t1_;
            const float _e60 = tops(p_23.xz, _e59, 34.0);
            if ((p_23.y < _e60)) {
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
            float m_8 = ((_e79 + _e80) * 0.5);
            float4 _e86 = V.cam;
            float3 p_24 = (_e86.xyz + (d_3 * m_8));
            const float _e92 = tops(p_24.xz, m_8, 34.0);
            if ((p_24.y < _e92)) {
                t1_ = m_8;
            } else {
                t0_ = m_8;
            }
        }
    }
    float4 _e99 = V.cam;
    float _e101 = t1_;
    float3 p_25 = (_e99.xyz + (d_3 * _e101));
    const float _e105 = swell(p_25.xz);
    float _e106 = t1_;
    float e_2 = (5.0 + (_e106 * 0.012));
    const float _e115 = swell((p_25.xz + float2(e_2, 0.0)));
    const float _e121 = swell((p_25.xz + float2(0.0, e_2)));
    float2 g_4 = ((float2((_e115 - _e105), (_e121 - _e105)) * 34.0) / (e_2).xx);
    float3 nrm = normalize(float3(-(g_4.x), 0.55, -(g_4.y)));
    float4 _e142 = tex_noise.SampleLevel(samp, ((p_25.xz * 0.031) + (_e105).xx), 0.0);
    float fine_2 = (_e142.w - 0.5);
    float4 _e148 = V.sun_dir;
    float lit_1 = (clamp((((dot(nrm, _e148.xyz) * 0.75) + 0.35) + (fine_2 * 0.22)), 0.0, 1.0) * smoothstep(-0.35, 0.65, _e105));
    float4 _e167 = V.sun_dir;
    float s_11 = max(dot(d_3, _e167.xyz), 0.0);
    float4 _e174 = V.cloud_dark;
    float4 _e178 = V.mist;
    float4 _e184 = V.cloud_lit;
    c_3 = lerp(lerp(_e174.xyz, _e178.xyz, 0.4), _e184.xyz, lit_1);
    float3 _e188 = c_3;
    float4 _e191 = V.glow;
    c_3 = (_e188 + (((_e191.xyz * pow(s_11, 5.0)) * 0.5) * (0.3 + _e105)));
    float _e202 = t1_;
    float away = (1.0 - exp(-(pow((_e202 / 2600.0), 1.3))));
    float3 _e211 = c_3;
    float4 _e214 = V.horizon;
    float4 _e218 = V.glow;
    float _e227 = t1_;
    const Sea sea = ConstructSea(lerp(_e211, (_e214.xyz + ((_e218.xyz * pow(s_11, 4.0)) * 0.6)), away), _e227);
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
    float up_5 = clamp(y, 0.0, 1.0);
    float4 _e44 = V.sun_dir;
    float s_12 = max(dot(d_4, _e44.xyz), 0.0);
    float4 _e51 = V.horizon;
    float4 _e55 = V.zenith;
    c_4 = lerp(_e51.xyz, _e55.xyz, pow(up_5, 0.42));
    float2 flat_d = normalize((float2(d_4.x, d_4.z) + (1e-5).xx));
    float _e71 = V.sun_dir.x;
    float _e75 = V.sun_dir.z;
    float2 flat_s = normalize((float2(_e71, _e75) + (1e-5).xx));
    float side = max(dot(flat_d, flat_s), 0.0);
    float _e87 = V.sun_dir.y;
    float band = exp((-(abs((y - (_e87 * 0.35)))) * 5.5));
    float3 _e96 = c_4;
    float4 _e99 = V.glow;
    c_4 = (_e96 + (_e99.xyz * ((((pow(side, 3.0) * band) * 0.75) + (pow(s_12, 6.0) * 0.3)) + (pow(s_12, 48.0) * 0.55))));
    float _e121 = V.zenith.w;
    if ((_e121 > 0.001)) {
        local_4 = (y > 0.0);
    } else {
        local_4 = false;
    }
    bool _e129 = local_4;
    if (_e129) {
        float2 q_7 = ((d_4.xz / ((y + 0.16)).xx) * 6.0);
        const float _e137 = cloud_density(q_7);
        float _e141 = V.zenith.w;
        float edge = (1.0 - _e141);
        float m_9 = smoothstep((edge - 0.1), (edge + 0.16), _e137);
        float2 toward = (flat_s * 1.1);
        const float _e152 = cloud_density((q_7 + toward));
        float lit_2 = clamp((0.5 + ((_e137 - _e152) * 4.5)), 0.0, 1.0);
        float warm = ((pow(s_12, 2.0) * 0.75) + ((0.25 * side) * (1.0 - up_5)));
        float4 _e173 = V.cloud_dark;
        float4 _e177 = V.cloud_lit;
        cc = lerp(_e173.xyz, _e177.xyz, clamp((lit_2 * (0.09 + warm)), 0.0, 1.0));
        float3 _e187 = cc;
        cc = (_e187 * (0.8 + (0.45 * (1.0 - smoothstep(edge, (edge + 0.35), _e137)))));
        float3 _e198 = c_4;
        float3 _e199 = cc;
        c_4 = lerp(_e198, _e199, ((m_9 * smoothstep(0.0, 0.16, y)) * 0.94));
    }
    float night = V.heaven.w;
    if ((night > 0.0)) {
        local_5 = (y > 0.0);
    } else {
        local_5 = false;
    }
    bool _e218 = local_5;
    if (_e218) {
        float clear = (smoothstep(0.02, 0.35, y) * (1.0 - (0.85 * pow(s_12, 60.0))));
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
            if ((s_12 > 0.999)) {
                float4 _e263 = V.sun_dir;
                float3 e1_1 = normalize(cross(_e263.xyz, float3(0.0, 1.0, 0.0)));
                float4 _e274 = V.sun_dir;
                float2 q_8 = (float2(dot(d_4, e1_1), dot(d_4, cross(_e274.xyz, e1_1))) / (0.0215).xx);
                float r_6 = length(q_8);
                float4 _e291 = tex_noise.SampleLevel(samp, ((q_8 * 0.11) + (0.37).xx), 2.0);
                float seas = _e291.x;
                float full = sqrt(max((1.0 - (r_6 * r_6)), 0.0));
                float lit_3 = smoothstep(-0.12, 0.3, dot(float3(q_8, full), float3(-0.6222441, -0.3010859, 0.7226061)));
                float3 face = ((float3(1.0, 0.95, 0.84) * (0.42 + (0.75 * smoothstep(0.34, 0.6, seas)))) * lit_3);
                float on = smoothstep(1.0, 0.965, r_6);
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

float sun_shadow_tap(float3 p_10, int layer, int i_6)
{
    bool local_6 = (bool)0;
    bool local_7 = (bool)0;

    float4x4 _e6 = V.casc[i_6];
    float4 q_9 = mul(float4(p_10, 1.0), _e6);
    float2 uv_14 = ((q_9.xy * float2(0.5, -0.5)) + (0.5).xx);
    if (!(any((uv_14 < (0.0).xx)))) {
        local_6 = any((uv_14 > (1.0).xx));
    } else {
        local_6 = true;
    }
    bool _e30 = local_6;
    if (!(_e30)) {
        local_7 = (q_9.z > 1.0);
    } else {
        local_7 = true;
    }
    bool _e38 = local_7;
    if (_e38) {
        return 1.0;
    }
    float _e44 = sun_map.SampleCmpLevelZero(samp_cmp, float3(uv_14, asint(asuint(layer) + asuint(i_6))), q_9.z);
    return _e44;
}

int cascade_of(float depth)
{
    int i_7 = int(3);

    float _e6 = V.splits.x;
    if ((depth < _e6)) {
        i_7 = int(0);
    } else {
        float _e12 = V.splits.y;
        if ((depth < _e12)) {
            i_7 = int(1);
        } else {
            float _e18 = V.splits.z;
            if ((depth < _e18)) {
                i_7 = int(2);
            }
        }
    }
    int _e21 = i_7;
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
    float4 q_10 = mul(float4((p_11 + ((n_1 * texel) * (1.0 + (2.2 * slope)))), 1.0), _e35);
    float2 uv_15 = ((q_10.xy * float2(0.5, -0.5)) + (0.5).xx);
    float _e57 = V.sun_col.w;
    int layer_1 = asint(asuint(naga_f2i32(_e57)) + asuint(_e17));
    const float _e60 = ign(frag);
    float a_6 = (_e60 * 6.2831);
    float2x2 rot = float2x2(float2(cos(a_6), sin(a_6)), float2(-(sin(a_6)), cos(a_6)));
    float _e83 = V.screen.w;
    float r_7 = ((1.35 + (0.35 * float((_e17 == int(0))))) / _e83);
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
            float t_9 = ((float(_e90) + 0.5) / 8.0);
            int _e96 = k_3;
            float b_4 = (float(_e96) * 2.39996);
            float2 o_5 = (mul((float2(cos(b_4), sin(b_4)) * sqrt(t_9)), rot) * r_7);
            float _e107 = s_1;
            float _e114 = sun_map.SampleCmpLevelZero(samp_cmp, float3((uv_15 + o_5), layer_1), (q_10.z - 4e-5));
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
    float t_10 = ((_e11 * _e15) * 0.0022);
    float4 _e22 = V.sun_dir;
    float _e27 = V.sun_dir.y;
    float2 q_11 = (((p_12.xz - ((_e22.xz / (max(_e27, 0.15)).xx) * p_12.y)) * 0.0011) + float2(t_10, (t_10 * 0.3)));
    float4 _e44 = tex_noise.SampleLevel(samp, q_11, 0.0);
    float n_10 = _e44.x;
    float _e52 = V.zenith.w;
    return lerp(1.0, smoothstep(0.3, 0.58, n_10), clamp((_e52 * 0.8), 0.0, 0.75));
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
    float3 q_12 = clamp((((p_13 + ((n_2 * _e5) * 0.35)) - _e12.xyz) * _e17.xyz), (0.0).xxx, (_e24.xyz - (1.0).xxx));
    float _e36 = V.probe_s.w;
    float4 _e43 = V.probe_n;
    float3 at_4 = (((q_12 + (0.5).xxx) + float3(0.0, 0.0, _e36)) / _e43.xyz);
    float4 _e49 = probe_r.SampleLevel(samp_clamp, at_4, 0.0);
    float4 _e53 = probe_g.SampleLevel(samp_clamp, at_4, 0.0);
    float4 _e57 = probe_b.SampleLevel(samp_clamp, at_4, 0.0);
    const Round round_1 = ConstructRound(_e49, _e53, _e57);
    return round_1;
}

float3 towards(Round s_2, float3 n_3, float k_4)
{
    float4 l_6 = float4(1.0, (n_3 * k_4));
    return max(float3(dot(s_2.r, l_6), dot(s_2.g, l_6), dot(s_2.b, l_6)), (0.0).xxx);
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
    uint i_8 = 0u;

    uint2 loop_bound_6 = uint2(4294967295u, 4294967295u);
    bool loop_init_6 = true;
    while(true) {
        if (all(loop_bound_6 == uint2(0u, 0u))) { break; }
        loop_bound_6 -= uint2(loop_bound_6.y == 0u, 1u);
        if (!loop_init_6) {
            uint _e72 = i_8;
            i_8 = (_e72 + 1u);
        }
        loop_init_6 = false;
        uint _e8 = i_8;
        uint _e12 = V.counts.x;
        if ((_e8 < _e12)) {
        } else {
            break;
        }
        {
            uint _e16 = i_8;
            Zone z = V.zones[_e16];
            float3 d_16 = (p_14 - z.c.xyz);
            float3 l_7 = float3(((d_16.x * z.p.z) - (d_16.z * z.p.y)), d_16.y, ((d_16.x * z.p.y) + (d_16.z * z.p.z)));
            float3 e_3 = (z.h.xyz - abs(l_7));
            float m_10 = smoothstep(-(z.h.w), (z.h.w * 0.2), min(e_3.x, min(e_3.y, e_3.z)));
            float _e61 = a.sky;
            a.sky = lerp(_e61, z.p.x, m_10);
            float3 _e66 = a.fill;
            a.fill = (_e66 + (z.fill.xyz * m_10));
        }
    }
    Amb _e74 = a;
    const Amb amb = _e74;
    return amb;
}

float begins(float3 d_6)
{
    float4 _e3 = V.clip_;
    float k_10 = dot(_e3.xyz, d_6);
    if ((k_10 < 0.0001)) {
        return 0.0;
    }
    float4 _e11 = V.clip_;
    float4 _e15 = V.cam;
    float _e21 = V.clip_.w;
    return max((-((dot(_e11.xyz, _e15.xyz) + _e21)) / k_10), 0.0);
}

Air air(float3 pos, float3 d_7, float whole, float3 behind)
{
    float opt = (float)0;
    float3 mc = (float3)0;
    Air a_1 = (Air)0;

    const float _e4 = begins(d_7);
    float t0_1 = min(_e4, whole);
    float dist_7 = (whole - t0_1);
    float _e10 = V.cam.y;
    float _e17 = V.cloud_dark.w;
    float h0_ = ((_e10 + (d_7.y * t0_1)) - _e17);
    float _e22 = V.air.x;
    float k_11 = (1.0 / _e22);
    float e0_ = exp(-(clamp((h0_ * k_11), -4.0, 40.0)));
    float dy_5 = (d_7.y * k_11);
    opt = dist_7;
    if ((abs(dy_5) > 1e-5)) {
        opt = ((1.0 - exp(-(clamp((dy_5 * dist_7), -30.0, 60.0)))) / dy_5);
    }
    float _e49 = V.mist.w;
    float _e51 = opt;
    float tm = exp(-(clamp(((_e49 * e0_) * _e51), 0.0, 30.0)));
    float _e61 = V.air.y;
    float _e66 = V.air.z;
    float ta = exp(-(pow((dist_7 / _e61), _e66)));
    float4 _e72 = V.sun_dir;
    float s_13 = max(dot(d_7, _e72.xyz), 0.0);
    float4 _e79 = V.mist;
    float4 _e83 = V.glow;
    mc = (_e79.xyz + ((_e83.xyz * ((0.34 * pow(s_13, 4.0)) + (0.42 * pow(s_13, 24.0)))) * smoothstep(-0.12, 0.1, (d_7.y + 0.08))));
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
    int n_11 = naga_f2i32(steps);
    const float _e31 = begins(d_8);
    float _e36 = V.cloud_lit.w;
    float far_3 = min((dist_3 - _e31), _e36);
    if ((far_3 <= 0.0)) {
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
        if ((_e54 < n_11)) {
        } else {
            break;
        }
        {
            int _e56 = k_5;
            float t_11 = (_e31 + ((far_3 * (float(_e56) + j)) / float(n_11)));
            float4 _e65 = V.cam;
            float3 p_26 = (_e65.xyz + (d_8 * t_11));
            const int _e70 = cascade_of((t_11 * fwd));
            float _e71 = s_3;
            float _e75 = V.sun_col.w;
            const float _e77 = sun_shadow_tap(p_26, naga_f2i32(_e75), _e70);
            s_3 = (_e71 + _e77);
        }
    }
    float4 _e84 = V.sun_dir;
    float c_10 = dot(d_8, _e84.xyz);
    float haze = ((((1.0 - (0.62 * 0.62)) / pow(((1.0 + (0.62 * 0.62)) - ((2.0 * 0.62) * c_10)), 1.5)) * 0.25) + 0.012);
    float phase = (haze / (1.0 + haze));
    float4 _e110 = V.sun_col;
    float _e112 = s_3;
    float _e120 = V.sun_dir.w;
    return (((_e110.xyz * (_e112 / float(n_11))) * (1.0 - exp((-(far_3) * _e120)))) * phase);
}

float3 beams(float3 d_9, float dist_4, float2 frag_1, float steps_1)
{
    const float _e7 = ign((frag_1 + (13.7).xx));
    const float3 _e8 = beams_from(d_9, dist_4, _e7, steps_1);
    return _e8;
}

float3 beams_calm(float3 d_10, float dist_5, float2 frag_2, float steps_2)
{
    float3 v_5 = (float3)0;

    float2 q_13 = floor((frag_2 * 0.5));
    float2 o_6 = (floor(frag_2) - (q_13 * 2.0));
    const float _e14 = ign((q_13 + (13.7).xx));
    const float3 _e23 = beams_from(d_10, dist_5, (((_e14 + o_6.x) + (o_6.y * 2.0)) * 0.25), steps_2);
    v_5 = _e23;
    float3 _e25 = v_5;
    float3 _e26 = v_5;
    float3 _e27 = ddx_fine(_e26);
    v_5 = (_e25 + (_e27 * (0.5 - o_6.x)));
    float3 _e33 = v_5;
    float3 _e34 = v_5;
    float3 _e35 = ddy_fine(_e34);
    v_5 = (_e33 + (_e35 * (0.5 - o_6.y)));
    float3 _e41 = v_5;
    return max(_e41, (0.0).xxx);
}

float gate_hit(Gate g, float3 p_15, float3 d_11, float soft)
{
    float t_1 = (float)0;
    bool local_10 = (bool)0;
    bool local_11 = (bool)0;
    float e_1 = (float)0;
    bool local_12 = (bool)0;

    float dn = dot(d_11, g.n.xyz);
    float past_1 = dot((g.o.xyz - p_15), g.n.xyz);
    t_1 = (past_1 / ((abs(dn) < 1e-6) ? 1e-6 : dn));
    if ((past_1 > 0.0)) {
        local_10 = (past_1 < 0.03);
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
    float3 q_14 = ((p_15 + (d_11 * _e39)) - g.o.xyz);
    float x_1 = abs(dot(q_14, g.r.xyz));
    float y_1 = dot(q_14, g.u.xyz);
    e_1 = min((g.r.w - x_1), min(y_1, (g.u.w - y_1)));
    if ((g.n.w > 0.0)) {
        local_12 = (y_1 > g.n.w);
    } else {
        local_12 = false;
    }
    bool _e71 = local_12;
    if (_e71) {
        float _e72 = e_1;
        e_1 = min(_e72, (g.o.w - length(float2(((x_1 + g.o.w) - g.r.w), (y_1 - g.n.w)))));
    }
    float _e89 = e_1;
    return smoothstep(-(soft), soft, _e89);
}

float way_out(float3 d_12)
{
    float far = 1000000000.0;
    uint i_9 = 0u;
    bool local_13 = (bool)0;
    bool local_14 = (bool)0;

    uint2 loop_bound_8 = uint2(4294967295u, 4294967295u);
    bool loop_init_8 = true;
    while(true) {
        if (all(loop_bound_8 == uint2(0u, 0u))) { break; }
        loop_bound_8 -= uint2(loop_bound_8.y == 0u, 1u);
        if (!loop_init_8) {
            uint _e54 = i_9;
            i_9 = (_e54 + 1u);
        }
        loop_init_8 = false;
        uint _e5 = i_9;
        uint _e9 = V.counts.y;
        if ((_e5 < _e9)) {
        } else {
            break;
        }
        {
            uint _e13 = i_9;
            Gate g_5 = V.gates[_e13];
            float4 _e18 = V.cam;
            float h_3 = dot((_e18.xyz - g_5.o.xyz), g_5.n.xyz);
            float t_12 = (h_3 / max(-(dot(d_12, g_5.n.xyz)), 1e-6));
            if ((h_3 > 0.0)) {
                float _e37 = far;
                local_13 = (t_12 < _e37);
            } else {
                local_13 = false;
            }
            bool _e40 = local_13;
            if (_e40) {
                float4 _e45 = V.cam;
                const float _e48 = gate_hit(g_5, _e45.xyz, d_12, 0.001);
                local_14 = (_e48 > 0.5);
            } else {
                local_14 = false;
            }
            bool _e52 = local_14;
            if (_e52) {
                far = t_12;
            }
        }
    }
    float _e56 = far;
    return _e56;
}

float3 place(VIn v_6)
{
    float4 p_16 = (float4)0;
    float3 w = (float3)0;

    p_16 = float4(v_6.pos, 1.0);
    float3 o_7 = float3(v_6.m0_.w, v_6.m1_.w, v_6.m2_.w);
    if ((v_6.extra.w > 0.0)) {
        float4 _e24 = V.cam;
        float k_12 = (1.0 - smoothstep((v_6.extra.w * 0.65), v_6.extra.w, distance(o_7, _e24.xyz)));
        p_16 = float4((v_6.pos * k_12), 1.0);
    }
    if (((v_6.mat & 4096u) != 0u)) {
        float _e40 = p_16.x;
        float back = (0.45 - _e40);
        float _e44 = p_16.z;
        float _e48 = V.cam.w;
        float _e52 = p_16.x;
        p_16.z = (_e44 + (((sin((((((_e48 * 7.0) + (_e52 * 4.2)) + (o_7.x * 0.9)) + (o_7.z * 1.3)) + (o_7.y * 3.0))) * back) * back) * 0.1));
    }
    float4 _e75 = p_16;
    float4 _e78 = p_16;
    float4 _e81 = p_16;
    w = float3(dot(v_6.m0_, _e75), dot(v_6.m1_, _e78), dot(v_6.m2_, _e81));
    if ((v_6.normal.w > 0.001)) {
        float t_13 = V.cam.w;
        float _e96 = V.glow.w;
        float g_6 = (_e96 * v_6.normal.w);
        float _e103 = w.x;
        float _e108 = w.z;
        float gust = (0.6 + (0.4 * sin((((t_13 * 0.7) + (_e103 * 0.05)) + (_e108 * 0.03)))));
        float _e118 = w.x;
        float _e123 = w.x;
        float _e128 = w.z;
        w.x = (_e118 + ((g_6 * gust) * (0.1 + (0.07 * sin((((t_13 * 2.3) + (_e123 * 0.6)) + (_e128 * 0.9)))))));
        float _e140 = w.z;
        float _e147 = w.x;
        float _e152 = w.z;
        w.z = (_e140 + (((g_6 * gust) * 0.06) * sin((((t_13 * 1.9) + (_e147 * 0.8)) - (_e152 * 0.5)))));
    }
    float3 _e159 = w;
    return _e159;
}

bool this_side(float3 p_17)
{
    float4 _e5 = V.clip_;
    float d_17 = dot(float4(p_17, 1.0), _e5);
    float _e7 = fwidth(d_17);
    return (d_17 < -(_e7));
}

uint naga_f2u32(float value) {
    return uint(clamp(value, 0.0, 4294967000.0));
}

uint covered(Sprig i_10)
{
    float2 dx_5 = ddx(i_10.uv);
    float2 dy_6 = ddy(i_10.uv);
    if (((i_10.mat & 255u) != LEAVES)) {
        return 15u;
    }
    float4 _e15 = tex_albedo.SampleGrad(samp, float3(i_10.uv, LEAVES), dx_5, dy_6);
    float a_7 = _e15.w;
    float small = log2(((max(length(dx_5), length(dy_6)) * 1024.0) + 1e-6));
    float edge_1 = (0.5 - (0.045 * clamp((small - 2.0), 0.0, 5.0)));
    float soft_1 = clamp(((max(length(dx_5), length(dy_6)) * 1024.0) * 0.08), 0.05, 0.5);
    uint n_12 = naga_f2u32(((clamp((((a_7 - edge_1) / soft_1) + 0.5), 0.0, 1.0) * 4.0) + 0.5));
    uint odd = ((naga_f2u32(i_10.clip_.x) + naga_f2u32(i_10.clip_.y)) & 1u);
    if ((n_12 == 0u)) {
        return 0u;
    }
    if ((n_12 == 1u)) {
        return ((odd == 1u) ? 4u : 8u);
    }
    if ((n_12 == 2u)) {
        return ((odd == 1u) ? 5u : 9u);
    }
    if ((n_12 == 3u)) {
        return ((odd == 1u) ? 7u : 11u);
    }
    return 15u;
}

float3 brdf(Surf s_4, float3 l_1, float3 rad)
{
    float nl = dot(s_4.n, l_1);
    if ((nl <= 0.0)) {
        return (0.0).xxx;
    }
    float3 h_4 = normalize((l_1 + s_4.v));
    float nv = max(dot(s_4.n, s_4.v), 0.001);
    float nh = max(dot(s_4.n, h_4), 0.0);
    float vh = max(dot(s_4.v, h_4), 0.0);
    float a_8 = max((s_4.rough * s_4.rough), 0.02);
    const float _e38 = sq((a_8 / (((nh * nh) * ((a_8 * a_8) - 1.0)) + 1.0)));
    float d_18 = (_e38 / 3.1415927);
    float k_13 = (a_8 * 0.5);
    float g_7 = (0.25 / (((nl * (1.0 - k_13)) + k_13) * ((nv * (1.0 - k_13)) + k_13)));
    float3 f0_ = lerp((0.035).xxx, s_4.base, s_4.metal);
    float3 f_3 = (f0_ + (((1.0).xxx - f0_) * pow(saturate((1.0 - vh)), 5.0)));
    float3 diff = ((s_4.base * (1.0 - s_4.metal)) / (3.1415927).xxx);
    return (((diff + (min((d_18 * g_7), 40.0) * f_3)) * rad) * nl);
}

float point_shadow(Light l_2, float3 p_18, float3 n_4)
{
    float s_5 = 0.0;
    int i_11 = int(0);

    if ((l_2.col.w < 0.0)) {
        return 1.0;
    }
    float3 v_8 = ((p_18 + (n_4 * 0.025)) - l_2.pos.xyz);
    float3 a_9 = abs(v_8);
    float z_1 = max(a_9.x, max(a_9.y, a_9.z));
    float far_4 = l_2.pos.w;
    float ref_d = ((far_4 / (far_4 - 0.03)) - ((far_4 * 0.03) / ((far_4 - 0.03) * max(((z_1 - 0.012) - (z_1 * 0.006)), 0.03))));
    float3 t_14 = normalize(cross(v_8, float3(0.31, 0.83, 0.46)));
    float3 b_5 = normalize(cross(v_8, t_14));
    float r_8 = (length(v_8) * 0.0065);
    uint2 loop_bound_9 = uint2(4294967295u, 4294967295u);
    bool loop_init_9 = true;
    while(true) {
        if (all(loop_bound_9 == uint2(0u, 0u))) { break; }
        loop_bound_9 -= uint2(loop_bound_9.y == 0u, 1u);
        if (!loop_init_9) {
            int _e85 = i_11;
            i_11 = asint(asuint(_e85) + asuint(int(1)));
        }
        loop_init_9 = false;
        int _e51 = i_11;
        if ((_e51 < int(4))) {
        } else {
            break;
        }
        {
            int _e54 = i_11;
            int _e60 = i_11;
            float2 o_8 = ((float2((float((_e54 & int(1))) - 0.5), (float((_e60 >> 1u)) - 0.5)) * 2.0) * r_8);
            float _e70 = s_5;
            float _e82 = point_map.SampleCmpLevelZero(samp_cmp, float4(((v_8 + (t_14 * o_8.x)) + (b_5 * o_8.y)), naga_f2i32(l_2.col.w)), ref_d);
            s_5 = (_e70 + _e82);
        }
    }
    float _e87 = s_5;
    return (_e87 * 0.25);
}

Look ConstructLook(float4 arg0, float4 arg1) {
    Look ret = (Look)0;
    ret.al = arg0;
    ret.su = arg1;
    return ret;
}

Look loose(float2 uv_1, uint m, float2 dx, float2 dy)
{
    Look o_3 = (Look)0;
    Look q_1 = (Look)0;

    float4 _e9 = tex_noise.SampleLevel(samp, (uv_1 * 0.117), 0.0);
    float l_8 = (_e9.x * 11.0);
    float k_14 = floor(l_8);
    float f_4 = (l_8 - k_14);
    float2 a_10 = (uv_1 + (sin((float2(3.1, 7.7) * k_14)) * 3.0));
    float2 b_6 = (uv_1 + (sin((float2(3.1, 7.7) * (k_14 + 1.0))) * 3.0));
    if ((f_4 < 0.68)) {
        float4 _e39 = tex_albedo.SampleGrad(samp, float3(a_10, m), dx, dy);
        o_3.al = _e39;
        float4 _e43 = tex_surface.SampleGrad(samp, float3(a_10, m), dx, dy);
        o_3.su = _e43;
        if ((f_4 < 0.32)) {
            Look _e46 = o_3;
            const Look look = _e46;
            return look;
        }
    }
    float4 _e51 = tex_albedo.SampleGrad(samp, float3(b_6, m), dx, dy);
    q_1.al = _e51;
    float4 _e55 = tex_surface.SampleGrad(samp, float3(b_6, m), dx, dy);
    q_1.su = _e55;
    if ((f_4 >= 0.68)) {
        Look _e58 = q_1;
        const Look look_1 = _e58;
        return look_1;
    }
    float _e61 = q_1.al.w;
    float _e64 = o_3.al.w;
    float w_6 = smoothstep(0.4, 0.6, (f_4 + ((_e61 - _e64) * 0.22)));
    float4 _e73 = o_3.al;
    float4 _e75 = q_1.al;
    float4 _e78 = o_3.su;
    float4 _e80 = q_1.su;
    const Look look_2 = ConstructLook(lerp(_e73, _e75, w_6), lerp(_e78, _e80, w_6));
    return look_2;
}

Look plain(float2 uv_2, uint m_1, float2 dx_1, float2 dy_1)
{
    float4 _e6 = tex_albedo.SampleGrad(samp, float3(uv_2, m_1), dx_1, dy_1);
    float4 _e9 = tex_surface.SampleGrad(samp, float3(uv_2, m_1), dx_1, dy_1);
    const Look look_3 = ConstructLook(_e6, _e9);
    return look_3;
}

Look pick(float2 uv_3, uint m_2, float2 dx_2, float2 dy_2)
{
    bool local_15 = (bool)0;
    bool local_16 = (bool)0;

    if (!((m_2 == ROCK))) {
        local_15 = (m_2 == PLASTER);
    } else {
        local_15 = true;
    }
    bool _e12 = local_15;
    if (!(_e12)) {
        local_16 = (m_2 == RUBBLE);
    } else {
        local_16 = true;
    }
    bool _e19 = local_16;
    if (_e19) {
        const Look _e20 = loose(uv_3, m_2, dx_2, dy_2);
        const Look look_4 = _e20;
        return look_4;
    }
    const Look _e21 = plain(uv_3, m_2, dx_2, dy_2);
    const Look look_5 = _e21;
    return look_5;
}

float3 stained(float3 p_19)
{
    uint i_12 = 0u;
    bool local_17 = (bool)0;

    float4 _e3 = V.sun_dir;
    float3 l_9 = _e3.xyz;
    uint2 loop_bound_10 = uint2(4294967295u, 4294967295u);
    bool loop_init_10 = true;
    while(true) {
        if (all(loop_bound_10 == uint2(0u, 0u))) { break; }
        loop_bound_10 -= uint2(loop_bound_10.y == 0u, 1u);
        if (!loop_init_10) {
            uint _e90 = i_12;
            i_12 = (_e90 + 1u);
        }
        loop_init_10 = false;
        uint _e7 = i_12;
        float _e11 = V.probe_n.w;
        if ((_e7 < naga_f2u32(_e11))) {
        } else {
            break;
        }
        {
            uint _e16 = i_12;
            Pane g_8 = V.panes[_e16];
            float3 n_13 = cross(g_8.r.xyz, g_8.u.xyz);
            float dn_1 = dot(l_9, n_13);
            if ((abs(dn_1) < 0.001)) {
                continue;
            }
            float t_15 = (dot((g_8.o.xyz - p_19), n_13) / dn_1);
            if ((t_15 <= 0.0)) {
                continue;
            }
            float3 q_15 = ((p_19 + (l_9 * t_15)) - g_8.o.xyz);
            float2 at_5 = float2(dot(q_15, g_8.r.xyz), dot(q_15, g_8.u.xyz));
            if (!((abs(at_5.x) > g_8.r.w))) {
                local_17 = (abs(at_5.y) > g_8.u.w);
            } else {
                local_17 = true;
            }
            bool _e61 = local_17;
            if (_e61) {
                continue;
            }
            float4 _e82 = tex_albedo.SampleLevel(samp, float3((float2(at_5.x, -(at_5.y)) / (1.2).xx), GLASS), clamp((log2((1.0 + (t_15 * 0.9))) + 1.0), 0.0, 6.0));
            float3 c_11 = _e82.xyz;
            return (pow(c_11, (1.25).xxx) * 1.5);
        }
    }
    return (1.0).xxx;
}

typedef float2 ret_Constructarray4_float2_[4];
ret_Constructarray4_float2_ Constructarray4_float2_(float2 arg0, float2 arg1, float2 arg2, float2 arg3) {
    float2 ret[4] = { arg0, arg1, arg2, arg3 };
    return ret;
}

int2 naga_f2i32(float2 value) {
    return int2(clamp(value, -2147483600.0, 2147483500.0));
}

float clear_of(float2 at, float2 size, float far_1, float j_1)
{
    float least = 1.0;
    int w_1 = int(0);
    float from0_ = (float)0;
    float fell = (float)0;
    int k_6 = (int)0;

    float2 ways[4] = Constructarray4_float2_(float2(1.0, 0.0), float2(-1.0, 0.0), float2(0.0, 1.0), float2(0.0, -1.0));
    int2 top = asint(asuint(naga_f2i32(size)) - asuint((int(1)).xx));
    uint2 loop_bound_11 = uint2(4294967295u, 4294967295u);
    bool loop_init_11 = true;
    while(true) {
        if (all(loop_bound_11 == uint2(0u, 0u))) { break; }
        loop_bound_11 -= uint2(loop_bound_11.y == 0u, 1u);
        if (!loop_init_11) {
            int _e84 = w_1;
            w_1 = asint(asuint(_e84) + asuint(int(1)));
        }
        loop_init_11 = false;
        int _e25 = w_1;
        if ((_e25 < int(4))) {
        } else {
            break;
        }
        {
            from0_ = far_1;
            fell = 0.0;
            k_6 = int(0);
            uint2 loop_bound_12 = uint2(4294967295u, 4294967295u);
            bool loop_init_12 = true;
            while(true) {
                if (all(loop_bound_12 == uint2(0u, 0u))) { break; }
                loop_bound_12 -= uint2(loop_bound_12.y == 0u, 1u);
                if (!loop_init_12) {
                    int _e81 = k_6;
                    k_6 = asint(asuint(_e81) + asuint(int(1)));
                }
                loop_init_12 = false;
                int _e33 = k_6;
                if ((_e33 < int(5))) {
                } else {
                    break;
                }
                {
                    int _e36 = k_6;
                    float r_9 = (((float(_e36) + 0.4) + (0.6 * j_1)) / 5.0);
                    int _e46 = w_1;
                    int2 q_16 = clamp(naga_f2i32(((at * size) + (((ways[min(uint(_e46), 3u)] * r_9) * size.y) * 0.045))), (int(0)).xx, top);
                    float4 _e60 = last_depth.Load(int3(q_16, int(0)));
                    float z_2 = _e60.x;
                    float _e62 = from0_;
                    float _e64 = from0_;
                    float _e69 = fell;
                    if (((_e62 - z_2) > ((0.05 + (_e64 * 0.1)) + (_e69 * 2.0)))) {
                        float _e74 = least;
                        least = min(_e74, r_9);
                        break;
                    }
                    float _e76 = from0_;
                    fell = max((_e76 - z_2), 0.0);
                    from0_ = z_2;
                }
            }
        }
    }
    float _e86 = least;
    return smoothstep(0.05, 0.95, _e86);
}

uint2 NagaDimensions2D(Texture2D<float4> tex)
{
    uint4 ret;
    tex.GetDimensions(0, ret.x, ret.y, ret.z);
    return ret.xy;
}

float4 mirrored(float3 pos_1, float3 r_1, float rough, float2 frag_3)
{
    bool local_18 = (bool)0;
    float step_ = (float)0;
    float t_2 = (float)0;
    float before = 0.0;
    int i_13 = int(0);
    bool local_19 = (bool)0;
    bool local_20 = (bool)0;
    float lo = (float)0;
    float hi = (float)0;
    float2 at_1 = (float2)0;
    int k_7 = (int)0;
    float sure = (float)0;

    float _e7 = V.prev_t.z;
    if (!((_e7 < 0.5))) {
        local_18 = (rough > 0.52);
    } else {
        local_18 = true;
    }
    bool _e16 = local_18;
    if (_e16) {
        return (0.0).xxxx;
    }
    float4 _e21 = V.cam;
    float3 d_19 = (pos_1 - _e21.xyz);
    float4x4 _e26 = V.prev;
    float4 _e29 = V.right;
    float4 _e34 = V.up;
    float4 _e39 = V.back;
    float3 p_27 = mul(float4(dot(d_19, _e29.xyz), dot(d_19, _e34.xyz), dot(d_19, _e39.xyz), 1.0), _e26).xyz;
    float4x4 _e48 = V.prev;
    float4 _e51 = V.right;
    float4 _e56 = V.up;
    float4 _e61 = V.back;
    float3 q_17 = mul(float4(dot(r_1, _e51.xyz), dot(r_1, _e56.xyz), dot(r_1, _e61.xyz), 0.0), _e48).xyz;
    float2 size_2 = float2(NagaDimensions2D(last_depth));
    const float _e74 = ign((frag_3 + (3.1).xx));
    step_ = (0.05 - (p_27.z * 0.012));
    float _e81 = step_;
    t_2 = (_e81 * (0.6 + (0.8 * _e74)));
    uint2 loop_bound_13 = uint2(4294967295u, 4294967295u);
    bool loop_init_13 = true;
    while(true) {
        if (all(loop_bound_13 == uint2(0u, 0u))) { break; }
        loop_bound_13 -= uint2(loop_bound_13.y == 0u, 1u);
        if (!loop_init_13) {
            int _e291 = i_13;
            i_13 = asint(asuint(_e291) + asuint(int(1)));
        }
        loop_init_13 = false;
        int _e92 = i_13;
        if ((_e92 < int(26))) {
        } else {
            break;
        }
        {
            float _e95 = t_2;
            float3 x_2 = (p_27 + (q_17 * _e95));
            if ((x_2.z > -0.07)) {
                break;
            }
            float4 _e106 = V.prev_t;
            float2 s_14 = (((x_2.xy / (-(x_2.z) * _e106.xy)) * float2(0.5, -0.5)) + (0.5).xx);
            if (!(any((s_14 < (0.0).xx)))) {
                local_19 = any((s_14 > (1.0).xx));
            } else {
                local_19 = true;
            }
            bool _e129 = local_19;
            if (_e129) {
                break;
            }
            float4 _e136 = last_depth.Load(int3(naga_f2i32((s_14 * size_2)), int(0)));
            float gap = (-(x_2.z) - _e136.x);
            if ((gap > 0.0)) {
                float _e143 = step_;
                local_20 = (gap < ((_e143 * 1.6) + 0.12));
            } else {
                local_20 = false;
            }
            bool _e150 = local_20;
            if (_e150) {
                float _e151 = before;
                lo = _e151;
                float _e153 = t_2;
                hi = _e153;
                at_1 = s_14;
                k_7 = int(0);
                uint2 loop_bound_14 = uint2(4294967295u, 4294967295u);
                bool loop_init_14 = true;
                while(true) {
                    if (all(loop_bound_14 == uint2(0u, 0u))) { break; }
                    loop_bound_14 -= uint2(loop_bound_14.y == 0u, 1u);
                    if (!loop_init_14) {
                        int _e195 = k_7;
                        k_7 = asint(asuint(_e195) + asuint(int(1)));
                    }
                    loop_init_14 = false;
                    int _e158 = k_7;
                    if ((_e158 < int(5))) {
                    } else {
                        break;
                    }
                    {
                        float _e161 = lo;
                        float _e162 = hi;
                        float m_11 = ((_e161 + _e162) * 0.5);
                        float3 y_2 = (p_27 + (q_17 * m_11));
                        float4 _e173 = V.prev_t;
                        at_1 = (((y_2.xy / (-(y_2.z) * _e173.xy)) * float2(0.5, -0.5)) + (0.5).xx);
                        float2 _e187 = at_1;
                        float4 _e191 = last_depth.Load(int3(naga_f2i32((_e187 * size_2)), int(0)));
                        if ((-(y_2.z) > _e191.x)) {
                            hi = m_11;
                        } else {
                            lo = m_11;
                        }
                    }
                }
                float _e199 = hi;
                float z_3 = -((p_27.z + (q_17.z * _e199)));
                float2 _e204 = at_1;
                float4 _e208 = last_depth.Load(int3(naga_f2i32((_e204 * size_2)), int(0)));
                if ((abs((z_3 - _e208.x)) > (0.04 + (z_3 * 0.03)))) {
                    float _e217 = t_2;
                    before = _e217;
                    float _e218 = step_;
                    step_ = (_e218 * 1.21);
                    float _e221 = t_2;
                    float _e222 = step_;
                    t_2 = (_e221 + _e222);
                    continue;
                }
                float2 _e224 = at_1;
                float2 _e225 = at_1;
                float2 e_4 = min(_e224, ((1.0).xx - _e225));
                sure = ((smoothstep(0.0, 0.1, min(e_4.x, e_4.y)) * smoothstep(0.52, 0.36, rough)) * smoothstep(0.9, 0.5, q_17.z));
                float _e246 = sure;
                if ((_e246 > 0.02)) {
                    float _e249 = sure;
                    float2 _e250 = at_1;
                    const float _e251 = clear_of(_e250, size_2, z_3, _e74);
                    sure = (_e249 * _e251);
                }
                float _e254 = hi;
                float lod_1 = clamp(log2((1.0 + (((((rough * rough) * _e254) / max(-(p_27.z), 0.3)) * size_2.y) * 0.9))), 0.0, 4.0);
                float2 _e273 = at_1;
                float4 _e274 = last_color.SampleLevel(samp_clamp, _e273, lod_1);
                float _e279 = sure;
                float _e281 = sure;
                return float4((min(_e274.xyz, (12.0).xxx) * _e279), _e281);
            }
            float _e283 = t_2;
            before = _e283;
            float _e284 = step_;
            step_ = (_e284 * 1.21);
            float _e287 = t_2;
            float _e288 = step_;
            t_2 = (_e287 + _e288);
        }
    }
    return (0.0).xxxx;
}

float3 pond(float3 p_20, float3 dir_2, float dist_6, float2 frag_4)
{
    float3 r_2 = (float3)0;
    float3 up = (float3)0;

    if ((dir_2.y > 0.0)) {
        float4 _e9 = V.amb_up;
        return (_e9.xyz * float3(0.16, 0.24, 0.1));
    }
    const float2 _e19 = chop(p_20.xz, 0.05, 1.6, dist_6);
    const float2 _e25 = chop(p_20.xz, 0.33, 3.0, dist_6);
    const float2 _e36 = chop(p_20.xz, 1.1, 4.0, dist_6);
    float2 tilt_2 = (((_e19 * 0.085) + ((_e25 * 0.05) * smoothstep(45.0, 5.0, dist_6))) + ((_e36 * 0.03) * smoothstep(9.0, 1.0, dist_6)));
    float3 n_14 = normalize(float3(-(tilt_2.x), 1.0, -(tilt_2.y)));
    float c_12 = saturate(-(dot(dir_2, n_14)));
    float f_5 = (0.035 + (0.965 * pow((1.0 - c_12), 5.0)));
    r_2 = reflect(dir_2, n_14);
    float _e66 = r_2.y;
    r_2.y = max(abs(_e66), 0.008);
    float3 _e70 = r_2;
    r_2 = normalize(_e70);
    float _e73 = r_2.y;
    float _e77 = r_2.x;
    float _e79 = r_2.z;
    float4 _e86 = tex_noise.SampleLevel(samp, float2((atan2(_e77, _e79) * 1.3), 0.4), 0.0);
    float trees = smoothstep(0.42, 0.2, (_e73 + (0.1 * _e86.z)));
    float3 _e94 = r_2;
    const float3 _e95 = sky_soft(_e94);
    float4 _e98 = V.amb_up;
    up = lerp(_e95, (_e98.xyz * float3(0.2, 0.27, 0.09)), (trees * 0.85));
    float3 _e109 = r_2;
    const float4 _e111 = mirrored(p_20, _e109, 0.05, frag_4);
    float3 _e112 = up;
    up = ((_e112 * (1.0 - _e111.w)) + _e111.xyz);
    float4 _e121 = V.amb_up;
    float3 bed = (_e121.xyz * lerp(float3(0.045, 0.062, 0.026), float3(0.115, 0.12, 0.05), pow(c_12, 1.4)));
    float3 _e135 = r_2;
    float4 _e138 = V.sun_dir;
    float s_15 = max(dot(_e135, _e138.xyz), 0.0);
    float3 _e143 = up;
    float4 _e147 = V.sun_col;
    return (lerp(bed, _e143, f_5) + ((_e147.xyz * ((pow(s_15, 900.0) * 0.9) + (pow(s_15, 60.0) * 0.03))) * (1.0 - (trees * 0.7))));
}

Tex ConstructTex(float4 arg0, float4 arg1, float3 arg2) {
    Tex ret = (Tex)0;
    ret.al = arg0;
    ret.su = arg1;
    ret.bend = arg2;
    return ret;
}

Tex from_sides(float3 p_21, float3 n_5, uint m_3, float scale, float3 px, float3 py)
{
    float3 w_2 = (float3)0;
    Tex t_3 = ConstructTex((0.0).xxxx, (0.0).xxxx, (0.0).xxx);

    w_2 = pow(abs(n_5), (6.0).xxx);
    float3 _e11 = w_2;
    float _e13 = w_2.x;
    float _e15 = w_2.y;
    float _e18 = w_2.z;
    w_2 = (_e11 / (((_e13 + _e15) + _e18)).xxx);
    float3 _e22 = w_2;
    w_2 = max((_e22 - (0.05).xxx), (0.0).xxx);
    float3 _e29 = w_2;
    float _e31 = w_2.x;
    float _e33 = w_2.y;
    float _e36 = w_2.z;
    w_2 = (_e29 / (((_e31 + _e33) + _e36)).xxx);
    float3 q_18 = (p_21 / (scale).xxx);
    float3 dx_6 = (px / (scale).xxx);
    float3 dy_7 = (py / (scale).xxx);
    float _e55 = w_2.x;
    if ((_e55 > 0.0)) {
        const Look _e70 = pick(float2(q_18.z, -(q_18.y)), m_3, float2(dx_6.z, -(dx_6.y)), float2(dy_7.z, -(dy_7.y)));
        float4 _e72 = t_3.al;
        float _e74 = w_2.x;
        t_3.al = (_e72 + (_e74 * _e70.al));
        float4 _e79 = t_3.su;
        float _e81 = w_2.x;
        t_3.su = (_e79 + (_e81 * _e70.su));
        float3 _e86 = t_3.bend;
        float _e88 = w_2.x;
        t_3.bend = (_e86 + (_e88 * float3(0.0, (1.0 - (_e70.su.y * 2.0)), ((_e70.su.x * 2.0) - 1.0))));
    }
    float _e106 = w_2.y;
    if ((_e106 > 0.0)) {
        const Look _e112 = pick(q_18.xz, m_3, dx_6.xz, dy_7.xz);
        float4 _e114 = t_3.al;
        float _e116 = w_2.y;
        t_3.al = (_e114 + (_e116 * _e112.al));
        float4 _e121 = t_3.su;
        float _e123 = w_2.y;
        t_3.su = (_e121 + (_e123 * _e112.su));
        float3 _e128 = t_3.bend;
        float _e130 = w_2.y;
        t_3.bend = (_e128 + (_e130 * float3(((_e112.su.x * 2.0) - 1.0), 0.0, ((_e112.su.y * 2.0) - 1.0))));
    }
    float _e148 = w_2.z;
    if ((_e148 > 0.0)) {
        const Look _e163 = pick(float2(q_18.x, -(q_18.y)), m_3, float2(dx_6.x, -(dx_6.y)), float2(dy_7.x, -(dy_7.y)));
        float4 _e165 = t_3.al;
        float _e167 = w_2.z;
        t_3.al = (_e165 + (_e167 * _e163.al));
        float4 _e172 = t_3.su;
        float _e174 = w_2.z;
        t_3.su = (_e172 + (_e174 * _e163.su));
        float3 _e179 = t_3.bend;
        float _e181 = w_2.z;
        t_3.bend = (_e179 + (_e181 * float3(((_e163.su.x * 2.0) - 1.0), (1.0 - (_e163.su.y * 2.0)), 0.0)));
    }
    Tex _e198 = t_3;
    const Tex tex = _e198;
    return tex;
}

float3 delve(float2 uv_4, uint m_4, float3 v_7, float depth_2, float near, float2 dx_3, float2 dy_3)
{
    float2 at_2 = (float2)0;
    float level = 1.0;
    float h = (float)0;
    float before_1 = (float)0;
    int i_14 = int(0);

    float n_15 = ceil((lerp(22.0, 8.0, v_7.z) * lerp(0.35, 1.0, near)));
    float2 step_1 = (((-(v_7.xy) / (max(v_7.z, 0.14)).xx) * depth_2) / (n_15).xx);
    at_2 = uv_4;
    float2 _e31 = at_2;
    float4 _e32 = tex_albedo.SampleGrad(samp, float3(_e31, m_4), dx_3, dy_3);
    h = _e32.w;
    float _e35 = h;
    before_1 = _e35;
    uint2 loop_bound_15 = uint2(4294967295u, 4294967295u);
    bool loop_init_15 = true;
    while(true) {
        if (all(loop_bound_15 == uint2(0u, 0u))) { break; }
        loop_bound_15 -= uint2(loop_bound_15.y == 0u, 1u);
        if (!loop_init_15) {
            int _e60 = i_14;
            i_14 = asint(asuint(_e60) + asuint(int(1)));
        }
        loop_init_15 = false;
        int _e39 = i_14;
        if ((_e39 < int(24))) {
        } else {
            break;
        }
        {
            float _e42 = h;
            float _e43 = level;
            if ((_e42 >= _e43)) {
                break;
            }
            float _e45 = h;
            float _e46 = level;
            before_1 = (_e45 - _e46);
            float2 _e48 = at_2;
            at_2 = (_e48 + step_1);
            float _e50 = level;
            level = (_e50 - (1.0 / n_15));
            float2 _e56 = at_2;
            float4 _e57 = tex_albedo.SampleGrad(samp, float3(_e56, m_4), dx_3, dy_3);
            h = _e57.w;
        }
    }
    float _e62 = level;
    if ((_e62 < 1.0)) {
        float _e65 = h;
        float _e66 = level;
        float after = (_e65 - _e66);
        float _e68 = before_1;
        float t_16 = clamp((after / max((after - _e68), 0.0001)), 0.0, 1.0);
        float2 _e76 = at_2;
        at_2 = (_e76 - (step_1 * t_16));
        float _e79 = level;
        level = (_e79 + (t_16 / n_15));
    }
    float2 _e82 = at_2;
    float _e83 = level;
    return float3(_e82, _e83);
}

float3 beds(float3 p_22)
{
    float4 _e7 = tex_noise.SampleLevel(samp, (p_22.xz * 0.0021), 0.0);
    float4 _e17 = tex_noise.SampleLevel(samp, (p_22.xz * 0.021), 0.0);
    float warp = ((_e7.z * 26.0) + (_e17.w * 2.2));
    float4 b_7 = tex_noise.SampleLevel(samp, float2(0.37, ((p_22.y + warp) * 0.0105)), 0.0);
    float4 stain = tex_noise.SampleLevel(samp, float2((((p_22.x + p_22.z) * 0.0137) + (warp * 0.004)), (p_22.y * 0.0042)), 0.0);
    float3 hue = lerp(float3(0.55, 0.47, 0.4), float3(0.42, 0.44, 0.48), smoothstep(0.35, 0.65, b_7.z));
    return ((hue * (0.62 + (0.75 * b_7.y))) * (0.84 + (0.24 * smoothstep(0.3, 0.62, stain.z))));
}

float relief_shade(float3 at_3, uint m_5, float3 l_3, float depth_3, float2 dx_4, float2 dy_4)
{
    float s_6 = 0.0;
    float i_15 = 1.0;

    if ((l_3.z < 0.02)) {
        return 1.0;
    }
    float far_5 = min((((1.0 - at_3.z) * depth_3) / l_3.z), 0.05);
    uint2 loop_bound_16 = uint2(4294967295u, 4294967295u);
    bool loop_init_16 = true;
    while(true) {
        if (all(loop_bound_16 == uint2(0u, 0u))) { break; }
        loop_bound_16 -= uint2(loop_bound_16.y == 0u, 1u);
        if (!loop_init_16) {
            float _e51 = i_15;
            i_15 = (_e51 + 1.0);
        }
        loop_init_16 = false;
        float _e23 = i_15;
        if ((_e23 <= 6.0)) {
        } else {
            break;
        }
        {
            float _e25 = i_15;
            float t_17 = ((far_5 * _e25) / 6.0);
            float4 _e34 = tex_albedo.SampleGrad(samp, float3((at_3.xy + (l_3.xy * t_17)), m_5), dx_4, dy_4);
            float h_5 = _e34.w;
            float _e36 = s_6;
            float _e43 = i_15;
            s_6 = max(_e36, (((h_5 - at_3.z) - ((l_3.z * t_17) / depth_3)) * (1.0 - ((0.6 * _e43) / 6.0))));
        }
    }
    float _e54 = s_6;
    return clamp((1.0 - (_e54 * 5.0)), 0.0, 1.0);
}

Laid ConstructLaid(Look arg0, float arg1) {
    Laid ret = (Laid)0;
    ret.t = arg0;
    ret.sunk = arg1;
    return ret;
}

Laid lay(float2 uv_5, uint m_6, Lie l_4)
{
    bool local_21 = (bool)0;
    bool local_22 = (bool)0;
    bool local_23 = (bool)0;
    float sunk = 1.0;
    bool local_24 = (bool)0;

    float near_2 = smoothstep(20.0, 9.0, l_4.dist);
    if (!((RELIEF[min(uint(m_6), 29u)] <= 0.004))) {
        local_21 = (near_2 <= 0.0);
    } else {
        local_21 = true;
    }
    bool _e17 = local_21;
    if (!(_e17)) {
        local_22 = !(l_4.known);
    } else {
        local_22 = true;
    }
    bool _e24 = local_22;
    if (!(_e24)) {
        float _e31 = V.prev_t.w;
        local_23 = (_e31 < 0.5);
    } else {
        local_23 = true;
    }
    bool _e35 = local_23;
    if (_e35) {
        const Look _e38 = plain(uv_5, m_6, l_4.dx, l_4.dy);
        const Laid laid = ConstructLaid(_e38, 1.0);
        return laid;
    }
    float depth_4 = ((RELIEF[min(uint(m_6), 29u)] / SCALE[min(uint(m_6), 29u)]) * near_2);
    const float3 _e50 = delve(uv_5, m_6, l_4.eye, depth_4, near_2, l_4.dx, l_4.dy);
    float _e56 = V.sun_col.w;
    if ((_e56 >= 0.0)) {
        local_24 = (l_4.dist < 12.0);
    } else {
        local_24 = false;
    }
    bool _e65 = local_24;
    if (_e65) {
        const float _e69 = relief_shade(_e50, m_6, l_4.sun, depth_4, l_4.dx, l_4.dy);
        sunk = _e69;
    }
    const Look _e73 = plain(_e50.xy, m_6, l_4.dx, l_4.dy);
    float _e74 = sunk;
    const Laid laid_1 = ConstructLaid(_e73, _e74);
    return laid_1;
}

Laid lay_loose(float2 uv_6, uint m_7, Lie l_5)
{
    Laid o_4 = (Laid)0;

    float4 _e8 = tex_noise.SampleLevel(samp, (uv_6 * 0.117), 0.0);
    float u_1 = (_e8.x * 11.0);
    float k_15 = floor(u_1);
    float f_6 = (u_1 - k_15);
    if ((f_6 < 0.68)) {
        const Laid _e25 = lay((uv_6 + (sin((float2(3.1, 7.7) * k_15)) * 3.0)), m_7, l_5);
        o_4 = _e25;
        if ((f_6 < 0.32)) {
            Laid _e28 = o_4;
            const Laid laid_2 = _e28;
            return laid_2;
        }
    }
    const Laid _e39 = lay((uv_6 + (sin((float2(3.1, 7.7) * (k_15 + 1.0))) * 3.0)), m_7, l_5);
    if ((f_6 >= 0.68)) {
        const Laid laid_3 = _e39;
        return laid_3;
    }
    float _e48 = o_4.t.al.w;
    float w_7 = smoothstep(0.4, 0.6, (f_6 + ((_e39.t.al.w - _e48) * 0.22)));
    float4 _e58 = o_4.t.al;
    float4 _e64 = o_4.t.su;
    float _e70 = o_4.sunk;
    const Laid laid_4 = ConstructLaid(ConstructLook(lerp(_e58, _e39.t.al, w_7), lerp(_e64, _e39.t.su, w_7)), lerp(_e70, _e39.sunk, w_7));
    return laid_4;
}

Lie ConstructLie(float2 arg0, float2 arg1, float3 arg2, float3 arg3, float arg4, bool arg5) {
    Lie ret = (Lie)0;
    ret.dx = arg0;
    ret.dy = arg1;
    ret.eye = arg2;
    ret.sun = arg3;
    ret.dist = arg4;
    ret.known = arg5;
    return ret;
}

Light ConstructLight(float4 arg0, float4 arg1, float4 arg2) {
    Light ret = (Light)0;
    ret.pos = arg0;
    ret.col = arg1;
    ret.gate = arg2;
    return ret;
}

float4 shade(VOut i_16, bool front_2)
{
    float3 n_6 = (float3)0;
    bool local_25 = (bool)0;
    bool local_26 = (bool)0;
    bool local_27 = (bool)0;
    bool local_28 = (bool)0;
    float2 uv_7 = (float2)0;
    float3 bend = (0.0).xxx;
    float4 al = (float4)0;
    float4 su = (float4)0;
    float3 tint = (float3)0;
    float sunk_1 = 1.0;
    Look c_5 = ConstructLook((0.0).xxxx, (0.0).xxxx);
    Look g_1 = ConstructLook((0.0).xxxx, (0.0).xxxx);
    Tex r_3 = ConstructTex((0.0).xxxx, float4(0.5, 0.5, 0.9, 1.0), (0.0).xxx);
    float4 w_3 = (float4)0;
    Laid t_4 = (Laid)0;
    bool local_29 = (bool)0;
    bool local_30 = (bool)0;
    bool local_31 = (bool)0;
    float3 base = (float3)0;
    float rough_1 = (float)0;
    float drift = 1.0;
    uint g_2 = 0u;
    bool local_32 = (bool)0;
    Surf s_7 = (Surf)0;
    float3 hemi = (float3)0;
    float3 shine = (float3)0;
    float4 seen = (0.0).xxxx;
    bool local_33 = (bool)0;
    bool local_34 = (bool)0;
    float3 ambient = (float3)0;
    float3 past = (float3)0;
    float3 direct = (0.0).xxx;
    bool local_35 = (bool)0;
    bool local_36 = (bool)0;
    bool local_37 = (bool)0;
    float3 tone = (float3)0;
    bool local_38 = (bool)0;
    uint g_3 = 0u;
    bool local_39 = (bool)0;
    bool local_40 = (bool)0;
    uint k_8 = 0u;
    float att = (float)0;
    bool local_41 = (bool)0;
    bool local_42 = (bool)0;
    float3 lit_ = (float3)0;

    float4 _e5 = V.cam;
    float3 to_1 = (i_16.pos - _e5.xyz);
    float dist_8 = length(to_1);
    float3 dir_3 = (to_1 / (dist_8).xxx);
    float4 _e13 = V.back;
    float depth_5 = -(dot(to_1, _e13.xyz));
    uint m_12 = (i_16.mat & 255u);
    bool sides = ((i_16.mat & 256u) != 0u);
    n_6 = normalize(i_16.normal);
    float3 _e28 = n_6;
    float3 dnx = ddx(_e28);
    float3 _e30 = n_6;
    float3 dny = ddy(_e30);
    if (!((m_12 == GRASS))) {
        local_25 = (m_12 == LEAVES);
    } else {
        local_25 = true;
    }
    bool blade = local_25;
    if (!(front_2)) {
        local_26 = !(blade);
    } else {
        local_26 = false;
    }
    bool _e46 = local_26;
    if (_e46) {
        float3 _e47 = n_6;
        n_6 = -(_e47);
    }
    if ((m_12 == GLOW)) {
        local_27 = ((i_16.mat & 16384u) != 0u);
    } else {
        local_27 = false;
    }
    bool _e59 = local_27;
    if (_e59) {
        const float3 _e61 = sky_soft(dir_3);
        const Air _e62 = air(i_16.pos, dir_3, dist_8, _e61);
        const float3 _e66 = pond(i_16.pos, dir_3, dist_8, i_16.clip_.xy);
        return float4((((_e66 * i_16.color.xyz) * _e62.through) + _e62.add), 0.0);
    }
    if ((m_12 == GLOW)) {
        local_28 = ((i_16.mat & 2048u) != 0u);
    } else {
        local_28 = false;
    }
    bool _e86 = local_28;
    if (_e86) {
        if ((dir_3.y < 0.0)) {
            const float3 _e91 = sky_soft(dir_3);
            const Air _e92 = air(i_16.pos, dir_3, dist_8, _e91);
            const float3 _e94 = open_water(i_16.pos, dir_3, dist_8);
            return float4((((_e94 * i_16.color.xyz) * _e92.through) + _e92.add), 0.0);
        }
        const float3 _e107 = sky_soft(dir_3);
        const Air _e108 = air(i_16.pos, dir_3, (dist_8 * 0.55), _e107);
        const float3 _e110 = overhead(i_16.pos, dir_3, dist_8);
        return float4((((_e110 * i_16.color.xyz) * _e108.through) + _e108.add), 0.0);
    }
    if ((m_12 == GLOW)) {
        const float3 _e123 = sky_soft(dir_3);
        const Air _e124 = air(i_16.pos, dir_3, dist_8, _e123);
        return float4((((i_16.color.xyz * 6.0) * _e124.through) + _e124.add), 0.0);
    }
    uv_7 = (i_16.uv / (SCALE[min(uint(m_12), 29u)]).xx);
    float2 _e141 = uv_7;
    float2 dx_7 = ddx(_e141);
    float2 _e143 = uv_7;
    float2 dy_8 = ddy(_e143);
    float3 px_2 = ddx(i_16.pos);
    float3 py_1 = ddy(i_16.pos);
    float3 _e149 = n_6;
    float3 c1_ = cross(py_1, _e149);
    float3 _e151 = n_6;
    float3 c2_ = cross(_e151, px_2);
    float3 tt = ((c1_ * dx_7.x) + (c2_ * dy_8.x));
    float3 bb = ((c1_ * dx_7.y) + (c2_ * dy_8.y));
    float mx = max(dot(tt, tt), dot(bb, bb));
    float im = ((mx > 1e-20) ? rsqrt(mx) : 0.0);
    float3 _e177 = n_6;
    float3 vt = float3((-(dot(dir_3, tt)) * im), (-(dot(dir_3, bb)) * im), max(-(dot(dir_3, _e177)), 0.0));
    tint = i_16.color.xyz;
    if ((m_12 == GROUND)) {
        float2 lean = ((-(vt.xy) / (max(vt.z, 0.35)).xx) * smoothstep(14.0, 5.0, dist_8));
        float2 _e206 = uv_7;
        float2 ue = (_e206 / (2.11).xx);
        float2 _e210 = uv_7;
        float2 ug = ((_e210 * 1.45) / (3.15).xx);
        float2 _e216 = uv_7;
        float2 uc = (_e216 / (2.2).xx);
        if ((i_16.color.z > 0.02)) {
            float4 _e238 = tex_albedo.SampleGrad(samp, float3(uc, COBBLE), (dx_7 * 0.45454544), (dy_8 * 0.45454544));
            float h_6 = _e238.w;
            const Look _e250 = plain((uc + (((lean * (1.0 - h_6)) * 0.03063) * 0.45454544)), COBBLE, (dx_7 * 0.45454544), (dy_8 * 0.45454544));
            c_5 = _e250;
        }
        const Look _e254 = loose(ue, EARTH, (dx_7 * 0.47393367), (dy_8 * 0.47393367));
        if ((i_16.color.x > 0.02)) {
            const Look _e268 = loose(ug, GRASS, (dx_7 * 0.46031746), (dy_8 * 0.46031746));
            g_1 = _e268;
        }
        if ((i_16.color.y > 0.02)) {
            float3 _e285 = n_6;
            const Tex _e288 = from_sides(i_16.pos, _e285, ROCK, 4.725, px_2, py_1);
            r_3 = _e288;
        }
        float4 nz = tex_noise.SampleLevel(samp, (i_16.pos.xz * 0.021), 0.0);
        float wob = (((nz.z - 0.5) * 0.7) + ((nz.w - 0.5) * 0.4));
        float _e323 = g_1.al.w;
        float _e335 = r_3.al.w;
        float _e350 = c_5.al.w;
        w_3 = float4((0.35 + (_e254.al.w * 0.5)), ((((i_16.color.x + (wob * 0.5)) * 1.7) + (_e323 * 0.35)) - 0.25), (((i_16.color.y * 2.4) + (_e335 * 0.5)) - 0.35), ((((i_16.color.z * 2.1) + (wob * 0.6)) + (_e350 * 0.9)) - 0.75));
        float4 _e358 = w_3;
        float _e360 = w_3.x;
        float _e362 = w_3.y;
        float _e365 = w_3.z;
        float _e367 = w_3.w;
        w_3 = max((_e358 - ((max(max(_e360, _e362), max(_e365, _e367)) - 0.22)).xxxx), (0.0).xxxx);
        float4 _e377 = w_3;
        w_3 = (_e377 * float4(1.0, float((i_16.color.x > 0.02)), float((i_16.color.y > 0.02)), float((i_16.color.z > 0.02))));
        float4 _e396 = w_3;
        float _e398 = w_3.x;
        float _e400 = w_3.y;
        float _e403 = w_3.z;
        float _e406 = w_3.w;
        w_3 = (_e396 / ((((_e398 + _e400) + _e403) + _e406)).xxxx);
        float _e412 = w_3.x;
        float4 _e415 = g_1.al;
        float _e417 = w_3.y;
        float4 _e421 = r_3.al;
        float _e423 = w_3.z;
        float4 _e427 = c_5.al;
        float _e429 = w_3.w;
        al = ((((_e254.al * _e412) + (_e415 * _e417)) + (_e421 * _e423)) + (_e427 * _e429));
        float3 _e433 = r_3.bend;
        float _e435 = w_3.z;
        bend = (_e433 * _e435);
        float _e439 = w_3.x;
        float4 _e442 = g_1.su;
        float _e444 = w_3.y;
        float _e449 = r_3.su.z;
        float _e452 = r_3.su.w;
        float _e457 = w_3.z;
        float4 _e461 = c_5.su;
        float _e463 = w_3.w;
        su = ((((_e254.su * _e439) + (_e442 * _e444)) + (float4(0.5, 0.5, _e449, _e452) * _e457)) + (_e461 * _e463));
        float _e471 = w_3.x;
        float _e478 = w_3.y;
        const float3 _e482 = beds(i_16.pos);
        float _e484 = w_3.z;
        float _e492 = w_3.w;
        tint = ((((float3(0.8, 0.7, 0.6) * _e471) + (float3(1.25, 1.08, 0.8) * _e478)) + (_e482 * _e484)) + (float3(0.7, 0.66, 0.6) * _e492));
        float4 patches = tex_noise.SampleLevel(samp, (i_16.pos.xz * 0.0045), 0.0);
        float3 _e503 = tint;
        tint = (_e503 * (0.72 + (0.56 * lerp(patches.y, nz.x, 0.4))));
        float3 _e513 = tint;
        float3 _e514 = tint;
        tint = lerp(_e513, (_e514 * float3(0.85, 0.95, 0.8)), patches.z);
    } else {
        if (sides) {
            float3 _e523 = n_6;
            const Tex _e526 = from_sides(i_16.pos, _e523, m_12, SCALE[min(uint(m_12), 29u)], px_2, py_1);
            al = _e526.al;
            su = float4(0.5, 0.5, _e526.su.zw);
            bend = _e526.bend;
        } else {
            float4 _e536 = V.sun_dir;
            float3 l_10 = _e536.xyz;
            float3 _e542 = n_6;
            Lie lie = ConstructLie(dx_7, dy_8, vt, float3((dot(l_10, tt) * im), (dot(l_10, bb) * im), dot(l_10, _e542)), dist_8, (im > 0.0));
            if (!((m_12 == PLASTER))) {
                local_29 = (m_12 == RUBBLE);
            } else {
                local_29 = true;
            }
            bool _e557 = local_29;
            if (_e557) {
                float2 _e558 = uv_7;
                const Laid _e559 = lay_loose(_e558, m_12, lie);
                t_4 = _e559;
            } else {
                float2 _e560 = uv_7;
                const Laid _e561 = lay(_e560, m_12, lie);
                t_4 = _e561;
            }
            float4 _e564 = t_4.t.al;
            al = _e564;
            float4 _e567 = t_4.t.su;
            su = _e567;
            float _e569 = t_4.sunk;
            sunk_1 = _e569;
        }
    }
    float4 _e570 = su;
    float2 sm = ((_e570.xy * 2.0) - (1.0).xx);
    float turns = min((0.5 * (dot(dnx, dnx) + dot(dny, dny))), 0.3);
    float3 geo_n = n_6;
    float3 _e585 = n_6;
    float3 _e601 = bend;
    n_6 = normalize(((((_e585 * sqrt(max((1.0 - dot(sm, sm)), 0.05))) + ((tt * im) * sm.x)) + ((bb * im) * sm.y)) + _e601));
    if ((m_12 == GRASS)) {
        n_6 = geo_n;
    }
    if ((m_12 == LEAVES)) {
        n_6 = normalize((geo_n + ((((tt * im) * sm.x) + ((bb * im) * sm.y)) * 0.8)));
    }
    float close = smoothstep(3.6, 0.8, dist_8);
    if ((close > 0.0)) {
        local_30 = (METAL[min(uint(m_12), 29u)] < 0.5);
    } else {
        local_30 = false;
    }
    bool _e631 = local_30;
    if (_e631) {
        if (!(sides)) {
            local_31 = (m_12 == GROUND);
        } else {
            local_31 = true;
        }
        bool _e648 = local_31;
        float2 q_19 = (_e648 ? (i_16.pos.xz + (i_16.pos.y * float2(0.71, 0.7))) : i_16.uv);
        float2 _e654 = ddx(q_19);
        float2 _e657 = ddy(q_19);
        float4 _e660 = tex_noise.SampleGrad(samp, (q_19 * 3.7), (_e654 * 3.7), (_e657 * 3.7));
        float4 f_7 = (_e660 - (0.5).xxxx);
        float much = (close * GRAIN[min(uint(m_12), 29u)]);
        float4 _e667 = al;
        float _e681 = al.w;
        al = float4((_e667.xyz * (1.0 + (((f_7.w * 0.3) + (f_7.z * 0.12)) * much))), _e681);
        float3 _e683 = n_6;
        n_6 = normalize((_e683 + ((((((tt * f_7.z) + (bb * f_7.w)) * im) * 0.16) * much) * float((m_12 != GLASS)))));
    }
    float4 _e699 = al;
    float3 _e701 = tint;
    base = (_e699.xyz * _e701);
    if ((m_12 == GRASS)) {
        float3 _e706 = tint;
        float _e708 = al.y;
        base = (_e706 * (0.8 + (_e708 * 1.6)));
        su = float4(0.5, 0.5, 0.72, 1.0);
    }
    if ((m_12 == LEAVES)) {
        float3 _e721 = base;
        base = (_e721 * 1.9);
    }
    float _e725 = su.z;
    float _e727 = su.z;
    rough_1 = (((i_16.mat & 512u) != 0u) ? (0.6 + (0.3 * _e727)) : _e725);
    float stone = STONE[min(uint(m_12), 29u)];
    float weather = V.horizon.w;
    float4 hue_1 = tex_noise.SampleLevel(samp, ((i_16.pos.xz + (i_16.pos.y * float2(0.61, 0.37))) * 0.013), 0.0);
    uint2 loop_bound_17 = uint2(4294967295u, 4294967295u);
    bool loop_init_17 = true;
    while(true) {
        if (all(loop_bound_17 == uint2(0u, 0u))) { break; }
        loop_bound_17 -= uint2(loop_bound_17.y == 0u, 1u);
        if (!loop_init_17) {
            uint _e793 = g_2;
            g_2 = (_e793 + 1u);
        }
        loop_init_17 = false;
        uint _e764 = g_2;
        uint _e768 = V.counts.y;
        if ((_e764 < _e768)) {
        } else {
            break;
        }
        {
            uint _e772 = g_2;
            Gate ga = V.gates[_e772];
            if ((ga.sun_dir.w > 0.5)) {
                float _e779 = drift;
                drift = min(_e779, smoothstep(0.0, 5.0, abs(dot((i_16.pos - ga.o.xyz), ga.n.xyz))));
            }
        }
    }
    float3 _e795 = base;
    float _e797 = drift;
    base = (_e795 * (0.8 + (0.4 * lerp(0.5, hue_1.x, _e797))));
    if ((stone > 0.0)) {
        local_32 = (weather > 0.0);
    } else {
        local_32 = false;
    }
    bool _e812 = local_32;
    if (_e812) {
        float wall = (1.0 - abs(geo_n.y));
        float along = (sides ? ((i_16.pos.x - i_16.pos.z) * 0.75) : dot(i_16.pos, normalize((float3(geo_n.z, 0.0, -(geo_n.x)) + float3(0.0001, 0.0, 0.0)))));
        float far_s = clamp((dist_8 / 260.0), 0.0, 1.0);
        float4 _e853 = tex_noise.SampleLevel(samp, float2((along * 0.085), (i_16.pos.y * 0.0065)), 0.0);
        float s1_ = _e853.y;
        float4 _e865 = tex_noise.SampleLevel(samp, float2((along * 0.41), (i_16.pos.y * 0.021)), 0.0);
        float s2_ = _e865.z;
        float4 _e877 = tex_noise.SampleLevel(samp, float2((along * 0.0105), (i_16.pos.y * 0.0016)), 0.0);
        float s3_ = _e877.y;
        float streak = smoothstep(0.42, 0.74, lerp(((s1_ * 0.6) + (s2_ * 0.4)), ((s3_ * 0.55) + (s1_ * 0.45)), far_s));
        float2 flat_s_1 = (i_16.pos.xz * 0.019);
        float4 _e913 = tex_noise.SampleLevel(samp, ((geo_n.y > 0.7) ? flat_s_1 : float2(((along * 0.017) + 0.3), (i_16.pos.y * 0.012))), 0.0);
        float soot = smoothstep(0.54, 0.78, _e913.x);
        float w_8 = (weather * stone);
        float3 _e919 = base;
        base = (_e919 * (1.0 - (((w_8 * wall) * 0.52) * streak)));
        float3 _e927 = base;
        float3 _e928 = base;
        base = lerp(_e927, (_e928 * float3(0.3, 0.27, 0.25)), (((w_8 * soot) * 0.72) * (0.35 + (0.65 * wall))));
        float _e949 = al.w;
        float rest = (smoothstep(0.45, 0.85, geo_n.y) * smoothstep(0.35, 0.62, (hue_1.z + (0.25 * _e949))));
        float3 _e957 = base;
        float _e963 = al.w;
        base = lerp(_e957, (float3(0.105, 0.11, 0.062) * (0.6 + _e963)), ((w_8 * rest) * 0.62));
    }
    float3 _e973 = base;
    s_7.base = _e973;
    float3 _e975 = n_6;
    s_7.n = _e975;
    s_7.v = -(dir_3);
    float _e979 = rough_1;
    const float _e983 = sq(clamp(_e979, 0.08, 1.0));
    const float _e984 = sq(_e983);
    s_7.rough = sqrt(sqrt(min((_e984 + turns), 1.0)));
    float _e993 = rough_1;
    s_7.metal = (METAL[min(uint(m_12), 29u)] * (1.0 - smoothstep(0.58, 0.8, _e993)));
    bool blown = ((i_16.mat & 8192u) != 0u);
    if (blown) {
        float3 _e1006 = tint;
        s_7.base = (_e1006 * 0.05);
        s_7.rough = 0.1;
        s_7.metal = 0.0;
        float3 _e1014 = n_6;
        s_7.n = normalize(lerp(geo_n, _e1014, 0.15));
    }
    const Amb _e1019 = zones_at(i_16.pos);
    float open = i_16.color.w;
    float cav = su.w;
    float3 _e1024 = n_6;
    float3 r_10 = reflect(dir_3, _e1024);
    float4 _e1028 = V.amb_down;
    float4 _e1032 = V.amb_up;
    float _e1035 = n_6.y;
    hemi = (((lerp(_e1028.xyz, _e1032.xyz, ((_e1035 * 0.5) + 0.5)) * _e1019.sky) * open) + _e1019.fill);
    const float3 _e1047 = sky_soft(r_10);
    float _e1054 = V.ground.w;
    shine = (((_e1047 * _e1019.sky) * open) * _e1054);
    float _e1060 = V.probe_o.w;
    if ((_e1060 > 0.5)) {
        const Round _e1064 = round_at(i_16.pos, geo_n);
        float3 _e1065 = n_6;
        const float3 _e1067 = towards(_e1064, _e1065, 0.667);
        hemi = ((_e1067 * lerp(1.0, open, 0.6)) + _e1019.fill);
        const float3 _e1075 = towards(_e1064, r_10, 0.9);
        shine = (_e1075 * open);
    }
    float _e1083 = V.probe_o.w;
    if (!((_e1083 > 0.5))) {
        float _e1090 = s_7.metal;
        local_33 = (_e1090 < 0.5);
    } else {
        local_33 = true;
    }
    bool _e1094 = local_33;
    if (!(_e1094)) {
        local_34 = (_e1019.sky < 0.5);
    } else {
        local_34 = true;
    }
    bool _e1102 = local_34;
    if (_e1102) {
        float _e1105 = s_7.rough;
        const float4 _e1108 = mirrored(i_16.pos, r_10, _e1105, i_16.clip_.xy);
        seen = _e1108;
    } else {
        float3 _e1109 = shine;
        shine = (_e1109 * lerp(0.3, 1.0, smoothstep(-0.1, 0.55, r_10.y)));
    }
    float2 odd_1 = (floor(i_16.clip_.xy) - (floor((i_16.clip_.xy * 0.5)) * 2.0));
    float4 _e1129 = seen;
    float4 _e1130 = seen;
    float4 _e1131 = ddx_fine(_e1130);
    seen = (_e1129 + (_e1131 * (0.5 - odd_1.x)));
    float4 _e1137 = seen;
    float4 _e1138 = seen;
    float4 _e1139 = ddy_fine(_e1138);
    seen = (_e1137 + (_e1139 * (0.5 - odd_1.y)));
    float4 _e1145 = seen;
    seen = max(_e1145, (0.0).xxxx);
    float3 _e1149 = shine;
    float _e1151 = seen.w;
    float4 _e1157 = seen;
    shine = ((_e1149 * max((1.0 - _e1151), 0.0)) + _e1157.xyz);
    if ((m_12 == LEAVES)) {
        float3 _e1162 = hemi;
        float3 _e1163 = hemi;
        hemi = lerp(_e1162, (dot(_e1163, (0.33).xxx) * float3(1.02, 1.12, 0.66)), 0.7);
        float3 _e1174 = shine;
        shine = (_e1174 * 0.22);
    }
    float3 _e1178 = s_7.base;
    float _e1180 = s_7.metal;
    float3 _e1186 = hemi;
    ambient = (((_e1178 * (1.0 - (_e1180 * 0.85))) * _e1186) * cav);
    float3 _e1193 = s_7.base;
    float _e1195 = s_7.metal;
    float3 f0_1 = lerp((0.035).xxx, _e1193, _e1195);
    float _e1198 = s_7.rough;
    float3 _e1204 = n_6;
    float3 fr = (f0_1 + ((max(((1.0 - _e1198)).xxx, f0_1) - f0_1) * pow(saturate((1.0 - dot(_e1204, -(dir_3)))), 5.0)));
    float3 _e1214 = ambient;
    float3 _e1215 = shine;
    float _e1219 = s_7.rough;
    ambient = (_e1214 + (((_e1215 * fr) * cav) * (1.0 - (_e1219 * 0.55))));
    float3 _e1226 = ambient;
    float3 _e1227 = hemi;
    float _e1230 = s_7.metal;
    float _e1235 = seen.w;
    ambient = (_e1226 + ((((_e1227 * f0_1) * _e1230) * 0.6) * (1.0 - _e1235)));
    if (blown) {
        float3 _e1241 = s_7.n;
        float nv_1 = saturate(dot(_e1241, -(dir_3)));
        float3 _e1246 = s_7.n;
        float3 bent = normalize((dir_3 - ((_e1246 * 0.55) * nv_1)));
        const float3 _e1252 = sky_soft(bent);
        float _e1259 = V.ground.w;
        past = (((_e1252 * _e1019.sky) * open) * _e1259);
        float _e1265 = V.probe_o.w;
        if ((_e1265 > 0.5)) {
            const Round _e1270 = round_at(i_16.pos, -(geo_n));
            const float3 _e1272 = towards(_e1270, bent, 0.95);
            past = _e1272;
        }
        const float4 _e1280 = mirrored((i_16.pos + (bent * 0.17)), bent, 0.1, i_16.clip_.xy);
        float3 _e1281 = past;
        past = lerp((_e1281 * 0.6), (_e1280.xyz * 1.3), _e1280.w);
        float3 _e1289 = ambient;
        float3 _e1290 = past;
        float3 _e1291 = tint;
        float3 _e1293 = tint;
        ambient = (_e1289 + (((_e1290 * _e1291) * lerp((_e1293 * 0.3), (0.75).xxx, smoothstep(0.05, 0.7, nv_1))) * 0.62));
        float3 _e1306 = ambient;
        float3 _e1307 = shine;
        ambient = (_e1306 + ((_e1307 * 0.9) * pow((1.0 - nv_1), 3.0)));
    }
    if ((m_12 == GLASS)) {
        float3 _e1318 = ambient;
        float4 _e1319 = al;
        const float3 _e1324 = sky_soft(dir_3);
        float4 _e1329 = V.sun_col;
        float4 _e1336 = V.sun_col;
        float4 _e1340 = V.sun_dir;
        float _e1355 = V.ground.w;
        ambient = (_e1318 + ((pow(_e1319.xyz, (1.2).xxx) * (((_e1324 * 2.6) + (_e1329.xyz * 0.035)) + ((_e1336.xyz * pow(max(dot(dir_3, _e1340.xyz), 0.0), 24.0)) * 0.6))) * _e1355));
    }
    float3 _e1361 = n_6;
    float4 _e1364 = V.sun_dir;
    float ndl = dot(_e1361, _e1364.xyz);
    if ((ndl > 0.0)) {
        float4 _e1373 = V.sun_dir;
        local_35 = (dot(geo_n, _e1373.xyz) > -0.15);
    } else {
        local_35 = false;
    }
    bool _e1379 = local_35;
    if (!(_e1379)) {
        local_36 = blade;
    } else {
        local_36 = true;
    }
    bool _e1384 = local_36;
    if (_e1384) {
        float _e1390 = V.sun_col.x;
        local_37 = (_e1390 > 0.0);
    } else {
        local_37 = false;
    }
    bool _e1394 = local_37;
    if (_e1394) {
        const float _e1398 = sun_shadow(i_16.pos, geo_n, depth_5, i_16.clip_.xy);
        const float _e1400 = cloud_shade(i_16.pos);
        float _e1402 = sunk_1;
        const float _e1405 = dappled(i_16.pos);
        float sh = (((_e1398 * _e1400) * _e1402) * _e1405);
        float4 _e1409 = V.sun_col;
        tone = (_e1409.xyz * sh);
        if ((sh > 0.0)) {
            float _e1420 = V.probe_n.w;
            local_38 = (_e1420 > 0.5);
        } else {
            local_38 = false;
        }
        bool _e1424 = local_38;
        if (_e1424) {
            float3 _e1425 = tone;
            const float3 _e1427 = stained(i_16.pos);
            tone = (_e1425 * _e1427);
        }
        float3 _e1429 = direct;
        Surf _e1430 = s_7;
        float4 _e1433 = V.sun_dir;
        float3 _e1435 = tone;
        const float3 _e1436 = brdf(_e1430, _e1433.xyz, _e1435);
        direct = (_e1429 + _e1436);
        if (blade) {
            float3 _e1438 = direct;
            float3 _e1440 = s_7.base;
            float4 _e1443 = V.sun_col;
            float4 _e1449 = V.sun_dir;
            direct = (_e1438 + (((_e1440 * _e1443.xyz) * sh) * (0.12 + ((0.6 * pow(max(dot(dir_3, _e1449.xyz), 0.0), 3.0)) * smoothstep(-0.12, 0.06, ndl)))));
        }
    }
    uint2 loop_bound_18 = uint2(4294967295u, 4294967295u);
    bool loop_init_18 = true;
    while(true) {
        if (all(loop_bound_18 == uint2(0u, 0u))) { break; }
        loop_bound_18 -= uint2(loop_bound_18.y == 0u, 1u);
        if (!loop_init_18) {
            uint _e1523 = g_3;
            g_3 = (_e1523 + 1u);
        }
        loop_init_18 = false;
        uint _e1468 = g_3;
        uint _e1472 = V.counts.y;
        if ((_e1468 < _e1472)) {
        } else {
            break;
        }
        {
            uint _e1476 = g_3;
            Gate ga_1 = V.gates[_e1476];
            if ((ga_1.sun_col.w > 0.0)) {
                float3 _e1485 = n_6;
                local_39 = (dot(_e1485, ga_1.sun_dir.xyz) > 0.0);
            } else {
                local_39 = false;
            }
            bool _e1492 = local_39;
            if (_e1492) {
                local_40 = (dot((i_16.pos - ga_1.o.xyz), ga_1.u.xyz) > -(ga_1.sun_col.w));
            } else {
                local_40 = false;
            }
            bool _e1507 = local_40;
            if (_e1507) {
                float3 _e1508 = direct;
                Surf _e1509 = s_7;
                const float _e1518 = gate_hit(ga_1, i_16.pos, ga_1.sun_dir.xyz, 0.03);
                const float3 _e1520 = brdf(_e1509, ga_1.sun_dir.xyz, (ga_1.sun_col.xyz * _e1518));
                direct = (_e1508 + _e1520);
            }
        }
    }
    uint cz = naga_f2u32(clamp((log2((max(depth_5, 0.25) * 4.0)) * 2.4), 0.0, 23.0));
    float _e1541 = V.screen.x;
    uint cx = naga_f2u32(clamp(((i_16.clip_.x / _e1541) * 16.0), 0.0, 15.0));
    float _e1554 = V.screen.y;
    uint cy = naga_f2u32(clamp(((i_16.clip_.y / _e1554) * 9.0), 0.0, 8.0));
    uint _e1566 = V.counts.w;
    uint cell = asuint(clusters.Load(((_e1566 + (((cz * CY) + cy) * CX)) + cx)*4));
    uint first = (cell >> 8u);
    uint num = (cell & 255u);
    uint2 loop_bound_19 = uint2(4294967295u, 4294967295u);
    bool loop_init_19 = true;
    while(true) {
        if (all(loop_bound_19 == uint2(0u, 0u))) { break; }
        loop_bound_19 -= uint2(loop_bound_19.y == 0u, 1u);
        if (!loop_init_19) {
            uint _e1749 = k_8;
            k_8 = (_e1749 + 1u);
        }
        loop_init_19 = false;
        uint _e1582 = k_8;
        if ((_e1582 < num)) {
        } else {
            break;
        }
        {
            uint _e1588 = V.counts.z;
            uint _e1590 = k_8;
            uint _e1593 = asuint(clusters.Load((first + _e1590)*4));
            Light l_11 = ConstructLight(asfloat(lights.Load4((_e1588 + _e1593)*48+0)), asfloat(lights.Load4((_e1588 + _e1593)*48+16)), asfloat(lights.Load4((_e1588 + _e1593)*48+32)));
            float3 d_20 = (l_11.pos.xyz - i_16.pos);
            float q_20 = dot(d_20, d_20);
            float rad_1 = l_11.pos.w;
            if ((q_20 > (rad_1 * rad_1))) {
                continue;
            }
            float di = sqrt(q_20);
            float3 ld = (d_20 / (di).xxx);
            const float _e1611 = sq((q_20 / (rad_1 * rad_1)));
            const float _e1617 = sq(clamp((1.0 - _e1611), 0.0, 1.0));
            att = (_e1617 / (((q_20 + 0.02) + (0.14 * exp((-(q_20) * 5.0)))) + l_11.gate.z));
            if ((l_11.gate.w > 0.5)) {
                float _e1636 = att;
                att = (_e1636 * (0.45 + (0.55 * smoothstep(0.15, 0.85, abs(ld.y)))));
            }
            if ((m_12 == WAX)) {
                local_41 = (l_11.gate.x < 0.0);
            } else {
                local_41 = false;
            }
            bool _e1656 = local_41;
            if (_e1656) {
                local_42 = (q_20 < 0.075);
            } else {
                local_42 = false;
            }
            bool _e1662 = local_42;
            if (_e1662) {
                float3 _e1663 = direct;
                float3 _e1665 = s_7.base;
                direct = (_e1663 + ((_e1665 * l_11.col.xyz) * ((0.35 * smoothstep(0.075, 0.01, q_20)) * smoothstep(0.15, -0.35, dot(ld, geo_n)))));
            }
            if ((l_11.gate.x >= 0.0)) {
                Gate ga_2 = V.gates[naga_f2u32(l_11.gate.x)];
                if ((l_11.gate.y > 0.5)) {
                    float _e1696 = att;
                    att = (_e1696 * clamp((dot(-(ld), ga_2.n.xyz) * 1.2), 0.0, 1.0));
                } else {
                    float _e1707 = att;
                    const float _e1710 = gate_hit(ga_2, i_16.pos, ld, 0.02);
                    att = (_e1707 * _e1710);
                }
            }
            float _e1712 = att;
            if ((_e1712 <= 0.0)) {
                continue;
            }
            float _e1715 = att;
            const float _e1717 = point_shadow(l_11, i_16.pos, geo_n);
            att = (_e1715 * _e1717);
            float3 _e1719 = direct;
            Surf _e1720 = s_7;
            float _e1723 = att;
            const float3 _e1727 = brdf(_e1720, ld, ((l_11.col.xyz * _e1723) * 3.1415927));
            direct = (_e1719 + _e1727);
            float3 _e1729 = ambient;
            float3 _e1731 = s_7.base;
            float _e1735 = att;
            float _e1740 = V.probe_o.w;
            ambient = (_e1729 + (((_e1731 * l_11.col.xyz) * _e1735) * ((_e1740 > 0.5) ? 0.012 : 0.045)));
        }
    }
    float3 _e1751 = ambient;
    float3 _e1752 = direct;
    lit_ = (_e1751 + _e1752);
    float _e1758 = V.pulse.w;
    if ((_e1758 >= 0.0)) {
        float _e1764 = V.pulse.w;
        float4 _e1768 = V.pulse;
        float b_8 = (_e1764 - distance(i_16.pos, _e1768.xyz));
        if ((b_8 > 0.0)) {
            float3 _e1774 = lit_;
            float4 _e1777 = V.pulse_c;
            float4 _e1793 = al;
            float3 _e1801 = n_6;
            lit_ = (_e1774 + ((_e1777.xyz * (exp((-(b_8) * 1.5)) * smoothstep(0.0, 0.12, b_8))) * (((0.1 + (0.55 * fr.y)) + (0.5 * dot(_e1793.xyz, (0.33).xxx))) + (0.35 * pow((1.0 - max(dot(_e1801, -(dir_3)), 0.0)), 3.0)))));
        }
    }
    hazy = true;
    const float3 _e1817 = sky_soft(dir_3);
    const float3 _e1818 = sky(dir_3);
    float _e1822 = V.air.y;
    float3 near_sky = ((dist_8 > (_e1822 * 0.04)) ? _e1818 : _e1817);
    const Air _e1828 = air(i_16.pos, dir_3, dist_8, near_sky);
    float3 _e1829 = ambient;
    float3 _e1833 = lit_;
    float share = ((dot(_e1829, (0.33).xxx) / max(dot(_e1833, (0.33).xxx), 1e-5)) * _e1828.through);
    float3 _e1842 = lit_;
    float _e1852 = V.screen.z;
    const float3 _e1853 = beams_calm(dir_3, dist_8, i_16.clip_.xy, _e1852);
    lit_ = (((_e1842 * _e1828.through) + _e1828.add) + _e1853);
    float3 _e1855 = lit_;
    return float4(_e1855, (clamp(share, 0.0, 1.0) * float((dist_8 < 120.0))));
}

float3 sane(float3 c_6)
{
    return clamp(c_6, (0.0).xxx, (64.0).xxx);
}

VertexOutput_vs vs(VIn v)
{
    VOut o = (VOut)0;

    const float3 _e3 = place(v);
    o.pos = _e3;
    float4x4 _e7 = V.vp;
    float3 _e9 = o.pos;
    float4 _e12 = V.cam;
    o.clip_ = mul(float4((_e9 - _e12.xyz), 1.0), _e7);
    float3 n_16 = v.normal.xyz;
    o.normal = float3(dot(v.m0_.xyz, n_16), dot(v.m1_.xyz, n_16), dot(v.m2_.xyz, n_16));
    o.uv = v.uv;
    o.burn = float4(v.extra.xyz, max(-(v.extra.w), 0.0));
    o.color = float4((v.color.xyz * ((v.extra.w < 0.0) ? (1.0).xxx : v.extra.xyz)), v.color.w);
    o.mat = v.mat;
    VOut _e60 = o;
    const VOut vout = _e60;
    const VertexOutput_vs vout_1 = { vout.pos, vout.normal, vout.uv, vout.color, vout.mat, vout.burn, vout.clip_ };
    return vout_1;
}

VertexOutput_vs_deep vs_deep(VIn v_1)
{
    Deep o_1 = (Deep)0;

    const float3 _e3 = place(v_1);
    o_1.pos = _e3;
    float4x4 _e7 = V.vp;
    float3 _e9 = o_1.pos;
    float4 _e12 = V.cam;
    o_1.clip_ = mul(float4((_e9 - _e12.xyz), 1.0), _e7);
    Deep _e18 = o_1;
    const Deep deep_1 = _e18;
    const VertexOutput_vs_deep deep_1_ = { deep_1.pos, deep_1.clip_ };
    return deep_1_;
}

void fs_deep()
{
    return;
}

void fs_deep_clip(FragmentInput_fs_deep_clip fragmentinput_fs_deep_clip)
{
    Deep i = { float4(fragmentinput_fs_deep_clip.clip_2.xyz, 1.0 / fragmentinput_fs_deep_clip.clip_2.w), fragmentinput_fs_deep_clip.pos_4 };
    const bool _e2 = this_side(i.pos);
    if (_e2) {
        discard;
    } else {
        return;
    }
}

VertexOutput_vs_sprig vs_sprig(VIn v_2)
{
    Sprig o_2 = (Sprig)0;

    const float3 _e3 = place(v_2);
    o_2.pos = _e3;
    float4x4 _e7 = V.vp;
    float3 _e9 = o_2.pos;
    float4 _e12 = V.cam;
    o_2.clip_ = mul(float4((_e9 - _e12.xyz), 1.0), _e7);
    o_2.uv = v_2.uv;
    o_2.mat = v_2.mat;
    Sprig _e22 = o_2;
    const Sprig sprig = _e22;
    const VertexOutput_vs_sprig sprig_1 = { sprig.pos, sprig.uv, sprig.mat, sprig.clip_ };
    return sprig_1;
}

Kept ConstructKept(uint arg0) {
    Kept ret = (Kept)0;
    ret.mask = arg0;
    return ret;
}

Kept fs_sprig(FragmentInput_fs_sprig fragmentinput_fs_sprig)
{
    Sprig i_1 = { float4(fragmentinput_fs_sprig.clip_4.xyz, 1.0 / fragmentinput_fs_sprig.clip_4.w), fragmentinput_fs_sprig.pos_6, fragmentinput_fs_sprig.uv_10, fragmentinput_fs_sprig.mat_2 };
    const uint _e1 = covered(i_1);
    if ((_e1 == 0u)) {
        discard;
    }
    const Kept kept = ConstructKept(_e1);
    return kept;
}

Kept fs_sprig_clip(FragmentInput_fs_sprig_clip fragmentinput_fs_sprig_clip)
{
    Sprig i_2 = { float4(fragmentinput_fs_sprig_clip.clip_5.xyz, 1.0 / fragmentinput_fs_sprig_clip.clip_5.w), fragmentinput_fs_sprig_clip.pos_7, fragmentinput_fs_sprig_clip.uv_11, fragmentinput_fs_sprig_clip.mat_3 };
    bool local = (bool)0;

    const uint _e1 = covered(i_2);
    const bool _e3 = this_side(i_2.pos);
    if (!(_e3)) {
        local = (_e1 == 0u);
    } else {
        local = true;
    }
    bool _e10 = local;
    if (_e10) {
        discard;
    }
    const Kept kept_1 = ConstructKept(_e1);
    return kept_1;
}

float4 vs_shadow(VIn v_3) : SV_Position
{
    float4x4 _e3 = V.vp;
    const float3 _e4 = place(v_3);
    return mul(float4(_e4, 1.0), _e3);
}

float4 vs_cube(VIn v_4) : SV_Position
{
    float4x4 _e3 = V.vp;
    const float3 _e4 = place(v_4);
    return mul(float4(_e4, 1.0), _e3);
}

float4 fs(FragmentInput_fs fragmentinput_fs) : SV_Target0
{
    VOut i_3 = { float4(fragmentinput_fs.clip_6.xyz, 1.0 / fragmentinput_fs.clip_6.w), fragmentinput_fs.pos_8, fragmentinput_fs.normal_1, fragmentinput_fs.uv_12, fragmentinput_fs.color_1, fragmentinput_fs.mat_4, fragmentinput_fs.burn_1 };
    bool front = fragmentinput_fs.front_3;
    const float4 _e2 = shade(i_3, front);
    const float3 _e4 = sane(_e2.xyz);
    return float4(_e4, _e2.w);
}

float4 fs_clip(FragmentInput_fs_clip fragmentinput_fs_clip) : SV_Target0
{
    VOut i_4 = { float4(fragmentinput_fs_clip.clip_7.xyz, 1.0 / fragmentinput_fs_clip.clip_7.w), fragmentinput_fs_clip.pos_9, fragmentinput_fs_clip.normal_2, fragmentinput_fs_clip.uv_13, fragmentinput_fs_clip.color_2, fragmentinput_fs_clip.mat_5, fragmentinput_fs_clip.burn_2 };
    bool front_1 = fragmentinput_fs_clip.front_4;
    float e = 1000000000.0;

    const bool _e3 = this_side(i_4.pos);
    if (_e3) {
        discard;
    }
    if ((i_4.burn.w > 0.0)) {
        float2 q_21 = float2((i_4.pos.x + i_4.pos.z), i_4.pos.y);
        float4 _e23 = tex_noise.SampleLevel(samp, (q_21 * 0.13), 0.0);
        float4 _e34 = tex_noise.SampleLevel(samp, (q_21 * 0.61), 0.0);
        float ragged = (((_e23.z - 0.5) * 0.9) + ((_e34.w - 0.5) * 0.28));
        e = ((distance(i_4.pos, i_4.burn.xyz) + (ragged * min(i_4.burn.w, 1.0))) - i_4.burn.w);
        float _e54 = e;
        if ((_e54 < 0.0)) {
            discard;
        }
    }
    const float4 _e57 = shade(i_4, front_1);
    const float3 _e59 = sane(_e57.xyz);
    float _e60 = e;
    float _e72 = e;
    float _e79 = e;
    return float4(((_e59 * lerp(0.03, 1.0, smoothstep(0.05, 0.55, _e60))) + (float3(1.0, 0.3, 0.05) * ((7.0 * exp((-(_e72) * 34.0))) + (0.5 * exp((-(_e79) * 9.0)))))), _e57.w);
}
