#![allow(clippy::expect_used)]

use super::{HotUpdateHub, StaticFiles};
use axum::body::to_bytes;
use axum::http::StatusCode;
use sha2::{Digest, Sha256};
use tempfile::TempDir;
use yckr_core::content_digest::hex_digest;

#[tokio::test]
async fn hot_update_script_serves_the_event_connection_and_document_lifecycle() {
    let response = HotUpdateHub::live_script();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()["content-type"],
        "text/javascript; charset=utf-8"
    );
    let body = to_bytes(response.into_body(), 16 * 1024)
        .await
        .expect("hot update script");
    let source = std::str::from_utf8(&body).expect("JavaScript source");
    assert_eq!(source, HotUpdateHub::LIVE_RELOAD_CLIENT);
    assert_eq!(body.len(), 6821);
    assert_eq!(
        hex_digest(Sha256::digest(&body)),
        "0bc65c3435c07205b7a9b2f55dc38b21878302493ff98b21796b129e39f3bd0a"
    );
}

#[test]
fn a_native_preview_page_names_the_development_server_before_the_hot_update_script() {
    let root = TempDir::new().expect("project root");
    let plain = HotUpdateHub::new(None, root.path());
    assert_eq!(plain.script_tag(), HotUpdateHub::live_reload_script_tag());
    let native = HotUpdateHub::new(None, root.path()).reached_from(Some("http://127.0.0.1:3000"));
    let page = StaticFiles::inject_live_reload(
        "<html><body><main>Page</main></body></html>",
        native.script_tag(),
    );
    assert!(
        page.contains(
            r#"<meta name="tachyon-development-origin" content="http://127.0.0.1:3000"><script type="module" src="/.tachyon/live-reload.js"></script>"#
        ),
        "{page}"
    );
    assert!(
        HotUpdateHub::LIVE_RELOAD_CLIENT.contains(r#"meta[name="tachyon-development-origin"]"#)
    );
}
