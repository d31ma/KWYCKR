#![allow(clippy::expect_used)]

use serde_json::{Value, json};
use yckr_core::native_config::NativeApplication;

struct SharedTrayWindowFixture;

impl SharedTrayWindowFixture {
    const CREATED: &'static str = "let kwyckrSharedTrayWindow = MacOsTrayWindow(";
    const ATTACHED: &'static str = "MacOsTrayCalls.trays.last?.attach(kwyckrSharedTrayWindow)";

    fn application(application: &Value) -> NativeApplication {
        let root = tempfile::tempdir().expect("shared tray window project");
        std::fs::create_dir_all(root.path().join("client")).expect("client directory");
        let manifest = json!({"name": "Meter Check", "tac": {"application": application}});
        std::fs::write(
            root.path().join("client/manifest.json"),
            manifest.to_string(),
        )
        .expect("manifest");
        NativeApplication::discover(root.path()).expect("valid manifest")
    }

    fn mac_source(application: &Value) -> String {
        super::macos::swift_source(
            &Self::application(application),
            "tacRustInvoke(payload)",
            &super::linux_host_tests::LinuxHostTests::index(),
        )
    }

    fn shared(id: &str) -> Value {
        json!({"id": id, "icon": "/tray.png", "window": "shared"})
    }

    fn two_shared_items(material: &str) -> Value {
        json!({
            "trayWindow": {"page": "/", "width": 600, "height": 900, "material": material},
            "tray": [Self::shared("cpu"), Self::shared("disk")]
        })
    }
}

#[test]
fn two_items_attach_one_shared_tray_window() {
    let source =
        SharedTrayWindowFixture::mac_source(&SharedTrayWindowFixture::two_shared_items("opaque"));
    assert_eq!(source.matches(SharedTrayWindowFixture::CREATED).count(), 1);
    assert_eq!(source.matches(SharedTrayWindowFixture::ATTACHED).count(), 2);
    assert!(source.contains(
        "MacOsTrayWindow(\"Meter Check\", NSSize(width: 600, height: 900), true, false, "
    ));
}

#[test]
fn the_shared_window_is_made_before_the_items_attach_it() {
    let source =
        SharedTrayWindowFixture::mac_source(&SharedTrayWindowFixture::two_shared_items("opaque"));
    let created = source
        .find(SharedTrayWindowFixture::CREATED)
        .expect("created");
    let attached = source
        .find(SharedTrayWindowFixture::ATTACHED)
        .expect("attached");
    assert!(created < attached);
}

#[test]
fn an_item_with_its_own_window_does_not_use_the_shared_one() {
    let source = SharedTrayWindowFixture::mac_source(&json!({
        "trayWindow": {"page": "/"},
        "tray": [SharedTrayWindowFixture::shared("cpu"), {"id": "disk", "icon": "/tray.png", "window": {"page": "/"}}]
    }));
    assert_eq!(source.matches(SharedTrayWindowFixture::ATTACHED).count(), 1);
    assert_eq!(source.matches("attach(MacOsTrayWindow(").count(), 1);
}

#[test]
fn the_popover_material_reaches_the_macos_window() {
    let source =
        SharedTrayWindowFixture::mac_source(&SharedTrayWindowFixture::two_shared_items("popover"));
    assert!(source.contains("NSSize(width: 600, height: 900), true, true, "));
}

#[test]
fn the_macos_window_moves_under_the_clicked_item_and_tells_the_page() {
    let source =
        SharedTrayWindowFixture::mac_source(&SharedTrayWindowFixture::two_shared_items("opaque"));
    for expected in [
        "window?.toggle(button, id)",
        "if !sameItem { open(button, item) }",
        "globalThis.__kwyckrTrayItem='",
        "new CustomEvent('trayopen',{detail:{item:'",
        "record(\"tray.window.item.\" + item)",
        "record(\"tray.page.created\")",
    ] {
        assert!(source.contains(expected), "{expected}");
    }
}

#[test]
fn the_popover_material_draws_the_page_over_a_visual_effect_view() {
    let source =
        SharedTrayWindowFixture::mac_source(&SharedTrayWindowFixture::two_shared_items("popover"));
    for expected in [
        "effect.material = .popover",
        "effect.blendingMode = .behindWindow",
        "page.underPageBackgroundColor = .clear",
    ] {
        assert!(source.contains(expected), "{expected}");
    }
}
