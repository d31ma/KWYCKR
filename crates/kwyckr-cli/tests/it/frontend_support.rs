use std::error::Error;
use std::io::{BufRead as _, BufReader, Read, Write as _};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use super::fake_backend::FakeBackend;
use super::outside_engine::OutsideEngine;
use super::process_guard::ProcessGuard;

pub(crate) type TestResult = Result<(), Box<dyn Error>>;

pub(crate) struct FrontendProject {
    workspace: tempfile::TempDir,
    home: tempfile::TempDir,
}

impl FrontendProject {
    pub(crate) const CONTROLLER: &'static str = "@RequestRoute('/items')\n@Public\nexport class ItemsController {\n  /** @returns {string[]} */\n  @GetRoute\n  getItems() {\n    return ['ok']\n  }\n}\n";
    pub(crate) const VALID_KEY: &'static str = "fixture_token_not_a_secret_0000000000000000";
    pub(crate) const RECORD_FILE: &'static str = "backend.json";
    const KEY_FILE: &'static str = "backend.key";
    const PROGRAM: &'static str = env!("CARGO_BIN_EXE_kwyckr");
    #[cfg(target_os = "macos")]
    const CACHE_BASE: &'static str = "Library/Caches";
    #[cfg(not(target_os = "macos"))]
    const CACHE_BASE: &'static str = ".cache";
    const CACHE_BASE_MODE: u32 = 0o700;
    const HIDDEN_VARIABLES: [&'static str; 2] = ["XDG_RUNTIME_DIR", "NODE_ENV"];

    pub(crate) fn new() -> Result<Self, Box<dyn Error>> {
        let project = Self {
            workspace: tempfile::tempdir()?,
            home: Self::home()?,
        };
        project.write("client/pages/view.html", "<test-view1 />")?;
        project.write(
            "client/components/test/view1/view.html",
            "<main>Ready</main>",
        )?;
        project.write("server/controllers/ItemsController.js", Self::CONTROLLER)?;
        Ok(project)
    }

    fn home() -> Result<tempfile::TempDir, Box<dyn Error>> {
        use std::os::unix::fs::DirBuilderExt as _;
        let home = tempfile::tempdir()?;
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(Self::CACHE_BASE_MODE)
            .create(home.path().join(Self::CACHE_BASE))?;
        Ok(home)
    }

    pub(crate) fn write(&self, relative: &str, contents: &str) -> TestResult {
        let path = self.workspace.path().join(relative);
        let folder = path.parent().ok_or("the file has no folder")?;
        std::fs::create_dir_all(folder)?;
        std::fs::write(path, contents)?;
        Ok(())
    }

    pub(crate) fn root(&self) -> Result<PathBuf, Box<dyn Error>> {
        Ok(self.workspace.path().canonicalize()?)
    }

    pub(crate) fn key_file(&self, contents: &str, mode: u32) -> Result<PathBuf, Box<dyn Error>> {
        use std::os::unix::fs::PermissionsExt as _;
        let path = self.home.path().join(Self::KEY_FILE);
        std::fs::write(&path, contents)?;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode))?;
        Ok(path)
    }

    pub(crate) fn kyckr(&self, arguments: &[&str]) -> Result<Command, Box<dyn Error>> {
        let mut command = FakeBackend::command(&self.root()?, arguments)?;
        self.isolate(&mut command);
        Ok(command)
    }

    pub(crate) fn real_kyckr(
        &self,
        engine: &Path,
        arguments: &[&str],
    ) -> Result<Command, Box<dyn Error>> {
        let mut command = Command::new(engine);
        command.arg("serve").arg(self.root()?).args(arguments);
        self.isolate(&mut command);
        Ok(command)
    }

    pub(crate) fn real_engine(test: &str) -> Result<Option<PathBuf>, Box<dyn Error>> {
        OutsideEngine::required_or_skipped("kyckr", test)
    }

    pub(crate) fn kwyckr(
        &self,
        subcommand: &str,
        arguments: &[&str],
    ) -> Result<Command, Box<dyn Error>> {
        Self::load_program()?;
        let mut command = Command::new(Self::PROGRAM);
        command.arg(subcommand).arg(self.root()?).args(arguments);
        self.isolate(&mut command);
        Ok(command)
    }

    fn load_program() -> std::io::Result<Vec<u8>> {
        std::fs::read(Self::PROGRAM)
    }

    pub(crate) fn record_secret(&self) -> Result<String, Box<dyn Error>> {
        let record = Self::find_record(self.home.path())?;
        let value: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(record)?)?;
        Ok(value["secret"]
            .as_str()
            .ok_or("the record has no secret")?
            .to_owned())
    }

    pub(crate) fn record_path(&self) -> Result<PathBuf, Box<dyn Error>> {
        Self::find_record(self.home.path())
    }

    fn find_record(home: &Path) -> Result<PathBuf, Box<dyn Error>> {
        let mut pending = vec![home.to_path_buf()];
        while let Some(folder) = pending.pop() {
            for entry in std::fs::read_dir(&folder)? {
                let path = entry?.path();
                if path.is_dir() {
                    pending.push(path);
                } else if path
                    .file_name()
                    .is_some_and(|name| name == Self::RECORD_FILE)
                {
                    return Ok(path);
                }
            }
        }
        Err("no backend record was written".into())
    }

    fn isolate(&self, command: &mut Command) {
        command
            .env("HOME", self.home.path())
            .env("LOCALAPPDATA", self.home.path())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for name in Self::HIDDEN_VARIABLES {
            command.env_remove(name);
        }
    }
}

