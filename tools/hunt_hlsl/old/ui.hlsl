struct U {
    float4 size;
};

struct UI {
    float2 pos : LOC0;
    float2 uv : LOC1;
    float4 color : LOC2;
    float4 box : LOC3;
};

struct UO {
    float4 clip_ : SV_Position;
    float2 uv : LOC0;
    float4 color : LOC1;
    float4 box : LOC2;
};

cbuffer S : register(b0) { U S; }
Texture2D<float4> atlas : register(t1);
SamplerState nagaSamplerHeap[2048]: register(s0, space0);
SamplerComparisonState nagaComparisonSamplerHeap[2048]: register(s0, space1);
StructuredBuffer<uint> nagaGroup0SamplerIndexArray : register(t0, space255);
static const SamplerState sm = nagaSamplerHeap[nagaGroup0SamplerIndexArray[2]];

struct VertexOutput_vs_ui {
    float2 uv : LOC0;
    float4 color : LOC1;
    float4 box : LOC2;
    float4 clip_ : SV_Position;
};

struct FragmentInput_fs_ui {
    float2 uv_1 : LOC0;
    float4 color_1 : LOC1;
    float4 box_1 : LOC2;
    float4 clip_1 : SV_Position;
};

VertexOutput_vs_ui vs_ui(UI v)
{
    UO o = (UO)0;

    float _e8 = S.size.x;
    float _e19 = S.size.y;
    o.clip_ = float4((((v.pos.x / _e8) * 2.0) - 1.0), (1.0 - ((v.pos.y / _e19) * 2.0)), 0.0, 1.0);
    o.uv = v.uv;
    o.color = v.color;
    o.box = v.box;
    UO _e34 = o;
    const UO uo = _e34;
    const VertexOutput_vs_ui uo_1 = { uo.uv, uo.color, uo.box, uo.clip_ };
    return uo_1;
}

float4 fs_ui(FragmentInput_fs_ui fragmentinput_fs_ui) : SV_Target0
{
    UO i = { float4(fragmentinput_fs_ui.clip_1.xyz, 1.0 / fragmentinput_fs_ui.clip_1.w), fragmentinput_fs_ui.uv_1, fragmentinput_fs_ui.color_1, fragmentinput_fs_ui.box_1 };
    float a = (float)0;

    a = i.color.w;
    float4 _e8 = atlas.SampleLevel(sm, i.uv, 0.0);
    float t = _e8.x;
    if ((i.box.x > 0.0)) {
        float2 q = ((abs(i.uv) - i.box.xy) + (i.box.z).xx);
        float d = ((length(max(q, (0.0).xx)) + min(max(q.x, q.y), 0.0)) - i.box.z);
        float _e36 = a;
        a = (_e36 * (1.0 - smoothstep(-(i.box.w), 0.5, d)));
        float _e45 = a;
        a = (1.0 - pow((1.0 - clamp(_e45, 0.0, 1.0)), 2.2));
    } else {
        float _e55 = a;
        a = (_e55 * pow(t, 0.85));
    }
    float _e61 = a;
    return float4(i.color.xyz, _e61);
}
