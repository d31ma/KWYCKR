use crate::status_call::StatusCall;
use dyckr_serve::status_route::StatusRoute;
use kwyckr::BackendSecret;
use std::net::SocketAddr;
use std::time::Duration;

pub struct StatusWatch {
    pub address: SocketAddr,
    pub secret: BackendSecret,
    pub answering: bool,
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
        let now = StatusCall::ask(self.address, &self.secret).await.is_some();
        Self::report(self.answering, now);
        self.answering = now;
    }

    fn report(before: bool, now: bool) {
        match (before, now) {
            (true, false) => eprintln!("{}", Self::LOST),
            (false, true) => eprintln!("{}", Self::BACK),
            _ => {}
        }
    }
}
