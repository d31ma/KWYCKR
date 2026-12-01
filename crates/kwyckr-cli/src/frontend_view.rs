use std::time::Instant;
use tachyon_contracts::ProductState;

#[derive(Clone, Debug)]
pub struct FrontendView {
    pub state: ProductState,
    pub since: Instant,
    pub detail: Option<String>,
}

impl FrontendView {
    #[must_use]
    pub fn now(state: ProductState, detail: Option<String>) -> Self {
        Self {
            state,
            since: Instant::now(),
            detail,
        }
    }
}
