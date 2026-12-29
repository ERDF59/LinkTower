import SwiftUI

struct DeviceView: View {
    @Environment(\.colorScheme) private var scheme
    @ObservedObject var vm: LinkTowerViewModel
    @State private var revealIds = false
    @State private var showAt = false
    @State private var showTasks = false
    @State private var showUsb = false
    @State private var confirmReboot = false

    var body: some View {
        let soft = SoftPalette(isDark: scheme == .dark)
        let id = vm.snapshot.identity
        let a6 = vm.air6Tools

        ScrollView {
            VStack(spacing: 10) {
                Text("设备与工具").font(.system(size: 19, weight: .heavy)).foregroundColor(soft.textPrimary).frame(maxWidth: .infinity, alignment: .leading)

                BentoCard(padding: 12) {
                    VStack(alignment: .leading, spacing: 5) {
                        HStack {
                            VStack(alignment: .leading) {
                                Text(id.model.isEmpty ? vm.deviceLabel : id.model)
                                    .font(.system(size: 16, weight: .heavy)).foregroundColor(soft.textPrimary)
                                Text("固件 \(id.fwVersion) · 硬件 \(id.hwVersion)")
                                    .font(.system(size: 11.5)).foregroundColor(soft.textMuted)
                            }
                            Spacer()
                            Button { revealIds.toggle() } label: {
                                Image(systemName: revealIds ? "eye.slash" : "eye").foregroundColor(soft.textSecondary)
                            }
                        }
                        Divider().padding(.vertical, 3)
                        infoRow("WAN IPv4", id.wanIp.isEmpty ? "--" : id.wanIp)
                        if !id.wanIpv6.isEmpty { infoRow("WAN IPv6", id.wanIpv6) }
                        infoRow("LAN IP", id.lanIp.isEmpty ? "--" : id.lanIp)
                        infoRow("APN", id.apn.isEmpty ? "--" : id.apn)
                        if vm.snapshot.family == "air6" {
                            infoRow("系统内核", id.buildDate.isEmpty ? "--" : id.buildDate)
                            infoRow("基带版本", id.sn.isEmpty ? "--" : id.sn)
                        }
                        infoRow("IMEI", revealIds ? (id.imei.isEmpty ? "--" : id.imei) : maskSecret(id.imei))
                        if !id.imsi.isEmpty {
                            infoRow("IMSI", revealIds ? id.imsi : maskSecret(id.imsi))
                        }
                    }
                }

                BentoCard(padding: 10) {
                    VStack(alignment: .leading, spacing: 4) {
                        Text("工程工具").font(.system(size: 12, weight: .semibold)).foregroundColor(soft.textSecondary).padding(.horizontal, 6)
                        if vm.snapshot.family != "fiberhome" {
                            toolButton("terminal", "AT 指令台", "发送常用只读指令", soft.accent) { showAt = true }
                        }
                        if vm.snapshot.family == "air6" {
                            toolButton("clock", "定时任务", "\(a6.schedulerRunning ? "运行中" : "已停止") · \(a6.tasks.count) 项", soft.accent) { showTasks = true }
                            if a6.usbSupported {
                                toolButton("cable.connector", "USB 功能模式", a6.usbCurrent.uppercased(), soft.accent) { showUsb = true }
                            }
                        }
                        if vm.snapshot.family == "zlt" || vm.snapshot.family == "air6" {
                            toolButton("arrow.down.circle", "固件更新检查", vm.fota?.message ?? "点击检查", soft.accent) { vm.checkFota() }
                        }
                        toolButton("power", "重启设备", "中断连接约 1 分钟", soft.badFg) { confirmReboot = true }
                    }
                }

                BentoCard(padding: 12) {
                    VStack(alignment: .leading, spacing: 10) {
                        Text("外观与刷新").font(.system(size: 15, weight: .bold)).foregroundColor(soft.textPrimary)
                        Picker("主题模式", selection: Binding(get: { vm.themeMode }, set: { vm.setThemeMode($0) })) {
                            ForEach(ThemeMode.allCases, id: \.self) { Text($0.label).tag($0) }
                        }.pickerStyle(.segmented)
                        Picker("刷新间隔", selection: Binding(get: { vm.refreshSeconds }, set: { vm.setRefreshSeconds($0) })) {
                            Text("3秒").tag(3)
                            Text("5秒").tag(5)
                            Text("8秒").tag(8)
                            Text("关闭").tag(0)
                        }.pickerStyle(.segmented)
                    }
                }

                BentoCard(padding: 12) {
                    VStack(spacing: 10) {
                        HStack(spacing: 10) {
                            Button("切换设备") { vm.showLogin = true }
                                .frame(maxWidth: .infinity).padding(.vertical, 10)
                                .background(soft.surfaceSubtle).clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
                            Button("断开登录") { vm.disconnect() }
                                .foregroundColor(soft.badFg).fontWeight(.bold)
                                .frame(maxWidth: .infinity).padding(.vertical, 10)
                                .background(soft.badBg).clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
                        }
                        TonePill(text: "Rust Core v\(vm.coreVersion)", tone: "indigo")
                    }
                }
            }
            .padding(.horizontal, 12)
            .padding(.bottom, 20)
        }
        .sheet(isPresented: $showAt) { AtConsoleSheet(vm: vm) }
        .sheet(isPresented: $showTasks) { Air6TasksSheet(vm: vm) }
        .sheet(isPresented: $showUsb) { Air6UsbSheet(vm: vm) }
        .alert("确认重启设备", isPresented: $confirmReboot) {
            Button("取消", role: .cancel) {}
            Button("确认重启", role: .destructive) { vm.rebootDevice() }
        } message: {
            Text("重启期间网络将中断约 1 分钟。")
        }
    }

