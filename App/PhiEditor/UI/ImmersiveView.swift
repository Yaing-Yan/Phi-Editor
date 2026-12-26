import SwiftUI
import UIKit
import EditorCore

/// Immersive recording: play the chart and record notes with real touches.
struct ImmersiveView: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.dismiss) private var dismiss

    @State private var recorder = ImmersiveRecorder()
    @State private var config = ImmersiveConfig()
    @State private var configured = false
    @State private var paused = false
    @State private var countdown = 3
    @State private var counting = true
    @State private var recordedCount = 0
    @State private var keptCount = 0
    @State private var startTime: Double = 0
    @State private var showToolbar = true
    @State private var lastEditNote: RecordedNote?
    /// Short-lived ripples so a touch always gives visible feedback.
    @State private var ripples: [Ripple] = []

    private struct Ripple: Identifiable {
        let id = UUID()
        var point: CGPoint
        var createdAt: Date
    }

    private var tempo: TempoMap {
        TempoMap(pairs: model.summary?.bpm ?? [[0, 120]])
    }

    var body: some View {
        GeometryReader { proxy in
            ZStack {
                Color.black.ignoresSafeArea()
                if model.videoActive, let player = model.video.player {
                    VideoLayerView(player: player, gravity: model.video.scale, alpha: model.video.alpha, dim: model.video.dim)
                        .ignoresSafeArea()
                        .allowsHitTesting(false)
                }
                if let renderer = model.renderer {
                    ChartMetalView(renderer: renderer, snapshot: model.snapshot, aspect: model.aspect)
                        .ignoresSafeArea()
                }
                MultiTouchView(onEvent: handleTouch, isEnabled: configured && !paused && !counting && !showToolbar)
                    .ignoresSafeArea()
                if !configured {
                    configPanel
                }
                if counting && configured {
                    Text(countdown > 0 ? "\(countdown)" : "开始")
                        .font(.system(size: 64, weight: .heavy, design: .rounded))
                        .foregroundStyle(Design.text)
                }
                // Same coordinate space as the touch view (full screen).
                ZStack {
                    ForEach(ripples) { ripple in
                        RippleView(createdAt: ripple.createdAt)
                            .position(ripple.point)
                    }
                }
                .ignoresSafeArea()
                .allowsHitTesting(false)
                if configured {
                    toolbar
                }
                if paused && configured {
                    VStack(spacing: 14) {
                        Text("已暂停").font(Design.title).foregroundStyle(Design.text)
                        Button("继续") {
                            paused = false
                            recorder.resume(beat: tempo.beat(forSeconds: model.time))
                            model.play()
                        }
                        .buttonStyle(PrimaryButtonStyle())
                    }
                    .padding(26)
                    .background(RoundedRectangle(cornerRadius: 16).fill(Design.panel))
                }
            }
        }
        .onAppear {
            startTime = max(0, model.time)
            model.seek(startTime)
            recorder.tempo = tempo
        }
        .onDisappear {
            model.pause()
            model.closeImmersive()
        }
        .onChange(of: model.time) { _, now in
            guard configured, !paused, !counting else { return }
            tick(now)
        }
    }

    // MARK: - Config panel

    private var configPanel: some View {
        VStack(alignment: .leading, spacing: 14) {
            Text("沉浸编辑").font(Design.title).foregroundStyle(Design.text)
            Text("用触摸演奏的方式录入音符。选择模式与音符类型后开始。")
                .font(Design.body)
                .foregroundStyle(Design.textDim)

            HStack(spacing: 8) {
                ForEach(RecordMode.allCases, id: \.self) { mode in
                    Button {
                        config.mode = mode
                    } label: {
                        VStack(spacing: 3) {
                            Text(mode.label).font(Design.headline)
                            Text(mode == .smart ? "命中已有 Perfect 时不新增" : "忠实记录每一次输入")
                                .font(Design.tiny)
                                .foregroundStyle(Design.textFaint)
                        }
                        .frame(maxWidth: .infinity)
                        .padding(10)
                        .background(RoundedRectangle(cornerRadius: 10).fill(config.mode == mode ? Design.accentDim : Design.panelRaised))
                        .overlay(RoundedRectangle(cornerRadius: 10).strokeBorder(config.mode == mode ? Design.accent : Color.clear, lineWidth: 1))
                    }
                    .buttonStyle(.plain)
                }
            }

            HStack(spacing: 8) {
                ForEach(RecordKind.allCases, id: \.self) { kind in
                    Button {
                        config.kind = kind
                    } label: {
                        Text(kind.label)
                            .font(Design.headline)
                            .frame(maxWidth: .infinity)
                            .padding(.vertical, 9)
                            .background(RoundedRectangle(cornerRadius: 9).fill(config.kind == kind ? Design.accentDim : Design.panelRaised))
                            .foregroundStyle(config.kind == kind ? Design.accent : Design.text)
                    }
                    .buttonStyle(.plain)
                }
            }

            if config.mode == .smart {
                Toggle("BPM 约束（按住时按间隔连续填充）", isOn: $config.bpmConstraint)
                    .font(Design.label)
                if config.bpmConstraint {
                    HStack(spacing: 8) {
                        Text("间隔").font(Design.label).foregroundStyle(Design.textDim)
                        Picker("间隔", selection: $config.intervalBeats) {
                            Text("1 拍").tag(1.0)
                            Text("1/2 拍").tag(0.5)
                            Text("1/4 拍").tag(0.25)
                            Text("1/8 拍").tag(0.125)
                        }
                        .labelsHidden()
                        if config.kind == .hold {
                            Toggle("连续 Hold", isOn: $config.continuousHold)
                                .font(Design.label)
                        }
                    }
                }
            }

            HStack(spacing: 8) {
                Text("判定线").font(Design.label).foregroundStyle(Design.textDim)
                NumberField(title: "line", value: Binding(
                    get: { Double(config.line) },
                    set: { config.line = max(0, Int($0.rounded())) }
                ), range: 0...4096, step: 1, decimals: 0)
                Toggle("正面", isOn: $config.above).font(Design.label)
                Text("吸附").font(Design.label).foregroundStyle(Design.textDim)
                Picker("吸附", selection: $config.snap) {
                    Text("关闭").tag(Double?.none)
                    Text("1/4").tag(Double?.some(0.25))
                    Text("1/8").tag(Double?.some(0.125))
                    Text("1/16").tag(Double?.some(0.0625))
                }
                .labelsHidden()
            }

            HStack(spacing: 8) {
                Text("输入校准").font(Design.label).foregroundStyle(Design.textDim)
                Stepper(
                    "\(Int((config.calibration * 1000).rounded())) ms",
                    value: $config.calibration,
                    in: -0.25...0.25,
                    step: 0.005
                )
                .font(Design.mono)
                Text("触控延迟补偿，正数表示音符更晚").font(Design.tiny).foregroundStyle(Design.textFaint)
            }

            HStack {
                Spacer()
                Button("取消") { dismiss() }.buttonStyle(SecondaryButtonStyle())
                Button("开始录入") { start() }.buttonStyle(PrimaryButtonStyle())
            }
        }
        .padding(22)
        .frame(width: 640)
        .background(RoundedRectangle(cornerRadius: 16).fill(Design.panel))
    }

    // MARK: - Toolbar

    private var toolbar: some View {
        VStack {
            if showToolbar {
                HStack(spacing: 10) {
                    Button {
                        showToolbar = false
                    } label: {
                        Image(systemName: "xmark").foregroundStyle(Design.text)
                    }
                    .buttonStyle(.plain)
                    Text(config.mode.label).font(Design.tiny).foregroundStyle(Design.accent)
                    Text(config.kind.label).font(Design.tiny).foregroundStyle(Design.textDim)
                    Text("已录入 \(recordedCount)").font(Design.mono).foregroundStyle(Design.text)
                    if config.bpmConstraint {
                        Text("BPM 约束 \(String(format: "%.2f", config.intervalBeats))").font(Design.tiny).foregroundStyle(Design.warn)
                    }
                    Spacer()
                    Button { model.undo() } label: { Image(systemName: "arrow.uturn.backward") }.buttonStyle(.plain)
                    Button { model.redo() } label: { Image(systemName: "arrow.uturn.forward") }.buttonStyle(.plain)
                    Button {
                        paused = true
                        model.pause()
                    } label: { Image(systemName: "pause.fill") }.buttonStyle(.plain)
                    Button {
                        model.pause()
                        dismiss()
                    } label: { Label("退出", systemImage: "chevron.left").font(Design.tiny) }
                    .buttonStyle(.plain)
                }
                .foregroundStyle(Design.text)
                .padding(.horizontal, 14)
                .padding(.vertical, 8)
                .background(RoundedRectangle(cornerRadius: 10).fill(Design.panel.opacity(0.92)))
                .padding(.top, 8)
            } else {
                // Hidden: only a small handle at the top-left. Taps elsewhere
                // must reach the touch view, so no full-screen gesture.
                HStack {
                    Button {
                        showToolbar = true
                    } label: {
                        Image(systemName: "hand.draw")
                            .foregroundStyle(Design.text.opacity(0.7))
                            .padding(10)
                    }
                    .buttonStyle(.plain)
                    Spacer()
                }
                .padding(.top, 8)
            }
            Spacer()
        }
        .allowsHitTesting(true)
    }

    // MARK: - Flow

    private func start() {
        recorder = ImmersiveRecorder(config: config, tempo: tempo)
        recorder.reset()
        configured = true
        showToolbar = false
        counting = true
        countdown = 3
        Task { @MainActor in
            for step in stride(from: 3, through: 1, by: -1) {
                countdown = step
                try? await Task.sleep(nanoseconds: 700_000_000)
            }
            countdown = 0
            try? await Task.sleep(nanoseconds: 300_000_000)
            counting = false
            model.seek(startTime)
            model.play()
        }
    }

    private func tick(_ now: Double) {
        // Freeze the existing notes for this frame so notes created in the
        // same batch cannot swallow another finger's intentional input.
        let existing = frozenNotes()
        recorder.perfectProbe = { time, x, _ in
            for note in existing {
                if abs(note.time - time) <= 0.08 && abs(note.x - x) <= 0.07 {
                    return (note.line, note.index)
                }
            }
            return nil
        }
        let actions = recorder.tick(time: now)
        apply(actions)
    }

    private func frozenNotes() -> [NoteSnapshot] {
        model.snapshot?.notes.filter { !$0.fake } ?? []
    }

    private func handleTouch(_ event: MultiTouchView.Event) {
        guard configured, !paused, !counting, !showToolbar else { return }
        let existing = frozenNotes()
        recorder.perfectProbe = { time, x, _ in
            for note in existing {
                if abs(note.time - time) <= 0.08 && abs(note.x - x) <= 0.07 {
                    return (note.line, note.index)
                }
            }
            return nil
        }
        let size = UIScreen.main.bounds.size
        let chart = model.chartPoint(event.location, in: size)
        // `UITouch.timestamp` is system uptime, not chart time. Convert it with
        // the current playhead minus the touch latency so the note lands where
        // the finger actually was.
        let time = TouchTime.chartTime(
            playhead: model.time,
            hostNow: CACurrentMediaTime(),
            touchTimestamp: event.timestamp
        )
        let actions: [RecordAction]
        switch event.phase {
        case .began:
            actions = recorder.touchDown(id: event.id, time: time, x: Double(chart.x), y: Double(chart.y))
        case .moved:
            actions = recorder.touchMoved(id: event.id, time: time, x: Double(chart.x), y: Double(chart.y))
        case .ended:
            actions = recorder.touchUp(id: event.id, time: time, x: Double(chart.x), y: Double(chart.y))
        case .cancelled:
            recorder.cancel(id: event.id)
            actions = []
        }
        spawnRipple(event.location)
        apply(actions)
    }

    private func spawnRipple(_ point: CGPoint) {
        let ripple = Ripple(point: point, createdAt: Date())
        ripples.append(ripple)
        Task { @MainActor in
            try? await Task.sleep(nanoseconds: 420_000_000)
            ripples.removeAll { $0.id == ripple.id }
        }
    }

    private func apply(_ actions: [RecordAction]) {
        for action in actions {
            switch action {
            case .create(let note):
                var op: [String: Any] = [
                    "cmd": "add_note",
                    "line": note.line,
                    "kind": note.kind.rawValue,
                    "beat": note.beat,
                    "endBeat": note.endBeat,
                    "x": note.x,
                    "above": note.above,
                    "fake": note.fake,
                ]
                if note.kind == .hold {
                    op["endBeat"] = note.endBeat
                }
                model.edit(op)
                recordedCount += 1
                lastEditNote = note
            case .keepExisting:
                keptCount += 1
            }
        }
    }
}

/// Expanding ring shown for a moment after every recorded touch.
private struct RippleView: View {
    let createdAt: Date
    @State private var progress: CGFloat = 0

    var body: some View {
        Circle()
            .strokeBorder(Design.accent.opacity(0.9 - 0.9 * progress), lineWidth: 3)
            .frame(width: 30 + 60 * progress, height: 30 + 60 * progress)
            .onAppear {
                withAnimation(.easeOut(duration: 0.4)) { progress = 1 }
            }
            .allowsHitTesting(false)
    }
}
