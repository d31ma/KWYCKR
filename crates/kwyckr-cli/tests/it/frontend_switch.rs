use crate::frontend_support::{FrontendProject, HttpAnswer, RunningProcess, TestResult};
use crate::process_tree::ProcessTree;
use std::error::Error;
use std::io::Write as _;
use std::net::TcpListener;
use std::os::unix::fs::OpenOptionsExt as _;
use std::time::Duration;

struct FrontendSwitch;

impl FrontendSwitch {
    const BACKEND_READY: &'static str = "yckr: kyckr ";
    const READY_AT: &'static str = "ready at ";
    const LINKED_AT_START: &'static str = ", linked to kyckr ";
    const NO_BACKEND: &'static str = ", no backend: start it with yckr --k serve ";
    const SWITCHED: &'static str = "yckr: switched to kyckr ";
    const LINKED_LATER: &'static str = "yckr: linked to kyckr ";
    const NOT_ANSWERING: &'static str = "yckr: backend not answering status";
    const UNUSABLE: &'static str = "yckr: backend record cannot be used; keeping the current link";
    const SILENT_RECORD: &'static str = "does not answer status; keeping the current link";
    const JSON: &'static str = "application/json";
    const TEMPORARY: &'static str = "backend.json.test.tmp";
    const WATCH_SECONDS: u64 = 30;
    const QUIET_SECONDS: u64 = 11;

    fn backend(project: &FrontendProject) -> Result<RunningProcess, Box<dyn Error>> {
        let mut backend = RunningProcess::start(project.kyckr(&[])?)?;
        backend.ready(Self::BACKEND_READY)?;
        Ok(backend)
    }

    fn frontend(
        project: &FrontendProject,
        text: &str,
    ) -> Result<(RunningProcess, String), Box<dyn Error>> {
        let mut frontend =
            RunningProcess::start(project.kwyckr("serve", &["--port", "0", "--no-watch"])?)?;
        let line = frontend.ready(text)?;
        let address = HttpAnswer::address_after(&line, Self::READY_AT)?;
        Ok((frontend, address))
    }

    fn watch_for(process: &mut RunningProcess, text: &str) -> Result<String, Box<dyn Error>> {
        process.wait_for(text, Duration::from_secs(Self::WATCH_SECONDS))
    }

    fn quiet(process: &mut RunningProcess) -> Vec<String> {
        process.collect_for(Duration::from_secs(Self::QUIET_SECONDS))
    }

    fn rewrite_record(project: &FrontendProject, address: &str) -> TestResult {
        let path = project.record_path()?;
        let mut record: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path)?)?;
        record["address"] = serde_json::Value::from(address);
        record["secret"] = serde_json::Value::from(FrontendProject::VALID_KEY);
        record["pid"] = serde_json::Value::from(std::process::id());
        let temporary = path.with_file_name(Self::TEMPORARY);
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&temporary)?;
        file.write_all(serde_json::to_string(&record)?.as_bytes())?;
        drop(file);
        std::fs::rename(temporary, path)?;
        Ok(())
    }

    fn closed_port() -> Result<u16, Box<dyn Error>> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        Ok(listener.local_addr()?.port())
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

    fn count(lines: &[String], text: &str) -> usize {
        lines.iter().filter(|line| line.contains(text)).count()
    }
}

#[test]
fn kwyckr_serve_switches_to_a_new_record_after_it_answers_status() -> TestResult {
    let project = FrontendProject::new()?;
    let mut first = FrontendSwitch::backend(&project)?;
    let (mut frontend, address) =
        FrontendSwitch::frontend(&project, FrontendSwitch::LINKED_AT_START)?;
    let first_status = first.stop()?;
    let _second = FrontendSwitch::backend(&project)?;
    FrontendSwitch::watch_for(&mut frontend, FrontendSwitch::SWITCHED)?;
    let items = HttpAnswer::get(&address, "/items", FrontendSwitch::JSON)?;
    let status = frontend.stop()?;
    let lines = frontend.all_lines();
    assert!(first_status.success(), "{first_status}");
    assert_eq!(items.status, 200, "{}", items.body);
    assert_eq!(
        FrontendSwitch::count(&lines, FrontendSwitch::SWITCHED),
        1,
        "{lines:?}"
    );
    assert!(status.success(), "{status}");
    Ok(())
}

#[test]
fn kwyckr_serve_keeps_the_current_link_when_the_new_record_does_not_answer() -> TestResult {
    let project = FrontendProject::new()?;
    let _backend = FrontendSwitch::backend(&project)?;
    let (mut frontend, address) =
        FrontendSwitch::frontend(&project, FrontendSwitch::LINKED_AT_START)?;
    let port = FrontendSwitch::closed_port()?;
    FrontendSwitch::rewrite_record(&project, &format!("127.0.0.1:{port}"))?;
    FrontendSwitch::watch_for(&mut frontend, FrontendSwitch::SILENT_RECORD)?;
    let _later = FrontendSwitch::quiet(&mut frontend);
    let items = HttpAnswer::get(&address, "/items", FrontendSwitch::JSON)?;
    let status = frontend.stop()?;
    let lines = frontend.all_lines();
    assert_eq!(items.status, 200, "{}", items.body);
    assert_eq!(
        FrontendSwitch::count(&lines, FrontendSwitch::SILENT_RECORD),
        1,
        "{lines:?}"
    );
    assert_eq!(
        FrontendSwitch::count(&lines, FrontendSwitch::SWITCHED),
        0,
        "{lines:?}"
    );
    assert!(status.success(), "{status}");
    Ok(())
}

