use kwyckr::BackendSecret;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{TcpListener, TcpStream};
use yckr_contracts::{PRODUCT_VERSION, ProductName, ProductState};
use yckr_serve::backend_status::BackendStatus;

pub struct SlowBackend {
    pub address: SocketAddr,
    asked: Arc<AtomicUsize>,
}

impl SlowBackend {
    const LOOPBACK: &'static str = "127.0.0.1:0";
    const SECRET: &'static str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
    const REQUEST_BYTES: usize = 1024;

    pub async fn silent_for(missed: usize) -> io::Result<Self> {
        let listener = TcpListener::bind(Self::LOOPBACK).await?;
        let address = listener.local_addr()?;
        let asked = Arc::new(AtomicUsize::new(0));
        tokio::spawn(Self::serve(listener, missed, Arc::clone(&asked)));
        Ok(Self { address, asked })
    }

    pub fn secret() -> BackendSecret {
        BackendSecret::from_text(Self::SECRET.to_owned())
    }

    pub fn asked(&self) -> usize {
        self.asked.load(Ordering::SeqCst)
    }

    async fn serve(listener: TcpListener, missed: usize, asked: Arc<AtomicUsize>) {
        while let Ok((stream, _peer)) = listener.accept().await {
            let earlier = asked.fetch_add(1, Ordering::SeqCst);
            let _answered = Self::answer_when(earlier >= missed, stream).await;
        }
    }

    async fn answer_when(ready: bool, mut stream: TcpStream) -> io::Result<()> {
        if !ready {
            return Ok(());
        }
        let mut request = [0_u8; Self::REQUEST_BYTES];
        let _read = stream.read(&mut request).await?;
        let body = serde_json::to_string(&Self::status())?;
        let answer = format!("HTTP/1.1 200 OK\r\nconnection: close\r\n\r\n{body}");
        stream.write_all(answer.as_bytes()).await
    }

    fn status() -> BackendStatus {
        BackendStatus {
            product: ProductName::Kyckr,
            version: PRODUCT_VERSION.to_owned(),
            commit: None,
            state: ProductState::Serving,
            since_ms: 0,
        }
    }
}
