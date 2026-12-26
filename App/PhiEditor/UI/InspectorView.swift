import SwiftUI
import EditorCore

/// Right-hand property inspector with progressive disclosure by tab.
struct InspectorView: View {
    @EnvironmentObject private var model: AppModel

    var body: some View {
        VStack(spacing: 0) {
            tabBar
            Divider().overlay(Color.white.opacity(0.06))
            ScrollView {
                VStack(alignment: .leading, spacing: 12) {
                    content
                }
                .padding(12)
            }
        }
        .background(Design.panel)
    }

    private var tabBar: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: 4) {
                ForEach(InspectorTab.allCases) { tab in
                    let selected = model.settings.inspectorTab == tab
                    Button {
                        model.settings.inspectorTab = tab
                    } label: {
                        HStack(spacing: 4) {
                            Image(systemName: tab.icon).font(.system(size: 10))
                            Text(tab.rawValue).font(Design.tiny)
                        }
                        .padding(.horizontal, 8)
                        .padding(.vertical, 6)
                        .background(RoundedRectangle(cornerRadius: 7).fill(selected ? Design.accentDim : Color.clear))
                        .foregroundStyle(selected ? Design.accent : Design.textDim)
                    }
                    .buttonStyle(.plain)
                }
            }
            .padding(8)
        }
    }

    @ViewBuilder
    private var content: some View {
        switch model.settings.inspectorTab {
        case .note: NoteInspector()
        case .line: LineInspector()
        case .event: EventInspector()
        case .storyboard: StoryboardInspector()
        case .controls: ControlsInspector()
        case .block: BlockInspector()
        case .bpm: BpmInspector()
        case .effect: EffectInspector()
        case .video: VideoInspector()
        case .resource: ResourceInspector()
        case .info: InfoInspector()
        case .tools: ToolsInspector()
        case .check: CheckInspector()
        }
    }
}

// MARK: - Note

