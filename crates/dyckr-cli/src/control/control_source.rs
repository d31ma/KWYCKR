use tachyon_contracts::{ProductEvent, ProductIdentity, ProductStatus};
use tokio::sync::watch;

pub trait ControlSource: Send + Sync + 'static {
    type View: Clone + Send + Sync + 'static;

    fn identity(&self) -> ProductIdentity;

    fn status(&self) -> ProductStatus;

    fn changes(&self) -> watch::Receiver<Self::View>;

    fn event(&self, view: &Self::View) -> ProductEvent;
}
