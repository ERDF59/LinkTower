import SwiftUI

struct DashboardView: View {
    @Environment(\.colorScheme) private var scheme
    @ObservedObject var vm: LinkTowerViewModel
    @State private var showRfSheet = false
    @State private var showQuotaSheet = false

    var body: some View {
        let soft = SoftPalette(isDark: scheme == .dark)
        let snap = vm.snapshot
        let rf = snap.rf
        let (dlVal, dlUnit) = formatSpeedPair(vm.speed.downKbps)
        let (ulVal, ulUnit) = formatSpeedPair(vm.speed.upKbps)

        ScrollView {
            VStack(spacing: 10) {
                // Hero Card
                BentoCard(padding: 12) {
                    HStack(spacing: 12) {
                        ZStack {
                            RoundedRectangle(cornerRadius: 13, style: .continuous)
                                .fill(soft.surfaceSubtle)
                                .frame(width: 58, height: 96)
                            Image(systemName: snap.family == "air6" ? "cylinder.split.1x2.fill" : "wifi.router.fill")
                                .font(.system(size: 28))
                                .foregroundColor(soft.accent)
                        }
                        VStack(spacing: 5) {
                            Text(snap.identity.operatorName.isEmpty ? "--" : snap.identity.operatorName)
                                .font(.system(size: 15.5, weight: .heavy))
                                .foregroundColor(soft.textPrimary)
                                .lineLimit(1)
                            Text(rf.caSummary == "--" ? "等待网络数据" : rf.caSummary.replacingOccurrences(of: "MHz", with: "M"))
                                .font(.system(size: 11, weight: .medium))
                                .foregroundColor(soft.textSecondary)
                                .lineLimit(1)
                            HStack(spacing: 4) {
                                ForEach(snap.carriers.prefix(3)) { c in
                                    let label = c.band + (c.dlMhz.map { " \(Int($0))M" } ?? "")
                                    TonePill(text: label, tone: c.role == "PCC" ? "good" : "indigo")
                                }
                            }
                        }
                        .frame(maxWidth: .infinity)
                        Divider().frame(height: 70)
                        VStack(alignment: .trailing, spacing: 2) {
                            Label("下行", systemImage: "arrow.down")
                                .font(.system(size: 10))
                                .foregroundColor(soft.textMuted)
                            HStack(alignment: .firstTextBaseline, spacing: 2) {
                                Text(dlVal).font(.system(size: 17, weight: .heavy)).monospacedDigit().foregroundColor(soft.textPrimary)
                                Text(dlUnit).font(.system(size: 10)).foregroundColor(soft.textSecondary)
                            }
                            Divider().frame(width: 54).padding(.vertical, 3)
                            Label("上行", systemImage: "arrow.up")
                                .font(.system(size: 10))
                                .foregroundColor(soft.textMuted)
                            HStack(alignment: .firstTextBaseline, spacing: 2) {
                                Text(ulVal).font(.system(size: 17, weight: .heavy)).monospacedDigit().foregroundColor(soft.textPrimary)
                                Text(ulUnit).font(.system(size: 10)).foregroundColor(soft.textSecondary)
                            }
                        }
                        .frame(minWidth: 76, alignment: .trailing)
                    }
                }

                // Signal + Traffic row
                HStack(spacing: 10) {
                    BentoCard(padding: 12) {
                        VStack(spacing: 6) {
                            HStack {
                                Text("信号质量").font(.system(size: 12, weight: .semibold)).foregroundColor(soft.textSecondary)
                                Spacer()
                                TonePill(text: rf.gradeText.replacingOccurrences(of: "信号", with: ""), tone: rf.gradeTone)
                            }
                            ZStack {
                                Circle()
                                    .trim(from: 0, to: 0.75)
                                    .stroke(soft.track, style: StrokeStyle(lineWidth: 7, lineCap: .round))
                                    .rotationEffect(.degrees(135))
                                Circle()
                                    .trim(from: 0, to: CGFloat(max(0, min(10, rf.score ?? 0)) / 10.0) * 0.75)
                                    .stroke(soft.toneColors(rf.gradeTone).fg, style: StrokeStyle(lineWidth: 7, lineCap: .round))
                                    .rotationEffect(.degrees(135))
                                VStack(spacing: 0) {
                                    Text(rf.score.map { String(format: "%.1f", $0) } ?? "--")
                                        .font(.system(size: 18, weight: .heavy)).foregroundColor(soft.textPrimary)
                                    Text("评分").font(.system(size: 9)).foregroundColor(soft.textMuted)
                                }
                            }
                            .frame(width: 66, height: 66)
                            Text("RSRP \(rf.rsrp.map { String(Int($0)) } ?? "--") · SINR \(rf.sinr.map { String(Int($0)) } ?? "--")")
                                .font(.system(size: 10.5))
                                .foregroundColor(soft.textMuted)
                                .lineLimit(1)
                        }
                    }
                    .onTapGesture { showRfSheet = true }

                    BentoCard(padding: 12) {
                        VStack(alignment: .leading, spacing: 6) {
                            Text("本月流量").font(.system(size: 12, weight: .semibold)).foregroundColor(soft.textSecondary)
                            Text(formatGb(snap.traffic.monthTotalGb))
                                .font(.system(size: 20, weight: .heavy)).foregroundColor(soft.textPrimary)
                            Text("今日 \(formatGb(snap.traffic.todayGb))")
                                .font(.system(size: 11)).foregroundColor(soft.textMuted)
                            let monthGb = snap.traffic.monthTotalGb ?? 0
                            let ratio = vm.quota.limitGb > 0 ? min(1, monthGb / vm.quota.limitGb) : 0
                            ProgressView(value: ratio)
                                .tint(soft.accent)
                            Text(vm.quota.limitGb > 0 ? "上限 \(Int(vm.quota.limitGb)) GB · \(Int(ratio * 100))%" : "点击设置月预警")
                                .font(.system(size: 10.5)).foregroundColor(soft.textMuted)
                            Text("↓\(formatGb(snap.traffic.monthDlGb)) ↑\(formatGb(snap.traffic.monthUlGb))")
                                .font(.system(size: 10)).foregroundColor(soft.textSecondary).lineLimit(1)
                        }
                    }
                    .onTapGesture { showQuotaSheet = true }
                }

                // Hardware + Wi-Fi row
                HStack(spacing: 10) {
                    BentoCard(padding: 12) {
                        VStack(alignment: .leading, spacing: 6) {
                            Text("硬件状态").font(.system(size: 12, weight: .semibold)).foregroundColor(soft.textSecondary)
                            Text("CPU \(snap.system.cpuPct.map { String(format: "%.1f%%", $0) } ?? "--")")
                                .font(.system(size: 12, weight: .bold)).foregroundColor(soft.textPrimary)
                            ProgressView(value: (snap.system.cpuPct ?? 0) / 100.0).tint(soft.accent)
                            Text("内存 \(snap.system.ramPct.map { String(format: "%.1f%%", $0) } ?? "--")")
                                .font(.system(size: 12, weight: .bold)).foregroundColor(soft.textPrimary)
                            ProgressView(value: (snap.system.ramPct ?? 0) / 100.0).tint(soft.goodFg)
                            Text("运行 \(snap.system.uptimeText)")
                                .font(.system(size: 10.5)).foregroundColor(soft.textMuted)
                        }
                    }

                    BentoCard(padding: 12) {
                        VStack(alignment: .leading, spacing: 8) {
                            Text("无线与终端").font(.system(size: 12, weight: .semibold)).foregroundColor(soft.textSecondary)
                            Text("\(snap.clientCount) 台在线")
                                .font(.system(size: 18, weight: .heavy)).foregroundColor(soft.textPrimary)
                            let bands = Array(Set(vm.wifiBands.map(\.band))).sorted()
                            let shown = bands.isEmpty ? (snap.family == "zlt" ? ["2.4G", "5G", "6G"] : ["2.4G", "5G"]) : bands
                            HStack(spacing: 4) {
                                ForEach(shown, id: \.self) { b in
                                    TonePill(text: b, tone: b == "6G" ? "6g" : (b == "5G" ? "5g" : "24g"))
                                }
                            }
                            Text("点击管理 Wi-Fi 与设备")
                                .font(.system(size: 10.5)).foregroundColor(soft.textMuted)
                        }
                    }
                    .onTapGesture { vm.selectTab(.connect) }
                }

                // Carrier Aggregation summary
                if !snap.carriers.isEmpty {
                    BentoCard(padding: 12) {
                        VStack(alignment: .leading, spacing: 8) {
                            HStack {
                                Text("载波聚合").font(.system(size: 14, weight: .bold)).foregroundColor(soft.textPrimary)
                                Spacer()
                                Text(rf.caSummary).font(.system(size: 11.5, weight: .semibold)).foregroundColor(soft.textSecondary)
                            }
                            LazyVGrid(columns: [GridItem(.flexible()), GridItem(.flexible())], spacing: 6) {
                                ForEach(snap.carriers) { c in
                                    HStack(spacing: 6) {
                                        TonePill(text: c.role, tone: c.role == "PCC" ? "good" : "indigo")
                                        VStack(alignment: .leading, spacing: 1) {
                                            Text(c.band + (c.dlMhz.map { " · \(Int($0))M" } ?? ""))
                                                .font(.system(size: 12, weight: .bold)).foregroundColor(soft.textPrimary).lineLimit(1)
                                            Text("PCI \(c.pci)").font(.system(size: 10)).foregroundColor(soft.textMuted)
                                        }
                                        Spacer()
                                    }
                                    .padding(8)
                                    .background(soft.surfaceSubtle)
                                    .clipShape(RoundedRectangle(cornerRadius: 10, style: .continuous))
                                }
                            }
                        }
                    }
                    .onTapGesture { vm.selectTab(.radio) }
                }
            }
            .padding(.horizontal, 12)
            .padding(.bottom, 20)
        }
        .sheet(isPresented: $showRfSheet) {
            NavigationStack {
                List {
                    let rows: [(String, String)] = [
                        ("RSRP / RSRQ", "\(rf.rsrp.map { String(Int($0)) } ?? "--") dBm / \(rf.rsrq.map { String(Int($0)) } ?? "--") dB"),
                        ("SINR / RSSI", "\(rf.sinr.map { String(Int($0)) } ?? "--") dB / \(rf.rssi.map { String(Int($0)) } ?? "--") dBm"),
                        ("MIMO 层数 / CQI", "\(rf.rank.isEmpty ? "--" : rf.rank) / \(rf.cqi.isEmpty ? "--" : rf.cqi)"),
                        ("MCS (下/上)", "\(rf.dlMcs.isEmpty ? "--" : rf.dlMcs) / \(rf.ulMcs.isEmpty ? "--" : rf.ulMcs)"),
                        ("最高调制 (下/上)", "\(rf.maxDlQam.isEmpty ? "--" : rf.maxDlQam) / \(rf.maxUlQam.isEmpty ? "--" : rf.maxUlQam)"),
                        ("APN", snap.identity.apn.isEmpty ? "--" : snap.identity.apn),
                        ("发射功率 (PUSCH / PUCCH)", "\(rf.txPowerPusch.isEmpty ? "--" : rf.txPowerPusch) / \(rf.txPowerPucch.isEmpty ? "--" : rf.txPowerPucch) dBm"),
                    ]
                    ForEach(rows, id: \.0) { k, v in
                        HStack {
                            Text(k).foregroundColor(.secondary)
                            Spacer()
                            Text(v).fontWeight(.bold)
                        }
                    }
                }
                .navigationTitle("5G 射频工程参数")
                .navigationBarTitleDisplayMode(.inline)
            }
            .presentationDetents([.medium, .large])
        }
        .sheet(isPresented: $showQuotaSheet) {
            QuotaEditorSheet(initial: vm.quota) { cfg in
                vm.saveQuota(cfg)
                showQuotaSheet = false
            }
        }
    }
}

private struct QuotaEditorSheet: View {
    @State var limitText: String
    @State var warnText: String
    let onSave: (QuotaConfig) -> Void

    init(initial: QuotaConfig, onSave: @escaping (QuotaConfig) -> Void) {
        _limitText = State(initialValue: initial.limitGb > 0 ? String(Int(initial.limitGb)) : "")
        _warnText = State(initialValue: String(initial.warnPct))
        self.onSave = onSave
    }

    var body: some View {
        NavigationStack {
            Form {
                Section("仅保存在本机") {
                    TextField("月流量上限 (GB，0 为不限制)", text: $limitText)
                        .keyboardType(.decimalPad)
                    TextField("预警阈值 (%)", text: $warnText)
                        .keyboardType(.numberPad)
                }
                Button("保存") {
                    let gb = Double(limitText) ?? 0
                    let warn = max(1, min(100, Int(warnText) ?? 80))
                    onSave(QuotaConfig(limitGb: gb, warnPct: warn))
                }
            }
            .navigationTitle("月流量预警")
            .navigationBarTitleDisplayMode(.inline)
        }
        .presentationDetents([.medium])
    }
}
