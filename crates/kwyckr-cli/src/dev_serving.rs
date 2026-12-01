use kwyckr::{BuildResult, Failure, ToolRestart};
use std::future::Future;

pub trait DevServing {
    fn url(&self) -> String;

    fn build(&self) -> Option<&BuildResult>;

    fn tool_restart(&self) -> Option<ToolRestart>;

    fn run_until<F>(self, shutdown: F) -> impl Future<Output = Result<(), Failure>> + Send
    where
        F: Future<Output = ()> + Send + 'static;
}
