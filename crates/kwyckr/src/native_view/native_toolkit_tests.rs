use super::NativeToolkit;
use yckr_contracts::NativeTarget;

#[test]
fn macos_draws_with_swift_ui() {
    assert_eq!(
        NativeToolkit::for_target(NativeTarget::Macos),
        Some(NativeToolkit::SwiftUi)
    );
}

#[test]
fn web_targets_without_a_toolkit_get_none() {
    assert_eq!(NativeToolkit::for_target(NativeTarget::Linux), None);
    assert_eq!(NativeToolkit::for_target(NativeTarget::Android), None);
}
