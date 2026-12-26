import SwiftUI
import UniformTypeIdentifiers
import EditorCore

/// Main editor workspace: preview + inspector + timeline.
struct EditorView: View {
    @EnvironmentObject private var model: AppModel
    @State private var timelineHeight: CGFloat = 220
    @State private var showPlay = false
    @State private var showImmersive = false
    @State private var showExport = false
    @State private var exportDocument: PackageDocument?
    @State private var exportName = "chart.pez"
    @State private var showSettings = false
    @State private var dragNote: NoteRef?
    @State private var ghostPoint: CGPoint?

    var body: some View {
        VStack(spacing: 0) {
            topBar
            Divider().overlay(Color.white.opacity(0.06))
            HStack(spacing: 0) {
                previewPane
                Divider().overlay(Color.white.opacity(0.06))
                InspectorView()
                    .frame(width: 330)
            }
            Divider().overlay(Color.white.opacity(0.06))
            transportBar
            Divider().overlay(Color.white.opacity(0.06))
            timelinePane
        }
        .background(Design.canvas)
        .sheet(isPresented: $showPlay) {
            PlayView()
                .environmentObject(model)
                .interactiveDismissDisabled()
        }
        .fullScreenCover(isPresented: $showImmersive) {
            ImmersiveView()
                .environmentObject(model)
        }
        .sheet(isPresented: $showSettings) {
            SettingsSheet()
                .environmentObject(model)
        }
        .fileExporter(isPresented: $showExport, document: exportDocument, contentType: .data, defaultFilename: exportName) { result in
            if case .success(let url) = result {
                model.toast = "已导出到 \(url.lastPathComponent)"
            }
        }
        .onDisappear { model.pause() }
    }

    // MARK: - Top bar

    private var topBar: some View {
        HStack(spacing: 10) {
            Button {
                model.pause()
                model.close()
            } label: {
                Label("工程", systemImage: "chevron.left")
                    .font(Design.label)
                    .foregroundStyle(Design.text)
            }
            .buttonStyle(.plain)

            Text(model.projectTitle)
                .font(Design.headline)
                .foregroundStyle(Design.text)
                .lineLimit(1)
            if let summary = model.summary {
                Text(summary.formatLabel)
                    .font(Design.tiny)
                    .foregroundStyle(Design.accent)
                    .padding(.horizontal, 6)
                    .padding(.vertical, 2)
                    .background(Capsule().fill(Design.accentDim))
            }
            if model.session.dirty {
                Circle().fill(Design.warn).frame(width: 6, height: 6)
            }

            Spacer()

            Button { model.undo() } label: { Image(systemName: "arrow.uturn.backward") }
                .disabled(!model.canUndo)
                .keyboardShortcut("z", modifiers: .command)
                .buttonStyle(.plain)
            Button { model.redo() } label: { Image(systemName: "arrow.uturn.forward") }
                .disabled(!model.canRedo)
                .keyboardShortcut("z", modifiers: [.command, .shift])
                .buttonStyle(.plain)
            Button { model.save() } label: { Image(systemName: "square.and.arrow.down") }
                .keyboardShortcut("s", modifiers: .command)
                .buttonStyle(.plain)

            Divider().frame(height: 20).overlay(Color.white.opacity(0.1))

            Button {
                model.openImmersive()
                showImmersive = true
            } label: {
                Label("沉浸编辑", systemImage: "hand.draw")
                    .font(Design.label)
                    .foregroundStyle(Design.text)
            }
            .buttonStyle(.plain)

            Button { showSettings = true } label: { Image(systemName: "gearshape") }
                .buttonStyle(.plain)

            Button { exportPackage() } label: {
                Label("导出", systemImage: "square.and.arrow.up")
                    .font(Design.label)
                    .foregroundStyle(Design.canvas)
                    .padding(.horizontal, 12)
                    .padding(.vertical, 7)
                    .background(RoundedRectangle(cornerRadius: Design.controlRadius).fill(Design.accent))
            }
            .buttonStyle(.plain)
        }
        .foregroundStyle(Design.text)
        .padding(.horizontal, 14)
        .padding(.vertical, 10)
        .background(Design.panel)
    }

    private func exportPackage() {
        do {
            let tmp = FileManager.default.temporaryDirectory.appendingPathComponent("PhiEditor-export.pez")
            _ = try model.session.save(path: tmp.path)
            let data = try Data(contentsOf: tmp)
            exportDocument = PackageDocument(data: data)
            exportName = (model.projectTitle.isEmpty ? "chart" : model.projectTitle) + ".pez"
            showExport = true
        } catch {
            model.toast = error.localizedDescription
        }
    }

    // MARK: - Preview

