use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

type TestResult = Result<(), Box<dyn Error>>;

struct ApiProject;

impl ApiProject {
    const CONTROLLER: &'static str = "server/controllers/ItemsController.js";
    const BASELINE: &'static str = "server/api-baseline.json";
    const SETTINGS_FILE: &'static str = ".yckr/config.json";
    const SETTINGS_FORMAT: u32 = 1;
    #[cfg(windows)]
    const HOME_VARIABLE: &'static str = "USERPROFILE";
    #[cfg(not(windows))]
    const HOME_VARIABLE: &'static str = "HOME";
    const REMOVED_ROUTE: &'static str = "/items/echo";
    const HELP: &'static str = "--help";
    const API: &'static str = "api";
    const BUNDLE: &'static str = "bundle";
    const CACHE: &'static str = "cache";
    const DOCTOR: &'static str = "doctor";
    const MIGRATE: &'static str = "migrate";
    const WRITE_FIX: &'static str = "migrate fix --write";
    const RUNTIME: &'static str = "runtime";
    const KEPT_FILE: &'static str = "kept/file";
    const CLEARED: &'static str = "Cleared yckr runtime and build caches under";

    const BOTH_ROUTES: &'static str = r"@RequestRoute('/items')
@Public
export class ItemsController {
  /** @param {number} id */
  @GetRoute('/{id}')
  get(@FromPath id) {
    return { id };
  }

  /** @param {string} name */
  @PostRoute('/echo')
  postEcho(@FromQuery name) {
    return { name };
  }
}
";

    const ONE_ROUTE: &'static str = r"@RequestRoute('/items')
@Public
export class ItemsController {
  /** @param {number} id */
  @GetRoute('/{id}')
  get(@FromPath id) {
    return { id };
  }
}
";

    fn kwyckr() -> Command {
        Command::new(env!("CARGO_BIN_EXE_kwyckr"))
    }

    fn run(arguments: &[&str]) -> Result<Output, Box<dyn Error>> {
        Ok(Self::kwyckr().args(arguments).output()?)
    }

    fn run_on(arguments: &[&str], project: &Path) -> Result<Output, Box<dyn Error>> {
        Ok(Self::kwyckr().args(arguments).arg(project).output()?)
    }

    fn run_with_cache(
        arguments: &[&str],
        home: &Path,
        cache: &Path,
    ) -> Result<Output, Box<dyn Error>> {
        let settings = serde_json::json!({
            "format": Self::SETTINGS_FORMAT,
            "cache": { "dir": cache },
        });
        Self::write(&home.join(Self::SETTINGS_FILE), &settings.to_string())?;
        Ok(Self::kwyckr()
            .args(arguments)
            .env(Self::HOME_VARIABLE, home)
            .output()?)
    }

    fn write(path: &Path, contents: &str) -> TestResult {
        std::fs::create_dir_all(path.parent().ok_or("the file has no folder")?)?;
        std::fs::write(path, contents)?;
        Ok(())
    }

    fn cleared_line(cache: &Path) -> String {
        format!("{} {}\n", Self::CLEARED, cache.display())
    }

