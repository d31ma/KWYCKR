use std::io::BufRead as _;
use std::time::Duration;
use tachyon_core::BackendReady;
use tokio::sync::oneshot;

pub(crate) struct StopInput {
    closed: oneshot::Sender<Option<Duration>>,
}

impl StopInput {
    pub(crate) const fn new(closed: oneshot::Sender<Option<Duration>>) -> Self {
        Self { closed }
    }

    pub(crate) fn watch(self) {
        std::thread::spawn(move || {
            let grace = Self::grace_until_closed();
            let _sent = self.closed.send(grace);
        });
    }

    fn grace_until_closed() -> Option<Duration> {
        let stdin = std::io::stdin();
        let mut grace = None;
        for line in stdin.lock().lines().map_while(Result::ok) {
            grace = BackendReady::stop_grace(&line).or(grace);
        }
        grace
    }
}
