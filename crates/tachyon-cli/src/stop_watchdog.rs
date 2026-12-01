use crate::bind_outcome::BindOutcome;
use std::fs::File;
use std::io::{self, Write};
use std::time::Duration;
use tachyon_core::{BackendStopLine, CompilerGroups};

pub(crate) struct StopWatchdog;

impl StopWatchdog {
    const STOP_EXIT: i32 = 0;

    pub(crate) fn arm(outcome: BindOutcome, output: File, limit: Duration) {
        Self::arm_with(
            outcome,
            Box::new(output),
            limit,
            Box::new(Self::exit_process),
        );
    }

    pub(crate) fn arm_with(
        outcome: BindOutcome,
        mut output: Box<dyn Write + Send>,
        limit: Duration,
        terminate: Box<dyn FnOnce(i32) + Send>,
    ) {
        std::thread::spawn(move || {
            std::thread::sleep(limit);
            Self::fire(&outcome, output.as_mut(), terminate);
        });
    }

    fn exit_process(code: i32) {
        CompilerGroups::end_all();
        std::process::exit(code);
    }

    pub(crate) fn stdout_copy() -> io::Result<File> {
        Self::copied_stdout()
    }

    fn fire(outcome: &BindOutcome, output: &mut dyn Write, terminate: Box<dyn FnOnce(i32) + Send>) {
        if outcome.claim_stopping() {
            Self::write_line(output);
            terminate(Self::STOP_EXIT);
        }
    }

    fn write_line(output: &mut dyn Write) {
        let line = format!("\n{}\n", BackendStopLine::line());
        let _written = output
            .write_all(line.as_bytes())
            .and_then(|()| output.flush());
    }

    #[cfg(unix)]
    fn copied_stdout() -> io::Result<File> {
        use std::os::fd::AsFd as _;
        Ok(File::from(io::stdout().as_fd().try_clone_to_owned()?))
    }

    #[cfg(windows)]
    fn copied_stdout() -> io::Result<File> {
        use std::os::windows::io::AsHandle as _;
        Ok(File::from(io::stdout().as_handle().try_clone_to_owned()?))
    }
}

#[cfg(test)]
mod tests {
    use super::StopWatchdog;
    use crate::bind_outcome::BindOutcome;
    use std::io::Write;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    #[derive(Clone, Default)]
    struct Shared(Arc<Mutex<Vec<u8>>>);

    impl Shared {
        fn text(&self) -> String {
            self.0
                .lock()
                .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
                .unwrap_or_default()
        }
    }

    impl Write for Shared {
        fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
            if let Ok(mut bytes) = self.0.lock() {
                bytes.extend_from_slice(buffer);
            }
            Ok(buffer.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn armed(outcome: &BindOutcome) -> (Shared, Arc<Mutex<Vec<i32>>>) {
        let output = Shared::default();
        let exits = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&exits);
        StopWatchdog::arm_with(
            outcome.clone(),
            Box::new(output.clone()),
            Duration::from_millis(100),
            Box::new(move |code| {
                if let Ok(mut codes) = seen.lock() {
                    codes.push(code);
                }
            }),
        );
        (output, exits)
    }

    fn codes(exits: &Arc<Mutex<Vec<i32>>>) -> Vec<i32> {
        exits.lock().map(|codes| codes.clone()).unwrap_or_default()
    }

    #[test]
    fn the_watchdog_writes_the_stop_line_and_exits_when_bind_did_not_end() {
        let outcome = BindOutcome::default();
        let (output, exits) = armed(&outcome);
        assert!(
            codes(&exits).is_empty(),
            "it must not fire before its limit"
        );
        std::thread::sleep(Duration::from_millis(400));
        assert_eq!(output.text(), "\ntachyon-backend-stopped\n");
        assert_eq!(codes(&exits), vec![0]);
    }

    #[test]
    fn the_watchdog_does_nothing_after_the_ready_claim() {
        let outcome = BindOutcome::default();
        let (output, exits) = armed(&outcome);
        assert!(outcome.claim_serving());
        std::thread::sleep(Duration::from_millis(400));
        assert_eq!(output.text(), "");
        assert!(codes(&exits).is_empty());
    }

    #[test]
    fn the_watchdog_does_nothing_after_a_real_bind_failure() {
        let outcome = BindOutcome::default();
        let (output, exits) = armed(&outcome);
        assert!(outcome.claim_failed());
        std::thread::sleep(Duration::from_millis(400));
        assert_eq!(output.text(), "");
        assert!(codes(&exits).is_empty());
    }

    #[test]
    fn the_stdout_copy_writes_while_another_thread_holds_the_stdout_lock() {
        let (release, held) = std::sync::mpsc::channel::<()>();
        let (locked, is_locked) = std::sync::mpsc::channel::<()>();
        let holder = std::thread::spawn(move || {
            let _lock = std::io::stdout().lock();
            let _told = locked.send(());
            let _released = held.recv();
        });
        assert!(is_locked.recv().is_ok());
        let copy = StopWatchdog::stdout_copy();
        let written = copy.and_then(|mut file| file.write_all(b"\n").and_then(|()| file.flush()));
        assert!(written.is_ok(), "{written:?}");
        drop(release);
        assert!(holder.join().is_ok());
    }
}
