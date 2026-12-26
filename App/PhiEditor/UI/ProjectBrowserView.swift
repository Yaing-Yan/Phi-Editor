import SwiftUI
import UniformTypeIdentifiers
import EditorCore

/// One chart package in the library.
struct ProjectItem: Identifiable, Equatable {
    var url: URL
    var name: String
    var modified: Date
    var bytes: Int
    var format: String?
    var level: String?
    var noteCount: Int?

    var id: String { url.path }

    var sizeLabel: String {
        ByteCountFormatter.string(fromByteCount: Int64(bytes), countStyle: .file)
    }
}

/// Chart library backed by `Documents/PhiEditor`.
final class ProjectStore: ObservableObject {
    @Published var items: [ProjectItem] = []
    @Published var query = ""
    @Published var sortByDate = true

    var root: URL {
        let documents = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
        return documents.appendingPathComponent("PhiEditor", isDirectory: true)
    }

    init() {
        try? FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
    }

    func refresh() {
        let fm = FileManager.default
        let urls = (try? fm.contentsOfDirectory(at: root, includingPropertiesForKeys: [.contentModificationDateKey, .fileSizeKey], options: [.skipsHiddenFiles])) ?? []
        var result: [ProjectItem] = []
        for url in urls where ["pez", "zip"].contains(url.pathExtension.lowercased()) {
            let values = try? url.resourceValues(forKeys: [.contentModificationDateKey, .fileSizeKey])
            result.append(ProjectItem(
                url: url,
                name: url.deletingPathExtension().lastPathComponent,
                modified: values?.contentModificationDate ?? .distantPast,
                bytes: values?.fileSize ?? 0
            ))
        }
        items = sort(result)
    }

    private func sort(_ list: [ProjectItem]) -> [ProjectItem] {
        sortByDate ? list.sorted { $0.modified > $1.modified } : list.sorted { $0.name.localizedCompare($1.name) == .orderedAscending }
    }

    var filtered: [ProjectItem] {
        guard !query.isEmpty else { return items }
        return items.filter { $0.name.localizedCaseInsensitiveContains(query) }
    }

    /// Copy an imported file into the library, replacing an existing one.
    @discardableResult
    func importPackage(from url: URL) -> URL? {
        let fm = FileManager.default
        let destination = root.appendingPathComponent(url.lastPathComponent)
        do {
            if fm.fileExists(atPath: destination.path) {
                try fm.removeItem(at: destination)
            }
            try fm.copyItem(at: url, to: destination)
            refresh()
            return destination
        } catch {
            return nil
        }
    }

    func delete(_ item: ProjectItem) {
        try? FileManager.default.removeItem(at: item.url)
        refresh()
    }

    func rename(_ item: ProjectItem, to newName: String) {
        let trimmed = newName.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return }
        let destination = root.appendingPathComponent(trimmed).appendingPathExtension(item.url.pathExtension)
        try? FileManager.default.moveItem(at: item.url, to: destination)
        refresh()
    }

    func duplicate(_ item: ProjectItem) {
        let base = item.url.deletingPathExtension().lastPathComponent + " 副本"
        var destination = root.appendingPathComponent(base).appendingPathExtension(item.url.pathExtension)
        var index = 2
        while FileManager.default.fileExists(atPath: destination.path) {
            destination = root.appendingPathComponent("\(base) \(index)").appendingPathExtension(item.url.pathExtension)
            index += 1
        }
        try? FileManager.default.copyItem(at: item.url, to: destination)
        refresh()
    }

    /// Newest backup of a project, if any.
    func latestBackup(for item: ProjectItem) -> URL? {
        let backups = root.appendingPathComponent("Backups", isDirectory: true)
        return BackupStore(root: backups).latest(for: item.name)
    }

    /// Read only the metadata of a package without keeping it open.
    func peek(_ item: ProjectItem) -> ChartSummary? {
        let session = ChartSession()
        guard let summary = try? session.open(path: item.url.path) else { return nil }
        session.close()
        return summary
    }
}

struct ProjectBrowserView: View {
    @EnvironmentObject private var model: AppModel
    @StateObject private var store = ProjectStore()
    @State private var importing = false
    @State private var showNew = false
    @State private var renameTarget: ProjectItem?
    @State private var renameText = ""
    @State private var deleteTarget: ProjectItem?

    private let columns = [GridItem(.adaptive(minimum: 210, maximum: 280), spacing: 14)]

