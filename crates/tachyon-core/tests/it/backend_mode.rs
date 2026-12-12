#![allow(clippy::expect_used)]

use crate::support::split_dev::SplitDev;
use std::fs;
use std::path::Path;
use std::time::Duration;
use tachyon_core::{DevServer, DevServerOptions, ProjectDiscovery, ServerKind};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

struct Project;

impl Project {
    const PAGE: (&'static str, &'static str) = ("client/pages/tac.html", "<test-view1 />");
    const VIEW: (&'static str, &'static str) = (
        "client/components/test/view1/tac.html",
        "<main>Ready</main>",
    );
    const ITEMS: (&'static str, &'static str) = (
        "server/controllers/ItemsController.js",
        "@RequestRoute(\"/items\")\n@Public\nclass ItemsController {\n  @GetRoute\n  getItems() { return [1, 2] }\n}\n",
    );
    const MIDDLEWARE: (&'static str, &'static str) = (
        "middleware.js",
        "export class Middleware {\n  static before(request) {\n    return new Response(null, { status: 204, headers: { 'x-before': `before-${request.method}` } })\n  }\n\n  static after(request) {\n    return new Response(null, { status: 204, headers: { 'x-after': `after-${request.method}` } })\n  }\n}\n",
    );
    const REFUSING_MIDDLEWARE: (&'static str, &'static str) = (
        "middleware.js",
        "export class Middleware {\n  static before(request) {\n    return new Response('signed out', { status: 401, headers: { 'x-refused': 'yes' } })\n  }\n}\n",
    );
    const SAME_NAME_MIDDLEWARE: (&'static str, &'static str) = (
        "middleware.js",
        "export class Middleware {\n  static after(request) {\n    return new Response(null, { status: 204, headers: { 'cache-control': 'private', 'x-after': 'yes' } })\n  }\n}\n",
    );
    const FAILING_MIDDLEWARE: (&'static str, &'static str) = (
        "middleware.js",
        "export class Middleware {\n  static after(request) {\n    process.exit(3)\n  }\n}\n",
    );
    const CHAT_MODEL: (&'static str, &'static str) = (
        "server/models/ChatMessage.py",
        "from dataclasses import dataclass\n\n\n@dataclass\nclass ChatMessage:\n    text: str\n",
    );
    const CHAT: (&'static str, &'static str) = (
        "server/controllers/ChatController.py",
        "from models import ChatMessage\n\n\n@socket_route(\"/chat\")\n@public\nclass ChatController:\n    @on_open\n    def on_open(self, session):\n        session.send(ChatMessage(\"welcome\"))\n\n    @on_message\n    def on_message(self, session, message: ChatMessage):\n        session.send(ChatMessage(f\"echo {message.text}\"))\n",
    );
    const TOPIC: (&'static str, &'static str) = (
        "server/models/OrderPlaced.py",
        "from dataclasses import dataclass\n\n\n@topic\n@public\n@dataclass\nclass OrderPlaced:\n    id: str\n",
    );

    fn with(files: &[(&str, &str)]) -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        for (relative, text) in files {
            let path = root.path().join(relative);
            fs::create_dir_all(path.parent().expect("parent")).expect("folders");
            fs::write(path, text).expect("file");
        }
        root
    }
}

struct Running {
    port: u16,
    stop: oneshot::Sender<()>,
    task: JoinHandle<Result<(), tachyon_core::Failure>>,
}

impl Running {
    const SECRET: &'static str = "backend-mode-test-secret";

    fn options() -> DevServerOptions {
        DevServerOptions {
            port: 0,
            watch: false,
            ..DevServerOptions::default()
        }
    }

    async fn backend(root: &Path) -> Self {
        let options = Self::options();
        let project = ProjectDiscovery::discover(root).expect("discover");
        let application = project
            .load_application_for_server(&yckr_source::application::ServerOverrides {
                host: Some(options.host.into()),
                port: Some(options.port),
                ..yckr_source::application::ServerOverrides::default()
            })
            .expect("application");
        let server = DevServer::bind_backend(
            &project,
            ServerKind::Development,
            application,
            String::from(Self::SECRET),
        )
        .await
        .expect("bind backend");
        Self::run(server)
    }

