use crate::program_probe::ProgramProbe;
use std::process::Command;
use std::time::Duration;
use yckr_core::external_command::run_sync;
use yckr_source::toolchain_state::ToolchainState;

pub(crate) struct KotlinWebCompiler;

impl KotlinWebCompiler {
    pub(crate) const PROGRAM: &'static str = "kotlinc-js";
    pub(crate) const NEEDED_VERSION: &'static str = "2.1.10";
    const VERSION_FLAG: &'static str = "-version";
    const DEADLINE: Duration = Duration::from_secs(10);
    const OUTPUT_BYTES: usize = 64 * 1_024;

    pub(crate) fn state() -> ToolchainState {
        Self::installed_version_line().map_or(ToolchainState::Missing, Self::version_state)
    }

    pub(crate) fn installed_version_line() -> Option<String> {
        ProgramProbe::commands(Self::PROGRAM).find_map(Self::reported_line)
    }

    fn reported_line(mut command: Command) -> Option<String> {
        command.arg(Self::VERSION_FLAG);
        let output = run_sync(&mut command, Self::DEADLINE, Self::OUTPUT_BYTES).ok()?;
        Self::version_line(&String::from_utf8_lossy(&output.stderr)).map(String::from)
    }

    pub(crate) fn version_line(report: &str) -> Option<&str> {
        let mut lines = report.lines().map(str::trim);
        lines.find(|line| Self::version_in(line).is_some())
    }

    pub(crate) fn version_in(line: &str) -> Option<&str> {
        let mut words = line.split_whitespace();
        words.find(|word| *word == Self::PROGRAM)?;
        words.next()
    }

    pub(crate) fn version_state(line: String) -> ToolchainState {
        if Self::version_in(&line) == Some(Self::NEEDED_VERSION) {
            return ToolchainState::Ready(line);
        }
        ToolchainState::Incomplete(format!(
            "{line}, but version {} is required",
            Self::NEEDED_VERSION
        ))
    }
}
