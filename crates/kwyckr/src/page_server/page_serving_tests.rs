#![allow(clippy::expect_used)]

use super::{PreviewServer, PreviewServerOptions, StaticFiles};
use axum::body::{Body, Bytes, to_bytes};
use axum::http::Request;
use std::fs;
use tower_http::services::ServeDir;

async fn generated_body(files: &ServeDir, patterns: &[String], uri: &str) -> Bytes {
    let request = Request::builder()
        .uri(uri)
        .body(Body::empty())
        .expect("request");
    let response = StaticFiles::serve(files, patterns, request)
        .await
        .expect("response");
    to_bytes(response.into_body(), 1024).await.expect("body")
}

#[tokio::test]
async fn generated_assets_take_precedence_over_dynamic_page_patterns() {
    let root = tempfile::tempdir().expect("bundle");
    fs::create_dir_all(root.path().join("docs/_topic")).expect("dynamic directory");
    fs::write(
        root.path().join("docs/_topic/index.html"),
        "<main>Dynamic topic</main>",
    )
    .expect("dynamic page");
    fs::write(
        root.path().join("docs/client.js"),
        "document.title = 'Static client';",
    )
    .expect("static asset");
    let files = ServeDir::new(root.path()).append_index_html_on_directories(true);
    let patterns = vec![String::from("/docs/_topic")];

    let asset = generated_body(&files, &patterns, "/docs/client.js").await;
    assert_eq!(asset, "document.title = 'Static client';");
    let dynamic = generated_body(&files, &patterns, "/docs/introduction").await;
    assert_eq!(dynamic, "<main>Dynamic topic</main>");
}

#[tokio::test]
async fn preview_serves_existing_output_without_rebuilding_it() {
    let root = tempfile::tempdir().expect("bundle");
    let index = root.path().join("index.html");
    fs::write(&index, "<main>Published</main>").expect("output");
    let before = fs::read(&index).expect("before");
    let options = PreviewServerOptions {
        port: 0,
        ..PreviewServerOptions::default()
    };
    let server = PreviewServer::bind(root.path(), &options)
        .await
        .expect("preview");
    assert_eq!(server.root(), root.path());
    assert_ne!(server.address().port(), 0);
    assert_eq!(fs::read(&index).expect("after"), before);
    server.run_until(async {}).await.expect("clean shutdown");
}
