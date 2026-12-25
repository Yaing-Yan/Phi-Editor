import SwiftUI
import EditorCore

@main
struct PhiEditorApp: App {
    @StateObject private var model = AppModel()

    var body: some Scene {
        WindowGroup {
            RootView()
                .environmentObject(model)
                .preferredColorScheme(.dark)
                .onAppear { model.startClock() }
                .onDisappear { model.stopClock() }
        }
    }
}

/// Root: project browser until a chart is open, then the editor.
struct RootView: View {
    @EnvironmentObject private var model: AppModel

    var body: some View {
        Group {
            if model.summary != nil {
                EditorView()
            } else {
                ProjectBrowserView()
            }
        }
        .background(Design.canvas.ignoresSafeArea())
        .overlay(alignment: .top) {
            if let toast = model.toast {
                ToastView(text: toast)
                    .padding(.top, 12)
                    .transition(.move(edge: .top).combined(with: .opacity))
            }
        }
        .animation(.easeOut(duration: 0.2), value: model.toast)
    }
}

struct ToastView: View {
    let text: String

    var body: some View {
        Text(text)
            .font(Design.body)
            .foregroundStyle(Design.text)
            .padding(.horizontal, 16)
            .padding(.vertical, 9)
            .background(Capsule().fill(Design.panelRaised))
            .overlay(Capsule().strokeBorder(Design.accent.opacity(0.35), lineWidth: 1))
    }
}
