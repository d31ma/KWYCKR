#![allow(clippy::expect_used)]

use super::native_view_host_source::NativeViewHostSource;
use std::process::{Command, Output};

struct NativeViewBridgeTests;

impl NativeViewBridgeTests {
    const KEY: &'static str = "basket-counter/basket/summary";
    const SOURCE_NAME: &'static str = "NativeViewBridgeCheck.swift";
    const PROGRAM_NAME: &'static str = "native-view-bridge-check";
    const PARSER: &'static str = "import Foundation\nfunc tachyonParseJSONRequest(_ raw: String) -> [String: Any]? {\n    (try? JSONSerialization.jsonObject(with: Data(raw.utf8))) as? [String: Any]\n}\n";
    const MAIN: &'static str = r#"
@main
@MainActor
struct NativeViewBridgeCheck {
    static let document = "{\"version\":1,\"root\":{\"id\":\"total\",\"kind\":\"text\",\"properties\":{\"text\":\"Total: 0\"}}}"
    static let frame = "{\"x\":0,\"y\":0,\"width\":100,\"height\":40}"

    static func show(_ key: String) -> String {
        "{\"placeholderId\":\"view-1\",\"key\":\"" + key + "\",\"document\":" + document + ",\"frame\":" + frame + "}"
    }

    static func main() {
        let layer = NativeViewLayer.shared
        print("unknown key: " + layer.call("view.show", show("other-card/cart/summary"), nil))
        print("known key: " + layer.call("view.show", show(CommandLine.arguments[1]), nil))
        print("unknown operation: " + layer.call("view.zoom", "{}", nil))
        print("bad payload: " + layer.call("view.show", "[1]", nil))
        print("patch before show: " + layer.call("view.patch", "{\"placeholderId\":\"view-1\",\"document\":" + document + "}", nil))
    }
}
"#;

    fn source() -> String {
        let host =
            NativeViewHostSource::with_keys(NativeViewHostSource::swift(), &[Self::KEY.to_owned()]);
        [Self::PARSER, &host, Self::MAIN].concat()
    }

    fn run() -> Output {
        let root = tempfile::tempdir().expect("root");
        let source = root.path().join(Self::SOURCE_NAME);
        let program = root.path().join(Self::PROGRAM_NAME);
        std::fs::write(&source, Self::source()).expect("source");
        let compiled = Command::new("/usr/bin/xcrun")
            .args(["swiftc", "-parse-as-library", "-framework", "AppKit"])
            .args(["-framework", "WebKit", "-framework", "SwiftUI"])
            .arg(&source)
            .arg("-o")
            .arg(&program)
            .output()
            .expect("swiftc");
        assert!(
            compiled.status.success(),
            "{}",
            String::from_utf8_lossy(&compiled.stderr)
        );
        Command::new(&program)
            .arg(Self::KEY)
            .output()
            .expect("bridge check")
    }
}

#[test]
fn the_bridge_refuses_and_logs_unknown_keys_operations_and_payloads() {
    let output = NativeViewBridgeTests::run();
    let answers = String::from_utf8_lossy(&output.stdout);
    let log = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{answers}{log}");
    assert!(
        answers
            .contains("unknown key: {\"ok\":false,\"error\":\"native view key is not allowed\"}"),
        "{answers}"
    );
    assert!(
        answers.contains("known key: {\"ok\":false,\"error\":\"native view has no web view\"}"),
        "{answers}"
    );
    assert!(
        answers.contains(
            "unknown operation: {\"ok\":false,\"error\":\"unknown native view operation\"}"
        ),
        "{answers}"
    );
    assert!(
        answers
            .contains("bad payload: {\"ok\":false,\"error\":\"native view payload is not valid\"}"),
        "{answers}"
    );
    assert!(
        answers
            .contains("patch before show: {\"ok\":false,\"error\":\"native view is not shown\"}"),
        "{answers}"
    );
    assert!(
        log.contains("Native view message refused: native view key is not allowed"),
        "{log}"
    );
}
