import Foundation
import SwiftUI

private final class SessionHolder {
    var sessionHandle: UInt64 = 0
    var pollTask: Task<Void, Never>? = nil
    var speedTask: Task<Void, Never>? = nil

    func cancelTasks() {
        pollTask?.cancel()
        speedTask?.cancel()
        pollTask = nil
        speedTask = nil
    }

    deinit {
        pollTask?.cancel()
        speedTask?.cancel()
        if sessionHandle != 0 {
            RustBridge.disconnect(handle: sessionHandle)
        }
    }
}

@MainActor
final class LinkTowerViewModel: ObservableObject {
    @Published var connected = false
    @Published var connecting = false
    @Published var showLogin = true
    @Published var loginError: String? = nil
    @Published var activeTab: NavTab = .dashboard
    @Published var profiles: [RouterProfile] = []
    @Published var activeProfile: RouterProfile? = nil
    @Published var deviceLabel = ""
    @Published var snapshot = DeviceSnapshot()
    @Published var speed = SpeedSnapshot()
    @Published var radio = RadioControlState()
    @Published var scannedCells: [CellInfo] = []
    @Published var scanning = false
    @Published var wifiBands: [WifiBandInfo] = []
    @Published var clients: [ClientDevice] = []
    @Published var smsBox = SmsBoxData()
    @Published var esim = EsimState()
    @Published var networkConfig = NetworkConfigState()
    @Published var air6Tools = Air6CmodemState()
    @Published var air6RfPower = Air6RfPowerPref()
    @Published var air6BandRolesSupported = false
    @Published var air6BandRoles: [Air6BandRole] = []
    @Published var air6BandRolesLoading = false
    @Published var fota: FotaState? = nil
    @Published var atOutput = ""
    @Published var atRunning = false
    @Published var busyAction = false
    @Published var refreshing = false
    @Published var toast: String? = nil
    @Published var themeMode: ThemeMode = .system
    @Published var refreshSeconds: Int = 5
    @Published var quota = QuotaConfig()
    @Published var coreVersion = "2.0.0"

    private let store = ProfileStore()
    private let transport = URLSessionTransport()
    private let worker = DispatchQueue(label: "com.linktower.cpe.rust", qos: .userInitiated)
    private let holder = SessionHolder()
    private var authRejected = false

    init() {
        self.profiles = store.loadProfiles()
        self.themeMode = store.themeMode
        self.refreshSeconds = store.refreshSeconds
        self.quota = store.loadQuota()
        self.coreVersion = RustBridge.version()
        if let activeId = store.activeProfileId(),
           let initial = profiles.first(where: { $0.id == activeId }) ?? profiles.first {
            self.activeProfile = initial
            self.showLogin = false
            connect(profile: initial, save: false, isAuto: true)
        }
    }

    func showToast(_ message: String) {
        toast = message
        Task {
            try? await Task.sleep(nanoseconds: 2_600_000_000)
            if toast == message { toast = nil }
        }
    }

    func setThemeMode(_ mode: ThemeMode) {
        themeMode = mode
        store.themeMode = mode
    }

    func setRefreshSeconds(_ sec: Int) {
        refreshSeconds = sec
        store.refreshSeconds = sec
        if connected { startPolling() }
    }

    func saveQuota(_ cfg: QuotaConfig) {
        quota = cfg
        store.saveQuota(cfg)
        showToast(cfg.limitGb > 0 ? "已设置 \(Int(cfg.limitGb)) GB 月流量预警" : "已关闭月流量预警")
    }

    func selectTab(_ tab: NavTab) {
        activeTab = tab
        guard connected else { return }
        switch tab {
        case .radio:
            refreshRadioControls()
            if snapshot.family == "zlt" { refreshNetworkConfig() }
            if snapshot.family == "air6" { refreshAir6Tools() }
        case .connect:
            refreshWifi()
            refreshClients()
            if snapshot.family == "zlt" {
                refreshEsim()
                refreshNetworkConfig()
            }
        case .sms:
            refreshSms()
            if snapshot.family == "air6" { refreshAir6Tools() }
        case .device:
            if snapshot.family == "air6" { refreshAir6Tools() }
        case .dashboard:
            break
        }
    }

