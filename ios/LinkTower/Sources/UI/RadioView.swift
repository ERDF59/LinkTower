import SwiftUI

struct RadioView: View {
    @Environment(\.colorScheme) private var scheme
    @ObservedObject var vm: LinkTowerViewModel

    @State private var selectedNr: Set<Int> = []
    @State private var selectedLte: Set<Int> = []
    @State private var showCaSheet = false
    @State private var showPowerSheet = false
    @State private var showFailoverSheet = false
    @State private var showRolesSheet = false

    var body: some View {
        let soft = SoftPalette(isDark: scheme == .dark)
        let snap = vm.snapshot
        let radio = vm.radio
        let a6 = vm.air6Tools

        ScrollView {
            VStack(spacing: 10) {
                HStack {
                    Text("射频工坊").font(.system(size: 19, weight: .heavy)).foregroundColor(soft.textPrimary)
                    Spacer()
                    if !radio.ratOptions.isEmpty {
                        Menu {
                            ForEach(radio.ratOptions) { opt in
                                Button(opt.label) { vm.applyRatMode(opt.value) }
                            }
                        } label: {
                            let lbl = radio.ratOptions.first(where: { $0.value == radio.ratMode })?.label ?? "驻网模式"
                            Text("\(lbl) ▾")
                                .font(.system(size: 12, weight: .bold))
                                .foregroundColor(soft.accent)
                                .padding(.horizontal, 12)
                                .padding(.vertical, 6)
                                .background(soft.card)
                                .clipShape(Capsule())
                        }
                    }
                }

                // Air6 cmodem RF Utility Card
                if snap.family == "air6" {
                    BentoCard(padding: 12) {
                        VStack(spacing: 8) {
                            HStack {
                                Text("cmodem 射频工具").font(.system(size: 14.5, weight: .bold)).foregroundColor(soft.textPrimary)
                                Spacer()
                                TonePill(text: a6.cfunLabel.isEmpty ? "读取中" : a6.cfunLabel, tone: a6.cfunMode == "1" ? "good" : "warn")
                            }
                            HStack(spacing: 6) {
                                ForEach([("1", "全功能"), ("0", "飞行模式"), ("4", "关闭射频")], id: \.0) { code, lbl in
                                    Button(lbl) { vm.setAir6Cfun(code) }
                                        .font(.system(size: 11.5, weight: .semibold))
                                        .foregroundColor(a6.cfunMode == code ? soft.accent : soft.textSecondary)
                                        .frame(maxWidth: .infinity)
                                        .padding(.vertical, 7)
                                        .background(a6.cfunMode == code ? soft.accentSoft : soft.surfaceSubtle)
                                        .clipShape(RoundedRectangle(cornerRadius: 10, style: .continuous))
                                }
                            }
                            HStack(spacing: 8) {
                                Button("自动回退保护") { showFailoverSheet = true }
                                    .font(.system(size: 12, weight: .semibold))
                                    .frame(maxWidth: .infinity)
                                    .padding(.vertical, 8)
                                    .background(soft.surfaceSubtle)
                                    .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
                                Button("发射功率 / 多小区") { showPowerSheet = true }
                                    .font(.system(size: 12, weight: .semibold))
                                    .frame(maxWidth: .infinity)
                                    .padding(.vertical, 8)
                                    .background(soft.surfaceSubtle)
                                    .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
                            }
                        }
                    }
                }

                // Carrier Aggregation Card
                BentoCard(padding: 12) {
                    VStack(alignment: .leading, spacing: 8) {
                        HStack {
                            Text("载波聚合").font(.system(size: 15, weight: .bold)).foregroundColor(soft.textPrimary)
                            Spacer()
                            TonePill(text: snap.rf.caSummary, tone: "indigo")
                            if snap.family == "air6" {
                                Button("聚合控制") { showCaSheet = true }
                                    .font(.system(size: 11, weight: .bold))
                                    .foregroundColor(soft.accent)
                                    .padding(.horizontal, 8)
                                    .padding(.vertical, 4)
                                    .background(soft.accentSoft)
                                    .clipShape(Capsule())
                            }
                        }
                        if snap.family == "air6" && a6.caSupported {
                            Text("4G CA \(a6.caLteEnabled == true ? "开" : "关") · 5G CA \(a6.caNrEnabled == true ? "开" : "关") · 下行上限 \(a6.caDlCount.map { "\($0)CC" } ?? "--") · 上行上限 \(a6.caUlCount.map { "\($0)CC" } ?? "--")")
                                .font(.system(size: 11.5))
                                .foregroundColor(soft.textSecondary)
                        }
                        ForEach(snap.carriers) { c in
                            HStack {
                                TonePill(text: c.role, tone: c.role == "PCC" ? "good" : "warn")
                                VStack(alignment: .leading) {
                                    Text(c.band + (c.dlMhz.map { " · \(Int($0)) MHz" } ?? ""))
                                        .font(.system(size: 13.5, weight: .bold)).foregroundColor(soft.textPrimary)
                                    Text("PCI \(c.pci) · ARFCN \(c.arfcn)").font(.system(size: 11)).foregroundColor(soft.textMuted)
                                }
                                Spacer()
                                if let r = c.rsrp {
                                    Text("\(Int(r)) dBm").font(.system(size: 12.5, weight: .bold)).foregroundColor(soft.textPrimary)
                                }
                            }
                            .padding(9)
                            .background(soft.surfaceSubtle)
                            .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
                        }
                    }
                }

                // Band Lock Card (ZLT & Air6)
                if snap.family != "fiberhome" {
                    BentoCard(padding: 12) {
                        VStack(alignment: .leading, spacing: 8) {
                            HStack {
                                Text("5G / 4G 频段锁定").font(.system(size: 15, weight: .bold)).foregroundColor(soft.textPrimary)
                                Spacer()
                                if snap.family == "air6" {
                                    Button("主/辅载波 P/S") {
                                        showRolesSheet = true
                                        vm.loadAir6BandRoles()
                                    }
                                    .font(.system(size: 11, weight: .bold))
                                    .foregroundColor(soft.accent)
                                    .padding(.horizontal, 8)
                                    .padding(.vertical, 4)
                                    .background(soft.accentSoft)
                                    .clipShape(Capsule())
                                }
                                TonePill(text: radio.bands.isLocked ? "已锁定" : "自动", tone: radio.bands.isLocked ? "warn" : "good")
                            }
                            Text("5G NR (\(radio.bands.nrSupported.count))").font(.system(size: 12, weight: .semibold)).foregroundColor(soft.textSecondary)
                            LazyVGrid(columns: [GridItem(.adaptive(minimum: 52), spacing: 6)], spacing: 6) {
                                ForEach(radio.bands.nrSupported, id: \.self) { b in
                                    let on = selectedNr.contains(b)
                                    Button("N\(b)") {
                                        if on { selectedNr.remove(b) } else { selectedNr.insert(b) }
                                    }
                                    .font(.system(size: 12, weight: .bold))
                                    .foregroundColor(on ? soft.accent : soft.textPrimary)
                                    .frame(maxWidth: .infinity)
                                    .padding(.vertical, 6)
                                    .background(on ? soft.accentSoft : soft.surfaceSubtle)
                                    .clipShape(RoundedRectangle(cornerRadius: 9, style: .continuous))
                                }
                            }
                            Text("4G LTE (\(radio.bands.lteSupported.count))").font(.system(size: 12, weight: .semibold)).foregroundColor(soft.textSecondary)
                            LazyVGrid(columns: [GridItem(.adaptive(minimum: 52), spacing: 6)], spacing: 6) {
                                ForEach(radio.bands.lteSupported, id: \.self) { b in
                                    let on = selectedLte.contains(b)
                                    Button("B\(b)") {
                                        if on { selectedLte.remove(b) } else { selectedLte.insert(b) }
                                    }
                                    .font(.system(size: 12, weight: .bold))
                                    .foregroundColor(on ? soft.accent : soft.textPrimary)
                                    .frame(maxWidth: .infinity)
                                    .padding(.vertical, 6)
                                    .background(on ? soft.accentSoft : soft.surfaceSubtle)
                                    .clipShape(RoundedRectangle(cornerRadius: 9, style: .continuous))
                                }
                            }
                            HStack(spacing: 8) {
                                Button("恢复自动") {
                                    selectedNr.removeAll()
                                    selectedLte.removeAll()
                                    vm.applyBands(nr: [], lte: [], reset: true)
                                }
                                .frame(maxWidth: .infinity)
                                .padding(.vertical, 9)
                                .background(soft.surfaceSubtle)
                                .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
                                Button("应用频段") {
                                    vm.applyBands(nr: selectedNr.sorted(), lte: selectedLte.sorted(), reset: false)
                                }
                                .foregroundColor(.white)
                                .fontWeight(.bold)
                                .frame(maxWidth: .infinity)
                                .padding(.vertical, 9)
                                .background(soft.accent)
                                .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
                            }
                        }
                    }
                }

                // Neighbors Card
                let cells = vm.scannedCells.isEmpty ? snap.neighbors : vm.scannedCells
                BentoCard(padding: 12) {
                    VStack(alignment: .leading, spacing: 8) {
                        HStack {
                            Text("邻区强度排行 (\(cells.count))").font(.system(size: 15, weight: .bold)).foregroundColor(soft.textPrimary)
                            Spacer()
                            if snap.family == "zlt" {
                                Button(vm.scanning ? "扫描中…" : "扫描小区") { vm.scanCells() }
                                    .font(.system(size: 12, weight: .bold)).foregroundColor(soft.accent)
                            }
                            if snap.family != "fiberhome" && radio.cellLock.locked {
                                Button("解锁") { vm.unlockCell() }
                                    .font(.system(size: 12, weight: .bold)).foregroundColor(soft.badFg)
                            }
                        }
                        if cells.isEmpty {
                            Text("暂无邻区数据").font(.system(size: 12.5)).foregroundColor(soft.textMuted)
                        } else {
                            ForEach(cells) { c in
                                HStack(spacing: 8) {
                                    TonePill(text: c.band.isEmpty ? c.rat.uppercased() : c.band, tone: c.rat == "nr" ? "5g" : "24g")
                                    Text(c.pci).font(.system(size: 12, weight: .semibold)).foregroundColor(soft.textSecondary).frame(width: 40, alignment: .leading)
                                    ProgressView(value: Double(c.barPct) / 100.0).tint(soft.toneColors(c.tone).fg)
                                    Text(c.rsrp.map { "\(Int($0)) dBm" } ?? "--").font(.system(size: 11.5, weight: .bold)).frame(width: 62, alignment: .trailing)
                                    if snap.family != "fiberhome" {
                                        Button("锁") { vm.lockCell(rat: c.rat, pci: c.pci, arfcn: c.arfcn, band: c.band) }
                                            .font(.system(size: 11, weight: .bold))
                                            .foregroundColor(soft.accent)
                                            .padding(.horizontal, 8)
                                            .padding(.vertical, 4)
                                            .background(soft.accentSoft)
                                            .clipShape(Capsule())
                                    }
                                }
                            }
                        }
                    }
                }
            }
            .padding(.horizontal, 12)
            .padding(.bottom, 20)
        }
        .onAppear {
            selectedNr = Set(vm.radio.bands.nrSelected)
            selectedLte = Set(vm.radio.bands.lteSelected)
        }
        .onChange(of: vm.radio.bands) { bands in
            selectedNr = Set(bands.nrSelected)
            selectedLte = Set(bands.lteSelected)
        }
        .sheet(isPresented: $showCaSheet) { Air6CaSheet(vm: vm) }
        .sheet(isPresented: $showPowerSheet) { Air6PowerSheet(vm: vm) }
        .sheet(isPresented: $showFailoverSheet) { Air6FailoverSheet(vm: vm) }
        .sheet(isPresented: $showRolesSheet) { Air6BandRolesSheet(vm: vm) }
    }
}

