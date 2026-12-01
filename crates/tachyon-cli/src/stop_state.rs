use dyckr_cli::stop_event::StopEvent;
use std::time::Duration;

#[derive(Clone, Copy, Debug)]
pub(crate) enum StopState {
    Running,
    First(Option<Duration>),
    Forced(StopEvent),
}

impl StopState {
    pub(crate) const fn is_stop(&self) -> bool {
        Self::stopping(self)
    }

    pub(crate) const fn is_forced(&self) -> bool {
        Self::forced(self)
    }

    pub(crate) const fn grace(self) -> Option<Duration> {
        Self::grace_of(self)
    }

    const fn stopping(state: &Self) -> bool {
        !matches!(state, Self::Running)
    }

    const fn forced(state: &Self) -> bool {
        matches!(state, Self::Forced(_))
    }

    const fn grace_of(state: Self) -> Option<Duration> {
        match state {
            Self::First(grace) => grace,
            Self::Running | Self::Forced(_) => None,
        }
    }
}
