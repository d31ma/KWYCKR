use crate::fake_launcher::{FakeLauncher, LauncherConnection};
use crate::frontend_support::{FrontendProject, HttpAnswer, RunningProcess, TestResult};
use crate::process_tree::ProcessTree;
use std::error::Error;
use std::io::Write as _;
use std::net::TcpListener;
use std::process::{ChildStdin, ExitStatus, Stdio};
use std::sync::mpsc;
use std::time::Duration;
use tachyon_contracts::{
    LauncherError, LauncherErrorCode, LauncherLine, LauncherMessage, ProductEvent, ProductHello,
    ProductName, ProductState, ProductStatus,
};

struct ControlledFrontend {
    process: RunningProcess,
    stdin: ChildStdin,
    connection: LauncherConnection,
}

impl ControlledFrontend {
    const BACKEND_READY: &'static str = "yckr: kyckr ";
    const READY_AT: &'static str = "ready at ";
    const BROKEN_PAGE: &'static str = "client/pages/broken/tac.html";
    const BROKEN_MARKUP: &'static str = "<main><h1>Broken</main>\n";
    const BROKEN_CODE: &'static str = "TY1301";
    const CONNECTION_FAILED: &'static str = "The control connection to the launcher failed";
    const NOT_LOOPBACK: &'static str = "needs a loopback address";
    const NO_BACKEND: &'static str = "no backend";
    const NON_LOOPBACK_ADDRESS: &'static str = "192.0.2.1:9";
    const STATUS_ID: &'static str = "status-1";
    const STATUS: &'static str = "status";
    const GRACE_MS: u32 = 2_000;
    const EXIT_SECONDS: u64 = 60;
    const EVENT_LIMIT: usize = 20;
    const HOT_UPDATE_SECONDS: u64 = 60;
    const QUIET_SECONDS: u64 = 8;

    fn command(
        project: &FrontendProject,
        subcommand: &str,
        control: &str,
    ) -> Result<std::process::Command, Box<dyn Error>> {
        let mut command = project.kwyckr(subcommand, &["--port", "0", "--control", control])?;
        command.stdin(Stdio::piped());
        Ok(command)
    }

    fn start(project: &FrontendProject, launcher: &FakeLauncher) -> Result<Self, Box<dyn Error>> {
        let address = launcher.address()?;
        let mut process = RunningProcess::start(Self::command(project, "serve", &address)?)?;
        let mut stdin = process.stdin()?;
        writeln!(stdin, "{}", FakeLauncher::TOKEN)?;
        let connection = launcher.accept()?;
        Ok(Self {
            process,
            stdin,
            connection,
        })
    }

    fn running(
        project: &FrontendProject,
        launcher: &FakeLauncher,
        state: ProductState,
    ) -> Result<(Self, LauncherMessage, Vec<ProductEvent>), Box<dyn Error>> {
        let mut frontend = Self::start(project, launcher)?;
        let hello = frontend.connection.receive()?;
        frontend.connection.ready()?;
        let events = Self::events_until(&mut frontend.connection, state)?;
        Ok((frontend, hello, events))
    }

    fn events_until(
        connection: &mut LauncherConnection,
        state: ProductState,
    ) -> Result<Vec<ProductEvent>, Box<dyn Error>> {
        let mut events = Vec::new();
        while events.len() < Self::EVENT_LIMIT {
            let event = connection.receive_event()?;
            let reached = event.state == state;
            events.push(event);
            if reached {
                return Ok(events);
            }
        }
        Err(format!("kwyckr never reported {state:?}: {events:?}").into())
    }

    fn status(connection: &mut LauncherConnection) -> Result<ProductStatus, Box<dyn Error>> {
        connection.request(Self::STATUS_ID, Self::STATUS)?;
        let LauncherMessage::Response(response) = connection.receive()? else {
            return Err("the status request got no response".into());
        };
        Ok(response.output)
    }

    fn hello(message: LauncherMessage) -> Result<ProductHello, Box<dyn Error>> {
        let LauncherMessage::Hello(hello) = message else {
            return Err(format!("the first message is not hello: {message:?}").into());
        };
        Ok(hello)
    }

    fn backend(project: &FrontendProject) -> Result<(RunningProcess, String), Box<dyn Error>> {
        let mut backend = RunningProcess::start(project.kyckr(&[])?)?;
        let line = backend.ready(Self::BACKEND_READY)?;
        let address = HttpAnswer::address_after(&line, Self::READY_AT)?;
        Ok((backend, address))
    }

