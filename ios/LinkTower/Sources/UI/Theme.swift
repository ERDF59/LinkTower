import SwiftUI

struct SoftPalette {
    let isDark: Bool
    var canvas: Color { isDark ? Color(red: 0.055, green: 0.071, blue: 0.106) : Color(red: 0.949, green: 0.961, blue: 0.980) }
    var card: Color { isDark ? Color(red: 0.098, green: 0.122, blue: 0.173) : .white }
    var cardBorder: Color { isDark ? Color.white.opacity(0.08) : Color.black.opacity(0.05) }
    var surfaceSubtle: Color { isDark ? Color.white.opacity(0.055) : Color(red: 0.953, green: 0.961, blue: 0.980) }
    var hairline: Color { isDark ? Color.white.opacity(0.08) : Color.black.opacity(0.06) }
    var track: Color { isDark ? Color.white.opacity(0.12) : Color(red: 0.89, green: 0.91, blue: 0.94) }
    var textPrimary: Color { isDark ? Color(red: 0.945, green: 0.961, blue: 0.980) : Color(red: 0.059, green: 0.090, blue: 0.165) }
    var textSecondary: Color { isDark ? Color(red: 0.65, green: 0.71, blue: 0.80) : Color(red: 0.34, green: 0.39, blue: 0.47) }
    var textMuted: Color { isDark ? Color(red: 0.49, green: 0.55, blue: 0.65) : Color(red: 0.53, green: 0.58, blue: 0.66) }
    var accent: Color { isDark ? Color(red: 0.506, green: 0.549, blue: 0.973) : Color(red: 0.290, green: 0.376, blue: 0.949) }
    var accentSoft: Color { accent.opacity(isDark ? 0.22 : 0.12) }
    var goodFg: Color { isDark ? Color(red: 0.204, green: 0.827, blue: 0.600) : Color(red: 0.020, green: 0.588, blue: 0.412) }
    var goodBg: Color { goodFg.opacity(isDark ? 0.20 : 0.13) }
    var warnFg: Color { isDark ? Color(red: 0.984, green: 0.749, blue: 0.141) : Color(red: 0.851, green: 0.467, blue: 0.024) }
    var warnBg: Color { warnFg.opacity(isDark ? 0.20 : 0.14) }
    var badFg: Color { isDark ? Color(red: 0.973, green: 0.443, blue: 0.443) : Color(red: 0.863, green: 0.149, blue: 0.149) }
    var badBg: Color { badFg.opacity(isDark ? 0.20 : 0.12) }

    func toneColors(_ tone: String) -> (bg: Color, fg: Color) {
        switch tone {
        case "good", "24g": return (goodBg, goodFg)
        case "warn": return (warnBg, warnFg)
        case "bad": return (badBg, badFg)
        case "6g":
            let fg = isDark ? Color(red: 0.75, green: 0.52, blue: 0.99) : Color(red: 0.49, green: 0.23, blue: 0.93)
            return (fg.opacity(isDark ? 0.22 : 0.12), fg)
        default: return (accentSoft, accent)
        }
    }
}

struct BentoCard<Content: View>: View {
    @Environment(\.colorScheme) private var scheme
    var padding: CGFloat = 13
    @ViewBuilder var content: () -> Content

    var body: some View {
        let soft = SoftPalette(isDark: scheme == .dark)
        VStack(alignment: .leading, spacing: 0, content: content)
            .padding(padding)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(soft.card)
            .clipShape(RoundedRectangle(cornerRadius: 18, style: .continuous))
            .overlay(
                RoundedRectangle(cornerRadius: 18, style: .continuous)
                    .stroke(soft.cardBorder, lineWidth: 1)
            )
            .shadow(color: soft.isDark ? .clear : Color.black.opacity(0.045), radius: 10, x: 0, y: 4)
    }
}

struct TonePill: View {
    @Environment(\.colorScheme) private var scheme
    let text: String
    let tone: String

    var body: some View {
        let colors = SoftPalette(isDark: scheme == .dark).toneColors(tone)
        Text(text)
            .font(.system(size: 11, weight: .bold))
            .foregroundColor(colors.fg)
            .lineLimit(1)
            .padding(.horizontal, 8)
            .padding(.vertical, 3)
            .background(colors.bg)
            .clipShape(Capsule())
    }
}

struct SignalBars: View {
    let bars: Int
    let activeColor: Color
    let inactiveColor: Color
    private let heights: [CGFloat] = [4, 6.5, 9, 11.5]

    var body: some View {
        HStack(alignment: .bottom, spacing: 2) {
            ForEach(0..<4, id: \.self) { idx in
                RoundedRectangle(cornerRadius: 1.3)
                    .fill(idx < bars ? activeColor : inactiveColor)
                    .frame(width: 2.8, height: heights[idx])
            }
        }
    }
}

