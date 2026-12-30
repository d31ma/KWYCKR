use crate::process_guard::ProcessGuard;
use std::error::Error;
use std::io::Read as _;
use std::os::unix::fs::PermissionsExt as _;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

struct LinkedStop {
    root: tempfile::TempDir,
    tools: tempfile::TempDir,
}

impl LinkedStop {
    const WAIT: Duration = Duration::from_mins(1);

    fn create() -> Result<Self, Box<dyn Error>> {
        let root = tempfile::tempdir()?;
        let marker = root.path().display().to_string();
        let service = format!(
            "@Service\nexport default class SlowService {{\n  @OnStart\n  initialize(): void {{\n    console.log('{marker}')\n  }}\n}}\n"
        );
        for (relative, text) in [
            ("client/pages/view.html", String::from("<test-view1 />")),
            (
                "client/components/test/view1/view.html",
                String::from("<main>Ready</main>"),
            ),
            ("client/services/SlowService.ts", service),
        ] {
            let path = root.path().join(relative);
            std::fs::create_dir_all(path.parent().ok_or("parent folder")?)?;
            std::fs::write(path, text)?;
        }
        let tools = tempfile::tempdir()?;
        let found = Command::new("sh")
            .args(["-c", "command -v node"])
            .output()?;
        let node = String::from_utf8(found.stdout)?.trim().to_owned();
        let tsc = tools.path().join("tsc");
        let script = format!(
            "#!/bin/sh\ncase \"$1\" in --version) echo 'Version 6.0.2'; exit 0;; esac\nexec '{node}' -e 'setTimeout(() => {{}}, 60000)'\n"
        );
        std::fs::write(&tsc, script)?;
        std::fs::set_permissions(&tsc, std::fs::Permissions::from_mode(0o755))?;
        Ok(Self { root, tools })
    }

    fn serve(&self) -> Result<Child, Box<dyn Error>> {
        let path = format!("{}:{}", self.tools.path().display(), std::env::var("PATH")?);
        Ok(Command::new(env!("CARGO_BIN_EXE_kwyckr"))
            .args(["serve", "--no-watch", "--port", "0"])
            .arg(self.root.path())
            .env("PATH", path)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?)
    }

    fn children_of(parent: u32) -> Result<Vec<u32>, Box<dyn Error>> {
        let listing = Command::new("ps")
            .args(["-A", "-o", "pid=,ppid="])
            .output()?;
        Ok(String::from_utf8_lossy(&listing.stdout)
            .lines()
            .filter_map(|line| {
                let mut fields = line.split_whitespace();
                let process: u32 = fields.next()?.parse().ok()?;
                let owner: u32 = fields.next()?.parse().ok()?;
                (owner == parent).then_some(process)
            })
            .collect())
    }

    fn slow_tsc(parent: u32) -> Result<u32, Box<dyn Error>> {
        let deadline = Instant::now() + Self::WAIT;
        let mut found = Self::children_of(parent)?;
        while found.is_empty() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
            found = Self::children_of(parent)?;
        }
        Ok(found.first().copied().ok_or("no slow tsc process")?)
    }

    fn exited(server: &mut Child) -> Result<std::process::ExitStatus, Box<dyn Error>> {
        let deadline = Instant::now() + Self::WAIT;
        let mut status = server.try_wait()?;
        while status.is_none() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
            status = server.try_wait()?;
        }
        Ok(status.ok_or("kwyckr serve did not exit")?)
    }

    fn alive(pid: u32) -> Result<bool, Box<dyn Error>> {
        let listing = Command::new("ps").args(["-A", "-o", "pid="]).output()?;
        Ok(String::from_utf8_lossy(&listing.stdout)
            .lines()
            .any(|line| line.trim() == pid.to_string()))
    }
}

#[test]
fn a_stop_during_the_linked_start_ends_kwyckr_serve_quietly_and_ends_tsc()
-> Result<(), Box<dyn Error>> {
    let project = LinkedStop::create()?;
    let mut server = project.serve()?;
    let _guard = ProcessGuard::watch(server.id())?;
    let tsc = LinkedStop::slow_tsc(server.id())?;
    std::thread::sleep(Duration::from_secs(2));
    let sent = Command::new("/bin/kill")
        .args(["-INT", &server.id().to_string()])
        .status()?;
    assert!(sent.success());
    let status = LinkedStop::exited(&mut server)?;
    let mut output = String::new();
    if let Some(mut pipe) = server.stderr.take() {
        pipe.read_to_string(&mut output)?;
    }
    assert_eq!(status.code(), Some(0), "{output}");
    assert!(!output.contains("KW2116"), "{output}");
    assert!(!LinkedStop::alive(tsc)?, "tsc is left");
    std::thread::sleep(Duration::from_secs(5));
    assert!(!LinkedStop::alive(tsc)?, "tsc is left 5 s later");
    Ok(())
}
