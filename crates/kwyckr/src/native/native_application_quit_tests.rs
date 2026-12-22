#![allow(clippy::expect_used)]

use crate::AppTarget;
use serde_json::{Value, json};
use yckr_core::native_config::NativeApplication;

struct ApplicationQuitFixture;

impl ApplicationQuitFixture {
    const PAGE_SCRIPT: &'static str = include_str!("../template/tac-native.js");
    const CLIENT_SCRIPT: &'static str = include_str!("../template/tac-client.js");
    const RUST_TYPE: &'static str = include_str!("capabilities/rust/application.rs");
    const RUST_RUNTIME: &'static str = include_str!("rust.rs");

    fn project(grants: &Value) -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("quit project");
        std::fs::create_dir_all(root.path().join("client")).expect("client directory");
        let manifest = json!({"name": "Meter Check", "tac": {"nativeCapabilities": grants, "application": {}}});
        std::fs::write(
            root.path().join("client/manifest.json"),
            manifest.to_string(),
        )
        .expect("manifest");
        root
    }

    fn mac_source(grants: &Value) -> String {
        let application =
            NativeApplication::discover(Self::project(grants).path()).expect("valid manifest");
        super::macos::swift_source(
            &application,
            "tacRustInvoke(payload)",
            &super::linux_host_tests::LinuxHostTests::index(),
        )
    }

    fn notes(target: AppTarget) -> Vec<String> {
        super::target_support::TargetSupport::notes(Self::project(&json!(["quit"])).path(), target)
            .expect("desktop target")
    }
}

#[test]
fn the_macos_host_quits_through_the_host_menus_terminate_path() {
    let source = ApplicationQuitFixture::mac_source(&json!(["quit"]));
    for expected in [
        "static let prefixes = [\"filePicker.\", \"loginItem.\", \"application.\"]",
        "if capability == MacOsApplicationQuit.capability { return MacOsApplicationQuit.shared.call() }",
        "NSApplication.shared.terminate(nil)",
        "MacOsApplicationQuit.shared.granted = true",
        "globalThis.__nativeApplicationQuit = true;",
    ] {
        assert!(source.contains(expected), "{expected}");
    }
}

#[test]
fn the_macos_host_refuses_quit_without_the_grant() {
    let source = ApplicationQuitFixture::mac_source(&json!([]));
    assert!(source.contains("MacOsApplicationQuit.shared.granted = false"));
    assert!(source.contains("guard granted else { return \"{\\\"error\\\":\\\"denied\\\"}\" }"));
}

#[test]
fn a_tray_page_may_call_quit_like_the_login_item() {
    let source = ApplicationQuitFixture::mac_source(&json!(["quit"]));
    assert!(source.contains(
        "NativeBridge.shared.webView === webView || capability.hasPrefix(MacOsLoginItem.prefix) || capability.hasPrefix(MacOsApplicationQuit.prefix)"
    ));
}

#[test]
fn a_page_service_gets_the_application_resource() {
    assert!(
        ApplicationQuitFixture::CLIENT_SCRIPT
            .contains("application: TacNativeCapabilities.application(signal),")
    );
    for expected in [
        "if (globalThis.__nativeApplicationQuit !== true) return 'unsupported'",
        "return globalThis.__tachyonNativeGrants?.includes('quit') ? '' : 'denied'",
        "globalThis.__tachyonNativeHostCall('application.quit', '{}')",
        "quit: () => call(),",
    ] {
        assert!(
            ApplicationQuitFixture::PAGE_SCRIPT.contains(expected),
            "{expected}"
        );
    }
}

#[test]
fn a_rust_service_gets_the_application_type() {
    assert!(
        ApplicationQuitFixture::RUST_RUNTIME
            .contains("include_str!(\"capabilities/rust/application.rs\")")
    );
    assert!(ApplicationQuitFixture::RUST_TYPE.contains("pub fn quit(&self) -> Result<(), String>"));
    assert!(ApplicationQuitFixture::RUST_TYPE.contains("\"application.quit\""));
    assert!(
        crate::rust_host_providers::RustHostProviders::declared("")
            .contains("struct Application {}")
    );
}

#[test]
fn windows_and_linux_builds_say_that_quit_is_not_built_yet() {
    for target in [AppTarget::Windows, AppTarget::Linux] {
        let notes = ApplicationQuitFixture::notes(target);
        assert!(
            notes.iter().any(|note| note.contains("quit is not built")),
            "{target:?}: {notes:?}"
        );
    }
}
