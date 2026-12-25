import SwiftUI
import EditorCore

// MARK: - Events

struct EventInspector: View {
    @EnvironmentObject private var model: AppModel
    @State private var selectedKind = "moveX"
    @State private var selectedIndex: Int?

    private var events: [AppModel.TimelineData.Event] {
        let all = model.timeline?.events ?? []
        guard let line = model.selection.line else { return all }
        return all.filter { $0.line == line }
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            SectionHeader(title: "事件", accessory: "\(events.count) 条")
            HStack(spacing: 6) {
                Picker("类型", selection: $selectedKind) {
                    Text("移动 X").tag("moveX")
                    Text("移动 Y").tag("moveY")
                    Text("旋转").tag("rotate")
                    Text("透明度").tag("alpha")
                    Text("流速").tag("speed")
                }
                .labelsHidden()
                Button("添加") { addEvent() }.buttonStyle(SecondaryButtonStyle())
            }
            if events.isEmpty {
                Text("这条判定线还没有事件。").font(Design.tiny).foregroundStyle(Design.textFaint)
            }
            ForEach(events) { event in
                VStack(alignment: .leading, spacing: 4) {
                    HStack {
                        Text(kindLabel(event.kind)).font(Design.label).foregroundStyle(Design.text)
                        Text("#\(event.index)").font(Design.tiny).foregroundStyle(Design.textFaint)
                        Spacer()
                        Text(String(format: "%.2f → %.2f", event.start, event.end))
                            .font(Design.mono)
                            .foregroundStyle(Design.textDim)
                        Button {
                            delete(event)
                        } label: {
                            Image(systemName: "trash").font(.system(size: 10)).foregroundStyle(Design.danger)
                        }
                        .buttonStyle(.plain)
                    }
                    HStack(spacing: 6) {
                        NumberField(title: "起拍", value: Binding(
                            get: { event.startBeat },
                            set: { setField(event, "startTime", $0) }
                        ), step: 0.25, decimals: 3)
                        NumberField(title: "止拍", value: Binding(
                            get: { event.endBeat },
                            set: { setField(event, "endTime", $0) }
                        ), step: 0.25, decimals: 3)
                    }
                    HStack(spacing: 6) {
                        NumberField(title: "起值", value: Binding(
                            get: { event.start },
                            set: { setField(event, "start", $0) }
                        ), step: 1, decimals: 2)
                        NumberField(title: "止值", value: Binding(
                            get: { event.end },
                            set: { setField(event, "end", $0) }
                        ), step: 1, decimals: 2)
                    }
                    HStack {
                        Text("缓动").font(Design.tiny).foregroundStyle(Design.textFaint)
                        Picker("缓动", selection: Binding(
                            get: { event.easingType },
                            set: { setField(event, "easingType", Double($0)) }
                        )) {
                            ForEach(1...29, id: \.self) { i in
                                Text("\(i) \(easingName(i))").tag(i)
                            }
                        }
                        .labelsHidden()
                    }
                }
                .padding(8)
                .background(RoundedRectangle(cornerRadius: 8).fill(Design.panelRaised))
            }
        }
    }

    private func kindLabel(_ kind: String) -> String {
        switch kind {
        case "moveX": return "移动 X"
        case "moveY": return "移动 Y"
        case "rotate": return "旋转"
        case "alpha": return "透明度"
        case "speed": return "流速"
        default: return kind
        }
    }

    private func addEvent() {
        guard let line = model.selection.line else { return }
        let beat = model.snapshot?.beat ?? 0
        model.edit([
            "cmd": "add_event", "line": line, "layer": 0, "kind": selectedKind,
            "startBeat": beat, "endBeat": beat + 4, "start": 0.0, "end": 0.0,
        ])
    }

    private func delete(_ event: AppModel.TimelineData.Event) {
        model.edit([
            "cmd": "delete_event", "line": event.line, "layer": event.layer,
            "kind": event.kind, "index": event.index,
        ])
    }

    private func setField(_ event: AppModel.TimelineData.Event, _ field: String, _ value: Double) {
        model.edit([
            "cmd": "set_event", "line": event.line, "layer": event.layer,
            "kind": event.kind, "index": event.index, "field": field, "value": value,
        ])
    }
}

