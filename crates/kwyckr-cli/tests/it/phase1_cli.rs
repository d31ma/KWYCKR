use std::collections::BTreeMap;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct PhaseOneProject;

impl PhaseOneProject {
    const INIT: &'static str = "init";
    const BUILD: &'static str = "build";
    const BUNDLE: &'static str = "bundle";
    const NATIVE_BUNDLE: &'static str = "native-bundle";
    const PREVIEW: &'static str = "preview";
    const TARGET: &'static str = "--target";
    const NATIVE: &'static str = "--native";
    const SKIP_PACKAGE: &'static str = "--skip-package";
    const NO_INCREMENTAL: &'static str = "--no-incremental";
    const WEB: &'static str = "web";
    const OUT_DIR: &'static str = "--out-dir";
    const SHELL_SERVICE: &'static str = "client/services/ShellService.js";
    const PAGE: &'static str = "client/pages/view.html";
    const MANIFEST: &'static str = "client/manifest.json";
    const INDEX: &'static str = "index.html";
    const ARTIFACT_MANIFEST: &'static str = "artifact-manifest.json";
    const ROUTE_MANIFEST: &'static str = "route-manifest.json";
    const OUTPUT: &'static str = "published";
    const DIST: &'static str = "dist";
    const EXACTLY_ONE_TARGET: &'static str = "requires exactly one target";
    const NATIVE_TARGET: &'static str = "requires a native target";
    const LINUX: &'static str = "linux";
    const MACOS: &'static str = "macos";
    const IOS: &'static str = "ios";
    const ANDROID: &'static str = "android";
    const FIRST_BUILD: &'static str = " reused=0";
    const NOTHING_COMPILED: &'static str = " compiled=0 ";
    const INCREMENTAL_MANIFEST: &'static str = r#"{"name":"Incremental","start_url":"/","tac":{"application":{"id":"dev.example.incremental","version":"1.0.0"}}}"#;
    const PLAIN_HOME_PAGE: &'static str = "<plain-home />";
    const PLAIN_HOME: &'static str = "client/components/plain/home/view.html";
    const PLAIN_HOME_VIEW: &'static str = "<main><h1>Home</h1></main>";
    const KNOWN_GOOD_PAGE: &'static str = "<known-good />";
    const KNOWN_GOOD: &'static str = "client/components/known/good/view.html";
    const KNOWN_GOOD_VIEW: &'static str = "<main>Known good</main>";
    const KEPT_FILE: &'static str = "keep.txt";
    const KEPT_TEXT: &'static str = "keep";
    const IF_VIEW: &'static str = "client/components/test/view5/view.html";

    fn command() -> Command {
        Command::new(env!("CARGO_BIN_EXE_kwyckr"))
    }

    fn run(arguments: &[&str], project: &Path) -> Result<Output, Box<dyn Error>> {
        Ok(Self::command()
            .arg(arguments[0])
            .arg(project)
            .args(&arguments[1..])
            .output()?)
    }

    fn run_into(
        arguments: &[&str],
        project: &Path,
        output: &Path,
    ) -> Result<Output, Box<dyn Error>> {
        Ok(Self::command()
            .arg(arguments[0])
            .arg(project)
            .args(&arguments[1..])
            .arg(Self::OUT_DIR)
            .arg(output)
            .output()?)
    }

    fn init(workspace: &Path, name: &str) -> Result<PathBuf, Box<dyn Error>> {
        let project = workspace.join(name);
        let initialized = Self::run(&[Self::INIT], &project)?;
        assert!(
            initialized.status.success(),
            "{}",
            Self::stderr(&initialized)
        );
        Ok(project)
    }

