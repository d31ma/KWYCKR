use std::error::Error;
use std::path::Path;
use std::process::{Command, Output, Stdio};

type CheckResult = Result<(), Box<dyn Error>>;

struct CurrentFolder;

impl CurrentFolder {
    const INIT: &'static str = "init";
    const ADD: &'static str = "add";
    const DOCTOR: &'static str = "doctor";
    const INSTALL: &'static str = "--install";
    const REALM: [&'static str; 2] = ["--realm", "client"];
    const SKIP_TOOLS: &'static str = "--skip-tools";
    const APP: &'static str = "app";
    const INVALID_ROOT: &'static str = "YC2101";

    fn kwyckr_in(folder: &Path, arguments: &[&str]) -> Result<Output, Box<dyn Error>> {
        Ok(Command::new(env!("CARGO_BIN_EXE_kwyckr"))
            .current_dir(folder)
            .args(arguments)
            .stdin(Stdio::null())
            .output()?)
    }

    fn text(output: &Output) -> String {
        format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    }

    fn client_app(workspace: &Path) -> Result<std::path::PathBuf, Box<dyn Error>> {
        let arguments = [
            Self::INIT,
            Self::APP,
            Self::REALM[0],
            Self::REALM[1],
            Self::SKIP_TOOLS,
        ];
        let output = Self::kwyckr_in(workspace, &arguments)?;
        assert!(output.status.success(), "{}", Self::text(&output));
        Ok(workspace.join(Self::APP))
    }

    fn assert_checks_tools(output: &Output) {
        let text = Self::text(output);
        assert!(!text.contains(Self::INVALID_ROOT), "{text}");
        assert!(output.status.success(), "{text}");
    }
}

#[test]
fn init_checks_tools_for_a_folder_named_from_the_current_folder() -> CheckResult {
    let workspace = tempfile::tempdir()?;
    let arguments = [
        CurrentFolder::INIT,
        CurrentFolder::APP,
        CurrentFolder::REALM[0],
        CurrentFolder::REALM[1],
    ];
    let output = CurrentFolder::kwyckr_in(workspace.path(), &arguments)?;
    CurrentFolder::assert_checks_tools(&output);
    Ok(())
}

#[test]
fn add_checks_tools_in_the_current_folder() -> CheckResult {
    let workspace = tempfile::tempdir()?;
    let project = CurrentFolder::client_app(workspace.path())?;
    let arguments = [CurrentFolder::ADD, "language", "client", "rb"];
    let output = CurrentFolder::kwyckr_in(&project, &arguments)?;
    CurrentFolder::assert_checks_tools(&output);
    Ok(())
}

#[test]
fn doctor_install_checks_tools_in_the_current_folder() -> CheckResult {
    let workspace = tempfile::tempdir()?;
    let project = CurrentFolder::client_app(workspace.path())?;
    let arguments = [CurrentFolder::DOCTOR, CurrentFolder::INSTALL];
    let output = CurrentFolder::kwyckr_in(&project, &arguments)?;
    let text = CurrentFolder::text(&output);
    assert!(!text.contains(CurrentFolder::INVALID_ROOT), "{text}");
    Ok(())
}