#[test]
fn kwyckr_serve_answers_503_while_its_backend_is_down_and_recovers_on_a_new_record() -> TestResult {
    let project = FrontendProject::new()?;
    let root = project.root()?;
    let mut first = FrontendSwitch::backend(&project)?;
    let (mut frontend, address) =
        FrontendSwitch::frontend(&project, FrontendSwitch::LINKED_AT_START)?;
    let _first_status = first.stop()?;
    FrontendSwitch::watch_for(&mut frontend, FrontendSwitch::NOT_ANSWERING)?;
    let down = HttpAnswer::get(&address, "/items", FrontendSwitch::JSON)?;
    let _second = FrontendSwitch::backend(&project)?;
    FrontendSwitch::watch_for(&mut frontend, FrontendSwitch::SWITCHED)?;
    let up = HttpAnswer::get(&address, "/items", FrontendSwitch::JSON)?;
    let status = frontend.stop()?;
    let hint = format!(
        "The backend is not answering. Under yckr --kw --k it starts again by itself, so try again in a moment. If you started it yourself, start it again: yckr --k serve {}\n",
        root.display()
    );
    assert_eq!(down.status, 503, "{}", down.body);
    assert!(down.body.ends_with(&hint), "{:?}", down.body);
    assert_eq!(up.status, 200, "{}", up.body);
    assert!(status.success(), "{status}");
    Ok(())
}

#[test]
fn kwyckr_serve_started_without_a_backend_links_when_a_record_appears() -> TestResult {
    let project = FrontendProject::new()?;
    let (mut frontend, address) = FrontendSwitch::frontend(&project, FrontendSwitch::NO_BACKEND)?;
    let _backend = FrontendSwitch::backend(&project)?;
    FrontendSwitch::watch_for(&mut frontend, FrontendSwitch::LINKED_LATER)?;
    let items = HttpAnswer::get(&address, "/items", FrontendSwitch::JSON)?;
    let status = frontend.stop()?;
    let lines = frontend.all_lines();
    assert_eq!(items.status, 200, "{}", items.body);
    assert_eq!(
        FrontendSwitch::count(&lines, FrontendSwitch::LINKED_LATER),
        1,
        "{lines:?}"
    );
    assert!(status.success(), "{status}");
    Ok(())
}

#[test]
fn a_record_with_a_non_loopback_address_gets_no_status_call() -> TestResult {
    let project = FrontendProject::new()?;
    let _backend = FrontendSwitch::backend(&project)?;
    let (mut frontend, address) =
        FrontendSwitch::frontend(&project, FrontendSwitch::LINKED_AT_START)?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    FrontendSwitch::rewrite_record(&project, &format!("[::ffff:127.0.0.1]:{port}"))?;
    FrontendSwitch::watch_for(&mut frontend, FrontendSwitch::UNUSABLE)?;
    let _later = FrontendSwitch::quiet(&mut frontend);
    let called = listener.accept().is_ok();
    let items = HttpAnswer::get(&address, "/items", FrontendSwitch::JSON)?;
    let status = frontend.stop()?;
    let lines = frontend.all_lines();
    assert!(
        !called,
        "kwyckr connected to the non-loopback record address"
    );
    assert_eq!(items.status, 200, "{}", items.body);
    assert_eq!(
        FrontendSwitch::count(&lines, FrontendSwitch::UNUSABLE),
        1,
        "{lines:?}"
    );
    assert!(status.success(), "{status}");
    Ok(())
}

#[test]
fn the_switch_lines_hold_no_secret() -> TestResult {
    let project = FrontendProject::new()?;
    let mut first = FrontendSwitch::backend(&project)?;
    let first_secret = project.record_secret()?;
    let (mut frontend, _address) =
        FrontendSwitch::frontend(&project, FrontendSwitch::LINKED_AT_START)?;
    let _first_status = first.stop()?;
    let _second = FrontendSwitch::backend(&project)?;
    let second_secret = project.record_secret()?;
    FrontendSwitch::watch_for(&mut frontend, FrontendSwitch::SWITCHED)?;
    let dumps = FrontendSwitch::dumps(frontend.pid())?;
    let status = frontend.stop()?;
    let lines = frontend.all_lines();
    assert!(
        FrontendSwitch::holds_none(&dumps, &first_secret),
        "{dumps:?}"
    );
    assert!(
        FrontendSwitch::holds_none(&dumps, &second_secret),
        "{dumps:?}"
    );
    assert!(
        FrontendSwitch::holds_none(&lines, &first_secret),
        "{lines:?}"
    );
    assert!(
        FrontendSwitch::holds_none(&lines, &second_secret),
        "{lines:?}"
    );
    assert!(status.success(), "{status}");
    Ok(())
}
