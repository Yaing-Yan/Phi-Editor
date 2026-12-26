import MetalKit
import simd
import SwiftUI
import UIKit
import EditorCore

/// One vertex of a chart quad.
struct ChartVertex {
    var position: SIMD2<Float>
    var uv: SIMD2<Float>
    var color: SIMD4<Float>
}

/// Metal renderer for the chart preview and the full-screen play view.
///
/// Geometry is produced on the CPU from the core snapshot: the snapshot already
/// resolved every transform, so the renderer only converts chart space to clip
/// space (`y * aspect`) and emits quads. This keeps one authoritative
/// evaluation for preview, timeline, play and immersive modes.
final class ChartRenderer: NSObject, MTKViewDelegate {
    let device: MTLDevice
    private let queue: MTLCommandQueue
    private var pipeline: MTLRenderPipelineState?
    private var vertexBuffer: MTLBuffer?
    private var vertices: [ChartVertex] = []
    private var textures: [String: MTLTexture] = [:]
    private var whiteTexture: MTLTexture?

    /// Latest evaluated chart state.
    var snapshot: Snapshot?
    /// Stage aspect ratio (`width / height`).
    var aspect: Float = 16.0 / 9.0
    /// Background dim from `info.yml`.
    var backgroundDim: Double = 0.6
    /// Background illustration, if the package has one.
    var backgroundImage: UIImage?
    /// Highlighted note / line.
    var selection: SelectionRef?
    /// Lines hidden by the "solo" editor toggle.
    var hiddenLines: Set<Int> = []
    /// Draw the judge-line texture even when alpha is 1.
    var showLines = true
    /// Chart-space cursor for editor helpers (block drawing).
    var ghostRect: CGRect?

    /// Where the background image lives, so it can be reloaded on change.
    private var backgroundTexture: MTLTexture?
    /// Frame count per decoded GIF texture (keyed by the package path).
    private var gifFrameCounts: [String: Int] = [:]
    /// Post-processing state (built-in shaders ported to Metal).
    private var fxPipelines: [String: MTLRenderPipelineState] = [:]
    private var fxPassThrough: MTLRenderPipelineState?
    private var offscreenA: MTLTexture?
    private var offscreenB: MTLTexture?
    private var offscreenSize = SIMD2<Int>(0, 0)

    init?(device: MTLDevice) {
        guard let queue = device.makeCommandQueue() else { return nil }
        self.device = device
        self.queue = queue
        super.init()
        buildPipeline()
        whiteTexture = makeSolidTexture(color: SIMD4<Float>(1, 1, 1, 1))
        buildProceduralTextures()
        buildEffects()
    }

    // MARK: - GIF

    /// Decode a GIF into per-frame textures keyed `gif:<name>:<index>`.
    func loadGif(name: String, data: Data) {
        guard let source = CGImageSourceCreateWithData(data as CFData, nil) else { return }
        let count = CGImageSourceGetCount(source)
        guard count > 0 else { return }
        let loader = MTKTextureLoader(device: device)
        var frames = 0
        for index in 0..<count {
            guard let image = CGImageSourceCreateImageAtIndex(source, index, nil) else { continue }
            let options: [MTKTextureLoader.Option: Any] = [.SRGB: false, .origin: MTKTextureLoader.Origin.topLeft]
            if let texture = try? loader.newTexture(cgImage: image, options: options) {
                textures["gif:\(name):\(frames)"] = texture
                frames += 1
            }
        }
        gifFrameCounts[name] = frames
    }

    // MARK: - Setup

    private static let shaderSource = """
    #include <metal_stdlib>
    using namespace metal;

    struct VertexIn {
        float2 position;
        float2 uv;
        float4 color;
    };

    struct VertexOut {
        float4 position [[position]];
        float2 uv;
        float4 color;
    };

    vertex VertexOut chart_vertex(const device VertexIn *vertices [[buffer(0)]], uint vid [[vertex_id]]) {
        VertexOut out;
        out.position = float4(vertices[vid].position, 0.0, 1.0);
        out.uv = vertices[vid].uv;
        out.color = vertices[vid].color;
        return out;
    }

    fragment float4 chart_fragment(VertexOut in [[stage_in]], texture2d<float> tex [[texture(0)]]) {
        constexpr sampler s(coord::normalized, filter::linear, address::clamp_to_edge);
        float4 sampled = tex.sample(s, in.uv);
        return sampled * in.color;
    }
    """

