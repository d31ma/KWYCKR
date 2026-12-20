#![allow(clippy::expect_used)]

use super::BackendLink;
use super::recording_backend::RecordingBackend;
use super::test_site::TestSite;
use axum::Router;
use axum::body::{Body, Bytes};
use axum::http::header::{
    ACCEPT_RANGES, CONTENT_LENGTH, CONTENT_RANGE, ETAG, IF_RANGE, LAST_MODIFIED, RANGE,
};
use axum::http::{HeaderMap, Response, StatusCode};
use axum::routing::{get, put};
use futures_util::StreamExt;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tempfile::TempDir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;

struct Pattern;

impl Pattern {
    const MEBIBYTE: u64 = 1024 * 1024;
    const LENGTH: u64 = 256 * Self::MEBIBYTE;
    const PERIOD: u64 = 65_521;
    const CHUNK: u64 = 65_536;

    fn bytes() -> Bytes {
        (0..Self::PERIOD + Self::CHUNK)
            .map(|index| index % Self::PERIOD)
            .map(|index| (index * 31 + index / 256).to_le_bytes()[0])
            .collect()
    }

    fn chunk(pattern: &Bytes, offset: u64) -> Bytes {
        let length = Self::CHUNK.min(Self::LENGTH - offset);
        Self::part(pattern, offset, length)
    }

    fn part(pattern: &Bytes, offset: u64, length: u64) -> Bytes {
        let start = offset % Self::PERIOD;
        pattern.slice(Self::index(start)..Self::index(start + length))
    }

    fn index(value: u64) -> usize {
        usize::try_from(value).expect("index")
    }
}

struct MemoryGrowth {
    start: u64,
    highest: u64,
}

impl MemoryGrowth {
    const LIMIT: u64 = 32 * Pattern::MEBIBYTE;
    const KIBIBYTE: u64 = 1024;

    fn from_now() -> Self {
        let start = Self::resident();
        Self {
            start,
            highest: start,
        }
    }

    fn sample(&mut self) {
        self.highest = self.highest.max(Self::resident());
    }

    fn grown(&self) -> u64 {
        self.highest - self.start
    }

    #[cfg(unix)]
    fn command() -> Command {
        let mut command = Command::new("ps");
        command.args(["-o", "rss=", "-p", &std::process::id().to_string()]);
        command
    }

    #[cfg(windows)]
    fn command() -> Command {
        let mut command = Command::new("powershell");
        let script = format!(
            "(Get-Process -Id {}).WorkingSet64 / 1024",
            std::process::id()
        );
        command.args(["-NoProfile", "-Command", &script]);
        command
    }

    fn resident() -> u64 {
        let output = Self::command().output().expect("memory command");
        let text = String::from_utf8(output.stdout).expect("memory text");
        let kibibytes: u64 = text.trim().parse().expect("memory number");
        kibibytes * Self::KIBIBYTE
    }
}

struct Arrival {
    pattern: Bytes,
    memory: MemoryGrowth,
    received: u64,
    unchanged: bool,
}

impl Arrival {
    const SAMPLE_EVERY: u64 = 16 * Pattern::MEBIBYTE;

    fn starting_now() -> Self {
        Self {
            pattern: Pattern::bytes(),
            memory: MemoryGrowth::from_now(),
            received: 0,
            unchanged: true,
        }
    }

    fn take(&mut self, bytes: &[u8]) {
        for part in bytes.chunks(Pattern::index(Pattern::CHUNK)) {
            self.take_part(part);
        }
    }

    fn take_part(&mut self, part: &[u8]) {
        let length = u64::try_from(part.len()).expect("length");
        self.unchanged &= Pattern::part(&self.pattern, self.received, length) == part;
        let before = self.received / Self::SAMPLE_EVERY;
        self.received += length;
        if self.received / Self::SAMPLE_EVERY > before {
            self.memory.sample();
        }
    }

    fn report(&self, waiting: u64) -> String {
        format!(
            "received={} unchanged={} waiting={waiting} grown={}",
            self.received,
            self.unchanged,
            self.memory.grown()
        )
    }
}

#[derive(Clone, Default)]
struct Meter {
    moved: Arc<AtomicU64>,
}

impl Meter {
    const QUIET: Duration = Duration::from_secs(1);

    fn add(&self, length: u64) {
        self.moved.fetch_add(length, Ordering::SeqCst);
    }

    fn total(&self) -> u64 {
        self.moved.load(Ordering::SeqCst)
    }

