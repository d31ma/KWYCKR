#![allow(clippy::expect_used)]

use crate::windows_egress::WindowsEgress;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

struct StartedProject;

impl StartedProject {
    const CONTROLLER: &'static str = "@RequestRoute('/headers')\n@Public\nclass HeadersController {\n  @GetRoute\n  getHeaders(request) {\n    return [...request.headers.keys()]\n  }\n}\n";

    fn handler_answer(name: &str, value: &str) -> (String, Vec<String>) {
        let root = Self::create();
        Self::bundle(root.path());
        let mut command = Command::new(env!("CARGO_BIN_EXE_ty"));
        command.arg("start").arg(root.path()).args(["--port", "0"]);
        WindowsEgress::proxied_where_unconfinable(&mut command);
        let mut child = command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn ty start");
        let port = Self::port_of(child.stdout.take().expect("stdout"));
        let answer = Self::ask(port, name, value);
        let _killed = child.kill();
        let _waited = child.wait();
        answer
    }

    fn create() -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        for (relative, text) in [
            ("client/pages/tac.html", "<test-view1 />"),
            (
                "client/components/test/view1/tac.html",
                "<main>Ready</main>",
            ),
            ("server/controllers/HeadersController.js", Self::CONTROLLER),
        ] {
            let path = root.path().join(relative);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("folders");
            std::fs::write(path, text).expect("file");
        }
        root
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
        panic!("ty start never said it was ready");
    }

    fn ask(port: u16, name: &str, value: &str) -> (String, Vec<String>) {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
        let _timeout = stream.set_read_timeout(Some(Duration::from_secs(30)));
        let request = format!(
            "GET /headers HTTP/1.1\r\nHost: localhost\r\nAccept: application/json\r\n{name}: {value}\r\nConnection: close\r\n\r\n"
        );
        stream.write_all(request.as_bytes()).expect("write");
        let mut answer = String::new();
        stream.read_to_string(&mut answer).expect("read");
        let (head, body) = answer.split_once("\r\n\r\n").expect("an HTTP answer");
        let status = head.lines().next().unwrap_or_default().to_owned();
        let seen: Vec<String> = serde_json::from_str(body).expect("the header names as JSON");
        (status, seen)
    }

    fn assert_never_reaches_the_handler(name: &str, value: &str) {
        let (status, seen) = Self::handler_answer(name, value);
        assert_eq!(status, "HTTP/1.1 200 OK");
        assert!(
            !seen.iter().any(|seen| seen == name),
            "{name} reached the handler: {seen:?}"
        );
    }
}

#[test]
fn ty_start_strips_a_client_sent_backend_call_header() {
    StartedProject::assert_never_reaches_the_handler("x-tachyon-backend-call", "middleware-before");
}

#[test]
fn ty_start_strips_a_client_sent_status_header() {
    StartedProject::assert_never_reaches_the_handler("x-tachyon-status", "201");
}

#[test]
fn ty_start_strips_a_client_sent_response_header() {
    StartedProject::assert_never_reaches_the_handler("x-tachyon-response-x-forged", "forged");
}

#[test]
fn ty_start_strips_a_client_sent_shared_path_header() {
    StartedProject::assert_never_reaches_the_handler("x-tachyon-shared-path", "1");
}

#[test]
fn ty_start_strips_a_client_sent_header_list_header() {
    StartedProject::assert_never_reaches_the_handler("x-tachyon-header-list", "[]");
}

#[test]
fn ty_start_strips_a_client_sent_framing_content_length_header() {
    StartedProject::assert_never_reaches_the_handler("x-tachyon-framing-content-length", "5");
}

#[test]
fn ty_start_strips_a_client_sent_framing_transfer_encoding_header() {
    StartedProject::assert_never_reaches_the_handler(
        "x-tachyon-framing-transfer-encoding",
        "chunked",
    );
}

#[test]
fn ty_start_strips_a_client_sent_framing_connection_header() {
    StartedProject::assert_never_reaches_the_handler("x-tachyon-framing-connection", "forged");
}

#[test]
fn ty_start_strips_a_client_sent_framing_keep_alive_header() {
    StartedProject::assert_never_reaches_the_handler("x-tachyon-framing-keep-alive", "forged");
}

#[test]
fn ty_start_strips_a_client_sent_backend_secret_header() {
    StartedProject::assert_never_reaches_the_handler("x-tachyon-backend-secret", "forged");
}