    fn exit(process: &mut RunningProcess) -> Result<ExitStatus, Box<dyn Error>> {
        Ok(process
            .exit_within(Duration::from_secs(Self::EXIT_SECONDS))?
            .ok_or("kwyckr did not exit within the bound")?)
    }

    fn refused(
        project: &FrontendProject,
        subcommand: &str,
        extra: &[&str],
    ) -> Result<(ExitStatus, Vec<String>, ChildStdin), Box<dyn Error>> {
        let mut command = Self::command(project, subcommand, Self::NON_LOOPBACK_ADDRESS)?;
        command.args(extra);
        let mut process = RunningProcess::start(command)?;
        let stdin = process.stdin()?;
        let status = Self::exit(&mut process)?;
        let lines = process.collect_for(Duration::from_millis(200));
        Ok((status, lines, stdin))
    }

    fn encoded(messages: &[LauncherMessage]) -> Result<Vec<String>, Box<dyn Error>> {
        messages
            .iter()
            .map(|message| LauncherLine::encode(message).map_err(|failure| failure.message.into()))
            .collect()
    }

    fn event_messages(events: Vec<ProductEvent>) -> Vec<LauncherMessage> {
        events.into_iter().map(LauncherMessage::Event).collect()
    }

    fn forward(connection: LauncherConnection) -> mpsc::Receiver<LauncherMessage> {
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || Self::forward_until_closed(connection, &sender));
        receiver
    }

    fn forward_until_closed(
        mut connection: LauncherConnection,
        sender: &mpsc::Sender<LauncherMessage>,
    ) {
        while let Ok(message) = connection.receive() {
            let _sent = sender.send(message);
        }
    }

    fn quiet_messages(receiver: &mpsc::Receiver<LauncherMessage>) -> Vec<LauncherMessage> {
        let limit = Duration::from_secs(Self::QUIET_SECONDS);
        let started = std::time::Instant::now();
        let mut found = Vec::new();
        while let Ok(message) = receiver.recv_timeout(limit.saturating_sub(started.elapsed())) {
            found.push(message);
        }
        found
    }

    fn failed(messages: &[LauncherMessage]) -> usize {
        messages
            .iter()
            .filter(|message| {
                matches!(message, LauncherMessage::Event(event) if event.state == ProductState::Failed)
            })
            .count()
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

    fn holds(lines: &[String], text: &str) -> bool {
        lines.iter().any(|line| line.contains(text))
    }
}

#[test]
fn the_control_socket_says_hello_then_reports_ready_and_answers_status() -> TestResult {
    let project = FrontendProject::new()?;
    let launcher = FakeLauncher::new()?;
    let (mut frontend, hello, events) =
        ControlledFrontend::running(&project, &launcher, ProductState::Ready)?;
    let status = ControlledFrontend::status(&mut frontend.connection)?;
    let exited = frontend.process.stop()?;
    let hello = ControlledFrontend::hello(hello)?;
    let last = events.last().ok_or("no event")?;
    assert_eq!(hello.product.name, ProductName::Kwyckr);
    assert_eq!(hello.token, FakeLauncher::TOKEN);
    assert_eq!(last.detail.as_deref(), Some(ControlledFrontend::NO_BACKEND));
    assert_eq!(status.product, ProductName::Kwyckr);
    assert_eq!(status.state, ProductState::Ready);
    assert_eq!(status.linked, Some(false));
    assert!(
        status
            .address
            .as_deref()
            .is_some_and(|address| address.starts_with("http://")),
        "{status:?}"
    );
    assert!(exited.success(), "{exited}");
    drop(frontend.stdin);
    Ok(())
}

#[test]
fn kwyckr_status_names_the_linked_backend() -> TestResult {
    let project = FrontendProject::new()?;
    let (_backend, backend_address) = ControlledFrontend::backend(&project)?;
    let launcher = FakeLauncher::new()?;
    let (mut frontend, _hello, _events) =
        ControlledFrontend::running(&project, &launcher, ProductState::Serving)?;
    let status = ControlledFrontend::status(&mut frontend.connection)?;
    let exited = frontend.process.stop()?;
    assert_eq!(status.state, ProductState::Serving);
    assert_eq!(status.linked, Some(true));
    assert_eq!(
        status.peer_version.as_deref(),
        Some(tachyon_contracts::PRODUCT_VERSION)
    );
    assert_eq!(
        status.peer_address.as_deref(),
        Some(backend_address.as_str())
    );
    assert!(exited.success(), "{exited}");
    drop(frontend.stdin);
    Ok(())
}

