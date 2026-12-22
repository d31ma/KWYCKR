#![allow(clippy::expect_used)]

use super::test_site::TestSite;
use super::{DevServerOptions, ErrorPageServer, PreviewServer, PreviewServerOptions};
use std::path::Path;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

struct HostNames;

impl HostNames {
    const FOREIGN: &'static str = "evil.example";
    const REFUSAL_CODE: &'static str = "KW1366";
    const HOSTS_SETTING: &'static str = "server.hosts";
    const READ_LIMIT: Duration = Duration::from_mins(1);
    const ALLOWED: [&'static str; 3] = [
        "127.0.0.1",
        "app.example.test",
        "preview.tunnel.example:443",
    ];
    const GUARDED_PATHS: [&'static str; 4] =
        ["/", "/items/7", "/.tachyon/hot", "/.tachyon/live-reload.js"];
    const UPGRADE: &'static str = "GET /items/7 HTTP/1.1\r\nHost: evil.example\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nOrigin: http://evil.example\r\n\r\n";

    fn write_served_project(root: &Path) {
        TestSite::write(root, "client/pages/view.html", "<host-view />");
        TestSite::write(
            root,
            "client/components/host/view/view.html",
            "<main aria-label=\"Home\"><h1>Home</h1></main>",
        );
        TestSite::write(
            root,
            "server/controllers/ItemsController.js",
            "\n@RequestRoute('/items/{id}')\n@Public\nexport class ItemsController {\n  @GetRoute\n  get(@FromPath id) {\n    return { id }\n  }\n}\n",
        );
        TestSite::write(
            root,
            "server/application.json",
            r#"{"server":{"hosts":["app.example.test","*.tunnel.example"]}}"#,
        );
    }

    async fn ask(port: u16, path: &str, host: &str) -> String {
        TestSite::ask(port, path, host, "").await
    }

    fn assert_status(answer: &str, status: &str, host: &str) {
        let line = answer.lines().next().unwrap_or_default();
        assert!(
            line.contains(status),
            "Host {host}: expected {status}, got {answer}"
        );
    }

    fn assert_refused(answer: &str, host: &str) {
        Self::assert_status(answer, "403", host);
        assert!(answer.contains(Self::REFUSAL_CODE), "Host {host}: {answer}");
        assert!(
            answer.contains(Self::HOSTS_SETTING),
            "Host {host}: {answer}"
        );
    }

    async fn assert_allowed_hosts_answer(port: u16) {
        for host in Self::ALLOWED {
            Self::assert_status(&Self::ask(port, "/", host).await, "200", host);
        }
    }

    async fn assert_foreign_host_refused_on_every_path(port: u16) {
        for path in Self::GUARDED_PATHS {
            Self::assert_refused(&Self::ask(port, path, Self::FOREIGN).await, Self::FOREIGN);
        }
    }

    async fn upgrade_answer(port: u16) -> String {
        let mut stream = TcpStream::connect(("127.0.0.1", port))
            .await
            .expect("connect");
        stream
            .write_all(Self::UPGRADE.as_bytes())
            .await
            .expect("write");
        let mut answer = Vec::new();
        let mut chunk = vec![0_u8; 4096];
        while !String::from_utf8_lossy(&answer).contains(Self::HOSTS_SETTING) {
            let read = tokio::time::timeout(Self::READ_LIMIT, stream.read(&mut chunk))
                .await
                .expect("answer within the deadline")
                .expect("read");
            if read == 0 {
                break;
            }
            answer.extend_from_slice(&chunk[..read]);
        }
        String::from_utf8_lossy(&answer).into_owned()
    }
    const PREVIEW_REFUSED: [&'static str; 4] = [
        Self::FOREIGN,
        "localhost.evil.example",
        "shop.example.evil.example",
        "notlocalhost",
    ];
    const MALFORMED: [&'static str; 2] = ["bad host", "user@localhost"];

    fn preview_allowed(port: u16) -> [String; 7] {
        [
            format!("127.0.0.1:{port}"),
            String::from("127.0.0.2"),
            format!("[::1]:{port}"),
            String::from("localhost"),
            format!("shop.localhost:{port}"),
            String::from("SHOP.LocalHost."),
            String::from("shop.example"),
        ]
    }

    async fn start_preview() -> (tempfile::TempDir, u16, tokio::sync::oneshot::Sender<()>) {
        let bundle = tempfile::tempdir().expect("bundle");
        TestSite::write(bundle.path(), "index.html", "<main>Published</main>");
        TestSite::write(
            bundle.path(),
            "manifest.webmanifest",
            r#"{"name":"Shop","start_url":"/","tac":{"origin":"https://shop.example"}}"#,
        );
        let options = PreviewServerOptions {
            port: 0,
            ..PreviewServerOptions::default()
        };
        let server = PreviewServer::bind(bundle.path(), &options)
            .await
            .expect("preview");
        let port = server.address().port();
        let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
        tokio::spawn(server.run_until(async {
            let _stopped = stopped.await;
        }));
        (bundle, port, stop)
    }

    async fn assert_preview_allowed(port: u16) {
        for host in Self::preview_allowed(port) {
            Self::assert_status(&Self::ask(port, "/", &host).await, "200", &host);
        }
    }

    async fn assert_preview_refused(port: u16) {
        for host in Self::PREVIEW_REFUSED {
            Self::assert_refused(&Self::ask(port, "/", host).await, host);
        }
        let with_port = format!("{}:{port}", Self::FOREIGN);
        Self::assert_refused(&Self::ask(port, "/", &with_port).await, &with_port);
    }

    async fn assert_preview_malformed(port: u16) {
        for host in Self::MALFORMED {
            Self::assert_status(&Self::ask(port, "/", host).await, "400", host);
        }
    }
}

#[tokio::test]
async fn the_development_frontend_refuses_foreign_host_names_before_routing() {
    let project = tempfile::tempdir().expect("project");
    HostNames::write_served_project(project.path());
    let server = TestSite::bind(project.path(), &TestSite::options(false))
        .await
        .expect("bind");
    let port = server.address().port();
    let stop = TestSite::serve(server);
    HostNames::assert_allowed_hosts_answer(port).await;
    HostNames::assert_foreign_host_refused_on_every_path(port).await;
    let upgrade = HostNames::upgrade_answer(port).await;
    HostNames::assert_refused(&upgrade, "evil.example (WebSocket upgrade)");
    let _stopped = stop.send(());
}

#[tokio::test]
async fn the_error_page_server_refuses_foreign_host_names() {
    let project = tempfile::tempdir().expect("project");
    TestSite::write(project.path(), "client/pages/view.html", "<broken-view />");
    let options = DevServerOptions {
        port: 0,
        ..DevServerOptions::default()
    };
    let server = ErrorPageServer::bind(project.path(), &options)
        .await
        .expect("error page");
    let port = server.address().port();
    let local = HostNames::ask(port, "/", "localhost").await;
    let foreign = HostNames::ask(port, "/", HostNames::FOREIGN).await;
    server.stop().await;
    HostNames::assert_status(&local, "503", "localhost");
    HostNames::assert_refused(&foreign, HostNames::FOREIGN);
}

#[tokio::test]
async fn the_preview_server_answers_local_names_addresses_and_the_site_origin() {
    let (_bundle, port, stop) = HostNames::start_preview().await;
    HostNames::assert_preview_allowed(port).await;
    let without_host = TestSite::exchange(port, "GET / HTTP/1.0\r\n\r\n").await;
    let _stopped = stop.send(());
    HostNames::assert_status(&without_host, "200", "(none)");
}

#[tokio::test]
async fn the_preview_server_refuses_foreign_and_malformed_host_names() {
    let (_bundle, port, stop) = HostNames::start_preview().await;
    HostNames::assert_preview_refused(port).await;
    HostNames::assert_preview_malformed(port).await;
    let _stopped = stop.send(());
}
