struct Post {
    float4 proj;
    float4 size;
    float4 look;
    float4 misc;
};

struct PO {
    float4 clip_ : SV_Position;
    float2 uv : LOC0;
};

cbuffer P : register(b0) { Post P; }
Texture2D<float4> src : register(t1);
SamplerState nagaSamplerHeap[2048]: register(s0, space0);
SamplerComparisonState nagaComparisonSamplerHeap[2048]: register(s0, space1);
StructuredBuffer<uint> nagaGroup0SamplerIndexArray : register(t0, space255);
static const SamplerState bl = nagaSamplerHeap[nagaGroup0SamplerIndexArray[2]];
Texture2D<float4> aux : register(t3);
Texture2D<float4> aux2_ : register(t4);
Texture2D<float4> aux3_ : register(t5);

struct VertexOutput_vs_post {
    float2 uv_2 : LOC0;
    float4 clip_ : SV_Position;
};

struct FragmentInput_fs_first {
    float2 uv_3 : LOC0;
    float4 clip_1 : SV_Position;
};

struct FragmentInput_fs_down {
    float2 uv_4 : LOC0;
    float4 clip_2 : SV_Position;
};

struct FragmentInput_fs_up {
    float2 uv_5 : LOC0;
    float4 clip_3 : SV_Position;
};

struct FragmentInput_fs_calm {
    float2 uv_6 : LOC0;
    float4 clip_4 : SV_Position;
};

struct FragmentInput_fs_final {
    float2 uv_7 : LOC0;
    float4 clip_5 : SV_Position;
};

float3 sound(float2 uv)
{
    float4 _e4 = src.SampleLevel(bl, uv, 0.0);
    float3 c_3 = _e4.xyz;
    return (all((c_3 >= (0.0).xxx)) ? min(c_3, (64.0).xxx) : (0.0).xxx);
}

float3 blur13_(float2 uv_1, float2 t)
{
    float3 c_2 = (float3)0;
    int k = int(0);

    const float3 _e2 = sound(uv_1);
    c_2 = (_e2 * 0.125);
    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            int _e45 = k;
            k = asint(asuint(_e45) + asuint(int(1)));
        }
        loop_init = false;
        int _e8 = k;
        if ((_e8 < int(4))) {
        } else {
            break;
        }
        {
            int _e11 = k;
            int _e19 = k;
            float2 s_1 = float2(((float((_e11 & int(1))) * 2.0) - 1.0), ((float((_e19 >> 1u)) * 2.0) - 1.0));
            float3 _e28 = c_2;
            const float3 _e31 = sound((uv_1 + (s_1 * t)));
            c_2 = (_e28 + (_e31 * 0.125));
            float3 _e35 = c_2;
            const float3 _e40 = sound((uv_1 + ((s_1 * t) * 2.0)));
            c_2 = (_e35 + (_e40 * 0.03125));
        }
    }
    float3 _e47 = c_2;
    const float3 _e53 = sound((uv_1 + (float2(2.0, 0.0) * t)));
    c_2 = (_e47 + (_e53 * 0.0625));
    float3 _e57 = c_2;
    const float3 _e63 = sound((uv_1 - (float2(2.0, 0.0) * t)));
    c_2 = (_e57 + (_e63 * 0.0625));
    float3 _e67 = c_2;
    const float3 _e73 = sound((uv_1 + (float2(0.0, 2.0) * t)));
    c_2 = (_e67 + (_e73 * 0.0625));
    float3 _e77 = c_2;
    const float3 _e83 = sound((uv_1 - (float2(0.0, 2.0) * t)));
    c_2 = (_e77 + (_e83 * 0.0625));
    float3 _e87 = c_2;
    return _e87;
}

