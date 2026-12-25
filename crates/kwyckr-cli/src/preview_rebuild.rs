use crate::build_target::BuildTarget;
use crate::command_host::CommandHost;
use crate::source_fingerprint::SourceFingerprint;
use crate::target_build::TargetBuild;
use kwyckr::Failure;
use kwyckr::TerminalText;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::time::Duration;
use tokio::sync::watch;

pub struct PreviewRebuild {
    pub host: CommandHost,
    pub project: PathBuf,
    pub out_dir: PathBuf,
    pub target: BuildTarget,
}

impl PreviewRebuild {
    const PAUSE: Duration = Duration::from_millis(400);

    #[must_use]
    pub fn fingerprint(&self) -> u64 {
        SourceFingerprint::of(&self.project)
    }

    pub async fn watch(self, fingerprint: u64, cancelled: watch::Receiver<bool>) {
        self.rounds(fingerprint, cancelled).await;
    }

    async fn rounds(&self, mut fingerprint: u64, mut cancelled: watch::Receiver<bool>) {
        while self.round(&mut fingerprint, &mut cancelled).await {}
    }

    async fn round(&self, fingerprint: &mut u64, cancelled: &mut watch::Receiver<bool>) -> bool {
        let awake = Self::paused(cancelled).await;
        let changed = self.changed(fingerprint);
        let build = self.build_when([awake, changed] == [true, true]);
        self.rebuilt(build, cancelled).await
    }

    async fn paused(cancelled: &mut watch::Receiver<bool>) -> bool {
        tokio::select! {
            biased;
            () = Self::cancelled(cancelled) => false,
            () = tokio::time::sleep(Self::PAUSE) => true,
        }
    }

    fn changed(&self, fingerprint: &mut u64) -> bool {
        let next = SourceFingerprint::of(&self.project);
        let previous = std::mem::replace(fingerprint, next);
        previous != next
    }

    fn build_when(
        &self,
        wanted: bool,
    ) -> Pin<Box<dyn Future<Output = Result<(), Failure>> + Send + '_>> {
        if wanted {
            return self.build();
        }
        Box::pin(std::future::ready(Ok(())))
    }

    fn build(&self) -> Pin<Box<dyn Future<Output = Result<(), Failure>> + Send + '_>> {
        Box::pin(async move {
            TargetBuild {
                host: &self.host,
                project: &self.project,
                no_incremental: false,
                jobs: None,
            }
            .build(&self.out_dir, self.target)
            .await
        })
    }

    async fn rebuilt(
        &self,
        build: Pin<Box<dyn Future<Output = Result<(), Failure>> + Send + '_>>,
        cancelled: &mut watch::Receiver<bool>,
    ) -> bool {
        tokio::select! {
            biased;
            () = Self::cancelled(cancelled) => false,
            result = build => self.reported(result),
        }
    }

    fn reported(&self, result: Result<(), Failure>) -> bool {
        let _shown = result.map_err(|failure| {
            TerminalText::error_block(&failure.located(&self.project).to_string());
        });
        true
    }

    async fn cancelled(cancelled: &mut watch::Receiver<bool>) {
        let _cancelled_or_closed = cancelled.wait_for(|value| *value).await;
    }
}
