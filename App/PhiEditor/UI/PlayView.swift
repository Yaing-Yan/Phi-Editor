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
        // Layout follows Phi-TKC's gameplay HUD: pause top-left, score top-right
        // with the accuracy under it, combo centred near the top, song name
        // bottom-left and the difficulty bottom-right. The judgement counters
        // and editor controls are ours (Phi-TKC has no such row).
        ZStack {
            // Top progress bar.
            VStack {
                GeometryReader { proxy in
                    let total = max(model.audio.duration, 1e-6)
                    let progress = min(1, max(0, model.time / total))
                    ZStack(alignment: .leading) {
                        Rectangle().fill(Color.white.opacity(0.12))
                        Rectangle().fill(Design.accent.opacity(0.85))
                            .frame(width: proxy.size.width * progress)
                    }
                }
                .frame(height: 3)
                Spacer()
            }

            // Pause (top-left).
            VStack {
                HStack {
                    Button { showPause = true; model.pause() } label: {
                        HStack(spacing: 3) {
                            RoundedRectangle(cornerRadius: 1).frame(width: 5, height: 17)
                            RoundedRectangle(cornerRadius: 1).frame(width: 5, height: 17)
                        }
                        .foregroundStyle(Design.text.opacity(0.85))
                        .padding(8)
                    }
                    .buttonStyle(.plain)
                    Spacer()
                }
                .padding(.leading, 8)
                .padding(.top, 10)
                Spacer()
            }

            // Score (top-right) + accuracy under it.
            VStack {
                HStack {
                    Spacer()
                    VStack(alignment: .trailing, spacing: 0) {
                        Text(String(format: "%07d", Int(score.accuracy * 1_000_000)))
                            .font(Design.playFont(34))
                            .foregroundStyle(Design.text)
                        Text(String(format: "%.2f%%", score.accuracy * 100))
                            .font(Design.playFont(16))
                            .foregroundStyle(Color.white.opacity(0.7))
                    }
                }
                .padding(.trailing, 18)
                .padding(.top, 8)
                Spacer()
            }

            // Combo (centred, upper third).
            VStack {
                Text("\(score.combo)")
                    .font(Design.playFont(44))
                    .foregroundStyle(Design.text)
                    .opacity(score.combo >= 3 ? 1 : 0)
                Text("COMBO")
                    .font(Design.playFont(15))
                    .foregroundStyle(Color.white.opacity(0.6))
                    .opacity(score.combo >= 3 ? 1 : 0)
                Spacer()
            }
            .padding(.top, 74)

            // Judgement counts + last judgement (editor-only row).
            VStack {
                Spacer()
                if let lastJudgement, Date().timeIntervalSince(lastJudgementDate) < 0.5 {
                    Text(lastJudgement.label)
                        .font(Design.playFont(20))
                        .foregroundStyle(lastJudgement == .perfect ? Design.accent : Design.textDim)
                        .padding(.bottom, 4)
                }
                HStack(spacing: 14) {
                    count("Perfect", score.perfect, Design.accent)
                    count("Good", score.good, Design.ok)
                    count("Bad", score.bad, Design.warn)
                    count("Miss", score.miss, Design.danger)
                }
                HStack(spacing: 10) {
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
                .padding(.top, 4)
                .padding(.bottom, 10)
            }

            // Song name (bottom-left) and level (bottom-right).
            VStack {
                Spacer()
                HStack(alignment: .bottom) {
                    VStack(alignment: .leading, spacing: 1) {
                        Text(model.summary?.name ?? "")
                            .font(Design.playFont(18))
                            .foregroundStyle(Design.text)
                        Text(model.summary?.composer ?? "")
                            .font(Design.playFont(11))
                            .foregroundStyle(Color.white.opacity(0.55))
                    }
                    Spacer()
                    Text(model.summary?.level ?? "")
                        .font(Design.playFont(18))
                        .foregroundStyle(Design.text)
                }
                .padding(.horizontal, 18)
                .padding(.bottom, 46)
            }
        }
        .padding(.top, 3)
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
