use crate::backend_args::BackendArgs;
use crate::linked_peer::LinkedPeer;
use crate::status_call::StatusCall;
use dyckr_cli::CliFailure;
use dyckr_serve::backend_record::BackendRecord;
use dyckr_serve::key_file::KeyFile;
use dyckr_serve::rendezvous_folder::RendezvousFolder;
use kwyckr::{BackendSecret, Failure};
use std::io;
use std::net::{SocketAddr, ToSocketAddrs as _};
use std::path::Path;

pub enum BackendChoice {
    Rendezvous,
    Given {
        address: SocketAddr,
        secret: BackendSecret,
    },
}

impl BackendChoice {
    const REFUSED: u16 = 1302;
    const SCHEME: &'static str = "http://";
    const SLASH: char = '/';
    const KEY_FILE_HELP: &'static str =
        "Give the key file mode 0600 and one secret: 32 random bytes in base64url without padding.";
    const ADDRESS_HELP: &'static str =
        "Pass --backend as http://host:port, the address that kyckr serve printed.";
    const PLAIN_HTTP_WARNING: &'static str = "yckr: warning: non-loopback backend over plain HTTP; the secret is not encrypted unless the network is private.";
    const LARGEST_PID: u32 = 2_147_483_647;
    #[cfg(unix)]
    const KILL: &'static str = "/bin/kill";

    pub fn from_args(args: &BackendArgs) -> Result<Self, Failure> {
        Self::chosen(args.backend.as_deref(), args.key_file.as_deref())
    }

    pub async fn find(&self, root: &Path) -> Option<LinkedPeer> {
        self.found(root).await
    }

    fn chosen(backend: Option<&str>, key_file: Option<&Path>) -> Result<Self, Failure> {
        match (backend, key_file) {
            (Some(url), Some(path)) => Self::given(url, path),
            _ => Ok(Self::Rendezvous),
        }
    }

    pub fn given(url: &str, path: &Path) -> Result<Self, Failure> {
        let address = Self::address(url)?;
        let secret = KeyFile::read(path).map_err(|error| Self::key_file_failure(path, &error))?;
        Ok(Self::Given { address, secret })
    }

    fn address(url: &str) -> Result<SocketAddr, Failure> {
        let place = url
            .strip_prefix(Self::SCHEME)
            .unwrap_or(url)
            .trim_end_matches(Self::SLASH);
        place
            .to_socket_addrs()
            .map_err(|error| Self::address_failure(url, &error.to_string()))?
            .next()
            .ok_or_else(|| Self::address_failure(url, "no address found"))
    }

    async fn found(&self, root: &Path) -> Option<LinkedPeer> {
        match self {
            Self::Rendezvous => Self::from_record(root).await,
            Self::Given { address, secret } => Self::from_given(*address, secret).await,
        }
    }

    async fn from_record(root: &Path) -> Option<LinkedPeer> {
        let record = Self::record(root)?;
        let record = Self::alive(record)?;
        let address: SocketAddr = record.address.parse().ok()?;
        let secret = record.secret();
        let status = StatusCall::ask(address, &secret).await?;
        Some(LinkedPeer {
            address,
            secret,
            status,
        })
    }

    async fn from_given(address: SocketAddr, secret: &BackendSecret) -> Option<LinkedPeer> {
        Self::warn_when_remote(address);
        let status = StatusCall::ask(address, secret).await?;
        Some(LinkedPeer {
            address,
            secret: BackendSecret::from_text(secret.text().to_owned()),
            status,
        })
    }

    fn record(root: &Path) -> Option<BackendRecord> {
        let folder = RendezvousFolder::for_project(root).ok()?;
        BackendRecord::read(&folder).ok().flatten()
    }

    fn alive(record: BackendRecord) -> Option<BackendRecord> {
        let record = Self::single_process(record)?;
        Self::process_alive(record.pid).then_some(record)
    }

    fn single_process(record: BackendRecord) -> Option<BackendRecord> {
        Self::names_one_process(record.pid).then_some(record)
    }

    fn names_one_process(pid: u32) -> bool {
        (1..=Self::LARGEST_PID).contains(&pid)
    }

    #[cfg(unix)]
    fn process_alive(pid: u32) -> bool {
        std::process::Command::new(Self::KILL)
            .args(["-0", &pid.to_string()])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    }

    #[cfg(not(unix))]
    fn process_alive(_pid: u32) -> bool {
        false
    }

    fn warn_when_remote(address: SocketAddr) {
        if !address.ip().is_loopback() {
            eprintln!("{}", Self::PLAIN_HTTP_WARNING);
        }
    }

    fn key_file_failure(path: &Path, error: &io::Error) -> Failure {
        CliFailure::create(
            Self::REFUSED,
            format!("The key file {} was refused: {error}", path.display()),
            Self::KEY_FILE_HELP,
        )
    }

    fn address_failure(url: &str, reason: &str) -> Failure {
        CliFailure::create(
            Self::REFUSED,
            format!("The backend address {url} cannot be used: {reason}"),
            Self::ADDRESS_HELP,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::BackendChoice;

    #[test]
    fn a_record_pid_of_zero_names_no_single_process() {
        assert!(!BackendChoice::names_one_process(0));
    }

    #[test]
    fn a_record_pid_above_the_signed_range_names_no_single_process() {
        assert!(!BackendChoice::names_one_process(4_294_967_295));
    }

    #[test]
    fn a_record_pid_in_range_names_one_process() {
        assert!(BackendChoice::names_one_process(std::process::id()));
    }

    #[cfg(unix)]
    #[test]
    fn the_running_test_process_is_alive_for_the_absolute_kill() {
        assert!(BackendChoice::process_alive(std::process::id()));
    }

    #[cfg(not(unix))]
    #[test]
    fn without_unix_no_record_pid_counts_as_alive() {
        assert!(!BackendChoice::process_alive(std::process::id()));
    }
}
