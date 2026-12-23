use crate::client_results::ClientResults;
use crate::client_test_runner::ClientTestRunner;
use crate::other_realm::OtherRealm;
use kwyckr::TerminalText;
use kwyckr::method_coverage::RecordedCalls;
use kwyckr::{ComposedTypes, Failure, SimplerForms, WebCompiler};
use std::path::{Path, PathBuf};
use yckr_cli::ProjectRoot;

pub struct ClientTestCommand;

impl ClientTestCommand {
    const PAGES: &'static str = "client/pages";
    const NO_UNITS: &'static str =
        "No test units found. Place <Name>Test.<ext> under client/tests.";

    pub fn execute(project: &Path, coverage: bool) -> Result<(), Failure> {
        let resolved = ProjectRoot::resolve(project)?;
        let project = resolved.as_path();
        let other = OtherRealm::read(project);
        TerminalText::error_block(&SimplerForms::report(project));
        ComposedTypes::write(project)?;
        RecordedCalls::invalidate_realm(project, ClientResults::REALM)?;
        let units = kwyckr::client_tests::units(project, ClientResults::REALM);
        Self::run_units(project, &units, &other, coverage)
    }

    fn run_units(
        project: &Path,
        units: &[PathBuf],
        other: &OtherRealm,
        coverage: bool,
    ) -> Result<(), Failure> {
        if units.is_empty() {
            println!("{}", Self::NO_UNITS);
            return Ok(());
        }
        Self::check_pages(project)?;
        let results = Self::run_all(project, units);
        results.finish(project, other, coverage)
    }

    fn check_pages(project: &Path) -> Result<(), Failure> {
        if project.join(Self::PAGES).is_dir() {
            return WebCompiler::check_pages(project);
        }
        Ok(())
    }

    fn run_all(project: &Path, units: &[PathBuf]) -> ClientResults {
        let mut results = ClientResults::new();
        for relative in units {
            ClientTestRunner::run_unit(project, relative, &mut results);
        }
        results
    }
}
