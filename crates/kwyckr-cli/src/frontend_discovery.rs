use kwyckr::{Failure, Project, ProjectDiscovery, RebuildDiscovery};
use std::path::Path;

#[derive(Clone, Copy, Debug, Default)]
pub struct FrontendDiscovery;

impl RebuildDiscovery for FrontendDiscovery {
    fn discover(&self, root: &Path) -> Result<Project, Failure> {
        ProjectDiscovery::discover(root)
    }
}
