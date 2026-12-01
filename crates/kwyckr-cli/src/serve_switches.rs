use clap::Args;
use std::path::PathBuf;

#[derive(Args, Clone, Debug)]
pub struct ServeSwitches {
    #[arg(help = "Project-relative output directory", long)]
    pub out_dir: Option<PathBuf>,
    #[arg(help = "Do not rebuild when sources change", long)]
    pub no_watch: bool,
    #[arg(
        help = "Keep running the old kwyckr after the kwyckr file on disk changes",
        long
    )]
    pub no_self_restart: bool,
    #[arg(long, hide = true)]
    pub check_project: bool,
}
