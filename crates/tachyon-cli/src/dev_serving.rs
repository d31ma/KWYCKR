use crate::split_server::SplitServer;
use crate::start_server::StartServer;
use std::future::Future;
use tachyon_core::{BuildResult, Failure, ToolRestart};

pub(crate) trait DevServing {
    fn url(&self) -> String;

    fn build(&self) -> Option<&BuildResult>;

    fn tool_restart(&self) -> Option<ToolRestart>;

    fn run_until<F>(self, shutdown: F) -> impl Future<Output = Result<(), Failure>> + Send
    where
        F: Future<Output = ()> + Send + 'static;
}

impl DevServing for StartServer {
    fn url(&self) -> String {
        Self::url(self)
    }

    fn build(&self) -> Option<&BuildResult> {
        Self::build(self)
    }

    fn tool_restart(&self) -> Option<ToolRestart> {
        None
    }

    fn run_until<F>(self, shutdown: F) -> impl Future<Output = Result<(), Failure>> + Send
    where
        F: Future<Output = ()> + Send + 'static,
    {
        Self::run_until(self, shutdown)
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
