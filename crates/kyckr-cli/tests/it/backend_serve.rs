use std::error::Error;
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

type TestResult = Result<(), Box<dyn Error>>;

struct BackendProject {
    workspace: tempfile::TempDir,
    home: tempfile::TempDir,
}

impl BackendProject {
    const CONTROLLER_PATH: &'static str = "server/controllers/ItemsController.js";
    const CONTROLLER: &'static str = "@RequestRoute('/items')\n@Public\nexport class ItemsController {\n  /** @returns {string[]} */\n  @GetRoute\n  getItems() {\n    return ['ok']\n  }\n}\n";
    const RECORD_FILE: &'static str = "backend.json";
    const KEY_FILE: &'static str = "backend.key";
    const VALID_KEY: &'static str = "fixture_token_not_a_secret_0000000000000000";

    fn new() -> Result<Self, Box<dyn Error>> {
        let project = Self {
            workspace: tempfile::tempdir()?,
            home: tempfile::tempdir()?,
        };
        project.write(Self::CONTROLLER_PATH, Self::CONTROLLER)?;
        Ok(project)
    }

    fn write(&self, relative: &str, contents: &str) -> TestResult {
        let path = self.workspace.path().join(relative);
        let folder = path.parent().ok_or("the file has no folder")?;
        std::fs::create_dir_all(folder)?;
        std::fs::write(path, contents)?;
        Ok(())
    }

    fn root(&self) -> Result<PathBuf, Box<dyn Error>> {
        Ok(self.workspace.path().canonicalize()?)
    }

    fn key_file(&self, contents: &str) -> Result<PathBuf, Box<dyn Error>> {
        let path = self.home.path().join(Self::KEY_FILE);
        std::fs::write(&path, contents)?;
        Ok(path)
    }

    fn command(&self, arguments: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_kyckr"));
        command
            .arg("serve")
            .arg(self.workspace.path())
            .args(arguments)
            .env("HOME", self.home.path())
            .env("LOCALAPPDATA", self.home.path())
            .env_remove("XDG_RUNTIME_DIR")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        command
    }

    fn records(&self) -> Result<Vec<PathBuf>, Box<dyn Error>> {
        let mut found = Vec::new();
        let mut pending = vec![self.home.path().to_path_buf()];
        while let Some(folder) = pending.pop() {
            for entry in std::fs::read_dir(&folder)? {
                let path = entry?.path();
                Self::sort(path, &mut pending, &mut found);
            }
        }
        Ok(found)
    }

    fn sort(path: PathBuf, pending: &mut Vec<PathBuf>, found: &mut Vec<PathBuf>) {
        if path.is_dir() {
            pending.push(path);
            return;
        }
        if path
            .file_name()
            .is_some_and(|name| name == Self::RECORD_FILE)
        {
            found.push(path);
        }
    }

    fn only_record(&self) -> Result<PathBuf, Box<dyn Error>> {
        let records = self.records()?;
        assert_eq!(records.len(), 1, "{records:?}");
        Ok(records[0].clone())
    }
}

struct RunningBackend {
    child: Child,
    lines: Receiver<String>,
    seen: Vec<String>,
}

impl RunningBackend {
    const READY_SECONDS: u64 = 120;
    const STOP_SECONDS: u64 = 10;
    const REFUSAL_SECONDS: u64 = 60;
    const READY: &'static str = "ready at ";

    fn start(mut command: Command) -> Result<Self, Box<dyn Error>> {
        let mut child = command.spawn()?;
        let stderr = child.stderr.take().ok_or("kyckr has no stderr")?;
        let (sender, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                let _sent = sender.send(line);
            }
        });
        Ok(Self {
            child,
            lines,
            seen: Vec::new(),
        })
    }

    fn ready(command: Command) -> Result<(Self, String), Box<dyn Error>> {
        let mut backend = Self::start(command)?;
        let line = backend.wait_for(Self::READY, Duration::from_secs(Self::READY_SECONDS))?;
        let address = line
            .split(Self::READY)
            .nth(1)
            .and_then(|rest| rest.split(',').next())
            .ok_or("the ready line has no address")?
            .to_owned();
        Ok((backend, address))
    }

    fn wait_for(&mut self, text: &str, limit: Duration) -> Result<String, Box<dyn Error>> {
        let started = Instant::now();
        while started.elapsed() < limit {
            let line = self
                .lines
                .recv_timeout(limit.saturating_sub(started.elapsed()))?;
            self.seen.push(line.clone());
            if line.contains(text) {
                return Ok(line);
            }
        }
        Err(format!("kyckr did not print {text:?}: {:?}", self.seen).into())
    }

    fn pid(&self) -> u32 {
        self.child.id()
    }

    fn stop(mut self) -> Result<ExitStatus, Box<dyn Error>> {
        Self::terminate(self.child.id());
        Self::exited_within(&mut self.child, Duration::from_secs(Self::STOP_SECONDS))?
            .ok_or_else(|| "kyckr serve did not exit after SIGTERM".into())
    }

    fn refused(command: Command) -> Result<(ExitStatus, String), Box<dyn Error>> {
        let mut backend = Self::start(command)?;
        let exited = Self::exited_within(
            &mut backend.child,
            Duration::from_secs(Self::REFUSAL_SECONDS),
        )?;
        let status = exited.ok_or("kyckr serve did not refuse in time")?;
        let stderr: Vec<String> = backend.lines.try_iter().collect();
        Ok((status, stderr.join("\n")))
    }

    fn exited_within(
        child: &mut Child,
        limit: Duration,
    ) -> Result<Option<ExitStatus>, Box<dyn Error>> {
        let started = Instant::now();
        while started.elapsed() < limit {
            if let Some(status) = child.try_wait()? {
                return Ok(Some(status));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        Ok(None)
    }

    fn terminate(pid: u32) {
        let _sent = Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .status();
    }
}

impl Drop for RunningBackend {
    fn drop(&mut self) {
        let running = matches!(self.child.try_wait(), Ok(None));
        if running {
            Self::terminate(self.child.id());
            let _exited =
                Self::exited_within(&mut self.child, Duration::from_secs(Self::STOP_SECONDS));
        }
    }
}

fn mode_of(path: &Path) -> Result<u32, Box<dyn Error>> {
    use std::os::unix::fs::PermissionsExt as _;
    Ok(std::fs::metadata(path)?.permissions().mode() & 0o777)
}

fn set_mode(path: &Path, mode: u32) -> TestResult {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))?;
    Ok(())
}

