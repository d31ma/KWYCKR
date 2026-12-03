#![allow(clippy::expect_used)]

use crate::windows_egress::WindowsEgress;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

struct SplitProject;

impl SplitProject {
    const GOOD: &'static str = "@RequestRoute(\"/items\")\n@Public\nclass ItemsController {\n  @GetRoute\n  getItems() { return [1, 2] }\n}\n";
    const BROKEN: &'static str = "@RequestRoute(\"/items\")\n@Public\nclass ItemsController {\n  @GetRoute\n  getItems() { return [2, 2] }\n}\n";
    const PORT_CONTROLLER: &'static str = "@RequestRoute(\"/port\")\n@Public\nclass PortController {\n  @GetRoute\n  getPort() { return [JSON.parse(String(process.env.YON_APPLICATION_JSON)).yon.server.port] }\n}\n";
    const FILE_PORT: &'static str = "{\"server\":{\"host\":\"127.0.0.1\",\"port\":8080}}";

    const SLOW: &'static str = "@RequestRoute(\"/slow\")\n@Public\nclass SlowController {\n  static _WAIT_MS = 8000\n\n  @GetRoute\n  getSlow() {\n    return this.#waited()\n  }\n\n  #waited() {\n    const end = Date.now() + SlowController._WAIT_MS\n    while (Date.now() < end) {\n      Math.sqrt(end)\n    }\n    return ['late']\n  }\n}\n";

    const SHORT_SLOW: &'static str = "@RequestRoute(\"/slow\")\n@Public\nclass SlowController {\n  static _WAIT_MS = 3000\n\n  @GetRoute\n  getSlow() {\n    return this.#waited()\n  }\n\n  #waited() {\n    const end = Date.now() + SlowController._WAIT_MS\n    while (Date.now() < end) {\n      Math.sqrt(end)\n    }\n    return ['late']\n  }\n}\n";
    const FOREVER: &'static str = "import time\n\n\n@request_route(\"/forever\")\n@public\nclass ForeverController:\n    @stream_route\n    def stream(self, request):\n        yield from self._ticks()\n\n    def _ticks(self):\n        while True:\n            yield {\"tick\": 1}\n            time.sleep(1)\n";

    const SLOW_BEFORE_MIDDLEWARE: &'static str = "export class Middleware {\n  static _WAIT_MS = 2000\n\n  static before(request) {\n    Middleware.#waited()\n    return new Response(null, { status: 204 })\n  }\n\n  static after(request) {\n    return new Response(null, { status: 204, headers: { 'x-after': 'yes' } })\n  }\n\n  static #waited() {\n    const end = Date.now() + Middleware._WAIT_MS\n    while (Date.now() < end) {\n      Math.sqrt(end)\n    }\n  }\n}\n";

    fn page_during_shutdown(server: &mut Child, port: u16) -> (String, std::process::ExitStatus) {
        let page = std::thread::spawn(move || Self::get(port, "/", "text/html"));
        std::thread::sleep(Duration::from_millis(500));
        Self::signal(server.id(), "-TERM");
        let answer = page.join().expect("page request");
        let status = server.wait().expect("server exits");
        (answer, status)
    }

