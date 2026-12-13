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

#[test]
fn a_found_engine_is_used_whether_or_not_it_is_required() -> Result<(), Box<dyn Error>> {
    let engine = std::path::PathBuf::from("/engine/kyckr");
    let chosen = OutsideEngine::decided(Ok(engine.clone()), false, "a_test")?;
    assert_eq!(chosen, Some(engine));
    Ok(())
}

#[test]
fn a_missing_engine_skips_the_test_when_it_is_not_required() -> Result<(), Box<dyn Error>> {
    let chosen = OutsideEngine::decided(Err("no engine".into()), false, "a_test")?;
    assert_eq!(chosen, None);
    Ok(())
}

#[test]
fn a_missing_engine_fails_the_test_when_it_is_required() {
    let decided = OutsideEngine::decided(Err("no engine".into()), true, "a_test");
    assert!(decided.is_err());
}
