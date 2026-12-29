use once_cell::sync::Lazy;
use regex_lite::Regex;
use serde_json::{json, Value};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::model::*;
use crate::session::DeviceEngine;
use crate::transport::{CoreError, HttpTransport};
use crate::util::*;

const LUCI_LOGIN: &str = "/cgi-bin/luci/";
const CMODEM_PAGE: &str = "/cgi-bin/luci/admin/modem/cmodem";
const CMODEM_API: &str = "/cgi-bin/luci/admin/modem/cmodem/api?method=";
const CMODEM_STATIC: &str = "/luci-static/resources/view/modem/cmodem-home.js";
const UBUS_PATH: &str = "/ubus/";
const FORM_CT: &str = "application/x-www-form-urlencoded; charset=UTF-8";
const JSON_CT: &str = "application/json";

const NR_BW_MAP: [f64; 15] = [
    5.0, 10.0, 15.0, 20.0, 25.0, 30.0, 40.0, 50.0, 60.0, 80.0, 90.0, 100.0, 200.0, 400.0, 70.0,
];
const LTE_BW_MAP: [f64; 6] = [1.4, 3.0, 5.0, 10.0, 15.0, 20.0];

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

fn first_obj(v: &Value) -> Value {
    match v {
        Value::Array(arr) => arr.first().cloned().unwrap_or_else(|| json!({})),
        Value::Object(_) => v.clone(),
        _ => json!({}),
    }
}

fn valid_signal(kind: &str, vals: &[Option<f64>]) -> Option<f64> {
    for opt in vals {
        if let Some(n) = *opt {
            if !n.is_finite() {
                continue;
            }
            let ok = match kind {
                "sinr" => (-50.0..=50.0).contains(&n),
                "rsrp" => (-180.0..0.0).contains(&n),
                "rssi" => (-140.0..0.0).contains(&n),
                _ => (-50.0..0.0).contains(&n),
            };
            if ok {
                return Some(n);
            }
        }
    }
    None
}

fn num_from(v: &Value, key: &str) -> Option<f64> {
    match v.get(key) {
        Some(Value::Number(n)) => n.as_f64().filter(|x| x.is_finite()),
        Some(Value::String(s)) => parse_num(s),
        _ => None,
    }
}

fn parse_bw_mhz(rat: &str, v: Option<&Value>) -> Option<f64> {
    let val = v?;
    let raw_s = match val {
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.trim().to_string(),
        _ => return None,
    };
    if raw_s.is_empty() {
        return None;
    }
    if let Ok(idx) = raw_s.parse::<usize>() {
        if rat == "nr" {
            if let Some(&mhz) = NR_BW_MAP.get(idx) {
                return Some(mhz);
            }
        } else if let Some(&mhz) = LTE_BW_MAP.get(idx) {
            return Some(mhz);
        }
    }
    parse_num(&raw_s).filter(|&x| x > 0.0)
}

fn parse_band_list(raw: &str) -> Vec<u16> {
    let mut out: Vec<u16> = raw
        .split(|c: char| c == '/' || c == ',' || c.is_whitespace())
        .filter_map(|part| {
            let cleaned = part.trim().trim_start_matches(['B', 'b', 'N', 'n']);
            cleaned.parse::<u16>().ok().filter(|&b| b >= 1 && b <= 1024)
        })
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

fn format_band_list(bands: &[u16]) -> String {
    let mut sorted = bands.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    sorted
        .iter()
        .map(|b| b.to_string())
        .collect::<Vec<_>>()
        .join("/")
}

fn parse_cpu_counters(raw: &str) -> Option<Vec<u64>> {
    let line = raw
        .lines()
        .find(|l| l.starts_with("cpu ") || l.starts_with("cpu\t"))?;
    let mut nums: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .take(8)
        .filter_map(|s| s.parse::<u64>().ok())
        .collect();
    if nums.len() < 4 {
        return None;
    }
    while nums.len() < 8 {
        nums.push(0);
    }
    Some(nums)
}

fn calc_cpu_pct(prev: &[u64], curr: &[u64]) -> Option<f64> {
    if prev.len() < 8 || curr.len() < 8 {
        return None;
    }
    let mut total = 0u64;
    for i in 0..8 {
        if curr[i] < prev[i] {
            return None;
        }
        total = total.saturating_add(curr[i] - prev[i]);
    }
    if total == 0 {
        return None;
    }
    let idle = (curr[3] - prev[3]).saturating_add(curr[4] - prev[4]);
    let pct = (total.saturating_sub(idle) as f64 / total as f64 * 100.0).clamp(0.0, 100.0);
    Some((pct * 10.0).round() / 10.0)
}

fn has_luci_password_form(html: &str) -> bool {
    html.contains("name=\"luci_password\"") || html.contains("name='luci_password'")
}

fn air6_rat_options() -> Vec<RatOption> {
    vec![
        ("21", "自动（3G / 4G / 5G）"),
        ("19", "4G + 5G"),
        ("15", "仅 5G"),
        ("3", "仅 4G"),
        ("1", "仅 3G"),
    ]
    .into_iter()
    .map(|(v, l)| RatOption {
        value: v.into(),
        label: l.into(),
    })
    .collect()
}

fn carrier_key(value: &str, radio: &str) -> String {
    static RE: Lazy<Regex> =
        Lazy::new(|| Regex::new(r"(?i)^(?:(NR5G|NR|LTE)[\s_-]*)?(PCC|SCC)[\s_-]*(\d+)?$").unwrap());
    let Some(cap) = RE.captures(value.trim()) else {
        return String::new();
    };
    let role = cap.get(2).map(|m| m.as_str().to_ascii_uppercase()).unwrap_or_default();
    let idx = cap.get(3).map(|m| m.as_str()).unwrap_or("");
    if role == "SCC" && idx.is_empty() {
        return String::new();
    }
    let rat = cap
        .get(1)
        .map(|m| m.as_str().to_ascii_uppercase().replace("NR5G", "NR"))
        .unwrap_or_else(|| radio.to_ascii_uppercase());
    if role == "SCC" {
        format!("{}:SCC{}", rat, idx.parse::<u32>().unwrap_or(0))
    } else {
        format!("{}:PCC", rat)
    }
}

fn find_carrier_sub<'a>(items: &'a [Value], radio: &str, label: &str, fallback_idx: usize) -> Value {
    let tag = |c: &Value| {
        first_str(&[
            (c, "nr5g_cc_type"),
            (c, "lte_cc_type"),
            (c, "cc_type"),
        ])
    };
    if items.iter().any(|c| !tag(c).is_empty()) {
        let target = carrier_key(label, radio);
        if !target.is_empty() {
            if let Some(hit) = items.iter().find(|c| carrier_key(&tag(c), radio) == target) {
                return hit.clone();
            }
        }
        return json!({});
    }
    items.get(fallback_idx).cloned().unwrap_or_else(|| json!({}))
}

fn parse_rates(tp: &Value, lcd: &Value, mac: &Value, rat: &str) -> (f64, f64) {
    let order: [&str; 2] = if rat.to_ascii_uppercase().contains("NR") {
        ["nr_throughput_info", "lte_throughput_info"]
    } else {
        ["lte_throughput_info", "nr_throughput_info"]
    };
    let tp_obj = order
        .iter()
        .find_map(|k| {
            let v = first_obj(tp.get(*k).unwrap_or(&Value::Null));
            if v.as_object().map(|m| !m.is_empty()).unwrap_or(false) { Some(v) } else { None }
        })
        .unwrap_or_else(|| json!({}));

    let mac_valid = jstr(mac, "source") == "edmfapp";
    let mac_obj = mac.get("mac_throughput_info").unwrap_or(&Value::Null);

    let pick = |field: &str| -> f64 {
        if mac_valid {
            if let Some(bps) = num_from(mac_obj, field).filter(|&x| x >= 0.0) {
                return (bps / 8000.0 * 10.0).round() / 10.0;
            }
        }
        let cands = [num_from(lcd, field), num_from(&tp_obj, field)];
        let valid: Vec<f64> = cands.into_iter().flatten().filter(|&x| x >= 0.0).collect();
        let bps = valid
            .iter()
            .copied()
            .find(|&x| x > 0.0)
            .or_else(|| valid.first().copied())
            .unwrap_or(0.0);
        (bps / 8000.0 * 10.0).round() / 10.0
    };

    (pick("mac_throughput_dl"), pick("mac_throughput_ul"))
}

fn format_rat_label(raw_rat: &str, carriers: &[CarrierInfo]) -> String {
    let upper = raw_rat.to_ascii_uppercase();
    let nr_carriers: Vec<&CarrierInfo> = carriers.iter().filter(|c| c.rat == "nr").collect();
    let nr_dl_sum: f64 = nr_carriers.iter().filter_map(|c| c.dl_mhz).sum();
    if upper == "OTHERS" {
        return "未注册".into();
    }
    if upper.contains("NR") || !nr_carriers.is_empty() {
        if nr_carriers.len() >= 2 || nr_dl_sum >= 120.0 {
            return "5G-A".into();
        }
        return "5G".into();
    }
    if upper.contains("LTE") {
        return "4G".into();
    }
    if upper.contains("UMTS") || upper.contains("WCDMA") {
        return "3G".into();
    }
    if upper.contains("GSM") {
        return "2G".into();
    }
    if !carriers.is_empty() {
        "4G".into()
    } else {
        "5G".into()
    }
}

fn modulation_text(raw: &str) -> String {
    match raw.trim() {
        "" | "-" => String::new(),
        "0" => "BPSK".into(),
        "1" => "QPSK".into(),
        "2" => "16QAM".into(),
        "3" => "64QAM".into(),
        "4" => "256QAM".into(),
        other => other.to_string(),
    }
}

/// SoftBank Air6 (OpenWrt / LuCI `cmodem`) adapter.
pub fn detect(transport: &dyn HttpTransport, host: &str) -> bool {
    let base = host.trim_end_matches('/');
    let static_url = format!("{}{}", base, CMODEM_STATIC);
    if let Ok(resp) = transport.execute("GET", &static_url, "", "", 2500) {
        if resp.status == 200
            && resp.body.contains("get_device_info")
            && resp.body.contains("admin/modem/cmodem/api")
        {
            return true;
        }
    }
    let login_url = format!("{}{}", base, LUCI_LOGIN);
    if let Ok(resp) = transport.execute("GET", &login_url, "", "", 2500) {
        let lower = resp.body.to_ascii_lowercase();
        if (resp.status == 200 || resp.status == 302 || resp.status == 303)
            && lower.contains("luci_password")
            && lower.contains("luci")
        {
            return true;
        }
    }
    false
}

pub struct Air6Engine {
    host: String,
    ubus_sid: String,
    csrf_token: String,
    static_device: Value,
    static_at_ms: u64,
    board_cache: Value,
    last_cpu: Option<Vec<u64>>,
    mac_available: bool,
    last_rat: String,
    sms_unread: usize,
}

impl Air6Engine {
    pub fn new(host: &str) -> Self {
        Self {
            host: host.trim_end_matches('/').to_string(),
            ubus_sid: String::new(),
            csrf_token: String::new(),
            static_device: json!({}),
            static_at_ms: 0,
            board_cache: json!({}),
            last_cpu: None,
            mac_available: false,
            last_rat: String::new(),
            sms_unread: 0,
        }
    }

    fn reset_caches(&mut self) {
        self.ubus_sid.clear();
        self.csrf_token.clear();
        self.static_device = json!({});
        self.static_at_ms = 0;
        self.board_cache = json!({});
        self.last_cpu = None;
        self.mac_available = false;
        self.last_rat.clear();
        self.sms_unread = 0;
    }

    fn parse_api_response(method: &str, status: i32, body: &str) -> Result<Value, CoreError> {
        if matches!(status, 401 | 403 | 302 | 303) {
            return Err(CoreError::SessionExpired("Air6 登录已失效，请重新登录".into()));
        }
        if !(200..300).contains(&status) {
            return Err(CoreError::Network(format!("Air6 请求失败（HTTP {}）", status)));
        }
        let parsed: Value = match serde_json::from_str(slice_json_prefix(body)) {
            Ok(v) => v,
            Err(_) => {
                if has_luci_password_form(body) || body.contains("luci_password") {
                    return Err(CoreError::SessionExpired("Air6 登录已失效，请重新登录".into()));
                }
                return Err(CoreError::Protocol("Air6 返回了非 JSON 数据".into()));
            }
        };
        if !parsed.is_object() && !parsed.is_array() {
            return Err(CoreError::Protocol("Air6 响应不完整".into()));
        }
        if !parsed.is_object() {
            return Ok(parsed);
        }
        if let Some(code) = parsed.get("code").and_then(|c| {
            c.as_i64().or_else(|| c.as_str().and_then(|s| s.parse::<i64>().ok()))
        }) {
            if code == 401 || code == 403 {
                return Err(CoreError::SessionExpired("Air6 登录已失效，请重新登录".into()));
            }
            if code != 200 {
                return Err(CoreError::Protocol(format!(
                    "Air6 接口未完成：{}（{}）",
                    method, code
                )));
            }
        }
        let res_str = jstr(&parsed, "result").to_ascii_lowercase();
        if res_str == "error" || res_str == "failed"
            || parsed.get("success").and_then(|v| v.as_bool()) == Some(false)
        {
            return Err(CoreError::Protocol(format!("Air6 操作失败：{}", method)));
        }
        Ok(parsed)
    }

    fn api_get(&self, transport: &dyn HttpTransport, method: &str, timeout_ms: u64) -> Result<Value, CoreError> {
        let url = format!("{}{}{}", self.host, CMODEM_API, url_encode(method));
        let resp = transport.execute("GET", &url, "", "", timeout_ms)?;
        Self::parse_api_response(method, resp.status, &resp.body)
    }

