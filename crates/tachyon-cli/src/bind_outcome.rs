use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Debug, Default)]
pub(crate) struct BindOutcome {
    state: Arc<AtomicU8>,
}

impl BindOutcome {
    const BINDING: u8 = 0;
    const SERVING: u8 = 1;
    const STOPPING: u8 = 2;
    const FAILED: u8 = 3;

    pub(crate) fn claim_serving(&self) -> bool {
        self.claim(Self::SERVING)
    }

    pub(crate) fn claim_stopping(&self) -> bool {
        self.claim(Self::STOPPING)
    }

    pub(crate) fn claim_failed(&self) -> bool {
        self.claim(Self::FAILED)
    }

    fn claim(&self, state: u8) -> bool {
        self.state
            .compare_exchange(Self::BINDING, state, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::BindOutcome;

    #[test]
    fn the_ready_claim_shuts_out_the_stop_claim() {
        let outcome = BindOutcome::default();
        assert!(outcome.claim_serving());
        assert!(!outcome.claim_stopping());
        assert!(!outcome.claim_failed());
    }

    #[test]
    fn the_stop_claim_shuts_out_the_ready_claim() {
        let outcome = BindOutcome::default();
        assert!(outcome.claim_stopping());
        assert!(!outcome.claim_serving());
        assert!(!outcome.claim_failed());
    }

    #[test]
    fn the_failed_claim_shuts_out_the_stop_claim() {
        let outcome = BindOutcome::default();
        assert!(outcome.claim_failed());
        assert!(!outcome.claim_stopping());
        assert!(!outcome.claim_serving());
    }

    #[test]
    fn exactly_one_claim_wins_when_ready_and_stop_race() {
        let mut winners = Vec::new();
        for _round in 0..1000 {
            let outcome = BindOutcome::default();
            let stopping = outcome.clone();
            let stop = std::thread::spawn(move || stopping.claim_stopping());
            let serving = outcome.claim_serving();
            let stopped = stop.join().unwrap_or(false);
            winners.push(u8::from(serving) + u8::from(stopped));
        }
        assert!(winners.iter().all(|count| *count == 1), "{winners:?}");
    }
}
