import XCTest
@testable import EditorCore

final class BackupStoreTests: XCTestCase {
    private func tempDir() throws -> URL {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("phi-backup-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }

    func testBackupKeepsTheNewestAndPrunes() throws {
        let root = try tempDir()
        defer { try? FileManager.default.removeItem(at: root) }
        let project = root.appendingPathComponent("chart.pez")
        try Data("v1".utf8).write(to: project)
        let store = BackupStore(root: root.appendingPathComponent("Backups"), keep: 3)

        var made: [URL] = []
        for i in 0..<5 {
            try Data("v\(i)".utf8).write(to: project)
            let b = store.backup(url: project, at: Date(timeIntervalSince1970: Double(1_700_000_000 + i * 60)))
            XCTAssertNotNil(b)
            made.append(b!)
        }
        let list = store.backups(for: "chart")
        XCTAssertEqual(list.count, 3)
        XCTAssertEqual(store.latest(for: "chart")?.lastPathComponent, made.last?.lastPathComponent)
    }

    func testRestoreReplacesTheProject() throws {
        let root = try tempDir()
        defer { try? FileManager.default.removeItem(at: root) }
        let project = root.appendingPathComponent("chart.pez")
        try Data("good".utf8).write(to: project)
        let store = BackupStore(root: root.appendingPathComponent("Backups"))
        let backup = store.backup(url: project)!
        try Data("broken".utf8).write(to: project)
        XCTAssertTrue(store.restore(backup, to: project))
        XCTAssertEqual(try String(contentsOf: project, encoding: .utf8), "good")
    }
}

final class HoldJudgeTests: XCTestCase {
    func testReleaseAtTheEndKeepsTheStartJudgement() {
        XCTAssertNil(HoldJudge.releaseJudgement(time: 10.0, holdEndTime: 10.0, start: .perfect))
        XCTAssertNil(HoldJudge.releaseJudgement(time: 9.97, holdEndTime: 10.0, start: .perfect))
    }

    func testEarlyReleaseIsPenalised() {
        // 0.1 s before the end: outside the 0.05 s up tolerance but inside the
        // 0.16 s good window, so it is a Good.
        XCTAssertEqual(HoldJudge.releaseJudgement(time: 9.9, holdEndTime: 10.0, start: .perfect), .good)
        // Well before the end: Bad.
        XCTAssertEqual(HoldJudge.releaseJudgement(time: 5.0, holdEndTime: 10.0, start: .perfect), .bad)
    }

    func testHoldStateCarriesTheNoteKey() {
        let state = HoldState(note: NoteRefKey(line: 2, index: 7), startJudgement: .good, holdEndTime: 3.0)
        XCTAssertEqual(state.note.line, 2)
        XCTAssertEqual(state.note.index, 7)
        XCTAssertFalse(state.released)
    }
}
