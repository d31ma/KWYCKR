#![allow(clippy::expect_used)]

use super::BackendLink;
use super::recording_backend::RecordingBackend;
use super::test_site::TestSite;
use crate::internal_headers::InternalHeaders;
use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Method, Response, StatusCode};
use std::path::Path;
use yckr_serve::backend_call_names::BackendCallNames;

struct MiddlewareBackend;

impl MiddlewareBackend {
    const API_ANSWER: &'static str = "api answer";
    const REFUSED: &'static str = "signed out";
    const REPLACED: &'static str = "replaced";
    const REFUSED_HEADER: &'static str = "x-refused";
    const REFUSED_VALUE: &'static str = "yes";
    const UNAUTHORIZED: &'static str = "401";
    const REPLACED_STATUS: &'static str = "203";
    const REPLACED_HEADER: &'static str = "x-replaced";
    const LEAKED_LIST: &'static str = r#"[["x-leaked","yes"]]"#;

    fn adding() -> Router {
        Router::new().fallback(|method: Method, headers: HeaderMap| async move {
            Self::adding_answer(&method, &headers)
        })
    }

    fn refusing() -> Router {
        Router::new().fallback(|headers: HeaderMap| async move { Self::refusing_answer(&headers) })
    }

    fn continuing() -> Router {
        Router::new()
            .fallback(|headers: HeaderMap| async move { Self::continuing_answer(&headers) })
    }

    fn replacing() -> Router {
        Router::new().fallback(|method: Method, headers: HeaderMap| async move {
            Self::replacing_answer(&method, &headers)
        })
    }

    fn call(headers: &HeaderMap) -> &str {
        headers
            .get(InternalHeaders::BACKEND_CALL)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
    }

    fn adding_answer(method: &Method, headers: &HeaderMap) -> Response<Body> {
        match Self::call(headers) {
            BackendCallNames::MIDDLEWARE_AFTER => Self::added_headers(method),
            BackendCallNames::MIDDLEWARE_BEFORE => {
                Self::marked(StatusCode::NO_CONTENT, BackendCallNames::CONTINUE, "")
            }
            _ => Self::api_answer(),
        }
    }

    fn refusing_answer(headers: &HeaderMap) -> Response<Body> {
        match Self::call(headers) {
            BackendCallNames::MIDDLEWARE_BEFORE => Self::refused(),
            BackendCallNames::MIDDLEWARE_AFTER => {
                Self::marked(StatusCode::NO_CONTENT, BackendCallNames::CONTINUE, "")
            }
            _ => Self::api_answer(),
        }
    }

    fn continuing_answer(headers: &HeaderMap) -> Response<Body> {
        match Self::call(headers) {
            BackendCallNames::MIDDLEWARE_BEFORE | BackendCallNames::MIDDLEWARE_AFTER => {
                Self::marked(StatusCode::NO_CONTENT, BackendCallNames::CONTINUE, "")
            }
            _ => Self::api_answer(),
        }
    }

    fn replacing_answer(method: &Method, headers: &HeaderMap) -> Response<Body> {
        match Self::call(headers) {
            BackendCallNames::MIDDLEWARE_AFTER => Self::replaced(method),
            BackendCallNames::MIDDLEWARE_BEFORE => {
                Self::marked(StatusCode::NO_CONTENT, BackendCallNames::CONTINUE, "")
            }
            _ => Self::api_answer(),
        }
    }

    fn marked(status: StatusCode, call: &'static str, body: &'static str) -> Response<Body> {
        Response::builder()
            .status(status)
            .header(InternalHeaders::BACKEND_CALL, call)
            .body(Body::from(body))
            .expect("answer")
    }

