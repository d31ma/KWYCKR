use clap::Args;
use dyckr_cli::control::ControlTransport;

#[derive(Args, Clone, Debug)]
pub struct ControlArgs {
    #[arg(
        help = "Link to the launcher over standard input and standard output; the only value is stdio",
        long,
        value_name = "LINK"
    )]
    pub control: Option<ControlTransport>,
}
