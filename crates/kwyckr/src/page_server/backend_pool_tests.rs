#![allow(clippy::expect_used)]

use super::backend_absence::BackendAbsence;
use super::backend_forwarder::BackendForwarder;
use super::backend_pool::BackendPool;
use super::backend_target::BackendTarget;
use crate::backend_secret::BackendSecret;
use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::ws::{WebSocket, WebSocketUpgrade};
use axum::http::{HeaderMap, Request};
use axum::response::Response;
use axum::routing::{get, post};
use axum::serve::ListenerExt as _;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;

struct CountedBackend {
    address: SocketAddr,
    accepted: Arc<AtomicUsize>,
}

impl CountedBackend {
    async fn start() -> Self {
        let app = Router::new()
            .route("/seen", get(|| async { "seen" }))
            .route(
                "/wire",
                get(|headers: HeaderMap| async move { Self::wire(&headers) }),
            )
            .route("/echo", post(|body: Bytes| async move { body }))
            .route("/events", get(|| async { Self::events() }))
            .route(
                "/ws",
                get(|upgrade: WebSocketUpgrade| async move { Self::socket(upgrade) }),
            );
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let address = listener.local_addr().expect("address");
        let accepted = Arc::new(AtomicUsize::new(0));
        let tally = Arc::clone(&accepted);
        let counted = listener.tap_io(move |_| {
            tally.fetch_add(1, Ordering::SeqCst);
        });
        tokio::spawn(async move { axum::serve(counted, app).await });
        Self { address, accepted }
    }

    fn accepted(&self) -> usize {
        self.accepted.load(Ordering::SeqCst)
    }

    fn wire(headers: &HeaderMap) -> String {
        let named = |name: &str| {
            headers
                .get(name)
                .and_then(|value| value.to_str().ok())
                .unwrap_or("none")
                .to_owned()
        };
        format!(
            "connection={} hidden={}",
            named("connection"),
            named("x-tachyon-framing-connection")
        )
    }

    fn events() -> Response {
        Response::builder()
            .header("content-type", "text/event-stream")
            .body(Body::from("data: one\n\n"))
            .expect("event answer")
    }

    fn socket(upgrade: WebSocketUpgrade) -> Response {
        upgrade.on_upgrade(|_socket: WebSocket| async {})
    }
}

struct RawBackend;

impl RawBackend {
    const ANSWER: &'static [u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok";

    async fn closing_after_first_answer() -> (SocketAddr, Arc<AtomicUsize>, Arc<AtomicUsize>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let address = listener.local_addr().expect("address");
        let accepted = Arc::new(AtomicUsize::new(0));
        let requests = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&accepted);
        let read = Arc::clone(&requests);
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                counter.fetch_add(1, Ordering::SeqCst);
                tokio::spawn(Self::answer_once_then_drop_the_next(
                    stream,
                    Arc::clone(&read),
                ));
            }
        });
        (address, accepted, requests)
    }

    async fn answer_once_then_drop_the_next(mut stream: TcpStream, requests: Arc<AtomicUsize>) {
        if Self::read_request(&mut stream).await {
            requests.fetch_add(1, Ordering::SeqCst);
        }
        let _written = stream.write_all(Self::ANSWER).await;
        if Self::read_request(&mut stream).await {
            requests.fetch_add(1, Ordering::SeqCst);
        }
    }

    async fn never_answering() -> (SocketAddr, Arc<AtomicUsize>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let address = listener.local_addr().expect("address");
        let accepted = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&accepted);
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                counter.fetch_add(1, Ordering::SeqCst);
                let _read = Self::read_request(&mut stream).await;
            }
        });
        (address, accepted)
    }

    async fn reporting_close() -> (SocketAddr, mpsc::UnboundedReceiver<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let address = listener.local_addr().expect("address");
        let (close_seen, close_notices) = mpsc::unbounded_channel();
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let close_seen = close_seen.clone();
                tokio::spawn(async move {
                    let _read = Self::read_request(&mut stream).await;
                    let _written = stream.write_all(Self::ANSWER).await;
                    let mut rest = [0_u8; 1];
                    let _eof = stream.read(&mut rest).await;
                    let _sent = close_seen.send(());
                });
            }
        });
        (address, close_notices)
    }

    async fn read_request(stream: &mut TcpStream) -> bool {
        let mut seen = Vec::new();
        let mut chunk = [0_u8; 1024];
        while !seen.windows(4).any(|window| window == b"\r\n\r\n") {
            let Ok(read) = stream.read(&mut chunk).await else {
                return false;
            };
            if read == 0 {
                return false;
            }
            seen.extend_from_slice(&chunk[..read]);
        }
        true
    }
}

