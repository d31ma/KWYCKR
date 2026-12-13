use kwyckr::{ClientToolchains, Failure, ProjectDiscovery};
use std::path::Path;
use yckr_cli::{CommandWords, ToolchainReport};
use yckr_source::toolchain::Toolchain;

#[derive(Clone, Copy)]
pub struct CommandHost {
    pub name: &'static str,
    pub project_check: fn(&Path) -> Result<(), Failure>,
    pub toolchains: fn(&Path) -> Result<Vec<Toolchain>, Failure>,
}

impl CommandHost {
    pub const KWYCKR: Self = Self {
        name: CommandWords::YCKR.frontend,
        project_check: Self::frontend_check,
        toolchains: Self::client_toolchains,
    };

    pub fn client_toolchains_for(root: &Path, release: bool) -> Result<Vec<Toolchain>, Failure> {
        let root = &ToolchainReport::existing_project(root, CommandWords::YCKR.frontend)?;
        let client = ClientToolchains::discover(root)?;
        let mut toolchains = client.services(root)?;
        toolchains.extend(client.targets(root, release));
        Ok(toolchains)
    }

    fn frontend_check(project: &Path) -> Result<(), Failure> {
        ProjectDiscovery::discover(project).map(|_project| ())
    }

    fn client_toolchains(root: &Path) -> Result<Vec<Toolchain>, Failure> {
        Self::client_toolchains_for(root, false)
    }
}