    fn write(root: &Path, relative: &str, contents: &str) -> Result<(), Box<dyn Error>> {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().ok_or("the fixture file has no folder")?)?;
        std::fs::write(path, contents)?;
        Ok(())
    }

    fn write_known_good(root: &Path) -> Result<(), Box<dyn Error>> {
        Self::write(root, Self::PAGE, Self::KNOWN_GOOD_PAGE)?;
        Self::write(root, Self::KNOWN_GOOD, Self::KNOWN_GOOD_VIEW)
    }

    fn write_incremental(root: &Path) -> Result<(), Box<dyn Error>> {
        Self::write(root, Self::MANIFEST, Self::INCREMENTAL_MANIFEST)?;
        Self::write(root, Self::PAGE, Self::PLAIN_HOME_PAGE)?;
        Self::write(root, Self::PLAIN_HOME, Self::PLAIN_HOME_VIEW)
    }

    fn linux_bundle(
        project: &Path,
        output: &Path,
        extra: &[&str],
    ) -> Result<(String, Vec<u8>), Box<dyn Error>> {
        let mut arguments = vec![Self::BUNDLE, Self::TARGET, Self::LINUX, Self::SKIP_PACKAGE];
        arguments.extend_from_slice(extra);
        let bundled = Self::run_into(&arguments, project, output)?;
        assert!(bundled.status.success(), "{}", Self::stderr(&bundled));
        let manifest = std::fs::read(output.join(Self::LINUX).join(Self::ARTIFACT_MANIFEST))?;
        Ok((Self::stdout(&bundled), manifest))
    }

    fn refusal(arguments: &[&str]) -> Result<(bool, String), Box<dyn Error>> {
        let workspace = tempfile::tempdir()?;
        Self::write_known_good(workspace.path())?;
        let refused = Self::run(arguments, workspace.path())?;
        Ok((refused.status.success(), Self::stderr(&refused)))
    }

    fn published_once(output: &Path, target: &str) -> bool {
        let folder = output.join(target);
        folder.join(Self::ARTIFACT_MANIFEST).is_file() && !folder.join(target).exists()
    }

    fn files_below(root: &Path) -> Result<BTreeMap<PathBuf, Vec<u8>>, Box<dyn Error>> {
        let mut files = BTreeMap::new();
        Self::collect(root, root, &mut files)?;
        Ok(files)
    }

    fn collect(
        root: &Path,
        folder: &Path,
        files: &mut BTreeMap<PathBuf, Vec<u8>>,
    ) -> Result<(), Box<dyn Error>> {
        for entry in std::fs::read_dir(folder)? {
            let entry = entry?;
            Self::collect_entry(root, &entry.path(), files)?;
        }
        Ok(())
    }

    fn collect_entry(
        root: &Path,
        path: &Path,
        files: &mut BTreeMap<PathBuf, Vec<u8>>,
    ) -> Result<(), Box<dyn Error>> {
        if path.is_dir() {
            return Self::collect(root, path, files);
        }
        files.insert(path.strip_prefix(root)?.to_path_buf(), std::fs::read(path)?);
        Ok(())
    }

    fn stdout(output: &Output) -> String {
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    fn stderr(output: &Output) -> String {
        String::from_utf8_lossy(&output.stderr).into_owned()
    }
}

#[test]
fn the_app_name_alias_names_the_generated_app() -> Result<(), Box<dyn Error>> {
    let workspace = tempfile::tempdir()?;
    let project = workspace.path().join("by-alias");
    let initialized = PhaseOneProject::run(
        &[PhaseOneProject::INIT, "--app-name", "Alias Name"],
        &project,
    )?;
    assert!(
        initialized.status.success(),
        "{}",
        PhaseOneProject::stderr(&initialized)
    );
    let service = std::fs::read_to_string(project.join(PhaseOneProject::SHELL_SERVICE))?;
    assert!(
        service.contains("this.documentTitle.set(\"Alias Name\")"),
        "{service}"
    );
    assert!(!project.join("client/components/app/shell/view.js").exists());
    Ok(())
}

#[test]
fn the_old_app_name_variable_has_no_effect_and_the_name_flag_names_the_app()
-> Result<(), Box<dyn Error>> {
    let workspace = tempfile::tempdir()?;
    let project = workspace.path().join("by-flag");
    let initialized = PhaseOneProject::command()
        .arg(PhaseOneProject::INIT)
        .arg(&project)
        .arg("--name")
        .arg("Flag Name")
        .env("TAC_APP_NAME", "Environment Name")
        .output()?;
    assert!(
        initialized.status.success(),
        "{}",
        PhaseOneProject::stderr(&initialized)
    );
    let service = std::fs::read_to_string(project.join(PhaseOneProject::SHELL_SERVICE))?;
    assert!(
        service.contains("this.documentTitle.set(\"Flag Name\")"),
        "{service}"
    );
    assert!(!service.contains("Environment Name"), "{service}");
    let output = workspace.path().join(PhaseOneProject::OUTPUT);
    let bundled = PhaseOneProject::run_into(
        &[
            PhaseOneProject::BUNDLE,
            PhaseOneProject::TARGET,
            "browser",
            "--skip-native-host",
            "--csp-check",
            "--package",
            PhaseOneProject::SKIP_PACKAGE,
        ],
        &project,
        &output,
    )?;
    assert!(
        bundled.status.success(),
        "{}",
        PhaseOneProject::stderr(&bundled)
    );
    assert!(output.join(PhaseOneProject::INDEX).is_file());
    Ok(())
}

