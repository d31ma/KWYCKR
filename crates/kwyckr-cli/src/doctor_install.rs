use clap::Args;

#[derive(Debug, Args)]
pub struct DoctorInstall {
    #[arg(
        help = "Offer to install each missing tool that yckr --kw can install, then report",
        long,
        conflicts_with = "json"
    )]
    pub install: bool,
    #[arg(
        help = "With --install, install every missing tool without asking",
        long,
        requires = "install"
    )]
    pub yes: bool,
}
