import SwiftUI
import Combine
import Metal
import UIKit
import EditorCore

/// What the editor has selected.
struct NoteRef: Equatable, Hashable {
    var line: Int
    var index: Int
}

struct SelectionRef: Equatable {
    var line: Int? = nil
    /// All selected notes. `note` exposes the primary one.
    var notes: Set<NoteRef> = []
    var block: Int? = nil
    var effect: Int? = nil

    init(line: Int? = nil, note: NoteRef? = nil, block: Int? = nil, effect: Int? = nil) {
        self.line = line
        self.notes = note.map { [$0] } ?? []
        self.block = block
        self.effect = effect
    }

    var note: NoteRef? {
        get { notes.first }
        set { notes = newValue.map { [$0] } ?? [] }
    }

    var isEmpty: Bool { line == nil && notes.isEmpty && block == nil && effect == nil }

    /// Add or remove one note (multi-select tap).
    mutating func toggle(_ note: NoteRef) {
        if notes.contains(note) {
            notes.remove(note)
        } else {
            notes.insert(note)
        }
        line = note.line
    }
}

/// The editor's transient state. Never part of the chart data.
struct EditorSettings: Equatable {
    var snapDivision: Double? = 0.25
    var showGrid = true
    var showHelpers = true
    var showHud = true
    var loopEnabled = false
    var loopStart: Double = 0
    var loopEnd: Double = 0
    var playSpeed: Double = 1
    var showLines = true
    var hiddenLines: Set<Int> = []
    var inspectorTab: InspectorTab = .note
    var lowPower = false
}

enum InspectorTab: String, CaseIterable, Identifiable {
    case note = "音符"
    case line = "判定线"
    case event = "事件"
    case storyboard = "故事板"
    case controls = "Controls"
    case block = "噪域"
    case bpm = "BPM"
    case effect = "特效"
    case video = "视频"
    case resource = "资源"
    case info = "谱面信息"
    case tools = "工具"
    case check = "检查"

    var id: String { rawValue }

    var icon: String {
        switch self {
        case .note: return "hand.tap"
        case .line: return "line.diagonal"
        case .event: return "waveform.path.ecg"
        case .storyboard: return "text.bubble"
        case .controls: return "slider.horizontal.3"
        case .block: return "square.dashed"
        case .bpm: return "metronome"
        case .effect: return "sparkles"
        case .video: return "film"
        case .resource: return "photo.on.rectangle"
        case .info: return "info.circle"
        case .tools: return "wrench.and.screwdriver"
        case .check: return "checkmark.shield"
        }
    }
}

/// Main application model.
@MainActor
final class AppModel: ObservableObject {
    let session = ChartSession()
    let audio = AudioEngine()
    /// Rotating backups next to the projects.
    let backups: BackupStore
    /// Background video (extra.json videos[]).
    let video = VideoBackground()
    @Published var videoActive = false
    /// Note copied with ⌘C, pasted at the playhead.
    @Published var clipboard: [ClipboardNote]?
    private var videoCancellable: AnyCancellable?
    let renderer: ChartRenderer?

    @Published var summary: ChartSummary?
    @Published var snapshot: Snapshot?
    @Published var time: Double = 0
    @Published var playing = false
    @Published var selection = SelectionRef()
    @Published var settings = EditorSettings()
    @Published var findings: [Finding] = []
    @Published var toast: String?
    @Published var currentURL: URL?
    @Published var canUndo = false
    @Published var canRedo = false
    @Published var aspect: Double = 16.0 / 9.0
    @Published var backgroundImage: UIImage?
    @Published var timeline: TimelineData?
    @Published var projectTitle: String = "未命名工程"

