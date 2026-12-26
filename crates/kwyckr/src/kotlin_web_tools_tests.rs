#![allow(clippy::expect_used)]

use crate::kotlin_web_tools::KotlinWebTools;
use crate::local_toolchain_advice::LocalToolchainAdvice;
use crate::tea_vm_tools::TeaVmTools;
use std::path::{Path, PathBuf};

struct KotlinTools;

impl KotlinTools {
    const OLD_LIBRARY: &'static str = "kotlin-stdlib-wasm-js-2.1.10.klib";
    const REPORT: &'static str = "WARNING: a warning of Java\ninfo: kotlinc-js 2.4.21 (JRE 25.0.5)\nerror: IR: Specify output name\n";

    fn problem(library_name: &str, compiler_version: Option<&str>) -> Option<String> {
        let folder = tempfile::tempdir().expect("folder");
        let library = folder.path().join(library_name);
        std::fs::write(&library, "library").expect("library");
        let tools = KotlinWebTools {
            library: Some(library),
            compiler_version: compiler_version.map(String::from),
        };
        tools.problem()
    }
}

#[test]
fn the_compiler_version_is_read_even_when_the_compiler_also_reports_errors() {
    let version = KotlinWebTools::version_in(KotlinTools::REPORT);
    assert_eq!(version.as_deref(), Some("2.4.21"));
}

#[test]
fn a_kotlin_library_older_than_the_compiler_names_both_versions() {
    let problem = KotlinTools::problem(KotlinTools::OLD_LIBRARY, Some("2.4.21"));
    let problem = problem.expect("two versions differ");
    assert!(
        problem.contains("kotlinc-js is version 2.4.21"),
        "{problem}"
    );
    assert!(problem.contains("needs version 2.1.10"), "{problem}");
}

#[test]
fn a_kotlin_library_and_compiler_of_one_version_have_no_problem() {
    let problem = KotlinTools::problem(KotlinTools::OLD_LIBRARY, Some("2.1.10"));
    assert_eq!(problem, None);
}

#[test]
fn a_kotlin_library_whose_name_holds_no_version_is_not_compared() {
    let problem = KotlinTools::problem("stdlib.klib", Some("2.4.21"));
    assert_eq!(problem, None);
}

#[test]
fn a_missing_kotlin_compiler_names_the_version_to_install() {
    let problem = KotlinTools::problem(KotlinTools::OLD_LIBRARY, None);
    let problem = problem.expect("no compiler");
    assert!(
        problem.contains("kotlinc-js 2.1.10 is not on PATH"),
        "{problem}"
    );
}

#[test]
fn a_missing_kotlin_library_setting_names_the_key_the_file_and_the_command() {
    let tools = KotlinWebTools {
        library: None,
        compiler_version: Some(String::from("2.1.10")),
    };
    let problem = tools.problem().expect("no library");
    for part in [
        "toolchains.kotlinWasmStdlib is not set",
        "application.local.json",
        "node scripts/machine-toolchains.mjs set kotlinWasmStdlib",
    ] {
        assert!(problem.contains(part), "{part}: {problem}");
    }
}

#[test]
fn the_advice_names_the_folder_where_the_search_starts() {
    let advice =
        LocalToolchainAdvice::not_set_from(Path::new("/work/app"), "teavmHome", "<folder>");
    assert!(
        advice.contains("in /work/app or in a folder above it"),
        "{advice}"
    );
}

#[test]
fn a_missing_tea_vm_names_the_key_the_file_and_the_command() {
    let message = TeaVmTools::missing_message(None);
    for part in [
        "toolchains.teavmHome",
        "application.local.json",
        "node scripts/machine-toolchains.mjs set teavmHome",
    ] {
        assert!(message.contains(part), "{part}: {message}");
    }
}

#[test]
fn a_tea_vm_folder_without_the_jars_is_named() {
    let message = TeaVmTools::missing_message(Some(PathBuf::from("/tools/teavm")));
    assert!(
        message.contains("toolchains.teavmHome names /tools/teavm"),
        "{message}"
    );
}
