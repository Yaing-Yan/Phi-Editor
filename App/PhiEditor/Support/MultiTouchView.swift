import SwiftUI
import UIKit
import EditorCore

/// A transparent view that reports every finger independently.
///
/// SwiftUI gestures collapse multi-touch into one recogniser, which is not
/// enough for play and immersive recording: each finger needs its own id,
/// timestamp and lifecycle. This wrapper forwards raw `UITouch` events.
struct MultiTouchView: UIViewRepresentable {
    struct Event {
        enum Phase { case began, moved, ended, cancelled }
        var phase: Phase
        var id: Int
        var location: CGPoint
        var timestamp: TimeInterval
    }

    var onEvent: (Event) -> Void
    /// When true, touches are swallowed (e.g. a toolbar is being used).
    var isEnabled: Bool = true

    func makeUIView(context: Context) -> TouchCaptureView {
        let view = TouchCaptureView()
        view.onEvent = onEvent
        view.isEnabled = isEnabled
        view.backgroundColor = .clear
        view.isMultipleTouchEnabled = true
        return view
    }

    func updateUIView(_ view: TouchCaptureView, context: Context) {
        view.onEvent = onEvent
        view.isEnabled = isEnabled
    }
}

final class TouchCaptureView: UIView {
    var onEvent: ((MultiTouchView.Event) -> Void)?
    var isEnabled = true

    override func touchesBegan(_ touches: Set<UITouch>, with event: UIEvent?) {
        guard isEnabled else { return }
        for touch in touches {
            onEvent?(.init(phase: .began, id: touch.hashValue, location: touch.location(in: self), timestamp: touch.timestamp))
        }
    }

    override func touchesMoved(_ touches: Set<UITouch>, with event: UIEvent?) {
        guard isEnabled else { return }
        for touch in touches {
            onEvent?(.init(phase: .moved, id: touch.hashValue, location: touch.location(in: self), timestamp: touch.timestamp))
        }
    }

    override func touchesEnded(_ touches: Set<UITouch>, with event: UIEvent?) {
        guard isEnabled else { return }
        for touch in touches {
            onEvent?(.init(phase: .ended, id: touch.hashValue, location: touch.location(in: self), timestamp: touch.timestamp))
        }
    }

    override func touchesCancelled(_ touches: Set<UITouch>, with event: UIEvent?) {
        for touch in touches {
            onEvent?(.init(phase: .cancelled, id: touch.hashValue, location: touch.location(in: self), timestamp: touch.timestamp))
        }
    }
}
