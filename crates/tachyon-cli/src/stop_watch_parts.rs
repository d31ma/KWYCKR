use crate::bind_outcome::BindOutcome;
use crate::stop_state::StopState;
use std::fs::File;
use std::sync::mpsc::SyncSender;
use std::time::Duration;
use tachyon_core::Failure;
use tokio::sync::{oneshot, watch};

pub(crate) struct StopWatchParts {
    pub(crate) outcome: BindOutcome,
    pub(crate) output: File,
    pub(crate) state: watch::Sender<StopState>,
    pub(crate) input: oneshot::Receiver<Option<Duration>>,
    pub(crate) listened: SyncSender<Result<(), Failure>>,
}
