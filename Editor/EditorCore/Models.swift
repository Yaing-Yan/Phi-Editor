import Foundation

/// `info.yml` metadata as summarised by the core.
public struct ChartSummary: Codable, Equatable, Sendable {
    public var format: String
    public var name: String
    public var level: String
    public var charter: String
    public var composer: String
    public var illustrator: String
    public var music: String
    public var illustration: String
    public var chart: String
    public var difficulty: Double
    public var offset: Double
    public var aspectRatio: Double
    public var backgroundDim: Double
    public var lineLength: Double
    public var previewStart: Double
    public var previewEnd: Double?
    public var tags: [String]
    public var intro: String
    public var unlockVideo: String?
    public var holdPartialCover: Bool
    public var judgeLines: Int
    public var notes: Int
    /// `[beat, bpm]` pairs.
    public var bpm: [[Double]]
    public var hasExtra: Bool

    /// True when the chart is a Phigros Official chart.
    public var isOfficial: Bool { format == "phigros" }
    public var isRpe: Bool { format == "rpe" }
    public var isPec: Bool { format == "pec" }

    public var formatLabel: String {
        switch format {
        case "rpe": return "RPE"
        case "phigros": return "Phigros Official"
        case "pec": return "PEC"
        default: return format
        }
    }
}

/// A render-ready evaluation of the chart at one time point.
///
/// Coordinates are chart space (`x`, `y` in `-1...1`); the renderer applies
/// `aspect` so the same snapshot survives a resize.
public struct Snapshot: Codable, Sendable {
    public var time: Double
    public var aspect: Double
    public var beat: Double
    public var bpm: Double
    public var lines: [LineSnapshot]
    public var notes: [NoteSnapshot]
    public var blocks: [BlockSnapshot]
    public var effects: [EffectSnapshot]
    public var videos: [VideoSnapshot]
}

public struct LineSnapshot: Codable, Identifiable, Sendable {
    public var index: Int
    public var name: String
    public var parent: Int?
    public var x: Double
    public var y: Double
    public var rotation: Double
    public var scaleX: Double
    public var scaleY: Double
    public var alpha: Double
    public var texture: String
    public var isGif: Bool
    /// GIF frame progress (0..1) from gifEvents.
    public var gif: Double
    public var text: String
    public var isText: Bool
    public var attachUI: String?
    public var color: [Double]
    public var cover: Bool
    public var zOrder: Int
    public var visible: Bool

    public var id: Int { index }
}

public struct NoteSnapshot: Codable, Identifiable, Sendable {
    public var line: Int
    public var index: Int
    public var kind: String
    public var time: Double
    public var x: Double
    public var y: Double
    public var rotation: Double
    public var alpha: Double
    public var scaleX: Double
    public var scaleY: Double
    public var tint: [Double]
    public var above: Bool
    public var fake: Bool
    public var isHold: Bool
    public var holdEndTime: Double
    public var holdEndX: Double
    public var holdEndY: Double
    public var texture: String
    public var visible: Bool

    public var id: String { "\(line)-\(index)" }
}

public struct BlockSnapshot: Codable, Identifiable, Sendable {
    public var index: Int
    public var x: Double
    public var y: Double
    public var halfX: Double
    public var halfY: Double
    public var rotation: Double
    public var alpha: Double
    public var active: Bool
    public var ready: Bool
    public var subtract: Bool
    public var visible: Bool

    public var id: Int { index }
}

public struct UniformSnapshot: Codable, Sendable {
    public var name: String
    public var values: [Double]
}

public struct EffectSnapshot: Codable, Identifiable, Sendable {
    public var index: Int
    public var name: String
    public var global: Bool
    public var start: Double
    public var end: Double
    public var progress: Double
    public var active: Bool
    public var uniforms: [UniformSnapshot]

    public var id: Int { index }
}

public struct VideoSnapshot: Codable, Identifiable, Sendable {
    public var index: Int
    public var path: String
    public var scale: String
    public var start: Double
    public var alpha: Double
    public var dim: Double
    public var active: Bool

