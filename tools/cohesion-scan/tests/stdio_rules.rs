use std::collections::BTreeSet;
use std::error::Error;
use std::path::{Path, PathBuf};

type TestResult = Result<(), Box<dyn Error>>;

struct StdioRules;

impl StdioRules {
    const CRATES: [&'static str; 7] = [
        "kwyckr-cli",
        "kyckr-cli",
        "kwyckr",
        "kyckr",
        "kyckr-handler",
        "kyckr-storage",
        "kwyckr-migrate",
    ];
    const SKIPPED_FOLDERS: [&'static str; 3] = ["tests", "test_support", "preludes"];
    const TEST_FILE_ENDINGS: [&'static str; 2] = ["_tests.rs", "_test.rs"];
    const TEST_FILE_NAMES: [&'static str; 2] = ["tests.rs", "test_support.rs"];
    const WRITES: [&'static str; 4] = ["println!(", "print!(", "io::stdout()", "Stdio::inherit()"];
    const SPLIT_WRITES: [&'static str; 3] = ["eprintln!(", "eprint!(", "writeln!("];
    const ONE_WRITE_SCOPE: [&'static str; 2] =
        ["crates/kwyckr-cli/src/", "crates/kwyckr/src/page_server/"];
    const SPLIT_WRITE_FILES: [(&'static str, &'static str); 2] = [
        (
            "crates/kwyckr-cli/src/migrate_command.rs",
            "migrate command, run without a link",
        ),
        (
            "crates/kwyckr-cli/src/static_preview.rs",
            "preview --static, refused with --control",
        ),
    ];
    const STARTS: [&'static str; 4] = [".spawn()", ".status()", ".group_spawn()", ".output()"];
    const PROCESS_MARKERS: [&'static str; 4] = [
        "process::Command",
        "process::{",
        "Command::new(",
        "command_group",
    ];
    const STDIN: &'static str = ".stdin(";
    const STDOUT: &'static str = ".stdout(";
    const TEST_CONFIG: &'static str = "#[cfg(";
    const TEST_WORD: &'static str = "test";
    const MODULE_STARTS: [&'static str; 3] = ["mod ", "pub mod ", "pub(crate) mod "];
    const NEGATION: &'static str = "not(";
    const FUNCTION: &'static str = "fn ";
    const STDOUT_FILES: [(&'static str, &'static str); 18] = [
        (
            "crates/kwyckr-cli/src/add_command.rs",
            "add command, run without a link",
        ),
        (
            "crates/kwyckr-cli/src/api_command.rs",
            "api command, run without a link",
        ),
        (
            "crates/kwyckr-cli/src/bundle_command.rs",
            "bundle command, run without a link",
        ),
        (
            "crates/kwyckr-cli/src/client_test_command.rs",
            "test command, run without a link",
        ),
        (
            "crates/kwyckr-cli/src/device_choice.rs",
            "bundle device note, run without a link",
        ),
        (
            "crates/kwyckr-cli/src/init_command.rs",
            "init command, run without a link",
        ),
        (
            "crates/kwyckr-cli/src/kwyckr_command_line.rs",
            "version and help, run without a link",
        ),
        (
            "crates/kwyckr-cli/src/migrate_command.rs",
            "migrate command, run without a link",
        ),
        (
            "crates/kwyckr-cli/src/static_preview.rs",
            "preview --static, refused with --control",
        ),
        (
            "crates/kwyckr-cli/src/tool_step.rs",
            "tool checks of init, add and doctor, run without a link",
        ),
        (
            "crates/kwyckr-cli/src/types_command.rs",
            "types command, run without a link",
        ),
        (
            "crates/kwyckr/src/page_server/dev_server_options.rs",
            "default progress output: stdout without a link",
        ),
        (
            "crates/kwyckr/src/page_server/backend_process.rs",
            "ty's backend process output, used by tachyon-cli only",
        ),
        (
            "crates/kwyckr/src/tac_web/document_title_browser_fixture.rs",
            "browser test fixture",
        ),
        (
            "crates/kwyckr/src/tac_web/ordinary_browser_fixture.rs",
            "browser test fixture",
        ),
        (
            "crates/kyckr-cli/src/handler_command.rs",
            "kyckr handler prints its answer, run without a link",
        ),
        (
            "crates/kyckr-cli/src/kyckr_command_line.rs",
            "version and help, run without a link",
        ),
        (
            "crates/kyckr-cli/src/server_test_command.rs",
            "test command, run without a link",
        ),
    ];
    const CHILD_STARTS: [(&'static str, &'static str); 6] = [
        (
            "crates/kwyckr/src/tac_web/cpp_client_unit.rs::compiled_and_run",
            "std output: stdin null by default",
        ),
        (
            "crates/kwyckr/src/tac_web/swift_ready.rs::swift_web_ready",
            "std output: stdin null by default",
        ),
        (
            "crates/kwyckr/src/tool_setup/system_runner.rs::run",
            "tool installers may ask the user; run without a link",
        ),
        (
            "crates/kyckr-handler/src/handler/cache.rs::process_is_live",
            "std output: stdin null by default",
        ),
        (
            "crates/kyckr-handler/src/handler/gateway.rs::start_command",
            "pipe_all_streams pipes stdin, stdout and stderr",
        ),
        (
            "crates/kyckr-handler/src/handler/process/runtime_identity.rs::spawn",
            "starts handler processes; its callers pipe all three streams",
        ),
    ];

    const SAMPLE_PATH: &'static str = "sample.rs";
    const SAMPLE_START: &'static str = "sample.rs::probe";
    const UNGUARDED_OUTPUT: &'static str = "use tokio::process::Command;\n\nasync fn probe() {\n    let _done = Command::new(\"node\").arg(\"--version\").output().await;\n}\n";
    const GUARDED_OUTPUT: &'static str = "use std::process::Stdio;\nuse tokio::process::Command;\n\nasync fn probe() {\n    let _done = Command::new(\"node\")\n        .arg(\"--version\")\n        .stdin(Stdio::null())\n        .stdout(Stdio::piped())\n        .output()\n        .await;\n}\n";

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn production_files() -> Result<Vec<(String, String)>, Box<dyn Error>> {
        let root = Self::root();
        let mut found = Vec::new();
        for name in Self::CRATES {
            Self::walk(
                &root,
                &root.join("crates").join(name).join("src"),
                &mut found,
            )?;
        }
        Ok(found)
    }

    fn walk(
        root: &Path,
        folder: &Path,
        found: &mut Vec<(String, String)>,
    ) -> Result<(), Box<dyn Error>> {
        for entry in std::fs::read_dir(folder)? {
            let path = entry?.path();
            Self::visit(root, &path, found)?;
        }
        Ok(())
    }

    fn visit(
        root: &Path,
        path: &Path,
        found: &mut Vec<(String, String)>,
    ) -> Result<(), Box<dyn Error>> {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        if path.is_dir() {
            return Self::folder(root, path, &name, found);
        }
        if Self::is_production_file(&name) {
            let relative = path
                .strip_prefix(root)?
                .to_string_lossy()
                .replace('\\', "/");
            found.push((relative, Self::production(&std::fs::read_to_string(path)?)));
        }
        Ok(())
    }

    fn folder(
        root: &Path,
        path: &Path,
        name: &str,
        found: &mut Vec<(String, String)>,
    ) -> Result<(), Box<dyn Error>> {
        if Self::SKIPPED_FOLDERS.contains(&name) {
            return Ok(());
        }
        Self::walk(root, path, found)
    }

    fn is_production_file(name: &str) -> bool {
        let rust = Path::new(name)
            .extension()
            .is_some_and(|extension| extension == "rs");
        let test_name = Self::TEST_FILE_NAMES.contains(&name);
        let test_ending = Self::TEST_FILE_ENDINGS
            .iter()
            .any(|ending| name.ends_with(ending));
        [rust, !test_name, !test_ending] == [true, true, true]
    }

    fn production(text: &str) -> String {
        let end = Self::test_module_start(text).unwrap_or(text.len());
        text[..end].to_owned()
    }

    fn test_module_start(text: &str) -> Option<usize> {
        text.match_indices(Self::TEST_CONFIG)
            .map(|(index, _found)| index)
            .find(|index| Self::starts_test_module(&text[*index..]))
    }

    fn starts_test_module(text: &str) -> bool {
        let Some(end) = text.find(']') else {
            return false;
        };
        let attribute = &text[..end];
        let rest = Self::after_attributes(&text[end + 1..]);
        let module = Self::MODULE_STARTS
            .iter()
            .any(|start| rest.starts_with(start));
        let for_tests = attribute.contains(Self::TEST_WORD);
        let negated = attribute.contains(Self::NEGATION);
        [for_tests, !negated, module] == [true, true, true]
    }

    fn after_attributes(text: &str) -> &str {
        let mut rest = text.trim_start();
        while let Some(stripped) = rest.strip_prefix("#[") {
            rest = stripped
                .find(']')
                .map_or("", |end| stripped[end + 1..].trim_start());
        }
        rest
    }

    fn writes(text: &str) -> usize {
        Self::count(text, &Self::WRITES)
    }

    fn in_one_write_scope(path: &str) -> bool {
        Self::ONE_WRITE_SCOPE
            .iter()
            .any(|scope| path.starts_with(scope))
    }

    fn count(text: &str, patterns: &[&str]) -> usize {
        patterns
            .iter()
            .map(|pattern| {
                text.match_indices(pattern)
                    .filter(|(index, _found)| Self::stands_alone(text, *index))
                    .count()
            })
            .sum()
    }

    fn stands_alone(text: &str, index: usize) -> bool {
        text[..index]
            .chars()
            .next_back()
            .is_none_or(|before| !(before.is_alphanumeric() || before == '_'))
    }

    fn unset_child_starts(path: &str, text: &str) -> Vec<String> {
        if !Self::PROCESS_MARKERS
            .iter()
            .any(|marker| text.contains(marker))
        {
            return Vec::new();
        }
        Self::STARTS
            .iter()
            .flat_map(|start| text.match_indices(start).map(|(index, _found)| index))
            .filter_map(|index| Self::enclosing(text, index))
            .filter(|(_name, body)| !(body.contains(Self::STDIN) && body.contains(Self::STDOUT)))
            .map(|(name, _body)| format!("{path}::{name}"))
            .collect()
    }

    fn enclosing(text: &str, index: usize) -> Option<(String, &str)> {
        let start = text[..index]
            .match_indices(Self::FUNCTION)
            .map(|(found, _text)| found)
            .filter(|found| Self::stands_alone(text, *found))
            .last()?;
        let name: String = text[start + Self::FUNCTION.len()..]
            .chars()
            .take_while(|character| character.is_alphanumeric() || *character == '_')
            .collect();
        let open = start + text[start..].find('{')?;
        Some((name, &text[open..Self::closing(text, open)]))
    }

    fn closing(text: &str, open: usize) -> usize {
        let mut depth = 0_usize;
        for (offset, character) in text[open..].char_indices() {
            depth = Self::depth_after(depth, character);
            if depth == 0 {
                return open + offset;
            }
        }
        text.len()
    }

    fn depth_after(depth: usize, character: char) -> usize {
        match character {
            '{' => depth + 1,
            '}' => depth.saturating_sub(1),
            _ => depth,
        }
    }

    fn listed(entries: &[(&str, &str)]) -> BTreeSet<String> {
        entries
            .iter()
            .map(|(name, _reason)| (*name).to_owned())
            .collect()
    }

    fn difference(found: &BTreeSet<String>, listed: &BTreeSet<String>) -> String {
        let unlisted: Vec<&String> = found.difference(listed).collect();
        let stale: Vec<&String> = listed.difference(found).collect();
        format!("not on the list: {unlisted:?}; listed but no longer found: {stale:?}")
    }
}

#[test]
fn stdout_is_written_only_in_the_listed_files() -> TestResult {
    let found: BTreeSet<String> = StdioRules::production_files()?
        .into_iter()
        .filter(|(_path, text)| StdioRules::writes(text) > 0)
        .map(|(path, _text)| path)
        .collect();
    let listed = StdioRules::listed(&StdioRules::STDOUT_FILES);
    assert_eq!(found, listed, "{}", StdioRules::difference(&found, &listed));
    Ok(())
}

#[test]
fn frontend_terminal_lines_are_written_in_one_call_or_listed() -> TestResult {
    let found: BTreeSet<String> = StdioRules::production_files()?
        .into_iter()
        .filter(|(path, _text)| StdioRules::in_one_write_scope(path))
        .filter(|(_path, text)| StdioRules::count(text, &StdioRules::SPLIT_WRITES) > 0)
        .map(|(path, _text)| path)
        .collect();
    let listed = StdioRules::listed(&StdioRules::SPLIT_WRITE_FILES);
    assert_eq!(found, listed, "{}", StdioRules::difference(&found, &listed));
    Ok(())
}

#[test]
fn every_child_start_sets_stdin_and_stdout_or_is_listed() -> TestResult {
    let found: BTreeSet<String> = StdioRules::production_files()?
        .iter()
        .flat_map(|(path, text)| StdioRules::unset_child_starts(path, text))
        .collect();
    let listed = StdioRules::listed(&StdioRules::CHILD_STARTS);
    assert_eq!(found, listed, "{}", StdioRules::difference(&found, &listed));
    Ok(())
}

#[test]
fn an_unguarded_tokio_output_is_found() {
    let found =
        StdioRules::unset_child_starts(StdioRules::SAMPLE_PATH, StdioRules::UNGUARDED_OUTPUT);
    assert_eq!(found, vec![String::from(StdioRules::SAMPLE_START)]);
}

#[test]
fn a_tokio_output_with_its_streams_set_is_not_found() {
    let found = StdioRules::unset_child_starts(StdioRules::SAMPLE_PATH, StdioRules::GUARDED_OUTPUT);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn every_listed_exception_has_a_reason() {
    let reasons = StdioRules::STDOUT_FILES
        .iter()
        .chain(StdioRules::CHILD_STARTS.iter())
        .chain(StdioRules::SPLIT_WRITE_FILES.iter())
        .map(|(_name, reason)| reason);
    assert!(reasons.into_iter().all(|reason| !reason.is_empty()));
}
