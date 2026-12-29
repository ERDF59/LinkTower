use once_cell::sync::Lazy;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use crate::air6::{self, Air6Engine};
use crate::fiberhome::{self, FiberHomeEngine};
use crate::model::{ConnectResult, DeviceFamily, DeviceSnapshot, SpeedSnapshot};
use crate::transport::{CoreError, HttpTransport};
use crate::util::normalize_device_host;
use crate::zlt::{self, ZltEngine};

pub trait DeviceEngine: Send {
    fn family(&self) -> DeviceFamily;
    fn connect(&mut self, transport: &dyn HttpTransport, user: &str, pass: &str) -> Result<DeviceSnapshot, CoreError>;
    fn sample(&mut self, transport: &dyn HttpTransport, force_full: bool) -> Result<DeviceSnapshot, CoreError>;
    fn speed(&mut self, transport: &dyn HttpTransport) -> Result<SpeedSnapshot, CoreError>;
    fn execute(&mut self, transport: &dyn HttpTransport, action: &str, payload: &Value) -> Result<String, CoreError>;
}

static NEXT_HANDLE: AtomicU64 = AtomicU64::new(1);
static SESSIONS: Lazy<Mutex<HashMap<u64, Box<dyn DeviceEngine>>>> = Lazy::new(|| Mutex::new(HashMap::new()));

pub fn connect_session(
    transport: &dyn HttpTransport,
    host: &str,
    user: &str,
    pass: &str,
    preferred: &str,
) -> ConnectResult {
    let normalized_host = match normalize_device_host(host) {
        Ok(h) => h,
        Err(msg) => {
            return ConnectResult {
                ok: false,
                handle: 0,
                family: String::new(),
                label: String::new(),
                error_code: Some("INVALID_HOST".into()),
                message: msg,
                snapshot: None,
            };
        }
    };

    let mut engine: Box<dyn DeviceEngine> = match preferred.trim().to_ascii_lowercase().as_str() {
        "zlt" => Box::new(ZltEngine::new(&normalized_host)),
        "air6" => Box::new(Air6Engine::new(&normalized_host)),
        "fiberhome" => Box::new(FiberHomeEngine::new(&normalized_host)),
        _ => {
            if zlt::detect(transport, &normalized_host) {
                Box::new(ZltEngine::new(&normalized_host))
            } else if air6::detect(transport, &normalized_host) {
                Box::new(Air6Engine::new(&normalized_host))
            } else if fiberhome::detect(transport, &normalized_host) {
                Box::new(FiberHomeEngine::new(&normalized_host))
            } else {
                let reachable = transport
                    .execute("GET", &format!("{}/", normalized_host), "", "", 2500)
                    .map(|r| r.status > 0)
                    .unwrap_or(false);
                if !reachable {
                    return ConnectResult {
                        ok: false,
                        handle: 0,
                        family: String::new(),
                        label: String::new(),
                        error_code: Some("NETWORK".into()),
                        message: "无法连接到设备，请检查地址与局域网权限".into(),
                        snapshot: None,
                    };
                }
                return ConnectResult {
                    ok: false,
                    handle: 0,
                    family: String::new(),
                    label: String::new(),
                    error_code: Some("UNSUPPORTED_DEVICE".into()),
                    message: "未能自动识别设备类型（支持 ZLT / Air6 / 烽火），请手动选择设备类型后重试".into(),
                    snapshot: None,
                };
            }
        }
    };

    match engine.connect(transport, user, pass) {
        Ok(snapshot) => {
            let fam = engine.family();
            let handle = NEXT_HANDLE.fetch_add(1, Ordering::Relaxed);
            if let Ok(mut guard) = SESSIONS.lock() {
                guard.insert(handle, engine);
            }
            ConnectResult {
                ok: true,
                handle,
                family: fam.as_str().into(),
                label: fam.display_label().into(),
                error_code: None,
                message: format!("已连接 {}", fam.display_label()),
                snapshot: Some(snapshot),
            }
        }
        Err(err) => ConnectResult {
            ok: false,
            handle: 0,
            family: engine.family().as_str().into(),
            label: engine.family().display_label().into(),
            error_code: Some(err.code().into()),
            message: err.message().to_string(),
            snapshot: None,
        },
    }
}

pub fn sample_session(handle: u64, transport: &dyn HttpTransport, force_full: bool) -> Result<DeviceSnapshot, CoreError> {
    let mut guard = SESSIONS.lock().map_err(|_| CoreError::Protocol("Session lock poisoned".into()))?;
    let engine = guard.get_mut(&handle).ok_or_else(|| CoreError::SessionExpired("会话不存在".into()))?;
    engine.sample(transport, force_full)
}

pub fn speed_session(handle: u64, transport: &dyn HttpTransport) -> Result<SpeedSnapshot, CoreError> {
    let mut guard = SESSIONS.lock().map_err(|_| CoreError::Protocol("Session lock poisoned".into()))?;
    let engine = guard.get_mut(&handle).ok_or_else(|| CoreError::SessionExpired("会话不存在".into()))?;
    engine.speed(transport)
}

pub fn execute_session(handle: u64, transport: &dyn HttpTransport, action: &str, payload: &Value) -> Result<String, CoreError> {
    let mut guard = SESSIONS.lock().map_err(|_| CoreError::Protocol("Session lock poisoned".into()))?;
    let engine = guard.get_mut(&handle).ok_or_else(|| CoreError::SessionExpired("会话不存在".into()))?;
    engine.execute(transport, action, payload)
}

pub fn disconnect_session(handle: u64) {
    if let Ok(mut guard) = SESSIONS.lock() {
        guard.remove(&handle);
    }
}
