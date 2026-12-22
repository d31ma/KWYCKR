#![allow(clippy::expect_used)]

use super::test_site::TestSite;
use super::{PreviewServer, PreviewServerOptions};
use crate::{BuildOptions, WebCompiler};
use std::path::Path;
use tokio::sync::oneshot;

struct AssetCaching;

impl AssetCaching {
    const RUNTIME: &'static str = "/.tachyon/tac-client.js";
    const STYLESHEET: &'static str = "/.tachyon/components.css";
    const HOST: &'static str = "127.0.0.1";
    const REVALIDATE: &'static str = "no-cache";
    const NOT_STORED: &'static str = "no-store";
    const CACHE_CONTROL: &'static str = "cache-control";
    const BROTLI: &'static str = "Accept-Encoding: br\r\n";
    const PAGE: &'static str = "client/pages/view.html";
    const LATER_PAGE: &'static str = "client/pages/later/view.html";
    const PAGE_TEXT: &'static str = "<offline-view />";
    const LATER_PATH: &'static str = "/later/";
    const LISTED: [&'static str; 4] = [Self::RUNTIME, Self::STYLESHEET, "/", "/index.html"];
    const WATCHED: [&'static str; 2] = [Self::RUNTIME, "/"];
    const REFUSED: [(&'static str, &'static str); 6] = [
        (Self::RUNTIME, "Authorization: Bearer test-only\r\n"),
        (Self::RUNTIME, "Cookie: session=test-only\r\n"),
        ("/.tachyon/tac-client.js?build=2", ""),
        ("/tachyon-sw.js", ""),
        ("/.tachyon/build-state.json", ""),
        ("/missing.js", ""),
    ];

    fn write_pages(root: &Path) {
        TestSite::write(root, Self::PAGE, Self::PAGE_TEXT);
        TestSite::write(
            root,
            "client/components/offline/view/view.html",
            "<main><h1 id=\"title\">Offline</h1></main>",
        );
        TestSite::write(
            root,
            "client/components/offline/view/view.css",
            "#title { color: green }",
        );
    }

    async fn exchange(port: u16, path: &str, headers: &str) -> String {
        TestSite::ask(port, path, Self::HOST, headers).await
    }

    fn cache_control(answer: &str) -> Option<String> {
        TestSite::header(answer, Self::CACHE_CONTROL)
    }

    fn assert_revalidated(answer: &str, label: &str) {
        assert_eq!(TestSite::status(answer), "200", "{label}: {answer}");
        assert_eq!(
            Self::cache_control(answer).as_deref(),
            Some(Self::REVALIDATE),
            "{label}"
        );
        let vary = TestSite::header(answer, "vary").unwrap_or_default();
        assert!(
            vary.is_empty() || vary.eq_ignore_ascii_case("accept-encoding"),
            "{label} varies only by encoding: {vary}"
        );
    }

    fn assert_not_stored(answer: &str, label: &str) {
        assert_eq!(
            Self::cache_control(answer).as_deref(),
            Some(Self::NOT_STORED),
            "{label}: {answer}"
        );
    }

    async fn assert_listed_files_are_revalidated(port: u16) {
        for path in Self::LISTED {
            Self::assert_revalidated(&Self::exchange(port, path, "").await, path);
        }
        let compressed = Self::exchange(port, Self::RUNTIME, Self::BROTLI).await;
        Self::assert_revalidated(&compressed, "a precompressed runtime");
        let tag = TestSite::header(&compressed, "etag").expect("the runtime has an entity tag");
        let unchanged = Self::exchange(
            port,
            Self::RUNTIME,
            &format!("{}If-None-Match: {tag}\r\n", Self::BROTLI),
        )
        .await;
        assert_eq!(TestSite::status(&unchanged), "304", "{unchanged}");
        assert_eq!(
            Self::cache_control(&unchanged).as_deref(),
            Some(Self::REVALIDATE)
        );
    }

    async fn assert_private_or_unlisted_answers_are_not_stored(port: u16) {
        for (path, headers) in Self::REFUSED {
            let label = format!("{path} {headers}");
            Self::assert_not_stored(&Self::exchange(port, path, headers).await, &label);
        }
    }

    async fn assert_watched_answers_are_not_stored(port: u16) {
        for path in Self::WATCHED {
            Self::assert_not_stored(&Self::exchange(port, path, "").await, path);
        }
    }

    async fn frontend(root: &Path, watch: bool) -> (u16, oneshot::Sender<()>) {
        let server = TestSite::bind(root, &TestSite::options(watch))
            .await
            .expect("frontend");
        let port = server.address().port();
        (port, TestSite::serve(server))
    }

    async fn preview(bundle: &Path) -> (u16, oneshot::Sender<()>) {
        let options = PreviewServerOptions {
            port: 0,
            ..PreviewServerOptions::default()
        };
        let server = PreviewServer::bind(bundle, &options)
            .await
            .expect("preview");
        let port = server.address().port();
        let (stop, stopped) = oneshot::channel::<()>();
        tokio::spawn(server.run_until(async {
            let _stopped = stopped.await;
        }));
        (port, stop)
    }

    fn build_options(root: &Path) -> BuildOptions {
        BuildOptions {
            output_directory: root.join("dist"),
            ..BuildOptions::default()
        }
    }
}

#[tokio::test]
async fn the_frontend_server_lets_the_worker_keep_only_listed_public_build_files() {
    let root = tempfile::tempdir().expect("project");
    AssetCaching::write_pages(root.path());
    let (port, stop) = AssetCaching::frontend(root.path(), false).await;
    AssetCaching::assert_listed_files_are_revalidated(port).await;
    AssetCaching::assert_private_or_unlisted_answers_are_not_stored(port).await;
    let _stopped = stop.send(());
}

#[tokio::test]
async fn the_watching_development_server_stores_nothing() {
    let root = tempfile::tempdir().expect("project");
    AssetCaching::write_pages(root.path());
    let (port, stop) = AssetCaching::frontend(root.path(), true).await;
    AssetCaching::assert_watched_answers_are_not_stored(port).await;
    let _stopped = stop.send(());
}

#[tokio::test]
async fn the_preview_server_follows_the_asset_table_of_the_current_bundle() {
    let root = tempfile::tempdir().expect("project");
    AssetCaching::write_pages(root.path());
    let options = AssetCaching::build_options(root.path());
    let built = WebCompiler::build_async(root.path(), &options)
        .await
        .expect("first build");
    let (port, stop) = AssetCaching::preview(built.output_directory()).await;
    AssetCaching::assert_listed_files_are_revalidated(port).await;
    AssetCaching::assert_private_or_unlisted_answers_are_not_stored(port).await;
    AssetCaching::assert_not_stored(
        &AssetCaching::exchange(port, AssetCaching::LATER_PATH, "").await,
        "a page not built yet",
    );
    TestSite::write(
        root.path(),
        AssetCaching::LATER_PAGE,
        AssetCaching::PAGE_TEXT,
    );
    WebCompiler::build_async(root.path(), &options)
        .await
        .expect("second build");
    AssetCaching::assert_revalidated(
        &AssetCaching::exchange(port, AssetCaching::LATER_PATH, "").await,
        "a page added by a rebuild",
    );
    let _stopped = stop.send(());
}
