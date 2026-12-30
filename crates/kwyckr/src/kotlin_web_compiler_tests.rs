use crate::kotlin_web_compiler::KotlinWebCompiler;
use yckr_source::toolchain_state::ToolchainState;

struct CompilerReports;

impl CompilerReports {
    const NEEDED: &'static str =
        "WARNING: a warning of Java\n\ninfo: kotlinc-js 2.1.10 (JRE 25.0.5)\n";
    const NEWER: &'static str =
        "info: kotlinc-js 2.4.21 (JRE 25.0.5)\nerror: IR: Specify output name\n";

    fn state(report: &str) -> Option<ToolchainState> {
        KotlinWebCompiler::version_line(report)
            .map(String::from)
            .map(KotlinWebCompiler::version_state)
    }
}

#[test]
fn a_newer_kotlin_compiler_is_incomplete_and_names_both_versions() {
    let state = CompilerReports::state(CompilerReports::NEWER);
    let expected = "info: kotlinc-js 2.4.21 (JRE 25.0.5), but version 2.1.10 is required";
    assert_eq!(
        state,
        Some(ToolchainState::Incomplete(String::from(expected)))
    );
}

#[test]
fn the_needed_kotlin_compiler_is_ready_after_a_warning_of_java() {
    let state = CompilerReports::state(CompilerReports::NEEDED);
    let expected = "info: kotlinc-js 2.1.10 (JRE 25.0.5)";
    assert_eq!(state, Some(ToolchainState::Ready(String::from(expected))));
}

#[test]
fn a_shell_that_does_not_find_the_compiler_gives_no_version() {
    let report = "'kotlinc-js' is not recognized as an internal or external command";
    assert_eq!(KotlinWebCompiler::version_line(report), None);
}
