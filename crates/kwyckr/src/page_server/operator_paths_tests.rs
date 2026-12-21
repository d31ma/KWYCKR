#![allow(clippy::expect_used)]

use super::recording_backend::RecordingBackend;
use super::test_site::TestSite;

struct OperatorPathSite;

impl OperatorPathSite {
    const CONTROLLER_PATH: &'static str = "server/controllers/ObjectsController.js";
    const CONTROLLER: &'static str = "@RequestRoute('/{bucket}')\n@Public\nexport class ObjectsController {\n  @GetRoute('/{key...}')\n  getObject(@FromPath bucket, @FromPath key) {\n    return { bucket, key }\n  }\n}\n";
    const HOST: &'static str = "127.0.0.1";

    async fn answer(path: &str) -> String {
        let root = tempfile::tempdir().expect("project");
        RecordingBackend::write_page(root.path());
        TestSite::write(root.path(), Self::CONTROLLER_PATH, Self::CONTROLLER);
        let link = RecordingBackend::start(RecordingBackend::echo()).await;
        let (port, stop) = RecordingBackend::serve_site(root.path(), false, link).await;
        let answer = TestSite::ask(port, path, Self::HOST, "").await;
        let _stopped = stop.send(());
        answer
    }
}

#[tokio::test]
async fn catch_all_route_forwards_an_ordinary_path_with_the_secret() {
    let answer = OperatorPathSite::answer("/demo/a/b.txt").await;
    assert!(answer.contains(RecordingBackend::SECRET), "{answer}");
}

#[tokio::test]
async fn operator_jobs_path_is_never_forwarded_with_the_secret() {
    let answer = OperatorPathSite::answer("/.yckr/jobs").await;
    assert!(!answer.contains(RecordingBackend::SECRET), "{answer}");
}

#[tokio::test]
async fn operator_path_with_deeper_parts_is_never_forwarded_with_the_secret() {
    let answer = OperatorPathSite::answer("/.yckr/jobs/mirror/runs").await;
    assert!(!answer.contains(RecordingBackend::SECRET), "{answer}");
}

#[tokio::test]
async fn encoded_operator_path_is_never_forwarded_with_the_secret() {
    let answer = OperatorPathSite::answer("/%2Eyckr/jobs").await;
    assert!(!answer.contains(RecordingBackend::SECRET), "{answer}");
}
