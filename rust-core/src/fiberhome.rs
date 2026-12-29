use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::model::*;
use crate::session::DeviceEngine;
use crate::transport::{CoreError, HttpTransport};
use crate::util::*;

const IV_DERIVED: &[u8; 16] = b"opqrstuvwxyz{|}~";
const IV_SESSION16: &[u8; 16] = b"pqrstuvwxyz{|}~\x7f";
const DEFAULT_SEED: &str = "Bfx18";
const SEED_POSITIONS: [usize; 5] = [5, 7, 10, 11, 13];
const JSON_CT: &str = "application/json; charset=UTF-8";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LineMode {
    Enc,
    Web,
    Tool,
    Legacy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CipherMode {
    Derived,
    Session16,
    None,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
struct LineProfile {
    id: &'static str,
    mode: LineMode,
    cipher: CipherMode,
    sid_path: &'static str,
    sign_path: &'static str,
    data_null: &'static str,
    data_obj: &'static str,
    tool_path: &'static str,
}

const LINE_PROFILES: [LineProfile; 6] = [
    LineProfile {
        id: "fh_api_tmp",
        mode: LineMode::Enc,
        cipher: CipherMode::Derived,
        sid_path: "/fh_api/tmp/FHNCAPIS?ajaxmethod=get_refresh_sessionid",
        sign_path: "/fh_api/sign/DO_WEB_LOGIN",
        data_null: "/fh_api/tmp/FHNCAPIS",
        data_obj: "/fh_api/tmp/FHAPIS",
        tool_path: "/api/tmp/FHTOOLAPIS",
    },
    LineProfile {
        id: "api_tmp",
        mode: LineMode::Web,
        cipher: CipherMode::Session16,
        sid_path: "/api/tmp/FHNCAPIS?ajaxmethod=get_refresh_sessionid",
        sign_path: "/api/sign/DO_WEB_LOGIN",
        data_null: "/api/tmp/FHNCAPIS",
        data_obj: "/api/tmp/FHAPIS",
        tool_path: "/api/tmp/FHTOOLAPIS",
    },
    LineProfile {
        id: "api_tmp_plain",
        mode: LineMode::Web,
        cipher: CipherMode::None,
        sid_path: "/api/tmp/FHNCAPIS?ajaxmethod=get_refresh_sessionid",
        sign_path: "/api/sign/DO_WEB_LOGIN",
        data_null: "/api/tmp/FHNCAPIS",
        data_obj: "/api/tmp/FHAPIS",
        tool_path: "/api/tmp/FHTOOLAPIS",
    },
    LineProfile {
        id: "fh_api_tool",
        mode: LineMode::Tool,
        cipher: CipherMode::None,
        sid_path: "/fh_api/tmp/FHTOOLAPIS?ajaxmethod=get_refresh_sessionid",
        sign_path: "",
        data_null: "/fh_api/tmp/FHTOOLAPIS",
        data_obj: "/fh_api/tmp/FHTOOLAPIS",
        tool_path: "/fh_api/tmp/FHTOOLAPIS",
    },
    LineProfile {
        id: "fh_api_direct",
        mode: LineMode::Enc,
        cipher: CipherMode::Derived,
        sid_path: "/fh_api/FHNCAPIS?ajaxmethod=get_refresh_sessionid",
        sign_path: "/fh_api/sign/DO_WEB_LOGIN",
        data_null: "/fh_api/FHNCAPIS",
        data_obj: "/fh_api/FHAPIS",
        tool_path: "/api/tmp/FHTOOLAPIS",
    },
    LineProfile {
        id: "root_tmp",
        mode: LineMode::Legacy,
        cipher: CipherMode::Session16,
        sid_path: "/tmp/FHNCAPIS?ajaxmethod=get_refresh_sessionid",
        sign_path: "/sign/DO_WEB_LOGIN",
        data_null: "/tmp/FHNCAPIS",
        data_obj: "/tmp/FHAPIS",
        tool_path: "/api/tmp/FHTOOLAPIS",
    },
];

// ============================================================
// Pure-Rust AES-128-CBC (PKCS#7) matching upstream_local.js
// ============================================================

const SBOX: [u8; 256] = [
    0x63,0x7c,0x77,0x7b,0xf2,0x6b,0x6f,0xc5,0x30,0x01,0x67,0x2b,0xfe,0xd7,0xab,0x76,
    0xca,0x82,0xc9,0x7d,0xfa,0x59,0x47,0xf0,0xad,0xd4,0xa2,0xaf,0x9c,0xa4,0x72,0xc0,
    0xb7,0xfd,0x93,0x26,0x36,0x3f,0xf7,0xcc,0x34,0xa5,0xe5,0xf1,0x71,0xd8,0x31,0x15,
    0x04,0xc7,0x23,0xc3,0x18,0x96,0x05,0x9a,0x07,0x12,0x80,0xe2,0xeb,0x27,0xb2,0x75,
    0x09,0x83,0x2c,0x1a,0x1b,0x6e,0x5a,0xa0,0x52,0x3b,0xd6,0xb3,0x29,0xe3,0x2f,0x84,
    0x53,0xd1,0x00,0xed,0x20,0xfc,0xb1,0x5b,0x6a,0xcb,0xbe,0x39,0x4a,0x4c,0x58,0xcf,
    0xd0,0xef,0xaa,0xfb,0x43,0x4d,0x33,0x85,0x45,0xf9,0x02,0x7f,0x50,0x3c,0x9f,0xa8,
    0x51,0xa3,0x40,0x8f,0x92,0x9d,0x38,0xf5,0xbc,0xb6,0xda,0x21,0x10,0xff,0xf3,0xd2,
    0xcd,0x0c,0x13,0xec,0x5f,0x97,0x44,0x17,0xc4,0xa7,0x7e,0x3d,0x64,0x5d,0x19,0x73,
    0x60,0x81,0x4f,0xdc,0x22,0x2a,0x90,0x88,0x46,0xee,0xb8,0x14,0xde,0x5e,0x0b,0xdb,
    0xe0,0x32,0x3a,0x0a,0x49,0x06,0x24,0x5c,0xc2,0xd3,0xac,0x62,0x91,0x95,0xe4,0x79,
    0xe7,0xc8,0x37,0x6d,0x8d,0xd5,0x4e,0xa9,0x6c,0x56,0xf4,0xea,0x65,0x7a,0xae,0x08,
    0xba,0x78,0x25,0x2e,0x1c,0xa6,0xb4,0xc6,0xe8,0xdd,0x74,0x1f,0x4b,0xbd,0x8b,0x8a,
    0x70,0x3e,0xb5,0x66,0x48,0x03,0xf6,0x0e,0x61,0x35,0x57,0xb9,0x86,0xc1,0x1d,0x9e,
    0xe1,0xf8,0x98,0x11,0x69,0xd9,0x8e,0x94,0x9b,0x1e,0x87,0xe9,0xce,0x55,0x28,0xdf,
    0x8c,0xa1,0x89,0x0d,0xbf,0xe6,0x42,0x68,0x41,0x99,0x2d,0x0f,0xb0,0x54,0xbb,0x16,
];

const INV_SBOX: [u8; 256] = [
    0x52,0x09,0x6a,0xd5,0x30,0x36,0xa5,0x38,0xbf,0x40,0xa3,0x9e,0x81,0xf3,0xd7,0xfb,
    0x7c,0xe3,0x39,0x82,0x9b,0x2f,0xff,0x87,0x34,0x8e,0x43,0x44,0xc4,0xde,0xe9,0xcb,
    0x54,0x7b,0x94,0x32,0xa6,0xc2,0x23,0x3d,0xee,0x4c,0x95,0x0b,0x42,0xfa,0xc3,0x4e,
    0x08,0x2e,0xa1,0x66,0x28,0xd9,0x24,0xb2,0x76,0x5b,0xa2,0x49,0x6d,0x8b,0xd1,0x25,
    0x72,0xf8,0xf6,0x64,0x86,0x68,0x98,0x16,0xd4,0xa4,0x5c,0xcc,0x5d,0x65,0xb6,0x92,
    0x6c,0x70,0x48,0x50,0xfd,0xed,0xb9,0xda,0x5e,0x15,0x46,0x57,0xa7,0x8d,0x9d,0x84,
    0x90,0xd8,0xab,0x00,0x8c,0xbc,0xd3,0x0a,0xf7,0xe4,0x58,0x05,0xb8,0xb3,0x45,0x06,
    0xd0,0x2c,0x1e,0x8f,0xca,0x3f,0x0f,0x02,0xc1,0xaf,0xbd,0x03,0x01,0x13,0x8a,0x6b,
    0x3a,0x91,0x11,0x41,0x4f,0x67,0xdc,0xea,0x97,0xf2,0xcf,0xce,0xf0,0xb4,0xe6,0x73,
    0x96,0xac,0x74,0x22,0xe7,0xad,0x35,0x85,0xe2,0xf9,0x37,0xe8,0x1c,0x75,0xdf,0x6e,
    0x47,0xf1,0x1a,0x71,0x1d,0x29,0xc5,0x89,0x6f,0xb7,0x62,0x0e,0xaa,0x18,0xbe,0x1b,
    0xfc,0x56,0x3e,0x4b,0xc6,0xd2,0x79,0x20,0x9a,0xdb,0xc0,0xfe,0x78,0xcd,0x5a,0xf4,
    0x1f,0xdd,0xa8,0x33,0x88,0x07,0xc7,0x31,0xb1,0x12,0x10,0x59,0x27,0x80,0xec,0x5f,
    0x60,0x51,0x7f,0xa9,0x19,0xb5,0x4a,0x0d,0x2d,0xe5,0x7a,0x9f,0x93,0xc9,0x9c,0xef,
    0xa0,0xe0,0x3b,0x4d,0xae,0x2a,0xf5,0xb0,0xc8,0xeb,0xbb,0x3c,0x83,0x53,0x99,0x61,
    0x17,0x2b,0x04,0x7e,0xba,0x77,0xd6,0x26,0xe1,0x69,0x14,0x63,0x55,0x21,0x0c,0x7d,
];

const RCON: [u8; 10] = [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1b, 0x36];

fn xtime(a: u8) -> u8 {
    (a << 1) ^ if (a & 0x80) != 0 { 0x1b } else { 0 }
}

fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut r = 0u8;
    while b != 0 {
        if (b & 1) != 0 {
            r ^= a;
        }
        a = xtime(a);
        b >>= 1;
    }
    r
}

fn key_expansion(key: &[u8; 16]) -> [u8; 176] {
    let mut rk = [0u8; 176];
    rk[..16].copy_from_slice(key);
    for i in (16..176).step_by(4) {
        let mut t = [rk[i - 4], rk[i - 3], rk[i - 2], rk[i - 1]];
        if i % 16 == 0 {
            t = [SBOX[t[1] as usize], SBOX[t[2] as usize], SBOX[t[3] as usize], SBOX[t[0] as usize]];
            t[0] ^= RCON[i / 16 - 1];
        }
        for j in 0..4 {
            rk[i + j] = rk[i - 16 + j] ^ t[j];
        }
    }
    rk
}

fn aes_enc_block(input: &[u8; 16], rk: &[u8; 176]) -> [u8; 16] {
    let mut s = *input;
    for i in 0..16 { s[i] ^= rk[i]; }
    for r in 1..10 {
        for b in &mut s { *b = SBOX[*b as usize]; }
        s = [s[0],s[5],s[10],s[15], s[4],s[9],s[14],s[3], s[8],s[13],s[2],s[7], s[12],s[1],s[6],s[11]];
        for c in 0..4 {
            let i = c * 4;
            let (a0, a1, a2, a3) = (s[i], s[i + 1], s[i + 2], s[i + 3]);
            s[i]     = xtime(a0) ^ (xtime(a1) ^ a1) ^ a2 ^ a3;
            s[i + 1] = a0 ^ xtime(a1) ^ (xtime(a2) ^ a2) ^ a3;
            s[i + 2] = a0 ^ a1 ^ xtime(a2) ^ (xtime(a3) ^ a3);
            s[i + 3] = (xtime(a0) ^ a0) ^ a1 ^ a2 ^ xtime(a3);
        }
        for i in 0..16 { s[i] ^= rk[r * 16 + i]; }
    }
    for b in &mut s { *b = SBOX[*b as usize]; }
    s = [s[0],s[5],s[10],s[15], s[4],s[9],s[14],s[3], s[8],s[13],s[2],s[7], s[12],s[1],s[6],s[11]];
    for i in 0..16 { s[i] ^= rk[160 + i]; }
    s
}

fn aes_dec_block(input: &[u8; 16], rk: &[u8; 176]) -> [u8; 16] {
    let mut s = *input;
    for i in 0..16 { s[i] ^= rk[160 + i]; }
    for r in (1..=9).rev() {
        s = [s[0],s[13],s[10],s[7], s[4],s[1],s[14],s[11], s[8],s[5],s[2],s[15], s[12],s[9],s[6],s[3]];
        for b in &mut s { *b = INV_SBOX[*b as usize]; }
        for i in 0..16 { s[i] ^= rk[r * 16 + i]; }
        for c in 0..4 {
            let i = c * 4;
            let (a0, a1, a2, a3) = (s[i], s[i + 1], s[i + 2], s[i + 3]);
            s[i]     = gf_mul(a0, 14) ^ gf_mul(a1, 11) ^ gf_mul(a2, 13) ^ gf_mul(a3, 9);
            s[i + 1] = gf_mul(a0, 9)  ^ gf_mul(a1, 14) ^ gf_mul(a2, 11) ^ gf_mul(a3, 13);
            s[i + 2] = gf_mul(a0, 13) ^ gf_mul(a1, 9)  ^ gf_mul(a2, 14) ^ gf_mul(a3, 11);
            s[i + 3] = gf_mul(a0, 11) ^ gf_mul(a1, 13) ^ gf_mul(a2, 9)  ^ gf_mul(a3, 14);
        }
    }
    s = [s[0],s[13],s[10],s[7], s[4],s[1],s[14],s[11], s[8],s[5],s[2],s[15], s[12],s[9],s[6],s[3]];
    for b in &mut s { *b = INV_SBOX[*b as usize]; }
    for i in 0..16 { s[i] ^= rk[i]; }
    s
}

fn aes_cbc_encrypt_hex(plain: &str, key: &[u8; 16], iv: &[u8; 16]) -> String {
    let rk = key_expansion(key);
    let mut data = plain.as_bytes().to_vec();
    let pad = 16 - (data.len() % 16);
    data.resize(data.len() + pad, pad as u8);
    let mut prev = *iv;
    let mut hex = String::with_capacity(data.len() * 2);
    for chunk in data.chunks_exact(16) {
        let mut block = [0u8; 16];
        for i in 0..16 {
            block[i] = chunk[i] ^ prev[i];
        }
        let enc = aes_enc_block(&block, &rk);
        for b in enc {
            hex.push_str(&format!("{:02x}", b));
        }
        prev = enc;
    }
    hex
}

fn aes_cbc_decrypt_hex(hex_str: &str, key: &[u8; 16], iv: &[u8; 16]) -> Option<String> {
    let clean = hex_str.trim();
    if clean.len() < 32 || clean.len() % 32 != 0 || !clean.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let bytes: Vec<u8> = (0..clean.len())
        .step_by(2)
        .filter_map(|i| u8::from_str_radix(&clean[i..i + 2], 16).ok())
        .collect();
    let rk = key_expansion(key);
    let mut prev = *iv;
    let mut out = Vec::with_capacity(bytes.len());
    for chunk in bytes.chunks_exact(16) {
        let mut block = [0u8; 16];
        block.copy_from_slice(chunk);
        let dec = aes_dec_block(&block, &rk);
        for i in 0..16 {
            out.push(dec[i] ^ prev[i]);
        }
        prev = block;
    }
    let pad = *out.last()? as usize;
    if (1..=16).contains(&pad) && pad <= out.len() {
        out.truncate(out.len() - pad);
    }
    String::from_utf8(out).ok()
}

/// Derive 16-byte FiberHome key from 32-char token + 5-char seed (`upstream_local.js` `_0x51b1ef`).
pub fn derive_key(token: &str, seed: &str) -> [u8; 16] {
    let tb = token.as_bytes();
    let sb = if seed.is_empty() { DEFAULT_SEED.as_bytes() } else { seed.as_bytes() };
    let tlen = tb.len();
    let delta: i32 = if tlen > 1 { (tb[1] as i32 % 3) - 1 } else { 0 };
    let mut key = [0u8; 16];
    let mut si = 0usize;
    for i in 0..16 {
        if SEED_POSITIONS.contains(&i) {
            let ch = sb[si % sb.len()] as i32 + delta;
            key[i] = ch.clamp(0, 255) as u8;
            si += 1;
        } else if tlen > i * 4 + 2 {
            let idx = tlen - 2 - i * 4;
            key[i] = tb[idx].wrapping_sub(1);
        } else if i * 4 >= 31 && i * 4 - 31 < tlen {
            key[i] = tb[i * 4 - 31].wrapping_add(1);
        }
    }
    key
}

fn rand_prefix6() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as u64 ^ d.as_secs())
        .unwrap_or(0x1234_5678);
    const ALPH: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut s = String::with_capacity(6);
    let mut x = nanos;
    for _ in 0..6 {
        s.push(ALPH[(x as usize) % ALPH.len()] as char);
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    }
    s
}

