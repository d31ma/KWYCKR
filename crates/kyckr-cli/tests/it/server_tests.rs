use std::error::Error;
use std::path::Path;
use std::process::{Command, Output};

type TestResult = Result<(), Box<dyn Error>>;

struct ServerTestProject {
    workspace: tempfile::TempDir,
}

impl ServerTestProject {
    const SETUP: &'static str =
        "@TestSetup()\nclass CounterTestSetup {\n  static configure() { return {}; }\n}\n";
    const PASSING: &'static str = "@Test(CounterTestSetup)\nexport default class CounterTest {\n  async testCounts() {\n    Assert.equals(1, 1)\n  }\n}\n";
    const FAILING: &'static str = "@Test(CounterTestSetup)\nexport default class CounterTest {\n  async testCounts() {\n    Assert.equals(1, 2)\n  }\n}\n";
    const CLIENT_UNIT: &'static str = "@Test()\nexport default class ViewTest {\n  testShows() {\n    Assert.equals(1, 2)\n  }\n}\n";
    const CLIENT_UNIT_PATH: &'static str = "client/tests/ViewTest.js";
    const COMPOSED_TYPES: &'static str = ".tachyon/types/composed.d.ts";

    fn new() -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            workspace: tempfile::tempdir()?,
        })
    }

    fn with_server_unit(unit: &str) -> Result<Self, Box<dyn Error>> {
        let project = Self::new()?;
        project.write("server/tests/CounterTestSetup.js", Self::SETUP)?;
        project.write("server/tests/CounterTest.js", unit)?;
        Ok(project)
    }

    fn write(&self, relative: &str, contents: &str) -> TestResult {
        let path = self.workspace.path().join(relative);
        let folder = path.parent().ok_or("the file has no folder")?;
        std::fs::create_dir_all(folder)?;
        std::fs::write(path, contents)?;
        Ok(())
    }

    fn path(&self) -> &Path {
        self.workspace.path()
    }

    fn kyckr_test(&self) -> std::io::Result<Output> {
        Command::new(env!("CARGO_BIN_EXE_kyckr"))
            .arg("test")
            .arg(self.path())
            .output()
    }

    fn node_available() -> bool {
        Command::new("node")
            .arg("--version")
            .output()
            .is_ok_and(|output| output.status.success())
    }

    fn text(bytes: &[u8]) -> String {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

#[test]
fn kyckr_test_runs_a_server_unit_and_writes_no_composed_types() -> TestResult {
    if !ServerTestProject::node_available() {
        return Ok(());
    }
    let project = ServerTestProject::with_server_unit(ServerTestProject::PASSING)?;
    let output = project.kyckr_test()?;
    let stdout = ServerTestProject::text(&output.stdout);
    let stderr = ServerTestProject::text(&output.stderr);
    assert!(output.status.success(), "{stdout}\n{stderr}");
    assert!(stdout.contains("  ok  CounterTest.testCounts"), "{stdout}");
    assert!(stdout.contains("1 passed, 0 failed."), "{stdout}");
    assert!(
        !project
            .path()
            .join(ServerTestProject::COMPOSED_TYPES)
            .exists(),
        "kyckr test wrote composed types"
    );
    Ok(())
}

#[test]
fn kyckr_test_reports_a_failed_case_and_exits_with_code_one() -> TestResult {
    if !ServerTestProject::node_available() {
        return Ok(());
    }
    let project = ServerTestProject::with_server_unit(ServerTestProject::FAILING)?;
    let output = project.kyckr_test()?;
    let stdout = ServerTestProject::text(&output.stdout);
    let stderr = ServerTestProject::text(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stdout}\n{stderr}");
    assert!(stdout.contains("FAIL CounterTest.testCounts"), "{stdout}");
    assert!(stdout.contains("0 passed, 1 failed."), "{stdout}");
    assert!(stderr.contains("2020"), "{stderr}");
    Ok(())
}

#[test]
fn kyckr_test_does_not_run_client_units() -> TestResult {
    if !ServerTestProject::node_available() {
        return Ok(());
    }
    let project = ServerTestProject::with_server_unit(ServerTestProject::PASSING)?;
    project.write(
        ServerTestProject::CLIENT_UNIT_PATH,
        ServerTestProject::CLIENT_UNIT,
    )?;
    let output = project.kyckr_test()?;
    let stdout = ServerTestProject::text(&output.stdout);
    let stderr = ServerTestProject::text(&output.stderr);
    assert!(output.status.success(), "{stdout}\n{stderr}");
    assert!(stdout.contains("1 passed, 0 failed."), "{stdout}");
    assert!(!stdout.contains("ViewTest"), "{stdout}");
    Ok(())
}

#[test]
fn kyckr_test_without_server_units_says_where_to_put_them() -> TestResult {
    let project = ServerTestProject::new()?;
    project.write(
        ServerTestProject::CLIENT_UNIT_PATH,
        ServerTestProject::CLIENT_UNIT,
    )?;
    let output = project.kyckr_test()?;
    let stdout = ServerTestProject::text(&output.stdout);
    assert!(output.status.success(), "{stdout}");
    assert_eq!(
        stdout,
        "No test units found. Place <Name>Test.<ext> under server/tests.\n"
    );
    Ok(())
}

#[test]
fn kyckr_test_help_says_it_writes_no_composed_types() -> TestResult {
    let output = Command::new(env!("CARGO_BIN_EXE_kyckr"))
        .args(["test", "--help"])
        .output()?;
    let stdout = ServerTestProject::text(&output.stdout);
    assert!(output.status.success(), "{stdout}");
    assert!(
        stdout.contains("It does not write composed types, a Tac artifact"),
        "{stdout}"
    );
    Ok(())
}
