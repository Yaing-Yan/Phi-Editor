import SwiftUI
import EditorCore

// MARK: - Effects

struct EffectInspector: View {
    @EnvironmentObject private var model: AppModel
    @State private var extra: ExtraSummary?
    @State private var shader = "shockwave"

    private let builtins = [
        "chromatic", "circleBlur", "fisheye", "glitch", "grayscale",
        "noise", "pixel", "radialBlur", "shockwave", "vignette",
    ]

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            SectionHeader(title: "特效", accessory: "extra.json")
            HStack(spacing: 6) {
                Picker("着色器", selection: $shader) {
                    ForEach(builtins, id: \.self) { name in
                        Text(name).tag(name)
                    }
                }
                .labelsHidden()
                Button("添加") {
                    model.edit(["cmd": "add_effect", "shader": shader])
                    reload()
                }
                .buttonStyle(SecondaryButtonStyle())
            }
            Text("自定义着色器：在 extra.json 的 shader 字段使用 /路径 形式。")
                .font(Design.tiny)
                .foregroundStyle(Design.textFaint)
            if let extra {
                if extra.effects.isEmpty {
                    Text("还没有特效。").font(Design.tiny).foregroundStyle(Design.textFaint)
                }
                ForEach(Array(extra.effects.enumerated()), id: \.offset) { index, effect in
                    HStack {
                        VStack(alignment: .leading, spacing: 2) {
                            Text(effect.shader).font(Design.label).foregroundStyle(Design.text)
                            Text(effect.vars.isEmpty ? "默认参数" : effect.vars.joined(separator: ", "))
                                .font(Design.tiny)
                                .foregroundStyle(Design.textFaint)
                        }
                        Spacer()
                        if effect.global {
                            Text("全局").font(Design.tiny).foregroundStyle(Design.warn)
                        }
                        Button {
                            model.edit(["cmd": "delete_effect", "index": index])
                            reload()
                        } label: { Image(systemName: "trash").font(.system(size: 10)).foregroundStyle(Design.danger) }
                        .buttonStyle(.plain)
                    }
                    .padding(8)
                    .background(RoundedRectangle(cornerRadius: 8).fill(Design.panelRaised))
                }
            }
        }
        .onAppear { reload() }
    }

    private func reload() {
        extra = try? model.session.extraSummary()
    }
}

// MARK: - Videos

struct VideoInspector: View {
    @EnvironmentObject private var model: AppModel
    @State private var extra: ExtraSummary?
    @State private var path = "video.mp4"

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            SectionHeader(title: "视频背景", accessory: "extra.json videos[]")
            HStack {
                TextField("资源路径", text: $path).textFieldStyle(.roundedBorder)
                Button("添加") {
                    model.edit(["cmd": "add_video", "path": path])
                    reload()
                }
                .buttonStyle(SecondaryButtonStyle())
            }
            Text("解锁动画是 info.yml 的 unlockVideo，与视频背景不同。")
                .font(Design.tiny)
                .foregroundStyle(Design.textFaint)
            if let extra {
                ForEach(Array(extra.videos.enumerated()), id: \.offset) { index, video in
                    HStack {
                        Text(video.path).font(Design.mono).foregroundStyle(Design.text)
                        Spacer()
                        Text(video.scale).font(Design.tiny).foregroundStyle(Design.textFaint)
                        Button {
                            model.edit(["cmd": "delete_video", "index": index])
                            reload()
                        } label: { Image(systemName: "trash").font(.system(size: 10)).foregroundStyle(Design.danger) }
                        .buttonStyle(.plain)
                    }
                    .padding(8)
                    .background(RoundedRectangle(cornerRadius: 8).fill(Design.panelRaised))
                }
            }
        }
        .onAppear { reload() }
    }

    private func reload() {
        extra = try? model.session.extraSummary()
    }
}

// MARK: - Resources

struct ResourceInspector: View {
    @EnvironmentObject private var model: AppModel
    @State private var entries: [String] = []

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            SectionHeader(title: "资源", accessory: "\(entries.count) 个文件")
            Button("刷新") { reload() }.buttonStyle(SecondaryButtonStyle())
            ForEach(entries, id: \.self) { name in
                HStack {
                    Image(systemName: icon(for: name)).foregroundStyle(Design.accent.opacity(0.7))
                    Text(name).font(Design.mono).foregroundStyle(Design.text).lineLimit(1)
                    Spacer()
                }
                .padding(.vertical, 2)
            }
            if entries.isEmpty {
                Text("保存一次谱面包后，这里会列出包内的音频、图片、着色器与视频。")
                    .font(Design.tiny)
                    .foregroundStyle(Design.textFaint)
            }
        }
        .onAppear { reload() }
    }

    private func icon(for name: String) -> String {
        let ext = (name as NSString).pathExtension.lowercased()
        switch ext {
        case "png", "jpg", "jpeg": return "photo"
        case "mp3", "wav", "ogg", "m4a": return "waveform"
        case "glsl": return "sparkles"
        case "mp4", "mov": return "film"
        default: return "doc"
        }
    }

    private func reload() {
        entries = (try? model.session.entries()) ?? []
    }
}