    async fn stopped(&self) -> u64 {
        let mut seen = 0;
        loop {
            tokio::time::sleep(Self::QUIET).await;
            let total = self.total();
            if total > 0 && total == seen {
                return total;
            }
            seen = total;
        }
    }
}

struct Backend;

impl Backend {
    const FILE_BYTES: &'static str = "part";
    const REFUSAL: &'static str = "The body is too large.\n";
    const FILE_LENGTH: u64 = 5 * 1024 * Pattern::MEBIBYTE;
    const ENTITY: &'static str = "\"v1-5g\"";
    const CHANGED: &'static str = "Sat, 19 Dec 2026 10:00:00 GMT";
    const ASKED_RANGE: &'static str = "bytes=100-103";
    const SENT_RANGE: &'static str = "bytes 100-103/5368709120";

    fn receiving(sent: Meter) -> Router {
        Router::new().route(
            Site::PATH,
            get(|| async { "ready" }).put(move |body: Body| Self::receive(sent, body)),
        )
    }

    async fn receive(sent: Meter, body: Body) -> String {
        let mut arrival = Arrival::starting_now();
        let waiting = sent.stopped().await;
        arrival.memory.sample();
        let mut chunks = body.into_data_stream();
        while let Some(chunk) = chunks.next().await {
            arrival.take(&chunk.expect("body chunk"));
        }
        arrival.report(waiting)
    }

    fn sending(sent: Meter) -> Router {
        Router::new().route(Site::PATH, get(|| async { Self::large_answer(sent) }))
    }

    fn large_answer(sent: Meter) -> Response<Body> {
        let pattern = Pattern::bytes();
        let chunks = (0..Pattern::LENGTH.div_ceil(Pattern::CHUNK)).map(move |index| {
            let chunk = Pattern::chunk(&pattern, index * Pattern::CHUNK);
            sent.add(u64::try_from(chunk.len()).expect("length"));
            Ok::<_, std::io::Error>(chunk)
        });
        Response::builder()
            .header(CONTENT_LENGTH, Pattern::LENGTH)
            .body(Body::from_stream(futures_util::stream::iter(chunks)))
            .expect("large answer")
    }

    fn file() -> Router {
        Router::new().route(
            Site::PATH,
            get(|headers: HeaderMap| async move { Self::file_part(&headers) })
                .head(|| async { Self::file_head() }),
        )
    }

    fn file_part(headers: &HeaderMap) -> Response<Body> {
        let asked = [headers.get(RANGE), headers.get(IF_RANGE)]
            .map(|value| value.and_then(|value| value.to_str().ok()));
        assert_eq!(asked, [Some(Self::ASKED_RANGE), Some(Self::ENTITY)]);
        Response::builder()
            .status(StatusCode::PARTIAL_CONTENT)
            .header(CONTENT_RANGE, Self::SENT_RANGE)
            .header(ETAG, Self::ENTITY)
            .header(LAST_MODIFIED, Self::CHANGED)
            .header(ACCEPT_RANGES, "bytes")
            .body(Body::from(Self::FILE_BYTES))
            .expect("file part")
    }

    fn file_head() -> Response<Body> {
        Response::builder()
            .header(CONTENT_LENGTH, Self::FILE_LENGTH)
            .header(ETAG, Self::ENTITY)
            .body(Body::empty())
            .expect("file head")
    }

    fn refusing() -> Router {
        Router::new().route(
            Site::PATH,
            put(|| async { (StatusCode::PAYLOAD_TOO_LARGE, Self::REFUSAL) }),
        )
    }
}

struct SilentBackend;

impl SilentBackend {
    async fn start() -> BackendLink {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let port = listener.local_addr().expect("address").port();
        tokio::spawn(Self::close_after_every_head(listener));
        BackendLink {
            port,
            secret: String::from(RecordingBackend::SECRET),
        }
    }

    async fn close_after_every_head(listener: TcpListener) {
        while let Ok((mut stream, _address)) = listener.accept().await {
            let _head = Download::read_head(&mut stream).await;
        }
    }
}

struct Site {
    port: u16,
    backend_port: u16,
    _stop: oneshot::Sender<()>,
    _root: TempDir,
}

impl Site {
    const PATH: &'static str = "/files";
    const CONTROLLER_PATH: &'static str = "server/controllers/FilesController.js";
    const CONTROLLER: &'static str = "@RequestRoute('/files')\n@Public\nclass FilesController {\n  @GetRoute\n  getFile(request) {\n    return []\n  }\n  @PutRoute\n  putFile(request) {\n    return []\n  }\n}\n";

