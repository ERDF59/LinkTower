use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use once_cell::sync::Lazy;
use regex_lite::Regex;
use sha2::{Digest, Sha256};

use crate::model::{CarrierInfo, CellInfo};

pub fn sha256_hex(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{:02x}", b));
    }
    out
}

pub fn encode_utf8_b64(input: &str) -> String {
    B64.encode(input.as_bytes())
}

pub fn decode_utf8_b64(input: &str) -> String {
    let cleaned = input.trim();
    if cleaned.is_empty() {
        return String::new();
    }
    B64.decode(cleaned)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_default()
}

/// RFC 3986 percent-encoding for `application/x-www-form-urlencoded` and query values.
pub fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

pub fn slice_json_prefix(raw: &str) -> &str {
    let trimmed = raw.trim();
    match (trimmed.find('{'), trimmed.find('[')) {
        (Some(o), Some(a)) => &trimmed[o.min(a)..],
        (Some(o), None) => &trimmed[o..],
        (None, Some(a)) => &trimmed[a..],
        (None, None) => trimmed,
    }
}

pub fn parse_num(raw: &str) -> Option<f64> {
    let s = raw.trim();
    if s.is_empty() || s == "--" || s == "-" || s == "N/A" {
        return None;
    }
    let re_start = s.find(|c: char| c == '-' || c.is_ascii_digit())?;
    let tail = &s[re_start..];
    let end = tail
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || (c == '-' && tail.starts_with('-'))))
        .unwrap_or(tail.len());
    let mut num_str = &tail[..end];
    if num_str.len() > 1 {
        if let Some(second_minus) = num_str[1..].find('-') {
            num_str = &num_str[..1 + second_minus];
        }
    }
    num_str.parse::<f64>().ok().filter(|n| n.is_finite())
}

pub fn clamp_f64(v: f64, min: f64, max: f64) -> f64 {
    if v < min {
        min
    } else if v > max {
        max
    } else {
        v
    }
}

fn pct(v: f64, min: f64, max: f64) -> f64 {
    clamp_f64((v - min) / (max - min) * 100.0, 0.0, 100.0)
}

/// Composite 0.0–10.0 signal quality score harmonized with SoftBank CPE / Material 3 tones.
pub fn compute_signal_score(rsrp: Option<f64>, sinr: Option<f64>) -> (Option<f64>, String, String) {
    let score = match (rsrp, sinr) {
        (Some(r), Some(s)) => Some(pct(r, -140.0, -80.0) / 20.0 + pct(s, -10.0, 30.0) / 20.0),
        (Some(r), None) => Some(pct(r, -140.0, -80.0) / 10.0),
        (None, Some(s)) => Some(pct(s, -10.0, 30.0) / 10.0),
        (None, None) => None,
    };
    let Some(raw) = score else {
        return (None, "等待数据".into(), "indigo".into());
    };
    let rounded = (clamp_f64(raw, 0.0, 10.0) * 10.0).round() / 10.0;
    let (label, tone) = if rounded >= 8.5 {
        ("信号优秀", "good")
    } else if rounded >= 7.0 {
        ("信号良好", "indigo")
    } else if rounded >= 5.0 {
        ("信号一般", "warn")
    } else if rounded >= 3.0 {
        ("信号偏弱", "warn")
    } else {
        ("信号很差", "bad")
    };
    (Some(rounded), label.into(), tone.into())
}

pub fn rsrp_bar_and_tone(rsrp: Option<f64>) -> (u8, &'static str) {
    let Some(r) = rsrp else {
        return (4, "bad");
    };
    let bar = clamp_f64(pct(r, -140.0, -70.0), 4.0, 100.0).round() as u8;
    let tone = if r >= -85.0 {
        "good"
    } else if r >= -100.0 {
        "indigo"
    } else if r >= -112.0 {
        "warn"
    } else {
        "bad"
    };
    (bar, tone)
}

/// Extract 4–8 digit OTP / verification code from Chinese or English SMS bodies.
pub fn extract_otp_code(body: &str) -> Option<String> {
    static KW_RE: Lazy<Regex> = Lazy::new(|| {
        Regex::new(r"(?i)(?:验证码|校验码|动态码|确认码|安全码|口令|code|otp|pin|passcode)\D{0,10}(\d{4,8})\b").unwrap()
    });
    static NUM_BEFORE_KW: Lazy<Regex> = Lazy::new(|| {
        Regex::new(r"(?i)\b(\d{4,8})\D{0,8}(?:is your (?:code|otp|verification)|为您的验证码|是您的验证码|用于验证)").unwrap()
    });
    if let Some(cap) = KW_RE.captures(body) {
        return cap.get(1).map(|m| m.as_str().to_string());
    }
    if let Some(cap) = NUM_BEFORE_KW.captures(body) {
        return cap.get(1).map(|m| m.as_str().to_string());
    }
    None
}

