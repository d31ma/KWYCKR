use std::net::SocketAddr;
use std::path::PathBuf;

pub struct ServeOptions {
    pub production: bool,
    pub port: Option<u16>,
    pub key_file: Option<PathBuf>,
    pub control: Option<SocketAddr>,
}
