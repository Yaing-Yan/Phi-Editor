import AVFoundation
import SwiftUI
import UIKit

/// A view whose backing layer is an `AVPlayerLayer`.
final class PlayerView: UIView {
    override class var layerClass: AnyClass { AVPlayerLayer.self }
    var playerLayer: AVPlayerLayer { layer as! AVPlayerLayer }

    override func layoutSubviews() {
        super.layoutSubviews()
        playerLayer.frame = bounds
    }
}

/// SwiftUI wrapper for the video background.
struct VideoLayerView: UIViewRepresentable {
    let player: AVPlayer
    let gravity: String
    let alpha: Double
    let dim: Double

    func makeUIView(context: Context) -> PlayerView {
        let view = PlayerView()
        view.backgroundColor = .clear
        view.playerLayer.player = player
        view.playerLayer.videoGravity = gravityFor(gravity)
        view.alpha = CGFloat(alpha)
        return view
    }

    func updateUIView(_ view: PlayerView, context: Context) {
        if view.playerLayer.player !== player {
            view.playerLayer.player = player
        }
        view.playerLayer.videoGravity = gravityFor(gravity)
        view.alpha = CGFloat(max(0, min(1, alpha)) * (1 - max(0, min(1, dim))))
    }

    /// `cropCenter` fills and crops, `inside` fits, `fit` stretches.
    private func gravityFor(_ scale: String) -> AVLayerVideoGravity {
        switch scale {
        case "inside": return .resizeAspect
        case "fit": return .resize
        default: return .resizeAspectFill
        }
    }
}

/// Loads and keeps a background video in sync with the chart clock.
@MainActor
final class VideoBackground: ObservableObject {
    @Published private(set) var player: AVPlayer?
    @Published private(set) var currentPath: String?
    @Published private(set) var scale = "cropCenter"
    @Published private(set) var alpha: Double = 1
    @Published private(set) var dim: Double = 0

    private var lastSeek: Double = -1

    /// Replace the loaded video. `url` must be a local file (the package entry
    /// extracted to a temporary file).
    func load(path: String, url: URL) {
        if currentPath == path, player != nil { return }
        currentPath = path
        let item = AVPlayerItem(url: url)
        let p = AVPlayer(playerItem: item)
        p.actionAtItemEnd = .pause
        p.isMuted = true
        player = p
        lastSeek = -1
    }

    func unload() {
        player?.pause()
        player = nil
        currentPath = nil
        lastSeek = -1
    }

    /// Apply the snapshot's video state at `time` (chart seconds).
    func sync(scale: String, alpha: Double, dim: Double, start: Double, time: Double, playing: Bool) {
        self.scale = scale
        self.alpha = alpha
        self.dim = dim
        guard let player else { return }
        if playing {
            if player.rate == 0 { player.play() }
        } else {
            if player.rate != 0 { player.pause() }
            let target = max(0, time - start)
            if abs(target - lastSeek) > 0.1 {
                lastSeek = target
                player.seek(to: CMTime(seconds: target, preferredTimescale: 600))
            }
        }
    }

    func pause() {
        player?.pause()
    }
}
