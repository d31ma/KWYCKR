use super::NativeAppKeeper;
use kwyckr::{DevelopmentOrigin, Failure, KwyckrCode};
use std::path::PathBuf;
use tokio::sync::watch;
use yckr_contracts::NativeTarget;

struct KeeperPrint;

impl KeeperPrint {
    const PROJECT: &'static str = "shop";
    const TOOL: &'static str = "yckr --kw";
    const PORT: u16 = 4123;
    const START_FAILED: u16 = 1605;

    fn keeper(target: NativeTarget) -> NativeAppKeeper {
        let (_stop, stopped) = watch::channel(false);
        NativeAppKeeper {
            project: PathBuf::from(Self::PROJECT),
            tool: Self::TOOL,
            simulator: None,
            development: DevelopmentOrigin::new(target, Self::PORT),
            stopped,
            running: None,
            sources: 0,
            exit_reported: false,
        }
    }

    fn failure() -> Failure {
        yckr_cli::CliFailure::coded(
            KwyckrCode::from_number(Self::START_FAILED),
            "Cannot start the app.",
            "Build it again.",
        )
    }
}

#[test]
fn a_closed_app_prints_that_the_preview_keeps_serving() {
    assert_eq!(
        KeeperPrint::keeper(NativeTarget::Macos).closed_text(),
        "The macos app closed. yckr --kw preview keeps serving; save a source file to start it again."
    );
}

#[test]
fn a_changed_source_prints_the_rebuild() {
    assert_eq!(
        KeeperPrint::keeper(NativeTarget::Windows).rebuilding_text(),
        "Rebuilding the windows app because its manifest or native sources changed."
    );
}

#[test]
fn a_late_server_prints_that_the_app_did_not_open() {
    assert_eq!(
        KeeperPrint::keeper(NativeTarget::Linux).late_server_text(),
        "The development server did not start, so yckr --kw preview did not open the app."
    );
}

#[test]
fn an_opened_app_prints_the_server_it_uses() {
    assert_eq!(
        KeeperPrint::keeper(NativeTarget::Android).opened_text(),
        "Opened the android app against http://localhost:4123; edits reach it as hot updates."
    );
}

#[test]
fn an_app_that_cannot_start_prints_only_its_failure() {
    assert_eq!(
        KeeperPrint::keeper(NativeTarget::Linux).start_failed_text(KeeperPrint::failure()),
        KeeperPrint::failure().to_string()
    );
}

#[test]
fn a_failed_build_prints_its_failure_and_the_next_step() {
    let next_step = "Fix the problem and save; yckr --kw preview builds the app again.\n";
    assert_eq!(
        KeeperPrint::keeper(NativeTarget::Ios).build_failed_text(KeeperPrint::failure()),
        format!("{}{next_step}", KeeperPrint::failure())
    );
}
