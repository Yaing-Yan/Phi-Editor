import AVFoundation
import Combine
import Foundation
import EditorCore
import COgg

/// Audio playback and the authoritative clock for chart time.
///
/// Chart time is derived from the audio render clock, never from a UI timer or
/// a frame counter: `chartTime = startOffset + sourceSamplesConsumed / rate`.
/// When no audio is loaded the engine falls back to the host clock so the
/// preview still advances while editing.
@MainActor
final class AudioEngine: ObservableObject {
    private let engine = AVAudioEngine()
    private let player = AVAudioPlayerNode()
    private let timePitch = AVAudioUnitTimePitch()
    private let reverblessMixer = AVAudioMixerNode()

    private var file: AVAudioFile?
    private var sampleRate: Double = 44100
    private var startOffset: Double = 0
    /// Frames scheduled by the current `play(from:)` segment.
    private var scheduledFrames: AVAudioFramePosition = 0
    private var anchorHost: CFAbsoluteTime = 0
    private var playing = false

    /// Length of the loaded music in seconds.
    @Published private(set) var duration: Double = 0
    /// Playback rate (1.0 = normal). Pitch is preserved.
    @Published var rate: Float = 1.0 {
        didSet { timePitch.rate = rate }
    }
    /// Master volume.
    @Published var volume: Float = 1.0 {
        didSet { engine.mainMixerNode.outputVolume = volume }
    }
    /// Loop the whole song.
    @Published var loop = false

    /// Cached waveform peaks, one per bucket, normalised to `0...1`.
    @Published private(set) var peaks: [Float] = []
    @Published private(set) var waveformProgress: Double = 0
    @Published private(set) var isLoaded = false

    init() {
        engine.attach(player)
        engine.attach(timePitch)
        engine.attach(reverblessMixer)
        engine.connect(player, to: timePitch, format: nil)
        engine.connect(timePitch, to: reverblessMixer, format: nil)
        engine.connect(reverblessMixer, to: engine.mainMixerNode, format: nil)
    }

    /// Load a music file. MP3 / WAV / M4A / CAF / AIFF are decoded by
    /// AVFoundation; Ogg Vorbis is decoded by stb_vorbis and written to a
    /// temporary WAV first, because AVFoundation cannot open OGG.
    func load(url: URL) throws {
        let prepared = try Self.prepare(url: url)
        try install(url: prepared)
    }

    /// Decode on a background task and install the file on the main actor.
    /// OGG decoding can take a second for a long song, so it must not block
    /// the UI when a project opens.
    func loadAsync(url: URL, completion: @MainActor @Sendable @escaping (String?) -> Void) {
        Task.detached(priority: .userInitiated) {
            do {
                let prepared = try Self.prepare(url: url)
                await MainActor.run {
                    do {
                        try self.install(url: prepared)
                        completion(nil)
                    } catch {
                        completion(error.localizedDescription)
                    }
                }
            } catch {
                await MainActor.run { completion(error.localizedDescription) }
            }
        }
    }

    /// Prepare the URL that AVFoundation can read (decode OGG off the main
    /// actor; reject Opus explicitly).
    private nonisolated static func prepare(url: URL) throws -> URL {
        let ext = url.pathExtension.lowercased()
        if ext == "ogg" {
            return try decodeOggFile(url)
        }
        if ext == "opus" {
            // stb_vorbis decodes Vorbis, not Opus.
            throw AudioError.unsupportedFormat(ext)
        }
        return url
    }

    /// Install an already-readable file and start the waveform pass.
    private func install(url: URL) throws {
        let opened = try AVAudioFile(forReading: url)
        file = opened
        sampleRate = opened.processingFormat.sampleRate
        duration = opened.length > 0 ? Double(opened.length) / sampleRate : 0
        isLoaded = true
        peaks = []
        waveformProgress = 0
        startOffset = 0
        playing = false
        buildWaveform(url: url, buckets: 4096)
    }

    func unload() {
        stop()
        file = nil
        isLoaded = false
        peaks = []
        duration = 0
    }

    private func ensureEngine() throws {
        if !engine.isRunning {
            try engine.start()
        }
    }

    func play(from time: Double) {
        guard let file else {
            anchorHost = CFAbsoluteTimeGetCurrent()
            startOffset = time
            playing = true
            return
        }
        do {
            try ensureEngine()
        } catch {
            return
        }
        player.stop()
        let startFrame = AVAudioFramePosition(max(0, time) * sampleRate)
        guard startFrame < file.length else {
            startOffset = duration
            playing = false
            return
        }
        let frameCount = AVAudioFrameCount(file.length - startFrame)
        player.scheduleSegment(file, startingFrame: startFrame, frameCount: frameCount, at: nil, completionHandler: nil)
        scheduledFrames = file.length - startFrame
        startOffset = time
        anchorHost = CFAbsoluteTimeGetCurrent()
        player.play()
        playing = true
    }

    func pause() {
        if let _ = file {
            player.pause()
        }
        playing = false
    }

    func stop() {
        if file != nil { player.stop() }
        playing = false
    }

    func seek(_ time: Double) {
        if playing {
            play(from: time)
        } else {
            startOffset = time
        }
    }

