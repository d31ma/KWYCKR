use super::BackendLink;
use super::BackendStopped;
use crate::Failure;
use crate::backend_ready::BackendReady;
use crate::backend_secret::BackendSecret;
use dyckr::failure::diagnostic;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

pub struct BackendProcess {
    child: Child,
    stdin: Option<ChildStdin>,
    port: u16,
    secret: String,
    output_closed: Option<tokio::sync::oneshot::Receiver<()>>,
}

impl BackendProcess {
    const READY_LIMIT: Duration = Duration::from_mins(10);
    const STOP_LIMIT: Duration = Duration::from_secs(20);
    const KILL_MARGIN: Duration = Duration::from_secs(5);
    const STOP_POLL: Duration = Duration::from_millis(50);
    const CODE: u16 = 1302;
    #[cfg(windows)]
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

    pub fn start(command: Command) -> Result<Self, Failure> {
        Self::start_with_output(command, Box::new(std::io::stdout()))
    }

    pub fn start_with_output(
        mut command: Command,
        output: Box<dyn Write + Send>,
    ) -> Result<Self, Failure> {
        let secret = BackendSecret::fresh()?;
        let mut child = Self::spawn(&mut command)?;
        let stdin = Self::send_secret(&mut child, &secret)?;
        let (closed, output_closed) = tokio::sync::oneshot::channel();
        let ready = Self::relay(&mut child, output, closed)?;
        let port = Self::wait_ready(&mut child, &ready)?;
        Ok(Self {
            child,
            stdin: Some(stdin),
            port,
            secret: String::from(secret.text()),
            output_closed: Some(output_closed),
        })
    }

    pub fn output_closed(&mut self) -> Option<tokio::sync::oneshot::Receiver<()>> {
        self.output_closed.take()
    }

    #[must_use]
    pub fn link(&self) -> BackendLink {
        BackendLink {
            port: self.port,
            secret: self.secret.clone(),
        }
    }

    #[must_use]
    pub const fn port(&self) -> u16 {
        self.port
    }

    #[must_use]
    pub fn id(&self) -> u32 {
        self.child.id()
    }

    #[must_use]
    pub fn stop(mut self) -> Option<ExitStatus> {
        drop(self.stdin.take());
        let exited = self.wait_for_exit(Self::STOP_LIMIT);
        exited.or_else(|| self.killed())
    }

    #[must_use]
    pub fn stop_within(mut self, grace: Duration) -> BackendStopped {
        let problem = self.send_stop_line(grace);
        drop(self.stdin.take());
        let exited = self.wait_for_exit(grace + Self::KILL_MARGIN);
        let status = exited.or_else(|| self.killed());
        BackendStopped { status, problem }
    }

    fn send_stop_line(&mut self, grace: Duration) -> Option<String> {
        let line = format!("{}\n", BackendReady::stop_line(grace));
        let written = self.stdin.as_mut().map(|stdin| {
            stdin
                .write_all(line.as_bytes())
                .and_then(|()| stdin.flush())
        });
        written
            .and_then(Result::err)
            .map(|error| format!("cannot give the backend server its stop time: {error}"))
    }

