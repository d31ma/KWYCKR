use crate::command_host::CommandHost;
use crate::initial_build::InitialBuild;
use crate::package_plan::PackagePlan;

#[derive(Clone, Copy)]
pub struct BundleExecution {
    pub host: CommandHost,
    pub no_incremental: bool,
    pub jobs: Option<usize>,
    pub watch: bool,
    pub initial_build: InitialBuild,
    pub plan: PackagePlan,
}
