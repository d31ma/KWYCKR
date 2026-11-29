#![allow(clippy::expect_used)]

use crate::support::split_dev::SplitDev;
use std::fs;
use std::path::Path;
use std::time::Duration;
use tachyon_core::DevServerOptions;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

struct HopProject;

impl HopProject {
    const CONTROLLER: &'static str = r"
@RequestRoute('/hops')
@Public
export class HopsController {
  @GetRoute
  get(request) {
    return { connection: request.headers.get('connection'), keepAlive: request.headers.get('keep-alive'), names: [...request.headers.keys()] }
  }
}
";

    fn write(path: &Path, contents: &str) {
        fs::create_dir_all(path.parent().expect("parent")).expect("directory");
        fs::write(path, contents).expect("source");
    }

    fn create() -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        Self::write(&root.path().join("client/pages/tac.html"), "<test-view1 />");
        Self::write(
            &root.path().join("client/components/test/view1/tac.html"),
            "<main aria-label=\"Home\"><h1>Home</h1></main>",
        );
        Self::write(
            &root.path().join("server/controllers/HopsController.js"),
            Self::CONTROLLER,
        );
        root
    }

    async fn ask(port: u16, raw: &str) -> String {
        let mut stream = TcpStream::connect(("127.0.0.1", port))
            .await
            .expect("connect");
        stream.write_all(raw.as_bytes()).await.expect("write");
        let mut answer = Vec::new();
        tokio::time::timeout(Duration::from_secs(30), stream.read_to_end(&mut answer))
            .await
            .expect("answer within 30 s")
            .expect("read");
        String::from_utf8_lossy(&answer).into_owned()
    }
}

#[tokio::test]
async fn a_handler_behind_the_frontend_sees_the_client_connection_headers() {
    let project = HopProject::create();
    let server = SplitDev::bind(
        project.path(),
        &DevServerOptions {
            port: 0,
            ..DevServerOptions::default()
        },
    )
    .await
    .expect("bind");
    let port = server.address().port();
    let (stop, wait) = tokio::sync::oneshot::channel::<()>();
    let running = tokio::spawn(async move {
        server
            .run_until(async {
                let _stopped = wait.await;
            })
            .await
    });
    let closing = HopProject::ask(
        port,
        "GET /hops HTTP/1.1\r\nHost: 127.0.0.1\r\nAccept: application/json\r\nConnection: close\r\nKeep-Alive: timeout=5\r\n\r\n",
    )
    .await;
    let again = HopProject::ask(
        port,
        "GET /hops HTTP/1.1\r\nHost: 127.0.0.1\r\nAccept: application/json\r\nConnection: close\r\n\r\n",
    )
    .await;
    let _stopped = stop.send(());
    let _joined = running.await;
    assert!(closing.contains(r#""connection":"close""#), "{closing}");
    assert!(closing.contains(r#""keepAlive":"timeout=5""#), "{closing}");
    assert!(again.contains(r#""connection":"close""#), "{again}");
    assert!(!again.contains("timeout=5"), "{again}");
}

#[tokio::test]
async fn framing_headers_a_client_forges_never_reach_the_handler() {
    let project = HopProject::create();
    let server = SplitDev::bind(
        project.path(),
        &DevServerOptions {
            port: 0,
            ..DevServerOptions::default()
        },
    )
    .await
    .expect("bind");
    let port = server.address().port();
    let (stop, wait) = tokio::sync::oneshot::channel::<()>();
    let running = tokio::spawn(async move {
        server
            .run_until(async {
                let _stopped = wait.await;
            })
            .await
    });
    let forged = HopProject::ask(
        port,
        "GET /hops HTTP/1.1\r\nHost: 127.0.0.1\r\nAccept: application/json\r\nX-Tachyon-Framing-Connection: forged\r\nX-Tachyon-Framing-Keep-Alive: forged\r\nConnection: close\r\n\r\n",
    )
    .await;
    let _stopped = stop.send(());
    let _joined = running.await;
    assert!(forged.starts_with("HTTP/1.1 200"), "{forged}");
    assert!(forged.contains(r#""connection":"close""#), "{forged}");
    assert!(forged.contains(r#""keepAlive":null"#), "{forged}");
    assert!(!forged.contains("x-tachyon-framing"), "{forged}");
    assert!(!forged.contains("forged"), "{forged}");
}
