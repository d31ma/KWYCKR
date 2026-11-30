use crate::cli_failure::CliFailure;
use crate::coverage_gate::CoverageGate;
use crate::test_output::TestOutput;
use dyckr::failure::Failure;
use dyckr_source::method_coverage::RecordedCalls;
use std::path::Path;

pub struct TestResults {
    passed: usize,
    failed: usize,
    calls: RecordedCalls,
    output: TestOutput,
}

impl TestResults {
    #[must_use]
    pub fn new(output: TestOutput) -> Self {
        Self {
            passed: 0,
            failed: 0,
            calls: RecordedCalls::default(),
            output,
        }
    }

    pub fn add_unit(&mut self, realm: &str, language: &str, answered: bool) {
        self.calls.add_unit(realm, language, answered);
    }

    pub fn unit_failed(&mut self, portable: &str, message: &str) {
        self.failed += 1;
        self.output.failure(&format!("FAIL {portable}: {message}"));
    }

    pub fn add_calls(&mut self, realm: &str, case: &str, called: &[String]) {
        self.calls.add(realm, case, called);
    }

    pub fn record(&mut self, unit: &str, name: &str, passed: bool, error: Option<&str>) {
        if passed {
            self.passed += 1;
            self.output.line(&format!("  ok  {unit}.{name}"));
            return;
        }
        self.failed += 1;
        let reason = error.unwrap_or("failed");
        self.output
            .failure(&format!("FAIL {unit}.{name}: {reason}"));
    }

    pub fn preview_calls(self) -> Result<RecordedCalls, Failure> {
        if self.failed == 0 {
            return Ok(self.calls);
        }
        Err(Self::failed_cases())
    }

    pub fn finish(&self, project: &Path, coverage: bool) -> Result<(), Failure> {
        println!("{} passed, {} failed.", self.passed, self.failed);
        let mut calls = self.calls.clone();
        calls.set_successful(self.failed == 0);
        calls.write(project)?;
        let uncovered = CoverageGate::print_test_report(project, self.calls.clone(), coverage)?;
        if self.failed == 0 && !uncovered {
            return Ok(());
        }
        if self.failed == 0 {
            return Err(CliFailure::create(
                2022,
                "One or more public methods of an annotated class were not called by a test case.",
                "Call each listed method from a test* case, or drop the class-level annotation.",
            ));
        }
        Err(Self::failed_cases())
    }

    fn failed_cases() -> Failure {
        CliFailure::create(
            2020,
            "One or more test cases failed.",
            "Fix the reported cases, or run one unit with ty handler invoke for its full output.",
        )
    }
}
