#![allow(clippy::expect_used)]

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tachyon_core::{
    BackendAbsence, BackendLink, DevServer, DevServerOptions, Failure, FrontendLinks,
    FrontendServer, PreparedDiscovery, ProjectDiscovery, ServerKind,
};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

struct ParityProject;

impl ParityProject {
    const FILES: [(&'static str, &'static str); 13] = [
        ("client/pages/tac.html", "<test-view1 />"),
        (
            "client/components/test/view1/tac.html",
            "<main>Ready</main>",
        ),
        ("client/pages/items/tac.html", "<test-view1 />"),
        ("client/pages/orders/tac.html", "<test-view1 />"),
        (
            "server/controllers/ItemsController.js",
            "@RequestRoute(\"/items\")\n@Public\nclass ItemsController {\n  @GetRoute\n  getItems() { return [1, 2] }\n\n  @PostRoute\n  postItems() { return { saved: true } }\n}\n",
        ),
        (
            "server/controllers/OrdersController.js",
            "@RequestRoute(\"/orders\")\n@Public\nclass OrdersController {\n  @PostRoute\n  postOrders() { return { ordered: true } }\n}\n",
        ),
        (
            "server/controllers/TicksController.py",
            "@request_route('/ticks')\n@public\nclass TicksController:\n    @stream_route\n    def stream(self, request):\n        yield from self._ticks()\n\n    def _ticks(self):\n        for tick in range(1, 4):\n            yield {\"tick\": tick}\n",
        ),
        (
            "server/models/ChatMessage.py",
            "from dataclasses import dataclass\n\n\n@dataclass\nclass ChatMessage:\n    text: str\n",
        ),
        (
            "server/controllers/ChatController.py",
            "from models import ChatMessage\n\n\n@socket_route(\"/chat\")\n@public\nclass ChatController:\n    @on_open\n    def on_open(self, session):\n        session.send(ChatMessage(\"welcome\"))\n\n    @on_message\n    def on_message(self, session, message: ChatMessage):\n        session.send(ChatMessage(f\"echo {message.text}\"))\n",
        ),
        (
            "server/models/OrderPlaced.py",
            "from dataclasses import dataclass\n\n\n@topic\n@public\n@dataclass\nclass OrderPlaced:\n    id: str\n",
        ),
        ("client/shared/styles/app.css", "main { color: black; }\n"),
        (
            "server/controllers/ReportController.js",
            "@RequestRoute(\"/report\")\n@Public\nclass ReportController {\n  @GetRoute\n  getReport() { return new Response('<!doctype html><html><head></head><body>report</body></html>', { headers: { 'content-type': 'text/html; charset=utf-8' } }) }\n}\n",
        ),
        (
            "server/controllers/PricesController.js",
            "@RequestRoute(\"/prices\")\n@Public\nclass PricesController {\n  @GetRoute\n  getPrices() { return [3] }\n}\n",
        ),
    ];

    fn create() -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        for (relative, text) in Self::FILES {
            let path = root.path().join(relative);
            fs::create_dir_all(path.parent().expect("parent")).expect("folders");
            fs::write(path, text).expect("file");
        }
        root
    }

    fn create_with(middleware: (&str, &str)) -> tempfile::TempDir {
        let root = Self::create();
        let (relative, text) = middleware;
        fs::write(root.path().join(relative), text).expect("middleware");
        root
    }
}

struct ParityMiddleware;

impl ParityMiddleware {
    const ADDING: (&'static str, &'static str) = (
        "middleware.js",
        "export class Middleware {\n  static before(request) {\n    return new Response(null, { status: 204, headers: { 'x-before': 'dropped' } })\n  }\n\n  static after(request) {\n    return new Response(null, { status: 204, headers: { 'x-after': `after-${request.method}`, 'x-seen-length': request.headers.get('content-length') ?? 'none', 'vary': 'Origin' } })\n  }\n}\n",
    );
    const REFUSING: (&'static str, &'static str) = (
        "middleware.js",
        "export class Middleware {\n  static before(request) {\n    return new Response('signed out', { status: 401, headers: { 'x-refused': request.headers.get('content-length') ?? 'none' } })\n  }\n}\n",
    );
    const REPLACING: (&'static str, &'static str) = (
        "middleware.js",
        "export class Middleware {\n  static after(request) {\n    return new Response('replaced', { status: 203, headers: { 'x-replaced': `${request.method}` } })\n  }\n}\n",
    );
}

struct Running {
    port: u16,
    stops: Vec<oneshot::Sender<()>>,
    tasks: Vec<JoinHandle<Result<(), tachyon_core::Failure>>>,
}

impl Running {
    const SECRET: &'static str = "page-server-parity-secret";

    fn options() -> DevServerOptions {
        DevServerOptions {
            port: 0,
            watch: false,
            ..DevServerOptions::default()
        }
    }