    public var id: Int { index }
}

/// One compatibility finding.
public struct Finding: Codable, Identifiable, Sendable {
    public enum Severity: String, Codable, Sendable {
        case error, warning, info
    }

    public var severity: Severity
    public var code: String
    public var message: String
    public var location: String?

    public var id: String { "\(code)|\(location ?? "")|\(message)" }
}

/// A conversion plan: what a format conversion cannot represent.
public struct ConversionPlan: Codable, Sendable {
    public var target: String
    public var unsupported: [String]
    public var affectedObjects: Int
    public var notes: [String]
}

/// A beat position in the RPE triple form, kept for display and editing.
public struct BeatTriple: Equatable, Sendable {
    public var integer: Int
    public var numerator: Int
    public var denominator: Int

    public init(integer: Int = 0, numerator: Int = 0, denominator: Int = 1) {
        self.integer = integer
        self.numerator = numerator
        self.denominator = max(1, denominator)
    }

    public var beats: Double {
        Double(integer) + Double(numerator) / Double(denominator)
    }

    /// `12:1/4` style display.
    public var display: String {
        if numerator == 0 { return "\(integer)" }
        return "\(integer):\(numerator)/\(denominator)"
    }

    /// Build a triple from a beat value, choosing the smallest denominator
    /// that represents it within tolerance.
    public static func from(beats: Double) -> BeatTriple {
        guard beats.isFinite else { return BeatTriple() }
        let integer = Int(beats.rounded(.down))
        let frac = beats - Double(integer)
        for den in [1, 2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64, 100, 128, 256] {
            let num = Int((frac * Double(den)).rounded())
            if abs(frac * Double(den) - Double(num)) < 1e-9 {
                return BeatTriple(integer: integer, numerator: num, denominator: den).normalised
            }
        }
        return BeatTriple(integer: integer, numerator: 0, denominator: 1)
    }

    public var normalised: BeatTriple {
        var i = integer
        var n = numerator
        var d = max(1, denominator)
        while n >= d { i += 1; n -= d }
        while n < 0 { i -= 1; n += d }
        let g = gcd(n, d)
        if g > 1 { n /= g; d /= g }
        return BeatTriple(integer: i, numerator: n, denominator: d)
    }

    private func gcd(_ a: Int, _ b: Int) -> Int {
        var a = a, b = b
        while b != 0 { let r = a % b; a = b; b = r }
        return a
    }
}

/// Normalised note fields for the inspector (RPE and Official agree on these).
public struct NoteFields: Codable, Equatable, Sendable {
    public var kind: Int
    public var startBeat: Double
    public var endBeat: Double
    public var positionX: Double
    public var above: Bool
    public var fake: Bool
    public var speed: Double
    public var size: Double
    public var alpha: Int
    public var visibleTime: Double
    public var yOffset: Double
    public var judgeArea: Double
    public var hitsound: String?
    public var tint: [Int]?
    /// Official only: absolute time in seconds.
    public var time: Double?

    public var kindLabel: String {
        switch kind {
        case 1: return "Tap"
        case 2: return "Hold"
        case 3: return "Flick"
        case 4: return "Drag"
        default: return "Type \(kind)"
        }
    }
}

/// Normalised judge-line fields for the inspector.
public struct LineFields: Codable, Equatable, Sendable {
    public var name: String
    public var texture: String
    public var father: Int?
    public var bpmfactor: Double
    public var isCover: Bool
    public var zOrder: Int
    public var anchorX: Double
    public var anchorY: Double
    public var rotateWithFather: Bool?
    public var attachUI: String?
    public var isGif: Bool
    public var eventLayers: Int
    public var bpm: Double?
}

public extension ChartSession {
    func note(line: Int, index: Int) throws -> NoteFields {
        let response = try PhiCore.call("get_note", ["line": line, "index": index])
        guard let raw = response["note"] else { throw PhiCoreError.decoding("no note") }
        return try PhiCore.decode(NoteFields.self, from: raw)
    }

