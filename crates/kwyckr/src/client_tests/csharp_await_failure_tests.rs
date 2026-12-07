#![allow(clippy::expect_used)]

use std::path::Path;

struct AwaitFailureProject;

impl AwaitFailureProject {
    const SETUP_PATH: &'static str = "client/tests/AsyncTestSetup.cs";
    const UNIT_PATH: &'static str = "client/tests/AsyncServiceTest.cs";
    const SETUP: &'static str = "[TestSetup]\npublic sealed class AsyncTestSetup {\n    public static BehaviorAdapters configure(BehaviorExecution execution) { return new BehaviorAdapters(); }\n}\n";
    const UNIT: &'static str = "[Test(typeof(AsyncTestSetup))]\npublic sealed class AsyncServiceTest {\n    public async System.Threading.Tasks.Task testFailsAfterAnAwait() {\n        await System.Threading.Tasks.Task.Yield();\n        Assert.equals(1, 2, \"after an await\");\n    }\n\n    public async System.Threading.Tasks.Task testPassesAfterAnAwait() {\n        await System.Threading.Tasks.Task.Yield();\n        Assert.equals(2, 2);\n    }\n}\n";

    fn report() -> super::TestReport {
        let root = tempfile::tempdir().expect("project");
        for (relative, source) in [
            (Self::SETUP_PATH, Self::SETUP),
            (Self::UNIT_PATH, Self::UNIT),
        ] {
            let path = root.path().join(relative);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("directories");
            std::fs::write(path, source).expect("source");
        }
        super::run(root.path(), Path::new(Self::UNIT_PATH))
            .unwrap_or_else(|failure| panic!("tac: {failure:?}"))
    }

    fn outcomes(report: &super::TestReport) -> Vec<(&str, bool)> {
        report
            .cases
            .iter()
            .map(|case| (case.name.as_str(), case.passed))
            .collect()
    }

    fn first_error(report: &super::TestReport) -> &str {
        report.cases[0].error.as_deref().unwrap_or_default()
    }
}

#[test]
fn a_csharp_case_that_fails_after_an_await_is_reported_as_failed() {
    if !crate::required_toolchain::RequiredToolchain::answers("dotnet", "--version") {
        return;
    }
    let report = AwaitFailureProject::report();
    assert_eq!(
        AwaitFailureProject::outcomes(&report),
        [
            ("testFailsAfterAnAwait", false),
            ("testPassesAfterAnAwait", true),
        ],
        "tac: {:?}",
        report.cases
    );
    assert!(
        AwaitFailureProject::first_error(&report).starts_with("after an await"),
        "tac: {:?}",
        report.cases
    );
}
