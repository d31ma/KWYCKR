use std::future::Future;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use tachyon_core::{
    ApplicationConfig, BackendLink, BackendSecret, BuildResult, DevServer, DevServerOptions,
    Failure, FrontendLinks, FrontendServer, PreparedDiscovery, Project, ServerKind,
};
use tokio::sync::oneshot;

pub(crate) struct StartServer {
    frontend: FrontendServer,
    backend: DevServer,
}

impl StartServer {
    const FAILURE_CODE: u16 = 1302;

    pub(crate) async fn bind(
        project: &Project,
        options: &DevServerOptions,
        application: ApplicationConfig,
    ) -> Result<Self, Failure> {
        FrontendServer::check_exposure(options)?;
        let secret = String::from(BackendSecret::fresh()?.text());
        let backend = DevServer::bind_backend(
            project,
            ServerKind::Production,
            application.clone(),
            secret.clone(),
        )
        .await?;
        let link = BackendLink {
            port: backend.address().port(),
            secret,
        };
        let links = FrontendLinks {
            backend: link,
            discovery: Arc::new(PreparedDiscovery),
        };
        let frontend = FrontendServer::bind(project, options, &application, links).await?;
        Ok(Self { frontend, backend })
    }

    pub(crate) fn url(&self) -> String {
        self.frontend.url()
    }

    pub(crate) const fn build(&self) -> Option<&BuildResult> {
        self.frontend.build()
    }

    pub(crate) async fn run_until<F>(self, shutdown: F) -> Result<(), Failure>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let (stop, stopped) = oneshot::channel::<Duration>();
        let backend = tokio::spawn(
            self.backend
                .run_until_with_grace(async move { stopped.await.ok() }),
        );
        let signalled = Arc::new(OnceLock::new());
        let noted = Arc::clone(&signalled);
        let signal = async move {
            shutdown.await;
            let _first = noted.set(Instant::now());
        };
        let served = self.frontend.run_until(signal).await;
        let _sent = stop.send(Self::remaining_grace(signalled.get().copied()));
        let backend_served = backend.await.map_err(|error| Self::backend_failure(&error));
        served.and(backend_served.and_then(|result| result))
    }

    fn remaining_grace(signalled: Option<Instant>) -> Duration {
        let grace = FrontendServer::drain_grace();
        signalled.map_or(grace, |at| grace.saturating_sub(at.elapsed()))
    }

    fn backend_failure(error: &tokio::task::JoinError) -> Failure {
        crate::cli_failure(
            Self::FAILURE_CODE,
            format!("The in-process backend server stopped: {error}."),
            "Start ty again.",
        )
    }
}
