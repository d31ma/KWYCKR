use crate::frontend_support::{FrontendProject, HttpAnswer, RunningProcess, TestResult};
use crate::process_tree::ProcessTree;
use std::error::Error;
use std::process::ExitStatus;
use std::time::Duration;

struct FrontendStart {
    items: HttpAnswer,
    dumps: Vec<String>,
    lines: Vec<String>,
    status: ExitStatus,
}

impl FrontendStart {
    const MISSING_BACKEND: &'static str = "yckr --kw start needs --backend <url> and --key-file <path>: production uses an explicit backend.";
    const BACKEND: &'static str = "http://127.0.0.1:9";
    const BACKEND_READY: &'static str = "yckr: kyckr ";
    const READY_AT: &'static str = "ready at ";
    const LINKED: &'static str = ", linked to kyckr ";
    const BACKEND_NAME: &'static str = "kyckr";
    const JSON: &'static str = "application/json";
    const EXIT_SECONDS: u64 = 60;
    const BUNDLE_SECONDS: u64 = 600;

    fn refused(arguments: &[&str]) -> Result<(ExitStatus, Vec<String>), Box<dyn Error>> {
        let project = FrontendProject::new()?;
        let mut command = project.kwyckr("start", &["--port", "0"])?;
        command.args(arguments);
        let mut process = RunningProcess::start(command)?;
        let status = process
            .exit_within(Duration::from_secs(Self::EXIT_SECONDS))?
            .ok_or("kwyckr start did not exit")?;
        let lines = process.collect_for(Duration::from_millis(200));
        Ok((status, lines))
    }

    fn linked() -> Result<Self, Box<dyn Error>> {
        let project = FrontendProject::new()?;
        Self::bundle(&project)?;
        let key = project.key_file(FrontendProject::VALID_KEY, 0o600)?;
        let key_text = key.to_string_lossy().into_owned();
        let mut backend =
            RunningProcess::start(project.kyckr(&["--key-file", key_text.as_str()])?)?;
        let backend_line = backend.ready(Self::BACKEND_READY)?;
        let url = format!(
            "http://{}",
            HttpAnswer::address_after(&backend_line, Self::READY_AT)?
        );
        let mut frontend = RunningProcess::start(project.kwyckr(
            "start",
            &[
                "--port",
                "0",
                "--backend",
                url.as_str(),
                "--key-file",
                key_text.as_str(),
            ],
        )?)?;
        let line = frontend.ready(Self::LINKED)?;
        let address = HttpAnswer::address_after(&line, Self::READY_AT)?;
        let items = HttpAnswer::get(&address, "/items", Self::JSON)?;
        let dumps = Self::dumps(frontend.pid())?;
        let status = frontend.stop()?;
        let lines = frontend.all_lines();
        Ok(Self {
            items,
            dumps,
            lines,
            status,
        })
    }

    fn bundle(project: &FrontendProject) -> TestResult {
        let mut process = RunningProcess::start(project.kwyckr("bundle", &[])?)?;
        let status = process
            .exit_within(Duration::from_secs(Self::BUNDLE_SECONDS))?
            .ok_or("kwyckr bundle did not exit")?;
        let lines = process.all_lines();
        assert!(status.success(), "{lines:?}");
        Ok(())
    }

    fn dumps(root: u32) -> Result<Vec<String>, Box<dyn Error>> {
        ProcessTree::with_descendants(root)?
            .into_iter()
            .map(ProcessTree::arguments_and_environment)
            .collect()
    }

    fn holds_none(texts: &[String], hidden: &str) -> bool {
        texts.iter().all(|text| !text.contains(hidden))
    }

    fn children_hold_no_backend(dumps: &[String]) -> bool {
        Self::holds_none(&dumps[1..], Self::BACKEND_NAME)
    }

    fn refusal_is_exact(status: ExitStatus, lines: &[String]) {
        assert_eq!(status.code(), Some(2), "{lines:?}");
        assert_eq!(lines, [Self::MISSING_BACKEND], "{lines:?}");
    }
}

#[test]
fn kwyckr_start_without_backend_or_key_file_exits_2_with_the_message() -> TestResult {
    let (status, lines) = FrontendStart::refused(&[])?;
    FrontendStart::refusal_is_exact(status, &lines);
    Ok(())
}

#[test]
fn kwyckr_start_with_only_a_backend_exits_2_with_the_message() -> TestResult {
    let (status, lines) = FrontendStart::refused(&["--backend", FrontendStart::BACKEND])?;
    FrontendStart::refusal_is_exact(status, &lines);
    Ok(())
}

#[test]
fn kwyckr_start_with_only_a_key_file_exits_2_with_the_message() -> TestResult {
    let (status, lines) = FrontendStart::refused(&["--key-file", "backend.key"])?;
    FrontendStart::refusal_is_exact(status, &lines);
    Ok(())
}

#[test]
fn kwyckr_start_with_backend_and_key_file_links_and_a_backend_route_answers() -> TestResult {
    let start = FrontendStart::linked()?;
    assert_eq!(start.items.status, 200, "{}", start.items.body);
    assert!(start.status.success(), "{}", start.status);
    Ok(())
}

#[test]
fn kwyckr_start_runs_no_kyckr_process_in_its_tree() -> TestResult {
    let start = FrontendStart::linked()?;
    assert!(!start.dumps.is_empty(), "{:?}", start.dumps);
    assert!(
        FrontendStart::children_hold_no_backend(&start.dumps),
        "{:?}",
        start.dumps
    );
    Ok(())
}

#[test]
fn kwyckr_start_keeps_the_secret_out_of_arguments_environment_and_output() -> TestResult {
    let start = FrontendStart::linked()?;
    assert!(
        FrontendStart::holds_none(&start.dumps, FrontendProject::VALID_KEY),
        "{:?}",
        start.dumps
    );
    assert!(
        FrontendStart::holds_none(&start.lines, FrontendProject::VALID_KEY),
        "{:?}",
        start.lines
    );
    Ok(())
}