    fn spawn(command: &mut Command) -> Result<Child, Failure> {
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());
        Self::own_group(command);
        command
            .spawn()
            .map_err(|error| Self::failure(&format!("Cannot start the backend server: {error}")))
    }

    #[cfg(unix)]
    fn own_group(command: &mut Command) {
        use std::os::unix::process::CommandExt as _;
        command.process_group(0);
    }

    #[cfg(windows)]
    fn own_group(command: &mut Command) {
        use std::os::windows::process::CommandExt as _;
        command.creation_flags(Self::CREATE_NEW_PROCESS_GROUP);
    }

    #[cfg(not(any(unix, windows)))]
    const fn own_group(_command: &mut Command) {}

    fn send_secret(child: &mut Child, secret: &BackendSecret) -> Result<ChildStdin, Failure> {
        let Some(mut stdin) = child.stdin.take() else {
            return Err(Self::abandon(
                child,
                "The backend server has no standard input.",
            ));
        };
        let line = format!("{}\n", secret.text());
        let written = stdin
            .write_all(line.as_bytes())
            .and_then(|()| stdin.flush());
        written
            .map(|()| stdin)
            .map_err(|_| Self::abandon(child, "Cannot give the backend server its secret."))
    }

    fn relay(
        child: &mut Child,
        output: Box<dyn Write + Send>,
        closed: tokio::sync::oneshot::Sender<()>,
    ) -> Result<Receiver<Result<u16, Failure>>, Failure> {
        let Some(stdout) = child.stdout.take() else {
            return Err(Self::abandon(
                child,
                "The backend server has no standard output.",
            ));
        };
        let (sender, ready) = mpsc::channel();
        std::thread::spawn(move || {
            Self::copy_lines(stdout, output, sender);
            let _told = closed.send(());
        });
        Ok(ready)
    }

    fn copy_lines(
        stdout: ChildStdout,
        mut output: Box<dyn Write + Send>,
        sender: Sender<Result<u16, Failure>>,
    ) {
        let mut reader = BufReader::new(stdout);
        let mut sender = Some(sender);
        let mut line = Vec::new();
        while Self::read_line(&mut reader, &mut line) {
            sender = Self::pass_line(&line, &mut output, sender);
        }
    }

    fn read_line(reader: &mut BufReader<ChildStdout>, line: &mut Vec<u8>) -> bool {
        line.clear();
        reader.read_until(b'\n', line).is_ok_and(|read| read > 0)
    }

    fn pass_line(
        line: &[u8],
        output: &mut Box<dyn Write + Send>,
        sender: Option<Sender<Result<u16, Failure>>>,
    ) -> Option<Sender<Result<u16, Failure>>> {
        let start = sender.as_ref().and_then(|_| Self::start_answer(line));
        let Some(answer) = start else {
            let _written = output.write_all(line).and_then(|()| output.flush());
            return sender;
        };
        let _sent = sender.map(|sender| sender.send(answer));
        None
    }

    fn start_answer(line: &[u8]) -> Option<Result<u16, Failure>> {
        let ready = BackendReady::port(line).map(Ok);
        ready.or_else(|| BackendReady::failure(line).map(Err))
    }

    fn wait_ready(
        child: &mut Child,
        ready: &Receiver<Result<u16, Failure>>,
    ) -> Result<u16, Failure> {
        match ready.recv_timeout(Self::READY_LIMIT) {
            Ok(Ok(port)) => Ok(port),
            Ok(Err(failure)) => Err(Self::failed_start(child, failure)),
            Err(RecvTimeoutError::Disconnected) => Err(Self::stopped_early(child)),
            Err(RecvTimeoutError::Timeout) => Err(Self::abandon(
                child,
                "The backend server did not say it was ready within 10 minutes.",
            )),
        }
    }

    fn failed_start(child: &mut Child, failure: Failure) -> Failure {
        let deadline = Instant::now() + Self::STOP_LIMIT;
        while Self::still_running(child) && Instant::now() < deadline {
            std::thread::sleep(Self::STOP_POLL);
        }
        let _killed = child.kill();
        let _waited = child.wait();
        failure
    }

    fn still_running(child: &mut Child) -> bool {
        matches!(child.try_wait(), Ok(None))
    }

    fn stopped_early(child: &mut Child) -> Failure {
        let status = child
            .wait()
            .map_or_else(|error| error.to_string(), |status| status.to_string());
        Self::failure(&format!(
            "The backend server stopped before it was ready ({status})."
        ))
    }

    fn wait_for_exit(&mut self, limit: Duration) -> Option<ExitStatus> {
        let deadline = Instant::now() + limit;
        let mut status = self.exited();
        while status.is_none() && Instant::now() < deadline {
            std::thread::sleep(Self::STOP_POLL);
            status = self.exited();
        }
        status
    }

    fn exited(&mut self) -> Option<ExitStatus> {
        self.child.try_wait().ok().flatten()
    }

    fn killed(&mut self) -> Option<ExitStatus> {
        let _killed = self.child.kill();
        self.child.wait().ok()
    }

    fn abandon(child: &mut Child, message: &str) -> Failure {
        let _killed = child.kill();
        let _waited = child.wait();
        Self::failure(message)
    }

    fn failure(message: &str) -> Failure {
        Failure::one(diagnostic(Self::CODE, message, None, None))
    }
}

impl Drop for BackendProcess {
    fn drop(&mut self) {
        drop(self.stdin.take());
    }
}