    func connectWithCredentials(name: String, host: String, username: String, password: String, preferred: String) {
        let cleanHost = host.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty ? "192.168.0.1" : host.trimmingCharacters(in: .whitespacesAndNewlines)
        let cleanUser = username.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty ? "root" : username.trimmingCharacters(in: .whitespacesAndNewlines)
        let existing = profiles.first { $0.host == cleanHost && $0.username == cleanUser }
        let pw = password.isEmpty ? (existing?.password ?? "") : password
        guard !pw.isEmpty else {
            loginError = "请输入管理密码"
            return
        }
        let profile = RouterProfile(
            id: existing?.id ?? UUID().uuidString,
            name: name.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty ? (existing?.name ?? cleanHost) : name.trimmingCharacters(in: .whitespacesAndNewlines),
            host: cleanHost,
            username: cleanUser,
            password: pw,
            family: preferred.isEmpty ? (existing?.family ?? "") : preferred
        )
        authRejected = false
        connect(profile: profile, save: true, isAuto: false)
    }

    func switchProfile(_ profile: RouterProfile) {
        authRejected = false
        connect(profile: profile, save: true, isAuto: false)
    }

    func deleteProfile(_ id: String) {
        profiles.removeAll { $0.id == id }
        let nextActive = activeProfile?.id == id ? nil : activeProfile?.id
        store.saveProfiles(profiles, activeId: nextActive)
        showToast("已删除设备配置")
    }

    private func connect(profile: RouterProfile, save: Bool, isAuto: Bool) {
        connecting = true
        loginError = nil
        stopPolling()
        let oldHandle = holder.sessionHandle
        holder.sessionHandle = 0
        worker.async { [weak self] in
            guard let self = self else { return }
            RustBridge.disconnect(handle: oldHandle)
            self.transport.clearCookies()
            let res = RustBridge.connect(
                transport: self.transport,
                host: profile.host,
                user: profile.username,
                pass: profile.password,
                preferred: profile.family
            )
            Task { @MainActor in
                if res.ok, let snap = res.snapshot {
                    self.holder.sessionHandle = res.handle
                    self.authRejected = false
                    var updated = profile
                    updated.family = res.family
                    if save || self.profiles.contains(where: { $0.id == updated.id }) {
                        if let idx = self.profiles.firstIndex(where: { $0.id == updated.id }) {
                            self.profiles[idx] = updated
                        } else {
                            self.profiles.append(updated)
                        }
                        self.store.saveProfiles(self.profiles, activeId: updated.id)
                    }
                    self.connected = true
                    self.connecting = false
                    self.showLogin = false
                    self.activeProfile = updated
                    self.deviceLabel = res.label
                    self.snapshot = snap
                    self.radio = RadioControlState()
                    self.wifiBands = []
                    self.clients = []
                    self.smsBox = SmsBoxData()
                    self.esim = EsimState()
                    self.networkConfig = NetworkConfigState()
                    self.air6Tools = Air6CmodemState()
                    self.air6RfPower = self.store.loadAir6RfPower(profileId: updated.id)
                    self.air6BandRolesSupported = false
                    self.air6BandRoles = []
                    self.scannedCells = []
                    self.atOutput = ""
                    self.fota = nil
                    self.speed = SpeedSnapshot(
                        downKbps: snap.traffic.downKbps,
                        upKbps: snap.traffic.upKbps,
                        downMbps: snap.traffic.downKbps * 8.0 / 1000.0,
                        upMbps: snap.traffic.upKbps * 8.0 / 1000.0
                    )
                    if !isAuto { self.showToast("已连接 \(res.label)") }
                    self.startPolling()
                    self.refreshWifi()
                    self.refreshClients()
                    self.refreshSms()
                    if res.family == "zlt" { self.refreshNetworkConfig(); self.refreshEsim() }
                    if res.family == "air6" { self.refreshRadioControls(); self.refreshAir6Tools() }
                } else {
                    if res.errorCode == "AUTH_REJECTED" { self.authRejected = true }
                    self.connected = false
                    self.connecting = false
                    self.showLogin = true
                    self.loginError = res.message.isEmpty ? "连接失败，请检查地址与账号密码" : res.message
                }
            }
        }
    }

