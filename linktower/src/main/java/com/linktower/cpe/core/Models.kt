package com.linktower.cpe.core

enum class ThemeMode(val key: String, val label: String) {
    SYSTEM("system", "跟随系统"),
    LIGHT("light", "浅色"),
    DARK("dark", "深色");

    companion object {
        fun fromKey(key: String?): ThemeMode = entries.firstOrNull { it.key == key } ?: SYSTEM
    }
}

data class RouterProfile(
    val id: String,
    val name: String,
    val host: String,
    val username: String,
    val password: String,
    val family: String = "",
)

data class QuotaConfig(
    val limitGb: Double = 0.0,
    val warnPct: Int = 80,
)

data class CarrierInfo(
    val role: String,
    val rat: String,
    val band: String,
    val dlMhz: Double?,
    val arfcn: String,
    val pci: String,
    val rsrp: Double?,
    val rsrq: Double?,
    val sinr: Double?,
)

data class CellInfo(
    val rat: String,
    val band: String,
    val bandNote: String,
    val pci: String,
    val arfcn: String,
    val rsrp: Double?,
    val rsrq: Double?,
    val sinr: Double?,
    val barPct: Int,
    val tone: String,
)

data class RfTelemetry(
    val rsrp: Double? = null,
    val rsrq: Double? = null,
    val sinr: Double? = null,
    val rssi: Double? = null,
    val score: Double? = null,
    val gradeText: String = "等待数据",
    val gradeTone: String = "indigo",
    val rank: String = "",
    val cqi: String = "",
    val dlMcs: String = "",
    val ulMcs: String = "",
    val maxDlQam: String = "",
    val maxUlQam: String = "",
    val bler: String = "",
    val gnbId: String = "",
    val cellId: String = "",
    val tac: String = "",
    val cgi: String = "",
    val caSummary: String = "--",
    val bandTag: String = "--",
    val ratMode: String = "--",
    val rawMode: String = "--",
    val txPowerPusch: String = "",
    val txPowerPucch: String = "",
)

data class TrafficInfo(
    val monthTotalGb: Double? = null,
    val monthDlGb: Double? = null,
    val monthUlGb: Double? = null,
    val todayGb: Double? = null,
    val downKbps: Double = 0.0,
    val upKbps: Double = 0.0,
)

data class SpeedSnapshot(
    val downKbps: Double = 0.0,
    val upKbps: Double = 0.0,
    val downMbps: Double = 0.0,
    val upMbps: Double = 0.0,
)

data class SystemInfo(
    val cpuPct: Double? = null,
    val ramPct: Double? = null,
    val ramUsedKb: Long = 0,
    val ramTotalKb: Long = 0,
    val flashPct: Int? = null,
    val tempC: Double? = null,
    val uptimeSec: Long = 0,
    val uptimeText: String = "--",
    val onlineDuration: String = "",
)

data class DeviceIdentity(
    val vendor: String = "",
    val model: String = "CPE",
    val fwVersion: String = "--",
    val hwVersion: String = "--",
    val buildDate: String = "",
    val imei: String = "",
    val imsi: String = "",
    val iccid: String = "",
    val sn: String = "",
    val mac: String = "",
    val phone: String = "",
    val operator: String = "--",
    val plmn: String = "",
    val apn: String = "",
    val simSlot: String = "",
    val simStatus: String = "",
    val wanIp: String = "",
    val wanIpv6: String = "",
    val lanIp: String = "",
)

data class DeviceSnapshot(
    val family: String = "",
    val online: Boolean = false,
    val identity: DeviceIdentity = DeviceIdentity(),
    val rf: RfTelemetry = RfTelemetry(),
    val traffic: TrafficInfo = TrafficInfo(),
    val system: SystemInfo = SystemInfo(),
    val carriers: List<CarrierInfo> = emptyList(),
    val neighbors: List<CellInfo> = emptyList(),
    val clientCount: Int = 0,
    val ssids: List<String> = emptyList(),
    val smsUnread: Int = 0,
    val updatedAtMs: Long = 0,
)

data class WifiBandInfo(
    val band: String,
    val key: String,
    val enabled: Boolean,
    val hidden: Boolean,
    val ssid: String,
    val authType: String,
    val channel: String,
)

data class ClientDevice(
    val name: String,
    val mac: String,
    val ipv4: String,
    val ipv6: String,
    val link: String,
    val bandKey: String,
    val ssid: String,
    val rssi: String,
    val txRate: String,
    val rxRate: String,
)

data class SmsMessage(
    val id: String,
    val rawId: String,
    val outgoing: Boolean,
    val peer: String,
    val time: String,
    val body: String,
    val unread: Boolean,
    val otpCode: String?,
    val readKey: String = "",
)

data class SmsBoxData(
    val inbox: List<SmsMessage> = emptyList(),
    val sent: List<SmsMessage> = emptyList(),
    val unread: Int = 0,
)

data class EsimProfile(
    val profileType: String,
    val iccid: String,
    val apn: String,
    val active: Boolean,
)

