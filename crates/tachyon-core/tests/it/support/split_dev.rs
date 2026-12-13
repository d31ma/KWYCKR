use std::future::Future;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tachyon_core::{
    ApplicationConfig, BackendAbsence, BackendLink, BuildResult, DevServer, DevServerOptions,
    Failure, FrontendLinks, FrontendServer, PageChecks, PreparedDiscovery, PreparedProject,
    Project, ServerKind,
};

pub struct SplitDev {
    frontend: FrontendServer,
    backend: DevServer,
}

impl std::fmt::Debug for SplitDev {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SplitDev")
            .field("address", &self.address())
            .finish_non_exhaustive()
    }
}

impl SplitDev {
    const SECRET: &'static str = "split-dev-test-secret";

    pub async fn bind(root: &Path, options: &DevServerOptions) -> Result<Self, Failure> {
        Self::bind_as(root, options, ServerKind::Development).await
    }

    pub async fn bind_as(
        root: &Path,
        options: &DevServerOptions,
        kind: ServerKind,
    ) -> Result<Self, Failure> {
        FrontendServer::check_exposure(options)?;
        let project = PreparedProject::discover(root, &PageChecks)?.into_project();
        let application = Self::application(&project, options)?;
        Self::bind_project_as(&project, options, application, kind).await
    }

    pub async fn bind_project(
        project: &Project,
        options: &DevServerOptions,
    ) -> Result<Self, Failure> {
        let application = Self::application(project, options)?;
        Self::bind_project_with_application(project, options, application).await
    }

    pub async fn bind_with_application(
        root: &Path,
        options: &DevServerOptions,
        application: ApplicationConfig,
    ) -> Result<Self, Failure> {
        FrontendServer::check_exposure(options)?;
        let project = PreparedProject::discover(root, &PageChecks)?.into_project();
        Self::bind_project_with_application(&project, options, application).await
    }

    pub async fn bind_project_with_application(
        project: &Project,
        options: &DevServerOptions,
        application: ApplicationConfig,
    ) -> Result<Self, Failure> {
        Self::bind_project_as(project, options, application, ServerKind::Development).await
    }

    async fn bind_project_as(
        project: &Project,
        options: &DevServerOptions,
        application: ApplicationConfig,
        kind: ServerKind,
    ) -> Result<Self, Failure> {
        FrontendServer::check_exposure(options)?;
        let secret = String::from(Self::SECRET);
        let backend =
            DevServer::bind_backend(project, kind, application.clone(), secret.clone()).await?;
        let links = FrontendLinks {
            backend: Some(BackendLink {
                port: backend.address().port(),
                secret,
            }),
            discovery: Arc::new(PreparedDiscovery),
            absence: BackendAbsence::Restarting,
        };
        let frontend = FrontendServer::bind(project, options, &application, links).await?;
        Ok(Self { frontend, backend })
    }

    fn application(
        project: &Project,
        options: &DevServerOptions,
    ) -> Result<ApplicationConfig, Failure> {
        project.load_application_for_server(&yckr_source::application::ServerOverrides {
            host: Some(options.host.into()),
            port: Some(options.port),
            ..yckr_source::application::ServerOverrides::default()
        })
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
        let (stop, stopped) = tokio::sync::oneshot::channel::<Duration>();
        let backend = tokio::spawn(
            self.backend
                .run_until_with_grace(async move { stopped.await.ok() }),
        );
        self.frontend
            .run_until_stopping(shutdown, |window| async move {
                let _told = stop.send(window.grace_left());
                backend.await.unwrap_or_else(|error| panic!("{error}"))
            })
            .await
    }
}