#[test]
fn the_old_app_name_variable_alone_does_not_name_the_app() -> Result<(), Box<dyn Error>> {
    let workspace = tempfile::tempdir()?;
    let project = workspace.path().join("by-folder");
    let initialized = PhaseOneProject::command()
        .arg(PhaseOneProject::INIT)
        .arg(&project)
        .env("TAC_APP_NAME", "Environment Name")
        .output()?;
    assert!(
        initialized.status.success(),
        "{}",
        PhaseOneProject::stderr(&initialized)
    );
    let service = std::fs::read_to_string(project.join(PhaseOneProject::SHELL_SERVICE))?;
    assert!(!service.contains("Environment Name"), "{service}");
    Ok(())
}

#[test]
fn the_removed_render_mode_is_refused_with_the_web_view_hint() -> Result<(), Box<dyn Error>> {
    let (succeeded, message) =
        PhaseOneProject::refusal(&[PhaseOneProject::BUNDLE, "--render-mode", "native"])?;
    assert!(!succeeded, "{message}");
    assert!(message.contains("platform web view"), "{message}");
    Ok(())
}

#[test]
fn the_old_bundle_variables_have_no_effect_on_the_web_bundle() -> Result<(), Box<dyn Error>> {
    let workspace = tempfile::tempdir()?;
    PhaseOneProject::write_known_good(workspace.path())?;
    let ignored = workspace.path().join("environment-output");
    let bundled = PhaseOneProject::command()
        .arg(PhaseOneProject::BUNDLE)
        .arg(workspace.path())
        .env("TAC_BUNDLE_TARGET", "linux")
        .env("TAC_TARGET", "linux")
        .env("TAC_RENDER_MODE", "native")
        .env("TAC_DIST_PATH", &ignored)
        .output()?;
    assert!(
        bundled.status.success(),
        "{}",
        PhaseOneProject::stderr(&bundled)
    );
    assert!(!ignored.exists());
    let web = workspace
        .path()
        .join(PhaseOneProject::DIST)
        .join(PhaseOneProject::WEB);
    assert!(web.join(PhaseOneProject::INDEX).is_file());
    Ok(())
}

#[test]
fn native_bundle_without_a_target_is_refused() -> Result<(), Box<dyn Error>> {
    let (succeeded, message) = PhaseOneProject::refusal(&[PhaseOneProject::NATIVE_BUNDLE])?;
    assert!(!succeeded, "{message}");
    assert!(
        message.contains(PhaseOneProject::EXACTLY_ONE_TARGET),
        "{message}"
    );
    Ok(())
}

#[test]
fn native_bundle_for_the_web_target_is_refused() -> Result<(), Box<dyn Error>> {
    let (succeeded, message) = PhaseOneProject::refusal(&[
        PhaseOneProject::NATIVE_BUNDLE,
        PhaseOneProject::TARGET,
        PhaseOneProject::WEB,
    ])?;
    assert!(!succeeded, "{message}");
    assert!(
        message.contains(PhaseOneProject::NATIVE_TARGET),
        "{message}"
    );
    Ok(())
}

#[test]
fn preview_for_all_targets_is_refused() -> Result<(), Box<dyn Error>> {
    let (succeeded, message) =
        PhaseOneProject::refusal(&[PhaseOneProject::PREVIEW, PhaseOneProject::TARGET, "all"])?;
    assert!(!succeeded, "{message}");
    assert!(
        message.contains(PhaseOneProject::EXACTLY_ONE_TARGET),
        "{message}"
    );
    Ok(())
}

#[test]
fn bundle_native_without_a_target_is_refused() -> Result<(), Box<dyn Error>> {
    let (succeeded, message) =
        PhaseOneProject::refusal(&[PhaseOneProject::BUNDLE, PhaseOneProject::NATIVE])?;
    assert!(!succeeded, "{message}");
    assert!(
        message.contains(PhaseOneProject::EXACTLY_ONE_TARGET),
        "{message}"
    );
    Ok(())
}

