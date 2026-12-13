use crate::advice_report::AdviceReport;
use crate::backend_source::BackendSource;
use crate::build_target::BuildTarget;
use crate::command_host::CommandHost;
use crate::dev_options::DevOptions;
use crate::host_choice::HostChoice;
use crate::native_preview::NativePreview;
use crate::preview_mode::PreviewMode;
use crate::preview_switches::PreviewSwitches;
use crate::resilient_serve::ResilientServe;
use crate::serve_request::ServeRequest;
use crate::serving_policy::ServingPolicy;
use crate::static_preview::StaticPreview;
use crate::target_list::TargetList;
use kwyckr::Failure;
use std::path::{Path, PathBuf};
use yckr_contracts::NativeTarget;

pub struct DevPreview<B: BackendSource> {
    pub request: ServeRequest,
    pub switches: PreviewSwitches,
    pub check_project: bool,
    pub allow_untested: bool,
    pub target: Option<BuildTarget>,
    pub host: CommandHost,
    pub source: B,
}

impl<B: BackendSource + 'static> DevPreview<B> {
    const DEFAULT_PORT: u16 = 3000;
    const COMMAND: &'static str = "preview";
    const DIST: &'static str = "dist";

    pub async fn run(self) -> Result<(), Failure> {
        let mode = self.mode()?;
        self.chosen(mode).await
    }

    fn mode(&self) -> Result<PreviewMode, Failure> {
        if self.check_project {
            return Ok(PreviewMode::Check);
        }
        let target = self.single_target()?;
        Ok(PreviewMode::for_target(target, self.switches.static_only))
    }

    fn single_target(&self) -> Result<BuildTarget, Failure> {
        let explicit: Vec<BuildTarget> = self.target.iter().copied().collect();
        let targets = TargetList::resolve(&explicit, Some(BuildTarget::Web))?;
        TargetList::require_one(&targets, Self::COMMAND, &self.host)
    }

    async fn chosen(self, mode: PreviewMode) -> Result<(), Failure> {
        match mode {
            PreviewMode::Check => self.source.application(&self.request).map(drop),
            PreviewMode::Native(native) => self.native(native).await,
            PreviewMode::Web => self.web().await,
            PreviewMode::Static(target) => self.static_files(target).await,
        }
    }

    async fn native(self, target: NativeTarget) -> Result<(), Failure> {
        let advice = AdviceReport::simpler_forms(&self.request.project);
        NativePreview {
            request: self.request,
            target,
            advice,
            allow_untested: self.allow_untested,
            simulator: self.switches.simulator,
            source: self.source,
        }
        .run()
        .await
    }

    async fn web(self) -> Result<(), Failure> {
        let advice = AdviceReport::simpler_forms(&self.request.project);
        ResilientServe {
            output: Self::web_output(&self.switches.out_dir),
            request: self.request,
            policy: ServingPolicy::preview(!self.switches.no_self_restart, self.allow_untested),
            default_port: Self::DEFAULT_PORT,
            advice,
            native: None,
            source: self.source,
        }
        .run()
        .await
    }

    async fn static_files(self, target: BuildTarget) -> Result<(), Failure> {
        AdviceReport::simpler_forms(&self.request.project).start_once();
        StaticPreview {
            host: self.host,
            project: &self.request.project,
            out_dir: &self.switches.out_dir,
            address: (
                HostChoice::resolve(self.request.host.as_deref(), &[])?,
                HostChoice::port(self.request.port, &[], Self::DEFAULT_PORT)?,
            ),
            allow_non_loopback: self.request.allow_non_loopback,
            watch: self.switches.watch,
            target,
        }
        .run()
        .await
    }

    fn web_output(out_dir: &Path) -> PathBuf {
        if out_dir == Path::new(Self::DIST) {
            return DevOptions::default_output(None);
        }
        out_dir.to_path_buf()
    }
}
