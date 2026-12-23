#![allow(clippy::expect_used)]

use super::recording_backend::RecordingBackend;
use super::test_site::TestSite;
use crate::one_test_per_case::one_test_per_case;
use std::path::Path;

struct EchoSite;

impl EchoSite {
    const JAVASCRIPT_PATH: &'static str = "server/controllers/EchoController.js";
    const JAVASCRIPT: &'static str = "@RequestRoute('/echo')\n@Public\nexport class EchoController {\n  @GetRoute\n  get(@FromHeader('x-forwarded-for') forwardedFor, @FromHeader('x-real-ip') realIp, @FromHeader('forwarded') forwarded) {\n    return { forwardedFor, realIp, forwarded }\n  }\n}\n";
    const GO_PATH: &'static str = "server/controllers/PeerController.go";
    const GO: &'static str = "import \"net/http\"\n\n// @RequestRoute(\"/peer\")\n// @Public\ntype PeerController struct {\n}\n\n// @GetRoute\nfunc (controller *PeerController) GetPeer(request *http.Request) map[string]string {\n\treturn map[string]string{\"remote\": request.RemoteAddr, \"forwardedFor\": request.Header.Get(\"X-Forwarded-For\")}\n}\n";
    const ECHO_PATH: &'static str = "/echo";
    const APPLICATION_PATH: &'static str = "server/application.json";
    const NO_SETTINGS: &'static str = "{}";
    const TRUSTED_LOOPBACK: &'static str = r#"{"server":{"proxies":["127.0.0.1"]}}"#;
    const API: &'static str = "Accept: application/json\r\nSec-Fetch-Mode: cors\r\n";
    const SPOOFED: &'static str =
        "X-Forwarded-For: 6.6.6.6\r\nX-Real-IP: 6.6.6.6\r\nForwarded: for=6.6.6.6\r\n";
    const SPOOFED_ADDRESS: &'static str = "6.6.6.6";
    const PROXIED: &'static str = "X-Forwarded-For: 6.6.6.6, 198.51.100.4\r\n";
    const HOST: &'static str = "127.0.0.1";
    const REAL_IP: &'static str = "x-real-ip: 127.0.0.1\n";
    const FORWARDED_FOR: &'static str = "x-forwarded-for: 127.0.0.1\n";
    const FORWARDED: &'static str = "forwarded: for=127.0.0.1;proto=http\n";
    const PROXIED_REAL_IP: &'static str = "x-real-ip: 198.51.100.4\n";
    const FORGED: &'static str = "forged";
    const USER: &'static str = "X-Forwarded-User: forged\r\n";
    const USER_ALIAS: &'static str = "X_Forwarded_User: forged\r\n";
    const PROXIED_USER: &'static str = "x-forwarded-user: forged\n";
    const CLAIMS: [&'static str; 9] = [
        Self::USER,
        "x-fORWARDED-uSER: forged\r\n",
        Self::USER_ALIAS,
        "X-Forwarded_User: forged\r\n",
        "X-Forwarded-User: first\r\nX-Forwarded-User: forged\r\n",
        "X-Forwarded-Email: forged\r\n",
        "X_Real_IP: forged\r\n",
        "X_Forwarded_For: forged\r\n",
        "Connection: Upgrade\r\nUpgrade: websocket\r\nX-Forwarded-User: forged\r\n",
    ];
    const TRAILER: &'static str = "POST /echo HTTP/1.1\r\nHost: 127.0.0.1\r\nAccept: application/json\r\nSec-Fetch-Mode: cors\r\nConnection: close\r\nTransfer-Encoding: chunked\r\nTrailer: X-Forwarded-User\r\n\r\n2\r\nhi\r\n0\r\nX-Forwarded-User: forged\r\n\r\n";
    const PROXIED_CHAIN: &'static str = "x-forwarded-for: 6.6.6.6, 198.51.100.4, 127.0.0.1\n";

