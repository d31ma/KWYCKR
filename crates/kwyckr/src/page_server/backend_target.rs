use super::backend_pool::BackendPool;
use crate::backend_secret::BackendSecret;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

pub(crate) struct BackendTarget {
    pub(crate) address: SocketAddr,
    pub(crate) secret: BackendSecret,
    pub(crate) pool: Arc<BackendPool>,
}

impl BackendTarget {
    pub(crate) fn new(port: u16, secret: BackendSecret) -> Self {
        Self::at(SocketAddr::from((Ipv4Addr::LOCALHOST, port)), secret)
    }

    pub(crate) fn at(address: SocketAddr, secret: BackendSecret) -> Self {
        Self {
            address,
            secret,
            pool: BackendPool::new(),
        }
    }
}

impl std::fmt::Debug for BackendTarget {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BackendTarget")
            .field("address", &self.address)
            .finish_non_exhaustive()
    }
}
