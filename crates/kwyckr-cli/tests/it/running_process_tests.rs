use crate::frontend_support::{RunningProcess, TestResult};
use std::process::{Command, Stdio};

struct LateOutput;

impl LateOutput {
    const SCRIPT: &'static str = "(sleep 2; echo late) & exit 3";
    const LINE: &'static str = "late";
    const CODE: i32 = 3;

    fn command() -> Command {
        let mut command = Command::new("sh");
        command
            .args(["-c", Self::SCRIPT])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }
}

#[test]
fn the_output_of_an_ended_process_is_read_until_it_closes() -> TestResult {
    let mut process = RunningProcess::start(LateOutput::command())?;
    let (status, lines) = process.finish()?;
    assert_eq!(status.code(), Some(LateOutput::CODE), "{lines:?}");
    assert_eq!(lines, [LateOutput::LINE]);
    Ok(())
}