float3 tone(float3 x_3)
{
    float3x3 m = float3x3(float3(0.59719, 0.076, 0.0284), float3(0.35458, 0.90834, 0.13383), float3(0.04823, 0.01566, 0.83777));
    float3x3 n = float3x3(float3(1.60475, -0.10208, -0.00327), float3(-0.53108, 1.10813, -0.07276), float3(-0.07367, -0.00605, 1.07602));
    float3 v = mul(x_3, m);
    float3 a = ((v * (v + (0.0245786).xxx)) - (9.0537e-5).xxx);
    float3 b = ((v * ((0.983729 * v) + (0.432951).xxx)) + (0.238081).xxx);
    return clamp(mul((a / b), n), (0.0).xxx, (1.0).xxx);
}

VertexOutput_vs_post vs_post(uint i : SV_VertexID)
{
    PO o = (PO)0;

    float2 p = float2(float(((i << 1u) & 2u)), float((i & 2u)));
    o.uv = float2(p.x, (1.0 - p.y));
    o.clip_ = float4(((p * 2.0) - (1.0).xx), 0.0, 1.0);
    PO _e26 = o;
    const PO po = _e26;
    const VertexOutput_vs_post po_1 = { po.uv, po.clip_ };
    return po_1;
}

float4 fs_first(FragmentInput_fs_first fragmentinput_fs_first) : SV_Target0
{
    PO i_1 = { float4(fragmentinput_fs_first.clip_1.xyz, 1.0 / fragmentinput_fs_first.clip_1.w), fragmentinput_fs_first.uv_3 };
    float4 _e4 = P.size;
    const float3 _e6 = blur13_(i_1.uv, _e4.xy);
    float _e13 = P.look.x;
    float3 c_4 = (min(_e6, (24.0).xxx) * _e13);
    float l = max(c_4.x, max(c_4.y, c_4.z));
    return float4(((c_4 * max((l - 0.75), 0.0)) / (max(l, 0.0001)).xxx), 1.0);
}

float4 fs_down(FragmentInput_fs_down fragmentinput_fs_down) : SV_Target0
{
    PO i_2 = { float4(fragmentinput_fs_down.clip_2.xyz, 1.0 / fragmentinput_fs_down.clip_2.w), fragmentinput_fs_down.uv_4 };
    float4 _e4 = P.size;
    const float3 _e6 = blur13_(i_2.uv, _e4.xy);
    return float4(_e6, 1.0);
}

int naga_abs(int val) {
    return val >= 0 ? val : asint(-asuint(val));
}

