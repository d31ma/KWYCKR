use super::WatchTask;
use dyckr_serve::producer_tasks::ProducerTasks;
use dyckr_serve::server_drain::ServerDrain;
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

    pub(crate) async fn shutdown(&mut self) {
        self.cancellation.cancel();
        self.producers.close();
        let mut producers = self.producers.take();
        let deadline = Instant::now() + ServerDrain::SHUTDOWN;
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
