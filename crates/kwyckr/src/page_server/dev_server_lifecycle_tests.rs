#![allow(clippy::expect_used)]

use super::test_site::TestSite;
use super::{DevServerOptions, FrontendServer, HotUpdateHub, StaticFiles};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

struct DevServerLifecycle;

impl DevServerLifecycle {
    const HOST: &'static str = "127.0.0.1";
    const PAGE: &'static str = "client/pages/view.html";
    const VIEW: &'static str = "client/components/app/view/view.html";
    const VIEW_TAG: &'static str = "<app-view />";
    const OUTPUT: &'static str = "web-output";
    const INDEX: &'static str = "index.html";
    const CONNECTED: &'static str = ": connected";
    const EVENT_STREAM: &'static str = "content-type: text/event-stream";
    const NOT_FOUND: &'static str = "404";
    const STREAM_LIMIT: Duration = Duration::from_secs(30);
    const STOP_LIMIT: Duration = Duration::from_secs(5);
    const SETTLE: Duration = Duration::from_millis(500);
    const DROP_SETTLE: Duration = Duration::from_millis(1_500);
    const POLL: Duration = Duration::from_millis(250);
    const POLL_COUNT: usize = 60;
    const ROOT: &'static str = "/";
    const FIRST: &'static str = "<main aria-label=\"W\"><h1>First</h1></main>";
    const SECOND: &'static str = "Second";
    #[cfg(unix)]
    const PLANTED: &'static str = "PLANTED";
    #[cfg(unix)]
    const MISSING_BACKEND: &'static str = "Start the backend first.";

