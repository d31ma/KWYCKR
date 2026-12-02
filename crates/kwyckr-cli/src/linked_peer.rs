use kwyckr::BackendSecret;
use std::net::SocketAddr;
use yckr_serve::backend_status::BackendStatus;

pub struct LinkedPeer {
    pub address: SocketAddr,
    pub secret: BackendSecret,
    pub status: BackendStatus,
}
