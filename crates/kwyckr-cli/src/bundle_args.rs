use crate::bundle_build_choice::BundleBuildChoice;
use crate::bundle_compatibility::BundleCompatibility;
use crate::bundle_packaging::BundlePackaging;
use crate::bundle_release_choice::BundleReleaseChoice;
use clap::Args;
use std::path::PathBuf;

#[derive(Debug, Args)]
pub struct BundleArgs {
    #[arg(help = "Tachyon project root", default_value = ".")]
    pub project: PathBuf,
    #[arg(
        help = "Project-relative output directory. Defaults to dist/web for web and dist for native targets",
        long
    )]
    pub out_dir: Option<PathBuf>,
    #[command(flatten)]
    pub build: BundleBuildChoice,
    #[command(flatten)]
    pub release: BundleReleaseChoice,
    #[command(flatten)]
    pub compatibility: BundleCompatibility,
    #[command(flatten)]
    pub packaging: BundlePackaging,
    #[arg(
        help = "Print what each client/manifest.json member does on each target, then stop. Without --target, prints every target",
        long
    )]
    pub explain_targets: bool,
    #[arg(
        help = "For a shell with tac.apps: build only the shell (its pages, the service worker, the web app manifest and the list of page apps). Each page app is built and deployed apart",
        long
    )]
    pub shell_only: bool,
}