    func line(index: Int) throws -> LineFields {
        let response = try PhiCore.call("get_line", ["index": index])
        guard let raw = response["line"] else { throw PhiCoreError.decoding("no line") }
        return try PhiCore.decode(LineFields.self, from: raw)
    }
}

/// One Controls keyframe (the independent variable is the note-to-line
/// distance, not time).
public struct ControlPoint: Codable, Equatable, Sendable {
    public var x: Double
    public var value: Double
    public var easing: Int
}

/// The five RPE control curves of a judge line.
public struct ControlsData: Codable, Equatable, Sendable {
    public var alpha: [ControlPoint]
    public var size: [ControlPoint]
    public var pos: [ControlPoint]
    public var y: [ControlPoint]
    public var skew: [ControlPoint]

    public subscript(field: String) -> [ControlPoint] {
        switch field {
        case "alpha": return alpha
        case "size": return size
        case "pos": return pos
        case "y": return y
        case "skew": return skew
        default: return []
        }
    }
}

/// A numeric storyboard event (scale, gif progress, incline, paint).
public struct StoryNumber: Codable, Equatable, Sendable {
    public var startBeat: Double
    public var endBeat: Double
    public var start: Double
    public var end: Double
    public var easingType: Int
}

/// A text event.
public struct StoryText: Codable, Equatable, Sendable {
    public var startBeat: Double
    public var endBeat: Double
    public var start: String
    public var end: String
    public var font: String?
    public var easingType: Int
}

/// A colour event.
public struct StoryColor: Codable, Equatable, Sendable {
    public var startBeat: Double
    public var endBeat: Double
    public var start: [Int]
    public var end: [Int]
    public var easingType: Int
}

/// Everything the storyboard tab edits.
public struct StoryboardData: Codable, Equatable, Sendable {
    public var text: [StoryText]
    public var color: [StoryColor]
    public var scaleX: [StoryNumber]
    public var scaleY: [StoryNumber]
    public var gif: [StoryNumber]
    public var incline: [StoryNumber]
    public var paint: [StoryNumber]
}

public extension ChartSession {
    func controls(line: Int) throws -> ControlsData {
        let response = try PhiCore.call("controls", ["line": line])
        var args: [String: Any] = [:]
        for key in ["alpha", "size", "pos", "y", "skew"] {
            args[key] = response[key] ?? []
        }
        let data = try JSONSerialization.data(withJSONObject: args)
        return try JSONDecoder().decode(ControlsData.self, from: data)
    }

    func storyboard(line: Int) throws -> StoryboardData {
        let response = try PhiCore.call("storyboard", ["line": line])
        var args: [String: Any] = [:]
        for key in ["text", "color", "scaleX", "scaleY", "gif", "incline", "paint"] {
            args[key] = response[key] ?? []
        }
        let data = try JSONSerialization.data(withJSONObject: args)
        return try JSONDecoder().decode(StoryboardData.self, from: data)
    }
}

/// Compact view of `extra.json` for the effect/video tabs.
public struct ExtraSummary: Codable, Equatable, Sendable {
    public struct Effect: Codable, Equatable, Identifiable, Sendable {
        public var shader: String
        public var global: Bool
        public var vars: [String]
        public var id: String { "\(shader)|\(global)|\(vars.joined(separator: ","))" }
    }
    public struct Video: Codable, Equatable, Identifiable, Sendable {
        public var path: String
        public var scale: String
        public var id: String { "\(path)|\(scale)" }
    }
    public var effects: [Effect]
    public var videos: [Video]
}

public extension ChartSession {
    func extraSummary() throws -> ExtraSummary {
        let response = try PhiCore.call("extra")
        var args: [String: Any] = [:]
        args["effects"] = response["effects"] ?? []
        args["videos"] = response["videos"] ?? []
        let data = try JSONSerialization.data(withJSONObject: args)
        return try JSONDecoder().decode(ExtraSummary.self, from: data)
    }
}