fn key16_from_session(sid: &str) -> Option<[u8; 16]> {
    let bytes = sid.as_bytes();
    if bytes.len() < 16 {
        return None;
    }
    let mut k = [0u8; 16];
    k.copy_from_slice(&bytes[..16]);
    Some(k)
}

fn jstr(v: &Value, key: &str) -> String {
    match v.get(key) {
        Some(Value::String(s)) => {
            let t = s.trim();
            if t == "-" || t.is_empty() { String::new() } else { t.to_string() }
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

fn parse_compact(raw: &str) -> Option<Value> {
    let t = raw.trim();
    let (left, right) = t.split_once('|')?;
    if !left.bytes().all(|b| b.is_ascii_digit()) || left.is_empty() {
        return None;
    }
    let res = left.parse::<i64>().ok()?;
    let mut obj = serde_json::Map::new();
    obj.insert("result".into(), json!(res));
    if !right.is_empty() {
        if let Ok(u) = right.parse::<i64>() {
            obj.insert("user".into(), json!(u));
        }
    }
    Some(Value::Object(obj))
}

fn operator_from_plmn(raw: &str) -> &'static str {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() < 5 {
        return "";
    }
    match &digits[..5] {
        "46000" | "46002" | "46004" | "46007" | "46008" => "中国移动",
        "46001" | "46006" | "46009" => "中国联通",
        "46003" | "46005" | "46011" => "中国电信",
        "46015" => "中国广电",
        _ => "",
    }
}

fn normalize_operator(raw: &str) -> String {
    let s = raw.trim();
    if s.is_empty() || s == "0" || s == "-" || s.to_ascii_lowercase().starts_with("unknown") || s.starts_with('<') {
        return String::new();
    }
    let lower = s.to_ascii_lowercase();
    if s.contains("移动") || lower.contains("china mobile") || lower == "cmcc" {
        return "中国移动".into();
    }
    if s.contains("联通") || lower.contains("unicom") || lower == "cucc" || lower == "cuc" {
        return "中国联通".into();
    }
    if s.contains("电信") || lower.contains("telecom") || lower == "ctcc" || lower == "ct" {
        return "中国电信".into();
    }
    if s.contains("广电") || lower.contains("broadnet") || lower == "cb" || lower == "cbn" {
        return "中国广电".into();
    }
    s.to_string()
}

fn parse_bw_mhz(raw: &str) -> Option<f64> {
    parse_num(raw).filter(|&v| v > 0.0)
}

fn format_rat(raw: &str, carriers: usize) -> String {
    let upper = raw.to_ascii_uppercase();
    if upper.contains("5G") || upper.contains("NR") || upper == "5" || upper.contains("SA") {
        if carriers >= 2 { "5G-A".into() } else { "5G".into() }
    } else if upper.contains("LTE") || upper.contains("4G") {
        "4G".into()
    } else if upper.is_empty() || upper == "--" {
        if carriers > 0 { "5G".into() } else { "--".into() }
    } else {
        raw.to_string()
    }
}

fn probe_sid_at(transport: &dyn HttpTransport, base: &str, path: &str, timeout_ms: u64) -> Option<String> {
    let url = format!("{}{}", base, path);
    let resp = transport.execute("GET", &url, "", "", timeout_ms).ok()?;
    if !(200..300).contains(&resp.status) {
        return None;
    }
    let v: Value = serde_json::from_str(slice_json_prefix(&resp.body)).ok()?;
    let sid = jstr(&v, "sessionid");
    if sid.is_empty() { None } else { Some(sid) }
}

/// FiberHome CPE local adapter (`upstream_local.js` protocol).
pub fn detect(transport: &dyn HttpTransport, host: &str) -> bool {
    let base = host.trim_end_matches('/');
    let paths = [
        "/fh_api/tmp/FHNCAPIS?ajaxmethod=get_refresh_sessionid",
        "/api/tmp/FHNCAPIS?ajaxmethod=get_refresh_sessionid",
        "/fh_api/tmp/FHTOOLAPIS?ajaxmethod=get_refresh_sessionid",
        "/tmp/FHNCAPIS?ajaxmethod=get_refresh_sessionid",
    ];
    for p in paths {
        let url = format!("{}{}", base, p);
        let Ok(resp) = transport.execute("GET", &url, "", "", 2000) else {
            return false;
        };
        if resp.status == 0 {
            return false;
        }
        if (200..300).contains(&resp.status) {
            if let Ok(v) = serde_json::from_str::<Value>(slice_json_prefix(&resp.body)) {
                if !jstr(&v, "sessionid").is_empty() {
                    return true;
                }
            }
        }
    }
    false
}

pub struct FiberHomeEngine {
    host: String,
    profile: LineProfile,
    seed: String,
    logged_in: bool,
    sms_item_paths: HashMap<String, String>,
    client_count: usize,
    sms_unread: usize,
}

impl FiberHomeEngine {
    pub fn new(host: &str) -> Self {
        Self {
            host: host.trim_end_matches('/').to_string(),
            profile: LINE_PROFILES[0],
            seed: DEFAULT_SEED.into(),
            logged_in: false,
            sms_item_paths: HashMap::new(),
            client_count: 0,
            sms_unread: 0,
        }
    }

    fn fetch_sid(&self, transport: &dyn HttpTransport, profile: &LineProfile) -> Option<String> {
        probe_sid_at(transport, &self.host, profile.sid_path, 3500)
    }

    fn decode_login_reply(raw: &str, cipher: CipherMode, key: Option<&[u8; 16]>) -> Option<Value> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return None;
        }
        if let Ok(v) = serde_json::from_str::<Value>(slice_json_prefix(trimmed)) {
            return Some(v);
        }
        if let Some(v) = parse_compact(trimmed) {
            return Some(v);
        }
        if let Some(k) = key {
            let iv = if cipher == CipherMode::Derived { IV_DERIVED } else { IV_SESSION16 };
            let hex_part = if trimmed.len() > 6 && trimmed[6..].bytes().all(|b| b.is_ascii_hexdigit()) {
                &trimmed[6..]
            } else {
                trimmed
            };
            if let Some(pt) = aes_cbc_decrypt_hex(hex_part, k, iv) {
                if let Ok(v) = serde_json::from_str::<Value>(slice_json_prefix(&pt)) {
                    return Some(v);
                }
                if let Some(v) = parse_compact(&pt) {
                    return Some(v);
                }
            }
        }
        None
    }

    fn login_with_profile(
        &self,
        transport: &dyn HttpTransport,
        profile: &LineProfile,
        user: &str,
        pass: &str,
    ) -> Result<(), CoreError> {
        let sid = self
            .fetch_sid(transport, profile)
            .ok_or_else(|| CoreError::Network("无法获取烽火会话 ID".into()))?;
        let (path, body, key_opt) = if profile.mode == LineMode::Tool {
            let payload = json!({
                "ajaxmethod": "app_do_login",
                "dataObj": { "username": user, "password": pass },
                "sessionid": sid
            });
            (profile.tool_path.to_string(), payload.to_string(), None)
        } else {
            let payload = json!({
                "dataObj": {
                    "username": user,
                    "userName": user,
                    "password": pass,
                    "Password": pass
                },
                "ajaxmethod": "DO_WEB_LOGIN",
                "sessionid": sid
            });
            let url_path = format!("{}?_0.{}", profile.sign_path, rand_prefix6());
            match profile.cipher {
                CipherMode::Derived => {
                    let k = derive_key(&sid, &self.seed);
                    let enc = format!("{}{}", rand_prefix6(), aes_cbc_encrypt_hex(&payload.to_string(), &k, IV_DERIVED));
                    (url_path, enc, Some(k))
                }
                CipherMode::Session16 => {
                    let k = key16_from_session(&sid).ok_or_else(|| CoreError::Protocol("会话 ID 长度不足".into()))?;
                    let enc = aes_cbc_encrypt_hex(&payload.to_string(), &k, IV_SESSION16);
                    (url_path, enc, Some(k))
                }
                CipherMode::None => (url_path, payload.to_string(), None),
            }
        };

        let url = format!("{}{}", self.host, path);
        let resp = transport.execute("POST", &url, JSON_CT, &body, 6000)?;
        if resp.status == 401 || resp.status == 403 {
            return Err(CoreError::AuthRejected("烽火设备拒绝登录".into()));
        }
        if !(200..300).contains(&resp.status) {
            return Err(CoreError::Network(format!("HTTP {}", resp.status)));
        }
        let parsed = Self::decode_login_reply(&resp.body, profile.cipher, key_opt.as_ref())
            .ok_or_else(|| CoreError::Protocol("烽火登录返回格式异常".into()))?;
        let code = parsed
            .get("login_result")
            .or_else(|| parsed.get("result"))
            .and_then(|x| x.as_i64().or_else(|| x.as_str().and_then(|s| s.parse::<i64>().ok())))
            .unwrap_or(-1);
        let ok = code == 0 || (matches!(profile.mode, LineMode::Web | LineMode::Tool) && code == 1);
        if ok {
            return Ok(());
        }
        let msg = match code {
            1 => "已有其他管理会话占用登录",
            2 => "烽火管理账号已锁定，请稍后再试",
            3 => "烽火管理账号已禁用",
            9 => "登录尝试次数过多，请稍后再试",
            _ => "烽火设备账号或密码错误",
        };
        Err(CoreError::AuthRejected(msg.into()))
    }

    fn call_api(
        &self,
        transport: &dyn HttpTransport,
        method: &str,
        data_obj: Option<Value>,
        timeout_ms: u64,
    ) -> Result<Value, CoreError> {
        let sid = self
            .fetch_sid(transport, &self.profile)
            .ok_or_else(|| CoreError::SessionExpired("烽火会话已失效，请重新登录".into()))?;
        let base_path = if data_obj.is_none() {
            self.profile.data_null
        } else {
            self.profile.data_obj
        };
        let payload = json!({
            "dataObj": data_obj,
            "ajaxmethod": method,
            "sessionid": sid
        });
        let (body, key_opt, iv) = match self.profile.cipher {
            CipherMode::Derived => {
                let k = derive_key(&sid, &self.seed);
                let enc = format!("{}{}", rand_prefix6(), aes_cbc_encrypt_hex(&payload.to_string(), &k, IV_DERIVED));
                (enc, Some(k), IV_DERIVED)
            }
            CipherMode::Session16 => {
                let k = key16_from_session(&sid).ok_or_else(|| CoreError::Protocol("会话 ID 长度不足".into()))?;
                let enc = aes_cbc_encrypt_hex(&payload.to_string(), &k, IV_SESSION16);
                (enc, Some(k), IV_SESSION16)
            }
            CipherMode::None => (payload.to_string(), None, IV_SESSION16),
        };
        let url = format!("{}{}?_0.{}", self.host, base_path, rand_prefix6());
        let resp = transport.execute("POST", &url, JSON_CT, &body, timeout_ms)?;
        if resp.status == 401 || resp.status == 403 {
            return Err(CoreError::SessionExpired("烽火登录已失效，请重新登录".into()));
        }
        if !(200..300).contains(&resp.status) {
            return Err(CoreError::Network(format!("HTTP {}", resp.status)));
        }
        let trimmed = resp.body.trim();
        if let Ok(v) = serde_json::from_str::<Value>(slice_json_prefix(trimmed)) {
            return Ok(v);
        }
        if let Some(k) = key_opt {
            let hex_part = if trimmed.len() > 6 && trimmed[6..].bytes().all(|b| b.is_ascii_hexdigit()) {
                &trimmed[6..]
            } else {
                trimmed
            };
            if let Some(pt) = aes_cbc_decrypt_hex(hex_part, &k, iv) {
                if let Ok(v) = serde_json::from_str::<Value>(slice_json_prefix(&pt)) {
                    return Ok(v);
                }
                if let Some(v) = parse_compact(&pt) {
                    return Ok(v);
                }
            }
        }
        if let Some(v) = parse_compact(trimmed) {
            return Ok(v);
        }
        Ok(json!({}))
    }

    fn try_base_info(&self, transport: &dyn HttpTransport) -> Option<Value> {
        let url = format!("{}{}?ajaxmethod=app_get_base_info&sessionid=", self.host, self.profile.tool_path);
        let resp = transport.execute("GET", &url, "", "", 5000).ok()?;
        if !(200..300).contains(&resp.status) {
            return None;
        }
        let v: Value = serde_json::from_str(slice_json_prefix(&resp.body)).ok()?;
        if !jstr(&v, "NR_Band").is_empty() || !jstr(&v, "BAND").is_empty() || !jstr(&v, "RSSI").is_empty() {
            Some(v)
        } else {
            None
        }
    }

    fn read_xml_nodes(&self, transport: &dyn HttpTransport) -> Result<Value, CoreError> {
        let prefix = "X_FH_MobileNetwork.NetworkInfo.";
        let nodes = json!({
            "modelName": "DeviceInfo.ModelName",
            "fw": "DeviceInfo.SoftwareVersion",
            "hw": "DeviceInfo.HardwareVersion",
            "cpuusage": "DeviceInfo.ProcessStatus.CPUUsage",
            "memFree": "DeviceInfo.MemoryStatus.Free",
            "memTotal": "DeviceInfo.MemoryStatus.Total",
            "uptime": "DeviceInfo.X_FH_Multiwan_Total_Uptime",
            "uptime2": "DeviceInfo.UpTime",
            "imei": "X_FH_MobileNetwork.SIM.1.IMEI",
            "imsi": "X_FH_MobileNetwork.SIM.1.IMSI",
            "phone": "X_FH_MobileNetwork.SIM.1.PhoneNumber",
            "RSSI": format!("{}RSSI", prefix),
            "NR_Band": format!("{}NR_Band", prefix),
            "PCI": format!("{}PCI", prefix),
            "BAND": format!("{}BAND", prefix),
            "EARFCN": format!("{}EARFCN", prefix),
            "RSRP": format!("{}RSRP", prefix),
            "SINR": format!("{}SINR", prefix),
            "RSRQ": format!("{}RSRQ", prefix),
            "SSB_RSRP": format!("{}SSB_RSRP", prefix),
            "SSB_SINR": format!("{}SSB_SINR", prefix),
            "SSB_RSRQ": format!("{}SSB_RSRQ", prefix),
            "WorkMode": format!("{}WorkMode", prefix),
            "DlBandWidth": format!("{}DlBandWidth", prefix),
            "UlBandWidth": format!("{}UlBandWidth", prefix),
            "PLMN": format!("{}PLMN", prefix),
            "carrierName": "X_FH_MobileNetwork.SIM.1.CarrierName",
            "simPlmn": "X_FH_MobileNetwork.SIM.1.plmn",
            "BAND_NBR": format!("{}BAND_NBR", prefix),
            "EARFCN_NBR": format!("{}EARFCN_NBR", prefix),
            "PCI_NBR": format!("{}PCI_NBR", prefix),
            "RSRP_NBR": format!("{}RSRP_NBR", prefix),
            "SINR_NBR": format!("{}SINR_NBR", prefix),
            "RSRQ_NBR": format!("{}RSRQ_NBR", prefix),
            "todayRxBytes": "X_FH_MobileNetwork.TrafficStats.TodayTotalRxBytes",
            "todayTxBytes": "X_FH_MobileNetwork.TrafficStats.TodayTotalTxBytes",
            "monthRxBytes": "X_FH_MobileNetwork.TrafficStats.MonthRxBytes",
            "monthTxBytes": "X_FH_MobileNetwork.TrafficStats.MonthTxBytes"
        });
        self.call_api(transport, "get_value_by_xmlnode", Some(nodes), 8000)
    }

    fn parse_sms_data(&mut self, raw: &Value) -> SmsBoxData {
        let root = raw
            .get("data")
            .filter(|v| v.is_object())
            .unwrap_or(raw);
        let mut inbox = Vec::new();
        let mut sent = Vec::new();
        let mut has_opened_field = false;
        self.sms_item_paths.clear();
        if let Some(sessions) = root.as_object() {
            for (sess_key, sess_val) in sessions {
                let Some(sess_obj) = sess_val.as_object() else { continue };
                let peer = first_str(&[
                    (sess_val, "session_phone"),
                    (sess_val, "phone"),
                    (sess_val, "number"),
                    (sess_val, "peer"),
                    (sess_val, "session_num"),
                    (sess_val, "msisdn"),
                    (sess_val, "addr"),
                ]);
                let peer = if peer.is_empty() {
                    if sess_key.to_ascii_lowercase().starts_with("message_item") || sess_key.len() > 24 {
                        "--".into()
                    } else {
                        sess_key.clone()
                    }
                } else {
                    peer
                };
                for (item_key, item_val) in sess_obj {
                    if !item_key.starts_with("message_item") || !item_val.is_object() {
                        continue;
                    }
                    let Some(body_val) = item_val.get("msg_content") else { continue };
                    let body = match body_val {
                        Value::String(s) => s.clone(),
                        Value::Number(n) => n.to_string(),
                        _ => continue,
                    };
                    let raw_id = {
                        let c = jstr(item_val, "childnode");
                        if !c.is_empty() {
                            c
                        } else {
                            let m = jstr(item_val, "msg_id");
                            if !m.is_empty() { m } else { item_key.trim_start_matches("message_item").to_string() }
                        }
                    };
                    let dir = jstr(item_val, "rcvorsend").to_ascii_lowercase();
                    let outgoing = matches!(dir.as_str(), "send" | "1" | "2");
                    let time = normalize_epoch_sms_time(&jstr(item_val, "time"));
                    let opened = jstr(item_val, "isOpened");
                    if !outgoing && !opened.is_empty() {
                        has_opened_field = true;
                    }
                    let unread = !outgoing && (opened == "0" || opened.eq_ignore_ascii_case("false"));
                    if !outgoing && !raw_id.is_empty() {
                        let path = format!("X_FH_MobileNetwork.SMS_Recv.SMS_RecvMsg.{}.isOpened", raw_id);
                        self.sms_item_paths.insert(raw_id.clone(), path);
                    }
                    let msg = SmsMessage {
                        id: format!("{}{}", if outgoing { "s" } else { "r" }, raw_id),
                        raw_id,
                        outgoing,
                        peer: peer.clone(),
                        time,
                        otp_code: extract_otp_code(&body),
                        body,
                        unread,
                        read_key: String::new(),
                    };
                    if outgoing { sent.push(msg); } else { inbox.push(msg); }
                }
            }
        }
        if !has_opened_field {
            for m in &mut inbox { m.unread = false; }
        }
        sort_sms_newest_first(&mut inbox);
        sort_sms_newest_first(&mut sent);
        let unread = inbox.iter().filter(|m| m.unread).count();
        SmsBoxData { inbox, sent, unread }
    }
}