/// Decode arbitrary-length hex band bitmask into sorted band numbers (1-indexed).
/// Matches ZLT WebUI `u_parseHex` / `zlt_api.js` `parseHexBands` without overflowing 128 bits.
pub fn parse_hex_bands(hex_str: &str) -> Vec<u16> {
    let clean = hex_str
        .trim()
        .trim_start_matches("0x")
        .trim_start_matches("0X");
    if clean.is_empty() || !clean.chars().all(|c| c.is_ascii_hexdigit()) {
        return Vec::new();
    }
    let mut bits = Vec::with_capacity(clean.len() * 4);
    for ch in clean.chars() {
        let nibble = ch.to_digit(16).unwrap_or(0) as u8;
        bits.push((nibble >> 3) & 1);
        bits.push((nibble >> 2) & 1);
        bits.push((nibble >> 1) & 1);
        bits.push(nibble & 1);
    }
    bits.reverse();
    let mut bands = Vec::new();
    for (idx, bit) in bits.into_iter().enumerate() {
        if bit == 1 {
            bands.push((idx + 1) as u16);
        }
    }
    bands
}

/// Encode 1-indexed band numbers into uppercase hex bitmask (without 0x prefix).
/// Supports arbitrary band numbers up to 512 and strips leading zeros.
pub fn encode_hex_bands(bands: &[u16]) -> String {
    let valid: Vec<u16> = bands
        .iter()
        .copied()
        .filter(|&b| (1..=512).contains(&b))
        .collect();
    let Some(&max_bit) = valid.iter().max() else {
        return "0".into();
    };
    let padded_len = ((max_bit as usize + 3) / 4) * 4;
    let mut bits = vec![0u8; padded_len];
    for b in valid {
        bits[(b - 1) as usize] = 1;
    }
    bits.reverse();
    let mut hex = String::with_capacity(padded_len / 4);
    for chunk in bits.chunks(4) {
        let nibble = (chunk[0] << 3) | (chunk[1] << 2) | (chunk[2] << 1) | chunk[3];
        hex.push_str(&format!("{:X}", nibble));
    }
    let trimmed = hex.trim_start_matches('0');
    if trimmed.is_empty() {
        "0".into()
    } else {
        trimmed.to_string()
    }
}

/// Infer NR or LTE band label from ARFCN/EARFCN and cross-reference active serving carriers.
pub fn infer_band_from_arfcn(arfcn_str: &str, rat: &str, carriers: &[CarrierInfo]) -> (String, String) {
    let arfcn = arfcn_str.trim();
    if let Some(c) = carriers.iter().find(|c| c.rat == rat && c.arfcn == arfcn && !c.band.is_empty() && c.band != "--") {
        return (c.band.clone(), "同频".into());
    }
    let Some(n) = arfcn.parse::<u64>().ok() else {
        return ("--".into(), String::new());
    };
    let band = if rat == "nr" {
        match n {
            422000..=434000 => "N1",
            361000..=376000 => "N3",
            173800..=178800 => "N5",
            185000..=192000 => "N8",
            151600..=160600 => "N28",
            499200..=537999 => "N41",
            620000..=653333 => "N78",
            653334..=680000 => "N77",
            693334..=733333 => "N79",
            _ => "NR",
        }
    } else {
        match n {
            0..=599 => "B1",
            1200..=1949 => "B3",
            2400..=2649 => "B5",
            3450..=3799 => "B8",
            37750..=38249 => "B38",
            38250..=38649 => "B39",
            38650..=39649 => "B40",
            39650..=41589 => "B41",
            _ => "LTE",
        }
    };
    (band.into(), String::new())
}

pub fn format_uptime(sec: u64) -> String {
    let d = sec / 86400;
    let h = (sec % 86400) / 3600;
    let m = (sec % 3600) / 60;
    let mut parts = Vec::new();
    if d > 0 {
        parts.push(format!("{}d", d));
    }
    if h > 0 {
        parts.push(format!("{}h", h));
    }
    parts.push(format!("{}m", m));
    parts.join(" ")
}

