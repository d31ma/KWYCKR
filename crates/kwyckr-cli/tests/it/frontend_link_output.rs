use crate::fake_launcher::{FakeLauncher, LauncherConnection};
use crate::frontend_support::{FrontendProject, RunningProcess, TestResult};
use std::error::Error;
use std::process::{Command, ExitStatus, Stdio};
use std::time::Duration;
use tachyon_contracts::{LauncherLine, LauncherMessage, ProductName, ProductState};

type Stopped = (ExitStatus, Vec<String>, Vec<String>);

struct LinkedOutput {
    process: RunningProcess,
    connection: LauncherConnection,
}

impl LinkedOutput {
    const VIEW: &'static str = "client/components/test/view1/tac.html";
    const VIEW_MARKUP: &'static str = "<main>Ready {typed.count} {plain.count}</main>";
    const TYPED_SERVICE: &'static str = "client/services/TypedService.ts";
    const PLAIN_SERVICE: &'static str = "client/services/PlainService.js";
    const TYPED_FIRST: &'static str =
        "@Service()\nexport default class TypedService {\n  count: number = 1\n}\n";
    const TYPED_SECOND: &'static str =
        "@Service()\nexport default class TypedService {\n  count: number = 2\n}\n";
    const PLAIN_FIRST: &'static str = "@Service()\nexport default class PlainService {\n  /** @type {number} */\n  count = 1\n}\n";
    const PLAIN_SECOND: &'static str = "@Service()\nexport default class PlainService {\n  /** @type {number} */\n  count = 2\n}\n";
    const SERVER_READY: &'static str = "Tachyon server ready";
    const PREVIEW_READY: &'static str = "Tachyon preview ready";
    const BUILD_TOOK: &'static str = "Build took";
    const REBUILT: &'static str = "Rebuilt";
    const STATUS_ID: &'static str = "status-during-rebuild";
    const STATUS: &'static str = "status";
    const TYPESCRIPT: &'static str = "tsc";
    const CONTINUOUS_INTEGRATION: &'static str = "CI";
    const GRACE_MS: u32 = 2_000;
    const EXIT_SECONDS: u64 = 60;
    const REBUILD_SECONDS: u64 = 120;
    const MESSAGE_LIMIT: usize = 40;

    fn typescript_project() -> Result<Option<FrontendProject>, Box<dyn Error>> {
        if !Self::typescript_required() {
            return Ok(None);
        }
        let project = FrontendProject::new()?;
        project.write(Self::VIEW, Self::VIEW_MARKUP)?;
        project.write(Self::TYPED_SERVICE, Self::TYPED_FIRST)?;
        project.write(Self::PLAIN_SERVICE, Self::PLAIN_FIRST)?;
        Ok(Some(project))
    }

    fn typescript_required() -> bool {
        let ready = Command::new(Self::TYPESCRIPT)
            .arg("--version")
            .stdin(Stdio::null())
            .output()
            .is_ok_and(|output| output.status.success());
        let in_ci = std::env::var_os(Self::CONTINUOUS_INTEGRATION).is_some();
        assert!(
            ready || !in_ci,
            "CI is set, so the TypeScript compiler (tsc) must be on PATH and this test must run"
        );
        ready
    }

    fn edit_both(project: &FrontendProject) -> TestResult {
        project.write(Self::TYPED_SERVICE, Self::TYPED_SECOND)?;
        project.write(Self::PLAIN_SERVICE, Self::PLAIN_SECOND)
    }

    fn ready(project: &FrontendProject, subcommand: &str) -> Result<Self, Box<dyn Error>> {
        let mut command = project.kwyckr(
            subcommand,
            &["--port", "0", "--control", FakeLauncher::PIPES],
        )?;
        command.stdin(Stdio::piped());
        let (process, stdin, stdout) = RunningProcess::start_linked(command)?;
        let mut linked = Self {
            process,
            connection: FakeLauncher::attach(stdin, stdout)?,
        };
        let _hello = linked.connection.receive()?;
        linked.connection.ready()?;
        linked.until_ready()?;
        Ok(linked)
    }

    fn until_ready(&mut self) -> TestResult {
        for _ in 0..Self::MESSAGE_LIMIT {
            if self.connection.receive_event()?.state == ProductState::Ready {
                return Ok(());
            }
        }
        Err("kwyckr never reported ready".into())
    }