func maskSecret(_ raw: String) -> String {
    let s = raw.trimmingCharacters(in: .whitespacesAndNewlines)
    if s.isEmpty || s == "--" { return "--" }
    if s.count <= 8 { return s }
    return "\(s.prefix(4))••••\(s.suffix(4))"
}

func formatGb(_ gb: Double?) -> String {
    guard let gb = gb, gb.isFinite, gb >= 0 else { return "--" }
    if gb >= 100 { return String(format: "%.1f GB", gb) }
    if gb >= 1 { return String(format: "%.2f GB", gb) }
    return String(format: "%.0f MB", gb * 1024.0)
}

func formatSpeedPair(_ kbps: Double) -> (String, String) {
    if kbps >= 1024.0 {
        let mbps = kbps * 8.0 / 1000.0
        return (String(format: mbps >= 100 ? "%.0f" : "%.1f", mbps), "Mbps")
    }
    return (String(format: "%.1f", max(0, kbps)), "KB/s")
}

struct LinkTowerTopBar: View {
    @Environment(\.colorScheme) private var scheme
    @ObservedObject var vm: LinkTowerViewModel

    var body: some View {
        let soft = SoftPalette(isDark: scheme == .dark)
        let rf = vm.snapshot.rf
        let (bars, barColor): (Int, Color) = {
            if !vm.snapshot.online || (rf.rsrp == nil && rf.score == nil) { return (0, soft.textMuted) }
            if (rf.rsrp ?? -999) >= -85 || (rf.score ?? 0) >= 8.5 { return (4, soft.goodFg) }
            if (rf.rsrp ?? -999) >= -98 || (rf.score ?? 0) >= 6.5 { return (3, soft.goodFg) }
            if (rf.rsrp ?? -999) >= -110 || (rf.score ?? 0) >= 4.5 { return (2, soft.warnFg) }
            return (1, soft.badFg)
        }()

        ZStack {
            HStack {
                Button {
                    vm.showLogin = true
                    vm.loginError = nil
                } label: {
                    HStack(spacing: 6) {
                        Circle()
                            .fill(vm.snapshot.online ? Color.green : soft.textMuted)
                            .frame(width: 7, height: 7)
                        Text(vm.activeProfile?.name.isEmpty == false ? (vm.activeProfile?.name ?? "CPE") : vm.snapshot.identity.model)
                            .font(.system(size: 12.5, weight: .bold))
                            .foregroundColor(soft.textPrimary)
                            .lineLimit(1)
                        Image(systemName: "chevron.down")
                            .font(.system(size: 10, weight: .bold))
                            .foregroundColor(soft.textMuted)
                    }
                    .padding(.horizontal, 10)
                    .padding(.vertical, 6)
                    .background(soft.card)
                    .clipShape(Capsule())
                    .overlay(Capsule().stroke(soft.cardBorder, lineWidth: 1))
                }
                .frame(maxWidth: 150, alignment: .leading)
                Spacer()
                HStack(spacing: 6) {
                    if let temp = vm.snapshot.system.tempC {
                        HStack(spacing: 3) {
                            Image(systemName: "thermometer.medium")
                                .font(.system(size: 10))
                                .foregroundColor(temp >= 72 ? soft.badFg : (temp >= 62 ? soft.warnFg : soft.goodFg))
                            Text(String(format: "%.1f°", temp))
                                .font(.system(size: 11.5, weight: .bold))
                                .foregroundColor(soft.textPrimary)
                        }
                        .padding(.horizontal, 8)
                        .padding(.vertical, 6)
                        .background(soft.card)
                        .clipShape(Capsule())
                        .overlay(Capsule().stroke(soft.cardBorder, lineWidth: 1))
                    }
                    Button {
                        vm.refreshNow(forceFull: true)
                    } label: {
                        Image(systemName: "arrow.clockwise")
                            .font(.system(size: 13, weight: .bold))
                            .foregroundColor(soft.accent)
                            .frame(width: 30, height: 30)
                            .background(soft.card)
                            .clipShape(Circle())
                            .overlay(Circle().stroke(soft.cardBorder, lineWidth: 1))
                    }
                }
            }

            Button {
                vm.selectTab(.radio)
            } label: {
                HStack(spacing: 5) {
                    Text(rf.ratMode.isEmpty ? "--" : rf.ratMode)
                        .font(.system(size: 12, weight: .heavy))
                        .foregroundColor(soft.accent)
                    SignalBars(bars: bars, activeColor: barColor, inactiveColor: soft.track)
                }
                .padding(.horizontal, 10)
                .padding(.vertical, 6)
                .background(soft.card)
                .clipShape(Capsule())
                .overlay(Capsule().stroke(soft.cardBorder, lineWidth: 1))
            }
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 6)
    }
}
