#![allow(clippy::expect_used)]

use super::BackendLink;
use super::test_site::TestSite;
use std::path::Path;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;

struct LateBackend;

impl LateBackend {
    const LATE: Duration = Duration::from_millis(300);
    const GRACE: Duration = Duration::from_millis(300);
    const STOP_AFTER: Duration = Duration::from_millis(200);
    const READ_LIMIT: Duration = Duration::from_millis(50);
    const ANSWER: &'static [u8] =
        b"HTTP/1.1 503 Service Unavailable\r\ncontent-type: text/plain\r\ncontent-length: 4\r\n\r\nbusy";
    const HEAD_END: &'static [u8] = b"\r\n\r\n";
    const CONTROLLER: &'static str = "@RequestRoute('/slow')\n@Public\nclass SlowController {\n  @GetRoute\n  getSlow() { return ['late'] }\n}\n";
    const REQUEST: &'static [u8] = b"GET /slow HTTP/1.1\r\nHost: localhost\r\nAccept: application/json\r\nSec-Fetch-Mode: cors\r\nConnection: close\r\n\r\n";
    const SECRET: &'static str = "late-backend-secret";

    async fn start() -> (u16, oneshot::Sender<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let port = listener.local_addr().expect("address").port();
        let (stop, stopped) = oneshot::channel();
        tokio::spawn(async move {
            let Ok((mut stream, _)) = listener.accept().await else {
                return;
            };
            Self::read_head(&mut stream).await;
            let _asked = stopped.await;
            tokio::time::sleep(Self::LATE).await;
            let _written = stream.write_all(Self::ANSWER).await;
        });
        (port, stop)
    }

    async fn read_head(stream: &mut TcpStream) {
        let mut seen = Vec::new();
        let mut chunk = [0_u8; 1024];
        while !seen
            .windows(Self::HEAD_END.len())
            .any(|window| window == Self::HEAD_END)
        {
            let Ok(read) = stream.read(&mut chunk).await else {
                return;
            };
            if read == 0 {
                return;
            }
            seen.extend_from_slice(&chunk[..read]);
        }
    }

    fn project(root: &Path) {
        TestSite::write(root, "client/pages/view.html", "<test-view1 />");
        TestSite::write(
            root,
            "client/components/test/view1/view.html",
            "<main>Ready</main>",
        );
        TestSite::write(
            root,
            "server/controllers/SlowController.js",
            Self::CONTROLLER,
        );
    }

    async fn read_answer(client: &mut TcpStream) -> String {
        let mut answer = vec![0_u8; 512];
        let read = tokio::time::timeout(Self::READ_LIMIT, client.read(&mut answer))
            .await
            .map_or(0, |read| read.unwrap_or(0));
        String::from_utf8_lossy(&answer[..read]).into_owned()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_answer_the_backend_gives_after_the_grace_reaches_the_client_before_the_frontend_returns()
 {
    let root = tempfile::tempdir().expect("project");
    LateBackend::project(root.path());
    let (backend_port, tell_backend) = LateBackend::start().await;
    let link = BackendLink {
        port: backend_port,
        secret: String::from(LateBackend::SECRET),
    };
    let frontend = TestSite::bind_linked(root.path(), &TestSite::options(false), Some(link))
        .await
        .expect("frontend");
    let mut client = TcpStream::connect(frontend.address())
        .await
        .expect("connect");
    client
        .write_all(LateBackend::REQUEST)
        .await
        .expect("request");
    let (stop, stopped) = oneshot::channel::<()>();
    let running = tokio::spawn(frontend.run_until_stopping_with_grace(
        async move {
            let _asked = stopped.await;
        },
        LateBackend::GRACE,
        move |_window| async move {
            let _told = tell_backend.send(());
            Ok(())
        },
    ));
    tokio::time::sleep(LateBackend::STOP_AFTER).await;
    let _sent = stop.send(());
    let finished = running.await.expect("frontend task");
    let answer = LateBackend::read_answer(&mut client).await;
    assert!(finished.is_ok(), "{finished:?}");
    assert!(
        answer.starts_with("HTTP/1.1 503"),
        "the answer was not written before the frontend returned: {answer:?}"
    );
}