    fn burst_around_shutdown(server: &mut Child, port: u16) -> Vec<String> {
        let burst = std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(4);
            let mut answers = Vec::new();
            while Instant::now() < deadline {
                let answer = Self::get(port, "/items", "application/json");
                let first = answer.lines().next().unwrap_or_default().to_owned();
                answers.push(first);
            }
            answers
        });
        std::thread::sleep(Duration::from_millis(700));
        Self::signal(server.id(), "-TERM");
        let answers = burst.join().expect("burst");
        let _status = server.wait().expect("server exits");
        answers
    }

    const OVER_GRACE_SLOW: &'static str = "@RequestRoute(\"/slow\")\n@Public\nclass SlowController {\n  static _WAIT_MS = 5000\n\n  @GetRoute\n  getSlow() {\n    return this.#waited()\n  }\n\n  #waited() {\n    const end = Date.now() + SlowController._WAIT_MS\n    while (Date.now() < end) {\n      Math.sqrt(end)\n    }\n    return ['late']\n  }\n}\n";
    const GRACE_SECONDS: &'static str = "2";

    fn with_grace(mut command: Command) -> Child {
        command
            .env("TAC_SHUTDOWN_GRACE_SECONDS", Self::GRACE_SECONDS)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn ty")
    }

    fn serve_with_grace(root: &std::path::Path) -> Child {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ty"));
        command
            .args(["serve", "--no-watch", "--port", "0"])
            .arg(root);
        Self::with_grace(command)
    }

    fn start_with_grace(root: &std::path::Path) -> Child {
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
        let mut command = Command::new(env!("CARGO_BIN_EXE_ty"));
        command.arg("start").arg(root).args(["--port", "0"]);
        WindowsEgress::proxied_where_unconfinable(&mut command);
        Self::with_grace(command)
    }

    fn over_grace_shutdown(
        server: &mut Child,
        port: u16,
    ) -> (String, Duration, std::process::ExitStatus) {
        let slow = std::thread::spawn(move || Self::get(port, "/slow", "application/json"));
        std::thread::sleep(Duration::from_secs(1));
        let signalled = Instant::now();
        Self::signal(server.id(), "-TERM");
        let status = server.wait().expect("server exits");
        let took = signalled.elapsed();
        let answer = slow.join().expect("slow request");
        (answer, took, status)
    }

    fn create_with(controller: &str, extra: (&str, &str)) -> tempfile::TempDir {
        let root = Self::create(controller);
        let (relative, text) = extra;
        std::fs::write(root.path().join(relative), text).expect("extra controller");
        root
    }

    fn python_runs() -> bool {
        Command::new("python3")
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    }

    fn start_bundled(root: &std::path::Path) -> Child {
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
        let mut command = Command::new(env!("CARGO_BIN_EXE_ty"));
        command.arg("start").arg(root).args(["--port", "0"]);
        WindowsEgress::proxied_where_unconfinable(&mut command);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn ty start")
    }

    fn open_stream(port: u16) -> TcpStream {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
        let _timeout = stream.set_read_timeout(Some(Duration::from_secs(30)));
        let request =
            "GET /forever HTTP/1.1\r\nHost: localhost\r\nAccept: text/event-stream\r\n\r\n";
        stream.write_all(request.as_bytes()).expect("request");
        let mut seen = String::new();
        let mut buffer = [0_u8; 1024];
        while !seen.contains("tick") {
            let read = stream.read(&mut buffer).expect("stream");
            assert!(read > 0, "the stream closed before its first tick: {seen}");
            seen.push_str(&String::from_utf8_lossy(&buffer[..read]));
        }
        stream
    }

    fn answer_during_shutdown(server: &mut Child, port: u16) -> (String, std::process::ExitStatus) {
        let slow = std::thread::spawn(move || Self::get(port, "/slow", "application/json"));
        std::thread::sleep(Duration::from_secs(1));
        Self::signal(server.id(), "-TERM");
        let answer = slow.join().expect("slow request");
        let status = server.wait().expect("server exits");
        (answer, status)
    }

    fn create_with_slow(controller: &str) -> tempfile::TempDir {
        let root = Self::create(controller);
        std::fs::write(
            root.path().join("server/controllers/SlowController.js"),
            Self::SLOW,
        )
        .expect("slow controller");
        root
    }

    fn create(controller: &str) -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        for (relative, text) in [
            ("client/pages/tac.html", "<test-view1 />"),
            (
                "client/components/test/view1/tac.html",
                "<main>Ready</main>",
            ),
            ("server/controllers/ItemsController.js", controller),
        ] {
            let path = root.path().join(relative);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("folders");
            std::fs::write(path, text).expect("file");
        }
        root
    }

    fn serve(root: &std::path::Path) -> Child {
        Command::new(env!("CARGO_BIN_EXE_ty"))
            .args(["serve", "--no-watch", "--port", "0"])
            .arg(root)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn ty serve")
    }

    fn serve_watched(root: &std::path::Path) -> (Child, mpsc::Receiver<String>) {
        let mut child = Command::new(env!("CARGO_BIN_EXE_ty"))
            .args(["serve", "--no-watch", "--port", "0"])
            .arg(root)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn ty serve");
        let stderr = child.stderr.take().expect("stderr");
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                let _sent = sender.send(line);
            }
        });
        (child, receiver)
    }

    fn port_of(child: &mut Child) -> u16 {
        let stdout = child.stdout.take().expect("stdout");
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let _sent = sender.send(line);
            }
        });
        let deadline = Instant::now() + Duration::from_mins(5);
        while Instant::now() < deadline {
            let line = match receiver.recv_timeout(Duration::from_secs(1)) {
                Ok(line) => line,
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            };
            let port = line
                .split(" ready at http://127.0.0.1:")
                .nth(1)
                .and_then(|rest| rest.trim_end_matches('/').parse::<u16>().ok());
            if let Some(port) = port {
                return port;
            }
        }
        panic!("ty serve never said it was ready");
    }

    fn get(port: u16, path: &str, accept: &str) -> String {
        let Ok(mut stream) = TcpStream::connect(("127.0.0.1", port)) else {
            return String::from("no connection");
        };
        let _timeout = stream.set_read_timeout(Some(Duration::from_secs(30)));
        let request = format!(
            "GET {path} HTTP/1.1\r\nHost: localhost\r\nAccept: {accept}\r\nSec-Fetch-Mode: cors\r\nConnection: close\r\n\r\n"
        );
        let _written = stream.write_all(request.as_bytes());
        let mut answer = String::new();
        let _read = stream.read_to_string(&mut answer);
        answer
    }

    fn get_until(port: u16, path: &str, wanted: &str) -> String {
        let deadline = Instant::now() + Duration::from_mins(1);
        let mut answer = Self::get(port, path, "application/json");
        while !answer.starts_with(wanted) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(200));
            answer = Self::get(port, path, "application/json");
        }
        answer
    }

    fn restart_lines(
        receiver: &mpsc::Receiver<String>,
        lines: &mut Vec<String>,
    ) -> Vec<serde_json::Value> {
        lines.extend(receiver.try_iter());
        lines
            .iter()
            .filter(|line| line.contains("runtime.backend_restart"))
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect()
    }

    fn wait_ready(child: &mut Child) {
        let stdout = child.stdout.take().expect("stdout");
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let _sent = sender.send(line);
            }
        });
        let deadline = Instant::now() + Duration::from_mins(5);
        let mut ready = false;
        while !ready && Instant::now() < deadline {
            let line = receiver
                .recv_timeout(Duration::from_secs(1))
                .unwrap_or_default();
            ready = line.contains(" ready at http://");
        }
        assert!(ready, "ty serve never said it was ready");
    }

    fn ty_children(pid: u32) -> Vec<u32> {
        let found = Command::new("pgrep")
            .args(["-P", &pid.to_string()])
            .output()
            .expect("pgrep");
        String::from_utf8_lossy(&found.stdout)
            .lines()
            .filter_map(|line| line.trim().parse::<u32>().ok())
            .filter(|child| Self::command_of(*child).contains("serve --backend"))
            .collect()
    }

    fn command_of(pid: u32) -> String {
        let output = Command::new("ps")
            .args(["-o", "command=", "-p", &pid.to_string()])
            .output()
            .expect("ps");
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    }

    fn signal(pid: u32, signal: &str) {
        let sent = Command::new("kill")
            .args([signal, &pid.to_string()])
            .status()
            .expect("kill");
        assert!(sent.success(), "kill {signal} {pid}");
    }

    fn alive(pid: u32) -> bool {
        Command::new("kill")
            .args(["-0", &pid.to_string()])
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    }

    fn gone_within(pid: u32, limit: Duration) -> bool {
        let deadline = Instant::now() + limit;
        while Self::alive(pid) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(100));
        }
        !Self::alive(pid)
    }
}