    fn project(view: &str) -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        TestSite::write(root.path(), Self::PAGE, Self::VIEW_TAG);
        TestSite::write(root.path(), Self::VIEW, view);
        root
    }

    fn options(root: &Path, watch: bool) -> DevServerOptions {
        DevServerOptions {
            output_directory: root.join(Self::OUTPUT),
            ..TestSite::options(watch)
        }
    }

    async fn bind(root: &Path, watch: bool) -> FrontendServer {
        TestSite::bind(root, &Self::options(root, watch))
            .await
            .expect("bind")
    }

    #[cfg(unix)]
    fn links() -> super::FrontendLinks {
        super::FrontendLinks {
            backend: None,
            discovery: std::sync::Arc::new(TestSite),
            absence: super::BackendAbsence::Missing {
                hint: String::from(Self::MISSING_BACKEND),
            },
        }
    }

    fn output_page(server: &FrontendServer, page: &str) -> PathBuf {
        server
            .build()
            .expect("initial build")
            .output_directory()
            .join(page)
    }

    fn run(server: FrontendServer) -> (oneshot::Sender<()>, JoinHandle<()>) {
        let (stop, stopped) = oneshot::channel::<()>();
        let running = tokio::spawn(async move {
            server
                .run_until(async {
                    let _stopped = stopped.await;
                })
                .await
                .expect("clean stop");
        });
        (stop, running)
    }

    async fn stop(stop: oneshot::Sender<()>, running: JoinHandle<()>) {
        stop.send(()).expect("stop signal");
        tokio::time::timeout(Self::STOP_LIMIT, running)
            .await
            .expect("the server stops within the bound")
            .expect("server task");
    }

    async fn get(port: u16, path: &str) -> String {
        TestSite::ask(port, path, Self::HOST, "").await
    }

    async fn open_hot_stream(port: u16) -> (TcpStream, String) {
        let mut stream = TcpStream::connect((Self::HOST, port))
            .await
            .expect("connect hot stream");
        let request = format!(
            "GET {} HTTP/1.1\r\nHost: {}\r\nAccept: text/event-stream\r\n\r\n",
            HotUpdateHub::HOT_ENDPOINT,
            Self::HOST
        );
        stream
            .write_all(request.as_bytes())
            .await
            .expect("open hot stream");
        let connected = Self::read_until(&mut stream, Self::CONNECTED).await;
        (stream, connected)
    }

    async fn read_until(stream: &mut TcpStream, needle: &str) -> String {
        let mut received = Vec::new();
        tokio::time::timeout(Self::STREAM_LIMIT, async {
            let mut chunk = [0_u8; 4_096];
            while !String::from_utf8_lossy(&received).contains(needle) {
                let count = stream.read(&mut chunk).await.expect("stream read");
                assert_ne!(count, 0, "the stream closed before {needle}");
                received.extend_from_slice(&chunk[..count]);
            }
        })
        .await
        .expect("stream event within the deadline");
        String::from_utf8_lossy(&received).into_owned()
    }

    async fn read_to_close(stream: &mut TcpStream) -> usize {
        let mut rest = Vec::new();
        tokio::time::timeout(Self::STOP_LIMIT, stream.read_to_end(&mut rest))
            .await
            .expect("the stream closes within the stop bound")
            .unwrap_or_default()
    }

    async fn page_after_rebuild(port: u16, expected: &str) -> String {
        let mut page = Self::get(port, Self::ROOT).await;
        let mut tries = 0;
        while !page.contains(expected) && tries < Self::POLL_COUNT {
            tokio::time::sleep(Self::POLL).await;
            page = Self::get(port, Self::ROOT).await;
            tries += 1;
        }
        page
    }

    fn mark() -> String {
        let marked = StaticFiles::inject_live_reload("<body>", "");
        marked.trim_end_matches('>').to_owned()
    }

    fn mark_name() -> String {
        let mark = Self::mark();
        let attribute = mark.trim_start_matches("<body ");
        attribute
            .split_once('=')
            .map(|(name, _value)| name.to_owned())
            .expect("the mark is a name and a value")
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stop_closes_an_open_hot_update_stream_within_the_bound() {
    let root = DevServerLifecycle::project("<main>Streams</main>");
    let server = DevServerLifecycle::bind(root.path(), true).await;
    let port = server.address().port();
    let (stop, running) = DevServerLifecycle::run(server);
    let (mut hot, connected) = DevServerLifecycle::open_hot_stream(port).await;
    assert!(
        connected.contains(DevServerLifecycle::EVENT_STREAM),
        "{connected}"
    );
    DevServerLifecycle::stop(stop, running).await;
    let _rest = DevServerLifecycle::read_to_close(&mut hot).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_watching_server_serves_the_hot_update_client_and_its_stream() {
    let root = DevServerLifecycle::project(DevServerLifecycle::FIRST);
    let server = DevServerLifecycle::bind(root.path(), true).await;
    let port = server.address().port();
    let (stop, running) = DevServerLifecycle::run(server);
    let first = DevServerLifecycle::get(port, DevServerLifecycle::ROOT).await;
    let client = DevServerLifecycle::get(port, HotUpdateHub::LIVE_SCRIPT_ENDPOINT).await;
    let (_hot, connected) = DevServerLifecycle::open_hot_stream(port).await;
    DevServerLifecycle::stop(stop, running).await;
    assert!(first.contains("First"), "{first}");
    assert!(
        first.contains(HotUpdateHub::LIVE_SCRIPT_ENDPOINT),
        "{first}"
    );
    assert!(!first.contains("<script>let seen"), "{first}");
    assert!(client.contains("new EventSource(endpoint)"), "{client}");
    assert!(client.contains("updateIslands"), "{client}");
    assert!(client.contains("replaceStyles"), "{client}");
    assert!(client.contains("tac.hotUpdate"), "{client}");
    assert!(
        client.contains(HotUpdateHub::DIAGNOSTICS_ENDPOINT),
        "{client}"
    );
    assert!(!client.contains("DOMParser"), "{client}");
    assert!(!client.contains("setInterval("), "{client}");
    assert!(
        connected.contains(DevServerLifecycle::EVENT_STREAM),
        "{connected}"
    );
    assert!(connected.contains("x-accel-buffering: no"), "{connected}");
}

#[tokio::test(flavor = "multi_thread")]
async fn watching_rebuilds_and_survives_a_broken_source() {
    let root = DevServerLifecycle::project(DevServerLifecycle::FIRST);
    let server = DevServerLifecycle::bind(root.path(), true).await;
    let port = server.address().port();
    let output = DevServerLifecycle::output_page(&server, DevServerLifecycle::INDEX);
    let (stop, running) = DevServerLifecycle::run(server);
    let (mut hot, _connected) = DevServerLifecycle::open_hot_stream(port).await;
    let before = DevServerLifecycle::get(port, HotUpdateHub::LIVE_ENDPOINT).await;
    TestSite::write(
        root.path(),
        DevServerLifecycle::VIEW,
        "<main aria-label=\"W\"><h1>Second</h1></main>",
    );
    let reloaded = DevServerLifecycle::read_until(&mut hot, r#""kind":"reload""#).await;
    let rebuilt = DevServerLifecycle::page_after_rebuild(port, DevServerLifecycle::SECOND).await;
    let after = DevServerLifecycle::get(port, HotUpdateHub::LIVE_ENDPOINT).await;
    TestSite::write(
        root.path(),
        DevServerLifecycle::VIEW,
        "<main><logic :else>orphan</logic></main>",
    );
    let diagnostics = DevServerLifecycle::read_until(&mut hot, r#""kind":"diagnostics""#).await;
    let shown = DevServerLifecycle::get(port, HotUpdateHub::DIAGNOSTICS_ENDPOINT).await;
    let survived = DevServerLifecycle::get(port, DevServerLifecycle::ROOT).await;
    drop(hot);
    DevServerLifecycle::stop(stop, running).await;
    let settled = std::fs::read(&output).expect("settled output");
    TestSite::write(
        root.path(),
        DevServerLifecycle::VIEW,
        "<main aria-label=\"W\"><h1>After stop</h1></main>",
    );
    tokio::time::sleep(DevServerLifecycle::SETTLE).await;
    assert!(reloaded.contains("event: hot"), "{reloaded}");
    assert!(!reloaded.contains("event: diagnostics"), "{reloaded}");
    assert!(reloaded.contains(DevServerLifecycle::VIEW), "{reloaded}");
    assert!(
        rebuilt.contains(DevServerLifecycle::SECOND),
        "watch never rebuilt: {rebuilt}"
    );
    assert_ne!(before, after, "the live generation stalled");
    assert!(
        diagnostics.contains(r#""contract_version":2"#),
        "{diagnostics}"
    );
    assert!(diagnostics.contains("KW"), "{diagnostics}");
    assert!(shown.contains("\"code\":\"KW"), "{shown}");
    assert!(
        survived.contains(DevServerLifecycle::SECOND),
        "a failed rebuild broke the site"
    );
    assert_eq!(
        std::fs::read(&output).expect("output after stop"),
        settled,
        "the watcher rebuilt after the server stopped"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn without_watch_the_server_serves_documents_untouched() {
    let root = DevServerLifecycle::project("<main aria-label=\"P\"><h1>Plain</h1></main>");
    let server = DevServerLifecycle::bind(root.path(), false).await;
    let port = server.address().port();
    let (stop, running) = DevServerLifecycle::run(server);
    let document = DevServerLifecycle::get(port, DevServerLifecycle::ROOT).await;
    let hot = DevServerLifecycle::get(port, HotUpdateHub::HOT_ENDPOINT).await;
    let live = DevServerLifecycle::get(port, HotUpdateHub::LIVE_ENDPOINT).await;
    let script = DevServerLifecycle::get(port, HotUpdateHub::LIVE_SCRIPT_ENDPOINT).await;
    let shown = DevServerLifecycle::get(port, HotUpdateHub::DIAGNOSTICS_ENDPOINT).await;
    DevServerLifecycle::stop(stop, running).await;
    assert!(document.contains("Plain"), "{document}");
    assert!(
        !document.contains(HotUpdateHub::LIVE_SCRIPT_ENDPOINT),
        "{document}"
    );
    assert!(
        !document.contains(&DevServerLifecycle::mark_name()),
        "{document}"
    );
    assert_eq!(
        TestSite::status(&hot),
        DevServerLifecycle::NOT_FOUND,
        "{hot}"
    );
    assert_eq!(
        TestSite::status(&live),
        DevServerLifecycle::NOT_FOUND,
        "{live}"
    );
    assert_eq!(
        TestSite::status(&script),
        DevServerLifecycle::NOT_FOUND,
        "{script}"
    );
    assert_eq!(
        TestSite::status(&shown),
        DevServerLifecycle::NOT_FOUND,
        "{shown}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_development_server_marks_every_document_and_a_bundle_never_does() {
    let root = tempfile::tempdir().expect("project");
    TestSite::write(root.path(), DevServerLifecycle::PAGE, "<mark-home />");
    TestSite::write(
        root.path(),
        "client/pages/about/view.html",
        "<mark-about />",
    );
    TestSite::write(
        root.path(),
        "client/components/mark/home/view.html",
        "<main aria-label=\"Home\"><h1>Home</h1></main>",
    );
    TestSite::write(
        root.path(),
        "client/components/mark/about/view.html",
        "<main aria-label=\"About\"><h1>About</h1></main>",
    );
    let server = DevServerLifecycle::bind(root.path(), true).await;
    let port = server.address().port();
    let bundled_home = DevServerLifecycle::output_page(&server, DevServerLifecycle::INDEX);
    let bundled_about = DevServerLifecycle::output_page(&server, "about/index.html");
    let (stop, running) = DevServerLifecycle::run(server);
    let home = DevServerLifecycle::get(port, DevServerLifecycle::ROOT).await;
    let about = DevServerLifecycle::get(port, "/about/").await;
    DevServerLifecycle::stop(stop, running).await;
    let mark = DevServerLifecycle::mark();
    let name = DevServerLifecycle::mark_name();
    let bundled_home = std::fs::read_to_string(bundled_home).expect("bundled home");
    let bundled_about = std::fs::read_to_string(bundled_about).expect("bundled about");
    assert!(home.contains(&mark), "{home}");
    assert!(about.contains(&mark), "{about}");
    assert!(!bundled_home.contains(&name), "{bundled_home}");
    assert!(!bundled_about.contains(&name), "{bundled_about}");
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn startup_serves_the_project_snapshot_it_was_bound_with() {
    let workspace = tempfile::tempdir().expect("workspace");
    let authored = workspace.path().join("project");
    TestSite::write(&authored, DevServerLifecycle::PAGE, "<test-owned />");
    TestSite::write(
        &authored,
        "client/components/test/owned/view.html",
        "<main><h1>Owned startup page</h1></main>",
    );
    let project = crate::ProjectDiscovery::discover(&authored).expect("owned snapshot");
    std::fs::rename(&authored, workspace.path().join("original")).expect("move authored root");
    TestSite::write(&authored, DevServerLifecycle::PAGE, "<test-planted />");
    TestSite::write(
        &authored,
        "client/components/test/planted/view.html",
        "<main><h1>PLANTED startup page</h1></main>",
    );
    let options = DevServerLifecycle::options(workspace.path(), false);
    let application = project
        .load_application_for_server(&yckr_source::application::ServerOverrides {
            host: Some(options.host.into()),
            port: Some(options.port),
            ..yckr_source::application::ServerOverrides::default()
        })
        .expect("application");
    let server = FrontendServer::bind(
        &project,
        &options,
        &application,
        DevServerLifecycle::links(),
    )
    .await
    .expect("bind from the snapshot");
    let port = server.address().port();
    let (stop, running) = DevServerLifecycle::run(server);
    let page = DevServerLifecycle::get(port, DevServerLifecycle::ROOT).await;
    DevServerLifecycle::stop(stop, running).await;
    assert!(page.contains("Owned startup page"), "{page}");
    assert!(!page.contains(DevServerLifecycle::PLANTED), "{page}");
}

#[tokio::test(flavor = "multi_thread")]
async fn dropping_a_bound_server_starts_no_watcher_rebuild() {
    let root = DevServerLifecycle::project("<main><h1>Before drop</h1></main>");
    let server = DevServerLifecycle::bind(root.path(), true).await;
    let output = DevServerLifecycle::output_page(&server, DevServerLifecycle::INDEX);
    let published = std::fs::read(&output).expect("initial output");
    drop(server);
    TestSite::write(
        root.path(),
        DevServerLifecycle::VIEW,
        "<main><h1>PLANTED after drop</h1></main>",
    );
    tokio::time::sleep(DevServerLifecycle::DROP_SETTLE).await;
    assert_eq!(
        std::fs::read(&output).expect("output after drop"),
        published,
        "a dropped bound server kept a watcher rebuild alive"
    );
}
