use crate::frontend_support::{FrontendProject, RunningProcess, TestResult};
use std::error::Error;
use std::process::ExitStatus;
use std::time::Duration;

struct KeyFileRefusal;

impl KeyFileRefusal {
    const BACKEND: &'static str = "http://127.0.0.1:9";
    const REFUSED: &'static str = "was refused";
    const EXIT_SECONDS: u64 = 60;

    fn refused(arguments: &[&str]) -> Result<(ExitStatus, String), Box<dyn Error>> {
        let project = FrontendProject::new()?;
        let mut command = project.kwyckr("serve", &["--port", "0", "--no-watch"])?;
        command.args(arguments);
        Self::finished(command)
    }

    fn finished(command: std::process::Command) -> Result<(ExitStatus, String), Box<dyn Error>> {
        let mut process = RunningProcess::start(command)?;
        let status = process
            .exit_within(Duration::from_secs(Self::EXIT_SECONDS))?
            .ok_or("kwyckr serve did not exit")?;
        let lines = process.collect_for(Duration::from_millis(200));
        Ok((status, lines.join("\n")))
    }

    fn with_key(contents: &str, mode: u32) -> Result<(ExitStatus, String), Box<dyn Error>> {
        let project = FrontendProject::new()?;
        let key = project.key_file(contents, mode)?;
        let key_text = key.to_string_lossy().into_owned();
        let command = project.kwyckr(
            "serve",
            &[
                "--port",
                "0",
                "--no-watch",
                "--backend",
                Self::BACKEND,
                "--key-file",
                key_text.as_str(),
            ],
        )?;
        Self::finished(command)
    }
}

#[test]
fn backend_without_a_key_file_is_refused() -> TestResult {
    let (status, output) = KeyFileRefusal::refused(&["--backend", KeyFileRefusal::BACKEND])?;
    assert!(!status.success(), "{output}");
    assert!(output.contains("--key-file"), "{output}");
    Ok(())
}

#[test]
fn a_key_file_others_can_read_is_refused() -> TestResult {
    let (status, output) = KeyFileRefusal::with_key(FrontendProject::VALID_KEY, 0o644)?;
    assert_eq!(status.code(), Some(1), "{output}");
    assert!(output.contains(KeyFileRefusal::REFUSED), "{output}");
    assert!(!output.contains(FrontendProject::VALID_KEY), "{output}");
    Ok(())
}

#[test]
fn a_key_file_without_one_secret_is_refused() -> TestResult {
    let (status, output) = KeyFileRefusal::with_key("short", 0o600)?;
    assert_eq!(status.code(), Some(1), "{output}");
    assert!(output.contains(KeyFileRefusal::REFUSED), "{output}");
    Ok(())
}
