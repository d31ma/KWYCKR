use crate::{Failure, PageChecks, PreparedProject, Project, RebuildDiscovery};
use std::path::Path;

#[derive(Clone, Copy, Debug, Default)]
pub struct PreparedDiscovery;

impl RebuildDiscovery for PreparedDiscovery {
    fn discover(&self, root: &Path) -> Result<Project, Failure> {
        PreparedProject::discover(root, &PageChecks).map(PreparedProject::into_project)
    }
}
