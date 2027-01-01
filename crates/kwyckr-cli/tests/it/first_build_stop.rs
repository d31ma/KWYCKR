use crate::frontend_support::{FrontendProject, RunningProcess, TestResult};
use std::error::Error;
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

type ProcessRow = (u32, u32, String);

struct FirstBuildStop {
    project: FrontendProject,
    tools: tempfile::TempDir,
}

struct StoppedRun {
    status: ExitStatus,
    lines: String,
    tool: u32,
}

impl FirstBuildStop {
    const SERVICE_FILE: &'static str = "client/services/SlowService.ts";
    const SERVICE: &'static str = "@Service\nexport default class SlowService {\n  @OnStart\n  initialize(): void {\n    console.log('started')\n  }\n}\n";
    const LATE_TOOL: &'static str = "tsc";
    const PATH: &'static str = "PATH";
    const PREVIEW: &'static str = "preview";
    const WATCH: &'static str = "--watch";
    const LATE_COMPILER: &'static str = "#!/bin/sh\nsleep 2\ncase \"$1\" in --version) echo 'Version 7.0.2'; exit 0;; esac\nprintf 'export default class SlowService {\\n  initialize() {\\n    console.log(\"started\")\\n  }\\n}\\n' > \"$3/SlowService.js\"\n";
    const TOOL_MODE: u32 = 0o755;
    const PROBE_WAIT: Duration = Duration::from_mins(1);
    const GONE_WAIT: Duration = Duration::from_secs(1);
    const LATER: Duration = Duration::from_secs(5);
    const LATE_PROGRAM: &'static str = "trap '(sleep 2; echo last line) & exit 0' TERM\necho started\nwhile :; do sleep 0.1; done\n";
    const STARTED: &'static str = "started";
    const LAST_LINE: &'static str = "last line";
    const SHUTDOWN_EVENT: &'static str = "\"event\":\"runtime.shutdown_requested\"";

    fn create() -> Result<Self, Box<dyn Error>> {
        let project = FrontendProject::new()?;
        project.write(Self::SERVICE_FILE, Self::SERVICE)?;
        let tools = tempfile::tempdir()?;
        let tool = tools.path().join(Self::LATE_TOOL);
        std::fs::write(&tool, Self::LATE_COMPILER)?;
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(Self::TOOL_MODE))?;
        Ok(Self { project, tools })
    }

    fn late_program() -> Command {
        let mut command = Command::new("sh");
        command
            .args(["-c", Self::LATE_PROGRAM])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    fn path_value(&self) -> Result<std::ffi::OsString, Box<dyn Error>> {
        let inherited = std::env::var_os(Self::PATH).unwrap_or_default();
        let mut folders: Vec<PathBuf> = vec![self.tools.path().to_path_buf()];
        folders.extend(std::env::split_paths(&inherited));
        Ok(std::env::join_paths(folders)?)
    }

    fn tools_text(&self) -> String {
        self.tools.path().display().to_string()
    }

    fn root_text(&self) -> Result<String, Box<dyn Error>> {
        Ok(self.project.root()?.display().to_string())
    }

    fn stop_during_startup(
        &self,
        subcommand: &str,
        arguments: &[&str],
    ) -> Result<StoppedRun, Box<dyn Error>> {
        let mut command = self.project.kwyckr(subcommand, arguments)?;
        command.env(Self::PATH, self.path_value()?);
        let mut process = RunningProcess::start(command)?;
        let found = Self::child_running(process.pid(), &self.tools_text());
        Self::send_term(process.pid())?;
        Self::ended(&mut process, found?)
    }

    fn ended(process: &mut RunningProcess, tool: u32) -> Result<StoppedRun, Box<dyn Error>> {
        let (status, lines) = process.finish()?;
        Ok(StoppedRun {
            status,
            lines: lines.join("\n"),
            tool,
        })
    }

    fn table() -> Result<Vec<ProcessRow>, Box<dyn Error>> {
        let listing = Command::new("ps")
            .args(["-A", "-ww", "-o", "pid=,ppid=,command="])
            .output()?;
        Ok(String::from_utf8_lossy(&listing.stdout)
            .lines()
            .filter_map(Self::row)
            .collect())
    }

    fn row(line: &str) -> Option<ProcessRow> {
        let mut fields = line.split_whitespace();
        let process = fields.next()?.parse().ok()?;
        let owner = fields.next()?.parse().ok()?;
        Some((process, owner, fields.collect::<Vec<_>>().join(" ")))
    }

    fn children_running(parent: u32, text: &str) -> Result<Vec<u32>, Box<dyn Error>> {
        Ok(Self::table()?
            .into_iter()
            .filter(|(_, owner, command)| *owner == parent && command.contains(text))
            .map(|(process, _, _)| process)
            .collect())
    }

    fn child_running(parent: u32, text: &str) -> Result<u32, Box<dyn Error>> {
        let deadline = Instant::now() + Self::PROBE_WAIT;
        let mut found = Self::children_running(parent, text)?;
        while found.is_empty() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
            found = Self::children_running(parent, text)?;
        }
        Ok(found.first().copied().ok_or("no late tool process")?)
    }

    fn running_with(text: &str) -> Result<Vec<String>, Box<dyn Error>> {
        Ok(Self::table()?
            .into_iter()
            .filter(|(_, _, command)| command.contains(text))
            .map(|(_, _, command)| command)
            .collect())
    }

    fn alive(pid: u32) -> Result<bool, Box<dyn Error>> {
        Ok(Self::table()?.iter().any(|(process, _, _)| *process == pid))
    }

    fn gone_within(pid: u32, limit: Duration) -> Result<bool, Box<dyn Error>> {
        let deadline = Instant::now() + limit;
        while Self::alive(pid)? && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(100));
        }
        Ok(!Self::alive(pid)?)
    }

