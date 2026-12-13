use crate::build_target::BuildTarget;
use clap::Args;
use std::path::PathBuf;

#[derive(Debug, Args)]
pub struct BuildArgs {
    #[arg(help = "Tachyon project root", default_value = ".")]
    pub project: PathBuf,
    #[arg(
        help = "Project-relative output directory",
        long,
        default_value = "dist"
    )]
    pub out_dir: PathBuf,
    #[arg(help = "Disable verified incremental route reuse", long)]
    pub no_incremental: bool,
    #[arg(
        help = "How many service languages build at the same time (default: CPU cores / 3, from 1 to 4)",
        long
    )]
    pub jobs: Option<std::num::NonZeroUsize>,
    #[arg(help = "Packaging target; native targets host the client-rendered bundle", long, value_enum, default_value_t = BuildTarget::Web)]
    pub target: BuildTarget,
}