impl DeviceEngine for FiberHomeEngine {
    fn family(&self) -> DeviceFamily {
        DeviceFamily::FiberHome
    }

    fn connect(
        &mut self,
        transport: &dyn HttpTransport,
        user: &str,
        pass: &str,
    ) -> Result<DeviceSnapshot, CoreError> {
        self.logged_in = false;
        if pass.is_empty() {
            return Err(CoreError::AuthRejected("请输入烽火管理密码".into()));
        }
        let eff_user = if user.trim().is_empty() { "admin" } else { user.trim() };
        let mut last_err = CoreError::Network("未找到可用的烽火管理接口".into());
        for profile in &LINE_PROFILES {
            if self.fetch_sid(transport, profile).is_none() {
                continue;
            }
            match self.login_with_profile(transport, profile, eff_user, pass) {
                Ok(()) => {
                    self.profile = *profile;
                    self.logged_in = true;
                    return self.sample(transport, true);
                }
                Err(e @ CoreError::AuthRejected(_)) => {
                    // Definite auth rejection from a valid line; stop probing immediately.
                    return Err(e);
                }
                Err(e) => {
                    last_err = e;
                }
            }
        }
        Err(last_err)
    }

    fn sample(
        &mut self,
        transport: &dyn HttpTransport,
        force_full: bool,
    ) -> Result<DeviceSnapshot, CoreError> {
        let base_v = self.try_base_info(transport);
        let need_xml = force_full
            || base_v.as_ref().map(|b| {
                first_str(&[(b, "fw"), (b, "Software_version")]).is_empty()
                    || first_str(&[(b, "monthRxBytes")]).is_empty()
            }).unwrap_or(true);
        let xml_v = if need_xml {
            self.read_xml_nodes(transport).unwrap_or_else(|_| json!({}))
        } else {
            json!({})
        };
        let mut merged = match xml_v {
            Value::Object(m) => m,
            _ => serde_json::Map::new(),
        };
        if let Some(Value::Object(bm)) = base_v {
            for (k, val) in bm {
                let empty_str = val.as_str().map(|s| s.trim().is_empty() || s.trim() == "-").unwrap_or(false);
                if !val.is_null() && !empty_str {
                    merged.insert(k, val);
                }
            }
        }
        let v_val = Value::Object(merged);
        let v = &v_val;
        let rsrp = first_num(&[(v, "RSRP"), (v, "SSB_RSRP"), (v, "rsrp")]);
        let rsrq = first_num(&[(v, "RSRQ"), (v, "SSB_RSRQ"), (v, "rsrq")]);
        let sinr = first_num(&[(v, "SINR"), (v, "SSB_SINR"), (v, "sinr")]);
        let rssi = first_num(&[(v, "RSSI"), (v, "SSB_RSSI"), (v, "rssi")]);
        let (score, grade_text, grade_tone) = compute_signal_score(rsrp, sinr);

        let nr_band = first_str(&[(v, "NR_Band"), (v, "nrBand")]);
        let lte_band = first_str(&[(v, "BAND"), (v, "band")]);
        let band_raw = if !nr_band.is_empty() { nr_band } else { lte_band };
        let is_nr = band_raw.to_ascii_uppercase().starts_with('N') || first_str(&[(v, "WorkMode")]).to_ascii_uppercase().contains("5G");
        let band_label = if band_raw.is_empty() {
            "--".into()
        } else if band_raw.to_ascii_uppercase().starts_with(['N', 'B']) {
            band_raw.to_ascii_uppercase()
        } else {
            format!("{}{}", if is_nr { "N" } else { "B" }, band_raw)
        };
        let dl_mhz = parse_bw_mhz(&first_str(&[(v, "DlBandWidth"), (v, "dlBandWidth")]));
        let ul_mhz = parse_bw_mhz(&first_str(&[(v, "UlBandWidth"), (v, "ulBandWidth")]));
        let pci = first_str(&[(v, "PCI"), (v, "pci")]);
        let arfcn = first_str(&[(v, "EARFCN"), (v, "earfcn")]);
        let carriers = if band_label != "--" {
            vec![CarrierInfo {
                role: "PCC".into(),
                rat: if is_nr { "nr".into() } else { "lte".into() },
                band: band_label.clone(),
                dl_mhz,
                ul_mhz,
                arfcn,
                pci,
                rsrp,
                rsrq,
                sinr,
            }]
        } else {
            Vec::new()
        };
        let ca_summary = if let Some(d) = dl_mhz {
            format!("DL {:.0}MHz · {}CC", d, carriers.len())
        } else if !carriers.is_empty() {
            format!("{} · {}CC", band_label, carriers.len())
        } else {
            "--".into()
        };

        let mut raw_neighbors = Vec::new();
        let nbr_bands = first_str(&[(v, "BAND_NBR")]);
        let nbr_arfcns = first_str(&[(v, "EARFCN_NBR")]);
        let nbr_pcis = first_str(&[(v, "PCI_NBR")]);
        let nbr_rsrps = first_str(&[(v, "RSRP_NBR")]);
        let nbr_rsrqs = first_str(&[(v, "RSRQ_NBR")]);
        let nbr_sinrs = first_str(&[(v, "SINR_NBR")]);
        if !nbr_pcis.is_empty() {
            let b_list: Vec<&str> = nbr_bands.split(',').collect();
            let a_list: Vec<&str> = nbr_arfcns.split(',').collect();
            let p_list: Vec<&str> = nbr_pcis.split(',').collect();
            let r_list: Vec<&str> = nbr_rsrps.split(',').collect();
            let q_list: Vec<&str> = nbr_rsrqs.split(',').collect();
            let s_list: Vec<&str> = nbr_sinrs.split(',').collect();
            for (i, p) in p_list.iter().enumerate() {
                let p_clean = p.trim();
                if p_clean.is_empty() { continue; }
                let a_clean = a_list.get(i).copied().unwrap_or("").trim().to_string();
                let b_clean = b_list.get(i).copied().unwrap_or("").trim().to_ascii_uppercase();
                let rat = if b_clean.starts_with('N') { "nr" } else { "lte" };
                raw_neighbors.push(CellInfo {
                    rat: rat.into(),
                    band: if b_clean.is_empty() { "--".into() } else { b_clean },
                    band_note: String::new(),
                    pci: p_clean.to_string(),
                    arfcn: a_clean,
                    rsrp: r_list.get(i).and_then(|x| parse_num(x)),
                    rsrq: q_list.get(i).and_then(|x| parse_num(x)),
                    sinr: s_list.get(i).and_then(|x| parse_num(x)),
                    is_serving: false,
                    is_carrier: false,
                    bar_pct: 4,
                    tone: "bad".into(),
                });
            }
        }
        let neighbors = sort_and_annotate_neighbors(raw_neighbors);

        let op_from_plmn = operator_from_plmn(&first_str(&[(v, "PLMN"), (v, "simPlmn")]));
        let op_name = if !op_from_plmn.is_empty() {
            op_from_plmn.to_string()
        } else {
            let norm = normalize_operator(&first_str(&[(v, "carrierName"), (v, "CarrierName")]));
            if norm.is_empty() { "--".into() } else { norm }
        };

        let month_rx = first_num(&[(v, "monthRxBytes")]);
        let month_tx = first_num(&[(v, "monthTxBytes")]);
        let today_rx = first_num(&[(v, "todayRxBytes")]);
        let today_tx = first_num(&[(v, "todayTxBytes")]);
        let month_total_gb = match (month_rx, month_tx) {
            (Some(r), Some(t)) => Some((r + t) / 1_073_741_824.0),
            _ => None,
        };
        let today_gb = match (today_rx, today_tx) {
            (Some(r), Some(t)) => Some((r + t) / 1_073_741_824.0),
            _ => None,
        };

        let cpu_pct = first_num(&[(v, "cpuusage"), (v, "cpuUsage")])
            .map(|c| (clamp_f64(c, 0.0, 100.0) * 10.0).round() / 10.0);
        let mem_total = first_num(&[(v, "memTotal")]).unwrap_or(0.0);
        let mem_free = first_num(&[(v, "memFree")]).unwrap_or(0.0);
        let (ram_pct, ram_used_kb, ram_total_kb) = if mem_total > 0.0 && mem_free >= 0.0 && mem_free <= mem_total {
            let used = mem_total - mem_free;
            (
                Some((clamp_f64(used / mem_total * 100.0, 0.0, 100.0) * 10.0).round() / 10.0),
                used.round() as u64,
                mem_total.round() as u64,
            )
        } else {
            (None, 0, 0)
        };
        let uptime_sec = first_num(&[(v, "uptime"), (v, "uptime2")])
            .unwrap_or(0.0)
            .max(0.0) as u64;

        Ok(DeviceSnapshot {
            family: DeviceFamily::FiberHome.as_str().into(),
            online: true,
            identity: DeviceIdentity {
                vendor: "FiberHome".into(),
                model: {
                    let m = first_str(&[(v, "modelName"), (v, "ModelName")]);
                    if m.is_empty() { "FiberHome CPE".into() } else { m }
                },
                fw_version: first_str(&[(v, "fw"), (v, "Software_version")]),
                hw_version: jstr(v, "hw"),
                imei: jstr(v, "imei"),
                imsi: jstr(v, "imsi"),
                phone: jstr(v, "phone"),
                operator: op_name,
                plmn: first_str(&[(v, "PLMN"), (v, "simPlmn")]),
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
                ca_summary,
                band_tag: band_label,
                rat_mode: format_rat(&first_str(&[(v, "WorkMode")]), carriers.len()),
                raw_mode: first_str(&[(v, "WorkMode")]),
                ..Default::default()
            },
            traffic: TrafficInfo {
                month_total_gb,
                month_dl_gb: month_rx.map(|b| b / 1_073_741_824.0),
                month_ul_gb: month_tx.map(|b| b / 1_073_741_824.0),
                today_gb,
                down_kbps: 0.0,
                up_kbps: 0.0,
            },
            system: SystemInfo {
                cpu_pct,
                ram_pct,
                ram_used_kb,
                ram_total_kb,
                flash_pct: None,
                temp_c: None,
                uptime_sec,
                uptime_text: format_uptime(uptime_sec),
                online_duration: String::new(),
            },
            carriers,
            neighbors,
            client_count: self.client_count,
            sms_unread: self.sms_unread,
            ..Default::default()
        })
    }

