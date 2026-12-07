#![allow(clippy::expect_used)]

use super::recording_backend::RecordingBackend;
use super::test_site::TestSite;
use crate::compiler::guarded_route_project::GuardedRouteProject;
use axum::Router;
use axum::body::Body;
use axum::http::header::VARY;
use axum::http::{HeaderMap, Method, Response, StatusCode};
use std::path::Path;
use yckr_source::page_navigation::PageNavigation;

struct GuardedReferenceSite;

impl GuardedReferenceSite {
    const HOST: &'static str = "localhost";
    const API_JSON: &'static str = "/api.json";
    const API_DOCS: &'static str = "/api-docs/";
    const ADMIN: &'static str = "x-test-user: ada\r\nx-test-roles: Admin\r\n";
    const LEDGER_PATH: &'static str = "\"/ledger\"";
    const ORDERS_PATH: &'static str = "/orders";
    const PUBLIC_MODEL: &'static str = "Summary";
    const GUARDED_MODEL: &'static str = "Secret";
    const GUARDED_METHOD: &'static str = "POST";
    const NOT_FOUND: &'static str = "404";
    const REFERENCE_TITLE: &'static str = "API reference";

    async fn ask(root: &Path, path: &str, headers: &str) -> String {
        let server = TestSite::bind(root, &TestSite::options(false))
            .await
            .expect("frontend");
        let port = server.address().port();
        let stop = TestSite::serve(server);
        let answer = TestSite::ask(port, path, Self::HOST, headers).await;
        let _stopped = stop.send(());
        answer
    }