    var body: some View {
        VStack(spacing: 0) {
            header
            Divider().overlay(Color.white.opacity(0.06))
            ScrollView {
                if store.filtered.isEmpty {
                    emptyState
                        .frame(maxWidth: .infinity, minHeight: 380)
                } else {
                    LazyVGrid(columns: columns, spacing: 14) {
                        ForEach(store.filtered) { item in
                            ProjectCard(item: item)
                                .onTapGesture { model.open(url: item.url) }
                                .contextMenu {
                                    Button("打开") { model.open(url: item.url) }
                                    Button("重命名") {
                                        renameTarget = item
                                        renameText = item.name
                                    }
                                    Button("复制") { store.duplicate(item) }
                                    if store.latestBackup(for: item) != nil {
                                        Button("恢复最近备份") { model.restoreLatestBackup(for: item.url) }
                                    }
                                    Divider()
                                    Button("删除", role: .destructive) { deleteTarget = item }
                                }
                        }
                    }
                    .padding(16)
                }
            }
        }
        .onAppear { store.refresh() }
        .fileImporter(isPresented: $importing, allowedContentTypes: [.data, .zip, .item], allowsMultipleSelection: false) { result in
            switch result {
            case .success(let urls):
                guard let url = urls.first else { return }
                let accessing = url.startAccessingSecurityScopedResource()
                defer { if accessing { url.stopAccessingSecurityScopedResource() } }
                if let copied = store.importPackage(from: url) {
                    model.open(url: copied)
                } else {
                    model.toast = "导入失败：无法复制文件"
                }
            case .failure(let error):
                model.toast = error.localizedDescription
            }
        }
        .sheet(isPresented: $showNew) {
            NewChartSheet { format, name in
                model.newChart(format: format)
                model.projectTitle = name
                if let url = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask).first?
                    .appendingPathComponent("PhiEditor", isDirectory: true)
                    .appendingPathComponent(name.isEmpty ? "未命名工程" : name)
                    .appendingPathExtension("pez") {
                    model.saveAs(url: url)
                    store.refresh()
                }
            }
        }
        .alert("重命名", isPresented: Binding(get: { renameTarget != nil }, set: { if !$0 { renameTarget = nil } })) {
            TextField("名称", text: $renameText)
            Button("取消", role: .cancel) { renameTarget = nil }
            Button("确定") {
                if let target = renameTarget { store.rename(target, to: renameText) }
                renameTarget = nil
            }
        }
        .alert("删除这个谱面？", isPresented: Binding(get: { deleteTarget != nil }, set: { if !$0 { deleteTarget = nil } })) {
            Button("取消", role: .cancel) { deleteTarget = nil }
            Button("删除", role: .destructive) {
                if let target = deleteTarget { store.delete(target) }
                deleteTarget = nil
            }
        } message: {
            Text("此操作不可撤销。谱面包将从本机删除。")
        }
    }

    private var header: some View {
        HStack(spacing: 14) {
            VStack(alignment: .leading, spacing: 2) {
                Text("Phi-Editor").font(.system(size: 26, weight: .heavy, design: .rounded))
                    .foregroundStyle(Design.text)
                Text("友好而强大的 iPadOS 制谱器").font(Design.label).foregroundStyle(Design.textDim)
            }
            Spacer()
            HStack(spacing: 8) {
                Image(systemName: "magnifyingglass").foregroundStyle(Design.textFaint)
                TextField("搜索谱面", text: $store.query)
                    .textFieldStyle(.plain)
                    .frame(width: 160)
                    .font(Design.body)
            }
            .padding(.horizontal, 10)
            .padding(.vertical, 7)
            .background(RoundedRectangle(cornerRadius: Design.controlRadius).fill(Design.panelSunken))

            Button {
                store.sortByDate.toggle()
                store.refresh()
            } label: {
                Label(store.sortByDate ? "按时间" : "按名称", systemImage: "arrow.up.arrow.down")
                    .font(Design.label)
            }
            .buttonStyle(SecondaryButtonStyle())

            Button { importing = true } label: {
                Label("导入", systemImage: "square.and.arrow.down").font(Design.label)
            }
            .buttonStyle(SecondaryButtonStyle())

            Button { showNew = true } label: {
                Label("新建谱面", systemImage: "plus").font(Design.headline)
            }
            .buttonStyle(PrimaryButtonStyle())
        }
        .padding(.horizontal, 18)
        .padding(.vertical, 14)
        .background(Design.panel)
    }

    private var emptyState: some View {
        VStack(spacing: 14) {
            Image(systemName: "square.stack.3d.up.slash")
                .font(.system(size: 40, weight: .light))
                .foregroundStyle(Design.textFaint)
            Text("还没有谱面").font(Design.title).foregroundStyle(Design.text)
            Text("新建一个工程，或导入 .pez / .zip 谱面包。").font(Design.body).foregroundStyle(Design.textDim)
            HStack(spacing: 10) {
                Button("新建谱面") { showNew = true }.buttonStyle(PrimaryButtonStyle())
                Button("导入") { importing = true }.buttonStyle(SecondaryButtonStyle())
            }
        }
    }
}

