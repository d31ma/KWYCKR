use std::error::Error;
use std::path::Path;
use std::process::Command;

type TestResult = Result<(), Box<dyn Error>>;

struct ClientTestProject;

impl ClientTestProject {
    const SETUP: &'static str =
        "@TestSetup()\nclass ViewTestSetup {\n  static configure() { return {}; }\n}\n";
    const FAILING: &'static str = "@Test(ViewTestSetup)\nexport default class ViewTest {\n  testShows() {\n    Assert.equals(1, 2)\n  }\n}\n";

    fn write(root: &Path, relative: &str, contents: &str) -> TestResult {
        let path = root.join(relative);
        let folder = path.parent().ok_or("the file has no folder")?;
        std::fs::create_dir_all(folder)?;
        std::fs::write(path, contents)?;
        Ok(())
    }

    fn node_available() -> bool {
        Command::new("node")
            .arg("--version")
            .output()
            .is_ok_and(|output| output.status.success())
    }
}

#[test]
fn a_failed_client_case_gets_a_hint_without_a_handler_command() -> TestResult {
    if !ClientTestProject::node_available() {
        return Ok(());
    }
    let project = tempfile::tempdir()?;
    ClientTestProject::write(
        project.path(),
        "client/tests/ViewTestSetup.js",
        ClientTestProject::SETUP,
    )?;
    ClientTestProject::write(
        project.path(),
        "client/tests/ViewTest.js",
        ClientTestProject::FAILING,
    )?;
    let output = Command::new(env!("CARGO_BIN_EXE_kwyckr"))
        .arg("test")
        .arg(project.path())
        .output()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stdout}\n{stderr}");
    assert!(stdout.contains("FAIL ViewTest.testShows"), "{stdout}");
    assert!(stderr.contains("Fix the reported cases."), "{stderr}");
    assert!(!stderr.contains("handler invoke"), "{stderr}");
    assert!(!stdout.contains("handler invoke"), "{stdout}");
    Ok(())
}
