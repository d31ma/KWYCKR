use crate::other_realm::OtherRealm;
use crate::realm_coverage::RealmCoverage;
use kwyckr::Failure;
use kwyckr::method_coverage::RecordedCalls;
use std::path::Path;
use yckr_cli::CliFailure;
use yckr_cli::test_output::TestOutput;

pub struct ClientResults {
    passed: usize,
    failed: usize,
    calls: RecordedCalls,
    output: TestOutput,
}

impl ClientResults {
    pub const REALM: &'static str = "client";
    const FAILED_CASES: u16 = 2020;
    const UNTESTED_METHODS: u16 = 2022;

    #[must_use]
    pub fn new() -> Self {
        Self {
            passed: 0,
            failed: 0,
            calls: RecordedCalls::default(),
            output: TestOutput::Terminal,
        }
    }

    pub fn add_unit(&mut self, language: &str, answered: bool) {
        self.calls.add_unit(Self::REALM, language, answered);
    }

    pub fn unit_failed(&mut self, portable: &str, message: &str) {
        self.failed += 1;
        self.output.failure(&format!("FAIL {portable}: {message}"));
    }

    pub fn add_calls(&mut self, case: &str, called: &[String]) {
        self.calls.add(Self::REALM, case, called);
    }

    pub fn record(&mut self, unit: &str, name: &str, passed: bool, error: Option<&str>) {
        self.count(unit, name, passed, error);
    }

    fn count(&mut self, unit: &str, name: &str, passed: bool, error: Option<&str>) {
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

    pub fn finish(
        mut self,
        project: &Path,
        other: &OtherRealm,
        coverage: bool,
    ) -> Result<(), Failure> {
        println!("{} passed, {} failed.", self.passed, self.failed);
        self.calls
            .set_realm_successful(Self::REALM, self.failed == 0);
        self.calls.write_realm(project, Self::REALM)?;
        let untested = RealmCoverage::print(project, &self.calls, other, coverage)?;
        Self::verdict(self.failed, untested)
    }

    fn verdict(failed: usize, untested: bool) -> Result<(), Failure> {
        match (failed == 0, untested) {
            (true, false) => Ok(()),
            (true, true) => Err(CliFailure::create(
                Self::UNTESTED_METHODS,
                "One or more public methods of an annotated client class were not called by a test case.",
                "Call each listed method from a test* case, or drop the class-level annotation.",
            )),
            (false, _) => Err(CliFailure::create(
                Self::FAILED_CASES,
                "One or more test cases failed.",
                "Fix the reported cases.",
            )),
        }
    }
}

impl Default for ClientResults {
    fn default() -> Self {
        Self::new()
    }
}
