use super::HeaderNames;
use crate::terminal_text::TerminalText;
use axum::Router;
use axum::body::Body;
use axum::http::{Request, Response};
use axum::middleware::Next;
use std::path::Path;
use std::time::{Duration, Instant};
use yckr_core::sorted_json::SortedJson;

pub(crate) struct AccessLog;

impl AccessLog {
    const MANIFEST: &'static str = "client/manifest.json";
    const SETTING: &'static str = "accessLog";

    pub(crate) fn wrap(router: Router, project_root: &Path) -> Router {
        Self::wrap_when(router, Self::enabled(project_root))
    }

    fn enabled(project_root: &Path) -> bool {
        std::fs::read(project_root.join(Self::MANIFEST))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
            .and_then(|manifest| {
                manifest
                    .get(Self::SETTING)
                    .and_then(serde_json::Value::as_bool)
            })
            .unwrap_or(false)
    }

    fn wrap_when(router: Router, enabled: bool) -> Router {
        if !enabled {
            return router;
        }
        router.layer(axum::middleware::from_fn(Self::record))
    }

    pub(crate) fn event(
        method: &str,
        path: &str,
        response: &Response<Body>,
        elapsed: Duration,
    ) -> String {
        let duration_ms = u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX);
        let mut event = serde_json::json!({
            "event": "http.access",
            "method": method,
            "path": path,
            "status": response.status().as_u16(),
            "duration_ms": duration_ms,
        });
        Self::add_request_id(&mut event, response);
        SortedJson::text(&event)
    }

    fn add_request_id(event: &mut serde_json::Value, response: &Response<Body>) {
        if let Some(request_id) = response
            .headers()
            .get(HeaderNames::REQUEST_ID)
            .and_then(|value| value.to_str().ok())
        {
            event["request_id"] = serde_json::json!(request_id);
        }
    }

    async fn record(request: Request<Body>, next: Next) -> Response<Body> {
        let started = Instant::now();
        let method = request.method().to_string();
        let path = request.uri().path().to_owned();
        let response = next.run(request).await;
        let event = Self::event(&method, &path, &response, started.elapsed());
        TerminalText::error_line(&event);
        response
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use super::AccessLog;
    use super::HeaderNames;
    use axum::body::Body;
    use axum::http::{HeaderValue, Response, StatusCode};
    use std::path::Path;
    use std::time::Duration;

    #[test]
    fn an_access_event_names_the_request_status_and_reference() {
        let mut response = Response::new(Body::empty());
        *response.status_mut() = StatusCode::GATEWAY_TIMEOUT;
        response
            .headers_mut()
            .insert(HeaderNames::REQUEST_ID, HeaderValue::from_static("0ABC"));
        let event = AccessLog::event("GET", "/items/7", &response, Duration::from_millis(42));
        let event: serde_json::Value = serde_json::from_str(&event).expect("JSON event");
        assert_eq!(event["event"], "http.access");
        assert_eq!(event["method"], "GET");
        assert_eq!(event["path"], "/items/7");
        assert_eq!(event["status"], 504);
        assert_eq!(event["duration_ms"], 42);
        assert_eq!(event["request_id"], "0ABC");
    }

    fn project(manifest: &str) -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        std::fs::create_dir_all(root.path().join("client")).expect("client folder");
        std::fs::write(root.path().join("client/manifest.json"), manifest).expect("manifest");
        root
    }

    #[test]
    fn the_manifest_access_log_property_turns_the_log_on() {
        let root = project(r#"{"accessLog":true}"#);
        assert!(AccessLog::enabled(root.path()));
    }

    #[test]
    fn the_access_log_is_off_without_the_manifest_property() {
        let root = project("{}");
        assert!(!AccessLog::enabled(root.path()));
    }

    #[test]
    fn the_access_log_is_off_without_a_manifest() {
        assert!(!AccessLog::enabled(Path::new("missing-project")));
    }

    #[test]
    fn the_access_log_is_off_when_the_property_is_not_true() {
        let root = project(r#"{"accessLog":"1"}"#);
        assert!(!AccessLog::enabled(root.path()));
    }
}