    fn rebuilt(&mut self) -> TestResult {
        let limit = Duration::from_secs(Self::REBUILD_SECONDS);
        let Err(failure) = self.process.wait_for(Self::REBUILT, limit) else {
            return Ok(());
        };
        let stdout = self.connection.all_lines();
        Err(format!("{failure}; standard output held: {stdout:?}").into())
    }

    fn response_to(&mut self, id: &str) -> Result<LauncherMessage, Box<dyn Error>> {
        for _ in 0..Self::MESSAGE_LIMIT {
            let message = self.connection.receive()?;
            if matches!(&message, LauncherMessage::Response(response) if response.request_id == id)
            {
                return Ok(message);
            }
        }
        Err(format!("no response to {id}").into())
    }

    fn stop(mut self) -> Result<Stopped, Box<dyn Error>> {
        self.connection.shutdown(Self::GRACE_MS)?;
        let exited = self
            .process
            .exit_within(Duration::from_secs(Self::EXIT_SECONDS))?
            .ok_or("kwyckr did not exit after shutdown")?;
        while self.connection.receive().is_ok() {}
        let stdout = self.connection.all_lines();
        let stderr = self.process.all_lines();
        Ok((exited, stdout, stderr))
    }

    fn not_protocol(lines: &[String]) -> Vec<String> {
        lines
            .iter()
            .filter(|line| LauncherLine::decode(line).is_err())
            .cloned()
            .collect()
    }

    fn starts_with_hello(lines: &[String]) -> bool {
        lines
            .first()
            .and_then(|line| LauncherLine::decode(line).ok())
            .is_some_and(|message| matches!(message, LauncherMessage::Hello(_)))
    }

    fn holds(lines: &[String], text: &str) -> bool {
        lines.iter().any(|line| line.contains(text))
    }
}

#[test]
fn a_hot_rebuild_under_the_link_writes_only_protocol_lines_to_stdout() -> TestResult {
    let Some(project) = LinkedOutput::typescript_project()? else {
        return Ok(());
    };
    let mut linked = LinkedOutput::ready(&project, "serve")?;
    LinkedOutput::edit_both(&project)?;
    linked.rebuilt()?;
    let (exited, stdout, stderr) = linked.stop()?;
    assert!(exited.success(), "{exited}");
    assert!(LinkedOutput::starts_with_hello(&stdout), "{stdout:?}");
    assert!(
        LinkedOutput::not_protocol(&stdout).is_empty(),
        "{:?}",
        LinkedOutput::not_protocol(&stdout)
    );
    assert!(
        LinkedOutput::holds(&stderr, LinkedOutput::SERVER_READY),
        "{stderr:?}"
    );
    assert!(
        LinkedOutput::holds(&stderr, LinkedOutput::BUILD_TOOK),
        "{stderr:?}"
    );
    assert!(
        LinkedOutput::holds(&stderr, LinkedOutput::REBUILT),
        "{stderr:?}"
    );
    Ok(())
}

#[test]
fn a_status_request_during_a_hot_rebuild_gets_its_response() -> TestResult {
    let Some(project) = LinkedOutput::typescript_project()? else {
        return Ok(());
    };
    let mut linked = LinkedOutput::ready(&project, "serve")?;
    LinkedOutput::edit_both(&project)?;
    linked
        .connection
        .request(LinkedOutput::STATUS_ID, LinkedOutput::STATUS)?;
    let response = linked.response_to(LinkedOutput::STATUS_ID)?;
    linked.rebuilt()?;
    let (exited, stdout, _stderr) = linked.stop()?;
    let LauncherMessage::Response(response) = response else {
        return Err("the status request got no response".into());
    };
    assert_eq!(response.output.product, ProductName::Kwyckr);
    assert!(exited.success(), "{exited}");
    assert!(
        LinkedOutput::not_protocol(&stdout).is_empty(),
        "{:?}",
        LinkedOutput::not_protocol(&stdout)
    );
    Ok(())
}

#[test]
fn kwyckr_preview_under_the_link_writes_only_protocol_lines_to_stdout() -> TestResult {
    let project = FrontendProject::new()?;
    let linked = LinkedOutput::ready(&project, "preview")?;
    let (exited, stdout, stderr) = linked.stop()?;
    assert!(exited.success(), "{exited}");
    assert!(LinkedOutput::starts_with_hello(&stdout), "{stdout:?}");
    assert!(
        LinkedOutput::not_protocol(&stdout).is_empty(),
        "{:?}",
        LinkedOutput::not_protocol(&stdout)
    );
    assert!(
        LinkedOutput::holds(&stderr, LinkedOutput::PREVIEW_READY),
        "{stderr:?}"
    );
    Ok(())
}
