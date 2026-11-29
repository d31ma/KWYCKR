use super::idle_sender::IdleSender;
use axum::body::Body;
use hyper::client::conn::http1::SendRequest;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

pub(crate) struct BackendPool {
    state: Mutex<(bool, Vec<IdleSender>)>,
}

impl BackendPool {
    pub(crate) const CAP: usize = 32;
    pub(crate) const IDLE_TIMEOUT: Duration = Duration::from_secs(20);
    const READY_WAIT: Duration = Duration::from_secs(1);

    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new((true, Vec::new())),
        })
    }

    pub(crate) fn checkout(&self) -> Option<SendRequest<Body>> {
        let mut state = self.lock();
        std::iter::from_fn(|| state.1.pop())
            .find(|candidate| candidate.usable(Self::IDLE_TIMEOUT))
            .map(IdleSender::into_sender)
    }

    pub(crate) fn give_back(self: &Arc<Self>, sender: SendRequest<Body>) {
        let pool = Arc::clone(self);
        tokio::spawn(async move { pool.keep_when_ready(sender).await });
    }

    pub(crate) fn close(&self) {
        let mut state = self.lock();
        state.0 = false;
        state.1.clear();
    }

    #[cfg(test)]
    pub(crate) fn idle_count(&self) -> usize {
        self.lock().1.len()
    }

    async fn keep_when_ready(&self, mut sender: SendRequest<Body>) {
        let ready = tokio::time::timeout(Self::READY_WAIT, sender.ready()).await;
        if matches!(ready, Ok(Ok(()))) {
            self.keep(sender);
        }
    }

    fn keep(&self, sender: SendRequest<Body>) {
        let mut state = self.lock();
        let room = state.1.len() < Self::CAP;
        if [state.0, room] == [true, true] {
            state.1.push(IdleSender::new(sender));
        }
    }

    fn lock(&self) -> MutexGuard<'_, (bool, Vec<IdleSender>)> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
