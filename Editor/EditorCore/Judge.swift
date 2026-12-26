import Foundation

/// A judgement result.
public enum Judgement: String, Codable, Sendable, CaseIterable {
    case perfect
    case good
    case bad
    case miss

    /// Score weight used by the reference scoring formula.
    public var weight: Double {
        switch self {
        case .perfect: return 1.0
        case .good: return 0.65
        case .bad: return 0.0
        case .miss: return 0.0
        }
    }

    public var label: String {
        switch self {
        case .perfect: return "Perfect"
        case .good: return "Good"
        case .bad: return "Bad"
        case .miss: return "Miss"
        }
    }
}

/// Timing and spacing windows.
///
/// Values come from the reference runtime (`prpr/src/judge.rs`):
/// perfect 80 ms, good 160 ms, bad 220 ms, plus a 50 ms anticipation window
/// for touches slightly before the note.
public struct JudgeConfig: Equatable, Sendable {
    public var perfect: Double
    public var good: Double
    public var bad: Double
    public var anticipation: Double
    /// Horizontal tolerance in chart units for a 16:9 stage.
    public var xTolerance: Double
    /// Hold release tolerance.
    public var upTolerance: Double

    public init(
        perfect: Double = 0.08,
        good: Double = 0.16,
        bad: Double = 0.22,
        anticipation: Double = 0.05,
        xTolerance: Double = 0.21 / (16.0 / 9.0) * 2.0,
        upTolerance: Double = 0.05
    ) {
        self.perfect = perfect
        self.good = good
        self.bad = bad
        self.anticipation = anticipation
        self.xTolerance = xTolerance
        self.upTolerance = upTolerance
    }

    public static let standard = JudgeConfig()

    /// Horizontal tolerance scaled for a narrower note (`size` multiplier).
    public func xTolerance(forNoteWidth width: Double) -> Double {
        xTolerance * max(0.2, width)
    }
}

public enum JudgeEngine {
    /// Judgement for a signed time delta (`touch - note`), or `nil` when the
    /// touch is outside every window (the note stays unhit for now).
    public static func judgement(delta: Double, config: JudgeConfig = .standard) -> Judgement? {
        let dt = abs(delta)
        if dt <= config.perfect { return .perfect }
        if dt <= config.good { return .good }
        if dt <= config.bad + (delta < 0 ? config.anticipation : 0) { return .bad }
        return nil
    }

    /// Whether a touch at `x` is close enough to a note at `noteX`.
    public static func isWithinX(_ x: Double, noteX: Double, noteWidth: Double, config: JudgeConfig = .standard) -> Bool {
        abs(x - noteX) <= config.xTolerance(forNoteWidth: noteWidth)
    }

    /// A note that was never hit and is past the window is a miss.
    public static func isMissed(noteTime: Double, now: Double, config: JudgeConfig = .standard) -> Bool {
        now - noteTime > config.bad
    }
}

/// Hold judgement: the head is judged at press time and the tail must stay
/// held until `holdEndTime - upTolerance`.
public struct HoldState: Equatable, Sendable {
    public var note: NoteRefKey
    public var startJudgement: Judgement
    public var holdEndTime: Double
    public var released: Bool

    public init(note: NoteRefKey, startJudgement: Judgement, holdEndTime: Double, released: Bool = false) {
        self.note = note
        self.startJudgement = startJudgement
        self.holdEndTime = holdEndTime
        self.released = released
    }
}

/// Identifies a note without depending on the UI layer.
public struct NoteRefKey: Equatable, Hashable, Sendable {
    public var line: Int
    public var index: Int

    public init(line: Int, index: Int) {
        self.line = line
        self.index = index
    }
}

public enum HoldJudge {
    /// Judgement when a finger is released at `time`.
    ///
    /// Releasing before `holdEndTime - upTolerance` turns the hold into a Bad
    /// (the reference keeps the head judgement otherwise). The returned value
    /// is the judgement to apply to the hold, or `nil` when nothing changes.
    public static func releaseJudgement(time: Double, holdEndTime: Double, start: Judgement, config: JudgeConfig = .standard) -> Judgement? {
        if time >= holdEndTime - config.upTolerance {
            return nil
        }
        // A hold that started as Perfect still counts as Good when released
        // early but not Bad when released just before the end.
        return time >= holdEndTime - config.good ? .good : .bad
    }
}

/// Running score, combo and judgement counts for play mode.
public struct ScoreState: Equatable, Sendable {
    public var perfect = 0
    public var good = 0
    public var bad = 0
    public var miss = 0
    public var combo = 0
    public var maxCombo = 0
    /// Weighted accuracy in `0...1`.
    public var accuracy: Double = 0
    private var weighted = 0.0
    private var judged = 0

