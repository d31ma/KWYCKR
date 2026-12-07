#![allow(clippy::expect_used)]

use super::recording_backend::RecordingBackend;
use super::test_site::TestSite;
use crate::one_test_per_case::one_test_per_case;

struct ForgedHeader;

impl ForgedHeader {
    const CONTROLLER_PATH: &'static str = "server/controllers/HeadersController.js";
    const CONTROLLER: &'static str = "@RequestRoute('/headers')\n@Public\nclass HeadersController {\n  @GetRoute\n  getHeaders(request) {\n    return [...request.headers.keys()]\n  }\n}\n";
    const API: &'static str = "Accept: application/json\r\nSec-Fetch-Mode: cors\r\n";
    const HOST: &'static str = "localhost";
    const PATH: &'static str = "/headers";
    const ALL: [(&'static str, &'static str); 10] = [
        ("x-tachyon-backend-call", "middleware-before"),
        ("x-tachyon-status", "201"),
        ("x-tachyon-response-x-forged", "forged"),
        ("x-tachyon-shared-path", "1"),
        ("x-tachyon-header-list", "[]"),
        ("x-tachyon-framing-content-length", "5"),
        ("x-tachyon-framing-transfer-encoding", "chunked"),
        ("x-tachyon-framing-connection", "forged"),
        ("x-tachyon-framing-keep-alive", "forged"),
        ("x-tachyon-backend-secret", "forged"),
    ];

    async fn seen_by_the_backend(name: &str, value: &str) -> String {
        let root = tempfile::tempdir().expect("project");
        RecordingBackend::write_page(root.path());
        TestSite::write(root.path(), Self::CONTROLLER_PATH, Self::CONTROLLER);
        let link = RecordingBackend::start(RecordingBackend::echo()).await;
        let (port, stop) = RecordingBackend::serve_site(root.path(), false, link).await;
        let headers = format!("{}{name}: {value}\r\n", Self::API);
        let answer = TestSite::ask(port, Self::PATH, Self::HOST, &headers).await;
        let _stopped = stop.send(());
        answer
    }
}

async fn assert_never_reaches_the_backend(header: (&str, &str)) {
    let (name, value) = header;
    let answer = ForgedHeader::seen_by_the_backend(name, value).await;
    let forged = format!("{name}: {value}\n");
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert!(
        !answer.contains(&forged),
        "{name} reached the backend: {answer}"
    );
}

one_test_per_case!(
    a_client_sent_internal_header_never_reaches_the_backend,
    async assert_never_reaches_the_backend,
    all ForgedHeader::ALL,
    [
        backend_call => ForgedHeader::ALL[0],
        status => ForgedHeader::ALL[1],
        response_header => ForgedHeader::ALL[2],
        shared_path => ForgedHeader::ALL[3],
        header_list => ForgedHeader::ALL[4],
        framing_content_length => ForgedHeader::ALL[5],
        framing_transfer_encoding => ForgedHeader::ALL[6],
        framing_connection => ForgedHeader::ALL[7],
        framing_keep_alive => ForgedHeader::ALL[8],
        backend_secret => ForgedHeader::ALL[9],
    ]
);
