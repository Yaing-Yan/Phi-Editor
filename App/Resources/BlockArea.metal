#include <metal_stdlib>
using namespace metal;

// Block-area (noise zone) material, ported from Phi-TKC-render-lib
// `prpr/src/core/block_effect.rs` (Phira-Pro `block_shader_full.frag`).
//
// The reference builds fill/edge/glow masks on a CPU grid; here they are
// derived analytically from each rectangle's signed distance with the same
// colour, opacity and displacement constants. This is an approximation of the
// mask rasterisation, not a bit-exact port.

struct BlockZone {
    float4 centerHalf;   // center.xy (chart space), half.xy (chart space)
    float4 params;       // angle (radians), active, ready, opacity
    float4 extra;        // invert, 0, 0, 0
};

struct BlockUniforms {
    float2 resolution;
    float time;
    float aspect;
    int count;
    int pad0;
    int pad1;
    int pad2;
};

struct BlockOut {
    float4 position [[position]];
    float2 uv;
};

vertex BlockOut block_vertex(uint vid [[vertex_id]]) {
    float2 pos[3] = { float2(-1.0, -1.0), float2(3.0, -1.0), float2(-1.0, 3.0) };
    float2 uv[3] = { float2(0.0, 1.0), float2(2.0, 1.0), float2(0.0, -1.0) };
    BlockOut o;
    o.position = float4(pos[vid], 0.0, 1.0);
    o.uv = uv[vid];
    return o;
}

constexpr sampler blockSampler(filter::linear, address::repeat);

constant float3 EDGE_COLOR = float3(1.0, 0.33018857, 0.33018857);
constant float EDGE_OPACITY = 0.8;
constant float3 FILL_COLOR = float3(0.7132075, 0.23549296, 0.23549296);
constant float FILL_STRENGTH = 0.667;
constant float FILL_OPACITY = 0.667;
constant float3 GLOW_COLOR = float3(1.0, 0.17924517, 0.17924517);
constant float GLOW_INTENSITY = 0.8;
constant float3 SPARK_TINT = float3(1.0, 0.28490567, 0.28490567);
constant float SPARK_MAP_OPACITY = 5.69;
constant float SPARK_HUE_SHIFT = 0.2;
constant float SPARK_DISPLACE_INTENSITY = 2.39;
constant float DISPLACE_BLEND_INTENSITY = 0.411;
constant float DISPLACE_SPEED = 1.5;
constant float DISPLACE_STRENGTH = 0.15;
constant float BACKGROUND_PIXEL_SCALE = 6.0;
constant float3 DISABLED_FILL_COLOR = float3(0.497, 0.13766898, 0.13766898);
constant float DISABLED_FILL_OPACITY = 0.4;
constant float3 DISABLED_SPARK_TINT = float3(0.31132078, 0.077830195, 0.077830195);
constant float DISABLED_SPARK_OPACITY = 3.5;
constant float DISABLED_SPARK_INTENSITY = 2.29;
constant float DISABLED_SPEED = 0.3;

// The reference dilates six times with weights k^2.65 (k = 6..1) normalised
// over their sum (~251.6). Pass 0 is the edge ring, passes 1..5 are glow.
static inline float glowWeight(int pass) {
    return pow(float(6 - pass), 2.65) / 251.6;
}

// Chart-space point for a screen uv.
static inline float2 chartPoint(float2 uv, float aspect) {
    return float2(uv.x * 2.0 - 1.0, (1.0 - uv.y * 2.0) / aspect);
}

// One screen pixel in chart units.
static inline float pixelInChart(float2 resolution, float aspect) {
    return max(2.0 / max(resolution.x, 1.0), 2.0 / max(resolution.y * aspect, 1.0));
}

// Signed distance to a rotated rectangle in chart space; negative inside.
static inline float zoneDistance(float2 p, BlockZone z) {
    float2 d = p - z.centerHalf.xy;
    float a = z.params.x;
    float c = cos(a);
    float s = sin(a);
    float2 local = float2(c * d.x + s * d.y, -s * d.x + c * d.y);
    float2 q = abs(local) - z.centerHalf.zw;
    return length(max(q, float2(0.0))) + min(max(q.x, q.y), 0.0);
}

