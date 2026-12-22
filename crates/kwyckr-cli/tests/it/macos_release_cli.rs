#![allow(clippy::expect_used)]

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use super::native_settings_files::NativeSettingsFiles;

struct MacOsReleaseCli;

impl MacOsReleaseCli {
    const MANIFEST: &'static str = r#"{"name":"Release Check","start_url":"/","tac":{"application":{"id":"dev.kwyckr.release-check","version":"1.2.0","build":3,"permissions":{"geolocation":"Shows stores near you"}},"browserApis":["geolocation"],"visibility":{"check":false}}}"#;
    const PAGE: &'static str = "<release-panel />\n";
    const COMPONENT: &'static str = "<main aria-label=\"Home\"><h1>Home</h1></main>\n";

    fn project() -> tempfile::TempDir {
        let project = tempfile::tempdir().expect("project");
        Self::write(&project.path().join("client/manifest.json"), Self::MANIFEST);
        Self::write(&project.path().join("client/pages/view.html"), Self::PAGE);
        Self::write(
            &project
                .path()
                .join("client/components/release/panel/view.html"),
            Self::COMPONENT,
        );
        project
    }

    fn write(path: &Path, contents: &str) {
        fs::create_dir_all(path.parent().expect("parent")).expect("directory");
        fs::write(path, contents).expect("fixture");
    }

    fn bundle(project: &Path, settings: &[(&str, &str)]) -> Output {
        NativeSettingsFiles::write(project, settings);
        Command::new(env!("CARGO_BIN_EXE_kwyckr"))
            .arg("bundle")
            .arg(project)
            .args(["--target", "macos", "--release"])
            .output()
            .expect("kwyckr starts")
    }

    fn refusal(project: &Path, settings: &[(&str, &str)]) -> String {
        let output = Self::bundle(project, settings);
        assert!(!output.status.success());
        String::from_utf8_lossy(&output.stderr).into_owned()
    }