    fn speed(&mut self, _transport: &dyn HttpTransport) -> Result<SpeedSnapshot, CoreError> {
        Ok(SpeedSnapshot::default())
    }

    fn execute(
        &mut self,
        transport: &dyn HttpTransport,
        action: &str,
        payload: &Value,
    ) -> Result<String, CoreError> {
        let ok_json = |data: Value, msg: &str| Ok(serde_json::to_string(&ApiEnvelope::ok(data, msg)).unwrap());
        let err_json = |code: &str, msg: &str| Ok(serde_json::to_string(&ApiEnvelope::<Value>::err(code, msg)).unwrap());
        match action {
            "wifiList" => {
                let paths = json!({
                    "ssid1": "WiFi.SSID.1.SSID",
                    "en1": "WiFi.SSID.1.Enable",
                    "ad1": "WiFi.AccessPoint.1.SSIDAdvertisementEnabled",
                    "ssid5": "WiFi.SSID.5.SSID",
                    "en5": "WiFi.SSID.5.Enable",
                    "ad5": "WiFi.AccessPoint.5.SSIDAdvertisementEnabled",
                });
                let d = self.call_api(transport, "get_value_by_xmlnode", Some(paths), 10000)?;
                let mut list = Vec::new();
                for (idx, band, key) in [("1", "2.4G", "24g"), ("5", "5G", "5g")] {
                    let ssid = jstr(&d, &format!("ssid{}", idx));
                    if ssid.is_empty() { continue; }
                    list.push(WifiBandInfo {
                        band: band.into(),
                        key: key.into(),
                        enabled: jstr(&d, &format!("en{}", idx)) != "0",
                        hidden: jstr(&d, &format!("ad{}", idx)) == "0",
                        ssid,
                        auth_type: "WPA2/WPA3".into(),
                        channel: String::new(),
                        isolate: false,
                        same_ssid: false,
                        can_set_password: true,
                    });
                }
                ok_json(serde_json::to_value(list).unwrap(), "已读取无线配置")
            }
            "wifiSave" => {
                let key = jstr(payload, "key");
                let idx = match key.as_str() {
                    "24g" => "1",
                    "5g" => "5",
                    _ => return err_json("VALIDATION", "未知 Wi-Fi 频段"),
                };
                let mut set_obj = serde_json::Map::new();
                if let Some(ssid) = payload.get("ssid").and_then(|v| v.as_str()) {
                    let trimmed = ssid.trim();
                    if !trimmed.is_empty() {
                        set_obj.insert(format!("WiFi.SSID.{}.SSID", idx), json!(trimmed));
                    }
                }
                if let Some(enabled) = payload.get("enabled").and_then(|v| v.as_bool()) {
                    set_obj.insert(format!("WiFi.SSID.{}.Enable", idx), json!(if enabled { "1" } else { "0" }));
                }
                if let Some(hidden) = payload.get("hidden").and_then(|v| v.as_bool()) {
                    set_obj.insert(
                        format!("WiFi.AccessPoint.{}.SSIDAdvertisementEnabled", idx),
                        json!(if hidden { "0" } else { "1" }),
                    );
                }
                if let Some(pw) = payload.get("password").and_then(|v| v.as_str()) {
                    if !pw.is_empty() {
                        if pw.len() < 8 || pw.len() > 63 {
                            return err_json("VALIDATION", "Wi-Fi 密码须为 8–63 位字符");
                        }
                        set_obj.insert(
                            format!("WiFi.AccessPoint.{}.Security.PreSharedKey", idx),
                            json!(pw),
                        );
                    }
                }
                if set_obj.is_empty() {
                    return err_json("VALIDATION", "没有要保存的无线修改项");
                }
                let _ = self.call_api(transport, "set_value_by_xmlnode", Some(Value::Object(set_obj)), 15000)?;
                let paths = json!({
                    "ssid1": "WiFi.SSID.1.SSID",
                    "en1": "WiFi.SSID.1.Enable",
                    "ad1": "WiFi.AccessPoint.1.SSIDAdvertisementEnabled",
                    "ssid5": "WiFi.SSID.5.SSID",
                    "en5": "WiFi.SSID.5.Enable",
                    "ad5": "WiFi.AccessPoint.5.SSIDAdvertisementEnabled",
                });
                let d = self.call_api(transport, "get_value_by_xmlnode", Some(paths), 10000).unwrap_or_else(|_| json!({}));
                let mut list = Vec::new();
                for (i, band, k) in [("1", "2.4G", "24g"), ("5", "5G", "5g")] {
                    let ssid = jstr(&d, &format!("ssid{}", i));
                    if ssid.is_empty() { continue; }
                    list.push(WifiBandInfo {
                        band: band.into(),
                        key: k.into(),
                        enabled: jstr(&d, &format!("en{}", i)) != "0",
                        hidden: jstr(&d, &format!("ad{}", i)) == "0",
                        ssid,
                        auth_type: "WPA2/WPA3".into(),
                        channel: String::new(),
                        isolate: false,
                        same_ssid: false,
                        can_set_password: true,
                    });
                }
                ok_json(serde_json::to_value(list).unwrap(), "Wi-Fi 设置已保存")
            }
            "clients" => {
                let d = self.call_api(transport, "get_lan_device_info_all", None, 10000)?;
                let arr = d
                    .get("lan_device_info")
                    .or_else(|| d.get("data"))
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default();
                let list: Vec<ClientDevice> = arr
                    .iter()
                    .map(|c| ClientDevice {
                        name: first_str(&[(c, "DevName"), (c, "HostName")]),
                        mac: jstr(c, "MACAddress").to_ascii_lowercase(),
                        ipv4: jstr(c, "IPAddress"),
                        ipv6: String::new(),
                        link: "LAN/Wi-Fi".into(),
                        band_key: "eth".into(),
                        ssid: String::new(),
                        rssi: String::new(),
                        tx_rate: jstr(c, "UpSpeed"),
                        rx_rate: jstr(c, "DownSpeed"),
                    })
                    .collect();
                self.client_count = list.len();
                ok_json(serde_json::to_value(list).unwrap(), "已读取接入设备")
            }
            "smsList" => {
                let d = self.call_api(transport, "get_sms_data", Some(json!({})), 12000)?;
                let box_data = self.parse_sms_data(&d);
                self.sms_unread = box_data.unread;
                ok_json(serde_json::to_value(box_data).unwrap(), "已读取短信")
            }
            "smsSend" => {
                let to = jstr(payload, "to");
                let text = payload.get("body").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
                if to.is_empty() || text.is_empty() {
                    return err_json("VALIDATION", "请填写接收号码和短信内容");
                }
                let schema = if text.chars().any(|c| (c as u32) >= 1000) { "GSM_UCS2" } else { "GSM_8BIT" };
                let _ = self.call_api(
                    transport,
                    "send_msg",
                    Some(json!({ "recv_number": to, "encode_schema": schema, "content": text })),
                    15000,
                )?;
                ok_json(json!({}), "短信已发送")
            }
            "smsRead" => {
                let ids: Vec<String> = payload
                    .get("rawIds")
                    .and_then(|v| v.as_array())
                    .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
                    .unwrap_or_default();
                let mut set_obj = serde_json::Map::new();
                for id in ids {
                    if let Some(path) = self.sms_item_paths.get(&id) {
                        set_obj.insert(path.clone(), json!("1"));
                    } else {
                        set_obj.insert(format!("X_FH_MobileNetwork.SMS_Recv.SMS_RecvMsg.{}.isOpened", id), json!("1"));
                    }
                }
                if !set_obj.is_empty() {
                    let _ = self.call_api(transport, "set_value_by_xmlnode", Some(Value::Object(set_obj)), 10000)?;
                }
                ok_json(json!({}), "已标记为已读")
            }
            "reboot" => {
                let _ = self.call_api(transport, "system_reboot", Some(json!({})), 10000)?;
                ok_json(json!({}), "烽火重启指令已发送")
            }
            _ => err_json("UNSUPPORTED", &format!("烽火 CPE 原生适配器暂不支持 {}", action)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::HttpResponse;

    struct MockFh {
        sid: String,
    }

    impl HttpTransport for MockFh {
        fn execute(&self, method: &str, url: &str, _ct: &str, body: &str, _t: u64) -> Result<HttpResponse, CoreError> {
            if url.contains("get_refresh_sessionid") {
                return Ok(HttpResponse {
                    status: 200,
                    body: format!(r#"{{"sessionid":"{}"}}"#, self.sid),
                });
            }
            if url.contains("/api/sign/DO_WEB_LOGIN") && method == "POST" {
                if let Ok(v) = serde_json::from_str::<Value>(body) {
                    let pw = v.pointer("/dataObj/password").and_then(|x| x.as_str()).unwrap_or("");
                    return Ok(HttpResponse {
                        status: 200,
                        body: if pw == "goodpw" { r#"{"login_result":0}"#.into() } else { r#"{"login_result":4}"#.into() },
                    });
                }
            }
            if url.contains("app_get_base_info") {
                return Ok(HttpResponse {
                    status: 200,
                    body: r#"{"modelName":"LG6121H","NR_Band":"N78","DlBandWidth":"100","RSRP":"-86","SINR":"21","RSRQ":"-10","RSSI":"-72","PLMN":"46000","WorkMode":"5G SA"}"#.into(),
                });
            }
            if url.contains("/api/tmp/FHAPIS") && body.contains("get_sms_data") {
                return Ok(HttpResponse {
                    status: 200,
                    body: r#"{"data":{"10086":{"session_phone":"10086","message_item1":{"childnode":"1","rcvorsend":"0","msg_content":"旧消息","time":"2026/12/01 08:00:00","isOpened":"1"},"message_item2":{"childnode":"2","rcvorsend":"0","msg_content":"您的验证码：445566","time":"2026/12/29 15:00:00","isOpened":"0"}}}}"#.into(),
                });
            }
            if url.contains("/api/tmp/FHAPIS") && body.contains("get_value_by_xmlnode") {
                return Ok(HttpResponse {
                    status: 200,
                    body: r#"{"fw":"V1.2.3","hw":"HW-A","cpuusage":"18.5","memTotal":"1000000","memFree":"400000","uptime":"7200","monthRxBytes":"1073741824","monthTxBytes":"1073741824","ssid1":"FH-24G","en1":"1","ad1":"1","ssid5":"FH-5G","en5":"1","ad5":"1"}"#.into(),
                });
            }
            if url.contains("/api/tmp/FHAPIS") && body.contains("set_value_by_xmlnode") {
                return Ok(HttpResponse { status: 200, body: r#"{"result":0}"#.into() });
            }
            Ok(HttpResponse { status: 404, body: String::new() })
        }
    }

    #[test]
    fn aes_cbc_and_derive_key_round_trip() {
        let sid = "0123456789abcdef0123456789abcdef";
        let key = derive_key(sid, DEFAULT_SEED);
        let plain = r#"{"ajaxmethod":"DO_WEB_LOGIN","sessionid":"0123"}"#;
        let enc = aes_cbc_encrypt_hex(plain, &key, IV_DERIVED);
        assert_eq!(aes_cbc_decrypt_hex(&enc, &key, IV_DERIVED).as_deref(), Some(plain));
    }

    #[test]
    fn detect_connect_sample_sms_and_mark_read_work_on_fiberhome() {
        let mock = MockFh { sid: "0123456789abcdef0123456789abcdef".into() };
        assert!(detect(&mock, "http://192.168.8.1"));

        let mut engine = FiberHomeEngine::new("http://192.168.8.1");
        engine.profile = LINE_PROFILES[2]; // plain web line for mock
        assert!(engine.login_with_profile(&mock, &LINE_PROFILES[2], "admin", "bad").is_err());
        assert!(engine.login_with_profile(&mock, &LINE_PROFILES[2], "admin", "goodpw").is_ok());

        let snap = engine.sample(&mock, true).unwrap();
        assert_eq!(snap.family, "fiberhome");
        assert_eq!(snap.identity.model, "LG6121H");
        assert_eq!(snap.identity.operator, "中国移动");
        assert_eq!(snap.rf.band_tag, "N78");
        assert_eq!(snap.rf.rat_mode, "5G");

        let sms_env: Value = serde_json::from_str(&engine.execute(&mock, "smsList", &json!({})).unwrap()).unwrap();
        assert_eq!(sms_env.pointer("/data/inbox/0/rawId").unwrap().as_str(), Some("2"));
        assert_eq!(sms_env.pointer("/data/inbox/0/otpCode").unwrap().as_str(), Some("445566"));
        assert_eq!(sms_env.pointer("/data/unread").unwrap().as_u64(), Some(1));

        let read_env: Value = serde_json::from_str(&engine.execute(&mock, "smsRead", &json!({ "rawIds": ["2"] })).unwrap()).unwrap();
        assert_eq!(read_env["ok"], true);
        assert_eq!(snap.system.cpu_pct, Some(18.5));
        assert_eq!(snap.system.ram_pct, Some(60.0));
        assert_eq!(snap.identity.fw_version, "V1.2.3");
        assert_eq!(snap.traffic.month_total_gb, Some(2.0));

        let wifi_env: Value = serde_json::from_str(
            &engine.execute(&mock, "wifiSave", &json!({ "key": "5g", "ssid": "FH-New", "enabled": true, "hidden": false, "password": "password123" })).unwrap()
        ).unwrap();
        assert_eq!(wifi_env["ok"], true);
        assert_eq!(wifi_env.pointer("/data/1/band").and_then(|v| v.as_str()), Some("5G"));
    }
}