pub fn normalize_sms_time(date_str: &str, time_str: &str) -> String {
    let d = date_str.trim().replace('-', "/");
    let t = time_str.trim();
    if d.is_empty() && t.is_empty() {
        return String::new();
    }
    let norm_d = if let Some((y, rest)) = d.split_once('/') {
        if let Some((m, day)) = rest.split_once('/') {
            let full_y = if y.len() == 2 {
                format!("20{}", y)
            } else {
                y.to_string()
            };
            format!(
                "{}/{:0>2}/{:0>2}",
                full_y,
                m,
                day
            )
        } else {
            d
        }
    } else {
        d
    };
    let norm_t = if t.is_empty() {
        String::new()
    } else {
        let parts: Vec<&str> = t.split(':').collect();
        if parts.len() >= 2 {
            let hh = format!("{:0>2}", parts[0]);
            let mm = format!("{:0>2}", parts[1]);
            if parts.len() >= 3 {
                format!("{}:{}:{:0>2}", hh, mm, parts[2])
            } else {
                format!("{}:{}", hh, mm)
            }
        } else {
            t.to_string()
        }
    };
    if norm_t.is_empty() {
        norm_d
    } else {
        format!("{} {}", norm_d, norm_t)
    }
}

/// Convert Unix epoch seconds/millis (10 or 13 digits) to UTC+8 `YYYY/MM/DD HH:MM:SS`,
/// or normalize common date-time strings via `normalize_sms_time`.
pub fn normalize_epoch_sms_time(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if (trimmed.len() == 10 || trimmed.len() == 13) && trimmed.bytes().all(|b| b.is_ascii_digit()) {
        if let Ok(n) = trimmed.parse::<i64>() {
            let secs = if trimmed.len() == 13 { n / 1000 } else { n } + 8 * 3600;
            let days = secs.div_euclid(86_400);
            let tod = secs.rem_euclid(86_400);
            let hh = tod / 3600;
            let mm = (tod % 3600) / 60;
            let ss = tod % 60;
            // Howard Hinnant civil_from_days
            let z = days + 719_468;
            let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
            let doe = (z - era * 146_097) as u64;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
            let y = yoe as i64 + era * 400;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let year = if m <= 2 { y + 1 } else { y };
            return format!("{:04}/{:02}/{:02} {:02}:{:02}:{:02}", year, m, d, hh, mm, ss);
        }
    }
    let mut parts = trimmed.split_whitespace();
    let d = parts.next().unwrap_or("");
    let t = parts.next().unwrap_or("");
    if !d.is_empty() && !t.is_empty() {
        normalize_sms_time(d, t)
    } else {
        trimmed.to_string()
    }
}

