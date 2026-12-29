pub mod air6;
pub mod ffi_c;
pub mod fiberhome;
pub mod model;
pub mod session;
pub mod transport;
pub mod util;
pub mod zlt;

#[cfg(target_os = "android")]
use jni::objects::{JClass, JObject, JString};
#[cfg(target_os = "android")]
use jni::sys::{jboolean, jlong, jstring};
#[cfg(target_os = "android")]
use jni::JNIEnv;
#[cfg(target_os = "android")]
use serde_json::{json, Value};
#[cfg(target_os = "android")]
use std::cell::RefCell;

#[cfg(target_os = "android")]
use crate::model::ApiEnvelope;
#[cfg(target_os = "android")]
use crate::transport::JniTransport;

#[cfg(target_os = "android")]
fn get_str(env: &mut JNIEnv, s: &JString) -> String {
    env.get_string(s).map(|v| v.into()).unwrap_or_default()
}

#[cfg(target_os = "android")]
fn to_jstring(env: &mut JNIEnv, s: &str) -> jstring {
    env.new_string(s)
        .map(|js| js.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_linktower_cpe_core_LinkTowerNative_nativeVersion(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    to_jstring(&mut env, env!("CARGO_PKG_VERSION"))
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_linktower_cpe_core_LinkTowerNative_nativeConnect<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    transport_obj: JObject<'local>,
    host: JString<'local>,
    user: JString<'local>,
    pass: JString<'local>,
    preferred: JString<'local>,
) -> jstring {
    let host_s = get_str(&mut env, &host);
    let user_s = get_str(&mut env, &user);
    let pass_s = get_str(&mut env, &pass);
    let pref_s = get_str(&mut env, &preferred);
    let transport = JniTransport {
        env: RefCell::new(&mut env),
        target: &transport_obj,
    };
    let result = session::connect_session(&transport, &host_s, &user_s, &pass_s, &pref_s);
    drop(transport);
    let out = serde_json::to_string(&result).unwrap_or_else(|e| {
        json!({ "ok": false, "handle": 0, "errorCode": "SER", "message": e.to_string() }).to_string()
    });
    to_jstring(&mut env, &out)
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_linktower_cpe_core_LinkTowerNative_nativeSample<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    handle: jlong,
    transport_obj: JObject<'local>,
    force_full: jboolean,
) -> jstring {
    let transport = JniTransport {
        env: RefCell::new(&mut env),
        target: &transport_obj,
    };
    let res = session::sample_session(handle as u64, &transport, force_full != 0);
    drop(transport);
    let out = match res {
        Ok(snap) => serde_json::to_string(&ApiEnvelope::ok(snap, "")).unwrap(),
        Err(err) => serde_json::to_string(&ApiEnvelope::<Value>::err(err.code(), err.message())).unwrap(),
    };
    to_jstring(&mut env, &out)
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_linktower_cpe_core_LinkTowerNative_nativeSpeed<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    handle: jlong,
    transport_obj: JObject<'local>,
) -> jstring {
    let transport = JniTransport {
        env: RefCell::new(&mut env),
        target: &transport_obj,
    };
    let res = session::speed_session(handle as u64, &transport);
    drop(transport);
    let out = match res {
        Ok(sp) => serde_json::to_string(&ApiEnvelope::ok(sp, "")).unwrap(),
        Err(err) => serde_json::to_string(&ApiEnvelope::<Value>::err(err.code(), err.message())).unwrap(),
    };
    to_jstring(&mut env, &out)
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_linktower_cpe_core_LinkTowerNative_nativeExecute<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    handle: jlong,
    transport_obj: JObject<'local>,
    action: JString<'local>,
    payload_json: JString<'local>,
) -> jstring {
    let act_s = get_str(&mut env, &action);
    let payload_s = get_str(&mut env, &payload_json);
    let payload: Value = serde_json::from_str(&payload_s).unwrap_or_else(|_| json!({}));
    let transport = JniTransport {
        env: RefCell::new(&mut env),
        target: &transport_obj,
    };
    let res = session::execute_session(handle as u64, &transport, &act_s, &payload);
    drop(transport);
    let out = match res {
        Ok(json_str) => json_str,
        Err(err) => serde_json::to_string(&ApiEnvelope::<Value>::err(err.code(), err.message())).unwrap(),
    };
    to_jstring(&mut env, &out)
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_linktower_cpe_core_LinkTowerNative_nativeDisconnect(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) {
    session::disconnect_session(handle as u64);
}
