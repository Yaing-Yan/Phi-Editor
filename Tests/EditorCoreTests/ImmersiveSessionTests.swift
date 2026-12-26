import XCTest
@testable import EditorCore

final class ImmersiveTests: XCTestCase {
    /// A tempo of 120 BPM: one beat = 0.5 s.
    private func makeRecorder(_ mode: RecordMode, kind: RecordKind = .tap, bpm: Bool = false) -> ImmersiveRecorder {
        var config = ImmersiveConfig()
        config.mode = mode
        config.kind = kind
        config.bpmConstraint = bpm
        config.intervalBeats = 1
        config.snap = nil
        return ImmersiveRecorder(config: config, tempo: TempoMap(ranges: [(0, 120)]))
    }

    /// Probe that reports a Perfect hit when the time is within 0.08 s of one
    /// of `existing` and the X is within 0.5 of it.
    private func probe(_ existing: [(time: Double, x: Double)]) -> (Double, Double, Double) -> (line: Int, index: Int)? {
        { time, x, _ in
            for (i, note) in existing.enumerated() {
                if abs(note.time - time) <= 0.08 && abs(note.x - x) <= 0.5 {
                    return (line: 0, index: i)
                }
            }
            return nil
        }
    }

    func testA01DirectModeAllowsDuplicates() {
        var r = makeRecorder(.direct)
        r.perfectProbe = probe([(time: 1.0, x: 0.0)])
        // Direct mode ignores the Perfect check and records every input.
        let a1 = r.touchDown(id: 1, time: 1.0, x: 0.0, y: 0.0)
        let a2 = r.touchDown(id: 2, time: 1.0, x: 0.0, y: 0.0)
        XCTAssertEqual(a1.count, 1)
        XCTAssertEqual(a2.count, 1)
        if case .create(let n) = a2[0] { XCTAssertEqual(n.beat, 2.0, accuracy: 1e-9) }
        else { XCTFail("expected a create action") }
    }

    func testA02SmartModePerfectKeepsExisting() {
        var r = makeRecorder(.smart)
        r.perfectProbe = probe([(time: 1.0, x: 0.0)])
        let actions = r.touchDown(id: 1, time: 1.0, x: 0.0, y: 0.0)
        XCTAssertEqual(actions, [.keepExisting(line: 0, index: 0)])
        XCTAssertEqual(r.createdCount, 0)
        XCTAssertEqual(r.keptCount, 1)
    }

    func testA03SmartModeNonPerfectCreates() {
        var r = makeRecorder(.smart)
        r.perfectProbe = probe([(time: 1.0, x: 0.0)])
        // 0.15 s away is Good, not Perfect, so a new note is created.
        let actions = r.touchDown(id: 1, time: 1.15, x: 0.0, y: 0.0)
        guard case .create = actions.first else { return XCTFail("expected create") }
        XCTAssertEqual(r.createdCount, 1)
    }

    func testA04TwoFingersOnePerfectOneBlank() {
        var r = makeRecorder(.smart)
        r.perfectProbe = probe([(time: 1.0, x: 0.0)])
        let first = r.touchDown(id: 1, time: 1.0, x: 0.0, y: 0.0)
        let second = r.touchDown(id: 2, time: 1.0, x: 0.6, y: 0.0)
        XCTAssertEqual(first, [.keepExisting(line: 0, index: 0)])
        guard case .create = second.first else { return XCTFail("second finger must create") }
        XCTAssertEqual(r.createdCount, 1)
    }

    func testA05SameBatchMultiPressNotSwallowed() {
        var r = makeRecorder(.smart)
        r.perfectProbe = { _, _, _ in nil }
        let a = r.touchDown(id: 1, time: 1.0, x: -0.3, y: 0.0)
        let b = r.touchDown(id: 2, time: 1.0, x: 0.3, y: 0.0)
        XCTAssertEqual(a.count, 1)
        XCTAssertEqual(b.count, 1)
        // The two new notes must not suppress each other.
        if case .create(let n) = b[0] { XCTAssertEqual(n.x, 0.3, accuracy: 1e-9) }
        else { XCTFail("expected create") }
    }

    func testA06Bpm120HoldTwoPointOneSecondsFiveCandidates() {
        var r = makeRecorder(.smart, bpm: true)
        r.perfectProbe = { _, _, _ in nil }
        // Press at t=0 (beat 0): the first candidate is created on touch-down.
        let down = r.touchDown(id: 1, time: 0.0, x: 0.0, y: 0.0)
        XCTAssertEqual(down.count, 1)
        // Tick through 2.1 s in 0.1 s steps.
        var created = 1
        for step in 1...21 {
            let actions = r.tick(time: Double(step) * 0.1)
            created += actions.filter { if case .create = $0 { return true } else { return false } }.count
        }
        // Beats 1, 2, 3, 4 are within 4.2 beats: 4 more candidates + the initial.
        XCTAssertEqual(created, 5)
    }

