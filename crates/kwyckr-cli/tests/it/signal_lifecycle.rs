use crate::frontend_support::{FrontendProject, HttpAnswer, RunningProcess, TestResult};
use std::error::Error;
use std::io::{Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

#[cfg(target_os = "macos")]
type StopReceipt = (serde_json::Value, bool);

struct SignalledRun {
    startup: serde_json::Value,
    ready: String,
    receipt: serde_json::Value,
    status: ExitStatus,
}

struct CopiedPreview {
    _project: FrontendProject,
    _tools: tempfile::TempDir,
    executable: PathBuf,
    process: RunningProcess,
    address: String,
}

#[cfg(target_os = "macos")]
struct SupervisedServer {
    _project: FrontendProject,
    process: RunningProcess,
    startup: serde_json::Value,
    address: String,
}

struct SignalLifecycle;

impl SignalLifecycle {
    const HANDLERS_READY: &'static str = "runtime.signal_handlers_ready";
    const SHUTDOWN_REQUESTED: &'static str = "runtime.shutdown_requested";
    const SERVER_READY: &'static str = "Tachyon server ready at http://127.0.0.1:";
    const PREVIEW_READY: &'static str = "Tachyon preview ready";
    const PRODUCTION_READY: &'static str = "Tachyon production server ready";
    const WATCHING: &'static str = "Watching sources";
    const REBUILDING_PREVIEW: &'static str = "rebuilding the preview";
    const BUILT: &'static str = "Built";
    const PUBLISHED_FOLDER: &'static str = "dist/web";
    const PUBLISHED_PAGE: &'static str = "dist/web/index.html";
    const READY_AT: &'static str = "ready at ";
    const BACKEND_READY: &'static str = "yckr: kyckr ";
    const SERVE: &'static str = "serve";
    const PREVIEW: &'static str = "preview";
    const START: &'static str = "start";
    const BUNDLE: &'static str = "bundle";
    const BUNDLE_WATCH: &'static str = "bundle.watch";
    const WATCH: &'static str = "--watch";
    const STATIC: &'static str = "--static";
    const NO_WATCH: &'static str = "--no-watch";
    const SKIP_INITIAL_BUILD: &'static str = "--skip-initial-build";
    const BACKEND: &'static str = "--backend";
    const KEY_FILE: &'static str = "--key-file";
    const KEY_MODE: u32 = 0o600;
    const HOST: &'static str = "--host";
    const LOOPBACK: &'static str = "127.0.0.1";
    const PORT: &'static str = "--port";
    const ANY_PORT: &'static str = "0";
    const TERM: &'static str = "TERM";
    const INT: &'static str = "INT";
    const SIGTERM: &'static str = "SIGTERM";
    const SIGINT: &'static str = "SIGINT";
    const SIGTERM_CODE: i64 = 15;
    const SIGINT_CODE: i64 = 2;
    const VIEW: &'static str = "client/components/test/view1/tac.html";
    const BEFORE_SHUTDOWN: &'static str = "Watcher rebuild before shutdown";
    const AFTER_SHUTDOWN: &'static str = "Must not publish after shutdown";
    const EXECUTABLE: &'static str = "kwyckr";
    const NEXT_EXTENSION: &'static str = "next";
    const EXECUTABLE_MODE: u32 = 0o755;
    const HOT_UPDATES: &'static str = "/.tachyon/hot";
    const CONNECTED: &'static str = ": connected";
    const RESTARTING: &'static str = "Restarting the preview";
    const DIAGNOSTICS_KIND: &'static str = r#""kind":"diagnostics""#;
    const RELOAD_KIND: &'static str = r#""kind":"reload""#;
    const DOES_NOT_START: &'static str = "does not start";
    const KEEPS_PREVIOUS: &'static str = "keeps running the previous version";
    const NEW_RULE_CODE: &'static str = "YC1333";
    const FAILING_EXECUTABLE: &'static [u8] = b"#!/bin/sh\nexit 3\n";
    const REFUSING_EXECUTABLE: &'static [u8] = b"#!/bin/sh\ncase \"$*\" in *--check-project*) echo 'error[YC1333]: this project breaks a new rule' >&2; exit 1;; esac\nexit 0\n";
    const PAGE_ACCEPT: &'static str = "text/html";
    const PAGE_PATH: &'static str = "/";
    const OK: u16 = 200;
    const EVENT_WAIT: Duration = Duration::from_secs(30);
    const STOP_WAIT: Duration = Duration::from_secs(10);
    const STREAM_READ: Duration = Duration::from_secs(1);
    const SETTLE: Duration = Duration::from_millis(600);
    const STILL_RUNNING: Duration = Duration::from_millis(100);
    #[cfg(target_os = "macos")]
    const HALF_MINUTE: Duration = Duration::from_secs(30);
    #[cfg(target_os = "macos")]
    const IDLE_CHECK: Duration = Duration::from_millis(250);
    #[cfg(target_os = "macos")]
    const EXIT_CHECK: Duration = Duration::from_millis(1);

    fn loopback() -> [&'static str; 4] {
        [Self::HOST, Self::LOOPBACK, Self::PORT, Self::ANY_PORT]
    }

    fn event(
        process: &mut RunningProcess,
        name: &str,
    ) -> Result<serde_json::Value, Box<dyn Error>> {
        let marker = format!("\"event\":\"{name}\"");
        let line = Self::line_with(process, &marker, Self::EVENT_WAIT)?;
        Ok(serde_json::from_str(&line)?)
    }

    fn line_with(
        process: &mut RunningProcess,
        text: &str,
        limit: Duration,
    ) -> Result<String, Box<dyn Error>> {
        let earlier = process.all_lines();
        let found = earlier.into_iter().find(|line| line.contains(text));
        found.map_or_else(|| process.wait_for(text, limit), Ok)
    }

    fn signal(process: &RunningProcess, name: &str) -> TestResult {
        let sent = Command::new("kill")
            .arg(format!("-{name}"))
            .arg(process.pid().to_string())
            .status()?;
        assert!(sent.success(), "kill -{name} {}", process.pid());
        Ok(())
    }

    fn ended(process: &mut RunningProcess) -> Result<ExitStatus, Box<dyn Error>> {
        process
            .exit_within(Self::STOP_WAIT)?
            .ok_or_else(|| "the process did not stop within 10 s".into())
    }

    fn signalled(
        command: Command,
        announcement: &str,
        signal: &str,
    ) -> Result<SignalledRun, Box<dyn Error>> {
        let mut process = RunningProcess::start(command)?;
        let ready = process.ready(announcement)?;
        let startup = Self::event(&mut process, Self::HANDLERS_READY)?;
        Self::signal(&process, signal)?;
        let receipt = Self::event(&mut process, Self::SHUTDOWN_REQUESTED)?;
        let status = Self::ended(&mut process)?;
        Ok(SignalledRun {
            startup,
            ready,
            receipt,
            status,
        })
    }

    fn serve_and_signal(signal: &str) -> Result<SignalledRun, Box<dyn Error>> {
        let project = FrontendProject::new()?;
        let mut command = project.kwyckr(Self::SERVE, &Self::loopback())?;
        command.arg(Self::NO_WATCH);
        Self::signalled(command, Self::SERVER_READY, signal)
    }

    fn bundle(project: &FrontendProject) -> TestResult {
        let output = project.kwyckr(Self::BUNDLE, &[])?.output()?;
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        Ok(())
    }

    fn linked_start(
        project: &FrontendProject,
    ) -> Result<(RunningProcess, Command), Box<dyn Error>> {
        Self::bundle(project)?;
        let key = project.key_file(FrontendProject::VALID_KEY, Self::KEY_MODE)?;
        let key_text = key.to_string_lossy().into_owned();
        let mut backend =
            RunningProcess::start(project.kyckr(&[Self::KEY_FILE, key_text.as_str()])?)?;
        let line = backend.ready(Self::BACKEND_READY)?;
        let url = format!(
            "http://{}",
            HttpAnswer::address_after(&line, Self::READY_AT)?
        );
        let mut command = project.kwyckr(Self::START, &Self::loopback())?;
        command.args([
            Self::BACKEND,
            url.as_str(),
            Self::KEY_FILE,
            key_text.as_str(),
        ]);
        Ok((backend, command))
    }

    fn replace_executable(executable: &Path, contents: &[u8]) -> TestResult {
        use std::os::unix::fs::PermissionsExt as _;
        let next = executable.with_extension(Self::NEXT_EXTENSION);
        std::fs::write(&next, contents)?;
        std::fs::set_permissions(
            &next,
            std::fs::Permissions::from_mode(Self::EXECUTABLE_MODE),
        )?;
        std::fs::rename(&next, executable)?;
        Ok(())
    }

    fn own_binary() -> Result<Vec<u8>, Box<dyn Error>> {
        Ok(std::fs::read(env!("CARGO_BIN_EXE_kwyckr"))?)
    }

    fn free_port() -> Result<String, Box<dyn Error>> {
        let listener = TcpListener::bind((Self::LOOPBACK, 0))?;
        Ok(listener.local_addr()?.port().to_string())
    }

    fn copied_preview() -> Result<CopiedPreview, Box<dyn Error>> {
        let project = FrontendProject::new()?;
        let tools = tempfile::tempdir()?;
        let executable = tools.path().join(Self::EXECUTABLE);
        Self::replace_executable(&executable, &Self::own_binary()?)?;
        let port = Self::free_port()?;
        let mut command = Command::new(&executable);
        command
            .arg(Self::PREVIEW)
            .arg(project.root()?)
            .args([Self::HOST, Self::LOOPBACK, Self::PORT, port.as_str()])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut process = RunningProcess::start(command)?;
        process.ready(Self::PREVIEW_READY)?;
        Ok(CopiedPreview {
            _project: project,
            _tools: tools,
            executable,
            process,
            address: format!("{}:{port}", Self::LOOPBACK),
        })
    }

    fn resume_header(event_id: &str) -> String {
        format!("Last-Event-ID: {event_id}\r\n")
    }

    fn open_hot_updates(address: &str, resume: &str) -> Result<TcpStream, Box<dyn Error>> {
        let mut stream = TcpStream::connect(address)?;
        stream.set_read_timeout(Some(Self::STREAM_READ))?;
        write!(
            stream,
            "GET {} HTTP/1.1\r\nHost: 127.0.0.1\r\nAccept: text/event-stream\r\n{resume}\r\n",
            Self::HOT_UPDATES
        )?;
        Ok(stream)
    }

    fn read_until(stream: &mut TcpStream, expected: &str) -> Result<String, Box<dyn Error>> {
        let deadline = Instant::now() + Self::EVENT_WAIT;
        let mut seen = String::new();
        let mut buffer = [0_u8; 4096];
        while !seen.contains(expected) && Instant::now() < deadline {
            let read = stream.read(&mut buffer).unwrap_or_default();
            seen.push_str(&String::from_utf8_lossy(&buffer[..read]));
        }
        Self::found_in_stream(seen, expected)
    }

    fn found_in_stream(seen: String, expected: &str) -> Result<String, Box<dyn Error>> {
        if seen.contains(expected) {
            return Ok(seen);
        }
        Err(format!("no {expected:?} within 30 s: {seen}").into())
    }

    fn event_id_before(stream_text: &str, expected: &str) -> Result<String, Box<dyn Error>> {
        let message = stream_text
            .find(expected)
            .ok_or("no message in the stream")?;
        let marker = "id: ";
        let start = stream_text[..message].rfind(marker).ok_or("no event id")? + marker.len();
        Ok(stream_text[start..]
            .chars()
            .take_while(char::is_ascii_digit)
            .collect())
    }

    fn page_status(address: &str) -> Result<u16, Box<dyn Error>> {
        Ok(HttpAnswer::get(address, Self::PAGE_PATH, Self::PAGE_ACCEPT)?.status)
    }

    fn connected_updates(preview: &CopiedPreview) -> Result<TcpStream, Box<dyn Error>> {
        let mut updates = Self::open_hot_updates(&preview.address, "")?;
        Self::read_until(&mut updates, Self::CONNECTED)?;
        Ok(updates)
    }

    #[cfg(target_os = "macos")]
    fn supervised_server() -> Result<SupervisedServer, Box<dyn Error>> {
        let project = FrontendProject::new()?;
        let mut process = RunningProcess::start(project.kwyckr(Self::SERVE, &Self::loopback())?)?;
        let ready = process.ready(Self::SERVER_READY)?;
        let startup = Self::event(&mut process, Self::HANDLERS_READY)?;
        let address = HttpAnswer::address_after(&ready, Self::READY_AT)?;
        Ok(SupervisedServer {
            _project: project,
            process,
            startup,
            address,
        })
    }

    #[cfg(target_os = "macos")]
    fn three_servers() -> Result<[SupervisedServer; 3], Box<dyn Error>> {
        Ok([
            Self::supervised_server()?,
            Self::supervised_server()?,
            Self::supervised_server()?,
        ])
    }

    #[cfg(target_os = "macos")]
    fn startup_events(servers: &[SupervisedServer]) -> Vec<serde_json::Value> {
        servers
            .iter()
            .map(|server| server.startup["event"].clone())
            .collect()
    }

    #[cfg(target_os = "macos")]
    fn page_statuses(servers: &[SupervisedServer]) -> Result<Vec<u16>, Box<dyn Error>> {
        servers
            .iter()
            .map(|server| Self::page_status(&server.address))
            .collect()
    }

    #[cfg(target_os = "macos")]
    fn any_exited(servers: &mut [SupervisedServer]) -> Result<bool, Box<dyn Error>> {
        for server in servers {
            if server.process.exit_within(Self::EXIT_CHECK)?.is_some() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    #[cfg(target_os = "macos")]
    fn all_alive_for(
        servers: &mut [SupervisedServer],
        period: Duration,
    ) -> Result<bool, Box<dyn Error>> {
        let started = Instant::now();
        while started.elapsed() < period {
            if Self::any_exited(servers)? {
                return Ok(false);
            }
            std::thread::sleep(Self::IDLE_CHECK);
        }
        Ok(true)
    }

    #[cfg(target_os = "macos")]
    fn stop_all(servers: &mut [SupervisedServer]) -> Result<Vec<StopReceipt>, Box<dyn Error>> {
        let mut receipts = Vec::new();
        for server in servers {
            Self::signal(&server.process, Self::TERM)?;
            let receipt = Self::event(&mut server.process, Self::SHUTDOWN_REQUESTED)?;
            let status = Self::ended(&mut server.process)?;
            receipts.push((receipt["signal"].clone(), status.success()));
        }
        Ok(receipts)
    }
}

#[test]
fn sigterm_is_reported_and_stops_the_server_gracefully() -> TestResult {
    let run = SignalLifecycle::serve_and_signal(SignalLifecycle::TERM)?;
    assert_eq!(run.startup["event"], SignalLifecycle::HANDLERS_READY);
    assert_eq!(run.startup["command"], SignalLifecycle::SERVE);
    assert_eq!(
        run.startup["installed"],
        serde_json::json!([SignalLifecycle::SIGINT, SignalLifecycle::SIGTERM])
    );
    assert!(
        run.ready.contains(SignalLifecycle::SERVER_READY),
        "{}",
        run.ready
    );
    assert_eq!(run.receipt["event"], SignalLifecycle::SHUTDOWN_REQUESTED);
    assert_eq!(run.receipt["signal"], SignalLifecycle::SIGTERM);
    assert_eq!(run.receipt["signal_code"], SignalLifecycle::SIGTERM_CODE);
    assert!(run.status.success(), "{}", run.status);
    Ok(())
}

#[test]
fn sigint_is_reported_and_stops_the_server_gracefully() -> TestResult {
    let run = SignalLifecycle::serve_and_signal(SignalLifecycle::INT)?;
    assert_eq!(run.startup["event"], SignalLifecycle::HANDLERS_READY);
    assert_eq!(run.startup["command"], SignalLifecycle::SERVE);
    assert_eq!(
        run.startup["installed"],
        serde_json::json!([SignalLifecycle::SIGINT, SignalLifecycle::SIGTERM])
    );
    assert!(
        run.ready.contains(SignalLifecycle::SERVER_READY),
        "{}",
        run.ready
    );
    assert_eq!(run.receipt["event"], SignalLifecycle::SHUTDOWN_REQUESTED);
    assert_eq!(run.receipt["signal"], SignalLifecycle::SIGINT);
    assert_eq!(run.receipt["signal_code"], SignalLifecycle::SIGINT_CODE);
    assert!(run.status.success(), "{}", run.status);
    Ok(())
}

#[test]
fn bundle_watch_uses_the_shared_signal_lifecycle() -> TestResult {
    let project = FrontendProject::new()?;
    let command = project.kwyckr(
        SignalLifecycle::BUNDLE,
        &[SignalLifecycle::WATCH, SignalLifecycle::SKIP_INITIAL_BUILD],
    )?;
    let run =
        SignalLifecycle::signalled(command, SignalLifecycle::WATCHING, SignalLifecycle::TERM)?;
    assert_eq!(run.startup["event"], SignalLifecycle::HANDLERS_READY);
    assert_eq!(run.startup["command"], SignalLifecycle::BUNDLE_WATCH);
    assert_eq!(run.receipt["command"], SignalLifecycle::BUNDLE_WATCH);
    assert_eq!(run.receipt["signal"], SignalLifecycle::SIGTERM);
    assert!(run.status.success(), "{}", run.status);
    Ok(())
}

#[test]
fn production_start_uses_the_shared_signal_lifecycle() -> TestResult {
    let project = FrontendProject::new()?;
    let (_backend, command) = SignalLifecycle::linked_start(&project)?;
    let run = SignalLifecycle::signalled(
        command,
        SignalLifecycle::PRODUCTION_READY,
        SignalLifecycle::TERM,
    )?;
    assert_eq!(run.startup["event"], SignalLifecycle::HANDLERS_READY);
    assert_eq!(run.startup["command"], SignalLifecycle::START);
    assert_eq!(run.receipt["command"], SignalLifecycle::START);
    assert_eq!(run.receipt["signal"], SignalLifecycle::SIGTERM);
    assert!(run.status.success(), "{}", run.status);
    Ok(())
}

#[test]
fn preview_uses_the_shared_signal_lifecycle() -> TestResult {
    let project = FrontendProject::new()?;
    SignalLifecycle::bundle(&project)?;
    let command = project.kwyckr(SignalLifecycle::PREVIEW, &SignalLifecycle::loopback())?;
    let run = SignalLifecycle::signalled(
        command,
        SignalLifecycle::PREVIEW_READY,
        SignalLifecycle::TERM,
    )?;
    assert_eq!(run.startup["event"], SignalLifecycle::HANDLERS_READY);
    assert_eq!(run.startup["command"], SignalLifecycle::PREVIEW);
    assert_eq!(run.receipt["command"], SignalLifecycle::PREVIEW);
    assert_eq!(run.receipt["signal"], SignalLifecycle::SIGTERM);
    assert!(run.status.success(), "{}", run.status);
    Ok(())
}

#[test]
fn preview_watch_cancels_and_joins_its_rebuilder_before_exit() -> TestResult {
    let project = FrontendProject::new()?;
    let mut command = project.kwyckr(SignalLifecycle::PREVIEW, &SignalLifecycle::loopback())?;
    command.args([SignalLifecycle::STATIC, SignalLifecycle::WATCH]);
    let mut process = RunningProcess::start(command)?;
    let ready = process.ready(SignalLifecycle::PREVIEW_READY)?;
    let address = HttpAnswer::address_after(&ready, SignalLifecycle::READY_AT)?;
    let startup = SignalLifecycle::event(&mut process, SignalLifecycle::HANDLERS_READY)?;
    let announcement = SignalLifecycle::line_with(
        &mut process,
        SignalLifecycle::WATCHING,
        SignalLifecycle::EVENT_WAIT,
    )?;
    project.write(
        SignalLifecycle::VIEW,
        &format!("<main><h1>{}</h1></main>", SignalLifecycle::BEFORE_SHUTDOWN),
    )?;
    let rebuilt = process.wait_for(SignalLifecycle::BUILT, SignalLifecycle::EVENT_WAIT)?;
    let published_path = project.root()?.join(SignalLifecycle::PUBLISHED_PAGE);
    let published = std::fs::read_to_string(&published_path)?;
    SignalLifecycle::signal(&process, SignalLifecycle::TERM)?;
    let receipt = SignalLifecycle::event(&mut process, SignalLifecycle::SHUTDOWN_REQUESTED)?;
    project.write(
        SignalLifecycle::VIEW,
        &format!("<main><h1>{}</h1></main>", SignalLifecycle::AFTER_SHUTDOWN),
    )?;
    let status = SignalLifecycle::ended(&mut process)?;
    let released = TcpListener::bind(&address).is_ok();
    std::thread::sleep(SignalLifecycle::SETTLE);
    let after = std::fs::read_to_string(&published_path)?;
    assert_eq!(startup["command"], SignalLifecycle::PREVIEW);
    assert!(
        announcement.contains(SignalLifecycle::REBUILDING_PREVIEW),
        "{announcement}"
    );
    assert!(
        rebuilt.contains(SignalLifecycle::PUBLISHED_FOLDER),
        "{rebuilt}"
    );
    assert!(
        published.contains(SignalLifecycle::BEFORE_SHUTDOWN),
        "{published}"
    );
    assert_eq!(receipt["command"], SignalLifecycle::PREVIEW);
    assert_eq!(receipt["signal"], SignalLifecycle::SIGTERM);
    assert!(status.success(), "{status}");
    assert!(
        released,
        "the preview listener at {address} was not released"
    );
    assert_eq!(
        after, published,
        "the watcher published a rebuild after the stop"
    );
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn three_supervised_servers_remain_healthy_for_sixty_seconds() -> TestResult {
    let mut servers = SignalLifecycle::three_servers()?;
    let startups = SignalLifecycle::startup_events(&servers);
    let first = SignalLifecycle::page_statuses(&servers)?;
    let first_half = SignalLifecycle::all_alive_for(&mut servers, SignalLifecycle::HALF_MINUTE)?;
    let middle = SignalLifecycle::page_statuses(&servers)?;
    let second_half = SignalLifecycle::all_alive_for(&mut servers, SignalLifecycle::HALF_MINUTE)?;
    let last = SignalLifecycle::page_statuses(&servers)?;
    let receipts = SignalLifecycle::stop_all(&mut servers)?;
    let ready = serde_json::json!(SignalLifecycle::HANDLERS_READY);
    let stopped: StopReceipt = (serde_json::json!(SignalLifecycle::SIGTERM), true);
    assert_eq!(startups, [ready.clone(), ready.clone(), ready]);
    assert_eq!(first, [SignalLifecycle::OK; 3]);
    assert!(
        first_half,
        "a supervised server exited in the first half minute"
    );
    assert_eq!(middle, [SignalLifecycle::OK; 3]);
    assert!(
        second_half,
        "a supervised server exited in the second half minute"
    );
    assert_eq!(last, [SignalLifecycle::OK; 3]);
    assert_eq!(receipts, [stopped.clone(), stopped.clone(), stopped]);
    Ok(())
}

#[test]
fn preview_restarts_itself_when_kwyckr_changes_on_disk() -> TestResult {
    let mut preview = SignalLifecycle::copied_preview()?;
    let mut updates = SignalLifecycle::connected_updates(&preview)?;
    SignalLifecycle::replace_executable(&preview.executable, &SignalLifecycle::own_binary()?)?;
    let notice = SignalLifecycle::read_until(&mut updates, SignalLifecycle::RESTARTING)?;
    let restarting = preview
        .process
        .wait_for(SignalLifecycle::RESTARTING, SignalLifecycle::EVENT_WAIT)?;
    let ready_again = preview.process.ready(SignalLifecycle::PREVIEW_READY)?;
    let last_seen = SignalLifecycle::event_id_before(&notice, SignalLifecycle::RESTARTING)?;
    let mut reconnected = SignalLifecycle::open_hot_updates(
        &preview.address,
        &SignalLifecycle::resume_header(&last_seen),
    )?;
    let reload = SignalLifecycle::read_until(&mut reconnected, SignalLifecycle::RELOAD_KIND)?;
    let status = SignalLifecycle::page_status(&preview.address)?;
    assert!(
        notice.contains(SignalLifecycle::DIAGNOSTICS_KIND),
        "{notice}"
    );
    assert!(
        restarting.contains(SignalLifecycle::RESTARTING),
        "{restarting}"
    );
    assert!(
        ready_again.contains(SignalLifecycle::PREVIEW_READY),
        "{ready_again}"
    );
    assert!(reload.contains(SignalLifecycle::RELOAD_KIND), "{reload}");
    assert_eq!(status, SignalLifecycle::OK);
    Ok(())
}

#[test]
fn preview_keeps_running_when_the_new_kwyckr_does_not_start() -> TestResult {
    let preview = SignalLifecycle::copied_preview()?;
    let mut updates = SignalLifecycle::connected_updates(&preview)?;
    SignalLifecycle::replace_executable(&preview.executable, SignalLifecycle::FAILING_EXECUTABLE)?;
    let notice = SignalLifecycle::read_until(&mut updates, SignalLifecycle::DOES_NOT_START)?;
    let status = SignalLifecycle::page_status(&preview.address)?;
    assert!(notice.contains(SignalLifecycle::KEEPS_PREVIOUS), "{notice}");
    assert_eq!(status, SignalLifecycle::OK);
    Ok(())
}

#[test]
fn preview_keeps_the_old_server_when_the_new_kwyckr_refuses_the_project() -> TestResult {
    let mut preview = SignalLifecycle::copied_preview()?;
    let mut updates = SignalLifecycle::connected_updates(&preview)?;
    SignalLifecycle::replace_executable(&preview.executable, SignalLifecycle::REFUSING_EXECUTABLE)?;
    let notice = SignalLifecycle::read_until(&mut updates, SignalLifecycle::KEEPS_PREVIOUS)?;
    let status = SignalLifecycle::page_status(&preview.address)?;
    let exited = preview
        .process
        .exit_within(SignalLifecycle::STILL_RUNNING)?;
    assert!(notice.contains(SignalLifecycle::NEW_RULE_CODE), "{notice}");
    assert_eq!(status, SignalLifecycle::OK);
    assert!(exited.is_none(), "the preview exited: {exited:?}");
    Ok(())
}
