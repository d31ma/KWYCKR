use crate::frontend_support::{RunningProcess, TestResult};
use crate::process_tree::ProcessTree;
use std::error::Error;
use std::process::{Command, Stdio};
use std::time::Duration;

struct StoppedTest;

impl StoppedTest {
    const ENTRY: &'static str = "process_guard_tests::hold_a_running_process";
    const ENTRY_FLAGS: [&'static str; 4] =
        ["--exact", "--ignored", "--nocapture", "--test-threads=1"];
    const HELD: &'static str = "holds process ";
    const HOLD_SECONDS: u64 = 45;
    const END_SECONDS: u64 = 15;

    fn start() -> Result<RunningProcess, Box<dyn Error>> {
        let mut command = Command::new(std::env::current_exe()?);
        command
            .arg(Self::ENTRY)
            .args(Self::ENTRY_FLAGS)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        RunningProcess::start(command)
    }

    fn held(test: &mut RunningProcess) -> Result<u32, Box<dyn Error>> {
        let line = test.ready(Self::HELD)?;
        let pid = line.split(Self::HELD).nth(1).ok_or("no process number")?;
        Ok(pid.trim().parse()?)
    }

    fn kill(test: &RunningProcess) -> TestResult {
        let status = Command::new("kill")
            .args(["-KILL", &test.pid().to_string()])
            .status()?;
        assert!(status.success(), "{status}");
        Ok(())
    }

    fn sleeper() -> Result<RunningProcess, Box<dyn Error>> {
        let mut command = Command::new("sleep");
        command
            .arg(Self::HOLD_SECONDS.to_string())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        RunningProcess::start(command)
    }
}

#[test]
fn a_process_ends_when_a_signal_stops_the_test_that_started_it() -> TestResult {
    let mut test = StoppedTest::start()?;
    let held = StoppedTest::held(&mut test)?;
    let before = ProcessTree::running(&[held])?;
    StoppedTest::kill(&test)?;
    let after = ProcessTree::left_running(&[held], Duration::from_secs(StoppedTest::END_SECONDS))?;
    assert_eq!(before, [held]);
    assert!(after.is_empty(), "still running: {after:?}");
    Ok(())
}

#[test]
#[ignore = "the entry of the stopped test: the guard test starts it as a child process"]
fn hold_a_running_process() -> TestResult {
    let mut sleeper = StoppedTest::sleeper()?;
    println!("{}{}", StoppedTest::HELD, sleeper.pid());
    let _ended = sleeper.exit_within(Duration::from_secs(StoppedTest::HOLD_SECONDS))?;
    Ok(())
}