    fn create(controller: (&str, &str), application: &str) -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        RecordingBackend::write_page(root.path());
        let (relative, source) = controller;
        TestSite::write(root.path(), relative, source);
        TestSite::write(root.path(), Self::APPLICATION_PATH, application);
        root
    }

    async fn echoed(application: &str, headers: &str) -> String {
        let root = Self::create((Self::JAVASCRIPT_PATH, Self::JAVASCRIPT), application);
        Self::ask(root.path(), Self::ECHO_PATH, headers).await
    }

    async fn ask(root: &Path, path: &str, headers: &str) -> String {
        let link = RecordingBackend::start(RecordingBackend::echo()).await;
        let (port, stop) = RecordingBackend::serve_site(root, false, link).await;
        let headers = format!("{}{headers}", Self::API);
        let answer = TestSite::ask(port, path, Self::HOST, &headers).await;
        let _stopped = stop.send(());
        answer
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_client_cannot_spoof_its_address_to_a_backend_route() {
    let root = EchoSite::create(
        (EchoSite::JAVASCRIPT_PATH, EchoSite::JAVASCRIPT),
        EchoSite::NO_SETTINGS,
    );
    let answer = EchoSite::ask(root.path(), EchoSite::ECHO_PATH, EchoSite::SPOOFED).await;
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert!(answer.contains(EchoSite::REAL_IP), "{answer}");
    assert!(answer.contains(EchoSite::FORWARDED_FOR), "{answer}");
    assert!(answer.contains(EchoSite::FORWARDED), "{answer}");
    assert!(!answer.contains(EchoSite::SPOOFED_ADDRESS), "{answer}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_configured_trusted_proxy_passes_the_client_address_to_the_backend() {
    let root = EchoSite::create(
        (EchoSite::JAVASCRIPT_PATH, EchoSite::JAVASCRIPT),
        EchoSite::TRUSTED_LOOPBACK,
    );
    let answer = EchoSite::ask(root.path(), EchoSite::ECHO_PATH, EchoSite::PROXIED).await;
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert!(answer.contains(EchoSite::PROXIED_REAL_IP), "{answer}");
    assert!(answer.contains(EchoSite::PROXIED_CHAIN), "{answer}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_go_route_gets_the_real_peer_and_no_spoofed_address() {
    let root = EchoSite::create((EchoSite::GO_PATH, EchoSite::GO), EchoSite::NO_SETTINGS);
    let answer = EchoSite::ask(root.path(), "/peer", EchoSite::SPOOFED).await;
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert!(answer.contains(EchoSite::REAL_IP), "{answer}");
    assert!(answer.contains(EchoSite::FORWARDED_FOR), "{answer}");
    assert!(!answer.contains(EchoSite::SPOOFED_ADDRESS), "{answer}");
}

async fn assert_a_direct_client_cannot_send(claim: &str) {
    let answer = EchoSite::echoed(EchoSite::NO_SETTINGS, claim).await;
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert!(answer.contains(EchoSite::REAL_IP), "{answer}");
    assert!(!answer.contains(EchoSite::FORGED), "{answer}");
}

one_test_per_case!(
    a_direct_client_cannot_claim_an_identity,
    async assert_a_direct_client_cannot_send,
    all EchoSite::CLAIMS,
    [
        with_the_user_header => EchoSite::CLAIMS[0],
        with_another_case => EchoSite::CLAIMS[1],
        with_underscores => EchoSite::CLAIMS[2],
        with_one_underscore => EchoSite::CLAIMS[3],
        with_a_repeated_header => EchoSite::CLAIMS[4],
        with_the_email_header => EchoSite::CLAIMS[5],
        with_an_underscore_address => EchoSite::CLAIMS[6],
        with_an_underscore_chain => EchoSite::CLAIMS[7],
        on_a_socket_upgrade => EchoSite::CLAIMS[8],
    ]
);

#[tokio::test(flavor = "multi_thread")]
async fn a_user_in_a_trailer_never_becomes_a_header() {
    let root = EchoSite::create(
        (EchoSite::JAVASCRIPT_PATH, EchoSite::JAVASCRIPT),
        EchoSite::NO_SETTINGS,
    );
    let link = RecordingBackend::start(RecordingBackend::echo()).await;
    let (port, stop) = RecordingBackend::serve_site(root.path(), false, link).await;
    let answer = TestSite::exchange(port, EchoSite::TRAILER).await;
    let _stopped = stop.send(());
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert!(answer.contains(EchoSite::REAL_IP), "{answer}");
    assert!(!answer.contains(EchoSite::FORGED), "{answer}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_configured_trusted_proxy_passes_the_user_to_the_backend() {
    let answer = EchoSite::echoed(EchoSite::TRUSTED_LOOPBACK, EchoSite::USER).await;
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert!(answer.contains(EchoSite::PROXIED_USER), "{answer}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_configured_trusted_proxy_cannot_pass_an_underscore_name() {
    let answer = EchoSite::echoed(EchoSite::TRUSTED_LOOPBACK, EchoSite::USER_ALIAS).await;
    assert_eq!(TestSite::status(&answer), RecordingBackend::OK, "{answer}");
    assert!(!answer.contains(EchoSite::FORGED), "{answer}");
}