    fn stdout(output: &Output) -> String {
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    fn stderr(output: &Output) -> String {
        String::from_utf8_lossy(&output.stderr).into_owned()
    }

    fn initialized(workspace: &Path, name: &str) -> Result<PathBuf, Box<dyn Error>> {
        let project = workspace.join(name);
        let init = Self::kwyckr()
            .arg("init")
            .arg(&project)
            .arg("--skip-tools")
            .output()?;
        assert!(init.status.success(), "{}", Self::stderr(&init));
        Ok(project)
    }

    fn heading(report: &str, platform: &str) -> bool {
        report.contains(&format!("\n{platform}\n\n"))
    }
}

#[test]
fn api_freeze_saves_the_baseline_that_later_bundles_enforce() -> TestResult {
    let workspace = tempfile::tempdir()?;
    let project = ApiProject::initialized(workspace.path(), "frozen")?;
    ApiProject::write(
        &project.join(ApiProject::CONTROLLER),
        ApiProject::BOTH_ROUTES,
    )?;

    let frozen = ApiProject::run_on(&[ApiProject::API, "freeze"], &project)?;
    assert!(frozen.status.success(), "{}", ApiProject::stderr(&frozen));
    assert!(ApiProject::stdout(&frozen).contains("Wrote the API baseline"));
    let baseline = std::fs::read_to_string(project.join(ApiProject::BASELINE))?;
    assert!(baseline.contains(ApiProject::REMOVED_ROUTE), "{baseline}");
    assert!(baseline.contains("application_version"), "{baseline}");

    let unchanged = ApiProject::run_on(&[ApiProject::BUNDLE], &project)?;
    assert!(
        unchanged.status.success(),
        "{}",
        ApiProject::stderr(&unchanged)
    );

    ApiProject::write(&project.join(ApiProject::CONTROLLER), ApiProject::ONE_ROUTE)?;
    let broken = ApiProject::run_on(&[ApiProject::BUNDLE], &project)?;
    let message = ApiProject::stderr(&broken);
    assert!(!broken.status.success(), "{message}");
    assert!(message.contains("KW1338"), "{message}");
    assert!(message.contains(ApiProject::REMOVED_ROUTE), "{message}");
    Ok(())
}

#[test]
fn cache_status_and_clean_work_on_the_cache_dir_of_the_machine_settings() -> TestResult {
    let home = tempfile::tempdir()?;
    let cache = tempfile::tempdir()?;
    ApiProject::write(
        &cache.path().join("runtime/native-v1/entry"),
        ApiProject::RUNTIME,
    )?;
    ApiProject::write(&cache.path().join("go-wasm/build/output"), "build")?;
    ApiProject::write(&cache.path().join(ApiProject::KEPT_FILE), "not ours")?;

    let status = ApiProject::run_with_cache(&[ApiProject::CACHE], home.path(), cache.path())?;
    assert!(status.status.success(), "{}", ApiProject::stderr(&status));
    let report = ApiProject::stdout(&status);
    assert!(report.contains("Runtime entries: 1"), "{report}");
    assert!(
        report.contains("Build cache go-wasm: 1 entries"),
        "{report}"
    );

    let cleaned =
        ApiProject::run_with_cache(&[ApiProject::CACHE, "clean"], home.path(), cache.path())?;
    assert!(cleaned.status.success(), "{}", ApiProject::stderr(&cleaned));
    assert_eq!(
        ApiProject::stdout(&cleaned),
        ApiProject::cleared_line(cache.path())
    );
    assert!(!cache.path().join(ApiProject::RUNTIME).exists());
    assert!(!cache.path().join("go-wasm").exists());
    assert!(cache.path().join(ApiProject::KEPT_FILE).is_file());
    Ok(())
}

#[test]
fn bundle_explain_targets_reports_support_without_building() -> TestResult {
    let workspace = tempfile::tempdir()?;
    let project = ApiProject::initialized(workspace.path(), "explained")?;

    let explained = ApiProject::kwyckr()
        .arg(ApiProject::BUNDLE)
        .arg(&project)
        .args(["--explain-targets", "--target", "web"])
        .output()?;
    assert!(
        explained.status.success(),
        "{}",
        ApiProject::stderr(&explained)
    );
    let report = ApiProject::stdout(&explained);
    assert!(report.starts_with("Web\n"), "{report}");
    assert!(!ApiProject::heading(&report, "macOS"), "{report}");
    assert!(!ApiProject::heading(&report, "Windows"), "{report}");
    assert!(!ApiProject::heading(&report, "Linux"), "{report}");
    assert!(!ApiProject::heading(&report, "iOS"), "{report}");
    assert!(!ApiProject::heading(&report, "Android"), "{report}");
    assert!(!project.join("dist").exists());
    Ok(())
}

#[test]
fn doctor_yes_without_install_is_refused_before_anything_runs() -> TestResult {
    let refused = ApiProject::run(&[ApiProject::DOCTOR, "--yes"])?;
    assert_eq!(
        refused.status.code(),
        Some(2),
        "{}",
        ApiProject::stderr(&refused)
    );
    Ok(())
}

#[test]
fn doctor_install_with_json_is_refused_before_anything_runs() -> TestResult {
    let refused = ApiProject::run(&[ApiProject::DOCTOR, "--install", "--json"])?;
    assert_eq!(
        refused.status.code(),
        Some(2),
        "{}",
        ApiProject::stderr(&refused)
    );
    Ok(())
}

#[test]
fn dev_still_accepts_the_bundle_watch_flag() -> TestResult {
    let accepted = ApiProject::run(&["dev", "--bundle-watch", ApiProject::HELP])?;
    assert!(
        accepted.status.success(),
        "{}",
        ApiProject::stderr(&accepted)
    );
    Ok(())
}

#[test]
fn preview_still_accepts_the_skip_native_checks_flag() -> TestResult {
    let accepted = ApiProject::run(&["preview", "--skip-native-checks", ApiProject::HELP])?;
    assert!(
        accepted.status.success(),
        "{}",
        ApiProject::stderr(&accepted)
    );
    Ok(())
}

#[test]
fn doctor_migrate_and_api_help_describe_what_they_do() -> TestResult {
    let help = ApiProject::run(&["help"])?;
    assert!(help.status.success(), "{}", ApiProject::stderr(&help));
    let help = ApiProject::stdout(&help);
    assert!(help.contains(ApiProject::DOCTOR), "{help}");
    assert!(help.contains(ApiProject::MIGRATE), "{help}");
    assert!(help.contains(ApiProject::API), "{help}");

    let migrate = ApiProject::run(&[ApiProject::MIGRATE, ApiProject::HELP])?;
    assert!(migrate.status.success(), "{}", ApiProject::stderr(&migrate));
    let migrate = ApiProject::stdout(&migrate);
    assert!(migrate.contains("does not yet support"), "{migrate}");
    assert!(migrate.contains("automatic fixes"), "{migrate}");
    assert!(migrate.contains(ApiProject::WRITE_FIX), "{migrate}");

    let api = ApiProject::run(&[ApiProject::API, ApiProject::HELP])?;
    assert!(api.status.success(), "{}", ApiProject::stderr(&api));
    let api = ApiProject::stdout(&api);
    assert!(api.contains("baseline"), "{api}");
    assert!(!api.contains("or check"), "{api}");
    Ok(())
}

#[test]
fn the_migrate_help_names_the_command_that_writes_the_fixes() -> TestResult {
    let migrate = Command::new(env!("CARGO_BIN_EXE_kwyckr"))
        .args([ApiProject::MIGRATE, ApiProject::HELP])
        .output()?;
    assert!(migrate.status.success(), "{}", ApiProject::stderr(&migrate));
    let text = ApiProject::stdout(&migrate);
    assert!(text.contains(ApiProject::WRITE_FIX), "{text}");
    Ok(())
}

#[test]
fn bundle_accepts_a_jobs_count() -> TestResult {
    let accepted = ApiProject::run(&["bundle", "--jobs", "2", ApiProject::HELP])?;
    assert!(
        accepted.status.success(),
        "{}",
        ApiProject::stderr(&accepted)
    );
    Ok(())
}

#[test]
fn bundle_refuses_zero_jobs() -> TestResult {
    let refused = ApiProject::run(&["bundle", "--jobs", "0"])?;
    assert!(!refused.status.success());
    Ok(())
}

#[test]
fn preview_accepts_the_allow_untested_flag() -> TestResult {
    let accepted = ApiProject::run(&["preview", "--allow-untested", ApiProject::HELP])?;
    assert!(
        accepted.status.success(),
        "{}",
        ApiProject::stderr(&accepted)
    );
    Ok(())
}
