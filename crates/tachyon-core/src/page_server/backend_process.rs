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
}

impl BackendProcess {
    const READY_LIMIT: Duration = Duration::from_mins(10);
    const STOP_LIMIT: Duration = Duration::from_secs(20);
    const STOP_POLL: Duration = Duration::from_millis(50);
    const CODE: u16 = 1302;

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
        let ready = Self::relay(&mut child, output)?;
        let port = Self::wait_ready(&mut child, &ready)?;
        Ok(Self {
            child,
            stdin: Some(stdin),
            port,
        })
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
        let exited = self.wait_for_exit();
        exited.or_else(|| self.killed())
    }

    fn spawn(command: &mut Command) -> Result<Child, Failure> {
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());
        command
            .spawn()
            .map_err(|error| Self::failure(&format!("Cannot start the backend server: {error}")))
    }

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

    fn relay(child: &mut Child, output: Box<dyn Write + Send>) -> Result<Receiver<u16>, Failure> {
        let Some(stdout) = child.stdout.take() else {
            return Err(Self::abandon(
                child,
                "The backend server has no standard output.",
            ));
        };
        let (sender, ready) = mpsc::channel();
        std::thread::spawn(move || Self::copy_lines(stdout, output, sender));
        Ok(ready)
    }

    fn copy_lines(stdout: ChildStdout, mut output: Box<dyn Write + Send>, sender: Sender<u16>) {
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
        sender: Option<Sender<u16>>,
    ) -> Option<Sender<u16>> {
        let ready = sender.as_ref().and(BackendReady::port(line));
        let Some(port) = ready else {
            let _written = output.write_all(line).and_then(|()| output.flush());
            return sender;
        };
        let _sent = sender.map(|sender| sender.send(port));
        None
    }

    fn wait_ready(child: &mut Child, ready: &Receiver<u16>) -> Result<u16, Failure> {
        match ready.recv_timeout(Self::READY_LIMIT) {
            Ok(port) => Ok(port),
            Err(RecvTimeoutError::Disconnected) => Err(Self::stopped_early(child)),
            Err(RecvTimeoutError::Timeout) => Err(Self::abandon(
                child,
                "The backend server did not say it was ready within 10 minutes.",
            )),
        }
    }

    fn stopped_early(child: &mut Child) -> Failure {
        let status = child
            .wait()
            .map_or_else(|error| error.to_string(), |status| status.to_string());
        Self::failure(&format!(
            "The backend server stopped before it was ready ({status})."
        ))
    }

    fn wait_for_exit(&mut self) -> Option<ExitStatus> {
        let deadline = Instant::now() + Self::STOP_LIMIT;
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
