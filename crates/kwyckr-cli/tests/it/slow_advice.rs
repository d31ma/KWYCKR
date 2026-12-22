use kwyckr::{
    ApplicationConfig, BackendAbsence, BuildResult, DevServerOptions, Failure, FrontendLinks,
    FrontendServer, Project, ProjectDiscovery, RebuildDiscovery, ToolRestart,
};
use kwyckr_cli::{
    AdviceReport, BackendSource, CoverageCheck, DevServing, HostChoice, ResilientServe,
    ServeRequest, ServingPolicy,
};
use std::error::Error;
use std::future::Future;
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tokio::sync::watch;
use yckr_cli::shutdown::LongRunningCommand;

struct PagesDiscovery;

impl RebuildDiscovery for PagesDiscovery {
    fn discover(&self, root: &Path) -> Result<Project, Failure> {
        ProjectDiscovery::discover(root)
    }
}

struct PagesOnlyServer {
    frontend: FrontendServer,
}

impl PagesOnlyServer {
    const HINT: &'static str = "No backend in this test.";

    async fn bind(
        project: &Project,
        options: &DevServerOptions,
        application: &ApplicationConfig,
    ) -> Result<Self, Failure> {
        let links = FrontendLinks {
            backend: None,
            discovery: Arc::new(PagesDiscovery),
            absence: BackendAbsence::Missing {
                hint: String::from(Self::HINT),
            },
        };
        let frontend = FrontendServer::bind(project, options, application, links).await?;
        Ok(Self { frontend })
    }
}

impl DevServing for PagesOnlyServer {
    fn url(&self) -> String {
        self.frontend.url()
    }

    fn build(&self) -> Option<&BuildResult> {
        self.frontend.build()
    }

    fn tool_restart(&self) -> Option<ToolRestart> {
        self.frontend.tool_restart()
    }

    fn run_until<F>(self, shutdown: F) -> impl Future<Output = Result<(), Failure>> + Send
    where
        F: Future<Output = ()> + Send + 'static,
    {
        self.frontend.run_until(shutdown)
    }
}

struct PagesOnly;

impl BackendSource for PagesOnly {
    type Server = PagesOnlyServer;

    const TOOL: &'static str = "kwyckr";

    fn application(&self, request: &ServeRequest) -> Result<(Project, ApplicationConfig), Failure> {
        let host = HostChoice::checked(request.host.as_deref(), request.allow_non_loopback)?;
        let project = ProjectDiscovery::discover(&request.project)?;
        let overrides = yckr_source::application::ServerOverrides {
            host,
            port: request.port,
            ..yckr_source::application::ServerOverrides::default()
        };
        let application = project.load_application_for_server(&overrides)?;
        Ok((project, application))
    }

    fn require_tested(&self, _project: &Path) -> impl Future<Output = Result<(), Failure>> + Send {
        std::future::ready(Ok(()))
    }

    fn start(
        &self,
        project: &Project,
        options: &DevServerOptions,
        application: &ApplicationConfig,
        _stop: watch::Receiver<bool>,
    ) -> impl Future<Output = Result<Self::Server, Failure>> + Send {
        PagesOnlyServer::bind(project, options, application)
    }

    fn show_start_diagnostics(server: &Self::Server, failure: &Failure) {
        server.frontend.show_start_diagnostics(failure);
    }
}

struct SlowAdvice;

impl SlowAdvice {
    const PAGE_TEXT: &'static str = "Slow advice";
    const ADVICE_TIME: Duration = Duration::from_mins(1);
    const ANSWER_WAIT: Duration = Duration::from_secs(45);
    const READ_LIMIT: Duration = Duration::from_secs(5);
    const FILES: [(&'static str, &'static str); 2] = [
        ("client/pages/view.html", "<app-view />"),
        (
            "client/components/app/view/view.html",
            "<main aria-label=\"Slow\"><h1>Slow advice</h1></main>",
        ),
    ];

    fn write(root: &Path) -> Result<(), Box<dyn Error>> {
        for (relative, source) in Self::FILES {
            let path = root.join(relative);
            std::fs::create_dir_all(path.parent().ok_or("the file has no folder")?)?;
            std::fs::write(path, source)?;
        }
        Ok(())
    }

    fn free_port() -> Result<u16, Box<dyn Error>> {
        Ok(std::net::TcpListener::bind("127.0.0.1:0")?
            .local_addr()?
            .port())
    }

    fn serve(root: &Path, port: u16, advised: Arc<AtomicBool>) -> ResilientServe<PagesOnly> {
        ResilientServe {
            request: ServeRequest {
                project: root.to_path_buf(),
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
                coverage: CoverageCheck::Required,
                command: LongRunningCommand::Serve,
            },
            default_port: port,
            advice: AdviceReport::new(Box::new(move || {
                std::thread::sleep(Self::ADVICE_TIME);
                advised.store(true, Ordering::Release);
            })),
            native: None,
            source: PagesOnly,
        }
    }

    fn page_answers(address: &str) -> bool {
        let Ok(mut stream) = std::net::TcpStream::connect(address) else {
            return false;
        };
        let _limit = stream.set_read_timeout(Some(Self::READ_LIMIT));
        let _sent =
            stream.write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
        let mut response = String::new();
        let _read = stream.read_to_string(&mut response);
        response.contains(Self::PAGE_TEXT)
    }

    async fn answers_within(address: &str) -> bool {
        let deadline = Instant::now() + Self::ANSWER_WAIT;
        while Instant::now() < deadline {
            if Self::page_answers(address) {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        false
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_preview_listens_while_a_slow_advice_pass_still_runs() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    SlowAdvice::write(project.path())?;
    let port = SlowAdvice::free_port()?;
    let advised = Arc::new(AtomicBool::new(false));
    let serve = SlowAdvice::serve(project.path(), port, Arc::clone(&advised));
    let running = tokio::spawn(async move { serve.run().await });
    let answered = SlowAdvice::answers_within(&format!("127.0.0.1:{port}")).await;
    let advice_done = advised.load(Ordering::Acquire);
    running.abort();
    assert!(answered, "the preview never answered");
    assert!(!advice_done, "serving waited for advice");
    Ok(())
}
