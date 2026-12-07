use crate::stop_state::StopState;
use dyckr_cli::stop_event::StopEvent;
use std::future::pending;
use std::time::Duration;
use tokio::sync::watch;

#[derive(Clone, Debug)]
pub(crate) struct BackendStops {
    state: watch::Receiver<StopState>,
}

impl BackendStops {
    pub(crate) const fn new(state: watch::Receiver<StopState>) -> Self {
        Self { state }
    }

    pub(crate) async fn first_grace(mut self) -> Option<Duration> {
        let state = Self::reached(&mut self.state, StopState::is_stop).await;
        state.grace()
    }

    pub(crate) async fn forced(mut self) -> StopEvent {
        let state = Self::reached(&mut self.state, StopState::is_forced).await;
        Self::event_of(state).await
    }

    async fn reached(
        state: &mut watch::Receiver<StopState>,
        wanted: fn(&StopState) -> bool,
    ) -> StopState {
        let Ok(seen) = state.wait_for(wanted).await else {
            return pending().await;
        };
        *seen
    }

    async fn event_of(state: StopState) -> StopEvent {
        let StopState::Forced(event) = state else {
            return pending().await;
        };
        event
    }
}

#[cfg(test)]
mod tests {
    use super::BackendStops;
    use crate::stop_state::StopState;
    use std::time::Duration;
    use tokio::sync::watch;

    #[tokio::test]
    async fn a_dropped_sender_is_never_a_stop() {
        let (sender, state) = watch::channel(StopState::Running);
        drop(sender);
        let waited = tokio::time::timeout(
            Duration::from_millis(200),
            BackendStops::new(state).first_grace(),
        )
        .await;
        assert!(waited.is_err(), "a closed watch must not read as a stop");
    }

    #[tokio::test]
    async fn the_first_stop_carries_its_grace() {
        let (sender, state) = watch::channel(StopState::Running);
        let waiting = tokio::spawn(BackendStops::new(state).first_grace());
        sender.send_replace(StopState::First(Some(Duration::from_secs(3))));
        let grace = waiting.await.unwrap_or_default();
        assert_eq!(grace, Some(Duration::from_secs(3)));
    }
}
