#![allow(clippy::expect_used)]

use super::recording_backend::RecordingBackend;
use super::test_site::TestSite;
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
    const PROXIED_CHAIN: &'static str = "x-forwarded-for: 6.6.6.6, 198.51.100.4, 127.0.0.1\n";

    fn create(controller: (&str, &str), application: &str) -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        RecordingBackend::write_page(root.path());
        let (relative, source) = controller;
        TestSite::write(root.path(), relative, source);
        TestSite::write(root.path(), Self::APPLICATION_PATH, application);
        root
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