#[test]
fn bundle_native_for_the_web_target_is_refused() -> Result<(), Box<dyn Error>> {
    let (succeeded, message) = PhaseOneProject::refusal(&[
        PhaseOneProject::BUNDLE,
        PhaseOneProject::NATIVE,
        PhaseOneProject::TARGET,
        PhaseOneProject::WEB,
    ])?;
    assert!(!succeeded, "{message}");
    assert!(
        message.contains(PhaseOneProject::NATIVE_TARGET),
        "{message}"
    );
    Ok(())
}

#[test]
fn multi_target_bundles_publish_each_target_exactly_one_level_below_the_output()
-> Result<(), Box<dyn Error>> {
    let workspace = tempfile::tempdir()?;
    let project = PhaseOneProject::init(workspace.path(), "multi-target")?;
    let output = workspace.path().join(PhaseOneProject::OUTPUT);
    let bundled = PhaseOneProject::run_into(
        &[
            PhaseOneProject::BUNDLE,
            PhaseOneProject::TARGET,
            "web,macos,ios,android",
            PhaseOneProject::SKIP_PACKAGE,
        ],
        &project,
        &output,
    )?;
    assert!(
        bundled.status.success(),
        "{}",
        PhaseOneProject::stderr(&bundled)
    );
    assert!(output.join("web/index.html").is_file());
    assert!(PhaseOneProject::published_once(
        &output,
        PhaseOneProject::MACOS
    ));
    assert!(PhaseOneProject::published_once(
        &output,
        PhaseOneProject::IOS
    ));
    assert!(PhaseOneProject::published_once(
        &output,
        PhaseOneProject::ANDROID
    ));
    Ok(())
}

#[cfg(not(target_os = "macos"))]
#[test]
fn apple_targets_stage_off_a_mac_without_their_icon_and_say_so() -> Result<(), Box<dyn Error>> {
    let workspace = tempfile::tempdir()?;
    let project = PhaseOneProject::init(workspace.path(), "apple-icon")?;
    let manifest_path = project.join(PhaseOneProject::MANIFEST);
    let mut manifest: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&manifest_path)?)?;
    manifest["icons"] = serde_json::json!([{ "src": "/shared/icons/app.png", "sizes": "512x512" }]);
    std::fs::write(&manifest_path, manifest.to_string())?;
    PhaseOneProject::write(&project, "client/shared/icons/app.png", "not a real png")?;
    let output = workspace.path().join(PhaseOneProject::OUTPUT);
    let bundled = PhaseOneProject::run_into(
        &[
            PhaseOneProject::BUNDLE,
            PhaseOneProject::TARGET,
            "macos,ios",
            PhaseOneProject::SKIP_PACKAGE,
            PhaseOneProject::NO_INCREMENTAL,
        ],
        &project,
        &output,
    )?;
    assert!(
        bundled.status.success(),
        "{}",
        PhaseOneProject::stderr(&bundled)
    );
    let printed = PhaseOneProject::stdout(&bundled);
    assert!(output.join("macos/web/shared/icons/app.png").is_file());
    assert!(output.join("ios/web/shared/icons/app.png").is_file());
    assert!(
        printed.contains("the macos app was staged without its icon"),
        "{printed}"
    );
    assert!(
        printed.contains("the ios app was staged without its icon"),
        "{printed}"
    );
    Ok(())
}

#[test]
fn a_second_native_bundle_reuses_the_previous_web_stage() -> Result<(), Box<dyn Error>> {
    let workspace = tempfile::tempdir()?;
    PhaseOneProject::write_incremental(workspace.path())?;
    let output = workspace.path().join(PhaseOneProject::OUTPUT);
    let (first, first_manifest) = PhaseOneProject::linux_bundle(workspace.path(), &output, &[])?;
    let (second, second_manifest) = PhaseOneProject::linux_bundle(workspace.path(), &output, &[])?;
    assert!(first.contains(PhaseOneProject::FIRST_BUILD), "{first}");
    assert!(
        second.contains(PhaseOneProject::NOTHING_COMPILED),
        "{second}"
    );
    assert!(!second.contains(PhaseOneProject::FIRST_BUILD), "{second}");
    assert_eq!(second_manifest, first_manifest);
    Ok(())
}

