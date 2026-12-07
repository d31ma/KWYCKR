use tachyon_core::{DevServer, Failure};
use yckr_cli::stop_event::StopEvent;

pub(crate) enum BindPhase {
    Bound(Result<DevServer, Failure>),
    StoppedAfter(Result<DevServer, Failure>),
    Cut,
    Forced(StopEvent),
}