// MARK: - Info

struct InfoInspector: View {
    @EnvironmentObject private var model: AppModel

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            if model.summary != nil {
                SectionHeader(title: "谱面信息", accessory: "info.yml")
                FieldRow(title: "曲名", detail: "name") {
                    TextField("曲名", text: Binding(
                        get: { model.summary?.name ?? "" },
                        set: { set("name", $0) }
                    ))
                    .textFieldStyle(.roundedBorder)
                }
                FieldRow(title: "谱师", detail: "charter") {
                    TextField("谱师", text: Binding(
                        get: { model.summary?.charter ?? "" },
                        set: { set("charter", $0) }
                    ))
                    .textFieldStyle(.roundedBorder)
                }
                FieldRow(title: "曲师", detail: "composer") {
                    TextField("曲师", text: Binding(
                        get: { model.summary?.composer ?? "" },
                        set: { set("composer", $0) }
                    ))
                    .textFieldStyle(.roundedBorder)
                }
                FieldRow(title: "曲绘", detail: "illustrator") {
                    TextField("曲绘", text: Binding(
                        get: { model.summary?.illustrator ?? "" },
                        set: { set("illustrator", $0) }
                    ))
                    .textFieldStyle(.roundedBorder)
                }
                FieldRow(title: "难度", detail: "level") {
                    TextField("Lv.10", text: Binding(
                        get: { model.summary?.level ?? "" },
                        set: { set("level", $0) }
                    ))
                    .textFieldStyle(.roundedBorder)
                }
                FieldRow(title: "难度值", detail: "difficulty") {
                    NumberField(title: "diff", value: Binding(
                        get: { model.summary?.difficulty ?? 10 },
                        set: { set("difficulty", $0) }
                    ), step: 0.1, decimals: 1)
                }
                FieldRow(title: "偏移", detail: "offset 秒") {
                    NumberField(title: "offset", value: Binding(
                        get: { model.summary?.offset ?? 0 },
                        set: { set("offset", $0) }
                    ), step: 0.01, decimals: 3, unit: "s")
                }
                FieldRow(title: "宽高比", detail: "aspectRatio") {
                    NumberField(title: "aspect", value: Binding(
                        get: { model.summary?.aspectRatio ?? 16.0 / 9.0 },
                        set: { set("aspectRatio", $0) }
                    ), range: 0.1...10, step: 0.05, decimals: 3)
                }
                FieldRow(title: "背景暗度", detail: "backgroundDim") {
                    NumberField(title: "dim", value: Binding(
                        get: { model.summary?.backgroundDim ?? 0.6 },
                        set: { set("backgroundDim", $0) }
                    ), range: 0...1, step: 0.05, decimals: 2)
                }
                FieldRow(title: "判定线长度", detail: "lineLength") {
                    NumberField(title: "len", value: Binding(
                        get: { model.summary?.lineLength ?? 6 },
                        set: { set("lineLength", $0) }
                    ), range: 0...100, step: 0.5, decimals: 2)
                }
                FieldRow(title: "音乐", detail: "music") {
                    TextField("song.mp3", text: Binding(
                        get: { model.summary?.music ?? "" },
                        set: { set("music", $0) }
                    ))
                    .textFieldStyle(.roundedBorder)
                }
                FieldRow(title: "曲绘文件", detail: "illustration") {
                    TextField("background.png", text: Binding(
                        get: { model.summary?.illustration ?? "" },
                        set: { set("illustration", $0) }
                    ))
                    .textFieldStyle(.roundedBorder)
                }
                FieldRow(title: "预览起点", detail: "previewStart") {
                    NumberField(title: "start", value: Binding(
                        get: { model.summary?.previewStart ?? 0 },
                        set: { set("previewStart", $0) }
                    ), step: 0.5, decimals: 2, unit: "s")
                }
                FieldRow(title: "预览终点", detail: "previewEnd") {
                    NumberField(title: "end", value: Binding(
                        get: { model.summary?.previewEnd ?? 15 },
                        set: { set("previewEnd", $0) }
                    ), step: 0.5, decimals: 2, unit: "s")
                }
                Toggle("Hold 部分遮罩", isOn: Binding(
                    get: { model.summary?.holdPartialCover ?? false },
                    set: { set("holdPartialCover", $0) }
                ))
                .font(Design.label)
                Text("提示：info.yml 与 RPE META 冲突时，Phira 兼容以 info.yml 为准。")
                    .font(Design.tiny)
                    .foregroundStyle(Design.textFaint)
            }
        }
    }

    private func set(_ field: String, _ value: Any) {
        model.edit(["cmd": "set_info", "field": field, "value": value])
    }
}

