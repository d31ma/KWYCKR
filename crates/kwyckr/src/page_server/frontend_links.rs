use super::backend_absence::BackendAbsence;
use super::backend_link::BackendLink;
use super::rebuild_discovery::RebuildDiscovery;
use std::sync::Arc;

#[derive(Clone)]
pub struct FrontendLinks {
    pub backend: Option<BackendLink>,
    pub discovery: Arc<dyn RebuildDiscovery>,
    pub absence: BackendAbsence,
}

impl std::fmt::Debug for FrontendLinks {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("FrontendLinks")
            .field("backend", &self.backend)
            .field("absence", &self.absence)
            .finish_non_exhaustive()
    }
}