#[cfg(unix)]
#[test]
fn ty_serve_runs_its_backend_as_one_child_and_stops_it_with_the_server() {
    let root = SplitProject::create(SplitProject::GOOD);
    let mut server = SplitProject::serve(root.path());
    SplitProject::wait_ready(&mut server);
    let backends = SplitProject::ty_children(server.id());
    SplitProject::signal(server.id(), "-TERM");
    let status = server.wait().expect("ty serve exits");
    assert_eq!(backends.len(), 1, "{backends:?}");
    assert!(status.success(), "{status}");
    assert!(
        SplitProject::gone_within(backends[0], Duration::from_secs(10)),
        "the backend outlived the server"
    );
}

#[cfg(unix)]
#[test]
fn ty_serve_gives_its_backend_handlers_the_port_from_the_command_line() {
    let root = SplitProject::create_with(
        SplitProject::GOOD,
        (
            "server/controllers/PortController.js",
            SplitProject::PORT_CONTROLLER,
        ),
    );
    std::fs::write(
        root.path().join("server/application.json"),
        SplitProject::FILE_PORT,
    )
    .expect("application.json");
    let mut server = SplitProject::serve(root.path());
    let port = SplitProject::port_of(&mut server);
    let answer = SplitProject::get(port, "/port", "application/json");
    SplitProject::signal(server.id(), "-TERM");
    let _status = server.wait().expect("ty serve exits");
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    assert!(answer.ends_with("[0]"), "{answer}");
}

