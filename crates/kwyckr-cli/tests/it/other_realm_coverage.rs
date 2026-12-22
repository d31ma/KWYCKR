use crate::client_coverage_cli::{CheckResult, CoverageProject, NamedMethod, TestRun};
use std::error::Error;
use std::path::Path;
use std::time::Duration;

struct OtherRealmCoverage;

impl OtherRealmCoverage {
    const SERVER_SERVICE: &'static str = "server/services/GreetService.js";
    const SERVER_SOURCE: &'static str = "@Service\nexport default class GreetService {\n  hello() {\n    return 1\n  }\n  untested() {\n    return 2\n  }\n}\n";
    const SERVER_RECORD: &'static str = r#"{
  "realms": {"server": {"GreetService.hello": "GreetServiceTest.testHello"}},
  "languages": {"server": {"javascript": true}},
  "successful": true,
  "results": {"server": true},
  "version": 2
}"#;
    const SERVER_NUMBERS: &'static str = "coverage: 2 of 3";
    const RUN_THE_OTHER_TOOL: &'static str =
        "server coverage: not recorded or out of date. Run yckr --k test to record it.";
    const UNTESTED_SERVER_METHOD: &'static str = "GreetService.untested";
    const SETTLE: Duration = Duration::from_millis(1100);

    fn ready() -> bool {
        CoverageProject::available(NamedMethod::javascript().program)
    }

    fn project(root: &Path) -> CheckResult {
        NamedMethod::javascript().project(root, NamedMethod::javascript().called)?;
        CoverageProject::write(root, Self::SERVER_SERVICE, Self::SERVER_SOURCE)
    }

    fn write_server_record(root: &Path) -> CheckResult {
        std::thread::sleep(Self::SETTLE);
        CoverageProject::write(root, CoverageProject::RECORD, Self::SERVER_RECORD)
    }

    fn change_server_source(root: &Path) -> CheckResult {
        std::thread::sleep(Self::SETTLE);
        let changed = format!("{}\n", Self::SERVER_SOURCE);
        CoverageProject::write(root, Self::SERVER_SERVICE, &changed)
    }

    fn server_realm_kept(root: &Path) -> Result<bool, Box<dyn Error>> {
        let text = std::fs::read_to_string(root.join(CoverageProject::RECORD))?;
        let record: serde_json::Value = serde_json::from_str(&text)?;
        Ok(record["realms"]["server"]["GreetService.hello"].is_string())
    }

    fn assert_passes_without_server_failure(tested: &TestRun) {
        assert!(tested.passed, "{}", tested.report);
        assert!(
            !tested.report.contains(CoverageProject::UNCALLED_METHODS),
            "{}",
            tested.report
        );
    }

    fn assert_asks_for_the_other_tool(tested: &TestRun) {
        Self::assert_passes_without_server_failure(tested);
        assert!(
            tested.report.contains(Self::RUN_THE_OTHER_TOOL),
            "{}",
            tested.report
        );
        assert!(
            !tested.report.contains(Self::UNTESTED_SERVER_METHOD),
            "{}",
            tested.report
        );
    }
}

#[test]
fn a_current_server_record_is_shown_and_does_not_fail_the_client_run() -> CheckResult {
    if !OtherRealmCoverage::ready() {
        eprintln!("skipping the current server record check: node is unavailable");
        return Ok(());
    }
    let root = tempfile::tempdir()?;
    OtherRealmCoverage::project(root.path())?;
    OtherRealmCoverage::write_server_record(root.path())?;
    let tested = CoverageProject::test(root.path())?;
    OtherRealmCoverage::assert_passes_without_server_failure(&tested);
    assert!(
        tested.report.contains(OtherRealmCoverage::SERVER_NUMBERS),
        "{}",
        tested.report
    );
    assert!(OtherRealmCoverage::server_realm_kept(root.path())?);
    assert_eq!(
        CoverageProject::first_case(root.path(), CoverageProject::COVERED_METHOD)?.as_deref(),
        Some(CoverageProject::FIRST_CASE)
    );
    Ok(())
}

#[test]
fn a_stale_server_record_asks_for_the_other_tool() -> CheckResult {
    if !OtherRealmCoverage::ready() {
        eprintln!("skipping the stale server record check: node is unavailable");
        return Ok(());
    }
    let root = tempfile::tempdir()?;
    OtherRealmCoverage::project(root.path())?;
    OtherRealmCoverage::write_server_record(root.path())?;
    OtherRealmCoverage::change_server_source(root.path())?;
    let tested = CoverageProject::test(root.path())?;
    OtherRealmCoverage::assert_asks_for_the_other_tool(&tested);
    Ok(())
}

#[test]
fn a_missing_server_record_asks_for_the_other_tool() -> CheckResult {
    if !OtherRealmCoverage::ready() {
        eprintln!("skipping the missing server record check: node is unavailable");
        return Ok(());
    }
    let root = tempfile::tempdir()?;
    OtherRealmCoverage::project(root.path())?;
    let tested = CoverageProject::test(root.path())?;
    OtherRealmCoverage::assert_asks_for_the_other_tool(&tested);
    Ok(())
}
