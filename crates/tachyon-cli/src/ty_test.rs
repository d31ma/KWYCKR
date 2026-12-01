use crate::CliFailure;
use crate::test_output::TestOutput;
use dyckr_cli::TestResults;
use kwyckr_cli::ClientTestRunner;
use kyckr_cli::ServerTestRunner;
use std::path::{Path, PathBuf};
use tachyon_core::{ComposedTypes, Failure, method_coverage::RecordedCalls};

pub struct TyTest;

impl TyTest {
    const UNRESOLVED: u16 = 2021;
    const CLIENT: &'static str = "client";
    const NO_UNITS: &'static str =
        "No test units found. Place <Name>Test.<ext> under server/tests or client/tests.";

    pub async fn execute(project: &Path, coverage: bool) -> Result<(), Failure> {
        let resolved = project
            .canonicalize()
            .map_err(|error| Self::unresolved(&error))?;
        let project = resolved.as_path();
        eprint!("{}", tachyon_core::SimplerForms::report(project));
        ComposedTypes::write(project)?;
        RecordedCalls::invalidate(project)?;
        let results = Self::run_units(project, TestOutput::Terminal).await?;
        Self::finish(project, results, coverage)
    }

    pub async fn record_calls(project: &Path) -> Result<RecordedCalls, Failure> {
        ComposedTypes::write(project)?;
        RecordedCalls::invalidate(project)?;
        let results = Self::run_units(project, TestOutput::Quiet).await?;
        let mut calls = Self::calls_of(results)?;
        calls.set_successful(true);
        calls.write(project)?;
        Ok(calls)
    }

    fn finish(project: &Path, results: Option<TestResults>, coverage: bool) -> Result<(), Failure> {
        let Some(results) = results else {
            println!("{}", Self::NO_UNITS);
            return Ok(());
        };
        results.finish(project, coverage)
    }

    fn calls_of(results: Option<TestResults>) -> Result<RecordedCalls, Failure> {
        results.map_or_else(|| Ok(RecordedCalls::default()), TestResults::preview_calls)
    }

    async fn run_units(project: &Path, output: TestOutput) -> Result<Option<TestResults>, Failure> {
        let server = ServerTestRunner::units(project);
        let client = tachyon_core::client_tests::units(project, Self::CLIENT);
        let found = Self::any_units(&server, &client);
        Self::run_found(found, project, (&server, &client), output).await
    }

    fn any_units(server: &[PathBuf], client: &[PathBuf]) -> bool {
        [server.is_empty(), client.is_empty()] != [true, true]
    }

    async fn run_found(
        found: bool,
        project: &Path,
        units: (&[PathBuf], &[PathBuf]),
        output: TestOutput,
    ) -> Result<Option<TestResults>, Failure> {
        if !found {
            return Ok(None);
        }
        let mut results = TestResults::new(output);
        ServerTestRunner::run(project, units.0, &mut results).await?;
        Self::run_client(project, units.1, &mut results);
        Ok(Some(results))
    }

    fn run_client(project: &Path, client: &[PathBuf], results: &mut TestResults) {
        for relative in client {
            ClientTestRunner::run_unit(project, relative, results);
        }
    }

    fn unresolved(error: &std::io::Error) -> Failure {
        CliFailure::create(
            Self::UNRESOLVED,
            format!("Cannot resolve the project directory: {error}"),
            "Pass a directory that exists, or run the command inside the project.",
        )
    }
}
