import Foundation
import CPhiCore

/// Errors surfaced by the Rust chart core.
public enum PhiCoreError: Error, LocalizedError {
    case core(String)
    case decoding(String)

    public var errorDescription: String? {
        switch self {
        case .core(let message): return message
        case .decoding(let message): return "core response could not be decoded: \(message)"
        }
    }
}

/// Thin Swift wrapper around the C ABI of the Rust chart core.
///
/// The session is process-wide in the core, so every call is synchronous and
/// cheap; callers on the main actor get consistent results.
public enum PhiCore {
    /// Library version, e.g. `0.1.0`.
    public static var version: String {
        String(cString: phi_version())
    }

    /// Run one command and return its JSON object.
    public static func call(_ command: String, _ args: [String: Any] = [:]) throws -> [String: Any] {
        let data = try JSONSerialization.data(withJSONObject: args, options: [])
        let json = String(data: data, encoding: .utf8) ?? "{}"
        var result: [String: Any] = [:]
        var thrown: Error?
        command.withCString { cmdPtr in
            json.withCString { argPtr in
                guard let out = phi_call(cmdPtr, argPtr) else {
                    thrown = PhiCoreError.core("core returned a null response")
                    return
                }
                defer { phi_free(out) }
                let text = String(cString: out)
                guard let outData = text.data(using: .utf8),
                      let object = try? JSONSerialization.jsonObject(with: outData) as? [String: Any]
                else {
                    thrown = PhiCoreError.decoding(text.prefix(200).description)
                    return
                }
                if (object["ok"] as? Bool) == false {
                    thrown = PhiCoreError.core(object["error"] as? String ?? "unknown core error")
                    return
                }
                result = object
            }
        }
        if let thrown { throw thrown }
        return result
    }

    /// Decode one value of a response into a `Decodable` model.
    public static func decode<T: Decodable>(_ type: T.Type, from object: Any) throws -> T {
        let data = try JSONSerialization.data(withJSONObject: object, options: [])
        do {
            return try JSONDecoder().decode(T.self, from: data)
        } catch {
            throw PhiCoreError.decoding(String(describing: error))
        }
    }
}