private struct Air6CaSheet: View {
    @ObservedObject var vm: LinkTowerViewModel
    @State private var dlDraft = 4
    @State private var ulDraft = 2

    var body: some View {
        let a6 = vm.air6Tools
        NavigationStack {
            Form {
                Section("载波聚合开关") {
                    Toggle("4G LTE CA", isOn: Binding(
                        get: { a6.caLteEnabled == true },
                        set: { vm.setAir6CaSwitch(rat: "lte", enabled: $0) }
                    ))
                    .disabled(a6.caLteEnabled == nil)
                    Toggle("5G NR CA", isOn: Binding(
                        get: { a6.caNrEnabled == true },
                        set: { vm.setAir6CaSwitch(rat: "nr", enabled: $0) }
                    ))
                    .disabled(a6.caNrEnabled == nil)
                }
                Section("5G 载波数量上限") {
                    Picker("下行上限", selection: $dlDraft) {
                        ForEach(1...4, id: \.self) { Text("\($0)CC").tag($0) }
                    }.pickerStyle(.segmented)
                    Button("保存下行上限") { vm.setAir6CaCount(direction: "dl", count: dlDraft) }
                        .disabled(a6.caDlCount == nil || dlDraft == a6.caDlCount)
                    Picker("上行上限", selection: $ulDraft) {
                        ForEach(1...2, id: \.self) { Text("\($0)CC").tag($0) }
                    }.pickerStyle(.segmented)
                    Button("保存上行上限") { vm.setAir6CaCount(direction: "ul", count: ulDraft) }
                        .disabled(a6.caUlCount == nil || ulDraft == a6.caUlCount)
                }
            }
            .navigationTitle("载波聚合控制")
            .navigationBarTitleDisplayMode(.inline)
            .onAppear {
                dlDraft = a6.caDlCount ?? 4
                ulDraft = a6.caUlCount ?? 2
            }
        }
        .presentationDetents([.medium, .large])
    }
}

