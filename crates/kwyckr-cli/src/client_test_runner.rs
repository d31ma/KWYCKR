use crate::client_results::ClientResults;
use std::path::Path;

pub struct ClientTestRunner;

impl ClientTestRunner {
    pub fn run_unit(project: &Path, relative: &Path, results: &mut ClientResults) {
        let portable = relative.to_string_lossy().replace('\\', "/");
        let language = relative
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default();
        let outcome = kwyckr::client_tests::run(project, relative);
        results.add_unit(language, outcome.is_ok());
        let report = match outcome {
            Ok(report) => report,
            Err(failure) => {
                results.unit_failed(&portable, &failure.diagnostics()[0].message);
                return;
            }
        };
        for case in report.cases {
            results.record(&report.unit, &case.name, case.passed, case.error.as_deref());
            let first_case = format!("{}.{}", report.unit, case.name);
            results.add_calls(&first_case, &case.called);
        }
    }
}
