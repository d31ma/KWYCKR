use super::backend_absence::BackendAbsence;
use super::backend_forwarder::BackendForwarder;
use super::backend_target::BackendTarget;
use crate::backend_secret::BackendSecret;
use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::http::{HeaderMap, Request};
use axum::response::Response;
use axum::routing::{get, post};
use std::net::SocketAddr;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

struct Servers;

impl Servers {
    const SECRET: &'static str = "test-secret-value";
    const GUARD_REFUSAL: &'static str =
        "This server answers only the yckr development server that started it.\n";
    const OWNERS_ONLY: &'static str = "Only owners may see this.\n";
    const HINT: &'static str = "Start the backend: kyckr serve /work/shop";
    const SLOW_ANSWER: Duration = Duration::from_millis(1500);

    async fn backend() -> SocketAddr {
        let app = Router::new()
            .route(
                "/seen",
                get(|headers: HeaderMap| async move { Self::seen(&headers) }),
            )
            .route("/echo", post(|body: Bytes| async move { body }))
            .route(
                "/guarded",
                get(|headers: HeaderMap| async move { Self::guarded(&headers) }),
            )
            .route(
                "/owners-text",
                get(|| async { Self::forbidden("text/plain; charset=utf-8", Self::OWNERS_ONLY) }),
            )
            .route(
                "/guard-words-json",
                get(|| async { Self::forbidden("application/json", Self::GUARD_REFUSAL) }),
            )
            .route("/ticks", get(|| async { Self::ticks() }))
            .route("/slow", get(|| async { Self::slow().await }))
            .route(
                "/ws",
                get(|upgrade: WebSocketUpgrade| async move { Self::socket(upgrade) }),
            );
        Self::serve(app).await
    }

    async fn frontend(backend: SocketAddr) -> SocketAddr {
        let secret = BackendSecret::from_text(String::from(Self::SECRET));
        let forwarder = BackendForwarder::with(
            Some(BackendTarget::new(backend.port(), secret)),
            Self::absence(),
        );
        Self::frontend_of(forwarder).await
    }

    async fn slow() -> &'static str {
        tokio::time::sleep(Self::SLOW_ANSWER).await;
        "late"
    }

    fn absence() -> BackendAbsence {
        BackendAbsence::Missing {
            hint: String::from(Self::HINT),
        }
    }

    fn missing_text() -> String {
        format!("{}\n{}\n", BackendAbsence::MISSING, Self::HINT)
    }

    async fn frontend_of(forwarder: BackendForwarder) -> SocketAddr {
        let app = Router::new().fallback(move |request: Request<Body>| {
            let forwarder = forwarder.clone();
            async move { forwarder.forward(request).await }
        });
        Self::serve(app).await
    }

    async fn serve(app: Router) -> SocketAddr {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let address = listener.local_addr().expect("address");
        tokio::spawn(async move { axum::serve(listener, app).await });
        address
    }

    async fn closed_address() -> SocketAddr {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        listener.local_addr().expect("address")
    }

    fn seen(headers: &HeaderMap) -> String {
        let secret = BackendSecret::from_text(String::from(Self::SECRET));
        let signed = secret.matches(headers.get(BackendSecret::HEADER));
        let client = headers
            .get("x-client")
            .and_then(|value| value.to_str().ok())
            .unwrap_or("none");
        let internal: Vec<&str> = headers
            .keys()
            .map(axum::http::HeaderName::as_str)
            .filter(|name| {
                ["x-tachyon-backend-call", "x-tachyon-status"].contains(name)
                    || name.starts_with("x-tachyon-response-")
            })
            .collect();
        let internal = internal.join(",");
        format!("signed={signed} client={client} internal=[{internal}]")
    }

    fn guarded(headers: &HeaderMap) -> Response {
        let secret = BackendSecret::from_text(String::from(Self::SECRET));
        if secret.matches(headers.get(BackendSecret::HEADER)) {
            return Response::new(Body::from("inside"));
        }
        Self::forbidden("text/plain; charset=utf-8", Self::GUARD_REFUSAL)
    }

    fn forbidden(content_type: &'static str, text: &'static str) -> Response {
        Response::builder()
            .status(axum::http::StatusCode::FORBIDDEN)
            .header(axum::http::header::CONTENT_TYPE, content_type)
            .body(Body::from(text))
            .expect("forbidden answer")
    }

    fn ticks() -> Body {
        let ticks = futures_util::stream::unfold(0_u8, |tick| async move {
            tokio::time::sleep(Duration::from_millis(150)).await;
            (tick < 3).then(|| (Ok::<_, std::io::Error>(format!("tick {tick}\n")), tick + 1))
        });
        Body::from_stream(ticks)
    }

    fn socket(upgrade: WebSocketUpgrade) -> Response {
        upgrade.on_upgrade(Self::echo_socket)
    }

    async fn echo_socket(mut socket: WebSocket) {
        while let Some(Ok(message)) = socket.recv().await {
            let Message::Text(text) = message else {
                continue;
            };
            let _sent = socket
                .send(Message::Text(format!("echo {text}").into()))
                .await;
        }
    }
}