#[test]
fn a_shutdown_message_stops_kwyckr_within_its_grace() -> TestResult {
    let project = FrontendProject::new()?;
    let launcher = FakeLauncher::new()?;
    let (mut frontend, _hello, _events) =
        ControlledFrontend::running(&project, &launcher, ProductState::Ready)?;
    frontend.connection.shutdown(ControlledFrontend::GRACE_MS)?;
    let last = frontend.connection.receive_event()?;
    let exited = ControlledFrontend::exit(&mut frontend.process)?;
    assert_eq!(last.state, ProductState::Stopping);
    assert!(exited.success(), "{exited}");
    drop(frontend.stdin);
    Ok(())
}

#[test]
fn the_end_of_stdin_stops_kwyckr() -> TestResult {
    let project = FrontendProject::new()?;
    let launcher = FakeLauncher::new()?;
    let (mut frontend, _hello, _events) =
        ControlledFrontend::running(&project, &launcher, ProductState::Ready)?;
    drop(frontend.stdin);
    let exited = ControlledFrontend::exit(&mut frontend.process)?;
    assert!(exited.success(), "{exited}");
    Ok(())
}

#[test]
fn a_closed_control_connection_stops_kwyckr() -> TestResult {
    let project = FrontendProject::new()?;
    let launcher = FakeLauncher::new()?;
    let (frontend, _hello, _events) =
        ControlledFrontend::running(&project, &launcher, ProductState::Ready)?;
    let ControlledFrontend {
        mut process,
        stdin,
        connection,
    } = frontend;
    connection.close();
    let exited = ControlledFrontend::exit(&mut process)?;
    assert!(exited.success(), "{exited}");
    drop(stdin);
    Ok(())
}

#[test]
fn a_launcher_that_refuses_the_token_stops_kwyckr_with_exit_one() -> TestResult {
    let project = FrontendProject::new()?;
    let launcher = FakeLauncher::new()?;
    let mut frontend = ControlledFrontend::start(&project, &launcher)?;
    let _hello = frontend.connection.receive()?;
    frontend
        .connection
        .send(&LauncherMessage::Error(LauncherError::new(
            1,
            None,
            LauncherErrorCode::BadToken,
            "the control token does not match",
        )))?;
    let exited = ControlledFrontend::exit(&mut frontend.process)?;
    let lines = frontend.process.collect_for(Duration::from_millis(200));
    assert_eq!(exited.code(), Some(1), "{lines:?}");
    assert!(
        ControlledFrontend::holds(&lines, ControlledFrontend::CONNECTION_FAILED),
        "{lines:?}"
    );
    drop(frontend.stdin);
    Ok(())
}

#[test]
fn a_non_loopback_control_address_is_refused_before_stdin_is_read() -> TestResult {
    let project = FrontendProject::new()?;
    let (exited, lines, stdin) = ControlledFrontend::refused(&project, "serve", &[])?;
    assert_eq!(exited.code(), Some(1), "{lines:?}");
    assert!(
        ControlledFrontend::holds(&lines, ControlledFrontend::NOT_LOOPBACK),
        "{lines:?}"
    );
    drop(stdin);
    Ok(())
}

#[test]
fn kwyckr_preview_static_with_control_is_refused_before_stdin_is_read() -> TestResult {
    let project = FrontendProject::new()?;
    let (exited, lines, stdin) = ControlledFrontend::refused(&project, "preview", &["--static"])?;
    assert_eq!(exited.code(), Some(2), "{lines:?}");
    assert!(ControlledFrontend::holds(&lines, "--static"), "{lines:?}");
    drop(stdin);
    Ok(())
}

#[test]
fn a_control_connection_that_cannot_be_made_exits_one_before_the_frontend_binds() -> TestResult {
    let project = FrontendProject::new()?;
    let port = TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
    let address = format!("127.0.0.1:{port}");
    let mut process =
        RunningProcess::start(ControlledFrontend::command(&project, "serve", &address)?)?;
    let mut stdin = process.stdin()?;
    writeln!(stdin, "{}", FakeLauncher::TOKEN)?;
    let exited = ControlledFrontend::exit(&mut process)?;
    let lines = process.collect_for(Duration::from_millis(200));
    assert_eq!(exited.code(), Some(1), "{lines:?}");
    assert!(
        ControlledFrontend::holds(&lines, ControlledFrontend::CONNECTION_FAILED),
        "{lines:?}"
    );
    assert!(
        !ControlledFrontend::holds(&lines, ControlledFrontend::READY_AT),
        "{lines:?}"
    );
    drop(stdin);
    Ok(())
}

