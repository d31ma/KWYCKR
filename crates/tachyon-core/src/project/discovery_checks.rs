use crate::Failure;
use crate::handler::DeclaredHandler;
use cap_std::fs::Dir;
use std::path::Path;
use std::sync::Arc;
use tachyon_diagnostics::Diagnostic;

pub trait DiscoveryChecks {
    fn check_handler(&self, handler: &Arc<DeclaredHandler>, project: &Dir) -> Result<(), Failure> {
        let _ = (handler, project);
        Ok(())
    }

    fn check_views(&self, project: &Dir, views: &mut dyn Iterator<Item = (&Path, &[u8])>) -> Vec<Diagnostic> {
        let _ = (project, views);
        Vec::new()
    }
}
