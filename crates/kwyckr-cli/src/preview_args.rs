use crate::address_args::AddressArgs;
use crate::backend_args::BackendArgs;
use crate::backend_choice::BackendChoice;
use crate::build_target::BuildTarget;
use crate::command_host::CommandHost;
use crate::control_args::ControlArgs;
use crate::dev_preview::DevPreview;
use crate::launcher_session::LauncherSession;
use crate::linked_backend::LinkedBackend;
use crate::preview_switches::PreviewSwitches;
use clap::Args;
use kwyckr::Failure;
use std::path::PathBuf;

#[derive(Args, Clone, Debug)]
pub struct PreviewArgs {
    #[arg(help = "Tachyon project root", default_value = ".")]
    pub project: PathBuf,
    #[command(flatten)]
    pub address: AddressArgs,
    #[command(flatten)]
    pub switches: PreviewSwitches,
    #[arg(long, hide = true)]
    pub check_project: bool,
    #[arg(
        help = "Serve even when the client tests did not call every public method",
        long
    )]
    pub allow_untested: bool,
    #[arg(
        help = "Target to preview. A native target builds the app, opens it against the development server and sends it hot updates; with --static, serves the built app's web bundle instead",
        long,
        value_enum
    )]
    pub target: Option<BuildTarget>,
    #[arg(
        help = "Compatibility switch; the preview does not require native toolchains",
        long,
        hide = true
    )]
    pub skip_native_checks: bool,
    #[command(flatten)]
    pub backend: BackendArgs,
    #[command(flatten)]
    pub launcher: ControlArgs,
}

impl PreviewArgs {
    const COMMAND: &'static str = "kwyckr preview";

    pub async fn execute(&self) -> Result<(), Failure> {
        let choice = BackendChoice::from_args(&self.backend)?;
        let session = LauncherSession::start(Self::COMMAND, self.launcher.control.clone()).await?;
        let mut switches = self.switches.clone();
        switches.no_self_restart = session.no_self_restart(switches.no_self_restart);
        let previewed = Box::pin(
            DevPreview {
                request: self.address.request(&self.project),
                switches,
                check_project: self.check_project,
                allow_untested: self.allow_untested,
                target: self.target,
                host: CommandHost::KWYCKR,
                source: LinkedBackend::new(choice, session.link()),
            }
            .run(),
        )
        .await;
        session.finish(previewed).await
    }
}
