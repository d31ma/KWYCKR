use std::error::Error;
use std::process::Command;

#[test]
fn a_key_file_is_refused_on_windows_by_kwyckr() -> Result<(), Box<dyn Error>> {
    let workspace = tempfile::tempdir()?;
    let key = workspace.path().join("backend.key");
    std::fs::write(&key, "fixture_token_not_a_secret_0000000000000000")?;
    let output = Command::new(env!("CARGO_BIN_EXE_kwyckr"))
        .arg("serve")
        .arg(workspace.path())
        .args(["--backend", "http://127.0.0.1:9", "--key-file"])
        .arg(&key)
        .env("LOCALAPPDATA", workspace.path())
        .output()?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(
        stderr.contains("--key-file is not supported on Windows yet"),
        "{stderr}"
    );
    Ok(())
}
