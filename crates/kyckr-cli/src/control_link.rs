use crate::control_channel::ControlChannel;
use crate::control_token::ControlToken;
use crate::stdin_watch::StdinWatch;
use dyckr_cli::CliFailure;
use kyckr::{BackendLife, Failure};
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tachyon_contracts::LauncherMessage;
use tokio::net::TcpStream;
use tokio::sync::mpsc::UnboundedSender;
use tokio::task::JoinHandle;

pub struct ControlLink {
    task: Option<JoinHandle<()>>,
}

impl ControlLink {
    const REFUSED: u16 = 1302;
    const FINISH_WAIT: Duration = Duration::from_secs(1);
    const HELP: &'static str =
        "Start kyckr serve --control through yckr, which listens on that address.";

    pub async fn start(
        control: Option<SocketAddr>,
        life: Arc<BackendLife>,
        stop: UnboundedSender<Duration>,
    ) -> Result<Self, Failure> {
        let Some(address) = control else {
            return Ok(Self { task: None });
        };
        Self::connect(address, life, stop).await
    }

    pub async fn finish(self) {
        let Some(task) = self.task else {
            return;
        };
        let _finished = tokio::time::timeout(Self::FINISH_WAIT, task).await;
    }

    async fn connect(
        address: SocketAddr,
        life: Arc<BackendLife>,
        stop: UnboundedSender<Duration>,
    ) -> Result<Self, Failure> {
        let token = ControlToken::read()?;
        StdinWatch::spawn(stop.clone());
        let mut channel = Self::handshake(address, token)
            .await
            .map_err(|error| Self::failure(&error))?;
        let first = channel
            .first_message()
            .await
            .map_err(|error| Self::failure(&error))?;
        Self::require_ready(first)?;
        let task = tokio::spawn(channel.serve(life, stop));
        Ok(Self { task: Some(task) })
    }

    async fn handshake(address: SocketAddr, token: String) -> io::Result<ControlChannel> {
        let stream = TcpStream::connect(address).await?;
        let mut channel = ControlChannel::new(stream);
        channel.hello(token).await?;
        Ok(channel)
    }

    fn require_ready(first: LauncherMessage) -> Result<(), Failure> {
        match first {
            LauncherMessage::Ready(_ready) => Ok(()),
            LauncherMessage::Error(error) => Err(Self::failure(&io::Error::other(error.message))),
            _other => Err(Self::failure(&io::Error::other(
                "the launcher did not answer hello with ready",
            ))),
        }
    }

    fn failure(error: &io::Error) -> Failure {
        CliFailure::create(
            Self::REFUSED,
            format!("The control connection to the launcher failed: {error}"),
            Self::HELP,
        )
    }
}