pub(crate) struct RunningProcess {
    child: Child,
    lines: Receiver<String>,
    seen: Vec<String>,
    _guard: ProcessGuard,
}

impl RunningProcess {
    pub(crate) const READY_SECONDS: u64 = 180;
    const STOP_SECONDS: u64 = 20;
    const END_SECONDS: u64 = 240;
    const LAST_LINES: Duration = Duration::from_mins(1);

    pub(crate) fn start(mut command: Command) -> Result<Self, Box<dyn Error>> {
        let mut child = command.spawn()?;
        let (sender, lines) = mpsc::channel();
        Self::forward(child.stdout.take().ok_or("no stdout")?, sender.clone());
        Self::forward(child.stderr.take().ok_or("no stderr")?, sender);
        let guard = ProcessGuard::watch(child.id())?;
        Ok(Self {
            child,
            lines,
            seen: Vec::new(),
            _guard: guard,
        })
    }

    pub(crate) fn start_linked(
        mut command: Command,
    ) -> Result<(Self, std::process::ChildStdin, std::process::ChildStdout), Box<dyn Error>> {
        let mut child = command.spawn()?;
        let (sender, lines) = mpsc::channel();
        let stdin = child.stdin.take().ok_or("no stdin")?;
        let stdout = child.stdout.take().ok_or("no stdout")?;
        Self::forward(child.stderr.take().ok_or("no stderr")?, sender);
        let guard = ProcessGuard::watch(child.id())?;
        let process = Self {
            child,
            lines,
            seen: Vec::new(),
            _guard: guard,
        };
        Ok((process, stdin, stdout))
    }

    fn forward(stream: impl Read + Send + 'static, sender: Sender<String>) {
        std::thread::spawn(move || {
            for line in BufReader::new(stream).lines().map_while(Result::ok) {
                let _sent = sender.send(line);
            }
        });
    }

    pub(crate) fn wait_for(
        &mut self,
        text: &str,
        limit: Duration,
    ) -> Result<String, Box<dyn Error>> {
        let started = Instant::now();
        while started.elapsed() < limit {
            let Ok(line) = self
                .lines
                .recv_timeout(limit.saturating_sub(started.elapsed()))
            else {
                break;
            };
            self.seen.push(line.clone());
            if line.contains(text) {
                return Ok(line);
            }
        }
        Err(format!("the process did not print {text:?}: {:?}", self.seen).into())
    }