    fn watching() -> DevServerOptions {
        DevServerOptions {
            port: 0,
            watch: true,
            ..DevServerOptions::default()
        }
    }

    async fn split(root: &Path) -> Self {
        Self::split_with(root, &Self::options(), None).await
    }

    async fn split_with(
        root: &Path,
        options: &DevServerOptions,
        start_failure: Option<&Failure>,
    ) -> Self {
        let project = ProjectDiscovery::discover(root).expect("discover");
        let application = project
            .load_application_for_server(&yckr_source::application::ServerOverrides {
                host: Some(options.host.into()),
                port: Some(options.port),
                ..yckr_source::application::ServerOverrides::default()
            })
            .expect("application");
        let backend = DevServer::bind_backend(
            &project,
            ServerKind::Development,
            application.clone(),
            String::from(Self::SECRET),
        )
        .await
        .expect("bind the backend");
        let link = BackendLink {
            port: backend.address().port(),
            secret: String::from(Self::SECRET),
        };
        let frontend = FrontendServer::bind(
            &project,
            options,
            &application,
            FrontendLinks {
                backend: Some(link),
                discovery: Arc::new(PreparedDiscovery),
                absence: BackendAbsence::Restarting,
            },
        )
        .await
        .expect("bind the frontend");
        if let Some(failure) = start_failure {
            frontend.show_start_diagnostics(failure);
        }
        let port = frontend.address().port();
        let (backend_stop, backend_stopped) = oneshot::channel::<()>();
        let backend_task = tokio::spawn(backend.run_until(async move {
            let _stopped = backend_stopped.await;
        }));
        let (frontend_stop, frontend_stopped) = oneshot::channel::<()>();
        let frontend_task = tokio::spawn(frontend.run_until(async move {
            let _stopped = frontend_stopped.await;
        }));
        Self {
            port,
            stops: vec![frontend_stop, backend_stop],
            tasks: vec![frontend_task, backend_task],
        }
    }

    async fn updates(&self) -> TcpStream {
        let mut socket = TcpStream::connect(("127.0.0.1", self.port))
            .await
            .expect("connect");
        let request =
            "GET /.tachyon/hot HTTP/1.1\r\nHost: localhost\r\nAccept: text/event-stream\r\n\r\n";
        socket.write_all(request.as_bytes()).await.expect("write");
        socket
    }

    async fn event_with(updates: &mut TcpStream, needle: &str) -> String {
        let mut seen = String::new();
        let deadline = tokio::time::Instant::now() + Duration::from_mins(1);
        let mut buffer = vec![0_u8; 8192];
        while !seen.contains(needle) && tokio::time::Instant::now() < deadline {
            let read = tokio::time::timeout(Duration::from_secs(2), updates.read(&mut buffer))
                .await
                .ok()
                .and_then(Result::ok)
                .unwrap_or(0);
            seen.push_str(&String::from_utf8_lossy(&buffer[..read]));
        }
        seen.split("\n\n")
            .find(|event| event.contains(needle))
            .unwrap_or_default()
            .to_owned()
    }