    #[cfg(target_os = "macos")]
    fn tool(program: &str, arguments: &[&str]) -> String {
        let output = Command::new(program)
            .args(arguments)
            .output()
            .expect("tool starts");
        assert!(
            output.status.success(),
            "{program} {arguments:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        [output.stdout, output.stderr]
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
            .concat()
    }

    #[cfg(target_os = "macos")]
    fn built(project: &Path, settings: &[(&str, &str)]) -> String {
        let output = Self::bundle(project, settings);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    #[cfg(target_os = "macos")]
    fn check_disk_image(dmg: &Path) {
        let mount = tempfile::tempdir().expect("mount point");
        let mount_path = mount.path().to_str().expect("mount path");
        let image = dmg.to_str().expect("dmg path");
        Self::tool(
            "/usr/bin/hdiutil",
            &[
                "attach",
                "-nobrowse",
                "-readonly",
                "-mountpoint",
                mount_path,
                image,
            ],
        );
        let app = mount.path().join("ReleaseCheck.app");
        let holds_app = app.is_dir();
        let shortcut = fs::read_link(mount.path().join("Applications"));
        let signed = Self::tool(
            "/usr/bin/codesign",
            &[
                "--verify",
                "--strict",
                "--deep",
                app.to_str().expect("app path"),
            ],
        );
        Self::tool("/usr/bin/hdiutil", &["detach", mount_path]);
        assert!(holds_app);
        assert_eq!(
            shortcut.expect("Applications link"),
            Path::new("/Applications")
        );
        assert!(!signed.contains("invalid"), "{signed}");
    }
}

#[test]
fn a_macos_release_names_the_missing_apple_settings_before_it_builds() {
    let project = MacOsReleaseCli::project();
    let message = MacOsReleaseCli::refusal(project.path(), &[]);
    assert!(message.contains("KW1605"), "{message}");
    assert!(
        message.contains("missing: native.apple.teamId, signing.apple.notaryProfile."),
        "{message}"
    );
    assert!(!project.path().join("dist").exists());
    let malformed = MacOsReleaseCli::refusal(
        project.path(),
        &[
            ("native.apple.teamId", "my-team"),
            ("signing.apple.notaryProfile", "release-notary"),
        ],
    );
    assert!(malformed.contains("'my-team'"), "{malformed}");
    assert!(!project.path().join("dist").exists());
}

#[cfg(not(target_os = "macos"))]
#[test]
fn a_macos_release_off_a_mac_stops_before_it_signs() {
    let project = MacOsReleaseCli::project();
    let message = MacOsReleaseCli::refusal(project.path(), &[("signing.macos.identity", "-")]);
    assert!(
        message.contains("The macOS host requires an Apple macOS build machine."),
        "{message}"
    );
    assert!(!project.path().join("dist/macos/ReleaseCheck.dmg").exists());
}

#[cfg(target_os = "macos")]
#[test]
fn an_ad_hoc_macos_release_is_a_hardened_dmg_with_the_granted_entitlements() {
    let project = MacOsReleaseCli::project();
    let printed = MacOsReleaseCli::built(project.path(), &[("signing.macos.identity", "-")]);
    let output = project.path().join("dist/macos");
    let dmg = output.join("ReleaseCheck.dmg");
    assert!(printed.contains("ReleaseCheck.dmg"), "{printed}");
    assert!(printed.contains("signed ad hoc"), "{printed}");
    let app = output.join("ReleaseCheck.app");
    let app = app.to_str().expect("app path");
    let details = MacOsReleaseCli::tool("/usr/bin/codesign", &["--display", "--verbose=2", app]);
    assert!(
        details
            .lines()
            .any(|line| line.starts_with("CodeDirectory") && line.contains("runtime")),
        "{details}"
    );
    let entitlements = MacOsReleaseCli::tool(
        "/usr/bin/codesign",
        &["--display", "--entitlements", "-", "--xml", app],
    );
    assert!(
        entitlements.contains("com.apple.security.personal-information.location"),
        "{entitlements}"
    );
    MacOsReleaseCli::check_disk_image(&dmg);
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "needs a Developer ID Application certificate, a team and a notarytool profile on the Mac: run it with KWYCKR_TEST_APPLE_TEAM and KWYCKR_TEST_NOTARY_PROFILE"]
fn a_developer_id_macos_release_is_notarized_and_stapled() {
    let team = std::env::var("KWYCKR_TEST_APPLE_TEAM").expect("KWYCKR_TEST_APPLE_TEAM");
    let profile = std::env::var("KWYCKR_TEST_NOTARY_PROFILE").expect("KWYCKR_TEST_NOTARY_PROFILE");
    let project = MacOsReleaseCli::project();
    let printed = MacOsReleaseCli::built(
        project.path(),
        &[
            ("native.apple.teamId", team.as_str()),
            ("signing.apple.notaryProfile", profile.as_str()),
        ],
    );
    assert!(!printed.contains("signed ad hoc"), "{printed}");
    let dmg = project.path().join("dist/macos/ReleaseCheck.dmg");
    let image = dmg.to_str().expect("dmg path");
    MacOsReleaseCli::tool("/usr/bin/xcrun", &["stapler", "validate", image]);
    let assessed = MacOsReleaseCli::tool(
        "/usr/sbin/spctl",
        &[
            "--assess",
            "--type",
            "open",
            "--context",
            "context:primary-signature",
            "--verbose=2",
            image,
        ],
    );
    assert!(assessed.contains("Notarized Developer ID"), "{assessed}");
    let app = project.path().join("dist/macos/ReleaseCheck.app");
    let details = MacOsReleaseCli::tool(
        "/usr/bin/codesign",
        &["--display", "--verbose=2", app.to_str().expect("app path")],
    );
    assert!(
        details.contains(&format!("TeamIdentifier={team}")),
        "{details}"
    );
    MacOsReleaseCli::check_disk_image(&dmg);
}
