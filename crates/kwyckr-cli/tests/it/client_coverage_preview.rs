use crate::client_coverage_cli::{CheckResult, CoverageProject, NamedMethod};
use crate::frontend_support::{HttpAnswer, RunningProcess};
use std::error::Error;
use std::io::{BufRead as _, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

struct CoveragePreview {
    process: RunningProcess,
    address: String,
}

impl CoveragePreview {
    const PREVIEW: &'static str = "preview";
    const SERVE: &'static str = "serve";
    const SERVER_ARGUMENTS: [&'static str; 3] = ["--port", "0", "--no-self-restart"];
    const ALLOW_UNTESTED: &'static str = "--allow-untested";
    const OLD_ALLOW_UNTESTED: &'static str = "TAC_ALLOW_UNTESTED";
    const ALLOWED_WAIT: Duration = Duration::from_secs(10);
    const PREVIEW_READY: &'static str = "preview ready at ";
    const SERVER_READY: &'static str = "server ready at ";
    const LOOPBACK_READY: &'static str = "preview ready at http://127.0.0.1:";
    const DIAGNOSTICS: &'static str = "/.tachyon/diagnostics";
    const CLIENT_TESTS: &'static str = "client/tests";
    const NO_CLIENT_TESTS: &'static str = "This project has no client tests";
    const JSON: &'static str = "application/json";
    const NO_DIAGNOSTICS: &'static str = "[]";
    const UNCALLED_METHOD: &'static str = "YC2023";
    const NO_CURRENT_RECORD: &'static str = "KW2023";
    const NO_CURRENT_RECORD_TEXT: &'static str = "no current coverage record";
    const UNCALLED_TOTAL: &'static str = "no test case called CounterService.total";
    const PROBLEM_WAIT: Duration = Duration::from_mins(1);
    const DIAGNOSTICS_PAUSE: Duration = Duration::from_millis(200);
    const FIRST_LINE_WAIT: Duration = Duration::from_mins(3);
    const MANIFEST: &'static str = "client/manifest.json";
    const TEST_ONLY_MANIFEST: &'static str = r#"{"tac":{"visibility":{"check":false}}}"#;
    const PAGE: &'static str = "client/pages/view.html";
    const PAGE_MARKUP: &'static str = "<counter-heading />\n";
    const HEADING: &'static str = "client/components/counter-heading/view.html";
    const HEADING_MARKUP: &'static str = "<h1>Counter</h1>\n";

    fn command(subcommand: &str, root: &Path) -> Command {
        let mut command = CoverageProject::kwyckr();
        command
            .arg(subcommand)
            .arg(root)
            .args(Self::SERVER_ARGUMENTS)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    fn start(root: &Path) -> Result<Self, Box<dyn Error>> {
        Self::start_command(Self::command(Self::PREVIEW, root))
    }

    fn start_command(command: Command) -> Result<Self, Box<dyn Error>> {
        let mut process = RunningProcess::start(command)?;
        let line = process.ready(Self::PREVIEW_READY)?;
        let address = HttpAnswer::address_after(&line, Self::PREVIEW_READY)?;
        Ok(Self { process, address })
    }

    fn diagnostics(&self) -> Result<String, Box<dyn Error>> {
        Ok(HttpAnswer::get(&self.address, Self::DIAGNOSTICS, Self::JSON)?.body)
    }

    fn diagnostics_with(&self, text: &str) -> Result<String, Box<dyn Error>> {
        let started = Instant::now();
        let mut latest = self.diagnostics()?;
        while !latest.contains(text) && started.elapsed() < Self::PROBLEM_WAIT {
            std::thread::sleep(Self::DIAGNOSTICS_PAUSE);
            latest = self.diagnostics()?;
        }
        Ok(latest)
    }

    fn shown(&mut self, text: &str) -> Result<String, Box<dyn Error>> {
        let earlier = self.process.all_lines();
        if let Some(line) = earlier.into_iter().find(|line| line.contains(text)) {
            return Ok(line);
        }
        self.process.wait_for(text, Self::PROBLEM_WAIT)
    }

    fn first_stdout_line(root: &Path) -> Result<String, Box<dyn Error>> {
        let (mut process, _input, output) =
            RunningProcess::start_linked(Self::linked_command(root))?;
        let lines = Self::stdout_lines(output);
        let first = lines.recv_timeout(Self::FIRST_LINE_WAIT)?;
        process.stop()?;
        Ok(first)
    }

    fn linked_command(root: &Path) -> Command {
        let mut command = Self::command(Self::PREVIEW, root);
        command.stdin(Stdio::piped());
        command
    }

    fn stdout_lines(stdout: std::process::ChildStdout) -> Receiver<String> {
        let (sender, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let _sent = sender.send(line);
            }
        });
        lines
    }

    fn project(root: &Path, check: &str) -> CheckResult {
        NamedMethod::javascript().project(root, check)?;
        CoverageProject::write(root, Self::MANIFEST, Self::TEST_ONLY_MANIFEST)?;
        CoverageProject::write(root, Self::PAGE, Self::PAGE_MARKUP)?;
        CoverageProject::write(root, Self::HEADING, Self::HEADING_MARKUP)
    }

    fn project_without_tests(root: &Path) -> CheckResult {
        Self::project(root, NamedMethod::javascript().called)?;
        std::fs::remove_dir_all(root.join(Self::CLIENT_TESTS))?;
        Ok(())
    }

    fn node_missing() -> bool {
        let missing = !CoverageProject::available(NamedMethod::javascript().program);
        if missing {
            eprintln!("skipping the preview check: node is unavailable");
        }
        missing
    }

    fn record_time(root: &Path) -> Result<std::time::SystemTime, Box<dyn Error>> {
        Ok(std::fs::metadata(root.join(CoverageProject::RECORD))?.modified()?)
    }

    fn make_record_old(root: &Path) -> CheckResult {
        std::fs::OpenOptions::new()
            .write(true)
            .open(root.join(CoverageProject::RECORD))?
            .set_times(std::fs::FileTimes::new().set_modified(std::time::UNIX_EPOCH))?;
        Ok(())
    }
}

#[test]
fn preview_shows_a_method_no_case_called_after_the_tests_ran() -> CheckResult {
    if CoveragePreview::node_missing() {
        return Ok(());
    }
    let root = tempfile::tempdir()?;
    CoveragePreview::project(root.path(), NamedMethod::javascript().named)?;
    let tested = CoverageProject::test(root.path())?;
    assert!(!tested.passed, "{}", tested.report);
    assert!(root.path().join(CoverageProject::RECORD).is_file());
    let mut preview = CoveragePreview::start(root.path())?;
    let shown = preview.shown(CoveragePreview::UNCALLED_TOTAL)?;
    let diagnostics = preview.diagnostics_with(CoveragePreview::UNCALLED_METHOD)?;
    assert!(shown.contains(CoveragePreview::UNCALLED_TOTAL), "{shown}");
    assert!(
        diagnostics.contains(CoveragePreview::UNCALLED_METHOD),
        "{diagnostics}"
    );
    Ok(())
}

#[test]
fn preview_with_allow_untested_shows_no_uncalled_method() -> CheckResult {
    if CoveragePreview::node_missing() {
        return Ok(());
    }
    let root = tempfile::tempdir()?;
    CoveragePreview::project(root.path(), NamedMethod::javascript().named)?;
    let tested = CoverageProject::test(root.path())?;
    assert!(!tested.passed, "{}", tested.report);
    let mut command = CoveragePreview::command(CoveragePreview::PREVIEW, root.path());
    command.arg(CoveragePreview::ALLOW_UNTESTED);
    let preview = CoveragePreview::start_command(command)?;
    std::thread::sleep(CoveragePreview::ALLOWED_WAIT);
    let diagnostics = preview.diagnostics()?;
    assert!(
        !diagnostics.contains(CoveragePreview::UNCALLED_METHOD),
        "{diagnostics}"
    );
    Ok(())
}

#[test]
fn preview_ignores_the_old_allow_untested_variable() -> CheckResult {
    if CoveragePreview::node_missing() {
        return Ok(());
    }
    let root = tempfile::tempdir()?;
    CoveragePreview::project(root.path(), NamedMethod::javascript().named)?;
    let tested = CoverageProject::test(root.path())?;
    assert!(!tested.passed, "{}", tested.report);
    let mut command = CoveragePreview::command(CoveragePreview::PREVIEW, root.path());
    command.env(CoveragePreview::OLD_ALLOW_UNTESTED, "1");
    let preview = CoveragePreview::start_command(command)?;
    let diagnostics = preview.diagnostics_with(CoveragePreview::UNCALLED_METHOD)?;
    assert!(
        diagnostics.contains(CoveragePreview::UNCALLED_METHOD),
        "{diagnostics}"
    );
    Ok(())
}

#[test]
fn serve_starts_without_running_tests_or_writing_a_coverage_record() -> CheckResult {
    let root = tempfile::tempdir()?;
    CoveragePreview::project(root.path(), NamedMethod::javascript().named)?;
    let mut server = RunningProcess::start(CoveragePreview::command(
        CoveragePreview::SERVE,
        root.path(),
    ))?;
    let line = server.ready(CoveragePreview::SERVER_READY)?;
    assert!(line.contains(CoveragePreview::SERVER_READY), "{line}");
    assert!(!root.path().join(CoverageProject::RECORD).exists());
    Ok(())
}

#[test]
fn preview_announces_readiness_as_its_first_line_and_keeps_the_recorded_calls() -> CheckResult {
    if CoveragePreview::node_missing() {
        return Ok(());
    }
    let root = tempfile::tempdir()?;
    CoveragePreview::project(root.path(), NamedMethod::javascript().called)?;
    let tested = CoverageProject::test(root.path())?;
    assert!(tested.passed, "{}", tested.report);
    let first = CoveragePreview::first_stdout_line(root.path())?;
    assert!(first.contains(CoveragePreview::LOOPBACK_READY), "{first}");
    assert_eq!(
        CoverageProject::first_case(root.path(), CoverageProject::COVERED_METHOD)?.as_deref(),
        Some(CoverageProject::FIRST_CASE)
    );
    Ok(())
}

#[test]
fn preview_reuses_a_current_call_record_without_rewriting_it() -> CheckResult {
    if CoveragePreview::node_missing() {
        return Ok(());
    }
    let root = tempfile::tempdir()?;
    CoveragePreview::project(root.path(), NamedMethod::javascript().called)?;
    let tested = CoverageProject::test(root.path())?;
    assert!(tested.passed, "{}", tested.report);
    let original = CoveragePreview::record_time(root.path())?;
    drop(CoveragePreview::start(root.path())?);
    let second = CoveragePreview::start(root.path())?;
    let diagnostics = second.diagnostics()?;
    assert_eq!(diagnostics.trim(), CoveragePreview::NO_DIAGNOSTICS);
    assert_eq!(CoveragePreview::record_time(root.path())?, original);
    Ok(())
}

#[test]
fn preview_refuses_a_stale_record_and_asks_for_a_new_test_run() -> CheckResult {
    if CoveragePreview::node_missing() {
        return Ok(());
    }
    let root = tempfile::tempdir()?;
    CoveragePreview::project(root.path(), NamedMethod::javascript().called)?;
    let tested = CoverageProject::test(root.path())?;
    assert!(tested.passed, "{}", tested.report);
    CoveragePreview::project(root.path(), NamedMethod::javascript().named)?;
    CoveragePreview::make_record_old(root.path())?;
    let mut preview = CoveragePreview::start(root.path())?;
    let shown = preview.shown(CoveragePreview::NO_CURRENT_RECORD)?;
    assert!(
        shown.contains(CoveragePreview::NO_CURRENT_RECORD_TEXT),
        "{shown}"
    );
    assert_eq!(
        CoverageProject::first_case(root.path(), CoverageProject::COVERED_METHOD)?.as_deref(),
        Some(CoverageProject::FIRST_CASE)
    );
    Ok(())
}

#[test]
fn preview_shows_a_problem_after_failed_tests_even_when_they_called_every_method() -> CheckResult {
    if CoveragePreview::node_missing() {
        return Ok(());
    }
    let root = tempfile::tempdir()?;
    CoveragePreview::project(root.path(), NamedMethod::JAVASCRIPT_FAILING_CHECK)?;
    let tested = CoverageProject::test(root.path())?;
    assert!(!tested.passed, "{}", tested.report);
    let mut preview = CoveragePreview::start(root.path())?;
    let shown = preview.shown(CoveragePreview::NO_CURRENT_RECORD)?;
    let diagnostics = preview.diagnostics_with(CoveragePreview::NO_CURRENT_RECORD)?;
    assert!(
        shown.contains(CoveragePreview::NO_CURRENT_RECORD),
        "{shown}"
    );
    assert!(
        diagnostics.contains(CoveragePreview::NO_CURRENT_RECORD),
        "{diagnostics}"
    );
    Ok(())
}

#[test]
fn preview_does_not_accept_a_fresh_record_from_a_failed_explicit_test_run() -> CheckResult {
    if CoveragePreview::node_missing() {
        return Ok(());
    }
    let root = tempfile::tempdir()?;
    CoveragePreview::project(root.path(), NamedMethod::JAVASCRIPT_FAILING_CHECK)?;
    let tested = CoverageProject::test(root.path())?;
    assert!(
        tested.report.contains(CoverageProject::FAILED_TESTS),
        "{}",
        tested.report
    );
    assert_eq!(
        CoverageProject::first_case(root.path(), CoverageProject::COVERED_METHOD)?.as_deref(),
        Some(CoverageProject::FIRST_CASE)
    );
    let preview = CoveragePreview::start(root.path())?;
    let diagnostics = preview.diagnostics_with(CoveragePreview::NO_CURRENT_RECORD)?;
    assert!(
        diagnostics.contains(CoveragePreview::NO_CURRENT_RECORD),
        "{diagnostics}"
    );
    Ok(())
}

#[test]
fn preview_shows_no_missing_record_in_a_project_without_client_tests() -> CheckResult {
    let root = tempfile::tempdir()?;
    CoveragePreview::project_without_tests(root.path())?;
    let mut preview = CoveragePreview::start(root.path())?;
    let note = preview.shown(CoveragePreview::NO_CLIENT_TESTS)?;
    assert!(note.starts_with("Note: "), "{note}");
    std::thread::sleep(CoveragePreview::ALLOWED_WAIT);
    let lines = preview.process.all_lines().join("\n");
    assert!(
        !lines.contains(CoveragePreview::NO_CURRENT_RECORD),
        "{lines}"
    );
    assert_eq!(
        preview.diagnostics()?.trim(),
        CoveragePreview::NO_DIAGNOSTICS
    );
    Ok(())
}

#[test]
fn preview_stays_quiet_about_coverage_after_a_test_run_without_client_tests() -> CheckResult {
    let root = tempfile::tempdir()?;
    CoveragePreview::project_without_tests(root.path())?;
    let tested = CoverageProject::test(root.path())?;
    assert!(tested.passed, "{}", tested.report);
    let mut preview = CoveragePreview::start(root.path())?;
    preview.shown(CoveragePreview::NO_CLIENT_TESTS)?;
    assert_eq!(
        preview.diagnostics()?.trim(),
        CoveragePreview::NO_DIAGNOSTICS
    );
    Ok(())
}
