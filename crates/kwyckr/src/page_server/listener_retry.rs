use super::{BindRefusal, ServerListener};
use crate::Failure;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;
use tokio::net::TcpListener;

pub(crate) struct ListenerRetry;

impl ListenerRetry {
    pub(crate) const ATTEMPTS: u32 = 5;
    pub(crate) const WAIT: Duration = Duration::from_millis(300);
    const ANY_PORT: u16 = 0;

    pub(crate) async fn bind(
        host: IpAddr,
        port: u16,
        server_name: &str,
    ) -> Result<(TcpListener, SocketAddr), Failure> {
        Self::bind_retried(host, port, server_name).await
    }

    async fn bind_retried(
        host: IpAddr,
        port: u16,
        server_name: &str,
    ) -> Result<(TcpListener, SocketAddr), Failure> {
        let mut bound = ServerListener::bind(host, port, server_name).await;
        let mut attempt = 1;
        while !Self::finished(&bound, port, attempt) {
            tokio::time::sleep(Self::WAIT).await;
            bound = ServerListener::bind(host, port, server_name).await;
            attempt += 1;
        }
        bound
    }

    fn finished(
        bound: &Result<(TcpListener, SocketAddr), Failure>,
        port: u16,
        attempt: u32,
    ) -> bool {
        let Err(failure) = bound else {
            return true;
        };
        [
            port == Self::ANY_PORT,
            attempt >= Self::ATTEMPTS,
            !BindRefusal::is(failure),
        ]
        .contains(&true)
    }
}
