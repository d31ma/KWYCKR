use crate::preview_rebuild::PreviewRebuild;
use dyckr_cli::CliFailure;
use dyckr_cli::shutdown::ShutdownSignals;
use kwyckr::Failure;
use kwyckr::KwyckrCode;
use tokio::sync::watch;
use tokio::task::JoinHandle;

pub struct PreviewBundleWatcher {
    cancellation: watch::Sender<bool>,
    task: Option<JoinHandle<()>>,
}

impl PreviewBundleWatcher {
    const STOPPED: u16 = 1303;

    #[must_use]
    pub fn start(rebuild: PreviewRebuild) -> Self {
        let (cancellation, cancelled) = watch::channel(false);
        let fingerprint = rebuild.fingerprint();
        let task = tokio::spawn(rebuild.watch(fingerprint, cancelled));
        Self {
            cancellation,
            task: Some(task),
        }
    }

    #[must_use]
    pub fn cancellation_handle(&self) -> watch::Sender<bool> {
        self.cancellation.clone()
    }

    pub async fn cancel_after(
        shutdown: ShutdownSignals,
        cancellation: Option<watch::Sender<bool>>,
    ) {
        shutdown.wait().await;
        Self::cancel(cancellation);
    }

    pub async fn cancel_and_join(mut self) -> Result<(), Failure> {
        self.cancellation.send_replace(true);
        Self::joined(self.task.take()).await
    }

    fn cancel(cancellation: Option<watch::Sender<bool>>) {
        if let Some(sender) = cancellation {
            sender.send_replace(true);
        }
    }

    async fn joined(task: Option<JoinHandle<()>>) -> Result<(), Failure> {
        let Some(task) = task else {
            return Ok(());
        };
        task.await.map_err(|error| {
            CliFailure::coded(
                KwyckrCode::from_number(Self::STOPPED),
                format!("Preview rebuild watcher stopped unexpectedly: {error}"),
                "Restart the preview server.",
            )
        })
    }
}

impl Drop for PreviewBundleWatcher {
    fn drop(&mut self) {
        self.cancellation.send_replace(true);
        self.task.iter().for_each(JoinHandle::abort);
    }
}
