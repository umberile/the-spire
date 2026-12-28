struct Post {
    float4 proj;
    float4 size;
    float4 look;
    float4 misc;
};

cbuffer P : register(b0) { Post P; }
Texture2DMS<float> dep : register(t1);

struct FragmentInput_fs_deep {
    float4 c_2 : SV_Position;
};

struct FragmentInput_fs_ao {
    float4 c_3 : SV_Position;
};

int2 naga_f2i32(float2 value) {
    return int2(clamp(value, -2147483600.0, 2147483500.0));
}

float3 view_pos(int2 p)
{
    float4 _e5 = P.size;
    int2 q = clamp(p, (int(0)).xx, asint(asuint(naga_f2i32(_e5.xy)) - asuint((int(1)).xx)));
    float _e15 = P.proj.z;
    float _e18 = dep.Load(q, int(0)).x;
    float z = (_e15 / max(_e18, 1e-7));
    float4 _e28 = P.size;
    float2 n = ((((float2(q) + (0.5).xx) / _e28.xy) * 2.0) - (1.0).xx);
    float _e40 = P.proj.x;
    float _e48 = P.proj.y;
    return float3(((n.x * _e40) * z), ((-(n.y) * _e48) * z), -(z));
}

float4 vs_ao(uint i : SV_VertexID) : SV_Position
{
    return float4(((float2(float(((i << 1u) & 2u)), float((i & 2u))) * 2.0) - (1.0).xx), 0.0, 1.0);
}

float4 fs_deep(FragmentInput_fs_deep fragmentinput_fs_deep) : SV_Target0
{
    float4 c = float4(fragmentinput_fs_deep.c_2.xyz, 1.0 / fragmentinput_fs_deep.c_2.w);
    float4 _e4 = P.size;
    float4 _e9 = P.size;
    const float3 _e13 = view_pos(naga_f2i32(((c.xy / _e4.zw) * _e9.xy)));
    return float4(-(_e13.z), 0.0, 0.0, 1.0);
}

int2 naga_mod(int2 lhs, int2 rhs) {
    int2 divisor = ((lhs == int(-2147483647 - 1) & rhs == -1) | (rhs == 0)) ? 1 : rhs;
    return lhs - (lhs / divisor) * divisor;
}

float4 fs_ao(FragmentInput_fs_ao fragmentinput_fs_ao) : SV_Target0
{
    float4 c_1 = float4(fragmentinput_fs_ao.c_3.xyz, 1.0 / fragmentinput_fs_ao.c_3.w);
    float o = 0.0;
    int i_1 = int(0);

    float4 _e4 = P.size;
    float4 _e9 = P.size;
    int2 px = naga_f2i32(((c_1.xy / _e4.zw) * _e9.xy));
    const float3 _e13 = view_pos(px);
    if ((-(_e13.z) > 120.0)) {
        return (1.0).xxxx;
    }
    const float3 _e24 = view_pos(asint(asuint(px) + asuint(int2(int(1), int(0)))));
    float3 r1_ = (_e24 - _e13);
    const float3 _e30 = view_pos(asint(asuint(px) - asuint(int2(int(1), int(0)))));
    float3 r2_ = (_e13 - _e30);
    const float3 _e36 = view_pos(asint(asuint(px) + asuint(int2(int(0), int(1)))));
    float3 u1_ = (_e36 - _e13);
    const float3 _e42 = view_pos(asint(asuint(px) - asuint(int2(int(0), int(1)))));
    float3 u2_ = (_e13 - _e42);
    float3 dx = ((abs(r1_.z) < abs(r2_.z)) ? r1_ : r2_);
    float3 dy = ((abs(u1_.z) < abs(u2_.z)) ? u1_ : u2_);
    float3 n_1 = normalize(cross(dy, dx));
    float _e65 = P.proj.y;
    float _e70 = P.size.y;
    float _e77 = P.size.y;
    float rad = clamp(((((0.55 / -(_e13.z)) / _e65) * _e70) * 0.5), 3.0, (_e77 * 0.16));
    float2 q_1 = float2(naga_mod(naga_f2i32(c_1.xy), (int(4)).xx));
    float a0_ = ((((q_1.x * 4.0) + q_1.y) / 16.0) * 6.2831);
    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            int _e155 = i_1;
            i_1 = asint(asuint(_e155) + asuint(int(1)));
        }
        loop_init = false;
        int _e101 = i_1;
        if ((_e101 < int(12))) {
        } else {
            break;
        }
        {
            int _e104 = i_1;
            float t = (((float(_e104) + 0.5) + (q_1.y * 0.2)) / 12.0);
            int _e114 = i_1;
            float a = (a0_ + (float(_e114) * 2.39996));
            const float3 _e126 = view_pos(asint(asuint(px) + asuint(naga_f2i32(((float2(cos(a), sin(a)) * rad) * t)))));
            float3 v = (_e126 - _e13);
            float d2_ = dot(v, v);
            float f = max((1.0 - (d2_ / ((0.55 * 0.55) * 1.6))), 0.0);
            float _e137 = o;
            o = (_e137 + (f * max((((dot(n_1, v) / sqrt((d2_ + 1e-5))) - 0.1) - (0.0012 * -(_e13.z))), 0.0)));
        }
    }
    float _e157 = o;
    return (clamp((1.0 - (_e157 * 0.3)), 0.0, 1.0)).xxxx;
}