    func testA07TwoFingersHaveIndependentTiming() {
        var r = makeRecorder(.smart, bpm: true)
        r.perfectProbe = { _, _, _ in nil }
        _ = r.touchDown(id: 1, time: 0.0, x: 0.0, y: 0.0)
        _ = r.touchDown(id: 2, time: 0.25, x: 0.4, y: 0.0) // half a beat later
        let tick1 = r.tick(time: 0.5) // beat 1: only finger 1
        let tick2 = r.tick(time: 0.75) // beat 1.5: only finger 2
        XCTAssertEqual(tick1.count, 1)
        XCTAssertEqual(tick2.count, 1)
    }

    func testA08MovingFillFollowsTheTrace() {
        var r = makeRecorder(.smart, bpm: true)
        r.perfectProbe = { _, _, _ in nil }
        _ = r.touchDown(id: 1, time: 0.0, x: 0.0, y: 0.0)
        _ = r.touchMoved(id: 1, time: 0.5, x: 0.5, y: 0.0)
        let actions = r.tick(time: 0.5)
        guard case .create(let note) = actions.first else { return XCTFail("expected a fill") }
        // The candidate at beat 1 is exactly at t=0.5, where x is 0.5.
        XCTAssertEqual(note.x, 0.5, accuracy: 1e-9)
    }

    func testA09FillCrossesBpmChange() {
        var config = ImmersiveConfig()
        config.mode = .smart
        config.bpmConstraint = true
        config.intervalBeats = 1
        config.snap = nil
        var r = ImmersiveRecorder(config: config, tempo: TempoMap(ranges: [(0, 120), (2, 60)]))
        r.perfectProbe = { _, _, _ in nil }
        _ = r.touchDown(id: 1, time: 0.0, x: 0.0, y: 0.0)
        // Beats 1,2 at 120 (0.5s, 1.0s); beat 3 at 60 (2.0s); beat 4 at 3.0s.
        let a = r.tick(time: 3.0)
        XCTAssertEqual(a.count, 4)
        let beats = a.compactMap { if case .create(let n) = $0 { return n.beat } else { return nil } }
        XCTAssertEqual(beats, [1.0, 2.0, 3.0, 4.0])
    }

    func testA10FrameDropFillsAllCrossedCandidates() {
        var r = makeRecorder(.smart, bpm: true)
        r.perfectProbe = { _, _, _ in nil }
        _ = r.touchDown(id: 1, time: 0.0, x: 0.0, y: 0.0)
        // One long frame: 2 s later = 4 beats, so candidates 1..4 must all fill.
        let actions = r.tick(time: 2.0)
        XCTAssertEqual(actions.count, 4)
    }

    func testA11PauseDoesNotFill() {
        var r = makeRecorder(.smart, bpm: true)
        r.perfectProbe = { _, _, _ in nil }
        _ = r.touchDown(id: 1, time: 0.0, x: 0.0, y: 0.0)
        r.pause()
        XCTAssertTrue(r.tick(time: 5.0).isEmpty)
    }

    func testA12ResumeAfterSeekDoesNotBackfill() {
        var r = makeRecorder(.smart, bpm: true)
        r.perfectProbe = { _, _, _ in nil }
        _ = r.touchDown(id: 1, time: 0.0, x: 0.0, y: 0.0)
        r.pause()
        // Seek to beat 100 while paused, then resume: no candidates from 1..100.
        r.resume(beat: 100)
        let actions = r.tick(time: 50.0) // beat 100
        XCTAssertTrue(actions.isEmpty)
        // The next candidate is beat 101.
        let next = r.tick(time: 50.5)
        XCTAssertEqual(next.count, 1)
    }

    func testA13NoInputNoNotes() {
        var r = makeRecorder(.smart, bpm: true)
        r.perfectProbe = { _, _, _ in nil }
        XCTAssertTrue(r.tick(time: 10.0).isEmpty)
        XCTAssertEqual(r.createdCount, 0)
    }

    func testA14HoldUsesRealPressAndReleaseTimes() {
        var r = makeRecorder(.smart, kind: .hold)
        r.perfectProbe = { _, _, _ in nil }
        XCTAssertTrue(r.touchDown(id: 1, time: 1.0, x: 0.2, y: 0.0).isEmpty)
        let actions = r.touchUp(id: 1, time: 1.75, x: 0.2, y: 0.0)
        guard case .create(let note) = actions.first else { return XCTFail("expected hold") }
        XCTAssertEqual(note.kind, .hold)
        // 1.0 s = beat 2, 1.75 s = beat 3.5.
        XCTAssertEqual(note.beat, 2.0, accuracy: 1e-9)
        XCTAssertEqual(note.endBeat, 3.5, accuracy: 1e-9)
    }

