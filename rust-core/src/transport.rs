use std::fmt;

#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status: i32,
    pub body: String,
}

#[derive(Debug, Clone)]
pub enum CoreError {
    AuthRejected(String),
    SessionExpired(String),
    Network(String),
    Protocol(String),
}

impl CoreError {
    pub fn code(&self) -> &'static str {
        match self {
            CoreError::AuthRejected(_) => "AUTH_REJECTED",
            CoreError::SessionExpired(_) => "SESSION_EXPIRED",
            CoreError::Network(_) => "NETWORK",
            CoreError::Protocol(_) => "PROTOCOL",
        }
    }

    pub fn message(&self) -> &str {
        match self {
            CoreError::AuthRejected(m)
            | CoreError::SessionExpired(m)
            | CoreError::Network(m)
            | CoreError::Protocol(m) => m,
        }
    }
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code(), self.message())
    }
}

impl std::error::Error for CoreError {}

pub trait HttpTransport {
    fn execute(
        &self,
        method: &str,
        url: &str,
        content_type: &str,
        body: &str,
        timeout_ms: u64,
    ) -> Result<HttpResponse, CoreError>;
}

/// JNI-backed transport calling Kotlin `com.linktower.cpe.core.OkHttpTransport.execute`.
#[cfg(target_os = "android")]
pub struct JniTransport<'a, 'local, 'obj> {
    pub env: std::cell::RefCell<&'a mut jni::JNIEnv<'local>>,
    pub target: &'obj jni::objects::JObject<'local>,
}

#[cfg(target_os = "android")]
impl<'a, 'local, 'obj> HttpTransport for JniTransport<'a, 'local, 'obj> {
    fn execute(
        &self,
        method: &str,
        url: &str,
        content_type: &str,
        body: &str,
        timeout_ms: u64,
    ) -> Result<HttpResponse, CoreError> {
        let mut env = self.env.borrow_mut();
        let j_method = env
            .new_string(method)
            .map_err(|e| CoreError::Network(e.to_string()))?;
        let j_url = env
            .new_string(url)
            .map_err(|e| CoreError::Network(e.to_string()))?;
        let j_ct = env
            .new_string(content_type)
            .map_err(|e| CoreError::Network(e.to_string()))?;
        let j_body = env
            .new_string(body)
            .map_err(|e| CoreError::Network(e.to_string()))?;
        let res = env
            .call_method(
                self.target,
                "execute",
                "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;J)Ljava/lang/String;",
                &[
                    (&j_method).into(),
                    (&j_url).into(),
                    (&j_ct).into(),
                    (&j_body).into(),
                    (timeout_ms as i64).into(),
                ],
            )
            .map_err(|e| {
                let _ = env.exception_clear();
                CoreError::Network(format!("JNI transport error: {}", e))
            })?;
        let j_str = res
            .l()
            .map_err(|e| CoreError::Network(format!("Invalid transport return: {}", e)))?;
        if j_str.is_null() {
            return Err(CoreError::Network("Empty response from OkHttp".into()));
        }
        let raw: String = env
            .get_string((&j_str).into())
            .map_err(|e| CoreError::Network(e.to_string()))?
            .into();
        let parsed: serde_json::Value =
            serde_json::from_str(&raw).map_err(|e| CoreError::Protocol(e.to_string()))?;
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
}
