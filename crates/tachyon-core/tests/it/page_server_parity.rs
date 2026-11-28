#![allow(clippy::expect_used)]

use std::fs;
use std::path::Path;
use std::time::Duration;
use tachyon_core::{BackendLink, DevServer, DevServerOptions, FrontendServer, ProjectDiscovery};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

struct ParityProject;

impl ParityProject {
    const FILES: [(&'static str, &'static str); 11] = [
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

    async fn single_process(root: &Path) -> Self {
        let project = ProjectDiscovery::discover(root).expect("discover");
        let server = DevServer::bind_project(&project, &Self::options())
            .await
            .expect("bind the single-process server");
        let port = server.address().port();
        let (stop, stopped) = oneshot::channel::<()>();
        let task = tokio::spawn(server.run_until(async move {
            let _stopped = stopped.await;
        }));
        Self {
            port,
            stops: vec![stop],
            tasks: vec![task],
        }
    }

    async fn split(root: &Path) -> Self {
        let options = Self::options();
        let project = ProjectDiscovery::discover(root).expect("discover");
        let application = project
            .load_application_for_server(Some(options.host.into()), Some(options.port))
            .expect("application");
        let backend = DevServer::bind_backend(
            &project,
            &options,
            application.clone(),
            String::from(Self::SECRET),
        )
        .await
        .expect("bind the backend");
        let link = BackendLink {
            port: backend.address().port(),
            secret: String::from(Self::SECRET),
        };
        let frontend = FrontendServer::bind(&project, &options, &application, link)
            .await
            .expect("bind the frontend");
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
        vec![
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
        format!("{}\r\n\r\n{body}", kept.join("\r\n"))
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
    let single = Running::single_process(root.path()).await;
    let today = Answers::all(&single).await;
    single.stop().await;
    let split = Running::split(root.path()).await;
    let after = Answers::all(&split).await;
    split.stop().await;
    for ((label, expected), (_, actual)) in today.iter().zip(&after) {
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
    let vary = |answer: &str| -> Vec<String> {
        answer
            .split("\r\n\r\n")
            .next()
            .unwrap_or_default()
            .lines()
            .filter(|line| line.to_ascii_lowercase().starts_with("vary:"))
            .map(str::to_ascii_lowercase)
            .collect()
    };
    assert_eq!(
        vary(&page),
        ["vary: accept-encoding", "vary: sec-fetch-mode, accept"],
        "{page}"
    );
    assert_eq!(vary(&api), ["vary: sec-fetch-mode, accept"], "{api}");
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
        .load_application_for_server(Some(options.host.into()), Some(options.port))
        .expect("application");
    let Err(refused) = DevServer::bind_project(&project, &options).await else {
        panic!("the single-process server refuses the port");
    };
    let today = refused.to_string();
    let link = BackendLink {
        port: 9,
        secret: String::from("unused"),
    };
    let split = FrontendServer::bind(&project, &options, &application, link)
        .await
        .err()
        .expect("the frontend refuses the port")
        .to_string();
    drop(taken);
    assert!(
        split.contains("Cannot bind the development server"),
        "{split}"
    );
    assert_eq!(split, today);
}
