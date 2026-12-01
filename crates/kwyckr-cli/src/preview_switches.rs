use clap::Args;
use std::path::PathBuf;

#[derive(Args, Clone, Debug)]
pub struct PreviewSwitches {
    #[arg(
        help = "Project-relative output directory",
        long,
        default_value = "dist"
    )]
    pub out_dir: PathBuf,
    #[arg(
        help = "Preview existing static files only, without building",
        long = "static",
        conflicts_with = "control"
    )]
    pub static_only: bool,
    #[arg(
        help = "Rebuild the selected target when sources change",
        long,
        visible_alias = "bundle-watch"
    )]
    pub watch: bool,
    #[arg(
        help = "Keep running the old kwyckr after the kwyckr file on disk changes",
        long
    )]
    pub no_self_restart: bool,
}