    private func buildPipeline() {
        do {
            let library = try device.makeLibrary(source: Self.shaderSource, options: nil)
            let descriptor = MTLRenderPipelineDescriptor()
            descriptor.vertexFunction = library.makeFunction(name: "chart_vertex")
            descriptor.fragmentFunction = library.makeFunction(name: "chart_fragment")
            descriptor.colorAttachments[0].pixelFormat = .bgra8Unorm
            descriptor.colorAttachments[0].isBlendingEnabled = true
            descriptor.colorAttachments[0].rgbBlendOperation = .add
            descriptor.colorAttachments[0].alphaBlendOperation = .add
            descriptor.colorAttachments[0].sourceRGBBlendFactor = .sourceAlpha
            descriptor.colorAttachments[0].destinationRGBBlendFactor = .oneMinusSourceAlpha
            descriptor.colorAttachments[0].sourceAlphaBlendFactor = .one
            descriptor.colorAttachments[0].destinationAlphaBlendFactor = .oneMinusSourceAlpha
            pipeline = try device.makeRenderPipelineState(descriptor: descriptor)
        } catch {
            pipeline = nil
        }
    }

    private func makeSolidTexture(color: SIMD4<Float>) -> MTLTexture? {
        let descriptor = MTLTextureDescriptor.texture2DDescriptor(pixelFormat: .rgba8Unorm, width: 1, height: 1, mipmapped: false)
        guard let texture = device.makeTexture(descriptor: descriptor) else { return nil }
        var pixel = [
            UInt8(color.x * 255), UInt8(color.y * 255), UInt8(color.z * 255), UInt8(color.w * 255)
        ]
        texture.replace(region: MTLRegionMake2D(0, 0, 1, 1), mipmapLevel: 0, withBytes: &pixel, bytesPerRow: 4)
        return texture
    }

    /// Procedural note textures so the editor has no external art dependency.
    private func buildProceduralTextures() {
        textures["note.tap"] = makeShapeTexture { ctx, size in
            let rect = CGRect(x: size * 0.18, y: size * 0.32, width: size * 0.64, height: size * 0.36)
            let path = UIBezierPath(roundedRect: rect, cornerRadius: size * 0.10)
            UIColor.white.setFill()
            path.fill()
        }
        textures["note.drag"] = makeShapeTexture { ctx, size in
            let rect = CGRect(x: size * 0.28, y: size * 0.38, width: size * 0.44, height: size * 0.24)
            let path = UIBezierPath(roundedRect: rect, cornerRadius: size * 0.12)
            UIColor.white.setFill()
            path.fill()
        }
        textures["note.flick"] = makeShapeTexture { ctx, size in
            let path = UIBezierPath()
            path.move(to: CGPoint(x: size * 0.15, y: size * 0.70))
            path.addLine(to: CGPoint(x: size * 0.50, y: size * 0.18))
            path.addLine(to: CGPoint(x: size * 0.85, y: size * 0.70))
            path.close()
            UIColor.white.setFill()
            path.fill()
        }
        textures["note.hold"] = makeShapeTexture { ctx, size in
            let rect = CGRect(x: size * 0.30, y: 0, width: size * 0.40, height: size)
            UIColor.white.setFill()
            UIBezierPath(rect: rect).fill()
        }
        textures["line"] = makeShapeTexture { ctx, size in
            let rect = CGRect(x: 0, y: size * 0.46, width: size, height: size * 0.08)
            UIColor.white.setFill()
            UIBezierPath(rect: rect).fill()
        }
        textures["block"] = whiteTexture
    }

    private func makeShapeTexture(_ draw: (CGContext, CGFloat) -> Void) -> MTLTexture? {
        let size: CGFloat = 128
        let renderer = UIGraphicsImageRenderer(size: CGSize(width: size, height: size))
        let image = renderer.image { ctx in
            draw(ctx.cgContext, size)
        }
        return texture(from: image)
    }