private struct Air6PowerSheet: View {
    @ObservedObject var vm: LinkTowerViewModel
    @State private var rat = "nr"
    @State private var powerText = "26"
    @State private var enabled = false
    @State private var multiText = ""

    var body: some View {
        NavigationStack {
            Form {
                if !vm.snapshot.rf.txPowerPusch.isEmpty || !vm.snapshot.rf.txPowerPucch.isEmpty {
                    Section("当前实时发射功率") {
                        Text("PUSCH \(vm.snapshot.rf.txPowerPusch.isEmpty ? "--" : vm.snapshot.rf.txPowerPusch) · PUCCH \(vm.snapshot.rf.txPowerPucch.isEmpty ? "--" : vm.snapshot.rf.txPowerPucch) dBm")
                            .fontWeight(.bold)
                    }
                }
                Section(footer: Text("Air6 固件未提供 set_rf_power 回读接口，App 与浏览器各自独立记录。")) {
                    Picker("制式", selection: $rat) {
                        Text("5G NR").tag("nr")
                        Text("4G LTE").tag("lte")
                    }.pickerStyle(.segmented)
                    Toggle("本机记录：启用", isOn: $enabled)
                    TextField("功率 (0–29 dBm)", text: $powerText).keyboardType(.numberPad)
                    Button("提交发射功率") {
                        let p = max(0, min(29, Int(powerText) ?? 26))
                        vm.setAir6RfPower(rat: rat, power: p, enabled: enabled)
                    }
                }
                Section("多小区锁定列表（每行 NR/LTE,频点,PCI）") {
                    TextEditor(text: $multiText).frame(minHeight: 80)
                    Button("应用多小区锁定") {
                        let lines = multiText.split(separator: "\n").map { $0.trimmingCharacters(in: .whitespaces) }.filter { !$0.isEmpty }
                        vm.saveAir6MultiCells(lines)
                    }
                }
            }
            .navigationTitle("发射功率与多小区")
            .navigationBarTitleDisplayMode(.inline)
            .onAppear {
                rat = vm.air6RfPower.rat
                powerText = String(vm.air6RfPower.power)
                enabled = vm.air6RfPower.enabled
                multiText = vm.air6Tools.multiLockCells.joined(separator: "\n")
            }
        }
        .presentationDetents([.large])
    }
}

