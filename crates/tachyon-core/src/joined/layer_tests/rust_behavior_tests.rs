#![allow(clippy::expect_used)]

use yckr_core::external_command::ToolOutput;

use std::path::{Path, PathBuf};

use std::time::Duration;

fn executable_path(directory: &Path, name: &str) -> PathBuf {
    if cfg!(windows) {
        directory.join(format!("{name}.exe"))
    } else {
        directory.join(name)
    }
}

async fn run_successfully(command: &mut tokio::process::Command, description: &str) -> ToolOutput {
    let output = yckr_core::external_command::run(command, Duration::from_mins(2), 65_536)
        .await
        .expect(description);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

async fn compile_and_run(
    source: &Path,
    executable: &Path,
    compiler_description: &str,
    execution_description: &str,
) -> String {
    let mut compiler = tokio::process::Command::new("rustc");
    compiler
        .args(["--edition", "2024"])
        .arg(source)
        .arg("-o")
        .arg(executable);
    run_successfully(&mut compiler, compiler_description).await;
    let mut command = tokio::process::Command::new(executable);
    let output = run_successfully(&mut command, execution_description).await;
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn contract_service_source() -> String {
    let fixture = include_str!("../../../tests/fixtures/behavior/rust_annotations.yon.rs");
    let (providers, _) = fixture
        .split_once("\nstruct Handler;")
        .expect("Yon entry boundary");
    let providers = providers
        .replace("YON_", "TAC_")
        .replace("yon.", "tac.")
        .replace("\"yon\"", "\"tac\"");
    format!(
        r#"
struct ContractService {{
    ready: bool,
}}
impl ContractService {{
    pub fn new() -> Self {{ Self {{ ready: true }} }}
    pub fn run(&self) -> String {{
        let value = exercise().expect("all Rust native behavior adapters");
        assert_eq!(value.get("fresh").and_then(|value| value.get("calls")), Some(&BehaviorValue::Number(2.0)));
        assert_eq!(value.get("remote"), Some(&BehaviorValue::from("/products")));
        String::from("native behaviors passed")
    }}
}}
{providers}
"#
    )
}

fn native_bridge_program(lowered: &str, table: &str) -> String {
    let prelude = kwyckr::test_support::native::companion_prelude();
    format!(
        r###"{lowered}
{table}
const TAC_APPLICATION_ID: &str = "org.tachyon.behavior.contract";
fn tac_service_members(service: &str) -> Option<Vec<(&'static str, TacMember)>> {{ (service == "contract").then(tac_create) }}
fn tac_service_required(_service: &str) -> &'static [&'static str] {{ &[] }}
fn tac_service_needs(_service: &str) -> &'static [&'static str] {{ &[] }}
fn tac_service_held(_held: &str) -> Option<Vec<(&'static str, TacMember)>> {{ None }}
{prelude}
fn main() {{
    let _ = tac_invoke_owned(r##"{{"route":"/","service":"contract","owner":"00000000-0000-4000-8000-000000000001","op":"init"}}"##);
    let answer = tac_invoke_owned(r##"{{"route":"/","service":"contract","owner":"00000000-0000-4000-8000-000000000001","op":"call","name":"run","args":[]}}"##);
    assert_eq!(answer, r##"{{"value":"native behaviors passed"}}"##);
    println!("native behavior bridge passed");
}}
"###
    )
}

#[tokio::test]
async fn rust_tac_behaviors_execute_through_the_native_companion_bridge() {
    let lowered = crate::behavior::polyglot::lower(
        Path::new("client/services/ContractService.rs"),
        &contract_service_source(),
        "tac",
    )
    .expect("native lowering")
    .expect("annotated native source");
    let table = kwyckr::test_support::companion::owner_table(
        yckr_core::companion_language::CompanionLanguage::Rust,
        &lowered,
        "client/services/ContractService.rs",
        &[],
        "",
        false,
    )
    .expect("real native member table");
    let root = tempfile::tempdir().expect("native runtime directory");
    let source = root.path().join("companion.rs");
    let executable = executable_path(root.path(), "companion");
    std::fs::write(&source, native_bridge_program(&lowered, &table)).expect("native program");
    let output = compile_and_run(
        &source,
        &executable,
        "native Rust compiler",
        "native Rust execution",
    )
    .await;
    assert!(output.contains("native behavior bridge passed"));
}
