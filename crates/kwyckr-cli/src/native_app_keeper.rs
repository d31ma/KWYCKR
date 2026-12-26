use crate::native_build_report::NativeBuildReport;
use kwyckr::TerminalText;
use kwyckr::{
    DevelopmentOrigin, Failure, NativeAppLaunch, NativeAppSources, NativeBuildOptions,
    NativeBuildResult, NativeCompiler,
};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::sync::watch;
use yckr_cli::utils::ProductOutput;
use yckr_cli::utils::TerminalLine;

pub struct NativeAppKeeper {
    project: PathBuf,
    tool: &'static str,
    simulator: Option<String>,
    development: DevelopmentOrigin,
    stopped: watch::Receiver<bool>,
    running: Option<NativeAppLaunch>,
    sources: u64,
    exit_reported: bool,
}

impl NativeAppKeeper {
    const APP_OUTPUT: &'static str = "dist/preview";
    const POLL: Duration = Duration::from_millis(500);
    const SERVER_WAIT: Duration = Duration::from_mins(5);

    pub async fn keep_running(
        project: PathBuf,
        development: DevelopmentOrigin,
        stopped: watch::Receiver<bool>,
        (tool, simulator): (&'static str, Option<String>),
    ) {
        let mut keeper = Self {
            project,
            tool,
            simulator,
            development,
            stopped,
            running: None,
            sources: 0,
            exit_reported: false,
        };
        let reached = keeper.wait_for_server().await;
        keeper.serve_while(reached).await;
        keeper.close().await;
    }

    async fn serve_while(&mut self, reached: bool) {
        if !reached {
            return;
        }
        self.sources = self.sources();
        self.running = self.launch().await;
        self.watch().await;
    }

    async fn watch(&mut self) {
        while self.pause().await {
            self.report_exit();
            self.relaunch_when_changed().await;
        }
    }

    fn report_exit(&mut self) {
        let exited = self
            .running
            .as_mut()
            .is_some_and(NativeAppLaunch::has_exited);
        if [exited, !self.exit_reported] == [true, true] {
            ProductOutput::line(&self.closed_text());
        }
        self.exit_reported |= exited;
    }

    fn closed_text(&self) -> String {
        format!(
            "The {} app closed. {} preview keeps serving; save a source file to start it again.",
            self.target_name(),
            self.tool
        )
    }

    async fn relaunch_when_changed(&mut self) {
        let next = self.sources();
        if next == self.sources {
            return;
        }
        self.sources = next;
        self.close().await;
        ProductOutput::line(&self.rebuilding_text());
        self.running = self.launch().await;
        self.exit_reported = false;
    }

    fn rebuilding_text(&self) -> String {
        format!(
            "Rebuilding the {} app because its manifest or native sources changed.",
            self.target_name()
        )
    }

    async fn close(&mut self) {
        while let Some(app) = self.running.take() {
            app.stop().await;
        }
    }

    fn target_name(&self) -> &'static str {
        yckr_core::native_companion::native_target_directory(self.development.target())
    }

    fn sources(&self) -> u64 {
        NativeAppSources::fingerprint(&self.project, self.development.target())
    }

    async fn pause(&mut self) -> bool {
        tokio::time::timeout(Self::POLL, self.stopped.wait_for(|stopped| *stopped))
            .await
            .is_err()
    }

    async fn wait_for_server(&mut self) -> bool {
        let deadline = tokio::time::Instant::now() + Self::SERVER_WAIT;
        let mut reached = false;
        while self.unreached(deadline, &mut reached).await {}
        reached
    }

    async fn unreached(&mut self, deadline: tokio::time::Instant, reached: &mut bool) -> bool {
        *reached = tokio::net::TcpStream::connect(self.server_address())
            .await
            .is_ok();
        let late = tokio::time::Instant::now() >= deadline;
        late.then(|| {
            TerminalLine::error(&self.late_server_text());
        });
        if [*reached, late].contains(&true) {
            return false;
        }
        self.pause().await
    }

    fn late_server_text(&self) -> String {
        format!(
            "The development server did not start, so {} preview did not open the app.",
            self.tool
        )
    }

    fn server_address(&self) -> String {
        format!("127.0.0.1:{}", self.development.port())
    }

    async fn launch(&self) -> Option<NativeAppLaunch> {
        let build = self
            .build()
            .await
            .map_err(|failure| self.build_failed(failure))
            .ok()?;
        NativeBuildReport::print(self.development.target(), &build);
        NativeAppLaunch::start(&build, &self.development, self.simulator.as_deref())
            .await
            .map(|app| self.opened(app))
            .map_err(|failure| {
                TerminalText::error_block(&self.start_failed_text(failure));
            })
            .ok()
    }

    fn start_failed_text(&self, failure: Failure) -> String {
        failure.located(&self.project).to_string()
    }

    fn build_failed(&self, failure: Failure) {
        TerminalText::error_block(&self.build_failed_text(failure));
    }

    fn build_failed_text(&self, failure: Failure) -> String {
        let failure = failure.located(&self.project);
        format!(
            "{failure}Fix the problem and save; {} preview builds the app again.\n",
            self.tool
        )
    }

    fn opened(&self, app: NativeAppLaunch) -> NativeAppLaunch {
        ProductOutput::line(&self.opened_text());
        app
    }

    fn opened_text(&self) -> String {
        format!(
            "Opened the {} app against {}; edits reach it as hot updates.",
            self.target_name(),
            self.development.origin()
        )
    }

    async fn build(&self) -> Result<NativeBuildResult, Failure> {
        NativeCompiler::build_async(
            &self.project,
            &NativeBuildOptions {
                output_directory: Path::new(Self::APP_OUTPUT).to_path_buf(),
                target: self.development.target(),
                development_origin: Some(self.development.clone()),
                ..NativeBuildOptions::default()
            },
        )
        .await
    }
}

#[cfg(test)]
mod print_tests;
