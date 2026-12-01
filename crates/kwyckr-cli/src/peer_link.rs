use kwyckr::BackendSecret;
use std::net::SocketAddr;

pub struct PeerLink {
    pub address: SocketAddr,
    pub secret: BackendSecret,
}

impl PeerLink {
    #[must_use]
    pub fn same_as(&self, other: &Self) -> bool {
        let header = other.secret.header_value();
        [
            self.address == other.address,
            self.secret.matches(Some(&header)),
        ] == [true, true]
    }
}
