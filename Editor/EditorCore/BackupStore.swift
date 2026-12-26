import Foundation

/// Rotating backups of a project package.
///
/// Kept out of `AppModel` so the policy (rotation, naming, restore) is plain
/// Foundation and can be tested on Linux.
public struct BackupStore {
    public let root: URL
    /// How many backups to keep per project.
    public let keep: Int

    public init(root: URL, keep: Int = 8) {
        self.root = root
        self.keep = max(1, keep)
    }

    private func directory(for name: String) -> URL {
        root.appendingPathComponent(name, isDirectory: true)
    }

    /// Copy `url` into the backup directory, returning the new file.
    @discardableResult
    public func backup(url: URL, at date: Date = Date()) -> URL? {
        let name = url.deletingPathExtension().lastPathComponent
        let dir = directory(for: name)
        do {
            try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
            let stamp = ISO8601DateFormatter().string(from: date).replacingOccurrences(of: ":", with: "-")
            let destination = dir.appendingPathComponent("\(name)-\(stamp).\(url.pathExtension)")
            if FileManager.default.fileExists(atPath: destination.path) {
                try FileManager.default.removeItem(at: destination)
            }
            try FileManager.default.copyItem(at: url, to: destination)
            prune(for: name)
            return destination
        } catch {
            return nil
        }
    }

    /// Backups for `name`, newest first.
    public func backups(for name: String) -> [URL] {
        let dir = directory(for: name)
        let urls = (try? FileManager.default.contentsOfDirectory(at: dir, includingPropertiesForKeys: [.contentModificationDateKey])) ?? []
        return urls.sorted { a, b in
            let da = (try? a.resourceValues(forKeys: [.contentModificationDateKey]))?.contentModificationDate ?? .distantPast
            let db = (try? b.resourceValues(forKeys: [.contentModificationDateKey]))?.contentModificationDate ?? .distantPast
            return da > db
        }
    }

    public func latest(for name: String) -> URL? {
        backups(for: name).first
    }

    /// Delete all but the newest `keep` backups.
    public func prune(for name: String) {
        let list = backups(for: name)
        for old in list.dropFirst(keep) {
            try? FileManager.default.removeItem(at: old)
        }
    }

    /// Replace the project with a backup.
    @discardableResult
    public func restore(_ backup: URL, to destination: URL) -> Bool {
        do {
            if FileManager.default.fileExists(atPath: destination.path) {
                try FileManager.default.removeItem(at: destination)
            }
            try FileManager.default.copyItem(at: backup, to: destination)
            return true
        } catch {
            return false
        }
    }
}
