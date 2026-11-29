use std::path::{Path, PathBuf};
use std::process::Command;

use tachyon_core::{
    ApplicationConfig, BackendProcess, BuildResult, DevServerOptions, Failure, FrontendServer,
    Project, ToolRestart,
};

pub(crate) struct SplitServer {
    frontend: FrontendServer,
    backend: BackendProcess,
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
        let command = Self::backend_command(executable, project.root());
        let backend = tokio::task::spawn_blocking(move || BackendProcess::start(command))
            .await
            .map_err(|error| Self::launch_failure(&error))??;
        let frontend = FrontendServer::bind(project, options, application, backend.link()).await;
        Self::paired(frontend, backend).await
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
        let served = self.frontend.run_until(shutdown).await;
        Self::stop_backend(self.backend).await;
        served
    }

    fn backend_command(executable: &Path, root: &Path) -> Command {
        let mut command = Command::new(executable);
        command.args(["serve", "--backend"]).arg(root);
        command
    }

    async fn paired(
        frontend: Result<FrontendServer, Failure>,
        backend: BackendProcess,
    ) -> Result<Self, Failure> {
        match frontend {
            Ok(frontend) => Ok(Self { frontend, backend }),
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