private struct Air6FailoverSheet: View {
    @ObservedObject var vm: LinkTowerViewModel
    @State private var bandEn = false
    @State private var bandSec = 90
    @State private var pciEn = false
    @State private var pciSec = 90
    private let presets = [30, 60, 90, 120, 180, 300, 600]

    var body: some View {
        NavigationStack {
            Form {
                Section("频段锁定自动回退") {
                    Toggle("启用", isOn: $bandEn)
                    Picker("超时 (秒)", selection: $bandSec) {
                        ForEach(presets, id: \.self) { Text("\($0)s").tag($0) }
                    }
                    Button("保存频段回退") { vm.setAir6Failover(kind: "band", enabled: bandEn, timeout: bandSec) }
                }
                Section("小区锁定自动回退") {
                    Toggle("启用", isOn: $pciEn)
                    Picker("超时 (秒)", selection: $pciSec) {
                        ForEach(presets, id: \.self) { Text("\($0)s").tag($0) }
                    }
                    Button("保存小区回退") { vm.setAir6Failover(kind: "pci", enabled: pciEn, timeout: pciSec) }
                }
            }
            .navigationTitle("自动回退保护")
            .navigationBarTitleDisplayMode(.inline)
            .onAppear {
                bandEn = vm.air6Tools.failoverBandEnabled
                bandSec = vm.air6Tools.failoverBandTimeout
                pciEn = vm.air6Tools.failoverPciEnabled
                pciSec = vm.air6Tools.failoverPciTimeout
            }
        }
        .presentationDetents([.medium, .large])
    }
}

