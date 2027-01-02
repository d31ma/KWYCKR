use std::error::Error;
use std::path::Path;
use std::process::{Command, Output};

type TestResult = Result<(), Box<dyn Error>>;

struct ClientTestProject;

impl ClientTestProject {
    const SETUP: &'static str =
        "@TestSetup()\nclass ViewTestSetup {\n  static configure() { return {}; }\n}\n";
    const FAILING: &'static str = "@Test(ViewTestSetup)\nexport default class ViewTest {\n  testShows() {\n    Assert.equals(1, 2)\n  }\n}\n";
    const PASSING: &'static str = "@Test(ViewTestSetup)\nexport default class ViewTest {\n  testShows() {\n    Assert.equals(1, 1)\n  }\n}\n";

    fn write(root: &Path, relative: &str, contents: &str) -> TestResult {
        let path = root.join(relative);
        let folder = path.parent().ok_or("the file has no folder")?;
        std::fs::create_dir_all(folder)?;
        std::fs::write(path, contents)?;
        Ok(())
    }

    fn refused(files: &[(&str, &str)], code: &str) -> TestResult {
        if !Self::node_available() {
            return Ok(());
        }
        let project = tempfile::tempdir()?;
        let units = [
            ("client/tests/ViewTestSetup.js", Self::SETUP),
            ("client/tests/ViewTest.js", Self::PASSING),
        ];
        for (relative, contents) in units.iter().chain(files) {
            Self::write(project.path(), relative, contents)?;
        }
        let output = Command::new(env!("CARGO_BIN_EXE_kwyckr"))
            .arg("test")
            .arg(project.path())
            .output()?;
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_ne!(output.status.code(), Some(0), "{stderr}");
        assert!(stderr.contains(code), "{stderr}");
        Ok(())
    }

    fn without_units(files: &[(&str, &str)]) -> Result<Output, Box<dyn Error>> {
        let project = tempfile::tempdir()?;
        for (relative, contents) in files {
            Self::write(project.path(), relative, contents)?;
        }
        Ok(Command::new(env!("CARGO_BIN_EXE_kwyckr"))
            .arg("test")
            .arg(project.path())
            .output()?)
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

#[cfg(unix)]
#[test]
fn the_machine_settings_name_the_program_that_runs_script_units() -> TestResult {
    use std::os::unix::fs::PermissionsExt;
    let project = tempfile::tempdir()?;
    let files = [
        ("client/tests/ViewTestSetup.js", ClientTestProject::SETUP),
        ("client/tests/ViewTest.js", ClientTestProject::PASSING),
        (
            "application.local.json",
            r#"{"toolchains": {"javascriptRuntime": "tools/node"}}"#,
        ),
        (
            "tools/node",
            "#!/bin/sh\necho '{\"unit\":\"ViewTest\",\"failure\":\"the chosen program ran\"}'\n",
        ),
    ];
    for (relative, contents) in files {
        ClientTestProject::write(project.path(), relative, contents)?;
    }
    let program = project.path().join("tools/node");
    std::fs::set_permissions(program, std::fs::Permissions::from_mode(0o755))?;
    let output = Command::new(env!("CARGO_BIN_EXE_kwyckr"))
        .arg("test")
        .arg(project.path())
        .current_dir(project.path())
        .output()?;
    let printed = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(printed.contains("the chosen program ran"), "{printed}");
    Ok(())
}

#[test]
fn a_page_that_cannot_be_built_fails_the_test_command() -> TestResult {
    let page = [
        ("client/pages/view.html", "<menu-panel />"),
        (
            "client/components/menu/panel/view.html",
            "<button :aria-pressed=\"String(1 === 1)\">Menu</button>",
        ),
    ];
    ClientTestProject::refused(&page, "KW1311")
}

#[test]
fn a_service_with_its_own_network_call_fails_the_test_command() -> TestResult {
    let files = [
        ("client/pages/view.html", "<upload-panel />"),
        (
            "client/components/upload/panel/view.html",
            "<button @click=\"upload.send()\">Send</button>",
        ),
        (
            "client/services/UploadService.js",
            "@Service\nexport default class UploadService {\n  async send() {\n    return fetch('/upload')\n  }\n}\n",
        ),
    ];
    ClientTestProject::refused(&files, "YC1361")
}

#[test]
fn a_page_that_cannot_be_built_fails_a_project_without_test_units() -> TestResult {
    let output = ClientTestProject::without_units(&[
        ("client/pages/view.html", "<menu-panel />"),
        (
            "client/components/menu/panel/view.html",
            "<button :aria-pressed=\"String(1 === 1)\">Menu</button>",
        ),
    ])?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("KW1311"), "{stderr}");
    Ok(())
}

#[test]
fn a_good_project_without_test_units_passes_and_says_so() -> TestResult {
    let output = ClientTestProject::without_units(&[
        ("client/pages/view.html", "<menu-panel />"),
        (
            "client/components/menu/panel/view.html",
            "<button>Menu</button>",
        ),
    ])?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{stdout}\n{stderr}");
    assert!(stdout.contains("No test units found."), "{stdout}");
    Ok(())
}
