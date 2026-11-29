use std::future::Future;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;
use tachyon_core::{
    BackendLink, BuildResult, DevServer, DevServerOptions, Failure, FrontendLinks, FrontendServer,
    PreparedDiscovery, ProjectDiscovery,
};

pub struct SplitDev {
    frontend: FrontendServer,
    backend: DevServer,
}

impl SplitDev {
    const SECRET: &'static str = "split-dev-test-secret";

    pub async fn bind(root: &Path, options: &DevServerOptions) -> Result<Self, Failure> {
        let project = ProjectDiscovery::discover(root)?;
        let application =
            project.load_application_for_server(Some(options.host.into()), Some(options.port))?;
        let secret = String::from(Self::SECRET);
        let backend =
            DevServer::bind_backend(&project, options, application.clone(), secret.clone()).await?;
        let link = BackendLink {
            port: backend.address().port(),
            secret,
        };
        let frontend = FrontendServer::bind(
            &project,
            options,
            &application,
            FrontendLinks {
                backend: link,
                discovery: Arc::new(PreparedDiscovery),
            },
        )
        .await?;
        Ok(Self { frontend, backend })
    }

    #[must_use]
    pub fn address(&self) -> SocketAddr {
        self.frontend.address()
    }

    #[must_use]
    pub const fn build(&self) -> Option<&BuildResult> {
        self.frontend.build()
    }

    pub async fn run_until<F>(self, shutdown: F) -> Result<(), Failure>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let (stopping, stop_now) = tokio::sync::oneshot::channel::<()>();
        let backend = tokio::spawn(self.backend.run_until(async move {
            let _asked = stop_now.await;
        }));
        let served = self.frontend.run_until(shutdown).await;
        let _told = stopping.send(());
        let backend_served = backend.await.unwrap_or_else(|error| panic!("{error}"));
        served.and(backend_served)
    }
}