    func disconnect() {
        stopPolling()
        let h = holder.sessionHandle
        holder.sessionHandle = 0
        worker.async { [weak self] in
            RustBridge.disconnect(handle: h)
            self?.transport.clearCookies()
        }
        connected = false
        showLogin = true
        loginError = nil
        radio = RadioControlState()
        wifiBands = []
        clients = []
        smsBox = SmsBoxData()
        air6Tools = Air6CmodemState()
        air6BandRoles = []
        air6BandRolesSupported = false
        atOutput = ""
        fota = nil
    }

    func startPolling() {
        stopPolling()
        guard connected, refreshSeconds > 0 else { return }
        holder.pollTask = Task {
            while !Task.isCancelled && holder.sessionHandle != 0 {
                try? await Task.sleep(nanoseconds: UInt64(refreshSeconds) * 1_000_000_000)
                if !Task.isCancelled && holder.sessionHandle != 0 {
                    refreshNow(forceFull: false)
                }
            }
        }
        holder.speedTask = Task {
            while !Task.isCancelled && holder.sessionHandle != 0 {
                try? await Task.sleep(nanoseconds: 1_200_000_000)
                if !Task.isCancelled && activeTab == .dashboard && holder.sessionHandle != 0 {
                    let h = holder.sessionHandle
                    worker.async { [weak self] in
                        guard let self = self else { return }
                        if let env = RustBridge.speed(handle: h, transport: self.transport),
                           env.ok, let sp = env.data {
                            Task { @MainActor in self.speed = sp }
                        }
                    }
                }
            }
        }
    }

    func stopPolling() {
        holder.cancelTasks()
    }

    func refreshNow(forceFull: Bool = true) {
        let h = holder.sessionHandle
        guard h != 0 else { return }
        refreshing = true
        worker.async { [weak self] in
            guard let self = self else { return }
            let env = RustBridge.sample(handle: h, transport: self.transport, forceFull: forceFull)
            Task { @MainActor in
                self.refreshing = false
                if let env = env, env.ok, let snap = env.data {
                    self.snapshot = snap
                    self.speed = SpeedSnapshot(
                        downKbps: snap.traffic.downKbps,
                        upKbps: snap.traffic.upKbps,
                        downMbps: snap.traffic.downKbps * 8.0 / 1000.0,
                        upMbps: snap.traffic.upKbps * 8.0 / 1000.0
                    )
                } else if env?.errorCode == "SESSION_EXPIRED", !self.authRejected, let p = self.activeProfile {
                    self.connect(profile: p, save: false, isAuto: true)
                }
            }
        }
    }

    private func exec<T: Codable>(_ action: String, payload: [String: Any] = [:], completion: @escaping (ApiEnvelope<T>?) -> Void) {
        let h = holder.sessionHandle
        guard h != 0 else { completion(nil); return }
        let jsonStr: String = {
            guard let data = try? JSONSerialization.data(withJSONObject: payload),
                  let str = String(data: data, encoding: .utf8) else { return "{}" }
            return str
        }()
        worker.async { [weak self] in
            guard let self = self else { return }
            let data = RustBridge.executeRaw(handle: h, transport: self.transport, action: action, payloadJson: jsonStr)
            let decoded = data.flatMap { try? JSONDecoder().decode(ApiEnvelope<T>.self, from: $0) }
            Task { @MainActor in completion(decoded) }
        }
    }

