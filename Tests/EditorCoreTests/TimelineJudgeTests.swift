import XCTest
@testable import EditorCore

final class TimelineTests: XCTestCase {
    func testTempoMapSingleBpm() {
        let map = TempoMap(ranges: [(0, 120)])
        XCTAssertEqual(map.seconds(forBeat: 4), 2.0, accuracy: 1e-12)
        XCTAssertEqual(map.beat(forSeconds: 2.0), 4.0, accuracy: 1e-12)
        XCTAssertEqual(map.bpm(atSeconds: 1.0), 120)
    }

    func testTempoMapMultiBpmIntegratesPiecewise() {
        let map = TempoMap(ranges: [(0, 120), (4, 180), (10, 90)])
        // 4 beats at 120 = 2s; 6 beats at 180 = 2s -> beat 10 at 4s.
        XCTAssertEqual(map.seconds(forBeat: 4), 2.0, accuracy: 1e-12)
        XCTAssertEqual(map.seconds(forBeat: 10), 4.0, accuracy: 1e-12)
        XCTAssertEqual(map.beat(forSeconds: 4.0), 10.0, accuracy: 1e-12)
        XCTAssertEqual(map.bpm(atSeconds: 3.0), 180)
        XCTAssertEqual(map.bpm(atSeconds: 5.0), 90)
    }

    func testSnapGridQuantises() {
        let grid = SnapGrid(step: 0.25)
        XCTAssertEqual(grid.snap(2.27), 2.25, accuracy: 1e-9)
        XCTAssertEqual(grid.snap(2.3), 2.25, accuracy: 1e-9)
        XCTAssertEqual(SnapGrid.off.snap(1.234), 1.234, accuracy: 1e-9)
    }

    func testSnapGridPrefersExplicitTargets() {
        let grid = SnapGrid(step: 1.0, targets: [2.13])
        XCTAssertEqual(grid.snap(2.14), 2.13, accuracy: 1e-9)
    }

    func testViewportZoomKeepsAnchorStable() {
        var vp = TimelineViewport(start: 10, secondsPerPoint: 0.25)
        let anchorX = 200.0
        let anchorTime = vp.seconds(forX: anchorX)
        vp.zoom(factor: 0.5, anchorX: anchorX, anchorSeconds: anchorTime)
        XCTAssertEqual(vp.seconds(forX: anchorX), anchorTime, accuracy: 1e-9)
        XCTAssertLessThan(vp.secondsPerPoint, 0.25)
    }

    func testBeatTripleDisplayAndRoundTrip() {
        XCTAssertEqual(BeatTriple(integer: 12, numerator: 1, denominator: 4).display, "12:1/4")
        XCTAssertEqual(BeatTriple.from(beats: 12.25), BeatTriple(integer: 12, numerator: 1, denominator: 4))
        XCTAssertEqual(BeatTriple.from(beats: 0.5).display, "0:1/2")
        XCTAssertEqual(BeatTriple(integer: 1, numerator: 5, denominator: 4).normalised.display, "2:1/4")
    }
}

final class JudgeTests: XCTestCase {
    func testWindowsMatchTheReference() {
        let c = JudgeConfig.standard
        XCTAssertEqual(JudgeEngine.judgement(delta: 0.0, config: c), .perfect)
        XCTAssertEqual(JudgeEngine.judgement(delta: 0.079, config: c), .perfect)
        XCTAssertEqual(JudgeEngine.judgement(delta: 0.081, config: c), .good)
        XCTAssertEqual(JudgeEngine.judgement(delta: 0.159, config: c), .good)
        XCTAssertEqual(JudgeEngine.judgement(delta: 0.20, config: c), .bad)
        XCTAssertNil(JudgeEngine.judgement(delta: 0.30, config: c))
    }

    func testAnticipationExtendsEarlyBadWindow() {
        let c = JudgeConfig.standard
        // 0.25s early is inside bad + anticipation (0.22 + 0.05).
        XCTAssertEqual(JudgeEngine.judgement(delta: -0.25, config: c), .bad)
        XCTAssertNil(JudgeEngine.judgement(delta: 0.25, config: c))
    }