    fn api_post_form(
        &self,
        transport: &dyn HttpTransport,
        method: &str,
        pairs: &[(&str, String)],
        timeout_ms: u64,
    ) -> Result<Value, CoreError> {
        let url = format!("{}{}{}", self.host, CMODEM_API, url_encode(method));
        let body = pairs
            .iter()
            .map(|(k, v)| format!("{}={}", url_encode(k), url_encode(v)))
            .collect::<Vec<_>>()
            .join("&");
        let resp = transport.execute("POST", &url, FORM_CT, &body, timeout_ms)?;
        Self::parse_api_response(method, resp.status, &resp.body)
    }

    fn api_post_payload(
        &self,
        transport: &dyn HttpTransport,
        method: &str,
        payload: &Value,
        timeout_ms: u64,
    ) -> Result<Value, CoreError> {
        let pairs = [("payload", payload.to_string())];
        self.api_post_form(transport, method, &pairs, timeout_ms)
    }

    fn api_post_payload_with_token(
        &mut self,
        transport: &dyn HttpTransport,
        method: &str,
        payload: &Value,
        timeout_ms: u64,
    ) -> Result<Value, CoreError> {
        let tok = self.ensure_csrf_token(transport).unwrap_or_default();
        if tok.is_empty() {
            self.api_post_payload(transport, method, payload, timeout_ms)
        } else {
            let pairs = [("token", tok), ("payload", payload.to_string())];
            self.api_post_form(transport, method, &pairs, timeout_ms)
        }
    }

    fn optional_get(&self, transport: &dyn HttpTransport, method: &str) -> Result<Value, CoreError> {
        match self.api_get(transport, method, 8000) {
            Ok(v) => Ok(v),
            Err(e @ CoreError::SessionExpired(_)) | Err(e @ CoreError::AuthRejected(_)) => Err(e),
            Err(_) => Ok(json!({})),
        }
    }