/// Chinese names for the 29 RPE easings.
func easingName(_ index: Int) -> String {
    let names = [
        "线性", "Out Sine", "In Sine", "Out Quad", "In Quad", "InOut Sine", "InOut Quad",
        "Out Cubic", "In Cubic", "Out Quart", "In Quart", "InOut Cubic", "InOut Quart",
        "Out Quint", "In Quint", "Out Expo", "In Expo", "Out Circ", "In Circ",
        "Out Back", "In Back", "InOut Circ", "InOut Back", "Out Elastic", "In Elastic",
        "Out Bounce", "In Bounce", "InOut Bounce", "InOut Elastic",
    ]
    guard index >= 1, index <= names.count else { return "?" }
    return names[index - 1]
}

// MARK: - Storyboard

struct StoryboardInspector: View {
    @EnvironmentObject private var model: AppModel
    @State private var data: StoryboardData?
    @State private var newText = "Text"
    @State private var newFont = ""

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            if let line = model.selection.line {
                SectionHeader(title: "故事板", accessory: "判定线 \(line)")
                if let data {
                    DisclosureGroup("文字事件（\(data.text.count)）") {
                        VStack(alignment: .leading, spacing: 6) {
                            HStack {
                                TextField("文字", text: $newText).textFieldStyle(.roundedBorder)
                                Button("添加") { add("text") }.buttonStyle(SecondaryButtonStyle())
                            }
                            ForEach(Array(data.text.enumerated()), id: \.offset) { index, item in
                                HStack {
                                    Text(item.start).font(Design.mono).foregroundStyle(Design.text)
                                    Text("→").foregroundStyle(Design.textFaint)
                                    Text(item.end).font(Design.mono).foregroundStyle(Design.textDim)
                                    Spacer()
                                    Button {
                                        model.edit(["cmd": "delete_ext_event", "line": line, "kind": "text", "index": index])
                                        reload()
                                    } label: { Image(systemName: "trash").font(.system(size: 10)).foregroundStyle(Design.danger) }
                                    .buttonStyle(.plain)
                                }
                            }
                        }
                    }
                    DisclosureGroup("颜色事件（\(data.color.count)）") {
                        HStack {
                            Button("添加") { add("color") }.buttonStyle(SecondaryButtonStyle())
                            Spacer()
                        }
                        ForEach(Array(data.color.enumerated()), id: \.offset) { index, item in
                            HStack {
                                Text(rgbLabel(item.start)).font(Design.mono).foregroundStyle(Design.text)
                                Text("→").foregroundStyle(Design.textFaint)
                                Text(rgbLabel(item.end)).font(Design.mono).foregroundStyle(Design.textDim)
                                Spacer()
                                Button {
                                    model.edit(["cmd": "delete_ext_event", "line": line, "kind": "color", "index": index])
                                    reload()
                                } label: { Image(systemName: "trash").font(.system(size: 10)).foregroundStyle(Design.danger) }
                                .buttonStyle(.plain)
                            }
                        }
                    }
                    ForEach([("缩放 X", "scaleX", data.scaleX.count), ("缩放 Y", "scaleY", data.scaleY.count), ("GIF 进度", "gif", data.gif.count), ("倾斜", "incline", data.incline.count), ("Paint（历史）", "paint", data.paint.count)], id: \.1) { item in
                        HStack {
                            Text("\(item.0)（\(item.2)）").font(Design.label).foregroundStyle(Design.text)
                            Spacer()
                            Button("添加") { add(item.1) }.buttonStyle(SecondaryButtonStyle())
                        }
                    }
                } else {
                    Text("读取中…").font(Design.tiny).foregroundStyle(Design.textFaint)
                }
            } else {
                Text("先选择一条判定线。").font(Design.body).foregroundStyle(Design.textDim)
            }
        }
        .onChange(of: model.selection.line) { _, _ in reload() }
        .onAppear { reload() }
    }

    private func rgbLabel(_ rgb: [Int]) -> String {
        rgb.count >= 3 ? String(format: "#%02X%02X%02X", rgb[0], rgb[1], rgb[2]) : "-"
    }

    private func add(_ kind: String) {
        guard let line = model.selection.line else { return }
        let beat = model.snapshot?.beat ?? 0
        var op: [String: Any] = [
            "cmd": "add_ext_event", "line": line, "kind": kind,
            "startBeat": beat, "endBeat": beat + 2,
        ]
        if kind == "text" {
            op["start"] = newText
            op["end"] = newText
            if !newFont.isEmpty { op["font"] = newFont }
        } else if kind == "color" {
            op["start"] = [255, 255, 255]
            op["end"] = [57, 200, 187]
        } else {
            op["start"] = 1.0
            op["end"] = 1.0
        }
        model.edit(op)
        reload()
    }

    private func reload() {
        guard let line = model.selection.line else {
            data = nil
            return
        }
        data = try? model.session.storyboard(line: line)
    }
}

