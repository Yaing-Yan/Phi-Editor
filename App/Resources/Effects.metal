#include <metal_stdlib>
using namespace metal;

struct FXUniforms {
    float4 p0;
    float4 p1;
    float4 p2;
    float4 p3;
    float2 resolution;
    float time;
    float pad;
};

struct FXOut {
    float4 position [[position]];
    float2 uv;
};

vertex FXOut fx_vertex(uint vid [[vertex_id]]) {
    float2 pos[3] = { float2(-1.0, -1.0), float2(3.0, -1.0), float2(-1.0, 3.0) };
    float2 uv[3] = { float2(0.0, 1.0), float2(2.0, 1.0), float2(0.0, -1.0) };
    FXOut o;
    o.position = float4(pos[vid], 0.0, 1.0);
    o.uv = uv[vid];
    return o;
}

fragment float4 fx_passthrough(FXOut in [[stage_in]], texture2d<float> tex [[texture(0)]]) {
    constexpr sampler s(filter::linear, address::clamp_to_edge);
    return tex.sample(s, in.uv);
}

fragment float4 fx_grayscale(FXOut in [[stage_in]], texture2d<float> tex [[texture(0)]], constant FXUniforms &u [[buffer(0)]]) {
    constexpr sampler s(filter::linear, address::clamp_to_edge);
    float4 color = tex.sample(s, in.uv);
    float3 lum = float3(0.299, 0.587, 0.114);
    float3 gray = float3(dot(lum, color.rgb));
    return float4(mix(color.rgb, gray, u.p0.x), color.a);
}

fragment float4 fx_pixel(FXOut in [[stage_in]], texture2d<float> tex [[texture(0)]], constant FXUniforms &u [[buffer(0)]]) {
    constexpr sampler s(filter::linear, address::clamp_to_edge);
    float2 factor = u.resolution / max(u.p0.x, 1.0);
    float x = floor(in.uv.x * factor.x + 0.5) / factor.x;
    float y = floor(in.uv.y * factor.y + 0.5) / factor.y;
    return tex.sample(s, float2(x, y));
}

fragment float4 fx_chromatic(FXOut in [[stage_in]], texture2d<float> tex [[texture(0)]], constant FXUniforms &u [[buffer(0)]]) {
    constexpr sampler s(filter::linear, address::clamp_to_edge);
    int n = max(2, int(u.p0.x));
    float power = u.p0.y;
    float3 sum = float3(0.0);
    float3 c = float3(0.0);
    float2 offset = (in.uv - float2(0.5)) * float2(1.0, -1.0);
    for (int i = 0; i < 64; ++i) {
        if (i >= n) break;
        float t = 2.0 * float(i) / float(n - 1);
        float3 slice = max(float3(1.0 - t, 1.0 - abs(t - 1.0), t - 1.0), float3(0.0));
        sum += slice;
        c += slice * tex.sample(s, in.uv + (t - 1.0) * power * offset).rgb;
    }
    return float4(c / max(sum, float3(0.0001)), 1.0);
}

fragment float4 fx_vignette(FXOut in [[stage_in]], texture2d<float> tex [[texture(0)]], constant FXUniforms &u [[buffer(0)]]) {
    constexpr sampler s(filter::linear, address::clamp_to_edge);
    float2 new_uv = in.uv * (1.0 - in.uv.yx);
    float vig = new_uv.x * new_uv.y * u.p1.y;
    vig = pow(vig, u.p1.x);
    return mix(u.p0, tex.sample(s, in.uv), vig);
}

fragment float4 fx_noise(FXOut in [[stage_in]], texture2d<float> tex [[texture(0)]], constant FXUniforms &u [[buffer(0)]]) {
    constexpr sampler s(filter::linear, address::clamp_to_edge);
    float2 pos = in.uv + float2(u.p0.x, 0.0);
    float2 r = fract(sin(float2(dot(pos, float2(12.9898, 78.233)), dot(pos, float2(-148.998, -65.233)))) * 43758.5453);
    float2 new_uv = in.uv + (r - float2(0.5)) * u.p0.y;
    return tex.sample(s, new_uv);
}