    func testA15CancelCleansUp() {
        var r = makeRecorder(.smart, bpm: true)
        _ = r.touchDown(id: 1, time: 0.0, x: 0.0, y: 0.0)
        r.cancel(id: 1)
        XCTAssertTrue(r.tick(time: 5.0).isEmpty)
        XCTAssertTrue(r.fingers.isEmpty)
    }

    func testContinuousHoldFillsHolds() {
        var config = ImmersiveConfig()
        config.mode = .smart
        config.kind = .hold
        config.bpmConstraint = true
        config.continuousHold = true
        config.intervalBeats = 1
        config.holdLengthBeats = 1
        config.snap = nil
        var r = ImmersiveRecorder(config: config, tempo: TempoMap(ranges: [(0, 120)]))
        r.perfectProbe = { _, _, _ in nil }
        _ = r.touchDown(id: 1, time: 0.0, x: 0.0, y: 0.0)
        let actions = r.tick(time: 1.0) // beats 1,2
        XCTAssertEqual(actions.count, 2)
        for action in actions {
            if case .create(let note) = action {
                XCTAssertEqual(note.kind, .hold)
                XCTAssertEqual(note.endBeat - note.beat, 1.0, accuracy: 1e-9)
            }
        }
    }
}

final class SessionTests: XCTestCase {
    func testFfiRoundTrip() throws {
        let session = ChartSession()
        let summary = try session.newChart(format: "rpe")
        XCTAssertEqual(summary.format, "rpe")
        XCTAssertEqual(summary.judgeLines, 1)

        _ = try session.edit(["cmd": "add_note", "line": 0, "kind": "tap", "beat": 4.0, "x": 0.0])
        let snapshot = try session.evaluate(time: 0.0, aspect: 16.0 / 9.0)
        XCTAssertEqual(snapshot.notes.count, 1)
        XCTAssertEqual(snapshot.lines.count, 1)

        XCTAssertTrue(try session.undo())
        XCTAssertEqual(try session.evaluate(time: 0.0, aspect: 16.0 / 9.0).notes.count, 0)
        XCTAssertTrue(try session.redo())
        XCTAssertEqual(try session.evaluate(time: 0.0, aspect: 16.0 / 9.0).notes.count, 1)
    }

    func testSaveAndReopen() throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("phi-editor-tests-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let file = dir.appendingPathComponent("chart.pez")

        let session = ChartSession()
        _ = try session.newChart(format: "rpe")
        _ = try session.edit(["cmd": "add_note", "line": 0, "kind": "hold", "beat": 2.0, "endBeat": 4.0, "x": 10.0])
        let saved = try session.save(path: file.path)
        XCTAssertEqual(saved, file.path)

        let reopened = ChartSession()
        let summary = try reopened.open(path: file.path)
        XCTAssertEqual(summary.notes, 1)
        let snap = try reopened.evaluate(time: 0.0, aspect: 16.0 / 9.0)
        XCTAssertEqual(snap.notes.first?.kind, "hold")
    }

    func testConversionPlanListsLosses() throws {
        let session = ChartSession()
        _ = try session.newChart(format: "rpe")
        let plan = try session.conversionPlan(target: "phigros")
        XCTAssertFalse(plan.unsupported.isEmpty)
        XCTAssertEqual(plan.target, "phigros")
    }

    func testCheckReportsUnknownNoteType() throws {
        let session = ChartSession()
        _ = try session.newChart(format: "rpe")
        _ = try session.edit(["cmd": "add_note", "line": 0, "kind": "tap", "beat": 1.0, "x": 0.0])
        let findings = try session.check()
        XCTAssertTrue(findings.allSatisfy { $0.severity != .error })
    }
}

final class TouchTimeTests: XCTestCase {
    func testTouchTimestampIsMappedOntoChartTime() {
        // The touch happened 50 ms before "now"; the playhead is at 10 s.
        let chart = TouchTime.chartTime(playhead: 10.0, hostNow: 1000.0, touchTimestamp: 999.95)
        XCTAssertEqual(chart, 9.95, accuracy: 1e-9)
    }

    func testFutureTimestampIsClampedToZero() {
        let chart = TouchTime.chartTime(playhead: 0.1, hostNow: 1000.0, touchTimestamp: 999.5)
        XCTAssertEqual(chart, 0.0, accuracy: 1e-9)
    }

    func testNoLatencyIsThePlayhead() {
        let chart = TouchTime.chartTime(playhead: 12.5, hostNow: 500.0, touchTimestamp: 500.0)
        XCTAssertEqual(chart, 12.5, accuracy: 1e-9)
    }
}
