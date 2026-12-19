#![allow(clippy::expect_used)]

use super::desktop_build_machine::DesktopBuildMachine;
use yckr_contracts::NativeTarget;

#[test]
fn a_windows_app_packaged_on_a_mac_names_the_machine_and_the_staging_command() {
    let failure =
        DesktopBuildMachine::check(NativeTarget::Windows, true, "macos").expect_err("no Windows");
    let diagnostic = &failure.diagnostics()[0];
    assert_eq!(diagnostic.code.number(), 1605);
    assert!(
        diagnostic
            .message
            .contains("requires a Windows build machine"),
        "{}",
        diagnostic.message
    );
    let help = diagnostic.help.as_deref().expect("help");
    assert!(
        help.contains("yckr --kw bundle --target windows --native"),
        "{help}"
    );
}

#[test]
fn a_linux_app_packaged_on_a_mac_names_the_machine_and_the_staging_command() {
    let failure =
        DesktopBuildMachine::check(NativeTarget::Linux, true, "macos").expect_err("no Linux");
    let diagnostic = &failure.diagnostics()[0];
    assert!(
        diagnostic
            .message
            .contains("requires a Linux build machine")
    );
    let help = diagnostic.help.as_deref().expect("help");
    assert!(
        help.contains("yckr --kw bundle --target linux --native"),
        "{help}"
    );
}

#[test]
fn staging_works_on_any_machine() {
    assert!(DesktopBuildMachine::check(NativeTarget::Windows, false, "macos").is_ok());
    assert!(DesktopBuildMachine::check(NativeTarget::Linux, false, "macos").is_ok());
}

#[test]
fn the_matching_machine_and_the_other_targets_pass() {
    assert!(DesktopBuildMachine::check(NativeTarget::Windows, true, "windows").is_ok());
    assert!(DesktopBuildMachine::check(NativeTarget::Linux, true, "linux").is_ok());
    assert!(DesktopBuildMachine::check(NativeTarget::Android, true, "macos").is_ok());
}