    func texture(from image: UIImage) -> MTLTexture? {
        guard let cgImage = image.cgImage else { return nil }
        let descriptor = MTLTextureDescriptor.texture2DDescriptor(
            pixelFormat: .rgba8Unorm,
            width: cgImage.width,
            height: cgImage.height,
            mipmapped: false
        )
        guard let texture = device.makeTexture(descriptor: descriptor) else { return nil }
        let width = cgImage.width
        let height = cgImage.height
        var data = [UInt8](repeating: 0, count: width * height * 4)
        let colorSpace = CGColorSpaceCreateDeviceRGB()
        guard let context = CGContext(
            data: &data,
            width: width,
            height: height,
            bitsPerComponent: 8,
            bytesPerRow: width * 4,
            space: colorSpace,
            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
        ) else { return nil }
        context.draw(cgImage, in: CGRect(x: 0, y: 0, width: width, height: height))
        texture.replace(
            region: MTLRegionMake2D(0, 0, width, height),
            mipmapLevel: 0,
            withBytes: data,
            bytesPerRow: width * 4
        )
        return texture
    }

    func setBackground(_ image: UIImage?) {
        backgroundImage = image
        backgroundTexture = image.flatMap { texture(from: $0) }
    }

    // MARK: - Geometry

    private func clipPoint(_ x: Double, _ y: Double) -> SIMD2<Float> {
        SIMD2<Float>(Float(x), Float(y * Double(aspect)))
    }

    private func appendQuad(center: SIMD2<Float>, half: SIMD2<Float>, rotation: Float, color: SIMD4<Float>, texture: String) {
        let c = cos(rotation)
        let s = sin(rotation)
        let corners = [
            SIMD2<Float>(-half.x, -half.y),
            SIMD2<Float>(half.x, -half.y),
            SIMD2<Float>(-half.x, half.y),
            SIMD2<Float>(half.x, half.y),
        ].map { p in
            SIMD2<Float>(center.x + p.x * c - p.y * s, center.y + p.x * s + p.y * c)
        }
        let uvs: [SIMD2<Float>] = [
            SIMD2<Float>(0, 1), SIMD2<Float>(1, 1), SIMD2<Float>(0, 0), SIMD2<Float>(1, 0)
        ]
        _ = texture
        // Two triangles: 0,1,2 and 2,1,3.
        for index in [0, 1, 2, 2, 1, 3] {
            vertices.append(ChartVertex(position: corners[index], uv: uvs[index], color: color))
        }
    }

    private func appendRect(min: SIMD2<Float>, max: SIMD2<Float>, color: SIMD4<Float>, texture: String) {
        let center = (min + max) * 0.5
        let half = (max - min) * 0.5
        appendQuad(center: center, half: half, rotation: 0, color: color, texture: texture)
    }