    async fn site(root: &Path) -> Self {
        let project = ProjectDiscovery::discover(root).expect("discover");
        let server = SplitDev::bind_project(&project, &Self::options())
            .await
            .expect("bind site");
        Self::run_split(server)
    }

    fn run_split(server: SplitDev) -> Self {
        let port = server.address().port();
        let (stop, stopped) = oneshot::channel();
        let task = tokio::spawn(server.run_until(async {
            let _ = stopped.await;
        }));
        Self { port, stop, task }
    }

    fn run(server: DevServer) -> Self {
        let port = server.address().port();
        let (stop, stopped) = oneshot::channel();
        let task = tokio::spawn(server.run_until(async {
            let _ = stopped.await;
        }));
        Self { port, stop, task }
    }

    async fn ask(&self, request: &str) -> String {
        let mut socket = TcpStream::connect(("127.0.0.1", self.port))
            .await
            .expect("connect");
        socket.write_all(request.as_bytes()).await.expect("write");
        let mut answer = Vec::new();
        tokio::time::timeout(Duration::from_mins(2), socket.read_to_end(&mut answer))
            .await
            .expect("answer within 2 min")
            .expect("read");
        String::from_utf8_lossy(&answer).into_owned()
    }

    async fn head(&self, request: &str) -> String {
        let mut socket = TcpStream::connect(("127.0.0.1", self.port))
            .await
            .expect("connect");
        socket.write_all(request.as_bytes()).await.expect("write");
        let mut head = Vec::new();
        let mut byte = [0_u8; 1];
        while !head.ends_with(b"\r\n\r\n") {
            tokio::time::timeout(Duration::from_mins(2), socket.read_exact(&mut byte))
                .await
                .expect("head within 2 min")
                .expect("head byte");
            head.push(byte[0]);
        }
        String::from_utf8_lossy(&head).into_owned()
    }

    async fn stop(self) {
        let _sent = self.stop.send(());
        self.task.await.expect("task").expect("shutdown");
    }

    fn request(method_and_path: &str, headers: &str) -> String {
        format!(
            "{method_and_path} HTTP/1.1\r\nHost: localhost\r\n{headers}Connection: close\r\n\r\n"
        )
    }

    fn signed(headers: &str) -> String {
        format!("x-tachyon-backend-secret: {}\r\n{headers}", Self::SECRET)
    }

