use super::BackendLink;
use super::backend_target::BackendTarget;
use crate::backend_secret::BackendSecret;
use std::net::SocketAddr;
use std::sync::{Arc, PoisonError, RwLock};

#[derive(Clone, Debug)]
pub struct BackendSwitch {
    current: Arc<RwLock<Option<Arc<BackendTarget>>>>,
}

impl BackendSwitch {
    pub(crate) fn starting_with(target: Option<BackendTarget>) -> Self {
        Self {
            current: Arc::new(RwLock::new(target.map(Arc::new))),
        }
    }

    pub fn point_to(&self, link: BackendLink) {
        let target = BackendTarget::new(link.port, BackendSecret::from_text(link.secret));
        self.set(Some(Arc::new(target)));
    }

    pub fn point_to_address(&self, address: SocketAddr, secret: String) {
        let target = BackendTarget::at(address, BackendSecret::from_text(secret));
        self.set(Some(Arc::new(target)));
    }

    pub fn go_down(&self) {
        self.set(None);
    }

    #[must_use]
    pub fn port(&self) -> Option<u16> {
        self.current().map(|target| target.address.port())
    }

    #[must_use]
    pub fn address(&self) -> Option<SocketAddr> {
        self.current().map(|target| target.address)
    }

    pub(crate) fn current(&self) -> Option<Arc<BackendTarget>> {
        self.current
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub(crate) fn close_pool(&self) {
        Self::close_pool_of(self.current());
    }

    fn set(&self, target: Option<Arc<BackendTarget>>) {
        let replaced = std::mem::replace(
            &mut *self.current.write().unwrap_or_else(PoisonError::into_inner),
            target,
        );
        Self::close_pool_of(replaced);
    }

    fn close_pool_of(target: Option<Arc<BackendTarget>>) {
        if let Some(target) = target {
            target.pool.close();
        }
    }
}