struct ProjectCard: View {
    let item: ProjectItem

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            ZStack(alignment: .topTrailing) {
                RoundedRectangle(cornerRadius: Design.radius, style: .continuous)
                    .fill(LinearGradient(
                        colors: [Design.panelRaised, Design.panelSunken],
                        startPoint: .topLeading,
                        endPoint: .bottomTrailing
                    ))
                    .frame(height: 96)
                Image(systemName: "music.note.list")
                    .font(.system(size: 30, weight: .light))
                    .foregroundStyle(Design.accent.opacity(0.55))
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                if let format = item.format {
                    Text(format.uppercased())
                        .font(Design.tiny)
                        .foregroundStyle(Design.accent)
                        .padding(.horizontal, 7)
                        .padding(.vertical, 3)
                        .background(Capsule().fill(Design.accentDim))
                        .padding(8)
                }
            }
            Text(item.name)
                .font(Design.headline)
                .foregroundStyle(Design.text)
                .lineLimit(1)
            HStack(spacing: 6) {
                Text(item.sizeLabel).font(Design.tiny).foregroundStyle(Design.textFaint)
                Spacer()
                Text(item.modified.formatted(date: .abbreviated, time: .shortened))
                    .font(Design.tiny)
                    .foregroundStyle(Design.textFaint)
            }
        }
        .padding(10)
        .background(RoundedRectangle(cornerRadius: Design.radius, style: .continuous).fill(Design.panel))
        .overlay(RoundedRectangle(cornerRadius: Design.radius, style: .continuous).strokeBorder(Color.white.opacity(0.05), lineWidth: 1))
        .contentShape(Rectangle())
    }
}

struct NewChartSheet: View {
    @Environment(\.dismiss) private var dismiss
    @State private var format = "rpe"
    @State private var name = "新谱面"

    var onCreate: (String, String) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 18) {
            Text("新建谱面").font(Design.title).foregroundStyle(Design.text)
            Text("选择目标格式。RPE 支持 Controls / 文字 / GIF 等扩展；Official 支持原生噪域。")
                .font(Design.body)
                .foregroundStyle(Design.textDim)

            VStack(alignment: .leading, spacing: 6) {
                Text("工程名称").font(Design.label).foregroundStyle(Design.textDim)
                TextField("名称", text: $name)
                    .textFieldStyle(.roundedBorder)
            }

            VStack(alignment: .leading, spacing: 6) {
                Text("目标格式").font(Design.label).foregroundStyle(Design.textDim)
                Picker("格式", selection: $format) {
                    Text("RPE").tag("rpe")
                    Text("Phigros Official").tag("phigros")
                    Text("PEC").tag("pec")
                }
                .pickerStyle(.segmented)
            }

            HStack {
                Spacer()
                Button("取消") { dismiss() }.buttonStyle(SecondaryButtonStyle())
                Button("创建") {
                    onCreate(format, name)
                    dismiss()
                }
                .buttonStyle(PrimaryButtonStyle())
            }
        }
        .padding(22)
        .frame(width: 460)
        .background(Design.panel)
    }
}

struct PrimaryButtonStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .font(Design.headline)
            .foregroundStyle(Design.canvas)
            .padding(.horizontal, 14)
            .padding(.vertical, 9)
            .background(RoundedRectangle(cornerRadius: Design.controlRadius, style: .continuous)
                .fill(Design.accent.opacity(configuration.isPressed ? 0.75 : 1)))
    }
}

struct SecondaryButtonStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .foregroundStyle(Design.text)
            .padding(.horizontal, 12)
            .padding(.vertical, 8)
            .background(RoundedRectangle(cornerRadius: Design.controlRadius, style: .continuous)
                .fill(Design.panelRaised.opacity(configuration.isPressed ? 0.6 : 1)))
            .overlay(RoundedRectangle(cornerRadius: Design.controlRadius, style: .continuous)
                .strokeBorder(Color.white.opacity(0.07), lineWidth: 1))
    }
}
