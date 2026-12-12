use crate::backend_launch::BackendLaunch;
use crate::coverage_gate::CoverageGate;
use crate::split_server::SplitServer;
use crate::ty_test::TyTest;
use kwyckr_cli::{BackendSource, HostChoice, ServeRequest};
use std::future::Future;
use std::path::Path;
use tachyon_core::method_coverage::RecordedCalls;
use tachyon_core::{
    ApplicationConfig, DevServerOptions, Failure, PageChecks, PreparedProject, Project,
};
use tokio::sync::watch;

pub(crate) struct ChildBackend {
    pub(crate) launch: BackendLaunch,
}

impl ChildBackend {
    pub(crate) fn joined_application(
        request: &ServeRequest,
    ) -> Result<(Project, ApplicationConfig), Failure> {
        let host = HostChoice::checked(request.host.as_deref(), request.allow_non_loopback)?;
        let project = PreparedProject::discover(&request.project, &PageChecks)?.into_project();
        let overrides = tachyon_core::ServerOverrides {
            host,
            port: request.port,
            profiles: request.profiles.clone(),
        };
        let application = project.load_application_for_server(&overrides)?;
        Ok((project, application))
    }

    async fn tested(project: &Path) -> Result<(), Failure> {
        let calls = match RecordedCalls::read_current(project) {
            Some(calls) => calls,
            None => TyTest::record_calls(project).await?,
        };
        CoverageGate::refuse_untested(project, calls)
    }
}

impl BackendSource for ChildBackend {
    type Server = SplitServer;

    const TOOL: &'static str = "ty";

    fn application(&self, request: &ServeRequest) -> Result<(Project, ApplicationConfig), Failure> {
        Self::joined_application(request)
    }

    fn require_tested(&self, project: &Path) -> impl Future<Output = Result<(), Failure>> + Send {
        Self::tested(project)
    }

    fn start(
        &self,
        project: &Project,
        options: &DevServerOptions,
        application: &ApplicationConfig,
        stop: watch::Receiver<bool>,
    ) -> impl Future<Output = Result<Self::Server, Failure>> + Send {
        SplitServer::start((&self.launch, stop), project, options, application)
    }

    fn show_start_diagnostics(server: &Self::Server, failure: &Failure) {
        server.show_start_diagnostics(failure);
    }
}

#[cfg(test)]
mod tests {
    use super::ChildBackend;
    use crate::backend_launch::BackendLaunch;
    use kwyckr_cli::{AdviceReport, ResilientServe, ServeRequest, ServingPolicy};
    use std::error::Error;
    use std::io::{Read as _, Write as _};
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};
    use yckr_cli::shutdown::LongRunningCommand;

    fn built_ty() -> Result<PathBuf, Box<dyn Error>> {
        let tests = std::env::current_exe()?;
        let folder = tests
            .parent()
            .and_then(std::path::Path::parent)
            .ok_or("the test binary has no target folder")?;
        let ty = folder.join(format!("ty{}", std::env::consts::EXE_SUFFIX));
        assert!(ty.is_file(), "build the ty binary first: {}", ty.display());
        Ok(ty)
    }

    fn page_answers(address: &str) -> bool {
        let Ok(mut stream) = std::net::TcpStream::connect(address) else {
            return false;
        };
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let _ = stream.write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
        let mut response = String::new();
        let _ = stream.read_to_string(&mut response);
        response.contains("Slow advice")
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn the_preview_listens_while_a_slow_advice_pass_still_runs() -> Result<(), Box<dyn Error>>
    {
        let project = tempfile::tempdir()?;
        for (relative, source) in [
            ("client/pages/tac.html", "<app-view />"),
            (
                "client/components/app/view/tac.html",
                "<main aria-label=\"Slow\"><h1>Slow advice</h1></main>",
            ),
        ] {
            let path = project.path().join(relative);
            std::fs::create_dir_all(path.parent().ok_or("the file has no folder")?)?;
            std::fs::write(path, source)?;
        }
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .and_then(|listener| listener.local_addr())?
            .port();
        let advised = Arc::new(AtomicBool::new(false));
        let finished = Arc::clone(&advised);
        let serve = ResilientServe {
            request: ServeRequest {
                project: project.path().to_path_buf(),
                host: None,
                port: Some(port),
                allow_non_loopback: false,
                profiles: Vec::new(),
            },
            output: PathBuf::from("dist/web"),
            policy: ServingPolicy {
                watch: true,
                build: true,
                self_restart: false,
                command: LongRunningCommand::Serve,
            },
            default_port: port,
            advice: AdviceReport::new(Box::new(move || {
                std::thread::sleep(Duration::from_mins(1));
                finished.store(true, Ordering::Release);
            })),
            native: None,
            source: ChildBackend {
                launch: BackendLaunch::development(built_ty()?),
            },
        };
        let running = tokio::spawn(async move { serve.run().await });
        let address = format!("127.0.0.1:{port}");
        let deadline = Instant::now() + Duration::from_secs(45);
        while !page_answers(&address) {
            assert!(Instant::now() < deadline, "the preview never answered");
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        assert!(
            !advised.load(Ordering::Acquire),
            "serving waited for advice"
        );
        running.abort();
        Ok(())
    }
}