// MARK: - Controls

struct ControlsInspector: View {
    @EnvironmentObject private var model: AppModel
    @State private var data: ControlsData?
    @State private var field = "alpha"

    private let fields = ["alpha", "size", "pos", "y", "skew"]

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            if let line = model.selection.line {
                SectionHeader(title: "Controls", accessory: "距离域")
                Text("自变量是音符与判定线之间的距离（不是时间）。")
                    .font(Design.tiny)
                    .foregroundStyle(Design.textFaint)
                Picker("字段", selection: $field) {
                    Text("透明度").tag("alpha")
                    Text("大小").tag("size")
                    Text("位置").tag("pos")
                    Text("Y").tag("y")
                    Text("Skew").tag("skew")
                }
                .pickerStyle(.segmented)
                if let data {
                    let points = data[field]
                    HStack {
                        Text("\(points.count) 个关键帧").font(Design.tiny).foregroundStyle(Design.textFaint)
                        Spacer()
                        Button("添加") { add(line: line) }.buttonStyle(SecondaryButtonStyle())
                    }
                    ForEach(Array(points.enumerated()), id: \.offset) { index, point in
                        HStack(spacing: 6) {
                            NumberField(title: "距离", value: Binding(
                                get: { point.x },
                                set: { v in
                                    model.edit(["cmd": "set_control", "line": line, "field": field, "index": index, "x": v])
                                    reload()
                                }
                            ), step: 5, decimals: 1)
                            NumberField(title: "值", value: Binding(
                                get: { point.value },
                                set: { v in
                                    model.edit(["cmd": "set_control", "line": line, "field": field, "index": index, "value": v])
                                    reload()
                                }
                            ), step: 0.05, decimals: 2)
                            Picker("缓动", selection: Binding(
                                get: { point.easing },
                                set: { v in
                                    model.edit(["cmd": "set_control", "line": line, "field": field, "index": index, "easing": v])
                                    reload()
                                }
                            )) {
                                ForEach(1...29, id: \.self) { i in Text("\(i)").tag(i) }
                            }
                            .labelsHidden()
                            .frame(width: 56)
                            Button {
                                model.edit(["cmd": "delete_control", "line": line, "field": field, "index": index])
                                reload()
                            } label: { Image(systemName: "trash").font(.system(size: 10)).foregroundStyle(Design.danger) }
                            .buttonStyle(.plain)
                        }
                    }
                }
            } else {
                Text("先选择一条判定线。Controls 只在 RPE 中存在。")
                    .font(Design.body)
                    .foregroundStyle(Design.textDim)
            }
        }
        .onChange(of: model.selection.line) { _, _ in reload() }
        .onAppear { reload() }
    }

    private func add(line: Int) {
        let points = data?[field] ?? []
        let nextX = (points.last?.x ?? 0) + 100
        model.edit([
            "cmd": "add_control", "line": line, "field": field,
            "x": nextX, "value": 1.0, "easing": 1,
        ])
        reload()
    }

    private func reload() {
        guard let line = model.selection.line else {
            data = nil
            return
        }
        data = try? model.session.controls(line: line)
    }
}

