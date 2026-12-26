use crate::required_toolchain::RequiredToolchain;
use std::process::{Command, Stdio};

pub(super) struct ScriptRuntime;

impl ScriptRuntime {
    const DENO: &'static str = "deno";
    const OLDEST_DENO: u32 = 2;

    pub(super) fn ready(program: &str) -> bool {
        let Some(report) = Self::version_report(program) else {
            eprintln!("skipping {program}: it is unavailable");
            return false;
        };
        Self::needed_version(program, &report)
            .is_none_or(|needed| RequiredToolchain::checked(&needed, false))
    }

    fn version_report(program: &str) -> Option<String> {
        let output = Command::new(program)
            .arg("--version")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        output
            .status
            .success()
            .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
    }

    pub(super) fn needed_version(program: &str, report: &str) -> Option<String> {
        let too_old = program == Self::DENO && Self::major(report) < Self::OLDEST_DENO;
        too_old.then(|| {
            format!(
                "Deno {} or newer (PATH finds {})",
                Self::OLDEST_DENO,
                report.lines().next().unwrap_or_default()
            )
        })
    }

    fn major(report: &str) -> u32 {
        report
            .split_whitespace()
            .nth(1)
            .and_then(|version| version.split('.').next())
            .and_then(|major| major.parse().ok())
            .unwrap_or_default()
    }
}