    private var previewPane: some View {
        GeometryReader { proxy in
            ZStack {
                if model.videoActive, let player = model.video.player {
                    VideoLayerView(player: player, gravity: model.video.scale, alpha: model.video.alpha, dim: model.video.dim)
                        .ignoresSafeArea()
                        .allowsHitTesting(false)
                }
                if let renderer = model.renderer {
                    ChartMetalView(renderer: renderer, snapshot: model.snapshot, aspect: model.aspect)
                        .gesture(
                            DragGesture(minimumDistance: 2)
                                .onChanged { value in
                                    // Grabbing a note starts a horizontal move.
                                    if dragNote == nil {
                                        let hit = model.hitTest(value.startLocation, in: proxy.size)
                                        if let note = hit.note {
                                            dragNote = note
                                            model.selection = hit
                                        }
                                    }
                                    if dragNote != nil { ghostPoint = value.location }
                                }
                                .onEnded { value in
                                    defer {
                                        dragNote = nil
                                        ghostPoint = nil
                                    }
                                    guard let note = dragNote else {
                                        model.selection = model.hitTest(value.location, in: proxy.size)
                                        return
                                    }
                                    let chart = model.chartPoint(value.location, in: proxy.size)
                                    // RPE positionX is in -675..675; Official is in 1/0.1125 units.
                                    let scale = model.summary?.format == "phigros" ? 1.0 / 0.1125 : 675.0
                                    model.edit([
                                        "cmd": "set_note",
                                        "line": note.line,
                                        "index": note.index,
                                        "field": "positionX",
                                        "value": Double(chart.x) * scale,
                                    ])
                                }
                        )
                } else {
                    Text("此设备不支持 Metal").foregroundStyle(Design.textDim)
                }
                if model.settings.showGrid {
                    Canvas { context, size in
                        var path = Path()
                        let mid = CGPoint(x: size.width / 2, y: size.height / 2)
                        path.move(to: CGPoint(x: mid.x, y: 0))
                        path.addLine(to: CGPoint(x: mid.x, y: size.height))
                        path.move(to: CGPoint(x: 0, y: mid.y))
                        path.addLine(to: CGPoint(x: size.width, y: mid.y))
                        context.stroke(path, with: .color(Color.white.opacity(0.12)), lineWidth: 1)
                    }
                    .allowsHitTesting(false)
                }
                if model.settings.showHelpers {
                    overlayCanvas(size: proxy.size)
                        .allowsHitTesting(false)
                }
                if let summary = model.summary, model.settings.showHud {
                    VStack {
                        HStack {
                            Text(summary.name)
                                .font(Design.label)
                                .foregroundStyle(Design.text.opacity(0.85))
                            Spacer()
                            Text("\(summary.notes) 音符 · \(summary.judgeLines) 判定线")
                                .font(Design.tiny)
                                .foregroundStyle(Design.text.opacity(0.7))
                        }
                        .padding(10)
                        Spacer()
                    }
                }
            }
            .background(Color.black)
        }
    }

    /// Text events, selection handles and off-screen markers.
    private func overlayCanvas(size: CGSize) -> some View {
        Canvas { context, canvasSize in
            guard let snap = model.snapshot else { return }
            for line in snap.lines where line.isText && !line.text.isEmpty {
                let point = model.viewPoint(CGPoint(x: line.x, y: line.y), in: canvasSize)
                context.draw(
                    Text(line.text).font(.system(size: 16, weight: .semibold)).foregroundColor(Color.white.opacity(line.alpha)),
                    at: point
                )
            }
            if let ghost = ghostPoint {
                let rect = CGRect(x: ghost.x - 22, y: ghost.y - 14, width: 44, height: 28)
                context.stroke(Path(roundedRect: rect, cornerRadius: 6), with: .color(Design.warn), lineWidth: 2)
            }
            if let note = model.selection.note,
               let selected = snap.notes.first(where: { $0.line == note.line && $0.index == note.index }) {
                let point = model.viewPoint(CGPoint(x: selected.x, y: selected.y), in: canvasSize)
                let rect = CGRect(x: point.x - 26, y: point.y - 18, width: 52, height: 36)
                context.stroke(Path(roundedRect: rect, cornerRadius: 6), with: .color(Design.accent), lineWidth: 2)
            }
            if let block = model.selection.block,
               let selected = snap.blocks.first(where: { $0.index == block }) {
                let center = model.viewPoint(CGPoint(x: selected.x, y: selected.y), in: canvasSize)
                let halfWidth = selected.halfX / 2 * Double(canvasSize.width)
                let halfHeight = selected.halfY / 2 * Double(canvasSize.height)
                let rect = CGRect(x: center.x - halfWidth, y: center.y - halfHeight, width: halfWidth * 2, height: halfHeight * 2)
                context.stroke(Path(rect), with: .color(Design.warn), lineWidth: 2)
            }
        }
    }

    // MARK: - Transport