struct NoteInspector: View {
    @EnvironmentObject private var model: AppModel
    @State private var fields: NoteFields?
    @State private var loadError: String?

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            if let note = model.selection.note {
                HStack {
                    Text("音符").font(Design.label).foregroundStyle(Design.accent)
                    Text("#\(note.index) · 判定线 \(note.line)")
                        .font(Design.tiny)
                        .foregroundStyle(Design.textFaint)
                    Spacer()
                    Button {
                        model.deleteSelection()
                        fields = nil
                    } label: {
                        Image(systemName: "trash").font(.system(size: 11)).foregroundStyle(Design.danger)
                    }
                    .buttonStyle(.plain)
                }

                if let f = fields {
                    SectionHeader(title: f.kindLabel, accessory: "type \(f.kind)")
                    FieldRow(title: "起始拍", detail: "startTime") {
                        NumberField(title: "beat", value: Binding(
                            get: { fields?.startBeat ?? 0 },
                            set: { set("startTime", ["kind": "beat", "value": $0]) }
                        ), step: 0.25, decimals: 3)
                    }
                    if f.kind == 2 || f.kind == 3 {
                        FieldRow(title: "结束拍", detail: "endTime / holdTime") {
                            NumberField(title: "beat", value: Binding(
                                get: { fields?.endBeat ?? 0 },
                                set: { set("endTime", ["kind": "beat", "value": $0]) }
                            ), step: 0.25, decimals: 3)
                        }
                    }
                    FieldRow(title: "位置 X", detail: "positionX") {
                        NumberField(title: "x", value: Binding(
                            get: { fields?.positionX ?? 0 },
                            set: { set("positionX", ["kind": "value", "value": $0]) }
                        ), step: 1, decimals: 2)
                    }
                    FieldRow(title: "速度", detail: "speed") {
                        NumberField(title: "speed", value: Binding(
                            get: { fields?.speed ?? 1 },
                            set: { set("speed", ["kind": "value", "value": $0]) }
                        ), step: 0.05, decimals: 2)
                    }
                    FieldRow(title: "宽度", detail: "size") {
                        NumberField(title: "size", value: Binding(
                            get: { fields?.size ?? 1 },
                            set: { set("size", ["kind": "value", "value": $0]) }
                        ), step: 0.05, decimals: 2)
                    }

                    DisclosureGroup {
                        VStack(alignment: .leading, spacing: 8) {
                            FieldRow(title: "透明度", detail: "alpha 0–255") {
                                NumberField(title: "alpha", value: Binding(
                                    get: { Double(fields?.alpha ?? 255) },
                                    set: { set("alpha", ["kind": "value", "value": Int($0.rounded())]) }
                                ), range: -255...255, step: 5, decimals: 0)
                            }
                            FieldRow(title: "可见时间", detail: "visibleTime 秒") {
                                NumberField(title: "t", value: Binding(
                                    get: { fields?.visibleTime ?? 999999 },
                                    set: { set("visibleTime", ["kind": "value", "value": $0]) }
                                ), step: 0.1, decimals: 2)
                            }
                            FieldRow(title: "纵向偏移", detail: "yOffset") {
                                NumberField(title: "y", value: Binding(
                                    get: { fields?.yOffset ?? 0 },
                                    set: { set("yOffset", ["kind": "value", "value": $0]) }
                                ), step: 1, decimals: 2)
                            }
                            FieldRow(title: "判定区", detail: "judgeArea") {
                                NumberField(title: "area", value: Binding(
                                    get: { fields?.judgeArea ?? 1 },
                                    set: { set("judgeArea", ["kind": "value", "value": $0]) }
                                ), step: 0.05, decimals: 2)
                            }
                            Toggle("假音符 (isFake)", isOn: Binding(
                                get: { fields?.fake ?? false },
                                set: { set("isFake", ["kind": "value", "value": $0]) }
                            ))
                            .font(Design.label)
                        }
                    } label: {
                        Text("高级属性").font(Design.label).foregroundStyle(Design.textDim)
                    }

                    SectionHeader(title: "方向")
                    Picker("方向", selection: Binding(
                        get: { fields?.above ?? true },
                        set: { set("above", ["kind": "value", "value": $0]) }
                    )) {
                        Text("正面").tag(true)
                        Text("背面").tag(false)
                    }
                    .pickerStyle(.segmented)

                    SectionHeader(title: "类型")
                    // RPE: 1 Tap / 2 Hold / 3 Flick / 4 Drag.
                    // Official: 1 Tap / 2 Drag / 3 Hold / 4 Flick.
                    if model.summary?.format == "phigros" {
                        Picker("类型", selection: Binding(
                            get: { fields?.kind ?? 1 },
                            set: { set("kind", ["kind": "value", "value": $0]) }
                        )) {
                            Text("Tap").tag(1)
                            Text("Drag").tag(2)
                            Text("Hold").tag(3)
                            Text("Flick").tag(4)
                        }
                        .pickerStyle(.segmented)
                    } else {
                        Picker("类型", selection: Binding(
                            get: { fields?.kind ?? 1 },
                            set: { set("kind", ["kind": "value", "value": $0]) }
                        )) {
                            Text("Tap").tag(1)
                            Text("Hold").tag(2)
                            Text("Flick").tag(3)
                            Text("Drag").tag(4)
                        }
                        .pickerStyle(.segmented)
                    }
                } else {
                    Text(loadError ?? "读取中…").font(Design.tiny).foregroundStyle(Design.textFaint)
                }
            } else {
                Text("在预览区或时间轴选择一个音符。")
                    .font(Design.body)
                    .foregroundStyle(Design.textDim)
            }
        }
        .onChange(of: model.selection.note) { _, _ in reload() }
        .onAppear { reload() }
    }

    private func reload() {
        guard let note = model.selection.note else {
            fields = nil
            return
        }
        do {
            fields = try model.session.note(line: note.line, index: note.index)
            loadError = nil
        } catch {
            fields = nil
            loadError = error.localizedDescription
        }
    }

    private func set(_ field: String, _ payload: [String: Any]) {
        guard let note = model.selection.note else { return }
        var fieldName = field
        var value: Any = payload["value"] ?? 0
        // Official stores ticks, not beats: time = beat*32, holdTime = (end-start)*32.
        if model.summary?.format == "phigros" {
            switch field {
            case "startTime":
                fieldName = "time"
                value = (payload["value"] as? Double ?? 0) * 32.0
            case "endTime":
                guard let current = fields else { return }
                fieldName = "holdTime"
                value = ((payload["value"] as? Double ?? 0) - current.startBeat) * 32.0
            default:
                break
            }
        }
        model.edit([
            "cmd": "set_note", "line": note.line, "index": note.index,
            "field": fieldName, "value": value,
        ])
        reload()
    }
}

// MARK: - Line

