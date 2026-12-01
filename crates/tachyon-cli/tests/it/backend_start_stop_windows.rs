use std::error::Error;
use std::io::{Read as _, Write as _};
use std::os::windows::process::CommandExt as _;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

struct ConsoleStop;

impl ConsoleStop {
    const NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    const CONTROL_C_EXIT: i32 = 0xC000_013A_u32.cast_signed();
    const SCRIPT: &'static str = "Add-Type -TypeDefinition 'using System.Runtime.InteropServices; public static class ConsoleEvents { [DllImport(\"kernel32.dll\", SetLastError = true)] public static extern bool GenerateConsoleCtrlEvent(uint ctrlEvent, uint processGroupId); }'; if (-not [ConsoleEvents]::GenerateConsoleCtrlEvent(1, [uint32]$env:TY_TEST_GROUP)) { exit 1 }\n";
    const CONTROLLER: &'static str = "@RequestRoute(\"/items\")\n@Public\nclass ItemsController {\n  @GetRoute\n  getItems() { return [1, 2] }\n}\n";
    const WAIT: Duration = Duration::from_mins(2);

    fn project() -> Result<tempfile::TempDir, Box<dyn Error>> {
        let root = tempfile::tempdir()?;
        for (relative, text) in [
            ("client/pages/tac.html", "<test-view1 />"),
            (
                "client/components/test/view1/tac.html",
                "<main>Ready</main>",
            ),
            ("server/controllers/ItemsController.js", Self::CONTROLLER),
        ] {
            let path = root.path().join(relative);
            std::fs::create_dir_all(path.parent().ok_or("parent folder")?)?;
            std::fs::write(path, text)?;
        }
        Ok(root)
    }

    fn serve(root: &std::path::Path) -> Result<Child, Box<dyn Error>> {
        Ok(Command::new(env!("CARGO_BIN_EXE_ty"))
            .args(["serve", "--no-watch", "--port", "0"])
            .arg(root)
            .creation_flags(Self::NEW_PROCESS_GROUP)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?)
    }

    fn send_ctrl_break(group: u32) -> Result<(), Box<dyn Error>> {
        let mut shell = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", "-"])
            .env("TY_TEST_GROUP", group.to_string())
            .stdin(Stdio::piped())
            .spawn()?;
        shell
            .stdin
            .take()
            .ok_or("powershell stdin")?
            .write_all(Self::SCRIPT.as_bytes())?;
        let status = shell.wait()?;
        assert!(status.success(), "GenerateConsoleCtrlEvent: {status}");
        Ok(())
    }

    fn ended(child: &mut Child) -> Result<(ExitStatus, String), Box<dyn Error>> {
        let deadline = Instant::now() + Self::WAIT;
        let mut status = child.try_wait()?;
        while status.is_none() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
            status = child.try_wait()?;
        }
        let status = status.ok_or("ty serve did not exit")?;
        let mut text = String::new();
        if let Some(mut pipe) = child.stderr.take() {
            pipe.read_to_string(&mut text)?;
        }
        Ok((status, text))
    }

    fn backends(server: u32) -> Result<Vec<String>, Box<dyn Error>> {
        let filter = format!("ParentProcessId={server}");
        let listing = Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                &format!("Get-CimInstance Win32_Process -Filter '{filter}' | ForEach-Object {{ $_.ProcessId }}"),
            ])
            .output()?;
        Ok(String::from_utf8_lossy(&listing.stdout)
            .lines()
            .map(|line| line.trim().to_owned())
            .filter(|line| !line.is_empty())
            .collect())
    }

    fn alive(pid: &str) -> Result<bool, Box<dyn Error>> {
        let listing = Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH"])
            .output()?;
        Ok(String::from_utf8_lossy(&listing.stdout).contains(pid))
    }

    fn stop_after(delay: Duration) -> Result<(ExitStatus, String, Vec<String>), Box<dyn Error>> {
        let root = Self::project()?;
        let mut server = Self::serve(root.path())?;
        std::thread::sleep(delay);
        let backends = Self::backends(server.id())?;
        Self::send_ctrl_break(server.id())?;
        let (status, text) = Self::ended(&mut server)?;
        Ok((status, text, backends))
    }

    fn assert_quiet_stop(
        status: ExitStatus,
        text: &str,
        backends: &[String],
    ) -> Result<(), Box<dyn Error>> {
        assert_ne!(status.code(), Some(Self::CONTROL_C_EXIT), "{text}");
        assert_eq!(status.code(), Some(0), "{text}");
        assert!(!text.contains("TY2116"), "{text}");
        assert!(!text.contains("stopped before it was ready"), "{text}");
        std::thread::sleep(Duration::from_secs(5));
        for pid in backends {
            assert!(!Self::alive(pid)?, "backend {pid} is left");
        }
        Ok(())
    }
}

#[test]
fn ctrl_break_during_the_start_of_ty_serve_stops_it_quietly() -> Result<(), Box<dyn Error>> {
    let (status, text, backends) = ConsoleStop::stop_after(Duration::from_millis(1500))?;
    ConsoleStop::assert_quiet_stop(status, &text, &backends)
}

#[test]
fn ctrl_break_after_ty_serve_started_stops_it_quietly() -> Result<(), Box<dyn Error>> {
    let (status, text, backends) = ConsoleStop::stop_after(Duration::from_secs(20))?;
    ConsoleStop::assert_quiet_stop(status, &text, &backends)
}
