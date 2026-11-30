use std::time::Duration;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

pub struct StopRequest {
    sender: UnboundedSender<Duration>,
    receiver: UnboundedReceiver<Duration>,
}

impl StopRequest {
    #[must_use]
    pub fn new() -> Self {
        let (sender, receiver) = unbounded_channel();
        Self { sender, receiver }
    }

    #[must_use]
    pub fn sender(&self) -> UnboundedSender<Duration> {
        self.sender.clone()
    }

    pub async fn asked(mut self) -> Duration {
        let Some(grace) = self.receiver.recv().await else {
            return std::future::pending().await;
        };
        grace
    }
}

impl Default for StopRequest {
    fn default() -> Self {
        Self::new()
    }
}
