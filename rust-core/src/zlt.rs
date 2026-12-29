use serde_json::{json, Value};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::model::*;
use crate::session::DeviceEngine;
use crate::transport::{CoreError, HttpTransport};
use crate::util::*;

const CGI: &str = "/cgi-bin/http.cgi";
const JSON_CT: &str = "application/json;charset=UTF-8";

pub mod cmd {
    pub const INIT: &str = "9f2861ee-baf8-4038-bab6-774ad4e930b0";          // 1008
    pub const LOGIN_TOKEN: &str = "3830c61a-620d-47da-ae47-33d8401401c4";   // 232
    pub const LOGIN: &str = "d2aa9843-494b-4947-9621-a46ec652ecd9";         // 100
    pub const CSRF_TOKEN: &str = "f3b70f2f-8721-48c4-87ec-22d8c92dd3c9";    // 233
    pub const CONFIG: &str = "55f29f9b-20cd-4d72-ab20-63ba0b4d2a7a";        // 1003
    pub const LOOP: &str = "2ee26212-96cc-45d3-8f0d-808e4cde884a";          // 1005
    pub const DEVICE_INFO: &str = "ece6b6d4-61c7-4dad-af23-c8249c75c58c";   // 1001
    pub const STATUS: &str = "f3e328b1-c743-4aaf-be88-fdb5e32d7e51";        // 1009
    pub const NETWORK_INFO: &str = "89af35c9-b448-4fc7-a477-828a3e9467f8";  // 1002
    pub const ROUTER_INFO: &str = "7069e628-4d58-4922-b2ab-9227a0c69107";   // 133
    pub const CLIENTS: &str = "5332f5ee-5be9-4843-b85f-1b251aa5f4ff";       // 1000
    pub const DHCP_INFO: &str = "8a4ca75a-b6b0-4625-bb56-d33daee49582";     // 208
    pub const NETWORK_MODE: &str = "371dce21-2ba8-48e3-befe-79337182358f";  // 256
    pub const BANDS: &str = "829f5046-ffa1-4ed2-8a4c-4a4ac530d8c5";         // 161
    pub const CELL_LOCK: &str = "8fc99762-df1c-4f3d-880a-52d37ec11ec0";     // 160
    pub const CELL_SCAN: &str = "ecaf840e-cc98-4093-b147-6285658a59cc";
    pub const WIFI_24G: &str = "79e44d29-789a-47d5-ab6a-692f43841fc9";      // 2
    pub const WIFI_5G: &str = "bd9f2e03-1fc4-4b7c-bcda-8bfb6550aa88";       // 211
    pub const WIFI_6G: &str = "866ccfd3-db65-4dec-b5dc-fd754e66b7a9";       // 490
    pub const WIFI_STATUS: &str = "d4c25573-520b-49b4-af04-a7912ad3ad86";   // 417
    pub const SMS_SETTINGS: &str = "fcb360fb-2e3c-4928-ac85-4815580c468b";  // 16
    pub const SMS_LIST: &str = "ee71744e-50b4-4d2a-9c2d-0c4c7b968fc5";      // 12
    pub const SMS_SEND: &str = "807b5715-0d22-4ee5-a564-60fe4b823543";
    pub const SMS_DELETE: &str = "00ed1003-91d6-4877-aa38-22b1c99eaeca";
    pub const AT: &str = "9703a2dc-bd34-43b5-a15c-4491638e9e32";
    pub const REBOOT: &str = "7a9cfe11-78bb-43aa-8041-4bcb0b839565";
    pub const RESTART_SCHED: &str = "420ed72a-0f96-4fc0-8e03-4fbc6c4eda91"; // 263
    pub const ANTENNA: &str = "2e5cc5cf-78bc-46f0-a7ac-e300671a5043";       // 363
    pub const FOTA_SETTINGS: &str = "6ea6a7b8-5e24-494f-826a-14e01b4246a2"; // 480
    pub const FOTA_CHECK: &str = "e2e7ee8f-3f75-457a-8c18-bc2e726ffd04";
    pub const SIM_SWITCH: &str = "3f1aaa59-7e9c-4f8d-9c98-28466913cd45";
    pub const ESIM_INFO: &str = "9cd454ec-a605-4e11-b724-e07e84328287";
    pub const ESIM_LIST: &str = "c8eb7938-e4a3-4ffb-ae31-4ee8e59ddb10";
    pub const ESIM_URL: &str = "bb1f2aa6-807f-4386-84dc-196035a51e55";
    pub const ESIM_DOWNLOAD: &str = "fe0a9e09-b0ed-4ea5-8d95-21079b6ea308";
    pub const ESIM_RESET: &str = "0a6426c5-180e-411f-84a4-37e859f33d44";
    pub const NET_CONFIG: &str = "fffa9186-33dc-405e-823b-7e8a75726057";    // 218
    pub const SET_FLIGHT_CA: &str = "fc147a98-8e91-4b53-bdb9-73bf9cb3d726";
    pub const SET_DIAL: &str = "b34603f7-3f07-4469-be4b-a7d0f386203a";
    pub const SET_ROAMING: &str = "57b09cc7-33c3-415c-bca5-ce91c09b1ab9";
    pub const REDIAL: &str = "13856ff3-783e-4502-868f-acdd00944ae0";
    pub const MAIN_APN: &str = "a23c4e81-a76e-4192-8452-d7acfe18c307";      // 213
    pub const DHCP_SETTINGS: &str = "97fc0d9d-ae10-48ae-91fd-79adcce320cf"; // 3
    pub const IP_PASSTHROUGH: &str = "54b07c0e-1a08-4f1b-9778-3e4b446aab0d";// 251
    pub const UPNP: &str = "675d6544-1805-4e77-8b51-5884f508a071";          // 333
    pub const REMOTE_WEB: &str = "fdaa4ff7-bb37-4ffc-99f0-fa1b250bd820";    // 334
    pub const PING_CTRL: &str = "f2007b46-fd24-41b3-bf8f-4732e087af4f";
    pub const PING_RESULT: &str = "2a492ffa-dabe-4027-9bab-a83c5f8ca425";
}

