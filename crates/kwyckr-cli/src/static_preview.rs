use crate::build_target::BuildTarget;
use crate::command_host::CommandHost;
use crate::preview_bundle_watcher::PreviewBundleWatcher;
use crate::preview_rebuild::PreviewRebuild;
use crate::preview_root::PreviewRoot;
use crate::serving_policy::ServingPolicy;
use crate::target_build::TargetBuild;
use kwyckr::{ApplicationConfig, Failure, PreviewServer, PreviewServerOptions, ServerHost};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use yckr_cli::shutdown::{LongRunningCommand, ShutdownSignals};

pub struct StaticPreview<'a> {
    pub host: CommandHost,
    pub project: &'a Path,
    pub out_dir: &'a Path,
    pub address: (ServerHost, u16),
    pub allow_non_loopback: bool,
    pub watch: bool,
    pub target: BuildTarget,
}

impl StaticPreview<'_> {
    const WATCHING: &'static str = "Watching sources and rebuilding the preview.";

    pub async fn run(&self) -> Result<(), Failure> {
        let (shutdown, announcement) =
            ShutdownSignals::install_unannounced(LongRunningCommand::Preview);
        let build_output = self.first_build().await?;
        let root = PreviewRoot::resolve(self.project, self.out_dir, self.target);
        let server = PreviewServer::bind(&root, &self.server_options()).await?;
        announcement.announce();
        let watcher = build_output.map(|output| PreviewBundleWatcher::start(self.rebuild(output)));
        let cancellation = watcher
            .as_ref()
            .map(PreviewBundleWatcher::cancellation_handle);
        self.announce(&server);
        let server_result = server
            .run_until(PreviewBundleWatcher::cancel_after(shutdown, cancellation))
            .await;
        let watcher_result = Self::finished(watcher).await;
        server_result?;
        watcher_result
    }

    async fn first_build(&self) -> Result<Option<PathBuf>, Failure> {
        if !self.watch {
            return Ok(None);
        }
        let output = PreviewRoot::build_output(self.out_dir, self.target);
        TargetBuild {
            host: &self.host,
            project: self.project,
            no_incremental: false,
            jobs: None,
        }
        .build(&output, self.target)
        .await?;
        Ok(Some(output))
    }

    fn server_options(&self) -> PreviewServerOptions {
        PreviewServerOptions {
            host: self.address.0.address(),
            port: self.address.1,
            allow_non_loopback: self.allow_non_loopback,
            hosts: ApplicationConfig::load(self.project)
                .map(|application| application.hosts().to_vec())
                .unwrap_or_default(),
        }
    }

    fn rebuild(&self, out_dir: PathBuf) -> PreviewRebuild {
        PreviewRebuild {
            host: self.host,
            project: self.project.to_path_buf(),
            out_dir,
            target: self.target,
        }
    }

    fn announce(&self, server: &PreviewServer) {
        println!(
            "{} at {} ({})",
            ServingPolicy::ready_label(LongRunningCommand::Preview),
            self.address.0.url(server.address()),
            server.root().display()
        );
        Self::print_watching(self.watch);
        let _flush_result = std::io::stdout().flush();
    }

    fn print_watching(watch: bool) {
        if watch {
            let _ = writeln!(std::io::stdout(), "{}", Self::WATCHING);
        }
    }

    async fn finished(watcher: Option<PreviewBundleWatcher>) -> Result<(), Failure> {
        match watcher {
            Some(watcher) => watcher.cancel_and_join().await,
            None => Ok(()),
        }
    }
}
