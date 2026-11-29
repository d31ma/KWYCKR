use axum::body::Body;
use hyper::client::conn::http1::SendRequest;
use std::time::{Duration, Instant};

pub(crate) struct IdleSender {
    sender: SendRequest<Body>,
    since: Instant,
}

impl IdleSender {
    pub(crate) fn new(sender: SendRequest<Body>) -> Self {
        Self {
            sender,
            since: Instant::now(),
        }
    }

    pub(crate) fn usable(&self, idle_timeout: Duration) -> bool {
        let recent = self.since.elapsed() <= idle_timeout;
        let open = !self.sender.is_closed();
        [recent, open, self.sender.is_ready()] == [true, true, true]
    }

    pub(crate) fn into_sender(self) -> SendRequest<Body> {
        self.sender
    }
}