    private func infoRow(_ label: String, _ value: String) -> some View {
        HStack {
            Text(label).font(.system(size: 12)).foregroundColor(.secondary)
            Spacer(minLength: 10)
            Text(value).font(.system(size: value.count > 26 ? 10.5 : 12, weight: .semibold)).lineLimit(1)
        }
    }

    private func toolButton(_ icon: String, _ title: String, _ sub: String, _ tint: Color, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            HStack(spacing: 10) {
                Image(systemName: icon)
                    .foregroundColor(tint)
                    .frame(width: 30, height: 30)
                    .background(tint.opacity(0.14))
                    .clipShape(RoundedRectangle(cornerRadius: 9, style: .continuous))
                VStack(alignment: .leading) {
                    Text(title).font(.system(size: 13.5, weight: .bold)).foregroundColor(tint == .red ? tint : .primary)
                    Text(sub).font(.system(size: 11)).foregroundColor(.secondary)
                }
                Spacer()
                Image(systemName: "chevron.right").font(.system(size: 12)).foregroundColor(.secondary)
            }
            .padding(.vertical, 6)
            .padding(.horizontal, 6)
        }
    }
}

private struct AtConsoleSheet: View {
    @ObservedObject var vm: LinkTowerViewModel
    @State private var cmd = "ATI"

    var body: some View {
        NavigationStack {
            VStack(spacing: 10) {
                HStack {
                    TextField("AT 指令", text: $cmd)
                        .textInputAutocapitalization(.characters)
                        .autocorrectionDisabled()
                        .textFieldStyle(.roundedBorder)
                    Button("发送") { vm.sendAt(cmd) }
                        .buttonStyle(.borderedProminent)
                        .disabled(vm.atRunning || cmd.isEmpty)
                }
                ScrollView {
                    Text(vm.atOutput.isEmpty ? "输入 AT 指令后点击发送…" : vm.atOutput)
                        .font(.system(.caption, design: .monospaced))
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding()
                }
                .background(Color.gray.opacity(0.12))
                .clipShape(RoundedRectangle(cornerRadius: 12))
            }
            .padding()
            .navigationTitle("AT 指令台")
            .navigationBarTitleDisplayMode(.inline)
        }
        .presentationDetents([.medium, .large])
    }
}

private struct Air6TasksSheet: View {
    @ObservedObject var vm: LinkTowerViewModel
    @State private var name = ""
    @State private var cron = "0 4 * * *"

    var body: some View {
        NavigationStack {
            List {
                ForEach(vm.air6Tools.tasks) { t in
                    HStack {
                        VStack(alignment: .leading) {
                            Text(t.name).fontWeight(.bold)
                            Text("\(t.cron) · \(t.summary)").font(.caption).foregroundColor(.secondary)
                        }
                        Spacer()
                        Toggle("", isOn: Binding(get: { t.enabled }, set: { vm.toggleAir6Task(id: t.id, enabled: $0) })).labelsHidden()
                    }
                    .swipeActions {
                        Button("删除", role: .destructive) { vm.deleteAir6Task(id: t.id) }
                    }
                }
                Section("新增任务（切换制式）") {
                    TextField("任务名称", text: $name)
                    TextField("Cron 表达式", text: $cron)
                    Button("添加") {
                        vm.saveAir6Task(name: name, cron: cron, action: "rat", paramValue: "19")
                        name = ""
                    }.disabled(name.isEmpty)
                }
            }
            .navigationTitle("Air6 定时任务")
            .navigationBarTitleDisplayMode(.inline)
        }
        .presentationDetents([.large])
    }
}

private struct Air6UsbSheet: View {
    @ObservedObject var vm: LinkTowerViewModel
    @State private var mode = "ep"

    var body: some View {
        NavigationStack {
            Form {
                Picker("USB 模式", selection: $mode) {
                    Text("EP 设备").tag("ep")
                    Text("RC 主机").tag("rc")
                }.pickerStyle(.segmented)
                Button("保存 USB 模式") { vm.setAir6Usb(mode) }
            }
            .navigationTitle("USB 功能模式")
            .navigationBarTitleDisplayMode(.inline)
            .onAppear { mode = vm.air6Tools.usbMode.isEmpty ? "ep" : vm.air6Tools.usbMode }
        }
        .presentationDetents([.medium])
    }
}