struct LineInspector: View {
    @EnvironmentObject private var model: AppModel
    @State private var fields: LineFields?

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            if let index = model.selection.line, let f = fields {
                HStack {
                    Text("判定线 \(index)").font(Design.label).foregroundStyle(Design.accent)
                    Spacer()
                    Button { model.edit(["cmd": "add_line"]) } label: {
                        Image(systemName: "plus").font(.system(size: 11))
                    }
                    .buttonStyle(.plain)
                    Button {
                        model.selection = SelectionRef()
                        model.edit(["cmd": "delete_line", "index": index])
                        fields = nil
                    } label: {
                        Image(systemName: "trash").font(.system(size: 11)).foregroundStyle(Design.danger)
                    }
                    .buttonStyle(.plain)
                }

                FieldRow(title: "名称", detail: "Name") {
                    TextField("名称", text: Binding(
                        get: { fields?.name ?? "" },
                        set: { set("name", $0) }
                    ))
                    .textFieldStyle(.roundedBorder)
                }
                FieldRow(title: "纹理", detail: "Texture") {
                    TextField("line.png", text: Binding(
                        get: { fields?.texture ?? "" },
                        set: { set("texture", $0) }
                    ))
                    .textFieldStyle(.roundedBorder)
                }
                FieldRow(title: "父判定线", detail: "father") {
                    NumberField(title: "father", value: Binding(
                        get: { Double(fields?.father ?? -1) },
                        set: { set("father", Int($0.rounded())) }
                    ), range: -1...4096, step: 1, decimals: 0)
                }
                FieldRow(title: "BPM 系数", detail: "bpmfactor") {
                    NumberField(title: "factor", value: Binding(
                        get: { fields?.bpmfactor ?? 1 },
                        set: { set("bpmfactor", $0) }
                    ), range: 0.01...1000, step: 0.05, decimals: 3)
                }
                Toggle("启用遮罩 (isCover)", isOn: Binding(
                    get: { fields?.isCover ?? true },
                    set: { set("isCover", $0) }
                ))
                .font(Design.label)
                Toggle("随父线旋转", isOn: Binding(
                    get: { fields?.rotateWithFather ?? false },
                    set: { set("rotateWithFather", $0) }
                ))
                .font(Design.label)
                FieldRow(title: "锚点", detail: "anchor") {
                    HStack(spacing: 6) {
                        NumberField(title: "x", value: Binding(
                            get: { fields?.anchorX ?? 0.5 },
                            set: { set("anchor", [$0, fields?.anchorY ?? 0.5]) }
                        ), range: -4...4, step: 0.01, decimals: 2)
                        NumberField(title: "y", value: Binding(
                            get: { fields?.anchorY ?? 0.5 },
                            set: { set("anchor", [fields?.anchorX ?? 0.5, $0]) }
                        ), range: -4...4, step: 0.01, decimals: 2)
                    }
                }
                FieldRow(title: "UI 绑定", detail: "attachUI") {
                    Picker("UI", selection: Binding(
                        get: { fields?.attachUI ?? "" },
                        set: { set("attachUI", $0) }
                    )) {
                        Text("无").tag("")
                        Text("暂停").tag("pause")
                        Text("连击数").tag("combonumber")
                        Text("Combo").tag("combo")
                        Text("分数").tag("score")
                        Text("进度条").tag("bar")
                        Text("曲名").tag("name")
                        Text("难度").tag("level")
                    }
                    .labelsHidden()
                }
                if let bpm = f.bpm {
                    FieldRow(title: "BPM", detail: "官方每条线独立") {
                        NumberField(title: "bpm", value: Binding(
                            get: { fields?.bpm ?? bpm },
                            set: { set("bpm", $0) }
                        ), range: 1...1000, step: 0.5, decimals: 2)
                    }
                }
            } else {
                HStack {
                    Text("选择一条判定线。").font(Design.body).foregroundStyle(Design.textDim)
                    Spacer()
                    Button("新增判定线") { model.edit(["cmd": "add_line"]) }
                        .buttonStyle(SecondaryButtonStyle())
                }
            }
        }
        .onChange(of: model.selection.line) { _, _ in reload() }
        .onAppear { reload() }
    }

    private func reload() {
        guard let index = model.selection.line else {
            fields = nil
            return
        }
        fields = try? model.session.line(index: index)
    }

    private func set(_ field: String, _ value: Any) {
        guard let index = model.selection.line else { return }
        model.edit(["cmd": "set_line", "index": index, "field": field, "value": value])
        reload()
    }
}