#[test]
fn a_native_bundle_without_incremental_builds_the_web_stage_again() -> Result<(), Box<dyn Error>> {
    let workspace = tempfile::tempdir()?;
    PhaseOneProject::write_incremental(workspace.path())?;
    let output = workspace.path().join(PhaseOneProject::OUTPUT);
    let (_first, first_manifest) = PhaseOneProject::linux_bundle(workspace.path(), &output, &[])?;
    let (forced, forced_manifest) = PhaseOneProject::linux_bundle(
        workspace.path(),
        &output,
        &[PhaseOneProject::NO_INCREMENTAL],
    )?;
    assert!(forced.contains(PhaseOneProject::FIRST_BUILD), "{forced}");
    assert_eq!(forced_manifest, first_manifest);
    Ok(())
}

#[test]
fn generated_project_builds_deterministically_with_the_real_binary() -> Result<(), Box<dyn Error>> {
    let workspace = tempfile::tempdir()?;
    let project = workspace.path().join("hello");
    let initialized = PhaseOneProject::run(
        &[PhaseOneProject::INIT, "--name", "Hello <World>"],
        &project,
    )?;
    assert!(
        initialized.status.success(),
        "{}",
        PhaseOneProject::stderr(&initialized)
    );
    assert!(PhaseOneProject::stdout(&initialized).contains("Initialized"));
    let first = PhaseOneProject::run(&[PhaseOneProject::BUILD], &project)?;
    assert!(
        first.status.success(),
        "{}",
        PhaseOneProject::stderr(&first)
    );
    assert!(PhaseOneProject::stdout(&first).contains("Built 1 route"));
    let first_files = PhaseOneProject::files_below(&project.join(PhaseOneProject::DIST))?;
    let second = PhaseOneProject::run(&[PhaseOneProject::BUILD], &project)?;
    assert!(
        second.status.success(),
        "{}",
        PhaseOneProject::stderr(&second)
    );
    assert_eq!(
        first_files,
        PhaseOneProject::files_below(&project.join(PhaseOneProject::DIST))?
    );
    let html = std::fs::read_to_string(project.join("dist/index.html"))?;
    let service = std::fs::read_to_string(project.join(PhaseOneProject::SHELL_SERVICE))?;
    let manifest = std::fs::read_to_string(project.join("dist/route-manifest.json"))?;
    assert!(html.starts_with("<!doctype html>"), "{html}");
    assert!(
        service.contains("this.documentTitle.set(\"Hello <World>\")"),
        "{service}"
    );
    assert!(
        project
            .join("dist/.tachyon/services/ShellService.js")
            .is_file()
    );
    assert!(manifest.ends_with('\n'), "{manifest}");
    assert!(manifest.contains("\"contract_version\": 1"), "{manifest}");
    assert!(manifest.contains("\"route\": \"/\""), "{manifest}");
    Ok(())
}

#[test]
fn a_bundle_publishes_the_web_bundle_under_dist_web() -> Result<(), Box<dyn Error>> {
    let workspace = tempfile::tempdir()?;
    let project = PhaseOneProject::init(workspace.path(), "public-surface")?;
    let bundled = PhaseOneProject::run(&[PhaseOneProject::BUNDLE], &project)?;
    assert!(
        bundled.status.success(),
        "{}",
        PhaseOneProject::stderr(&bundled)
    );
    assert!(project.join("dist/web/index.html").is_file());
    Ok(())
}

#[test]
fn static_tac_pages_compile_in_canonical_route_order() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    let root = project.path();
    PhaseOneProject::write(root, "client/pages/zeta/view.html", "<test-view3 />")?;
    PhaseOneProject::write(
        root,
        "client/components/test/view3/view.html",
        "<main>Zeta</main>",
    )?;
    PhaseOneProject::write(root, "client/pages/about/view.html", "<test-view4 />")?;
    PhaseOneProject::write(
        root,
        "client/components/test/view4/view.html",
        "<main>About</main>",
    )?;
    let built = PhaseOneProject::run(&[PhaseOneProject::BUILD], root)?;
    assert!(
        built.status.success(),
        "{}",
        PhaseOneProject::stderr(&built)
    );
    assert!(root.join("dist/about/index.html").is_file());
    assert!(root.join("dist/zeta/index.html").is_file());
    let manifest = std::fs::read_to_string(
        root.join(PhaseOneProject::DIST)
            .join(PhaseOneProject::ROUTE_MANIFEST),
    )?;
    let about = manifest.find("\"/about\"").ok_or("no about route")?;
    let zeta = manifest.find("\"/zeta\"").ok_or("no zeta route")?;
    assert!(about < zeta, "{manifest}");
    Ok(())
}

