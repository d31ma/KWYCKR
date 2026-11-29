use std::future::Future;
use std::net::SocketAddr;
use std::path::Path;
use tachyon_core::{
    BackendLink, DevServer, DevServerOptions, Failure, FrontendServer, ProjectDiscovery,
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
        let frontend = FrontendServer::bind(&project, options, &application, link).await?;
        Ok(Self { frontend, backend })
    }

    #[must_use]
    pub fn address(&self) -> SocketAddr {
        self.frontend.address()
    }

    pub async fn run_until<F>(self, shutdown: F) -> Result<(), Failure>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let (stopping, stop_now) = tokio::sync::oneshot::channel::<()>();
        let backend = tokio::spawn(self.backend.run_until(async move {
            let _asked = stop_now.await;
        }));
        let signal = async move {
            shutdown.await;
            let _told = stopping.send(());
        };
        let served = self.frontend.run_until(signal).await;
        let backend_served = backend.await.unwrap_or_else(|error| panic!("{error}"));
        served.and(backend_served)
    }
}
