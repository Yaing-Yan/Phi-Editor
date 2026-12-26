import SwiftUI
import UIKit
import EditorCore

/// Full-screen play mode. It uses the same runtime snapshot as the editor, so
/// what you see here is exactly what the preview and the export describe.
struct PlayView: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.dismiss) private var dismiss

    @State private var score = ScoreState()
    @State private var judged: Set<NoteRef> = []
    @State private var autoPlay = false
    @State private var countdown = 3
    @State private var counting = true
    @State private var lastJudgement: Judgement?
    @State private var lastJudgementDate = Date.distantPast
    @State private var showPause = false
    @State private var startTime: Double = 0
    /// Holds currently under a finger, keyed by touch id.
    @State private var activeHolds: [Int: ActiveHold] = [:]

    private struct ActiveHold {
        var ref: NoteRef
        var start: Judgement
        var endTime: Double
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
                MultiTouchView(onEvent: handleTouch, isEnabled: !showPause && !counting)
                    .ignoresSafeArea()
                hud(size: proxy.size)
                if counting {
                    countdownOverlay
                }
                if showPause {
                    pauseOverlay
                }
            }
            .statusBarHidden()
        }
        .onAppear {
            startTime = max(0, model.time)
            model.seek(startTime)
            score.reset()
            judged.removeAll()
            beginCountdown()
        }
        .onDisappear {
            model.pause()
        }
        .onChange(of: model.time) { _, now in
            processFrame(now)
        }
    }

    // MARK: - HUD

    private func hud(size: CGSize) -> some View {
        VStack {
            HStack(alignment: .top) {
                VStack(alignment: .leading, spacing: 2) {
                    Text(String(format: "%07d", Int(score.accuracy * 1_000_000)))
                        .font(Design.playFont(30))
                        .foregroundStyle(Design.text)
                    Text(String(format: "%.2f%%", score.accuracy * 100))
                        .font(Design.playFont(14))
                        .foregroundStyle(Design.textDim)
                }
                Spacer()
                VStack(alignment: .trailing, spacing: 2) {
                    Text("\(score.combo)").font(Design.playFont(26))
                        .foregroundStyle(Design.accent)
                    Text("COMBO").font(Design.playFont(12)).foregroundStyle(Design.textFaint)
                }
            }
            Spacer()
            HStack(spacing: 14) {
                count("Perfect", score.perfect, Design.accent)
                count("Good", score.good, Design.ok)
                count("Bad", score.bad, Design.warn)
                count("Miss", score.miss, Design.danger)
            }
            .padding(.bottom, 6)
            if let lastJudgement, Date().timeIntervalSince(lastJudgementDate) < 0.5 {
                Text(lastJudgement.label)
                    .font(Design.playFont(18))
                    .foregroundStyle(lastJudgement == .perfect ? Design.accent : Design.textDim)
            }
            HStack(spacing: 10) {
                Button { showPause = true; model.pause() } label: {
                    Label("暂停", systemImage: "pause.fill")
                }
                .buttonStyle(SecondaryButtonStyle())
                Toggle(isOn: $autoPlay) {
                    Text("AutoPlay").font(Design.label).foregroundStyle(Design.text)
                }
                .toggleStyle(.switch)
                .scaleEffect(0.8)
                Button {
                    model.pause()
                    dismiss()
                } label: {
                    Label("返回编辑器", systemImage: "chevron.left")
                }
                .buttonStyle(SecondaryButtonStyle())
            }
            .padding(.bottom, 12)
        }
        .padding(20)
    }

    private func count(_ title: String, _ value: Int, _ color: Color) -> some View {
        VStack(spacing: 1) {
            Text("\(value)").font(Design.mono).foregroundStyle(color)
            Text(title).font(.system(size: 9)).foregroundStyle(Design.textFaint)
        }
        .frame(minWidth: 52)
    }

    private var countdownOverlay: some View {
        Text(countdown > 0 ? "\(countdown)" : "开始")
            .font(.system(size: 72, weight: .heavy, design: .rounded))
            .foregroundStyle(Design.text)
            .padding(40)
            .background(Circle().fill(Color.black.opacity(0.4)))
    }

    private var pauseOverlay: some View {
        VStack(spacing: 16) {
            Text("已暂停").font(Design.title).foregroundStyle(Design.text)
            HStack(spacing: 10) {
                Button("继续") {
                    showPause = false
                    model.play()
                }
                .buttonStyle(PrimaryButtonStyle())
                Button("重试") {
                    score.reset()
                    judged.removeAll()
                    model.seek(startTime)
                    showPause = false
                    beginCountdown()
                }
                .buttonStyle(SecondaryButtonStyle())
                Button("返回编辑器") {
                    model.pause()
                    dismiss()
                }
                .buttonStyle(SecondaryButtonStyle())
            }
        }
        .padding(28)
        .background(RoundedRectangle(cornerRadius: 16).fill(Design.panel))
    }

    // MARK: - Loop

    private func beginCountdown() {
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

    private func processFrame(_ now: Double) {
        guard !counting, !showPause, let snapshot = model.snapshot else { return }
        // A held note that reaches its end while still held is scored with its
        // start judgement.
        // Snapshot the finished holds first: mutating a dictionary while
        // iterating it is a runtime error.
        let finished = activeHolds.filter { now >= $0.value.endTime }
        for (id, hold) in finished {
            apply(hold.start, to: hold.ref)
            activeHolds.removeValue(forKey: id)
        }
        for note in snapshot.notes where !note.fake {
            let ref = NoteRef(line: note.line, index: note.index)
            if judged.contains(ref) { continue }
            if autoPlay && now >= note.time {
                apply(.perfect, to: ref)
                continue
            }
            if JudgeEngine.isMissed(noteTime: note.time, now: now) {
                apply(.miss, to: ref)
            }
        }
    }

    private func handleTouch(_ event: MultiTouchView.Event) {
        guard !counting, !showPause, !autoPlay else { return }
        switch event.phase {
        case .began:
            beginTouch(event)
        case .ended, .cancelled:
            // Release: a hold released too early is downgraded.
            if let hold = activeHolds.removeValue(forKey: event.id) {
                let judgement = HoldJudge.releaseJudgement(
                    time: model.time,
                    holdEndTime: hold.endTime,
                    start: hold.start
                ) ?? hold.start
                apply(judgement, to: hold.ref)
            }
        case .moved:
            break
        }
    }

    private func beginTouch(_ event: MultiTouchView.Event) {
        guard let snapshot = model.snapshot else { return }
        let chart = model.chartPoint(event.location, in: UIScreen.main.bounds.size)
        // A touch inside an active block area is removed from the touch list:
        // notes under it simply miss. Even-odd with the inset rect, matching
        // the official TryGetBlockingBlock.
        if BlockTouch.blocked(blocks: snapshot.blocks, x: Double(chart.x), y: Double(chart.y), aspect: model.aspect) {
            return
        }
        let now = model.time
        var best: (note: NoteSnapshot, judgement: Judgement)?
        for note in snapshot.notes where !note.fake {
            let ref = NoteRef(line: note.line, index: note.index)
            if judged.contains(ref) { continue }
            guard JudgeEngine.isWithinX(Double(chart.x), noteX: note.x, noteWidth: note.scaleX) else { continue }
            guard let judgement = JudgeEngine.judgement(delta: now - note.time) else { continue }
            if best == nil {
                best = (note, judgement)
            }
        }
        guard let best else { return }
        let ref = NoteRef(line: best.note.line, index: best.note.index)
        if best.note.isHold {
            // Holds are scored on release or at the end of the hold.
            activeHolds[event.id] = ActiveHold(ref: ref, start: best.judgement, endTime: best.note.holdEndTime)
            judged.insert(ref)
        } else {
            apply(best.judgement, to: ref)
        }
    }

    private func apply(_ judgement: Judgement, to ref: NoteRef) {
        judged.insert(ref)
        score.apply(judgement)
        lastJudgement = judgement
        lastJudgementDate = Date()
        if judgement == .perfect || judgement == .good,
           let note = model.snapshot?.notes.first(where: { $0.line == ref.line && $0.index == ref.index }) {
            model.renderer?.addHitEffect(x: note.x, y: note.y, perfect: judgement == .perfect)
        }
    }
}
