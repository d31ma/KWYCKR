use clap::Args;
use std::net::SocketAddr;

#[derive(Args, Clone, Debug)]
pub struct ControlArgs {
    #[arg(
        help = "Loopback address of the launcher's control socket; the token is the first line of standard input",
        long,
        value_name = "ADDRESS"
    )]
    pub control: Option<SocketAddr>,
}
