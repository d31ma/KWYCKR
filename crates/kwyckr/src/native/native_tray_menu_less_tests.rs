#![allow(clippy::expect_used)]

use serde_json::{Value, json};
use yckr_core::native_config::NativeApplication;

struct MenuLessTrayFixture;

impl MenuLessTrayFixture {
    const REMOVED: &'static str = "MacOsTrayCalls.trays.last?.removeMenu()";

    fn mac_source(tray: &Value) -> String {
        let root = tempfile::tempdir().expect("menu-less tray project");
        std::fs::create_dir_all(root.path().join("client")).expect("client directory");
        let manifest = json!({"name": "Meter Check", "tac": {"nativeCapabilities": ["quit"], "application": {"tray": tray}}});
        std::fs::write(
            root.path().join("client/manifest.json"),
            manifest.to_string(),
        )
        .expect("manifest");
        let application = NativeApplication::discover(root.path()).expect("valid manifest");
        super::macos::swift_source(
            &application,
            "tacRustInvoke(payload)",
            &super::linux_host_tests::LinuxHostTests::index(),
        )
    }
}

#[test]
fn an_item_with_menu_false_removes_its_host_menu_after_the_window_is_attached() {
    let source = MenuLessTrayFixture::mac_source(
        &json!({"icon": "/tray.png", "window": {"page": "/"}, "menu": false}),
    );
    let attached = source
        .find("MacOsTrayCalls.trays.last?.attach(")
        .expect("attached");
    let removed = source.find(MenuLessTrayFixture::REMOVED).expect("removed");
    assert!(attached < removed);
}

#[test]
fn an_item_keeps_its_host_menu_by_default() {
    let source =
        MenuLessTrayFixture::mac_source(&json!({"icon": "/tray.png", "window": {"page": "/"}}));
    assert!(!source.contains(MenuLessTrayFixture::REMOVED));
}

#[test]
fn a_menu_less_item_ignores_a_right_click_and_has_no_show_menu_action() {
    let source = MenuLessTrayFixture::mac_source(
        &json!({"icon": "/tray.png", "window": {"page": "/"}, "menu": false}),
    );
    for expected in [
        "func removeMenu() {",
        "button?.setAccessibilityCustomActions([])",
        "guard let choices else { return false }",
    ] {
        assert!(source.contains(expected), "{expected}");
    }
}