    /// Build the frame's vertex list grouped by texture.
    private func buildVertices() -> [(String, Int, Int)] {
        vertices.removeAll(keepingCapacity: true)
        guard let snapshot else { return [] }
        var batches: [(String, Int, Int)] = []

        // Background quad (dim layer).
        if backgroundTexture != nil {
            let start = vertices.count
            appendRect(min: SIMD2<Float>(-1, -1), max: SIMD2<Float>(1, 1), color: SIMD4<Float>(1, 1, 1, 1), texture: "bg")
            batches.append(("bg", start, vertices.count - start))
        }

        // Block areas.
        for block in snapshot.blocks where block.visible && block.alpha > 0.001 {
            let center = clipPoint(block.x, block.y)
            let half = SIMD2<Float>(Float(block.halfX), Float(block.halfY * Double(aspect)))
            let tint: SIMD4<Float> = block.subtract
                ? SIMD4<Float>(0.15, 0.45, 0.95, Float(block.alpha) * 0.55)
                : SIMD4<Float>(0.95, 0.25, 0.30, Float(block.alpha) * 0.45)
            let start = vertices.count
            appendQuad(center: center, half: half, rotation: Float(block.rotation * .pi / 180), color: tint, texture: "block")
            batches.append(("block", start, vertices.count - start))
        }

        // Judge lines.
        if showLines {
            for line in snapshot.lines where line.visible && !hiddenLines.contains(line.index) {
                let center = clipPoint(line.x, line.y)
                let half = SIMD2<Float>(Float(line.scaleX) * 1.0, 0.02 * Float(line.scaleY))
                let color = SIMD4<Float>(
                    Float(line.color.first ?? 1),
                    Float(line.color.count > 1 ? line.color[1] : 1),
                    Float(line.color.count > 2 ? line.color[2] : 1),
                    Float(line.alpha)
                )
                // A GIF line draws the frame selected by gifEvents progress.
                var textureKey = "line"
                if line.isGif, let count = gifFrameCounts[line.texture], count > 0 {
                    let index = min(count - 1, max(0, Int(line.gif * Double(count))))
                    textureKey = "gif:\(line.texture):\(index)"
                }
                let start = vertices.count
                appendQuad(center: center, half: half, rotation: Float(line.rotation * .pi / 180), color: color, texture: textureKey)
                batches.append((textureKey, start, vertices.count - start))
            }
        }

        // Notes: holds first so heads sit on top.
        let sorted = snapshot.notes.filter { $0.visible && $0.alpha > 0.001 }
        for note in sorted where note.isHold {
            let bottom = clipPoint(note.x, note.y)
            let top = clipPoint(note.x, note.holdEndY)
            let minY = min(bottom.y, top.y)
            let maxY = max(bottom.y, top.y)
            let width = Float(note.scaleX) * 0.055
            let tint = SIMD4<Float>(
                Float(note.tint.first ?? 1),
                Float(note.tint.count > 1 ? note.tint[1] : 1),
                Float(note.tint.count > 2 ? note.tint[2] : 1),
                Float(note.alpha) * 0.85
            )
            let start = vertices.count
            appendRect(min: SIMD2<Float>(bottom.x - width, minY), max: SIMD2<Float>(bottom.x + width, maxY), color: tint, texture: "note.hold")
            batches.append(("note.hold", start, vertices.count - start))
        }

        for note in sorted {
            let center = clipPoint(note.x, note.y)
            let half = SIMD2<Float>(Float(note.scaleX) * 0.05, 0.03 * Float(note.scaleY))
            let tint = SIMD4<Float>(
                Float(note.tint.first ?? 1),
                Float(note.tint.count > 1 ? note.tint[1] : 1),
                Float(note.tint.count > 2 ? note.tint[2] : 1),
                Float(note.alpha)
            )
            var color = tint
            if let selection, selection.note?.line == note.line, selection.note?.index == note.index {
                color = SIMD4<Float>(0.25, 0.85, 0.95, Float(note.alpha))
            }
            let textureName = "note." + note.kind
            let start = vertices.count
            appendQuad(center: center, half: half, rotation: Float(note.rotation * .pi / 180), color: color, texture: textureName)
            batches.append((textureName, start, vertices.count - start))
        }

        // Block-drawing ghost rect.
        if let ghostRect {
            let start = vertices.count
            appendRect(
                min: clipPoint(ghostRect.minX, ghostRect.minY),
                max: clipPoint(ghostRect.maxX, ghostRect.maxY),
                color: SIMD4<Float>(0.25, 0.85, 0.95, 0.25),
                texture: "block"
            )
            batches.append(("block", start, vertices.count - start))
        }

        return batches
    }

    private func texture(named name: String) -> MTLTexture? {
        if name == "bg" { return backgroundTexture }
        return textures[name] ?? whiteTexture
    }

    // MARK: - MTKViewDelegate

    func mtkView(_ view: MTKView, drawableSizeWillChange size: CGSize) {
        ensureOffscreen(SIMD2<Int>(Int(size.width), Int(size.height)))
    }

