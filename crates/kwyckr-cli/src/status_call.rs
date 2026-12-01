use dyckr_serve::backend_status::BackendStatus;
use dyckr_serve::status_route::StatusRoute;
use kwyckr::BackendSecret;
use std::io;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;

pub struct StatusCall;

impl StatusCall {
    const ANSWERED: &'static str = "HTTP/1.1 200";
    const HEAD_END: &'static str = "\r\n\r\n";

    pub async fn ask(address: SocketAddr, secret: &BackendSecret) -> Option<BackendStatus> {
        let deadline = Duration::from_millis(StatusRoute::DEADLINE_MS);
        let exchange = Self::exchange(address, Self::request(address, secret));
        let answer = tokio::time::timeout(deadline, exchange).await.ok()?.ok()?;
        Self::status(&answer)
    }

    fn request(address: SocketAddr, secret: &BackendSecret) -> String {
        format!(
            "GET {} HTTP/1.1\r\nHost: {address}\r\n{}: {}\r\nConnection: close\r\n\r\n",
            StatusRoute::PATH,
            BackendSecret::HEADER,
            secret.text()
        )
    }

    async fn exchange(address: SocketAddr, request: String) -> io::Result<Vec<u8>> {
        let mut stream = TcpStream::connect(address).await?;
        stream.write_all(request.as_bytes()).await?;
        let mut answer = Vec::new();
        stream.read_to_end(&mut answer).await?;
        Ok(answer)
    }

    fn status(answer: &[u8]) -> Option<BackendStatus> {
        let text = std::str::from_utf8(answer).ok()?;
        let rest = text.strip_prefix(Self::ANSWERED)?;
        let (_head, body) = rest.split_once(Self::HEAD_END)?;
        serde_json::from_str(body).ok()
    }
}
