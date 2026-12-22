#![allow(clippy::expect_used)]

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

struct ReleaseCli;

impl ReleaseCli {
    const MANIFEST: &'static str = r#"{"name":"Release Check","start_url":"/","tac":{"application":{"id":"dev.kwyckr.release-check","version":"1.2.0","build":3},"visibility":{"check":false}}}"#;
    const PAGE: &'static str = "<release-panel />\n";
    const COMPONENT: &'static str = "<main aria-label=\"Home\"><h1>Home</h1></main>\n";
    const ANDROID_SIGNING: &'static str =
        r#"{"signing":{"android":{"keystore":"keys/upload.jks","keyAlias":"upload"}}}"#;
    #[cfg(unix)]
    const FAKE_GRADLE: &'static str = r#"#!/bin/sh
if [ "$1" = "--version" ]; then echo "Gradle 8.11.1"; exit 0; fi
for argument in "$@"; do
  case "$argument" in
    -Psigning.android.keystore=*) printf '%s\n' "${argument#*=}" > "$GRADLE_RECORD/keystore.txt" ;;
    -Psigning.android.keystorePasswordFile=*) printf '%s\n' "${argument#*=}" > "$GRADLE_RECORD/password-file.txt" ;;
    -P*) ;;
    *) printf '%s\n' "$argument" >> "$GRADLE_RECORD/plain-arguments.txt" ;;
  esac
done
mkdir -p app/build/outputs/apk/release app/build/outputs/bundle/release
printf 'apk' > app/build/outputs/apk/release/app-release.apk
printf 'aab' > app/build/outputs/bundle/release/app-release.aab
"#;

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

    #[cfg(not(windows))]
    fn password_file(secrets: &Path) -> String {
        let file = secrets.join("password.txt");
        Self::write(&file, "made-up-password\n");
        file.display().to_string()
    }

    #[cfg(unix)]
    fn android_signing_with_password(secrets: &Path) -> String {
        serde_json::json!({"signing": {"android": {
            "keystore": "keys/upload.jks",
            "keyAlias": "upload",
            "keystorePasswordFile": Self::password_file(secrets),
        }}})
        .to_string()
    }

    fn local_settings(project: &Path, contents: &str) {
        Self::write(&project.join("application.local.json"), contents);
    }

    fn write(path: &Path, contents: &str) {
        fs::create_dir_all(path.parent().expect("parent")).expect("directory");
        fs::write(path, contents).expect("fixture");
    }

    fn command(project: &Path, arguments: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_kwyckr"));
        command.arg("bundle").arg(project).args(arguments);
        command
    }

    fn bundle(project: &Path, arguments: &[&str]) -> Output {
        Self::command(project, arguments)
            .output()
            .expect("ty starts")
    }

    fn refusal(project: &Path, arguments: &[&str]) -> String {
        let output = Self::bundle(project, arguments);
        assert!(!output.status.success());
        String::from_utf8_lossy(&output.stderr).into_owned()
    }

    #[cfg(unix)]
    fn fake_gradle(root: &Path) -> std::path::PathBuf {
        use std::os::unix::fs::PermissionsExt as _;
        let tools = root.join("tools");
        let gradle = tools.join("gradle");
        Self::write(&gradle, Self::FAKE_GRADLE);
        fs::set_permissions(&gradle, fs::Permissions::from_mode(0o755)).expect("executable");
        tools
    }

    #[cfg(unix)]
    fn with_fake_gradle(command: &mut Command, root: &Path) {
        let tools = Self::fake_gradle(root);
        let path = std::env::var_os("PATH").unwrap_or_default();
        let mut paths = vec![tools];
        paths.extend(std::env::split_paths(&path));
        command
            .env("PATH", std::env::join_paths(paths).expect("PATH"))
            .env("ANDROID_HOME", root)
            .env("GRADLE_USER_HOME", root.join("gradle-home"))
            .env("GRADLE_RECORD", root);
    }

    #[cfg(unix)]
    fn plain_arguments(record: &Path) -> String {
        fs::read_to_string(record.join("plain-arguments.txt"))
            .expect("arguments")
            .lines()
            .collect::<Vec<_>>()
            .join(" ")
    }

    #[cfg(unix)]
    fn fill_gradle_cache(root: &Path) {
        for module in [
            "com.android.tools.build/gradle/8.7.3",
            "com.android.application/com.android.application.gradle.plugin/8.7.3",
            "androidx.webkit/webkit/1.14.0",
        ] {
            let folder = root
                .join("gradle-home/caches/modules-2/files-2.1")
                .join(module);
            fs::create_dir_all(folder).expect("cached module");
        }
    }
}