struct Client;

impl Client {
    async fn exchange(address: SocketAddr, request: &str) -> String {
        let mut stream = TcpStream::connect(address).await.expect("connect");
        stream.write_all(request.as_bytes()).await.expect("write");
        let mut answer = Vec::new();
        tokio::time::timeout(Duration::from_secs(30), stream.read_to_end(&mut answer))
            .await
            .expect("answer within 30 s")
            .expect("read");
        String::from_utf8_lossy(&answer).into_owned()
    }

    async fn first_bytes(address: SocketAddr, request: &str) -> (String, Duration) {
        let mut stream = TcpStream::connect(address).await.expect("connect");
        stream.write_all(request.as_bytes()).await.expect("write");
        let started = std::time::Instant::now();
        let mut answer = Vec::new();
        let mut buffer = [0_u8; 4096];
        while !String::from_utf8_lossy(&answer).contains("tick 0") {
            let read = stream.read(&mut buffer).await.expect("read");
            assert_ne!(read, 0, "the stream ended before its first tick");
            answer.extend_from_slice(&buffer[..read]);
        }
        (
            String::from_utf8_lossy(&answer).into_owned(),
            started.elapsed(),
        )
    }

    async fn socket_echo(address: SocketAddr) -> (String, String) {
        let mut stream = TcpStream::connect(address).await.expect("connect");
        let handshake = format!(
            "GET /ws HTTP/1.1\r\nHost: {address}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\
             Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n"
        );
        stream
            .write_all(handshake.as_bytes())
            .await
            .expect("handshake");
        let head = Self::read_head(&mut stream).await;
        stream
            .write_all(&Self::masked_text(b"hi"))
            .await
            .expect("frame");
        let mut frame = [0_u8; 64];
        let read = tokio::time::timeout(Duration::from_secs(10), stream.read(&mut frame))
            .await
            .expect("frame within 10 s")
            .expect("read frame");
        let length = usize::from(frame[1] & 0x7f);
        let text = String::from_utf8_lossy(&frame[2..(2 + length).min(read)]).into_owned();
        (head, text)
    }

    async fn read_head(stream: &mut TcpStream) -> String {
        let mut head = Vec::new();
        let mut byte = [0_u8; 1];
        while !head.ends_with(b"\r\n\r\n") {
            stream.read_exact(&mut byte).await.expect("head byte");
            head.push(byte[0]);
        }
        String::from_utf8_lossy(&head).into_owned()
    }

    fn masked_text(text: &[u8]) -> Vec<u8> {
        let mask = [1_u8, 2, 3, 4];
        let mut frame = vec![0x81, 0x80 | u8::try_from(text.len()).expect("short text")];
        frame.extend_from_slice(&mask);
        frame.extend(
            text.iter()
                .zip(mask.iter().cycle())
                .map(|(byte, key)| byte ^ key),
        );
        frame
    }
}

