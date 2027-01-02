#![allow(clippy::expect_used)]

use crate::MachineToolchains;
use std::path::{Path, PathBuf};

fn write(folder: &Path, text: &str) {
    std::fs::write(folder.join(MachineToolchains::FILE), text).expect("write settings");
}

fn resolved(folder: &Path, path: &str) -> PathBuf {
    folder.join(path)
}

#[test]
fn without_a_file_every_toolchain_is_unset() {
    let folder = tempfile::tempdir().expect("folder");
    let toolchains = MachineToolchains::read_within(folder.path(), folder.path()).expect("read");
    assert_eq!(toolchains, MachineToolchains::default());
    assert_eq!(toolchains.teavm_home(), None);
}

#[test]
fn the_nearest_file_above_the_start_folder_is_used() {
    let machine = tempfile::tempdir().expect("machine");
    write(
        machine.path(),
        r#"{"toolchains": {"kotlinWasmStdlib": "lib/stdlib.klib", "teavmHome": "/opt/teavm"}}"#,
    );
    let project = machine.path().join("apps/shop");
    std::fs::create_dir_all(&project).expect("project");
    let toolchains = MachineToolchains::read_within(&project, machine.path()).expect("read");
    assert_eq!(
        toolchains.kotlin_wasm_stdlib(),
        Some(machine.path().join("lib/stdlib.klib"))
    );
    assert_eq!(
        toolchains.teavm_home(),
        Some(resolved(machine.path(), "/opt/teavm"))
    );
}

#[test]
fn every_web_language_path_is_read() {
    let machine = tempfile::tempdir().expect("machine");
    write(
        machine.path(),
        r#"{"toolchains": {"swiftWasmSdk": "/sdk", "swiftWasmCompiler": "/bin/swiftc", "cppWasmCompiler": "/bin/em++"}}"#,
    );
    let toolchains = MachineToolchains::read_within(machine.path(), machine.path()).expect("read");
    assert_eq!(
        toolchains.swift_wasm_sdk(),
        Some(resolved(machine.path(), "/sdk"))
    );
    assert_eq!(
        toolchains.swift_wasm_compiler(),
        Some(resolved(machine.path(), "/bin/swiftc"))
    );
    assert_eq!(
        toolchains.cpp_wasm_compiler(),
        Some(resolved(machine.path(), "/bin/em++"))
    );
}

#[test]
fn the_windows_package_paths_are_read() {
    let machine = tempfile::tempdir().expect("machine");
    write(
        machine.path(),
        r#"{"toolchains": {"webview2Sdk": "webview2", "makemsix": "/bin/makemsix"}}"#,
    );
    let toolchains = MachineToolchains::read_within(machine.path(), machine.path()).expect("read");
    assert_eq!(
        toolchains.webview2_sdk(),
        Some(machine.path().join("webview2"))
    );
    assert_eq!(
        toolchains.makemsix(),
        Some(resolved(machine.path(), "/bin/makemsix"))
    );
}

#[test]
fn the_script_runtime_path_is_read_from_the_folder_of_the_file() {
    let machine = tempfile::tempdir().expect("machine");
    write(
        machine.path(),
        r#"{"toolchains": {"javascriptRuntime": "tools/node"}}"#,
    );
    let toolchains = MachineToolchains::read_within(machine.path(), machine.path()).expect("read");
    assert_eq!(
        toolchains.javascript_runtime(),
        Some(machine.path().join("tools/node"))
    );
}

#[test]
fn a_file_above_the_root_folder_is_not_read() {
    let outside = tempfile::tempdir().expect("outside");
    write(
        outside.path(),
        r#"{"toolchains": {"teavmHome": "/outside/teavm"}}"#,
    );
    let machine = outside.path().join("machine");
    let project = machine.join("apps/shop");
    std::fs::create_dir_all(&project).expect("project");
    let toolchains = MachineToolchains::read_within(&project, &machine).expect("read");
    assert_eq!(toolchains, MachineToolchains::default());
}

#[test]
fn without_a_root_folder_a_file_above_is_read() {
    let outside = tempfile::tempdir().expect("outside");
    write(
        outside.path(),
        r#"{"toolchains": {"teavmHome": "/outside/teavm"}}"#,
    );
    let project = outside.path().join("machine/apps/shop");
    std::fs::create_dir_all(&project).expect("project");
    let toolchains = MachineToolchains::read(&project).expect("read");
    assert_eq!(
        toolchains.teavm_home(),
        Some(resolved(outside.path(), "/outside/teavm"))
    );
}

#[test]
fn a_snake_case_windows_key_is_refused() {
    let machine = tempfile::tempdir().expect("machine");
    write(
        machine.path(),
        r#"{"toolchains": {"webview2_sdk": "/sdk"}}"#,
    );
    let problem = MachineToolchains::read(machine.path()).expect_err("refused");
    assert!(problem.contains("toolchains"), "{problem}");
}

#[test]
fn an_unknown_toolchain_name_is_refused() {
    let machine = tempfile::tempdir().expect("machine");
    write(
        machine.path(),
        r#"{"toolchains": {"TAC_TEAVM_HOME": "/opt/teavm"}}"#,
    );
    let problem = MachineToolchains::read(machine.path()).expect_err("refused");
    assert!(problem.contains("toolchains"), "{problem}");
}

#[test]
fn a_file_that_is_not_json_is_refused() {
    let machine = tempfile::tempdir().expect("machine");
    write(machine.path(), "not json");
    let problem = MachineToolchains::read(machine.path()).expect_err("refused");
    assert!(problem.contains(MachineToolchains::FILE), "{problem}");
}