    fn header_line<'a>(answer: &'a str, name: &str) -> Option<&'a str> {
        answer
            .lines()
            .find(|line| line.to_ascii_lowercase().starts_with(&format!("{name}:")))
    }

    fn body(answer: &str) -> &str {
        answer.split("\r\n\r\n").nth(1).unwrap_or_default()
    }

    fn status(answer: &str) -> &str {
        answer.lines().next().unwrap_or_default()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_backend_refuses_a_request_without_the_secret() {
    let root = Project::with(&[Project::PAGE, Project::VIEW, Project::ITEMS]);
    let backend = Running::backend(root.path()).await;
    let answer = backend
        .ask(&Running::request(
            "GET /items",
            "Accept: application/json\r\n",
        ))
        .await;
    backend.stop().await;
    assert!(answer.starts_with("HTTP/1.1 403"), "{answer}");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_api_answer_from_the_backend_matches_the_site_server() {
    let root = Project::with(&[
        Project::PAGE,
        Project::VIEW,
        Project::ITEMS,
        Project::MIDDLEWARE,
    ]);
    let api = "Accept: application/json\r\nSec-Fetch-Mode: cors\r\n";
    let site = Running::site(root.path()).await;
    let today = site.ask(&Running::request("GET /items", api)).await;
    site.stop().await;
    let backend = Running::backend(root.path()).await;
    let split = backend
        .ask(&Running::request("GET /items", &Running::signed(api)))
        .await;
    backend.stop().await;
    assert_eq!(Running::status(&split), Running::status(&today), "{split}");
    assert_eq!(Running::body(&split), Running::body(&today), "{split}");
    assert_eq!(
        Running::header_line(&split, "x-after"),
        Some("x-after: after-GET")
    );
    assert_eq!(
        Running::header_line(&split, "x-after"),
        Running::header_line(&today, "x-after")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_backend_serves_no_pages() {
    let root = Project::with(&[Project::PAGE, Project::VIEW, Project::ITEMS]);
    let backend = Running::backend(root.path()).await;
    let answer = backend
        .ask(&Running::request(
            "GET /",
            &Running::signed("Accept: text/html\r\nSec-Fetch-Mode: navigate\r\n"),
        ))
        .await;
    backend.stop().await;
    assert!(answer.starts_with("HTTP/1.1 404"), "{answer}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_middleware_before_call_says_continue_when_the_middleware_lets_the_page_through() {
    let root = Project::with(&[Project::PAGE, Project::VIEW, Project::MIDDLEWARE]);
    let backend = Running::backend(root.path()).await;
    let answer = backend
        .ask(&Running::request(
            "GET /",
            &Running::signed("x-tachyon-backend-call: middleware-before\r\n"),
        ))
        .await;
    backend.stop().await;
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    assert_eq!(
        Running::header_line(&answer, "x-tachyon-backend-call"),
        Some("x-tachyon-backend-call: continue")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_middleware_before_call_returns_the_middleware_answer_when_it_refuses() {
    let root = Project::with(&[Project::PAGE, Project::VIEW, Project::REFUSING_MIDDLEWARE]);
    let backend = Running::backend(root.path()).await;
    let answer = backend
        .ask(&Running::request(
            "GET /",
            &Running::signed("x-tachyon-backend-call: middleware-before\r\n"),
        ))
        .await;
    backend.stop().await;
    assert!(answer.starts_with("HTTP/1.1 401"), "{answer}");
    assert_eq!(
        Running::header_line(&answer, "x-refused"),
        Some("x-refused: yes")
    );
    assert_eq!(
        Running::header_line(&answer, "x-tachyon-backend-call"),
        Some("x-tachyon-backend-call: respond")
    );
    assert_eq!(Running::body(&answer), "signed out");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_middleware_after_call_lists_the_headers_that_the_site_server_adds_to_a_page() {
    let root = Project::with(&[Project::PAGE, Project::VIEW, Project::MIDDLEWARE]);
    let navigate = "Accept: text/html\r\nSec-Fetch-Mode: navigate\r\n";
    let site = Running::site(root.path()).await;
    let today = site.ask(&Running::request("GET /", navigate)).await;
    site.stop().await;
    let backend = Running::backend(root.path()).await;
    let answer = backend
        .ask(&Running::request(
            "GET /",
            &Running::signed(
                "x-tachyon-backend-call: middleware-after\r\nx-tachyon-status: 200\r\n\
                 x-tachyon-response-content-type: text/html\r\n",
            ),
        ))
        .await;
    backend.stop().await;
    assert_eq!(
        Running::header_line(&today, "x-after"),
        Some("x-after: after-GET")
    );
    assert_eq!(
        Running::header_line(&answer, "x-tachyon-backend-call"),
        Some("x-tachyon-backend-call: add-headers")
    );
    assert_eq!(
        Running::header_line(&answer, "x-tachyon-header-list"),
        Some(r#"x-tachyon-header-list: [["x-after","after-GET"]]"#)
    );
    assert_eq!(Running::body(&answer), "");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_topic_stream_and_a_socket_open_through_the_backend() {
    let root = Project::with(&[
        Project::PAGE,
        Project::VIEW,
        Project::CHAT_MODEL,
        Project::CHAT,
        Project::TOPIC,
    ]);
    let backend = Running::backend(root.path()).await;
    let topic = backend
        .head(&Running::request(
            "GET /.tachyon/topics/order-placed",
            &Running::signed("Accept: text/event-stream\r\n"),
        ))
        .await;
    let socket = backend
        .head(&format!(
            "GET /chat HTTP/1.1\r\nHost: localhost\r\n{}Upgrade: websocket\r\nConnection: Upgrade\r\n\
             Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n",
            Running::signed("")
        ))
        .await;
    backend.stop().await;
    assert!(topic.starts_with("HTTP/1.1 200"), "{topic}");
    assert!(socket.starts_with("HTTP/1.1 101"), "{socket}");
}

struct AfterCall;

impl AfterCall {
    const NAVIGATE: &'static str = "Accept: text/html\r\nSec-Fetch-Mode: navigate\r\n";
    const PAGE_ANSWER: &'static str = "x-tachyon-backend-call: middleware-after\r\nx-tachyon-status: 200\r\n\
         x-tachyon-response-content-type: text/html\r\nx-tachyon-response-cache-control: no-store\r\n";

    async fn site_page(root: &Path) -> String {
        let site = Running::site(root).await;
        let answer = site.ask(&Running::request("GET /", Self::NAVIGATE)).await;
        site.stop().await;
        answer
    }

    async fn backend_call(root: &Path, headers: &str) -> String {
        let backend = Running::backend(root).await;
        let answer = backend
            .ask(&Running::request("GET /", &Running::signed(headers)))
            .await;
        backend.stop().await;
        answer
    }

    fn lines_named<'a>(answer: &'a str, name: &str) -> Vec<&'a str> {
        answer
            .lines()
            .filter(|line| line.to_ascii_lowercase().starts_with(&format!("{name}:")))
            .collect()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_middleware_header_with_the_name_of_a_real_header_replaces_it_as_before() {
    let root = Project::with(&[Project::PAGE, Project::VIEW, Project::SAME_NAME_MIDDLEWARE]);
    let page = AfterCall::site_page(root.path()).await;
    let call = AfterCall::backend_call(root.path(), AfterCall::PAGE_ANSWER).await;
    assert_eq!(
        AfterCall::lines_named(&page, "cache-control"),
        ["cache-control: private"]
    );
    assert_eq!(AfterCall::lines_named(&page, "x-after"), ["x-after: yes"]);
    assert_eq!(
        Running::header_line(&call, "x-tachyon-header-list"),
        Some(r#"x-tachyon-header-list: [["cache-control","private"],["x-after","yes"]]"#)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failing_after_middleware_keeps_the_page_answer() {
    let plain = Project::with(&[Project::PAGE, Project::VIEW]);
    let failing = Project::with(&[Project::PAGE, Project::VIEW, Project::FAILING_MIDDLEWARE]);
    let without = AfterCall::site_page(plain.path()).await;
    let with_failure = AfterCall::site_page(failing.path()).await;
    let call = AfterCall::backend_call(failing.path(), AfterCall::PAGE_ANSWER).await;
    assert_eq!(Running::status(&with_failure), Running::status(&without));
    assert_eq!(Running::body(&with_failure), Running::body(&without));
    assert_eq!(
        AfterCall::lines_named(&with_failure, "cache-control"),
        AfterCall::lines_named(&without, "cache-control")
    );
    assert_eq!(
        Running::header_line(&call, "x-tachyon-backend-call"),
        Some("x-tachyon-backend-call: add-headers")
    );
    assert_eq!(
        Running::header_line(&call, "x-tachyon-header-list"),
        Some("x-tachyon-header-list: []")
    );
    assert_eq!(Running::body(&call), "");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unknown_backend_call_value_with_the_secret_is_an_ordinary_request() {
    let root = Project::with(&[
        Project::PAGE,
        Project::VIEW,
        Project::ITEMS,
        Project::MIDDLEWARE,
    ]);
    let backend = Running::backend(root.path()).await;
    let answer = backend
        .ask(&Running::request(
            "GET /items",
            &Running::signed(
                "Accept: application/json\r\nx-tachyon-backend-call: run-anything\r\n",
            ),
        ))
        .await;
    backend.stop().await;
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    assert_eq!(Running::body(&answer), "[1,2]");
    assert_eq!(
        Running::header_line(&answer, "x-after"),
        Some("x-after: after-GET")
    );
    assert_eq!(
        Running::header_line(&answer, "x-tachyon-backend-call"),
        None
    );
}
