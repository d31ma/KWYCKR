use std::error::Error;
use std::path::Path;
use std::process::Command;

struct NativeOnlyProject;

impl NativeOnlyProject {
    const KOTLIN_SERVICE: &'static str = "@Service\nclass CatalogService\n";
    const SCRIPT_SERVICE: &'static str = "@Service\nexport default class CatalogService {}\n";

    fn write(root: &Path) -> Result<(), Box<dyn Error>> {
        let services = root.join("client/services");
        std::fs::create_dir_all(&services)?;
        std::fs::write(services.join("CatalogService.kt"), Self::KOTLIN_SERVICE)?;
        std::fs::write(services.join("CatalogService.js"), Self::SCRIPT_SERVICE)?;
        Ok(())
    }

    fn doctor_with_an_empty_path(root: &Path) -> Result<(bool, String), Box<dyn Error>> {
        let empty_path = tempfile::tempdir()?;
        let output = Command::new(env!("CARGO_BIN_EXE_kwyckr"))
            .arg("doctor")
            .arg(root)
            .env("PATH", empty_path.path())
            .output()?;
        let printed = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        Ok((output.status.success(), printed))
    }
}

#[test]
fn doctor_succeeds_when_only_a_native_target_toolchain_is_missing() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    NativeOnlyProject::write(project.path())?;
    let (ready, printed) = NativeOnlyProject::doctor_with_an_empty_path(project.path())?;
    assert!(ready, "{printed}");
    assert!(
        printed.contains("info      Kotlin services for android"),
        "{printed}"
    );
    Ok(())
}
