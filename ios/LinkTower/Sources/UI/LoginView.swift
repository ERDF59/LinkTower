import SwiftUI

struct LoginView: View {
    @Environment(\.colorScheme) private var scheme
    @ObservedObject var vm: LinkTowerViewModel

    @State private var name = ""
    @State private var host = "192.168.1.1"
    @State private var user = "root"
    @State private var pass = ""
    @State private var preferred = ""
    @State private var showPass = false
    @State private var showRemark = false

    private let options: [(String, String)] = [
        ("", "自动"),
        ("zlt", "ZLT"),
        ("air6", "Air6"),
        ("fiberhome", "烽火"),
    ]

    var body: some View {
        let soft = SoftPalette(isDark: scheme == .dark)
        ZStack {
            soft.canvas.ignoresSafeArea()
            ScrollView {
                VStack(spacing: 14) {
                    HStack(spacing: 12) {
                        ZStack {
                            RoundedRectangle(cornerRadius: 14, style: .continuous)
                                .fill(Color(red: 0.059, green: 0.090, blue: 0.165))
                                .frame(width: 48, height: 48)
                            Image(systemName: "antenna.radiowaves.left.and.right")
                                .font(.system(size: 22, weight: .bold))
                                .foregroundColor(Color(red: 0.063, green: 0.725, blue: 0.506))
                        }
                        VStack(alignment: .leading, spacing: 2) {
                            Text("LinkTower")
                                .font(.system(size: 20, weight: .heavy))
                                .foregroundColor(soft.textPrimary)
                            Text("Rust 原生内核 · 5G-A CPE 控制台")
                                .font(.system(size: 11.5))
                                .foregroundColor(soft.textSecondary)
                        }
                        Spacer()
                        if vm.connected {
                            Button {
                                vm.showLogin = false
                            } label: {
                                Image(systemName: "xmark")
                                    .font(.system(size: 14, weight: .bold))
                                    .foregroundColor(soft.textSecondary)
                                    .frame(width: 32, height: 32)
                            }
                        }
                    }

                    BentoCard(padding: 14) {
                        VStack(spacing: 10) {
                            HStack(spacing: 4) {
                                ForEach(options, id: \.0) { key, label in
                                    Button {
                                        preferred = key
                                        if key == "fiberhome" && user == "root" { user = "admin" }
                                        else if (key == "zlt" || key == "air6") && user == "admin" { user = "root" }
                                    } label: {
                                        Text(label)
                                            .font(.system(size: 12.5, weight: preferred == key ? .bold : .medium))
                                            .foregroundColor(preferred == key ? soft.accent : soft.textSecondary)
                                            .frame(maxWidth: .infinity)
                                            .padding(.vertical, 8)
                                            .background(preferred == key ? soft.card : .clear)
                                            .clipShape(RoundedRectangle(cornerRadius: 9, style: .continuous))
                                    }
                                }
                            }
                            .padding(3)
                            .background(soft.surfaceSubtle)
                            .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))

                            TextField("IPv4 / [IPv6]:端口 / Tailscale / DDNS", text: $host)
                                .textInputAutocapitalization(.never)
                                .autocorrectionDisabled()
                                .padding(11)
                                .background(soft.surfaceSubtle)
                                .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))

                            HStack(spacing: 8) {
                                TextField("账号", text: $user)
                                    .textInputAutocapitalization(.never)
                                    .autocorrectionDisabled()
                                    .padding(11)
                                    .background(soft.surfaceSubtle)
                                    .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
                                    .frame(maxWidth: 120)

                                HStack(spacing: 4) {
                                    if showPass {
                                        TextField("密码", text: $pass)
                                            .textInputAutocapitalization(.never)
                                            .autocorrectionDisabled()
                                    } else {
                                        SecureField("密码", text: $pass)
                                    }
                                    Button {
                                        showPass.toggle()
                                    } label: {
                                        Image(systemName: showPass ? "eye.slash" : "eye")
                                            .foregroundColor(soft.textMuted)
                                    }
                                }
                                .padding(11)
                                .background(soft.surfaceSubtle)
                                .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
                            }

                            if showRemark {
                                TextField("配置备注（可选）", text: $name)
                                    .padding(11)
                                    .background(soft.surfaceSubtle)
                                    .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
                            } else {
                                HStack {
                                    Button("＋ 添加备注（可选）") { showRemark = true }
                                        .font(.system(size: 12, weight: .medium))
                                        .foregroundColor(soft.accent)
                                    Spacer()
                                    Text("支持 v4/v6/Tailscale/域名")
                                        .font(.system(size: 11))
                                        .foregroundColor(soft.textMuted)
                                }
                            }

                            if let err = vm.loginError, !err.isEmpty {
                                Text(err)
                                    .font(.system(size: 12, weight: .medium))
                                    .foregroundColor(soft.badFg)
                                    .frame(maxWidth: .infinity, alignment: .leading)
                            }

                            Button {
                                vm.connectWithCredentials(name: name, host: host, username: user, password: pass, preferred: preferred)
                            } label: {
                                HStack(spacing: 8) {
                                    if vm.connecting { ProgressView().tint(.white) }
                                    Text(vm.connecting ? "正在连接…" : "保存并登录")
                                        .font(.system(size: 15, weight: .bold))
                                }
                                .foregroundColor(.white)
                                .frame(maxWidth: .infinity)
                                .frame(height: 46)
                                .background(soft.accent)
                                .clipShape(RoundedRectangle(cornerRadius: 14, style: .continuous))
                            }
                            .disabled(vm.connecting)
                        }
                    }

                    if !vm.profiles.isEmpty {
                        VStack(alignment: .leading, spacing: 8) {
                            Text("已保存设备（点击秒切）")
                                .font(.system(size: 11.5, weight: .semibold))
                                .foregroundColor(soft.textSecondary)
                            ScrollView(.horizontal, showsIndicators: false) {
                                HStack(spacing: 8) {
                                    ForEach(vm.profiles) { p in
                                        HStack(spacing: 6) {
                                            Button {
                                                vm.switchProfile(p)
                                            } label: {
                                                HStack(spacing: 6) {
                                                    Text(p.name.isEmpty ? p.host : p.name)
                                                        .font(.system(size: 12.5, weight: .semibold))
                                                        .foregroundColor(soft.textPrimary)
                                                    if !p.family.isEmpty {
                                                        TonePill(text: p.family.uppercased(), tone: "indigo")
                                                    }
                                                }
                                            }
                                            Button {
                                                vm.deleteProfile(p.id)
                                            } label: {
                                                Image(systemName: "xmark")
                                                    .font(.system(size: 10, weight: .bold))
                                                    .foregroundColor(soft.textMuted)
                                            }
                                        }
                                        .padding(.horizontal, 12)
                                        .padding(.vertical, 8)
                                        .background(soft.card)
                                        .clipShape(RoundedRectangle(cornerRadius: 14, style: .continuous))
                                        .overlay(RoundedRectangle(cornerRadius: 14, style: .continuous).stroke(soft.cardBorder, lineWidth: 1))
                                    }
                                }
                            }
                        }
                    }

                    Text("iOS Keychain 本机加密存储")
                        .font(.system(size: 11))
                        .foregroundColor(soft.textMuted)
                }
                .padding(.horizontal, 18)
                .padding(.vertical, 28)
            }
        }
        .onAppear {
            if let active = vm.activeProfile {
                name = active.name
                host = active.host
                user = active.username
                pass = active.password
                preferred = active.family
                showRemark = !active.name.isEmpty
            }
        }
    }
}
