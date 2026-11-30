use crate::server_test_runner::ServerTestRunner;
use dyckr_cli::test_output::TestOutput;
use dyckr_cli::{CliFailure, TestResults};
use kyckr::method_coverage::RecordedCalls;
use kyckr::{Failure, SimplerForms};
use std::path::{Path, PathBuf};

pub struct ServerTestCommand;

impl ServerTestCommand {
    const NO_UNITS: &'static str =
        "No test units found. Place <Name>Test.<ext> under server/tests.";

    pub async fn execute(project: &Path, coverage: bool) -> Result<(), Failure> {
        let resolved = Self::resolve(project)?;
        let project = resolved.as_path();
        eprint!("{}", SimplerForms::report(project));
        RecordedCalls::invalidate(project)?;
        let units = ServerTestRunner::units(project);
        Self::run_units(project, &units, coverage).await
    }

    fn resolve(project: &Path) -> Result<PathBuf, Failure> {
        project.canonicalize().map_err(|error| {
            CliFailure::create(
                2021,
                format!("Cannot resolve the project directory: {error}"),
                "Pass a directory that exists, or run the command inside the project.",
            )
        })
    }

    async fn run_units(project: &Path, units: &[PathBuf], coverage: bool) -> Result<(), Failure> {
        if units.is_empty() {
            println!("{}", Self::NO_UNITS);
            return Ok(());
        }
        let mut results = TestResults::new(TestOutput::Terminal);
        ServerTestRunner::run(project, units, &mut results).await?;
        results.finish(project, coverage)
    }
}
