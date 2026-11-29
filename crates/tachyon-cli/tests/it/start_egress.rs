#![allow(clippy::expect_used)]

use crate::windows_egress::WindowsEgress;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

struct RunningTy(Child);

impl Drop for RunningTy {
    fn drop(&mut self) {
        let _killed = self.0.kill();
        let _waited = self.0.wait();
    }
}

struct EgressProbe;

impl EgressProbe {
    const REACHED: &'static str = "reached-the-undeclared-loopback-service";
    const APPLICATION: &'static str =
        r#"{"datasource":{"driver":"sqlite","url":"sqlite::memory:"},"cohesion":{"check":false}}"#;
    const CONTROLLER: &'static str = "@RequestRoute('/probe')\n@Public\nexport class ProbeController {\n  @GetRoute\n  async get(@FromQuery('target') target) {\n    try {\n      const answer = await fetch(target)\n      return `${answer.status} ${await answer.text()}`\n    } catch (error) {\n      return `failed ${error} ${error.cause?.message ?? ''}`\n    }\n  }\n}\n";

    fn create() -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        for (relative, text) in [
            ("client/pages/tac.html", "<test-view1 />"),
            (
                "client/components/test/view1/tac.html",
                "<main>Ready</main>",
            ),
            ("server/application.json", Self::APPLICATION),
            ("server/controllers/ProbeController.js", Self::CONTROLLER),
        ] {
            let path = root.path().join(relative);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("folders");
            std::fs::write(path, text).expect("file");
        }
        root
    }

    fn undeclared_service() -> (u16, Arc<AtomicUsize>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("service");
        let port = listener.local_addr().expect("address").port();
        let connections = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&connections);
        std::thread::spawn(move || {
            for stream in listener.incoming().map_while(Result::ok) {
                counted.fetch_add(1, Ordering::SeqCst);
                Self::answer_reached(stream);
            }
        });
        (port, connections)
    }

    fn answer_reached(mut stream: TcpStream) {
        let answer = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            Self::REACHED.len(),
            Self::REACHED
        );
        let _written = stream.write_all(answer.as_bytes());
    }

    fn bundle(root: &std::path::Path) {
        let bundled = Command::new(env!("CARGO_BIN_EXE_ty"))
            .arg("bundle")
            .arg(root)
            .output()
            .expect("ty bundle");
        assert!(
            bundled.status.success(),
            "{}",
            String::from_utf8_lossy(&bundled.stderr)
        );
    }

    fn answer_through(arguments: &[&str], root: &std::path::Path, target_port: u16) -> String {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ty"));
        command.args(arguments).arg(root).args(["--port", "0"]);
        WindowsEgress::proxied_where_unconfinable(&mut command);
        let mut running = RunningTy(
            command
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .expect("spawn ty"),
        );
        let port = Self::port_of(running.0.stdout.take().expect("stdout"));
        Self::ask(port, target_port)
    }

    fn port_of(stdout: std::process::ChildStdout) -> u16 {
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let _sent = sender.send(line);
            }
        });
        let deadline = Instant::now() + Duration::from_mins(5);
        while Instant::now() < deadline {
            let Ok(line) = receiver.recv_timeout(Duration::from_secs(1)) else {
                continue;
            };
            let port = line
                .split(" ready at http://127.0.0.1:")
                .nth(1)
                .and_then(|rest| rest.trim_end_matches('/').parse::<u16>().ok());
            if let Some(port) = port {
                return port;
            }
        }
        panic!("ty never said it was ready");
    }

    fn ask(port: u16, target_port: u16) -> String {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
        let _timeout = stream.set_read_timeout(Some(Duration::from_mins(1)));
        let request = format!(
            "GET /probe?target=http://127.0.0.1:{target_port}/ HTTP/1.1\r\nHost: localhost\r\nAccept: application/json\r\nSec-Fetch-Mode: cors\r\nConnection: close\r\n\r\n"
        );
        stream.write_all(request.as_bytes()).expect("write");
        let mut answer = String::new();
        let _read = stream.read_to_string(&mut answer);
        answer
    }

    fn assert_guarded(arguments: &[&str], bundled: bool) {
        let root = Self::create();
        if bundled {
            Self::bundle(root.path());
        }
        let (target_port, connections) = Self::undeclared_service();
        let answer = Self::answer_through(arguments, root.path(), target_port);
        assert!(answer.starts_with("HTTP/1.1 200 OK"), "{answer}");
        assert!(!answer.contains(Self::REACHED), "{answer}");
        assert_eq!(connections.load(Ordering::SeqCst), 0, "{answer}");
    }
}

#[test]
fn a_ty_start_handler_cannot_reach_an_undeclared_host() {
    EgressProbe::assert_guarded(&["start"], true);
}

#[test]
fn a_ty_serve_handler_cannot_reach_an_undeclared_host_as_today() {
    EgressProbe::assert_guarded(&["serve", "--no-watch"], false);
}
