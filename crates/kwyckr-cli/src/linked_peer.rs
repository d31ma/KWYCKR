use dyckr_serve::backend_status::BackendStatus;
use kwyckr::BackendSecret;
use std::net::SocketAddr;

pub struct LinkedPeer {
    pub address: SocketAddr,
    pub secret: BackendSecret,
    pub status: BackendStatus,
}
