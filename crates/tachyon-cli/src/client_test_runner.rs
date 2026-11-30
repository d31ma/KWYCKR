use dyckr_cli::TestResults;
use std::path::Path;

pub(crate) struct ClientTestRunner;

impl ClientTestRunner {
    pub(crate) fn run_unit(project: &Path, relative: &Path, results: &mut TestResults) {
        let portable = relative.to_string_lossy().replace('\\', "/");
        let language = relative
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default();
        let outcome = tachyon_core::client_tests::run(project, relative);
        results.add_unit("client", language, outcome.is_ok());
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
            results.add_calls("client", &first_case, &case.called);
        }
    }
}
