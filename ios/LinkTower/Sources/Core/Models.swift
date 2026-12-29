import Foundation

enum ThemeMode: String, CaseIterable, Codable {
    case system
    case light
    case dark

    var label: String {
        switch self {
        case .system: return "跟随系统"
        case .light: return "浅色"
        case .dark: return "深色"
        }
    }
}

enum NavTab: String, CaseIterable, Identifiable {
    case dashboard
    case radio
    case connect
    case sms
    case device

    var id: String { rawValue }
    var label: String {
        switch self {
        case .dashboard: return "看板"
        case .radio: return "射频"
        case .connect: return "连接"
        case .sms: return "短信"
        case .device: return "设备"
        }
    }

    var systemImage: String {
        switch self {
        case .dashboard: return "square.grid.2x2.fill"
        case .radio: return "antenna.radiowaves.left.and.right"
        case .connect: return "wifi.router.fill"
        case .sms: return "message.fill"
        case .device: return "slider.horizontal.3"
        }
    }
}

struct RouterProfile: Identifiable, Codable, Equatable {
    var id: String
    var name: String
    var host: String
    var username: String
    var password: String
    var family: String = ""
}

struct QuotaConfig: Codable, Equatable {
    var limitGb: Double = 0.0
    var warnPct: Int = 80
}

struct CarrierInfo: Identifiable, Codable, Equatable {
    var id: String { "\(role)-\(rat)-\(band)-\(pci)-\(arfcn)" }
    var role: String = ""
    var rat: String = ""
    var band: String = ""
    var dlMhz: Double? = nil
    var ulMhz: Double? = nil
    var arfcn: String = ""
    var pci: String = ""
    var rsrp: Double? = nil
    var rsrq: Double? = nil
    var sinr: Double? = nil
}

struct CellInfo: Identifiable, Codable, Equatable {
    var id: String { "\(rat)-\(band)-\(pci)-\(arfcn)" }
    var rat: String = ""
    var band: String = ""
    var bandNote: String = ""
    var pci: String = ""
    var arfcn: String = ""
    var rsrp: Double? = nil
    var rsrq: Double? = nil
    var sinr: Double? = nil
    var barPct: Int = 4
    var tone: String = "indigo"
}

struct RfTelemetry: Codable, Equatable {
    var rsrp: Double? = nil
    var rsrq: Double? = nil
    var sinr: Double? = nil
    var rssi: Double? = nil
    var score: Double? = nil
    var gradeText: String = "等待数据"
    var gradeTone: String = "indigo"
    var rank: String = ""
    var cqi: String = ""
    var dlMcs: String = ""
    var ulMcs: String = ""
    var maxDlQam: String = ""
    var maxUlQam: String = ""
    var bler: String = ""
    var gnbId: String = ""
    var cellId: String = ""
    var tac: String = ""
    var cgi: String = ""
    var caSummary: String = "--"
    var bandTag: String = "--"
    var ratMode: String = "--"
    var rawMode: String = "--"
    var txPowerPusch: String = ""
    var txPowerPucch: String = ""
}

struct TrafficInfo: Codable, Equatable {
    var monthTotalGb: Double? = nil
    var monthDlGb: Double? = nil
    var monthUlGb: Double? = nil
    var todayGb: Double? = nil
    var downKbps: Double = 0.0
    var upKbps: Double = 0.0
}

struct SpeedSnapshot: Codable, Equatable {
    var downKbps: Double = 0.0
    var upKbps: Double = 0.0
    var downMbps: Double = 0.0
    var upMbps: Double = 0.0
}

struct SystemInfo: Codable, Equatable {
    var cpuPct: Double? = nil
    var ramPct: Double? = nil
    var ramUsedKb: UInt64 = 0
    var ramTotalKb: UInt64 = 0
    var flashPct: Int? = nil
    var tempC: Double? = nil
    var uptimeSec: UInt64 = 0
    var uptimeText: String = "--"
    var onlineDuration: String = ""
}

