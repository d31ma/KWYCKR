#![allow(clippy::expect_used)]

use super::DevServerOptions;
use super::test_site::TestSite;
use std::path::Path;
use tokio::sync::oneshot;

struct StartedAgain {
    port: u16,
    stop: oneshot::Sender<()>,
}

impl StartedAgain {
    const PAGE: &'static str = "client/pages/view.html";
    const VIEW: &'static str = "client/components/app/view/view.html";
    const NEW_PAGE: &'static str = "client/pages/news/view.html";
    const NEW_VIEW: &'static str = "client/components/app/news/view.html";
    const OUTPUT: &'static str = "web-output";
    const HOST: &'static str = "127.0.0.1";
    const FIRST: &'static str = "<main aria-label=\"W\"><h1>First</h1></main>";
    const SECOND: &'static str = "<main aria-label=\"W\"><h1>Second</h1></main>";
    const NEWS: &'static str = "<main aria-label=\"N\"><h1>News</h1></main>";
    const BROKEN: &'static str = "<main><logic :else>orphan</logic></main>";

    async fn built_project() -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        TestSite::write(root.path(), Self::PAGE, "<app-view />");
        TestSite::write(root.path(), Self::VIEW, Self::FIRST);
        let first = TestSite::bind(root.path(), &Self::options(root.path())).await;
        drop(first.expect("first build"));
        root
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
        Self {
            port: server.address().port(),
            stop: TestSite::serve(server),
        }
    }

    async fn page(&self, path: &str) -> String {
        TestSite::ask(self.port, path, Self::HOST, "Accept: text/html\r\n").await
    }

    fn stop(self) {
        self.stop.send(()).expect("stop signal");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_new_page_asked_for_during_the_first_build_is_found() {
    let root = StartedAgain::built_project().await;
    TestSite::write(root.path(), StartedAgain::NEW_PAGE, "<app-news />");
    TestSite::write(root.path(), StartedAgain::NEW_VIEW, StartedAgain::NEWS);
    let site = StartedAgain::start(root.path()).await;
    let answer = site.page("/news/").await;
    site.stop();
    assert_eq!(TestSite::status(&answer), "200", "{answer}");
    assert!(answer.contains("News"), "{answer}");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_first_answer_after_a_start_shows_the_current_sources() {
    let root = StartedAgain::built_project().await;
    TestSite::write(root.path(), StartedAgain::VIEW, StartedAgain::SECOND);
    let site = StartedAgain::start(root.path()).await;
    let answer = site.page("/").await;
    site.stop();
    assert_eq!(TestSite::status(&answer), "200", "{answer}");
    assert!(answer.contains("Second"), "{answer}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failed_first_build_still_answers_with_the_last_good_page() {
    let root = StartedAgain::built_project().await;
    TestSite::write(root.path(), StartedAgain::VIEW, StartedAgain::BROKEN);
    let site = StartedAgain::start(root.path()).await;
    let answer = site.page("/").await;
    site.stop();
    assert_eq!(TestSite::status(&answer), "200", "{answer}");
    assert!(answer.contains("First"), "{answer}");
}
