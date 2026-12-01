use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Debug, Default)]
pub struct StartStop {
    requested: Arc<AtomicBool>,
}

impl StartStop {
    pub fn set(&self) {
        self.requested.store(true, Ordering::SeqCst);
    }

    #[must_use]
    pub fn is_set(&self) -> bool {
        self.requested.load(Ordering::SeqCst)
    }
}
