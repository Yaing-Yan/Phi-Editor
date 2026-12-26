import SwiftUI
import EditorCore

/// Time-ordered editor timeline: ruler, waveform, note track, event tracks and
/// block track. It is a primary editing surface, not a progress bar.
struct EditorTimelineView: View {
    @EnvironmentObject private var model: AppModel

    @State private var viewport = TimelineViewport(start: 0, secondsPerPoint: 0.12)
    @State private var scrollAnchor: Double?
    @State private var lastMagnification: CGFloat = 1
    @State private var drag: DragState?
    /// Tapping notes adds/removes them instead of replacing the selection.
    @State private var multiSelect = false
    /// Rubber-band selection rectangle (time range) in multi-select mode.
    @State private var bandStart: CGPoint?
    @State private var bandCurrent: CGPoint?

    private let rulerHeight: CGFloat = 24
    private let waveHeight: CGFloat = 26
    private let rowHeight: CGFloat = 18
    private let eventKinds = ["moveX", "moveY", "rotate", "alpha", "speed"]

    private var tempo: TempoMap {
        TempoMap(pairs: model.summary?.bpm ?? [[0, 120]])
    }

    /// What a drag is currently manipulating.
    private enum DragTarget: Equatable {
        case note(NoteRef, startBeat: Double, endBeat: Double, isHold: Bool)
        case event(line: Int, layer: Int, kind: String, index: Int, startBeat: Double, endBeat: Double)
    }

    private struct DragState {
        var target: DragTarget
        var deltaBeats: Double
    }

    // MARK: - Layout

    private var waveY: CGFloat { rulerHeight + 2 }
    private var noteY: CGFloat { waveY + waveHeight + 4 }
    private var blockY: CGFloat { eventY(eventKinds.count) }