    func testSpatialTolerance() {
        let c = JudgeConfig.standard
        XCTAssertTrue(JudgeEngine.isWithinX(0.1, noteX: 0.0, noteWidth: 1.0, config: c))
        XCTAssertFalse(JudgeEngine.isWithinX(0.9, noteX: 0.0, noteWidth: 1.0, config: c))
    }

    func testScoreStateComboAndAccuracy() {
        var s = ScoreState()
        s.apply(.perfect)
        s.apply(.perfect)
        XCTAssertEqual(s.combo, 2)
        s.apply(.miss)
        XCTAssertEqual(s.combo, 0)
        XCTAssertEqual(s.maxCombo, 2)
        XCTAssertEqual(s.total, 3)
        XCTAssertEqual(s.accuracy, 2.0 / 3.0, accuracy: 1e-12)
    }

    func testAutoPlayPicksClosestNote() {
        let notes = [
            NoteSnapshot(line: 0, index: 0, kind: "tap", time: 1.0, x: 0, y: 0, rotation: 0, alpha: 1, scaleX: 1, scaleY: 1, tint: [1, 1, 1], above: true, fake: false, isHold: false, holdEndTime: 1, holdEndX: 0, holdEndY: 0, texture: "", visible: true),
            NoteSnapshot(line: 0, index: 1, kind: "tap", time: 1.1, x: 0, y: 0, rotation: 0, alpha: 1, scaleX: 1, scaleY: 1, tint: [1, 1, 1], above: true, fake: false, isHold: false, holdEndTime: 1.1, holdEndX: 0, holdEndY: 0, texture: "", visible: true),
        ]
        XCTAssertEqual(AutoPlay.target(in: notes, now: 1.08), 1)
        XCTAssertEqual(AutoPlay.target(in: notes, now: 0.9), 0)
        XCTAssertNil(AutoPlay.target(in: notes, now: 3.0))
    }
}

final class BlockTouchTests: XCTestCase {
    private func block(half: Double, subtract: Bool, rotation: Double = 0) -> BlockSnapshot {
        BlockSnapshot(
            index: 0, x: 0, y: 0, halfX: half, halfY: half, rotation: rotation,
            alpha: 1, active: true, ready: false, subtract: subtract, visible: true
        )
    }

    func testPointInsideBlockIsBlocked() {
        let aspect = 16.0 / 9.0
        XCTAssertTrue(BlockTouch.blocked(blocks: [block(half: 0.3, subtract: false)], x: 0, y: 0, aspect: aspect))
        XCTAssertTrue(BlockTouch.blocked(blocks: [block(half: 0.3, subtract: false)], x: 0.2, y: 0.1, aspect: aspect))
    }

    func testPointOutsideTheInsetRectIsNotBlocked() {
        let aspect = 16.0 / 9.0
        // 0.3 half with the 0.05625 inset → inset half ~0.24.
        XCTAssertFalse(BlockTouch.blocked(blocks: [block(half: 0.3, subtract: false)], x: 0.29, y: 0, aspect: aspect))
        XCTAssertFalse(BlockTouch.blocked(blocks: [block(half: 0.3, subtract: false)], x: 0.5, y: 0, aspect: aspect))
    }

    func testSubtractCancelsNormal() {
        let aspect = 16.0 / 9.0
        let blocks = [block(half: 0.3, subtract: false), block(half: 0.3, subtract: true)]
        XCTAssertFalse(BlockTouch.blocked(blocks: blocks, x: 0, y: 0, aspect: aspect))
    }

    func testInactiveBlockNeverBlocks() {
        var b = block(half: 0.3, subtract: false)
        b.active = false
        XCTAssertFalse(BlockTouch.blocked(blocks: [b], x: 0, y: 0, aspect: 16.0 / 9.0))
    }

    func testRotationMovesTheTestPoint() {
        let aspect = 16.0 / 9.0
        // 90 degrees: the point (0.2, 0) lands at local (0, -0.2).
        XCTAssertTrue(BlockTouch.blocked(blocks: [block(half: 0.3, subtract: false, rotation: 90)], x: 0.2, y: 0, aspect: aspect))
    }
}
