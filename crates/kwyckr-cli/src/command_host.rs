use kwyckr::{Failure, ProjectDiscovery};
use std::path::Path;

#[derive(Clone, Copy)]
pub struct CommandHost {
    pub name: &'static str,
    pub project_check: fn(&Path) -> Result<(), Failure>,
}

impl CommandHost {
    pub const KWYCKR: Self = Self {
        name: "kwyckr",
        project_check: Self::frontend_check,
    };

    fn frontend_check(project: &Path) -> Result<(), Failure> {
        ProjectDiscovery::discover(project).map(|_project| ())
    }
}
