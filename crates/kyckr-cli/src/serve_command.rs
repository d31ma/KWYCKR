use crate::backend_access::BackendAccess;
use crate::backend_checks::BackendChecks;
use crate::backend_control::BackendControl;
use crate::life_lines::LifeLines;
use crate::serve_options::ServeOptions;
use dyckr_cli::ProjectRoot;
use dyckr_cli::control::{ControlLink, StopRequest};
use dyckr_cli::shutdown::{LongRunningCommand, ShutdownSignals};
use kyckr::{
    BackendBinding, BackendLife, BackendSecret, DevServer, Failure, PreparedProject, ServerHost,
    ServerKind,
};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tachyon_contracts::{PRODUCT_VERSION, ProductState};

pub struct ServeCommand;

impl ServeCommand {
    const FREE_PORT: u16 = 0;

    pub async fn execute(project: &Path, options: &ServeOptions) -> Result<(), Failure> {
        let signals = ShutdownSignals::install(LongRunningCommand::Serve);
        let life = Arc::new(BackendLife::new());
        let stop = StopRequest::new();
        let source = Arc::new(BackendControl::new(Arc::clone(&life)));
        let control = ControlLink::start(
            BackendControl::COMMAND,
            options.control.clone(),
            source,
            stop.sender(),
        )
        .await?;
        let root = ProjectRoot::resolve(project)?;
        let (access, secret) = BackendAccess::open(&root, options.key_file.as_deref())?;
        let server = Self::bind(&root, options, &secret, Arc::clone(&life)).await?;
        let address = server.address();
        access.publish(address, &secret)?;
        life.ready_at(address);
        Self::announce(address);
        let lines = LifeLines::watch(Arc::clone(&life));
        let outcome = server
            .run_until_with_grace(Self::stopped(signals, stop, Arc::clone(&life)))
            .await;
        let withdrawn = access.withdraw();
        control.finish().await;
        lines.abort();
        outcome.and(withdrawn)
    }

    async fn stopped(
        signals: ShutdownSignals,
        stop: StopRequest,
        life: Arc<BackendLife>,
    ) -> Option<Duration> {
        let grace = tokio::select! {
            () = signals.wait() => None,
            asked = stop.asked() => Some(asked),
        };
        life.enter(ProductState::Stopping);
        grace
    }

    async fn bind(
        root: &Path,
        options: &ServeOptions,
        secret: &BackendSecret,
        life: Arc<BackendLife>,
    ) -> Result<DevServer, Failure> {
        let project = PreparedProject::discover(root, &BackendChecks)?.into_project();
        let host = ServerHost::from(IpAddr::V4(Ipv4Addr::LOCALHOST));
        let port = options.port.unwrap_or(Self::FREE_PORT);
        let application = project.load_application_for_server(Some(host), Some(port))?;
        kyckr::cache::ensure_runtime()?;
        let binding = BackendBinding {
            kind: Self::kind(options.production),
            application,
            secret: secret.text().to_owned(),
            port,
            life,
        };
        DevServer::bind_backend_for(&project, binding).await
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