#[test]
fn kyckr_serve_writes_a_private_record_and_removes_it_when_stopped() -> TestResult {
    let project = BackendProject::new()?;
    let (backend, address) = RunningBackend::ready(project.command(&[]))?;
    let record_path = project.only_record()?;
    let folder = record_path.parent().ok_or("the record has no folder")?;
    let record: serde_json::Value = serde_json::from_slice(&std::fs::read(&record_path)?)?;
    assert_eq!(mode_of(&record_path)?, 0o600);
    assert_eq!(mode_of(folder)?, 0o700);
    assert!(address.starts_with("127.0.0.1:"), "{address}");
    assert_eq!(record["product"], "kyckr");
    assert_eq!(record["address"], address.as_str());
    assert_eq!(record["pid"], backend.pid());
    let status = backend.stop()?;
    assert!(status.success(), "{status}");
    assert!(!record_path.exists(), "the record was left behind");
    Ok(())
}

#[test]
fn a_second_kyckr_serve_for_the_same_project_is_refused() -> TestResult {
    let project = BackendProject::new()?;
    let (first, _address) = RunningBackend::ready(project.command(&[]))?;
    let (status, stderr) = RunningBackend::refused(project.command(&[]))?;
    let expected = format!(
        "a kyckr backend already runs for {} (pid {})",
        project.root()?.display(),
        first.pid()
    );
    assert_eq!(status.code(), Some(1), "{stderr}");
    assert!(stderr.contains(&expected), "{stderr}");
    assert_eq!(project.records()?.len(), 1);
    let stopped = first.stop()?;
    assert!(stopped.success(), "{stopped}");
    Ok(())
}

#[test]
fn a_key_file_that_others_can_read_is_refused() -> TestResult {
    let project = BackendProject::new()?;
    let key = project.key_file(BackendProject::VALID_KEY)?;
    set_mode(&key, 0o644)?;
    let key_text = key.to_string_lossy().into_owned();
    let (status, stderr) =
        RunningBackend::refused(project.command(&["--key-file", key_text.as_str()]))?;
    assert_eq!(status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("was refused"), "{stderr}");
    assert!(stderr.contains("only its owner may read it"), "{stderr}");
    assert!(project.records()?.is_empty());
    Ok(())
}

#[test]
fn a_key_file_without_one_secret_is_refused() -> TestResult {
    let project = BackendProject::new()?;
    let key = project.key_file("not a secret\n")?;
    set_mode(&key, 0o600)?;
    let key_text = key.to_string_lossy().into_owned();
    let (status, stderr) =
        RunningBackend::refused(project.command(&["--key-file", key_text.as_str()]))?;
    assert_eq!(status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("must hold one secret"), "{stderr}");
    assert!(project.records()?.is_empty());
    Ok(())
}

#[test]
fn a_backend_with_a_key_file_writes_no_rendezvous_record() -> TestResult {
    let project = BackendProject::new()?;
    let key = project.key_file(BackendProject::VALID_KEY)?;
    set_mode(&key, 0o600)?;
    let key_text = key.to_string_lossy().into_owned();
    let (backend, address) =
        RunningBackend::ready(project.command(&["--key-file", key_text.as_str()]))?;
    assert!(address.starts_with("127.0.0.1:"), "{address}");
    assert!(project.records()?.is_empty());
    let status = backend.stop()?;
    assert!(status.success(), "{status}");
    Ok(())
}
