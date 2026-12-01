use crate::frontend_life::FrontendLife;
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;

#[derive(Clone)]
pub struct LauncherLink {
    pub life: Arc<FrontendLife>,
    pub stop: watch::Receiver<Option<Duration>>,
}

impl LauncherLink {
    pub async fn stopped<F>(self, shutdown: F)
    where
        F: Future<Output = ()> + Send,
    {
        Self::first_stop(shutdown, self.stop).await;
        self.life.stopping();
    }

    pub async fn grace_elapsed(self) {
        let grace = Self::asked(self.stop).await;
        tokio::time::sleep(grace).await;
    }

    async fn first_stop<F>(shutdown: F, stop: watch::Receiver<Option<Duration>>)
    where
        F: Future<Output = ()> + Send,
    {
        tokio::select! {
            () = shutdown => {}
            _grace = Self::asked(stop) => {}
        }
    }

    async fn asked(mut stop: watch::Receiver<Option<Duration>>) -> Duration {
        let asked = stop.wait_for(Option::is_some).await.map(|grace| *grace);
        Self::grace_or_wait(asked.ok().flatten()).await
    }

    async fn grace_or_wait(grace: Option<Duration>) -> Duration {
        let Some(grace) = grace else {
            return std::future::pending().await;
        };
        grace
    }
}