#[test]
fn an_empty_project_fails_with_a_human_diagnostic() -> Result<(), Box<dyn Error>> {
    let empty = tempfile::tempdir()?;
    let built = PhaseOneProject::run(&[PhaseOneProject::BUILD], empty.path())?;
    let message = PhaseOneProject::stderr(&built);
    assert!(!built.status.success(), "{message}");
    assert!(message.contains("error[YC1002]"), "{message}");
    Ok(())
}

#[test]
fn json_diagnostics_name_the_contract_the_code_and_the_file() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    PhaseOneProject::write(project.path(), PhaseOneProject::PAGE, "<test-view5 />")?;
    PhaseOneProject::write(
        project.path(),
        PhaseOneProject::IF_VIEW,
        "<main><if condition=\"ready\">Later</if></main>",
    )?;
    let built = PhaseOneProject::command()
        .args(["--diagnostic-format", "json"])
        .arg(PhaseOneProject::BUILD)
        .arg(project.path())
        .output()?;
    assert!(!built.status.success());
    let report: serde_json::Value = serde_json::from_slice(&built.stderr)?;
    assert_eq!(report["contract_version"], 2);
    assert_eq!(report["diagnostics"][0]["code"], "KW1367");
    assert_eq!(
        report["diagnostics"][0]["spans"][0]["file"],
        PhaseOneProject::IF_VIEW
    );
    Ok(())
}

#[test]
fn a_yon_html_file_fails_without_replacing_the_output() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    PhaseOneProject::write_known_good(project.path())?;
    let first = PhaseOneProject::run(&[PhaseOneProject::BUILD], project.path())?;
    assert!(
        first.status.success(),
        "{}",
        PhaseOneProject::stderr(&first)
    );
    let published = PhaseOneProject::files_below(&project.path().join(PhaseOneProject::DIST))?;
    PhaseOneProject::write(project.path(), "server/yon.html", "<main>Collision</main>")?;
    let refused = PhaseOneProject::run(&[PhaseOneProject::BUILD], project.path())?;
    let message = PhaseOneProject::stderr(&refused);
    assert!(!refused.status.success(), "{message}");
    assert!(message.contains("YC1008"), "{message}");
    assert!(message.contains("Content-Type: text/html"), "{message}");
    assert_eq!(
        published,
        PhaseOneProject::files_below(&project.path().join(PhaseOneProject::DIST))?
    );
    Ok(())
}

#[test]
fn a_file_beside_a_page_fails_without_replacing_the_output() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    PhaseOneProject::write_known_good(project.path())?;
    let first = PhaseOneProject::run(&[PhaseOneProject::BUILD], project.path())?;
    assert!(
        first.status.success(),
        "{}",
        PhaseOneProject::stderr(&first)
    );
    let published = PhaseOneProject::files_below(&project.path().join(PhaseOneProject::DIST))?;
    PhaseOneProject::write(project.path(), "client/pages/view.rs", "struct Handler;")?;
    let refused = PhaseOneProject::run(&[PhaseOneProject::BUILD], project.path())?;
    let message = PhaseOneProject::stderr(&refused);
    assert!(!refused.status.success(), "{message}");
    assert!(message.contains("YC1309"), "{message}");
    assert_eq!(
        published,
        PhaseOneProject::files_below(&project.path().join(PhaseOneProject::DIST))?
    );
    Ok(())
}

#[test]
fn init_refuses_a_folder_that_is_not_empty_and_keeps_its_files() -> Result<(), Box<dyn Error>> {
    let workspace = tempfile::tempdir()?;
    let occupied = workspace.path().join("occupied");
    PhaseOneProject::write(
        &occupied,
        PhaseOneProject::KEPT_FILE,
        PhaseOneProject::KEPT_TEXT,
    )?;
    let refused = PhaseOneProject::run(&[PhaseOneProject::INIT], &occupied)?;
    let message = PhaseOneProject::stderr(&refused);
    assert!(!refused.status.success(), "{message}");
    assert!(message.contains("KW1402"), "{message}");
    assert_eq!(
        std::fs::read_to_string(occupied.join(PhaseOneProject::KEPT_FILE))?,
        PhaseOneProject::KEPT_TEXT
    );
    Ok(())
}