fragment float4 fx_fisheye(FXOut in [[stage_in]], texture2d<float> tex [[texture(0)]], constant FXUniforms &u [[buffer(0)]]) {
    constexpr sampler s(filter::linear, address::clamp_to_edge);
    float aspect = u.resolution.x / max(u.resolution.y, 1.0);
    float2 p = float2(in.uv.x, in.uv.y * u.resolution.y / max(u.resolution.x, 1.0));
    float2 m = float2(0.5, 0.5 / aspect);
    float2 d = p - m;
    float r = sqrt(dot(d, d));
    float new_power = (2.0 * 3.141592 / (2.0 * sqrt(dot(m, m)))) * u.p0.x;
    float bind = new_power > 0.0 ? sqrt(dot(m, m)) : (aspect < 1.0 ? m.x : m.y);
    float2 nuv;
    if (new_power > 0.0) {
        nuv = m + normalize(d) * tan(r * new_power) * bind / tan(bind * new_power);
    } else {
        nuv = m + normalize(d) * atan(r * -new_power * 10.0) * bind / atan(-new_power * bind * 10.0);
    }
    return tex.sample(s, float2(nuv.x, nuv.y * aspect));
}

fragment float4 fx_shockwave(FXOut in [[stage_in]], texture2d<float> tex [[texture(0)]], constant FXUniforms &u [[buffer(0)]]) {
    constexpr sampler s(filter::linear, address::clamp_to_edge);
    float aspect = u.resolution.y / max(u.resolution.x, 1.0);
    float2 center = float2(u.p0.y, (u.p0.z - 0.5) * aspect + 0.5);
    float2 tc = in.uv;
    tc.y = (tc.y - 0.5) * aspect + 0.5;
    float dist = distance(tc, center);
    float progress = max(u.p0.x, 0.0001);
    float width = u.p0.w;
    if (progress - width <= dist && dist <= progress + width) {
        float diff = dist - progress;
        float scale_diff = 1.0 - pow(abs(diff * u.p1.y), u.p1.x);
        float dt = diff * scale_diff;
        float2 dir = normalize(tc - center);
        tc += ((dir * dt) / (progress * max(dist, 0.0001) * 40.0));
        float4 color = tex.sample(s, float2(tc.x, (tc.y - 0.5) / aspect + 0.5));
        color += (color * scale_diff) / (progress * max(dist, 0.0001) * 40.0);
        return color;
    }
    return tex.sample(s, float2(tc.x, (tc.y - 0.5) / aspect + 0.5));
}

fragment float4 fx_circleBlur(FXOut in [[stage_in]], texture2d<float> tex [[texture(0)]], constant FXUniforms &u [[buffer(0)]]) {
    constexpr sampler s(filter::linear, address::clamp_to_edge);
    float4 c = tex.sample(s, in.uv);
    float length = dot(c, c);
    float2 pixel_size = 1.0 / max(u.resolution, float2(1.0));
    int size = int(u.p0.x);
    for (int x = -size; x < size; x++) {
        for (int y = -size; y < size; ++y) {
            if (x * x + y * y > size * size) continue;
            float4 new_c = tex.sample(s, in.uv + pixel_size * float2(x, y));
            float new_length = dot(new_c, new_c);
            if (new_length > length) {
                length = new_length;
                c = new_c;
            }
        }
    }
    return c;
}

fragment float4 fx_radialBlur(FXOut in [[stage_in]], texture2d<float> tex [[texture(0)]], constant FXUniforms &u [[buffer(0)]]) {
    constexpr sampler s(filter::linear, address::clamp_to_edge);
    float2 direction = in.uv - float2(u.p0.x, u.p0.y);
    float3 c = float3(0.0);
    int n = max(1, int(u.p0.w));
    float f = 1.0 / float(n);
    for (int i = 0; i < 64; ++i) {
        if (i >= n) break;
        c += tex.sample(s, in.uv - u.p0.z * direction * float(i)).rgb * f;
    }
    return float4(c, 1.0);
}

fragment float4 fx_glitch(FXOut in [[stage_in]], texture2d<float> tex [[texture(0)]], constant FXUniforms &u [[buffer(0)]]) {
    constexpr sampler s(filter::linear, address::clamp_to_edge);
    float seed = floor(u.time * u.p0.z);
    float r0 = fract(543.2543 * sin(dot(float2(seed, seed), float2(3525.46, -54.3415))));
    float enable_shift = float(r0 < u.p0.y);
    float2 fixed_uv = in.uv;
    float block_seed = floor(in.uv.y * u.p0.w) / u.p0.w + u.time;
    float rb = fract(543.2543 * sin(dot(float2(block_seed, block_seed), float2(3525.46, -54.3415))));
    fixed_uv.x += (rb - 0.5) * u.p0.x * enable_shift;
    float4 pixel_color = tex.sample(s, fixed_uv);
    pixel_color.r = mix(pixel_color.r, tex.sample(s, fixed_uv + float2(u.p1.x, 0.0)).r, enable_shift);
    pixel_color.b = mix(pixel_color.b, tex.sample(s, fixed_uv - float2(u.p1.x, 0.0)).b, enable_shift);
    return pixel_color;
}