#[tokio::test]
async fn a_forwarded_request_carries_the_secret_and_keeps_the_client_headers() {
    let frontend = Servers::frontend(Servers::backend().await).await;
    let answer = Client::exchange(
        frontend,
        "GET /seen HTTP/1.1\r\nHost: localhost\r\nx-client: ada\r\nConnection: close\r\n\r\n",
    )
    .await;
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    assert!(
        answer.ends_with("signed=true client=ada internal=[]"),
        "{answer}"
    );
}

#[tokio::test]
async fn a_secret_sent_by_the_client_is_replaced_by_the_real_one() {
    let frontend = Servers::frontend(Servers::backend().await).await;
    let answer = Client::exchange(
        frontend,
        "GET /seen HTTP/1.1\r\nHost: localhost\r\nx-tachyon-backend-secret: guessed\r\n\
         Connection: close\r\n\r\n",
    )
    .await;
    assert!(
        answer.ends_with("signed=true client=none internal=[]"),
        "{answer}"
    );
}

#[tokio::test]
async fn internal_headers_sent_by_the_client_never_reach_the_backend() {
    let frontend = Servers::frontend(Servers::backend().await).await;
    let answer = Client::exchange(
        frontend,
        "GET /seen HTTP/1.1\r\nHost: localhost\r\nx-client: ada\r\n\
         x-tachyon-backend-call: middleware-before\r\nx-tachyon-status: 204\r\n\
         x-tachyon-response-x-after: forged\r\nConnection: close\r\n\r\n",
    )
    .await;
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    assert!(
        answer.ends_with("signed=true client=ada internal=[]"),
        "{answer}"
    );
}

#[tokio::test]
async fn a_request_body_reaches_the_backend_and_its_answer_comes_back() {
    let frontend = Servers::frontend(Servers::backend().await).await;
    let answer = Client::exchange(
        frontend,
        "POST /echo HTTP/1.1\r\nHost: localhost\r\nContent-Length: 11\r\nConnection: close\r\n\r\n\
         hello world",
    )
    .await;
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    assert!(answer.ends_with("hello world"), "{answer}");
}