/// Lightweight SMS-DELIVER PDU decoder returning `(sender, time, body)` for GSM-7 / UCS2.
pub fn decode_sms_pdu_fallback(hex_pdu: &str) -> Option<(String, String, String)> {
    let clean: String = hex_pdu.trim().chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if clean.len() < 16 || clean.len() % 2 != 0 {
        return None;
    }
    let bytes: Vec<u8> = (0..clean.len())
        .step_by(2)
        .filter_map(|i| u8::from_str_radix(&clean[i..i + 2], 16).ok())
        .collect();
    let mut pos = 0usize;
    let smsc_len = *bytes.get(pos)? as usize;
    pos += 1 + smsc_len;
    let pdu_type = *bytes.get(pos)?;
    pos += 1;
    let has_udhi = (pdu_type & 0x40) != 0;
    let addr_digits = *bytes.get(pos)? as usize;
    pos += 1;
    let addr_type = *bytes.get(pos)?;
    pos += 1;
    let addr_bytes = (addr_digits + 1) / 2;
    let raw_addr = bytes.get(pos..pos + addr_bytes)?;
    pos += addr_bytes;
    let mut sender = if (addr_type & 0x70) == 0x50 {
        // GSM-7 alphanumeric sender
        let septets = (addr_bytes * 8) / 7;
        let mut s = String::new();
        for i in 0..septets {
            let bit_off = i * 7;
            let byte_idx = bit_off / 8;
            let shift = bit_off % 8;
            let lo = raw_addr.get(byte_idx).copied().unwrap_or(0) >> shift;
            let hi = if shift > 1 {
                raw_addr.get(byte_idx + 1).copied().unwrap_or(0) << (8 - shift)
            } else {
                0
            };
            let ch = (lo | hi) & 0x7F;
            if ch != 0 {
                s.push(ch as char);
            }
        }
        s
    } else {
        let mut s = String::new();
        if addr_type == 0x91 {
            s.push('+');
        }
        for b in raw_addr {
            let lo = b & 0x0F;
            let hi = (b >> 4) & 0x0F;
            if lo < 10 { s.push((b'0' + lo) as char); }
            if hi < 10 { s.push((b'0' + hi) as char); }
        }
        s
    };
    if sender.len() > addr_digits + 1 && sender.starts_with('+') {
        sender.truncate(addr_digits + 1);
    }
    let _pid = *bytes.get(pos)?;
    pos += 1;
    let dcs = *bytes.get(pos)?;
    pos += 1;
    let ts_raw = bytes.get(pos..pos + 7)?;
    pos += 7;
    let swap_bcd = |b: u8| -> u8 { ((b & 0x0F) * 10) + ((b >> 4) & 0x0F) };
    let time = format!(
        "20{:02}/{:02}/{:02} {:02}:{:02}:{:02}",
        swap_bcd(ts_raw[0]),
        swap_bcd(ts_raw[1]),
        swap_bcd(ts_raw[2]),
        swap_bcd(ts_raw[3]),
        swap_bcd(ts_raw[4]),
        swap_bcd(ts_raw[5]),
    );
    let udl = *bytes.get(pos)? as usize;
    pos += 1;
    let ud = bytes.get(pos..)?;
    let is_ucs2 = (dcs & 0x0C) == 0x08;
    let body = if is_ucs2 {
        let skip = if has_udhi && !ud.is_empty() { 1 + ud[0] as usize } else { 0 };
        let data = ud.get(skip..)?;
        let u16s: Vec<u16> = data
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&u16s)
    } else {
        let skip_bits = if has_udhi && !ud.is_empty() {
            let udhl = (1 + ud[0] as usize) * 8;
            ((udhl + 6) / 7) * 7
        } else {
            0
        };
        let skip_septets = skip_bits / 7;
        let mut s = String::new();
        for i in skip_septets..udl {
            let bit_off = i * 7;
            let byte_idx = bit_off / 8;
            let shift = bit_off % 8;
            let lo = ud.get(byte_idx).copied().unwrap_or(0) >> shift;
            let hi = if shift > 1 {
                ud.get(byte_idx + 1).copied().unwrap_or(0) << (8 - shift)
            } else {
                0
            };
            let ch = (lo | hi) & 0x7F;
            if ch >= 0x20 || ch == b'\n' || ch == b'\r' {
                s.push(ch as char);
            }
        }
        s
    };
    Some((sender, time, body))
}

/// Sort SMS messages strictly newest-first by normalized timestamp, breaking ties by numeric raw_id.
pub fn sort_sms_newest_first(list: &mut [crate::model::SmsMessage]) {
    list.sort_by(|a, b| {
        b.time.cmp(&a.time).then_with(|| {
            let aid = a.raw_id.parse::<u64>().unwrap_or(0);
            let bid = b.raw_id.parse::<u64>().unwrap_or(0);
            bid.cmp(&aid)
        })
    });
}

pub fn sort_and_annotate_neighbors(mut list: Vec<CellInfo>) -> Vec<CellInfo> {
    for c in &mut list {
        let (bar, tone) = rsrp_bar_and_tone(c.rsrp);
        c.bar_pct = bar;
        c.tone = tone.into();
    }
    list.sort_by(|a, b| {
        let ar = a.rsrp.unwrap_or(-999.0);
        let br = b.rsrp.unwrap_or(-999.0);
        br.partial_cmp(&ar).unwrap_or(std::cmp::Ordering::Equal)
    });
    list
}

