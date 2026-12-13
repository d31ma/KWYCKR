use crate::serve_request::ServeRequest;
use clap::Args;
use std::path::Path;

#[derive(Args, Clone, Debug)]
pub struct AddressArgs {
    #[arg(help = "Interface address", long, visible_alias = "hostname")]
    pub host: Option<String>,
    #[arg(help = "TCP port; zero requests an ephemeral port", long)]
    pub port: Option<u16>,
    #[arg(help = "Explicitly permit exposure beyond the local machine", long)]
    pub allow_non_loopback: bool,
    #[arg(
        help = "Application profiles to apply, in order; later ones win (server/application.<profile>.json)",
        long,
        value_delimiter = ',',
        value_name = "NAME"
    )]
    pub profile: Vec<String>,
}

impl AddressArgs {
    #[must_use]
    pub fn request(&self, project: &Path) -> ServeRequest {
        ServeRequest {
            project: project.to_path_buf(),
            host: self.host.clone(),
            port: self.port,
            allow_non_loopback: self.allow_non_loopback,
            profiles: self.profile.clone(),
        }
    }
}