    async fn before(backend: Router) -> Self {
        Self::linked(RecordingBackend::start(backend).await).await
    }

    async fn linked(link: BackendLink) -> Self {
        let root = tempfile::tempdir().expect("project");
        RecordingBackend::write_page(root.path());
        TestSite::write(root.path(), Self::CONTROLLER_PATH, Self::CONTROLLER);
        let backend_port = link.port;
        let (port, stop) = RecordingBackend::serve_site(root.path(), false, link).await;
        Self {
            port,
            backend_port,
            _stop: stop,
            _root: root,
        }
    }

    fn head(method: &str, headers: &str) -> String {
        format!(
            "{method} {} HTTP/1.1\r\nHost: localhost\r\nAccept: */*\r\nSec-Fetch-Mode: cors\r\n\
             {headers}Connection: close\r\n\r\n",
            Self::PATH
        )
    }

    async fn ask(&self, method: &str, headers: &str) -> String {
        TestSite::exchange(self.port, &Self::head(method, headers)).await
    }
}

struct Upload;

impl Upload {
    const LIMIT: Duration = Duration::from_mins(4);
    const ATTEMPTS: usize = 300;
    const RESET_ARRIVAL: Duration = Duration::from_millis(100);

    async fn statuses(port: u16) -> Vec<String> {
        let mut statuses = Vec::new();
        for _ in 0..Self::ATTEMPTS {
            let answer = Self::answer(port, Meter::default()).await;
            statuses.push(TestSite::status(&answer).to_owned());
        }
        statuses
    }

    async fn answer(port: u16, sent: Meter) -> String {
        let stream = TcpStream::connect(("127.0.0.1", port))
            .await
            .expect("connect");
        let (mut reader, mut writer) = stream.into_split();
        let head = Site::head("PUT", &format!("Content-Length: {}\r\n", Pattern::LENGTH));
        writer.write_all(head.as_bytes()).await.expect("head");
        let writing = tokio::spawn(async move {
            let _written = Self::write_body(&mut writer, &sent).await;
            writer
        });
        let mut answer = Vec::new();
        let _ended = tokio::time::timeout(Self::LIMIT, reader.read_to_end(&mut answer))
            .await
            .expect("answer within the limit");
        writing.abort();
        String::from_utf8_lossy(&answer).into_owned()
    }

    async fn after_the_answer(port: u16) -> std::io::Result<()> {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).await?;
        let head = Site::head("PUT", &format!("Content-Length: {}\r\n", Pattern::LENGTH));
        stream.write_all(head.as_bytes()).await?;
        stream.read_to_end(&mut Vec::new()).await?;
        stream.write_all(&Pattern::bytes()).await?;
        tokio::time::sleep(Self::RESET_ARRIVAL).await;
        stream.write_all(&Pattern::bytes()).await
    }

    async fn write_body(
        writer: &mut tokio::net::tcp::OwnedWriteHalf,
        sent: &Meter,
    ) -> std::io::Result<()> {
        let pattern = Pattern::bytes();
        while sent.total() < Pattern::LENGTH {
            let chunk = Pattern::chunk(&pattern, sent.total());
            let written = writer.write(&chunk).await?;
            sent.add(u64::try_from(written).expect("length"));
        }
        Ok(())
    }
}

struct Download;

impl Download {
    async fn report(port: u16, sent: Meter) -> (String, String) {
        let mut stream = TcpStream::connect(("127.0.0.1", port))
            .await
            .expect("connect");
        let mut arrival = Arrival::starting_now();
        stream
            .write_all(Site::head("GET", "").as_bytes())
            .await
            .expect("head");
        let waiting = sent.stopped().await;
        arrival.memory.sample();
        let head = Self::read_head(&mut stream).await;
        let mut buffer = vec![0_u8; Pattern::index(Pattern::CHUNK)];
        loop {
            let read = stream.read(&mut buffer).await.expect("read");
            if read == 0 {
                return (head, arrival.report(waiting));
            }
            arrival.take(&buffer[..read]);
        }
    }

    async fn read_head(stream: &mut TcpStream) -> String {
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            head.push(stream.read_u8().await.expect("head byte"));
        }
        String::from_utf8_lossy(&head).into_owned()
    }
}

struct Report;

