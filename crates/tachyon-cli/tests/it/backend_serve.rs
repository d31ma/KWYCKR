#![allow(clippy::expect_used)]

#[cfg(unix)]
use std::io::{BufRead, BufReader, Read, Write};
#[cfg(unix)]
use std::net::TcpStream;
#[cfg(unix)]
use std::process::Child;
use std::process::{Command, Stdio};
#[cfg(unix)]
use std::sync::mpsc;
#[cfg(unix)]
use std::time::{Duration, Instant};
#[cfg(unix)]
use tachyon_core::{BackendProcess, BackendReady, StartStop};

struct BackendProject;

impl BackendProject {
    #[cfg(unix)]
    const SECRET: &'static str = "cli-backend-test-secret-7f3a";

    #[cfg(unix)]
    const BROKEN_CONTROLLER: &'static str = "@RequestRoute(\"/items\")\n@Public\nclass ItemsController {\n  @GetRoute\n  getItems() { return [2, 2] }\n}\n";

    #[cfg(unix)]
    const SLOW: &'static str = "@RequestRoute(\"/slow\")\n@Public\nclass SlowController {\n  static _WAIT_MS = 3000\n\n  @GetRoute\n  getSlow() {\n    return this.#waited()\n  }\n\n  #waited() {\n    const end = Date.now() + SlowController._WAIT_MS\n    while (Date.now() < end) {\n      Math.sqrt(end)\n    }\n    return ['late']\n  }\n}\n";

    #[cfg(unix)]
    fn create_with_slow() -> tempfile::TempDir {
        let root = Self::create();
        std::fs::write(
            root.path().join("server/controllers/SlowController.js"),
            Self::SLOW,
        )
        .expect("slow controller");
        root
    }

    #[cfg(unix)]
    fn slow_answer(port: u16) -> std::thread::JoinHandle<String> {
        std::thread::spawn(move || {
            let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
            stream
                .set_read_timeout(Some(Duration::from_secs(30)))
                .expect("timeout");
            let request = format!(
                "GET /slow HTTP/1.1\r\nHost: localhost\r\nAccept: application/json\r\nx-tachyon-backend-secret: {}\r\nConnection: close\r\n\r\n",
                Self::SECRET
            );
            stream.write_all(request.as_bytes()).expect("write");
            let mut answer = String::new();
            let _read = stream.read_to_string(&mut answer);
            answer
        })
    }

    #[cfg(unix)]
    fn started_slow() -> (
        tempfile::TempDir,
        Child,
        std::process::ChildStdin,
        std::thread::JoinHandle<String>,
    ) {
        let root = Self::create_with_slow();
        let mut child = Self::spawn(root.path());
        let mut input = child.stdin.take().expect("stdin");
        writeln!(input, "{}", Self::SECRET).expect("secret");
        let line = Self::first_line(&mut child);
        let port = BackendReady::port(line.as_bytes()).expect("a ready line with a port");
        let slow = Self::slow_answer(port);
        std::thread::sleep(Duration::from_secs(1));
        (root, child, input, slow)
    }

    #[cfg(unix)]
    fn create_broken() -> tempfile::TempDir {
        let root = Self::create();
        std::fs::write(
            root.path().join("server/controllers/ItemsController.js"),
            Self::BROKEN_CONTROLLER,
        )
        .expect("broken controller");
        root
    }

