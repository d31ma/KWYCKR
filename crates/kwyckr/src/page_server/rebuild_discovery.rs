use crate::{Failure, Project};
use std::path::Path;

pub trait RebuildDiscovery: Send + Sync {
    fn discover(&self, root: &Path) -> Result<Project, Failure>;
}
