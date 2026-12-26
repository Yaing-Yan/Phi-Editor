import SwiftUI
import EditorCore

/// Phi-Editor visual language.
///
/// Colours, radii and the "tilted panel" motif are derived from the reference
/// app family (Phi-TKC): dark neutral canvas, one saturated accent, one violet
/// secondary, 10° panel skew, 20 pt control radius. The editor keeps its own
/// identity by using a denser information layout.
enum Design {
    // Canvas
    static let canvas = Color(red: 0.055, green: 0.055, blue: 0.066)
    static let panel = Color(red: 0.086, green: 0.086, blue: 0.102)
    static let panelRaised = Color(red: 0.118, green: 0.118, blue: 0.137)
    static let panelSunken = Color(red: 0.043, green: 0.043, blue: 0.051)

    // Accents (from the reference theme)
    static let accent = Color(red: 0.224, green: 0.784, blue: 0.733)      // #39C8BB
    static let accentDim = Color(red: 0.224, green: 0.784, blue: 0.733).opacity(0.18)
    static let secondary = Color(red: 0.576, green: 0.549, blue: 0.733)   // #938CBB
    static let warn = Color(red: 0.96, green: 0.76, blue: 0.30)
    static let danger = Color(red: 0.95, green: 0.35, blue: 0.38)
    static let ok = Color(red: 0.45, green: 0.85, blue: 0.55)

    // Text
    static let text = Color(red: 0.93, green: 0.94, blue: 0.96)
    static let textDim = Color(red: 0.62, green: 0.64, blue: 0.70)
    static let textFaint = Color(red: 0.42, green: 0.44, blue: 0.50)

    // Geometry
    static let radius: CGFloat = 12
    static let controlRadius: CGFloat = 10
    static let gap: CGFloat = 8
    static let tiltDegrees: Double = 10

    // Type
    /// Phi-TKC's HUD typeface (Saira SemiBold, bundled under `Fonts/`).
    static func playFont(_ size: CGFloat) -> Font {
        .custom("SairaRoman-SemiBold", size: size)
    }

    static let title = Font.system(size: 22, weight: .bold, design: .rounded)
    static let headline = Font.system(size: 16, weight: .semibold)
    static let body = Font.system(size: 14, weight: .regular)
    static let label = Font.system(size: 12, weight: .medium)
    static let mono = Font.system(size: 13, weight: .medium, design: .monospaced)
    static let tiny = Font.system(size: 11, weight: .medium)

    /// Note colour per kind, used by the timeline and inspector.
    static func noteColor(_ kind: String) -> Color {
        switch kind {
        case "tap": return .white
        case "drag": return Color(red: 0.98, green: 0.85, blue: 0.35)
        case "flick": return Color(red: 0.95, green: 0.36, blue: 0.42)
        case "hold": return Color(red: 0.45, green: 0.85, blue: 0.95)
        default: return .gray
        }
    }
}

/// Panel background with the reference's slight tilt motif.
struct TiltedPanel<Content: View>: View {
    var tilt: Double = Design.tiltDegrees
    @ViewBuilder var content: Content

    var body: some View {
        content
            .background(
                RoundedRectangle(cornerRadius: Design.radius, style: .continuous)
                    .fill(Design.panel)
                    .overlay(
                        RoundedRectangle(cornerRadius: Design.radius, style: .continuous)
                            .strokeBorder(Color.white.opacity(0.06), lineWidth: 1)
                    )
            )
            .rotationEffect(.degrees(tilt == 0 ? 0 : 0)) // reserved for the panel accent
    }
}

/// Compact label + value row used across the inspector.
struct FieldRow<Content: View>: View {
    let title: String
    var detail: String? = nil
    @ViewBuilder var content: Content

    var body: some View {
        HStack(spacing: Design.gap) {
            VStack(alignment: .leading, spacing: 1) {
                Text(title).font(Design.label).foregroundStyle(Design.textDim)
                if let detail {
                    Text(detail).font(Design.tiny).foregroundStyle(Design.textFaint)
                }
            }
            .frame(width: 96, alignment: .leading)
            content
                .frame(maxWidth: .infinity, alignment: .leading)
        }
    }
}

/// Section header inside the inspector.
struct SectionHeader: View {
    let title: String
    var accessory: String? = nil

    var body: some View {
        HStack {
            Text(title).font(Design.label).foregroundStyle(Design.accent)
            Spacer()
            if let accessory {
                Text(accessory).font(Design.tiny).foregroundStyle(Design.textFaint)
            }
        }
        .padding(.top, 4)
    }
}

/// Numeric field with stepper buttons and drag-to-adjust.
struct NumberField: View {
    let title: String
    @Binding var value: Double
    var range: ClosedRange<Double> = -100000...100000
    var step: Double = 1
    var decimals: Int = 2
    var unit: String = ""
    var onCommit: (Double) -> Void = { _ in }

    @State private var text: String = ""
    @State private var dragging = false

    var body: some View {
        HStack(spacing: 4) {
            TextField(title, text: $text)
                .textFieldStyle(.plain)
                .font(Design.mono)
                .keyboardType(.numbersAndPunctuation)
                .multilineTextAlignment(.trailing)
                .frame(minWidth: 56)
                .padding(.horizontal, 6)
                .padding(.vertical, 4)
                .background(RoundedRectangle(cornerRadius: 6).fill(Design.panelSunken))
                .onSubmit { commit() }
            if !unit.isEmpty {
                Text(unit).font(Design.tiny).foregroundStyle(Design.textFaint)
            }
            VStack(spacing: 0) {
                Button { bump(+step) } label: { Image(systemName: "chevron.up").font(.system(size: 9)) }
                    .buttonStyle(.plain)
                Button { bump(-step) } label: { Image(systemName: "chevron.down").font(.system(size: 9)) }
                    .buttonStyle(.plain)
            }
            .foregroundStyle(Design.textDim)
        }
        .contentShape(Rectangle())
        .gesture(
            DragGesture(minimumDistance: 4)
                .onChanged { g in
                    dragging = true
                    let delta = -g.translation.height * step * 0.25
                    setValue(value + delta - lastDrag)
                    lastDrag = delta
                }
                .onEnded { _ in
                    dragging = false
                    lastDrag = 0
                    onCommit(value)
                }
        )
        .onAppear { text = format(value) }
        .onChange(of: value) { _, new in
            if !dragging { text = format(new) }
        }
    }

    @State private var lastDrag: Double = 0

    private func format(_ v: Double) -> String {
        String(format: "%.\(decimals)f", v)
    }

    private func commit() {
        if let v = Double(text) {
            setValue(min(max(v, range.lowerBound), range.upperBound))
            onCommit(value)
        } else {
            text = format(value)
        }
    }

    private func bump(_ delta: Double) {
        setValue(min(max(value + delta, range.lowerBound), range.upperBound))
        onCommit(value)
    }

    private func setValue(_ v: Double) {
        value = v
        text = format(v)
    }
}
