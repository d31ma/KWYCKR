#![allow(clippy::expect_used)]

use super::recording_backend::RecordingBackend;
use super::test_site::TestSite;
use super::{BackendLink, FrontendServer};
use crate::Failure;
use crate::internal_headers::InternalHeaders;
use crate::one_test_per_case::one_test_per_case;
use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Response, StatusCode};
use std::path::Path;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::oneshot;
use yckr_serve::backend_call_names::BackendCallNames;

struct SlowBackend;

impl SlowBackend {
    const WAIT: Duration = Duration::from_millis(800);
    const FINISHED: &'static str = "finished";
    const AFTER_LIST: &'static str = r#"[["x-after","yes"]]"#;

    fn slow_answers() -> Router {
        Router::new().fallback(|| async {
            tokio::time::sleep(Self::WAIT).await;
            Self::FINISHED
        })
    }

    fn slow_before_middleware() -> Router {
        Router::new()
            .fallback(|headers: HeaderMap| async move { Self::middleware_answer(&headers).await })
    }

    async fn middleware_answer(headers: &HeaderMap) -> Response<Body> {
        let call = headers
            .get(InternalHeaders::BACKEND_CALL)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default();
        Self::answer_for(call).await
    }

    async fn answer_for(call: &str) -> Response<Body> {
        match call {
            BackendCallNames::MIDDLEWARE_BEFORE => Self::continued_late().await,
            _ => Self::added_after(),
        }
    }

    async fn continued_late() -> Response<Body> {
        tokio::time::sleep(Self::WAIT).await;
        Response::builder()
            .status(StatusCode::NO_CONTENT)
            .header(InternalHeaders::BACKEND_CALL, BackendCallNames::CONTINUE)
            .body(Body::empty())
            .expect("answer")
    }

    fn added_after() -> Response<Body> {
        Response::builder()
            .status(StatusCode::NO_CONTENT)
            .header(InternalHeaders::BACKEND_CALL, BackendCallNames::ADD_HEADERS)
            .header(InternalHeaders::HEADER_LIST, Self::AFTER_LIST)
            .body(Body::empty())
            .expect("answer")
    }
}

struct DrainSite;

impl DrainSite {
    const GRACE: Duration = Duration::from_secs(10);
    const STOP_AFTER: Duration = Duration::from_millis(300);
    const BURST: Duration = Duration::from_millis(1500);
    const ANSWER_LIMIT: Duration = Duration::from_secs(30);
    const CONTROLLER_PATH: &'static str = "server/controllers/ItemsController.js";
    const CONTROLLER: &'static str = "@RequestRoute(\"/items\")\n@Public\nclass ItemsController {\n  @GetRoute\n  getItems() { return [1, 2] }\n}\n";
    const MIDDLEWARE_PATH: &'static str = "middleware.js";
    const MIDDLEWARE: &'static str = "export class Middleware {\n  static before(request) {\n    return new Response(null, { status: 204 })\n  }\n\n  static after(request) {\n    return new Response(null, { status: 204, headers: { 'x-after': 'yes' } })\n  }\n}\n";
    const API_REQUEST: &'static str = "GET /items HTTP/1.1\r\nHost: localhost\r\nAccept: application/json\r\nSec-Fetch-Mode: cors\r\nConnection: close\r\n\r\n";
    const PAGE_REQUEST: &'static str = "GET / HTTP/1.1\r\nHost: localhost\r\nAccept: text/html\r\nSec-Fetch-Mode: navigate\r\nConnection: close\r\n\r\n";
    const NO_CONNECTION: &'static str = "no connection";
    const AFTER_HEADER: &'static str = "x-after";
    const OK: &'static str = "HTTP/1.1 200";
    const HTTP: &'static str = "HTTP/";
    const WATCH_CASES: [bool; 2] = [true, false];