private struct Air6BandRolesSheet: View {
    @ObservedObject var vm: LinkTowerViewModel
    @State private var drafts: [String: Int] = [:]

    var body: some View {
        NavigationStack {
            Group {
                if vm.air6BandRolesLoading {
                    ProgressView("正在读取 P / S 权限…")
                } else if !vm.air6BandRolesSupported || vm.air6BandRoles.isEmpty {
                    Text("当前基带暂不支持 P/S 主辅载波权限读取。").foregroundColor(.secondary).padding()
                } else {
                    List {
                        ForEach(vm.air6BandRoles) { role in
                            let mask = drafts[role.id] ?? role.mask
                            let pOn = (mask & 1) != 0
                            let sOn = (mask & 2) != 0
                            HStack {
                                Text("\(role.rat == 128 ? "N" : "B")\(role.band)")
                                    .font(.system(size: 14, weight: .bold))
                                    .frame(width: 48, alignment: .leading)
                                Spacer()
                                Toggle("P", isOn: Binding(
                                    get: { pOn },
                                    set: { drafts[role.id] = $0 ? (mask | 1) : (mask & 2) }
                                ))
                                .labelsHidden()
                                Text("P").font(.caption).bold()
                                Toggle("S", isOn: Binding(
                                    get: { sOn },
                                    set: { drafts[role.id] = $0 ? (mask | 2) : (mask & 1) }
                                ))
                                .labelsHidden()
                                Text("S").font(.caption).bold()
                            }
                        }
                    }
                }
            }
            .navigationTitle("主/辅载波权限 (P/S)")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button("应用") {
                        let dirty = vm.air6BandRoles.compactMap { role -> (Air6BandRole, Int)? in
                            let m = drafts[role.id] ?? role.mask
                            return m != role.mask ? (role, m) : nil
                        }
                        vm.applyAir6BandRoles(dirty)
                    }
                }
            }
            .onChange(of: vm.air6BandRoles) { roles in
                drafts = Dictionary(uniqueKeysWithValues: roles.map { ($0.id, $0.mask) })
            }
        }
        .presentationDetents([.large])
    }
}
