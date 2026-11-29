#![allow(clippy::expect_used)]

use std::io::{BufRead, BufReader, Read};
use std::process::{Child, ChildStderr, ChildStdout, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

pub struct RunningTy(pub Child);

impl Drop for RunningTy {
    fn drop(&mut self) {
        let _killed = self.0.kill();
        let _waited = self.0.wait();
    }
}

impl RunningTy {
    const READY: &'static str = " ready at http://127.0.0.1:";

    pub fn spawn_with(command: &mut Command, environment: &[(&str, Option<&str>)]) -> Self {
        for (name, value) in environment {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            };
        }
        Self(
            command
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .expect("spawn ty"),
        )
    }

    pub fn ready_port(&mut self) -> u16 {
        self.port_or_refusal()
            .unwrap_or_else(|refusal| panic!("ty stopped before it was ready: {refusal}"))
    }

    pub fn port_or_refusal(&mut self) -> Result<u16, String> {
        let lines = Self::lines(self.0.stdout.take().expect("stdout"));
        let errors = Self::text(self.0.stderr.take().expect("stderr"));
        let mut seen = Vec::new();
        let deadline = Instant::now() + Duration::from_mins(5);
        while Instant::now() < deadline {
            match lines.recv_timeout(Duration::from_millis(200)) {
                Ok(line) => {
                    if let Some(port) = Self::port_in(&line) {
                        return Ok(port);
                    }
                    seen.push(line);
                    continue;
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => {
                    std::thread::sleep(Duration::from_millis(200));
                }
            }
            if let Some(status) = self.0.try_wait().expect("status") {
                let errors = errors
                    .recv_timeout(Duration::from_secs(10))
                    .unwrap_or_default();
                return Err(format!("{status}\n{}\n{errors}", seen.join("\n")));
            }
        }
        panic!("ty neither said it was ready nor stopped");
    }

    fn port_in(line: &str) -> Option<u16> {
        line.split(Self::READY)
            .nth(1)
            .and_then(|rest| rest.trim_end_matches('/').parse::<u16>().ok())
    }

    fn lines(stdout: ChildStdout) -> Receiver<String> {
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let _sent = sender.send(line);
            }
        });
        receiver
    }

    fn text(mut stderr: ChildStderr) -> Receiver<String> {
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let mut text = String::new();
            let _read = stderr.read_to_string(&mut text);
            let _sent = sender.send(text);
        });
        receiver
    }
}
