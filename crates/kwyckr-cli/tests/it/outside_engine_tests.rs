use super::outside_engine::OutsideEngine;
use std::error::Error;
use std::os::unix::fs::PermissionsExt as _;

struct EngineFile;

impl EngineFile {
    const RUNNABLE_MODE: u32 = 0o755;
    const READ_ONLY_MODE: u32 = 0o644;

    fn written(folder: &std::path::Path, mode: u32) -> Result<std::path::PathBuf, Box<dyn Error>> {
        let file = folder.join("kyckr");
        std::fs::write(&file, "")?;
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(mode))?;
        Ok(file)
    }
}

#[test]
fn the_kyckr_engine_variable_is_kyckr_bin() {
    assert_eq!(OutsideEngine::variable("kyckr"), "KYCKR_BIN");
}

#[test]
fn a_runnable_file_named_by_the_variable_is_used_before_the_settings_file()
-> Result<(), Box<dyn Error>> {
    let folder = tempfile::tempdir()?;
    let file = EngineFile::written(folder.path(), EngineFile::RUNNABLE_MODE)?;
    let chosen = OutsideEngine::chosen("kyckr", Some(file.clone().into_os_string()))?;
    assert_eq!(chosen, file);
    Ok(())
}

#[test]
fn a_file_named_by_the_variable_that_cannot_run_is_refused_with_the_variable_name()
-> Result<(), Box<dyn Error>> {
    let folder = tempfile::tempdir()?;
    let file = EngineFile::written(folder.path(), EngineFile::READ_ONLY_MODE)?;
    let refusal = OutsideEngine::chosen("kyckr", Some(file.into_os_string()))
        .err()
        .map(|failure| failure.to_string())
        .unwrap_or_default();
    assert!(refusal.starts_with("KYCKR_BIN names "), "{refusal}");
    Ok(())
}
