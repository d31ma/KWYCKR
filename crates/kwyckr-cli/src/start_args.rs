use crate::address_args::AddressArgs;
use crate::backend_choice::BackendChoice;
use crate::control_args::ControlArgs;
use crate::dev_serve::DevServe;
use crate::launcher_session::LauncherSession;
use crate::linked_backend::LinkedBackend;
use crate::serving_policy::ServingPolicy;
use clap::Args;
use kwyckr::Failure;
use std::path::{Path, PathBuf};
use yckr_cli::utils::TerminalLine;

#[derive(Args, Clone, Debug)]
pub struct StartArgs {
    #[arg(help = "Tachyon project root", default_value = ".")]
    pub project: PathBuf,
    #[command(flatten)]
    pub address: AddressArgs,
    #[arg(help = "Project-relative existing output directory", long)]
    pub out_dir: Option<PathBuf>,
    #[arg(
        help = "Address of the running backend, such as http://127.0.0.1:53110; required",
        long,
        value_name = "URL"
    )]
    pub backend: Option<String>,
    #[arg(
        help = "File holding the backend's secret, readable only by its owner; required",
        long,
        value_name = "PATH"
    )]
    pub key_file: Option<PathBuf>,
    #[command(flatten)]
    pub launcher: ControlArgs,
}

impl StartArgs {
    const MISSING_BACKEND: &'static str = "yckr --kw start needs --backend <url> and --key-file <path>: production uses an explicit backend.";
    const MISSING_BACKEND_EXIT: i32 = 2;
    const COMMAND: &'static str = "kwyckr start";

    pub async fn execute(&self) -> Result<(), Failure> {
        let choice = Self::explicit(self.backend.as_deref(), self.key_file.as_deref())?;
        let session = LauncherSession::start(Self::COMMAND, self.launcher.control.clone()).await?;
        let served = Box::pin(
            DevServe {
                request: self.address.request(&self.project),
                out_dir: self.out_dir.clone(),
                policy: ServingPolicy::start(),
                check_project: false,
                source: LinkedBackend::new(choice, session.link()),
            }
            .run(),
        )
        .await;
        session.finish(served).await
    }

    fn explicit(backend: Option<&str>, key_file: Option<&Path>) -> Result<BackendChoice, Failure> {
        match (backend, key_file) {
            (Some(url), Some(path)) => BackendChoice::given(url, path),
            _ => Self::refuse_without_backend(),
        }
    }

    fn refuse_without_backend() -> ! {
        TerminalLine::error(Self::MISSING_BACKEND);
        std::process::exit(Self::MISSING_BACKEND_EXIT)
    }
}