    fn assert_anonymous_listing(answer: &str) {
        assert_eq!(TestSite::status(answer), RecordingBackend::OK, "{answer}");
        assert!(answer.contains(Self::LEDGER_PATH), "{answer}");
        assert!(answer.contains(Self::PUBLIC_MODEL), "{answer}");
        assert!(!answer.contains(Self::GUARDED_METHOD), "{answer}");
        assert!(!answer.contains(Self::GUARDED_MODEL), "{answer}");
        assert!(!answer.contains(Self::ORDERS_PATH), "{answer}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn api_json_lists_only_the_routes_an_anonymous_caller_may_call() {
    let root = GuardedRouteProject::ledger();
    let answer = GuardedReferenceSite::ask(root.path(), GuardedReferenceSite::API_JSON, "").await;
    GuardedReferenceSite::assert_anonymous_listing(&answer);
}

#[tokio::test(flavor = "multi_thread")]
async fn api_json_for_a_signed_in_admin_still_lists_only_the_anonymous_routes() {
    let root = GuardedRouteProject::ledger();
    let answer = GuardedReferenceSite::ask(
        root.path(),
        GuardedReferenceSite::API_JSON,
        GuardedReferenceSite::ADMIN,
    )
    .await;
    GuardedReferenceSite::assert_anonymous_listing(&answer);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_api_docs_viewer_leaves_out_the_guarded_route() {
    let root = GuardedRouteProject::ledger();
    let answer = GuardedReferenceSite::ask(root.path(), GuardedReferenceSite::API_DOCS, "").await;
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert!(
        !answer.contains(GuardedReferenceSite::ORDERS_PATH),
        "{answer}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_project_whose_routes_are_all_guarded_answers_404_for_api_json() {
    let root = GuardedRouteProject::orders();
    let answer = GuardedReferenceSite::ask(root.path(), GuardedReferenceSite::API_JSON, "").await;
    assert_eq!(
        TestSite::status(&answer),
        GuardedReferenceSite::NOT_FOUND,
        "{answer}"
    );
    assert!(
        !answer.contains(GuardedReferenceSite::ORDERS_PATH),
        "{answer}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_project_whose_routes_are_all_guarded_serves_no_api_docs_viewer() {
    let root = GuardedRouteProject::orders();
    let answer = GuardedReferenceSite::ask(root.path(), GuardedReferenceSite::API_DOCS, "").await;
    assert!(
        !answer.contains(GuardedReferenceSite::REFERENCE_TITLE),
        "{answer}"
    );
}

struct SharedPathSite;

impl SharedPathSite {
    const HOST: &'static str = GuardedReferenceSite::HOST;
    const ORDERS: &'static str = GuardedReferenceSite::ORDERS_PATH;
    const ORDERS_PAGE: &'static str = "/orders/";
    const NAVIGATE: &'static str = "Sec-Fetch-Mode: navigate\r\nAccept: text/html\r\n";
    const HTML_ACCEPT: &'static str = "Accept: text/html,application/xhtml+xml\r\n";
    const CORS_HTML: &'static str = "Sec-Fetch-Mode: cors\r\nAccept: text/html\r\n";
    const JSON_ACCEPT: &'static str = "Accept: application/json\r\n";
    const POST_NAVIGATION: &'static str = "POST /orders HTTP/1.1\r\nHost: localhost\r\nSec-Fetch-Mode: navigate\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
    const LOCATION: &'static str = "location";
    const DOCUMENT: &'static str = "<html";
    const SHARED_PATH_SEEN: &'static str = "x-tachyon-shared-path: 1\n";
    const POST_SEEN: &'static str = "method: POST\n";
    const UNAUTHORIZED: &'static str = "401";
    const VARY_LINE: &'static str = "vary: sec-fetch-mode, accept";

    fn refusing_backend() -> Router {
        Router::new().fallback(|method: Method, headers: HeaderMap| async move {
            Self::refused(&method, &headers)
        })
    }

    fn refused(method: &Method, headers: &HeaderMap) -> Response<Body> {
        let seen = format!(
            "method: {method}\n{}",
            RecordingBackend::header_lines(headers)
        );
        Response::builder()
            .status(StatusCode::UNAUTHORIZED)
            .header(VARY, PageNavigation::SHARED_PATH_VARY)
            .body(Body::from(seen))
            .expect("answer")
    }

    async fn ask(path: &str, headers: &str) -> String {
        let root = GuardedRouteProject::orders_with_page();
        let link = RecordingBackend::start(Self::refusing_backend()).await;
        let (port, stop) = RecordingBackend::serve_site(root.path(), false, link).await;
        let answer = TestSite::ask(port, path, Self::HOST, headers).await;
        let _stopped = stop.send(());
        answer
    }

    async fn post_navigation() -> String {
        let root = GuardedRouteProject::orders_with_page();
        let link = RecordingBackend::start(Self::refusing_backend()).await;
        let (port, stop) = RecordingBackend::serve_site(root.path(), false, link).await;
        let answer = TestSite::exchange(port, Self::POST_NAVIGATION).await;
        let _stopped = stop.send(());
        answer
    }

    fn varies_on_fetch_mode_and_accept(answer: &str) -> bool {
        let head = answer.split("\r\n\r\n").next().unwrap_or_default();
        head.lines()
            .map(str::to_ascii_lowercase)
            .any(|line| line == Self::VARY_LINE)
    }

    fn assert_redirected_to_the_page(answer: &str) {
        assert_eq!(
            TestSite::header(answer, Self::LOCATION).as_deref(),
            Some(Self::ORDERS_PAGE),
            "{answer}"
        );
        assert!(Self::varies_on_fetch_mode_and_accept(answer), "{answer}");
    }

    fn assert_page(answer: &str) {
        assert_eq!(TestSite::status(answer), RecordingBackend::OK, "{answer}");
        assert!(answer.contains(Self::DOCUMENT), "{answer}");
    }

    fn assert_backend_refusal(answer: &str) {
        assert_eq!(TestSite::status(answer), Self::UNAUTHORIZED, "{answer}");
        assert!(Self::varies_on_fetch_mode_and_accept(answer), "{answer}");
        assert!(answer.contains(Self::SHARED_PATH_SEEN), "{answer}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_navigating_browser_is_redirected_to_the_page_that_shares_a_guarded_route() {
    let answer = SharedPathSite::ask(SharedPathSite::ORDERS, SharedPathSite::NAVIGATE).await;
    SharedPathSite::assert_redirected_to_the_page(&answer);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_html_accept_without_a_fetch_mode_is_redirected_to_the_shared_page() {
    let answer = SharedPathSite::ask(SharedPathSite::ORDERS, SharedPathSite::HTML_ACCEPT).await;
    SharedPathSite::assert_redirected_to_the_page(&answer);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_navigating_browser_gets_the_page_that_shares_a_guarded_route() {
    let answer = SharedPathSite::ask(SharedPathSite::ORDERS_PAGE, SharedPathSite::NAVIGATE).await;
    SharedPathSite::assert_page(&answer);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_html_accept_without_a_fetch_mode_gets_the_shared_page() {
    let answer =
        SharedPathSite::ask(SharedPathSite::ORDERS_PAGE, SharedPathSite::HTML_ACCEPT).await;
    SharedPathSite::assert_page(&answer);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cors_request_for_html_gets_the_backend_refusal_of_the_guarded_route() {
    let answer = SharedPathSite::ask(SharedPathSite::ORDERS, SharedPathSite::CORS_HTML).await;
    SharedPathSite::assert_backend_refusal(&answer);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_json_request_gets_the_backend_refusal_of_the_guarded_route() {
    let answer = SharedPathSite::ask(SharedPathSite::ORDERS, SharedPathSite::JSON_ACCEPT).await;
    SharedPathSite::assert_backend_refusal(&answer);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_request_without_accept_gets_the_backend_refusal_of_the_guarded_route() {
    let answer = SharedPathSite::ask(SharedPathSite::ORDERS, "").await;
    SharedPathSite::assert_backend_refusal(&answer);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_navigating_post_goes_to_the_backend_instead_of_the_shared_page() {
    let answer = SharedPathSite::post_navigation().await;
    assert!(answer.contains(SharedPathSite::POST_SEEN), "{answer}");
    assert!(
        answer.contains(SharedPathSite::SHARED_PATH_SEEN),
        "{answer}"
    );
    assert!(!answer.contains(SharedPathSite::DOCUMENT), "{answer}");
}
