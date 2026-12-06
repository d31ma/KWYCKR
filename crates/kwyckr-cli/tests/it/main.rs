mod client_tests;
mod composed_types_cli;
mod doctor_storage;
#[cfg(unix)]
#[path = "../../../kyckr-cli/tests/it/fake_launcher.rs"]
mod fake_launcher;
#[cfg(unix)]
mod frontend_bind;
#[cfg(unix)]
mod frontend_control;
#[cfg(unix)]
mod frontend_key_file;
#[cfg(windows)]
mod frontend_key_file_windows;
#[cfg(unix)]
mod frontend_link;
#[cfg(unix)]
mod frontend_link_output;
#[cfg(unix)]
mod frontend_start;
#[cfg(unix)]
mod frontend_support;
#[cfg(unix)]
mod frontend_switch;
mod help_names;
mod ios_device_cli;
#[cfg(unix)]
mod linked_start_stop;
mod macos_release_cli;
mod native_architecture_cli;
mod native_capability_cli;
#[path = "../../../tachyon-cli/tests/it/one_test_per_case.rs"]
mod one_test_per_case;
#[cfg(unix)]
mod outside_engine;
mod phase4_cli;
mod phase6_cli;
mod phase7_cli;
#[cfg(unix)]
#[path = "../../../kyckr-cli/tests/it/process_tree.rs"]
mod process_tree;
mod reconciled_templates;
mod release_cli;
#[cfg(unix)]
mod static_preview_cli;
#[cfg(unix)]
mod structure_validation_cli;
