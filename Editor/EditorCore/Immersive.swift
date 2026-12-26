import Foundation

/// Note kind chosen for immersive recording.
public enum RecordKind: String, Codable, Sendable, CaseIterable {
    case tap, hold, drag, flick

    public var label: String {
        switch self {
        case .tap: return "Tap"
        case .hold: return "Hold"
        case .drag: return "Drag"
        case .flick: return "Flick"
        }
    }
}

/// Recording mode.
public enum RecordMode: String, Codable, Sendable, CaseIterable {
    /// Reproduce the input faithfully: no de-duplication, no quantisation.
    case direct
    /// Skip creating a note when the touch would judge an existing note Perfect.
    case smart

    public var label: String {
        switch self {
        case .direct: return "直接模式"
        case .smart: return "智能模式"
        }
    }
}

/// A note produced by a recording session.
public struct RecordedNote: Equatable, Sendable {
    public var line: Int
    public var kind: RecordKind
    public var beat: Double
    public var endBeat: Double
    public var x: Double
    public var above: Bool
    public var fake: Bool

    public init(line: Int, kind: RecordKind, beat: Double, endBeat: Double? = nil, x: Double, above: Bool = true, fake: Bool = false) {
        self.line = line
        self.kind = kind
        self.beat = beat
        self.endBeat = endBeat ?? beat
        self.x = x
        self.above = above
        self.fake = fake
    }
}

/// What the recorder asks the editor to do.
public enum RecordAction: Equatable, Sendable {
    /// Add this note.
    case create(RecordedNote)
    /// The input hit an existing note perfectly; keep it and create nothing.
    case keepExisting(line: Int, index: Int)
}

/// One recorded touch sample in chart space.
public struct TouchSample: Equatable, Sendable {
    public var time: Double
    public var x: Double
    public var y: Double

    public init(time: Double, x: Double, y: Double) {
        self.time = time
        self.x = x
        self.y = y
    }
}

/// Per-finger recording state.
public struct FingerState: Equatable, Sendable {
    public var id: Int
    public var startTime: Double
    public var startBeat: Double
    public var samples: [TouchSample]
    public var targetLine: Int
    public var recording: Bool
    /// Beat of the next BPM-constrained candidate.
    public var nextCandidateBeat: Double
    /// Whether a note was already created for this touch.
    public var createdAny: Bool
}

/// Recording configuration, mirroring the immersive-mode options.
public struct ImmersiveConfig: Equatable, Sendable {
    public var mode: RecordMode = .smart
    public var kind: RecordKind = .tap
    /// Smart mode only: fill notes while the finger is held.
    public var bpmConstraint: Bool = false
    /// Beat interval between filled candidates (default one beat).
    public var intervalBeats: Double = 1
    /// Length of a filled hold in beats.
    public var holdLengthBeats: Double = 1
    /// Create a chain of holds instead of a single hold on release.
    public var continuousHold: Bool = false
    /// Beat snap for the first note; `nil` keeps the raw beat.
    public var snap: Double? = 1.0 / 4.0
    /// Target judge line.
    public var line: Int = 0
    public var above: Bool = true
    /// Seconds added to every touch time (input calibration).
    public var calibration: Double = 0

    public init() {}
}

/// Immersive recording engine.
///
/// Pure logic: the caller feeds touches and the frame clock, and applies the
/// returned actions to the chart through the core. Every finger is tracked
/// independently, so multi-touch input never shares a cooldown.
public struct ImmersiveRecorder {
    public var config: ImmersiveConfig
    public var tempo: TempoMap
    public private(set) var fingers: [Int: FingerState] = [:]
    public private(set) var createdCount = 0
    public private(set) var keptCount = 0
    /// Existing-note probe used by smart mode: returns the note judged Perfect.
    public var perfectProbe: ((Double, Double, Double) -> (line: Int, index: Int)?)?
    /// Paused recording never fills notes.
    public private(set) var paused = false

    /// Cap for catch-up fills after a long frame; prevents a stall loop.
    private let maxCatchUp = 4096

