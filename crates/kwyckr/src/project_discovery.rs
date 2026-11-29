use crate::{Failure, Project};
use cap_std::fs::Dir;
use dyckr_source::handler_declaration::DeclaredHandler;
use dyckr_source::project::DiscoveryChecks;
use std::path::Path;
use std::sync::Arc;
use tachyon_diagnostics::Diagnostic;

#[derive(Clone, Copy, Debug, Default)]
pub struct ProjectDiscovery;

impl ProjectDiscovery {
    pub fn discover(root: impl AsRef<Path>) -> Result<Project, Failure> {
        dyckr_source::project::ProjectDiscovery::discover_checked(root, &PageChecks)
    }

    pub fn discover_checked(
        root: impl AsRef<Path>,
        checks: &dyn DiscoveryChecks,
    ) -> Result<Project, Failure> {
        dyckr_source::project::ProjectDiscovery::discover_checked(root, checks)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PageChecks;

impl DiscoveryChecks for PageChecks {
    fn check_handler(
        &self,
        _handler: &Arc<DeclaredHandler>,
        _project: &Dir,
    ) -> Result<(), Failure> {
        Ok(())
    }

    fn check_views<'a>(
        &self,
        project: &Dir,
        views: &mut dyn Iterator<Item = (&'a Path, &'a [u8])>,
    ) -> Vec<Diagnostic> {
        let switch = crate::template::AccessibilityCheck::switch(project);
        crate::template::AccessibilityCheck::diagnostics(views, switch)
    }
}
