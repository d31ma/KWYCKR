use crate::dev_serving::DevServing;
use crate::serve_request::ServeRequest;
use kwyckr::{ApplicationConfig, DevServerOptions, Failure, Project};
use std::future::Future;
use std::path::Path;
use tokio::sync::watch;

pub trait BackendSource: Send + Sync {
    type Server: DevServing + Send;

    const TOOL: &'static str;

    fn application(&self, request: &ServeRequest) -> Result<(Project, ApplicationConfig), Failure>;

    fn require_tested(&self, project: &Path) -> impl Future<Output = Result<(), Failure>> + Send;

    fn start(
        &self,
        project: &Project,
        options: &DevServerOptions,
        application: &ApplicationConfig,
        stop: watch::Receiver<bool>,
    ) -> impl Future<Output = Result<Self::Server, Failure>> + Send;

    fn show_start_diagnostics(server: &Self::Server, failure: &Failure);

    fn supervised(&self) -> bool {
        false
    }
}
