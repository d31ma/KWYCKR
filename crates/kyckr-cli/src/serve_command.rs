use crate::backend_access::BackendAccess;
use crate::backend_checks::BackendChecks;
use crate::project_root::ProjectRoot;
use dyckr_cli::shutdown::{LongRunningCommand, ShutdownSignals};
use kyckr::{BackendSecret, DevServer, Failure, PreparedProject, ServerHost, ServerKind};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::Path;
use tachyon_contracts::PRODUCT_VERSION;

pub struct ServeCommand;

impl ServeCommand {
    const FREE_PORT: u16 = 0;

    pub async fn execute(
        project: &Path,
        production: bool,
        port: Option<u16>,
        key_file: Option<&Path>,
    ) -> Result<(), Failure> {
        let shutdown = ShutdownSignals::install(LongRunningCommand::Serve);
        let root = ProjectRoot::resolve(project)?;
        let (access, secret) = BackendAccess::open(&root, key_file)?;
        let server = Self::bind(&root, production, port, &secret).await?;
        let address = server.address();
        access.publish(address, &secret)?;
        Self::announce(address);
        let outcome = server
            .run_until_with_grace(async move {
                shutdown.wait().await;
                None
            })
            .await;
        let withdrawn = access.withdraw();
        outcome.and(withdrawn)
    }

    async fn bind(
        root: &Path,
        production: bool,
        port: Option<u16>,
        secret: &BackendSecret,
    ) -> Result<DevServer, Failure> {
        let project = PreparedProject::discover(root, &BackendChecks)?.into_project();
        let host = ServerHost::from(IpAddr::V4(Ipv4Addr::LOCALHOST));
        let port = port.unwrap_or(Self::FREE_PORT);
        let application = project.load_application_for_server(Some(host), Some(port))?;
        kyckr::cache::ensure_runtime()?;
        DevServer::bind_backend(
            &project,
            Self::kind(production),
            application,
            secret.text().to_owned(),
        )
        .await
    }

    fn kind(production: bool) -> ServerKind {
        if production {
            return ServerKind::Production;
        }
        ServerKind::Development
    }

    fn announce(address: SocketAddr) {
        eprintln!("yckr: kyckr {PRODUCT_VERSION} ready at {address}, waiting for a frontend");
    }
}
