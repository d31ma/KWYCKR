#![allow(clippy::expect_used)]

use super::recording_backend::RecordingBackend;
use super::test_site::TestSite;
use axum::Router;
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS};
use axum::routing::get;
use std::path::Path;

struct FramingSite;

impl FramingSite {
    const CONTROLLER_PATH: &'static str = "server/controllers/FilesController.js";
    const CONTROLLER: &'static str = "@RequestRoute('/files')\n@Public\nexport class FilesController {\n  @GetRoute('/{key...}')\n  @FileAnswer('documents')\n  getFile(@FromPath key) {\n    return key\n  }\n}\n";
    const DATA_PATH: &'static str = "server/controllers/DataController.js";
    const DATA: &'static str = "@RequestRoute('/data')\n@Public\nexport class DataController {\n  @GetRoute\n  getData() {\n    return { ready: true }\n  }\n}\n";
    const EVENTS_PATH: &'static str = "server/controllers/EventsController.js";
    const EVENTS: &'static str = "@RequestRoute('/events')\n@Public\nexport class EventsController {\n  @GetRoute\n  getEvents() {\n    return []\n  }\n}\n";
    const MANIFEST_PATH: &'static str = "client/manifest.json";
    const OPT_IN: &'static str = "{\"tac\":{\"frames\":{\"files\":[\"documents\"]}}}";
    const OTHER_STORE: &'static str = "{\"tac\":{\"frames\":{\"files\":[\"pictures\"]}}}";
    const FILE: &'static str = "/files/report.pdf";
    const ATTACHED: &'static str = "/files/attached.pdf";
    const DATA_ROUTE: &'static str = "/data";
    const EVENTS_ROUTE: &'static str = "/events";
    const PAGE: &'static str = "/";
    const HOST: &'static str = "localhost";
    const API: &'static str = "Accept: application/json\r\nSec-Fetch-Mode: cors\r\n";
    const NAVIGATION: &'static str = "Accept: text/html\r\nSec-Fetch-Mode: navigate\r\n";
    const PDF: &'static str =
        "%PDF-1.4\n1 0 obj << /Type /Catalog >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF\n";
    const DENY: &'static str = "DENY";
    const SAME_ORIGIN: &'static str = "SAMEORIGIN";
    const NO_ANCESTORS: &'static str = "frame-ancestors 'none'";
    const SELF_ANCESTORS: &'static str = "frame-ancestors 'self'";

    fn backend() -> Router {
        Router::new()
            .route("/files/report.pdf", get(|| async { Self::file() }))
            .route("/files/attached.pdf", get(|| async { Self::attached() }))
            .route(
                "/data",
                get(|| async { ([(CONTENT_TYPE, "application/json")], "{}") }),
            )
            .route(
                "/events",
                get(|| async { ([(CONTENT_TYPE, "text/event-stream")], "data: one\n\n") }),
            )
    }

    fn file() -> ([(axum::http::HeaderName, &'static str); 3], &'static str) {
        (
            [
                (CONTENT_TYPE, "application/pdf"),
                (CONTENT_DISPOSITION, "inline; filename=\"report.pdf\""),
                (X_CONTENT_TYPE_OPTIONS, "nosniff"),
            ],
            Self::PDF,
        )
    }

    fn attached() -> ([(axum::http::HeaderName, &'static str); 3], &'static str) {
        (
            [
                (CONTENT_TYPE, "application/pdf"),
                (CONTENT_DISPOSITION, "attachment; filename=\"attached.pdf\""),
                (X_CONTENT_TYPE_OPTIONS, "nosniff"),
            ],
            Self::PDF,
        )
    }

    async fn attachment_answer() -> String {
        let root = tempfile::tempdir().expect("project");
        Self::write(root.path(), Some(Self::OPT_IN));
        let link = RecordingBackend::start(Self::backend()).await;
        let (port, stop) = RecordingBackend::serve_site(root.path(), false, link).await;
        let answer = TestSite::ask(port, Self::ATTACHED, Self::HOST, Self::API).await;
        let _stopped = stop.send(());
        answer
    }

    fn write(root: &Path, manifest: Option<&str>) {
        RecordingBackend::write_page(root);
        TestSite::write(root, Self::CONTROLLER_PATH, Self::CONTROLLER);
        TestSite::write(root, Self::DATA_PATH, Self::DATA);
        TestSite::write(root, Self::EVENTS_PATH, Self::EVENTS);
        if let Some(manifest) = manifest {
            TestSite::write(root, Self::MANIFEST_PATH, manifest);
        }
    }

    async fn answers(manifest: Option<&str>) -> [String; 4] {
        let root = tempfile::tempdir().expect("project");
        Self::write(root.path(), manifest);
        let link = RecordingBackend::start(Self::backend()).await;
        let (port, stop) = RecordingBackend::serve_site(root.path(), false, link).await;
        let file = TestSite::ask(port, Self::FILE, Self::HOST, Self::API).await;
        let data = TestSite::ask(port, Self::DATA_ROUTE, Self::HOST, Self::API).await;
        let events = TestSite::ask(port, Self::EVENTS_ROUTE, Self::HOST, Self::API).await;
        let page = TestSite::ask(port, Self::PAGE, Self::HOST, Self::NAVIGATION).await;
        let _stopped = stop.send(());
        [file, data, events, page]
    }

    fn frame_option(answer: &str) -> String {
        TestSite::header(answer, "x-frame-options").expect("x-frame-options")
    }

    fn policy(answer: &str) -> String {
        TestSite::header(answer, "content-security-policy").expect("content-security-policy")
    }

    fn assert_denied(answer: &str) {
        assert_eq!(Self::frame_option(answer), Self::DENY, "{answer}");
        assert!(
            Self::policy(answer).contains(Self::NO_ANCESTORS),
            "{answer}"
        );
    }
}

#[tokio::test]
async fn without_the_setting_every_answer_refuses_all_frames() {
    let [file, data, events, page] = FramingSite::answers(None).await;
    FramingSite::assert_denied(&file);
    FramingSite::assert_denied(&data);
    FramingSite::assert_denied(&events);
    FramingSite::assert_denied(&page);
}

#[tokio::test]
async fn a_listed_file_answer_allows_same_origin_frames_only() {
    let [file, ..] = FramingSite::answers(Some(FramingSite::OPT_IN)).await;
    assert_eq!(TestSite::status(&file), RecordingBackend::OK, "{file}");
    assert_eq!(FramingSite::frame_option(&file), FramingSite::SAME_ORIGIN);
    let policy = FramingSite::policy(&file);
    assert!(policy.contains(FramingSite::SELF_ANCESTORS), "{policy}");
    assert!(!policy.contains(FramingSite::NO_ANCESTORS), "{policy}");
    assert_eq!(
        TestSite::header(&file, "x-content-type-options").as_deref(),
        Some("nosniff")
    );
}

#[tokio::test]
async fn with_the_setting_other_answers_still_refuse_all_frames() {
    let [_, data, events, page] = FramingSite::answers(Some(FramingSite::OPT_IN)).await;
    FramingSite::assert_denied(&data);
    FramingSite::assert_denied(&events);
    FramingSite::assert_denied(&page);
}

#[tokio::test]
async fn a_file_answer_of_an_unlisted_store_refuses_all_frames() {
    let [file, ..] = FramingSite::answers(Some(FramingSite::OTHER_STORE)).await;
    FramingSite::assert_denied(&file);
}

#[tokio::test]
async fn a_listed_file_sent_as_an_attachment_refuses_all_frames() {
    let answer = FramingSite::attachment_answer().await;
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    FramingSite::assert_denied(&answer);
}