    func draw(in view: MTKView) {
        guard let drawable = view.currentDrawable,
              let descriptor = view.currentRenderPassDescriptor,
              let commandBuffer = queue.makeCommandBuffer()
        else { return }

        let activeEffects = (snapshot?.effects ?? []).filter { $0.active }
        let useEffects = !activeEffects.isEmpty && fxPassThrough != nil

        if useEffects, let a = offscreenA, let b = offscreenB {
            // 1. Scene into offscreen A.
            let scene = MTLRenderPassDescriptor()
            scene.colorAttachments[0].texture = a
            scene.colorAttachments[0].loadAction = .clear
            scene.colorAttachments[0].storeAction = .store
            scene.colorAttachments[0].clearColor = MTLClearColor(red: 0, green: 0, blue: 0, alpha: 0)
            if let enc = commandBuffer.makeRenderCommandEncoder(descriptor: scene) {
                encodeScene(into: enc)
                enc.endEncoding()
            }
            // 2. One full-screen pass per active effect (ping-pong).
            var input = a
            var output = b
            let resolution = SIMD2<Float>(Float(view.drawableSize.width), Float(view.drawableSize.height))
            for effect in activeEffects {
                guard let pipeline = fxPipelines[effect.name] else { continue }
                let desc = MTLRenderPassDescriptor()
                desc.colorAttachments[0].texture = output
                desc.colorAttachments[0].loadAction = .clear
                desc.colorAttachments[0].storeAction = .store
                desc.colorAttachments[0].clearColor = MTLClearColor(red: 0, green: 0, blue: 0, alpha: 0)
                guard let enc = commandBuffer.makeRenderCommandEncoder(descriptor: desc) else { continue }
                enc.setRenderPipelineState(pipeline)
                enc.setFragmentTexture(input, index: 0)
                var uniforms = self.uniforms(for: effect, resolution: resolution)
                enc.setFragmentBytes(&uniforms, length: MemoryLayout<FXUniforms>.stride, index: 0)
                enc.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
                enc.endEncoding()
                swap(&input, &output)
            }
            // 3. Present the final texture.
            if let enc = commandBuffer.makeRenderCommandEncoder(descriptor: descriptor), let passthrough = fxPassThrough {
                enc.setRenderPipelineState(passthrough)
                enc.setFragmentTexture(input, index: 0)
                enc.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
                enc.endEncoding()
            }
        } else if let enc = commandBuffer.makeRenderCommandEncoder(descriptor: descriptor) {
            encodeScene(into: enc)
            enc.endEncoding()
        }

        commandBuffer.present(drawable)
        commandBuffer.commit()
    }

    /// Draw the chart geometry with the given encoder.
    private func encodeScene(into encoder: MTLRenderCommandEncoder) {
        guard let pipeline else { return }
        let batches = buildVertices()
        guard !vertices.isEmpty else { return }
        let length = vertices.count * MemoryLayout<ChartVertex>.stride
        if vertexBuffer == nil || (vertexBuffer?.length ?? 0) < length {
            vertexBuffer = device.makeBuffer(length: max(length, 4096), options: .storageModeShared)
        }
        guard let buffer = vertexBuffer else { return }
        vertices.withUnsafeBytes { raw in
            if let base = raw.baseAddress {
                buffer.contents().copyMemory(from: base, byteCount: length)
            }
        }
        encoder.setRenderPipelineState(pipeline)
        encoder.setVertexBuffer(buffer, offset: 0, index: 0)
        for (name, start, count) in batches {
            encoder.setFragmentTexture(texture(named: name), index: 0)
            encoder.drawPrimitives(type: .triangle, vertexStart: start, vertexCount: count)
        }
    }

    // MARK: - Post-processing effects

    private struct FXUniforms {
        var p0 = SIMD4<Float>(0, 0, 0, 0)
        var p1 = SIMD4<Float>(0, 0, 0, 0)
        var p2 = SIMD4<Float>(0, 0, 0, 0)
        var p3 = SIMD4<Float>(0, 0, 0, 0)
        var resolution = SIMD2<Float>(0, 0)
        var time: Float = 0
        var pad: Float = 0
    }

