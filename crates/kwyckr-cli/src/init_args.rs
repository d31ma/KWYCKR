use crate::init_choices::InitChoices;
use clap::Args;
use std::path::PathBuf;

#[derive(Debug, Args)]
pub struct InitArgs {
    #[arg(help = "Missing or empty target directory", default_value = ".")]
    pub target: PathBuf,
    #[arg(
        help = "Human-readable application name",
        long,
        visible_alias = "app-name"
    )]
    pub name: Option<String>,
    #[command(flatten)]
    pub choices: InitChoices,
}