    fn create() -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        for (relative, text) in [
            ("client/pages/tac.html", "<test-view1 />"),
            (
                "client/components/test/view1/tac.html",
                "<main>Ready</main>",
            ),
            (
                "server/controllers/ItemsController.js",
                "@RequestRoute(\"/items\")\n@Public\nclass ItemsController {\n  @GetRoute\n  getItems() { return [1, 2] }\n}\n",
            ),
        ] {
            let path = root.path().join(relative);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("folders");
            std::fs::write(path, text).expect("file");
        }
        root
    }

    fn command(root: &std::path::Path) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ty"));
        command.args(["serve", "--backend"]).arg(root);
        command
    }

    #[cfg(unix)]
    fn spawn(root: &std::path::Path) -> Child {
        Self::command(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn ty serve --backend")
    }

    #[cfg(unix)]
    fn first_line(child: &mut Child) -> String {
        let stdout = child.stdout.take().expect("stdout");
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            let mut line = String::new();
            let _read = reader.read_line(&mut line);
            let _sent = sender.send((line, reader));
        });
        let (line, mut reader) = receiver
            .recv_timeout(Duration::from_mins(5))
            .expect("the ready line within 5 minutes");
        std::thread::spawn(move || {
            let mut rest = String::new();
            let _read = reader.read_to_string(&mut rest);
        });
        line
    }

    #[cfg(unix)]
    fn ask(port: u16, headers: &str) -> String {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
        stream
            .set_read_timeout(Some(Duration::from_mins(2)))
            .expect("timeout");
        let request = format!(
            "GET /items HTTP/1.1\r\nHost: localhost\r\nAccept: application/json\r\n{headers}Connection: close\r\n\r\n"
        );
        stream.write_all(request.as_bytes()).expect("write");
        let mut answer = String::new();
        stream.read_to_string(&mut answer).expect("read");
        answer
    }

    #[cfg(unix)]
    fn process_line(pid: u32) -> String {
        let output = Command::new("ps")
            .args(["-o", "pid=,command=", "-p", &pid.to_string()])
            .output()
            .expect("ps");
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    }

    #[cfg(unix)]
    fn wait_for_exit(child: &mut Child) -> std::process::ExitStatus {
        let deadline = Instant::now() + Duration::from_secs(30);
        let mut status = child.try_wait().expect("status");
        while status.is_none() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
            status = child.try_wait().expect("status");
        }
        status.expect("the backend exits within 30 s after its input closes")
    }
}

#[cfg(unix)]
#[test]
fn ty_serve_backend_reads_its_secret_from_input_and_exits_when_the_input_closes() {
    let root = BackendProject::create();
    let mut child = BackendProject::spawn(root.path());
    let mut input = child.stdin.take().expect("stdin");
    writeln!(input, "{}", BackendProject::SECRET).expect("secret");
    let line = BackendProject::first_line(&mut child);
    let port = BackendReady::port(line.as_bytes()).expect("a ready line with a port");
    let process = BackendProject::process_line(child.id());
    println!("ps -o pid=,command= -p {}: {process}", child.id());
    let refused = BackendProject::ask(port, "");
    let answered = BackendProject::ask(
        port,
        &format!("x-tachyon-backend-secret: {}\r\n", BackendProject::SECRET),
    );
    drop(input);
    let status = BackendProject::wait_for_exit(&mut child);
    assert!(line.starts_with(BackendReady::PREFIX), "{line}");
    assert!(process.contains("serve --backend"), "{process}");
    assert!(!process.contains(BackendProject::SECRET), "{process}");
    assert!(refused.starts_with("HTTP/1.1 403"), "{refused}");
    assert!(answered.starts_with("HTTP/1.1 200"), "{answered}");
    assert!(answered.ends_with("[1,2]"), "{answered}");
    assert!(status.success(), "{status}");
}

