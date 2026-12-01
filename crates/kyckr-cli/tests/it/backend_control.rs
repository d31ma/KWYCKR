use crate::backend_support::{BackendProject, RunningBackend, TestResult};
use crate::fake_launcher::{FakeLauncher, LauncherConnection};
use std::error::Error;
use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::process::{ChildStdin, Stdio};
use std::time::Duration;
use tachyon_contracts::{LauncherErrorCode, LauncherMessage, ProductName, ProductState};

pub(crate) struct ControlledBackend {
    pub(crate) backend: RunningBackend,
    pub(crate) stdin: ChildStdin,
    pub(crate) connection: LauncherConnection,
}

impl ControlledBackend {
    pub(crate) const GONE_SECONDS: u64 = 30;

    pub(crate) fn start(
        project: &BackendProject,
        launcher: &FakeLauncher,
        stdout: Stdio,
    ) -> Result<Self, Box<dyn Error>> {
        let address = launcher.address()?;
        let mut command = project.command(&["--control", address.as_str()]);
        command.stdin(Stdio::piped()).stdout(stdout);
        let mut backend = RunningBackend::start(command)?;
        let mut stdin = backend.stdin()?;
        writeln!(stdin, "{}", FakeLauncher::TOKEN)?;
        let connection = launcher.accept()?;
        Ok(Self {
            backend,
            stdin,
            connection,
        })
    }

    pub(crate) fn linked(
        project: &BackendProject,
        stdout: Stdio,
    ) -> Result<(Self, FakeLauncher, String), Box<dyn Error>> {
        let launcher = FakeLauncher::new()?;
        let mut controlled = Self::start(project, &launcher, stdout)?;
        let _hello = controlled.connection.receive()?;
        controlled.connection.ready()?;
        let _starting = controlled.connection.receive_event()?;
        let ready = controlled.connection.receive_event()?;
        let address = ready.address.ok_or("the ready event has no address")?;
        Ok((controlled, launcher, address))
    }

    pub(crate) fn secret(project: &BackendProject) -> Result<String, Box<dyn Error>> {
        let record: serde_json::Value =
            serde_json::from_slice(&std::fs::read(project.only_record()?)?)?;
        Ok(record["secret"]
            .as_str()
            .ok_or("the record has no secret")?
            .to_owned())
    }

    pub(crate) fn get_status(
        address: &str,
        secret: Option<&str>,
    ) -> Result<(u16, String), Box<dyn Error>> {
        Self::get(address, "/.yckr/status", secret)
    }

    pub(crate) fn get(
        address: &str,
        path: &str,
        secret: Option<&str>,
    ) -> Result<(u16, String), Box<dyn Error>> {
        let header = secret.map_or_else(String::new, |value| {
            format!("x-tachyon-backend-secret: {value}\r\n")
        });
        let mut stream = TcpStream::connect(address)?;
        stream.set_read_timeout(Some(Duration::from_secs(10)))?;
        write!(
            stream,
            "GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\n{header}Connection: close\r\n\r\n"
        )?;
        let mut answer = String::new();
        stream.read_to_string(&mut answer)?;
        let code = answer
            .split_whitespace()
            .nth(1)
            .ok_or("no status line")?
            .parse()?;
        let body = answer
            .split("\r\n\r\n")
            .nth(1)
            .unwrap_or_default()
            .to_owned();
        Ok((code, body))
    }
}

#[test]
fn the_control_socket_says_hello_reports_ready_and_obeys_status_and_shutdown() -> TestResult {
    let project = BackendProject::new()?;
    let launcher = FakeLauncher::new()?;
    let mut controlled = ControlledBackend::start(&project, &launcher, Stdio::null())?;
    let LauncherMessage::Hello(hello) = controlled.connection.receive()? else {
        return Err("the first message is not hello".into());
    };
    assert_eq!(hello.product.name, ProductName::Kyckr);
    assert_eq!(hello.token, FakeLauncher::TOKEN);
    assert_eq!(hello.pid, controlled.backend.pid());
    assert_eq!(hello.supported_versions, vec![1]);
    controlled.connection.ready()?;
    let starting = controlled.connection.receive_event()?;
    let ready = controlled.connection.receive_event()?;
    let address = ready
        .address
        .clone()
        .ok_or("the ready event has no address")?;
    assert_eq!(starting.state, ProductState::Starting);
    assert_eq!(ready.state, ProductState::Ready);
    assert!(address.starts_with("127.0.0.1:"), "{address}");
    controlled.connection.request("status_0001", "status")?;
    let LauncherMessage::Response(response) = controlled.connection.receive()? else {
        return Err("status got no response".into());
    };
    assert_eq!(response.request_id, "status_0001");
    assert_eq!(response.output.product, ProductName::Kyckr);
    assert_eq!(response.output.state, ProductState::Ready);
    assert_eq!(response.output.address.as_deref(), Some(address.as_str()));
    assert_eq!(response.output.linked, None);
    controlled.connection.request("restart_0002", "restart")?;
    let LauncherMessage::Error(error) = controlled.connection.receive()? else {
        return Err("an unknown operation got no error".into());
    };
    assert_eq!(error.code, LauncherErrorCode::UnknownOperation);
    assert_eq!(error.request_id.as_deref(), Some("restart_0002"));
    controlled.connection.shutdown(2_000)?;
    let stopping = controlled.connection.receive_event()?;
    assert_eq!(stopping.state, ProductState::Stopping);
    let exited = controlled
        .backend
        .exited()?
        .ok_or("kyckr did not stop after shutdown")?;
    assert_eq!(exited.code(), Some(0));
    assert!(project.records()?.is_empty(), "the record was left behind");
    drop(controlled.stdin);
    Ok(())
}

