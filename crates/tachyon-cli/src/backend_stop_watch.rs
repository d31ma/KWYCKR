use crate::backend_stops::BackendStops;
use crate::bind_outcome::BindOutcome;
use crate::stop_input::StopInput;
use crate::stop_state::StopState;
use crate::stop_watch_parts::StopWatchParts;
use crate::stop_watchdog::StopWatchdog;
use dyckr_cli::CliFailure;
use dyckr_cli::platform_signals::PlatformSignals;
use kyckr_cli::KyckrCode;
use std::sync::mpsc::{Receiver, SyncSender};
use std::time::Duration;
use tachyon_core::Failure;
use tokio::sync::{oneshot, watch};

pub(crate) struct BackendStopWatch;

impl BackendStopWatch {
    pub(crate) const BIND_STOP_LIMIT: Duration = Duration::from_secs(10);
    const WATCHDOG_MARGIN: Duration = Duration::from_secs(5);
    const CODE: u16 = 1302;
    const HELP: &'static str =
        "Start the backend through `ty serve`; it needs its standard input and output.";

    pub(crate) fn start(outcome: BindOutcome) -> Result<(BackendStops, StopInput), Failure> {
        let output =
            StopWatchdog::stdout_copy().map_err(|error| Self::failure(&error.to_string()))?;
        let (state_sender, state) = watch::channel(StopState::Running);
        let (input_sender, input) = oneshot::channel();
        let (listened, told) = std::sync::mpsc::sync_channel(1);
        let parts = StopWatchParts {
            outcome,
            output,
            state: state_sender,
            input,
            listened,
        };
        Self::spawn(parts)?;
        Self::listening(&told)?;
        Ok((BackendStops::new(state), StopInput::new(input_sender)))
    }

    fn spawn(parts: StopWatchParts) -> Result<(), Failure> {
        std::thread::Builder::new()
            .name(String::from("backend-stop-watch"))
            .spawn(move || Self::run_thread(parts))
            .map(drop)
            .map_err(|error| Self::failure(&error.to_string()))
    }

    fn listening(told: &Receiver<Result<(), Failure>>) -> Result<(), Failure> {
        told.recv().unwrap_or_else(|_| {
            Err(Self::failure(
                "the stop-signal thread ended before it listened",
            ))
        })
    }

    fn run_thread(parts: StopWatchParts) {
        let built = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build();
        let Ok(runtime) = built else {
            let _told = parts
                .listened
                .send(Err(Self::failure("cannot start its runtime")));
            return;
        };
        runtime.block_on(Self::watch(parts));
    }

    async fn watch(parts: StopWatchParts) {
        let listened = PlatformSignals::listen();
        let signals = Self::reported(listened, &parts.listened);
        Self::follow_when(signals, parts).await;
    }

    async fn follow_when(signals: Option<PlatformSignals>, parts: StopWatchParts) {
        let Some(signals) = signals else {
            return;
        };
        Self::follow(signals, parts).await;
    }

    fn reported(
        listened: Result<PlatformSignals, Failure>,
        told: &SyncSender<Result<(), Failure>>,
    ) -> Option<PlatformSignals> {
        let report = listened.as_ref().map(drop).map_err(Clone::clone);
        let _told = told.send(report);
        listened.ok()
    }

    async fn follow(mut signals: PlatformSignals, parts: StopWatchParts) {
        let StopWatchParts {
            outcome,
            output,
            state,
            input,
            listened: _,
        } = parts;
        let first = Self::first_stop(&mut signals, input).await;
        state.send_replace(first);
        StopWatchdog::arm(
            outcome,
            output,
            Self::BIND_STOP_LIMIT + Self::WATCHDOG_MARGIN,
        );
        let second = signals.next_stop().await;
        state.send_replace(StopState::Forced(second));
    }

    async fn first_stop(
        signals: &mut PlatformSignals,
        input: oneshot::Receiver<Option<Duration>>,
    ) -> StopState {
        tokio::select! {
            grace = input => StopState::First(grace.ok().flatten()),
            _event = signals.next_stop() => StopState::First(None),
        }
    }

    fn failure(reason: &str) -> Failure {
        CliFailure::coded(
            KyckrCode::from_number(Self::CODE),
            format!("The backend server cannot watch for stop requests: {reason}"),
            Self::HELP,
        )
    }
}
