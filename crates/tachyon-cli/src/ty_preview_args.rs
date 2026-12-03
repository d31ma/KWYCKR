use crate::backend_launch::BackendLaunch;
use crate::child_backend::ChildBackend;
use crate::split_server::SplitServer;
use crate::ty_host::TyHost;
use crate::ty_preview_switches::TyPreviewSwitches;
use clap::Args;
use kwyckr_cli::{AddressArgs, BuildTarget, DevPreview, PreviewSwitches};
use std::path::PathBuf;
use tachyon_core::Failure;

#[derive(Args, Debug)]
pub struct TyPreviewArgs {
    #[arg(help = "Tachyon project root", default_value = ".")]
    pub project: PathBuf,
    #[command(flatten)]
    pub address: AddressArgs,
    #[command(flatten)]
    pub switches: TyPreviewSwitches,
    #[arg(long, hide = true)]
    pub check_project: bool,
    #[arg(
        help = "Target to preview. A native target builds the app, opens it against the development server and sends it hot updates; with --static, serves the built app's web bundle instead",
        long,
        value_enum
    )]
    pub target: Option<BuildTarget>,
    #[arg(
        help = "Compatibility switch; the rewrite preview does not require native toolchains",
        long,
        hide = true
    )]
    pub skip_native_checks: bool,
}
impl TyPreviewArgs {
    pub async fn execute(&self) -> Result<(), Failure> {
        let preview = DevPreview {
            request: self.address.request(&self.project),
            switches: PreviewSwitches {
                out_dir: self.switches.out_dir.clone(),
                static_only: self.switches.static_only,
                watch: self.switches.watch,
                no_self_restart: self.switches.no_self_restart,
            },
            check_project: self.check_project,
            target: self.target,
            host: TyHost::HOST,
            source: ChildBackend {
                launch: BackendLaunch::development(SplitServer::executable()?)
                    .with_address(&self.address),
            },
        };
        Box::pin(preview.run()).await
    }
}
