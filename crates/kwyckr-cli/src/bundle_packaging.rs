use clap::Args;

#[derive(Debug, Args)]
pub struct BundlePackaging {
    #[arg(
        help = "Compatibility switch; packaging is already enabled by default",
        long,
        hide = true
    )]
    pub package: bool,
    #[arg(
        help = "Stage native source and resources without invoking the platform packager",
        long,
        hide = true
    )]
    pub skip_package: bool,
    #[arg(
        help = "Deprecated render-mode switch; rendering is fixed by the target contract",
        long,
        hide = true
    )]
    pub render_mode: Option<String>,
}
