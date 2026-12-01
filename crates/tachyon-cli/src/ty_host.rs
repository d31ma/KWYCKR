use kwyckr_cli::CommandHost;
use std::path::Path;
use tachyon_core::Failure;
use tachyon_core::doctor::Toolchain;

pub(crate) struct TyHost;

impl TyHost {
    pub(crate) const HOST: CommandHost = CommandHost {
        name: "ty",
        project_check: Self::joined_check,
        toolchains: Self::joined_toolchains,
    };

    fn joined_check(project: &Path) -> Result<(), Failure> {
        tachyon_core::PreparedProject::discover(project, &tachyon_core::PageChecks)
            .map(|_prepared| ())
    }

    fn joined_toolchains(root: &Path) -> Result<Vec<Toolchain>, Failure> {
        tachyon_core::doctor::DoctorReport::check(root).map(|report| report.toolchains)
    }
}
