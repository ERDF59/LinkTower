use serde_json::{json, Value};
use std::ffi::{c_char, c_void, CStr, CString};

use crate::model::ApiEnvelope;
use crate::session;
use crate::transport::{CoreError, HttpResponse, HttpTransport};

pub type LtHttpCallback = extern "C" fn(
    ctx: *mut c_void,
    method: *const c_char,
    url: *const c_char,
    content_type: *const c_char,
    body: *const c_char,
    timeout_ms: u64,
) -> *mut c_char;

pub type LtFreeCallback = extern "C" fn(ptr: *mut c_char);

struct CTransport {
    ctx: *mut c_void,
    cb: LtHttpCallback,
    free_cb: LtFreeCallback,
}

fn cstr_to_string(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(ptr).to_string_lossy().into_owned() }
}

fn string_to_cstr(s: &str) -> *mut c_char {
    CString::new(s)
        .or_else(|_| CString::new(s.replace('\0', "")))
        .map(|cs| cs.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

fn parse_transport_json(raw: &str) -> Result<HttpResponse, CoreError> {
    let parsed: Value =
        serde_json::from_str(raw).map_err(|e| CoreError::Protocol(e.to_string()))?;
    if let Some(err) = parsed.get("error").and_then(|v| v.as_str()) {
        if !err.is_empty() {
            return Err(CoreError::Network(err.to_string()));
        }
    }
    let status = parsed.get("status").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
    let resp_body = parsed
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    Ok(HttpResponse {
        status,
        body: resp_body,
    })
}

impl HttpTransport for CTransport {
    fn execute(
        &self,
        method: &str,
        url: &str,
        content_type: &str,
        body: &str,
        timeout_ms: u64,
    ) -> Result<HttpResponse, CoreError> {
        let c_method = CString::new(method.replace('\0', "")).unwrap_or_default();
        let c_url = CString::new(url.replace('\0', "")).unwrap_or_default();
        let c_ct = CString::new(content_type.replace('\0', "")).unwrap_or_default();
        let c_body = CString::new(body.replace('\0', "")).unwrap_or_default();

        let resp_ptr = (self.cb)(
            self.ctx,
            c_method.as_ptr(),
            c_url.as_ptr(),
            c_ct.as_ptr(),
            c_body.as_ptr(),
            timeout_ms,
        );
        if resp_ptr.is_null() {
            return Err(CoreError::Network("Empty response from C transport".into()));
        }
        let raw = unsafe { CStr::from_ptr(resp_ptr).to_string_lossy().into_owned() };
        (self.free_cb)(resp_ptr);
        parse_transport_json(&raw)
    }
}

#[no_mangle]
pub extern "C" fn lt_version() -> *mut c_char {
    string_to_cstr(env!("CARGO_PKG_VERSION"))
}

#[no_mangle]
pub extern "C" fn lt_string_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        unsafe {
            let _ = CString::from_raw(ptr);
        }
    }
}

#[no_mangle]
pub extern "C" fn lt_connect(
    ctx: *mut c_void,
    cb: LtHttpCallback,
    free_cb: LtFreeCallback,
    host: *const c_char,
    user: *const c_char,
    pass: *const c_char,
    preferred: *const c_char,
) -> *mut c_char {
    let transport = CTransport { ctx, cb, free_cb };
    let host_s = cstr_to_string(host);
    let user_s = cstr_to_string(user);
    let pass_s = cstr_to_string(pass);
    let pref_s = cstr_to_string(preferred);
    let result = session::connect_session(&transport, &host_s, &user_s, &pass_s, &pref_s);
    let out = serde_json::to_string(&result).unwrap_or_else(|e| {
        json!({ "ok": false, "handle": 0, "errorCode": "SER", "message": e.to_string() }).to_string()
    });
    string_to_cstr(&out)
}

