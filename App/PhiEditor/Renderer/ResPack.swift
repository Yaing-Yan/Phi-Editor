import Foundation
import Metal
import UIKit

/// The built-in resource pack, matching Phi-TKC's default `nomo` pack.
///
/// `info.yml` is parsed for the atlas sizes so the pack can be swapped later
/// without touching the renderer.
struct ResPackInfo {
    var hitFx: (Int, Int) = (8, 7)
    var holdAtlas: (Int, Int) = (50, 50)
    var hitFxScale: Float = 0.9
    var hitFxDuration: Float = 0.5
    var holdKeepHead = false
    var holdRepeat = false
    var holdCompact = false
    var perfectColor: UInt32 = 0xe1ffec9f
    var goodColor: UInt32 = 0xebb4e1ff

    /// Look for a resource in the `ResPack` folder or flattened at the bundle
    /// root (XcodeGen/Xcode flatten directory resources into the bundle root).
    static func url(_ name: String, _ ext: String, in bundle: Bundle) -> URL? {
        bundle.url(forResource: name, withExtension: ext, subdirectory: "ResPack")
            ?? bundle.url(forResource: name, withExtension: ext)
            ?? bundle.url(forResource: name, withExtension: ext, subdirectory: "Resources/ResPack")
    }

    static func load(from bundle: Bundle) -> ResPackInfo {
        var info = ResPackInfo()
        guard let url = ResPackInfo.url("info", "yml", in: bundle),
              let text = try? String(contentsOf: url, encoding: .utf8)
        else { return info }
        for line in text.split(separator: "\n") {
            let trimmed = line.trimmingCharacters(in: .whitespaces)
            guard let colon = trimmed.firstIndex(of: ":") else { continue }
            let key = trimmed[..<colon].trimmingCharacters(in: .whitespaces)
            let value = trimmed[trimmed.index(after: colon)...].trimmingCharacters(in: .whitespaces)
            func pair(_ raw: String) -> (Int, Int)? {
                let digits = raw
                    .replacingOccurrences(of: "[", with: "")
                    .replacingOccurrences(of: "]", with: "")
                    .split(separator: ",")
                    .compactMap { Int($0.trimmingCharacters(in: .whitespaces)) }
                return digits.count >= 2 ? (digits[0], digits[1]) : nil
            }
            switch key {
            case "hitFx": if let p = pair(value) { info.hitFx = p }
            case "holdAtlas": if let p = pair(value) { info.holdAtlas = p }
            case "hitFxScale": info.hitFxScale = Float(value) ?? info.hitFxScale
            case "hitFxDuration": info.hitFxDuration = Float(value) ?? info.hitFxDuration
            case "holdKeepHead": info.holdKeepHead = value.lowercased() == "true"
            case "holdRepeat": info.holdRepeat = value.lowercased() == "true"
            case "holdCompact": info.holdCompact = value.lowercased() == "true"
            case "colorPerfect": info.perfectColor = UInt32(value.replacingOccurrences(of: "0x", with: ""), radix: 16) ?? info.perfectColor
            case "colorGood": info.goodColor = UInt32(value.replacingOccurrences(of: "0x", with: ""), radix: 16) ?? info.goodColor
            default: break
            }
        }
        return info
    }

    /// `0xAARRGGBB` → float RGBA.
    static func color(_ hex: UInt32) -> SIMD4<Float> {
        let a = Float((hex >> 24) & 0xff) / 255
        let r = Float((hex >> 16) & 0xff) / 255
        let g = Float((hex >> 8) & 0xff) / 255
        let b = Float(hex & 0xff) / 255
        return SIMD4<Float>(r, g, b, a)
    }
}

/// Note style geometry derived from the pack's textures.
struct ResPackStyle {
    var info = ResPackInfo()

    /// Half-width of a note in chart space (`NOTE_WIDTH_RATIO_BASE`).
    static let noteWidthBase: Float = 0.13175016
    /// Half-height for a texture with the given aspect ratio.
    func halfHeight(textureWidth: Int, textureHeight: Int) -> Float {
        let w = max(1, textureWidth)
        return Self.noteWidthBase * Float(textureHeight) / Float(w)
    }
}

/// Loads the built-in pack textures from the app bundle.
final class ResPackTextures {
    let info: ResPackInfo
    private(set) var click: MTLTexture?
    private(set) var drag: MTLTexture?
    private(set) var flick: MTLTexture?
    private(set) var hold: MTLTexture?
    private(set) var hitFx: MTLTexture?
    private let device: MTLDevice

    init(device: MTLDevice, bundle: Bundle = .main) {
        self.device = device
        info = ResPackInfo.load(from: bundle)
        func load(_ name: String) -> MTLTexture? {
            guard let url = ResPackInfo.url(name, "png", in: bundle),
                  let image = UIImage(contentsOfFile: url.path)
            else { return nil }
            return ResPackTextures.makeTexture(device: device, image: image)
        }
        click = load("click")
        drag = load("drag")
        flick = load("flick")
        hold = load("hold")
        hitFx = load("hit_fx")
    }

    /// Upload a `UIImage` as an RGBA8 texture with straight (non-premultiplied)
    /// alpha so the chart shader can tint it.
    static func makeTexture(device: MTLDevice, image: UIImage) -> MTLTexture? {
        guard let cgImage = image.cgImage else { return nil }
        let width = cgImage.width
        let height = cgImage.height
        let descriptor = MTLTextureDescriptor.texture2DDescriptor(
            pixelFormat: .rgba8Unorm, width: width, height: height, mipmapped: false)
        guard let texture = device.makeTexture(descriptor: descriptor) else { return nil }
        var data = [UInt8](repeating: 0, count: width * height * 4)
        let space = CGColorSpaceCreateDeviceRGB()
        guard let context = CGContext(
            data: &data, width: width, height: height, bitsPerComponent: 8,
            bytesPerRow: width * 4, space: space,
            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
        ) else { return nil }
        // CGContext's origin is bottom-left, so a plain draw leaves row 0 at the
        // bottom of the image. Flip it so texture v=0 is the image's top row,
        // which is what the atlas slices assume.
        context.translateBy(x: 0, y: CGFloat(height))
        context.scaleBy(x: 1, y: -1)
        context.draw(cgImage, in: CGRect(x: 0, y: 0, width: width, height: height))
        // Un-premultiply so blending matches Phi-TKC's straight-alpha textures.
        for i in stride(from: 0, to: data.count, by: 4) {
            let a = Int(data[i + 3])
            if a > 0 && a < 255 {
                for c in 0..<3 {
                    data[i + c] = UInt8(min(255, Int(data[i + c]) * 255 / a))
                }
            }
        }
        texture.replace(
            region: MTLRegionMake2D(0, 0, width, height),
            mipmapLevel: 0, withBytes: data, bytesPerRow: width * 4)
        return texture
    }
}