    func refreshRadioControls() {
        exec("radioControls") { [weak self] (env: ApiEnvelope<RadioControlState>?) in
            if let d = env?.data, env?.ok == true { self?.radio = d }
        }
    }

    func applyRatMode(_ mode: String) {
        busyAction = true
        exec("setRat", payload: ["ratMode": mode]) { [weak self] (env: ApiEnvelope<EmptyData>?) in
            self?.busyAction = false
            self?.showToast(env?.message ?? "操作失败")
            self?.refreshRadioControls()
            self?.refreshNow(forceFull: false)
        }
    }

    func applyBands(nr: [Int], lte: [Int], reset: Bool) {
        busyAction = true
        exec("setBands", payload: ["nrBands": nr, "lteBands": lte, "reset": reset]) { [weak self] (env: ApiEnvelope<EmptyData>?) in
            self?.busyAction = false
            self?.showToast(env?.message ?? "操作失败")
            self?.refreshRadioControls()
            self?.refreshNow(forceFull: false)
        }
    }

    func lockCell(rat: String, pci: String, arfcn: String, band: String = "") {
        busyAction = true
        exec("lockCell", payload: ["rat": rat, "pci": pci, "arfcn": arfcn, "band": band]) { [weak self] (env: ApiEnvelope<EmptyData>?) in
            self?.busyAction = false
            self?.showToast(env?.message ?? "锁定失败")
            self?.refreshRadioControls()
            self?.refreshNow(forceFull: false)
        }
    }

    func unlockCell() {
        busyAction = true
        exec("unlockCell") { [weak self] (env: ApiEnvelope<EmptyData>?) in
            self?.busyAction = false
            self?.showToast(env?.message ?? "解锁失败")
            self?.refreshRadioControls()
            self?.refreshNow(forceFull: false)
        }
    }

    func scanCells() {
        scanning = true
        exec("cellScan") { [weak self] (env: ApiEnvelope<[CellInfo]>?) in
            self?.scanning = false
            if let list = env?.data, env?.ok == true {
                self?.scannedCells = list
                self?.showToast("扫描完成，发现 \(list.count) 个小区")
            } else {
                self?.showToast(env?.message ?? "扫描失败")
            }
        }
    }

    func refreshWifi() {
        exec("wifiList") { [weak self] (env: ApiEnvelope<[WifiBandInfo]>?) in
            if let list = env?.data, env?.ok == true { self?.wifiBands = list }
        }
    }

    func saveWifi(key: String, ssid: String, password: String, enabled: Bool, hidden: Bool) {
        busyAction = true
        exec("wifiSave", payload: ["key": key, "ssid": ssid, "password": password, "enabled": enabled, "hidden": hidden]) { [weak self] (env: ApiEnvelope<[WifiBandInfo]>?) in
            self?.busyAction = false
            if let list = env?.data { self?.wifiBands = list }
            self?.showToast(env?.message ?? "保存失败")
        }
    }

    func refreshClients() {
        exec("clients") { [weak self] (env: ApiEnvelope<[ClientDevice]>?) in
            if let list = env?.data, env?.ok == true { self?.clients = list }
        }
    }

    func refreshSms() {
        exec("smsList") { [weak self] (env: ApiEnvelope<SmsBoxData>?) in
            if let box = env?.data, env?.ok == true { self?.smsBox = box }
        }
    }

    func sendSms(to: String, body: String) {
        busyAction = true
        exec("smsSend", payload: ["to": to, "body": body]) { [weak self] (env: ApiEnvelope<EmptyData>?) in
            self?.busyAction = false
            self?.showToast(env?.message ?? "发送失败")
            if env?.ok == true { self?.refreshSms() }
        }
    }

    func deleteSms(rawId: String, outgoing: Bool) {
        exec("smsDelete", payload: ["rawId": rawId, "outgoing": outgoing]) { [weak self] (env: ApiEnvelope<EmptyData>?) in
            self?.showToast(env?.message ?? "删除失败")
            if env?.ok == true { self?.refreshSms() }
        }
    }