    private var transportBar: some View {
        HStack(spacing: 12) {
            Button { model.togglePlay() } label: {
                Image(systemName: model.playing ? "pause.fill" : "play.fill")
                    .font(.system(size: 15))
                    .foregroundStyle(Design.canvas)
                    .frame(width: 34, height: 30)
                    .background(RoundedRectangle(cornerRadius: 8).fill(Design.accent))
            }
            .keyboardShortcut(.space, modifiers: [])
            .buttonStyle(.plain)

            Button { showPlay = true } label: {
                Label("试玩", systemImage: "gamecontroller")
                    .font(Design.label)
                    .foregroundStyle(Design.text)
            }
            .buttonStyle(.plain)

            Text(timeLabel)
                .font(Design.mono)
                .foregroundStyle(Design.text)
                .frame(width: 84, alignment: .leading)

            Text(beatLabel)
                .font(Design.mono)
                .foregroundStyle(Design.textDim)
                .frame(width: 84, alignment: .leading)

            Text("BPM \(bpmLabel)")
                .font(Design.mono)
                .foregroundStyle(Design.textDim)
                .frame(width: 96, alignment: .leading)

            Spacer()

            if model.selection.note != nil {
                Button { model.deleteSelection() } label: {
                    Label("删除", systemImage: "trash")
                        .font(Design.label)
                        .foregroundStyle(Design.danger)
                }
                .keyboardShortcut(.delete, modifiers: .command)
                .buttonStyle(.plain)
            }

            HStack(spacing: 6) {
                Text("×\(String(format: "%.2f", model.settings.playSpeed))")
                    .font(Design.mono)
                    .foregroundStyle(Design.textDim)
                Stepper("", value: $model.settings.playSpeed, in: 0.25...2.0, step: 0.25)
                    .labelsHidden()
                    .scaleEffect(0.8)
            }

            Button { model.stepFrame(-1) } label: { Image(systemName: "backward.frame") }
                .keyboardShortcut(.leftArrow, modifiers: [])
                .buttonStyle(.plain)
            Button { model.stepFrame(1) } label: { Image(systemName: "forward.frame") }
                .keyboardShortcut(.rightArrow, modifiers: [])
                .buttonStyle(.plain)

            Toggle(isOn: $model.settings.loopEnabled) {
                Text("循环").font(Design.label).foregroundStyle(Design.textDim)
            }
            .toggleStyle(.switch)
            .scaleEffect(0.75)
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 8)
        .background(Design.panel)
    }

    private var timeLabel: String {
        let t = max(0, model.time)
        let minutes = Int(t) / 60
        let seconds = t - Double(minutes * 60)
        return String(format: "%02d:%06.3f", minutes, seconds)
    }

    private var beatLabel: String {
        BeatTriple.from(beats: model.snapshot?.beat ?? 0).display
    }

    private var bpmLabel: String {
        let bpm = model.snapshot?.bpm ?? model.summary?.bpm.first?.last ?? 120
        return String(format: "%.2f", bpm)
    }

    // MARK: - Timeline

    private var timelinePane: some View {
        VStack(spacing: 0) {
            ZStack(alignment: .top) {
                Rectangle()
                    .fill(Design.panelSunken)
                    .frame(height: 5)
                    .contentShape(Rectangle())
                    .gesture(
                        DragGesture()
                            .onChanged { value in
                                timelineHeight = min(max(timelineHeight - value.translation.height, 140), 460)
                            }
                    )
            }
            EditorTimelineView()
                .frame(height: timelineHeight)
        }
    }
}

/// File document used by the export sheet.
struct PackageDocument: FileDocument {
    static var readableContentTypes: [UTType] { [.data] }
    var data: Data

    init(data: Data) { self.data = data }

    init(configuration: ReadConfiguration) throws {
        data = configuration.file.regularFileContents ?? Data()
    }

    func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
        FileWrapper(regularFileWithContents: data)
    }
}

/// Editor settings sheet.
struct SettingsSheet: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            Text("编辑器设置").font(Design.title).foregroundStyle(Design.text)

            VStack(alignment: .leading, spacing: 8) {
                Text("吸附").font(Design.label).foregroundStyle(Design.textDim)
                Picker("吸附", selection: $model.settings.snapDivision) {
                    Text("关闭").tag(Double?.none)
                    Text("1").tag(Double?.some(1.0))
                    Text("1/2").tag(Double?.some(0.5))
                    Text("1/4").tag(Double?.some(0.25))
                    Text("1/8").tag(Double?.some(0.125))
                    Text("1/16").tag(Double?.some(0.0625))
                }
                .pickerStyle(.segmented)
            }

            Toggle("显示网格", isOn: $model.settings.showGrid)
            Toggle("显示辅助线与文字", isOn: $model.settings.showHelpers)
            Toggle("显示 HUD", isOn: $model.settings.showHud)
            Toggle("显示判定线", isOn: $model.settings.showLines)
            Toggle("低性能模式", isOn: $model.settings.lowPower)

            HStack {
                Text("循环区间").font(Design.label).foregroundStyle(Design.textDim)
                NumberField(title: "起", value: $model.settings.loopStart, step: 0.1, decimals: 2, unit: "s")
                Text("→").foregroundStyle(Design.textFaint)
                NumberField(title: "止", value: $model.settings.loopEnd, step: 0.1, decimals: 2, unit: "s")
            }

            HStack {
                Spacer()
                Button("完成") { dismiss() }.buttonStyle(PrimaryButtonStyle())
            }
        }
        .padding(22)
        .frame(width: 520)
        .background(Design.panel)
        .preferredColorScheme(.dark)
    }
}