    async fn get_until(&self, path: &str, wanted: &str) -> String {
        let request = Answers::request(&format!("GET {path}"), "localhost", Answers::NAVIGATE, "");
        let mut answer = String::new();
        for _ in 0..120 {
            answer = self.ask(&request, 10).await;
            if answer.contains(wanted) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
        answer
    }

    async fn without_backend(mut self) -> Self {
        let backend_stop = self.stops.pop().expect("backend stop");
        let backend_task = self.tasks.pop().expect("backend task");
        let _sent = backend_stop.send(());
        backend_task.await.expect("task").expect("shutdown");
        self
    }

    async fn stop(self) {
        for stop in self.stops {
            let _sent = stop.send(());
        }
        for task in self.tasks {
            task.await.expect("task").expect("shutdown");
        }
    }

    async fn ask(&self, request: &str, seconds: u64) -> String {
        let mut socket = TcpStream::connect(("127.0.0.1", self.port))
            .await
            .expect("connect");
        socket.write_all(request.as_bytes()).await.expect("write");
        let mut answer = Vec::new();
        let _finished = tokio::time::timeout(
            Duration::from_secs(seconds),
            socket.read_to_end(&mut answer),
        )
        .await;
        String::from_utf8_lossy(&answer).into_owned()
    }

    async fn socket_head(&self) -> String {
        let mut socket = TcpStream::connect(("127.0.0.1", self.port))
            .await
            .expect("connect");
        let request = "GET /chat HTTP/1.1\r\nHost: localhost\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\
             Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n";
        socket.write_all(request.as_bytes()).await.expect("write");
        let mut answer = vec![0_u8; 4096];
        let mut read = 0;
        let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
        while !String::from_utf8_lossy(&answer[..read]).contains("welcome")
            && tokio::time::Instant::now() < deadline
        {
            let more =
                tokio::time::timeout(Duration::from_secs(2), socket.read(&mut answer[read..]))
                    .await
                    .ok()
                    .and_then(Result::ok)
                    .unwrap_or(0);
            read += more;
        }
        String::from_utf8_lossy(&answer[..read]).into_owned()
    }
}

struct Answers;

impl Answers {
    const NAVIGATE: &'static str = "Sec-Fetch-Mode: navigate\r\nAccept: text/html\r\n";
    const API: &'static str = "Sec-Fetch-Mode: cors\r\nAccept: application/json\r\n";
    const FORGED: &'static str = "X-Tachyon-Shared-Path: 1\r\nX-Tachyon-Framing-Content-Length: 99\r\n\
        X-Tachyon-Backend-Call: middleware-before\r\nX-Tachyon-Status: 500\r\nX-Tachyon-Response-X-After: forged\r\n\
        X-Tachyon-Header-List: [[\"x-forged\",\"yes\"]]\r\n";
    const DROPPED: [&'static str; 4] =
        ["date:", "x-tachyon-request-id:", "last-modified:", "etag:"];

    fn request(method_and_path: &str, host: &str, headers: &str, body: &str) -> String {
        format!(
            "{method_and_path} HTTP/1.1\r\nHost: {host}\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
    }

    fn cases() -> Vec<(&'static str, String, u64)> {
        [Self::page_cases(), Self::api_cases()].concat()
    }

    fn page_cases() -> Vec<(&'static str, String, u64)> {
        let forged_api = format!("{}{}", Self::API, Self::FORGED);
        vec![
            (
                "a client sends the internal marks on a plain api path",
                Self::request("GET /prices", "localhost", &forged_api, ""),
                30,
            ),
            (
                "head page /",
                Self::request("HEAD /", "localhost", Self::NAVIGATE, ""),
                30,
            ),
            (
                "shared /items head navigate",
                Self::request("HEAD /items", "localhost", Self::NAVIGATE, ""),
                30,
            ),
            (
                "page /",
                Self::request("GET /", "localhost", Self::NAVIGATE, ""),
                30,
            ),
            (
                "shared /items navigate",
                Self::request("GET /items", "localhost", Self::NAVIGATE, ""),
                30,
            ),
            (
                "shared /items/ navigate",
                Self::request("GET /items/", "localhost", Self::NAVIGATE, ""),
                30,
            ),
            (
                "shared /items/ api",
                Self::request("GET /items/", "localhost", Self::API, ""),
                30,
            ),
            (
                "shared /items api",
                Self::request("GET /items", "localhost", Self::API, ""),
                30,
            ),
            (
                "shared /items/ head navigate",
                Self::request("HEAD /items/", "localhost", Self::NAVIGATE, ""),
                30,
            ),
        ]
    }

    fn api_cases() -> Vec<(&'static str, String, u64)> {
        let api_post = format!("{}Content-Type: application/json\r\n", Self::API);
        let stream = "Accept: text/event-stream\r\n";
        vec![
            (
                "shared /items head api",
                Self::request("HEAD /items", "localhost", Self::API, ""),
                30,
            ),
            (
                "items with an unsupported method",
                Self::request("BREW /items", "localhost", Self::API, ""),
                30,
            ),
            (
                "api post /items",
                Self::request("POST /items", "localhost", &api_post, "{\"a\":1}"),
                30,
            ),
            (
                "delete /items is not allowed",
                Self::request("DELETE /items", "localhost", Self::API, ""),
                30,
            ),
            (
                "options /items",
                Self::request("OPTIONS /items", "localhost", Self::API, ""),
                30,
            ),
            (
                "get /orders/ api falls back to the page",
                Self::request("GET /orders/", "localhost", Self::API, ""),
                30,
            ),
            (
                "post /orders",
                Self::request("POST /orders", "localhost", &api_post, "{}"),
                30,
            ),
            (
                "missing page",
                Self::request("GET /nope", "localhost", Self::NAVIGATE, ""),
                30,
            ),
            (
                "missing api",
                Self::request("GET /nope", "localhost", Self::API, ""),
                30,
            ),
            (
                "live-reload script without watching",
                Self::request("GET /.tachyon/live-reload.js", "localhost", "", ""),
                30,
            ),
            (
                "unknown framework path",
                Self::request("GET /.tachyon/unknown", "localhost", Self::API, ""),
                30,
            ),
            (
                "foreign host",
                Self::request("GET /", "evil.example", Self::NAVIGATE, ""),
                30,
            ),
            (
                "stylesheet",
                Self::request(
                    "GET /shared/styles/app.css",
                    "localhost",
                    "Accept: text/css\r\n",
                    "",
                ),
                30,
            ),
            (
                "sse stream",
                Self::request("GET /ticks", "localhost", stream, ""),
                8,
            ),
            (
                "unknown topic",
                Self::request("GET /.tachyon/topics/nothing-here", "localhost", stream, ""),
                30,
            ),
        ]
    }

    fn middleware_cases() -> Vec<(&'static str, String, u64)> {
        let api_post = format!("{}Content-Type: application/json\r\n", Self::API);
        let forged_api = format!("{}{}", Self::API, Self::FORGED);
        let forged_page = format!("{}{}", Self::NAVIGATE, Self::FORGED);
        vec![
            (
                "page /",
                Self::request("GET /", "localhost", Self::NAVIGATE, ""),
                30,
            ),
            (
                "post to a page with a body",
                Self::request("POST /", "localhost", Self::NAVIGATE, "hello"),
                30,
            ),
            (
                "shared /items/ navigate",
                Self::request("GET /items/", "localhost", Self::NAVIGATE, ""),
                30,
            ),
            (
                "shared /items/ api",
                Self::request("GET /items/", "localhost", Self::API, ""),
                30,
            ),
            (
                "api post /items",
                Self::request("POST /items", "localhost", &api_post, "{\"a\":1}"),
                30,
            ),
            (
                "get /orders/ api falls back to the page",
                Self::request("GET /orders/", "localhost", Self::API, ""),
                30,
            ),
            (
                "options /items",
                Self::request("OPTIONS /items", "localhost", Self::API, ""),
                30,
            ),
            (
                "404 navigate",
                Self::request("GET /nope", "localhost", Self::NAVIGATE, ""),
                30,
            ),
            (
                "404 api",
                Self::request("GET /nope", "localhost", Self::API, ""),
                30,
            ),
            (
                "live-reload script",
                Self::request("GET /.tachyon/live-reload.js", "localhost", "", ""),
                30,
            ),
            (
                "unknown framework path",
                Self::request("GET /.tachyon/unknown", "localhost", Self::API, ""),
                30,
            ),
            (
                "a client sends the internal marks on a plain api path",
                Self::request("GET /prices", "localhost", &forged_api, ""),
                30,
            ),
            (
                "a client sends the internal marks on a page",
                Self::request("GET /", "localhost", &forged_page, ""),
                30,
            ),
            (
                "head page /",
                Self::request("HEAD /", "localhost", Self::NAVIGATE, ""),
                30,
            ),
            (
                "shared /items head navigate",
                Self::request("HEAD /items", "localhost", Self::NAVIGATE, ""),
                30,
            ),
            (
                "shared /items/ head navigate",
                Self::request("HEAD /items/", "localhost", Self::NAVIGATE, ""),
                30,
            ),
            (
                "head api /items",
                Self::request("HEAD /items", "localhost", Self::API, ""),
                30,
            ),
        ]
    }

    fn vary_lines(answer: &str) -> Vec<String> {
        answer
            .split("\r\n\r\n")
            .next()
            .unwrap_or_default()
            .lines()
            .filter(|line| line.to_ascii_lowercase().starts_with("vary:"))
            .map(str::to_ascii_lowercase)
            .collect()
    }

    async fn each(
        running: &Running,
        cases: Vec<(&'static str, String, u64)>,
    ) -> Vec<(&'static str, String)> {
        let mut answers = Vec::new();
        for (label, request, seconds) in cases {
            answers.push((
                label,
                Self::normalized(&running.ask(&request, seconds).await),
            ));
        }
        answers
    }

    async fn compare_with(middleware: (&str, &str), recording: &str) -> Vec<(String, String)> {
        let root = ParityProject::create_with(middleware);
        let today = Self::recorded(recording);
        let split = Running::split(root.path()).await;
        let after = Self::recorded_forms(
            Self::each(&split, Self::middleware_cases()).await,
            root.path(),
        );
        split.stop().await;
        for ((label, expected), (after_label, actual)) in today.iter().zip(&after) {
            assert_eq!(label, after_label);
            assert_eq!(actual, expected, "{label}");
        }
        assert_eq!(today.len(), after.len());
        today
    }

    fn recorded_form(text: &str, root: &Path) -> String {
        let rooted = text.replace(&root.display().to_string(), "<root>");
        Self::without_long_numbers(&Self::without_build_id(&rooted))
    }

    fn recorded_forms(answers: Vec<(&'static str, String)>, root: &Path) -> Vec<(String, String)> {
        answers
            .into_iter()
            .map(|(label, answer)| (label.to_owned(), Self::recorded_form(&answer, root)))
            .collect()
    }

    fn watch_cases() -> Vec<(&'static str, String, u64)> {
        let stream = "Accept: text/event-stream\r\n";
        vec![
            (
                "page /",
                Self::request("GET /", "localhost", Self::NAVIGATE, ""),
                30,
            ),
            (
                "shared /items/ navigate",
                Self::request("GET /items/", "localhost", Self::NAVIGATE, ""),
                30,
            ),
            (
                "shared /items/ api",
                Self::request("GET /items/", "localhost", Self::API, ""),
                30,
            ),
            (
                "404 navigate",
                Self::request("GET /nope", "localhost", Self::NAVIGATE, ""),
                30,
            ),
            (
                "handler html is not injected",
                Self::request("GET /report", "localhost", Self::NAVIGATE, ""),
                30,
            ),
            (
                "live-reload script",
                Self::request("GET /.tachyon/live-reload.js", "localhost", "", ""),
                30,
            ),
            (
                "live",
                Self::request("GET /.tachyon/live", "localhost", "", ""),
                30,
            ),
            (
                "diagnostics",
                Self::request("GET /.tachyon/diagnostics", "localhost", "", ""),
                30,
            ),
            (
                "hot",
                Self::request("GET /.tachyon/hot", "localhost", stream, ""),
                2,
            ),
            (
                "topic stream",
                Self::request("GET /.tachyon/topics/order-placed", "localhost", stream, ""),
                2,
            ),
        ]
    }

    fn recorded(name: &str) -> Vec<(String, String)> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/it/fixtures/page_server_parity")
            .join(format!("{name}.json"));
        let text =
            fs::read_to_string(&path).expect("recorded answers from the single-process server");
        let pairs: Vec<(String, String)> =
            serde_json::from_str(&text).expect("recorded answers are pairs of label and answer");
        pairs
            .into_iter()
            .map(|(label, answer)| (label, Self::without_build_id(&answer)))
            .collect()
    }

    fn without_build_id(text: &str) -> String {
        const KEY: &str = "\"build_id\":\"";
        let mut out = String::new();
        let mut rest = text;
        while let Some(start) = rest.find(KEY) {
            let value_start = start + KEY.len();
            let value_end = rest[value_start..]
                .find('"')
                .map_or(rest.len(), |end| value_start + end);
            out.push_str(&rest[..value_start]);
            out.push_str(Self::build_id_value(&rest[value_start..value_end]));
            rest = &rest[value_end..];
        }
        out.push_str(rest);
        out
    }

    fn build_id_value(value: &str) -> &str {
        let hex = value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit());
        if hex { "<build>" } else { value }
    }

    fn watch_normalized(answer: &str, root: &Path) -> String {
        let normalized = Self::normalized(answer);
        let rooted = normalized.replace(&root.display().to_string(), "<root>");
        Self::without_long_numbers(&Self::without_build_id(&rooted))
    }

    fn without_long_numbers(text: &str) -> String {
        let mut out = String::new();
        let mut digits = String::new();
        for character in text.chars() {
            if character.is_ascii_digit() {
                digits.push(character);
                continue;
            }
            out.push_str(if digits.len() >= 10 { "<n>" } else { &digits });
            digits.clear();
            out.push(character);
        }
        out.push_str(if digits.len() >= 10 { "<n>" } else { &digits });
        out
    }

    async fn each_watched(running: &Running, root: &Path) -> Vec<(&'static str, String)> {
        let mut answers = Vec::new();
        for (label, request, seconds) in Self::watch_cases() {
            let answer = running.ask(&request, seconds).await;
            answers.push((label, Self::watch_normalized(&answer, root)));
        }
        answers
    }

    async fn rebuild_story(running: &Running, root: &Path) -> Vec<(&'static str, String)> {
        let view = root.join("client/components/test/view1/tac.html");
        let mut updates = running.updates().await;
        tokio::time::sleep(Duration::from_millis(500)).await;
        fs::write(&view, "<main>Changed</main>").expect("change the view");
        let reloaded = Running::event_with(&mut updates, r#""kind":"reload""#).await;
        let page = running.get_until("/", "Changed").await;
        fs::write(&view, "<main><logic :else>orphan</logic></main>").expect("break the view");
        let broken = Running::event_with(&mut updates, r#""kind":"diagnostics""#).await;
        let shown = running.get_until("/.tachyon/diagnostics", "\"code\"").await;
        let survived = running.get_until("/", "Changed").await;
        [
            ("reload event", reloaded),
            ("rebuilt page", page),
            ("diagnostics event", broken),
            ("diagnostics shown", shown),
            ("page after a broken source", survived),
        ]
        .into_iter()
        .map(|(label, answer)| (label, Self::watch_normalized(&answer, root)))
        .collect()
    }

    fn normalized(answer: &str) -> String {
        let (head, body) = answer.split_once("\r\n\r\n").unwrap_or((answer, ""));
        let kept: Vec<&str> = head
            .split("\r\n")
            .filter(|line| {
                !Self::DROPPED
                    .iter()
                    .any(|name| line.to_ascii_lowercase().starts_with(name))
            })
            .collect();
        let chunked = head
            .to_ascii_lowercase()
            .contains("transfer-encoding: chunked");
        let body = if chunked {
            Self::dechunked(body)
        } else {
            body.to_owned()
        };
        format!("{}\r\n\r\n{body}", kept.join("\r\n"))
    }

    fn dechunked(body: &str) -> String {
        let mut rest = body.as_bytes();
        let mut joined = Vec::new();
        while let Some(line_end) = rest.windows(2).position(|pair| pair == b"\r\n") {
            let size_text = String::from_utf8_lossy(&rest[..line_end]);
            let Ok(size) = usize::from_str_radix(size_text.trim(), 16) else {
                break;
            };
            let start = line_end + 2;
            if size == 0 || rest.len() < start + size {
                rest = &rest[start.min(rest.len())..];
                break;
            }
            joined.extend_from_slice(&rest[start..start + size]);
            rest = &rest[(start + size + 2).min(rest.len())..];
        }
        joined.extend_from_slice(rest);
        String::from_utf8_lossy(&joined).into_owned()
    }

    fn head_only(answer: &str) -> String {
        Self::normalized(
            answer
                .split_once("\r\n\r\n")
                .map_or(answer, |(head, _)| head),
        )
    }

    async fn all(running: &Running) -> Vec<(&'static str, String)> {
        let mut answers = Vec::new();
        for (label, request, seconds) in Self::cases() {
            answers.push((
                label,
                Self::normalized(&running.ask(&request, seconds).await),
            ));
        }
        let topic = Self::request(
            "GET /.tachyon/topics/order-placed",
            "localhost",
            "Accept: text/event-stream\r\n",
            "",
        );
        answers.push((
            "topic stream",
            Self::head_only(&running.ask(&topic, 3).await),
        ));
        let socket = running.socket_head().await;
        answers.push(("socket", Self::socket_summary(&socket)));
        answers
    }

    fn socket_summary(answer: &str) -> String {
        let status = answer.lines().next().unwrap_or_default().to_owned();
        let welcomed = answer.contains("welcome");
        format!("{status} welcomed={welcomed}")
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_frontend_and_backend_answer_exactly_like_the_single_process_server() {
    let root = ParityProject::create();
    let today = Answers::recorded("single_all");
    let split = Running::split(root.path()).await;
    let after = Answers::recorded_forms(Answers::all(&split).await, root.path());
    split.stop().await;
    for ((label, expected), (after_label, actual)) in today.iter().zip(&after) {
        assert_eq!(label, after_label);
        assert_eq!(actual, expected, "{label}");
    }
    assert_eq!(today.len(), after.len());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shared_path_keeps_both_vary_headers_on_a_page_and_one_on_an_api_answer() {
    let root = ParityProject::create();
    let split = Running::split(root.path()).await;
    let page = split
        .ask(
            &Answers::request("GET /items/", "localhost", Answers::NAVIGATE, ""),
            30,
        )
        .await;
    let api = split
        .ask(
            &Answers::request("GET /items/", "localhost", Answers::API, ""),
            30,
        )
        .await;
    split.stop().await;
    assert_eq!(
        Answers::vary_lines(&page),
        ["vary: accept-encoding", "vary: sec-fetch-mode, accept"],
        "{page}"
    );
    assert_eq!(
        Answers::vary_lines(&api),
        ["vary: sec-fetch-mode, accept"],
        "{api}"
    );
}

struct PortInUse;

impl PortInUse {
    const RECORDED: &'static str = "Address already in use (os error 48)";
    #[cfg(target_os = "macos")]
    const CODE: i32 = 48;
    #[cfg(target_os = "linux")]
    const CODE: i32 = 98;
    #[cfg(windows)]
    const CODE: i32 = 10048;

    fn expected(recorded: &str) -> String {
        let here = std::io::Error::from_raw_os_error(Self::CODE).to_string();
        recorded.replace(Self::RECORDED, &here)
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_frontend_refuses_a_port_in_use_with_the_same_message_as_today() {
    let root = ParityProject::create();
    let taken = std::net::TcpListener::bind("127.0.0.1:0").expect("take a port");
    let port = taken.local_addr().expect("address").port();
    let options = DevServerOptions {
        port,
        watch: false,
        ..DevServerOptions::default()
    };
    let project = ProjectDiscovery::discover(root.path()).expect("discover");
    let application = project
        .load_application_for_server(&yckr_source::application::ServerOverrides {
            host: Some(options.host.into()),
            port: Some(options.port),
            ..yckr_source::application::ServerOverrides::default()
        })
        .expect("application");
    let today = Answers::recorded("port_in_use").remove(0).1;
    let link = BackendLink {
        port: 9,
        secret: String::from("unused"),
    };
    let split = FrontendServer::bind(
        &project,
        &options,
        &application,
        FrontendLinks {
            backend: Some(link),
            discovery: Arc::new(PreparedDiscovery),
            absence: BackendAbsence::Restarting,
        },
    )
    .await
    .err()
    .expect("the frontend refuses the port")
    .to_string()
    .replace(&port.to_string(), "<port>");
    let split = Answers::recorded_form(&split, root.path());
    drop(taken);
    assert!(
        split.contains("Cannot bind the development server"),
        "{split}"
    );
    assert_eq!(split, PortInUse::expected(&today));
}

#[tokio::test(flavor = "multi_thread")]
async fn middleware_that_adds_headers_runs_on_pages_and_apis_exactly_as_today() {
    let today = Answers::compare_with(ParityMiddleware::ADDING, "middleware_adding").await;
    let page = &today[0].1;
    assert!(page.contains("x-after: after-GET"), "{page}");
    let posted = &today[1].1;
    assert!(posted.contains("x-seen-length: 5"), "{posted}");
    let forged = &today[12].1;
    assert!(forged.contains("x-seen-length: 0"), "{forged}");
    for (label, answer) in &today[13..] {
        assert!(answer.contains("x-after: after-HEAD"), "{label} {answer}");
    }
    for (label, answer) in &today {
        assert!(!answer.contains("x-forged"), "{label} {answer}");
        assert!(
            !answer.contains("x-tachyon-header-list"),
            "{label} {answer}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_after_middleware_vary_header_replaces_the_shared_path_vary_as_today() {
    let today = Answers::compare_with(ParityMiddleware::ADDING, "middleware_adding").await;
    for (label, answer) in [&today[2], &today[3]] {
        assert_eq!(Answers::vary_lines(answer), ["vary: origin"], "{label}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_after_middleware_that_replaces_the_answer_leaves_no_vary_as_today() {
    let today = Answers::compare_with(ParityMiddleware::REPLACING, "middleware_replacing").await;
    for (label, answer) in [&today[2], &today[3]] {
        assert!(Answers::vary_lines(answer).is_empty(), "{label} {answer}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn middleware_that_refuses_answers_pages_and_apis_exactly_as_today() {
    let today = Answers::compare_with(ParityMiddleware::REFUSING, "middleware_refusing").await;
    let posted = &today[1].1;
    assert!(posted.starts_with("HTTP/1.1 401"), "{posted}");
    assert!(posted.contains("x-refused: 5"), "{posted}");
}

#[tokio::test(flavor = "multi_thread")]
async fn middleware_that_replaces_answers_pages_and_apis_exactly_as_today() {
    let today = Answers::compare_with(ParityMiddleware::REPLACING, "middleware_replacing").await;
    let page = &today[0].1;
    assert!(page.starts_with("HTTP/1.1 203"), "{page}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_page_keeps_its_answer_when_the_backend_does_not_answer_the_middleware_calls() {
    let page = Answers::request("GET /", "localhost", Answers::NAVIGATE, "");
    let today = Answers::recorded("page_plain").remove(0).1;
    let root = ParityProject::create_with(ParityMiddleware::ADDING);
    let split = Running::split(root.path()).await.without_backend().await;
    let after = Answers::recorded_form(
        &Answers::normalized(&split.ask(&page, 30).await),
        root.path(),
    );
    split.stop().await;
    assert_eq!(after, today);
}

#[tokio::test(flavor = "multi_thread")]
async fn watched_endpoints_and_injected_pages_answer_exactly_like_today() {
    let root = ParityProject::create();
    let today = Answers::recorded("watched");
    let split = Running::split_with(root.path(), &Running::watching(), None).await;
    let after = Answers::each_watched(&split, root.path()).await;
    split.stop().await;
    for ((label, expected), (after_label, actual)) in today.iter().zip(&after) {
        assert_eq!(label.as_str(), *after_label);
        assert_eq!(actual, expected, "{label}");
    }
    assert_eq!(today.len(), after.len());
    assert!(
        today[0].1.contains("/.tachyon/live-reload.js"),
        "{}",
        today[0].1
    );
    assert!(!today[4].1.contains("live-reload"), "{}", today[4].1);
    assert!(today[4].1.contains("report"), "{}", today[4].1);
    assert!(today[8].1.contains("text/event-stream"), "{}", today[8].1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_rebuild_and_a_broken_source_publish_the_same_updates_as_today() {
    let today = Answers::recorded("rebuild");
    let split_root = ParityProject::create();
    let split = Running::split_with(split_root.path(), &Running::watching(), None).await;
    let after = Answers::rebuild_story(&split, split_root.path()).await;
    split.stop().await;
    for ((label, expected), (after_label, actual)) in today.iter().zip(&after) {
        assert_eq!(label.as_str(), *after_label);
        assert_eq!(actual, expected, "{label}");
    }
    assert!(today[0].1.contains("event: hot"), "{}", today[0].1);
    assert!(today[1].1.contains("Changed"), "{}", today[1].1);
    assert!(today[3].1.contains("\"code\":\"KW"), "{}", today[3].1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_start_failure_and_start_diagnostics_match_today() {
    let broken = ParityProject::create();
    fs::write(
        broken.path().join("client/components/test/view1/tac.html"),
        "<main><logic :else>orphan</logic></main>",
    )
    .expect("break the view");
    let project = ProjectDiscovery::discover(broken.path()).expect("discover");
    let options = Running::options();
    let today_failure = Answers::recorded("start_failure").remove(0).1;
    let application = project
        .load_application_for_server(&yckr_source::application::ServerOverrides {
            host: Some(options.host.into()),
            port: Some(options.port),
            ..yckr_source::application::ServerOverrides::default()
        })
        .expect("application");
    let link = BackendLink {
        port: 9,
        secret: String::from("unused"),
    };
    let Err(refused) = FrontendServer::bind(
        &project,
        &options,
        &application,
        FrontendLinks {
            backend: Some(link),
            discovery: Arc::new(PreparedDiscovery),
            absence: BackendAbsence::Restarting,
        },
    )
    .await
    else {
        panic!("the frontend refuses a broken site");
    };
    assert_eq!(
        Answers::recorded_form(&refused.to_string(), broken.path()),
        today_failure
    );
    let failure = refused;
    let root = ParityProject::create();
    let diagnostics = Answers::request("GET /.tachyon/diagnostics", "localhost", "", "");
    let today = Answers::recorded("start_diagnostics").remove(0).1;
    let split = Running::split_with(root.path(), &Running::watching(), Some(&failure)).await;
    let after = Answers::watch_normalized(&split.ask(&diagnostics, 30).await, root.path());
    split.stop().await;
    assert_eq!(after, today);
    assert!(today.contains("\"code\":\"KW"), "{today}");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_internal_header_list_never_reaches_a_client() {
    let root = ParityProject::create_with(ParityMiddleware::ADDING);
    fs::write(
        root.path().join("server/controllers/LeakController.js"),
        "@RequestRoute(\"/leak\")\n@Public\nclass LeakController {\n  @GetRoute\n  getLeak() { return new Response('leak', { headers: { 'x-tachyon-header-list': '[[\"x-leaked\",\"yes\"]]' } }) }\n}\n",
    )
    .expect("leak controller");
    let split = Running::split(root.path()).await;
    let mut answers = Vec::new();
    for (path, headers) in [
        ("/leak", Answers::API),
        ("/", Answers::NAVIGATE),
        ("/items/", Answers::NAVIGATE),
        ("/items/", Answers::API),
    ] {
        let request = Answers::request(&format!("GET {path}"), "localhost", headers, "");
        answers.push(split.ask(&request, 30).await);
    }
    split.stop().await;
    assert!(answers[0].starts_with("HTTP/1.1 200"), "{}", answers[0]);
    assert!(answers[1].contains("x-after: after-GET"), "{}", answers[1]);
    for answer in &answers {
        let lowered = answer.to_ascii_lowercase();
        assert!(!lowered.contains("x-tachyon-header-list"), "{answer}");
        assert!(!lowered.contains("x-leaked"), "{answer}");
    }
}

#[test]
fn the_build_id_is_normalized_only_when_it_is_a_full_hex_digest() {
    let digest = "a".repeat(64);
    let good = format!("{{\"build_id\":\"{digest}\",\"x\":1}}");
    assert_eq!(
        Answers::without_build_id(&good),
        "{\"build_id\":\"<build>\",\"x\":1}"
    );
    let short = "{\"build_id\":\"abc\"}";
    assert_eq!(Answers::without_build_id(short), short);
    let not_hex = format!("{{\"build_id\":\"{}\"}}", "z".repeat(64));
    assert_eq!(Answers::without_build_id(&not_hex), not_hex);
    let missing = "{\"kind\":\"reload\"}";
    assert_eq!(Answers::without_build_id(missing), missing);
}

#[test]
fn a_build_id_with_a_long_run_of_digits_is_still_normalized() {
    let digest = format!("{}{}", "1234567890123", "a".repeat(51));
    let answer =
        format!("HTTP/1.1 200 OK\r\n\r\n{{\"build_id\":\"{digest}\",\"sequence\":1764000000000}}");
    let normalized = Answers::watch_normalized(&answer, Path::new("/nowhere"));
    assert!(
        normalized.ends_with("{\"build_id\":\"<build>\",\"sequence\":<n>}"),
        "{normalized}"
    );
}
