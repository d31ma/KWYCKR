#![allow(clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::time::Duration;
use yckr_core::companion_language::CompanionLanguage;
use yckr_core::external_command::ToolOutput;

struct BehaviorBridge;

impl BehaviorBridge {
    const PROVIDERS: &'static str =
        include_str!("../../tests/fixtures/behavior/rust_annotations.rs");
    const SERVICE_PATH: &'static str = "client/services/ContractService.rs";
    const ENVIRONMENT: &'static str = "tac";
    const PASSED: &'static str = "native behavior bridge passed";
    const OUTPUT_LIMIT: usize = 65_536;
    const RUN_LIMIT: Duration = Duration::from_mins(2);

    fn executable_path(directory: &Path, name: &str) -> PathBuf {
        directory.join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
    }

    async fn run_successfully(
        command: &mut tokio::process::Command,
        description: &str,
    ) -> ToolOutput {
        let output = yckr_core::external_command::run(command, Self::RUN_LIMIT, Self::OUTPUT_LIMIT)
            .await
            .expect(description);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        output
    }

    async fn compile_and_run(source: &Path, executable: &Path) -> String {
        let mut compiler = tokio::process::Command::new("rustc");
        compiler
            .args(["--edition", "2024"])
            .arg(source)
            .arg("-o")
            .arg(executable);
        Self::run_successfully(&mut compiler, "native Rust compiler").await;
        let mut command = tokio::process::Command::new(executable);
        let output = Self::run_successfully(&mut command, "native Rust execution").await;
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    fn contract_service_source() -> String {
        let providers = Self::PROVIDERS;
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
        let prelude = super::companion_prelude();
        format!(
            r###"{lowered}
{table}
const KWYCKR_APPLICATION_ID: &str = "org.example.behavior.contract";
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

    fn lowered() -> String {
        crate::behavior::polyglot::lower(
            Path::new(Self::SERVICE_PATH),
            &Self::contract_service_source(),
            Self::ENVIRONMENT,
        )
        .expect("native lowering")
        .expect("annotated native source")
    }

    fn owner_table(lowered: &str) -> String {
        crate::companion::owner_table(
            CompanionLanguage::Rust,
            lowered,
            Self::SERVICE_PATH,
            &[],
            "",
            false,
        )
        .expect("real native member table")
    }

    async fn bridge_output() -> String {
        let lowered = Self::lowered();
        let table = Self::owner_table(&lowered);
        let root = tempfile::tempdir().expect("native runtime directory");
        let source = root.path().join("companion.rs");
        let executable = Self::executable_path(root.path(), "companion");
        std::fs::write(&source, Self::native_bridge_program(&lowered, &table))
            .expect("native program");
        Self::compile_and_run(&source, &executable).await
    }
}

#[tokio::test]
async fn rust_tac_behaviors_execute_through_the_native_companion_bridge() {
    let output = BehaviorBridge::bridge_output().await;
    assert!(output.contains(BehaviorBridge::PASSED), "{output}");
}
