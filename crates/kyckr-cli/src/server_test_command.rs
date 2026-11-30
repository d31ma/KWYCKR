use crate::project_root::ProjectRoot;
use crate::server_test_runner::ServerTestRunner;
use dyckr_cli::TestResults;
use dyckr_cli::test_output::TestOutput;
use kyckr::{Failure, SimplerForms};
use std::path::{Path, PathBuf};

pub struct ServerTestCommand;

impl ServerTestCommand {
    const PRODUCT: &'static str = "kyckr";
    const NO_UNITS: &'static str =
        "No test units found. Place <Name>Test.<ext> under server/tests.";

    pub async fn execute(project: &Path, coverage: bool) -> Result<(), Failure> {
        let resolved = ProjectRoot::resolve(project)?;
        let project = resolved.as_path();
        eprint!("{}", SimplerForms::report(project));
        let units = ServerTestRunner::units(project);
        Self::run_units(project, &units, coverage).await
    }

    async fn run_units(project: &Path, units: &[PathBuf], coverage: bool) -> Result<(), Failure> {
        if units.is_empty() {
            println!("{}", Self::NO_UNITS);
            return Ok(());
        }
        let mut results = TestResults::new(TestOutput::Terminal);
        ServerTestRunner::run(project, units, &mut results).await?;
        results.report(project, coverage, Self::PRODUCT)
    }
}