#[cfg(unix)]
#[test]
fn a_killed_ty_serve_leaves_no_backend_behind() {
    let root = SplitProject::create(SplitProject::GOOD);
    let mut server = SplitProject::serve(root.path());
    SplitProject::wait_ready(&mut server);
    let backends = SplitProject::ty_children(server.id());
    SplitProject::signal(server.id(), "-KILL");
    let _status = server.wait().expect("ty serve is gone");
    assert_eq!(backends.len(), 1, "{backends:?}");
    let gone = SplitProject::gone_within(backends[0], Duration::from_secs(5));
    if !gone {
        SplitProject::signal(backends[0], "-KILL");
    }
    assert!(gone, "the backend outlived a killed server");
}

#[test]
fn a_backend_start_failure_shows_its_problem_once() {
    let root = SplitProject::create(SplitProject::BROKEN);
    let output = Command::new(env!("CARGO_BIN_EXE_ty"))
        .args(["serve", "--no-watch", "--port", "0"])
        .arg(root.path())
        .stdin(Stdio::null())
        .output()
        .expect("run ty serve");
    let errors = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{errors}");
    assert_eq!(errors.matches("appears 2 times").count(), 1, "{errors}");
    assert!(!errors.contains("stopped before it was ready"), "{errors}");
    assert!(
        output.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}

#[cfg(unix)]
#[test]
fn a_killed_backend_is_started_again_while_pages_keep_answering() {
    let root = SplitProject::create_with_slow(SplitProject::GOOD);
    let (mut server, errors) = SplitProject::serve_watched(root.path());
    let port = SplitProject::port_of(&mut server);
    let first = SplitProject::ty_children(server.id());
    let in_flight = std::thread::spawn(move || {
        let started = Instant::now();
        let answer = SplitProject::get(port, "/slow", "application/json");
        (answer, started.elapsed())
    });
    std::thread::sleep(Duration::from_millis(1_500));
    SplitProject::signal(first[0], "-KILL");
    let (cut, cut_took) = in_flight.join().expect("in-flight request");
    let page = SplitProject::get(port, "/", "text/html");
    let api_down = SplitProject::get(port, "/items", "application/json");
    let api_back = SplitProject::get_until(port, "/items", "HTTP/1.1 200");
    let second = SplitProject::ty_children(server.id());
    let command = SplitProject::command_of(second[0]);
    let mut lines = Vec::new();
    let restarts = SplitProject::restart_lines(&errors, &mut lines);
    SplitProject::signal(server.id(), "-TERM");
    let status = server.wait().expect("ty serve exits");
    assert_eq!(first.len(), 1, "{first:?}");
    assert!(cut.starts_with("HTTP/1.1 502"), "{cut}");
    assert!(cut_took < Duration::from_secs(5), "{cut_took:?}");
    assert!(page.starts_with("HTTP/1.1 200"), "{page}");
    assert!(api_down.starts_with("HTTP/1.1 502"), "{api_down}");
    assert!(api_back.starts_with("HTTP/1.1 200"), "{api_back}");
    assert!(api_back.ends_with("[1,2]"), "{api_back}");
    assert_eq!(second.len(), 1, "{second:?}");
    assert_ne!(second[0], first[0]);
    let canonical = std::fs::canonicalize(root.path()).expect("canonical root");
    assert!(
        command.ends_with(&format!("serve --backend {} --port 0", canonical.display())),
        "{command}"
    );
    assert_eq!(restarts.len(), 1, "{lines:?}");
    let restart = restarts[0].as_object().expect("an object");
    let mut keys: Vec<&str> = restart.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        ["attempt", "delay_ms", "event", "event_version", "reason"]
    );
    assert_eq!(restart["attempt"], 1);
    assert_eq!(restart["delay_ms"], 500);
    assert!(status.success(), "{status}");
    assert!(
        SplitProject::gone_within(second[0], Duration::from_secs(10)),
        "the restarted backend outlived the server"
    );
}

