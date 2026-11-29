use super::backend_process::BackendProcess;
use std::io::Write;
use std::process::Command;
use std::sync::{Arc, Mutex};
#[cfg(unix)]
use std::time::{Duration, Instant};

#[derive(Clone, Default)]
struct SharedOutput {
    bytes: Arc<Mutex<Vec<u8>>>,
}

#[cfg(unix)]
impl SharedOutput {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.bytes.lock().expect("output")).into_owned()
    }

    fn wait_for(&self, ending: &str) -> String {
        let deadline = Instant::now() + Duration::from_secs(10);
        while !self.text().ends_with(ending) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        self.text()
    }
}

impl Write for SharedOutput {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        self.bytes.lock().expect("output").extend_from_slice(buffer);
        Ok(buffer.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(unix)]
fn fake_backend(script: &str) -> Command {
    let mut command = Command::new("sh");
    command.arg("-c").arg(script);
    command
}

#[cfg(unix)]
#[test]
fn the_ready_line_is_hidden_and_every_other_line_passes_through() {
    let output = SharedOutput::default();
    let process = BackendProcess::start_with_output(
        fake_backend(
            "read secret; echo \"secret length ${#secret}\"; echo before; \
             echo 'tachyon-backend-ready 4321'; echo after; \
             echo 'tachyon-backend-ready 9999'; cat > /dev/null",
        ),
        Box::new(output.clone()),
    )
    .expect("ready");
    assert_eq!(process.port(), 4321);
    let shown = output.wait_for("tachyon-backend-ready 9999\n");
    assert_eq!(
        shown,
        "secret length 43\nbefore\nafter\ntachyon-backend-ready 9999\n"
    );
    let status = process
        .stop()
        .expect("the backend stops when its input closes");
    assert!(status.success(), "{status}");
}

#[cfg(unix)]
#[test]
fn a_backend_that_stops_before_it_is_ready_is_reported() {
    let output = SharedOutput::default();
    let failure = BackendProcess::start_with_output(
        fake_backend("read secret; echo starting; exit 7"),
        Box::new(output.clone()),
    )
    .err()
    .expect("a failure");
    assert!(
        failure
            .to_string()
            .contains("The backend server stopped before it was ready"),
        "{failure}"
    );
    assert_eq!(output.wait_for("starting\n"), "starting\n");
}

#[test]
fn a_backend_that_cannot_start_is_reported() {
    let failure = BackendProcess::start_with_output(
        Command::new("/nonexistent/tachyon-backend"),
        Box::new(SharedOutput::default()),
    )
    .err()
    .expect("a failure");
    assert!(
        failure
            .to_string()
            .contains("Cannot start the backend server"),
        "{failure}"
    );
}

#[cfg(unix)]
#[test]
fn a_stop_line_that_cannot_be_written_is_reported_and_does_not_panic() {
    let process = BackendProcess::start_with_output(
        fake_backend("read secret; echo 'tachyon-backend-ready 4321'; exec 0<&-; sleep 1"),
        Box::new(SharedOutput::default()),
    )
    .expect("ready");
    std::thread::sleep(Duration::from_millis(300));
    let stopped = process.stop_within(Duration::from_millis(100));
    let problem = stopped.problem.clone().unwrap_or_default();
    assert!(
        problem.contains("cannot give the backend server its stop time"),
        "{stopped:?}"
    );
    assert!(
        stopped.status.is_some_and(|status| status.success()),
        "{stopped:?}"
    );
}