#[test]
fn release_is_refused_without_a_native_target_or_when_only_staging() {
    let project = ReleaseCli::project();
    let web = ReleaseCli::refusal(project.path(), &["--target", "web", "--release"]);
    assert!(web.contains("no native target is being built"), "{web}");
    let staged = ReleaseCli::refusal(
        project.path(),
        &["--target", "android", "--native", "--release"],
    );
    assert!(staged.contains("--native only stages"), "{staged}");
    assert!(!project.path().join("dist").exists());
}

#[test]
fn the_staged_android_project_signs_release_builds_from_the_settings() {
    let project = ReleaseCli::project();
    let output = ReleaseCli::bundle(project.path(), &["--target", "android", "--native"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let gradle = fs::read_to_string(
        project
            .path()
            .join("dist/android/ReleaseCheck/project/app/build.gradle.kts"),
    )
    .expect("gradle file");
    assert!(gradle.contains("providers.gradleProperty(\"signing.android.keystore\")"));
    assert!(gradle.contains("signingConfig = signingConfigs.getByName(\"release\")"));
    assert!(gradle.contains("versionCode = 3\n"));
}

#[cfg(unix)]
#[test]
fn a_release_without_a_keystore_stops_before_gradle_builds() {
    let project = ReleaseCli::project();
    let tools = tempfile::tempdir().expect("tools");
    ReleaseCli::write(&project.path().join("keys/upload.jks"), "keystore");
    let mut command = ReleaseCli::command(project.path(), &["--target", "android", "--release"]);
    ReleaseCli::with_fake_gradle(&mut command, tools.path());
    command
        .current_dir(project.path())
        .env("TAC_ANDROID_KEYSTORE", "keys/upload.jks")
        .env("TAC_ANDROID_KEYSTORE_ALIAS", "upload")
        .env("TAC_ANDROID_KEYSTORE_PASSWORD", "made-up-password");
    let output = command.output().expect("kwyckr starts");
    assert!(!output.status.success());
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("KW1605"), "{message}");
    assert!(
        message.contains("missing: signing.android.keystore, signing.android.keystorePasswordFile, signing.android.keyAlias."),
        "{message}"
    );
    assert!(!tools.path().join("plain-arguments.txt").exists());
}

#[cfg(unix)]
#[test]
fn a_release_publishes_the_signed_apk_and_app_bundle() {
    let project = ReleaseCli::project();
    let tools = tempfile::tempdir().expect("tools");
    ReleaseCli::write(&project.path().join("keys/upload.jks"), "keystore");
    let mut command = ReleaseCli::command(project.path(), &["--target", "android", "--release"]);
    ReleaseCli::with_fake_gradle(&mut command, tools.path());
    let secrets = tempfile::tempdir().expect("secrets");
    ReleaseCli::local_settings(
        project.path(),
        &ReleaseCli::android_signing_with_password(secrets.path()),
    );
    let output = command.output().expect("ty starts");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        ReleaseCli::plain_arguments(tools.path()),
        "--no-daemon --console=plain assembleRelease bundleRelease"
    );
    let keystore = fs::read_to_string(tools.path().join("keystore.txt")).expect("keystore");
    assert_eq!(
        fs::canonicalize(keystore.trim()).expect("recorded keystore"),
        fs::canonicalize(project.path().join("keys/upload.jks")).expect("keystore")
    );
    let bundle = project.path().join("dist/android/ReleaseCheck");
    assert_eq!(
        fs::read(bundle.join("ReleaseCheck.apk")).expect("apk"),
        b"apk"
    );
    assert_eq!(
        fs::read(bundle.join("ReleaseCheck.aab")).expect("aab"),
        b"aab"
    );
    let manifest = fs::read_to_string(project.path().join("dist/android/artifact-manifest.json"))
        .expect("artifact manifest");
    assert!(manifest.contains("ReleaseCheck/ReleaseCheck.aab"));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("ReleaseCheck.apk"), "{stdout}");
    assert!(stdout.contains("Note: Gradle downloads"), "{stdout}");
    assert!(!stdout.contains("made-up-password"));
    let password_file =
        fs::read_to_string(tools.path().join("password-file.txt")).expect("password file");
    assert_eq!(
        password_file.trim(),
        secrets.path().join("password.txt").display().to_string()
    );
}

#[test]
fn a_windows_release_without_a_certificate_stops_before_the_host_is_compiled() {
    let project = ReleaseCli::project();
    let message = ReleaseCli::refusal(project.path(), &["--target", "windows", "--release"]);
    assert!(message.contains("KW1605"), "{message}");
    assert!(
        message.contains("native.windows.publisher is missing or has no CN= part"),
        "{message}"
    );
    assert!(!message.contains("MSVC"), "{message}");
    assert!(!project.path().join("dist/windows").exists());
}