    fn added_headers(method: &Method) -> Response<Body> {
        let list = format!(r#"[["x-after","after-{method}"],["vary","Origin"]]"#);
        Response::builder()
            .status(StatusCode::NO_CONTENT)
            .header(InternalHeaders::BACKEND_CALL, BackendCallNames::ADD_HEADERS)
            .header(InternalHeaders::HEADER_LIST, list)
            .body(Body::empty())
            .expect("answer")
    }

    fn refused() -> Response<Body> {
        Response::builder()
            .status(StatusCode::UNAUTHORIZED)
            .header(InternalHeaders::BACKEND_CALL, BackendCallNames::RESPOND)
            .header(Self::REFUSED_HEADER, Self::REFUSED_VALUE)
            .body(Body::from(Self::REFUSED))
            .expect("answer")
    }

    fn replaced(method: &Method) -> Response<Body> {
        Response::builder()
            .status(StatusCode::NON_AUTHORITATIVE_INFORMATION)
            .header(InternalHeaders::BACKEND_CALL, BackendCallNames::REPLACE)
            .header(Self::REPLACED_HEADER, method.as_str())
            .body(Body::from(Self::REPLACED))
            .expect("answer")
    }

    fn api_answer() -> Response<Body> {
        Response::builder()
            .header(InternalHeaders::HEADER_LIST, Self::LEAKED_LIST)
            .body(Body::from(Self::API_ANSWER))
            .expect("answer")
    }
}

struct MiddlewareSite;

impl MiddlewareSite {
    const ITEMS_PAGE: &'static str = "client/pages/items/tac.html";
    const ITEMS_PATH: &'static str = "/items/";
    const ITEMS_CONTROLLER_PATH: &'static str = "server/controllers/ItemsController.js";
    const ITEMS_CONTROLLER: &'static str = "@RequestRoute(\"/items\")\n@Public\nclass ItemsController {\n  @GetRoute\n  getItems() { return [1, 2] }\n\n  @PostRoute\n  postItems() { return { saved: true } }\n}\n";
    const MIDDLEWARE_PATH: &'static str = "middleware.js";
    const MIDDLEWARE: &'static str = "export class Middleware {\n  static before(request) {\n    return new Response(null, { status: 204 })\n  }\n\n  static after(request) {\n    return new Response(null, { status: 204, headers: { 'x-after': `after-${request.method}` } })\n  }\n}\n";
    const NAVIGATE: &'static str = "Sec-Fetch-Mode: navigate\r\nAccept: text/html\r\n";
    const API: &'static str = "Sec-Fetch-Mode: cors\r\nAccept: application/json\r\n";
    const HOST: &'static str = "localhost";
    const HOME: &'static str = "/";
    const AFTER_HEADER: &'static str = "x-after";
    const AFTER_GET: &'static str = "after-GET";
    const PAGE_TEXT: &'static str = "Ready";
    const PYTHON_MIDDLEWARE: [(&'static str, &'static str); 2] = [
        (
            "server/models/Badge.py",
            "from dataclasses import dataclass\n\n\n@dataclass\nclass Badge:\n    name: str\n    level: int\n",
        ),
        (
            "middleware.py",
            "from models import Badge\n\n\nclass Middleware:\n    @staticmethod\n    def after(request):\n        badge = Badge('gold', 3)\n        return (204, {'x-badge': f'{badge.name}-{badge.level}'}, '')\n",
        ),
    ];
    const PHP_MIDDLEWARE: [(&'static str, &'static str); 2] = [
        (
            "server/models/Badge.php",
            "<?php\nclass Badge\n{\n    public function __construct(public string $name, public int $level) {}\n}\n",
        ),
        (
            "middleware.php",
            "<?php\nuse Models\\Badge;\n\nclass Middleware {\n    public static function after(): void {\n        $badge = new Badge('silver', 2);\n        header('x-badge: ' . $badge->name . '-' . $badge->level);\n    }\n}\n",
        ),
    ];
    const HEAD_PAGE: &'static str = "HEAD / HTTP/1.1\r\nHost: localhost\r\nSec-Fetch-Mode: navigate\r\nAccept: text/html\r\nConnection: close\r\n\r\n";
    const VARY: &'static str = "vary:";
    const ORIGIN_VARY: [&'static str; 1] = ["vary: origin"];
    const SHARED_PAGE_VARY: [&'static str; 2] =
        ["vary: accept-encoding", "vary: sec-fetch-mode, accept"];
    const HEADER_LIST: &'static str = "x-tachyon-header-list";
    const LEAKED: &'static str = "x-leaked";
    const BACKEND_CALL: &'static str = "x-tachyon-backend-call";
    const SHARED_PATH_SEEN: &'static str = "x-tachyon-shared-path: 1\n";

    fn create(middleware: bool) -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        RecordingBackend::write_page(root.path());
        TestSite::write(root.path(), Self::ITEMS_PAGE, RecordingBackend::PAGE);
        TestSite::write(
            root.path(),
            Self::ITEMS_CONTROLLER_PATH,
            Self::ITEMS_CONTROLLER,
        );
        Self::write_middleware(root.path(), middleware);
        root
    }

    fn create_with(files: &[(&str, &str)]) -> tempfile::TempDir {
        let root = Self::create(false);
        for (relative, contents) in files {
            TestSite::write(root.path(), relative, contents);
        }
        root
    }

    async fn ask_page(root: &Path, backend: Router) -> String {
        let link = RecordingBackend::start(backend).await;
        Self::ask_linked(root, link, Self::HOME, Self::NAVIGATE).await
    }

    fn write_middleware(root: &Path, middleware: bool) {
        if middleware {
            TestSite::write(root, Self::MIDDLEWARE_PATH, Self::MIDDLEWARE);
        }
    }

    async fn ask_linked(root: &Path, link: BackendLink, path: &str, headers: &str) -> String {
        let (port, stop) = RecordingBackend::serve_site(root, false, link).await;
        let answer = TestSite::ask(port, path, Self::HOST, headers).await;
        let _stopped = stop.send(());
        answer
    }

    async fn ask(backend: Router, path: &str, headers: &str) -> String {
        let root = Self::create(true);
        let link = RecordingBackend::start(backend).await;
        Self::ask_linked(root.path(), link, path, headers).await
    }

    async fn head_page(backend: Router) -> String {
        let root = Self::create(true);
        let link = RecordingBackend::start(backend).await;
        let (port, stop) = RecordingBackend::serve_site(root.path(), false, link).await;
        let answer = TestSite::exchange(port, Self::HEAD_PAGE).await;
        let _stopped = stop.send(());
        answer
    }

    fn vary_lines(answer: &str) -> Vec<String> {
        let head = answer.split("\r\n\r\n").next().unwrap_or_default();
        head.lines()
            .map(str::to_ascii_lowercase)
            .filter(|line| line.starts_with(Self::VARY))
            .collect()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn middleware_that_adds_headers_runs_on_a_page() {
    let answer = MiddlewareSite::ask(
        MiddlewareBackend::adding(),
        MiddlewareSite::HOME,
        MiddlewareSite::NAVIGATE,
    )
    .await;
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert_eq!(
        TestSite::header(&answer, MiddlewareSite::AFTER_HEADER).as_deref(),
        Some(MiddlewareSite::AFTER_GET),
        "{answer}"
    );
    assert!(
        !answer
            .to_ascii_lowercase()
            .contains(MiddlewareSite::HEADER_LIST),
        "{answer}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn middleware_that_adds_headers_runs_on_a_head_request_for_a_page() {
    let answer = MiddlewareSite::head_page(MiddlewareBackend::adding()).await;
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert_eq!(
        TestSite::header(&answer, MiddlewareSite::AFTER_HEADER).as_deref(),
        Some("after-HEAD"),
        "{answer}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_api_answer_gets_no_frontend_middleware() {
    let answer = MiddlewareSite::ask(
        MiddlewareBackend::adding(),
        MiddlewareSite::ITEMS_PATH,
        MiddlewareSite::API,
    )
    .await;
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert!(answer.ends_with(MiddlewareBackend::API_ANSWER), "{answer}");
    assert_eq!(
        TestSite::header(&answer, MiddlewareSite::AFTER_HEADER),
        None,
        "{answer}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_after_middleware_vary_header_replaces_the_shared_path_vary() {
    let answer = MiddlewareSite::ask(
        MiddlewareBackend::adding(),
        MiddlewareSite::ITEMS_PATH,
        MiddlewareSite::NAVIGATE,
    )
    .await;
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert_eq!(
        MiddlewareSite::vary_lines(&answer),
        MiddlewareSite::ORIGIN_VARY,
        "{answer}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_after_middleware_that_replaces_the_answer_leaves_no_vary() {
    let answer = MiddlewareSite::ask(
        MiddlewareBackend::replacing(),
        MiddlewareSite::ITEMS_PATH,
        MiddlewareSite::NAVIGATE,
    )
    .await;
    assert_eq!(
        TestSite::status(&answer),
        MiddlewareBackend::REPLACED_STATUS,
        "{answer}"
    );
    assert!(MiddlewareSite::vary_lines(&answer).is_empty(), "{answer}");
}

#[tokio::test(flavor = "multi_thread")]
async fn middleware_that_refuses_answers_a_page_with_its_own_answer() {
    let answer = MiddlewareSite::ask(
        MiddlewareBackend::refusing(),
        MiddlewareSite::HOME,
        MiddlewareSite::NAVIGATE,
    )
    .await;
    assert_eq!(
        TestSite::status(&answer),
        MiddlewareBackend::UNAUTHORIZED,
        "{answer}"
    );
    assert_eq!(
        TestSite::header(&answer, MiddlewareBackend::REFUSED_HEADER).as_deref(),
        Some(MiddlewareBackend::REFUSED_VALUE),
        "{answer}"
    );
    assert!(answer.ends_with(MiddlewareBackend::REFUSED), "{answer}");
    assert_eq!(
        TestSite::header(&answer, MiddlewareSite::BACKEND_CALL),
        None,
        "{answer}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn middleware_that_replaces_answers_a_page_with_the_replacement() {
    let answer = MiddlewareSite::ask(
        MiddlewareBackend::replacing(),
        MiddlewareSite::HOME,
        MiddlewareSite::NAVIGATE,
    )
    .await;
    assert_eq!(
        TestSite::status(&answer),
        MiddlewareBackend::REPLACED_STATUS,
        "{answer}"
    );
    assert_eq!(
        TestSite::header(&answer, MiddlewareBackend::REPLACED_HEADER).as_deref(),
        Some("GET"),
        "{answer}"
    );
    assert!(answer.ends_with(MiddlewareBackend::REPLACED), "{answer}");
    assert_eq!(
        TestSite::header(&answer, MiddlewareSite::BACKEND_CALL),
        None,
        "{answer}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_page_keeps_its_answer_when_the_backend_does_not_answer_the_middleware_calls() {
    let root = MiddlewareSite::create(true);
    let answer = MiddlewareSite::ask_linked(
        root.path(),
        RecordingBackend::closed_link(),
        MiddlewareSite::HOME,
        MiddlewareSite::NAVIGATE,
    )
    .await;
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert_eq!(
        TestSite::header(&answer, MiddlewareSite::AFTER_HEADER),
        None,
        "{answer}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_internal_header_list_of_a_backend_answer_never_reaches_a_client() {
    let answer = MiddlewareSite::ask(
        MiddlewareBackend::adding(),
        MiddlewareSite::ITEMS_PATH,
        MiddlewareSite::API,
    )
    .await;
    let lowered = answer.to_ascii_lowercase();
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert!(!lowered.contains(MiddlewareSite::HEADER_LIST), "{answer}");
    assert!(!lowered.contains(MiddlewareSite::LEAKED), "{answer}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shared_path_page_keeps_both_vary_headers() {
    let root = MiddlewareSite::create(false);
    let link = RecordingBackend::start(RecordingBackend::echo()).await;
    let answer = MiddlewareSite::ask_linked(
        root.path(),
        link,
        MiddlewareSite::ITEMS_PATH,
        MiddlewareSite::NAVIGATE,
    )
    .await;
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert_eq!(
        MiddlewareSite::vary_lines(&answer),
        MiddlewareSite::SHARED_PAGE_VARY,
        "{answer}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shared_path_api_request_reaches_the_backend_marked_as_shared() {
    let root = MiddlewareSite::create(false);
    let link = RecordingBackend::start(RecordingBackend::echo()).await;
    let answer = MiddlewareSite::ask_linked(
        root.path(),
        link,
        MiddlewareSite::ITEMS_PATH,
        MiddlewareSite::API,
    )
    .await;
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert!(
        answer.contains(MiddlewareSite::SHARED_PATH_SEEN),
        "{answer}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_page_that_middleware_lets_through_keeps_its_text() {
    let answer = MiddlewareSite::ask(
        MiddlewareBackend::continuing(),
        MiddlewareSite::HOME,
        MiddlewareSite::NAVIGATE,
    )
    .await;
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert!(answer.contains(MiddlewareSite::PAGE_TEXT), "{answer}");
    assert_eq!(
        TestSite::header(&answer, MiddlewareSite::AFTER_HEADER),
        None,
        "{answer}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn middleware_that_adds_headers_keeps_the_page_text() {
    let answer = MiddlewareSite::ask(
        MiddlewareBackend::adding(),
        MiddlewareSite::HOME,
        MiddlewareSite::NAVIGATE,
    )
    .await;
    assert_eq!(
        TestSite::header(&answer, MiddlewareSite::AFTER_HEADER).as_deref(),
        Some(MiddlewareSite::AFTER_GET),
        "{answer}"
    );
    assert!(answer.contains(MiddlewareSite::PAGE_TEXT), "{answer}");
}

async fn assert_a_middleware_file_adjusts_the_page(files: &[(&str, &str)]) {
    let root = MiddlewareSite::create_with(files);
    let answer = MiddlewareSite::ask_page(root.path(), MiddlewareBackend::adding()).await;
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert_eq!(
        TestSite::header(&answer, MiddlewareSite::AFTER_HEADER).as_deref(),
        Some(MiddlewareSite::AFTER_GET),
        "{answer}"
    );
    assert!(answer.contains(MiddlewareSite::PAGE_TEXT), "{answer}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_python_middleware_adjusts_a_page_and_keeps_its_text() {
    assert_a_middleware_file_adjusts_the_page(&MiddlewareSite::PYTHON_MIDDLEWARE).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_php_middleware_adjusts_a_page_and_keeps_its_text() {
    assert_a_middleware_file_adjusts_the_page(&MiddlewareSite::PHP_MIDDLEWARE).await;
}
