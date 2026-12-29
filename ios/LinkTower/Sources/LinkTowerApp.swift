import SwiftUI

@main
struct LinkTowerApp: App {
    @StateObject private var vm = LinkTowerViewModel()

    var body: some Scene {
        WindowGroup {
            RootView(vm: vm)
                .preferredColorScheme(
                    vm.themeMode == .dark ? .dark : (vm.themeMode == .light ? .light : nil)
                )
        }
    }
}

private struct RootView: View {
    @Environment(\.colorScheme) private var scheme
    @ObservedObject var vm: LinkTowerViewModel

    var body: some View {
        let soft = SoftPalette(isDark: scheme == .dark)
        ZStack(alignment: .bottom) {
            if vm.showLogin || (!vm.connected && vm.activeProfile == nil) {
                LoginView(vm: vm)
            } else {
                VStack(spacing: 0) {
                    LinkTowerTopBar(vm: vm)
                    TabView(selection: Binding(
                        get: { vm.activeTab },
                        set: { vm.selectTab($0) }
                    )) {
                        DashboardView(vm: vm)
                            .tabItem { Label(NavTab.dashboard.label, systemImage: NavTab.dashboard.systemImage) }
                            .tag(NavTab.dashboard)
                        RadioView(vm: vm)
                            .tabItem { Label(NavTab.radio.label, systemImage: NavTab.radio.systemImage) }
                            .tag(NavTab.radio)
                        ConnectView(vm: vm)
                            .tabItem { Label(NavTab.connect.label, systemImage: NavTab.connect.systemImage) }
                            .tag(NavTab.connect)
                        SmsView(vm: vm)
                            .tabItem { Label(NavTab.sms.label, systemImage: NavTab.sms.systemImage) }
                            .badge(vm.smsBox.unread > 0 ? vm.smsBox.unread : 0)
                            .tag(NavTab.sms)
                        DeviceView(vm: vm)
                            .tabItem { Label(NavTab.device.label, systemImage: NavTab.device.systemImage) }
                            .tag(NavTab.device)
                    }
                    .tint(soft.accent)
                }
                .background(soft.canvas.ignoresSafeArea())
            }

            if let msg = vm.toast {
                Text(msg)
                    .font(.system(size: 13, weight: .semibold))
                    .foregroundColor(.white)
                    .padding(.horizontal, 16)
                    .padding(.vertical, 10)
                    .background(Color.black.opacity(0.84))
                    .clipShape(Capsule())
                    .padding(.bottom, 64)
                    .transition(.opacity)
            }
        }
        .animation(.easeInOut(duration: 0.2), value: vm.toast)
    }
}