    public init() {}

    public var total: Int { perfect + good + bad + miss }

    public mutating func apply(_ judgement: Judgement) {
        switch judgement {
        case .perfect: perfect += 1
        case .good: good += 1
        case .bad: bad += 1
        case .miss: miss += 1
        }
        if judgement == .miss || judgement == .bad {
            combo = 0
        } else {
            combo += 1
            maxCombo = max(maxCombo, combo)
        }
        weighted += judgement.weight
        judged += 1
        accuracy = judged == 0 ? 0 : weighted / Double(judged)
    }

    public mutating func reset() {
        self = ScoreState()
    }
}

/// AutoPlay: pick the note a synthetic touch should hit at `now`.
public enum AutoPlay {
    /// Index of the closest unjudged note within the bad window.
    public static func target(in notes: [NoteSnapshot], now: Double, config: JudgeConfig = .standard) -> Int? {
        var best: (index: Int, distance: Double)?
        for (i, note) in notes.enumerated() where note.visible {
            let d = abs(note.time - now)
            guard d <= config.bad else { continue }
            if best == nil || d < best!.distance {
                best = (i, d)
            }
        }
        return best?.index
    }
}

/// Pure audio-clock arithmetic, kept out of `AVAudioEngine` so it is testable.
public enum AudioClock {
    /// Chart time for a scheduled segment.
    ///
    /// `consumedSamples` is the player node's sample time relative to the
    /// segment start. It is `nil` once the node has finished or the engine
    /// stopped, which must mean "the segment ended", not "go back to the
    /// segment start".
    public static func chartTime(
        startOffset: Double,
        scheduledFrames: Int64,
        sampleRate: Double,
        consumedSamples: Int64?,
        duration: Double
    ) -> Double {
        let scheduled = sampleRate > 0 ? Double(scheduledFrames) / sampleRate : 0
        let consumed = consumedSamples.map { sampleRate > 0 ? Double($0) / sampleRate : 0 } ?? scheduled
        return min(max(0, startOffset + max(0, consumed)), max(duration, startOffset + scheduled))
    }

    /// True once the scheduled segment has played to its end.
    public static func isFinished(
        startOffset: Double,
        scheduledFrames: Int64,
        sampleRate: Double,
        consumedSamples: Int64?,
        duration: Double
    ) -> Bool {
        if startOffset >= duration - 0.01 { return true }
        let scheduled = sampleRate > 0 ? Double(scheduledFrames) / sampleRate : 0
        guard let consumedSamples else { return scheduled > 0 }
        let consumed = sampleRate > 0 ? Double(consumedSamples) / sampleRate : 0
        return consumed >= scheduled - 0.01
    }
}

/// Block-area touch blocking (official `TryGetBlockingBlock`).
///
/// A point is blocked when the even-odd count over the full rects and over the
/// inset rects both come out odd. Normal blocks contribute positively, subtract
/// blocks toggle; the inset is `0.05 * screenHeight`, clamped to 25% of the
/// block's own half-size.
public enum BlockTouch {
    public static let insetLocal: Double = 0.05
    public static let insetRatio: Double = 0.25

    public static func blocked(blocks: [BlockSnapshot], x: Double, y: Double, aspect: Double) -> Bool {
        let inset = insetLocal * 2.0 / max(aspect, 1e-6)
        var normal = false
        var subtract = false
        var insetNormal = false
        var insetSubtract = false
        for b in blocks where b.active && b.visible {
            let rad = b.rotation * .pi / 180
            let dx = x - b.x
            let dy = y - b.y
            let localX = cos(rad) * dx + sin(rad) * dy
            let localY = -sin(rad) * dx + cos(rad) * dy
            let hx = abs(b.halfX)
            let hy = abs(b.halfY)
            guard hx > 1e-6 || hy > 1e-6 else { continue }
            let sign = b.subtract ? 1.0 : -1.0
            // The inset is clamped against the full block size (2 * half).
            let ix = hx * (1.0 + 2.0 * sign * clampInset(inset, 2.0 * hx))
            let iy = hy * (1.0 + 2.0 * sign * clampInset(inset, 2.0 * hy))
            let inside = abs(localX) <= hx && abs(localY) <= hy
            let insideInset = abs(localX) <= ix && abs(localY) <= iy
            if b.subtract {
                subtract = subtract != inside
                insetSubtract = insetSubtract != insideInset
            } else {
                normal = normal || inside
                insetNormal = insetNormal || insideInset
            }
        }
        return (normal != subtract) && (insetNormal != insetSubtract)
    }

    private static func clampInset(_ inset: Double, _ half: Double) -> Double {
        abs(half) < 1e-6 ? insetRatio : min(insetRatio, abs(inset / half))
    }
}
