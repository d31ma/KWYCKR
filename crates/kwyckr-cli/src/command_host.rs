use kwyckr::{ClientToolchains, Failure, Project, ProjectDiscovery};
use std::path::Path;
use yckr_cli::{CommandWords, ToolchainReport};
use yckr_source::toolchain::Toolchain;

#[derive(Clone, Copy)]
pub struct CommandHost {
    pub name: &'static str,
    pub discovery: fn(&Path) -> Result<Project, Failure>,
    pub toolchains: fn(&Path) -> Result<Vec<Toolchain>, Failure>,
}

impl CommandHost {
    pub const KWYCKR: Self = Self {
        name: CommandWords::YCKR.frontend,
        discovery: Self::discover,
        toolchains: Self::client_toolchains,
    };

    pub fn client_toolchains_for(root: &Path, release: bool) -> Result<Vec<Toolchain>, Failure> {
        let root = &ToolchainReport::existing_project(root, CommandWords::YCKR.frontend)?;
        let client = ClientToolchains::discover(root)?;
        let mut toolchains = client.services(root)?;
        toolchains.extend(client.targets(root, release));
        Ok(toolchains)
    }

    fn discover(project: &Path) -> Result<Project, Failure> {
        ProjectDiscovery::discover(project)
    }

    fn client_toolchains(root: &Path) -> Result<Vec<Toolchain>, Failure> {
        Self::client_toolchains_for(root, false)
    }
}
