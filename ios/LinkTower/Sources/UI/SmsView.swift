import SwiftUI
import UIKit

struct SmsView: View {
    @Environment(\.colorScheme) private var scheme
    @ObservedObject var vm: LinkTowerViewModel
    @State private var showSent = false
    @State private var query = ""
    @State private var showCompose = false
    @State private var composeTo = ""
    @State private var composeBody = ""
    @State private var showAir6SmsCfg = false

    var body: some View {
        let soft = SoftPalette(isDark: scheme == .dark)
        let source = showSent ? vm.smsBox.sent : vm.smsBox.inbox
        let filtered = query.trimmingCharacters(in: .whitespaces).isEmpty ? source : source.filter {
            $0.peer.localizedCaseInsensitiveContains(query) || $0.body.localizedCaseInsensitiveContains(query)
        }

        VStack(spacing: 8) {
            HStack {
                Text("短信中心").font(.system(size: 19, weight: .heavy)).foregroundColor(soft.textPrimary)
                if vm.smsBox.unread > 0 {
                    TonePill(text: "\(vm.smsBox.unread) 未读", tone: "bad")
                    Button("全部已读") { vm.markSmsRead(vm.smsBox.inbox.filter(\.unread)) }
                        .font(.system(size: 11, weight: .bold))
                        .foregroundColor(soft.accent)
                }
                Spacer()
                if vm.snapshot.family == "air6" {
                    Button("转发与存储") { showAir6SmsCfg = true }
                        .font(.system(size: 11.5, weight: .bold))
                        .foregroundColor(soft.accent)
                }
                Button {
                    composeTo = ""
                    composeBody = ""
                    showCompose = true
                } label: {
                    Image(systemName: "plus.circle.fill")
                        .font(.system(size: 24))
                        .foregroundColor(soft.accent)
                }
            }
            .padding(.horizontal, 12)

            Picker("信箱", selection: $showSent) {
                Text("收件箱 (\(vm.smsBox.inbox.count))").tag(false)
                Text("已发送 (\(vm.smsBox.sent.count))").tag(true)
            }
            .pickerStyle(.segmented)
            .padding(.horizontal, 12)

            TextField("搜索号码或短信内容", text: $query)
                .padding(10)
                .background(soft.card)
                .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
                .padding(.horizontal, 12)

            ScrollView {
                LazyVStack(spacing: 8) {
                    ForEach(filtered) { msg in
                        BentoCard(padding: 12) {
                            VStack(alignment: .leading, spacing: 5) {
                                HStack {
                                    if msg.unread { Circle().fill(soft.accent).frame(width: 7, height: 7) }
                                    Text(msg.peer).font(.system(size: 13.5, weight: .bold)).foregroundColor(soft.textPrimary)
                                    Spacer()
                                    Text(msg.time).font(.system(size: 10.5)).foregroundColor(soft.textMuted)
                                    if vm.snapshot.family != "fiberhome" {
                                        Button {
                                            vm.deleteSms(rawId: msg.rawId, outgoing: msg.outgoing)
                                        } label: {
                                            Image(systemName: "trash").font(.system(size: 12)).foregroundColor(soft.textMuted)
                                        }
                                    }
                                }
                                Text(msg.body)
                                    .font(.system(size: 13))
                                    .foregroundColor(soft.textSecondary)
                                HStack {
                                    if let code = msg.otpCode {
                                        Button("复制验证码 \(code)") {
                                            UIPasteboard.general.string = code
                                            vm.showToast("已复制验证码 \(code)")
                                        }
                                        .font(.system(size: 11.5, weight: .bold))
                                        .foregroundColor(soft.accent)
                                        .padding(.horizontal, 8)
                                        .padding(.vertical, 4)
                                        .background(soft.accentSoft)
                                        .clipShape(Capsule())
                                    }
                                    Spacer()
                                    Button("复制") {
                                        UIPasteboard.general.string = msg.body
                                        vm.showToast("已复制短信全文")
                                    }.font(.system(size: 11.5)).foregroundColor(soft.textMuted)
                                    Button("回复") {
                                        composeTo = msg.peer
                                        composeBody = ""
                                        showCompose = true
                                    }.font(.system(size: 11.5)).foregroundColor(soft.accent)
                                }
                            }
                        }
                        .onTapGesture {
                            if msg.unread { vm.markSmsRead([msg]) }
                        }
                    }
                }
                .padding(.horizontal, 12)
                .padding(.bottom, 20)
            }
        }
        .sheet(isPresented: $showCompose) {
            NavigationStack {
                Form {
                    TextField("接收号码", text: $composeTo).keyboardType(.phonePad)
                    TextEditor(text: $composeBody).frame(minHeight: 120)
                    Button("发送") {
                        vm.sendSms(to: composeTo, body: composeBody)
                        showCompose = false
                    }
                    .disabled(composeTo.isEmpty || composeBody.isEmpty)
                }
                .navigationTitle("发送短信")
                .navigationBarTitleDisplayMode(.inline)
            }
            .presentationDetents([.medium])
        }
        .sheet(isPresented: $showAir6SmsCfg) {
            Air6SmsConfigSheet(vm: vm)
        }
    }
}

private struct Air6SmsConfigSheet: View {
    @ObservedObject var vm: LinkTowerViewModel
    @State private var storage = "ME"
    @State private var draft = Air6CmodemState()

    var body: some View {
        NavigationStack {
            Form {
                Section("存储位置（已用 \(vm.air6Tools.smsStorageUsed) / \(vm.air6Tools.smsStorageTotal)）") {
                    Picker("位置", selection: $storage) {
                        Text("SIM").tag("SIM")
                        Text("ME").tag("ME")
                        Text("MT").tag("MT")
                    }.pickerStyle(.segmented)
                    Button("应用存储位置") { vm.setAir6SmsStorage(storage) }
                }
                Section("短信转发与推送") {
                    Toggle("转发到号码", isOn: $draft.smsForwardEnable)
                    if draft.smsForwardEnable { TextField("转发号码", text: $draft.smsForwardNumber) }
                    Toggle("Server 酱推送", isOn: $draft.smsServerchanEnable)
                    if draft.smsServerchanEnable { TextField("SendKey", text: $draft.smsServerchanSendkey) }
                    Toggle("邮箱 SMTP 推送", isOn: $draft.smsEmailEnable)
                    if draft.smsEmailEnable {
                        TextField("SMTP 服务器", text: $draft.smsEmailSmtpServer)
                        TextField("账号", text: $draft.smsEmailSmtpUser)
                        SecureField("密码", text: $draft.smsEmailSmtpPassword)
                        TextField("发件地址", text: $draft.smsEmailFrom)
                        TextField("收件地址", text: $draft.smsEmailTo)
                    }
                    Button("保存转发设置") { vm.saveAir6SmsForward(draft) }
                }
            }
            .navigationTitle("转发与存储")
            .navigationBarTitleDisplayMode(.inline)
            .onAppear {
                storage = vm.air6Tools.smsStorageMode
                draft = vm.air6Tools
            }
        }
        .presentationDetents([.large])
    }
}
