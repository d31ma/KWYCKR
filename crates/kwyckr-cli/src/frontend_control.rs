use crate::frontend_life::FrontendLife;
use crate::frontend_view::FrontendView;
use dyckr_cli::control::ControlSource;
use std::sync::Arc;
use tachyon_contracts::{
    LauncherLine, PRODUCT_VERSION, ProductEvent, ProductIdentity, ProductName, ProductStatus,
};
use tokio::sync::watch;

pub struct FrontendControl {
    life: Arc<FrontendLife>,
}

impl FrontendControl {
    #[must_use]
    pub const fn new(life: Arc<FrontendLife>) -> Self {
        Self { life }
    }
}

impl ControlSource for FrontendControl {
    type View = FrontendView;

    fn identity(&self) -> ProductIdentity {
        ProductIdentity {
            name: ProductName::Kwyckr,
            version: PRODUCT_VERSION.to_owned(),
            commit: None,
        }
    }

    fn status(&self) -> ProductStatus {
        self.life.status()
    }

    fn changes(&self) -> watch::Receiver<FrontendView> {
        self.life.subscribe()
    }

    fn event(&self, view: &FrontendView) -> ProductEvent {
        ProductEvent {
            protocol_version: LauncherLine::PROTOCOL_VERSION,
            state: view.state,
            address: self.life.url(),
            detail: view.detail.clone(),
        }
    }
}
