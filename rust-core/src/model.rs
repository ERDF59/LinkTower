use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeviceFamily {
    Zlt,
    Air6,
    FiberHome,
}

impl DeviceFamily {
    pub fn as_str(&self) -> &'static str {
        match self {
            DeviceFamily::Zlt => "zlt",
            DeviceFamily::Air6 => "air6",
            DeviceFamily::FiberHome => "fiberhome",
        }
    }

    pub fn display_label(&self) -> &'static str {
        match self {
            DeviceFamily::Zlt => "ZLT X300 GT",
            DeviceFamily::Air6 => "SoftBank Air6",
            DeviceFamily::FiberHome => "FiberHome CPE",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CarrierInfo {
    pub role: String,       // "PCC", "SCC1", "SCC2"...
    pub rat: String,        // "nr" | "lte"
    pub band: String,       // "N41", "N79", "B3"
    pub dl_mhz: Option<f64>,
    pub ul_mhz: Option<f64>,
    pub arfcn: String,
    pub pci: String,
    pub rsrp: Option<f64>,
    pub rsrq: Option<f64>,
    pub sinr: Option<f64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CellInfo {
    pub rat: String,        // "nr" | "lte"
    pub band: String,       // "N41", "B3"
    pub band_note: String,  // "同频" / "异频" / ""
    pub pci: String,
    pub arfcn: String,
    pub rsrp: Option<f64>,
    pub rsrq: Option<f64>,
    pub sinr: Option<f64>,
    pub is_serving: bool,
    pub is_carrier: bool,
    pub bar_pct: u8,
    pub tone: String,       // "good" | "indigo" | "warn" | "bad"
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RfTelemetry {
    pub rsrp: Option<f64>,
    pub rsrq: Option<f64>,
    pub sinr: Option<f64>,
    pub rssi: Option<f64>,
    pub score: Option<f64>,
    pub grade_text: String,
    pub grade_tone: String,
    pub rank: String,
    pub cqi: String,
    pub dl_mcs: String,
    pub ul_mcs: String,
    pub max_dl_qam: String,
    pub max_ul_qam: String,
    pub bler: String,
    pub gnb_id: String,
    pub cell_id: String,
    pub tac: String,
    pub cgi: String,
    pub ca_summary: String,
    pub band_tag: String,
    pub rat_mode: String,
    pub raw_mode: String,
    #[serde(default)]
    pub tx_power_pusch: String,
    #[serde(default)]
    pub tx_power_pucch: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrafficInfo {
    pub month_total_gb: Option<f64>,
    pub month_dl_gb: Option<f64>,
    pub month_ul_gb: Option<f64>,
    pub today_gb: Option<f64>,
    pub down_kbps: f64,
    pub up_kbps: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeedSnapshot {
    pub down_kbps: f64,
    pub up_kbps: f64,
    pub down_mbps: f64,
    pub up_mbps: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub cpu_pct: Option<f64>,
    pub ram_pct: Option<f64>,
    pub ram_used_kb: u64,
    pub ram_total_kb: u64,
    pub flash_pct: Option<u8>,
    pub temp_c: Option<f64>,
    pub uptime_sec: u64,
    pub uptime_text: String,
    pub online_duration: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceIdentity {
    pub vendor: String,
    pub model: String,
    pub fw_version: String,
    pub hw_version: String,
    pub build_date: String,
    pub imei: String,
    pub imsi: String,
    pub iccid: String,
    pub sn: String,
    pub mac: String,
    pub phone: String,
    pub operator: String,
    pub plmn: String,
    pub apn: String,
    pub sim_slot: String,
    pub sim_status: String,
    pub wan_ip: String,
    pub wan_ipv6: String,
    pub lan_ip: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceSnapshot {
    pub family: String,
    pub online: bool,
    pub identity: DeviceIdentity,
    pub rf: RfTelemetry,
    pub traffic: TrafficInfo,
    pub system: SystemInfo,
    pub carriers: Vec<CarrierInfo>,
    pub neighbors: Vec<CellInfo>,
    pub client_count: usize,
    pub ssids: Vec<String>,
    pub sms_unread: usize,
    pub updated_at_ms: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WifiBandInfo {
    pub band: String,       // "2.4G" | "5G" | "6G"
    pub key: String,        // "24g" | "5g" | "6g"
    pub enabled: bool,
    pub hidden: bool,
    pub ssid: String,
    pub auth_type: String,
    pub channel: String,
    pub isolate: bool,
    pub same_ssid: bool,
    pub can_set_password: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientDevice {
    pub name: String,
    pub mac: String,
    pub ipv4: String,
    pub ipv6: String,
    pub link: String,       // "6G Wi-Fi" | "5G Wi-Fi" | "2.4G Wi-Fi" | "有线"
    pub band_key: String,   // "6g" | "5g" | "24g" | "eth"
    pub ssid: String,
    pub rssi: String,
    pub tx_rate: String,
    pub rx_rate: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SmsMessage {
    pub id: String,
    pub raw_id: String,
    pub outgoing: bool,
    pub peer: String,
    pub time: String,
    pub body: String,
    pub unread: bool,
    pub otp_code: Option<String>,
    #[serde(default)]
    pub read_key: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SmsBoxData {
    pub inbox: Vec<SmsMessage>,
    pub sent: Vec<SmsMessage>,
    pub unread: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EsimProfile {
    pub profile_type: String, // "0"=test, "1"=seed, "2"=business
    pub iccid: String,
    pub apn: String,
    pub active: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EsimState {
    pub card_type: String,    // "0"=physical, "1"=eSIM
    pub card_mode: String,    // "0"=SIM+eSIM, "1"=Dual SIM
    pub auto_switch: bool,
    pub status: String,       // "0"=empty, "1"=active, "2"=inactive
    pub vendor: String,
    pub eid: String,
    pub iccid: String,
    pub esim_url: String,
    pub profiles: Vec<EsimProfile>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BandState {
    pub nr_supported: Vec<u16>,
    pub nr_selected: Vec<u16>,
    pub lte_supported: Vec<u16>,
    pub lte_selected: Vec<u16>,
    pub is_locked: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CellLockState {
    pub rat: String,
    pub locked: bool,
    pub pci: String,
    pub arfcn: String,
    pub band: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RatOption {
    pub value: String,
    pub label: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RadioControlState {
    pub rat_mode: String,
    pub rat_options: Vec<RatOption>,
    pub bands: BandState,
    pub cell_lock: CellLockState,
    pub antenna_mode: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestartSchedule {
    pub enabled: bool,
    pub mode: String, // "0"=timed, "1"=idle, "2"=periodic
    pub hour: String,
    pub minute: String,
    pub idle_start: String,
    pub idle_end: String,
    pub periodic_hours: String,
    pub week_days: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FotaState {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub auto_check: bool,
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkConfigState {
    // Mobile network (cmd 218)
    pub dial_mode: bool,
    pub flight_mode: bool,
    pub roaming_enable: bool,
    pub nr_ca: bool,
    pub lte_ca: bool,
    // APN / PDP (cmd 213)
    pub pdp_type: String,
    pub apn_nat: bool,
    pub apn_mtu: String,
    // LAN / DHCP / DNS (cmd 3)
    pub lan_ip: String,
    pub net_mask: String,
    pub dhcp_server: bool,
    pub main_dns: String,
    pub vice_dns: String,
    pub ip_begin: String,
    pub ip_end: String,
    pub expire_time: String,
    pub ipv6_mode: String,
    // IP Passthrough (cmd 251)
    pub ip_passthrough: bool,
    pub ip_pass_mode: String,
    pub ip_pass_mac: String,
    // UPnP / DMZ / Remote Web (cmd 333, 172, 334)
    pub upnp_enabled: bool,
    pub dmz_enabled: bool,
    pub dmz_ip: String,
    pub remote_http_port: String,
    pub remote_https_port: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Air6Task {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub cron: String,
    pub action: String,
    pub summary: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Air6BandRole {
    pub rat: u16,        // 128 = NR, 4 = LTE
    pub band: u16,
    pub mask: u8,        // bit0=P(1), bit1=S(2), 0..=3
    pub configured: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Air6CmodemState {
    pub cfun_mode: String,
    pub cfun_label: String,
    pub usb_supported: bool,
    pub usb_current: String,
    pub usb_mode: String,
    pub usb_reboot_required: bool,
    pub imei: String,
    pub failover_band_enabled: bool,
    pub failover_band_timeout: u32,
    pub failover_pci_enabled: bool,
    pub failover_pci_timeout: u32,
    pub scheduler_running: bool,
    pub tasks: Vec<Air6Task>,
    pub sms_storage_mode: String,
    pub sms_storage_used: u32,
    pub sms_storage_total: u32,
    pub sms_forward_enable: bool,
    pub sms_forward_number: String,
    pub sms_serverchan_enable: bool,
    pub sms_serverchan_sendkey: String,
    pub sms_email_enable: bool,
    pub sms_email_smtp_server: String,
    pub sms_email_smtp_port: u32,
    pub sms_email_smtp_security: String,
    pub sms_email_smtp_user: String,
    pub sms_email_smtp_password: String,
    pub sms_email_from: String,
    pub sms_email_to: String,
    pub sms_email_subject: String,
    pub sms_delete_rule: String,
    pub sms_cleanup_threshold: u32,
    pub sms_cleanup_keep: u32,
    pub multi_lock_cells: Vec<String>,
    #[serde(default)]
    pub ca_supported: bool,
    #[serde(default)]
    pub ca_lte_enabled: Option<bool>,
    #[serde(default)]
    pub ca_nr_enabled: Option<bool>,
    #[serde(default)]
    pub ca_dl_count: Option<u32>,
    #[serde(default)]
    pub ca_ul_count: Option<u32>,
    #[serde(default)]
    pub band_roles_supported: bool,
    #[serde(default)]
    pub band_roles: Vec<Air6BandRole>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectResult {
    pub ok: bool,
    pub handle: u64,
    pub family: String,
    pub label: String,
    pub error_code: Option<String>,
    pub message: String,
    pub snapshot: Option<DeviceSnapshot>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiEnvelope<T: Serialize> {
    pub ok: bool,
    pub error_code: Option<String>,
    pub message: String,
    pub data: Option<T>,
}

impl<T: Serialize> ApiEnvelope<T> {
    pub fn ok(data: T, message: impl Into<String>) -> Self {
        Self {
            ok: true,
            error_code: None,
            message: message.into(),
            data: Some(data),
        }
    }

    pub fn err(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            ok: false,
            error_code: Some(code.into()),
            message: message.into(),
            data: None,
        }
    }
}