    /// Current chart time in seconds.
    func currentTime() -> Double {
        guard let file else {
            if playing {
                return startOffset + (CFAbsoluteTimeGetCurrent() - anchorHost) * Double(rate)
            }
            return startOffset
        }
        guard playing, let nodeTime = player.lastRenderTime, let playerTime = player.playerTime(forNodeTime: nodeTime) else {
            return startOffset
        }
        let consumed = Double(playerTime.sampleTime) / sampleRate
        let t = startOffset + consumed
        return min(t, duration)
    }

    var isPlaying: Bool { playing }

    func isFinished() -> Bool {
        guard let file, playing else { return false }
        guard let nodeTime = player.lastRenderTime, let playerTime = player.playerTime(forNodeTime: nodeTime) else { return false }
        let consumed = Double(playerTime.sampleTime) / sampleRate
        return startOffset + consumed >= duration - 0.01 && file.length > 0
    }

    // MARK: - Waveform

    /// Decode an Ogg Vorbis file to a temporary WAV and return its URL.
    private nonisolated static func decodeOggFile(_ url: URL) throws -> URL {
        guard let data = try? Data(contentsOf: url) else {
            throw AudioError.unsupportedFormat("ogg")
        }
        var samples: UnsafeMutablePointer<Int16>?
        var channels: Int32 = 0
        var rate: Int32 = 0
        var frames: Int32 = 0
        let ok: Int32 = data.withUnsafeBytes { raw in
            guard let base = raw.bindMemory(to: UInt8.self).baseAddress else { return 0 }
            return phi_ogg_decode(base, raw.count, &samples, &channels, &rate, &frames)
        }
        guard ok == 1, let samples, channels > 0, rate > 0, frames > 0 else {
            throw AudioError.unsupportedFormat("ogg")
        }
        defer { phi_ogg_free(samples) }
        let ch = Int(channels)
        let dataSize = Int(frames) * ch * MemoryLayout<Int16>.size
        var out = Data(capacity: 44 + dataSize)
        func le32(_ v: UInt32) {
            var x = v.littleEndian
            withUnsafeBytes(of: &x) { out.append(contentsOf: $0) }
        }
        func le16(_ v: UInt16) {
            var x = v.littleEndian
            withUnsafeBytes(of: &x) { out.append(contentsOf: $0) }
        }
        out.append(contentsOf: Array("RIFF".utf8))
        le32(UInt32(36 + dataSize))
        out.append(contentsOf: Array("WAVE".utf8))
        out.append(contentsOf: Array("fmt ".utf8))
        le32(16)
        le16(1)                       // PCM
        le16(UInt16(ch))
        le32(UInt32(rate))
        le32(UInt32(Int(rate) * ch * 2))
        le16(UInt16(ch * 2))
        le16(16)
        out.append(contentsOf: Array("data".utf8))
        le32(UInt32(dataSize))
        out.append(Data(bytes: samples, count: dataSize))
        let destination = FileManager.default.temporaryDirectory
            .appendingPathComponent("phi-ogg-\(UUID().uuidString).wav")
        try out.write(to: destination)
        return destination
    }

    /// Decode the waveform in the background and publish peaks on the main
    /// actor. The heavy work is `nonisolated` and returns only `[Float]`, so no
    /// reference to this object crosses an isolation boundary.
    private func buildWaveform(url: URL, buckets: Int) {
        Task.detached(priority: .utility) {
            let peaks = Self.computePeaks(url: url, buckets: buckets)
            await MainActor.run {
                self.peaks = peaks
                self.waveformProgress = 1
            }
        }
    }

    private nonisolated static func computePeaks(url: URL, buckets: Int) -> [Float] {
        do {
            let f = try AVAudioFile(forReading: url)
            let total = f.length
            guard total > 0 else { return [] }
            let perBucket = max(1, Int(total) / buckets)
            var out: [Float] = []
            out.reserveCapacity(buckets)
            var frame: AVAudioFramePosition = 0
            let chunk: AVAudioFrameCount = 8192
            var carry: Float = 0
            while frame < total {
                let toRead = AVAudioFrameCount(min(AVAudioFramePosition(chunk), total - frame))
                guard let buffer = AVAudioPCMBuffer(pcmFormat: f.processingFormat, frameCapacity: toRead) else { break }
                try f.read(into: buffer, frameCount: toRead)
                guard let data = buffer.floatChannelData?[0] else { break }
                let count = Int(buffer.frameLength)
                for i in 0..<count {
                    let v = abs(data[i])
                    if v > carry { carry = v }
                    if (Int(frame) + i) % perBucket == 0 {
                        out.append(carry)
                        carry = 0
                    }
                }
                frame += AVAudioFramePosition(count)
                if count == 0 { break }
            }
            guard !out.isEmpty else { return [] }
            let maxValue = out.max() ?? 1
            return out.map { maxValue > 0 ? $0 / maxValue : 0 }
        } catch {
            return []
        }
    }
}

enum AudioError: LocalizedError {
    case unsupportedFormat(String)

    var errorDescription: String? {
        switch self {
        case .unsupportedFormat(let ext):
            return "AVFoundation 无法解码 .\(ext)；请改用 mp3 / wav / m4a，或在资源包里转换音频。"
        }
    }
}
