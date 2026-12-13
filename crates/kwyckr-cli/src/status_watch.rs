use crate::frontend_life::FrontendLife;
use crate::peer_link::PeerLink;
use crate::record_follow::RecordFollow;
use crate::status_call::StatusCall;
use kwyckr::BackendSwitch;
use std::sync::Arc;
use std::time::Duration;
use yckr_cli::utils::TerminalLine;
use yckr_serve::status_route::StatusRoute;

pub struct StatusWatch {
    pub switch: BackendSwitch,
    pub link: Option<PeerLink>,
    pub answering: bool,
    pub follow: Option<RecordFollow>,
    pub life: Arc<FrontendLife>,
}

impl StatusWatch {
    const LOST: &'static str = "yckr: backend not answering status";
    const BACK: &'static str = "yckr: backend answers status again";

    pub async fn run(self) {
        self.forever().await;
    }

    async fn forever(mut self) {
        let interval = Duration::from_millis(StatusRoute::POLL_INTERVAL_MS);
        loop {
            tokio::time::sleep(interval).await;
            self.check().await;
        }
    }

    async fn check(&mut self) {
        self.check_current().await;
        let found = self.follow_record().await;
        self.adopt(found);
    }

    async fn check_current(&mut self) {
        let Some(link) = &self.link else {
            return;
        };
        let now = StatusCall::ask(link.address, &link.secret).await.is_some();
        Self::report(self.answering, now);
        self.life.answering(self.answering, now);
        self.answering = now;
    }

    async fn follow_record(&mut self) -> Option<PeerLink> {
        let follow = self.follow.as_mut()?;
        follow.next(self.link.as_ref()).await
    }

    fn adopt(&mut self, found: Option<PeerLink>) {
        let Some(link) = found else {
            return;
        };
        self.switch
            .point_to_address(link.address, link.secret.text().to_owned());
        self.link = Some(link);
        self.answering = true;
    }

    fn report(before: bool, now: bool) {
        Self::print_when([before, now] == [true, false], Self::LOST);
        Self::print_when([before, now] == [false, true], Self::BACK);
    }

    fn print_when(print: bool, line: &str) {
        if print {
            TerminalLine::error(line);
        }
    }
}
