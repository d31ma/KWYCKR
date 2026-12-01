use crate::backend_launch::BackendLaunch;
use crate::backend_supervisor::BackendSupervisor;
use kwyckr_cli::DevServing;
use std::future::Future;
use std::path::PathBuf;
use std::sync::Arc;

use tachyon_core::{
    ApplicationConfig, BackendAbsence, BackendProcess, BuildResult, DevServerOptions, Failure,
    FrontendLinks, FrontendServer, PreparedDiscovery, Project, ToolRestart,
};

pub(crate) struct SplitServer {
    frontend: FrontendServer,
    backend: BackendSupervisor,
}

impl SplitServer {
    const FAILURE_CODE: u16 = 1302;

    pub(crate) fn executable() -> Result<PathBuf, Failure> {
        std::env::current_exe().map_err(|error| {
            crate::CliFailure::create(
                Self::FAILURE_CODE,
                format!("Cannot find the running ty to start the backend server: {error}."),
                "Start ty again from its installed path.",
            )
        })
    }

    pub(crate) async fn start(
        launch: &BackendLaunch,
        project: &Project,
        options: &DevServerOptions,
        application: &ApplicationConfig,
    ) -> Result<Self, Failure> {
        let command = launch.command(project.root());
        let backend = tokio::task::spawn_blocking(move || BackendProcess::start(command))
            .await
            .map_err(|error| Self::launch_failure(&error))??;
        let frontend = FrontendServer::bind(
            project,
            options,
            application,
            FrontendLinks {
                backend: Some(backend.link()),
                discovery: Arc::new(PreparedDiscovery),
                absence: BackendAbsence::Restarting,
            },
        )
        .await;
        let launch = (launch.clone(), project.root().to_path_buf());
        Self::paired(frontend, backend, launch).await
    }

    pub(crate) fn url(&self) -> String {
        self.frontend.url()
    }

    pub(crate) const fn build(&self) -> Option<&BuildResult> {
        self.frontend.build()
    }

    pub(crate) fn tool_restart(&self) -> Option<ToolRestart> {
        self.frontend.tool_restart()
    }

    pub(crate) fn show_start_diagnostics(&self, failure: &Failure) {
        self.frontend.show_start_diagnostics(failure);
    }

    pub(crate) async fn run_until<F>(self, shutdown: F) -> Result<(), Failure>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let Self { frontend, backend } = self;
        frontend
            .run_until_stopping(shutdown, |window| async move {
                backend.stop_within(window.grace_left()).await;
                Ok(())
            })
            .await
    }

    async fn paired(
        frontend: Result<FrontendServer, Failure>,
        backend: BackendProcess,
        launch: (BackendLaunch, PathBuf),
    ) -> Result<Self, Failure> {
        match frontend {
            Ok(frontend) => {
                let backend = BackendSupervisor::watch(backend, frontend.backend_switch(), launch);
                Ok(Self { frontend, backend })
            }
            Err(failure) => {
                Self::stop_backend(backend).await;
                Err(failure)
            }
        }
    }

    async fn stop_backend(backend: BackendProcess) {
        let _stopped = tokio::task::spawn_blocking(move || backend.stop()).await;
    }

    fn launch_failure(error: &tokio::task::JoinError) -> Failure {
        crate::CliFailure::create(
            Self::FAILURE_CODE,
            format!("The backend server launcher stopped: {error}."),
            "Start ty again.",
        )
    }
}

impl DevServing for SplitServer {
    fn url(&self) -> String {
        Self::url(self)
    }

    fn build(&self) -> Option<&BuildResult> {
        Self::build(self)
    }

    fn tool_restart(&self) -> Option<ToolRestart> {
        Self::tool_restart(self)
    }

    fn run_until<F>(self, shutdown: F) -> impl Future<Output = Result<(), Failure>> + Send
    where
        F: Future<Output = ()> + Send + 'static,
    {
        Self::run_until(self, shutdown)
    }
}
