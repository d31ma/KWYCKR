use crate::frontend_peer::FrontendPeer;
use crate::frontend_view::FrontendView;
use kwyckr::Failure;
use std::net::SocketAddr;
use std::sync::Mutex;
use tachyon_contracts::{PRODUCT_VERSION, ProductName, ProductState, ProductStatus};
use tokio::sync::watch;

pub struct FrontendLife {
    view: watch::Sender<FrontendView>,
    url: Mutex<Option<String>>,
    peer: Mutex<Option<FrontendPeer>>,
    supervised: bool,
}

impl FrontendLife {
    pub const LINKED_TO: &'static str = "linked to";
    const NO_BACKEND: &'static str = "no backend";
    const NOT_ANSWERING: &'static str = "backend not answering status";
    const ANSWERING_AGAIN: &'static str = "backend answers status again";

    #[must_use]
    pub fn new(supervised: bool) -> Self {
        let (view, _receiver) = watch::channel(FrontendView::now(ProductState::Starting, None));
        Self {
            view,
            url: Mutex::new(None),
            peer: Mutex::new(None),
            supervised,
        }
    }

    #[must_use]
    pub const fn supervised(&self) -> bool {
        self.supervised
    }

    #[must_use]
    pub fn subscribe(&self) -> watch::Receiver<FrontendView> {
        self.view.subscribe()
    }

    #[must_use]
    pub fn url(&self) -> Option<String> {
        self.url.lock().ok().and_then(|url| url.clone())
    }

    pub fn bound_at(&self, url: String) {
        let _noted = self.url.lock().map(|mut known| *known = Some(url));
    }

    pub fn no_backend(&self) {
        self.enter(ProductState::Ready, Self::NO_BACKEND);
    }

    pub fn linked(&self, version: &str, address: SocketAddr, words: &str) {
        let peer = FrontendPeer {
            version: version.to_owned(),
            address: address.to_string(),
        };
        let _noted = self.peer.lock().map(|mut known| *known = Some(peer));
        self.enter(
            ProductState::Serving,
            &format!("{words} kyckr {version} at {address}"),
        );
    }

    pub fn answering(&self, before: bool, now: bool) {
        self.enter_when(
            [before, now] == [true, false],
            ProductState::Ready,
            Self::NOT_ANSWERING,
        );
        self.enter_when(
            [before, now] == [false, true],
            ProductState::Serving,
            Self::ANSWERING_AGAIN,
        );
    }

    pub fn stopping(&self) {
        let _previous = self
            .view
            .send_replace(FrontendView::now(ProductState::Stopping, None));
    }

    pub fn failed_at_start(&self, failure: &Failure) {
        let detail = Self::first_line(&failure.to_string());
        let _changed = self
            .view
            .send_if_modified(|view| Self::fail_while_starting(view, detail));
    }

    #[must_use]
    pub fn status(&self) -> ProductStatus {
        let view = self.view.borrow().clone();
        let peer = self.peer.lock().ok().and_then(|peer| peer.clone());
        ProductStatus {
            product: ProductName::Kwyckr,
            version: PRODUCT_VERSION.to_owned(),
            state: view.state,
            since_ms: u64::try_from(view.since.elapsed().as_millis()).unwrap_or(u64::MAX),
            address: self.url(),
            linked: Some(view.state == ProductState::Serving),
            peer_version: peer.as_ref().map(|known| known.version.clone()),
            peer_address: peer.map(|known| known.address),
        }
    }

    fn enter(&self, state: ProductState, detail: &str) {
        let _previous = self
            .view
            .send_replace(FrontendView::now(state, Some(detail.to_owned())));
    }

    fn enter_when(&self, change: bool, state: ProductState, detail: &str) {
        if change {
            self.enter(state, detail);
        }
    }

    fn fail_while_starting(view: &mut FrontendView, detail: String) -> bool {
        if view.state != ProductState::Starting {
            return false;
        }
        *view = FrontendView::now(ProductState::Failed, Some(detail));
        true
    }

    fn first_line(text: &str) -> String {
        text.lines().next().unwrap_or_default().to_owned()
    }
}