#[cfg(unix)]
#[test]
fn restarts_that_keep_failing_keep_pages_working_and_answer_502() {
    let root = SplitProject::create(SplitProject::GOOD);
    let (mut server, errors) = SplitProject::serve_watched(root.path());
    let port = SplitProject::port_of(&mut server);
    let first = SplitProject::ty_children(server.id());
    std::fs::write(
        root.path().join("server/controllers/ItemsController.js"),
        SplitProject::BROKEN,
    )
    .expect("break the controller");
    SplitProject::signal(first[0], "-KILL");
    let mut lines = Vec::new();
    let deadline = Instant::now() + Duration::from_mins(1);
    let mut restarts = SplitProject::restart_lines(&errors, &mut lines);
    while restarts.len() < 3 && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(200));
        restarts = SplitProject::restart_lines(&errors, &mut lines);
    }
    let page = SplitProject::get(port, "/", "text/html");
    let api = SplitProject::get(port, "/items", "application/json");
    SplitProject::signal(server.id(), "-TERM");
    let status = server.wait().expect("ty serve exits");
    lines.extend(errors.try_iter());
    let delays: Vec<u64> = restarts
        .iter()
        .filter_map(|restart| restart["delay_ms"].as_u64())
        .collect();
    let problems = lines
        .iter()
        .filter(|line| line.contains("appears 2 times"))
        .count();
    assert!(page.starts_with("HTTP/1.1 200"), "{page}");
    assert!(api.starts_with("HTTP/1.1 502"), "{api}");
    assert!(api.ends_with("try again in a moment.\n"), "{api}");
    assert_eq!(delays[..3], [500, 1_000, 2_000], "{lines:?}");
    assert_eq!(problems, 1, "{lines:?}");
    assert!(status.success(), "{status}");
    assert!(SplitProject::ty_children(server.id()).is_empty());
}

#[cfg(unix)]
#[test]
fn sigterm_with_an_open_handler_stream_stops_at_once() {
    if !SplitProject::python_runs() {
        return;
    }
    let root = SplitProject::create_with(
        SplitProject::GOOD,
        (
            "server/controllers/ForeverController.py",
            SplitProject::FOREVER,
        ),
    );
    let (mut server, _errors) = SplitProject::serve_watched(root.path());
    let port = SplitProject::port_of(&mut server);
    let backends = SplitProject::ty_children(server.id());
    let _stream = SplitProject::open_stream(port);
    let signalled = Instant::now();
    SplitProject::signal(server.id(), "-TERM");
    let status = server.wait().expect("ty serve exits");
    let took = signalled.elapsed();
    assert_eq!(backends.len(), 1, "{backends:?}");
    assert!(status.success(), "{status}");
    assert!(took < Duration::from_secs(3), "{took:?}");
    assert!(
        SplitProject::gone_within(backends[0], Duration::from_secs(10)),
        "the backend outlived the server"
    );
}

#[cfg(unix)]
#[test]
fn a_slow_request_in_flight_at_shutdown_gets_its_full_answer_from_the_split() {
    let root = SplitProject::create_with(
        SplitProject::GOOD,
        (
            "server/controllers/SlowController.js",
            SplitProject::SHORT_SLOW,
        ),
    );
    let (mut server, _errors) = SplitProject::serve_watched(root.path());
    let port = SplitProject::port_of(&mut server);
    let (answer, status) = SplitProject::answer_during_shutdown(&mut server, port);
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    assert!(answer.ends_with("[\"late\"]"), "{answer}");
    assert!(status.success(), "{status}");
}

#[cfg(unix)]
#[test]
fn a_slow_request_in_flight_at_shutdown_gets_its_full_answer_from_ty_start() {
    let root = SplitProject::create_with(
        SplitProject::GOOD,
        (
            "server/controllers/SlowController.js",
            SplitProject::SHORT_SLOW,
        ),
    );
    let mut server = SplitProject::start_bundled(root.path());
    let port = SplitProject::port_of(&mut server);
    let (answer, status) = SplitProject::answer_during_shutdown(&mut server, port);
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    assert!(answer.ends_with("[\"late\"]"), "{answer}");
    assert!(status.success(), "{status}");
}

#[cfg(unix)]
#[test]
fn a_page_in_flight_at_shutdown_keeps_its_after_middleware_header_in_the_split() {
    let root = SplitProject::create_with(
        SplitProject::GOOD,
        ("middleware.js", SplitProject::SLOW_BEFORE_MIDDLEWARE),
    );
    let (mut server, _errors) = SplitProject::serve_watched(root.path());
    let port = SplitProject::port_of(&mut server);
    let (answer, status) = SplitProject::page_during_shutdown(&mut server, port);
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    assert!(
        answer.to_ascii_lowercase().contains("x-after: yes"),
        "{answer}"
    );
    assert!(status.success(), "{status}");
}

