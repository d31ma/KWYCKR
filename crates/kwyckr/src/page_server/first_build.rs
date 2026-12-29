use tokio_util::sync::{CancellationToken, DropGuard};

#[derive(Clone, Debug)]
pub(crate) struct FirstBuild {
    finished: CancellationToken,
}

impl FirstBuild {
    pub(crate) fn pending(pending: bool) -> Self {
        let finished = CancellationToken::new();
        if !pending {
            finished.cancel();
        }
        Self { finished }
    }

    pub(crate) fn finish_on_drop(&self) -> DropGuard {
        self.finished.clone().drop_guard()
    }

    pub(crate) async fn finished_before(&self, stopping: &CancellationToken) -> bool {
        tokio::select! {
            biased;
            () = self.finished.cancelled() => true,
            () = stopping.cancelled() => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::FirstBuild;
    use tokio_util::sync::CancellationToken;

    #[tokio::test]
    async fn a_server_without_a_pending_build_answers_at_once() {
        let first_build = FirstBuild::pending(false);
        assert!(first_build.finished_before(&CancellationToken::new()).await);
    }

    #[tokio::test]
    async fn the_wait_ends_when_the_build_ends_in_any_way() {
        let first_build = FirstBuild::pending(true);
        let guard = first_build.finish_on_drop();
        drop(guard);
        assert!(first_build.finished_before(&CancellationToken::new()).await);
    }

    #[tokio::test]
    async fn the_wait_ends_when_the_server_stops() {
        let first_build = FirstBuild::pending(true);
        let stopping = CancellationToken::new();
        stopping.cancel();
        assert!(!first_build.finished_before(&stopping).await);
    }
}
