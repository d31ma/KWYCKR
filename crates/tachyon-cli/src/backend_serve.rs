use crate::backend_stop_watch::BackendStopWatch;
use crate::backend_stops::BackendStops;
use crate::bind_outcome::BindOutcome;
use crate::bind_phase::BindPhase;
use crate::child_backend::ChildBackend;
use crate::command_exit::CommandExit;
use kwyckr_cli::{ServeRequest, StartStopped};
use kyckr_cli::KyckrCode;
use std::future::Future;
use std::io::{BufRead, Write};
use std::path::Path;
use std::pin::Pin;
use tachyon_core::{
    ApplicationConfig, BackendReady, BackendStopLine, CompilerGroups, DevServer, Failure, Project,
    ServerKind,
};
use tokio::task::JoinError;

pub struct BackendServe;

impl BackendServe {
    pub async fn run(
        project: &Path,
        address: (Option<&str>, Option<u16>),
        allow_non_loopback: bool,
        kind: ServerKind,
    ) -> Result<CommandExit, Failure> {
        let outcome = BindOutcome::default();
        let (stops, input) = BackendStopWatch::start(outcome.clone())?;
        let secret = Self::secret_from_input()?;
        input.watch();
        let bind = Self::bind(project, address, (allow_non_loopback, kind), secret);
        let phase = Self::race(bind, stops.clone()).await;
        Self::after_bind(phase, &outcome, stops).await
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
        let (project, application) = Self::joined_off_thread(request).await?;
        DevServer::bind_backend(&project, kind, application, secret).await
    }

    async fn joined_off_thread(
        request: ServeRequest,
    ) -> Result<(Project, ApplicationConfig), Failure> {
        let joined = tokio::task::spawn_blocking(move || Self::joined_and_ready(&request)).await;
        joined.unwrap_or_else(|error| Err(Self::start_step_failure(&error)))
    }

    fn joined_and_ready(request: &ServeRequest) -> Result<(Project, ApplicationConfig), Failure> {
        let joined = ChildBackend::joined_application(request)?;
        tachyon_core::cache::ensure_runtime()?;
        Ok(joined)
    }

    fn start_step_failure(error: &JoinError) -> Failure {
        crate::CliFailure::coded(
            KyckrCode::from_number(1302),
            format!("The backend server's start-up step stopped: {error}."),
            "Start ty serve again.",
        )
    }

    async fn race(
        bind: impl Future<Output = Result<DevServer, Failure>>,
        stops: BackendStops,
    ) -> BindPhase {
        let mut bind = Box::pin(bind);
        tokio::select! {
            bound = &mut bind => BindPhase::Bound(bound),
            _grace = stops.clone().first_grace() => Self::stopping(bind.as_mut(), stops).await,
        }
    }

    async fn stopping(
        bind: Pin<&mut (impl Future<Output = Result<DevServer, Failure>> + ?Sized)>,
        stops: BackendStops,
    ) -> BindPhase {
        tokio::select! {
            bound = bind => BindPhase::StoppedAfter(bound),
            () = tokio::time::sleep(BackendStopWatch::BIND_STOP_LIMIT) => BindPhase::Cut,
            event = stops.forced() => BindPhase::Forced(event),
        }
    }

    async fn after_bind(
        phase: BindPhase,
        outcome: &BindOutcome,
        stops: BackendStops,
    ) -> Result<CommandExit, Failure> {
        match phase {
            BindPhase::Bound(Ok(server)) if outcome.claim_serving() => {
                Self::serve(server, stops).await
            }
            BindPhase::Bound(Ok(server)) | BindPhase::StoppedAfter(Ok(server)) => {
                Self::stop_server(server, outcome).await
            }
            BindPhase::Bound(Err(failure)) => Ok(Self::failed(&failure, outcome)),
            BindPhase::StoppedAfter(Err(_)) | BindPhase::Cut => Ok(Self::stopped(outcome)),
            BindPhase::Forced(event) => Ok(Self::forced(event.forced_exit_code())),
        }
    }

    async fn serve(server: DevServer, stops: BackendStops) -> Result<CommandExit, Failure> {
        Self::announce(server.address().port());
        server.run_until_with_grace(stops.first_grace()).await?;
        Ok(CommandExit::DONE)
    }

    async fn stop_server(server: DevServer, outcome: &BindOutcome) -> Result<CommandExit, Failure> {
        server.run_until_with_grace(async { None }).await?;
        Ok(Self::stopped(outcome))
    }

    fn failed(failure: &Failure, outcome: &BindOutcome) -> CommandExit {
        let refused = Self::claims_failure(failure, outcome);
        Self::refuse_when(refused, failure);
        Self::stopped(outcome)
    }

    fn claims_failure(failure: &Failure, outcome: &BindOutcome) -> bool {
        !StartStopped::is(failure) && outcome.claim_failed()
    }

    fn refuse_when(refused: bool, failure: &Failure) {
        if refused {
            Self::refuse(failure);
        }
    }

    fn refuse(failure: &Failure) -> ! {
        let mut stdout = std::io::stdout();
        let _written = writeln!(stdout, "{}", BackendReady::failed_line(failure));
        let _flushed = stdout.flush();
        std::process::exit(1)
    }

    fn forced(code: i32) -> CommandExit {
        CompilerGroups::end_all();
        CommandExit::code(code)
    }

    fn stopped(outcome: &BindOutcome) -> CommandExit {
        CompilerGroups::end_all();
        Self::write_stop_line_when(outcome.claim_stopping());
        CommandExit::STOPPED
    }

    fn write_stop_line_when(claimed: bool) {
        if claimed {
            let mut stdout = std::io::stdout();
            let _written = writeln!(stdout, "{}", BackendStopLine::line());
            let _flushed = stdout.flush();
        }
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
        Err(crate::CliFailure::coded(
            KyckrCode::from_number(1302),
            "The backend server needs its secret on standard input.",
            "Start the backend through `ty serve`; it is not meant to be run by hand.",
        ))
    }

    fn announce(port: u16) {
        let mut stdout = std::io::stdout();
        let _written = writeln!(stdout, "{}", BackendReady::line(port));
        let _flushed = stdout.flush();
    }
}
