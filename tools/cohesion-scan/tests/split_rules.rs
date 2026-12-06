use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

type TestResult = Result<(), Box<dyn Error>>;

struct SplitRules {
    names: BTreeMap<String, String>,
    edges: BTreeMap<String, Vec<String>>,
}

impl SplitRules {
    const KWYCKR: &'static str = "kwyckr";
    const KYCKR: &'static str = "kyckr";
    const KWYCKR_CLI: &'static str = "kwyckr-cli";
    const KYCKR_CLI: &'static str = "kyckr-cli";
    const KYCKR_STORAGE: &'static str = "kyckr-storage";
    const KYCKR_HANDLER: &'static str = "kyckr-handler";
    const KWYCKR_MIGRATE: &'static str = "kwyckr-migrate";
    const DYCKR_CLI: &'static str = "dyckr-cli";
    const TACHYON_CORE: &'static str = "tachyon-core";
    const TACHYON_CLI: &'static str = "tachyon-cli";
    const TRANSITION: [&'static str; 2] = [Self::TACHYON_CLI, Self::TACHYON_CORE];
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
    const KWYCKR_CLI_BANNED: [&'static str; 10] = [
        "kyckr::",
        "kyckr_cli",
        "tachyon_core",
        "tachyon_cli",
        "serve --backend",
        "BackendLaunch",
        "BackendProcess::start",
        "BackendSupervisor",
        "SplitServer",
        "\"kyckr\"",
    ];
    const KYCKR_CLI_BANNED: [&'static str; 6] = [
        "kwyckr::",
        "kwyckr_cli",
        "tachyon_core",
        "tachyon_cli",
        "FrontendServer",
        "\"kwyckr\"",
    ];

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn load() -> Result<Self, Box<dyn Error>> {
        let metadata = Self::metadata(&Self::METADATA_ARGUMENTS)?;
        let folders = Self::package_folders(&metadata);
        Self::require_inside(&Self::outside_dependencies(&metadata, &folders))?;
        Ok(Self {
            names: Self::package_names(&metadata),
            edges: Self::dependency_edges(&metadata, &folders),
        })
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

    fn package_names(metadata: &serde_json::Value) -> BTreeMap<String, String> {
        Self::packages(metadata)
            .map(|package| (Self::text(&package["id"]), Self::text(&package["name"])))
            .collect()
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

    fn dependency_edges(
        metadata: &serde_json::Value,
        folders: &BTreeMap<PathBuf, String>,
    ) -> BTreeMap<String, Vec<String>> {
        Self::packages(metadata)
            .map(|package| {
                (
                    Self::text(&package["id"]),
                    Self::path_dependencies(package, folders),
                )
            })
            .collect()
    }

    fn path_dependencies(
        package: &serde_json::Value,
        folders: &BTreeMap<PathBuf, String>,
    ) -> Vec<String> {
        Self::path_entries(package)
            .filter_map(|(_name, path)| folders.get(Path::new(path)).cloned())
            .collect()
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

    fn text(value: &serde_json::Value) -> String {
        value.as_str().unwrap_or_default().to_owned()
    }

    fn reached(&self, start: &str) -> BTreeSet<String> {
        let mut seen = BTreeSet::new();
        let mut pending: Vec<String> = self.ids_named(start);
        while let Some(current) = pending.pop() {
            for next in self.edges.get(&current).into_iter().flatten() {
                if seen.insert(next.clone()) {
                    pending.push(next.clone());
                }
            }
        }
        seen.iter().map(|id| self.name_of(id)).collect()
    }

    fn ids_named(&self, name: &str) -> Vec<String> {
        self.names
            .iter()
            .filter(|(_id, known)| known.as_str() == name)
            .map(|(id, _known)| id.clone())
            .collect()
    }

    fn name_of(&self, id: &str) -> String {
        self.names.get(id).cloned().unwrap_or_default()
    }

    fn reaches_any(&self, start: &str, banned: &[&str]) -> Vec<String> {
        let reached = self.reached(start);
        banned
            .iter()
            .filter(|name| reached.contains(**name))
            .map(|name| (*name).to_owned())
            .collect()
    }

    fn reaching_both_products(&self) -> Vec<String> {
        let mut found: BTreeSet<String> = BTreeSet::new();
        for name in self.names.values() {
            let reached = self.reached(name);
            if [
                reached.contains(Self::KWYCKR),
                reached.contains(Self::KYCKR),
            ] == [true, true]
            {
                found.insert(name.clone());
            }
        }
        found.into_iter().collect()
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
fn kwyckr_cli_reaches_neither_kyckr_nor_kyckr_cli() -> TestResult {
    let rules = SplitRules::load()?;
    let found = rules.reaches_any(
        SplitRules::KWYCKR_CLI,
        &[SplitRules::KYCKR, SplitRules::KYCKR_CLI],
    );
    assert!(found.is_empty(), "kwyckr-cli reaches {found:?}");
    Ok(())
}

#[test]
fn kyckr_cli_reaches_neither_kwyckr_nor_kwyckr_cli() -> TestResult {
    let rules = SplitRules::load()?;
    let found = rules.reaches_any(
        SplitRules::KYCKR_CLI,
        &[SplitRules::KWYCKR, SplitRules::KWYCKR_CLI],
    );
    assert!(found.is_empty(), "kyckr-cli reaches {found:?}");
    Ok(())
}

#[test]
fn kyckr_storage_reaches_no_frontend_or_backend_crate_above_it() -> TestResult {
    let rules = SplitRules::load()?;
    let found = rules.reaches_any(
        SplitRules::KYCKR_STORAGE,
        &[
            SplitRules::KWYCKR,
            SplitRules::KWYCKR_CLI,
            SplitRules::KYCKR,
            SplitRules::KYCKR_CLI,
            SplitRules::TACHYON_CORE,
            SplitRules::TACHYON_CLI,
        ],
    );
    assert!(found.is_empty(), "kyckr-storage reaches {found:?}");
    Ok(())
}

#[test]
fn kyckr_handler_reaches_no_frontend_or_backend_crate_above_it() -> TestResult {
    let rules = SplitRules::load()?;
    let found = rules.reaches_any(
        SplitRules::KYCKR_HANDLER,
        &[
            SplitRules::KWYCKR,
            SplitRules::KWYCKR_CLI,
            SplitRules::KYCKR,
            SplitRules::KYCKR_CLI,
            SplitRules::TACHYON_CORE,
            SplitRules::TACHYON_CLI,
        ],
    );
    assert!(found.is_empty(), "kyckr-handler reaches {found:?}");
    Ok(())
}

#[test]
fn kwyckr_migrate_reaches_no_backend_crate() -> TestResult {
    let rules = SplitRules::load()?;
    let found = rules.reaches_any(
        SplitRules::KWYCKR_MIGRATE,
        &[
            SplitRules::KYCKR,
            SplitRules::KYCKR_CLI,
            SplitRules::KYCKR_HANDLER,
            SplitRules::KYCKR_STORAGE,
            SplitRules::TACHYON_CORE,
            SplitRules::TACHYON_CLI,
        ],
    );
    assert!(found.is_empty(), "kwyckr-migrate reaches {found:?}");
    Ok(())
}

#[test]
fn the_kwyckr_and_kyckr_libraries_never_reach_each_other() -> TestResult {
    let rules = SplitRules::load()?;
    let from_frontend = rules.reaches_any(SplitRules::KWYCKR, &[SplitRules::KYCKR]);
    let from_backend = rules.reaches_any(SplitRules::KYCKR, &[SplitRules::KWYCKR]);
    assert!(from_frontend.is_empty(), "kwyckr reaches {from_frontend:?}");
    assert!(from_backend.is_empty(), "kyckr reaches {from_backend:?}");
    Ok(())
}

#[test]
fn dyckr_cli_reaches_no_product_crate() -> TestResult {
    let rules = SplitRules::load()?;
    let found = rules.reaches_any(
        SplitRules::DYCKR_CLI,
        &[
            SplitRules::KWYCKR,
            SplitRules::KWYCKR_CLI,
            SplitRules::KYCKR,
            SplitRules::KYCKR_CLI,
            SplitRules::TACHYON_CORE,
            SplitRules::TACHYON_CLI,
        ],
    );
    assert!(found.is_empty(), "dyckr-cli reaches {found:?}");
    Ok(())
}

#[test]
fn only_the_transition_crates_reach_both_products() -> TestResult {
    let rules = SplitRules::load()?;
    let found = rules.reaching_both_products();
    assert_eq!(
        found,
        SplitRules::TRANSITION.map(str::to_owned).to_vec(),
        "only the transition crates (removed at S7) may reach both kwyckr and kyckr"
    );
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

#[test]
fn kyckr_cli_source_starts_no_process_and_names_no_frontend() -> TestResult {
    let files = SplitRules::source_text(SplitRules::KYCKR_CLI)?;
    let starts = SplitRules::lines_with(&files, SplitRules::PROCESS_START);
    let found = SplitRules::banned_lines(&files, &SplitRules::KYCKR_CLI_BANNED);
    assert!(starts.is_empty(), "{starts:?}");
    assert!(found.is_empty(), "{found:?}");
    Ok(())
}
