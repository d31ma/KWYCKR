use crate::backend_args::BackendArgs;
use crate::frontend_life::FrontendLife;
use crate::given_follow::GivenFollow;
use crate::link_follow::LinkFollow;
use crate::linked_peer::LinkedPeer;
use crate::record_follow::RecordFollow;
use crate::record_reader::RecordReader;
use crate::status_call::StatusCall;
use kwyckr::KwyckrCode;
use kwyckr::{BackendSecret, Failure};
use std::io;
use std::net::{SocketAddr, ToSocketAddrs as _};
use std::path::Path;
use std::sync::Arc;
use yckr_cli::CliFailure;
use yckr_cli::utils::TerminalLine;
use yckr_serve::key_file::KeyFile;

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
        "Pass --backend as http://host:port, the address that yckr --k serve printed.";
    const PLAIN_HTTP_WARNING: &'static str = "yckr: warning: non-loopback backend over plain HTTP; the secret is not encrypted unless the network is private.";

    pub fn from_args(args: &BackendArgs) -> Result<Self, Failure> {
        Self::chosen(args.backend.as_deref(), args.key_file.as_deref())
    }

    pub async fn find(&self, root: &Path) -> Option<LinkedPeer> {
        self.found(root).await
    }

    #[must_use]
    pub fn follow(
        &self,
        root: &Path,
        unusable: bool,
        life: Arc<FrontendLife>,
    ) -> Option<LinkFollow> {
        self.followed(root, unusable, life)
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

    fn followed(&self, root: &Path, unusable: bool, life: Arc<FrontendLife>) -> Option<LinkFollow> {
        match self {
            Self::Rendezvous => Some(LinkFollow::Record(RecordFollow::new(
                root.to_path_buf(),
                unusable,
                life,
            ))),
            Self::Given { address, secret } => unusable
                .then(|| LinkFollow::Given(GivenFollow::new(*address, Self::copy(secret), life))),
        }
    }

    async fn from_record(root: &Path) -> Option<LinkedPeer> {
        let link = RecordReader::usable(root)?;
        let status = StatusCall::ask(link.address, &link.secret).await?;
        Some(LinkedPeer {
            address: link.address,
            secret: link.secret,
            status,
        })
    }

    async fn from_given(address: SocketAddr, secret: &BackendSecret) -> Option<LinkedPeer> {
        Self::warn_when_remote(address);
        let status = StatusCall::ask(address, secret).await?;
        Some(LinkedPeer {
            address,
            secret: Self::copy(secret),
            status,
        })
    }

    fn copy(secret: &BackendSecret) -> BackendSecret {
        BackendSecret::from_text(secret.text().to_owned())
    }

    fn warn_when_remote(address: SocketAddr) {
        if !address.ip().is_loopback() {
            TerminalLine::error(Self::PLAIN_HTTP_WARNING);
        }
    }

    fn key_file_failure(path: &Path, error: &io::Error) -> Failure {
        CliFailure::coded(
            KwyckrCode::from_number(Self::REFUSED),
            format!("The key file {} was refused: {error}", path.display()),
            Self::KEY_FILE_HELP,
        )
    }

    fn address_failure(url: &str, reason: &str) -> Failure {
        CliFailure::coded(
            KwyckrCode::from_number(Self::REFUSED),
            format!("The backend address {url} cannot be used: {reason}"),
            Self::ADDRESS_HELP,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::BackendChoice;
    use crate::frontend_life::FrontendLife;
    use crate::slow_backend::SlowBackend;
    use std::error::Error;
    use std::path::Path;
    use std::sync::Arc;

    fn given(backend: &SlowBackend) -> BackendChoice {
        BackendChoice::Given {
            address: backend.address,
            secret: SlowBackend::secret(),
        }
    }

    #[tokio::test]
    async fn a_given_backend_that_missed_the_start_is_linked_when_it_answers()
    -> Result<(), Box<dyn Error>> {
        let backend = SlowBackend::silent_for(2).await?;
        let choice = given(&backend);
        let life = Arc::new(FrontendLife::new(false));
        assert!(choice.find(Path::new(".")).await.is_none());
        let mut follow = choice
            .follow(Path::new("."), true, life)
            .ok_or("the given backend is never asked again")?;
        assert!(follow.next(None).await.is_none());
        let link = follow.next(None).await.ok_or("no link")?;
        assert_eq!(link.address, backend.address);
        Ok(())
    }

    #[tokio::test]
    async fn a_given_backend_that_is_linked_at_the_start_is_not_followed()
    -> Result<(), Box<dyn Error>> {
        let backend = SlowBackend::silent_for(0).await?;
        let choice = given(&backend);
        let life = Arc::new(FrontendLife::new(false));
        assert!(choice.find(Path::new(".")).await.is_some());
        assert!(choice.follow(Path::new("."), false, life).is_none());
        Ok(())
    }
}
