use super::service_toolchains::ServiceToolchains;
use super::{TargetToolchains, Toolchain};
use crate::Failure;
use crate::template::ServiceRegistry;
use std::path::Path;

pub(crate) struct ClientToolchains {
    services: ServiceRegistry,
}

impl ClientToolchains {
    pub(crate) fn discover(root: &Path) -> Result<Self, Failure> {
        let services = ServiceRegistry::discover(root)?;
        Ok(Self { services })
    }

    pub(crate) fn services(&self, root: &Path) -> Result<Vec<Toolchain>, Failure> {
        let mut toolchains = ServiceToolchains::list(root, &self.services);
        toolchains.extend(crate::tac_python::RuntimeDoctor::for_project(root)?);
        Ok(toolchains)
    }

    pub(crate) fn targets(&self, root: &Path, release: bool) -> Vec<Toolchain> {
        let links_rust = ServiceToolchains::links_native_rust(&self.services);
        TargetToolchains::for_project(root, release, links_rust)
    }
}
