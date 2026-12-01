use crate::address_args::AddressArgs;
use crate::backend_args::BackendArgs;
use crate::backend_choice::BackendChoice;
use crate::dev_serve::DevServe;
use crate::linked_backend::LinkedBackend;
use crate::serve_switches::ServeSwitches;
use crate::serving_policy::ServingPolicy;
use clap::Args;
use kwyckr::Failure;
use std::path::PathBuf;

#[derive(Args, Clone, Debug)]
pub struct ServeArgs {
    #[arg(help = "Tachyon project root", default_value = ".")]
    pub project: PathBuf,
    #[command(flatten)]
    pub address: AddressArgs,
    #[command(flatten)]
    pub switches: ServeSwitches,
    #[arg(help = "Serve the existing bundle without compiling it first", long)]
    pub no_bundle: bool,
    #[arg(
        help = "Compatibility alias; source watching is already enabled by default",
        long,
        hide = true
    )]
    pub bundle_watch: bool,
    #[command(flatten)]
    pub backend: BackendArgs,
}

impl ServeArgs {
    pub async fn execute(&self) -> Result<(), Failure> {
        let choice = BackendChoice::from_args(&self.backend)?;
        DevServe {
            request: self.address.request(&self.project),
            out_dir: self.switches.out_dir.clone(),
            policy: ServingPolicy::serve(
                self.switches.no_watch,
                self.no_bundle,
                self.switches.no_self_restart,
            ),
            check_project: self.switches.check_project,
            source: LinkedBackend::new(choice),
        }
        .run()
        .await
    }
}
