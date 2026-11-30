use std::error::Error;
use std::io::{BufRead as _, BufReader, Write as _};
use std::net::{TcpListener, TcpStream};
use std::time::{Duration, Instant};
use tachyon_contracts::{
    LauncherIdentity, LauncherLine, LauncherMessage, LauncherName, LauncherReady, LauncherRequest,
    LauncherShutdown, ProductEvent,
};

pub(crate) struct FakeLauncher {
    listener: TcpListener,
}

impl FakeLauncher {
    pub(crate) const TOKEN: &'static str = "fixture_token_not_a_secret_0000000000000000";
    const WAIT_SECONDS: u64 = 120;

    pub(crate) fn new() -> Result<Self, Box<dyn Error>> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        listener.set_nonblocking(true)?;
        Ok(Self { listener })
    }

    pub(crate) fn address(&self) -> Result<String, Box<dyn Error>> {
        Ok(self.listener.local_addr()?.to_string())
    }

    pub(crate) fn accept(&self) -> Result<LauncherConnection, Box<dyn Error>> {
        let limit = Duration::from_secs(Self::WAIT_SECONDS);
        let started = Instant::now();
        while started.elapsed() < limit {
            if let Ok((stream, _peer)) = self.listener.accept() {
                return LauncherConnection::new(stream, limit);
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        Err("kyckr did not connect to the control address".into())
    }
}

pub(crate) struct LauncherConnection {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
}

impl LauncherConnection {
    fn new(stream: TcpStream, limit: Duration) -> Result<Self, Box<dyn Error>> {
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(Some(limit))?;
        let writer = stream.try_clone()?;
        Ok(Self {
            reader: BufReader::new(stream),
            writer,
        })
    }

    pub(crate) fn receive(&mut self) -> Result<LauncherMessage, Box<dyn Error>> {
        let mut line = String::new();
        let read = self.reader.read_line(&mut line)?;
        let decoded = LauncherLine::decode(line.trim_end());
        Self::message(read, decoded)
    }

    fn message(
        read: usize,
        decoded: Result<LauncherMessage, tachyon_contracts::LauncherLineFailure>,
    ) -> Result<LauncherMessage, Box<dyn Error>> {
        if read == 0 {
            return Err("kyckr closed the control connection".into());
        }
        decoded.map_err(|failure| failure.message.into())
    }

    pub(crate) fn receive_event(&mut self) -> Result<ProductEvent, Box<dyn Error>> {
        let message = self.receive()?;
        let LauncherMessage::Event(event) = message else {
            return Err(format!("expected an event, got {message:?}").into());
        };
        Ok(event)
    }

    pub(crate) fn send(&mut self, message: &LauncherMessage) -> Result<(), Box<dyn Error>> {
        let line = LauncherLine::encode(message).map_err(|failure| failure.message)?;
        self.writer.write_all(line.as_bytes())?;
        self.writer.write_all(b"\n")?;
        Ok(())
    }

    pub(crate) fn ready(&mut self) -> Result<(), Box<dyn Error>> {
        self.send(&LauncherMessage::Ready(LauncherReady {
            protocol_version: LauncherLine::PROTOCOL_VERSION,
            launcher: LauncherIdentity {
                name: LauncherName::Yckr,
                version: String::from(tachyon_contracts::PRODUCT_VERSION),
            },
        }))
    }

    pub(crate) fn request(&mut self, id: &str, operation: &str) -> Result<(), Box<dyn Error>> {
        let mut request = LauncherRequest::status(LauncherLine::PROTOCOL_VERSION, id);
        operation.clone_into(&mut request.operation);
        self.send(&LauncherMessage::Request(request))
    }

    pub(crate) fn shutdown(&mut self, grace_ms: u32) -> Result<(), Box<dyn Error>> {
        self.send(&LauncherMessage::Shutdown(LauncherShutdown {
            protocol_version: LauncherLine::PROTOCOL_VERSION,
            grace_ms,
        }))
    }

    pub(crate) fn close(self) {
        let _closed = self.writer.shutdown(std::net::Shutdown::Both);
    }
}