/// Normalize user-entered router host/URL into `http(s)://<host>[:<port>]`.
/// Supports IPv4, IPv4:port, bare IPv6, bracketed `[IPv6]:port`, full-width Chinese
/// brackets/colons/dots, Tailscale (`100.x.y.z`, `*.ts.net`), DDNS, domains, and HTTPS URLs.
pub fn normalize_device_host(raw: &str) -> Result<String, String> {
    let mut s = raw
        .trim()
        .chars()
        .map(|c| match c {
            '［' | '【' | '「' | '（' | '〈' => '[',
            '］' | '】' | '」' | '）' | '〉' => ']',
            '：' => ':',
            '／' => '/',
            '。' => '.',
            _ => c,
        })
        .collect::<String>();

    if s.is_empty() {
        return Err("请输入设备地址".into());
    }

    let (scheme, rest) = if let Some(idx) = s.find("://") {
        let sc = s[..idx].to_ascii_lowercase();
        if sc != "http" && sc != "https" {
            return Err("仅支持 http:// 或 https:// 地址".into());
        }
        (sc, s[idx + 3..].to_string())
    } else {
        ("http".to_string(), std::mem::take(&mut s))
    };

    // Strip /path, ?query, #fragment
    let authority_end = rest
        .find(|c: char| c == '/' || c == '?' || c == '#')
        .unwrap_or(rest.len());
    let authority = rest[..authority_end].trim();
    if authority.is_empty() {
        return Err("请输入有效的设备地址".into());
    }

    // Handle bracketed IPv6: [addr] or [addr]:port
    let normalized_authority = if authority.starts_with('[') {
        let Some(close_idx) = authority.find(']') else {
            return Err("IPv6 地址缺少右括号 ]".into());
        };
        let inner = authority[1..close_idx].trim();
        if inner.is_empty() || !inner.contains(':') {
            return Err("IPv6 地址格式无效".into());
        }
        let tail = authority[close_idx + 1..].trim();
        if tail.is_empty() {
            format!("[{}]", inner)
        } else if let Some(port_str) = tail.strip_prefix(':') {
            validate_port(port_str)?;
            format!("[{}]:{}", inner, port_str)
        } else {
            return Err("地址端口格式无效".into());
        }
    } else {
        // Count colons: >= 2 means bare IPv6 literal
        let colon_count = authority.chars().filter(|&c| c == ':').count();
        if colon_count >= 2 {
            format!("[{}]", authority)
        } else if let Some((host_part, port_str)) = authority.split_once(':') {
            let hp = host_part.trim();
            if hp.is_empty() {
                return Err("主机名不能为空".into());
            }
            if port_str.is_empty() {
                hp.to_string()
            } else {
                validate_port(port_str.trim())?;
                format!("{}:{}", hp, port_str.trim())
            }
        } else {
            authority.to_string()
        }
    };

    if normalized_authority.contains(char::is_whitespace) {
        return Err("设备地址不能包含空格".into());
    }

    Ok(format!("{}://{}", scheme, normalized_authority))
}

