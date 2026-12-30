use super::TypeScriptCompiler;
use crate::Failure;
use std::path::Path;
use yckr_core::external_command::{PartialOutput, ToolError};

struct StartError;

impl StartError {
    const SOURCE: &'static str = "client/services/ClockService.ts";
    const PROGRAM: &'static str = "tsc";
    const INSTALL: &'static str = "Install";

    fn failure(error: &ToolError) -> (String, String) {
        let failure: Failure =
            TypeScriptCompiler::start_error(Self::SOURCE, Path::new(Self::PROGRAM), error);
        let first = &failure.diagnostics()[0];
        (
            first.message.clone(),
            first.help.clone().unwrap_or_default(),
        )
    }
}

#[test]
fn a_compiler_that_is_too_slow_is_not_reported_as_missing() {
    let late = ToolError::TimedOut(PartialOutput::default());
    let (message, help) = StartError::failure(&late);

    assert!(message.contains(StartError::SOURCE), "{message}");
    assert!(message.contains("did not finish within"), "{message}");
    assert!(message.contains("120 seconds"), "{message}");
    assert!(!message.contains(StartError::INSTALL), "{message}");
    assert!(help.contains("slow"), "{help}");
    assert!(!help.contains(StartError::INSTALL), "{help}");
}

#[test]
fn a_compiler_that_cannot_start_is_reported_with_the_install_advice() {
    let missing = ToolError::Spawn(std::io::Error::from(std::io::ErrorKind::NotFound));
    let (message, help) = StartError::failure(&missing);

    assert!(message.contains("cannot start the TypeScript compiler 'tsc'"));
    assert!(help.contains(StartError::INSTALL), "{help}");
}
