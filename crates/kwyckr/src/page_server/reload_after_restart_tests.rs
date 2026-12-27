#![allow(clippy::expect_used)]

use super::HotUpdateHub;
use super::test_site::TestSite;
use super::{DevServerOptions, FrontendServer};
use std::path::Path;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

struct RestartedSite {
    port: u16,
    stop: oneshot::Sender<()>,
    running: JoinHandle<()>,
}

impl RestartedSite {
    const PAGE: &'static str = "client/pages/view.html";
    const VIEW: &'static str = "client/components/app/view/view.html";
    const OUTPUT: &'static str = "web-output";
    const FIRST: &'static str = "<main aria-label=\"W\"><h1>First</h1></main>";
    const SECOND: &'static str = "<main aria-label=\"W\"><h1>Second</h1></main>";
    const THIRD: &'static str = "<main aria-label=\"W\"><h1>Third</h1></main>";
    const BROKEN: &'static str = "<main><logic :else>orphan</logic></main>";
    const GREETING: &'static str = ": connected";
    const FRAME: &'static str = "event: hot";
    const FRAME_END: &'static str = "\n\n";
    const RELOAD: &'static str = r#""kind":"reload""#;
    const UNKNOWN_PAGE: &'static str = "1";
    const LIMIT: Duration = Duration::from_mins(1);