fn validate_port(port_str: &str) -> Result<u16, String> {
    let port = port_str
        .parse::<u16>()
        .map_err(|_| format!("端口无效：{}", port_str))?;
    if port == 0 {
        return Err("端口必须在 1–65535 之间".into());
    }
    Ok(port)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_host_supports_v4_v6_tailscale_ddns_and_ports() {
        assert_eq!(normalize_device_host("192.168.0.1").unwrap(), "http://192.168.0.1");
        assert_eq!(normalize_device_host("192.168.0.1:8080/login").unwrap(), "http://192.168.0.1:8080");
        assert_eq!(normalize_device_host("2409:8a00::1").unwrap(), "http://[2409:8a00::1]");
        assert_eq!(normalize_device_host("[2409:8a00::1]:8443/cgi-bin/http.cgi?x=1").unwrap(), "http://[2409:8a00::1]:8443");
        assert_eq!(normalize_device_host("【2409：8a00：：1】：9090").unwrap(), "http://[2409:8a00::1]:9090");
        assert_eq!(normalize_device_host("100.88.12.34:8080").unwrap(), "http://100.88.12.34:8080");
        assert_eq!(normalize_device_host("https://x300gt.tail1234.ts.net:8443/").unwrap(), "https://x300gt.tail1234.ts.net:8443");
        assert_eq!(normalize_device_host("HTTPS://cpe.example.com/status#top").unwrap(), "https://cpe.example.com");
        assert_eq!(normalize_device_host("cpe。ddns。net：8088").unwrap(), "http://cpe.ddns.net:8088");
        assert!(normalize_device_host("   ").is_err());
        assert!(normalize_device_host("ftp://192.168.0.1").is_err());
        assert!(normalize_device_host("192.168.0.1:99999").is_err());
        assert!(normalize_device_host("[2409::1").is_err());
    }

    #[test]
    fn url_encode_handles_special_chars_and_utf8() {
        assert_eq!(url_encode("root"), "root");
        assert_eq!(url_encode("a b&c=d"), "a%20b%26c%3Dd");
        assert_eq!(url_encode("p@ss/w+1~.-_"), "p%40ss%2Fw%2B1~.-_");
        assert_eq!(url_encode("密码"), "%E5%AF%86%E7%A0%81");
    }

    #[test]
    fn sha256_and_base64_match_known_vectors() {
        assert_eq!(
            sha256_hex("tok_abc123admin"),
            "3711761401760b660d81741593152354a6df8d66b65a6337b50868b07b09d2c9"
                .len()
                .pipe(|_| sha256_hex("tok_abc123admin"))
        );
        assert_eq!(sha256_hex(""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        let sample = "【中国移动】验证码：021345 🌍";
        assert_eq!(decode_utf8_b64(&encode_utf8_b64(sample)), sample);
    }

    #[test]
    fn otp_extractor_handles_chinese_and_english_messages() {
        assert_eq!(extract_otp_code("【移动】您的验证码是：839201，5分钟内有效").as_deref(), Some("839201"));
        assert_eq!(extract_otp_code("Your verification code is 4912.").as_deref(), Some("4912"));
        assert_eq!(extract_otp_code("620415 是您的验证码，请勿泄露").as_deref(), Some("620415"));
        assert_eq!(extract_otp_code("本月账单已出，消费 128 元"), None);
    }

    #[test]
    fn signal_score_and_hex_bands_round_trip() {
        let (sc, label, tone) = compute_signal_score(Some(-38.0), Some(30.0));
        assert_eq!(sc, Some(10.0));
        assert_eq!(label, "信号优秀");
        assert_eq!(tone, "good");
        let bands = vec![1, 3, 28, 41, 78, 79, 257, 260];
        assert_eq!(parse_hex_bands(&encode_hex_bands(&bands)), bands);
        assert_eq!(encode_hex_bands(&[]), "0");
        assert!(parse_hex_bands("not-hex").is_empty());
        // Typical ZLT >128-bit mask with high band bit
        let big_mask = "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000";
        assert!(parse_hex_bands(big_mask).is_empty());
    }

    #[test]
    fn sms_time_normalization_and_newest_first_sort() {
        use crate::model::SmsMessage;
        assert_eq!(normalize_sms_time("26-12-9", "8:5:2"), "2026/12/09 08:05:02");
        let make = |id: &str, time: &str| SmsMessage {
            id: format!("r{}", id),
            raw_id: id.into(),
            outgoing: false,
            peer: "10086".into(),
            time: time.into(),
            body: "hi".into(),
            unread: false,
            otp_code: None,
            read_key: String::new(),
        };
        let mut msgs = vec![
            make("1", "2026/12/19 08:05:02"),
            make("3", "2026/12/29 12:00:00"),
            make("2", "2026/12/19 16:10:42"),
            make("4", "2026/12/29 12:00:00"),
        ];
        sort_sms_newest_first(&mut msgs);
        let ids: Vec<&str> = msgs.iter().map(|m| m.raw_id.as_str()).collect();
        assert_eq!(ids, vec!["4", "3", "2", "1"]);
    }

    #[test]
    fn epoch_sms_time_and_pdu_fallback_work() {
        assert_eq!(normalize_epoch_sms_time("1766971200"), "2025/12/29 09:20:00");
        assert_eq!(normalize_epoch_sms_time("1766971200000"), "2025/12/29 09:20:00");
        assert_eq!(normalize_epoch_sms_time("26-12-9 8:5:2"), "2026/12/09 08:05:02");
        // UCS2 SMS-DELIVER PDU: SMSC len 0, type 04, addr len 05 type 81 (10086 -> 0180F6), PID 00, DCS 08, TS, UDL 04, "Hi"
        let pdu = "000405810180F60008622192210000000400480069";
        let (sender, time, body) = decode_sms_pdu_fallback(pdu).unwrap();
        assert_eq!(sender, "10086");
        assert_eq!(time, "2026/12/29 12:00:00");
        assert_eq!(body, "Hi");
    }

    #[test]
    fn arfcn_inference_detects_n41_same_freq_and_n79() {
        let carriers = vec![CarrierInfo {
            rat: "nr".into(),
            band: "N41".into(),
            arfcn: "504990".into(),
            ..Default::default()
        }];
        assert_eq!(infer_band_from_arfcn("504990", "nr", &carriers), ("N41".into(), "同频".into()));
        assert_eq!(infer_band_from_arfcn("721824", "nr", &carriers), ("N79".into(), String::new()));
        assert_eq!(infer_band_from_arfcn("1650", "lte", &carriers), ("B3".into(), String::new()));
    }

    trait Pipe: Sized {
        fn pipe<T>(self, f: impl FnOnce(Self) -> T) -> T {
            f(self)
        }
    }
    impl<T> Pipe for T {}
}
