use crate::child_backend::ChildBackend;
use crate::shutdown::{LongRunningCommand, ShutdownSignals};
use crate::start_server::StartServer;
use clap::Args;
use kwyckr_cli::{AddressArgs, DevOptions, ServeLoop, ServingPolicy};
use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;
use tachyon_core::Failure;

#[derive(Args, Debug)]
pub struct TyStartArgs {
    #[arg(help = "Tachyon project root", default_value = ".")]
    pub project: PathBuf,
    #[command(flatten)]
    pub address: AddressArgs,
    #[arg(help = "Project-relative existing output directory", long)]
    pub out_dir: Option<PathBuf>,
}
impl TyStartArgs {
    const LOOPBACK: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
    const DEFAULT_PORT: u16 = 8080;
    const POLICY: ServingPolicy = ServingPolicy {
        watch: false,
        build: false,
        self_restart: false,
        command: LongRunningCommand::Start,
    };

    pub async fn execute(&self) -> Result<(), Failure> {
        let (shutdown, announcement) = ShutdownSignals::install_unannounced(Self::POLICY.command);
        let request = self.address.request(&self.project);
        let (project, application) = ChildBackend::joined_application(&request)?;
        let output = DevOptions::default_output(self.out_dir.clone());
        let options = DevOptions {
            host: application.host().unwrap_or(Self::LOOPBACK),
            port: application.port().unwrap_or(Self::DEFAULT_PORT),
            allow_non_loopback: self.address.allow_non_loopback,
            output: &output,
            policy: Self::POLICY,
        }
        .server_options();
        tachyon_core::cache::ensure_runtime()?;
        let server = StartServer::bind(&project, &options, application).await?;
        announcement.announce();
        ServeLoop::run(server, Self::POLICY, shutdown.wait()).await
    }
}
