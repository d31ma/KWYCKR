use crate::backend_supervisor::BackendSupervisor;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use tachyon_core::{
    ApplicationConfig, BackendProcess, BuildResult, DevServerOptions, Failure, FrontendLinks,
    FrontendServer, PreparedDiscovery, Project, ToolRestart,
};

pub(crate) struct SplitServer {
    frontend: FrontendServer,
    backend: BackendSupervisor,
}

impl SplitServer {
    const FAILURE_CODE: u16 = 1302;

    pub(crate) fn executable() -> Result<PathBuf, Failure> {
        std::env::current_exe().map_err(|error| {
            crate::cli_failure(
                Self::FAILURE_CODE,
                format!("Cannot find the running ty to start the backend server: {error}."),
                "Start ty again from its installed path.",
            )
        })
    }

    pub(crate) async fn start(
        executable: &Path,
        project: &Project,
        options: &DevServerOptions,
        application: &ApplicationConfig,
    ) -> Result<Self, Failure> {
        let command = BackendSupervisor::command(executable, project.root());
        let backend = tokio::task::spawn_blocking(move || BackendProcess::start(command))
            .await
            .map_err(|error| Self::launch_failure(&error))??;
        let frontend = FrontendServer::bind(
            project,
            options,
            application,
            FrontendLinks {
                backend: backend.link(),
                discovery: Arc::new(PreparedDiscovery),
            },
        )
        .await;
        let launch = (executable.to_path_buf(), project.root().to_path_buf());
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
        F: std::future::Future<Output = ()> + Send + 'static,
    {
        let signalled = Arc::new(OnceLock::new());
        let noted = Arc::clone(&signalled);
        let signal = async move {
            shutdown.await;
            let _first = noted.set(Instant::now());
        };
        let served = self.frontend.run_until(signal).await;
        let grace = Self::remaining_grace(signalled.get().copied());
        self.backend.stop_within(grace).await;
        served
    }

    fn remaining_grace(signalled: Option<Instant>) -> Duration {
        let grace = FrontendServer::drain_grace();
        signalled.map_or(grace, |at| grace.saturating_sub(at.elapsed()))
    }

    async fn paired(
        frontend: Result<FrontendServer, Failure>,
        backend: BackendProcess,
        launch: (PathBuf, PathBuf),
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
        crate::cli_failure(
            Self::FAILURE_CODE,
            format!("The backend server launcher stopped: {error}."),
            "Start ty again.",
        )
    }
}