#[no_mangle]
pub extern "C" fn lt_sample(
    handle: u64,
    ctx: *mut c_void,
    cb: LtHttpCallback,
    free_cb: LtFreeCallback,
    force_full: bool,
) -> *mut c_char {
    let transport = CTransport { ctx, cb, free_cb };
    let res = session::sample_session(handle, &transport, force_full);
    let out = match res {
        Ok(snap) => serde_json::to_string(&ApiEnvelope::ok(snap, "")).unwrap(),
        Err(err) => serde_json::to_string(&ApiEnvelope::<Value>::err(err.code(), err.message())).unwrap(),
    };
    string_to_cstr(&out)
}

#[no_mangle]
pub extern "C" fn lt_speed(
    handle: u64,
    ctx: *mut c_void,
    cb: LtHttpCallback,
    free_cb: LtFreeCallback,
) -> *mut c_char {
    let transport = CTransport { ctx, cb, free_cb };
    let res = session::speed_session(handle, &transport);
    let out = match res {
        Ok(sp) => serde_json::to_string(&ApiEnvelope::ok(sp, "")).unwrap(),
        Err(err) => serde_json::to_string(&ApiEnvelope::<Value>::err(err.code(), err.message())).unwrap(),
    };
    string_to_cstr(&out)
}

#[no_mangle]
pub extern "C" fn lt_execute(
    handle: u64,
    ctx: *mut c_void,
    cb: LtHttpCallback,
    free_cb: LtFreeCallback,
    action: *const c_char,
    payload_json: *const c_char,
) -> *mut c_char {
    let transport = CTransport { ctx, cb, free_cb };
    let act_s = cstr_to_string(action);
    let payload_s = cstr_to_string(payload_json);
    let payload: Value = serde_json::from_str(&payload_s).unwrap_or_else(|_| json!({}));
    let res = session::execute_session(handle, &transport, &act_s, &payload);
    let out = match res {
        Ok(json_str) => json_str,
        Err(err) => serde_json::to_string(&ApiEnvelope::<Value>::err(err.code(), err.message())).unwrap(),
    };
    string_to_cstr(&out)
}

#[no_mangle]
pub extern "C" fn lt_disconnect(handle: u64) {
    session::disconnect_session(handle);
}

#[cfg(test)]
mod tests {
    use super::*;

    extern "C" fn mock_http_cb(
        _ctx: *mut c_void,
        _method: *const c_char,
        url: *const c_char,
        _ct: *const c_char,
        _body: *const c_char,
        _timeout: u64,
    ) -> *mut c_char {
        let u = cstr_to_string(url);
        let payload = if u.contains("cgi-bin/luci/") {
            json!({ "status": 200, "body": "<input name=\"luci_password\" />" })
        } else {
            json!({ "status": 0, "error": "mock offline" })
        };
        string_to_cstr(&payload.to_string())
    }

    extern "C" fn mock_free_cb(ptr: *mut c_char) {
        lt_string_free(ptr);
    }

    #[test]
    fn c_ffi_version_and_transport_parsing_work() {
        let ver_ptr = lt_version();
        assert!(!ver_ptr.is_null());
        let ver = cstr_to_string(ver_ptr);
        lt_string_free(ver_ptr);
        assert_eq!(ver, env!("CARGO_PKG_VERSION"));

        let ok = parse_transport_json(r#"{"status":200,"body":"hello"}"#).unwrap();
        assert_eq!(ok.status, 200);
        assert_eq!(ok.body, "hello");

        let err = parse_transport_json(r#"{"status":0,"error":"timeout"}"#).unwrap_err();
        assert_eq!(err.code(), "NETWORK");
    }

    #[test]
    fn c_ffi_connect_and_disconnect_round_trip() {
        let host = CString::new("http://192.168.1.1").unwrap();
        let user = CString::new("root").unwrap();
        let pass = CString::new("badpw").unwrap();
        let pref = CString::new("air6").unwrap();
        let ptr = lt_connect(
            std::ptr::null_mut(),
            mock_http_cb,
            mock_free_cb,
            host.as_ptr(),
            user.as_ptr(),
            pass.as_ptr(),
            pref.as_ptr(),
        );
        let raw = cstr_to_string(ptr);
        lt_string_free(ptr);
        let v: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(v["ok"], false);
        assert_eq!(v["errorCode"], "AUTH_REJECTED");
        lt_disconnect(999_999);
    }
}