fn rat_options() -> Vec<RatOption> {
    vec![
        ("1F", "自动（5G / 4G / 3G / 2G）"),
        ("1E", "自动（5G / 4G / 3G）"),
        ("1C", "5G SA+NSA / 4G"),
        ("14", "5G SA / 4G"),
        ("10", "仅 5G SA"),
        ("C", "仅 5G NSA"),
        ("4", "仅 4G"),
        ("2", "仅 3G"),
    ]
    .into_iter()
    .map(|(v, l)| RatOption {
        value: v.into(),
        label: l.into(),
    })
    .collect()
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn jstr(v: &Value, key: &str) -> String {
    match v.get(key) {
        Some(Value::String(s)) => {
            let t = s.trim();
            if t == "-" || t.is_empty() {
                String::new()
            } else {
                t.to_string()
            }
        }
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    }
}

fn first_str(vals: &[(&Value, &str)]) -> String {
    for (v, k) in vals {
        let s = jstr(v, k);
        if !s.is_empty() {
            return s;
        }
    }
    String::new()
}

fn first_num(vals: &[(&Value, &str)]) -> Option<f64> {
    for (v, k) in vals {
        let s = jstr(v, k);
        if let Some(n) = parse_num(&s) {
            return Some(n);
        }
    }
    None
}

fn split_plus(raw: &str) -> Vec<String> {
    raw.split('+')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn detect(transport: &dyn HttpTransport, host: &str) -> bool {
    let url = format!("{}{}", host.trim_end_matches('/'), CGI);
    let body = json!({ "cmd": cmd::INIT, "method": "GET", "sessionId": "" }).to_string();
    let Ok(resp) = transport.execute("POST", &url, JSON_CT, &body, 3500) else {
        return false;
    };
    if resp.status < 200 || resp.status >= 300 {
        return false;
    }
    let Ok(v) = serde_json::from_str::<Value>(slice_json_prefix(&resp.body)) else {
        return false;
    };
    v.get("success").and_then(|x| x.as_bool()) == Some(true)
        && (v.get("cmd").and_then(|x| x.as_i64()) == Some(1008) || !jstr(&v, "board_type").is_empty())
}

pub struct ZltEngine {
    host: String,
    session_id: String,
    csrf_token: String,
    static_device: Value,
    static_config: Value,
    loop_cache: Value,
    static_at_ms: u64,
    medium_at_ms: u64,
    client_count: usize,
    sms_unread: usize,
    last_rx_bytes: Option<f64>,
    last_tx_bytes: Option<f64>,
    last_speed_ms: u64,
    last_speed: SpeedSnapshot,
}

impl ZltEngine {
    pub fn new(host: &str) -> Self {
        Self {
            host: host.trim_end_matches('/').to_string(),
            session_id: String::new(),
            csrf_token: String::new(),
            static_device: Value::Object(Default::default()),
            static_config: Value::Object(Default::default()),
            loop_cache: Value::Object(Default::default()),
            static_at_ms: 0,
            medium_at_ms: 0,
            client_count: 0,
            sms_unread: 0,
            last_rx_bytes: None,
            last_tx_bytes: None,
            last_speed_ms: 0,
            last_speed: SpeedSnapshot::default(),
        }
    }

    fn url(&self) -> String {
        format!("{}{}", self.host, CGI)
    }

    fn raw_cgi_cmd(
        &self,
        transport: &dyn HttpTransport,
        cmd_val: Value,
        method: &str,
        extra: Value,
        timeout_ms: u64,
        include_session: bool,
    ) -> Result<Value, CoreError> {
        let mut map = serde_json::Map::new();
        map.insert("cmd".into(), cmd_val);
        map.insert("method".into(), json!(method));
        if include_session {
            map.insert("sessionId".into(), json!(self.session_id));
        } else {
            map.insert("sessionId".into(), json!(""));
        }
        if method == "POST" && !self.csrf_token.is_empty() && include_session {
            map.insert("token".into(), json!(self.csrf_token));
        }
        if let Value::Object(ext) = extra {
            for (k, v) in ext {
                map.insert(k, v);
            }
        }
        let body = Value::Object(map).to_string();
        let resp = transport.execute("POST", &self.url(), JSON_CT, &body, timeout_ms)?;
        if resp.status < 200 || resp.status >= 300 {
            return Err(CoreError::Network(format!("HTTP {}", resp.status)));
        }
        let parsed: Value = serde_json::from_str(slice_json_prefix(&resp.body))
            .map_err(|e| CoreError::Protocol(format!("Invalid JSON from ZLT: {}", e)))?;
        let msg = jstr(&parsed, "message");
        if include_session && (msg == "NO_AUTH" || msg == "LOGIN_TIMEOUT") {
            return Err(CoreError::SessionExpired("登录会话已过期，正在重连".into()));
        }
        Ok(parsed)
    }

    fn raw_cgi(
        &self,
        transport: &dyn HttpTransport,
        cmd_id: &str,
        method: &str,
        extra: Value,
        timeout_ms: u64,
        include_session: bool,
    ) -> Result<Value, CoreError> {
        self.raw_cgi_cmd(transport, json!(cmd_id), method, extra, timeout_ms, include_session)
    }

    fn refresh_csrf(&mut self, transport: &dyn HttpTransport) {
        if let Ok(v) = self.raw_cgi(transport, cmd::CSRF_TOKEN, "GET", json!({}), 6000, true) {
            let tok = jstr(&v, "token");
            if !tok.is_empty() {
                self.csrf_token = tok;
            }
        }
    }

    fn cgi_get(&self, transport: &dyn HttpTransport, cmd_id: &str, extra: Value) -> Result<Value, CoreError> {
        self.raw_cgi(transport, cmd_id, "GET", extra, 10000, true)
    }

    fn cgi_post(
        &mut self,
        transport: &dyn HttpTransport,
        cmd_id: &str,
        extra: Value,
        timeout_ms: u64,
        skip_token_refresh: bool,
    ) -> Result<Value, CoreError> {
        let res = self.raw_cgi(transport, cmd_id, "POST", extra, timeout_ms, true)?;
        if !skip_token_refresh {
            self.refresh_csrf(transport);
        }
        Ok(res)
    }

    fn update_speed(&mut self, rt: &Value) -> SpeedSnapshot {
        let now = now_ms();
        let rx = parse_num(&jstr(rt, "wan_rx_bytes"));
        let tx = parse_num(&jstr(rt, "wan_tx_bytes"));
        if let (Some(rx_v), Some(tx_v)) = (rx, tx) {
            if let (Some(prev_rx), Some(prev_tx)) = (self.last_rx_bytes, self.last_tx_bytes) {
                let dt = (now.saturating_sub(self.last_speed_ms) as f64) / 1000.0;
                if dt >= 0.3 && rx_v >= prev_rx && tx_v >= prev_tx {
                    let down_kbps = ((rx_v - prev_rx) / 1024.0) / dt;
                    let up_kbps = ((tx_v - prev_tx) / 1024.0) / dt;
                    self.last_speed = SpeedSnapshot {
                        down_kbps: (down_kbps * 10.0).round() / 10.0,
                        up_kbps: (up_kbps * 10.0).round() / 10.0,
                        down_mbps: ((down_kbps * 8.0 / 1000.0) * 100.0).round() / 100.0,
                        up_mbps: ((up_kbps * 8.0 / 1000.0) * 100.0).round() / 100.0,
                    };
                }
            }
            self.last_rx_bytes = Some(rx_v);
            self.last_tx_bytes = Some(tx_v);
            self.last_speed_ms = now;
        }
        self.last_speed.clone()
    }

    fn parse_carriers(net: &Value, rat_str: &str) -> Vec<CarrierInfo> {
        let is_nr = rat_str.to_ascii_uppercase().contains("5G")
            || rat_str.to_ascii_uppercase().contains("NR");
        let band_raw = if is_nr {
            first_str(&[(net, "BAND_5G"), (net, "band_5g"), (net, "BAND")])
        } else {
            first_str(&[(net, "BAND"), (net, "BAND_5G")])
        };
        let bw_raw = if is_nr {
            first_str(&[(net, "DL_BANDWIDTH_5G"), (net, "bandwidth_5g"), (net, "DL_BANDWIDTH")])
        } else {
            first_str(&[(net, "DL_BANDWIDTH"), (net, "DL_BANDWIDTH_5G")])
        };
        let arfcn_raw = if is_nr {
            first_str(&[(net, "FREQ_5G"), (net, "EARFCN_5G"), (net, "FREQ")])
        } else {
            first_str(&[(net, "FREQ"), (net, "EARFCN"), (net, "FREQ_5G")])
        };
        let pci_raw = if is_nr {
            first_str(&[(net, "PCI_5G"), (net, "PCI")])
        } else {
            first_str(&[(net, "PCI"), (net, "PCI_5G")])
        };
        let bands = split_plus(&band_raw);
        let bws = split_plus(&bw_raw);
        let arfcns = split_plus(&arfcn_raw);
        let pcis = split_plus(&pci_raw);
        let rsrp = first_num(&[(net, "RSRP_5G"), (net, "RSRP")]);
        let rsrq = first_num(&[(net, "RSRQ_5G"), (net, "RSRQ")]);
        let sinr = first_num(&[(net, "SINR_5G"), (net, "SINR")]);
        let count = bands.len().max(arfcns.len()).max(pcis.len());
        let mut out = Vec::new();
        for i in 0..count {
            let b_num = bands.get(i).cloned().unwrap_or_default();
            let prefix = if is_nr { "N" } else { "B" };
            let arfcn_str = arfcns.get(i).cloned().unwrap_or_else(|| "--".into());
            let rat_key = if is_nr { "nr" } else { "lte" };
            let band_label = if b_num.is_empty() {
                infer_band_from_arfcn(&arfcn_str, rat_key, &[]).0
            } else if b_num.starts_with('N') || b_num.starts_with('B') || b_num.starts_with('n') || b_num.starts_with('b') {
                b_num.to_ascii_uppercase()
            } else {
                format!("{}{}", prefix, b_num)
            };
            let dl_mhz = bws.get(i).and_then(|s| parse_num(s));
            out.push(CarrierInfo {
                role: if i == 0 { "PCC".into() } else { format!("SCC{}", i) },
                rat: rat_key.into(),
                band: band_label,
                dl_mhz,
                ul_mhz: None,
                arfcn: arfcn_str,
                pci: pcis.get(i).cloned().unwrap_or_else(|| "--".into()),
                rsrp: if i == 0 { rsrp } else { None },
                rsrq: if i == 0 { rsrq } else { None },
                sinr: if i == 0 { sinr } else { None },
            });
        }
        out
    }

    fn parse_neighbors(raw: &Value, rat: &str, carriers: &[CarrierInfo]) -> Vec<CellInfo> {
        let mut out = Vec::new();
        let Some(arr) = raw.as_array() else {
            return out;
        };
        for item in arr {
            let line = item.as_str().unwrap_or("");
            let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
            if parts.len() < 3 {
                continue;
            }
            let arfcn = parts[0].to_string();
            let pci = parts[1].to_string();
            if pci.is_empty() || pci == "0" && arfcn == "0" {
                continue;
            }
            // Skip if exact match to serving carrier
            if carriers.iter().any(|c| c.rat == rat && c.pci == pci && c.arfcn == arfcn) {
                continue;
            }
            let (band, band_note) = infer_band_from_arfcn(&arfcn, rat, carriers);
            let rsrp = parts.get(2).and_then(|s| parse_num(s));
            let rsrq = parts.get(3).and_then(|s| parse_num(s));
            let sinr = parts.get(4).and_then(|s| parse_num(s));
            out.push(CellInfo {
                rat: rat.into(),
                band,
                band_note,
                pci,
                arfcn,
                rsrp,
                rsrq,
                sinr,
                is_serving: false,
                is_carrier: false,
                bar_pct: 4,
                tone: "bad".into(),
            });
        }
        out
    }

    fn parse_memory(mem_str: &str) -> (Option<f64>, u64, u64) {
        let nums: Vec<f64> = mem_str
            .split(',')
            .filter_map(|s| parse_num(&s.replace("kB", "").replace("KB", "")))
            .collect();
        if nums.is_empty() || nums[0] <= 0.0 {
            return (None, 0, 0);
        }
        let total = nums[0];
        let free = nums.get(1).copied().unwrap_or(0.0);
        let cache = nums.get(2).copied().unwrap_or(0.0);
        let avail = nums.get(3).copied();
        let used = match avail {
            Some(a) if a > 0.0 => (total - a).max(0.0),
            _ => (total - free - cache).max(0.0),
        };
        let pct = ((used / total * 100.0).min(100.0) * 10.0).round() / 10.0;
        (Some(pct), used.round() as u64, total.round() as u64)
    }

    fn max_temp(list: Option<&Value>, fallback: Option<f64>) -> Option<f64> {
        let mut max_v: Option<f64> = None;
        if let Some(Value::Array(arr)) = list {
            for obj in arr {
                if let Some(map) = obj.as_object() {
                    for val in map.values() {
                        let s = match val {
                            Value::String(s) => s.clone(),
                            Value::Number(n) => n.to_string(),
                            _ => continue,
                        };
                        if let Some(mut n) = parse_num(&s) {
                            if n > 1000.0 {
                                n /= 1000.0;
                            }
                            if (0.0..150.0).contains(&n) {
                                max_v = Some(max_v.map_or(n, |cur| cur.max(n)));
                            }
                        }
                    }
                }
            }
        }
        max_v.or(fallback)
    }

    fn parse_flash_pct(total_str: &str, avail_str: &str) -> Option<u8> {
        let clean = |s: &str| s.chars().filter(|c| c.is_ascii_digit()).collect::<String>().parse::<f64>().ok();
        let t = clean(total_str)?;
        let a = clean(avail_str)?;
        if t <= 0.0 || a < 0.0 {
            return None;
        }
        Some(clamp_f64(((t - a) / t * 100.0).round(), 0.0, 100.0) as u8)
    }

    fn build_snapshot(&self, st: &Value, net: &Value, rt: &Value) -> DeviceSnapshot {
        let dev = &self.static_device;
        let cfg = &self.static_config;
        let loop_v = &self.loop_cache;
        let raw_mode = first_str(&[
            (net, "network_type_str"),
            (st, "network_type_str"),
            (loop_v, "network_type_str"),
            (rt, "network_type_str"),
        ]);
        let is_nr = raw_mode.to_ascii_uppercase().contains("5G")
            || raw_mode.to_ascii_uppercase().contains("NR");
        let carriers = Self::parse_carriers(net, &raw_mode);
        let dl_sum: f64 = carriers.iter().filter_map(|c| c.dl_mhz).sum();
        let rat_mode = if is_nr && (carriers.len() >= 3 || (carriers.len() >= 2 && dl_sum >= 200.0)) {
            "5G-A".into()
        } else if is_nr {
            "5G".into()
        } else if !raw_mode.is_empty() {
            raw_mode.clone()
        } else {
            "--".into()
        };
        let ca_summary = if carriers.is_empty() {
            "--".into()
        } else if dl_sum > 0.0 {
            format!("DL {:.0}MHz · {}CC", dl_sum, carriers.len())
        } else {
            format!("{}CC", carriers.len())
        };
        let band_tag = carriers
            .iter()
            .map(|c| c.band.as_str())
            .filter(|b| *b != "--")
            .collect::<Vec<_>>()
            .join("+");

        let rsrp = if is_nr {
            first_num(&[(net, "RSRP_5G"), (st, "RSRP_5G"), (net, "RSRP"), (st, "RSRP")])
        } else {
            first_num(&[(net, "RSRP"), (st, "RSRP"), (net, "RSRP_5G"), (st, "RSRP_5G")])
        };
        let rsrq = if is_nr {
            first_num(&[(net, "RSRQ_5G"), (st, "RSRQ_5G"), (net, "RSRQ"), (st, "RSRQ")])
        } else {
            first_num(&[(net, "RSRQ"), (st, "RSRQ"), (net, "RSRQ_5G"), (st, "RSRQ_5G")])
        };
        let sinr = if is_nr {
            first_num(&[(net, "SINR_5G"), (st, "SINR_5G"), (net, "SINR"), (st, "SINR")])
        } else {
            first_num(&[(net, "SINR"), (st, "SINR"), (net, "SINR_5G"), (st, "SINR_5G")])
        };
        let rssi = if is_nr {
            first_num(&[(net, "RSSI_5G"), (st, "RSSI_5G"), (net, "RSSI"), (st, "RSSI")])
        } else {
            first_num(&[(net, "RSSI"), (st, "RSSI"), (net, "RSSI_5G"), (st, "RSSI_5G")])
        };
        let (score, grade_text, grade_tone) = compute_signal_score(rsrp, sinr);

        let mut raw_neighbors = Vec::new();
        if let Some(nr_info) = st.get("nr_info") {
            raw_neighbors.extend(Self::parse_neighbors(nr_info, "nr", &carriers));
        }
        if let Some(lte_info) = st.get("lte_info") {
            raw_neighbors.extend(Self::parse_neighbors(lte_info, "lte", &carriers));
        }
        let neighbors = sort_and_annotate_neighbors(raw_neighbors);

        let (ram_pct, ram_used_kb, ram_total_kb) =
            Self::parse_memory(&first_str(&[(st, "memory"), (dev, "memory")]));
        let cpu_pct = first_num(&[(st, "cpu_usage"), (dev, "cpu_usage")])
            .map(|c| (clamp_f64(c, 0.0, 100.0) * 10.0).round() / 10.0);
        let temp_c = Self::max_temp(
            st.get("temp_list").or_else(|| dev.get("temp_list")),
            first_num(&[(st, "device_temperature"), (dev, "device_temperature")]),
        )
        .map(|t| (t * 10.0).round() / 10.0);
        let uptime_sec = first_num(&[(st, "uptime"), (dev, "uptime"), (rt, "uptime")])
            .unwrap_or(0.0)
            .max(0.0) as u64;
        let flash_pct = Self::parse_flash_pct(
            &first_str(&[(st, "flash_total"), (dev, "flash_total")]),
            &first_str(&[(st, "flash_availeble"), (dev, "flash_availeble")]),
        );

        // Use cmd 1009 / cmd 1002 monthly counters (cmd 337 swaps DL/UL on firmware 3.02.3).
        let dl_mb = first_num(&[(st, "dl_mon_flow"), (net, "dl_mon_flow")]);
        let ul_mb = first_num(&[(st, "ul_mon_flow"), (net, "ul_mon_flow")]);
        let total_mb = first_num(&[(st, "mon_total_flow"), (net, "mon_total_flow"), (loop_v, "mon_download_flow")])
            .or_else(|| match (dl_mb, ul_mb) {
                (Some(d), Some(u)) => Some(d + u),
                _ => None,
            });
        let day_mb = first_num(&[(st, "day_dl_flow")]);

        let model_raw = first_str(&[
            (dev, "board_type"),
            (dev, "real_device"),
            (cfg, "real_device"),
            (cfg, "board_type"),
        ]);
        let model = if model_raw.is_empty() {
            "ZLT X300 GT".into()
        } else {
            model_raw
        };

        let mut ssids = Vec::new();
        for key in ["ssid2G", "ssid5G", "ssid6G"] {
            let s = jstr(loop_v, key);
            if !s.is_empty() {
                ssids.push(s);
            }
        }

        DeviceSnapshot {
            family: DeviceFamily::Zlt.as_str().into(),
            online: true,
            identity: DeviceIdentity {
                vendor: "ZLT".into(),
                model,
                fw_version: first_str(&[(dev, "fake_version"), (dev, "real_fwversion"), (rt, "fake_version")]),
                hw_version: jstr(dev, "hwversion"),
                build_date: jstr(dev, "build_date"),
                imei: first_str(&[(dev, "module_imei"), (rt, "module_imei")]),
                imsi: first_str(&[(dev, "IMSI"), (cfg, "IMSI"), (rt, "IMSI")]),
                iccid: jstr(dev, "ICCID"),
                sn: first_str(&[(dev, "device_sn"), (rt, "device_sn")]),
                mac: jstr(dev, "lan_mac"),
                phone: first_str(&[(dev, "device_msisdn"), (net, "device_msisdn"), (loop_v, "device_msisdn")]),
                operator: first_str(&[(net, "network_operator"), (st, "network_operator")]),
                plmn: jstr(net, "PLMN"),
                apn: jstr(rt, "apn_name"),
                sim_slot: jstr(dev, "sim_slot"),
                sim_status: first_str(&[(st, "sim_status"), (loop_v, "sim_status"), (cfg, "sim_status")]),
                wan_ip: first_str(&[(rt, "wan_ip"), (net, "wan_ip"), (loop_v, "wan_ip")]),
                wan_ipv6: first_str(&[(rt, "wan_ipv6_ip"), (net, "wan_ipv6_ip")]),
                lan_ip: first_str(&[(dev, "lan_ip"), (loop_v, "lan_ip"), (cfg, "lanIp")]),
            },
            rf: RfTelemetry {
                rsrp,
                rsrq,
                sinr,
                rssi,
                score,
                grade_text,
                grade_tone,
                rank: if is_nr { first_str(&[(net, "rank_5g"), (net, "rank_4g")]) } else { first_str(&[(net, "rank_4g"), (net, "rank_5g")]) },
                cqi: if is_nr { first_str(&[(net, "CQI_5G"), (rt, "CQI_5G"), (net, "CQI")]) } else { first_str(&[(net, "CQI"), (rt, "CQI"), (net, "CQI_5G")]) },
                dl_mcs: if is_nr { first_str(&[(net, "dl_mcs_5g"), (net, "dl_mcs")]) } else { first_str(&[(net, "dl_mcs"), (net, "dl_mcs_5g")]) },
                ul_mcs: if is_nr { first_str(&[(net, "ul_mcs_5g"), (net, "ul_mcs")]) } else { first_str(&[(net, "ul_mcs"), (net, "ul_mcs_5g")]) },
                max_dl_qam: if is_nr { first_str(&[(net, "max_dl_qam_5g"), (net, "max_dl_qam")]) } else { first_str(&[(net, "max_dl_qam"), (net, "max_dl_qam_5g")]) },
                max_ul_qam: if is_nr { first_str(&[(net, "max_ul_qam_5g"), (net, "max_ul_qam")]) } else { first_str(&[(net, "max_ul_qam"), (net, "max_ul_qam_5g")]) },
                bler: if is_nr { first_str(&[(net, "bler_5g"), (net, "bler_4g")]) } else { first_str(&[(net, "bler_4g"), (net, "bler_5g")]) },
                gnb_id: if is_nr { first_str(&[(net, "ENODEBID_5G"), (net, "ENODEBID")]) } else { first_str(&[(net, "ENODEBID"), (net, "ENODEBID_5G")]) },
                cell_id: if is_nr { first_str(&[(net, "CELL_ID_5G"), (net, "CELL_ID")]) } else { first_str(&[(net, "CELL_ID"), (net, "CELL_ID_5G")]) },
                tac: if is_nr { first_str(&[(net, "tac_5g"), (net, "tac_4g")]) } else { first_str(&[(net, "tac_4g"), (net, "tac_5g")]) },
                cgi: if is_nr { first_str(&[(net, "NCGI"), (net, "ECGI")]) } else { first_str(&[(net, "ECGI"), (net, "NCGI")]) },
                ca_summary,
                band_tag: if band_tag.is_empty() { "--".into() } else { band_tag },
                rat_mode,
                raw_mode,
                ..Default::default()
            },
            traffic: TrafficInfo {
                month_total_gb: total_mb.map(|m| m / 1024.0),
                month_dl_gb: dl_mb.map(|m| m / 1024.0),
                month_ul_gb: ul_mb.map(|m| m / 1024.0),
                today_gb: day_mb.map(|m| m / 1024.0),
                down_kbps: self.last_speed.down_kbps,
                up_kbps: self.last_speed.up_kbps,
            },
            system: SystemInfo {
                cpu_pct,
                ram_pct,
                ram_used_kb,
                ram_total_kb,
                flash_pct,
                temp_c,
                uptime_sec,
                uptime_text: format_uptime(uptime_sec),
                online_duration: first_str(&[(st, "onlineDuration"), (net, "onlineDuration")]),
            },
            carriers,
            neighbors,
            client_count: self.client_count,
            ssids,
            sms_unread: self.sms_unread,
            updated_at_ms: now_ms(),
        }
    }

    fn parse_sms_entry(b64: &str, outgoing: bool) -> Option<SmsMessage> {
        let decoded = decode_utf8_b64(b64);
        if decoded.is_empty() {
            return None;
        }
        let parts: Vec<&str> = decoded.split(' ').collect();
        if parts.len() < 5 {
            return None;
        }
        let raw_id = parts[0].trim().to_string();
        if raw_id.is_empty() {
            return None;
        }
        let flag = parts[1].trim();
        let peer = parts[2].trim().to_string();
        let time = normalize_sms_time(parts[3], parts[4]);
        let body = parts[5..].join(" ");
        let otp_code = if outgoing { None } else { extract_otp_code(&body) };
        Some(SmsMessage {
            id: format!("{}{}", if outgoing { "s" } else { "r" }, raw_id),
            raw_id,
            outgoing,
            peer,
            time,
            body,
            unread: !outgoing && flag != "1",
            otp_code,
            read_key: String::new(),
        })
    }

    fn read_wifi(&self, transport: &dyn HttpTransport) -> Result<Vec<WifiBandInfo>, CoreError> {
        let mut out = Vec::new();
        for (band, key, cmd_id, ch_key) in [
            ("2.4G", "24g", cmd::WIFI_24G, "wifi24Channel"),
            ("5G", "5g", cmd::WIFI_5G, "wifi5Channel"),
            ("6G", "6g", cmd::WIFI_6G, "wifi5Channel"),
        ] {
            if let Ok(v) = self.cgi_get(transport, cmd_id, json!({ "subcmd": 0, "base64_key": "1" })) {
                let raw_ssid = jstr(&v, "ssid");
                let decoded = decode_utf8_b64(&raw_ssid);
                let ssid = if !decoded.is_empty() { decoded } else { raw_ssid };
                out.push(WifiBandInfo {
                    band: band.into(),
                    key: key.into(),
                    enabled: jstr(&v, "wifiOpen") == "1",
                    hidden: jstr(&v, "broadcast") == "0",
                    ssid,
                    auth_type: jstr(&v, "authenticationType"),
                    channel: jstr(&v, ch_key),
                    isolate: jstr(&v, "wifiIsolate") == "1",
                    same_ssid: jstr(&v, "wifiSames") == "1",
                    can_set_password: true,
                });
            }
        }
        Ok(out)
    }

    fn read_clients(&mut self, transport: &dyn HttpTransport) -> Result<Vec<ClientDevice>, CoreError> {
        let data = self.cgi_get(transport, cmd::CLIENTS, json!({}))?;
        let mut wifi_entries: Vec<(&str, &str, String, String, String, String, String, String)> = Vec::new();
        for (band_label, band_key, list_key) in [
            ("2.4G Wi-Fi", "24g", "wlan24g_wifi_info"),
            ("5G Wi-Fi", "5g", "wlan5g_wifi_info"),
            ("6G Wi-Fi", "6g", "wlan6g_wifi_info"),
        ] {
            if let Some(arr) = data.get(list_key).and_then(|v| v.as_array()) {
                for r in arr {
                    wifi_entries.push((
                        band_label,
                        band_key,
                        jstr(r, "mac").to_ascii_lowercase(),
                        jstr(r, "ip"),
                        jstr(r, "ssid"),
                        jstr(r, "rssi"),
                        jstr(r, "txrate"),
                        jstr(r, "rxrate"),
                    ));
                }
            }
        }
        let mut out = Vec::new();
        if let Some(arr) = data.get("dhcp_list_info").and_then(|v| v.as_array()) {
            for d in arr {
                let mac_lower = jstr(d, "mac").to_ascii_lowercase();
                let ip = jstr(d, "ip");
                let matched = wifi_entries
                    .iter()
                    .find(|w| (!mac_lower.is_empty() && w.2 == mac_lower) || (!ip.is_empty() && w.3 == ip));
                let (link, band_key, ssid, rssi, tx_rate, rx_rate) = if let Some(w) = matched {
                    (w.0.to_string(), w.1.to_string(), w.4.clone(), w.5.clone(), w.6.clone(), w.7.clone())
                } else if jstr(d, "interface").eq_ignore_ascii_case("eth") {
                    ("有线".into(), "eth".into(), String::new(), String::new(), String::new(), String::new())
                } else {
                    ("Wi-Fi".into(), "5g".into(), String::new(), String::new(), String::new(), String::new())
                };
                out.push(ClientDevice {
                    name: {
                        let n = jstr(d, "hostname");
                        if n.is_empty() { "未命名设备".into() } else { n }
                    },
                    mac: mac_lower.to_ascii_uppercase(),
                    ipv4: ip,
                    ipv6: jstr(d, "ipv6"),
                    link,
                    band_key,
                    ssid,
                    rssi,
                    tx_rate,
                    rx_rate,
                });
            }
        }
        self.client_count = out.len();
        Ok(out)
    }

    fn read_sms(&mut self, transport: &dyn HttpTransport) -> Result<SmsBoxData, CoreError> {
        let in_res = self.cgi_get(transport, cmd::SMS_LIST, json!({ "page_num": -1, "subcmd": 0 }))?;
        let sent_res = self
            .cgi_get(transport, cmd::SMS_LIST, json!({ "page_num": -1, "subcmd": 1 }))
            .unwrap_or(json!({}));
        let parse_list = |v: &Value, outgoing: bool| -> Vec<SmsMessage> {
            let mut list: Vec<SmsMessage> = jstr(v, "sms_list")
                .split(',')
                .filter_map(|b64| Self::parse_sms_entry(b64, outgoing))
                .collect();
            sort_sms_newest_first(&mut list);
            list
        };
        let inbox = parse_list(&in_res, false);
        let sent = parse_list(&sent_res, true);
        let unread = parse_num(&jstr(&in_res, "sms_unread"))
            .map(|n| n.max(0.0) as usize)
            .unwrap_or_else(|| inbox.iter().filter(|m| m.unread).count());
        self.sms_unread = unread;
        Ok(SmsBoxData { inbox, sent, unread })
    }

    fn read_esim(&self, transport: &dyn HttpTransport) -> Result<EsimState, CoreError> {
        let sw = self.cgi_get(transport, cmd::SIM_SWITCH, json!({})).unwrap_or(json!({}));
        let info = self.cgi_get(transport, cmd::ESIM_INFO, json!({})).unwrap_or(json!({}));
        let list_v = self
            .cgi_get(transport, cmd::ESIM_LIST, json!({ "command": "listProfile" }))
            .unwrap_or(json!({}));
        let url_v = self.cgi_get(transport, cmd::ESIM_URL, json!({})).unwrap_or(json!({}));
        let card_type = {
            let s = jstr(&sw, "current_card_type");
            if s.is_empty() { "0".into() } else { s }
        };
        let eid = first_str(&[(&info, "e"), (&info, "eid"), (&info, "EID"), (&self.static_device, "EID")]);
        let status = if !eid.is_empty() && jstr(&info, "esim_status") == "1" {
            "1"
        } else if !eid.is_empty() {
            "2"
        } else if card_type == "0" {
            "sim"
        } else {
            "0"
        };
        let profiles = list_v
            .get("list")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .map(|p| EsimProfile {
                        profile_type: jstr(p, "type"),
                        iccid: jstr(p, "ICCID"),
                        apn: jstr(p, "apn"),
                        active: jstr(p, "state") == "1",
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(EsimState {
            card_type,
            card_mode: {
                let s = jstr(&sw, "current_card_cfg_mode");
                if s.is_empty() { "0".into() } else { s }
            },
            auto_switch: jstr(&sw, "sim_auto_change_sw") == "1",
            status: status.into(),
            vendor: jstr(&info, "vendor"),
            eid,
            iccid: jstr(&info, "iccid"),
            esim_url: jstr(&url_v, "esimUrl"),
            profiles,
        })
    }

    fn read_radio_controls(&self, transport: &dyn HttpTransport) -> Result<RadioControlState, CoreError> {
        let rat_v = self.cgi_get(transport, cmd::NETWORK_MODE, json!({})).unwrap_or(json!({}));
        let band_v = self.cgi_get(transport, cmd::BANDS, json!({})).unwrap_or(json!({}));
        let lock_v = self.cgi_get(transport, cmd::CELL_LOCK, json!({})).unwrap_or(json!({}));
        let ant_v = self.cgi_get(transport, cmd::ANTENNA, json!({})).unwrap_or(json!({}));

        let nr_sup = parse_hex_bands(&first_str(&[(&band_v, "all_band_5g"), (&band_v, "nrBand")]));
        let lte_sup = parse_hex_bands(&first_str(&[(&band_v, "all_band_4g"), (&band_v, "lteBand")]));
        let nr_sw = jstr(&band_v, "band_5g_switch") == "1";
        let lte_sw = jstr(&band_v, "band_4g_switch") == "1";
        let legacy_sw = jstr(&band_v, "lockBandSwitch") == "1";
        let nr_sel = if nr_sw || legacy_sw {
            parse_hex_bands(&first_str(&[(&band_v, "band_5g_mask"), (&band_v, "lockNrBand")]))
        } else {
            Vec::new()
        };
        let lte_sel = if lte_sw || legacy_sw {
            parse_hex_bands(&first_str(&[(&band_v, "band_4g_mask"), (&band_v, "lockLteBand")]))
        } else {
            Vec::new()
        };
        let is_locked = nr_sw || lte_sw || legacy_sw;

        let split_csv = |key: &str| -> Vec<String> {
            jstr(&lock_v, key)
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        };
        let nr_lock_sw = jstr(&lock_v, "nr_lock_sw") == "1";
        let lte_lock_sw = jstr(&lock_v, "lte_lock_sw") == "1";
        let nr_freqs = split_csv("nr_lock_freq");
        let nr_pcis = split_csv("nr_lock_pci");
        let nr_bands = split_csv("nr_lock_cell_band");
        let lte_freqs = split_csv("lte_lock_freq");
        let lte_pcis = split_csv("lte_lock_pci");
        let lte_bands = split_csv("bandValue");

        let cell_lock = if nr_lock_sw && (!nr_freqs.is_empty() || !nr_pcis.is_empty()) {
            CellLockState {
                rat: "nr".into(),
                locked: true,
                pci: nr_pcis.first().cloned().unwrap_or_default(),
                arfcn: nr_freqs.first().cloned().unwrap_or_default(),
                band: nr_bands.first().cloned().unwrap_or_default(),
            }
        } else if lte_lock_sw && (!lte_freqs.is_empty() || !lte_pcis.is_empty()) {
            CellLockState {
                rat: "lte".into(),
                locked: true,
                pci: lte_pcis.first().cloned().unwrap_or_default(),
                arfcn: lte_freqs.first().cloned().unwrap_or_default(),
                band: lte_bands.first().cloned().unwrap_or_default(),
            }
        } else {
            let locked_cell = jstr(&lock_v, "cellLock") == "1" || !jstr(&lock_v, "pci").is_empty();
            CellLockState {
                rat: if jstr(&lock_v, "netType") == "1" { "nr".into() } else { "lte".into() },
                locked: locked_cell,
                pci: jstr(&lock_v, "pci"),
                arfcn: first_str(&[(&lock_v, "arfcn"), (&lock_v, "earfcn")]),
                band: jstr(&lock_v, "band"),
            }
        };

        Ok(RadioControlState {
            rat_mode: jstr(&rat_v, "networkMode"),
            rat_options: rat_options(),
            bands: BandState {
                nr_supported: if nr_sup.is_empty() { vec![1, 3, 5, 8, 28, 41, 77, 78, 79] } else { nr_sup },
                nr_selected: nr_sel,
                lte_supported: if lte_sup.is_empty() { vec![1, 3, 5, 8, 38, 39, 40, 41] } else { lte_sup },
                lte_selected: lte_sel,
                is_locked,
            },
            cell_lock,
            antenna_mode: {
                let m = jstr(&ant_v, "antennaMode");
                if m.is_empty() { "0".into() } else { m }
            },
        })
    }

    fn read_network_config(&self, transport: &dyn HttpTransport) -> NetworkConfigState {
        let net = self.cgi_get(transport, cmd::NET_CONFIG, json!({})).unwrap_or(json!({}));
        let apn = self.cgi_get(transport, cmd::MAIN_APN, json!({ "subcmd": 3 })).unwrap_or(json!({}));
        let dhcp = self.cgi_get(transport, cmd::DHCP_SETTINGS, json!({})).unwrap_or(json!({}));
        let ip_pass = self.cgi_get(transport, cmd::IP_PASSTHROUGH, json!({})).unwrap_or(json!({}));
        let upnp = self.cgi_get(transport, cmd::UPNP, json!({})).unwrap_or(json!({}));
        let dmz = self.raw_cgi_cmd(transport, json!(172), "GET", json!({ "subcmd": 6 }), 8000, true).unwrap_or(json!({}));
        let rweb = self.cgi_get(transport, cmd::REMOTE_WEB, json!({})).unwrap_or(json!({}));
        NetworkConfigState {
            dial_mode: jstr(&net, "dialMode") == "1",
            flight_mode: jstr(&net, "flightMode") == "1",
            roaming_enable: jstr(&net, "roamingEnable") == "1",
            nr_ca: jstr(&net, "nrCA") == "1",
            lte_ca: jstr(&net, "lteCA") == "1",
            pdp_type: {
                let s = jstr(&apn, "selectType");
                if s.is_empty() { "IPV4V6".into() } else { s }
            },
            apn_nat: jstr(&apn, "apnNatName") == "1",
            apn_mtu: {
                let s = jstr(&apn, "apnMTU");
                if s.is_empty() { "1500".into() } else { s }
            },
            lan_ip: jstr(&dhcp, "lanIp"),
            net_mask: jstr(&dhcp, "netMask"),
            dhcp_server: jstr(&dhcp, "dhcpServer") == "1",
            main_dns: jstr(&dhcp, "main_dns"),
            vice_dns: jstr(&dhcp, "vice_dns"),
            ip_begin: jstr(&dhcp, "ipBegin"),
            ip_end: jstr(&dhcp, "ipEnd"),
            expire_time: jstr(&dhcp, "expireTime"),
            ipv6_mode: {
                let s = jstr(&dhcp, "ipv6_mode");
                if s.is_empty() { "0".into() } else { s }
            },
            ip_passthrough: jstr(&ip_pass, "ipPassSwitch") == "1",
            ip_pass_mode: {
                let s = jstr(&ip_pass, "mode");
                if s.is_empty() { "0".into() } else { s }
            },
            ip_pass_mac: jstr(&ip_pass, "mac"),
            upnp_enabled: jstr(&upnp, "upnpSwitch") == "1",
            dmz_enabled: jstr(&dmz, "enabled") == "1",
            dmz_ip: jstr(&dmz, "ip"),
            remote_http_port: jstr(&rweb, "remotePort"),
            remote_https_port: jstr(&rweb, "remoteHttpsPort"),
        }
    }

    fn read_restart(&self, transport: &dyn HttpTransport) -> Result<RestartSchedule, CoreError> {
        let r = self.cgi_get(transport, cmd::RESTART_SCHED, json!({}))?;
        Ok(RestartSchedule {
            enabled: jstr(&r, "timrRestartSwitch") == "1",
            mode: {
                let m = jstr(&r, "restartMode");
                if m.is_empty() { "0".into() } else { m }
            },
            hour: {
                let h = jstr(&r, "restartHour");
                if h.is_empty() { "04".into() } else { format!("{:0>2}", h) }
            },
            minute: {
                let m = jstr(&r, "restartMinute");
                if m.is_empty() { "00".into() } else { format!("{:0>2}", m) }
            },
            idle_start: {
                let s = jstr(&r, "idleStartTime");
                if s.is_empty() { "02:00".into() } else { s }
            },
            idle_end: {
                let s = jstr(&r, "idleEndTime");
                if s.is_empty() { "05:00".into() } else { s }
            },
            periodic_hours: {
                let s = jstr(&r, "periodicRebootHours");
                if s.is_empty() { "72".into() } else { s }
            },
            week_days: jstr(&r, "restartWeek")
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
        })
    }
}

impl DeviceEngine for ZltEngine {
    fn family(&self) -> DeviceFamily {
        DeviceFamily::Zlt
    }

    fn connect(
        &mut self,
        transport: &dyn HttpTransport,
        user: &str,
        pass: &str,
    ) -> Result<DeviceSnapshot, CoreError> {
        let tok_res = self.raw_cgi(transport, cmd::LOGIN_TOKEN, "GET", json!({}), 8000, false)?;
        let tok = jstr(&tok_res, "token");
        let passwd_hash = sha256_hex(&format!("{}{}", tok, pass));
        let login_res = self.raw_cgi(
            transport,
            cmd::LOGIN,
            "POST",
            json!({ "username": user, "passwd": passwd_hash }),
            10000,
            false,
        )?;
        if login_res.get("success").and_then(|v| v.as_bool()) != Some(true) {
            let times = jstr(&login_res, "login_times");
            let msg = if !jstr(&login_res, "alreadyLogin").is_empty() {
                "已有其他管理会话登录".into()
            } else if !times.is_empty() {
                format!("账号或密码错误（失败次数：{}）", times)
            } else {
                "账号或密码错误".into()
            };
            return Err(CoreError::AuthRejected(msg));
        }
        self.session_id = jstr(&login_res, "sessionId");
        self.refresh_csrf(transport);
        self.sample(transport, true)
    }

    fn sample(
        &mut self,
        transport: &dyn HttpTransport,
        force_full: bool,
    ) -> Result<DeviceSnapshot, CoreError> {
        let now = now_ms();
        if force_full || self.static_at_ms == 0 || now.saturating_sub(self.static_at_ms) >= 60_000 {
            self.static_device = self.cgi_get(transport, cmd::DEVICE_INFO, json!({}))?;
            self.static_config = self.cgi_get(transport, cmd::CONFIG, json!({})).unwrap_or(json!({}));
            self.static_at_ms = now;
        }
        if force_full || self.medium_at_ms == 0 || now.saturating_sub(self.medium_at_ms) >= 20_000 {
            self.loop_cache = self.cgi_get(transport, cmd::LOOP, json!({}))?;
            if let Ok(cli) = self.cgi_get(transport, cmd::CLIENTS, json!({})) {
                self.client_count = cli
                    .get("dhcp_list_info")
                    .and_then(|v| v.as_array())
                    .map(|a| a.len())
                    .unwrap_or(self.client_count);
            }
            self.medium_at_ms = now;
        }
        let st = self.cgi_get(transport, cmd::STATUS, json!({}))?;
        let net = self.cgi_get(transport, cmd::NETWORK_INFO, json!({}))?;
        let rt = self.cgi_get(transport, cmd::ROUTER_INFO, json!({}))?;
        self.update_speed(&rt);
        Ok(self.build_snapshot(&st, &net, &rt))
    }

    fn speed(&mut self, transport: &dyn HttpTransport) -> Result<SpeedSnapshot, CoreError> {
        let rt = self.cgi_get(transport, cmd::ROUTER_INFO, json!({}))?;
        Ok(self.update_speed(&rt))
    }

    fn execute(
        &mut self,
        transport: &dyn HttpTransport,
        action: &str,
        payload: &Value,
    ) -> Result<String, CoreError> {
        match action {
            "radioControls" => {
                let d = self.read_radio_controls(transport)?;
                Ok(serde_json::to_string(&ApiEnvelope::ok(d, "已读取射频参数")).unwrap())
            }
            "setRat" => {
                let mode = jstr(payload, "ratMode");
                let r = self.cgi_post(
                    transport,
                    cmd::NETWORK_MODE,
                    json!({ "networkMode": mode, "redCap": "0", "mode5g": "0" }),
                    15000,
                    false,
                )?;
                let ok = r.get("success").and_then(|v| v.as_bool()) == Some(true);
                Ok(serde_json::to_string(&if ok {
                    ApiEnvelope::ok(json!({}), "驻网模式已应用")
                } else {
                    ApiEnvelope::<Value>::err("WRITE_FAILED", "驻网模式设置失败")
                })
                .unwrap())
            }
            "setBands" => {
                let reset = payload.get("reset").and_then(|v| v.as_bool()).unwrap_or(false);
                let cur = self.cgi_get(transport, cmd::BANDS, json!({})).unwrap_or(json!({}));
                let sup_nr = parse_hex_bands(&first_str(&[(&cur, "all_band_5g"), (&cur, "nrBand")]));
                let sup_lte = parse_hex_bands(&first_str(&[(&cur, "all_band_4g"), (&cur, "lteBand")]));
                let nr: Vec<u16> = payload
                    .get("nrBands")
                    .and_then(|v| v.as_array())
                    .map(|a| a.iter().filter_map(|x| x.as_u64().map(|n| n as u16)).collect())
                    .unwrap_or_default();
                let lte: Vec<u16> = payload
                    .get("lteBands")
                    .and_then(|v| v.as_array())
                    .map(|a| a.iter().filter_map(|x| x.as_u64().map(|n| n as u16)).collect())
                    .unwrap_or_default();
                let lte_all = reset || lte.is_empty() || (!sup_lte.is_empty() && lte.len() == sup_lte.len());
                let nr_all = reset || nr.is_empty() || (!sup_nr.is_empty() && nr.len() == sup_nr.len());
                let body = json!({
                    "band4gRadio": if lte_all { "0" } else { "1" },
                    "lock4gBand": if lte_all { "0".into() } else { encode_hex_bands(&lte) },
                    "band5gRadio": if nr_all { "0" } else { "1" },
                    "lock5gBand": if nr_all { "0".into() } else { encode_hex_bands(&nr) },
                });
                let r = self.cgi_post(transport, cmd::BANDS, body, 20000, false)?;
                let ok = r.get("success").and_then(|v| v.as_bool()) == Some(true);
                Ok(serde_json::to_string(&if ok {
                    ApiEnvelope::ok(json!({}), if reset { "已恢复自动频段" } else { "频段锁定已应用" })
                } else {
                    ApiEnvelope::<Value>::err("WRITE_FAILED", "频段锁定失败")
                })
                .unwrap())
            }
            "lockCell" => {
                let pci = jstr(payload, "pci");
                let arfcn = jstr(payload, "arfcn");
                let rat = jstr(payload, "rat");
                let raw_band = jstr(payload, "band").replace(['B', 'b', 'N', 'n'], "");
                let body = if rat.eq_ignore_ascii_case("nr") {
                    let b = if raw_band.is_empty() {
                        infer_band_from_arfcn(&arfcn, "nr", &[]).0.replace(['N', 'n'], "")
                    } else {
                        raw_band
                    };
                    json!({
                        "subcmd": 1,
                        "nr_lock_sw": "1",
                        "nr_lock_cell_band": if b == "R" || b == "--" || b.is_empty() { "41".into() } else { b },
                        "nr_lock_freq": arfcn,
                        "nr_lock_pci": pci,
                        "nr_lock_scs": "1",
                    })
                } else {
                    let b = if raw_band.is_empty() {
                        let inferred = infer_band_from_arfcn(&arfcn, "lte", &[]).0;
                        let cleaned = inferred.replace(['B', 'b'], "");
                        if cleaned == "--" || cleaned.eq_ignore_ascii_case("LTE") {
                            String::new()
                        } else {
                            cleaned
                        }
                    } else {
                        raw_band
                    };
                    json!({
                        "subcmd": 0,
                        "lte_lock_sw": "1",
                        "lte_lock_freq": arfcn,
                        "lte_lock_pci": pci,
                        "bandValue": b,
                    })
                };
                let r = self.cgi_post(transport, cmd::CELL_LOCK, body, 20000, false)?;
                let ok = r.get("success").and_then(|v| v.as_bool()) == Some(true);
                Ok(serde_json::to_string(&if ok {
                    ApiEnvelope::ok(json!({}), format!("已锁定小区 PCI {}", pci))
                } else {
                    ApiEnvelope::<Value>::err("WRITE_FAILED", "小区锁定失败")
                })
                .unwrap())
            }
            "unlockCell" => {
                let r_nr = self.cgi_post(
                    transport,
                    cmd::CELL_LOCK,
                    json!({ "subcmd": 1, "nr_lock_sw": "0", "nr_lock_cell_band": "", "nr_lock_freq": "", "nr_lock_pci": "", "nr_lock_scs": "" }),
                    20000,
                    false,
                )?;
                let r_lte = self.cgi_post(
                    transport,
                    cmd::CELL_LOCK,
                    json!({ "subcmd": 0, "lte_lock_sw": "0", "lte_lock_freq": "", "lte_lock_pci": "", "bandValue": "" }),
                    20000,
                    false,
                )?;
                let ok = r_nr.get("success").and_then(|v| v.as_bool()) == Some(true)
                    && r_lte.get("success").and_then(|v| v.as_bool()) == Some(true);
                Ok(serde_json::to_string(&if ok {
                    ApiEnvelope::ok(json!({}), "已解除小区锁定")
                } else {
                    ApiEnvelope::<Value>::err("WRITE_FAILED", "解锁失败")
                })
                .unwrap())
            }
            "cellScan" => {
                let res = self.cgi_post(transport, cmd::CELL_SCAN, json!({ "sccan_pci": "1" }), 45000, false)?;
                let mut rows = Vec::new();
                for (radio, suffix) in [("lte", "_4g"), ("nr", "_5g")] {
                    let pci_s = jstr(&res, &format!("pcid{}", suffix));
                    let arfcn_s = jstr(&res, &format!("earfcn{}", suffix));
                    let band_s = jstr(&res, &format!("band{}", suffix));
                    let rsrp_s = jstr(&res, &format!("rsrp{}", suffix));
                    let rsrq_s = jstr(&res, &format!("rsrq{}", suffix));
                    let sinr_s = jstr(&res, &format!("sinr{}", suffix));
                    let pci: Vec<&str> = pci_s.split(',').collect();
                    let arfcn: Vec<&str> = arfcn_s.split(',').collect();
                    let band: Vec<&str> = band_s.split(',').collect();
                    let rsrp: Vec<&str> = rsrp_s.split(',').collect();
                    let rsrq: Vec<&str> = rsrq_s.split(',').collect();
                    let sinr: Vec<&str> = sinr_s.split(',').collect();
                    for (i, p) in pci.iter().enumerate() {
                        if !p.trim().chars().all(|c| c.is_ascii_digit()) || p.trim().is_empty() {
                            continue;
                        }
                        let b = band.get(i).copied().unwrap_or("--").trim();
                        rows.push(CellInfo {
                            rat: radio.into(),
                            band: format!("{}{}", if radio == "nr" { "N" } else { "B" }, b),
                            band_note: String::new(),
                            pci: p.trim().to_string(),
                            arfcn: arfcn.get(i).copied().unwrap_or("--").trim().to_string(),
                            rsrp: rsrp.get(i).and_then(|s| parse_num(s)),
                            rsrq: rsrq.get(i).and_then(|s| parse_num(s)),
                            sinr: sinr.get(i).and_then(|s| parse_num(s)),
                            is_serving: false,
                            is_carrier: false,
                            bar_pct: 4,
                            tone: "bad".into(),
                        });
                    }
                }
                let sorted = sort_and_annotate_neighbors(rows);
                Ok(serde_json::to_string(&ApiEnvelope::ok(sorted, "小区扫描完成")).unwrap())
            }
            "wifiList" => {
                let d = self.read_wifi(transport)?;
                Ok(serde_json::to_string(&ApiEnvelope::ok(d, "已读取 Wi-Fi 配置")).unwrap())
            }
            "wifiSave" => {
                let key = jstr(payload, "key");
                let cmd_id = match key.as_str() {
                    "24g" => cmd::WIFI_24G,
                    "5g" => cmd::WIFI_5G,
                    "6g" => cmd::WIFI_6G,
                    _ => return Ok(serde_json::to_string(&ApiEnvelope::<Value>::err("INVALID", "未知 Wi-Fi 频段")).unwrap()),
                };
                if let Ok(st) = self.cgi_get(transport, cmd::WIFI_STATUS, json!({})) {
                    let ws = jstr(&st, "wifiStatus");
                    if !ws.is_empty() && ws != "1" {
                        return Ok(serde_json::to_string(&ApiEnvelope::<Value>::err("BUSY", "Wi-Fi 正在初始化，请稍后再保存")).unwrap());
                    }
                }
                let before = self
                    .cgi_get(transport, cmd_id, json!({ "subcmd": 0, "base64_key": "1" }))
                    .unwrap_or_else(|_| json!({}));
                let ch_key = if key == "24g" { "wifi24Channel" } else { "wifi5Channel" };
                let mut body = serde_json::Map::new();
                body.insert("subcmd".into(), json!(0));
                for keep in ["authenticationType", "wifiIsolate", "wifiSames", ch_key] {
                    if let Some(val) = before.get(keep) {
                        if !val.is_null() {
                            body.insert(keep.into(), val.clone());
                        }
                    }
                }
                let next_open = match payload.get("enabled").and_then(|v| v.as_bool()) {
                    Some(b) => if b { "1" } else { "0" }.to_string(),
                    None => {
                        let s = jstr(&before, "wifiOpen");
                        if s.is_empty() { "1".into() } else { s }
                    }
                };
                let next_bc = match payload.get("hidden").and_then(|v| v.as_bool()) {
                    Some(b) => if b { "0" } else { "1" }.to_string(),
                    None => {
                        let s = jstr(&before, "broadcast");
                        if s.is_empty() { "1".into() } else { s }
                    }
                };
                body.insert("wifiOpen".into(), json!(next_open));
                body.insert("broadcast".into(), json!(next_bc));
                let ssid = jstr(payload, "ssid");
                if !ssid.is_empty() {
                    body.insert("ssid".into(), json!(encode_utf8_b64(&ssid)));
                } else {
                    let prev_ssid = jstr(&before, "ssid");
                    if !prev_ssid.is_empty() {
                        body.insert("ssid".into(), json!(prev_ssid));
                    }
                }
                let pw = jstr(payload, "password");
                if !pw.is_empty() {
                    body.insert("key".into(), json!(encode_utf8_b64(&pw)));
                }
                let r = self.cgi_post(transport, cmd_id, Value::Object(body), 20000, false)?;
                let ok = r.get("success").and_then(|v| v.as_bool()) == Some(true);
                let updated = self.read_wifi(transport).unwrap_or_default();
                Ok(serde_json::to_string(&ApiEnvelope {
                    ok,
                    error_code: if ok { None } else { Some("WRITE_FAILED".into()) },
                    message: if ok { "Wi-Fi 配置已保存".into() } else { "Wi-Fi 保存失败".into() },
                    data: Some(updated),
                })
                .unwrap())
            }
            "clients" => {
                let d = self.read_clients(transport)?;
                Ok(serde_json::to_string(&ApiEnvelope::ok(d, "已刷新在线设备")).unwrap())
            }
            "smsList" => {
                let d = self.read_sms(transport)?;
                Ok(serde_json::to_string(&ApiEnvelope::ok(d, "已读取短信")).unwrap())
            }
            "smsSend" => {
                let to = jstr(payload, "to");
                let body_txt = jstr(payload, "body");
                let r = self.cgi_post(
                    transport,
                    cmd::SMS_SEND,
                    json!({ "phoneNo": to, "content": encode_utf8_b64(&body_txt) }),
                    20000,
                    false,
                )?;
                let ok = r.get("success").and_then(|v| v.as_bool()) == Some(true)
                    && (jstr(&r, "message").is_empty() || jstr(&r, "message") == "0");
                Ok(serde_json::to_string(&if ok {
                    ApiEnvelope::ok(json!({}), "短信已发送")
                } else {
                    ApiEnvelope::<Value>::err("SEND_FAILED", "短信发送失败")
                })
                .unwrap())
            }
            "smsDelete" => {
                let raw_id = jstr(payload, "rawId");
                let subcmd = if payload.get("outgoing").and_then(|v| v.as_bool()).unwrap_or(false) { 1 } else { 0 };
                let r = self.cgi_post(transport, cmd::SMS_DELETE, json!({ "subcmd": subcmd, "index": raw_id }), 15000, false)?;
                let ok = r.get("success").and_then(|v| v.as_bool()) == Some(true);
                Ok(serde_json::to_string(&if ok {
                    ApiEnvelope::ok(json!({}), "已删除短信")
                } else {
                    ApiEnvelope::<Value>::err("DELETE_FAILED", "删除失败")
                })
                .unwrap())
            }
            "smsRead" => {
                let mut ids: Vec<String> = payload
                    .get("rawIds")
                    .and_then(|v| v.as_array())
                    .map(|a| {
                        a.iter()
                            .filter_map(|x| x.as_str().map(|s| s.trim().to_string()))
                            .filter(|s| !s.is_empty())
                            .collect()
                    })
                    .unwrap_or_default();
                if ids.is_empty() {
                    let single = jstr(payload, "rawId");
                    if !single.is_empty() {
                        ids.push(single);
                    }
                }
                if ids.is_empty() {
                    return Ok(serde_json::to_string(&ApiEnvelope::ok(json!({}), "已标记为已读")).unwrap());
                }
                let _ = self.cgi_post(transport, cmd::SMS_LIST, json!({ "index": ids.join(",") }), 10000, false)?;
                Ok(serde_json::to_string(&ApiEnvelope::ok(json!({}), "已标记为已读")).unwrap())
            }
            "esimRead" => {
                let d = self.read_esim(transport)?;
                Ok(serde_json::to_string(&ApiEnvelope::ok(d, "已同步 SIM / eSIM 状态")).unwrap())
            }
            "simSwitch" => {
                let ct = jstr(payload, "cardType");
                let auto_sw = if payload.get("autoSwitch").and_then(|v| v.as_bool()).unwrap_or(false) { "1" } else { "0" };
                let r = self.cgi_post(
                    transport,
                    cmd::SIM_SWITCH,
                    json!({ "current_card_type": ct, "sim_auto_change_sw": auto_sw }),
                    15000,
                    false,
                )?;
                let ok = r.get("success").and_then(|v| v.as_bool()) == Some(true);
                let state = self.read_esim(transport).ok();
                Ok(serde_json::to_string(&ApiEnvelope {
                    ok,
                    error_code: if ok { None } else { Some("WRITE_FAILED".into()) },
                    message: if ok { "卡槽设置已提交，请等待重新注册".into() } else { "卡槽切换失败".into() },
                    data: state,
                })
                .unwrap())
            }
            "esimSwitch" => {
                let iccid = jstr(payload, "iccid");
                let r = self.cgi_post(
                    transport,
                    cmd::ESIM_LIST,
                    json!({ "command": "switchProfile", "ICCID": iccid }),
                    20000,
                    false,
                )?;
                let ok = r.get("success").and_then(|v| v.as_bool()) == Some(true);
                let state = self.read_esim(transport).ok();
                Ok(serde_json::to_string(&ApiEnvelope {
                    ok,
                    error_code: if ok { None } else { Some("WRITE_FAILED".into()) },
                    message: if ok { "eSIM 配置已切换".into() } else { "切换失败".into() },
                    data: state,
                })
                .unwrap())
            }
            "esimUrlSave" => {
                let url = jstr(payload, "esimUrl");
                let r = self.cgi_post(transport, cmd::ESIM_URL, json!({ "esimUrl": url }), 15000, false)?;
                let ok = r.get("success").and_then(|v| v.as_bool()) == Some(true);
                let state = self.read_esim(transport).ok();
                Ok(serde_json::to_string(&ApiEnvelope {
                    ok,
                    error_code: if ok { None } else { Some("WRITE_FAILED".into()) },
                    message: if ok { "SM-DP+ 服务器地址已保存".into() } else { "保存失败".into() },
                    data: state,
                })
                .unwrap())
            }
            "esimDownload" => {
                let r = self.raw_cgi(transport, cmd::ESIM_DOWNLOAD, "GET", json!({}), 45000, true)?;
                let ok = jstr(&r, "flag") == "1" && jstr(&r, "isSuccess") == "0";
                let code = jstr(&r, "isSuccess");
                let err_msg = match code.as_str() {
                    "-1" => "eSIM Download Error: 1200",
                    "-2" => "eSIM Download Error: 1201",
                    "-3" => "eSIM Download Error: 1202",
                    "-4" => "eSIM Download Error: 1203",
                    "-5" => "eSIM Download Error: 1204",
                    "-6" => "eSIM Download Error: 120A",
                    "-15" => "网络错误，请检查联网状态",
                    _ => "eSIM 下载失败",
                };
                let state = self.read_esim(transport).ok();
                Ok(serde_json::to_string(&ApiEnvelope {
                    ok,
                    error_code: if ok { None } else { Some("ESIM_DOWNLOAD".into()) },
                    message: if ok { "eSIM 下载激活指令成功，请稍候刷新".into() } else { err_msg.into() },
                    data: state,
                })
                .unwrap())
            }
            "esimReset" => {
                let r = self.cgi_post(transport, cmd::ESIM_RESET, json!({}), 30000, false)?;
                let ok = jstr(&r, "flag") == "1" && jstr(&r, "isSuccess") == "0";
                let state = self.read_esim(transport).ok();
                Ok(serde_json::to_string(&ApiEnvelope {
                    ok,
                    error_code: if ok { None } else { Some("ESIM_RESET".into()) },
                    message: if ok { "eSIM 已重置".into() } else { "eSIM 重置失败".into() },
                    data: state,
                })
                .unwrap())
            }
            "antennaSave" => {
                let mode = jstr(payload, "mode");
                let r = self.cgi_post(transport, cmd::ANTENNA, json!({ "subcmd": 3, "antennaMode": mode }), 15000, false)?;
                let ok = jstr(&r, "flag") == "0" || r.get("success").and_then(|v| v.as_bool()) == Some(true);
                Ok(serde_json::to_string(&if ok {
                    ApiEnvelope::ok(json!({ "antennaMode": mode }), "天线模式已应用")
                } else {
                    ApiEnvelope::<Value>::err("WRITE_FAILED", "天线模式保存失败")
                })
                .unwrap())
            }
            "restartRead" => {
                let d = self.read_restart(transport)?;
                Ok(serde_json::to_string(&ApiEnvelope::ok(d, "已读取定时重启配置")).unwrap())
            }
            "restartSave" => {
                let mut body = serde_json::Map::new();
                let en = payload.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false);
                let mode = jstr(payload, "mode");
                body.insert("timrRestartSwitch".into(), json!(if en { "1" } else { "0" }));
                body.insert("restartMode".into(), json!(mode));
                if en {
                    body.insert("restartHour".into(), json!(jstr(payload, "hour")));
                    body.insert("restartMinute".into(), json!(jstr(payload, "minute")));
                    body.insert("restartSecond".into(), json!("00"));
                    body.insert("idleStartTime".into(), json!(jstr(payload, "idleStart")));
                    body.insert("idleEndTime".into(), json!(jstr(payload, "idleEnd")));
                    body.insert("periodicRebootHours".into(), json!(jstr(payload, "periodicHours")));
                    if let Some(days) = payload.get("weekDays").and_then(|v| v.as_array()) {
                        let s = days.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(",");
                        body.insert("restartWeek".into(), json!(s));
                    }
                }
                let r = self.cgi_post(transport, cmd::RESTART_SCHED, Value::Object(body), 15000, false)?;
                let ok = r.get("success").and_then(|v| v.as_bool()) == Some(true);
                let state = self.read_restart(transport).ok();
                Ok(serde_json::to_string(&ApiEnvelope {
                    ok,
                    error_code: if ok { None } else { Some("WRITE_FAILED".into()) },
                    message: if ok { "定时重启已保存".into() } else { "保存失败".into() },
                    data: state,
                })
                .unwrap())
            }
            "fotaCheck" => {
                let cur = first_str(&[(&self.static_device, "fake_version"), (&self.static_device, "real_fwversion")]);
                let fota_cfg = self.cgi_get(transport, cmd::FOTA_SETTINGS, json!({})).unwrap_or(json!({}));
                let res = self.cgi_get(transport, cmd::FOTA_CHECK, json!({}))?;
                let latest = first_str(&[(&res, "ver"), (&res, "realver")]);
                let has_update = !latest.is_empty() && !cur.is_empty() && latest != cur;
                let msg = if has_update {
                    format!("发现新版本 {}，请前往设备 Web 页升级", latest)
                } else {
                    "当前已是最新版本".into()
                };
                Ok(serde_json::to_string(&ApiEnvelope::ok(
                    FotaState {
                        current_version: cur,
                        latest_version: latest,
                        has_update,
                        auto_check: jstr(&fota_cfg, "fotaSwitch") == "1",
                        message: msg,
                    },
                    "已检查固件更新",
                ))
                .unwrap())
            }
            "at" => {
                let command = jstr(payload, "command");
                if !command.to_ascii_uppercase().starts_with("AT") {
                    return Ok(serde_json::to_string(&ApiEnvelope::<String>::err("INVALID", "AT 指令必须以 AT 开头")).unwrap());
                }
                let res = self.cgi_post(
                    transport,
                    cmd::AT,
                    json!({ "atInfo": encode_utf8_b64(&command) }),
                    20000,
                    true,
                )?;
                let ok = jstr(&res, "message") == "success";
                let output = jstr(&res, "flag");
                Ok(serde_json::to_string(&ApiEnvelope {
                    ok,
                    error_code: if ok { None } else { Some("AT_ERROR".into()) },
                    message: if ok { "执行成功".into() } else { jstr(&res, "message") },
                    data: Some(output),
                })
                .unwrap())
            }
            "reboot" => {
                let _ = self.cgi_post(transport, cmd::REBOOT, json!({ "rebootType": 2 }), 30000, true)?;
                Ok(serde_json::to_string(&ApiEnvelope::ok(json!({}), "重启指令已发送，请等待约 1 分钟")).unwrap())
            }
            "networkConfig" => {
                let d = self.read_network_config(transport);
                Ok(serde_json::to_string(&ApiEnvelope::ok(d, "已读取网络配置")).unwrap())
            }
            "setMobileNet" => {
                let field = jstr(payload, "field");
                let on = if payload.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false) { "1" } else { "0" };
                let (cmd_id, body, label) = match field.as_str() {
                    "dialMode" => (cmd::SET_DIAL, json!({ "dialMode": on }), "移动数据"),
                    "roamingEnable" => (cmd::SET_ROAMING, json!({ "roamingEnable": on }), "数据漫游"),
                    "flightMode" => (cmd::SET_FLIGHT_CA, json!({ "flightMode": on }), "飞行模式"),
                    "nrCA" => (cmd::SET_FLIGHT_CA, json!({ "nrCA": on }), "5G CA"),
                    "lteCA" => (cmd::SET_FLIGHT_CA, json!({ "lteCA": on }), "4G CA"),
                    _ => return Ok(serde_json::to_string(&ApiEnvelope::<Value>::err("INVALID", "未知开关")).unwrap()),
                };
                let r = self.cgi_post(transport, cmd_id, body, 15000, false)?;
                let ok = r.get("success").and_then(|v| v.as_bool()) == Some(true);
                let updated = self.read_network_config(transport);
                Ok(serde_json::to_string(&ApiEnvelope {
                    ok,
                    error_code: if ok { None } else { Some("WRITE_FAILED".into()) },
                    message: if ok { format!("{}已{}", label, if on == "1" { "开启" } else { "关闭" }) } else { format!("{}设置失败", label) },
                    data: Some(updated),
                })
                .unwrap())
            }
            "redial" => {
                let r = self.cgi_post(transport, cmd::REDIAL, json!({}), 20000, false)?;
                let ok = r.get("success").and_then(|v| v.as_bool()) == Some(true);
                Ok(serde_json::to_string(&if ok {
                    ApiEnvelope::ok(json!({}), "已发起重新拨号")
                } else {
                    ApiEnvelope::<Value>::err("WRITE_FAILED", "重新拨号失败")
                })
                .unwrap())
            }
            "saveApnBase" => {
                let mtu_raw = jstr(payload, "apnMtu");
                let pdp_raw = jstr(payload, "pdpType");
                let body = json!({
                    "subcmd": 3,
                    "apnNatName": if payload.get("apnNat").and_then(|v| v.as_bool()).unwrap_or(true) { "1" } else { "0" },
                    "apnMTU": if mtu_raw.is_empty() { "1500".into() } else { mtu_raw },
                    "selectType": if pdp_raw.is_empty() { "IPV4V6".into() } else { pdp_raw },
                });
                let r = self.cgi_post(transport, cmd::MAIN_APN, body, 20000, false)?;
                let ok = r.get("success").and_then(|v| v.as_bool()) == Some(true);
                let updated = self.read_network_config(transport);
                Ok(serde_json::to_string(&ApiEnvelope {
                    ok,
                    error_code: if ok { None } else { Some("WRITE_FAILED".into()) },
                    message: if ok { "APN / 协议配置已保存".into() } else { "APN 保存失败".into() },
                    data: Some(updated),
                })
                .unwrap())
            }
            "saveDhcp" => {
                let existing = self.cgi_get(transport, cmd::DHCP_SETTINGS, json!({})).unwrap_or(json!({}));
                let mut map = match existing {
                    Value::Object(m) => m,
                    _ => serde_json::Map::new(),
                };
                for k in ["cmd", "success", "method", "sessionId", "token", "message"] {
                    map.remove(k);
                }
                for (src, dst) in [
                    ("lanIp", "lanIp"),
                    ("netMask", "netMask"),
                    ("mainDns", "main_dns"),
                    ("viceDns", "vice_dns"),
                    ("ipBegin", "ipBegin"),
                    ("ipEnd", "ipEnd"),
                    ("expireTime", "expireTime"),
                    ("ipv6Mode", "ipv6_mode"),
                ] {
                    if payload.get(src).is_some() {
                        map.insert(dst.into(), json!(jstr(payload, src)));
                    }
                }
                if let Some(en) = payload.get("dhcpServer").and_then(|v| v.as_bool()) {
                    map.insert("dhcpServer".into(), json!(if en { "1" } else { "0" }));
                }
                let r = self.cgi_post(transport, cmd::DHCP_SETTINGS, Value::Object(map), 20000, false)?;
                let ok = r.get("success").and_then(|v| v.as_bool()) == Some(true);
                let updated = self.read_network_config(transport);
                Ok(serde_json::to_string(&ApiEnvelope {
                    ok,
                    error_code: if ok { None } else { Some("WRITE_FAILED".into()) },
                    message: if ok { "LAN / DHCP 设置已保存".into() } else { "LAN / DHCP 保存失败".into() },
                    data: Some(updated),
                })
                .unwrap())
            }
            "saveIpPassthrough" => {
                let en = payload.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false);
                let body = if en {
                    let mode_raw = jstr(payload, "mode");
                    json!({
                        "ipPassSwitch": "1",
                        "mode": if mode_raw.is_empty() { "0".into() } else { mode_raw },
                        "mac": jstr(payload, "mac"),
                    })
                } else {
                    json!({ "ipPassSwitch": "0" })
                };
                let r = self.cgi_post(transport, cmd::IP_PASSTHROUGH, body, 25000, false)?;
                let ok = r.get("success").and_then(|v| v.as_bool()) == Some(true);
                let updated = self.read_network_config(transport);
                Ok(serde_json::to_string(&ApiEnvelope {
                    ok,
                    error_code: if ok { None } else { Some("WRITE_FAILED".into()) },
                    message: if ok { "IP 直通设置已提交".into() } else { "IP 直通设置失败".into() },
                    data: Some(updated),
                })
                .unwrap())
            }
            "saveUpnp" => {
                let on = if payload.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false) { "1" } else { "0" };
                let r = self.cgi_post(transport, cmd::UPNP, json!({ "upnpSwitch": on }), 15000, false)?;
                let ok = r.get("success").and_then(|v| v.as_bool()) == Some(true);
                let updated = self.read_network_config(transport);
                Ok(serde_json::to_string(&ApiEnvelope {
                    ok,
                    error_code: if ok { None } else { Some("WRITE_FAILED".into()) },
                    message: if ok { format!("UPnP 已{}", if on == "1" { "开启" } else { "关闭" }) } else { "UPnP 保存失败".into() },
                    data: Some(updated),
                })
                .unwrap())
            }
            "saveDmz" => {
                let en = if payload.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false) { "1" } else { "0" };
                let body = json!({
                    "subcmd": 6,
                    "success": true,
                    "enabled": en,
                    "ip": jstr(payload, "ip"),
                });
                let r = self.raw_cgi_cmd(transport, json!(172), "POST", body, 15000, true)?;
                self.refresh_csrf(transport);
                let ok = r.get("success").and_then(|v| v.as_bool()) == Some(true);
                let updated = self.read_network_config(transport);
                Ok(serde_json::to_string(&ApiEnvelope {
                    ok,
                    error_code: if ok { None } else { Some("WRITE_FAILED".into()) },
                    message: if ok { "DMZ 设置已保存".into() } else { "DMZ 保存失败".into() },
                    data: Some(updated),
                })
                .unwrap())
            }
            "saveRemoteWeb" => {
                let body = json!({
                    "remotePort": jstr(payload, "httpPort"),
                    "remoteHttpsPort": jstr(payload, "httpsPort"),
                });
                let r = self.cgi_post(transport, cmd::REMOTE_WEB, body, 15000, false)?;
                let ok = r.get("success").and_then(|v| v.as_bool()) == Some(true);
                let updated = self.read_network_config(transport);
                Ok(serde_json::to_string(&ApiEnvelope {
                    ok,
                    error_code: if ok { None } else { Some("WRITE_FAILED".into()) },
                    message: if ok { "远程管理端口已保存".into() } else { "端口保存失败".into() },
                    data: Some(updated),
                })
                .unwrap())
            }
            "pingStart" => {
                let target = jstr(payload, "target");
                let times = jstr(payload, "count");
                let body = json!({
                    "pingTimes": if times.is_empty() { "4".into() } else { times },
                    "url": target,
                    "subcmd": 0,
                });
                let r = self.cgi_post(transport, cmd::PING_CTRL, body, 12000, true)?;
                let ok = r.get("success").and_then(|v| v.as_bool()) == Some(true);
                Ok(serde_json::to_string(&if ok {
                    ApiEnvelope::ok(json!({}), "Ping 已开始")
                } else {
                    ApiEnvelope::<Value>::err("PING_FAILED", "启动 Ping 失败")
                })
                .unwrap())
            }
            "pingStop" => {
                let _ = self.cgi_post(transport, cmd::PING_CTRL, json!({ "pingTimes": 0, "url": "", "subcmd": 0 }), 8000, true);
                Ok(serde_json::to_string(&ApiEnvelope::ok(json!({}), "Ping 已停止")).unwrap())
            }
            "pingPoll" => {
                let body = json!({
                    "cmd": cmd::PING_RESULT,
                    "method": "GET",
                    "sessionId": self.session_id,
                    "url": "1",
                    "subcmd": 168,
                })
                .to_string();
                let resp = transport.execute("POST", &self.url(), JSON_CT, &body, 8000)?;
                let raw = resp.body.trim().to_string();
                let output = if raw.contains("\"success\"") {
                    String::new()
                } else {
                    raw
                };
                let lower = output.to_ascii_lowercase();
                let done = lower.contains("ping statistics")
                    || lower.starts_with("connect")
                    || lower.starts_with("ping:");
                Ok(serde_json::to_string(&ApiEnvelope::ok(json!({ "output": output, "done": done }), "")).unwrap())
            }
            _ => Ok(serde_json::to_string(&ApiEnvelope::<Value>::err("UNSUPPORTED", format!("不支持的操作：{}", action))).unwrap()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::HttpResponse;
    use std::cell::RefCell;

    struct MockZlt {
        calls: RefCell<Vec<Value>>,
    }

    impl HttpTransport for MockZlt {
        fn execute(&self, _method: &str, _url: &str, _ct: &str, body: &str, _timeout: u64) -> Result<HttpResponse, CoreError> {
            let req: Value = serde_json::from_str(body).unwrap();
            let c = jstr(&req, "cmd");
            self.calls.borrow_mut().push(req.clone());
            let resp = match c.as_str() {
                cmd::INIT => json!({ "success": true, "cmd": 1008, "board_type": "ZLT X300 GT" }),
                cmd::LOGIN_TOKEN => json!({ "success": true, "cmd": 232, "token": "tok_test" }),
                cmd::LOGIN => {
                    let expected = sha256_hex("tok_testadmin");
                    if jstr(&req, "username") == "root" && jstr(&req, "passwd") == expected {
                        json!({ "success": true, "cmd": 100, "sessionId": "sid_1" })
                    } else {
                        json!({ "success": false, "cmd": 100, "login_fail": "fail", "login_times": "1" })
                    }
                }
                cmd::CSRF_TOKEN => json!({ "success": true, "cmd": 233, "token": "csrf_99" }),
                cmd::DEVICE_INFO => json!({ "success": true, "board_type": "ZLT X300 GT", "fake_version": "3.02.3", "hwversion": "7.823.908" }),
                cmd::CONFIG => json!({ "success": true }),
                cmd::LOOP => json!({ "success": true, "ssid2G": "X300-2.4G", "ssid5G": "X300-5G", "ssid6G": "X300-6G" }),
                cmd::STATUS => json!({
                    "success": true,
                    "cpu_usage": "31.3",
                    "memory": "1000000,100000,150000,250000",
                    "uptime": "3600",
                    "temp_list": [{ "t0": "56300" }],
                    "dl_mon_flow": "403865",
                    "ul_mon_flow": "21248",
                    "day_dl_flow": "6700",
                    "nr_info": ["504990,809,-71,-19,-8"]
                }),
                cmd::NETWORK_INFO => json!({
                    "success": true,
                    "network_operator": "China Mobile",
                    "network_type_str": "5G+(SA)",
                    "BAND_5G": "41+79",
                    "DL_BANDWIDTH_5G": "100+100",
                    "FREQ_5G": "504990+721824",
                    "PCI_5G": "238+297",
                    "RSRP_5G": "-38",
                    "RSRQ_5G": "-11",
                    "SINR_5G": "30",
                    "RSSI_5G": "-27",
                    "rank_5g": "4",
                    "CQI_5G": "15"
                }),
                cmd::ROUTER_INFO => json!({ "success": true, "wan_ip": "10.1.11.52", "wan_rx_bytes": "1048576", "wan_tx_bytes": "262144" }),
                cmd::CLIENTS => json!({
                    "success": true,
                    "dhcp_list_info": [{ "hostname": "Pixel 9", "mac": "aa:bb:cc:dd:ee:ff", "ip": "192.168.0.10", "interface": "wifi" }],
                    "wlan6g_wifi_info": [{ "mac": "aa:bb:cc:dd:ee:ff", "ip": "192.168.0.10", "rssi": "-42", "txrate": "2882", "rxrate": "2401" }]
                }),
                cmd::BANDS => json!({
                    "success": true,
                    "all_band_5g": encode_hex_bands(&[1, 3, 5, 7, 8, 20, 28, 38, 40, 41, 77, 78, 79]),
                    "all_band_4g": encode_hex_bands(&[1, 3, 5, 7, 8, 20, 28, 32, 34, 38, 39, 40, 41, 42]),
                    "band_5g_switch": "1",
                    "band_5g_mask": encode_hex_bands(&[41, 78, 79]),
                    "band_4g_switch": "0",
                    "band_4g_mask": "0"
                }),
                cmd::SMS_LIST => {
                    let old = encode_utf8_b64("1 1 10086 2026/12/19 08:00:00 Older message");
                    let mid = encode_utf8_b64("2 0 10086 2026/12/29 12:00:00 【移动】验证码：884422");
                    let new = encode_utf8_b64("3 0 10086 2026/12/29 13:30:00 Latest alert");
                    json!({ "success": true, "sms_list": format!("{},{},{}", old, mid, new), "sms_unread": "2" })
                }
                cmd::SIM_SWITCH => json!({ "success": true, "current_card_type": "0", "current_card_cfg_mode": "0" }),
                cmd::ESIM_INFO => json!({ "success": true, "esim_status": "0" }),
                cmd::ESIM_LIST => json!({ "success": true, "list": [] }),
                cmd::ESIM_URL => json!({ "success": true, "esimUrl": "https://smdp.example.com" }),
                cmd::NET_CONFIG => json!({
                    "success": true,
                    "dialMode": "1",
                    "roamingEnable": "1",
                    "flightMode": "0",
                    "nrCA": "1",
                    "lteCA": "1"
                }),
                cmd::MAIN_APN => json!({ "success": true, "selectType": "IPV4V6", "apnNatName": "1", "apnMTU": "1500" }),
                cmd::DHCP_SETTINGS => json!({
                    "success": true,
                    "lanIp": "192.168.0.1",
                    "netMask": "255.255.255.0",
                    "dhcpServer": "1",
                    "main_dns": "223.5.5.5",
                    "vice_dns": "119.29.29.29",
                    "ipBegin": "192.168.0.100",
                    "ipEnd": "192.168.0.200",
                    "expireTime": "24h",
                    "ipv6_mode": "0"
                }),
                cmd::IP_PASSTHROUGH => json!({ "success": true, "ipPassSwitch": "0", "mode": "0", "mac": "" }),
                cmd::UPNP => json!({ "success": true, "upnpSwitch": "1" }),
                cmd::REMOTE_WEB => json!({ "success": true, "remotePort": "80", "remoteHttpsPort": "443" }),
                cmd::WIFI_STATUS => json!({ "success": true, "wifiStatus": "1" }),
                cmd::WIFI_5G => json!({
                    "success": true,
                    "ssid": encode_utf8_b64("X300-5G"),
                    "wifiOpen": "1",
                    "broadcast": "1",
                    "authenticationType": "WPA2-PSK",
                    "wifiIsolate": "0",
                    "wifiSames": "0",
                    "wifi5Channel": "36"
                }),
                cmd::AT => json!({ "success": true, "message": "success", "flag": "OK\r\n" }),
                _ => json!({ "success": true }),
            };
            Ok(HttpResponse {
                status: 200,
                body: format!("prefix{}", resp),
            })
        }
    }

    #[test]
    fn zlt_full_flow_connect_sample_sms_otp_clients_esim() {
        let mock = MockZlt { calls: RefCell::new(Vec::new()) };
        assert!(detect(&mock, "http://192.168.0.1"));
        let mut engine = ZltEngine::new("http://192.168.0.1");
        let snap = engine.connect(&mock, "root", "admin").unwrap();
        assert_eq!(snap.family, "zlt");
        assert_eq!(snap.rf.rat_mode, "5G-A");
        assert_eq!(snap.rf.ca_summary, "DL 200MHz · 2CC");
        assert_eq!(snap.rf.score, Some(10.0));
        assert_eq!(snap.system.ram_pct, Some(75.0));
        assert_eq!(snap.system.temp_c, Some(56.3));
        assert_eq!(snap.neighbors.len(), 1);
        assert_eq!(snap.neighbors[0].band, "N41");
        assert_eq!(snap.neighbors[0].band_note, "同频");
        assert_eq!(snap.client_count, 1);

        let radio_json = engine.execute(&mock, "radioControls", &json!({})).unwrap();
        let radio_env: Value = serde_json::from_str(&radio_json).unwrap();
        assert_eq!(radio_env["data"]["bands"]["isLocked"], true);
        assert_eq!(radio_env["data"]["bands"]["nrSupported"].as_array().unwrap().len(), 13);
        assert_eq!(radio_env["data"]["bands"]["lteSupported"].as_array().unwrap().len(), 14);
        assert_eq!(radio_env["data"]["bands"]["nrSelected"], json!([41, 78, 79]));

        let sms_json = engine.execute(&mock, "smsList", &json!({})).unwrap();
        let sms_env: Value = serde_json::from_str(&sms_json).unwrap();
        assert_eq!(sms_env["data"]["inbox"][0]["rawId"], "3");
        assert_eq!(sms_env["data"]["inbox"][1]["otpCode"], "884422");
        assert_eq!(sms_env["data"]["inbox"][2]["rawId"], "1");
        let read_json = engine.execute(&mock, "smsRead", &json!({ "rawIds": ["2", "3"] })).unwrap();
        let read_env: Value = serde_json::from_str(&read_json).unwrap();
        assert_eq!(read_env["ok"], true);

        let cli_json = engine.execute(&mock, "clients", &json!({})).unwrap();
        assert!(cli_json.contains("6G Wi-Fi") && cli_json.contains("2882"));

        let esim_json = engine.execute(&mock, "esimRead", &json!({})).unwrap();
        let esim_env: Value = serde_json::from_str(&esim_json).unwrap();
        assert_eq!(esim_env["data"]["status"], "sim");
        assert!(esim_json.contains("smdp.example.com"));

        let nc_json = engine.execute(&mock, "networkConfig", &json!({})).unwrap();
        let nc_env: Value = serde_json::from_str(&nc_json).unwrap();
        assert_eq!(nc_env["data"]["dialMode"], true);
        assert_eq!(nc_env["data"]["nrCa"], true);
        assert_eq!(nc_env["data"]["pdpType"], "IPV4V6");
        assert_eq!(nc_env["data"]["lanIp"], "192.168.0.1");
        assert_eq!(nc_env["data"]["mainDns"], "223.5.5.5");
        assert_eq!(nc_env["data"]["upnpEnabled"], true);
        assert_eq!(nc_env["data"]["remoteHttpPort"], "80");

        // Verify wrong password fails with AUTH_REJECTED
        let mut bad = ZltEngine::new("http://192.168.0.1");
        let err = bad.connect(&mock, "root", "wrong").unwrap_err();
        assert_eq!(err.code(), "AUTH_REJECTED");
    }

    #[test]
    fn zlt_lte_lock_infers_band_and_wifi_save_checks_status_and_subcmd() {
        let mock = MockZlt { calls: RefCell::new(Vec::new()) };
        let mut engine = ZltEngine::new("http://192.168.0.1");
        let _ = engine.connect(&mock, "root", "admin").unwrap();
        mock.calls.borrow_mut().clear();

        let lock_res: Value = serde_json::from_str(
            &engine.execute(&mock, "lockCell", &json!({ "rat": "lte", "pci": "123", "arfcn": "1650" })).unwrap()
        ).unwrap();
        assert_eq!(lock_res["ok"], true);
        let lock_call = mock.calls.borrow().iter().find(|c| jstr(c, "cmd") == cmd::CELL_LOCK).cloned().unwrap();
        assert_eq!(jstr(&lock_call, "bandValue"), "3");

        mock.calls.borrow_mut().clear();
        let wifi_res: Value = serde_json::from_str(
            &engine.execute(&mock, "wifiSave", &json!({ "key": "5g", "ssid": "New5G", "enabled": true, "hidden": false })).unwrap()
        ).unwrap();
        assert_eq!(wifi_res["ok"], true);
        let calls = mock.calls.borrow();
        assert!(calls.iter().any(|c| jstr(c, "cmd") == cmd::WIFI_STATUS));
        let save_call = calls.iter().find(|c| jstr(c, "cmd") == cmd::WIFI_5G && jstr(c, "method") == "POST").unwrap();
        assert_eq!(save_call.get("subcmd").and_then(|v| v.as_i64()), Some(0));
        assert_eq!(jstr(save_call, "authenticationType"), "WPA2-PSK");
        assert_eq!(decode_utf8_b64(&jstr(save_call, "ssid")), "New5G");
    }
}
