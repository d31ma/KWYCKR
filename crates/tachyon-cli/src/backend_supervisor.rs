use serde_json::json;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use tachyon_core::{BackendProcess, BackendSwitch, Failure};
use tokio::sync::watch;
use tokio::task::JoinHandle;

pub(crate) struct BackendSupervisor {
    stop: watch::Sender<bool>,
    task: JoinHandle<Option<BackendProcess>>,
}

impl BackendSupervisor {
    const DELAYS_MS: [u64; 5] = [500, 1_000, 2_000, 4_000, 10_000];
    const EVENT: &'static str = "runtime.backend_restart";
    const START_FAILED: &'static str = "the new backend server did not start";

    pub(crate) fn command(executable: &Path, root: &Path) -> Command {
        let mut command = Command::new(executable);
        command.args(["serve", "--backend"]).arg(root);
        command
    }

    pub(crate) fn watch(
        backend: BackendProcess,
        switch: BackendSwitch,
        launch: (PathBuf, PathBuf),
    ) -> Self {
        let (stop, stopped) = watch::channel(false);
        let task = tokio::spawn(Self::supervise(backend, switch, launch, stopped));
        Self { stop, task }
    }

    pub(crate) async fn stop(self) {
        let _sent = self.stop.send(true);
        let current = self.task.await.ok().flatten();
        Self::stop_current(current).await;
    }

    async fn supervise(
        mut backend: BackendProcess,
        switch: BackendSwitch,
        launch: (PathBuf, PathBuf),
        mut stopped: watch::Receiver<bool>,
    ) -> Option<BackendProcess> {
        loop {
            let closed = backend.output_closed();
            if Self::stopped_first(closed, &mut stopped).await {
                return Some(backend);
            }
            switch.go_down();
            let reason = Self::reap(backend).await;
            backend = Self::restarted(&launch, &switch, &mut stopped, reason).await?;
        }
    }

    async fn stopped_first(
        closed: Option<tokio::sync::oneshot::Receiver<()>>,
        stopped: &mut watch::Receiver<bool>,
    ) -> bool {
        let Some(closed) = closed else {
            let _stopped = stopped.wait_for(|stop| *stop).await;
            return true;
        };
        tokio::select! {
            _stopped = stopped.wait_for(|stop| *stop) => true,
            _closed = closed => false,
        }
    }

    async fn reap(backend: BackendProcess) -> String {
        let status = tokio::task::spawn_blocking(move || backend.stop()).await;
        status
            .ok()
            .flatten()
            .map_or_else(|| String::from("unknown"), |status| status.to_string())
    }

    async fn restarted(
        launch: &(PathBuf, PathBuf),
        switch: &BackendSwitch,
        stopped: &mut watch::Receiver<bool>,
        reason: String,
    ) -> Option<BackendProcess> {
        let mut reason = reason;
        let mut shown = None;
        for attempt in 1_usize.. {
            let delay = Self::delay(attempt);
            Self::log_restart(attempt, delay, &reason);
            let started = Self::start_after(delay, launch, stopped).await?;
            match started {
                Ok(process) => return Some(Self::pointed(process, switch)),
                Err(failure) => Self::show_once(&mut shown, &failure),
            }
            reason = String::from(Self::START_FAILED);
        }
        None
    }

    fn delay(attempt: usize) -> Duration {
        let index = attempt.saturating_sub(1).min(Self::DELAYS_MS.len() - 1);
        Duration::from_millis(Self::DELAYS_MS[index])
    }

    async fn start_after(
        delay: Duration,
        launch: &(PathBuf, PathBuf),
        stopped: &mut watch::Receiver<bool>,
    ) -> Option<Result<BackendProcess, Failure>> {
        let (executable, root) = launch;
        let command = Self::command(executable, root);
        let starting = async move {
            tokio::time::sleep(delay).await;
            tokio::task::spawn_blocking(move || BackendProcess::start(command)).await
        };
        tokio::select! {
            _stopped = stopped.wait_for(|stop| *stop) => None,
            started = starting => started.ok(),
        }
    }

    fn pointed(process: BackendProcess, switch: &BackendSwitch) -> BackendProcess {
        switch.point_to(process.link());
        process
    }

    fn show_once(shown: &mut Option<String>, failure: &Failure) {
        let text = failure.to_string();
        if shown.as_deref() != Some(text.as_str()) {
            eprint!("{text}");
            *shown = Some(text);
        }
    }

    fn log_restart(attempt: usize, delay: Duration, reason: &str) {
        let delay_ms = u64::try_from(delay.as_millis()).unwrap_or(u64::MAX);
        let mut event = json!({
            "event": Self::EVENT,
            "event_version": 1,
            "attempt": attempt,
            "delay_ms": delay_ms,
            "reason": reason,
        });
        event.sort_all_objects();
        let line = serde_json::to_string(&event).unwrap_or_default();
        let stderr = std::io::stderr();
        let mut lock = stderr.lock();
        let _written = writeln!(lock, "{line}");
        let _flushed = lock.flush();
    }

    async fn stop_current(current: Option<BackendProcess>) {
        if let Some(backend) = current {
            let _stopped = tokio::task::spawn_blocking(move || backend.stop()).await;
        }
    }
}
