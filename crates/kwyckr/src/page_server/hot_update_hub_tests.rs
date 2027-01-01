#![allow(clippy::expect_used)]

use super::{HotUpdateHub, ProducerTasks, StaticFiles};
use crate::{Failure, KwyckrCode};
use axum::body::{Body, to_bytes};
use axum::http::{Request, Response, StatusCode};
use futures_util::StreamExt as _;
use sha2::{Digest, Sha256};
use std::time::Duration;
use tempfile::TempDir;
use tokio_util::sync::CancellationToken;
use yckr_core::content_digest::hex_digest;
use yckr_core::failure::{diagnostic, source_span};

struct HotStream;

impl HotStream {
    const HOT_EVENT: &'static str = "event: hot";
    const LIMIT: Duration = Duration::from_mins(1);

    async fn read_to_the_hot_event(response: Response<Body>) -> String {
        let mut chunks = response.into_body().into_data_stream();
        let mut received = String::new();
        while !received.contains(Self::HOT_EVENT) {
            let chunk = tokio::time::timeout(Self::LIMIT, chunks.next())
                .await
                .expect("a hot event within the limit")
                .expect("an open stream")
                .expect("a stream chunk");
            received.push_str(&String::from_utf8_lossy(&chunk));
        }
        received
    }
}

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
    assert_eq!(body.len(), 6658);
    assert_eq!(
        hex_digest(Sha256::digest(&body)),
        "dad59f36dbf93ebc74c1baecd1ff756d6dbcbc6300df567be212167bfaae0743"
    );
}

#[tokio::test]
async fn the_stream_sends_the_place_of_each_problem_before_the_hot_event() {
    let root = TempDir::new().expect("project root");
    std::fs::write(root.path().join("view.html"), "<main>\n<p>\n").expect("source");
    let failure = Failure::one(diagnostic(
        KwyckrCode::from_number(1002),
        "The paragraph is not closed.",
        None,
        source_span("view.html", 7, 10),
    ));
    let hub = HotUpdateHub::new(None, root.path());
    let producers = ProducerTasks::new();
    let cancellation = CancellationToken::new();
    let response = hub.stream(&Request::new(Body::empty()), &producers, &cancellation);
    hub.publish_diagnostics(Vec::new(), &failure);
    let received = HotStream::read_to_the_hot_event(response).await;
    cancellation.cancel();
    let (before, _hot) = received
        .split_once(HotStream::HOT_EVENT)
        .expect("a hot event");
    assert!(
        before.contains(
            "event: diagnostics\ndata: [{\"code\":\"KW1002\",\"message\":\"The paragraph is not closed.\",\"locations\":[\"view.html:2:1\"],\"help\":null}]\n\n"
        ),
        "{received}"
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