    pub(crate) fn ready(&mut self, text: &str) -> Result<String, Box<dyn Error>> {
        self.wait_for(text, Duration::from_secs(Self::READY_SECONDS))
    }

    pub(crate) fn collect_for(&mut self, period: Duration) -> Vec<String> {
        let started = Instant::now();
        while let Ok(line) = self
            .lines
            .recv_timeout(period.saturating_sub(started.elapsed()))
        {
            self.seen.push(line);
        }
        self.seen.clone()
    }

    pub(crate) fn all_lines(&mut self) -> Vec<String> {
        self.seen.extend(self.lines.try_iter());
        self.seen.clone()
    }

    pub(crate) fn stdin(&mut self) -> Result<std::process::ChildStdin, Box<dyn Error>> {
        Ok(self
            .child
            .stdin
            .take()
            .ok_or("the process has no piped stdin")?)
    }

    pub(crate) fn pid(&self) -> u32 {
        self.child.id()
    }

    pub(crate) fn exit_within(
        &mut self,
        limit: Duration,
    ) -> Result<Option<ExitStatus>, Box<dyn Error>> {
        let started = Instant::now();
        while started.elapsed() < limit {
            if let Some(status) = self.child.try_wait()? {
                return Ok(Some(status));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        Ok(None)
    }

    pub(crate) fn finish(&mut self) -> Result<(ExitStatus, Vec<String>), Box<dyn Error>> {
        let status = self
            .exit_within(Duration::from_secs(Self::END_SECONDS))?
            .ok_or("the process did not exit")?;
        Ok((status, self.collect_for(Self::LAST_LINES)))
    }

    pub(crate) fn stop(&mut self) -> Result<ExitStatus, Box<dyn Error>> {
        Self::terminate(self.child.id());
        self.exit_within(Duration::from_secs(Self::STOP_SECONDS))?
            .ok_or_else(|| "the process did not exit after SIGTERM".into())
    }

    fn terminate(pid: u32) {
        let _sent = Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .status();
    }
}

impl Drop for RunningProcess {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            Self::terminate(self.child.id());
            let _exited = self.exit_within(Duration::from_secs(Self::STOP_SECONDS));
        }
    }
}

pub(crate) struct HttpAnswer {
    pub(crate) status: u16,
    pub(crate) head: String,
    pub(crate) body: String,
}

impl HttpAnswer {
    const GET: &'static str = "GET";

    pub(crate) fn get(address: &str, path: &str, accept: &str) -> Result<Self, Box<dyn Error>> {
        Self::send(address, Self::GET, path, accept)
    }

    pub(crate) fn send(
        address: &str,
        method: &str,
        path: &str,
        accept: &str,
    ) -> Result<Self, Box<dyn Error>> {
        let mut stream = TcpStream::connect(address)?;
        stream.set_read_timeout(Some(Duration::from_secs(30)))?;
        write!(
            stream,
            "{method} {path} HTTP/1.1\r\nHost: localhost\r\nAccept: {accept}\r\nSec-Fetch-Mode: cors\r\nConnection: close\r\n\r\n"
        )?;
        let mut answer = String::new();
        stream.read_to_string(&mut answer)?;
        let status = answer
            .split_whitespace()
            .nth(1)
            .ok_or("no status line")?
            .parse()?;
        let (head, body) = answer
            .split_once("\r\n\r\n")
            .map(|(head, body)| (head.to_owned(), body.to_owned()))
            .unwrap_or_default();
        Ok(Self { status, head, body })
    }

    pub(crate) fn address_after(line: &str, marker: &str) -> Result<String, Box<dyn Error>> {
        let rest = line.split(marker).nth(1).ok_or("the line has no address")?;
        let address = rest
            .split([',', ' '])
            .next()
            .ok_or("the line has no address")?;
        Ok(address
            .trim_start_matches("http://")
            .trim_end_matches('/')
            .to_owned())
    }
}