data class EsimState(
    val cardType: String = "0",
    val cardMode: String = "0",
    val autoSwitch: Boolean = false,
    val status: String = "0",
    val vendor: String = "",
    val eid: String = "",
    val iccid: String = "",
    val esimUrl: String = "",
    val profiles: List<EsimProfile> = emptyList(),
)

data class RatOption(val value: String, val label: String)

data class BandState(
    val nrSupported: List<Int> = listOf(1, 3, 5, 8, 28, 41, 77, 78, 79),
    val nrSelected: List<Int> = emptyList(),
    val lteSupported: List<Int> = listOf(1, 3, 5, 8, 38, 39, 40, 41),
    val lteSelected: List<Int> = emptyList(),
    val isLocked: Boolean = false,
)

data class CellLockState(
    val rat: String = "nr",
    val locked: Boolean = false,
    val pci: String = "",
    val arfcn: String = "",
    val band: String = "",
)

data class RadioControlState(
    val ratMode: String = "",
    val ratOptions: List<RatOption> = emptyList(),
    val bands: BandState = BandState(),
    val cellLock: CellLockState = CellLockState(),
    val antennaMode: String = "0",
)

data class RestartSchedule(
    val enabled: Boolean = false,
    val mode: String = "0",
    val hour: String = "04",
    val minute: String = "00",
    val idleStart: String = "02:00",
    val idleEnd: String = "05:00",
    val periodicHours: String = "72",
    val weekDays: List<String> = listOf("3"),
)

data class FotaState(
    val currentVersion: String = "--",
    val latestVersion: String = "--",
    val hasUpdate: Boolean = false,
    val autoCheck: Boolean = false,
    val message: String = "",
)

data class NetworkConfigState(
    val dialMode: Boolean = true,
    val flightMode: Boolean = false,
    val roamingEnable: Boolean = true,
    val nrCa: Boolean = true,
    val lteCa: Boolean = true,
    val pdpType: String = "IPV4V6",
    val apnNat: Boolean = true,
    val apnMtu: String = "1500",
    val lanIp: String = "192.168.0.1",
    val netMask: String = "255.255.255.0",
    val dhcpServer: Boolean = true,
    val mainDns: String = "",
    val viceDns: String = "",
    val ipBegin: String = "",
    val ipEnd: String = "",
    val expireTime: String = "24h",
    val ipv6Mode: String = "0",
    val ipPassthrough: Boolean = false,
    val ipPassMode: String = "0",
    val ipPassMac: String = "",
    val upnpEnabled: Boolean = false,
    val dmzEnabled: Boolean = false,
    val dmzIp: String = "",
    val remoteHttpPort: String = "80",
    val remoteHttpsPort: String = "443",
)

data class Air6Task(
    val id: String = "",
    val name: String = "",
    val enabled: Boolean = false,
    val cron: String = "",
    val action: String = "",
    val summary: String = "",
)

data class Air6BandRole(
    val rat: Int = 128,   // 128 = NR, 4 = LTE
    val band: Int = 0,
    val mask: Int = 3,    // bit0=P(1), bit1=S(2)
    val configured: Boolean = false,
)

data class Air6RfPowerPref(
    val rat: String = "nr",
    val power: Int = 26,
    val enabled: Boolean = false,
)

data class Air6CmodemState(
    val cfunMode: String = "",
    val cfunLabel: String = "",
    val usbSupported: Boolean = false,
    val usbCurrent: String = "",
    val usbMode: String = "",
    val usbRebootRequired: Boolean = false,
    val imei: String = "",
    val failoverBandEnabled: Boolean = false,
    val failoverBandTimeout: Int = 90,
    val failoverPciEnabled: Boolean = false,
    val failoverPciTimeout: Int = 90,
    val schedulerRunning: Boolean = false,
    val tasks: List<Air6Task> = emptyList(),
    val smsStorageMode: String = "ME",
    val smsStorageUsed: Int = 0,
    val smsStorageTotal: Int = 0,
    val smsForwardEnable: Boolean = false,
    val smsForwardNumber: String = "",
    val smsServerchanEnable: Boolean = false,
    val smsServerchanSendkey: String = "",
    val smsEmailEnable: Boolean = false,
    val smsEmailSmtpServer: String = "",
    val smsEmailSmtpPort: Int = 587,
    val smsEmailSmtpSecurity: String = "starttls",
    val smsEmailSmtpUser: String = "",
    val smsEmailSmtpPassword: String = "",
    val smsEmailFrom: String = "",
    val smsEmailTo: String = "",
    val smsEmailSubject: String = "CModem SMS",
    val smsDeleteRule: String = "none",
    val smsCleanupThreshold: Int = 90,
    val smsCleanupKeep: Int = 20,
    val multiLockCells: List<String> = emptyList(),
    val caSupported: Boolean = false,
    val caLteEnabled: Boolean? = null,
    val caNrEnabled: Boolean? = null,
    val caDlCount: Int? = null,
    val caUlCount: Int? = null,
)

data class ConnectResult(
    val ok: Boolean,
    val handle: Long,
    val family: String,
    val label: String,
    val errorCode: String?,
    val message: String,
    val snapshot: DeviceSnapshot?,
)

data class ActionResult<T>(
    val ok: Boolean,
    val errorCode: String?,
    val message: String,
    val data: T?,
)
