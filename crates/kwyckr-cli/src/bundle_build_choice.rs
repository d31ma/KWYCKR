use crate::build_target::BuildTarget;
use clap::Args;

#[derive(Debug, Args)]
pub struct BundleBuildChoice {
    #[arg(help = "Disable verified incremental route reuse", long)]
    pub no_incremental: bool,
    #[arg(
        help = "Rebuild when project sources change",
        long,
        visible_alias = "bundle-watch"
    )]
    pub watch: bool,
    #[arg(help = "Packaging target; native targets host the client-rendered bundle", long, visible_alias = "targets", value_enum, value_delimiter = ',', num_args = 1..)]
    pub target: Vec<BuildTarget>,
    #[arg(
        help = "Stage one native host without invoking the platform packager",
        long
    )]
    pub native: bool,
}