#[test]
fn under_control_a_failed_start_exits_and_is_not_restarted() -> TestResult {
    let project = FrontendProject::new()?;
    project.write(
        ControlledFrontend::BROKEN_PAGE,
        ControlledFrontend::BROKEN_MARKUP,
    )?;
    let (_backend, _backend_address) = ControlledFrontend::backend(&project)?;
    let secret = project.record_secret()?;
    let launcher = FakeLauncher::new()?;
    let (mut frontend, _hello, events) =
        ControlledFrontend::running(&project, &launcher, ProductState::Failed)?;
    let exited = ControlledFrontend::exit(&mut frontend.process)?;
    let after = frontend.connection.receive();
    let failed = events.last().ok_or("no failed event")?;
    let detail = failed.detail.clone().unwrap_or_default();
    assert_eq!(exited.code(), Some(1));
    assert!(after.is_err(), "kwyckr sent more after failed: {after:?}");
    assert!(!detail.is_empty(), "{failed:?}");
    assert!(!detail.contains(FakeLauncher::TOKEN), "{detail}");
    assert!(!detail.contains(&secret), "{detail}");
    drop(frontend.stdin);
    Ok(())
}

#[test]
fn under_control_a_failed_hot_update_keeps_kwyckr_running() -> TestResult {
    let project = FrontendProject::new()?;
    let launcher = FakeLauncher::new()?;
    let (frontend, _hello, _events) =
        ControlledFrontend::running(&project, &launcher, ProductState::Ready)?;
    let ControlledFrontend {
        mut process,
        stdin,
        connection,
    } = frontend;
    let messages = ControlledFrontend::forward(connection);
    project.write(
        ControlledFrontend::BROKEN_PAGE,
        ControlledFrontend::BROKEN_MARKUP,
    )?;
    process.wait_for(
        ControlledFrontend::BROKEN_CODE,
        Duration::from_secs(ControlledFrontend::HOT_UPDATE_SECONDS),
    )?;
    let later = ControlledFrontend::quiet_messages(&messages);
    let still_running = process.exit_within(Duration::from_secs(1))?.is_none();
    let exited = process.stop()?;
    assert!(still_running, "kwyckr exited after a failed hot update");
    assert_eq!(ControlledFrontend::failed(&later), 0, "{later:?}");
    assert!(exited.success(), "{exited}");
    drop(stdin);
    Ok(())
}

#[test]
fn the_control_token_is_in_no_argument_environment_or_output_line() -> TestResult {
    let project = FrontendProject::new()?;
    let launcher = FakeLauncher::new()?;
    let (mut frontend, _hello, _events) =
        ControlledFrontend::running(&project, &launcher, ProductState::Ready)?;
    let dumps = ControlledFrontend::dumps(frontend.process.pid())?;
    let exited = frontend.process.stop()?;
    let lines = frontend.process.all_lines();
    assert!(
        ControlledFrontend::holds_none(&dumps, FakeLauncher::TOKEN),
        "{dumps:?}"
    );
    assert!(
        ControlledFrontend::holds_none(&lines, FakeLauncher::TOKEN),
        "{lines:?}"
    );
    assert!(exited.success(), "{exited}");
    drop(frontend.stdin);
    Ok(())
}

#[test]
fn the_status_answer_and_events_hold_no_secret_or_token() -> TestResult {
    let project = FrontendProject::new()?;
    let (_backend, _backend_address) = ControlledFrontend::backend(&project)?;
    let secret = project.record_secret()?;
    let launcher = FakeLauncher::new()?;
    let (mut frontend, _hello, events) =
        ControlledFrontend::running(&project, &launcher, ProductState::Serving)?;
    frontend
        .connection
        .request(ControlledFrontend::STATUS_ID, ControlledFrontend::STATUS)?;
    let response = frontend.connection.receive()?;
    frontend.connection.shutdown(ControlledFrontend::GRACE_MS)?;
    let stopping = frontend.connection.receive()?;
    let exited = ControlledFrontend::exit(&mut frontend.process)?;
    let mut messages = ControlledFrontend::event_messages(events);
    messages.push(response);
    messages.push(stopping);
    let texts = ControlledFrontend::encoded(&messages)?;
    assert!(
        ControlledFrontend::holds_none(&texts, FakeLauncher::TOKEN),
        "{texts:?}"
    );
    assert!(ControlledFrontend::holds_none(&texts, &secret), "{texts:?}");
    assert!(exited.success(), "{exited}");
    drop(frontend.stdin);
    Ok(())
}
