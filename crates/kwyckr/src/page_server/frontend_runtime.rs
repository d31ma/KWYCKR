use super::WatchTask;
use dyckr_serve::producer_tasks::ProducerTasks;
use tokio::task::JoinSet;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

pub(crate) struct FrontendRuntime {
    pub(crate) cancellation: CancellationToken,
    pub(crate) producers: ProducerTasks,
    tasks: JoinSet<()>,
    watcher: Option<WatchTask>,
}

impl FrontendRuntime {
    pub(crate) fn new(watcher: Option<WatchTask>) -> Self {
        Self {
            cancellation: CancellationToken::new(),
            producers: ProducerTasks::new(),
            tasks: JoinSet::new(),
            watcher,
        }
    }

    pub(crate) fn start(&mut self) {
        let watcher = self.watcher.take();
        self.spawn_watcher(watcher);
        let reaper =
            ProducerTasks::reap_producer_tasks(self.producers.clone(), self.cancellation.clone());
        self.tasks.spawn(reaper);
    }

    pub(crate) async fn shutdown_until(&mut self, deadline: Instant) {
        self.cancellation.cancel();
        self.producers.close();
        let mut producers = self.producers.take();
        let joined = Self::join_all(&mut self.tasks, &mut producers);
        let _settled = tokio::time::timeout_at(deadline, joined).await;
        self.tasks.abort_all();
        producers.abort_all();
    }

    fn spawn_watcher(&mut self, watcher: Option<WatchTask>) {
        if let Some(watcher) = watcher {
            self.tasks.spawn(watcher.run(self.cancellation.clone()));
        }
    }

    async fn join_all(tasks: &mut JoinSet<()>, producers: &mut JoinSet<()>) {
        while tasks.join_next().await.is_some() {}
        while producers.join_next().await.is_some() {}
    }
}

#[cfg(test)]
mod tests {
    use super::FrontendRuntime;
    use dyckr_serve::stop_window::StopWindow;
    use std::time::Duration;
    use tokio::time::Instant;

    struct NeverEnding;

    impl NeverEnding {
        const GRACE: Duration = Duration::from_millis(100);
        const MARGIN: Duration = Duration::from_millis(50);
        const GIVE_UP: Duration = Duration::from_secs(1);
    }

    #[tokio::test]
    async fn a_runtime_task_that_never_ends_does_not_hold_the_shutdown_past_the_deadline() {
        let mut runtime = FrontendRuntime::new(None);
        runtime.tasks.spawn(std::future::pending());
        let window = StopWindow::after_grace(NeverEnding::GRACE);
        let stopping = runtime.shutdown_until(window.deadline);
        let stopped =
            tokio::time::timeout_at(window.deadline + NeverEnding::GIVE_UP, stopping).await;
        let ended = Instant::now();
        assert!(
            stopped.is_ok(),
            "the shutdown was still waiting one second after the deadline"
        );
        assert!(
            ended >= window.deadline,
            "the shutdown ended before the deadline"
        );
        assert!(
            ended <= window.deadline + NeverEnding::MARGIN,
            "the shutdown ended {:?} after the deadline",
            ended - window.deadline
        );
    }
}
