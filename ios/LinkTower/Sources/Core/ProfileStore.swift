import Foundation
import Security

final class ProfileStore {
    private let defaults = UserDefaults.standard
    private let service = "com.linktower.cpe.profiles"
    private let account = "profiles_json_v1"

    func loadProfiles() -> [RouterProfile] {
        let query: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
            kSecReturnData as String: true,
            kSecMatchLimit as String: kSecMatchLimitOne,
        ]
        var result: AnyObject?
        guard SecItemCopyMatching(query as CFDictionary, &result) == errSecSuccess,
              let data = result as? Data,
              let list = try? JSONDecoder().decode([RouterProfile].self, from: data) else {
            return []
        }
        return list
    }

    func saveProfiles(_ profiles: [RouterProfile], activeId: String?) {
        if let data = try? JSONEncoder().encode(profiles) {
            let query: [String: Any] = [
                kSecClass as String: kSecClassGenericPassword,
                kSecAttrService as String: service,
                kSecAttrAccount as String: account,
            ]
            SecItemDelete(query as CFDictionary)
            var attrs = query
            attrs[kSecValueData as String] = data
            attrs[kSecAttrAccessible as String] = kSecAttrAccessibleWhenUnlockedThisDeviceOnly
            SecItemAdd(attrs as CFDictionary, nil)
        }
        defaults.set(activeId, forKey: "active_profile_id")
    }

    func activeProfileId() -> String? {
        defaults.string(forKey: "active_profile_id")
    }

    var themeMode: ThemeMode {
        get { ThemeMode(rawValue: defaults.string(forKey: "theme_mode") ?? "system") ?? .system }
        set { defaults.set(newValue.rawValue, forKey: "theme_mode") }
    }

    var refreshSeconds: Int {
        get { defaults.object(forKey: "refresh_sec") as? Int ?? 5 }
        set { defaults.set(newValue, forKey: "refresh_sec") }
    }

    func loadQuota() -> QuotaConfig {
        let gb = defaults.double(forKey: "quota_gb")
        let warn = defaults.object(forKey: "quota_warn") as? Int ?? 80
        return QuotaConfig(limitGb: gb, warnPct: max(1, min(100, warn)))
    }

    func saveQuota(_ cfg: QuotaConfig) {
        defaults.set(cfg.limitGb, forKey: "quota_gb")
        defaults.set(max(1, min(100, cfg.warnPct)), forKey: "quota_warn")
    }

    func loadAir6RfPower(profileId: String) -> Air6RfPowerPref {
        guard !profileId.isEmpty,
              let data = defaults.data(forKey: "air6_rf_\(profileId)"),
              let pref = try? JSONDecoder().decode(Air6RfPowerPref.self, from: data) else {
            return Air6RfPowerPref()
        }
        return pref
    }

    func saveAir6RfPower(profileId: String, pref: Air6RfPowerPref) {
        guard !profileId.isEmpty,
              let data = try? JSONEncoder().encode(pref) else { return }
        defaults.set(data, forKey: "air6_rf_\(profileId)")
    }
}