    public init(config: ImmersiveConfig = ImmersiveConfig(), tempo: TempoMap = TempoMap()) {
        self.config = config
        self.tempo = tempo
    }

    public mutating func pause() { paused = true }

    /// Resume without backfilling the paused range.
    public mutating func resume(beat: Double) {
        paused = false
        for (id, var finger) in fingers {
            finger.nextCandidateBeat = beat + config.intervalBeats
            fingers[id] = finger
        }
    }

    /// Drop all touches, e.g. after a seek.
    public mutating func cancelAll() {
        fingers.removeAll()
    }

    public mutating func cancel(id: Int) {
        fingers.removeValue(forKey: id)
    }

    public mutating func reset() {
        fingers.removeAll()
        createdCount = 0
        keptCount = 0
        paused = false
    }

    private func snap(_ beat: Double) -> Double {
        guard let step = config.snap, step > 0 else { return beat }
        return (beat / step).rounded() * step
    }

    private func adjusted(_ time: Double) -> Double {
        time + config.calibration
    }

    private mutating func note(at beat: Double, x: Double, endBeat: Double? = nil) -> RecordedNote {
        RecordedNote(
            line: config.line,
            kind: config.kind,
            beat: snap(beat),
            endBeat: endBeat.map { snap($0) },
            x: x,
            above: config.above
        )
    }

    // MARK: - Touch lifecycle

    public mutating func touchDown(id: Int, time: Double, x: Double, y: Double) -> [RecordAction] {
        guard !paused else { return [] }
        let t = adjusted(time)
        let beat = tempo.beat(forSeconds: t)
        let state = FingerState(
            id: id,
            startTime: t,
            startBeat: beat,
            samples: [TouchSample(time: t, x: x, y: y)],
            targetLine: config.line,
            recording: true,
            nextCandidateBeat: snap(beat) + config.intervalBeats,
            createdAny: false
        )
        fingers[id] = state

        switch config.kind {
        case .hold:
            // Holds are created on release (single) or by the fill loop.
            return []
        case .tap, .flick:
            if let keep = smartKeep(time: t, x: x, y: y) { return [keep] }
            let n = note(at: beat, x: x)
            markCreated(id)
            return [.create(n)]
        case .drag:
            if let keep = smartKeep(time: t, x: x, y: y) { return [keep] }
            let n = note(at: beat, x: x)
            markCreated(id)
            return [.create(n)]
        }
    }

    public mutating func touchMoved(id: Int, time: Double, x: Double, y: Double) -> [RecordAction] {
        guard !paused, var state = fingers[id] else { return [] }
        let t = adjusted(time)
        state.samples.append(TouchSample(time: t, x: x, y: y))
        fingers[id] = state
        // Drag traces record a note whenever the beat advances by the snap step.
        guard config.kind == .drag, !config.bpmConstraint else { return [] }
        let beat = tempo.beat(forSeconds: t)
        let lastBeat = state.samples.count > 1 ? tempo.beat(forSeconds: state.samples[state.samples.count - 2].time) : beat
        let step = config.snap ?? 0.125
        guard beat - lastBeat >= step else { return [] }
        if let keep = smartKeep(time: t, x: x, y: y) { return [keep] }
        let n = note(at: beat, x: x)
        markCreated(id)
        return [.create(n)]
    }

    public mutating func touchUp(id: Int, time: Double, x: Double, y: Double) -> [RecordAction] {
        guard !paused, let state = fingers.removeValue(forKey: id) else { return [] }
        let t = adjusted(time)
        let beat = tempo.beat(forSeconds: t)
        switch config.kind {
        case .hold:
            if config.bpmConstraint && config.continuousHold {
                // The fill loop already created the holds; nothing on release.
                return []
            }
            if let keep = smartKeep(time: state.startTime, x: state.samples.first?.x ?? x, y: state.samples.first?.y ?? y) {
                return [keep]
            }
            let startBeat = snap(state.startBeat)
            let endBeat = max(snap(beat), startBeat + 0.03125)
            markCreated(id)
            return [.create(RecordedNote(line: config.line, kind: .hold, beat: startBeat, endBeat: endBeat, x: state.samples.first?.x ?? x, above: config.above))]
        case .tap, .flick, .drag:
            return []
        }
    }

