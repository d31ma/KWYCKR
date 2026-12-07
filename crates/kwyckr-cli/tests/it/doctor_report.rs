use dyckr_cli::ToolchainReport;
use std::error::Error;
use std::path::Path;
use std::process::{Command, Output};
use yckr_source::toolchain::Toolchain;
use yckr_source::toolchain_state::ToolchainState;

type TestResult = Result<(), Box<dyn Error>>;

struct DoctorReport;

impl DoctorReport {
    const DOCTOR: &'static str = "doctor";
    const MISSING_PROJECT: &'static str = "/definitely/not/a/project";
    const MISSING_PROJECT_CODE: &'static str = "YC1601";
    const NO_TOOLCHAIN: &'static str = "no external toolchain";
    const RUST_SERVICE: (&'static str, &'static str) = (
        "client/services/CatalogService.rs",
        "#[Service]\nstruct CatalogService;",
    );
    const PAGE: (&'static str, &'static str) = ("client/pages/tac.html", "<main>x</main>");
    const RUST_ROW: &'static str = "macos, windows, linux, ios, android  rustc";
    const OLD_VERSION: &'static str = "go1.26";
    const KOTLIN_VERSION: &'static str = "2.1.10";

    fn project(file: (&str, &str)) -> Result<tempfile::TempDir, Box<dyn Error>> {
        let root = tempfile::tempdir()?;
        let path = root.path().join(file.0);
        std::fs::create_dir_all(path.parent().ok_or("parent")?)?;
        std::fs::write(path, file.1)?;
        Ok(root)
    }

    fn doctor(project: &Path) -> Result<Output, Box<dyn Error>> {
        Ok(Command::new(env!("CARGO_BIN_EXE_kwyckr"))
            .arg(Self::DOCTOR)
            .arg(project)
            .output()?)
    }

    fn stdout(output: &Output) -> String {
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    fn stderr(output: &Output) -> String {
        String::from_utf8_lossy(&output.stderr).into_owned()
    }

    fn toolchain(state: ToolchainState, required: bool) -> Toolchain {
        Toolchain {
            requirement: String::from("Kotlin services for android"),
            command: String::from("kotlinc"),
            state,
            install: String::from("Install Kotlin"),
            required,
        }
    }

    fn report(toolchains: Vec<Toolchain>) -> ToolchainReport {
        ToolchainReport::new(toolchains)
    }

    fn missing_required() -> ToolchainReport {
        Self::report(vec![Self::toolchain(ToolchainState::Missing, true)])
    }

    fn old_required() -> ToolchainReport {
        let old = ToolchainState::Incomplete(String::from(Self::OLD_VERSION));
        Self::report(vec![Self::toolchain(old, true)])
    }

    fn missing_optional() -> ToolchainReport {
        let ready = ToolchainState::Ready(String::from(Self::KOTLIN_VERSION));
        Self::report(vec![
            Self::toolchain(ToolchainState::Missing, false),
            Self::toolchain(ready, true),
        ])
    }
}

#[test]
fn the_doctor_tells_a_page_only_project_it_needs_no_external_toolchain() -> TestResult {
    let project = DoctorReport::project(DoctorReport::PAGE)?;
    let output = DoctorReport::doctor(project.path())?;
    let text = DoctorReport::stdout(&output);
    assert!(text.contains(DoctorReport::NO_TOOLCHAIN), "{text}");
    Ok(())
}

#[test]
fn the_doctor_says_a_page_only_project_is_ready() -> TestResult {
    let project = DoctorReport::project(DoctorReport::PAGE)?;
    let output = DoctorReport::doctor(project.path())?;
    assert!(output.status.success(), "{}", DoctorReport::stderr(&output));
    Ok(())
}

#[test]
fn the_doctor_table_names_the_platforms_beside_the_native_toolchain() -> TestResult {
    let project = DoctorReport::project(DoctorReport::RUST_SERVICE)?;
    let output = DoctorReport::doctor(project.path())?;
    let text = DoctorReport::stdout(&output);
    assert!(text.contains(DoctorReport::RUST_ROW), "{text}");
    Ok(())
}

#[test]
fn the_doctor_refuses_a_missing_project_with_its_code() -> TestResult {
    let output = DoctorReport::doctor(Path::new(DoctorReport::MISSING_PROJECT))?;
    let text = DoctorReport::stderr(&output);
    assert!(text.contains(DoctorReport::MISSING_PROJECT_CODE), "{text}");
    Ok(())
}

#[test]
fn the_doctor_fails_for_a_missing_project() -> TestResult {
    let output = DoctorReport::doctor(Path::new(DoctorReport::MISSING_PROJECT))?;
    assert!(
        !output.status.success(),
        "{}",
        DoctorReport::stdout(&output)
    );
    Ok(())
}

#[test]
fn a_missing_required_toolchain_makes_the_project_not_ready() {
    assert!(!DoctorReport::missing_required().is_ready());
}

#[test]
fn a_missing_required_toolchain_is_listed_as_missing() {
    let text = DoctorReport::missing_required().to_text();
    assert!(text.starts_with("missing "), "{text}");
}

#[test]
fn an_old_required_toolchain_makes_the_project_not_ready() {
    assert!(!DoctorReport::old_required().is_ready());
}

#[test]
fn an_old_required_toolchain_is_listed_as_partial() {
    let text = DoctorReport::old_required().to_text();
    assert!(text.starts_with("partial "), "{text}");
}

#[test]
fn a_missing_optional_toolchain_leaves_the_project_ready() {
    assert!(DoctorReport::missing_optional().is_ready());
}

#[test]
fn a_missing_optional_toolchain_is_listed_as_information() {
    let text = DoctorReport::missing_optional().to_text();
    assert!(text.starts_with("info "), "{text}");
}

#[test]
fn a_ready_toolchain_is_listed_as_ready() {
    let text = DoctorReport::missing_optional().to_text();
    assert!(text.contains("\nready "), "{text}");
}
