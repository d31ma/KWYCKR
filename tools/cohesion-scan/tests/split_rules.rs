use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;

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
    const DYCKR_CLI: &'static str = "dyckr-cli";
    const TACHYON_CORE: &'static str = "tachyon-core";
    const TACHYON_CLI: &'static str = "tachyon-cli";
    const TRANSITION: [&'static str; 2] = [Self::TACHYON_CLI, Self::TACHYON_CORE];
    const PROCESS_START: &'static str = "Command::new(";
    const KILL_START: &'static str = "Command::new(Self::KILL)";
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
        let output = Command::new(env!("CARGO"))
            .args([
                "metadata",
                "--format-version",
                "1",
                "--locked",
                "--offline",
                "--all-features",
            ])
            .current_dir(Self::root())
            .output()?;
        let metadata: serde_json::Value = serde_json::from_slice(&output.stdout)?;
        Ok(Self {
            names: Self::package_names(&metadata),
            edges: Self::dependency_edges(&metadata),
        })
    }

    fn package_names(metadata: &serde_json::Value) -> BTreeMap<String, String> {
        metadata["packages"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|package| (Self::text(&package["id"]), Self::text(&package["name"])))
            .collect()
    }

    fn dependency_edges(metadata: &serde_json::Value) -> BTreeMap<String, Vec<String>> {
        metadata["resolve"]["nodes"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|node| (Self::text(&node["id"]), Self::node_dependencies(node)))
            .collect()
    }

    fn node_dependencies(node: &serde_json::Value) -> Vec<String> {
        node["deps"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|dependency| Self::text(&dependency["pkg"]))
            .collect()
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
fn kwyckr_cli_source_starts_no_process_but_kill() -> TestResult {
    let files = SplitRules::source_text(SplitRules::KWYCKR_CLI)?;
    let starts = SplitRules::lines_with(&files, SplitRules::PROCESS_START);
    let kills = SplitRules::lines_with(&files, SplitRules::KILL_START);
    assert_eq!(starts, kills, "kwyckr-cli may start only /bin/kill");
    assert_eq!(kills.len(), 1, "{kills:?}");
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
