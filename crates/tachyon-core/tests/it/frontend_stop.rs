#![allow(clippy::expect_used)]

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tachyon_core::{
    BackendAbsence, BackendLink, DevServerOptions, FrontendLinks, FrontendServer, PageChecks,
    PreparedDiscovery, PreparedProject,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;

struct LateBackend;

impl LateBackend {
    const LATE: Duration = Duration::from_millis(300);
    const ANSWER: &'static [u8] =
        b"HTTP/1.1 503 Service Unavailable\r\ncontent-type: text/plain\r\ncontent-length: 4\r\n\r\nbusy";
    const CONTROLLER: &'static str = "@RequestRoute('/slow')\n@Public\nclass SlowController {\n  @GetRoute\n  getSlow() { return ['late'] }\n}\n";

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
        while !seen.windows(4).any(|window| window == b"\r\n\r\n") {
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
        for (relative, text) in [
            ("client/pages/tac.html", "<test-view1 />"),
            (
                "client/components/test/view1/tac.html",
                "<main>Ready</main>",
            ),
            ("server/controllers/SlowController.js", Self::CONTROLLER),
        ] {
            let path = root.join(relative);
            fs::create_dir_all(path.parent().expect("parent")).expect("folders");
            fs::write(path, text).expect("file");
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_answer_the_backend_gives_after_the_grace_reaches_the_client_before_the_frontend_returns()
 {
    let root = tempfile::tempdir().expect("project");
    LateBackend::project(root.path());
    let project = PreparedProject::discover(root.path(), &PageChecks)
        .expect("project")
        .into_project();
    let options = DevServerOptions {
        port: 0,
        watch: false,
        ..DevServerOptions::default()
    };
    let application = project
        .load_application_for_server(&yckr_source::application::ServerOverrides {
            host: Some(options.host.into()),
            port: Some(options.port),
            ..yckr_source::application::ServerOverrides::default()
        })
        .expect("application");
    let (backend_port, tell_backend) = LateBackend::start().await;
    let links = FrontendLinks {
        backend: Some(BackendLink {
            port: backend_port,
            secret: String::from("late-backend-secret"),
        }),
        discovery: Arc::new(PreparedDiscovery),
        absence: BackendAbsence::Restarting,
    };
    let frontend = FrontendServer::bind(&project, &options, &application, links)
        .await
        .expect("frontend");
    let mut client = TcpStream::connect(frontend.address())
        .await
        .expect("connect");
    client
        .write_all(b"GET /slow HTTP/1.1\r\nHost: localhost\r\nAccept: application/json\r\nSec-Fetch-Mode: cors\r\nConnection: close\r\n\r\n")
        .await
        .expect("request");
    let (stop, stopped) = oneshot::channel::<()>();
    let running = tokio::spawn(frontend.run_until_stopping_with_grace(
        async move {
            let _asked = stopped.await;
        },
        Duration::from_millis(300),
        move |_window| async move {
            let _told = tell_backend.send(());
            Ok(())
        },
    ));
    tokio::time::sleep(Duration::from_millis(200)).await;
    let _sent = stop.send(());
    let finished = running.await.expect("frontend task");
    let mut answer = vec![0_u8; 512];
    let read = tokio::time::timeout(Duration::from_millis(50), client.read(&mut answer))
        .await
        .map_or(0, |read| read.unwrap_or(0));
    let answer = String::from_utf8_lossy(&answer[..read]).into_owned();
    assert!(finished.is_ok(), "{finished:?}");
    assert!(
        answer.starts_with("HTTP/1.1 503"),
        "the answer was not written before the frontend returned: {answer:?}"
    );
}
