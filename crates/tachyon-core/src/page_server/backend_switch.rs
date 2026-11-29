use super::BackendLink;
use super::backend_target::BackendTarget;
use crate::backend_secret::BackendSecret;
use std::sync::{Arc, PoisonError, RwLock};

#[derive(Clone, Debug)]
pub struct BackendSwitch {
    current: Arc<RwLock<Option<Arc<BackendTarget>>>>,
}

impl BackendSwitch {
    pub(crate) fn pointing_to(target: BackendTarget) -> Self {
        Self {
            current: Arc::new(RwLock::new(Some(Arc::new(target)))),
        }
    }

    pub fn point_to(&self, link: BackendLink) {
        let target = BackendTarget::new(link.port, BackendSecret::from_text(link.secret));
        self.set(Some(Arc::new(target)));
    }

    pub fn go_down(&self) {
        self.set(None);
    }

    #[must_use]
    pub fn port(&self) -> Option<u16> {
        self.current().map(|target| target.address.port())
    }

    pub(crate) fn current(&self) -> Option<Arc<BackendTarget>> {
        self.current
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn set(&self, target: Option<Arc<BackendTarget>>) {
        *self.current.write().unwrap_or_else(PoisonError::into_inner) = target;
    }
}