#[test]
fn the_status_route_answers_401_without_the_secret_and_200_with_it() -> TestResult {
    let project = BackendProject::new()?;
    let (mut controlled, _launcher, address) = ControlledBackend::linked(&project, Stdio::null())?;
    let secret = ControlledBackend::secret(&project)?;
    let (missing, _body) = ControlledBackend::get_status(&address, None)?;
    let (wrong, _body) = ControlledBackend::get_status(&address, Some(FakeLauncher::TOKEN))?;
    let (allowed, body) = ControlledBackend::get_status(&address, Some(&secret))?;
    let status: serde_json::Value = serde_json::from_str(&body)?;
    assert_eq!(missing, 401);
    assert_eq!(wrong, 401);
    assert_eq!(allowed, 200, "{body}");
    assert_eq!(status["product"], "kyckr");
    assert_eq!(status["state"], "serving");
    assert!(status.get("commit").is_none(), "{body}");
    let linked = controlled.connection.receive_event()?;
    assert_eq!(linked.state, ProductState::Serving);
    assert_eq!(linked.detail.as_deref(), Some("frontend linked"));
    controlled
        .backend
        .wait_for("yckr: frontend linked", Duration::from_secs(10))?;
    drop(controlled.stdin);
    let exited = controlled
        .backend
        .exited()?
        .ok_or("kyckr did not stop at the end of stdin")?;
    assert_eq!(exited.code(), Some(0));
    assert!(project.records()?.is_empty(), "the record was left behind");
    Ok(())
}

#[test]
fn a_frontend_that_stops_polling_is_reported_gone_after_three_missed_polls() -> TestResult {
    let project = BackendProject::new()?;
    let (mut controlled, _launcher, address) = ControlledBackend::linked(&project, Stdio::null())?;
    let secret = ControlledBackend::secret(&project)?;
    let (allowed, _body) = ControlledBackend::get_status(&address, Some(&secret))?;
    let linked = controlled.connection.receive_event()?;
    let gone = controlled.connection.receive_event()?;
    assert_eq!(allowed, 200);
    assert_eq!(linked.detail.as_deref(), Some("frontend linked"));
    assert_eq!(gone.state, ProductState::Ready);
    assert_eq!(gone.detail.as_deref(), Some("frontend gone"));
    controlled.backend.wait_for(
        "yckr: frontend gone",
        Duration::from_secs(ControlledBackend::GONE_SECONDS),
    )?;
    drop(controlled.stdin);
    let exited = controlled
        .backend
        .exited()?
        .ok_or("kyckr did not stop at the end of stdin")?;
    assert_eq!(exited.code(), Some(0));
    Ok(())
}

#[test]
fn a_closed_control_connection_stops_kyckr() -> TestResult {
    let project = BackendProject::new()?;
    let (mut controlled, _launcher, _address) = ControlledBackend::linked(&project, Stdio::null())?;
    controlled.connection.close();
    let exited = controlled
        .backend
        .exited()?
        .ok_or("kyckr did not stop when the connection closed")?;
    assert_eq!(exited.code(), Some(0));
    assert!(project.records()?.is_empty(), "the record was left behind");
    drop(controlled.stdin);
    Ok(())
}

#[test]
fn a_launcher_that_refuses_the_token_stops_kyckr_with_exit_one() -> TestResult {
    let project = BackendProject::new()?;
    let launcher = FakeLauncher::new()?;
    let mut controlled = ControlledBackend::start(&project, &launcher, Stdio::null())?;
    let _hello = controlled.connection.receive()?;
    controlled.connection.send(&LauncherMessage::Error(
        tachyon_contracts::LauncherError::new(
            1,
            None,
            LauncherErrorCode::BadToken,
            "the control token does not match",
        ),
    ))?;
    controlled.backend.wait_for(
        "The control connection to the launcher failed",
        Duration::from_secs(30),
    )?;
    let exited = controlled
        .backend
        .exited()?
        .ok_or("kyckr did not stop after bad_token")?;
    assert_eq!(exited.code(), Some(1));
    assert!(project.records()?.is_empty());
    drop(controlled.stdin);
    Ok(())
}

#[test]
fn kyckr_serve_listens_on_the_port_it_is_given() -> TestResult {
    let project = BackendProject::new()?;
    let port = std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port();
    let port_text = port.to_string();
    let (backend, address) =
        RunningBackend::ready(project.command(&["--port", port_text.as_str()]))?;
    assert_eq!(address, format!("127.0.0.1:{port}"));
    let status = backend.stop()?;
    assert!(status.success(), "{status}");
    Ok(())
}

#[test]
fn kyckr_serve_refuses_a_non_loopback_control_address_before_stdin_is_read() -> TestResult {
    let project = BackendProject::new()?;
    let mut command = project.command(&["--control", "192.0.2.1:9"]);
    command.stdin(Stdio::piped());
    let mut backend = RunningBackend::start(command)?;
    let stdin = backend.stdin()?;
    let exited = backend
        .exited()?
        .ok_or("kyckr did not exit for a non-loopback control address")?;
    let refusal = backend.wait_for(
        "needs a loopback address",
        Duration::from_secs(RunningBackend::REFUSAL_SECONDS),
    );
    assert_eq!(exited.code(), Some(1), "{refusal:?}");
    assert!(refusal.is_ok(), "{refusal:?}");
    assert!(project.records()?.is_empty());
    drop(stdin);
    Ok(())
}