struct DeviceIdentity: Codable, Equatable {
    var vendor: String = ""
    var model: String = "CPE"
    var fwVersion: String = "--"
    var hwVersion: String = "--"
    var buildDate: String = ""
    var imei: String = ""
    var imsi: String = ""
    var iccid: String = ""
    var sn: String = ""
    var mac: String = ""
    var phone: String = ""
    var operatorName: String = "--"
    var plmn: String = ""
    var apn: String = ""
    var simSlot: String = ""
    var simStatus: String = ""
    var wanIp: String = ""
    var wanIpv6: String = ""
    var lanIp: String = ""

    enum CodingKeys: String, CodingKey {
        case vendor, model, fwVersion, hwVersion, buildDate
        case imei, imsi, iccid, sn, mac, phone
        case operatorName = "operator"
        case plmn, apn, simSlot, simStatus, wanIp, wanIpv6, lanIp
    }
}

struct DeviceSnapshot: Codable, Equatable {
    var family: String = ""
    var online: Bool = false
    var identity: DeviceIdentity = DeviceIdentity()
    var rf: RfTelemetry = RfTelemetry()
    var traffic: TrafficInfo = TrafficInfo()
    var system: SystemInfo = SystemInfo()
    var carriers: [CarrierInfo] = []
    var neighbors: [CellInfo] = []
    var clientCount: Int = 0
    var ssids: [String] = []
    var smsUnread: Int = 0
    var updatedAtMs: UInt64 = 0
}

struct WifiBandInfo: Identifiable, Codable, Equatable {
    var id: String { key }
    var band: String = ""
    var key: String = ""
    var enabled: Bool = false
    var hidden: Bool = false
    var ssid: String = ""
    var authType: String = ""
    var channel: String = ""
}

struct ClientDevice: Identifiable, Codable, Equatable {
    var id: String { "\(mac)-\(ipv4)-\(name)" }
    var name: String = "未命名设备"
    var mac: String = ""
    var ipv4: String = ""
    var ipv6: String = ""
    var link: String = ""
    var bandKey: String = ""
    var ssid: String = ""
    var rssi: String = ""
    var txRate: String = ""
    var rxRate: String = ""
}

struct SmsMessage: Identifiable, Codable, Equatable {
    var id: String = ""
    var rawId: String = ""
    var outgoing: Bool = false
    var peer: String = ""
    var time: String = ""
    var body: String = ""
    var unread: Bool = false
    var otpCode: String? = nil
    var readKey: String = ""
}

struct SmsBoxData: Codable, Equatable {
    var inbox: [SmsMessage] = []
    var sent: [SmsMessage] = []
    var unread: Int = 0
}

struct EsimProfile: Identifiable, Codable, Equatable {
    var id: String { iccid }
    var profileType: String = ""
    var iccid: String = ""
    var apn: String = ""
    var active: Bool = false
}

struct EsimState: Codable, Equatable {
    var cardType: String = "0"
    var cardMode: String = "0"
    var autoSwitch: Bool = false
    var status: String = "0"
    var vendor: String = ""
    var eid: String = ""
    var iccid: String = ""
    var esimUrl: String = ""
    var profiles: [EsimProfile] = []
}

struct RatOption: Identifiable, Codable, Equatable {
    var id: String { value }
    var value: String = ""
    var label: String = ""
}

struct BandState: Codable, Equatable {
    var nrSupported: [Int] = [1, 3, 5, 8, 28, 41, 77, 78, 79]
    var nrSelected: [Int] = []
    var lteSupported: [Int] = [1, 3, 5, 8, 38, 39, 40, 41]
    var lteSelected: [Int] = []
    var isLocked: Bool = false
}

struct CellLockState: Codable, Equatable {
    var rat: String = "nr"
    var locked: Bool = false
    var pci: String = ""
    var arfcn: String = ""
    var band: String = ""
}

struct RadioControlState: Codable, Equatable {
    var ratMode: String = ""
    var ratOptions: [RatOption] = []
    var bands: BandState = BandState()
    var cellLock: CellLockState = CellLockState()
    var antennaMode: String = "0"
}