    private func eventY(_ index: Int) -> CGFloat {
        noteY + rowHeight + 4 + CGFloat(index) * (rowHeight + 2)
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
                            handleDragChanged(value)
                        }
                        .onEnded { value in
                            handleDragEnded(value, size: proxy.size)
                        }
                )
                .overlay(alignment: .topTrailing) {
                    Button {
                        multiSelect.toggle()
                    } label: {
                        Image(systemName: multiSelect ? "checkmark.circle.fill" : "circle.dashed")
                            .font(.system(size: 12))
                            .foregroundStyle(multiSelect ? Design.accent : Design.textFaint)
                            .padding(4)
                    }
                    .buttonStyle(.plain)
                    .padding(.trailing, 6)
                }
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
            let visible = viewport.seconds(forX: 400)
            if new > visible || new < viewport.start {
                viewport.start = max(0, new - 1.0)
            }
        }
    }

    // MARK: - Gestures

    private func beat(atX x: Double) -> Double {
        tempo.beat(forSeconds: viewport.seconds(forX: x))
    }

    private func handleDragChanged(_ value: DragGesture.Value) {
        // Ruler: scrub the playhead.
        if value.startLocation.y <= rulerHeight {
            model.seek(max(0, viewport.seconds(forX: Double(value.location.x))))
            return
        }
        // Multi-select rubber band on the note track.
        if multiSelect, bandStart == nil, drag == nil,
           value.startLocation.y >= noteY, value.startLocation.y <= noteY + rowHeight,
           hitTarget(at: value.startLocation) == nil {
            bandStart = value.startLocation
            bandCurrent = value.location
            return
        }
        if bandStart != nil {
            bandCurrent = value.location
            return
        }
        // Start of a track drag: either grab an object or scroll.
        if drag == nil {
            if let target = hitTarget(at: value.startLocation) {
                drag = DragState(target: target, deltaBeats: 0)
            } else {
                scrollAnchor = viewport.start - Double(value.translation.width) * viewport.secondsPerPoint
            }
            return
        }
        guard var state = drag else {
            if let anchor = scrollAnchor {
                viewport.start = max(0, anchor - Double(value.translation.width) * viewport.secondsPerPoint)
            }
            return
        }
        let raw = beat(atX: Double(value.location.x)) - beat(atX: Double(value.startLocation.x))
        let step = model.settings.snapDivision ?? 0
        state.deltaBeats = step > 0 ? (raw / step).rounded() * step : raw
        drag = state
    }

    private func handleDragEnded(_ value: DragGesture.Value, size: CGSize) {
        defer {
            drag = nil
            scrollAnchor = nil
            bandStart = nil
            bandCurrent = nil
        }
        if let start = bandStart, let end = bandCurrent {
            let t0 = viewport.seconds(forX: Double(min(start.x, end.x)))
            let t1 = viewport.seconds(forX: Double(max(start.x, end.x)))
            if let notes = model.timeline?.notes {
                var picked: Set<NoteRef> = []
                for note in notes {
                    let noteEnd = note.kind == 2 ? note.endTime : note.time
                    guard note.time <= t1, noteEnd >= t0 else { continue }
                    picked.insert(NoteRef(line: note.line, index: note.index))
                }
                var selection = SelectionRef()
                selection.notes = picked
                selection.line = picked.first?.line
                model.selection = selection
            }
            bandStart = nil
            bandCurrent = nil
            return
        }
        guard let state = drag else {
            // A tap selects the object under the pointer.
            if value.startLocation.y > rulerHeight, abs(value.translation.width) < 6 {
                select(at: value.location, size: size)
            }
            return
        }
        guard abs(state.deltaBeats) > 1e-9 else { return }
        switch state.target {
        case let .note(ref, startBeat, endBeat, isHold):
            let newStart = max(0, startBeat + state.deltaBeats)
            let newEnd = max(newStart, endBeat + state.deltaBeats)
            var ops: [[String: Any]] = [[
                "cmd": "set_note", "line": ref.line, "index": ref.index,
                "field": "startTime", "value": newStart,
            ]]
            if isHold {
                ops.append([
                    "cmd": "set_note", "line": ref.line, "index": ref.index,
                    "field": "endTime", "value": newEnd,
                ])
            }
            model.editBatch(ops)
        case let .event(line, layer, kind, index, startBeat, endBeat):
            model.editBatch([
                [
                    "cmd": "set_event", "line": line, "layer": layer, "kind": kind, "index": index,
                    "field": "startTime", "value": max(0, startBeat + state.deltaBeats),
                ],
                [
                    "cmd": "set_event", "line": line, "layer": layer, "kind": kind, "index": index,
                    "field": "endTime", "value": max(0, endBeat + state.deltaBeats),
                ],
            ])
        }
    }

    // MARK: - Hit testing

    private func hitTarget(at point: CGPoint) -> DragTarget? {
        let time = viewport.seconds(forX: Double(point.x))
        if point.y >= noteY && point.y <= noteY + rowHeight {
            if let notes = model.timeline?.notes {
                var best: (note: AppModel.TimelineData.Note, distance: Double)?
                for note in notes {
                    let end = note.kind == 2 ? note.endTime : note.time
                    guard time >= note.time - 0.05, time <= end + 0.05 else { continue }
                    let distance = abs(note.time - time)
                    if best == nil || distance < best!.distance {
                        best = (note, distance)
                    }
                }
                if let best {
                    return .note(
                        NoteRef(line: best.note.line, index: best.note.index),
                        startBeat: best.note.beat,
                        endBeat: best.note.endBeat,
                        isHold: best.note.kind == 2
                    )
                }
            }
        }
        for (index, kind) in eventKinds.enumerated() {
            let y = eventY(index)
            guard point.y >= y && point.y <= y + rowHeight else { continue }
            guard let events = model.timeline?.events else { return nil }
            for event in events where event.kind == kind {
                let start = tempo.seconds(forBeat: event.startBeat)
                let end = tempo.seconds(forBeat: event.endBeat)
                guard time >= start - 0.02, time <= end + 0.02 else { continue }
                return .event(
                    line: event.line,
                    layer: event.layer,
                    kind: event.kind,
                    index: event.index,
                    startBeat: event.startBeat,
                    endBeat: event.endBeat
                )
            }
        }
        return nil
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
            let ref = NoteRef(line: best.note.line, index: best.note.index)
            if multiSelect {
                model.selection.toggle(ref)
            } else {
                model.selection = SelectionRef(line: best.note.line, note: ref)
            }
            model.settings.inspectorTab = .note
            model.seek(best.note.time)
        }
    }

    // MARK: - Drawing

    private func draw(context: inout GraphicsContext, size: CGSize) {
        let map = tempo
        let width = Double(size.width)
        let endSeconds = viewport.seconds(forX: width)

        // Ruler.
        context.fill(Path(CGRect(x: 0, y: 0, width: size.width, height: rulerHeight)), with: .color(Design.panel))
        let beatStep = 1.0 / 4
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

        // Waveform (real decoded peaks).
        context.fill(Path(CGRect(x: 0, y: waveY, width: size.width, height: waveHeight)), with: .color(Design.panel.opacity(0.55)))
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
                    let h = CGFloat(peaks[idx]) * waveHeight
                    wave.addRect(CGRect(x: CGFloat(x), y: waveY + (waveHeight - h) / 2, width: CGFloat(step / 2), height: h))
                }
                x += step
            }
            context.fill(wave, with: .color(Design.accent.opacity(0.35)))
        }

        // Note track.
        context.fill(Path(CGRect(x: 0, y: noteY, width: size.width, height: rowHeight)), with: .color(Design.panel))
        if let notes = model.timeline?.notes {
            for note in notes where note.time <= endSeconds && note.endTime >= viewport.start {
                let dragged = draggedNoteOffset(note)
                let start = note.time + dragged
                let end = (note.kind == 2 ? note.endTime : note.time) + dragged
                let x = viewport.x(forSeconds: start)
                let w = max(3, viewport.x(forSeconds: end) - x)
                let isSelected = model.selection.notes.contains(NoteRef(line: note.line, index: note.index))
                let color = isSelected ? Design.accent : Design.noteColor(kindName(note.kind))
                let rect = CGRect(x: x, y: noteY + 3, width: w, height: rowHeight - 6)
                context.fill(Path(roundedRect: rect, cornerRadius: 2), with: .color(color.opacity(note.fake ? 0.4 : 0.9)))
            }
        }

        // Event tracks.
        if let events = model.timeline?.events {
            for (index, kind) in eventKinds.enumerated() {
                let y = eventY(index)
                context.fill(Path(CGRect(x: 0, y: y, width: size.width, height: rowHeight)), with: .color(Design.panel.opacity(0.6)))
                context.draw(
                    Text(kind).font(.system(size: 9)).foregroundColor(Design.textFaint),
                    at: CGPoint(x: 18, y: y + rowHeight / 2)
                )
                for event in events where event.kind == kind {
                    let offset = draggedEventOffset(event)
                    let start = map.seconds(forBeat: event.startBeat) + offset
                    let end = map.seconds(forBeat: event.endBeat) + offset
                    guard end >= viewport.start, start <= endSeconds else { continue }
                    let x = viewport.x(forSeconds: start)
                    let w = max(2, viewport.x(forSeconds: end) - x)
                    let rect = CGRect(x: x, y: y + 4, width: w, height: rowHeight - 8)
                    let tint = kind == "speed" ? Design.warn : Design.secondary
                    context.fill(Path(roundedRect: rect, cornerRadius: 2), with: .color(tint.opacity(0.65)))
                }
            }
        }

        // Block track.
        context.fill(Path(CGRect(x: 0, y: blockY, width: size.width, height: rowHeight)), with: .color(Design.panel.opacity(0.6)))
        if let blocks = model.timeline?.blocks {
            for block in blocks {
                guard block.disappear >= viewport.start, block.appear <= endSeconds else { continue }
                let x = viewport.x(forSeconds: block.appear)
                let w = max(3, viewport.x(forSeconds: block.disappear) - x)
                let rect = CGRect(x: x, y: blockY + 4, width: w, height: rowHeight - 8)
                context.fill(Path(roundedRect: rect, cornerRadius: 2), with: .color((block.subtract ? Design.warn : Design.danger).opacity(0.5)))
            }
        }

        // Loop region.
        if model.settings.loopEnabled && model.settings.loopEnd > model.settings.loopStart {
            let x0 = viewport.x(forSeconds: model.settings.loopStart)
            let x1 = viewport.x(forSeconds: model.settings.loopEnd)
            context.fill(
                Path(CGRect(x: x0, y: rulerHeight, width: max(0, x1 - x0), height: size.height - rulerHeight)),
                with: .color(Design.accent.opacity(0.06))
            )
        }

        // Selection band.
        if let start = bandStart, let end = bandCurrent {
            let rect = CGRect(x: min(start.x, end.x), y: noteY, width: abs(end.x - start.x), height: rowHeight)
            context.fill(Path(rect), with: .color(Design.accent.opacity(0.18)))
            context.stroke(Path(rect), with: .color(Design.accent), lineWidth: 1)
        }

        // Playhead.
        let playheadX = viewport.x(forSeconds: model.time)
        var head = Path()
        head.move(to: CGPoint(x: playheadX, y: 0))
        head.addLine(to: CGPoint(x: playheadX, y: size.height))
        context.stroke(head, with: .color(Design.accent), lineWidth: 1.5)
    }

    // MARK: - Drag preview

    private func draggedNoteOffset(_ note: AppModel.TimelineData.Note) -> Double {
        guard let drag, case let .note(ref, _, _, _) = drag.target else { return 0 }
        guard ref.line == note.line, ref.index == note.index else { return 0 }
        return drag.deltaBeats * secondsPerBeat(atBeat: note.beat)
    }

    private func draggedEventOffset(_ event: AppModel.TimelineData.Event) -> Double {
        guard let drag, case let .event(line, layer, kind, index, _, _) = drag.target else { return 0 }
        guard line == event.line, layer == event.layer, kind == event.kind, index == event.index else { return 0 }
        return drag.deltaBeats * secondsPerBeat(atBeat: event.startBeat)
    }

    private func secondsPerBeat(atBeat beat: Double) -> Double {
        60.0 / max(1e-6, tempo.bpm(atBeat: beat))
    }

    private func kindName(_ kind: Int) -> String {
        switch kind {
        case 2: return "hold"
        case 3: return "flick"
        case 4: return "drag"
        default: return "tap"
        }
    }
}
