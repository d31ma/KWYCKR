use clap::Args;
use std::path::PathBuf;

#[derive(Args, Clone, Debug)]
pub struct BackendArgs {
    #[arg(
        help = "Address of a running kyckr backend, such as http://127.0.0.1:53110; needs --key-file",
        long,
        value_name = "URL",
        requires = "key_file"
    )]
    pub backend: Option<String>,
    #[arg(
        help = "File holding the backend's secret, readable only by its owner; needs --backend",
        long,
        value_name = "PATH",
        requires = "backend"
    )]
    pub key_file: Option<PathBuf>,
}