// MARK: - Block areas

struct BlockInspector: View {
    @EnvironmentObject private var model: AppModel

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            SectionHeader(title: "噪域", accessory: "\(model.timeline?.blocks.count ?? 0) 个")
            HStack {
                Button("新增噪域") { model.edit(["cmd": "add_block"]) }
                    .buttonStyle(SecondaryButtonStyle())
                Spacer()
            }
            if let blocks = model.timeline?.blocks {
                ForEach(blocks) { block in
                    VStack(alignment: .leading, spacing: 4) {
                        HStack {
                            Text("Block \(block.index)")
                                .font(Design.label)
                                .foregroundStyle(Design.text)
                            if block.subtract {
                                Text("减算")
                                    .font(Design.tiny)
                                    .foregroundStyle(Design.warn)
                            }
                            Spacer()
                            Button {
                                model.edit(["cmd": "delete_block", "index": block.index])
                            } label: { Image(systemName: "trash").font(.system(size: 10)).foregroundStyle(Design.danger) }
                            .buttonStyle(.plain)
                        }
                        HStack(spacing: 6) {
                            NumberField(title: "出现", value: Binding(
                                get: { block.appear },
                                set: { model.edit(["cmd": "set_block", "index": block.index, "field": "appearTime", "value": $0]) }
                            ), step: 0.1, decimals: 2, unit: "s")
                            NumberField(title: "消失", value: Binding(
                                get: { block.disappear },
                                set: { model.edit(["cmd": "set_block", "index": block.index, "field": "disappearTime", "value": $0]) }
                            ), step: 0.1, decimals: 2, unit: "s")
                        }
                        Toggle("减算 (isSubtract)", isOn: Binding(
                            get: { block.subtract },
                            set: { model.edit(["cmd": "set_block", "index": block.index, "field": "isSubtract", "value": $0]) }
                        ))
                        .font(Design.label)
                    }
                    .padding(8)
                    .background(RoundedRectangle(cornerRadius: 8).fill(Design.panelRaised))
                }
            }
        }
    }
}

// MARK: - BPM

struct BpmInspector: View {
    @EnvironmentObject private var model: AppModel
    @State private var newBeat = "0"
    @State private var newBpm = "120"

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            SectionHeader(title: "BPM", accessory: model.summary?.formatLabel ?? "")
            if let summary = model.summary {
                ForEach(Array(summary.bpm.enumerated()), id: \.offset) { index, item in
                    HStack(spacing: 6) {
                        Text("拍 \(String(format: "%.3f", item.first ?? 0))")
                            .font(Design.mono)
                            .foregroundStyle(Design.textDim)
                        NumberField(title: "bpm", value: Binding(
                            get: { item.count > 1 ? item[1] : 120 },
                            set: { model.edit(["cmd": "set_bpm", "index": index, "bpm": $0]) }
                        ), range: 1...1000, step: 0.5, decimals: 3)
                    }
                }
                HStack {
                    TextField("拍", text: $newBeat).textFieldStyle(.roundedBorder).frame(width: 70)
                    TextField("BPM", text: $newBpm).textFieldStyle(.roundedBorder).frame(width: 80)
                    Button("添加") {
                        if let beat = Double(newBeat), let bpm = Double(newBpm) {
                            model.edit(["cmd": "add_bpm", "beat": beat, "bpm": bpm])
                        }
                    }
                    .buttonStyle(SecondaryButtonStyle())
                }
            }
        }
    }
}
