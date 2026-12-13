use std::collections::BTreeMap;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

type TestResult = Result<(), Box<dyn Error>>;

struct SplitRules;

impl SplitRules {
    const KWYCKR_CLI: &'static str = "kwyckr-cli";
    const BACKEND_CRATES: [&'static str; 6] = [
        "kyckr",
        "kyckr-cli",
        "kyckr-handler",
        "kyckr-storage",
        "tachyon-core",
        "tachyon-cli",
    ];
    const PROCESS_START: &'static str = "Command::new(";
    const KILL_START: &'static str = "Command::new(Self::KILL)";
    const TASKLIST_START: &'static str = "Command::new(Self::tasklist())";
    const METADATA_ARGUMENTS: [&'static str; 6] = [
        "metadata",
        "--format-version",
        "1",
        "--no-deps",
        "--locked",
        "--offline",
    ];
    const STDERR_SHOWN: usize = 2000;
    const KWYCKR_CLI_BANNED: [&'static str; 9] = [
        "kyckr::",
        "kyckr_cli",
        "tachyon_core",
        "tachyon_cli",
        "serve --backend",
        "BackendLaunch",
        "BackendSupervisor",
        "SplitServer",
        "\"kyckr\"",
    ];

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn metadata(arguments: &[&str]) -> Result<serde_json::Value, Box<dyn Error>> {
        let output = Command::new(env!("CARGO"))
            .args(arguments)
            .current_dir(Self::root())
            .output()?;
        Self::require_success(&output)?;
        Ok(serde_json::from_slice(&output.stdout)?)
    }

    fn require_success(output: &Output) -> Result<(), Box<dyn Error>> {
        if output.status.success() {
            return Ok(());
        }
        let code = output
            .status
            .code()
            .map_or_else(|| output.status.to_string(), |code| code.to_string());
        let stderr: String = String::from_utf8_lossy(&output.stderr)
            .chars()
            .take(Self::STDERR_SHOWN)
            .collect();
        Err(format!("cargo metadata exited with {code}: {stderr}").into())
    }

    fn packages(metadata: &serde_json::Value) -> impl Iterator<Item = &serde_json::Value> {
        metadata["packages"].as_array().into_iter().flatten()
    }

    fn package_folders(metadata: &serde_json::Value) -> BTreeMap<PathBuf, String> {
        Self::packages(metadata)
            .map(|package| (Self::folder_of(package), Self::text(&package["id"])))
            .collect()
    }

    fn folder_of(package: &serde_json::Value) -> PathBuf {
        Path::new(package["manifest_path"].as_str().unwrap_or_default())
            .parent()
            .map_or_else(PathBuf::new, Path::to_path_buf)
    }

    fn path_entries(package: &serde_json::Value) -> impl Iterator<Item = (String, &str)> {
        package["dependencies"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Self::path_entry)
    }

    fn path_entry(dependency: &serde_json::Value) -> Option<(String, &str)> {
        let path = dependency["path"].as_str()?;
        Some((Self::text(&dependency["name"]), path))
    }

    fn outside_dependencies(
        metadata: &serde_json::Value,
        folders: &BTreeMap<PathBuf, String>,
    ) -> Vec<String> {
        Self::packages(metadata)
            .flat_map(|package| Self::outside_of(package, folders))
            .collect()
    }

    fn outside_of(package: &serde_json::Value, folders: &BTreeMap<PathBuf, String>) -> Vec<String> {
        let owner = Self::text(&package["name"]);
        Self::path_entries(package)
            .filter(|(_name, path)| !folders.contains_key(Path::new(path)))
            .map(|(name, path)| format!("{owner} -> {name} at {path}"))
            .collect()
    }

    fn require_inside(outside: &[String]) -> Result<(), Box<dyn Error>> {
        if outside.is_empty() {
            return Ok(());
        }
        Err(format!(
            "path dependencies outside the workspace: {}",
            outside.join("; ")
        )
        .into())
    }

    fn backend_dependencies(metadata: &serde_json::Value) -> Vec<String> {
        Self::packages(metadata)
            .flat_map(Self::backend_dependencies_of)
            .collect()
    }

    fn backend_dependencies_of(package: &serde_json::Value) -> Vec<String> {
        let owner = Self::text(&package["name"]);
        Self::dependency_names(package)
            .filter(|name| Self::BACKEND_CRATES.contains(&name.as_str()))
            .map(|name| format!("{owner} -> {name}"))
            .collect()
    }