// MARK: - Tools

struct ToolsInspector: View {
    @EnvironmentObject private var model: AppModel
    @State private var shiftBeats = 4.0
    @State private var quantizeStep = 0.25
    @State private var plan: ConversionPlan?
    @State private var target = "phigros"

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            SectionHeader(title: "批量工具")
            HStack(spacing: 6) {
                Text("整体偏移").font(Design.label).foregroundStyle(Design.textDim)
                NumberField(title: "拍", value: $shiftBeats, step: 0.25, decimals: 2)
                Button("应用") {
                    model.edit(["cmd": "batch", "action": "shift", "beats": shiftBeats])
                }
                .buttonStyle(SecondaryButtonStyle())
            }
            HStack(spacing: 6) {
                Text("量化到").font(Design.label).foregroundStyle(Design.textDim)
                NumberField(title: "拍", value: $quantizeStep, step: 0.0625, decimals: 4)
                Button("应用") {
                    model.edit(["cmd": "batch", "action": "quantize", "step": quantizeStep])
                }
                .buttonStyle(SecondaryButtonStyle())
            }
            Button("左右镜像 (positionX × -1)") {
                model.edit(["cmd": "batch", "action": "mirrorX"])
            }
            .buttonStyle(SecondaryButtonStyle())

            SectionHeader(title: "格式转换")
            HStack {
                Picker("目标", selection: $target) {
                    Text("Phigros Official").tag("phigros")
                    Text("RPE").tag("rpe")
                    Text("PEC").tag("pec")
                }
                .labelsHidden()
                Button("预览") {
                    plan = try? model.session.conversionPlan(target: target)
                }
                .buttonStyle(SecondaryButtonStyle())
            }
            if let current = plan {
                if current.unsupported.isEmpty {
                    Text("此转换不会丢失已建模的属性。").font(Design.tiny).foregroundStyle(Design.ok)
                } else {
                    Text("以下属性无法表示（受影响对象 \(current.affectedObjects)）：")
                        .font(Design.tiny)
                        .foregroundStyle(Design.warn)
                    ForEach(current.unsupported, id: \.self) { item in
                        Text("· \(item)").font(Design.tiny).foregroundStyle(Design.textDim)
                    }
                }
                Button("确认转换") {
                    if let summary = try? model.session.convert(target: target) {
                        model.toast = "已转换为 \(summary.formatLabel)"
                        model.refreshTimeline()
                    }
                    plan = nil
                }
                .buttonStyle(SecondaryButtonStyle())
            }
        }
    }
}

// MARK: - Check

struct CheckInspector: View {
    @EnvironmentObject private var model: AppModel

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            SectionHeader(title: "检查", accessory: "\(model.findings.count) 条")
            Button("重新检查") { model.refreshCheck() }.buttonStyle(SecondaryButtonStyle())
            ForEach(model.findings) { finding in
                HStack(alignment: .top, spacing: 8) {
                    Image(systemName: icon(finding.severity))
                        .foregroundStyle(color(finding.severity))
                        .font(.system(size: 12))
                    VStack(alignment: .leading, spacing: 2) {
                        Text(finding.message).font(Design.tiny).foregroundStyle(Design.text)
                        Text(finding.code).font(.system(size: 10, design: .monospaced)).foregroundStyle(Design.textFaint)
                    }
                    Spacer()
                }
                .padding(8)
                .background(RoundedRectangle(cornerRadius: 8).fill(Design.panelRaised))
            }
            if model.findings.isEmpty {
                Text("没有发现问题。").font(Design.tiny).foregroundStyle(Design.ok)
            }
        }
        .onAppear { model.refreshCheck() }
    }

    private func icon(_ severity: Finding.Severity) -> String {
        switch severity {
        case .error: return "xmark.octagon"
        case .warning: return "exclamationmark.triangle"
        case .info: return "info.circle"
        }
    }

    private func color(_ severity: Finding.Severity) -> Color {
        switch severity {
        case .error: return Design.danger
        case .warning: return Design.warn
        case .info: return Design.textDim
        }
    }
}
