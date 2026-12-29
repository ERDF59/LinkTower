import SwiftUI

struct ConnectView: View {
    @Environment(\.colorScheme) private var scheme
    @ObservedObject var vm: LinkTowerViewModel
    @State private var editingWifi: WifiBandInfo? = nil

    var body: some View {
        let soft = SoftPalette(isDark: scheme == .dark)
        let has6g = vm.snapshot.family == "zlt" || vm.wifiBands.contains(where: { $0.band == "6G" })

        ScrollView {
            VStack(spacing: 10) {
                Text("连接管理").font(.system(size: 19, weight: .heavy)).foregroundColor(soft.textPrimary).frame(maxWidth: .infinity, alignment: .leading)

                BentoCard(padding: 12) {
                    VStack(alignment: .leading, spacing: 8) {
                        Text(has6g ? "Wi-Fi 7 三频网络" : "Wi-Fi 无线网络")
                            .font(.system(size: 14.5, weight: .bold)).foregroundColor(soft.textPrimary)
                        if vm.wifiBands.isEmpty {
                            Text("正在读取无线配置…").font(.system(size: 13)).foregroundColor(soft.textMuted)
                        } else {
                            ForEach(vm.wifiBands) { w in
                                HStack {
                                    TonePill(text: w.band, tone: w.key)
                                    VStack(alignment: .leading) {
                                        Text(w.ssid.isEmpty ? "--" : w.ssid).font(.system(size: 14, weight: .bold)).foregroundColor(soft.textPrimary)
                                        Text((w.enabled ? "广播中" : "已关闭") + (w.channel.isEmpty ? "" : " · 信道 \(w.channel)"))
                                            .font(.system(size: 11.5)).foregroundColor(soft.textMuted)
                                    }
                                    Spacer()
                                    Button {
                                        editingWifi = w
                                    } label: {
                                        Image(systemName: "pencil").foregroundColor(soft.textSecondary)
                                    }
                                }
                                .padding(.vertical, 4)
                            }
                        }
                    }
                }

                BentoCard(padding: 12) {
                    VStack(alignment: .leading, spacing: 8) {
                        Text("在线设备 (\(vm.clients.count))")
                            .font(.system(size: 14.5, weight: .bold)).foregroundColor(soft.textPrimary)
                        if vm.clients.isEmpty {
                            Text("暂无在线设备记录").font(.system(size: 13)).foregroundColor(soft.textMuted)
                        } else {
                            ForEach(vm.clients) { c in
                                VStack(alignment: .leading, spacing: 2) {
                                    HStack {
                                        Text(c.name).font(.system(size: 13.5, weight: .bold)).foregroundColor(soft.textPrimary)
                                        TonePill(text: c.link.replacingOccurrences(of: " Wi-Fi", with: ""), tone: c.bandKey)
                                    }
                                    Text(c.ipv4.isEmpty ? c.mac : "\(c.ipv4) · \(c.mac)")
                                        .font(.system(size: 11)).foregroundColor(soft.textMuted)
                                    if !c.ipv6.isEmpty {
                                        Text(c.ipv6).font(.system(size: 10)).foregroundColor(soft.textMuted).lineLimit(1)
                                    }
                                }
                                .padding(.vertical, 4)
                            }
                        }
                    }
                }
            }
            .padding(.horizontal, 12)
            .padding(.bottom, 20)
        }
        .sheet(item: $editingWifi) { w in
            WifiEditSheet(wifi: w) { ssid, pass, enabled, hidden in
                vm.saveWifi(key: w.key, ssid: ssid, password: pass, enabled: enabled, hidden: hidden)
                editingWifi = nil
            }
        }
    }
}

private struct WifiEditSheet: View {
    let wifi: WifiBandInfo
    let onSave: (String, String, Bool, Bool) -> Void
    @State private var ssid: String
    @State private var password = ""
    @State private var enabled: Bool
    @State private var hidden: Bool

    init(wifi: WifiBandInfo, onSave: @escaping (String, String, Bool, Bool) -> Void) {
        self.wifi = wifi
        self.onSave = onSave
        _ssid = State(initialValue: wifi.ssid)
        _enabled = State(initialValue: wifi.enabled)
        _hidden = State(initialValue: wifi.hidden)
    }

    var body: some View {
        NavigationStack {
            Form {
                TextField("Wi-Fi 名称", text: $ssid)
                SecureField("新密码（留空不修改）", text: $password)
                Toggle("启用广播", isOn: $enabled)
                Toggle("隐藏 SSID", isOn: $hidden)
                Button("保存 \(wifi.band)") { onSave(ssid, password, enabled, hidden) }
            }
            .navigationTitle("编辑 \(wifi.band) Wi-Fi")
            .navigationBarTitleDisplayMode(.inline)
        }
        .presentationDetents([.medium])
    }
}
