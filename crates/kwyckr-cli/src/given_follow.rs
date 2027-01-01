use crate::frontend_life::FrontendLife;
use crate::peer_link::PeerLink;
use crate::status_call::StatusCall;
use kwyckr::BackendSecret;
use std::net::SocketAddr;
use std::sync::Arc;
use yckr_cli::utils::TerminalLine;
use yckr_serve::backend_status::BackendStatus;

pub struct GivenFollow {
    address: SocketAddr,
    secret: BackendSecret,
    asks_left: u8,
    life: Arc<FrontendLife>,
}

impl GivenFollow {
    pub const ASKS: u8 = 60;

    #[must_use]
    pub const fn new(address: SocketAddr, secret: BackendSecret, life: Arc<FrontendLife>) -> Self {
        Self {
            address,
            secret,
            asks_left: Self::ASKS,
            life,
        }
    }

    pub async fn next(&mut self, current: Option<&PeerLink>) -> Option<PeerLink> {
        self.ask_while_unlinked(current.is_some()).await
    }

    async fn ask_while_unlinked(&mut self, linked: bool) -> Option<PeerLink> {
        if [linked, self.asks_left == 0].contains(&true) {
            return None;
        }
        self.asks_left -= 1;
        let status = StatusCall::ask(self.address, &self.secret).await;
        self.answered(status)
    }

    fn answered(&self, status: Option<BackendStatus>) -> Option<PeerLink> {
        let Some(status) = status else {
            self.note_last_ask();
            return None;
        };
        TerminalLine::error(&format!(
            "yckr: {} kyckr {} at {}",
            FrontendLife::LINKED_TO,
            status.version,
            self.address
        ));
        self.life
            .linked(&status.version, self.address, FrontendLife::LINKED_TO);
        Some(self.link())
    }

    fn note_last_ask(&self) {
        if self.asks_left == 0 {
            TerminalLine::error(&format!(
                "yckr: backend at {} did not answer status; start this command again to link it",
                self.address
            ));
        }
    }

    fn link(&self) -> PeerLink {
        PeerLink {
            address: self.address,
            secret: BackendSecret::from_text(self.secret.text().to_owned()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::GivenFollow;
    use crate::frontend_life::FrontendLife;
    use crate::slow_backend::SlowBackend;
    use std::error::Error;
    use std::sync::Arc;

    fn follow(backend: &SlowBackend, life: &Arc<FrontendLife>) -> GivenFollow {
        GivenFollow::new(backend.address, SlowBackend::secret(), Arc::clone(life))
    }

    #[tokio::test]
    async fn a_backend_that_never_answers_is_asked_a_bounded_number_of_times()
    -> Result<(), Box<dyn Error>> {
        let backend = SlowBackend::silent_for(usize::MAX).await?;
        let mut follow = follow(&backend, &Arc::new(FrontendLife::new(false)));
        for _ask in 0..usize::from(GivenFollow::ASKS) + 5 {
            assert!(follow.next(None).await.is_none());
        }
        assert_eq!(backend.asked(), usize::from(GivenFollow::ASKS));
        Ok(())
    }

    #[tokio::test]
    async fn a_linked_backend_is_not_asked_again() -> Result<(), Box<dyn Error>> {
        let backend = SlowBackend::silent_for(0).await?;
        let mut follow = follow(&backend, &Arc::new(FrontendLife::new(false)));
        let link = follow.next(None).await.ok_or("no link")?;
        assert!(follow.next(Some(&link)).await.is_none());
        assert_eq!(backend.asked(), 1);
        Ok(())
    }

    #[tokio::test]
    async fn a_late_link_is_shown_in_the_status_of_the_frontend() -> Result<(), Box<dyn Error>> {
        let backend = SlowBackend::silent_for(0).await?;
        let life = Arc::new(FrontendLife::new(false));
        life.no_backend();
        assert_eq!(life.status().linked, Some(false));
        let _link = follow(&backend, &life).next(None).await.ok_or("no link")?;
        assert_eq!(life.status().linked, Some(true));
        assert_eq!(
            life.status().peer_address,
            Some(backend.address.to_string())
        );
        Ok(())
    }
}