#[cfg(unix)]
#[test]
fn a_page_in_flight_at_shutdown_keeps_its_after_middleware_header_in_ty_start() {
    let root = SplitProject::create_with(
        SplitProject::GOOD,
        ("middleware.js", SplitProject::SLOW_BEFORE_MIDDLEWARE),
    );
    let mut server = SplitProject::start_bundled(root.path());
    let port = SplitProject::port_of(&mut server);
    let (answer, status) = SplitProject::page_during_shutdown(&mut server, port);
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    assert!(
        answer.to_ascii_lowercase().contains("x-after: yes"),
        "{answer}"
    );
    assert!(status.success(), "{status}");
}

#[cfg(unix)]
#[test]
fn requests_sent_around_shutdown_get_a_full_answer_or_no_connection_never_a_502_from_the_split() {
    let root = SplitProject::create(SplitProject::GOOD);
    let (mut server, _errors) = SplitProject::serve_watched(root.path());
    let port = SplitProject::port_of(&mut server);
    let answers = SplitProject::burst_around_shutdown(&mut server, port);
    let answered: Vec<&String> = answers
        .iter()
        .filter(|line| line.starts_with("HTTP/"))
        .collect();
    assert!(
        answered.iter().any(|line| line.starts_with("HTTP/1.1 200")),
        "{answers:?}"
    );
    assert!(
        answered.iter().all(|line| line.starts_with("HTTP/1.1 200")),
        "{answered:?}"
    );
}

#[cfg(unix)]
#[test]
fn requests_sent_around_shutdown_get_a_full_answer_or_no_connection_never_a_502_from_ty_start() {
    let root = SplitProject::create(SplitProject::GOOD);
    let mut server = SplitProject::start_bundled(root.path());
    let port = SplitProject::port_of(&mut server);
    let answers = SplitProject::burst_around_shutdown(&mut server, port);
    let answered: Vec<&String> = answers
        .iter()
        .filter(|line| line.starts_with("HTTP/"))
        .collect();
    assert!(
        answered.iter().any(|line| line.starts_with("HTTP/1.1 200")),
        "{answers:?}"
    );
    assert!(
        answered.iter().all(|line| line.starts_with("HTTP/1.1 200")),
        "{answered:?}"
    );
}

#[cfg(unix)]
#[test]
fn sigterm_with_an_open_handler_stream_stops_at_once_in_ty_start() {
    if !SplitProject::python_runs() {
        return;
    }
    let root = SplitProject::create_with(
        SplitProject::GOOD,
        (
            "server/controllers/ForeverController.py",
            SplitProject::FOREVER,
        ),
    );
    let mut server = SplitProject::start_bundled(root.path());
    let port = SplitProject::port_of(&mut server);
    let _stream = SplitProject::open_stream(port);
    let signalled = Instant::now();
    SplitProject::signal(server.id(), "-TERM");
    let status = server.wait().expect("ty start exits");
    let took = signalled.elapsed();
    assert!(status.success(), "{status}");
    assert!(took < Duration::from_secs(3), "{took:?}");
}

#[cfg(unix)]
#[test]
fn a_request_slower_than_the_grace_ends_within_one_grace_in_the_split() {
    let root = SplitProject::create_with(
        SplitProject::GOOD,
        (
            "server/controllers/SlowController.js",
            SplitProject::OVER_GRACE_SLOW,
        ),
    );
    let mut server = SplitProject::serve_with_grace(root.path());
    let port = SplitProject::port_of(&mut server);
    let (answer, took, status) = SplitProject::over_grace_shutdown(&mut server, port);
    assert!(status.success(), "{status}");
    assert!(took < Duration::from_millis(3_500), "{took:?}");
    assert!(
        answer.starts_with("HTTP/1.1 503"),
        "took {took:?}, answer {answer:?}"
    );
}

#[cfg(unix)]
#[test]
fn a_request_slower_than_the_grace_ends_within_one_grace_in_ty_start() {
    let root = SplitProject::create_with(
        SplitProject::GOOD,
        (
            "server/controllers/SlowController.js",
            SplitProject::OVER_GRACE_SLOW,
        ),
    );
    let mut server = SplitProject::start_with_grace(root.path());
    let port = SplitProject::port_of(&mut server);
    let (answer, took, status) = SplitProject::over_grace_shutdown(&mut server, port);
    assert!(status.success(), "{status}");
    assert!(took < Duration::from_millis(3_500), "{took:?}");
    assert!(
        answer.starts_with("HTTP/1.1 503"),
        "took {took:?}, answer {answer:?}"
    );
}
