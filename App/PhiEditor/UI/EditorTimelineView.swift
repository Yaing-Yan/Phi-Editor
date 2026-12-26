import SwiftUI
import EditorCore

/// Time-ordered editor timeline: ruler, note track, event tracks and block
/// track. It is a primary editing surface, not a progress bar.
struct EditorTimelineView: View {
    @EnvironmentObject private var model: AppModel

    @State private var viewport = TimelineViewport(start: 0, secondsPerPoint: 0.12)
    @State private var scrollAnchor: Double?
    @State private var lastMagnification: CGFloat = 1

    private let rulerHeight: CGFloat = 24
    private let rowHeight: CGFloat = 18

    private var tempo: TempoMap {
        TempoMap(pairs: model.summary?.bpm ?? [[0, 120]])
    }

    var body: some View {
        GeometryReader { proxy in
            ZStack(alignment: .topLeading) {
                Canvas { context, size in
                    draw(context: &context, size: size)
                }
                .contentShape(Rectangle())
                .gesture(
                    DragGesture(minimumDistance: 0)
                        .onChanged { value in
                            if value.startLocation.y <= rulerHeight {
                                let seconds = viewport.seconds(forX: Double(value.location.x))
                                model.seek(max(0, seconds))
                            } else if scrollAnchor == nil {
                                scrollAnchor = viewport.start - Double(value.translation.width) * viewport.secondsPerPoint
                            } else if let anchor = scrollAnchor {
                                viewport.start = max(0, anchor - Double(value.translation.width) * viewport.secondsPerPoint)
                            }
                        }
                        .onEnded { value in
                            scrollAnchor = nil
                            if value.startLocation.y > rulerHeight && abs(value.translation.width) < 6 {
                                select(at: value.location, size: proxy.size)
                            }
                        }
                )
                .simultaneousGesture(
                    MagnifyGesture()
                        .onChanged { value in
                            let factor = Double(1 / max(0.2, value.magnification / lastMagnification))
                            let anchorX = Double(value.startLocation.x)
                            let anchorSeconds = viewport.seconds(forX: anchorX)
                            viewport.zoom(factor: factor, anchorX: anchorX, anchorSeconds: anchorSeconds)
                            lastMagnification = value.magnification
                        }
                        .onEnded { _ in
                            lastMagnification = 1
                        }
                )
            }
        }
        .background(Design.panelSunken)
        .onChange(of: model.time) { _, new in
            // Follow the playhead when it leaves the visible range.
            let visible = viewport.seconds(forX: 400)
            if new > visible || new < viewport.start {
                viewport.start = max(0, new - 1.0)
            }
        }
    }

    // MARK: - Drawing

