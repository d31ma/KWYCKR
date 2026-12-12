use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct ServeRequest {
    pub project: PathBuf,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub allow_non_loopback: bool,
    pub profiles: Vec<String>,
}