    fn send_term(pid: u32) -> TestResult {
        let sent = Command::new("/bin/kill")
            .args(["-TERM", &pid.to_string()])
            .status()?;
        assert!(sent.success(), "kill -TERM {pid}");
        Ok(())
    }

    fn command_field(command: &str) -> String {
        format!("\"command\":\"{command}\"")
    }

    fn assert_ended_after_the_build(&self, ended: &StoppedRun, command: &str) -> TestResult {
        assert!(ended.status.success(), "{:?} {}", ended.status, ended.lines);
        assert!(
            ended.lines.contains(Self::SHUTDOWN_EVENT),
            "{}",
            ended.lines
        );
        assert!(
            ended.lines.contains(&Self::command_field(command)),
            "{}",
            ended.lines
        );
        assert!(Self::gone_within(ended.tool, Self::GONE_WAIT)?);
        std::thread::sleep(Self::LATER);
        assert!(!Self::alive(ended.tool)?, "left 5 s later");
        assert_eq!(
            Self::running_with(&self.root_text()?)?,
            Vec::<String>::new()
        );
        Ok(())
    }
}

#[test]
fn a_stop_during_the_first_bundle_watch_build_ends_it_after_the_build() -> TestResult {
    let stop = FirstBuildStop::create()?;
    let ended = stop.stop_during_startup("bundle", &[FirstBuildStop::WATCH])?;
    stop.assert_ended_after_the_build(&ended, "bundle.watch")
}

#[test]
fn a_stop_during_the_first_static_preview_build_ends_it_after_the_build() -> TestResult {
    let stop = FirstBuildStop::create()?;
    let ended = stop.stop_during_startup(
        FirstBuildStop::PREVIEW,
        &[
            "--static",
            FirstBuildStop::WATCH,
            "--host",
            "127.0.0.1",
            "--port",
            "0",
        ],
    )?;
    stop.assert_ended_after_the_build(&ended, FirstBuildStop::PREVIEW)
}

#[test]
fn the_last_lines_of_a_stopped_program_are_read_until_its_output_closes() -> TestResult {
    let mut process = RunningProcess::start(FirstBuildStop::late_program())?;
    process.ready(FirstBuildStop::STARTED)?;
    let tool = process.pid();
    FirstBuildStop::send_term(tool)?;
    let ended = FirstBuildStop::ended(&mut process, tool)?;
    assert!(ended.status.success(), "{:?}", ended.status);
    assert!(
        ended.lines.contains(FirstBuildStop::LAST_LINE),
        "{}",
        ended.lines
    );
    Ok(())
}