    fn ensure_ubus_session(&mut self, transport: &dyn HttpTransport) -> Result<String, CoreError> {
        if !self.ubus_sid.is_empty() {
            return Ok(self.ubus_sid.clone());
        }
        static SID_RE: Lazy<Regex> =
            Lazy::new(|| Regex::new(r#"(?i)"sessionid"\s*:\s*"([a-f0-9]{32})""#).unwrap());
        static TOK_RE: Lazy<Regex> =
            Lazy::new(|| Regex::new(r#"(?i)"token"\s*:\s*"([a-f0-9]{32})""#).unwrap());
        let url = format!("{}{}", self.host, CMODEM_PAGE);
        let resp = transport.execute("GET", &url, "", "", 10000)?;
        if matches!(resp.status, 401 | 403 | 302 | 303) {
            return Err(CoreError::SessionExpired("Air6 登录已失效，请重新登录".into()));
        }
        if !(200..300).contains(&resp.status) {
            return Err(CoreError::Network(format!("无法读取设备会话（HTTP {}）", resp.status)));
        }
        if let Some(cap) = TOK_RE.captures(&resp.body) {
            self.csrf_token = cap.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
        }
        let sid = SID_RE
            .captures(&resp.body)
            .and_then(|c| c.get(1))
            .map(|m| m.as_str().to_string())
            .unwrap_or_default();
        if sid.is_empty() {
            return Err(CoreError::SessionExpired("设备会话已过期，请重新登录".into()));
        }
        self.ubus_sid = sid.clone();
        Ok(sid)
    }

    fn ubus_call(
        &mut self,
        transport: &dyn HttpTransport,
        object: &str,
        method: &str,
        args: Value,
    ) -> Result<Value, CoreError> {
        for attempt in 0..2 {
            let sid = self.ensure_ubus_session(transport)?;
            let url = format!("{}{}", self.host, UBUS_PATH);
            let body = json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "call",
                "params": [sid, object, method, args]
            })
            .to_string();
            let resp = transport.execute("POST", &url, JSON_CT, &body, 10000)?;
            if resp.status == 401 || resp.status == 403 {
                self.ubus_sid.clear();
                return Err(CoreError::SessionExpired("Air6 登录已失效，请重新登录".into()));
            }
            if !(200..300).contains(&resp.status) {
                return Err(CoreError::Network(format!("OpenWrt 请求失败（HTTP {}）", resp.status)));
            }
            let v: Value = serde_json::from_str(slice_json_prefix(&resp.body))
                .map_err(|_| CoreError::Protocol("OpenWrt 返回格式不正确".into()))?;
            if let Some(arr) = v.get("result").and_then(|r| r.as_array()) {
                let status_code = arr.first().and_then(|x| x.as_i64()).unwrap_or(-1);
                if status_code == 6 {
                    self.ubus_sid.clear();
                    if attempt == 0 {
                        continue;
                    }
                    return Err(CoreError::SessionExpired("Air6 会话已过期".into()));
                }
                if status_code == 0 {
                    return Ok(arr.get(1).cloned().unwrap_or_else(|| json!({})));
                }
            }
            return Err(CoreError::Protocol(format!(
                "OpenWrt {}.{} 未完成，请检查账号权限",
                object, method
            )));
        }
        Err(CoreError::SessionExpired("Air6 会话已过期".into()))
    }

    fn parse_carriers(
        ca: &Value,
        sig_all: &Value,
        meas_all: &Value,
        ci: &Value,
        groups: &[(&str, &str)],
        nr_first: bool,
        fallback_metrics: (Option<f64>, Option<f64>, Option<f64>),
    ) -> Vec<CarrierInfo> {
        let meas_root = meas_all.get("meas_info").unwrap_or(meas_all);
        let radios = if nr_first { ["nr", "lte"] } else { ["lte", "nr"] };
        let mut carriers = Vec::new();
        for radio in radios {
            let main_sig = first_obj(sig_all.get(format!("{}_info", radio)).unwrap_or(&Value::Null));
            let cc_arr: Vec<Value> = main_sig
                .get(format!("{}_cc_info", radio))
                .or_else(|| sig_all.get(format!("{}_cc_info", radio)))
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            let pcc_len = ca
                .get(format!("{}_pcc_info", radio))
                .and_then(|v| v.as_array())
                .map(|a| a.len())
                .unwrap_or(0);

            for role in ["pcc", "scc"] {
                let prefix = format!("{}_{}", radio, role);
                let arr = ca
                    .get(format!("{}_info", prefix))
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default();
                let meas_arr = meas_root
                    .get(format!("{}_info", prefix))
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default();

                for (index, c) in arr.iter().enumerate() {
                    let get_v = |key: &str| {
                        c.get(format!("{}_{}", prefix, key))
                            .or_else(|| c.get(key))
                    };
                    let get_s = |key: &str| match get_v(key) {
                        Some(Value::String(s)) => s.trim().to_string(),
                        Some(Value::Number(n)) => n.to_string(),
                        _ => String::new(),
                    };
                    let get_n = |key: &str| match get_v(key) {
                        Some(Value::Number(n)) => n.as_f64().filter(|x| x.is_finite()),
                        Some(Value::String(s)) => parse_num(s),
                        _ => None,
                    };
                    let label = {
                        let s = get_s("type");
                        if s.is_empty() {
                            if role == "scc" {
                                format!("{} scc {}", radio, index + 1)
                            } else {
                                format!("{} pcc", radio)
                            }
                        } else {
                            s
                        }
                    };
                    let cc_idx = if role == "pcc" { index } else { pcc_len + index };
                    let cc = find_carrier_sub(&cc_arr, radio, &label, cc_idx);
                    let meas = find_carrier_sub(&meas_arr, radio, &label, index);
                    let primary = if role == "pcc" { &main_sig } else { &Value::Null };

                    let pci = get_s("pci");
                    let arfcn = get_s("arfcn");
                    let matched = groups
                        .iter()
                        .filter(|(_, r)| *r == radio)
                        .flat_map(|(k, _)| {
                            ci.get(*k)
                                .and_then(|v| v.as_array())
                                .cloned()
                                .unwrap_or_default()
                        })
                        .find(|v| {
                            jstr(v, "pci") == pci
                                && first_str(&[(v, "nr_arfcn"), (v, "earfcn")]) == arfcn
                        })
                        .unwrap_or_else(|| json!({}));

                    let band_num = get_s("band").trim_start_matches(['N', 'n', 'B', 'b']).to_string();
                    let band = if band_num.is_empty() {
                        "--".into()
                    } else {
                        format!("{}{}", if radio == "nr" { "N" } else { "B" }, band_num)
                    };
                    let dl_mhz = parse_bw_mhz(radio, get_v("dl_bandwidth"));
                    let ul_cfg = {
                        let s = get_s("ul_configured");
                        s != "0" && s != "false"
                    };
                    let ul_mhz = if ul_cfg {
                        parse_bw_mhz(radio, get_v("ul_bandwidth"))
                    } else {
                        None
                    };
                    let is_first = carriers.is_empty();
                    let rsrp = valid_signal(
                        "rsrp",
                        &[
                            get_n("rsrp"),
                            num_from(&meas, "serv_rsrp"),
                            num_from(&meas, "rsrp"),
                            num_from(&meas, "trs_rsrp_avg"),
                            num_from(&meas, "ssb_rsrp_avg"),
                            num_from(&cc, "rsrp"),
                            num_from(&matched, "rsrp"),
                            num_from(&matched, "serv_rsrp"),
                            num_from(&matched, "ssb_rsrp_avg"),
                            num_from(primary, "rsrp"),
                            if is_first { fallback_metrics.0 } else { None },
                        ],
                    );
                    let rsrq = valid_signal(
                        "rsrq",
                        &[
                            get_n("rsrq"),
                            num_from(&meas, "serv_rsrq"),
                            num_from(&meas, "rsrq"),
                            num_from(&cc, "rsrq"),
                            num_from(&matched, "rsrq"),
                            num_from(&matched, "serv_rsrq"),
                            num_from(primary, "rsrq"),
                            if is_first { fallback_metrics.1 } else { None },
                        ],
                    );
                    let sinr = valid_signal(
                        "sinr",
                        &[
                            get_n("sinr"),
                            get_n("snr"),
                            num_from(&meas, "serv_snr"),
                            num_from(&meas, "sinr"),
                            num_from(&meas, "snr"),
                            num_from(&meas, "trs_snr_avg"),
                            num_from(&meas, "ssb_snr_avg"),
                            num_from(&cc, "sinr"),
                            num_from(&cc, "snr"),
                            num_from(&matched, "sinr"),
                            num_from(&matched, "snr"),
                            num_from(&matched, "serv_snr"),
                            num_from(&matched, "ssb_snr_avg"),
                            num_from(primary, "sinr"),
                            num_from(primary, "snr"),
                            if is_first { fallback_metrics.2 } else { None },
                        ],
                    );
                    let role_label = if role == "pcc" {
                        "PCC".to_string()
                    } else {
                        format!("SCC{}", index + 1)
                    };
                    carriers.push(CarrierInfo {
                        role: role_label,
                        rat: radio.into(),
                        band,
                        dl_mhz,
                        ul_mhz,
                        arfcn,
                        pci,
                        rsrp,
                        rsrq,
                        sinr,
                    });
                }
            }
        }
        carriers
    }

    fn parse_sms_box(data: &Value) -> Result<SmsBoxData, CoreError> {
        let messages = data.get("messages").ok_or_else(|| {
            CoreError::Protocol("Air6 短信响应不完整".into())
        })?;
        let items: Vec<Value> = match messages {
            Value::Array(arr) => arr.clone(),
            Value::Object(map) => map.values().cloned().collect(),
            _ => return Err(CoreError::Protocol("Air6 短信响应不完整".into())),
        };
        let mut inbox = Vec::new();
        let mut sent = Vec::new();
        for m in items {
            if !m.is_object() {
                continue;
            }
            let dir = {
                let t = jstr(&m, "type");
                if !t.is_empty() {
                    t.to_ascii_lowercase()
                } else if !jstr(&m, "sender").is_empty() {
                    "in".into()
                } else {
                    "out".into()
                }
            };
            let outgoing = matches!(dir.as_str(), "sent" | "out" | "submitted" | "sending");
            let mut ids: Vec<String> = Vec::new();
            for key in ["message_indexes", "indexes", "index", "message_index"] {
                match m.get(key) {
                    Some(Value::Array(arr)) => {
                        for item in arr {
                            let s = match item {
                                Value::Number(n) => n.to_string(),
                                Value::String(s) => s.trim().to_string(),
                                _ => String::new(),
                            };
                            if !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()) {
                                ids.push(s);
                            }
                        }
                    }
                    Some(Value::String(s)) => {
                        for part in s.split(',') {
                            let t = part.trim();
                            if !t.is_empty() && t.chars().all(|c| c.is_ascii_digit()) {
                                ids.push(t.to_string());
                            }
                        }
                    }
                    Some(Value::Number(n)) => ids.push(n.to_string()),
                    _ => {}
                }
            }
            ids.sort_by_key(|s| s.parse::<u64>().unwrap_or(0));
            ids.dedup();
            let raw_id = ids.join(",");
            let peer_raw = first_str(&[(&m, "number"), (&m, "sender"), (&m, "receiver")]);
            let time_raw = jstr(&m, "time");
            let body_raw = first_str(&[(&m, "content"), (&m, "text")]);
            let pdu_decoded = if body_raw.is_empty() {
                let pdu = jstr(&m, "pdu");
                if !pdu.is_empty() { decode_sms_pdu_fallback(&pdu) } else { None }
            } else {
                None
            };
            let peer = if !peer_raw.is_empty() {
                peer_raw
            } else {
                pdu_decoded.as_ref().map(|x| x.0.clone()).unwrap_or_default()
            };
            let time_src = if !time_raw.is_empty() {
                time_raw
            } else {
                pdu_decoded.as_ref().map(|x| x.1.clone()).unwrap_or_default()
            };
            let time = normalize_epoch_sms_time(&time_src);
            let body = if !body_raw.is_empty() {
                body_raw
            } else {
                pdu_decoded.as_ref().map(|x| x.2.clone()).unwrap_or_default()
            };
            let read_key = jstr(&m, "read_key");
            let is_read_raw = first_str(&[(&m, "is_read"), (&m, "isRead"), (&m, "read_status")])
                .to_ascii_lowercase();
            let unread = !outgoing && !matches!(is_read_raw.as_str(), "1" | "true" | "read" | "yes");
            let otp_code = extract_otp_code(&body);
            let id = format!(
                "{}{}",
                if outgoing { "s" } else { "r" },
                if raw_id.is_empty() {
                    format!("{}_{}", peer, time)
                } else {
                    ids.join("_")
                }
            );
            let msg = SmsMessage {
                id,
                raw_id,
                outgoing,
                peer,
                time,
                body,
                unread,
                otp_code,
                read_key,
            };
            if outgoing {
                sent.push(msg);
            } else {
                inbox.push(msg);
            }
        }
        sort_sms_newest_first(&mut inbox);
        sort_sms_newest_first(&mut sent);
        let unread = inbox.iter().filter(|m| m.unread).count();
        Ok(SmsBoxData { inbox, sent, unread })
    }

    fn read_radio_controls(&self, transport: &dyn HttpTransport) -> Result<RadioControlState, CoreError> {
        let bands_v = self.api_get(transport, "get_bandmode_str", 10000)?;
        let rat_v = self.api_get(transport, "get_rat", 10000)?;
        let lock_v = self.optional_get(transport, "get_celllock")?;
        let lock_info = lock_v.get("cell_lock_info").unwrap_or(&Value::Null);
        let nr_sup = parse_band_list(&jstr(&bands_v, "support_nr_band"));
        let nr_sel = parse_band_list(&jstr(&bands_v, "current_nr_band"));
        let lte_sup = parse_band_list(&jstr(&bands_v, "support_lte_band"));
        let lte_sel = parse_band_list(&jstr(&bands_v, "current_lte_band"));
        let is_locked = (!nr_sup.is_empty() && nr_sel != nr_sup)
            || (!lte_sup.is_empty() && lte_sel != lte_sup);
        let lock_mode = num_from(lock_info, "lock_mode").unwrap_or(0.0) as i64;
        let act = num_from(lock_info, "act").unwrap_or(0.0) as i64;
        Ok(RadioControlState {
            rat_mode: jstr(&rat_v, "rat"),
            rat_options: air6_rat_options(),
            bands: BandState {
                nr_supported: nr_sup,
                nr_selected: nr_sel,
                lte_supported: lte_sup,
                lte_selected: lte_sel,
                is_locked,
            },
            cell_lock: CellLockState {
                rat: if act == 11 { "nr".into() } else { "lte".into() },
                locked: lock_mode != 0,
                pci: jstr(lock_info, "pci"),
                arfcn: jstr(lock_info, "arfcn"),
                band: String::new(),
            },
            antenna_mode: "0".into(),
        })
    }

    fn read_wifi_list(&mut self, transport: &dyn HttpTransport) -> Result<Vec<WifiBandInfo>, CoreError> {
        let res = self.ubus_call(transport, "uci", "get", json!({ "config": "wireless" }))?;
        let values = res
            .get("values")
            .and_then(|v| v.as_object())
            .ok_or_else(|| CoreError::Protocol("无线配置结构不完整".into()))?;
        let mut out = Vec::new();
        for (section, v) in values {
            if jstr(v, ".type") != "wifi-iface" || jstr(v, "mode") != "ap" {
                continue;
            }
            let dev_key = jstr(v, "device");
            let radio = values.get(&dev_key).unwrap_or(&Value::Null);
            let band_raw = first_str(&[(radio, "band"), (radio, "hwmode")]).to_ascii_lowercase();
            let band = if band_raw.contains("6g") || band_raw == "6" {
                "6G"
            } else if band_raw.contains("5g") || band_raw == "5" || band_raw.contains('a') {
                "5G"
            } else {
                "2.4G"
            };
            let enc = jstr(v, "encryption");
            out.push(WifiBandInfo {
                band: band.into(),
                key: section.clone(),
                enabled: jstr(v, "disabled") != "1",
                hidden: jstr(v, "hidden") == "1",
                ssid: jstr(v, "ssid"),
                auth_type: enc.clone(),
                channel: jstr(radio, "channel"),
                isolate: jstr(v, "isolate") == "1",
                same_ssid: false,
                can_set_password: enc.starts_with("psk") || enc.starts_with("sae"),
            });
        }
        out.sort_by(|a, b| a.band.cmp(&b.band).then(a.key.cmp(&b.key)));
        Ok(out)
    }

    fn ensure_csrf_token(&mut self, transport: &dyn HttpTransport) -> Result<String, CoreError> {
        let _ = self.ensure_ubus_session(transport)?;
        if !self.csrf_token.is_empty() {
            return Ok(self.csrf_token.clone());
        }
        self.ubus_sid.clear();
        let _ = self.ensure_ubus_session(transport)?;
        if self.csrf_token.is_empty() {
            return Err(CoreError::SessionExpired("设备未返回操作令牌，请重新登录".into()));
        }
        Ok(self.csrf_token.clone())
    }

    fn parse_bool(v: Option<&Value>) -> bool {
        match v {
            Some(Value::Bool(b)) => *b,
            Some(Value::Number(n)) => n.as_i64() == Some(1),
            Some(Value::String(s)) => matches!(s.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"),
            _ => false,
        }
    }

    fn read_air6_tools(&self, transport: &dyn HttpTransport) -> Air6CmodemState {
        let cfun_v = self.optional_get(transport, "get_cfun").unwrap_or_else(|_| json!({}));
        let usb_v = self.optional_get(transport, "get_usb_mode").unwrap_or_else(|_| json!({}));
        let imei_v = self.optional_get(transport, "get_imei").unwrap_or_else(|_| json!({}));
        let fo_v = self.optional_get(transport, "failover_status").unwrap_or_else(|_| json!({}));
        let sch_v = self.optional_get(transport, "scheduler_list").unwrap_or_else(|_| json!({}));
        let smsf_v = self.optional_get(transport, "get_sms_forward").unwrap_or_else(|_| json!({}));
        let sms_v = self.optional_get(transport, "get_sms_messages").unwrap_or_else(|_| json!({}));
        let lock_list_v = self.optional_get(transport, "get_celllock_list").unwrap_or_else(|_| json!({}));
        let ca_cfg_v = self.optional_get(transport, "get_ca_config").unwrap_or_else(|_| json!({}));

        let parse_ca_switch = |k: &str| -> Option<bool> {
            let s = ca_cfg_v.get(k)?;
            let code_ok = s.get("code").and_then(|c| c.as_i64()).map(|c| c == 200).unwrap_or(false);
            if code_ok { s.get("enabled").and_then(|v| v.as_bool()) } else { None }
        };
        let parse_ca_count = |dir: &str, max_v: u64| -> Option<u32> {
            let s = ca_cfg_v.pointer(&format!("/counts/{}", dir))?;
            let code_ok = s.get("code").and_then(|c| c.as_i64()).map(|c| c == 200).unwrap_or(false);
            let n = s.get("count").and_then(|v| v.as_u64())?;
            if code_ok && (1..=max_v).contains(&n) { Some(n as u32) } else { None }
        };
        let ca_lte_enabled = parse_ca_switch("lte");
        let ca_nr_enabled = parse_ca_switch("nr");
        let ca_dl_count = parse_ca_count("dl", 4);
        let ca_ul_count = parse_ca_count("ul", 2);
        let ca_supported = ca_lte_enabled.is_some()
            || ca_nr_enabled.is_some()
            || ca_dl_count.is_some()
            || ca_ul_count.is_some();

        let cfun_mode = jstr(&cfun_v, "mode");
        let cfun_label = match cfun_mode.as_str() {
            "0" => "飞行模式",
            "1" => "全功能",
            "4" => "关闭射频",
            _ => "未知",
        }
        .to_string();

        let usb_cur = jstr(&usb_v, "current_mode");
        let usb_saved = jstr(&usb_v, "mode");
        let usb_reboot = Self::parse_bool(usb_v.get("reboot_required"))
            || (!usb_cur.is_empty() && !usb_saved.is_empty() && usb_cur != usb_saved);

        let fo_band = fo_v.pointer("/kinds/band").unwrap_or(&Value::Null);
        let fo_pci = fo_v.pointer("/kinds/pci").unwrap_or(&Value::Null);

        let tasks: Vec<Air6Task> = sch_v
            .get("tasks")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .map(|t| {
                        let action = jstr(t, "action");
                        let params = t.get("params").unwrap_or(&Value::Null);
                        let summary = match action.as_str() {
                            "rat" => format!("切制式 {}", jstr(params, "rat")),
                            "unlock" => format!("解锁 {}", jstr(params, "target")),
                            "pci" => format!("锁小区 {} PCI {}", jstr(params, "rat").to_ascii_uppercase(), jstr(params, "pci")),
                            "band" => format!("锁频段 NR:{} LTE:{}", jstr(params, "nr"), jstr(params, "lte")),
                            _ => action.clone(),
                        };
                        Air6Task {
                            id: jstr(t, "id"),
                            name: jstr(t, "name"),
                            enabled: Self::parse_bool(t.get("enabled")),
                            cron: jstr(t, "cron"),
                            action,
                            summary,
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();

        let storage_mode = match sms_v.get("sms_storage_mode") {
            Some(Value::String(s)) => s.trim().to_ascii_uppercase(),
            Some(Value::Object(m)) => m
                .get("name")
                .or_else(|| m.get("storage"))
                .and_then(|v| v.as_str())
                .unwrap_or("ME")
                .to_ascii_uppercase(),
            Some(Value::Number(n)) => match n.as_i64() {
                Some(0) => "SIM".into(),
                Some(4) => "MT".into(),
                _ => "ME".into(),
            },
            _ => "ME".into(),
        };
        let storage_used = sms_v.pointer("/sms_storage/used").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let storage_total = sms_v.pointer("/sms_storage/total").and_then(|v| v.as_u64()).unwrap_or(0) as u32;

        let delete_rule = {
            let r = jstr(&smsf_v, "delete_rule");
            if !r.is_empty() {
                r
            } else if Self::parse_bool(smsf_v.get("auto_delete_forwarded")) {
                "forward_success_oldest".into()
            } else if Self::parse_bool(smsf_v.get("archive_cleanup_enable")) {
                "archive_local_oldest".into()
            } else if Self::parse_bool(smsf_v.get("cleanup_enable")) {
                "low_space_forwarded_oldest".into()
            } else {
                "none".into()
            }
        };

        let mut multi_lock_cells = Vec::new();
        if let Some(arr) = lock_list_v.get("nr_cell_list").and_then(|v| v.as_array()) {
            for c in arr {
                let a = jstr(c, "nr_arfcn");
                let p = jstr(c, "pci");
                if !a.is_empty() && !p.is_empty() {
                    multi_lock_cells.push(format!("NR,{},{}", a, p));
                }
            }
        }
        if let Some(arr) = lock_list_v.get("lte_cell_list").and_then(|v| v.as_array()) {
            for c in arr {
                let a = jstr(c, "earfcn");
                let p = jstr(c, "pci");
                if !a.is_empty() && !p.is_empty() {
                    multi_lock_cells.push(format!("LTE,{},{}", a, p));
                }
            }
        }

        let dev_imei = self.static_device.pointer("/device_info/imei").and_then(|v| v.as_str()).unwrap_or("").to_string();
        Air6CmodemState {
            cfun_mode,
            cfun_label,
            usb_supported: Self::parse_bool(usb_v.get("supported")),
            usb_current: usb_cur,
            usb_mode: usb_saved,
            usb_reboot_required: usb_reboot,
            imei: {
                let i = jstr(&imei_v, "imei");
                if i.is_empty() { dev_imei } else { i }
            },
            failover_band_enabled: Self::parse_bool(fo_band.get("enabled")),
            failover_band_timeout: num_from(fo_band, "timeout").unwrap_or(90.0) as u32,
            failover_pci_enabled: Self::parse_bool(fo_pci.get("enabled")),
            failover_pci_timeout: num_from(fo_pci, "timeout").unwrap_or(90.0) as u32,
            scheduler_running: Self::parse_bool(sch_v.get("service_running")),
            tasks,
            sms_storage_mode: storage_mode,
            sms_storage_used: storage_used,
            sms_storage_total: storage_total,
            sms_forward_enable: Self::parse_bool(smsf_v.get("forward_enable")),
            sms_forward_number: jstr(&smsf_v, "forward_number"),
            sms_serverchan_enable: Self::parse_bool(smsf_v.get("serverchan_enable")),
            sms_serverchan_sendkey: jstr(&smsf_v, "serverchan_sendkey"),
            sms_email_enable: Self::parse_bool(smsf_v.get("email_enable")),
            sms_email_smtp_server: jstr(&smsf_v, "email_smtp_server"),
            sms_email_smtp_port: num_from(&smsf_v, "email_smtp_port").unwrap_or(587.0) as u32,
            sms_email_smtp_security: {
                let s = jstr(&smsf_v, "email_smtp_security");
                if s.is_empty() { "starttls".into() } else { s }
            },
            sms_email_smtp_user: jstr(&smsf_v, "email_smtp_user"),
            sms_email_smtp_password: jstr(&smsf_v, "email_smtp_password"),
            sms_email_from: jstr(&smsf_v, "email_from"),
            sms_email_to: jstr(&smsf_v, "email_to"),
            sms_email_subject: {
                let s = jstr(&smsf_v, "email_subject");
                if s.is_empty() { "CModem SMS".into() } else { s }
            },
            sms_delete_rule: delete_rule,
            sms_cleanup_threshold: num_from(&smsf_v, "cleanup_threshold").unwrap_or(90.0) as u32,
            sms_cleanup_keep: num_from(&smsf_v, "cleanup_keep").unwrap_or(20.0) as u32,
            multi_lock_cells,
            ca_supported,
            ca_lte_enabled,
            ca_nr_enabled,
            ca_dl_count,
            ca_ul_count,
            band_roles_supported: false,
            band_roles: Vec::new(),
        }
    }

    fn read_clients(&mut self, transport: &dyn HttpTransport) -> Result<Vec<ClientDevice>, CoreError> {
        let data = self.ubus_call(transport, "luci-rpc", "getDHCPLeases", json!({}))?;
        let mut list: Vec<ClientDevice> = Vec::new();
        if let Some(arr) = data.get("dhcp_leases").and_then(|v| v.as_array()) {
            for lease in arr {
                list.push(ClientDevice {
                    name: {
                        let h = jstr(lease, "hostname");
                        if h.is_empty() { "未命名".into() } else { h }
                    },
                    mac: jstr(lease, "macaddr").to_ascii_lowercase(),
                    ipv4: jstr(lease, "ipaddr"),
                    ipv6: String::new(),
                    link: "DHCP".into(),
                    band_key: "eth".into(),
                    ssid: String::new(),
                    rssi: String::new(),
                    tx_rate: String::new(),
                    rx_rate: String::new(),
                });
            }
        }
        if let Some(arr6) = data.get("dhcp6_leases").and_then(|v| v.as_array()) {
            for lease in arr6 {
                let duid = jstr(lease, "duid").replace([':', '-'], "").to_ascii_lowercase();
                let hostname = jstr(lease, "hostname");
                let ip6 = first_str(&[(lease, "ip6addr")]).trim_end_matches("/128").to_string();
                let ip6 = if !ip6.is_empty() {
                    ip6
                } else {
                    lease
                        .get("ip6addrs")
                        .and_then(|v| v.as_array())
                        .and_then(|a| a.first())
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .trim_end_matches("/128")
                        .to_string()
                };
                if ip6.is_empty() {
                    continue;
                }
                let duid_mac = if duid.len() >= 12 && (duid.starts_with("00010001") || duid.starts_with("00030001")) {
                    let tail = &duid[duid.len() - 12..];
                    format!(
                        "{}:{}:{}:{}:{}:{}",
                        &tail[0..2], &tail[2..4], &tail[4..6], &tail[6..8], &tail[8..10], &tail[10..12]
                    )
                } else {
                    String::new()
                };
                if let Some(row) = list.iter_mut().find(|c| {
                    (!duid_mac.is_empty() && c.mac == duid_mac)
                        || (!hostname.is_empty() && c.name.eq_ignore_ascii_case(&hostname))
                }) {
                    if row.ipv6.is_empty() {
                        row.ipv6 = ip6;
                    }
                }
            }
        }
        Ok(list)
    }
}

impl DeviceEngine for Air6Engine {
    fn family(&self) -> DeviceFamily {
        DeviceFamily::Air6
    }

    fn connect(
        &mut self,
        transport: &dyn HttpTransport,
        user: &str,
        pass: &str,
    ) -> Result<DeviceSnapshot, CoreError> {
        self.reset_caches();
        if pass.is_empty() {
            return Err(CoreError::AuthRejected("请输入 Air6 管理密码".into()));
        }
        let login_url = format!("{}{}", self.host, LUCI_LOGIN);
        let body = format!(
            "luci_username={}&luci_password={}",
            url_encode(user),
            url_encode(pass)
        );
        let resp = transport.execute("POST", &login_url, FORM_CT, &body, 10000)?;
        if resp.status == 401 || resp.status == 403 {
            return Err(CoreError::AuthRejected(
                "Air6 用户名或密码错误（通常使用 root 账号）".into(),
            ));
        }
        if !matches!(resp.status, 200 | 302 | 303) {
            return Err(CoreError::Network(format!("Air6 登录失败（HTTP {}）", resp.status)));
        }
        if resp.status == 200 && has_luci_password_form(&resp.body) {
            return Err(CoreError::AuthRejected("Air6 用户名或密码错误".into()));
        }
        let dev_res = self.api_get(transport, "get_device_info", 10000)?;
        if !dev_res.get("device_info").map(|v| v.is_object()).unwrap_or(false) {
            return Err(CoreError::Protocol("Air6 设备信息结构不匹配".into()));
        }
        self.static_device = dev_res;
        self.static_at_ms = now_ms();
        self.sample(transport, true)
    }

    fn sample(
        &mut self,
        transport: &dyn HttpTransport,
        force_full: bool,
    ) -> Result<DeviceSnapshot, CoreError> {
        let now = now_ms();
        if force_full || !self.static_device.get("device_info").is_some() || now.saturating_sub(self.static_at_ms) > 60_000 {
            let dev_res = self.api_get(transport, "get_device_info", 10000)?;
            if dev_res.get("device_info").map(|v| v.is_object()).unwrap_or(false) {
                self.static_device = dev_res;
                self.static_at_ms = now;
            }
        }
        let dev = self.static_device.get("device_info").cloned().unwrap_or_else(|| json!({}));
        let lcd_v = self.optional_get(transport, "get_lcd_info")?;
        let lcd = lcd_v.get("lcd_info").cloned().unwrap_or_else(|| json!({}));
        let bi = self.optional_get(transport, "get_bandinfo_fast")?;
        let ci = self.optional_get(transport, "get_cellinfo")?;
        let ca = self.optional_get(transport, "get_cainfo")?;
        let sig_all = self.optional_get(transport, "get_signalstrength")?;
        let meas_all = self.optional_get(transport, "get_measinfo")?;
        let tp = self.optional_get(transport, "get_throughput")?;
        let mac_tp = self.optional_get(transport, "get_mac_throughput")?;
        let clients_v = self.optional_get(transport, "get_client_count")?;
        let mut traffic_v = self.optional_get(transport, "traffic_status")?;
        let status_rx = num_from(&traffic_v, "total_rx");
        let status_tx = num_from(&traffic_v, "total_tx");
        let status_missing_or_zero = match (status_rx, status_tx) {
            (Some(r), Some(t)) => (r + t) <= 0.0,
            _ => true,
        };
        if status_missing_or_zero {
            if let Ok(alt) = self.optional_get(transport, "traffic_total") {
                if alt.as_object().map(|m| !m.is_empty()).unwrap_or(false) {
                    let alt_sum = num_from(&alt, "total_rx").unwrap_or(0.0) + num_from(&alt, "total_tx").unwrap_or(0.0);
                    if alt_sum > 0.0 || status_rx.is_none() || status_tx.is_none() {
                        traffic_v = alt;
                    }
                }
            }
        }
        let daily_v = self.optional_get(transport, "traffic_daily")?;

        self.mac_available = jstr(&mac_tp, "source") == "edmfapp";
        let raw_rat = first_str(&[(&lcd, "network_type"), (&ci, "serving_rat")]);
        self.last_rat = raw_rat.clone();
        let is_nr = raw_rat.to_ascii_uppercase().contains("NR");

        let all_groups = [
            ("sa_info", "nr"),
            ("nsa_nr_info", "nr"),
            ("nsa_lte_info", "lte"),
            ("lte_info", "lte"),
            ("umts_info", "umts"),
            ("gsm_info", "gsm"),
        ];
        let pref: Vec<&str> = if raw_rat.contains("NSA") {
            vec!["nsa_nr_info", "nsa_lte_info"]
        } else if is_nr {
            vec!["sa_info"]
        } else if raw_rat.contains("UMTS") || raw_rat.contains("WCDMA") {
            vec!["umts_info"]
        } else if raw_rat.contains("GSM") {
            vec!["gsm_info"]
        } else {
            vec!["lte_info"]
        };
        let mut groups: Vec<(&str, &str)> = all_groups
            .iter()
            .copied()
            .filter(|(k, _)| pref.contains(k))
            .collect();
        for g in all_groups {
            if !pref.contains(&g.0) {
                groups.push(g);
            }
        }

        let cell = groups
            .iter()
            .find_map(|(k, _)| ci.get(*k).and_then(|v| v.as_array()).and_then(|a| a.first()))
            .cloned()
            .unwrap_or_else(|| json!({}));

        let sig_keys = if is_nr { ["nr_info", "lte_info"] } else { ["lte_info", "nr_info"] };
        let sig = sig_keys
            .iter()
            .find_map(|k| {
                let v = first_obj(sig_all.get(*k).unwrap_or(&Value::Null));
                if v.as_object().map(|m| !m.is_empty()).unwrap_or(false) { Some(v) } else { None }
            })
            .unwrap_or_else(|| json!({}));
        let meas_root = meas_all.get("meas_info").unwrap_or(&meas_all);
        let meas_keys = if is_nr {
            ["nr_pcc_info", "lte_pcc_info"]
        } else {
            ["lte_pcc_info", "nr_pcc_info"]
        };
        let meas_main = meas_keys
            .iter()
            .find_map(|k| {
                let v = first_obj(meas_root.get(*k).unwrap_or(&Value::Null));
                if v.as_object().map(|m| !m.is_empty()).unwrap_or(false) { Some(v) } else { None }
            })
            .unwrap_or_else(|| json!({}));

        let rsrp = valid_signal(
            "rsrp",
            &[
                num_from(&cell, "rsrp"),
                num_from(&cell, "serv_rsrp"),
                num_from(&cell, "ssb_rsrp_avg"),
                num_from(&sig, "rsrp"),
                num_from(&sig, "serv_rsrp"),
                num_from(&sig, "ssb_rsrp_avg"),
                num_from(&meas_main, "serv_rsrp"),
                num_from(&meas_main, "rsrp"),
                num_from(&meas_main, "ssb_rsrp_avg"),
                num_from(&lcd, "rsrp"),
            ],
        );
        let rsrq = valid_signal(
            "rsrq",
            &[
                num_from(&cell, "rsrq"),
                num_from(&cell, "serv_rsrq"),
                num_from(&sig, "rsrq"),
                num_from(&sig, "serv_rsrq"),
                num_from(&meas_main, "serv_rsrq"),
                num_from(&meas_main, "rsrq"),
                num_from(&lcd, "rsrq"),
            ],
        );
        let sinr = valid_signal(
            "sinr",
            &[
                num_from(&cell, "sinr"),
                num_from(&cell, "snr"),
                num_from(&cell, "serv_snr"),
                num_from(&cell, "ssb_snr_avg"),
                num_from(&sig, "snr"),
                num_from(&sig, "serv_snr"),
                num_from(&sig, "ssb_snr_avg"),
                num_from(&sig, "sinr"),
                num_from(&meas_main, "serv_snr"),
                num_from(&meas_main, "ssb_snr_avg"),
                num_from(&meas_main, "sinr"),
                num_from(&meas_main, "snr"),
                num_from(&lcd, "sinr"),
            ],
        );
        let rssi = valid_signal(
            "rssi",
            &[
                num_from(&cell, "rssi"),
                num_from(&cell, "serv_rssi"),
                num_from(&sig, "rssi"),
                num_from(&sig, "serv_rssi"),
                num_from(&meas_main, "serv_rssi"),
                num_from(&meas_main, "rssi"),
                num_from(&lcd, "rssi"),
            ],
        );
        let (score, grade_text, grade_tone) = compute_signal_score(rsrp, sinr);

        let carriers = Self::parse_carriers(
            &ca,
            &sig_all,
            &meas_all,
            &ci,
            &groups,
            is_nr,
            (rsrp, rsrq, sinr),
        );
        let dl_sum: f64 = carriers.iter().filter_map(|c| c.dl_mhz).sum();
        let ul_sum: f64 = carriers.iter().filter_map(|c| c.ul_mhz).sum();
        let ca_summary = if carriers.is_empty() {
            "--".into()
        } else if ul_sum > 0.0 {
            format!("DL {:.0}MHz / UL {:.0}MHz · {}CC", dl_sum, ul_sum, carriers.len())
        } else {
            format!("DL {:.0}MHz · {}CC", dl_sum, carriers.len())
        };
        let band_tag = if carriers.is_empty() {
            "--".into()
        } else {
            carriers.iter().map(|c| c.band.as_str()).collect::<Vec<_>>().join("+")
        };

        let mut raw_neighbors = Vec::new();
        for (k, radio) in &groups {
            if let Some(arr) = ci.get(*k).and_then(|v| v.as_array()) {
                for c in arr {
                    let arfcn = first_str(&[(c, "nr_arfcn"), (c, "earfcn"), (c, "uarfcn"), (c, "arfcn")]);
                    let pci = jstr(c, "pci");
                    if pci.is_empty() && arfcn.is_empty() {
                        continue;
                    }
                    let is_carrier = carriers.iter().any(|v| v.rat == *radio && v.pci == pci && v.arfcn == arfcn);
                    if is_carrier {
                        continue;
                    }
                    let explicit_band = first_str(&[(c, &format!("{}_band", radio)), (c, "band")]);
                    let (band, band_note) = if !explicit_band.is_empty() {
                        let clean = explicit_band.trim_start_matches(['N', 'n', 'B', 'b']);
                        (format!("{}{}", if *radio == "nr" { "N" } else { "B" }, clean), String::new())
                    } else if *radio == "nr" || *radio == "lte" {
                        infer_band_from_arfcn(&arfcn, radio, &carriers)
                    } else {
                        ("--".into(), String::new())
                    };
                    raw_neighbors.push(CellInfo {
                        rat: (*radio).into(),
                        band,
                        band_note,
                        pci,
                        arfcn,
                        rsrp: valid_signal("rsrp", &[num_from(c, "rsrp"), num_from(c, "serv_rsrp"), num_from(c, "ssb_rsrp_avg")]),
                        rsrq: valid_signal("rsrq", &[num_from(c, "rsrq"), num_from(c, "serv_rsrq")]),
                        sinr: valid_signal("sinr", &[num_from(c, "sinr"), num_from(c, "snr"), num_from(c, "serv_snr"), num_from(c, "ssb_snr_avg")]),
                        is_serving: false,
                        is_carrier: false,
                        bar_pct: 4,
                        tone: "bad".into(),
                    });
                }
            }
        }
        let neighbors = sort_and_annotate_neighbors(raw_neighbors);
        let (down_kbps, up_kbps) = parse_rates(&tp, &lcd, &mac_tp, &raw_rat);

        let rx_bytes = num_from(&traffic_v, "total_rx");
        let tx_bytes = num_from(&traffic_v, "total_tx");
        let daily_arr: Vec<Value> = daily_v
            .as_array()
            .cloned()
            .or_else(|| daily_v.get("daily").and_then(|v| v.as_array()).cloned())
            .or_else(|| daily_v.get("data").and_then(|v| v.as_array()).cloned())
            .unwrap_or_default();
        let mut today_gb: Option<f64> = None;
        let mut latest_date = String::new();
        let mut daily_entries: Vec<(String, f64, f64)> = Vec::new();
        for entry in &daily_arr {
            let d = jstr(entry, "date").replace(['-', '/'], "");
            let rx = num_from(entry, "rx").or_else(|| num_from(entry, "total_rx")).unwrap_or(0.0);
            let tx = num_from(entry, "tx").or_else(|| num_from(entry, "total_tx")).unwrap_or(0.0);
            if d.len() >= 6 && (rx > 0.0 || tx > 0.0) {
                if d >= latest_date {
                    latest_date = d.clone();
                    today_gb = Some((rx + tx) / 1_073_741_824.0);
                }
                daily_entries.push((d, rx, tx));
            }
        }
        let mut total_gb = match (rx_bytes, tx_bytes) {
            (Some(r), Some(t)) => Some((r + t) / 1_073_741_824.0),
            _ => num_from(&traffic_v, "monthBytes").map(|b| b / 1_073_741_824.0),
        };
        let mut dl_gb = rx_bytes.map(|b| b / 1_073_741_824.0);
        let mut ul_gb = tx_bytes.map(|b| b / 1_073_741_824.0);
        if total_gb.unwrap_or(0.0) <= 0.0 && !latest_date.is_empty() {
            let ym = &latest_date[..6.min(latest_date.len())];
            let (mut sum_rx, mut sum_tx) = (0.0, 0.0);
            for (d, rx, tx) in &daily_entries {
                if d.starts_with(ym) {
                    sum_rx += rx;
                    sum_tx += tx;
                }
            }
            if sum_rx + sum_tx > 0.0 {
                dl_gb = Some(sum_rx / 1_073_741_824.0);
                ul_gb = Some(sum_tx / 1_073_741_824.0);
                total_gb = Some((sum_rx + sum_tx) / 1_073_741_824.0);
            }
        }

        // Best-effort /ubus/ system telemetry (never fail sample if ubus is restricted).
        if force_full || !self.board_cache.is_object() || self.board_cache.as_object().map(|m| m.is_empty()).unwrap_or(true) {
            if let Ok(b) = self.ubus_call(transport, "system", "board", json!({})) {
                self.board_cache = b;
            }
        }
        let sys_info = self.ubus_call(transport, "system", "info", json!({})).unwrap_or_else(|_| json!({}));
        let mem = sys_info.get("memory").unwrap_or(&Value::Null);
        let total_mem = num_from(mem, "total").unwrap_or(0.0);
        let avail_mem = num_from(mem, "available").or_else(|| num_from(mem, "free")).unwrap_or(0.0);
        let (ram_pct, ram_used_kb, ram_total_kb) = if total_mem > 0.0 && avail_mem >= 0.0 && avail_mem <= total_mem {
            let used = total_mem - avail_mem;
            (Some((used / total_mem * 1000.0).round() / 10.0), (used / 1024.0) as u64, (total_mem / 1024.0) as u64)
        } else {
            (None, 0, 0)
        };
        let uptime_sec = num_from(&sys_info, "uptime").unwrap_or(0.0).max(0.0) as u64;

        let cpu_pct = self
            .ubus_call(transport, "file", "read", json!({ "path": "/proc/stat" }))
            .ok()
            .and_then(|v| parse_cpu_counters(&jstr(&v, "data")))
            .and_then(|curr| {
                let pct = self.last_cpu.as_deref().and_then(|prev| calc_cpu_pct(prev, &curr));
                self.last_cpu = Some(curr);
                pct
            });
        let temp_c = self
            .ubus_call(transport, "file", "read", json!({ "path": "/sys/class/thermal/thermal_zone0/temp" }))
            .ok()
            .and_then(|v| parse_num(&jstr(&v, "data")))
            .and_then(|t| {
                let c = if t > 1000.0 || t < -1000.0 { t / 1000.0 } else { t };
                if (-40.0..150.0).contains(&c) { Some((c * 10.0).round() / 10.0) } else { None }
            });

        let net_dump = self.ubus_call(transport, "network.interface", "dump", json!({})).unwrap_or_else(|_| json!({}));
        let mut lan_ip = String::new();
        let mut wan_ip_fallback = String::new();
        let mut wan_ipv6 = String::new();
        let mut wan6_ipv6 = String::new();
        if let Some(ifaces) = net_dump.get("interface").and_then(|v| v.as_array()) {
            for iface in ifaces {
                let name = jstr(iface, "interface");
                if name == "lan" && lan_ip.is_empty() {
                    if let Some(addr) = iface.pointer("/ipv4-address/0/address").and_then(|v| v.as_str()) {
                        lan_ip = addr.to_string();
                    }
                } else if name == "wan" || name == "wwan" {
                    if wan_ip_fallback.is_empty() {
                        if let Some(addr) = iface.pointer("/ipv4-address/0/address").and_then(|v| v.as_str()) {
                            wan_ip_fallback = addr.to_string();
                        }
                    }
                    if let Some(v6s) = iface.get("ipv6-address").and_then(|v| v.as_array()) {
                        for item in v6s {
                            if let Some(addr) = item.get("address").and_then(|v| v.as_str()) {
                                let low = addr.to_ascii_lowercase();
                                if !low.starts_with("fe80:") && !low.starts_with("fd") && !low.starts_with("fc") && !addr.ends_with("::") {
                                    wan_ipv6 = addr.to_string();
                                    break;
                                }
                            }
                        }
                    }
                } else if name == "wan6" && wan6_ipv6.is_empty() {
                    if let Some(v6s) = iface.get("ipv6-address").and_then(|v| v.as_array()) {
                        for item in v6s {
                            if let Some(addr) = item.get("address").and_then(|v| v.as_str()) {
                                let low = addr.to_ascii_lowercase();
                                if !low.starts_with("fe80:") && !low.starts_with("fd") && !low.starts_with("fc") && !addr.ends_with("::") {
                                    wan6_ipv6 = addr.to_string();
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }
        if wan_ipv6.is_empty() {
            wan_ipv6 = wan6_ipv6;
        }
        let wan_ip = {
            let w = jstr(&lcd, "wan_ip");
            if !w.is_empty() { w } else { wan_ip_fallback }
        };

        let fw_version = {
            let dist = self.board_cache.pointer("/release/distribution").and_then(|v| v.as_str()).unwrap_or("OpenWrt");
            let ver = self.board_cache.pointer("/release/version").and_then(|v| v.as_str()).unwrap_or("");
            if ver.is_empty() { dist.to_string() } else { format!("{} {}", dist, ver) }
        };
        let hw_version = first_str(&[(&dev, "modem_model"), (&self.board_cache, "model"), (&dev, "model")]);
        let client_count = first_str(&[(&clients_v, "online_devices"), (&clients_v, "client_count"), (&clients_v, "count")])
            .parse::<usize>()
            .unwrap_or(0);

        let (pcc_prefix, pcc_obj) = {
            let order: [(&str, &str); 2] = if is_nr {
                [("nr_pcc", "nr_pcc_info"), ("lte_pcc", "lte_pcc_info")]
            } else {
                [("lte_pcc", "lte_pcc_info"), ("nr_pcc", "nr_pcc_info")]
            };
            order
                .iter()
                .find_map(|(pref, key)| {
                    let obj = first_obj(ca.get(*key).unwrap_or(&Value::Null));
                    if obj.as_object().map(|m| !m.is_empty()).unwrap_or(false) {
                        Some((*pref, obj))
                    } else {
                        None
                    }
                })
                .unwrap_or((if is_nr { "nr_pcc" } else { "lte_pcc" }, json!({})))
        };
        let pcc_str = |field: &str| -> String {
            first_str(&[
                (&pcc_obj, &format!("{}_{}", pcc_prefix, field)),
                (&pcc_obj, field),
            ])
        };
        let tx_power_pusch = {
            let p = pcc_str("pusch_tx_pwr");
            if !p.is_empty() { p } else { jstr(&lcd, "tx_power") }
        };
        let tx_power_pucch = pcc_str("pucch_tx_pwr");
        let rank = pcc_str("dl_mimo");
        let dl_mcs = pcc_str("dl_mcs");
        let ul_mcs = pcc_str("ul_mcs");
        let max_dl_qam = modulation_text(&pcc_str("dl_modulation"));
        let max_ul_qam = modulation_text(&pcc_str("ul_modulation"));

        Ok(DeviceSnapshot {
            family: DeviceFamily::Air6.as_str().into(),
            online: true,
            identity: DeviceIdentity {
                vendor: "SoftBank".into(),
                model: "SoftBank Air6".into(),
                fw_version,
                hw_version,
                build_date: jstr(&self.board_cache, "kernel"),
                imei: jstr(&dev, "imei"),
                imsi: jstr(&dev, "imsi"),
                iccid: jstr(&dev, "iccid"),
                sn: first_str(&[(&dev, "baseband"), (&dev, "firmware"), (&dev, "revision")]),
                operator: first_str(&[
                    (&dev, "operator_name"),
                    (&dev, "network_operator"),
                    (&dev, "sim_operator_name"),
                    (&dev, "sim_plmn"),
                ]),
                plmn: first_str(&[(&dev, "network_plmn"), (&dev, "registered_plmn"), (&dev, "plmn")]),
                apn: first_str(&[(&dev, "apn"), (&dev, "nw_apn")]),
                wan_ip,
                wan_ipv6,
                lan_ip,
                ..Default::default()
            },
            rf: RfTelemetry {
                rsrp,
                rsrq,
                sinr,
                rssi,
                score,
                grade_text,
                grade_tone,
                rank,
                cqi: jstr(&bi, "nr_cqi"),
                dl_mcs,
                ul_mcs,
                max_dl_qam,
                max_ul_qam,
                ca_summary,
                band_tag,
                rat_mode: format_rat_label(&raw_rat, &carriers),
                raw_mode: raw_rat,
                tx_power_pusch,
                tx_power_pucch,
                ..Default::default()
            },
            traffic: TrafficInfo {
                month_total_gb: total_gb,
                month_dl_gb: dl_gb,
                month_ul_gb: ul_gb,
                today_gb,
                down_kbps,
                up_kbps,
            },
            system: SystemInfo {
                cpu_pct,
                ram_pct,
                ram_used_kb,
                ram_total_kb,
                flash_pct: None,
                temp_c,
                uptime_sec,
                uptime_text: format_uptime(uptime_sec),
                online_duration: String::new(),
            },
            carriers,
            neighbors,
            client_count,
            ssids: Vec::new(),
            sms_unread: self.sms_unread,
            updated_at_ms: now,
        })
    }

    fn speed(&mut self, transport: &dyn HttpTransport) -> Result<SpeedSnapshot, CoreError> {
        if self.mac_available {
            if let Ok(mac) = self.optional_get(transport, "get_mac_throughput") {
                if jstr(&mac, "source") == "edmfapp" {
                    let (d, u) = parse_rates(&json!({}), &json!({}), &mac, &self.last_rat);
                    return Ok(SpeedSnapshot {
                        down_kbps: d,
                        up_kbps: u,
                        down_mbps: (d * 8.0 / 1000.0 * 100.0).round() / 100.0,
                        up_mbps: (u * 8.0 / 1000.0 * 100.0).round() / 100.0,
                    });
                }
            }
        }
        let lcd_v = self.optional_get(transport, "get_lcd_info")?;
        let lcd = lcd_v.get("lcd_info").cloned().unwrap_or_else(|| json!({}));
        let tp = self.optional_get(transport, "get_throughput")?;
        let rat = first_str(&[(&lcd, "network_type")]).to_string();
        if !rat.is_empty() {
            self.last_rat = rat.clone();
        }
        let (d, u) = parse_rates(&tp, &lcd, &json!({}), &self.last_rat);
        Ok(SpeedSnapshot {
            down_kbps: d,
            up_kbps: u,
            down_mbps: (d * 8.0 / 1000.0 * 100.0).round() / 100.0,
            up_mbps: (u * 8.0 / 1000.0 * 100.0).round() / 100.0,
        })
    }

    fn execute(
        &mut self,
        transport: &dyn HttpTransport,
        action: &str,
        payload: &Value,
    ) -> Result<String, CoreError> {
        let ok_json = |data: Value, msg: &str| {
            Ok(serde_json::to_string(&ApiEnvelope::ok(data, msg)).unwrap())
        };
        let err_json = |code: &str, msg: &str| {
            Ok(serde_json::to_string(&ApiEnvelope::<Value>::err(code, msg)).unwrap())
        };
        match action {
            "radioControls" => {
                let data = self.read_radio_controls(transport)?;
                ok_json(serde_json::to_value(data).unwrap(), "已读取射频配置")
            }
            "setRat" => {
                let mode = jstr(payload, "ratMode");
                if !matches!(mode.as_str(), "1" | "3" | "15" | "19" | "21") {
                    return err_json("VALIDATION", "不支持的网络模式");
                }
                let _ = self.api_post_form(transport, "set_rat", &[("rat", mode)], 15000)?;
                ok_json(json!({}), "网络模式已提交")
            }
            "setBands" => {
                let reset = payload.get("reset").and_then(|v| v.as_bool()).unwrap_or(false);
                let before = self.api_get(transport, "get_bandmode_str", 10000)?;
                let mut body = serde_json::Map::new();
                let nr_req: Vec<u16> = if reset {
                    parse_band_list(&jstr(&before, "support_nr_band"))
                } else {
                    payload
                        .get("nrBands")
                        .and_then(|v| v.as_array())
                        .map(|a| a.iter().filter_map(|x| x.as_u64().map(|n| n as u16)).collect())
                        .unwrap_or_default()
                };
                let lte_req: Vec<u16> = if reset {
                    parse_band_list(&jstr(&before, "support_lte_band"))
                } else {
                    payload
                        .get("lteBands")
                        .and_then(|v| v.as_array())
                        .map(|a| a.iter().filter_map(|x| x.as_u64().map(|n| n as u16)).collect())
                        .unwrap_or_default()
                };
                if !nr_req.is_empty() {
                    body.insert("set_nr_band".into(), json!(format_band_list(&nr_req)));
                }
                if !lte_req.is_empty() {
                    body.insert("set_lte_band".into(), json!(format_band_list(&lte_req)));
                }
                if body.is_empty() {
                    return err_json("VALIDATION", "请至少选择一个 4G 或 5G 频段");
                }
                let umts = jstr(&before, "current_umts_band");
                if !umts.is_empty() {
                    body.insert("set_umts_band".into(), json!(umts));
                }
                let _ = self.api_post_payload_with_token(transport, "set_bandmode_str", &Value::Object(body), 30000)?;
                ok_json(json!({}), if reset { "已恢复全频段" } else { "频段设置已提交" })
            }
            "lockCell" => {
                let rat = jstr(payload, "rat").to_ascii_lowercase();
                let arfcn = jstr(payload, "arfcn").parse::<i64>().unwrap_or(-1);
                let pci = jstr(payload, "pci").parse::<i64>().unwrap_or(-1);
                if (rat != "nr" && rat != "lte") || arfcn < 1 || pci < 0 {
                    return err_json("VALIDATION", "请填写有效的频点和 PCI");
                }
                let body = json!({
                    "act": if rat == "nr" { 11 } else { 7 },
                    "arfcn": arfcn,
                    "pci": pci,
                    "lock_mode": 3
                });
                let _ = self.api_post_payload_with_token(transport, "set_celllock", &body, 15000)?;
                ok_json(json!({}), "小区锁定指令已提交")
            }
            "unlockCell" => {
                let _ = self.api_post_payload_with_token(
                    transport,
                    "set_celllock_list",
                    &json!({ "lte_cell_count": 0, "nr_cell_count": 0, "lte_cell_list": [], "nr_cell_list": [] }),
                    15000,
                );
                let _ = self.api_post_payload_with_token(
                    transport,
                    "set_celllock",
                    &json!({ "act": 2, "arfcn": 0, "pci": 0, "lock_mode": 0 }),
                    15000,
                )?;
                ok_json(json!({}), "小区锁定已解除")
            }
            "wifiList" => {
                let list = self.read_wifi_list(transport)?;
                ok_json(serde_json::to_value(list).unwrap(), "已读取无线配置")
            }
            "wifiSave" => {
                let section = jstr(payload, "key");
                if section.is_empty() {
                    return err_json("VALIDATION", "无线配置标识为空");
                }
                let mut values = serde_json::Map::new();
                if let Some(ssid) = payload.get("ssid").and_then(|v| v.as_str()) {
                    if !ssid.trim().is_empty() {
                        values.insert("ssid".into(), json!(ssid.trim()));
                    }
                }
                if let Some(enabled) = payload.get("enabled").and_then(|v| v.as_bool()) {
                    values.insert("disabled".into(), json!(if enabled { "0" } else { "1" }));
                }
                if let Some(hidden) = payload.get("hidden").and_then(|v| v.as_bool()) {
                    values.insert("hidden".into(), json!(if hidden { "1" } else { "0" }));
                }
                if let Some(pw) = payload.get("password").and_then(|v| v.as_str()) {
                    if !pw.is_empty() {
                        if pw.len() < 8 || pw.len() > 63 {
                            return err_json("VALIDATION", "Wi-Fi 密码须为 8–63 位字符");
                        }
                        values.insert("key".into(), json!(pw));
                    }
                }
                let _ = self.ubus_call(
                    transport,
                    "uci",
                    "set",
                    json!({ "config": "wireless", "section": section, "values": Value::Object(values) }),
                )?;
                let _ = self.ubus_call(
                    transport,
                    "uci",
                    "apply",
                    json!({ "rollback": false, "timeout": 30 }),
                )?;
                let list = self.read_wifi_list(transport).unwrap_or_default();
                ok_json(serde_json::to_value(list).unwrap(), "Wi-Fi 设置已应用")
            }
            "clients" => {
                let list = self.read_clients(transport)?;
                ok_json(serde_json::to_value(list).unwrap(), "已读取接入设备")
            }
            "smsList" => {
                let raw = self.api_get(transport, "get_sms_messages", 12000)?;
                let box_data = Self::parse_sms_box(&raw)?;
                self.sms_unread = box_data.unread;
                ok_json(serde_json::to_value(box_data).unwrap(), "已读取短信")
            }
            "smsSend" => {
                let number = jstr(payload, "to");
                let text = payload.get("body").and_then(|v| v.as_str()).unwrap_or("").to_string();
                if number.is_empty() || text.is_empty() {
                    return err_json("VALIDATION", "请填写接收号码和短信内容");
                }
                let _ = self.api_post_form(
                    transport,
                    "send_sms_text",
                    &[("number", number), ("text", text)],
                    20000,
                )?;
                ok_json(json!({}), "短信已发送")
            }
            "smsDelete" => {
                let raw_id = jstr(payload, "rawId");
                if raw_id.is_empty() {
                    return err_json("VALIDATION", "短信索引无效");
                }
                let _ = self.api_post_form(
                    transport,
                    "delete_sms",
                    &[("message_indexes", raw_id)],
                    15000,
                )?;
                ok_json(json!({}), "短信已删除")
            }
            "smsRead" => {
                let mut keys: Vec<String> = payload
                    .get("readKeys")
                    .and_then(|v| v.as_array())
                    .map(|a| {
                        a.iter()
                            .filter_map(|x| x.as_str().map(|s| s.trim().to_string()))
                            .filter(|s| !s.is_empty())
                            .collect()
                    })
                    .unwrap_or_default();
                if keys.is_empty() {
                    let single = jstr(payload, "readKey");
                    if !single.is_empty() {
                        keys.push(single);
                    }
                }
                if keys.is_empty() {
                    return err_json("UNSUPPORTED", "设备未提供可保存的已读标识");
                }
                for key in keys {
                    let _ = self.api_post_form(transport, "mark_sms_read", &[("key", key)], 10000)?;
                    self.sms_unread = self.sms_unread.saturating_sub(1);
                }
                ok_json(json!({}), "已标记为已读")
            }
            "fotaCheck" => {
                let st = self.ubus_call(transport, "luci.air6-ota", "status", json!({}))?;
                let check = self.ubus_call(transport, "luci.air6-ota", "check", json!({})).unwrap_or(st.clone());
                let fota = FotaState {
                    current_version: first_str(&[(&check, "current_version"), (&st, "current_version")]),
                    latest_version: first_str(&[(&check, "latest_version"), (&st, "latest_version")]),
                    has_update: check.get("has_update").and_then(|v| v.as_bool()).unwrap_or(false),
                    auto_check: false,
                    message: first_str(&[(&check, "message"), (&st, "message")]),
                };
                ok_json(serde_json::to_value(fota).unwrap(), "已检查固件状态")
            }
            "at" => {
                let cmd = jstr(payload, "command");
                if !cmd.to_ascii_uppercase().starts_with("AT") {
                    return err_json("VALIDATION", "AT 指令必须以 AT 开头");
                }
                let r = self.api_post_form(transport, "exec_at", &[("command", cmd)], 15000)?;
                let out = first_str(&[(&r, "output"), (&r, "result")]);
                ok_json(json!(if out.is_empty() { "OK".into() } else { out }), "执行成功")
            }
            "reboot" => {
                let _ = self.ubus_call(transport, "system", "reboot", json!({}))?;
                ok_json(json!({}), "Air6 重启指令已发送")
            }
            "air6Tools" => {
                let st = self.read_air6_tools(transport);
                ok_json(serde_json::to_value(st).unwrap(), "已读取 cmodem 高级状态")
            }
            "air6SetCfun" => {
                let mode = jstr(payload, "mode");
                if !matches!(mode.as_str(), "0" | "1" | "4") {
                    return err_json("VALIDATION", "CFUN 模式无效");
                }
                let _ = self.api_post_form(transport, "set_cfun", &[("mode", mode)], 15000)?;
                let st = self.read_air6_tools(transport);
                ok_json(serde_json::to_value(st).unwrap(), "CFUN 模式已应用")
            }
            "air6SetUsb" => {
                let mode = jstr(payload, "mode");
                if !matches!(mode.as_str(), "rc" | "ep") {
                    return err_json("VALIDATION", "USB 模式须为 rc 或 ep");
                }
                let token = self.ensure_csrf_token(transport)?;
                let _ = self.api_post_form(transport, "set_usb_mode", &[("mode", mode), ("token", token)], 15000)?;
                let st = self.read_air6_tools(transport);
                ok_json(serde_json::to_value(&st).unwrap(), if st.usb_reboot_required { "USB 模式已保存，重启后生效" } else { "USB 模式已更新" })
            }
            "air6SetImei" => {
                let imei = jstr(payload, "imei");
                if imei.len() != 15 || !imei.bytes().all(|b| b.is_ascii_digit()) {
                    return err_json("VALIDATION", "IMEI 必须为 15 位数字");
                }
                let _ = self.api_post_form(transport, "set_imei", &[("imei", imei)], 15000)?;
                self.static_at_ms = 0;
                let st = self.read_air6_tools(transport);
                ok_json(serde_json::to_value(st).unwrap(), "IMEI 指令已提交")
            }
            "air6SetRfPower" => {
                let rat = jstr(payload, "rat").to_ascii_lowercase();
                let power = payload.get("power").and_then(|v| v.as_f64()).unwrap_or(-1.0);
                let enable = if Self::parse_bool(payload.get("enable")) { "1" } else { "0" };
                if (rat != "nr" && rat != "lte") || !(0.0..=29.0).contains(&power) {
                    return err_json("VALIDATION", "射频功率范围须为 0–29 dBm");
                }
                let bands = if rat == "nr" { "1,3,5,8,28,41,77,78,79" } else { "1,3,5,8,28,41" };
                let _ = self.api_post_form(
                    transport,
                    "set_rf_power",
                    &[("rat", rat), ("bands", bands.into()), ("power", format!("{}", power.round() as i32)), ("enable", enable.into())],
                    15000,
                )?;
                let st = self.read_air6_tools(transport);
                ok_json(serde_json::to_value(st).unwrap(), "射频功率命令已提交（此固件无回读接口）")
            }
            "air6SetCaSwitch" => {
                let rat = jstr(payload, "rat").to_ascii_lowercase();
                if rat != "lte" && rat != "nr" {
                    return err_json("VALIDATION", "制式须为 lte 或 nr");
                }
                let enabled = Self::parse_bool(payload.get("enabled"));
                let res = self.api_post_payload_with_token(
                    transport,
                    "set_ca_switch",
                    &json!({ "rat": rat, "enabled": enabled }),
                    20000,
                )?;
                if res.get("verified").and_then(|v| v.as_bool()) == Some(false) {
                    return err_json("WRITE_FAILED", "设置尚未确认，请重新读取配置核对");
                }
                let st = self.read_air6_tools(transport);
                ok_json(
                    serde_json::to_value(st).unwrap(),
                    &format!("{} CA 已{}", rat.to_ascii_uppercase(), if enabled { "开启" } else { "关闭" }),
                )
            }
            "air6SetCaCount" => {
                let dir = jstr(payload, "direction").to_ascii_lowercase();
                let count = payload.get("count").and_then(|v| v.as_u64()).unwrap_or(0);
                let max_v = match dir.as_str() {
                    "dl" => 4,
                    "ul" => 2,
                    _ => return err_json("VALIDATION", "方向须为 dl 或 ul"),
                };
                if !(1..=max_v).contains(&count) {
                    return err_json("VALIDATION", "载波数量超出支持范围");
                }
                let res = self.api_post_payload_with_token(
                    transport,
                    "set_ca_count",
                    &json!({ "direction": dir, "count": count }),
                    20000,
                )?;
                if res.get("verified").and_then(|v| v.as_bool()) == Some(false) {
                    return err_json("WRITE_FAILED", "数量设置尚未确认，请重新读取配置核对");
                }
                let st = self.read_air6_tools(transport);
                ok_json(
                    serde_json::to_value(st).unwrap(),
                    &format!("5G {}载波上限已设为 {}", if dir == "ul" { "上行" } else { "下行" }, count),
                )
            }
            "air6ReadBandRoles" => {
                let bm = self.api_get(transport, "get_bandmode_str", 10000)?;
                let nr_sup = parse_band_list(&jstr(&bm, "support_nr_band"));
                let lte_sup = parse_band_list(&jstr(&bm, "support_lte_band"));
                let mut req_bands = Vec::new();
                for b in nr_sup {
                    req_bands.push(json!({ "rat": 128, "band": b }));
                }
                for b in lte_sup {
                    req_bands.push(json!({ "rat": 4, "band": b }));
                }
                let res = self.api_post_payload_with_token(
                    transport,
                    "get_band_roles",
                    &json!({ "op": "band_roles", "params": { "bands": req_bands } }),
                    30000,
                )?;
                let supported = res.get("supported").and_then(|v| v.as_bool()).unwrap_or(false);
                let roles: Vec<Air6BandRole> = res
                    .get("bands")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|item| {
                                let rat = item.get("rat").and_then(|v| v.as_u64())? as u16;
                                let band = item.get("band").and_then(|v| v.as_u64())? as u16;
                                let mask = item.get("mask").and_then(|v| v.as_u64()).filter(|&m| m <= 3)? as u8;
                                let configured = item.get("configured").and_then(|v| v.as_bool()).unwrap_or(false);
                                Some(Air6BandRole { rat, band, mask, configured })
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                ok_json(
                    json!({ "supported": supported, "bands": roles }),
                    if supported { "已读取 P/S 主辅载波权限" } else { "当前基带不支持 P/S 权限" },
                )
            }
            "air6ApplyBandRoles" => {
                let items = payload
                    .get("items")
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default();
                if items.is_empty() {
                    return err_json("VALIDATION", "没有需要修改的 P/S 权限项");
                }
                let mut saved = 0usize;
                for item in items {
                    let rat = item.get("rat").and_then(|v| v.as_u64()).unwrap_or(0);
                    let band = item.get("band").and_then(|v| v.as_u64()).unwrap_or(0);
                    let mask = item.get("mask").and_then(|v| v.as_u64()).unwrap_or(99);
                    let expected = item.get("expected").and_then(|v| v.as_u64()).unwrap_or(99);
                    if !matches!(rat, 4 | 128) || band == 0 || mask > 3 || expected > 3 {
                        return err_json("VALIDATION", "P/S 权限参数无效");
                    }
                    let res = self.api_post_payload_with_token(
                        transport,
                        "set_band_roles",
                        &json!({
                            "op": "band_role_set",
                            "params": { "rat": rat, "band": band, "mask": mask, "expected": expected }
                        }),
                        25000,
                    )?;
                    if res.get("verified").and_then(|v| v.as_bool()) != Some(true) {
                        return err_json(
                            "WRITE_FAILED",
                            &format!("已保存 {} 项；B/n{} 保存结果未确认，请重新读取", saved, band),
                        );
                    }
                    saved += 1;
                }
                let _ = self.api_post_payload_with_token(
                    transport,
                    "reregister_band_roles",
                    &json!({ "op": "radio_reregister", "params": {} }),
                    30000,
                )?;
                ok_json(json!({ "saved": saved }), &format!("已保存 {} 个频段 P/S 权限并执行重新注册", saved))
            }
            "air6SetFailover" => {
                let kind = jstr(payload, "kind");
                let enabled = Self::parse_bool(payload.get("enabled"));
                let timeout = payload.get("timeout").and_then(|v| v.as_u64()).unwrap_or(90);
                if !matches!(kind.as_str(), "band" | "pci") || !matches!(timeout, 30 | 60 | 90 | 120 | 180 | 300 | 600) {
                    return err_json("VALIDATION", "自动回退参数无效");
                }
                let token = self.ensure_csrf_token(transport)?;
                let p = json!({ "kind": kind, "enabled": enabled, "timeout": timeout }).to_string();
                let _ = self.api_post_form(transport, "failover_save", &[("token", token), ("payload", p)], 15000)?;
                let st = self.read_air6_tools(transport);
                ok_json(serde_json::to_value(st).unwrap(), "自动回退设置已保存")
            }
            "air6SchedulerOp" => {
                let op = jstr(payload, "op");
                let token = self.ensure_csrf_token(transport)?;
                let (method, body_json) = match op.as_str() {
                    "toggle" => (
                        "scheduler_toggle",
                        json!({ "id": jstr(payload, "id"), "enabled": Self::parse_bool(payload.get("enabled")) }),
                    ),
                    "delete" => (
                        "scheduler_delete",
                        json!({ "id": jstr(payload, "id") }),
                    ),
                    "save" => {
                        let name = jstr(payload, "name");
                        let cron = jstr(payload, "cron");
                        let task_action = jstr(payload, "action");
                        let param_val = jstr(payload, "paramValue");
                        if name.is_empty() || cron.split_whitespace().count() != 5 {
                            return err_json("VALIDATION", "请填写任务名称和 5 段 Cron 表达式");
                        }
                        let params = match task_action.as_str() {
                            "rat" => json!({ "rat": if param_val.is_empty() { "19".into() } else { param_val } }),
                            "unlock" => json!({ "target": if param_val.is_empty() { "all".into() } else { param_val } }),
                            _ => return err_json("VALIDATION", "暂支持「切换制式」或「解除锁定」任务"),
                        };
                        (
                            "scheduler_save",
                            json!({ "name": name, "enabled": Self::parse_bool(payload.get("enabled")), "cron": cron, "action": task_action, "params": params }),
                        )
                    }
                    _ => return err_json("VALIDATION", "未知定时任务操作"),
                };
                let _ = self.api_post_form(transport, method, &[("token", token), ("payload", body_json.to_string())], 15000)?;
                let st = self.read_air6_tools(transport);
                ok_json(serde_json::to_value(st).unwrap(), "定时任务已更新")
            }
            "air6SetSmsStorage" => {
                let mode = jstr(payload, "mode").to_ascii_uppercase();
                if !matches!(mode.as_str(), "SIM" | "ME" | "MT") {
                    return err_json("VALIDATION", "短信存储位置须为 SIM / ME / MT");
                }
                let _ = self.api_post_payload(transport, "set_sms_storage_mode", &json!({ "mode": mode }), 15000)?;
                let st = self.read_air6_tools(transport);
                ok_json(serde_json::to_value(st).unwrap(), "短信存储位置已应用")
            }
            "air6SetSmsForward" => {
                let before = self.optional_get(transport, "get_sms_forward").unwrap_or_else(|_| json!({}));
                let mut merged = serde_json::Map::new();
                let keys = [
                    "forward_enable", "forward_number", "serverchan_enable", "serverchan_sendkey",
                    "email_enable", "email_smtp_server", "email_smtp_port", "email_smtp_security",
                    "email_smtp_user", "email_smtp_password", "email_from", "email_to", "email_subject",
                    "delete_rule", "cleanup_threshold", "cleanup_keep",
                ];
                for k in keys {
                    if let Some(v) = payload.get(k) {
                        merged.insert(k.into(), v.clone());
                    } else if let Some(v) = before.get(k) {
                        merged.insert(k.into(), v.clone());
                    }
                }
                let del_rule = merged.get("delete_rule").and_then(|v| v.as_str()).unwrap_or("none").to_string();
                merged.insert("auto_delete_forwarded".into(), json!(del_rule == "forward_success_oldest"));
                merged.insert("cleanup_enable".into(), json!(matches!(del_rule.as_str(), "low_space_forwarded_oldest" | "archive_local_oldest")));
                merged.insert("archive_cleanup_enable".into(), json!(del_rule == "archive_local_oldest"));
                let _ = self.api_post_payload(transport, "set_sms_forward", &Value::Object(merged), 15000)?;
                let st = self.read_air6_tools(transport);
                ok_json(serde_json::to_value(st).unwrap(), "短信转发与清理设置已保存")
            }
            "air6SetMultiCells" => {
                let mut lte_list = Vec::new();
                let mut nr_list = Vec::new();
                if let Some(arr) = payload.get("cells").and_then(|v| v.as_array()) {
                    for line in arr.iter().filter_map(|v| v.as_str()) {
                        let parts: Vec<&str> = line.split(|c: char| c == ',' || c.is_whitespace()).filter(|s| !s.is_empty()).collect();
                        if parts.len() != 3 { continue; }
                        let rat = parts[0].to_ascii_uppercase();
                        let (Ok(arfcn), Ok(pci)) = (parts[1].parse::<i64>(), parts[2].parse::<i64>()) else { continue };
                        if rat == "NR" {
                            nr_list.push(json!({ "nr_arfcn": arfcn, "pci": pci }));
                        } else if rat == "LTE" {
                            lte_list.push(json!({ "earfcn": arfcn, "pci": pci }));
                        }
                    }
                }
                let body = json!({
                    "lte_cell_count": lte_list.len(),
                    "nr_cell_count": nr_list.len(),
                    "lte_cell_list": lte_list,
                    "nr_cell_list": nr_list
                });
                let _ = self.api_post_payload_with_token(transport, "set_celllock_list", &body, 15000)?;
                let st = self.read_air6_tools(transport);
                ok_json(serde_json::to_value(st).unwrap(), "多小区锁定列表已提交")
            }
            _ => err_json("UNSUPPORTED", &format!("Air6 适配器暂不支持 {}", action)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::HttpResponse;
    use std::cell::RefCell;

    struct MockTransport {
        handler: Box<dyn Fn(&str, &str, &str, &str) -> HttpResponse>,
        calls: RefCell<Vec<(String, String, String)>>,
    }

    impl HttpTransport for MockTransport {
        fn execute(
            &self,
            method: &str,
            url: &str,
            content_type: &str,
            body: &str,
            _timeout_ms: u64,
        ) -> Result<HttpResponse, CoreError> {
            self.calls
                .borrow_mut()
                .push((method.into(), url.into(), body.into()));
            Ok((self.handler)(method, url, content_type, body))
        }
    }

    fn resp(status: i32, body: impl Into<String>) -> HttpResponse {
        HttpResponse {
            status,
            body: body.into(),
        }
    }

    #[test]
    fn detect_matches_cmodem_static_and_luci_login() {
        let t1 = MockTransport {
            handler: Box::new(|_, url, _, _| {
                if url.ends_with(CMODEM_STATIC) {
                    resp(200, "get_device_info admin/modem/cmodem/api get_bandinfo")
                } else {
                    resp(404, "")
                }
            }),
            calls: RefCell::new(Vec::new()),
        };
        assert!(detect(&t1, "http://192.168.1.1"));

        let t2 = MockTransport {
            handler: Box::new(|_, url, _, _| {
                if url.ends_with(LUCI_LOGIN) {
                    resp(200, "<form><input name=\"luci_password\" /></form>")
                } else {
                    resp(404, "")
                }
            }),
            calls: RefCell::new(Vec::new()),
        };
        assert!(detect(&t2, "http://192.168.1.1"));
    }

    #[test]
    fn connect_sends_luci_form_and_rejects_bad_password() {
        let ok_t = MockTransport {
            handler: Box::new(|method, url, ct, body| {
                if method == "POST" && url.ends_with(LUCI_LOGIN) {
                    assert!(ct.contains("application/x-www-form-urlencoded"));
                    assert_eq!(body, "luci_username=root&luci_password=pw%261");
                    resp(302, "")
                } else if url.contains("method=get_device_info") {
                    resp(200, r#"{"device_info":{"operator_name":"SoftBank","modem_model":"Air6"}}"#)
                } else if url.ends_with(UBUS_PATH) {
                    resp(200, r#"{"result":[0,{}]}"#)
                } else if url.ends_with(CMODEM_PAGE) {
                    resp(200, r#"{"sessionid":"0123456789abcdef0123456789abcdef"}"#)
                } else {
                    resp(200, "{}")
                }
            }),
            calls: RefCell::new(Vec::new()),
        };
        let mut engine = Air6Engine::new("http://192.168.1.1");
        let snap = engine.connect(&ok_t, "root", "pw&1").unwrap();
        assert_eq!(snap.family, "air6");
        assert_eq!(snap.identity.operator, "SoftBank");

        let bad_t = MockTransport {
            handler: Box::new(|method, url, _, _| {
                if method == "POST" && url.ends_with(LUCI_LOGIN) {
                    resp(200, "<input name=\"luci_password\" />")
                } else {
                    resp(404, "")
                }
            }),
            calls: RefCell::new(Vec::new()),
        };
        let mut engine2 = Air6Engine::new("http://192.168.1.1");
        let err = engine2.connect(&bad_t, "root", "wrong").unwrap_err();
        assert_eq!(err.code(), "AUTH_REJECTED");
    }

    #[test]
    fn sample_parses_2cc_nr_carriers_speed_and_radio_controls_and_sms() {
        let t = MockTransport {
            handler: Box::new(|_, url, _, _| {
                if url.contains("method=get_device_info") {
                    resp(200, r#"{"device_info":{"operator_name":"SoftBank","imei":"123456789012345"}}"#)
                } else if url.contains("method=get_lcd_info") {
                    resp(200, r#"{"lcd_info":{"network_type":"NR5G-SA","wan_ip":"10.0.0.2","mac_throughput_dl":80000,"mac_throughput_ul":16000}}"#)
                } else if url.contains("method=get_cainfo") {
                    resp(200, r#"{"nr_pcc_info":[{"nr_pcc_band":"78","nr_pcc_pci":"101","nr_pcc_arfcn":"633334","nr_pcc_dl_bandwidth":11,"nr_pcc_ul_bandwidth":11,"nr_pcc_ul_configured":"1"}],"nr_scc_info":[{"nr_scc_band":"41","nr_scc_pci":"102","nr_scc_arfcn":"504990","nr_scc_dl_bandwidth":11,"nr_scc_ul_configured":"0"}]}"#)
                } else if url.contains("method=get_signalstrength") {
                    resp(200, r#"{"nr_info":[{"rsrp":-82,"rsrq":-10,"sinr":22}]}"#)
                } else if url.contains("method=traffic_status") {
                    resp(200, r#"{"total_rx":2147483648,"total_tx":1073741824}"#)
                } else if url.contains("method=get_bandmode_str") {
                    resp(200, r#"{"support_nr_band":"1/3/28/41/77/78/79","current_nr_band":"41/78","support_lte_band":"1/3/8","current_lte_band":"1/3/8"}"#)
                } else if url.contains("method=get_rat") {
                    resp(200, r#"{"rat":"19"}"#)
                } else if url.contains("method=get_celllock") {
                    resp(200, r#"{"cell_lock_info":{"lock_mode":0}}"#)
                } else if url.contains("method=get_sms_messages") {
                    resp(200, r#"{"messages":[{"index":1,"type":"in","sender":"10086","time":"2026/12/01 09:00:00","content":"旧短信","is_read":"1"},{"index":2,"type":"in","sender":"10010","time":"2026/12/29 12:30:00","content":"您的验证码是：654321","is_read":"0"}]}"#)
                } else if url.ends_with(CMODEM_PAGE) {
                    resp(200, r#"{"sessionid":"0123456789abcdef0123456789abcdef"}"#)
                } else if url.ends_with(UBUS_PATH) {
                    resp(200, r#"{"result":[0,{}]}"#)
                } else {
                    resp(200, "{}")
                }
            }),
            calls: RefCell::new(Vec::new()),
        };
        let mut engine = Air6Engine::new("http://192.168.1.1");
        let snap = engine.sample(&t, true).unwrap();
        assert_eq!(snap.carriers.len(), 2);
        assert_eq!(snap.carriers[0].band, "N78");
        assert_eq!(snap.carriers[0].dl_mhz, Some(100.0));
        assert_eq!(snap.carriers[1].band, "N41");
        assert_eq!(snap.rf.rat_mode, "5G-A");
        assert_eq!(snap.traffic.down_kbps, 10.0);
        assert_eq!(snap.traffic.up_kbps, 2.0);
        assert_eq!(snap.traffic.month_total_gb, Some(3.0));

        let radio = engine.read_radio_controls(&t).unwrap();
        assert_eq!(radio.rat_mode, "19");
        assert!(radio.bands.is_locked);
        assert_eq!(radio.bands.nr_selected, vec![41, 78]);

        let sms_env: Value = serde_json::from_str(&engine.execute(&t, "smsList", &json!({})).unwrap()).unwrap();
        let inbox = sms_env.pointer("/data/inbox").unwrap().as_array().unwrap();
        assert_eq!(inbox.len(), 2);
        assert_eq!(inbox[0]["rawId"], "2");
        assert_eq!(inbox[0]["otpCode"], "654321");
        assert_eq!(sms_env.pointer("/data/unread").unwrap().as_u64(), Some(1));
    }

    #[test]
    fn sample_falls_back_to_traffic_daily_and_sms_read_posts_keys() {
        let t = MockTransport {
            handler: Box::new(|method, url, _, body| {
                if url.contains("method=get_device_info") {
                    resp(200, r#"{"device_info":{"operator_name":"SoftBank"}}"#)
                } else if url.contains("method=traffic_status") {
                    resp(200, r#"{"total_rx":0,"total_tx":0}"#)
                } else if url.contains("method=traffic_daily") {
                    resp(200, r#"{"daily":[{"date":"20261228","rx":1073741824,"tx":0},{"date":"20261229","rx":1073741824,"tx":536870912}]}"#)
                } else if url.contains("method=mark_sms_read") && method == "POST" {
                    assert_eq!(body, "key=rk_abc");
                    resp(200, r#"{"code":200}"#)
                } else if url.contains("method=get_sms_messages") {
                    resp(200, r#"{"messages":[{"index":9,"type":"in","sender":"10086","time":"1766971200","content":"hi","is_read":"0","read_key":"rk_abc"}]}"#)
                } else if url.ends_with(CMODEM_PAGE) {
                    resp(200, r#"{"sessionid":"0123456789abcdef0123456789abcdef"}"#)
                } else {
                    resp(200, "{}")
                }
            }),
            calls: RefCell::new(Vec::new()),
        };
        let mut engine = Air6Engine::new("http://192.168.1.1");
        let snap = engine.sample(&t, true).unwrap();
        assert_eq!(snap.traffic.month_total_gb, Some(2.5));
        assert_eq!(snap.traffic.today_gb, Some(1.5));

        let sms_env: Value = serde_json::from_str(&engine.execute(&t, "smsList", &json!({})).unwrap()).unwrap();
        assert_eq!(sms_env.pointer("/data/inbox/0/readKey").unwrap().as_str(), Some("rk_abc"));
        assert_eq!(sms_env.pointer("/data/inbox/0/time").unwrap().as_str(), Some("2025/12/29 09:20:00"));

        let read_env: Value = serde_json::from_str(&engine.execute(&t, "smsRead", &json!({ "readKeys": ["rk_abc"] })).unwrap()).unwrap();
        assert_eq!(read_env["ok"], true);
    }

    #[test]
    fn air6_root_array_daily_lan_ip_ipv6_and_cmodem_tools_work() {
        let t = MockTransport {
            handler: Box::new(|method, url, _, body| {
                if url.contains("method=get_device_info") {
                    resp(200, r#"{"device_info":{"operator_name":"中国移动","apn":"cmnet","modem_model":"Quectel RG620T-EU","baseband":"MOLY.NR16"}}"#)
                } else if url.contains("method=traffic_daily") {
                    resp(200, r#"[{"date":"20261228","rx":1073741824,"tx":0},{"date":"20261229","rx":536870912,"tx":536870912}]"#)
                } else if url.contains("method=get_bandinfo_fast") {
                    resp(200, r#"{"nr_cqi":13}"#)
                } else if url.contains("method=get_cfun") {
                    resp(200, r#"{"code":200,"mode":"1"}"#)
                } else if url.contains("method=get_usb_mode") {
                    resp(200, r#"{"code":200,"supported":true,"current_mode":"ep","mode":"ep","reboot_required":false}"#)
                } else if url.contains("method=failover_status") {
                    resp(200, r#"{"code":200,"kinds":{"band":{"enabled":true,"timeout":90},"pci":{"enabled":true,"timeout":90}}}"#)
                } else if url.contains("method=scheduler_list") {
                    resp(200, r#"{"code":200,"service_running":true,"tasks":[{"id":"t1","name":"切5G","enabled":true,"cron":"0 4 * * *","action":"rat","params":{"rat":"15"}}]}"#)
                } else if url.contains("method=get_sms_forward") {
                    resp(200, r#"{"code":200,"forward_enable":false,"delete_rule":"archive_local_oldest"}"#)
                } else if url.contains("method=get_sms_messages") {
                    resp(200, r#"{"sms_storage_mode":"ME","sms_storage":{"used":1,"total":50},"messages":[]}"#)
                } else if url.contains("method=failover_save") && method == "POST" {
                    assert!(body.contains("token=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"));
                    resp(200, r#"{"code":200}"#)
                } else if url.ends_with(CMODEM_PAGE) {
                    resp(200, r#"{"sessionid":"0123456789abcdef0123456789abcdef","token":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}"#)
                } else if url.ends_with(UBUS_PATH) && body.contains("network.interface") {
                    resp(200, r#"{"result":[0,{"interface":[{"interface":"lan","ipv4-address":[{"address":"192.168.1.1"}]},{"interface":"wan","ipv4-address":[{"address":"10.11.82.1"}],"ipv6-address":[{"address":"2409:895a::1"}]}]}]}"#)
                } else if url.ends_with(UBUS_PATH) && body.contains("\"board\"") {
                    resp(200, r#"{"result":[0,{"kernel":"5.15.0","release":{"distribution":"OpenWrt","version":"SNAPSHOT"}}]}"#)
                } else {
                    resp(200, "{}")
                }
            }),
            calls: RefCell::new(Vec::new()),
        };
        let mut engine = Air6Engine::new("http://192.168.1.1");
        let snap = engine.sample(&t, true).unwrap();
        assert_eq!(snap.identity.lan_ip, "192.168.1.1");
        assert_eq!(snap.identity.wan_ipv6, "2409:895a::1");
        assert_eq!(snap.identity.apn, "cmnet");
        assert_eq!(snap.identity.build_date, "5.15.0");
        assert_eq!(snap.identity.sn, "MOLY.NR16");
        assert_eq!(snap.rf.cqi, "13");
        assert_eq!(snap.traffic.today_gb, Some(1.0));
        assert_eq!(snap.traffic.month_total_gb, Some(2.0));

        let tools_env: Value = serde_json::from_str(&engine.execute(&t, "air6Tools", &json!({})).unwrap()).unwrap();
        assert_eq!(tools_env.pointer("/data/cfunMode").unwrap().as_str(), Some("1"));
        assert_eq!(tools_env.pointer("/data/usbCurrent").unwrap().as_str(), Some("ep"));
        assert_eq!(tools_env.pointer("/data/failoverBandTimeout").unwrap().as_u64(), Some(90));
        assert_eq!(tools_env.pointer("/data/tasks/0/name").unwrap().as_str(), Some("切5G"));
        assert_eq!(tools_env.pointer("/data/smsStorageMode").unwrap().as_str(), Some("ME"));

        let fo_env: Value = serde_json::from_str(&engine.execute(&t, "air6SetFailover", &json!({"kind":"band","enabled":true,"timeout":120})).unwrap()).unwrap();
        assert_eq!(fo_env["ok"], true);
    }

    #[test]
    fn air6_tx_power_ca_config_band_roles_and_rf_power_preserve_state() {
        let t = MockTransport {
            handler: Box::new(|method, url, _, body| {
                if url.contains("method=get_device_info") {
                    resp(200, r#"{"device_info":{"operator_name":"中国移动"}}"#)
                } else if url.contains("method=get_lcd_info") {
                    resp(200, r#"{"lcd_info":{"network_type":"NR5G-SA","tx_power":"21"}}"#)
                } else if url.contains("method=get_cainfo") {
                    resp(200, r#"{"nr_pcc_info":[{"nr_pcc_band":"41","nr_pcc_pci":"100","nr_pcc_arfcn":"504990","nr_pcc_dl_bandwidth":11,"nr_pcc_ul_configured":"1","nr_pcc_pusch_tx_pwr":"23","nr_pcc_pucch_tx_pwr":"18","nr_pcc_dl_mimo":"4","nr_pcc_dl_mcs":"22","nr_pcc_ul_mcs":"19","nr_pcc_dl_modulation":"4","nr_pcc_ul_modulation":"3"}]}"#)
                } else if url.contains("method=get_cfun") {
                    resp(200, r#"{"code":200,"mode":"1"}"#)
                } else if url.contains("method=get_ca_config") {
                    resp(200, r#"{"lte":{"code":200,"enabled":true},"nr":{"code":200,"enabled":true},"counts":{"dl":{"code":200,"count":4},"ul":{"code":200,"count":2}}}"#)
                } else if url.contains("method=set_ca_switch") && method == "POST" {
                    assert!(body.contains("token=bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"));
                    resp(200, r#"{"code":200,"rat":"nr","enabled":false,"verified":true}"#)
                } else if url.contains("method=set_ca_count") && method == "POST" {
                    assert!(body.contains("token=bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"));
                    resp(200, r#"{"code":200,"direction":"dl","count":3,"verified":true}"#)
                } else if url.contains("method=get_bandmode_str") {
                    resp(200, r#"{"support_nr_band":"41/78","support_lte_band":"3"}"#)
                } else if url.contains("method=get_band_roles") && method == "POST" {
                    resp(200, r#"{"code":200,"supported":true,"bands":[{"rat":128,"band":41,"mask":3,"configured":true},{"rat":128,"band":78,"mask":2,"configured":true},{"rat":4,"band":3,"mask":1,"configured":false}]}"#)
                } else if url.contains("method=set_band_roles") && method == "POST" {
                    resp(200, r#"{"code":200,"verified":true,"mask":1}"#)
                } else if url.contains("method=reregister_band_roles") && method == "POST" {
                    resp(200, r#"{"code":200,"message":"ok"}"#)
                } else if url.contains("method=set_rf_power") && method == "POST" {
                    resp(200, r#"{"code":200}"#)
                } else if url.ends_with(CMODEM_PAGE) {
                    resp(200, r#"{"sessionid":"0123456789abcdef0123456789abcdef","token":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"}"#)
                } else if url.ends_with(UBUS_PATH) {
                    resp(200, r#"{"result":[0,{}]}"#)
                } else {
                    resp(200, "{}")
                }
            }),
            calls: RefCell::new(Vec::new()),
        };
        let mut engine = Air6Engine::new("http://192.168.1.1");
        let snap = engine.sample(&t, true).unwrap();
        assert_eq!(snap.rf.tx_power_pusch, "23");
        assert_eq!(snap.rf.tx_power_pucch, "18");
        assert_eq!(snap.rf.rank, "4");
        assert_eq!(snap.rf.dl_mcs, "22");
        assert_eq!(snap.rf.ul_mcs, "19");
        assert_eq!(snap.rf.max_dl_qam, "256QAM");
        assert_eq!(snap.rf.max_ul_qam, "64QAM");

        let tools: Value = serde_json::from_str(&engine.execute(&t, "air6Tools", &json!({})).unwrap()).unwrap();
        assert_eq!(tools.pointer("/data/caSupported").and_then(|v| v.as_bool()), Some(true));
        assert_eq!(tools.pointer("/data/caLteEnabled").and_then(|v| v.as_bool()), Some(true));
        assert_eq!(tools.pointer("/data/caNrEnabled").and_then(|v| v.as_bool()), Some(true));
        assert_eq!(tools.pointer("/data/caDlCount").and_then(|v| v.as_u64()), Some(4));
        assert_eq!(tools.pointer("/data/caUlCount").and_then(|v| v.as_u64()), Some(2));

        let rf_res: Value = serde_json::from_str(&engine.execute(&t, "air6SetRfPower", &json!({"rat":"nr","power":26,"enable":true})).unwrap()).unwrap();
        assert_eq!(rf_res["ok"], true);
        assert_eq!(rf_res.pointer("/data/cfunMode").and_then(|v| v.as_str()), Some("1"));

        let sw_res: Value = serde_json::from_str(&engine.execute(&t, "air6SetCaSwitch", &json!({"rat":"nr","enabled":false})).unwrap()).unwrap();
        assert_eq!(sw_res["ok"], true);
        let cnt_res: Value = serde_json::from_str(&engine.execute(&t, "air6SetCaCount", &json!({"direction":"dl","count":3})).unwrap()).unwrap();
        assert_eq!(cnt_res["ok"], true);

        let br_res: Value = serde_json::from_str(&engine.execute(&t, "air6ReadBandRoles", &json!({})).unwrap()).unwrap();
        assert_eq!(br_res.pointer("/data/supported").and_then(|v| v.as_bool()), Some(true));
        assert_eq!(br_res.pointer("/data/bands").and_then(|v| v.as_array()).map(|a| a.len()), Some(3));

        let apply_res: Value = serde_json::from_str(&engine.execute(&t, "air6ApplyBandRoles", &json!({"items":[{"rat":128,"band":78,"mask":1,"expected":2}]})).unwrap()).unwrap();
        assert_eq!(apply_res["ok"], true);
    }
}
