import Foundation

/// Segmented tempo map: `beat -> seconds` with piecewise integration.
///
/// Mirrors `BpmList` in the Rust core so the timeline can be laid out before a
/// snapshot is requested. The core remains the authority for evaluation.
public struct TempoMap: Equatable, Sendable {
    public struct Point: Equatable, Sendable {
        public var beat: Double
        public var seconds: Double
        public var bpm: Double
    }

    public let points: [Point]

    public init() {
        points = [Point(beat: 0, seconds: 0, bpm: 120)]
    }

    public init(ranges: [(beat: Double, bpm: Double)]) {
        var out: [Point] = []
        var seconds = 0.0
        var lastBeat = 0.0
        var lastBpm: Double?
        for (beat, bpm) in ranges {
            if let lastBpm {
                seconds += (beat - lastBeat) * 60.0 / lastBpm
            }
            lastBeat = beat
            lastBpm = bpm
            out.append(Point(beat: beat, seconds: seconds, bpm: bpm))
        }
        points = out.isEmpty ? [Point(beat: 0, seconds: 0, bpm: 120)] : out
    }

    public init(pairs: [[Double]]) {
        self.init(ranges: pairs.compactMap { pair in
            guard pair.count >= 2 else { return nil }
            return (pair[0], pair[1])
        })
    }

    private func index(forBeat beat: Double) -> Int {
        var lo = 0, hi = points.count - 1
        var found = 0
        while lo <= hi {
            let mid = (lo + hi) / 2
            if points[mid].beat <= beat { found = mid; lo = mid + 1 } else { hi = mid - 1 }
        }
        return found
    }

    private func index(forSeconds t: Double) -> Int {
        var lo = 0, hi = points.count - 1
        var found = 0
        while lo <= hi {
            let mid = (lo + hi) / 2
            if points[mid].seconds <= t { found = mid; lo = mid + 1 } else { hi = mid - 1 }
        }
        return found
    }

    public func seconds(forBeat beat: Double) -> Double {
        let p = points[index(forBeat: beat)]
        return p.seconds + (beat - p.beat) * 60.0 / p.bpm
    }

    public func beat(forSeconds t: Double) -> Double {
        let p = points[index(forSeconds: t)]
        return p.beat + (t - p.seconds) * p.bpm / 60.0
    }

    public func bpm(atSeconds t: Double) -> Double {
        points[index(forSeconds: t)].bpm
    }

    public func bpm(atBeat beat: Double) -> Double {
        points[index(forBeat: beat)].bpm
    }

    /// Beat length in seconds at a given time.
    public func secondsPerBeat(atSeconds t: Double) -> Double {
        60.0 / bpm(atSeconds: t)
    }
}

/// Snap grid for the timeline.
public struct SnapGrid: Equatable, Sendable {
    /// Beat step; `nil` means snapping is off.
    public var step: Double?
    /// Extra target beats (note starts, event boundaries, markers).
    public var targets: [Double]

    public static let off = SnapGrid(step: nil, targets: [])
    public static let standard: [Double] = [1, 1.0 / 2, 1.0 / 3, 1.0 / 4, 1.0 / 6, 1.0 / 8, 1.0 / 12, 1.0 / 16, 1.0 / 24, 1.0 / 32, 1.0 / 48, 1.0 / 64]

    public init(step: Double?, targets: [Double] = []) {
        self.step = step
        self.targets = targets
    }

    /// Snap `beat` to the nearest grid line or target within `tolerance` beats.
    public func snap(_ beat: Double, tolerance: Double = 0.08) -> Double {
        var best = beat
        var bestDistance = Double.infinity
        if let step, step > 0 {
            let snapped = (beat / step).rounded() * step
            let d = abs(snapped - beat)
            if d < bestDistance { best = snapped; bestDistance = d }
        }
        for target in targets {
            let d = abs(target - beat)
            if d < bestDistance { best = target; bestDistance = d }
        }
        if bestDistance <= tolerance { return best }
        if let step, step > 0 {
            return (beat / step).rounded() * step
        }
        return beat
    }
}

/// Horizontal mapping between time and timeline pixels.
public struct TimelineViewport: Equatable, Sendable {
    /// Start time of the visible range (seconds).
    public var start: Double
    /// Seconds per point.
    public var secondsPerPoint: Double

    public init(start: Double = 0, secondsPerPoint: Double = 0.25) {
        self.start = start
        self.secondsPerPoint = secondsPerPoint
    }

    public func x(forSeconds t: Double) -> Double {
        (t - start) / secondsPerPoint
    }

    public func seconds(forX x: Double) -> Double {
        start + x * secondsPerPoint
    }

    /// Visible duration for a timeline width in points.
    public func duration(width: Double) -> Double {
        width * secondsPerPoint
    }

    /// Zoom keeping `anchorSeconds` under the same pixel offset.
    public mutating func zoom(factor: Double, anchorX: Double, anchorSeconds: Double) {
        let anchor = max(0.001, secondsPerPoint * factor)
        let fixed = start + anchorX * secondsPerPoint
        secondsPerPoint = min(4.0, max(0.002, anchor))
        start = fixed - anchorX * secondsPerPoint
        if start < 0 { start = 0 }
    }

    public mutating func scroll(toSeconds t: Double) {
        start = max(0, t)
    }
}
