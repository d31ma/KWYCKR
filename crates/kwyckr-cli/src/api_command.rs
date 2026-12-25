use clap::Subcommand;
use kwyckr::{ApiBaselineCheck, Failure};
use std::path::{Path, PathBuf};

#[derive(Debug, Subcommand)]
pub enum ApiCommand {
    #[command(
        about = "Save the current API as the baseline in server/api-baseline.json",
        long_about = "Save the current API as the baseline in server/api-baseline.json.\n\nRun it after a release and commit the file. Every later build compares its API with this baseline and fails when a route, method, field or model is removed, a type is narrowed, a new required field appears or a status changes, unless the major number of tac.application.version is higher than the baseline's (ADR 0074)."
    )]
    Freeze {
        #[arg(help = "Project root", default_value = ".")]
        project: PathBuf,
    },
}

impl ApiCommand {
    #[must_use]
    pub fn project(&self) -> &Path {
        let Self::Freeze { project } = self;
        project
    }

    pub fn execute(&self) -> Result<(), Failure> {
        let Self::Freeze { project } = self;
        let path = ApiBaselineCheck::freeze(project)?;
        println!("Wrote the API baseline {}", path.display());
        Ok(())
    }
}
