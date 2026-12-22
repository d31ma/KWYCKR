#![allow(clippy::expect_used)]

use crate::AppTarget;
use serde_json::{Value, json};
use yckr_core::native_config::NativeApplication;

struct TrayListFixture;

impl TrayListFixture {
    const ICON: &'static [u8] =
        include_bytes!("../../../../website/client/shared/assets/logo-192.png");

    fn trays() -> Value {
        json!([
            {
                "id": "processor",
                "icon": "/shared/processor.png",
                "tooltip": "Processor",
                "items": [{"id": "processor-help", "label": "Processor Help", "route": "/help"}]
            },
            {
                "id": "memory",
                "icon": "/shared/memory.png",
                "template": true,
                "items": [
                    {"id": "memory-home", "label": "Memory", "route": "/"},
                    {"id": "memory-help", "label": "Memory Help", "route": "/help"}
                ],
                "window": {"page": "/help", "width": 200, "height": 100},
                "closeHidesWindow": true
            },
            {
                "id": "disk",
                "icon": "/shared/disk.png",
                "window": {"page": "/", "width": 300, "height": 150},
                "dock": false
            }
        ])
    }

    fn project(trays: &Value) -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("tray project");
        std::fs::create_dir_all(root.path().join("client")).expect("client directory");
        let file = json!([{"id": "refresh", "label": "Refresh", "route": "/"}]);
        let application = json!({"menus": {"file": file}, "tray": trays});
        let manifest = json!({"name": "Meter Check", "tac": {"application": application}});
        std::fs::write(
            root.path().join("client/manifest.json"),
            manifest.to_string(),
        )
        .expect("manifest");
        root
    }

    fn application(trays: &Value) -> NativeApplication {
        NativeApplication::discover(Self::project(trays).path()).expect("valid trays")
    }

    fn mac_source() -> String {
        super::macos::swift_source(
            &Self::application(&Self::trays()),
            "tacRustInvoke(payload)",
            &super::linux_host_tests::LinuxHostTests::index(),
        )
    }

    fn bundle(icons: &[&str]) -> tempfile::TempDir {
        let bundle = tempfile::tempdir().expect("web bundle");
        std::fs::create_dir_all(bundle.path().join("shared")).expect("shared");
        for icon in icons {
            std::fs::write(bundle.path().join(format!("shared/{icon}.png")), Self::ICON)
                .expect("icon");
        }
        bundle
    }

    fn assert_refused(trays: &Value, expected: &str) {
        let failure = NativeApplication::discover(Self::project(trays).path())
            .expect_err("invalid trays")
            .to_string();
        assert!(failure.contains("1601"), "{failure}");
        assert!(failure.contains(expected), "{failure}");
    }
}

#[test]
fn a_list_with_a_missing_or_repeated_id_stops_the_build() {
    let item = json!({"id": "processor", "icon": "/tray.png"});
    TrayListFixture::assert_refused(
        &json!([item, {"icon": "/tray.png"}]),
        "every item in it needs its own id",
    );
    TrayListFixture::assert_refused(
        &json!([item, item]),
        "more than one item with the id 'processor'",
    );
}

#[test]
fn the_desktop_hosts_get_one_row_per_item_with_its_own_menu_range() {
    let application = TrayListFixture::application(&TrayListFixture::trays());
    let index = super::linux_host_tests::LinuxHostTests::index();
    let linux = super::linux::c_source(&application, &index);
    let windows = super::windows::c_source(&application, &index, &[]);
    for source in [&linux, &windows] {
        for expected in [
            "#define KWYCKR_TRAY_COUNT 3\n",
            "#define KWYCKR_TRAY_CLOSE_HIDES 1\n",
            "{\"processor\", \"shared/processor.png\", L\"tray.ico\", \"Processor\", 1, 1}",
            "{\"memory\", \"shared/memory.png\", L\"tray-2.ico\", \"Meter Check\", 2, 2}",
            "{\"disk\", \"shared/disk.png\", L\"tray-3.ico\", \"Meter Check\", 4, 0}",
        ] {
            assert!(source.contains(expected), "{expected}");
        }
    }
}

#[test]
fn the_macos_host_creates_the_items_from_right_to_left() {
    let source = TrayListFixture::mac_source();
    let places = ["disk", "memory", "processor"].map(|id| {
        source
            .find(&format!("trays.append(MacOsTray(\"{id}\", "))
            .expect(id)
    });
    assert!(places.is_sorted(), "{places:?}");
    for expected in [
        "NSSize(width: 200, height: 100)",
        "NSSize(width: 300, height: 150)",
        "private let kwyckrTrayHidesWindow = true",
        "application.setActivationPolicy(.accessory)",
        "guard kwyckrTrayHidesWindow, MacOsTrayCalls.showsItem,",
    ] {
        assert!(source.contains(expected), "{expected}");
    }
}

#[test]
fn the_build_checks_the_icon_of_every_item() {
    let application = TrayListFixture::application(&TrayListFixture::trays());
    let complete = TrayListFixture::bundle(&["processor", "memory", "disk"]);
    super::native_tray_icon::NativeTrayIcon::check(&application.trays, complete.path())
        .expect("three icons");
    let partial = TrayListFixture::bundle(&["processor", "memory"]);
    let error = super::native_tray_icon::NativeTrayIcon::check(&application.trays, partial.path())
        .expect_err("missing icon")
        .to_string();
    assert!(error.contains("/shared/disk.png"), "{error}");
}

#[test]
fn windows_gets_one_icon_file_per_item() {
    let application = TrayListFixture::application(&TrayListFixture::trays());
    let bundle = TrayListFixture::bundle(&["processor", "memory", "disk"]);
    let resources = tempfile::tempdir().expect("resources");
    super::native_tray_icon::NativeTrayIcon::stage_for_windows(
        &application.trays,
        bundle.path(),
        resources.path(),
    )
    .expect("Windows icons");
    for file in ["tray.ico", "tray-2.ico", "tray-3.ico"] {
        let icon = std::fs::read(resources.path().join(file)).expect(file);
        assert_eq!(&icon[..6], &[0, 0, 1, 0, 1, 0], "{file}");
    }
}

#[test]
fn the_build_checks_the_window_page_of_every_item() {
    let application = TrayListFixture::application(&json!([
        {"id": "processor", "icon": "/tray.png", "window": {"page": "/help"}},
        {"id": "memory", "icon": "/tray.png", "window": {"page": "/missing"}}
    ]));
    let error = super::native_tray_window_page::NativeTrayWindowPage::check(
        &application.trays,
        None,
        &super::linux_host_tests::LinuxHostTests::index(),
    )
    .expect_err("missing page")
    .to_string();
    assert!(error.contains("'/missing' is not a page"), "{error}");
}

#[test]
fn every_target_reads_the_settings_of_a_listed_item() {
    let root = TrayListFixture::project(&TrayListFixture::trays());
    let notes = super::target_support::TargetSupport::notes(root.path(), AppTarget::Linux)
        .expect("Linux notes");
    for expected in ["tray.window is not shown", "macOS Dock", "macOS menu bar"] {
        assert!(
            notes.iter().any(|note| note.contains(expected)),
            "{expected}: {notes:?}"
        );
    }
    assert!(super::target_support::TargetSupport::notes(root.path(), AppTarget::Ios).is_err());
}
