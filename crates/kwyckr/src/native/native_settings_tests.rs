#![allow(clippy::expect_used)]

use super::native_settings::NativeSettings;
use std::ffi::OsString;
use std::path::Path;

struct NativeSettingsTests;

impl NativeSettingsTests {
    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().expect("folder")).expect("folder");
        std::fs::write(path, text).expect("write");
    }
}

#[test]
fn public_app_ids_come_from_the_native_object_of_the_manifest() {
    let root = tempfile::tempdir().expect("root");
    NativeSettingsTests::write(
        &root.path().join("client/manifest.json"),
        r#"{"name":"Shop","native":{"apple":{"teamId":"A1B2C3D4E5"},"linux":{"maintainer":"Shop <shop@example.com>"}}}"#,
    );
    let settings = NativeSettings::read(root.path(), root.path()).expect("settings");
    assert_eq!(
        settings.text(NativeSettings::APPLE_TEAM_ID).as_deref(),
        Some("A1B2C3D4E5")
    );
    assert_eq!(
        settings.text(NativeSettings::LINUX_MAINTAINER).as_deref(),
        Some("Shop <shop@example.com>")
    );
    assert_eq!(settings.value(NativeSettings::WINDOWS_PUBLISHER), None);
}

#[test]
fn machine_signing_items_come_from_the_nearest_local_file_and_paths_are_relative_to_it() {
    let root = tempfile::tempdir().expect("root");
    let project = root.path().join("apps/shop");
    NativeSettingsTests::write(
        &root.path().join("application.local.json"),
        r#"{"toolchains":{},"signing":{"android":{"keystore":"keys/release.jks","keyAlias":"upload"}}}"#,
    );
    std::fs::create_dir_all(&project).expect("project");
    let settings = NativeSettings::read(&project, &project).expect("settings");
    assert_eq!(
        settings.value(NativeSettings::ANDROID_KEYSTORE),
        Some(root.path().join("keys/release.jks").into_os_string())
    );
    assert_eq!(
        settings.value(NativeSettings::ANDROID_KEY_ALIAS),
        Some(OsString::from("upload"))
    );
}

#[test]
fn a_machine_item_in_the_published_manifest_is_refused() {
    let root = tempfile::tempdir().expect("root");
    NativeSettingsTests::write(
        &root.path().join("client/manifest.json"),
        r#"{"native":{"android":{"keystore":"release.jks"}}}"#,
    );
    let text = NativeSettings::read(root.path(), root.path())
        .expect_err("refused")
        .to_string();
    assert!(
        text.contains("native.android.keystore is not a setting of this file"),
        "{text}"
    );
    assert!(text.contains("signing.android.keystore"), "{text}");
}

#[test]
fn a_setting_that_is_not_text_is_refused() {
    let root = tempfile::tempdir().expect("root");
    NativeSettingsTests::write(
        &root.path().join("application.local.json"),
        r#"{"signing":{"macos":{"identity":7}}}"#,
    );
    let text = NativeSettings::read(root.path(), root.path())
        .expect_err("refused")
        .to_string();
    assert!(
        text.contains("signing.macos.identity must be text"),
        "{text}"
    );
}

#[test]
fn no_files_give_no_settings() {
    let root = tempfile::tempdir().expect("root");
    let settings = NativeSettings::read(root.path(), root.path()).expect("settings");
    assert_eq!(settings, NativeSettings::default());
}

#[test]
fn a_signing_object_in_the_published_manifest_is_refused() {
    let root = tempfile::tempdir().expect("root");
    NativeSettingsTests::write(
        &root.path().join("client/manifest.json"),
        r#"{"signing":{"android":{"keyAlias":"upload"}}}"#,
    );
    let text = NativeSettings::read(root.path(), root.path())
        .expect_err("refused")
        .to_string();
    assert!(
        text.contains("must not hold a \"signing\" object"),
        "{text}"
    );
}

impl NativeSettingsTests {
    fn path_refusal(value: &str) -> String {
        let source = format!(r#"{{"native":{{"linux":{{"maintainer":"{value}"}}}}}}"#);
        NativeSettings::require_publishable(source.as_bytes(), Path::new("manifest.json"))
            .expect_err("refused")
            .to_string()
    }
}

#[test]
fn a_slash_path_under_native_in_the_published_manifest_is_refused() {
    let text = NativeSettingsTests::path_refusal("keys/team.txt");
    assert!(
        text.contains("native.linux.maintainer looks like a file path"),
        "{text}"
    );
}

#[test]
fn a_backslash_path_under_native_in_the_published_manifest_is_refused() {
    let text = NativeSettingsTests::path_refusal(r"C:\\keys\\team.txt");
    assert!(
        text.contains("native.linux.maintainer looks like a file path"),
        "{text}"
    );
}