struct FotaState: Codable, Equatable {
    var currentVersion: String = "--"
    var latestVersion: String = "--"
    var hasUpdate: Bool = false
    var autoCheck: Bool = false
    var message: String = ""
}

struct NetworkConfigState: Codable, Equatable {
    var dialMode: Bool = true
    var flightMode: Bool = false
    var roamingEnable: Bool = true
    var nrCa: Bool = true
    var lteCa: Bool = true
    var pdpType: String = "IPV4V6"
    var apnNat: Bool = true
    var apnMtu: String = "1500"
    var lanIp: String = "192.168.0.1"
    var netMask: String = "255.255.255.0"
    var dhcpServer: Bool = true
    var mainDns: String = ""
    var viceDns: String = ""
    var ipBegin: String = ""
    var ipEnd: String = ""
    var expireTime: String = "24h"
    var ipv6Mode: String = "0"
    var ipPassthrough: Bool = false
    var ipPassMode: String = "0"
    var ipPassMac: String = ""
    var upnpEnabled: Bool = false
    var dmzEnabled: Bool = false
    var dmzIp: String = ""
    var remoteHttpPort: String = "80"
    var remoteHttpsPort: String = "443"
}

struct Air6Task: Identifiable, Codable, Equatable {
    var id: String = ""
    var name: String = ""
    var enabled: Bool = false
    var cron: String = ""
    var action: String = ""
    var summary: String = ""
}

struct Air6BandRole: Identifiable, Codable, Equatable {
    var id: String { "\(rat)-\(band)" }
    var rat: Int = 128
    var band: Int = 0
    var mask: Int = 3
    var configured: Bool = false
}

struct Air6BandRolesResponse: Codable, Equatable {
    var supported: Bool = false
    var bands: [Air6BandRole] = []
}

struct Air6RfPowerPref: Codable, Equatable {
    var rat: String = "nr"
    var power: Int = 26
    var enabled: Bool = false
}

struct Air6CmodemState: Codable, Equatable {
    var cfunMode: String = ""
    var cfunLabel: String = ""
    var usbSupported: Bool = false
    var usbCurrent: String = ""
    var usbMode: String = ""
    var usbRebootRequired: Bool = false
    var imei: String = ""
    var failoverBandEnabled: Bool = false
    var failoverBandTimeout: Int = 90
    var failoverPciEnabled: Bool = false
    var failoverPciTimeout: Int = 90
    var schedulerRunning: Bool = false
    var tasks: [Air6Task] = []
    var smsStorageMode: String = "ME"
    var smsStorageUsed: Int = 0
    var smsStorageTotal: Int = 0
    var smsForwardEnable: Bool = false
    var smsForwardNumber: String = ""
    var smsServerchanEnable: Bool = false
    var smsServerchanSendkey: String = ""
    var smsEmailEnable: Bool = false
    var smsEmailSmtpServer: String = ""
    var smsEmailSmtpPort: Int = 587
    var smsEmailSmtpSecurity: String = "starttls"
    var smsEmailSmtpUser: String = ""
    var smsEmailSmtpPassword: String = ""
    var smsEmailFrom: String = ""
    var smsEmailTo: String = ""
    var smsEmailSubject: String = "CModem SMS"
    var smsDeleteRule: String = "none"
    var smsCleanupThreshold: Int = 90
    var smsCleanupKeep: Int = 20
    var multiLockCells: [String] = []
    var caSupported: Bool = false
    var caLteEnabled: Bool? = nil
    var caNrEnabled: Bool? = nil
    var caDlCount: Int? = nil
    var caUlCount: Int? = nil
}

struct ConnectResult: Codable {
    var ok: Bool
    var handle: UInt64
    var family: String
    var label: String
    var errorCode: String?
    var message: String
    var snapshot: DeviceSnapshot?
}

struct ApiEnvelope<T: Codable>: Codable {
    var ok: Bool
    var errorCode: String?
    var message: String
    var data: T?
}

struct EmptyData: Codable {}