struct Front;

impl Front {
    const SECRET: &'static str = "pool-secret";
    const HINT: &'static str = "Start the backend: kyckr serve /work/pool";

    fn forwarder(backend: SocketAddr) -> BackendForwarder {
        BackendForwarder::with(
            Some(BackendTarget::new(
                backend.port(),
                BackendSecret::from_text(String::from(Self::SECRET)),
            )),
            BackendAbsence::Missing {
                hint: String::from(Self::HINT),
            },
        )
    }

    async fn serve(forwarder: &BackendForwarder) -> SocketAddr {
        let forwarder = forwarder.clone();
        let app = Router::new().fallback(move |request: Request<Body>| {
            let forwarder = forwarder.clone();
            async move { forwarder.forward(request).await }
        });
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let address = listener.local_addr().expect("address");
        tokio::spawn(async move { axum::serve(listener, app).await });
        address
    }

    async fn ask(front: SocketAddr, request: &str) -> String {
        let mut stream = TcpStream::connect(front).await.expect("connect");
        stream.write_all(request.as_bytes()).await.expect("write");
        let mut answer = Vec::new();
        tokio::time::timeout(Duration::from_secs(10), stream.read_to_end(&mut answer))
            .await
            .expect("answer within 10 s")
            .expect("read");
        String::from_utf8_lossy(&answer).into_owned()
    }