#[tokio::test]
async fn a_streamed_answer_arrives_before_the_backend_finishes_it() {
    let frontend = Servers::frontend(Servers::backend().await).await;
    let (answer, waited) = Client::first_bytes(
        frontend,
        "GET /ticks HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    )
    .await;
    assert!(answer.contains("tick 0"), "{answer}");
    assert!(!answer.contains("tick 2"), "{answer}");
    assert!(waited < Duration::from_millis(400), "{waited:?}");
}

#[tokio::test]
async fn a_websocket_upgrade_is_forwarded_both_ways() {
    let frontend = Servers::frontend(Servers::backend().await).await;
    let (head, text) = Client::socket_echo(frontend).await;
    assert!(head.starts_with("HTTP/1.1 101"), "{head}");
    assert_eq!(text, "echo hi");
}

#[tokio::test]
async fn a_backend_that_does_not_answer_gives_the_same_503_with_the_hint_every_time() {
    let frontend = Servers::frontend(Servers::closed_address().await).await;
    let request = "GET /anything HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";
    let first = Client::exchange(frontend, request).await;
    let second = Client::exchange(frontend, request).await;
    assert!(first.starts_with("HTTP/1.1 503"), "{first}");
    assert!(first.ends_with(&Servers::missing_text()), "{first}");
    assert_eq!(
        first.split("\r\n\r\n").nth(1),
        second.split("\r\n\r\n").nth(1)
    );
}

#[tokio::test]
async fn the_switch_moves_address_and_secret_together_and_a_stopped_backend_gives_503_at_once() {
    let first = Servers::backend().await;
    let second = Servers::backend().await;
    let stopped = Servers::closed_address().await;
    let secret = BackendSecret::from_text(String::from(Servers::SECRET));
    let forwarder = BackendForwarder::with(
        Some(BackendTarget::new(first.port(), secret)),
        Servers::absence(),
    );
    let switch = forwarder.switch();
    let frontend = Servers::frontend_of(forwarder).await;
    let seen = "GET /seen HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";
    let before = Client::exchange(frontend, seen).await;
    switch.point_to_address(stopped, String::from(Servers::SECRET));
    let started = std::time::Instant::now();
    let down = Client::exchange(frontend, seen).await;
    let down_took = started.elapsed();
    switch.point_to_address(second, String::from("a-different-secret"));
    let moved = Client::exchange(frontend, seen).await;
    switch.point_to_address(second, String::from(Servers::SECRET));
    let back = Client::exchange(frontend, seen).await;
    assert!(
        before.ends_with("signed=true client=none internal=[]"),
        "{before}"
    );
    assert!(down.starts_with("HTTP/1.1 503"), "{down}");
    assert!(down.ends_with(&Servers::missing_text()), "{down}");
    assert!(down_took < Duration::from_secs(1), "{down_took:?}");
    assert!(
        moved.ends_with("signed=false client=none internal=[]"),
        "{moved}"
    );
    assert!(
        back.ends_with("signed=true client=none internal=[]"),
        "{back}"
    );
}

#[tokio::test]
async fn a_frontend_without_a_backend_answers_503_with_the_hint_until_it_is_pointed_to_an_address()
{
    let backend = Servers::backend().await;
    let forwarder = BackendForwarder::with(None, Servers::absence());
    let switch = forwarder.switch();
    let frontend = Servers::frontend_of(forwarder).await;
    let seen = "GET /seen HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";
    let missing = Client::exchange(frontend, seen).await;
    switch.point_to_address(backend, String::from(Servers::SECRET));
    let linked = Client::exchange(frontend, seen).await;
    assert!(missing.starts_with("HTTP/1.1 503"), "{missing}");
    assert!(missing.ends_with(&Servers::missing_text()), "{missing}");
    assert!(
        linked.ends_with("signed=true client=none internal=[]"),
        "{linked}"
    );
}

#[tokio::test]
async fn an_old_secret_refused_by_the_backend_guard_answers_503_until_the_secret_is_new() {
    let backend = Servers::backend().await;
    let hint = String::from("Start the backend: kyckr serve /work/shop");
    let forwarder = BackendForwarder::with(None, BackendAbsence::Missing { hint: hint.clone() });
    let switch = forwarder.switch();
    let frontend = Servers::frontend_of(forwarder).await;
    let guarded = "GET /guarded HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";
    switch.point_to_address(backend, String::from("an-old-secret"));
    let old = Client::exchange(frontend, guarded).await;
    switch.point_to_address(backend, String::from(Servers::SECRET));
    let new = Client::exchange(frontend, guarded).await;
    assert!(old.starts_with("HTTP/1.1 503"), "{old}");
    assert!(
        old.ends_with(&format!("No backend is linked to this frontend.\n{hint}\n")),
        "{old}"
    );
    assert!(new.starts_with("HTTP/1.1 200"), "{new}");
    assert!(new.ends_with("inside"), "{new}");
}

#[tokio::test]
async fn a_403_from_the_application_itself_passes_through_unchanged() {
    let frontend = Servers::frontend(Servers::backend().await).await;
    let owners = Client::exchange(
        frontend,
        "GET /owners-text HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    )
    .await;
    assert!(owners.starts_with("HTTP/1.1 403"), "{owners}");
    assert!(owners.ends_with(Servers::OWNERS_ONLY), "{owners}");
}

#[tokio::test]
async fn a_403_with_the_guard_words_but_not_plain_text_passes_through_unchanged() {
    let frontend = Servers::frontend(Servers::backend().await).await;
    let json = Client::exchange(
        frontend,
        "GET /guard-words-json HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    )
    .await;
    assert!(json.starts_with("HTTP/1.1 403"), "{json}");
    assert!(json.contains("application/json"), "{json}");
    assert!(json.ends_with(Servers::GUARD_REFUSAL), "{json}");
}

#[tokio::test]
async fn a_live_backend_that_answers_slowly_is_waited_for_and_not_called_down() {
    let frontend = Servers::frontend(Servers::backend().await).await;
    let slow = Client::exchange(
        frontend,
        "GET /slow HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    )
    .await;
    assert!(slow.starts_with("HTTP/1.1 200"), "{slow}");
    assert!(slow.ends_with("late"), "{slow}");
}
