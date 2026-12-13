use crate::frontend_support::{FrontendProject, HttpAnswer, RunningProcess, TestResult};
use crate::process_tree::ProcessTree;
use std::error::Error;
use std::time::Duration;

struct FrontendLink;

impl FrontendLink {
    const BACKEND_READY: &'static str = "yckr: kyckr ";
    const READY_AT: &'static str = "ready at ";
    const LINKED: &'static str = ", linked to kyckr ";
    const NO_BACKEND: &'static str = ", no backend: start it with yckr --k serve ";
    const NOT_ANSWERING: &'static str = "yckr: backend not answering status";
    const JSON: &'static str = "application/json";
    const HTML: &'static str = "text/html";
    const STATUS_SECONDS: u64 = 20;
    const QUIET_SECONDS: u64 = 11;

    fn backend(command: std::process::Command) -> Result<(RunningProcess, String), Box<dyn Error>> {
        let mut backend = RunningProcess::start(command)?;
        let line = backend.ready(Self::BACKEND_READY)?;
        let address = HttpAnswer::address_after(&line, Self::READY_AT)?;
        Ok((backend, address))
    }

    fn frontend(
        command: std::process::Command,
        text: &str,
    ) -> Result<(RunningProcess, String), Box<dyn Error>> {
        let mut frontend = RunningProcess::start(command)?;
        let line = frontend.ready(text)?;
        let address = HttpAnswer::address_after(&line, Self::READY_AT)?;
        Ok((frontend, address))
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

    fn started_no_backend(dumps: &[String]) -> bool {
        dumps.iter().skip(1).all(|text| !text.contains(" serve"))
    }

    fn count(lines: &[String], text: &str) -> usize {
        lines.iter().filter(|line| line.contains(text)).count()
    }
}

#[test]
fn kwyckr_serve_links_to_the_backend_named_in_the_rendezvous_record() -> TestResult {
    let project = FrontendProject::new()?;
    let (_backend, _backend_address) = FrontendLink::backend(project.kyckr(&[])?)?;
    let secret = project.record_secret()?;
    let (mut frontend, address) = FrontendLink::frontend(
        project.kwyckr("serve", &["--port", "0", "--no-watch"])?,
        FrontendLink::LINKED,
    )?;
    let items = HttpAnswer::get(&address, "/items", FrontendLink::JSON)?;
    let dumps = FrontendLink::dumps(frontend.pid())?;
    let status = frontend.stop()?;
    let lines = frontend.all_lines();
    assert_eq!(items.status, 200, "{}", items.body);
    assert!(FrontendLink::holds_none(&dumps, &secret), "{dumps:?}");
    assert!(FrontendLink::started_no_backend(&dumps), "{dumps:?}");
    assert!(FrontendLink::holds_none(&lines, &secret), "{lines:?}");
    assert!(status.success(), "{status}");
    Ok(())
}

#[test]
fn kwyckr_serve_without_a_backend_answers_503_with_a_hint_and_still_serves_pages() -> TestResult {
    let project = FrontendProject::new()?;
    let root = project.root()?;
    let (mut frontend, address) = FrontendLink::frontend(
        project.kwyckr("serve", &["--port", "0", "--no-watch"])?,
        FrontendLink::NO_BACKEND,
    )?;
    let items = HttpAnswer::get(&address, "/items", FrontendLink::JSON)?;
    let page = HttpAnswer::get(&address, "/", FrontendLink::HTML)?;
    let dumps = FrontendLink::dumps(frontend.pid())?;
    let lines = frontend.all_lines();
    let status = frontend.stop()?;
    let hint = format!(
        "The backend is not answering. Under yckr --kw --k it starts again by itself, so try again in a moment. If you started it yourself, start it again: yckr --k serve {}\n",
        root.display()
    );
    let named = format!("{}{}", FrontendLink::NO_BACKEND, root.display());
    assert_eq!(items.status, 503, "{}", items.body);
    assert!(items.body.ends_with(&hint), "{:?}", items.body);
    assert_eq!(page.status, 200, "{}", page.body);
    assert_eq!(FrontendLink::count(&lines, &named), 1, "{lines:?}");
    assert!(FrontendLink::started_no_backend(&dumps), "{dumps:?}");
    assert!(status.success(), "{status}");
    Ok(())
}

#[test]
fn kwyckr_serve_links_to_a_backend_given_by_address_and_key_file() -> TestResult {
    let project = FrontendProject::new()?;
    let key = project.key_file(FrontendProject::VALID_KEY, 0o600)?;
    let key_text = key.to_string_lossy().into_owned();
    let (_backend, backend_address) =
        FrontendLink::backend(project.kyckr(&["--key-file", key_text.as_str()])?)?;
    let url = format!("http://{backend_address}");
    let (mut frontend, address) = FrontendLink::frontend(
        project.kwyckr(
            "serve",
            &[
                "--port",
                "0",
                "--no-watch",
                "--backend",
                url.as_str(),
                "--key-file",
                key_text.as_str(),
            ],
        )?,
        FrontendLink::LINKED,
    )?;
    let items = HttpAnswer::get(&address, "/items", FrontendLink::JSON)?;
    let dumps = FrontendLink::dumps(frontend.pid())?;
    let status = frontend.stop()?;
    let lines = frontend.all_lines();
    assert_eq!(items.status, 200, "{}", items.body);
    assert!(
        FrontendLink::holds_none(&dumps, FrontendProject::VALID_KEY),
        "{dumps:?}"
    );
    assert!(FrontendLink::started_no_backend(&dumps), "{dumps:?}");
    assert!(
        FrontendLink::holds_none(&lines, FrontendProject::VALID_KEY),
        "{lines:?}"
    );
    assert!(status.success(), "{status}");
    Ok(())
}

#[test]
fn the_status_poll_reports_once_when_the_linked_backend_stops() -> TestResult {
    let project = FrontendProject::new()?;
    let (mut backend, _backend_address) = FrontendLink::backend(project.kyckr(&[])?)?;
    let (mut frontend, _address) = FrontendLink::frontend(
        project.kwyckr("serve", &["--port", "0", "--no-watch"])?,
        FrontendLink::LINKED,
    )?;
    let backend_status = backend.stop()?;
    frontend.wait_for(
        FrontendLink::NOT_ANSWERING,
        Duration::from_secs(FrontendLink::STATUS_SECONDS),
    )?;
    let lines = frontend.collect_for(Duration::from_secs(FrontendLink::QUIET_SECONDS));
    let status = frontend.stop()?;
    assert!(backend_status.success(), "{backend_status}");
    assert_eq!(
        FrontendLink::count(&lines, FrontendLink::NOT_ANSWERING),
        1,
        "{lines:?}"
    );
    assert!(status.success(), "{status}");
    Ok(())
}