impl Report {
    fn number(report: &str, name: &str) -> u64 {
        report
            .split_whitespace()
            .find_map(|field| field.strip_prefix(name)?.strip_prefix('='))
            .and_then(|value| value.parse().ok())
            .expect("number in the report")
    }

    fn assert_streamed(report: &str) {
        println!("{report}");
        assert_eq!(
            Self::number(report, "received"),
            Pattern::LENGTH,
            "{report}"
        );
        assert!(report.contains("unchanged=true"), "{report}");
        assert!(
            Self::number(report, "waiting") < MemoryGrowth::LIMIT,
            "{report}"
        );
        assert!(
            Self::number(report, "grown") < MemoryGrowth::LIMIT,
            "{report}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_256_mib_request_body_arrives_whole_and_is_not_held_in_memory() {
    let sent = Meter::default();
    let site = Site::before(Backend::receiving(sent.clone())).await;
    let ready = site.ask("GET", "").await;
    assert!(ready.ends_with("ready"), "{ready}");
    let answer = Upload::answer(site.port, sent).await;
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    Report::assert_streamed(&answer);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_256_mib_answer_arrives_whole_and_is_not_held_in_memory() {
    let sent = Meter::default();
    let site = Site::before(Backend::sending(sent.clone())).await;
    let (head, report) = Download::report(site.port, sent).await;
    assert_eq!(TestSite::status(&head), RecordingBackend::OK, "{head}");
    assert_eq!(
        TestSite::header(&head, CONTENT_LENGTH.as_str()),
        Some(Pattern::LENGTH.to_string()),
        "{head}"
    );
    Report::assert_streamed(&report);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_byte_range_and_its_206_answer_pass_unchanged() {
    let site = Site::before(Backend::file()).await;
    let asked = format!(
        "Range: {}\r\nIf-Range: {}\r\n",
        Backend::ASKED_RANGE,
        Backend::ENTITY
    );
    let answer = site.ask("GET", &asked).await;
    let header = |name: axum::http::HeaderName| TestSite::header(&answer, name.as_str());
    assert_eq!(TestSite::status(&answer), "206", "{answer}");
    assert_eq!(header(CONTENT_RANGE).as_deref(), Some(Backend::SENT_RANGE));
    assert_eq!(header(ETAG).as_deref(), Some(Backend::ENTITY));
    assert_eq!(header(LAST_MODIFIED).as_deref(), Some(Backend::CHANGED));
    assert_eq!(header(ACCEPT_RANGES).as_deref(), Some("bytes"));
    assert_eq!(header(CONTENT_LENGTH).as_deref(), Some("4"));
    assert!(answer.ends_with("\r\n\r\npart"), "{answer}");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_answer_to_head_keeps_the_content_length_of_the_file() {
    let site = Site::before(Backend::file()).await;
    let answer = site.ask("HEAD", "").await;
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert_eq!(
        TestSite::header(&answer, CONTENT_LENGTH.as_str()),
        Some(Backend::FILE_LENGTH.to_string()),
        "{answer}"
    );
    assert!(answer.ends_with("\r\n\r\n"), "{answer}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_413_sent_before_the_body_is_read_reaches_the_client() {
    let site = Site::before(Backend::refusing()).await;
    let statuses = Upload::statuses(site.port).await;
    assert_eq!(statuses, ["413"; Upload::ATTEMPTS]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_client_that_still_sends_after_the_answer_is_not_reset() {
    let site = Site::before(Backend::refusing()).await;
    let sent = Upload::after_the_answer(site.port).await;
    assert!(sent.is_ok(), "{sent:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_client_that_expects_100_is_told_to_continue_before_the_backend_refuses() {
    let site = Site::before(Backend::refusing()).await;
    let head = Site::head(
        "PUT",
        &format!(
            "Expect: 100-continue\r\nContent-Length: {}\r\n",
            Pattern::LENGTH
        ),
    );
    let direct = TestSite::exchange(site.backend_port, &head).await;
    let through = TestSite::exchange(site.port, &head).await;
    println!("direct: {direct}\nthrough the page server: {through}");
    assert!(direct.starts_with("HTTP/1.1 413"), "{direct}");
    assert!(
        through.starts_with("HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 413"),
        "{through}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_backend_that_closes_during_the_body_without_an_answer_still_gives_503() {
    let site = Site::linked(SilentBackend::start().await).await;
    let statuses = Upload::statuses(site.port).await;
    assert_eq!(statuses, ["503"; Upload::ATTEMPTS]);
}
