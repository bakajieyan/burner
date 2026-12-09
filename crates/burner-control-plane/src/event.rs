//! One wide event (canonical log line) per request: a single structured JSON line on
//! stderr, emitted when the response is written. Bearer tokens and bodies are never logged.

use crate::http::{Request, Response};
use serde_json::{json, Map, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

static NEXT_REQUEST: AtomicU64 = AtomicU64::new(1);

fn environment() -> Map<String, Value> {
    let env = json!({
        "service": "burner-control-plane",
        "version": env!("CARGO_PKG_VERSION"),
        "commit": option_env!("BURNER_GIT_SHA").unwrap_or("unknown"),
    });
    env.as_object().cloned().unwrap_or_default()
}

/// A service lifecycle event (startup, bind failure) in the same JSON schema.
pub fn service(event: &str, level: &str, details: Value) {
    let mut fields = environment();
    fields.insert("event".into(), event.into());
    fields.insert("level".into(), level.into());
    fields.extend(details.as_object().cloned().unwrap_or_default());
    eprintln!("{}", Value::Object(fields));
}

pub struct WideEvent {
    started: Instant,
    fields: Map<String, Value>,
}

impl WideEvent {
    pub fn start() -> WideEvent {
        let seq = NEXT_REQUEST.fetch_add(1, Ordering::Relaxed);
        let unix_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        let mut fields = environment();
        fields.insert("event".into(), "request".into());
        fields.insert("request_id".into(), format!("req-{unix_ms:x}-{seq}").into());
        fields.insert("timestamp_ms".into(), (unix_ms as u64).into());
        WideEvent {
            started: Instant::now(),
            fields,
        }
    }

    pub fn set(&mut self, key: &str, value: impl Into<Value>) {
        self.fields.insert(key.into(), value.into());
    }

    pub fn request(&mut self, req: &Request) {
        self.set("method", req.method.as_str());
        self.set("path", req.path.as_str());
        self.set("project", req.query.get("project").cloned());
        self.set("authenticated", req.bearer.is_some());
        self.set("body_bytes", req.body.len());
    }

    /// Records the outcome and writes the event; `info` below 400, `error` otherwise.
    pub fn emit(mut self, resp: &Response) {
        let failed = resp.status >= 400;
        self.set("status_code", resp.status);
        self.set("outcome", if failed { "error" } else { "success" });
        self.set("level", if failed { "error" } else { "info" });
        if failed {
            self.set("error", resp.body.get("error").cloned());
        }
        self.set("duration_ms", self.started.elapsed().as_millis() as u64);
        eprintln!("{}", Value::Object(self.fields));
    }
}
