use crate::backend_launch::BackendLaunch;
use crate::backend_serve::BackendServe;
use crate::child_backend::ChildBackend;
use crate::command_exit::CommandExit;
use crate::split_server::SplitServer;
use crate::ty_backend_child::TyBackendChild;
use crate::ty_serve_switches::TyServeSwitches;
use clap::Args;
use kwyckr_cli::{AddressArgs, DevServe, ServingPolicy};
use std::path::PathBuf;
use tachyon_core::Failure;

#[derive(Args, Debug)]
pub struct TyServeArgs {
    #[arg(help = "Tachyon project root", default_value = ".")]
    pub project: PathBuf,
    #[command(flatten)]
    pub address: AddressArgs,
    #[command(flatten)]
    pub switches: TyServeSwitches,
    #[command(flatten)]
    pub child: TyBackendChild,
    #[arg(help = "Serve the existing bundle without compiling it first", long)]
    pub no_bundle: bool,
    #[arg(
        help = "Compatibility alias; source watching is already enabled by default",
        long,
        hide = true
    )]
    pub bundle_watch: bool,
}
impl TyServeArgs {
    pub async fn execute(&self) -> Result<CommandExit, Failure> {
        Box::pin(self.chosen(self.backend_mode())).await
    }

    fn backend_mode(&self) -> bool {
        [self.child.backend, !self.switches.check_project] == [true, true]
    }

    async fn chosen(&self, backend_mode: bool) -> Result<CommandExit, Failure> {
        if backend_mode {
            return self.backend_child().await;
        }
        self.development().await.map(|()| CommandExit::DONE)
    }

    async fn backend_child(&self) -> Result<CommandExit, Failure> {
        BackendServe::run(
            &self.project,
            (self.address.host.as_deref(), self.address.port),
            self.address.allow_non_loopback,
            BackendLaunch::kind(self.child.production),
        )
        .await
    }

    async fn development(&self) -> Result<(), Failure> {
        let launch = BackendLaunch::new(
            SplitServer::executable()?,
            BackendLaunch::kind(ServingPolicy::node_production()),
        )
        .with_address(&self.address);
        DevServe {
            request: self.address.request(&self.project),
            out_dir: self.switches.out_dir.clone(),
            policy: ServingPolicy::serve(
                self.switches.no_watch,
                self.no_bundle,
                self.switches.no_self_restart,
            ),
            check_project: self.switches.check_project,
            source: ChildBackend { launch },
        }
        .run()
        .await
    }
}
