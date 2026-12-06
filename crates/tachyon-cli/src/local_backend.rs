use crate::local_end::LocalEnd;
use crate::local_start::LocalStart;
use crate::restart_log::RestartLog;
use kyckr_cli::KyckrCode;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tachyon_core::{BackendLink, BackendSwitch, DevServer, Failure, StopWindow};
use tokio::sync::{oneshot, watch};
use tokio::task::{AbortHandle, JoinError, JoinHandle};

type Running = JoinHandle<Result<(), Failure>>;
type Joined = Result<Result<(), Failure>, JoinError>;

pub(crate) struct LocalBackend {
    stop: watch::Sender<Option<Duration>>,
    task: JoinHandle<Result<(), Failure>>,
    current: Arc<Mutex<Option<AbortHandle>>>,
}

impl LocalBackend {
    const FAILURE_CODE: u16 = 1302;
    const LATE_STOP: &'static str = "the in-process backend server did not stop in time";

    pub(crate) fn watch(
        first: DevServer,
        start: LocalStart,
        switch: BackendSwitch,
        current: Arc<Mutex<Option<AbortHandle>>>,
    ) -> Self {
        let (stop, stopped) = watch::channel(None);
        let supervised = Self::supervise(first, start, switch, stopped, Arc::clone(&current));
        let task = tokio::spawn(supervised);
        Self {
            stop,
            task,
            current,
        }
    }

    pub(crate) async fn stop_within(self, window: StopWindow) -> Result<(), Failure> {
        let _sent = self.stop.send(Some(window.grace_left()));
        let supervisor = self.task.abort_handle();
        let joined = tokio::time::timeout_at(window.deadline, self.task).await;
        Self::finished(joined.ok(), &self.current, &supervisor)
    }

    fn finished(
        joined: Option<Joined>,
        current: &Mutex<Option<AbortHandle>>,
        supervisor: &AbortHandle,
    ) -> Result<(), Failure> {
        let Some(joined) = joined else {
            Self::abort(current);
            supervisor.abort();
            RestartLog::log_stop_problem(Self::LATE_STOP);
            return Ok(());
        };
        Self::run_result(joined)
    }

    async fn supervise(
        first: DevServer,
        start: LocalStart,
        switch: BackendSwitch,
        mut stopped: watch::Receiver<Option<Duration>>,
        current: Arc<Mutex<Option<AbortHandle>>>,
    ) -> Result<(), Failure> {
        let mut backend = first;
        loop {
            let (grace, stop_backend) = oneshot::channel::<Duration>();
            let mut running: Running =
                tokio::spawn(backend.run_until_with_grace(async move { stop_backend.await.ok() }));
            Self::remember(&current, &running);
            let reason = match Self::first_end(&mut running, &mut stopped).await {
                LocalEnd::Stop(left) => {
                    let _told = grace.send(left);
                    return Self::run_result(running.await);
                }
                LocalEnd::Ended(reason) => reason,
            };
            switch.go_down();
            let Some(next) = Self::restarted(&start, &switch, &mut stopped, reason).await else {
                return Ok(());
            };
            backend = next;
        }
    }

    async fn first_end(
        running: &mut Running,
        stopped: &mut watch::Receiver<Option<Duration>>,
    ) -> LocalEnd {
        tokio::select! {
            asked = stopped.wait_for(Option::is_some) => {
                LocalEnd::Stop(asked.ok().and_then(|grace| *grace).unwrap_or_default())
            }
            ended = &mut *running => LocalEnd::Ended(Self::reason(ended)),
        }
    }

    fn reason(ended: Joined) -> String {
        match ended {
            Ok(Ok(())) => String::from("the in-process backend server stopped"),
            Ok(Err(failure)) => format!(
                "the in-process backend server failed: {}",
                failure.to_string().trim_end()
            ),
            Err(error) => format!("the in-process backend server stopped: {error}"),
        }
    }

