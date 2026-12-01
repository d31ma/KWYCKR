use clap::Args;
use std::path::PathBuf;

#[derive(Args, Debug)]
pub struct TyPreviewSwitches {
    #[arg(
        help = "Project-relative output directory",
        long,
        default_value = "dist"
    )]
    pub out_dir: PathBuf,
    #[arg(
        help = "Preview existing static files only, without building or running Yon",
        long = "static"
    )]
    pub static_only: bool,
    #[arg(
        help = "Rebuild the selected target when sources change",
        long,
        visible_alias = "bundle-watch"
    )]
    pub watch: bool,
    #[arg(
        help = "Keep running the old ty after the ty file on disk changes",
        long
    )]
    pub no_self_restart: bool,
}
