use crate::dev_serving::DevServing;
use crate::serving_policy::ServingPolicy;
use dyckr_cli::restart::SelfRestart;
use dyckr_cli::utils::ProductOutput;
use kwyckr::{BuildResult, Failure, ToolRestart};
use std::future::Future;
use std::io::Write as _;
use std::pin::Pin;

pub struct ServeLoop;

impl ServeLoop {
    const LAST_BUILD: &'static str =
        "Serving the last build while the sources rebuild in the background.";
    const WATCHING: &'static str = "Watching sources; open pages receive semantic hot updates.";

    pub async fn run(
        server: impl DevServing,
        policy: ServingPolicy,
        shutdown: impl Future<Output = ()> + Send + 'static,
    ) -> Result<(), Failure> {
        Self::announce(&server, policy);
        let tool_restart = server.tool_restart();
        let stop = Self::stop_or_restart(tool_restart.clone(), shutdown);
        let run_result = server.run_until(stop).await;
        Self::finish(tool_restart, run_result)
    }

    fn announce(server: &impl DevServing, policy: ServingPolicy) {
        ProductOutput::line(&format!(
            "{} at {}",
            ServingPolicy::ready_label(policy.command),
            server.url()
        ));
        Self::print_build(server.build(), policy.build);
        Self::print_watch(policy.watch);
        let _flush_result = ProductOutput::writer().flush();
    }

    fn print_build(build: Option<&BuildResult>, building: bool) {
        let mut stdout = ProductOutput::writer();
        match (build, building) {
            (Some(build), _) => {
                let _ = writeln!(stdout, "{}", build.timings_line());
            }
            (None, true) => {
                let _ = writeln!(stdout, "{}", Self::LAST_BUILD);
            }
            (None, false) => {}
        }
    }

    fn print_watch(watch: bool) {
        if watch {
            ProductOutput::line(Self::WATCHING);
        }
    }

    async fn stop_or_restart(
        restart: Option<ToolRestart>,
        shutdown: impl Future<Output = ()> + Send + 'static,
    ) {
        tokio::select! {
            () = shutdown => {}
            () = Self::requested(restart) => {}
        }
    }

    fn requested(restart: Option<ToolRestart>) -> Pin<Box<dyn Future<Output = ()> + Send>> {
        restart.map_or_else(Self::never, Self::when_requested)
    }

    fn never() -> Pin<Box<dyn Future<Output = ()> + Send>> {
        Box::pin(std::future::pending())
    }

    fn when_requested(restart: ToolRestart) -> Pin<Box<dyn Future<Output = ()> + Send>> {
        Box::pin(async move { restart.requested().await })
    }

    fn finish(
        tool_restart: Option<ToolRestart>,
        run_result: Result<(), Failure>,
    ) -> Result<(), Failure> {
        match tool_restart {
            Some(tool_restart) if tool_restart.is_requested() => {
                run_result.and_then(|()| Err(SelfRestart::replace_process(&tool_restart)))
            }
            _ => run_result,
        }
    }
}
