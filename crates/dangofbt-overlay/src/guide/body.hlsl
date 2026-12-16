// Matches dangofbt_viewport::shaders::RIGID_MESH_WGSL on a non-sRGB overlay target.
struct Part {
    float4x4 model;
    float3x3 normals;
    float4 base;
    float4 emissive;
};

cbuffer Frame : register(b0) {
    float4x4 view_projection;
    Part parts[61];
};

struct Surface {
    float4 clip : SV_Position;
    float3 normal : NORMAL;
    float2 uv : TEXCOORD;
    nointerpolation float4 base : COLOR0;
    nointerpolation float3 emissive : COLOR1;
};

Surface vs_main(float4 position_part : POSITION, float3 normal : NORMAL, float2 uv : TEXCOORD) {
    Part part = parts[(uint)position_part.w];
    Surface result;
    result.clip = mul(view_projection, mul(part.model, float4(position_part.xyz, 1.0)));
    result.normal = normalize(mul(part.normals, normal));
    result.uv = uv;
    result.base = part.base;
    result.emissive = part.emissive.rgb * part.emissive.a;
    return result;
}

Texture2D paint : register(t0);
SamplerState paint_sampler : register(s0);

float4 ps_main(Surface surface) : SV_Target {
    float3 normal = normalize(surface.normal);
    float3 sky = float3(0.7379104, 0.7912979, 1.0);
    float3 ground = float3(0.01444384, 0.01680738, 0.04231141);
    float3 hemisphere = lerp(ground, sky, 0.5 + 0.5 * normal.y) * 2.2;
    float key = saturate(dot(normal, float3(0.37139068, 0.74278135, 0.557086)));
    float fill = saturate(dot(normal, float3(-0.8017837, 0.26726124, -0.5345225)));
    float3 fill_color = float3(0.13013648, 0.05951124, 0.32314321);
    float3 lambert = (hemisphere + 1.6 * key + fill_color * (0.5 * fill)) * 0.31830989;
    float4 texel = paint.Sample(paint_sampler, surface.uv);
    float3 c = saturate(texel.rgb * (lambert * surface.base.rgb + surface.emissive));
    float3 srgb = c <= 0.0031308 ? c * 12.92 : 1.055 * pow(c, 1.0 / 2.4) - 0.055;
    float alpha = texel.a * surface.base.a;
    return float4(srgb * alpha, alpha);
}
