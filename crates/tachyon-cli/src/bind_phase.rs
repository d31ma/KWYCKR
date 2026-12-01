use dyckr_cli::stop_event::StopEvent;
use tachyon_core::{DevServer, Failure};

pub(crate) enum BindPhase {
    Bound(Result<DevServer, Failure>),
    StoppedAfter(Result<DevServer, Failure>),
    Cut,
    Forced(StopEvent),
}
