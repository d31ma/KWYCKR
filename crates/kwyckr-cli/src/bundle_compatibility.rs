use clap::Args;

#[derive(Debug, Args)]
pub struct BundleCompatibility {
    #[arg(
        help = "Compatibility switch; native hosts are always generated now",
        long,
        hide = true
    )]
    pub skip_native_host: bool,
    #[arg(
        help = "Start a watcher without performing its initial build",
        long,
        hide = true
    )]
    pub skip_initial_build: bool,
    #[arg(
        help = "Compatibility switch; strict-CSP safety is always enforced",
        long,
        hide = true
    )]
    pub csp_check: bool,
}
