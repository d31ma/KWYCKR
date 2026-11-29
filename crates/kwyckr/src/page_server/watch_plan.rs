use super::rebuild_discovery::RebuildDiscovery;
use crate::tool_restart::ToolRestart;
use std::sync::Arc;

pub(crate) struct WatchPlan {
    pub(crate) rebuild_first: bool,
    pub(crate) tool_restart: Option<ToolRestart>,
    pub(crate) discovery: Arc<dyn RebuildDiscovery>,
}
