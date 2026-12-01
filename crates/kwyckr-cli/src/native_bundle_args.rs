use crate::architecture_choice::ArchitectureChoice;
use crate::build_target::BuildTarget;
use clap::Args;
use std::path::PathBuf;

#[derive(Debug, Args)]
pub struct NativeBundleArgs {
    #[arg(help = "Tachyon project root", default_value = ".")]
    pub project: PathBuf,
    #[arg(help = "Project-relative output directory", long)]
    pub out_dir: Option<PathBuf>,
    #[arg(help = "Disable verified incremental route reuse", long)]
    pub no_incremental: bool,
    #[arg(help = "Native packaging target", long, visible_alias = "targets", value_enum, value_delimiter = ',', num_args = 1..)]
    pub target: Vec<BuildTarget>,
    #[arg(
        help = "Native app architecture: x64 or arm64 for Windows, macOS and Android, or universal for macOS and Android. Defaults to the build machine's architecture, and to universal (arm64-v8a and x86_64) for Android",
        long,
        value_enum
    )]
    pub arch: Option<ArchitectureChoice>,
    #[arg(
        help = "Deprecated render-mode switch; rendering is fixed by the target contract",
        long,
        hide = true
    )]
    pub render_mode: Option<String>,
}
