use crate::child_backend::ChildBackend;
use kwyckr_cli::ServeRequest;
use std::io::{BufRead, Write};
use std::path::Path;
use std::time::Duration;
use tachyon_core::{BackendReady, DevServer, Failure, ServerKind};

pub struct BackendServe;

impl BackendServe {
    pub async fn run(
        project: &Path,
        address: (Option<&str>, Option<u16>),
        allow_non_loopback: bool,
        kind: ServerKind,
    ) -> Result<(), Failure> {
        let secret = Self::secret_from_input()?;
        let bound = Self::bind(project, address, (allow_non_loopback, kind), secret).await;
        let server = Self::announced(bound);
        let stop_request = Self::stop_request();
        server
            .run_until_with_grace(async move {
                tokio::select! {
                    _interrupted = tokio::signal::ctrl_c() => None,
                    () = Self::terminated() => None,
                    asked = stop_request => asked.ok().flatten(),
                }
            })
            .await
    }

    async fn bind(
        project: &Path,
        address: (Option<&str>, Option<u16>),
        access: (bool, ServerKind),
        secret: String,
    ) -> Result<DevServer, Failure> {
        let (host, port) = address;
        let (allow_non_loopback, kind) = access;
        let request = ServeRequest {
            project: project.to_path_buf(),
            host: host.map(String::from),
            port,
            allow_non_loopback,
        };
        let (project, application) = ChildBackend::joined_application(&request)?;
        tachyon_core::cache::ensure_runtime()?;
        DevServer::bind_backend(&project, kind, application, secret).await
    }

    fn announced(bound: Result<DevServer, Failure>) -> DevServer {
        match bound {
            Ok(server) => {
                Self::announce(server.address().port());
                server
            }
            Err(failure) => Self::refuse(&failure),
        }
    }

    fn refuse(failure: &Failure) -> ! {
        let mut stdout = std::io::stdout();
        let _written = writeln!(stdout, "{}", BackendReady::failed_line(failure));
        let _flushed = stdout.flush();
        std::process::exit(1)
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
        Err(crate::CliFailure::create(
            1302,
            "The backend server needs its secret on standard input.",
            "Start the backend through `ty serve`; it is not meant to be run by hand.",
        ))
    }

    fn announce(port: u16) {
        let mut stdout = std::io::stdout();
        let _written = writeln!(stdout, "{}", BackendReady::line(port));
        let _flushed = stdout.flush();
    }

    fn stop_request() -> tokio::sync::oneshot::Receiver<Option<Duration>> {
        let (closed, receiver) = tokio::sync::oneshot::channel();
        std::thread::spawn(move || {
            let grace = Self::stop_grace_until_closed();
            let _sent = closed.send(grace);
        });
        receiver
    }

    fn stop_grace_until_closed() -> Option<Duration> {
        let stdin = std::io::stdin();
        let mut grace = None;
        for line in stdin.lock().lines().map_while(Result::ok) {
            grace = BackendReady::stop_grace(&line).or(grace);
        }
        grace
    }

    #[cfg(unix)]
    async fn terminated() {
        use tokio::signal::unix::{SignalKind, signal};
        let Ok(mut terminate) = signal(SignalKind::terminate()) else {
            std::future::pending::<()>().await;
            return;
        };
        let _received = terminate.recv().await;
    }

    #[cfg(not(unix))]
    async fn terminated() {
        std::future::pending::<()>().await;
    }
}
