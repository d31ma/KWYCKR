use crate::backend_launch::BackendLaunch;
use crate::restart_log::RestartLog;
use std::future::Future;
use std::path::PathBuf;
use std::process::ExitStatus;
use std::time::Duration;
use tachyon_core::{BackendProcess, BackendStopped, BackendSwitch, Failure, StartStop};
use tokio::sync::watch;
use tokio::task::{JoinError, JoinHandle};

pub(crate) struct BackendSupervisor {
    stop: watch::Sender<bool>,
    task: JoinHandle<Option<BackendProcess>>,
}

impl BackendSupervisor {
    pub(crate) fn watch(
        backend: BackendProcess,
        switch: BackendSwitch,
        launch: (BackendLaunch, PathBuf),
    ) -> Self {
        let (stop, stopped) = watch::channel(false);
        let task = tokio::spawn(Self::supervise(backend, switch, launch, stopped));
        Self { stop, task }
    }

    pub(crate) async fn stop_within(self, grace: Duration) {
        let _sent = self.stop.send(true);
        let current = Self::joined(self.task.await);
        Self::stop_current(current, grace).await;
    }

    fn joined(result: Result<Option<BackendProcess>, JoinError>) -> Option<BackendProcess> {
        result.unwrap_or_else(|error| {
            RestartLog::log_stop_problem(&format!("the backend supervisor stopped: {error}"));
            None
        })
    }

    async fn supervise(
        mut backend: BackendProcess,
        switch: BackendSwitch,
        launch: (BackendLaunch, PathBuf),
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
        launch: &(BackendLaunch, PathBuf),
        switch: &BackendSwitch,
        stopped: &mut watch::Receiver<bool>,
        reason: String,
    ) -> Option<BackendProcess> {
        let mut reason = reason;
        let mut shown = None;
        for attempt in 1_usize.. {
            let delay = RestartLog::delay(attempt);
            RestartLog::log_restart(attempt, delay, &reason);
            let started = Self::start_after(delay, launch, stopped).await?;
            match started {
                Ok(process) => return Some(Self::pointed(process, switch)),
                Err(failure) => RestartLog::show_once(&mut shown, &failure),
            }
            reason = String::from(RestartLog::START_FAILED);
        }
        None
    }

    async fn start_after(
        delay: Duration,
        launch: &(BackendLaunch, PathBuf),
        stopped: &mut watch::Receiver<bool>,
    ) -> Option<Result<BackendProcess, Failure>> {
        let slept = Self::slept(delay, stopped).await;
        let started = Self::start_raced(launch, stopped);
        Self::started_after(slept, started).await
    }

    async fn slept(delay: Duration, stopped: &mut watch::Receiver<bool>) -> Option<()> {
        tokio::select! {
            () = Self::stop_seen(stopped) => None,
            () = tokio::time::sleep(delay) => Some(()),
        }
    }

    async fn started_after<T>(
        slept: Option<()>,
        started: impl Future<Output = Option<T>>,
    ) -> Option<T> {
        slept?;
        started.await
    }

    async fn start_raced(
        launch: &(BackendLaunch, PathBuf),
        stopped: &mut watch::Receiver<bool>,
    ) -> Option<Result<BackendProcess, Failure>> {
        let (backend, root) = launch;
        let command = backend.command(root);
        let flag = StartStop::default();
        let shared = flag.clone();
        let mut starting =
            tokio::task::spawn_blocking(move || BackendProcess::start(command, shared));
        tokio::select! {
            started = &mut starting => started.ok(),
            () = Self::stop_seen(stopped) => Self::abandoned(starting, &flag).await,
        }
    }

    async fn stop_seen(stopped: &mut watch::Receiver<bool>) {
        let _seen = stopped.wait_for(|stop| *stop).await.is_ok();
    }

    async fn abandoned(
        starting: JoinHandle<Result<BackendProcess, Failure>>,
        flag: &StartStop,
    ) -> Option<Result<BackendProcess, Failure>> {
        flag.set();
        let Ok(Ok(backend)) = starting.await else {
            return None;
        };
        let _status = Self::reap(backend).await;
        None
    }

    fn pointed(process: BackendProcess, switch: &BackendSwitch) -> BackendProcess {
        switch.point_to(process.link());
        process
    }

    async fn stop_current(current: Option<BackendProcess>, grace: Duration) {
        let Some(backend) = current else {
            return;
        };
        let stopped = tokio::task::spawn_blocking(move || backend.stop_within(grace)).await;
        Self::report_stop(stopped);
    }

    fn report_stop(stopped: Result<BackendStopped, JoinError>) {
        let (status, written) = match stopped {
            Ok(stopped) => (Ok(stopped.status), stopped.problem),
            Err(error) => (Err(error), None),
        };
        for reason in written.into_iter().chain(Self::stop_problem(status)) {
            RestartLog::log_stop_problem(&reason);
        }
    }

    fn stop_problem(stopped: Result<Option<ExitStatus>, JoinError>) -> Option<String> {
        match stopped {
            Ok(Some(status)) if status.success() => None,
            Ok(Some(status)) => Some(format!("the backend server exited with {status}")),
            Ok(None) => Some(String::from("the backend server's exit could not be read")),
            Err(error) => Some(format!("stopping the backend server failed: {error}")),
        }
    }
}
