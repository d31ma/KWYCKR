use std::error::Error;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

struct DoctorStorage;

impl DoctorStorage {
    const STORAGE_PROGRAMS: [&'static str; 4] = ["byckr", "fylo", "byckr.exe", "fylo.exe"];
    const MISSING_ROW: &'static str = "byckr datasource";

    fn project() -> Result<tempfile::TempDir, Box<dyn Error>> {
        let workspace = tempfile::tempdir()?;
        let root = workspace.path().join("storage-root");
        std::fs::create_dir_all(&root)?;
        std::fs::create_dir_all(workspace.path().join("server"))?;
        let settings = serde_json::json!({
            "datasource": {"driver": "byckr", "url": root.display().to_string().replace('\\', "/")}
        });
        std::fs::write(
            workspace.path().join("server/application.json"),
            settings.to_string(),
        )?;
        Ok(workspace)
    }

    fn path_without_storage_program() -> Result<OsString, Box<dyn Error>> {
        let paths = std::env::var_os("PATH").unwrap_or_default();
        let kept: Vec<PathBuf> = std::env::split_paths(&paths)
            .filter(|folder| !Self::holds_storage_program(folder))
            .collect();
        Ok(std::env::join_paths(kept)?)
    }

    fn holds_storage_program(folder: &Path) -> bool {
        Self::STORAGE_PROGRAMS
            .iter()
            .any(|name| folder.join(name).exists())
    }
}

#[test]
fn the_doctor_names_byckr_when_no_storage_program_is_on_path() -> Result<(), Box<dyn Error>> {
    let project = DoctorStorage::project()?;
    let output = Command::new(env!("CARGO_BIN_EXE_kwyckr"))
        .args(["doctor", "--json"])
        .arg(project.path())
        .env("PATH", DoctorStorage::path_without_storage_program()?)
        .output()?;
    let report: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    let row = report["toolchains"]
        .as_array()
        .ok_or("no toolchains")?
        .iter()
        .find(|row| row["requirement"] == DoctorStorage::MISSING_ROW)
        .ok_or("no byckr datasource row")?
        .clone();
    assert_eq!(row["command"], "byckr", "{row}");
    assert_eq!(row["state"]["state"], "missing", "{row}");
    assert_eq!(output.status.code(), Some(1), "{report}");
    Ok(())
}
