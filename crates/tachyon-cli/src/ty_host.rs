use kwyckr_cli::CommandHost;
use std::path::Path;
use tachyon_core::Failure;

pub(crate) struct TyHost;

impl TyHost {
    pub(crate) const HOST: CommandHost = CommandHost {
        name: "ty",
        project_check: Self::joined_check,
    };

    fn joined_check(project: &Path) -> Result<(), Failure> {
        tachyon_core::PreparedProject::discover(project, &tachyon_core::PageChecks)
            .map(|_prepared| ())
    }
}