    func markSmsRead(_ messages: [SmsMessage]) {
        let targets = messages.filter { $0.unread }
        guard !targets.isEmpty else { return }
        let rawIds = targets.map(\.rawId).filter { !$0.isEmpty }
        let readKeys = targets.map(\.readKey).filter { !$0.isEmpty }
        exec("smsRead", payload: ["rawIds": rawIds, "readKeys": readKeys]) { [weak self] (env: ApiEnvelope<EmptyData>?) in
            self?.showToast(env?.message ?? "标记已读失败")
            if env?.ok == true { self?.refreshSms() }
        }
    }

    func refreshEsim() {
        exec("esimRead") { [weak self] (env: ApiEnvelope<EsimState>?) in
            if let d = env?.data, env?.ok == true { self?.esim = d }
        }
    }

    func refreshNetworkConfig() {
        exec("networkConfig") { [weak self] (env: ApiEnvelope<NetworkConfigState>?) in
            if let d = env?.data, env?.ok == true { self?.networkConfig = d }
        }
    }

    func refreshAir6Tools() {
        exec("air6Tools") { [weak self] (env: ApiEnvelope<Air6CmodemState>?) in
            if let d = env?.data, env?.ok == true { self?.air6Tools = d }
        }
    }

    private func applyAir6Action(_ action: String, payload: [String: Any]) {
        busyAction = true
        exec(action, payload: payload) { [weak self] (env: ApiEnvelope<Air6CmodemState>?) in
            self?.busyAction = false
            if let d = env?.data, env?.ok == true { self?.air6Tools = d }
            self?.showToast(env?.message ?? "操作失败")
        }
    }

    func setAir6Cfun(_ mode: String) { applyAir6Action("air6SetCfun", payload: ["mode": mode]) }
    func setAir6Usb(_ mode: String) { applyAir6Action("air6SetUsb", payload: ["mode": mode]) }
    func setAir6Imei(_ imei: String) { applyAir6Action("air6SetImei", payload: ["imei": imei]) }
    func setAir6Failover(kind: String, enabled: Bool, timeout: Int) {
        applyAir6Action("air6SetFailover", payload: ["kind": kind, "enabled": enabled, "timeout": timeout])
    }
    func setAir6CaSwitch(rat: String, enabled: Bool) {
        applyAir6Action("air6SetCaSwitch", payload: ["rat": rat, "enabled": enabled])
    }
    func setAir6CaCount(direction: String, count: Int) {
        applyAir6Action("air6SetCaCount", payload: ["direction": direction, "count": count])
    }
    func setAir6SmsStorage(_ mode: String) {
        applyAir6Action("air6SetSmsStorage", payload: ["mode": mode])
    }
    func saveAir6MultiCells(_ lines: [String]) {
        applyAir6Action("air6SetMultiCells", payload: ["cells": lines])
    }

    func setAir6RfPower(rat: String, power: Int, enabled: Bool) {
        busyAction = true
        exec("air6SetRfPower", payload: ["rat": rat, "power": power, "enable": enabled]) { [weak self] (env: ApiEnvelope<Air6CmodemState>?) in
            guard let self = self else { return }
            self.busyAction = false
            if let d = env?.data, env?.ok == true { self.air6Tools = d }
            if env?.ok == true {
                let pref = Air6RfPowerPref(rat: rat, power: max(0, min(29, power)), enabled: enabled)
                self.air6RfPower = pref
                if let id = self.activeProfile?.id {
                    self.store.saveAir6RfPower(profileId: id, pref: pref)
                }
            }
            self.showToast(env?.message ?? "操作失败")
        }
    }

    func loadAir6BandRoles() {
        air6BandRolesLoading = true
        exec("air6ReadBandRoles") { [weak self] (env: ApiEnvelope<Air6BandRolesResponse>?) in
            self?.air6BandRolesLoading = false
            if let d = env?.data, env?.ok == true {
                self?.air6BandRolesSupported = d.supported
                self?.air6BandRoles = d.bands
            } else {
                self?.air6BandRolesSupported = false
                self?.showToast(env?.message ?? "读取 P/S 权限失败")
            }
        }
    }