    /// Uniform order of each built-in shader (excluding screenTexture,
    /// screenSize and time, which come from the renderer).
    private static let uniformOrder: [String: [String]] = [
        "grayscale": ["factor"],
        "pixel": ["size"],
        "chromatic": ["sampleCount", "power"],
        "vignette": ["color", "extend", "radius"],
        "noise": ["seed", "power"],
        "fisheye": ["power"],
        "shockwave": ["progress", "centerX", "centerY", "width", "distortion", "expand"],
        "circleBlur": ["size"],
        "radialBlur": ["centerX", "centerY", "power", "sampleCount"],
        "glitch": ["power", "rate", "speed", "blockCount", "colorRate"],
    ]

    private static let fxShaderSource = """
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
            float3 slice = max(float3(1.0 - t, 1.0 - abs(t - 1.0), t - 1.0), 0.0);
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
    """

    private func buildEffects() {
        guard let library = try? device.makeLibrary(source: Self.fxShaderSource, options: nil) else { return }
        let vertex = library.makeFunction(name: "fx_vertex")
        func make(_ name: String) -> MTLRenderPipelineState? {
            guard let fragment = library.makeFunction(name: name) else { return nil }
            let desc = MTLRenderPipelineDescriptor()
            desc.vertexFunction = vertex
            desc.fragmentFunction = fragment
            desc.colorAttachments[0].pixelFormat = .bgra8Unorm
            return try? device.makeRenderPipelineState(descriptor: desc)
        }
        fxPassThrough = make("fx_passthrough")
        for name in Self.uniformOrder.keys {
            if let pipeline = make("fx_\(name)") {
                fxPipelines[name] = pipeline
            }
        }
    }

    /// Pack the effect's uniform values into the fixed-size buffer.
    private func uniforms(for effect: EffectSnapshot, resolution: SIMD2<Float>) -> FXUniforms {
        var u = FXUniforms()
        u.resolution = resolution
        u.time = Float(snapshot?.time ?? 0)
        var flat = [Float](repeating: 0, count: 16)
        var index = 0
        for name in Self.uniformOrder[effect.name] ?? [] {
            guard let uniform = effect.uniforms.first(where: { $0.name == name }) else { continue }
            for value in uniform.values {
                if index < 16 {
                    flat[index] = Float(value)
                    index += 1
                }
            }
        }
        u.p0 = SIMD4<Float>(flat[0], flat[1], flat[2], flat[3])
        u.p1 = SIMD4<Float>(flat[4], flat[5], flat[6], flat[7])
        u.p2 = SIMD4<Float>(flat[8], flat[9], flat[10], flat[11])
        u.p3 = SIMD4<Float>(flat[12], flat[13], flat[14], flat[15])
        return u
    }

    /// (Re)create the offscreen ping-pong targets.
    private func ensureOffscreen(_ size: SIMD2<Int>) {
        if size == offscreenSize, offscreenA != nil { return }
        offscreenSize = size
        let descriptor = MTLTextureDescriptor.texture2DDescriptor(
            pixelFormat: .bgra8Unorm,
            width: max(1, size.x),
            height: max(1, size.y),
            mipmapped: false
        )
        descriptor.usage = [.renderTarget, .shaderRead]
        descriptor.storageMode = .private
        offscreenA = device.makeTexture(descriptor: descriptor)
        offscreenB = device.makeTexture(descriptor: descriptor)
    }
}

/// SwiftUI wrapper around `MTKView`.
struct ChartMetalView: UIViewRepresentable {
    let renderer: ChartRenderer
    let snapshot: Snapshot?
    let aspect: Double

    func makeUIView(context: Context) -> MTKView {
        let view = MTKView(frame: .zero, device: renderer.device)
        view.colorPixelFormat = .bgra8Unorm
        view.framebufferOnly = true
        view.preferredFramesPerSecond = 60
        view.isPaused = false
        view.enableSetNeedsDisplay = false
        view.delegate = renderer
        // Transparent: the background image (drawn by the renderer) and the
        // video layer underneath show through the cleared pixels.
        view.backgroundColor = .clear
        view.isOpaque = false
        view.clearColor = MTLClearColor(red: 0, green: 0, blue: 0, alpha: 0)
        return view
    }

    func updateUIView(_ view: MTKView, context: Context) {
        renderer.snapshot = snapshot
        renderer.aspect = Float(aspect)
        view.setNeedsDisplay()
    }
}