fragment float4 block_fragment(
    BlockOut in [[stage_in]],
    constant BlockUniforms &u [[buffer(0)]],
    const device BlockZone *zones [[buffer(1)]],
    texture2d<float> scene [[texture(0)]],
    texture2d<float> noiseTex [[texture(1)]],
    texture2d<float> sparkTex [[texture(2)]]
) {
    float2 p = chartPoint(in.uv, u.aspect);
    float ring = 4.0 * pixelInChart(u.resolution, u.aspect);

    float fill = 0.0;
    float edge = 0.0;
    float glow = 0.0;
    float disabled = 0.0;
    float readyCoverage = 0.0;
    bool activeNormal = false;
    bool activeSubtract = false;
    bool disabledNormal = false;
    bool disabledSubtract = false;
    bool readyNormal = false;
    bool readySubtract = false;

    for (int i = 0; i < u.count; i++) {
        BlockZone z = zones[i];
        if (z.params.w <= 0.0001) { continue; }
        float d = zoneDistance(p, z);
        bool invert = z.extra.x > 0.5;
        bool isActive = z.params.y > 0.5;
        bool isReady = z.params.z > 0.5;

        float inside = 1.0 - smoothstep(-ring * 0.5, ring * 0.5, d);
        if (invert) {
            inside = 1.0 - inside;
        }

        if (isActive) {
            if (invert) { activeSubtract = !activeSubtract; } else { activeNormal = true; }
            float w = z.params.w;
            fill = max(fill, inside * w);
            // First ring just outside the interior.
            float outer1 = 1.0 - smoothstep(ring * 0.5, ring * 1.5, d);
            float ring1 = max(0.0, outer1 - inside);
            if (invert) { ring1 = -ring1; }
            edge = max(edge, max(0.0, ring1) * w);
            float g = 0.0;
            for (int k = 2; k <= 6; k++) {
                float outer = 1.0 - smoothstep(ring * (float(k) - 0.5), ring * (float(k) + 0.5), d);
                float ringK = max(0.0, outer - inside);
                if (invert) { ringK = -ringK; }
                g += glowWeight(k - 1) * max(0.0, ringK);
            }
            glow = max(glow, g * w);
        } else {
            if (isReady) {
                if (invert) { readySubtract = !readySubtract; } else { readyNormal = true; }
                readyCoverage = max(readyCoverage, inside * z.params.w);
            }
            if (invert) { disabledSubtract = !disabledSubtract; } else { disabledNormal = true; }
            disabled = max(disabled, inside * z.params.w);
        }
    }

    bool activeMask = activeNormal != activeSubtract;
    bool disabledMask = disabledNormal != disabledSubtract;
    bool readyOn = readyNormal != readySubtract;

    float3 result = float3(0.0);
    float outAlpha = 0.0;

    if (disabledMask && disabled > 0.0001) {
        float2 fieldUV = in.uv;
        float2 dir = normalize(float2(1.0, 1.0));
        float dt = (u.time / 20.0) * DISABLED_SPEED;
        float2 disabledUV = fieldUV * float2(0.5, 0.2);
        float dA = noiseTex.sample(blockSampler, disabledUV + dir * dt).x;
        float dB = noiseTex.sample(blockSampler, disabledUV + float2(-dir.y, dir.x) * dt).x;
        float avgD = (dA + dB) * 0.5;
        float2 offset = dir * (dA - 0.5) + float2(-dir.y, dir.x) * (dB - 0.5);
        float spark = sparkTex.sample(blockSampler, fieldUV * float2(3.0, 1.2) + offset * DISABLED_SPARK_INTENSITY).x;
        float3 col = DISABLED_FILL_COLOR * DISABLED_FILL_OPACITY;
        col += avgD * spark * DISABLED_SPARK_TINT * DISABLED_SPARK_OPACITY;
        result = col * disabled;
        outAlpha = 1.0;
    }

    if (activeMask && (fill + edge + glow) > 0.0001) {
        float2 fieldUV = in.uv;
        float2 sceneUV = fieldUV;
        float2 displaceUV = fieldUV * float2(0.8, 0.3);
        float2 sparkUV = fieldUV * float2(3.0, 1.2);
        float edgePlusFill = edge + fill;
        float edgeA = edge * EDGE_OPACITY;
        float glowW = glow * (1.0 - edgePlusFill);
        float glowTerm = glowW * GLOW_INTENSITY;

        float2 dir = normalize(float2(1.0, 1.0));
        float dt = (u.time / 20.0) * DISPLACE_SPEED;
        float scale = max(BACKGROUND_PIXEL_SCALE, 1.0);
        float2 dispA = displaceUV + dir * dt;
        float2 dispB = displaceUV + float2(-dir.y, dir.x) * dt;
        float2 snapA = (floor(dispA * u.resolution / scale) * scale + scale * 0.5) / u.resolution;
        float2 snapB = (floor(dispB * u.resolution / scale) * scale + scale * 0.5) / u.resolution;
        float dA = noiseTex.sample(blockSampler, snapA).x;
        float dB = noiseTex.sample(blockSampler, snapB).x;
        float avgD = (dA + dB) * 0.5;
        float2 off = dir * (dA - 0.5) + float2(-dir.y, dir.x) * (dB - 0.5);

        float2 scenePx = (floor(sceneUV * u.resolution / scale) * scale + scale * 0.5) / u.resolution;
        float2 sceneUv = off * DISPLACE_STRENGTH + scenePx;
        float2 sparkUv = off * SPARK_DISPLACE_INTENSITY + sparkUV;

        float sparkV = sparkTex.sample(blockSampler, sparkUv).x;
        float3 sparkCol = float3(sparkV) * SPARK_TINT;
        float3 sceneCol = scene.sample(blockSampler, sceneUv).xyz;
        float3 sparkTerm = avgD * sparkCol;
        float3 sparkScaled = sparkTerm * SPARK_MAP_OPACITY;

        // RGB -> HSV of the scene colour (official ActiveBlock hue shift).
        float pick = (sceneCol.y >= sceneCol.z) ? 1.0 : 0.0;
        float2 t2 = pick * (sceneCol.yz + float2(-sceneCol.z, -sceneCol.y)) + sceneCol.zy;
        float2 t3 = pick * float2(1.0, -1.0) + float2(-1.0, 0.666666687);
        float pick2 = (sceneCol.x >= t2.x) ? 1.0 : 0.0;
        float3 t7 = float3(-t2.x, -t2.y, -t3.y);
        float t8x = sceneCol.x + t7.x;
        float3 t8yzw = float3(t2.y, t3.x, t2.x) + float3(t7.y, t7.z, -sceneCol.x);
        float3 t21 = pick2 * float3(t8x, t8yzw.x, t8yzw.y) + float3(t2.x, t2.y, t3.y);
        float t5x = pick2 * t8yzw.z + sceneCol.x;
        float mn = min(t21.y, t5x);
        float delta = t21.x - mn;
        float maxc = t5x - t21.y;
        float hue = sparkScaled.x * SPARK_HUE_SHIFT + abs(maxc / (delta * 6.0 + 1.00000001e-10) + t21.z);
        float sat = sparkScaled.y * SPARK_HUE_SHIFT + delta / (t21.x + 1.00000001e-10);
        float val = sparkScaled.z * SPARK_HUE_SHIFT + t21.x;

        float3 hsv = fract(float3(hue) + float3(1.0, 0.666666687, 0.333333343));
        hsv = hsv * 6.0 - 3.0;
        hsv = clamp(abs(hsv) - 1.0, 0.0, 1.0) - 1.0;
        float3 c1 = float3(sat) * hsv + 1.0;
        float3 c2 = c1 * val;
        float3 c3 = c2 * 2.0;
        float3 c4 = sparkScaled * c3;
        float3 c5 = (-val) * c1 + 1.0;
        c5 = c5 * 2.0;
        float3 c6 = (-sparkTerm) * SPARK_MAP_OPACITY + 1.0;
        c6 = (-c5) * c6 + 1.0;
        float3 sel = step(float3(0.5), c2);
        float3 sparkOut = clamp(sel * ((-c3) * sparkScaled + c6) + c4, 0.0, 1.0);

        float3 fillBase = (-avgD) * DISPLACE_BLEND_INTENSITY + FILL_COLOR;
        float3 fillCol = FILL_STRENGTH * (sparkOut - fillBase) + fillBase;
        float3 edgeGlow = glowTerm * GLOW_COLOR + EDGE_COLOR * edgeA;
        float3 outCol = fillCol * fill + edgeGlow;
        float outA = min(glowW * GLOW_INTENSITY + (fill * FILL_OPACITY + edgeA), 1.0);

        result = outCol + result * (1.0 - outA);
        outAlpha = max(outAlpha, outA);
    }

    if (readyOn && readyCoverage > 0.0001) {
        float shine = (sin(u.time * 37.9) * 0.5 + 1.0) * 0.12;
        result += float3(shine * readyCoverage);
        outAlpha = max(outAlpha, readyCoverage);
    }

    if (outAlpha <= 0.0001) {
        discard_fragment();
    }
    return float4(result, clamp(outAlpha, 0.0, 1.0));
}