    /// Timeline data mirrored from the core's `timeline` command.
    struct TimelineData: Codable, Equatable {
        struct Note: Codable, Equatable, Identifiable {
            var line: Int
            var index: Int
            var kind: Int
            var time: Double
            var endTime: Double
            var beat: Double
            var endBeat: Double
            var x: Double
            var above: Bool
            var fake: Bool
            var id: String { "\(line)-\(index)" }
        }
        struct Event: Codable, Equatable, Identifiable {
            var line: Int
            var layer: Int
            var kind: String
            var index: Int
            var startBeat: Double
            var endBeat: Double
            var start: Double
            var end: Double
            var easingType: Int
            var id: String { "\(line)-\(layer)-\(kind)-\(index)" }
        }
        struct Block: Codable, Equatable, Identifiable {
            var index: Int
            var appear: Double
            var disappear: Double
            var subtract: Bool
            var id: Int { index }
        }
        var notes: [Note]
        var events: [Event]
        var blocks: [Block]
    }

    private var displayLink: CADisplayLink?
    private var lastTick: CFTimeInterval = 0
    private var snapshotTime: Double = -1
    private var lastAutosave: CFAbsoluteTime = 0

    init() {
        let documents = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
        let root = documents.appendingPathComponent("PhiEditor", isDirectory: true)
        backups = BackupStore(root: root.appendingPathComponent("Backups", isDirectory: true))
        renderer = MTLCreateSystemDefaultDevice().flatMap { ChartRenderer(device: $0) }
        // Forward the video layer's changes so the SwiftUI tree redraws.
        videoCancellable = video.objectWillChange.sink { [weak self] _ in
            self?.objectWillChange.send()
        }
    }

    /// Load/sync the active background video from the snapshot.
    private func syncVideo(_ snap: Snapshot, time: Double) {
        guard let active = snap.videos.first(where: { $0.active }) else {
            if video.currentPath != nil { video.unload() }
            if videoActive { videoActive = false }
            return
        }
        if video.currentPath != active.path, let data = try? session.readEntry(name: active.path) {
            let tmp = FileManager.default.temporaryDirectory.appendingPathComponent(active.path)
            try? data.write(to: tmp)
            video.load(path: active.path, url: tmp)
        }
        video.sync(scale: active.scale, alpha: active.alpha, dim: active.dim, start: active.start, time: time, playing: playing)
        if !videoActive { videoActive = true }
    }

    // MARK: - Autosave / backup

    /// Save the open project and rotate a backup copy. Called from the frame
    /// clock every 30 s and when the app goes to the background.
    func autosaveIfNeeded() {
        guard session.dirty, let url = currentURL else { return }
        do {
            _ = try session.save(path: url.path)
            backups.backup(url: url)
            toast = "已自动保存"
        } catch {
            toast = "自动保存失败：\(error.localizedDescription)"
        }
    }

    /// Restore the newest backup of `url` and reopen it.
    func restoreLatestBackup(for url: URL) {
        let name = url.deletingPathExtension().lastPathComponent
        guard let backup = backups.latest(for: name) else {
            toast = "没有可用的备份"
            return
        }
        guard backups.restore(backup, to: url) else {
            toast = "恢复失败"
            return
        }
        open(url: url)
        toast = "已从备份恢复"
    }

    func backupCount(for url: URL) -> Int {
        backups.backups(for: url.deletingPathExtension().lastPathComponent).count
    }

    // MARK: - Lifecycle

