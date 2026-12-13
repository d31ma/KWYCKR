use crate::client_test_runner::ClientTestRunner;
use kwyckr::TerminalText;
use kwyckr::method_coverage::RecordedCalls;
use kwyckr::{ComposedTypes, Failure, SimplerForms};
use std::path::{Path, PathBuf};
use yckr_cli::test_output::TestOutput;
use yckr_cli::{ProjectRoot, TestResults};

pub struct ClientTestCommand;

impl ClientTestCommand {
    const REALM: &'static str = "client";
    const NO_UNITS: &'static str =
        "No test units found. Place <Name>Test.<ext> under client/tests.";

    pub fn execute(project: &Path, coverage: bool) -> Result<(), Failure> {
        let resolved = ProjectRoot::resolve(project)?;
        let project = resolved.as_path();
        TerminalText::error_block(&SimplerForms::report(project));
        ComposedTypes::write(project)?;
        RecordedCalls::invalidate(project)?;
        let units = kwyckr::client_tests::units(project, Self::REALM);
        Self::run_units(project, &units, coverage)
    }

    fn run_units(project: &Path, units: &[PathBuf], coverage: bool) -> Result<(), Failure> {
        if units.is_empty() {
            println!("{}", Self::NO_UNITS);
            return Ok(());
        }
        let results = Self::run_all(project, units);
        results.finish_client(project, coverage)
    }

    fn run_all(project: &Path, units: &[PathBuf]) -> TestResults {
        let mut results = TestResults::new(TestOutput::Terminal);
        for relative in units {
            ClientTestRunner::run_unit(project, relative, &mut results);
        }
        results
    }
}
