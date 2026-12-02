use super::execute;
use crate::Failure;
use std::path::Path;
use std::process::Command;

pub(super) struct DotnetUnit;

impl DotnetUnit {
    const OUTPUT_FOLDER: &'static str = "out";
    const ASSEMBLY: &'static str = "unit.dll";

    pub(super) fn run(directory: &Path, portable: &str) -> Result<String, Failure> {
        execute(&mut Self::command(directory), portable)
    }

    #[cfg(test)]
    pub(super) fn status(
        directory: &Path,
        portable: &str,
    ) -> Result<std::process::ExitStatus, Failure> {
        let output = super::unit_output(&mut Self::command(directory), portable)?;
        Ok(output.status)
    }

    fn command(directory: &Path) -> Command {
        let mut command = Command::new("dotnet");
        command
            .current_dir(directory)
            .arg(directory.join(Self::OUTPUT_FOLDER).join(Self::ASSEMBLY));
        command
    }
}
