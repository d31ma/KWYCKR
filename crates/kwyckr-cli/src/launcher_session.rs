use crate::frontend_control::FrontendControl;
use crate::frontend_life::FrontendLife;
use crate::launcher_link::LauncherLink;
use dyckr_cli::control::{ControlLink, StopRequest};
use kwyckr::Failure;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;

pub struct LauncherSession {
    life: Arc<FrontendLife>,
    link: ControlLink,
    stop: watch::Receiver<Option<Duration>>,
}

impl LauncherSession {
    pub async fn start(command: &str, control: Option<SocketAddr>) -> Result<Self, Failure> {
        let life = Arc::new(FrontendLife::new(control.is_some()));
        let request = StopRequest::new();
        let source = Arc::new(FrontendControl::new(Arc::clone(&life)));
        let link = ControlLink::start(command, control, source, request.sender()).await?;
        let (sender, stop) = watch::channel(None);
        tokio::spawn(Self::forward(request, sender));
        Ok(Self { life, link, stop })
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
        result
    }

    async fn forward(request: StopRequest, sender: watch::Sender<Option<Duration>>) {
        let grace = request.asked().await;
        let _sent = sender.send(Some(grace));
    }

    fn record_failure(life: &FrontendLife, result: &Result<(), Failure>) {
        if let Err(failure) = result {
            life.failed_at_start(failure);
        }
    }
}
