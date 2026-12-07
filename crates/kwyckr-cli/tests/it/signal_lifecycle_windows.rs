use std::error::Error;
use std::path::PathBuf;
use std::process::Command;

struct WindowsScript;

impl WindowsScript {
    const PYTHON: &'static str = "python";
    const SCRIPTS: &'static str = "../../scripts/windows";
    const SIGNAL_LIFECYCLE: &'static str = "signal-lifecycle.py";
    const SELF_RESTART: &'static str = "self-restart.py";

    fn run(name: &str) -> Result<(bool, String), Box<dyn Error>> {
        let script = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(Self::SCRIPTS)
            .join(name);
        let output = Command::new(Self::PYTHON)
            .arg(script)
            .arg(env!("CARGO_BIN_EXE_kwyckr"))
            .output()?;
        let printed = format!(
            "stdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        Ok((output.status.success(), printed))
    }
}

#[test]
fn ctrl_break_is_reported_and_stops_the_server_gracefully() -> Result<(), Box<dyn Error>> {
    let (passed, printed) = WindowsScript::run(WindowsScript::SIGNAL_LIFECYCLE)?;
    assert!(passed, "{printed}");
    Ok(())
}

#[test]
fn preview_restarts_itself_as_a_child_when_kwyckr_changes_on_disk() -> Result<(), Box<dyn Error>> {
    let (passed, printed) = WindowsScript::run(WindowsScript::SELF_RESTART)?;
    assert!(passed, "{printed}");
    Ok(())
}