    func applyAir6BandRoles(_ items: [(Air6BandRole, Int)]) {
        guard !items.isEmpty else { return }
        busyAction = true
        let arr: [[String: Any]] = items.map { (role, newMask) in
            ["rat": role.rat, "band": role.band, "mask": newMask, "expected": role.mask]
        }
        exec("air6ApplyBandRoles", payload: ["items": arr]) { [weak self] (env: ApiEnvelope<EmptyData>?) in
            self?.busyAction = false
            self?.showToast(env?.message ?? "P/S 权限应用失败")
            if env?.ok == true {
                self?.loadAir6BandRoles()
                self?.refreshNow(forceFull: false)
            }
        }
    }

    func toggleAir6Task(id: String, enabled: Bool) {
        applyAir6Action("air6SchedulerOp", payload: ["op": "toggle", "id": id, "enabled": enabled])
    }

    func deleteAir6Task(id: String) {
        applyAir6Action("air6SchedulerOp", payload: ["op": "delete", "id": id])
    }

    func saveAir6Task(name: String, cron: String, action: String, paramValue: String) {
        applyAir6Action("air6SchedulerOp", payload: ["op": "save", "name": name, "cron": cron, "action": action, "paramValue": paramValue, "enabled": true])
    }

    func saveAir6SmsForward(_ cfg: Air6CmodemState) {
        applyAir6Action("air6SetSmsForward", payload: [
            "forward_enable": cfg.smsForwardEnable,
            "forward_number": cfg.smsForwardNumber,
            "serverchan_enable": cfg.smsServerchanEnable,
            "serverchan_sendkey": cfg.smsServerchanSendkey,
            "email_enable": cfg.smsEmailEnable,
            "email_smtp_server": cfg.smsEmailSmtpServer,
            "email_smtp_port": cfg.smsEmailSmtpPort,
            "email_smtp_security": cfg.smsEmailSmtpSecurity,
            "email_smtp_user": cfg.smsEmailSmtpUser,
            "email_smtp_password": cfg.smsEmailSmtpPassword,
            "email_from": cfg.smsEmailFrom,
            "email_to": cfg.smsEmailTo,
            "email_subject": cfg.smsEmailSubject,
            "delete_rule": cfg.smsDeleteRule,
            "cleanup_threshold": cfg.smsCleanupThreshold,
            "cleanup_keep": cfg.smsCleanupKeep,
        ])
    }

    func sendAt(_ command: String) {
        let clean = command.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !clean.isEmpty else { return }
        atRunning = true
        atOutput = "› \(clean)\n执行中…"
        exec("at", payload: ["command": clean]) { [weak self] (env: ApiEnvelope<String>?) in
            self?.atRunning = false
            if let env = env, env.ok {
                let txt = (env.data ?? "OK").trimmingCharacters(in: .whitespacesAndNewlines)
                self?.atOutput = "› \(clean)\n\n\(txt.isEmpty ? "OK" : txt)"
            } else {
                self?.atOutput = "› \(clean)\n\n失败：\(env?.message ?? "AT 通道不可用")"
            }
        }
    }

    func checkFota() {
        busyAction = true
        exec("fotaCheck") { [weak self] (env: ApiEnvelope<FotaState>?) in
            self?.busyAction = false
            if let d = env?.data {
                self?.fota = d
                self?.showToast(d.message.isEmpty ? "已检查固件状态" : d.message)
            } else {
                self?.showToast(env?.message ?? "检查失败")
            }
        }
    }

    func rebootDevice() {
        busyAction = true
        exec("reboot") { [weak self] (env: ApiEnvelope<EmptyData>?) in
            self?.busyAction = false
            self?.showToast(env?.message ?? "重启指令已提交")
        }
    }
}
