use crate::start_stopped::StartStopped;
use kwyckr::Failure;
use std::future::{Future, pending};
use tokio::sync::watch;

pub struct StopRequest;

impl StopRequest {
    pub fn wait(stop: watch::Receiver<bool>) -> impl Future<Output = ()> {
        Self::requested_or_never(stop)
    }

    pub fn race<T>(
        work: impl Future<Output = Result<T, Failure>>,
        stop: watch::Receiver<bool>,
    ) -> impl Future<Output = Result<T, Failure>> {
        Self::first_of(work, stop)
    }

    async fn requested_or_never(mut stop: watch::Receiver<bool>) {
        let Ok(_requested) = stop.wait_for(|requested| *requested).await else {
            return pending().await;
        };
    }

    async fn first_of<T>(
        work: impl Future<Output = Result<T, Failure>>,
        stop: watch::Receiver<bool>,
    ) -> Result<T, Failure> {
        tokio::select! {
            done = work => done,
            () = Self::requested_or_never(stop) => Err(StartStopped::failure()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::StopRequest;
    use std::time::Duration;
    use tokio::sync::watch;

    #[tokio::test]
    async fn a_dropped_sender_is_never_a_stop() {
        let (sender, stop) = watch::channel(false);
        drop(sender);
        let waited =
            tokio::time::timeout(Duration::from_millis(200), StopRequest::wait(stop)).await;
        assert!(
            waited.is_err(),
            "a closed stop channel must not read as a stop"
        );
    }

    #[tokio::test]
    async fn a_stop_wins_the_race_with_the_stop_failure() {
        let (sender, stop) = watch::channel(false);
        let work = std::future::pending::<Result<(), kwyckr::Failure>>();
        let racing = tokio::spawn(StopRequest::race(work, stop));
        sender.send_replace(true);
        let failure = racing
            .await
            .ok()
            .and_then(Result::err)
            .map(|failure| failure.to_string());
        assert!(failure.unwrap_or_default().contains("TY2116"));
    }
}