    fn get(path: &str) -> String {
        format!("GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
    }

    fn pool(forwarder: &BackendForwarder) -> Arc<BackendPool> {
        let target = forwarder.switch().current().expect("a backend target");
        Arc::clone(&target.pool)
    }

    async fn wait_for_idle(pool: &BackendPool, count: usize) {
        for _ in 0..200 {
            if pool.idle_count() == count {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert_eq!(pool.idle_count(), count, "idle pooled connections");
    }
}

#[tokio::test]
async fn two_get_requests_share_one_backend_connection() {
    let backend = CountedBackend::start().await;
    let forwarder = Front::forwarder(backend.address);
    let front = Front::serve(&forwarder).await;
    let first = Front::ask(front, &Front::get("/seen")).await;
    Front::wait_for_idle(&Front::pool(&forwarder), 1).await;
    let second = Front::ask(front, &Front::get("/seen")).await;
    assert!(first.starts_with("HTTP/1.1 200"), "{first}");
    assert!(second.starts_with("HTTP/1.1 200"), "{second}");
    assert_eq!(
        backend.accepted(),
        1,
        "the second request reused the connection"
    );
}

#[tokio::test]
async fn the_client_connection_header_travels_hidden_and_the_wire_keeps_alive() {
    let backend = CountedBackend::start().await;
    let forwarder = Front::forwarder(backend.address);
    let front = Front::serve(&forwarder).await;
    let answer = Front::ask(front, &Front::get("/wire")).await;
    assert!(answer.ends_with("connection=none hidden=close"), "{answer}");
}

#[tokio::test]
async fn a_restart_empties_the_pool_and_the_next_request_goes_to_the_new_backend() {
    let old = CountedBackend::start().await;
    let forwarder = Front::forwarder(old.address);
    let front = Front::serve(&forwarder).await;
    let _first = Front::ask(front, &Front::get("/seen")).await;
    let old_pool = Front::pool(&forwarder);
    Front::wait_for_idle(&old_pool, 1).await;
    let new = CountedBackend::start().await;
    forwarder
        .switch()
        .point_to_address(new.address, String::from(Front::SECRET));
    assert_eq!(
        old_pool.idle_count(),
        0,
        "the old pool is empty after the restart"
    );
    let after = Front::ask(front, &Front::get("/seen")).await;
    assert!(after.starts_with("HTTP/1.1 200"), "{after}");
    assert_eq!(new.accepted(), 1);
}

#[tokio::test]
async fn an_event_stream_never_goes_back_to_the_pool() {
    let backend = CountedBackend::start().await;
    let forwarder = Front::forwarder(backend.address);
    let front = Front::serve(&forwarder).await;
    let first = Front::ask(front, &Front::get("/events")).await;
    let second = Front::ask(front, &Front::get("/events")).await;
    assert!(first.contains("data: one"), "{first}");
    assert!(second.contains("data: one"), "{second}");
    assert_eq!(backend.accepted(), 2);
    assert_eq!(Front::pool(&forwarder).idle_count(), 0);
}

#[tokio::test]
async fn an_upgraded_connection_never_goes_back_to_the_pool() {
    let backend = CountedBackend::start().await;
    let forwarder = Front::forwarder(backend.address);
    let front = Front::serve(&forwarder).await;
    let upgrade = "GET /ws HTTP/1.1\r\nHost: localhost\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n";
    let mut stream = TcpStream::connect(front).await.expect("connect");
    stream.write_all(upgrade.as_bytes()).await.expect("write");
    let mut head = [0_u8; 12];
    stream.read_exact(&mut head).await.expect("read");
    assert_eq!(&head, b"HTTP/1.1 101");
    drop(stream);
    let after = Front::ask(front, &Front::get("/seen")).await;
    assert!(after.starts_with("HTTP/1.1 200"), "{after}");
    assert_eq!(
        backend.accepted(),
        2,
        "the GET after the upgrade opened its own connection"
    );
}

#[tokio::test]
async fn a_post_never_takes_a_pooled_connection() {
    let backend = CountedBackend::start().await;
    let forwarder = Front::forwarder(backend.address);
    let front = Front::serve(&forwarder).await;
    let _first = Front::ask(front, &Front::get("/seen")).await;
    Front::wait_for_idle(&Front::pool(&forwarder), 1).await;
    let post = "POST /echo HTTP/1.1\r\nHost: localhost\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello";
    let answer = Front::ask(front, post).await;
    assert!(answer.ends_with("hello"), "{answer}");
    assert_eq!(backend.accepted(), 2, "the POST opened a fresh connection");
}

#[tokio::test]
async fn a_stale_pooled_connection_is_retried_once_for_a_get() {
    let (backend, accepted, requests) = RawBackend::closing_after_first_answer().await;
    let forwarder = Front::forwarder(backend);
    let front = Front::serve(&forwarder).await;
    let first = Front::ask(front, &Front::get("/a")).await;
    Front::wait_for_idle(&Front::pool(&forwarder), 1).await;
    let second = Front::ask(front, &Front::get("/b")).await;
    assert!(first.starts_with("HTTP/1.1 200"), "{first}");
    assert!(second.starts_with("HTTP/1.1 200"), "{second}");
    assert_eq!(
        accepted.load(Ordering::SeqCst),
        2,
        "one retry on a fresh connection"
    );
    assert_eq!(
        requests.load(Ordering::SeqCst),
        3,
        "the second GET first went to the pooled connection, then once more to a fresh one"
    );
}

#[tokio::test]
async fn a_post_that_gets_no_answer_is_not_retried() {
    let (backend, accepted) = RawBackend::never_answering().await;
    let forwarder = Front::forwarder(backend);
    let front = Front::serve(&forwarder).await;
    let post = "POST /echo HTTP/1.1\r\nHost: localhost\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello";
    let answer = Front::ask(front, post).await;
    assert!(answer.starts_with("HTTP/1.1 503"), "{answer}");
    assert!(
        answer.ends_with(&format!("{}\n{}\n", BackendAbsence::MISSING, Front::HINT)),
        "{answer}"
    );
    assert_eq!(accepted.load(Ordering::SeqCst), 1, "no second attempt");
}

#[tokio::test]
async fn closing_the_pool_closes_the_pooled_connections() {
    let (backend, mut notices) = RawBackend::reporting_close().await;
    let forwarder = Front::forwarder(backend);
    let front = Front::serve(&forwarder).await;
    let answer = Front::ask(front, &Front::get("/a")).await;
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    Front::wait_for_idle(&Front::pool(&forwarder), 1).await;
    assert!(
        notices.try_recv().is_err(),
        "the pooled connection stays open until the pool closes"
    );
    forwarder.switch().close_pool();
    let close_report = tokio::time::timeout(Duration::from_secs(5), notices.recv()).await;
    assert_eq!(
        close_report.expect("the backend saw the close within 5 s"),
        Some(())
    );
    assert_eq!(Front::pool(&forwarder).idle_count(), 0);
}