#[test]
fn ty_serve_backend_without_a_secret_stops_with_a_clear_message() {
    let root = BackendProject::create();
    let output = BackendProject::command(root.path())
        .stdin(Stdio::null())
        .output()
        .expect("run");
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(
        errors.contains("The backend server needs its secret on standard input."),
        "{errors}"
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
}

#[cfg(unix)]
#[test]
fn the_launcher_starts_the_real_backend_and_stops_it() {
    let root = BackendProject::create();
    let shown = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let process = BackendProcess::start_with_output(
        BackendProject::command(root.path()),
        Box::new(SharedOutput(std::sync::Arc::clone(&shown))),
        StartStop::default(),
    )
    .expect("the backend is ready");
    let refused = BackendProject::ask(process.port(), "");
    let status = process.stop().expect("the backend stops");
    assert!(refused.starts_with("HTTP/1.1 403"), "{refused}");
    assert!(status.success(), "{status}");
    assert_eq!(
        String::from_utf8_lossy(&shown.lock().expect("output")),
        "",
        "the ready line is never shown"
    );
}

#[cfg(unix)]
struct SharedOutput(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

#[cfg(unix)]
impl Write for SharedOutput {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        self.0.lock().expect("output").extend_from_slice(buffer);
        Ok(buffer.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(unix)]
#[test]
fn ty_serve_backend_reports_a_start_failure_as_one_line_and_prints_nothing_else() {
    let root = BackendProject::create_broken();
    let mut child = BackendProject::command(root.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn ty serve --backend");
    let mut input = child.stdin.take().expect("stdin");
    writeln!(input, "{}", BackendProject::SECRET).expect("secret");
    let output = child.wait_with_output().expect("the backend stops");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let errors = String::from_utf8_lossy(&output.stderr);
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(output.status.code(), Some(1), "{stdout}{errors}");
    assert_eq!(lines.len(), 1, "{stdout}");
    assert!(
        lines[0].starts_with(BackendReady::FAILED_PREFIX),
        "{stdout}"
    );
    let failure = BackendReady::failure(lines[0].as_bytes()).expect("a failure");
    assert!(failure.to_string().contains("appears 2 times"), "{failure}");
    assert!(!errors.contains("appears 2 times"), "{errors}");
}

#[cfg(unix)]
#[test]
fn the_launcher_gives_back_the_backend_start_failure() {
    let root = BackendProject::create_broken();
    let shown = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let started = BackendProcess::start_with_output(
        BackendProject::command(root.path()),
        Box::new(SharedOutput(std::sync::Arc::clone(&shown))),
        StartStop::default(),
    );
    let Err(failure) = started else {
        panic!("a broken backend must not be ready");
    };
    assert!(failure.to_string().contains("appears 2 times"), "{failure}");
    assert!(
        !failure.to_string().contains("stopped before it was ready"),
        "{failure}"
    );
    assert_eq!(String::from_utf8_lossy(&shown.lock().expect("output")), "");
}

#[cfg(unix)]
#[test]
fn a_backend_whose_input_closes_without_a_stop_line_drains_with_the_full_grace() {
    let (_root, mut child, input, slow) = BackendProject::started_slow();
    drop(input);
    let answer = slow.join().expect("slow request");
    let status = BackendProject::wait_for_exit(&mut child);
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    assert!(answer.ends_with("[\"late\"]"), "{answer}");
    assert!(status.success(), "{status}");
}

#[cfg(unix)]
fn drains_on(signal: &str) {
    let (_root, mut child, input, slow) = BackendProject::started_slow();
    let signalled = Command::new("kill")
        .args([&format!("-{signal}"), &child.id().to_string()])
        .status()
        .expect("kill");
    let answer = slow.join().expect("slow request");
    let status = BackendProject::wait_for_exit(&mut child);
    drop(input);
    assert!(signalled.success());
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    assert!(answer.ends_with("[\"late\"]"), "{answer}");
    assert!(status.success(), "{status}");
    assert_eq!(status.code(), Some(0), "{status}");
}

#[cfg(unix)]
#[test]
fn a_backend_that_gets_sigterm_before_a_stop_line_drains_with_the_full_grace() {
    drains_on("TERM");
}

#[cfg(unix)]
#[test]
fn a_backend_that_gets_sigint_before_a_stop_line_drains_with_the_full_grace() {
    drains_on("INT");
}

#[cfg(unix)]
#[test]
fn a_stop_line_with_no_time_left_ends_the_backend_at_once() {
    let (_root, mut child, mut input, slow) = BackendProject::started_slow();
    let stopped = Instant::now();
    writeln!(input, "{}", BackendReady::stop_line(Duration::ZERO)).expect("stop line");
    drop(input);
    let status = BackendProject::wait_for_exit(&mut child);
    let took = stopped.elapsed();
    let answer = slow.join().expect("slow request");
    assert!(answer.starts_with("HTTP/1.1 503"), "{answer}");
    assert!(took < Duration::from_millis(1_800), "{took:?}");
    assert!(status.success(), "{status}");
}
