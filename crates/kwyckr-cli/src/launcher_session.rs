use crate::frontend_control::FrontendControl;
use crate::frontend_life::FrontendLife;
use crate::launcher_link::LauncherLink;
use dyckr_cli::control::{ControlLink, ControlTransport, StopReason, StopRequest};
use kwyckr::Failure;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tokio::sync::watch;

pub struct LauncherSession {
    life: Arc<FrontendLife>,
    link: ControlLink,
    stop: watch::Receiver<Option<Duration>>,
    input_ended: Arc<AtomicBool>,
}

impl LauncherSession {
    pub async fn start(command: &str, control: Option<ControlTransport>) -> Result<Self, Failure> {
        let life = Arc::new(FrontendLife::new(control.is_some()));
        let request = StopRequest::new();
        let source = Arc::new(FrontendControl::new(Arc::clone(&life)));
        let link = ControlLink::start(command, control, source, request.sender()).await?;
        let (sender, stop) = watch::channel(None);
        let input_ended = Arc::new(AtomicBool::new(false));
        tokio::spawn(Self::forward(request, sender, Arc::clone(&input_ended)));
        Ok(Self {
            life,
            link,
            stop,
            input_ended,
        })
    }

    #[must_use]
    pub fn link(&self) -> LauncherLink {
        LauncherLink {
            life: Arc::clone(&self.life),
            stop: self.stop.clone(),
        }
    }

    #[must_use]
    pub fn no_self_restart(&self, asked: bool) -> bool {
        [asked, self.life.supervised()].contains(&true)
    }

    pub async fn finish(self, result: Result<(), Failure>) -> Result<(), Failure> {
        Self::record_failure(&self.life, &result);
        self.link.finish().await;
        Self::ended(self.input_ended.load(Ordering::SeqCst), result)
    }

    async fn forward(
        request: StopRequest,
        sender: watch::Sender<Option<Duration>>,
        input_ended: Arc<AtomicBool>,
    ) {
        let reason = request.asked().await;
        input_ended.store(reason.input_ended(), Ordering::SeqCst);
        let _sent = sender.send(Some(reason.grace()));
    }

    fn ended(input_ended: bool, result: Result<(), Failure>) -> Result<(), Failure> {
        if [input_ended, result.is_ok()] == [true, true] {
            std::process::exit(StopReason::INPUT_ENDED_EXIT);
        }
        result
    }

    fn record_failure(life: &FrontendLife, result: &Result<(), Failure>) {
        if let Err(failure) = result {
            life.failed_at_start(failure);
        }
    }
}