    private func draw(context: inout GraphicsContext, size: CGSize) {
        let map = tempo
        let width = Double(size.width)
        let endSeconds = viewport.seconds(forX: width)

        // Ruler: one label per second, stronger line per beat.
        context.fill(Path(CGRect(x: 0, y: 0, width: size.width, height: rulerHeight)), with: .color(Design.panel))
        let beatStep = max(0.25, 1.0 / 4)
        var beat = (map.beat(forSeconds: viewport.start) / beatStep).rounded(.down) * beatStep
        while map.seconds(forBeat: beat) <= endSeconds && beat >= 0 {
            let seconds = map.seconds(forBeat: beat)
            let x = viewport.x(forSeconds: seconds)
            if x >= 0 {
                let major = abs(beat - beat.rounded()) < 1e-6
                var path = Path()
                path.move(to: CGPoint(x: x, y: major ? 0 : rulerHeight * 0.5))
                path.addLine(to: CGPoint(x: x, y: rulerHeight))
                context.stroke(path, with: .color(Color.white.opacity(major ? 0.28 : 0.10)), lineWidth: 1)
                if major && Int(beat) % 4 == 0 {
                    context.draw(
                        Text("\(Int(beat))")
                            .font(.system(size: 9, design: .monospaced))
                            .foregroundColor(Design.textFaint),
                        at: CGPoint(x: x + 10, y: rulerHeight * 0.5)
                    )
                }
            }
            beat += beatStep
        }

        // Waveform row (real decoded peaks, not a synthetic curve).
        let waveY = rulerHeight + 2
        let waveH: CGFloat = 26
        context.fill(Path(CGRect(x: 0, y: waveY, width: size.width, height: waveH)), with: .color(Design.panel.opacity(0.55)))
        let peaks = model.audio.peaks
        if !peaks.isEmpty, model.audio.duration > 0 {
            let duration = model.audio.duration
            var wave = Path()
            let step = max(2.0, Double(size.width) / 600.0)
            var x = 0.0
            while x < Double(size.width) {
                let t = viewport.seconds(forX: x)
                if t >= 0 && t <= duration {
                    let idx = min(peaks.count - 1, max(0, Int(t / duration * Double(peaks.count - 1))))
                    let h = CGFloat(peaks[idx]) * waveH
                    wave.addRect(CGRect(x: CGFloat(x), y: waveY + (waveH - h) / 2, width: CGFloat(step / 2), height: h))
                }
                x += step
            }
            context.fill(wave, with: .color(Design.accent.opacity(0.35)))
        }

        // Note track.
        let noteY = waveY + waveH + 4
        context.fill(Path(CGRect(x: 0, y: noteY, width: size.width, height: rowHeight)), with: .color(Design.panel))
        if let notes = model.timeline?.notes {
            for note in notes where note.time <= endSeconds && note.endTime >= viewport.start {
                let x = viewport.x(forSeconds: note.time)
                let w = max(3, viewport.x(forSeconds: note.endTime) - x)
                let isSelected = model.selection.note == NoteRef(line: note.line, index: note.index)
                let color = isSelected ? Design.accent : Design.noteColor(kindName(note.kind))
                let rect = CGRect(x: x, y: noteY + 3, width: w, height: rowHeight - 6)
                context.fill(Path(roundedRect: rect, cornerRadius: 2), with: .color(color.opacity(note.fake ? 0.4 : 0.9)))
            }
        }

        // Event tracks (one row per kind).
        let kinds = ["moveX", "moveY", "rotate", "alpha", "speed"]
        var y = noteY + rowHeight + 4
        if let events = model.timeline?.events {
            for kind in kinds {
                context.fill(Path(CGRect(x: 0, y: y, width: size.width, height: rowHeight)), with: .color(Design.panel.opacity(0.6)))
                context.draw(
                    Text(kind).font(.system(size: 9)).foregroundColor(Design.textFaint),
                    at: CGPoint(x: 18, y: y + rowHeight / 2)
                )
                for event in events where event.kind == kind {
                    let start = map.seconds(forBeat: event.startBeat)
                    let end = map.seconds(forBeat: event.endBeat)
                    guard end >= viewport.start, start <= endSeconds else { continue }
                    let x = viewport.x(forSeconds: start)
                    let w = max(2, viewport.x(forSeconds: end) - x)
                    let rect = CGRect(x: x, y: y + 4, width: w, height: rowHeight - 8)
                    let tint = kind == "speed" ? Design.warn : Design.secondary
                    context.fill(Path(roundedRect: rect, cornerRadius: 2), with: .color(tint.opacity(0.65)))
                }
                y += rowHeight + 2
            }
        }

        // Block track.
        context.fill(Path(CGRect(x: 0, y: y, width: size.width, height: rowHeight)), with: .color(Design.panel.opacity(0.6)))
        if let blocks = model.timeline?.blocks {
            for block in blocks {
                let start = block.appear
                let end = block.disappear
                guard end >= viewport.start, start <= endSeconds else { continue }
                let x = viewport.x(forSeconds: start)
                let w = max(3, viewport.x(forSeconds: end) - x)
                let rect = CGRect(x: x, y: y + 4, width: w, height: rowHeight - 8)
                context.fill(Path(roundedRect: rect, cornerRadius: 2), with: .color((block.subtract ? Design.warn : Design.danger).opacity(0.5)))
            }
        }

        // Loop region.
        if model.settings.loopEnabled && model.settings.loopEnd > model.settings.loopStart {
            let x0 = viewport.x(forSeconds: model.settings.loopStart)
            let x1 = viewport.x(forSeconds: model.settings.loopEnd)
            context.fill(Path(CGRect(x: x0, y: rulerHeight, width: max(0, x1 - x0), height: size.height - rulerHeight)),
                         with: .color(Design.accent.opacity(0.06)))
        }

        // Playhead.
        let playheadX = viewport.x(forSeconds: model.time)
        var head = Path()
        head.move(to: CGPoint(x: playheadX, y: 0))
        head.addLine(to: CGPoint(x: playheadX, y: size.height))
        context.stroke(head, with: .color(Design.accent), lineWidth: 1.5)
    }

    // MARK: - Interaction

    private func kindName(_ kind: Int) -> String {
        switch kind {
        case 2: return "hold"
        case 3: return "flick"
        case 4: return "drag"
        default: return "tap"
        }
    }

    private func select(at point: CGPoint, size: CGSize) {
        let seconds = viewport.seconds(forX: Double(point.x))
        guard let notes = model.timeline?.notes else { return }
        var best: (note: AppModel.TimelineData.Note, distance: Double)?
        for note in notes {
            let d = abs(note.time - seconds)
            if d < 0.25 && (best == nil || d < best!.distance) {
                best = (note, d)
            }
        }
        if let best {
            model.selection = SelectionRef(line: best.note.line, note: NoteRef(line: best.note.line, index: best.note.index))
            model.settings.inspectorTab = .note
            model.seek(best.note.time)
        }
    }
}
