#![allow(clippy::expect_used)]

use crate::AppTarget;
use serde_json::{Value, json};
use yckr_core::native_config::NativeApplication;

struct TrayWindowFixture;

impl TrayWindowFixture {
    fn project(window: &Value) -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("tray window project");
        std::fs::create_dir_all(root.path().join("client")).expect("client directory");
        let tray = json!({"icon": "/tray.png", "tooltip": "Meters \"now\"", "window": window});
        let manifest = json!({"name": "Meter Check", "tac": {"application": {"tray": tray}}});
        std::fs::write(
            root.path().join("client/manifest.json"),
            manifest.to_string(),
        )
        .expect("manifest");
        root
    }

    fn discovered(window: &Value) -> Result<NativeApplication, crate::Failure> {
        NativeApplication::discover(Self::project(window).path())
    }

    fn refusal(window: &Value) -> String {
        Self::discovered(window)
            .expect_err("invalid tray window")
            .to_string()
    }

    fn meters() -> Value {
        json!({"page": "/help", "width": 600, "height": 700, "closeOnBlur": false})
    }

    fn mac_source(window: &Value) -> String {
        super::macos::swift_source(
            &Self::discovered(window).expect("valid tray window"),
            "tacRustInvoke(payload)",
            &super::linux_host_tests::LinuxHostTests::index(),
        )
    }

    fn notes(target: AppTarget) -> Vec<String> {
        super::target_support::TargetSupport::notes(Self::project(&Self::meters()).path(), target)
            .expect("desktop target")
    }
}

#[test]
fn a_tray_window_needs_only_a_page() {
    assert!(TrayWindowFixture::discovered(&json!({"page": "/meters"})).is_ok());
}

#[test]
fn a_tray_window_refuses_a_page_that_is_not_a_plain_route() {
    for page in ["", "meters", "/../meters", "/meters?x=1", "/users/_id"] {
        let error = TrayWindowFixture::refusal(&json!({"page": page}));
        assert!(error.contains("tray.window.page"), "{page}: {error}");
    }
}

#[test]
fn a_tray_window_refuses_a_size_out_of_range() {
    for size in [[63, 480], [360, 63], [4097, 480], [360, 4097]] {
        let window = json!({"page": "/meters", "width": size[0], "height": size[1]});
        let error = TrayWindowFixture::refusal(&window);
        assert!(error.contains("64 to 4096"), "{size:?}: {error}");
    }
}

#[test]
fn a_tray_window_refuses_unknown_members_and_wrong_types() {
    for window in [
        json!({"page": "/meters", "position": "left"}),
        json!({"page": "/meters", "closeOnBlur": "yes"}),
        json!({"width": 600}),
        json!("/meters"),
    ] {
        let error = TrayWindowFixture::refusal(&window);
        assert!(
            error.contains("KW1601") || error.contains("YC1601"),
            "{window}: {error}"
        );
        assert!(error.contains("is invalid"), "{window}: {error}");
    }
}

#[test]
fn the_macos_host_opens_the_page_under_the_status_item() {
    let source = TrayWindowFixture::mac_source(&TrayWindowFixture::meters());
    for expected in [
        "MacOsTrayCalls.trays.last?.attach(MacOsTrayWindow(\"Meters \\\"now\\\"\", NSSize(width: 600, height: 700), false, ",
        "self?.trayPage(\"/help\")",
        "popover.show(relativeTo: button.bounds, of: button, preferredEdge: .minY)",
    ] {
        assert!(source.contains(expected), "{expected}");
    }
}

#[test]
fn a_tray_window_closes_on_blur_unless_the_manifest_says_no() {
    let source = TrayWindowFixture::mac_source(&json!({"page": "/help"}));
    assert!(source.contains("NSSize(width: 360, height: 480), true, "));
}

#[test]
fn a_tray_without_a_window_keeps_its_menu_on_click() {
    let source = TrayWindowFixture::mac_source(&Value::Null);
    assert!(source.contains("trays.append(MacOsTray("));
    assert!(!source.contains("trays.last?.attach("));
}

#[test]
fn windows_and_linux_builds_say_that_the_tray_window_is_not_shown() {
    for target in [AppTarget::Windows, AppTarget::Linux] {
        let notes = TrayWindowFixture::notes(target);
        assert!(
            notes
                .iter()
                .any(|note| note.contains("tac.application.tray.window is not shown")),
            "{target:?}: {notes:?}"
        );
    }
    let mac = TrayWindowFixture::notes(AppTarget::Macos);
    assert!(
        mac.iter().all(|note| !note.contains("tray.window")),
        "{mac:?}"
    );
}

#[test]
fn the_build_refuses_a_tray_window_page_that_the_application_does_not_have() {
    let index = super::linux_host_tests::LinuxHostTests::index();
    let application =
        TrayWindowFixture::discovered(&json!({"page": "/missing"})).expect("plain route");
    let error = super::native_tray_window_page::NativeTrayWindowPage::check(
        &application.trays,
        None,
        &index,
    )
    .expect_err("missing page")
    .to_string();
    assert!(error.contains("'/missing' is not a page"), "{error}");
}

#[test]
fn the_build_accepts_a_tray_window_page_that_the_application_has() {
    let index = super::linux_host_tests::LinuxHostTests::index();
    let application =
        TrayWindowFixture::discovered(&TrayWindowFixture::meters()).expect("known route");
    super::native_tray_window_page::NativeTrayWindowPage::check(&application.trays, None, &index)
        .expect("declared page");
}

#[test]
fn a_page_change_disposes_only_the_owners_of_that_page_while_the_tray_page_is_loaded() {
    let source = TrayWindowFixture::mac_source(&TrayWindowFixture::meters());
    for expected in [
        "MacOsPageOwners.shared.note(webView, request)",
        "MacOsPageOwners.shared.release(page).forEach(kwyckrInvokeCompanion)",
        "if isTrayPage(webView), let refusal = NativeBridge.trayRefusal(capability) {",
    ] {
        assert!(source.contains(expected), "{expected}");
    }
}
