#![allow(clippy::expect_used)]

use super::script_runtime::ScriptRuntime;

#[test]
fn an_old_deno_is_refused_with_the_found_and_the_needed_version() {
    let report = "deno 1.38.1 (release, aarch64-apple-darwin)\nv8 12.0.267.1\n";
    let needed = ScriptRuntime::needed_version("deno", report).expect("too old");
    assert_eq!(
        needed,
        "Deno 2 or newer (PATH finds deno 1.38.1 (release, aarch64-apple-darwin))"
    );
}

#[test]
fn a_deno_of_the_needed_version_is_ready() {
    let report = "deno 2.9.8 (stable, release, aarch64-apple-darwin)\n";
    assert_eq!(ScriptRuntime::needed_version("deno", report), None);
}

#[test]
fn another_runtime_is_ready_at_any_version() {
    assert_eq!(ScriptRuntime::needed_version("bun", "1.4.3\n"), None);
}

#[test]
fn a_program_that_is_not_installed_is_not_ready() {
    assert!(!ScriptRuntime::ready("no-such-runtime"));
}
