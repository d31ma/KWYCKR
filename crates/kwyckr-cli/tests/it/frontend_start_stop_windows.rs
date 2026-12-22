use std::error::Error;
use std::io::{Read as _, Write as _};
use std::os::windows::process::CommandExt as _;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

struct ConsoleStop;

impl ConsoleStop {
    const NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    const CONTROL_C_EXIT: i32 = 0xC000_013A_u32.cast_signed();
    const GROUP_MARK: &'static str = "PROCESS_GROUP";
    const SCRIPT: &'static str = "Add-Type -TypeDefinition 'using System.Runtime.InteropServices; public static class ConsoleEvents { [DllImport(\"kernel32.dll\", SetLastError = true)] public static extern bool GenerateConsoleCtrlEvent(uint ctrlEvent, uint processGroupId); }'; if (-not [ConsoleEvents]::GenerateConsoleCtrlEvent(1, PROCESS_GROUP)) { exit 1 }\n";
    const CONTROLLER: &'static str = "@RequestRoute(\"/items\")\n@Public\nclass ItemsController {\n  @GetRoute\n  getItems() { return [1, 2] }\n}\n";
    const FILES: [(&'static str, &'static str); 3] = [
        ("client/pages/view.html", "<test-view1 />"),
        (
            "client/components/test/view1/view.html",
            "<main>Ready</main>",
        ),
        ("server/controllers/ItemsController.js", Self::CONTROLLER),
    ];
    const WAIT: Duration = Duration::from_mins(2);
    const POLL: Duration = Duration::from_millis(50);
    const DURING_START: Duration = Duration::from_millis(1500);

    fn project() -> Result<tempfile::TempDir, Box<dyn Error>> {
        let root = tempfile::tempdir()?;
        for (relative, text) in Self::FILES {
            let path = root.path().join(relative);
            std::fs::create_dir_all(path.parent().ok_or("parent folder")?)?;
            std::fs::write(path, text)?;
        }
        Ok(root)
    }

    fn serve(root: &std::path::Path) -> Result<Child, Box<dyn Error>> {
        Ok(Command::new(env!("CARGO_BIN_EXE_kwyckr"))
            .arg("serve")
            .arg(root)
            .args(["--no-watch", "--port", "0"])
            .creation_flags(Self::NEW_PROCESS_GROUP)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?)
    }

    fn send_ctrl_break(group: u32) -> Result<ExitStatus, Box<dyn Error>> {
        let script = Self::SCRIPT.replace(Self::GROUP_MARK, &group.to_string());
        let mut shell = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", "-"])
            .stdin(Stdio::piped())
            .spawn()?;
        shell
            .stdin
            .take()
            .ok_or("powershell stdin")?
            .write_all(script.as_bytes())?;
        Ok(shell.wait()?)
    }

    fn ended(child: &mut Child) -> Result<(ExitStatus, String), Box<dyn Error>> {
        let deadline = Instant::now() + Self::WAIT;
        let mut status = child.try_wait()?;
        while status.is_none() && Instant::now() < deadline {
            std::thread::sleep(Self::POLL);
            status = child.try_wait()?;
        }
        let status = status.ok_or("kwyckr serve did not exit")?;
        let mut text = String::new();
        child
            .stderr
            .take()
            .ok_or("kwyckr serve stderr")?
            .read_to_string(&mut text)?;
        Ok((status, text))
    }

    fn stop_after(delay: Duration) -> Result<(ExitStatus, ExitStatus, String), Box<dyn Error>> {
        let root = Self::project()?;
        let mut server = Self::serve(root.path())?;
        std::thread::sleep(delay);
        let sent = Self::send_ctrl_break(server.id())?;
        let (status, text) = Self::ended(&mut server)?;
        Ok((sent, status, text))
    }
}

#[test]
fn ctrl_break_during_the_start_of_kwyckr_serve_stops_it_quietly() -> Result<(), Box<dyn Error>> {
    let (sent, status, text) = ConsoleStop::stop_after(ConsoleStop::DURING_START)?;
    assert!(sent.success(), "GenerateConsoleCtrlEvent: {sent}");
    assert_ne!(status.code(), Some(ConsoleStop::CONTROL_C_EXIT), "{text}");
    assert_eq!(status.code(), Some(0), "{text}");
    assert!(!text.contains("KW2116"), "{text}");
    assert!(!text.contains("stopped before it was ready"), "{text}");
    Ok(())
}
