use crate::handler_command::HandlerCommand;
use clap::Subcommand;
use dyckr_cli::CacheCommand;
use std::path::PathBuf;

#[derive(Debug, Subcommand)]
pub enum KyckrCommand {
    #[command(about = "Invoke and inspect supervised Yon handlers")]
    Handler {
        #[command(subcommand)]
        command: Box<HandlerCommand>,
    },
    #[command(about = "Inspect or clear the installation cache")]
    Cache {
        #[command(subcommand)]
        command: Option<CacheCommand>,
    },
    #[command(
        about = "Run the server `Test` units under server/tests. It does not write composed types, a Tac artifact"
    )]
    Test {
        #[arg(help = "Project root holding server/tests", default_value = ".")]
        project: PathBuf,
        #[arg(
            help = "Fail when a public method of an annotated class no case names",
            long
        )]
        coverage: bool,
    },
}