    fn create() -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        RecordingBackend::write_page(root.path());
        TestSite::write(root.path(), Self::CONTROLLER_PATH, Self::CONTROLLER);
        root
    }

    fn create_with_middleware() -> tempfile::TempDir {
        let root = Self::create();
        TestSite::write(root.path(), Self::MIDDLEWARE_PATH, Self::MIDDLEWARE);
        root
    }

    async fn bind(root: &Path, watch: bool, link: BackendLink) -> FrontendServer {
        TestSite::bind_linked(root, &TestSite::options(watch), Some(link))
            .await
            .expect("frontend")
    }

    fn run(
        frontend: FrontendServer,
    ) -> (
        oneshot::Sender<()>,
        tokio::task::JoinHandle<Result<(), Failure>>,
    ) {
        let (stop, stopped) = oneshot::channel::<()>();
        let running = tokio::spawn(frontend.run_until_stopping_with_grace(
            async move {
                let _asked = stopped.await;
            },
            Self::GRACE,
            |_window| async { Ok(()) },
        ));
        (stop, running)
    }

    async fn in_flight_at_shutdown(
        root: &Path,
        watch: bool,
        backend: Router,
        request: &str,
    ) -> (String, Result<(), Failure>) {
        let link = RecordingBackend::start(backend).await;
        let frontend = Self::bind(root, watch, link).await;
        let mut client = TcpStream::connect(frontend.address())
            .await
            .expect("connect");
        client.write_all(request.as_bytes()).await.expect("request");
        let (stop, running) = Self::run(frontend);
        tokio::time::sleep(Self::STOP_AFTER).await;
        let _sent = stop.send(());
        let answer = Self::read_all(&mut client).await;
        let finished = running.await.expect("frontend task");
        (answer, finished)
    }

    async fn read_all(client: &mut TcpStream) -> String {
        let mut answer = Vec::new();
        tokio::time::timeout(Self::ANSWER_LIMIT, client.read_to_end(&mut answer))
            .await
            .expect("answer within the deadline")
            .expect("read");
        String::from_utf8_lossy(&answer).into_owned()
    }

    async fn burst_around_shutdown(watch: bool) -> Vec<String> {
        let root = Self::create();
        let link = RecordingBackend::start(RecordingBackend::echo()).await;
        let frontend = Self::bind(root.path(), watch, link).await;
        let port = frontend.address().port();
        let (stop, running) = Self::run(frontend);
        let burst = tokio::spawn(Self::burst(port));
        tokio::time::sleep(Self::STOP_AFTER).await;
        let _sent = stop.send(());
        let answers = burst.await.expect("burst");
        let _finished = running.await.expect("frontend task");
        answers
    }

    async fn burst(port: u16) -> Vec<String> {
        let deadline = Instant::now() + Self::BURST;
        let mut answers = Vec::new();
        while Instant::now() < deadline {
            answers.push(Self::first_line(port).await);
        }
        answers
    }

    async fn first_line(port: u16) -> String {
        let Ok(mut stream) = TcpStream::connect(("127.0.0.1", port)).await else {
            return String::from(Self::NO_CONNECTION);
        };
        let _written = stream.write_all(Self::API_REQUEST.as_bytes()).await;
        let mut answer = Vec::new();
        let _read = tokio::time::timeout(Self::ANSWER_LIMIT, stream.read_to_end(&mut answer)).await;
        let answer = String::from_utf8_lossy(&answer).into_owned();
        answer
            .lines()
            .next()
            .unwrap_or(Self::NO_CONNECTION)
            .to_owned()
    }

    fn full_answers(answers: &[String]) -> usize {
        answers
            .iter()
            .filter(|line| line.starts_with(Self::OK))
            .count()
    }

    fn other_answers(answers: &[String]) -> Vec<&String> {
        answers
            .iter()
            .filter(|line| line.starts_with(Self::HTTP))
            .filter(|line| !line.starts_with(Self::OK))
            .collect()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_forwarded_request_in_flight_at_shutdown_gets_its_full_answer() {
    let root = DrainSite::create();
    let (answer, finished) = DrainSite::in_flight_at_shutdown(
        root.path(),
        false,
        SlowBackend::slow_answers(),
        DrainSite::API_REQUEST,
    )
    .await;
    assert!(answer.starts_with(DrainSite::OK), "{answer}");
    assert!(answer.ends_with(SlowBackend::FINISHED), "{answer}");
    assert!(finished.is_ok(), "{finished:?}");
}

async fn assert_page_keeps_its_after_header(watch: bool) {
    let root = DrainSite::create_with_middleware();
    let (answer, finished) = DrainSite::in_flight_at_shutdown(
        root.path(),
        watch,
        SlowBackend::slow_before_middleware(),
        DrainSite::PAGE_REQUEST,
    )
    .await;
    assert!(answer.starts_with(DrainSite::OK), "{answer}");
    assert_eq!(
        TestSite::header(&answer, DrainSite::AFTER_HEADER).as_deref(),
        Some("yes"),
        "{answer}"
    );
    assert!(finished.is_ok(), "{finished:?}");
}

async fn assert_burst_never_gets_a_bad_gateway(watch: bool) {
    let answers = DrainSite::burst_around_shutdown(watch).await;
    assert_ne!(DrainSite::full_answers(&answers), 0, "{answers:?}");
    assert!(DrainSite::other_answers(&answers).is_empty(), "{answers:?}");
}

one_test_per_case!(
    a_page_in_flight_at_shutdown_keeps_its_after_middleware_header,
    async assert_page_keeps_its_after_header,
    all DrainSite::WATCH_CASES,
    [
        while_watching => DrainSite::WATCH_CASES[0],
        without_watching => DrainSite::WATCH_CASES[1],
    ]
);

one_test_per_case!(
    requests_sent_around_shutdown_get_a_full_answer_or_no_connection_never_a_502,
    async assert_burst_never_gets_a_bad_gateway,
    all DrainSite::WATCH_CASES,
    [
        while_watching => DrainSite::WATCH_CASES[0],
        without_watching => DrainSite::WATCH_CASES[1],
    ]
);