    fn project() -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        TestSite::write(root.path(), Self::PAGE, "<app-view />");
        TestSite::write(root.path(), Self::VIEW, Self::FIRST);
        root
    }

    fn show(root: &Path, view: &str) {
        TestSite::write(root, Self::VIEW, view);
    }

    fn options(root: &Path) -> DevServerOptions {
        DevServerOptions {
            output_directory: root.join(Self::OUTPUT),
            ..TestSite::options(true)
        }
    }

    async fn start(root: &Path) -> Self {
        let server = TestSite::bind(root, &Self::options(root))
            .await
            .expect("bind");
        Self::run(server)
    }

    fn run(server: FrontendServer) -> Self {
        let port = server.address().port();
        let (stop, stopped) = oneshot::channel::<()>();
        let running = tokio::spawn(async move {
            server
                .run_until(async {
                    let _stopped = stopped.await;
                })
                .await
                .expect("clean stop");
        });
        Self {
            port,
            stop,
            running,
        }
    }

    async fn stop(self) {
        self.stop.send(()).expect("stop signal");
        tokio::time::timeout(Self::LIMIT, self.running)
            .await
            .expect("the server stops")
            .expect("server task");
    }

    async fn open_page(&self, last_event_id: Option<&str>) -> (TcpStream, String) {
        let mut stream = TcpStream::connect(("127.0.0.1", self.port))
            .await
            .expect("connect");
        let reconnect =
            last_event_id.map_or_else(String::new, |id| format!("Last-Event-ID: {id}\r\n"));
        let request = format!(
            "GET {} HTTP/1.1\r\nHost: 127.0.0.1\r\nAccept: text/event-stream\r\n{reconnect}\r\n",
            HotUpdateHub::HOT_ENDPOINT
        );
        stream
            .write_all(request.as_bytes())
            .await
            .expect("open the stream");
        let greeting = Self::read_block(&mut stream, Self::GREETING).await;
        (stream, greeting)
    }

    async fn read_block(stream: &mut TcpStream, start: &str) -> String {
        let mut received = Vec::new();
        tokio::time::timeout(Self::LIMIT, async {
            let mut chunk = [0_u8; 4_096];
            while !Self::holds_block(&received, start) {
                let count = stream.read(&mut chunk).await.expect("stream read");
                assert_ne!(count, 0, "the stream closed before {start}");
                received.extend_from_slice(&chunk[..count]);
            }
        })
        .await
        .expect("a stream block within the limit");
        String::from_utf8_lossy(&received).into_owned()
    }

    fn holds_block(received: &[u8], start: &str) -> bool {
        let text = String::from_utf8_lossy(received);
        text.split_once(start)
            .is_some_and(|(_before, after)| after.contains(Self::FRAME_END))
    }

    async fn next_frame(stream: &mut TcpStream) -> String {
        Self::read_block(stream, Self::FRAME).await
    }

    fn last_id(received: &str) -> Option<String> {
        let mut ids = received
            .lines()
            .filter_map(|line| line.strip_prefix("id: "));
        ids.next_back().map(String::from)
    }

    async fn wait_for_the_first_build(&self) {
        let (mut other_page, greeting) = self.open_page(Some(Self::UNKNOWN_PAGE)).await;
        let _frame = Self::frame_after(greeting, &mut other_page).await;
    }

    async fn frame_after(greeting: String, stream: &mut TcpStream) -> String {
        if greeting.contains(Self::FRAME) {
            return greeting;
        }
        Self::next_frame(stream).await
    }

    async fn first_update_after_an_edit(&self, root: &Path, id: &str) -> String {
        let (mut page, greeting) = self.open_page(Some(id)).await;
        self.wait_for_the_first_build().await;
        Self::show(root, Self::THIRD);
        let received = Self::frame_after(greeting, &mut page).await;
        let (_before, frame) = received.split_once(Self::FRAME).expect("a hot update");
        let first = frame.split(Self::FRAME_END).next();
        first.map(String::from).expect("the first hot update")
    }

    async fn page_id_after_an_update(root: &Path) -> String {
        let site = Self::start(root).await;
        let (mut page, _greeting) = site.open_page(None).await;
        Self::show(root, Self::SECOND);
        let frame = Self::next_frame(&mut page).await;
        drop(page);
        site.stop().await;
        Self::last_id(&frame).expect("a hot update has an id")
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_restart_without_a_change_does_not_reload_an_open_page() {
    let root = RestartedSite::project();
    let id = RestartedSite::page_id_after_an_update(root.path()).await;
    let site = RestartedSite::start(root.path()).await;
    let frame = site.first_update_after_an_edit(root.path(), &id).await;
    site.stop().await;
    assert!(
        frame.contains(RestartedSite::VIEW),
        "the restart reloaded the page before a file changed: {frame}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_page_that_returns_after_the_first_build_does_not_reload_without_a_change() {
    let root = RestartedSite::project();
    let id = RestartedSite::page_id_after_an_update(root.path()).await;
    let site = RestartedSite::start(root.path()).await;
    site.wait_for_the_first_build().await;
    let frame = site.first_update_after_an_edit(root.path(), &id).await;
    site.stop().await;
    assert!(
        frame.contains(RestartedSite::VIEW),
        "the restart reloaded the page before a file changed: {frame}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_change_while_the_server_is_stopped_reloads_an_open_page() {
    let root = RestartedSite::project();
    let id = RestartedSite::page_id_after_an_update(root.path()).await;
    RestartedSite::show(root.path(), RestartedSite::THIRD);
    let site = RestartedSite::start(root.path()).await;
    let (mut page, greeting) = site.open_page(Some(&id)).await;
    let received = RestartedSite::frame_after(greeting, &mut page).await;
    drop(page);
    site.stop().await;
    assert!(received.contains(RestartedSite::RELOAD), "{received}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_page_without_an_update_still_learns_its_build_from_the_greeting() {
    let root = RestartedSite::project();
    let site = RestartedSite::start(root.path()).await;
    let (page, greeting) = site.open_page(None).await;
    drop(page);
    site.stop().await;
    let id = RestartedSite::last_id(&greeting).expect("the greeting has an id");
    RestartedSite::show(root.path(), RestartedSite::SECOND);
    let changed = RestartedSite::start(root.path()).await;
    let (mut page, greeting) = changed.open_page(Some(&id)).await;
    let received = RestartedSite::frame_after(greeting, &mut page).await;
    drop(page);
    changed.stop().await;
    assert!(received.contains(RestartedSite::RELOAD), "{received}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_page_that_shows_a_problem_reloads_after_the_restart() {
    let root = RestartedSite::project();
    let site = RestartedSite::start(root.path()).await;
    let (mut page, _greeting) = site.open_page(None).await;
    RestartedSite::show(root.path(), RestartedSite::BROKEN);
    let problem = RestartedSite::next_frame(&mut page).await;
    drop(page);
    site.stop().await;
    let id = RestartedSite::last_id(&problem).expect("a problem has an id");
    RestartedSite::show(root.path(), RestartedSite::FIRST);
    let repaired = RestartedSite::start(root.path()).await;
    let (mut page, greeting) = repaired.open_page(Some(&id)).await;
    let received = RestartedSite::frame_after(greeting, &mut page).await;
    drop(page);
    repaired.stop().await;
    assert!(received.contains(RestartedSite::RELOAD), "{received}");
}