    func startClock() {
        displayLink?.invalidate()
        let link = CADisplayLink(target: DisplayLinkProxy { [weak self] in self?.tick() }, selector: #selector(DisplayLinkProxy.fire))
        link.add(to: .main, forMode: .common)
        displayLink = link
    }

    func stopClock() {
        displayLink?.invalidate()
        displayLink = nil
    }

    private func tick() {
        let host = CFAbsoluteTimeGetCurrent()
        if host - lastAutosave > 30 {
            lastAutosave = host
            autosaveIfNeeded()
        }
        guard playing else { return }
        let now = CFAbsoluteTimeGetCurrent()
        let dt = now - lastTick
        lastTick = now
        _ = dt
        if audio.isLoaded {
            time = audio.currentTime()
            if audio.isFinished() {
                if settings.loopEnabled && settings.loopEnd > settings.loopStart {
                    seek(settings.loopStart)
                } else {
                    pause()
                }
            }
        } else {
            // No audio loaded: advance on the host clock (not on frame count).
            time += dt * settings.playSpeed
            if settings.loopEnabled && settings.loopEnd > settings.loopStart && time >= settings.loopEnd {
                seek(settings.loopStart)
            }
        }
        refreshSnapshotIfNeeded()
    }

    // MARK: - Document

    func open(url: URL) {
        do {
            let summary = try session.open(path: url.path)
            apply(summary)
            currentURL = url
            projectTitle = url.deletingPathExtension().lastPathComponent
            loadBackground()
            loadAudio()
            refreshTimeline()
            refreshSnapshot(force: true)
            loadGifTextures()
            canUndo = false
            canRedo = false
            toast = "已打开 \(summary.formatLabel) 谱面"
        } catch {
            toast = error.localizedDescription
        }
    }

    func newChart(format: String = "rpe") {
        do {
            let summary = try session.newChart(format: format)
            apply(summary)
            currentURL = nil
            projectTitle = "未命名工程"
            time = 0
            refreshTimeline()
            refreshSnapshot(force: true)
            toast = "已新建 \(summary.formatLabel) 工程"
        } catch {
            toast = error.localizedDescription
        }
    }

    func save() {
        do {
            if let url = currentURL {
                _ = try session.save(path: url.path)
                toast = "已保存"
            }
        } catch {
            toast = error.localizedDescription
        }
    }

    func saveAs(url: URL) {
        do {
            _ = try session.save(path: url.path)
            currentURL = url
            projectTitle = url.deletingPathExtension().lastPathComponent
            toast = "已导出 \(url.lastPathComponent)"
        } catch {
            toast = error.localizedDescription
        }
    }

    func close() {
        pause()
        video.unload()
        videoActive = false
        session.close()
        summary = nil
        snapshot = nil
        currentURL = nil
        audio.unload()
    }

    private func apply(_ summary: ChartSummary) {
        self.summary = summary
        aspect = summary.aspectRatio > 0 ? summary.aspectRatio : 16.0 / 9.0
        renderer?.backgroundDim = summary.backgroundDim
    }

    private func loadBackground() {
        guard let name = summary?.illustration, !name.isEmpty else {
            backgroundImage = nil
            renderer?.setBackground(nil)
            return
        }
        if let data = try? session.readEntry(name: name), let image = UIImage(data: data) {
            backgroundImage = image
            renderer?.setBackground(image)
        } else {
            backgroundImage = nil
            renderer?.setBackground(nil)
        }
    }

    /// Decode every GIF in the package so `isGif` lines can draw their frames.
    private func loadGifTextures() {
        guard let entries = try? session.entries() else { return }
        for name in entries where name.lowercased().hasSuffix(".gif") {
            if let data = try? session.readEntry(name: name) {
                renderer?.loadGif(name: name, data: data)
            }
        }
    }

    private func loadAudio() {
        guard let name = summary?.music, !name.isEmpty else { return }
        if let data = try? session.readEntry(name: name) {
            let tmp = FileManager.default.temporaryDirectory.appendingPathComponent(name)
            try? data.write(to: tmp)
            // Decoding (OGG) runs off the main actor so the editor stays responsive.
            audio.loadAsync(url: tmp) { [weak self] error in
                if let error { self?.toast = error }
            }
        }
    }

    // MARK: - Evaluation

    func refreshSnapshot(force: Bool = false) {
        if !force && abs(snapshotTime - time) < 1e-6 { return }
        do {
            let from = time - 3.0
            let to = time + 8.0
            // The core window keeps only notes near the playhead.
            let response = try PhiCore.call("evaluate", [
                "time": time, "aspect": aspect, "from": from, "to": to,
            ])
            if let raw = response["snapshot"] {
                let snap = try PhiCore.decode(Snapshot.self, from: raw)
                snapshot = snap
                renderer?.snapshot = snap
                renderer?.selection = selection
                snapshotTime = time
                syncVideo(snap, time: time)
            }
        } catch {
            // A transient decode failure must not break playback; keep the last frame.
        }
    }

    private func refreshSnapshotIfNeeded() {
        if abs(snapshotTime - time) > 1.0 / 120.0 {
            refreshSnapshot()
        }
    }

    func refreshTimeline() {
        do {
            let response = try PhiCore.call("timeline")
            var args: [String: Any] = [:]
            args["notes"] = response["notes"] ?? []
            args["events"] = response["events"] ?? []
            args["blocks"] = response["blocks"] ?? []
            let data = try JSONSerialization.data(withJSONObject: args)
            timeline = try JSONDecoder().decode(TimelineData.self, from: data)
        } catch {
            timeline = nil
        }
    }

    func refreshCheck() {
        do {
            findings = try session.check()
        } catch {
            toast = error.localizedDescription
        }
    }

    // MARK: - Transport

    func play() {
        playing = true
        lastTick = CFAbsoluteTimeGetCurrent()
        audio.rate = Float(settings.playSpeed)
        audio.play(from: time)
    }

    func pause() {
        playing = false
        audio.pause()
    }

    func togglePlay() {
        playing ? pause() : play()
    }

    func seek(_ t: Double) {
        time = max(0, t)
        audio.seek(time)
        refreshSnapshot(force: true)
    }

    func stepFrame(_ direction: Int) {
        seek(time + Double(direction) / 60.0)
    }

    // MARK: - Editing

    /// Apply an edit op and refresh the views.
    func edit(_ op: [String: Any]) {
        do {
            let summary = try session.edit(op)
            apply(summary)
            refreshTimeline()
            refreshSnapshot(force: true)
            canUndo = true
            canRedo = false
        } catch {
            toast = error.localizedDescription
        }
    }

    /// Apply several commands as one undo step (one drag = one undo).
    func editBatch(_ ops: [[String: Any]]) {
        guard !ops.isEmpty else { return }
        do {
            let summary = try session.editBatch(ops)
            apply(summary)
            refreshTimeline()
            refreshSnapshot(force: true)
            canUndo = true
            canRedo = false
        } catch {
            toast = error.localizedDescription
        }
    }

    func undo() {
        do {
            if try session.undo() {
                if let summary = session.summary { apply(summary) }
                refreshTimeline()
                refreshSnapshot(force: true)
                canRedo = true
            }
        } catch {
            toast = error.localizedDescription
        }
    }

    func redo() {
        do {
            if try session.redo() {
                if let summary = session.summary { apply(summary) }
                refreshTimeline()
                refreshSnapshot(force: true)
                canUndo = true
            }
        } catch {
            toast = error.localizedDescription
        }
    }

    func deleteSelection() {
        guard !selection.isEmpty else { return }
        if !selection.notes.isEmpty {
            // Delete from the highest index down so earlier indices stay valid.
            let ordered = selection.notes.sorted { lhs, rhs in
                lhs.line == rhs.line ? lhs.index > rhs.index : lhs.line > rhs.line
            }
            let ops = ordered.map { note -> [String: Any] in
                ["cmd": "delete_note", "line": note.line, "index": note.index]
            }
            editBatch(ops)
            selection = SelectionRef()
        } else if let line = selection.line {
            edit(["cmd": "delete_line", "index": line])
            selection = SelectionRef()
        } else if let block = selection.block {
            edit(["cmd": "delete_block", "index": block])
            selection = SelectionRef()
        }
    }

    // MARK: - Clipboard

    struct ClipboardNote {
        var line: Int
        var kind: Int
        var beat: Double
        var endBeat: Double
        var x: Double
        var above: Bool
        var speed: Double
        var size: Double
        var alpha: Int
        var fake: Bool
    }

    func copySelection() {
        guard !selection.notes.isEmpty else {
            toast = "先选择一个音符"
            return
        }
        var list: [ClipboardNote] = []
        for ref in selection.notes {
            guard let fields = try? session.note(line: ref.line, index: ref.index) else { continue }
            list.append(ClipboardNote(
                line: ref.line,
                kind: fields.kind,
                beat: fields.startBeat,
                endBeat: fields.endBeat,
                x: fields.positionX,
                above: fields.above,
                speed: fields.speed,
                size: fields.size,
                alpha: fields.alpha,
                fake: fields.fake
            ))
        }
        guard !list.isEmpty else {
            toast = "先选择一个音符"
            return
        }
        clipboard = list.sorted { $0.beat < $1.beat }
        toast = "已复制 \(list.count) 个音符"
    }

    func paste() {
        guard let list = clipboard, let first = list.first else {
            toast = "剪贴板为空"
            return
        }
        let map = TempoMap(pairs: summary?.bpm ?? [[0, 120]])
        let target = map.beat(forSeconds: time)
        let delta = target - first.beat
        let line = selection.line ?? first.line
        // RPE: 1 Tap / 2 Hold / 3 Flick / 4 Drag.
        // Official: 1 Tap / 2 Drag / 3 Hold / 4 Flick.
        let officialNames = [1: "tap", 2: "drag", 3: "hold", 4: "flick"]
        let rpeNames = [1: "tap", 2: "hold", 3: "flick", 4: "drag"]
        let names = summary?.format == "phigros" ? officialNames : rpeNames
        var ops: [[String: Any]] = []
        for clip in list {
            let kindName = names[clip.kind] ?? "tap"
            ops.append([
                "cmd": "add_note",
                "line": line,
                "kind": kindName,
                "beat": clip.beat + delta,
                "endBeat": clip.endBeat + delta,
                "x": clip.x,
                "above": clip.above,
                "fake": clip.fake,
                "speed": clip.speed,
                "size": clip.size,
                "alpha": clip.alpha,
            ])
        }
        editBatch(ops)
        toast = "已粘贴 \(ops.count) 个音符到第 \(String(format: "%.2f", target)) 拍"
    }

    func duplicateSelection() {
        copySelection()
        paste()
    }

    // MARK: - Hit testing

    /// Convert a point in the preview view (top-left origin) to chart space.
    func chartPoint(_ point: CGPoint, in size: CGSize) -> CGPoint {
        guard size.width > 0, size.height > 0 else { return .zero }
        let x = Double(point.x / size.width) * 2 - 1
        let y = (1 - Double(point.y / size.height) * 2) / aspect
        return CGPoint(x: x, y: y)
    }

    /// Chart space back to a point in a view of `size`.
    func viewPoint(_ chart: CGPoint, in size: CGSize) -> CGPoint {
        let px = (Double(chart.x) + 1) / 2 * Double(size.width)
        let py = (1 - (Double(chart.y) * aspect + 1) / 2) * Double(size.height)
        return CGPoint(x: px, y: py)
    }

    /// Find the note or line under a preview point.
    func hitTest(_ point: CGPoint, in size: CGSize) -> SelectionRef {
        let chart = chartPoint(point, in: size)
        var result = SelectionRef()
        if let snap = snapshot {
            var best: (note: NoteRef, distance: Double)?
            for note in snap.notes where note.visible && note.alpha > 0.05 {
                let dx = Double(chart.x) - note.x
                let dy = Double(chart.y) - note.y
                let distance = dx * dx + dy * dy
                if distance < 0.02 * 0.02 * 4 {
                    if best == nil || distance < best!.distance {
                        best = (NoteRef(line: note.line, index: note.index), distance)
                    }
                }
            }
            if let best {
                result.note = best.note
                result.line = best.note.line
                return result
            }
            // Lines: distance to the rotated segment through the origin.
            for line in snap.lines where line.visible {
                let angle = line.rotation * .pi / 180
                let dx = Double(chart.x) - line.x
                let dy = Double(chart.y) - line.y
                let perp = abs(dx * sin(angle) - dy * cos(angle))
                let along = abs(dx * cos(angle) + dy * sin(angle))
                if perp < 0.05 && along < 1.2 {
                    result.line = line.index
                    break
                }
            }
        }
        return result
    }

    // MARK: - Immersive

    func openImmersive() {
        pause()
        settings.showHud = false
        settings.showHelpers = false
    }

    func closeImmersive() {
        settings.showHud = true
        settings.showHelpers = true
    }
}

/// Small proxy so `CADisplayLink` can target a closure.
final class DisplayLinkProxy: NSObject {
    private let handler: () -> Void
    init(_ handler: @escaping () -> Void) { self.handler = handler }
    @objc func fire() { handler() }
}