float4 fs_up(FragmentInput_fs_up fragmentinput_fs_up) : SV_Target0
{
    PO i_3 = { float4(fragmentinput_fs_up.clip_3.xyz, 1.0 / fragmentinput_fs_up.clip_3.w), fragmentinput_fs_up.uv_5 };
    float3 c = (0.0).xxx;
    int y = int(-1);
    int x = (int)0;

    uint2 loop_bound_1 = uint2(4294967295u, 4294967295u);
    bool loop_init_1 = true;
    while(true) {
        if (all(loop_bound_1 == uint2(0u, 0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
        if (!loop_init_1) {
            int _e50 = y;
            y = asint(asuint(_e50) + asuint(int(1)));
        }
        loop_init_1 = false;
        int _e6 = y;
        if ((_e6 <= int(1))) {
        } else {
            break;
        }
        {
            x = int(-1);
            uint2 loop_bound_2 = uint2(4294967295u, 4294967295u);
            bool loop_init_2 = true;
            while(true) {
                if (all(loop_bound_2 == uint2(0u, 0u))) { break; }
                loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
                if (!loop_init_2) {
                    int _e47 = x;
                    x = asint(asuint(_e47) + asuint(int(1)));
                }
                loop_init_2 = false;
                int _e11 = x;
                if ((_e11 <= int(1))) {
                } else {
                    break;
                }
                {
                    int _e14 = x;
                    int _e18 = y;
                    float w_1 = (float(asint(asuint(asint(asuint(int(2)) - asuint(naga_abs(_e14)))) * asuint(asint(asuint(int(2)) - asuint(naga_abs(_e18)))))) / 16.0);
                    float3 _e26 = c;
                    int _e30 = x;
                    int _e32 = y;
                    float4 _e37 = P.size;
                    float4 _e42 = src.SampleLevel(bl, (i_3.uv + (float2(float(_e30), float(_e32)) * _e37.xy)), 0.0);
                    c = (_e26 + (_e42.xyz * w_1));
                }
            }
        }
    }
    float3 _e52 = c;
    return float4(_e52, 1.0);
}

int2 naga_f2i32(float2 value) {
    return int2(clamp(value, -2147483600.0, 2147483500.0));
}

uint2 NagaDimensions2D(Texture2D<float4> tex)
{
    uint4 ret;
    tex.GetDimensions(0, ret.x, ret.y, ret.z);
    return ret.xy;
}

float4 fs_calm(FragmentInput_fs_calm fragmentinput_fs_calm) : SV_Target0
{
    PO i_4 = { float4(fragmentinput_fs_calm.clip_4.xyz, 1.0 / fragmentinput_fs_calm.clip_4.w), fragmentinput_fs_calm.uv_6 };
    float3 s = (float3)0;
    float w = 0.02;
    int y_1 = int(-3);
    int x_1 = (int)0;

    int2 q = naga_f2i32(i_4.clip_.xy);
    int2 top = asint(asuint(int2(NagaDimensions2D(src))) - asuint((int(1)).xx));
    float4 c_5 = src.Load(int3(q, int(0)));
    s = (c_5.xyz * 0.02);
    uint2 loop_bound_3 = uint2(4294967295u, 4294967295u);
    bool loop_init_3 = true;
    while(true) {
        if (all(loop_bound_3 == uint2(0u, 0u))) { break; }
        loop_bound_3 -= uint2(loop_bound_3.y == 0u, 1u);
        if (!loop_init_3) {
            int _e76 = y_1;
            y_1 = asint(asuint(_e76) + asuint(int(1)));
        }
        loop_init_3 = false;
        int _e21 = y_1;
        if ((_e21 <= int(3))) {
        } else {
            break;
        }
        {
            x_1 = int(-3);
            uint2 loop_bound_4 = uint2(4294967295u, 4294967295u);
            bool loop_init_4 = true;
            while(true) {
                if (all(loop_bound_4 == uint2(0u, 0u))) { break; }
                loop_bound_4 -= uint2(loop_bound_4.y == 0u, 1u);
                if (!loop_init_4) {
                    int _e73 = x_1;
                    x_1 = asint(asuint(_e73) + asuint(int(1)));
                }
                loop_init_4 = false;
                int _e26 = x_1;
                if ((_e26 <= int(3))) {
                } else {
                    break;
                }
                {
                    int _e30 = x_1;
                    int _e31 = y_1;
                    float4 t_1 = src.Load(int3(clamp(asint(asuint(q) + asuint(int2(_e30, _e31))), (int(0)).xx, top), int(0)));
                    int _e39 = x_1;
                    int _e40 = x_1;
                    int _e42 = y_1;
                    int _e43 = y_1;
                    float k_1 = (exp((-(float(asint(asuint(asint(asuint(_e39) * asuint(_e40))) + asuint(asint(asuint(_e42) * asuint(_e43)))))) * 0.14)) * max((1.0 - (abs((t_1.w - c_5.w)) / ((0.06 * c_5.w) + 0.1))), 0.0));
                    float3 _e66 = s;
                    s = (_e66 + (t_1.xyz * k_1));
                    float _e70 = w;
                    w = (_e70 + k_1);
                }
            }
        }
    }
    float3 _e78 = s;
    float _e79 = w;
    return float4((_e78 / (_e79).xxx), c_5.w);
}

float4 fs_final(FragmentInput_fs_final fragmentinput_fs_final) : SV_Target0
{
    PO i_5 = { float4(fragmentinput_fs_final.clip_5.xyz, 1.0 / fragmentinput_fs_final.clip_5.w), fragmentinput_fs_final.uv_7 };
    float ao = 0.0;
    int y_2 = int(0);
    int x_2 = (int)0;
    float3 c_1 = (float3)0;

    float4 s_2 = src.SampleLevel(bl, i_5.uv, 0.0);
    int2 px = naga_f2i32(i_5.clip_.xy);
    float2 at = ((1.0).xx / float2(NagaDimensions2D(aux)));
    uint2 loop_bound_5 = uint2(4294967295u, 4294967295u);
    bool loop_init_5 = true;
    while(true) {
        if (all(loop_bound_5 == uint2(0u, 0u))) { break; }
        loop_bound_5 -= uint2(loop_bound_5.y == 0u, 1u);
        if (!loop_init_5) {
            int _e49 = y_2;
            y_2 = asint(asuint(_e49) + asuint(int(1)));
        }
        loop_init_5 = false;
        int _e19 = y_2;
        if ((_e19 < int(4))) {
        } else {
            break;
        }
        {
            x_2 = int(0);
            uint2 loop_bound_6 = uint2(4294967295u, 4294967295u);
            bool loop_init_6 = true;
            while(true) {
                if (all(loop_bound_6 == uint2(0u, 0u))) { break; }
                loop_bound_6 -= uint2(loop_bound_6.y == 0u, 1u);
                if (!loop_init_6) {
                    int _e46 = x_2;
                    x_2 = asint(asuint(_e46) + asuint(int(1)));
                }
                loop_init_6 = false;
                int _e24 = x_2;
                if ((_e24 < int(4))) {
                } else {
                    break;
                }
                {
                    float _e27 = ao;
                    int _e31 = x_2;
                    int _e33 = y_2;
                    float4 _e42 = aux.SampleLevel(bl, (i_5.uv + ((float2(float(_e31), float(_e33)) - (1.5).xx) * at)), 0.0);
                    ao = (_e27 + _e42.x);
                }
            }
        }
    }
    float _e51 = ao;
    float _e57 = P.look.z;
    ao = lerp(1.0, (_e51 / 16.0), _e57);
    float _e65 = ao;
    float _e72 = ao;
    c_1 = ((s_2.xyz * (1.0 - (clamp(s_2.w, 0.0, 1.0) * (1.0 - _e65)))) * lerp(1.0, _e72, 0.18));
    float _e81 = P.misc.z;
    if ((_e81 > 0.5)) {
        float3 _e84 = c_1;
        float4 _e89 = aux3_.SampleLevel(bl, i_5.uv, 0.0);
        c_1 = (_e84 + _e89.xyz);
    }
    float3 _e92 = c_1;
    float _e96 = P.look.x;
    c_1 = (_e92 * _e96);
    float3 _e98 = c_1;
    float4 _e103 = aux2_.SampleLevel(bl, i_5.uv, 0.0);
    float _e108 = P.look.y;
    c_1 = (_e98 + (_e103.xyz * _e108));
    float2 q_1 = ((i_5.uv - (0.5).xx) * float2(1.0, 0.8));
    float3 _e119 = c_1;
    float _e123 = P.look.w;
    c_1 = (_e119 * (1.0 - (_e123 * smoothstep(0.18, 0.85, (dot(q_1, q_1) * 2.4)))));
    float3 _e134 = c_1;
    const float3 _e137 = tone((_e134 * 1.15));
    c_1 = _e137;
    float3 _e138 = c_1;
    float g = dot(_e138, float3(0.3, 0.55, 0.15));
    float3 _e144 = c_1;
    float _e149 = P.misc.y;
    c_1 = lerp(_e144, (g).xxx, _e149);
    float3 _e151 = c_1;
    float _e157 = P.misc.x;
    c_1 = lerp(_e151, (0.0).xxx, _e157);
    float _e164 = P.proj.w;
    float n_1 = (frac((sin(dot((i_5.clip_.xy + ((frac(_e164) * 91.7)).xx), float2(12.9898, 78.233))) * 43758.547)) - 0.5);
    float3 _e180 = c_1;
    float3 e = (pow(_e180, (0.45454547).xxx) + ((n_1 * 0.011)).xxx);
    return float4(pow(max(e, (0.0).xxx), (2.2).xxx), 1.0);
}