    async fn restarted(
        start: &LocalStart,
        switch: &BackendSwitch,
        stopped: &mut watch::Receiver<Option<Duration>>,
        reason: String,
    ) -> Option<DevServer> {
        let mut reason = reason;
        let mut shown = None;
        for attempt in 1_usize.. {
            let delay = RestartLog::delay(attempt);
            RestartLog::log_restart(attempt, delay, &reason);
            match Self::start_after(delay, start, stopped).await? {
                Ok((backend, link)) => return Some(Self::pointed(backend, link, switch)),
                Err(failure) => RestartLog::show_once(&mut shown, &failure),
            }
            reason = String::from(RestartLog::START_FAILED);
        }
        None
    }

    async fn start_after(
        delay: Duration,
        start: &LocalStart,
        stopped: &mut watch::Receiver<Option<Duration>>,
    ) -> Option<Result<(DevServer, BackendLink), Failure>> {
        let starting = async move {
            tokio::time::sleep(delay).await;
            start.bind().await
        };
        tokio::select! {
            _stopped = stopped.wait_for(Option::is_some) => None,
            started = starting => Some(started),
        }
    }

    fn pointed(backend: DevServer, link: BackendLink, switch: &BackendSwitch) -> DevServer {
        switch.point_to(link);
        backend
    }

    fn remember(current: &Mutex<Option<AbortHandle>>, running: &Running) {
        *current.lock().unwrap_or_else(PoisonError::into_inner) = Some(running.abort_handle());
    }

    fn abort(current: &Mutex<Option<AbortHandle>>) {
        if let Some(handle) = current
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            handle.abort();
        }
    }

    fn run_result(joined: Joined) -> Result<(), Failure> {
        joined.unwrap_or_else(|error| {
            Err(crate::CliFailure::coded(
                KyckrCode::from_number(Self::FAILURE_CODE),
                format!("The in-process backend server stopped: {error}."),
                "Start ty again.",
            ))
        })
    }

    #[cfg(test)]
    pub(crate) fn stop_current_for_test(current: &Mutex<Option<AbortHandle>>) {
        Self::abort(current);
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use super::LocalBackend;
    use std::process::Command;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;
    use tachyon_core::StopWindow;
    use tokio::sync::watch;
    use tokio::time::Instant;

    struct IgnoredStop;

    impl IgnoredStop {
        const GRACE: Duration = Duration::from_millis(100);
        const MARGIN: Duration = Duration::from_millis(50);
        const GIVE_UP: Duration = Duration::from_secs(1);
        const HELPER: &'static str =
            "local_backend::tests::a_backend_that_ignores_the_stop_is_left_at_the_deadline";
        const EVENT: &'static str = "\"event\":\"runtime.backend_stop_problem\"";

        fn backend() -> LocalBackend {
            let (stop, _stopped) = watch::channel(None);
            LocalBackend {
                stop,
                task: tokio::spawn(std::future::pending()),
                current: Arc::new(Mutex::new(None)),
            }
        }
    }

    #[tokio::test(start_paused = true)]
    #[ignore = "run by a_backend_that_ignores_the_stop_logs_a_stop_problem"]
    async fn a_backend_that_ignores_the_stop_is_left_at_the_deadline() {
        let window = StopWindow::after_grace(IgnoredStop::GRACE);
        let stopping = IgnoredStop::backend().stop_within(window);
        let stopped =
            tokio::time::timeout_at(window.deadline + IgnoredStop::GIVE_UP, stopping).await;
        let ended = Instant::now();
        assert!(
            matches!(stopped, Ok(Ok(()))),
            "the stop was still waiting one second after the deadline"
        );
        assert!(
            ended >= window.deadline,
            "the stop ended before the deadline"
        );
        assert!(
            ended <= window.deadline + IgnoredStop::MARGIN,
            "the stop ended {:?} after the deadline",
            ended - window.deadline
        );
    }

    #[test]
    fn a_backend_that_ignores_the_stop_logs_a_stop_problem() {
        let output = Command::new(std::env::current_exe().expect("test binary"))
            .args([IgnoredStop::HELPER, "--exact", "--ignored", "--nocapture"])
            .output()
            .expect("run the helper test");
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success(), "{stdout}{stderr}");
        assert!(stdout.contains("1 passed"), "{stdout}");
        assert!(stderr.contains(IgnoredStop::EVENT), "{stderr}");
    }
}
