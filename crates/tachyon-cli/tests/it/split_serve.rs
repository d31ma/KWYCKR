#![allow(clippy::expect_used)]

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

struct SplitProject;

impl SplitProject {
    const GOOD: &'static str = "@RequestRoute(\"/items\")\n@Public\nclass ItemsController {\n  @GetRoute\n  getItems() { return [1, 2] }\n}\n";
    const BROKEN: &'static str = "@RequestRoute(\"/items\")\n@Public\nclass ItemsController {\n  @GetRoute\n  getItems() { return [2, 2] }\n}\n";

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