    fn dependency_names(package: &serde_json::Value) -> impl Iterator<Item = String> {
        package["dependencies"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|dependency| Self::text(&dependency["name"]))
    }

    fn text(value: &serde_json::Value) -> String {
        value.as_str().unwrap_or_default().to_owned()
    }

    fn source_text(crate_folder: &str) -> Result<Vec<(PathBuf, String)>, Box<dyn Error>> {
        let mut pending = vec![Self::root().join("crates").join(crate_folder).join("src")];
        let mut files = Vec::new();
        while let Some(folder) = pending.pop() {
            for entry in std::fs::read_dir(&folder)? {
                let path = entry?.path();
                if path.is_dir() {
                    pending.push(path);
                } else if path.extension().is_some_and(|extension| extension == "rs") {
                    let text = std::fs::read_to_string(&path)?;
                    files.push((path, text));
                }
            }
        }
        Ok(files)
    }

    fn lines_with(files: &[(PathBuf, String)], needle: &str) -> Vec<String> {
        files
            .iter()
            .flat_map(|(path, text)| {
                text.lines()
                    .filter(move |line| line.contains(needle))
                    .map(move |line| format!("{}: {}", path.display(), line.trim()))
            })
            .collect()
    }

    fn banned_lines(files: &[(PathBuf, String)], banned: &[&str]) -> Vec<String> {
        banned
            .iter()
            .flat_map(|needle| Self::lines_with(files, needle))
            .collect()
    }
}

#[test]
fn a_failed_cargo_metadata_shows_its_exit_code_and_error_text() -> TestResult {
    let error = SplitRules::metadata(&["metadata", "--no-such-flag"])
        .err()
        .ok_or("cargo metadata with an unknown flag should fail")?
        .to_string();
    assert!(
        error.starts_with("cargo metadata exited with 1: "),
        "{error}"
    );
    assert!(error.contains("--no-such-flag"), "{error}");
    Ok(())
}

#[test]
fn every_path_dependency_is_a_workspace_member() -> TestResult {
    let metadata = SplitRules::metadata(&SplitRules::METADATA_ARGUMENTS)?;
    let folders = SplitRules::package_folders(&metadata);
    let outside = SplitRules::outside_dependencies(&metadata, &folders);
    assert_eq!(outside, Vec::<String>::new());
    Ok(())
}

#[test]
fn an_outside_path_dependency_names_the_package_the_dependency_and_the_path() -> TestResult {
    let error =
        SplitRules::require_inside(&[String::from("kwyckr -> helper at /elsewhere/helper")])
            .err()
            .ok_or("an outside path dependency should fail")?
            .to_string();
    assert_eq!(
        error,
        "path dependencies outside the workspace: kwyckr -> helper at /elsewhere/helper"
    );
    Ok(())
}

#[test]
fn no_workspace_package_depends_on_a_backend_crate() -> TestResult {
    let metadata = SplitRules::metadata(&SplitRules::METADATA_ARGUMENTS)?;
    let found = SplitRules::backend_dependencies(&metadata);
    assert!(found.is_empty(), "{found:?}");
    Ok(())
}

#[test]
fn kwyckr_cli_source_starts_no_process_but_kill_or_tasklist() -> TestResult {
    let files = SplitRules::source_text(SplitRules::KWYCKR_CLI)?;
    let starts = SplitRules::lines_with(&files, SplitRules::PROCESS_START);
    let kills = SplitRules::lines_with(&files, SplitRules::KILL_START);
    let tasklists = SplitRules::lines_with(&files, SplitRules::TASKLIST_START);
    assert_eq!(
        starts.len(),
        kills.len() + tasklists.len(),
        "kwyckr-cli may start only /bin/kill and tasklist: {starts:?}"
    );
    assert_eq!(kills.len(), 1, "{kills:?}");
    assert_eq!(tasklists.len(), 1, "{tasklists:?}");
    Ok(())
}

#[test]
fn kwyckr_cli_source_names_no_backend_crate_or_launcher() -> TestResult {
    let files = SplitRules::source_text(SplitRules::KWYCKR_CLI)?;
    let found = SplitRules::banned_lines(&files, &SplitRules::KWYCKR_CLI_BANNED);
    assert!(found.is_empty(), "{found:?}");
    Ok(())
}