#[cfg(not(windows))]
#[test]
fn a_signed_windows_release_passes_the_signing_check_and_reaches_the_windows_tools() {
    let project = ReleaseCli::project();
    ReleaseCli::write(&project.path().join("signing.pfx"), "certificate");
    let secrets = tempfile::tempdir().expect("secrets");
    let settings = serde_json::json!({"signing": {"windows": {
        "certificate": "signing.pfx",
        "certificatePasswordFile": ReleaseCli::password_file(secrets.path()),
    }}});
    ReleaseCli::local_settings(project.path(), &settings.to_string());
    ReleaseCli::write(
        &project.path().join("client/manifest.json"),
        &ReleaseCli::MANIFEST.replacen(
            '{',
            r#"{"native":{"windows":{"publisher":"CN=Release Check"}},"#,
            1,
        ),
    );
    let output = ReleaseCli::command(project.path(), &["--target", "windows", "--release"])
        .output()
        .expect("kwyckr starts");
    assert!(!output.status.success());
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("KW1605"), "{message}");
    assert!(
        message.contains("The Windows host requires a Windows build machine"),
        "{message}"
    );
    assert!(
        !message.contains("signing.windows.certificate"),
        "{message}"
    );
    assert!(
        !message.contains("signing.windows.certificatePasswordFile"),
        "{message}"
    );
    assert!(!message.contains("made-up-password"), "{message}");
}

#[cfg(unix)]
#[test]
fn a_release_runs_gradle_offline_when_its_cache_holds_the_pinned_modules() {
    let project = ReleaseCli::project();
    let tools = tempfile::tempdir().expect("tools");
    ReleaseCli::write(&project.path().join("keys/upload.jks"), "keystore");
    ReleaseCli::fill_gradle_cache(tools.path());
    let mut command = ReleaseCli::command(project.path(), &["--target", "android", "--release"]);
    ReleaseCli::with_fake_gradle(&mut command, tools.path());
    let secrets = tempfile::tempdir().expect("secrets");
    ReleaseCli::local_settings(
        project.path(),
        &ReleaseCli::android_signing_with_password(secrets.path()),
    );
    let output = command.output().expect("ty starts");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        ReleaseCli::plain_arguments(tools.path()),
        "--no-daemon --console=plain --offline assembleRelease bundleRelease"
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.contains("Note: Gradle downloads"), "{stdout}");
}

#[test]
fn the_published_web_manifest_holds_only_the_public_native_ids() {
    let project = ReleaseCli::project();
    let manifest = ReleaseCli::MANIFEST.replacen(
        '{',
        r#"{"native":{"apple":{"teamId":"A1B2C3D4E5"},"windows":{"publisher":"CN=Release Check"}},"#,
        1,
    );
    ReleaseCli::write(&project.path().join("client/manifest.json"), &manifest);
    ReleaseCli::local_settings(project.path(), ReleaseCli::ANDROID_SIGNING);
    let output = ReleaseCli::bundle(project.path(), &[]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let published = fs::read_to_string(project.path().join("dist/web/manifest.webmanifest"))
        .expect("published");
    let document: serde_json::Value = serde_json::from_str(&published).expect("json");
    assert!(document.get("signing").is_none(), "{published}");
    assert_eq!(document["native"]["apple"]["teamId"], "A1B2C3D4E5");
    assert!(!published.contains("upload.jks"), "{published}");
}

#[test]
fn a_web_build_refuses_a_signing_object_in_the_manifest() {
    let project = ReleaseCli::project();
    let manifest = ReleaseCli::MANIFEST.replacen(
        '{',
        r#"{"signing":{"android":{"keystore":"keys/upload.jks"}},"#,
        1,
    );
    ReleaseCli::write(&project.path().join("client/manifest.json"), &manifest);
    let message = ReleaseCli::refusal(project.path(), &[]);
    assert!(
        message.contains("must not hold a \"signing\" object"),
        "{message}"
    );
    assert!(
        !project
            .path()
            .join("dist/web/manifest.webmanifest")
            .exists()
    );
}

#[test]
fn a_web_build_refuses_a_path_under_native_in_the_manifest() {
    let project = ReleaseCli::project();
    let manifest = ReleaseCli::MANIFEST.replacen(
        '{',
        r#"{"native":{"linux":{"maintainer":"keys/maintainer.txt"}},"#,
        1,
    );
    ReleaseCli::write(&project.path().join("client/manifest.json"), &manifest);
    let message = ReleaseCli::refusal(project.path(), &[]);
    assert!(
        message.contains("native.linux.maintainer looks like a file path"),
        "{message}"
    );
    assert!(
        !project
            .path()
            .join("dist/web/manifest.webmanifest")
            .exists()
    );
}
