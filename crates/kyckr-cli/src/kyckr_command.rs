use crate::handler_command::HandlerCommand;
use clap::Subcommand;
use dyckr_cli::CacheCommand;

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
}
