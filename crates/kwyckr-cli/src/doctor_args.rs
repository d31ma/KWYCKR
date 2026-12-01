use crate::doctor_install::DoctorInstall;
use clap::Args;
use std::path::PathBuf;

#[derive(Debug, Args)]
pub struct DoctorArgs {
    #[arg(help = "Tachyon project root", default_value = ".")]
    pub project: PathBuf,
    #[arg(
        help = "Emit the machine-readable report instead of the human summary",
        long
    )]
    pub json: bool,
    #[command(flatten)]
    pub install: DoctorInstall,
    #[arg(
        help = "Also need the tools that build and sign a release of each declared native target that this machine can build",
        long
    )]
    pub release: bool,
}