    // MARK: - BPM-constrained fill

    /// Advance the clock. Smart mode with `bpmConstraint` fills notes along each
    /// held finger, one per `intervalBeats`, interpolating the finger position
    /// at the candidate time. Missed candidates after a frame drop are filled.
    public mutating func tick(time: Double) -> [RecordAction] {
        guard !paused, config.mode == .smart, config.bpmConstraint, config.kind != .drag else { return [] }
        let now = adjusted(time)
        let nowBeat = tempo.beat(forSeconds: now)
        var actions: [RecordAction] = []
        var steps = 0
        for (id, var state) in fingers {
            while state.nextCandidateBeat <= nowBeat && steps < maxCatchUp {
                steps += 1
                let candidateBeat = state.nextCandidateBeat
                let candidateTime = tempo.seconds(forBeat: candidateBeat)
                let x = interpolateX(state.samples, at: candidateTime)
                if config.kind == .hold && config.continuousHold {
                    if let keep = smartKeep(time: candidateTime, x: x, y: 0) {
                        actions.append(keep)
                    } else {
                        let n = RecordedNote(
                            line: config.line,
                            kind: .hold,
                            beat: candidateBeat,
                            endBeat: candidateBeat + config.holdLengthBeats,
                            x: x,
                            above: config.above
                        )
                        actions.append(.create(n))
                        createdCount += 1
                    }
                } else if config.kind == .tap || config.kind == .flick || config.kind == .hold {
                    if let keep = smartKeep(time: candidateTime, x: x, y: 0) {
                        actions.append(keep)
                    } else {
                        actions.append(.create(note(at: candidateBeat, x: x)))
                        createdCount += 1
                    }
                }
                // Always advance, even when the candidate was ignored.
                state.nextCandidateBeat += config.intervalBeats
            }
            fingers[id] = state
        }
        return actions
    }

    private mutating func markCreated(_ id: Int) {
        createdCount += 1
        if var state = fingers[id] {
            state.createdAny = true
            fingers[id] = state
        }
    }

    /// Smart-mode check: keep an existing note instead of creating one when the
    /// input would judge it Perfect. Only Perfect suppresses creation.
    private mutating func smartKeep(time: Double, x: Double, y: Double) -> RecordAction? {
        guard config.mode == .smart, let probe = perfectProbe else { return nil }
        guard let hit = probe(time, x, y) else { return nil }
        keptCount += 1
        return .keepExisting(line: hit.line, index: hit.index)
    }

    /// Linear interpolation of the finger X at `time`.
    private func interpolateX(_ samples: [TouchSample], at time: Double) -> Double {
        guard let first = samples.first else { return 0 }
        if time <= first.time { return first.x }
        guard let last = samples.last else { return first.x }
        if time >= last.time { return last.x }
        for i in 1..<samples.count {
            let a = samples[i - 1]
            let b = samples[i]
            if time <= b.time {
                let span = b.time - a.time
                if span <= 1e-9 { return b.x }
                let f = (time - a.time) / span
                return a.x + f * (b.x - a.x)
            }
        }
        return last.x
    }
}

/// Converts a raw `UITouch.timestamp` (system uptime) into chart time.
///
/// Kept in the logic layer so the mapping is testable on Linux: the touch
/// pipeline itself only exists on device.
public enum TouchTime {
    /// `hostNow` is `CACurrentMediaTime()`; `touchTimestamp` is the value
    /// reported by UIKit. Both share the same uptime clock.
    public static func chartTime(playhead: Double, hostNow: Double, touchTimestamp: Double) -> Double {
        let latency = hostNow - touchTimestamp
        return max(0, playhead - latency)
    }
}
