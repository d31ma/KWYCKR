use crate::status_watch::StatusWatch;
use kwyckr::BackendSecret;
use std::net::SocketAddr;
use tokio::task::JoinHandle;

pub struct StatusPoll {
    task: JoinHandle<()>,
}

impl StatusPoll {
    #[must_use]
    pub fn start(address: SocketAddr, secret: BackendSecret) -> Self {
        let watch = StatusWatch {
            address,
            secret,
            answering: true,
        };
        Self {
            task: tokio::spawn(watch.run()),
        }
    }
}

impl Drop for StatusPoll {
    fn drop(&mut self) {
        self.task.abort();
    }
}
