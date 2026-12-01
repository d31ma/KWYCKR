use super::control_channel::ControlChannel;
use super::control_source::ControlSource;
use super::control_token::ControlToken;
use super::stdin_watch::StdinWatch;
use crate::CliFailure;
use dyckr::failure::Failure;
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

    pub async fn start<S: ControlSource>(
        command: &str,
        control: Option<SocketAddr>,
        source: Arc<S>,
        stop: UnboundedSender<Duration>,
    ) -> Result<Self, Failure> {
        Self::opened(command, control, source, stop).await
    }

    pub async fn finish(self) {
        Self::finished(self.task).await;
    }

    async fn opened<S: ControlSource>(
        command: &str,
        control: Option<SocketAddr>,
        source: Arc<S>,
        stop: UnboundedSender<Duration>,
    ) -> Result<Self, Failure> {
        let Some(address) = control else {
            return Ok(Self { task: None });
        };
        Self::connect(command, address, source, stop).await
    }

    async fn finished(task: Option<JoinHandle<()>>) {
        let Some(task) = task else {
            return;
        };
        let _finished = tokio::time::timeout(Self::FINISH_WAIT, task).await;
    }

    async fn connect<S: ControlSource>(
        command: &str,
        address: SocketAddr,
        source: Arc<S>,
        stop: UnboundedSender<Duration>,
    ) -> Result<Self, Failure> {
        let token = ControlToken::read(command)?;
        StdinWatch::spawn(stop.clone());
        let mut channel = Self::handshake(address, source.as_ref(), token)
            .await
            .map_err(|error| Self::failure(command, &error))?;
        let first = channel
            .first_message()
            .await
            .map_err(|error| Self::failure(command, &error))?;
        Self::require_ready(command, first)?;
        let task = tokio::spawn(channel.serve(source, stop));
        Ok(Self { task: Some(task) })
    }

    async fn handshake<S: ControlSource>(
        address: SocketAddr,
        source: &S,
        token: String,
    ) -> io::Result<ControlChannel> {
        let stream = TcpStream::connect(address).await?;
        let mut channel = ControlChannel::new(stream);
        channel.hello(source, token).await?;
        Ok(channel)
    }

    fn require_ready(command: &str, first: LauncherMessage) -> Result<(), Failure> {
        match first {
            LauncherMessage::Ready(_ready) => Ok(()),
            LauncherMessage::Error(error) => {
                Err(Self::failure(command, &io::Error::other(error.message)))
            }
            _other => Err(Self::failure(
                command,
                &io::Error::other("the launcher did not answer hello with ready"),
            )),
        }
    }

    fn failure(command: &str, error: &io::Error) -> Failure {
        CliFailure::create(
            Self::REFUSED,
            format!("The control connection to the launcher failed: {error}"),
            format!("Start {command} --control through yckr, which listens on that address."),
        )
    }
}
