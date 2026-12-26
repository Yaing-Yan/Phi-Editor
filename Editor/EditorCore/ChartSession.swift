import Foundation

/// High-level wrapper around the core session.
///
/// The Rust core owns the document; this type exposes typed operations and
/// keeps the last summary. It is not observable (EditorCore is platform-neutral);
/// the app wraps it in a SwiftUI model.
public final class ChartSession {
    public private(set) var summary: ChartSummary?
    public private(set) var dirty = false
    /// File currently open, if any.
    public private(set) var path: String?

    public init() {}

    @discardableResult
    public func newChart(format: String = "rpe") throws -> ChartSummary {
        let response = try PhiCore.call("new", ["format": format])
        return try applySummary(response)
    }

    @discardableResult
    public func open(path: String) throws -> ChartSummary {
        let response = try PhiCore.call("open", ["path": path])
        let summary = try applySummary(response)
        self.path = path
        dirty = false
        return summary
    }

    public func close() {
        _ = try? PhiCore.call("close")
        summary = nil
        dirty = false
        path = nil
    }

    /// Save to `path`, or to the current path when `nil`.
    @discardableResult
    public func save(path: String? = nil) throws -> String {
        var args: [String: Any] = [:]
        if let path { args["path"] = path }
        let response = try PhiCore.call("save", args)
        let saved = response["path"] as? String ?? path ?? self.path ?? ""
        self.path = saved
        dirty = false
        return saved
    }

    /// Re-read the summary after a save so counts stay in sync.
    public func refreshSummary() throws -> ChartSummary {
        let response = try PhiCore.call("summary")
        return try applySummary(response)
    }

    private func applySummary(_ response: [String: Any]) throws -> ChartSummary {
        guard let raw = response["summary"] else {
            throw PhiCoreError.decoding("response has no summary")
        }
        let summary = try PhiCore.decode(ChartSummary.self, from: raw)
        self.summary = summary
        if let flag = response["dirty"] as? Bool { dirty = flag }
        return summary
    }

    /// Evaluate the chart at `time` for a given aspect ratio.
    public func evaluate(time: Double, aspect: Double) throws -> Snapshot {
        let response = try PhiCore.call("evaluate", ["time": time, "aspect": aspect])
        guard let raw = response["snapshot"] else {
            throw PhiCoreError.decoding("response has no snapshot")
        }
        return try PhiCore.decode(Snapshot.self, from: raw)
    }

    /// Apply one edit command (see `Core/src/edit.rs` for the vocabulary).
    @discardableResult
    public func edit(_ op: [String: Any]) throws -> ChartSummary {
        let response = try PhiCore.call("edit", ["op": op])
        return try applySummary(response)
    }

    /// Apply several edit commands as a single undo transaction.
    @discardableResult
    public func editBatch(_ ops: [[String: Any]]) throws -> ChartSummary {
        let response = try PhiCore.call("edit_batch", ["ops": ops])
        return try applySummary(response)
    }

    /// Undo one step. Returns false when there is nothing to undo.
    @discardableResult
    public func undo() throws -> Bool {
        let response = try PhiCore.call("undo")
        if response["undone"] as? Bool == true {
            if response["summary"] != nil { _ = try applySummary(response) }
            dirty = true
            return true
        }
        return false
    }

    @discardableResult
    public func redo() throws -> Bool {
        let response = try PhiCore.call("redo")
        if response["redone"] as? Bool == true {
            if response["summary"] != nil { _ = try applySummary(response) }
            dirty = true
            return true
        }
        return false
    }

    public func check() throws -> [Finding] {
        let response = try PhiCore.call("check")
        guard let raw = response["findings"] else { return [] }
        return try PhiCore.decode([Finding].self, from: raw)
    }

    public func conversionPlan(target: String) throws -> ConversionPlan {
        let response = try PhiCore.call("convert_plan", ["target": target])
        let data = try JSONSerialization.data(withJSONObject: response, options: [])
        return try JSONDecoder().decode(ConversionPlan.self, from: data)
    }

    @discardableResult
    public func convert(target: String) throws -> ChartSummary {
        let response = try PhiCore.call("convert", ["target": target])
        return try applySummary(response)
    }

    /// Names of the files inside the open package.
    public func entries() throws -> [String] {
        let response = try PhiCore.call("entries")
        return response["entries"] as? [String] ?? []
    }

    /// Raw bytes of one package entry (texture, audio, shader, video).
    public func readEntry(name: String) throws -> Data {
        let response = try PhiCore.call("read_entry", ["name": name])
        guard let base64 = response["base64"] as? String, let data = Data(base64Encoded: base64) else {
            throw PhiCoreError.decoding("entry \(name) has no data")
        }
        return data
    }

    /// Export the chart body only.
    public func saveChartJSON(to path: String) throws {
        _ = try PhiCore.call("save_chart_json", ["path": path])
    }

    public func saveInfoYML(to path: String) throws {
        _ = try PhiCore.call("save_info_yml", ["path": path])
    }
}
