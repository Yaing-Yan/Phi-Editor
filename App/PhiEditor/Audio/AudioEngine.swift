import AVFoundation
import Combine
import Foundation
import EditorCore

/// Audio playback and the authoritative clock for chart time.
///
/// Chart time is derived from the audio render clock, never from a UI timer or
/// a frame counter: `chartTime = startOffset + sourceSamplesConsumed / rate`.
/// When no audio is loaded the engine falls back to the host clock so the
/// preview still advances while editing.
final class AudioEngine: ObservableObject {
    private let engine = AVAudioEngine()
    private let player = AVAudioPlayerNode()
    private let timePitch = AVAudioUnitTimePitch()
    private let reverblessMixer = AVAudioMixerNode()

    private var file: AVAudioFile?
    private var sampleRate: Double = 44100
    private var startOffset: Double = 0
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

    deinit {
        if engine.isRunning { engine.stop() }
    }

    /// Load a music file. Supports everything AVFoundation can decode
    /// (mp3, wav, m4a, caf, aiff). Ogg Vorbis is not decodable by AVFoundation;
    /// the caller is told so explicitly instead of failing silently.
    func load(url: URL) throws {
        let ext = url.pathExtension.lowercased()
        if ext == "ogg" || ext == "opus" {
            throw AudioError.unsupportedFormat(ext)
        }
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

    private func buildWaveform(url: URL, buckets: Int) {
        let sr = sampleRate
        DispatchQueue.global(qos: .utility).async { [weak self] in
            guard let self else { return }
            do {
                let f = try AVAudioFile(forReading: url)
                let total = f.length
                guard total > 0 else { return }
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
                if !out.isEmpty {
                    let maxValue = out.max() ?? 1
                    let normalised = out.map { maxValue > 0 ? $0 / maxValue : 0 }
                    DispatchQueue.main.async {
                        self.peaks = normalised
                        self.waveformProgress = 1
                    }
                }
            } catch {
                DispatchQueue.main.async { self.waveformProgress = 1 }
            }
            _ = sr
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
