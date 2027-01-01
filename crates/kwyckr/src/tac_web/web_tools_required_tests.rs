#![allow(clippy::expect_used)]

use std::process::{Command, Output};

struct WebToolsRequired;

impl WebToolsRequired {
    const KOTLIN_TEST: &'static str =
        "tac_web::kotlin_tests::kotlin_services_run_as_one_webassembly_program";
    const JAVA_TEST: &'static str =
        "tac_web::java_tests::a_java_service_runs_in_the_page_as_webassembly";
    const CONTINUOUS_INTEGRATION: &'static str = "CI";
    const REQUIREMENTS: [&'static str; 3] = [
        Self::CONTINUOUS_INTEGRATION,
        "KWYCKR_TEST_UNITS_REQUIRE_TOOLCHAINS",
        "KWYCKR_TEST_KOTLIN_WEB_REQUIRE_TOOLCHAINS",
    ];
    const USER_FOLDERS: [&'static str; 4] =
        ["HOME", "USERPROFILE", "LOCALAPPDATA", "XDG_CACHE_HOME"];

    fn without_settings_file(test: &str) -> (tempfile::TempDir, Command) {
        let folder = tempfile::tempdir().expect("empty folder");
        let program = std::env::current_exe().expect("test program");
        let mut command = Command::new(program);
        command
            .args([test, "--exact", "--nocapture"])
            .current_dir(folder.path());
        for requirement in Self::REQUIREMENTS {
            command.env_remove(requirement);
        }
        for name in Self::USER_FOLDERS {
            command.env(name, folder.path());
        }
        (folder, command)
    }

    fn in_ci(test: &str) -> Output {
        let (_folder, mut command) = Self::without_settings_file(test);
        command.env(Self::CONTINUOUS_INTEGRATION, "1");
        command.output().expect("child test")
    }

    fn on_a_developer_machine(test: &str) -> Output {
        let (_folder, mut command) = Self::without_settings_file(test);
        command.output().expect("child test")
    }

    fn text(output: &Output) -> String {
        let printed = String::from_utf8_lossy(&output.stdout);
        let errors = String::from_utf8_lossy(&output.stderr);
        format!("{printed}{errors}")
    }

    fn assert_refused(test: &str, setting: &str) {
        let output = Self::in_ci(test);
        let message = Self::text(&output);
        assert!(message.contains("running 1 test"), "{message}");
        assert!(!output.status.success(), "{message}");
        assert!(message.contains("application.local.json"), "{message}");
        assert!(message.contains(setting), "{message}");
    }

    fn assert_skipped(test: &str, setting: &str) {
        let output = Self::on_a_developer_machine(test);
        let message = Self::text(&output);
        assert!(message.contains("running 1 test"), "{message}");
        assert!(output.status.success(), "{message}");
        assert!(message.contains("skipping: "), "{message}");
        assert!(message.contains(setting), "{message}");
    }
}

#[test]
fn a_kotlin_web_test_without_the_settings_file_fails_in_ci() {
    WebToolsRequired::assert_refused(WebToolsRequired::KOTLIN_TEST, "toolchains.kotlinWasmStdlib");
}

#[test]
fn a_java_web_test_without_the_settings_file_fails_in_ci() {
    WebToolsRequired::assert_refused(WebToolsRequired::JAVA_TEST, "toolchains.teavmHome");
}

#[test]
fn a_kotlin_web_test_without_the_settings_file_says_why_it_skips() {
    WebToolsRequired::assert_skipped(WebToolsRequired::KOTLIN_TEST, "toolchains.kotlinWasmStdlib");
}

#[test]
fn a_java_web_test_without_the_settings_file_says_why_it_skips() {
    WebToolsRequired::assert_skipped(WebToolsRequired::JAVA_TEST, "toolchains.teavmHome");
}
