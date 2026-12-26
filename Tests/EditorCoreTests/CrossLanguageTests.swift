import XCTest
@testable import EditorCore

/// The Swift `TempoMap` mirrors the Rust tempo integration for the timeline.
/// This test makes the core the reference: both must agree beat-for-beat.
final class CrossLanguageTests: XCTestCase {
    private func number(_ value: Any?) -> Double? {
        if let double = value as? Double { return double }
        if let int = value as? Int { return Double(int) }
        if let number = value as? NSNumber { return number.doubleValue }
        return nil
    }

    func testTempoMapMatchesTheCore() throws {
        let session = ChartSession()
        _ = try session.newChart(format: "rpe")
        _ = try session.edit(["cmd": "add_bpm", "beat": 16.0, "bpm": 180.0])
        _ = try session.edit(["cmd": "add_bpm", "beat": 32.0, "bpm": 90.0])

        let summary = try XCTUnwrap(session.summary)
        let map = TempoMap(pairs: summary.bpm)
        XCTAssertGreaterThanOrEqual(map.points.count, 3)

        let beats = stride(from: 0.0, through: 48.0, by: 2.0).map { $0 }
        let response = try PhiCore.call("time", ["beats": beats])
        let rows = try XCTUnwrap(response["beats"] as? [[String: Any]])
        XCTAssertEqual(rows.count, beats.count)

        for row in rows {
            let beat = try XCTUnwrap(number(row["beat"]))
            let seconds = try XCTUnwrap(number(row["seconds"]))
            XCTAssertEqual(
                map.seconds(forBeat: beat),
                seconds,
                accuracy: 1e-9,
                "beat \(beat) disagrees with the core"
            )
            XCTAssertEqual(map.beat(forSeconds: seconds), beat, accuracy: 1e-9)
        }

        let seconds = stride(from: 0.0, through: 40.0, by: 2.5).map { $0 }
        let back = try PhiCore.call("time", ["seconds": seconds])
        for row in (back["seconds"] as? [[String: Any]]) ?? [] {
            let time = try XCTUnwrap(number(row["seconds"]))
            let beat = try XCTUnwrap(number(row["beat"]))
            XCTAssertEqual(map.beat(forSeconds: time), beat, accuracy: 1e-9)
        }
    }

    /// A single BPM is the degenerate case; check it explicitly too.
    func testSingleBpmMatchesTheCore() throws {
        let session = ChartSession()
        _ = try session.newChart(format: "rpe")
        let summary = try XCTUnwrap(session.summary)
        let map = TempoMap(pairs: summary.bpm)
        let response = try PhiCore.call("time", ["beats": [0.0, 1.0, 4.0, 7.5]])
        for row in (response["beats"] as? [[String: Any]]) ?? [] {
            let beat = try XCTUnwrap(number(row["beat"]))
            let seconds = try XCTUnwrap(number(row["seconds"]))
            XCTAssertEqual(map.seconds(forBeat: beat), seconds, accuracy: 1e-9)
        }
    }
}
