use crate::handler::PreparedProject;
use crate::page_server::RebuildDiscovery;
use crate::{Failure, PageChecks, Project};
use std::path::Path;

#[derive(Clone, Copy, Debug, Default)]
pub struct PreparedDiscovery;

impl RebuildDiscovery for PreparedDiscovery {
    fn discover(&self, root: &Path) -> Result<Project, Failure> {
        PreparedProject::discover(root, &PageChecks).map(PreparedProject::into_project)
    }
}
