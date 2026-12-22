#![allow(clippy::expect_used)]

use super::BackendLink;
use super::lingering_listener::LingeringListener;
use super::test_site::TestSite;
use axum::Router;
use axum::http::HeaderMap;
use std::path::Path;
use tokio::net::TcpListener;
use tokio::sync::oneshot;

pub(super) struct RecordingBackend;

impl RecordingBackend {
    pub(super) const SECRET: &'static str = "recording-backend-secret";
    pub(super) const PAGE: &'static str = "<test-view1 />";
    pub(super) const VIEW: &'static str = "<main>Ready</main>";
    pub(super) const OK: &'static str = "200";
    const ANY_PORT: &'static str = "127.0.0.1:0";

    pub(super) async fn start(application: Router) -> BackendLink {
        let listener = TcpListener::bind(Self::ANY_PORT).await.expect("bind");
        let port = listener.local_addr().expect("address").port();
        let listener = LingeringListener::new(listener);
        tokio::spawn(async move { axum::serve(listener, application).await });
        BackendLink {
            port,
            secret: String::from(Self::SECRET),
        }
    }

    pub(super) fn closed_link() -> BackendLink {
        let listener = std::net::TcpListener::bind(Self::ANY_PORT).expect("bind");
        let port = listener.local_addr().expect("address").port();
        BackendLink {
            port,
            secret: String::from(Self::SECRET),
        }
    }

    pub(super) fn echo() -> Router {
        Router::new().fallback(|headers: HeaderMap| async move { Self::header_lines(&headers) })
    }

    pub(super) fn header_lines(headers: &HeaderMap) -> String {
        let mut lines = String::new();
        for (name, value) in headers {
            lines.push_str(name.as_str());
            lines.push_str(": ");
            lines.push_str(&String::from_utf8_lossy(value.as_bytes()));
            lines.push('\n');
        }
        lines
    }

    pub(super) fn write_page(root: &Path) {
        TestSite::write(root, "client/pages/view.html", Self::PAGE);
        TestSite::write(root, "client/components/test/view1/view.html", Self::VIEW);
    }

    pub(super) async fn serve_site(
        root: &Path,
        watch: bool,
        link: BackendLink,
    ) -> (u16, oneshot::Sender<()>) {
        let server = TestSite::bind_linked(root, &TestSite::options(watch), Some(link))
            .await
            .expect("frontend");
        let port = server.address().port();
        (port, TestSite::serve(server))
    }
}
