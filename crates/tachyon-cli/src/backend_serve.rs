use crate::shutdown::{LongRunningCommand, ShutdownSignals};
use std::io::{BufRead, Read, Write};
use std::net::IpAddr;
use std::path::Path;
use tachyon_core::{BackendReady, DevServer, DevServerOptions, Failure};

pub struct BackendServe;

impl BackendServe {
    const LOOPBACK: [u8; 4] = [127, 0, 0, 1];
    const DEFAULT_PORT: u16 = 8080;

    pub async fn run(
        project: &Path,
        host: Option<&str>,
        port: Option<u16>,
        allow_non_loopback: bool,
    ) -> Result<(), Failure> {
        let secret = Self::secret_from_input()?;
        let (project, application) =
            crate::application_for_server(project, host, port, allow_non_loopback)?;
        let options = Self::options(&application, allow_non_loopback);
        tachyon_core::cache::ensure_runtime()?;
        let server = DevServer::bind_backend(&project, &options, application, secret).await?;
        Self::announce(server.address().port());
        let signals = ShutdownSignals::install(LongRunningCommand::Serve);
        let input_closed = Self::input_closed();
        server
            .run_until(async move {
                tokio::select! {
                    () = signals.wait() => {}
                    _closed = input_closed => {}
                }
            })
            .await
    }

    fn secret_from_input() -> Result<String, Failure> {
        let mut line = String::new();
        let read = std::io::stdin().lock().read_line(&mut line);
        let secret = line.trim_end_matches(['\r', '\n']).to_owned();
        Self::checked_secret(read.is_ok(), secret)
    }

    fn checked_secret(read: bool, secret: String) -> Result<String, Failure> {
        if [read, !secret.is_empty()] == [true, true] {
            return Ok(secret);
        }
        Err(crate::cli_failure(
            1302,
            "The backend server needs its secret on standard input.",
            "Start the backend through `ty serve`; it is not meant to be run by hand.",
        ))
    }

    fn options(application: &tachyon_core::ApplicationConfig, allow: bool) -> DevServerOptions {
        DevServerOptions {
            host: application.host().unwrap_or(IpAddr::from(Self::LOOPBACK)),
            port: application.port().unwrap_or(Self::DEFAULT_PORT),
            allow_non_loopback: allow,
            watch: false,
            build: false,
            ..DevServerOptions::default()
        }
    }

    fn announce(port: u16) {
        let mut stdout = std::io::stdout();
        let _written = writeln!(stdout, "{}", BackendReady::line(port));
        let _flushed = stdout.flush();
    }

    fn input_closed() -> tokio::sync::oneshot::Receiver<()> {
        let (closed, receiver) = tokio::sync::oneshot::channel();
        std::thread::spawn(move || {
            let mut rest = Vec::new();
            let _read = std::io::stdin().lock().read_to_end(&mut rest);
            let _sent = closed.send(());
        });
        receiver
    }
}
