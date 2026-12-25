use crate::advice_report::AdviceReport;
use crate::backend_source::BackendSource;
use crate::dev_options::DevOptions;
use crate::host_choice::HostChoice;
use crate::serve_loop::ServeLoop;
use crate::serve_request::ServeRequest;
use crate::serving_policy::ServingPolicy;
use crate::start_step::StartStep;
use crate::start_stopped::StartStopped;
use kwyckr::TerminalText;
use kwyckr::{
    ApplicationConfig, BindRefusal, DevServerOptions, DevelopmentOrigin, ErrorPageServer,
    ErrorPageWait, Failure,
};
use std::io::Write as _;
use std::net::{IpAddr, Ipv4Addr};
use std::path::{Path, PathBuf};
use tokio::sync::watch;
use yckr_cli::restart::SelfRestart;
use yckr_cli::shutdown::ShutdownSignals;
use yckr_cli::signals_announcement::SignalsAnnouncement;
use yckr_cli::utils::ProductOutput;

pub struct ResilientServe<B: BackendSource> {
    pub request: ServeRequest,
    pub output: PathBuf,
    pub policy: ServingPolicy,
    pub default_port: u16,
    pub advice: AdviceReport,
    pub native: Option<DevelopmentOrigin>,
    pub source: B,
}

impl<B: BackendSource + 'static> ResilientServe<B> {
    const LOOPBACK: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
    const ANY_PORT: u16 = 0;

    pub async fn run(&self) -> Result<(), Failure> {
        self.run_chosen(self.source.supervised()).await
    }

    async fn run_chosen(&self, supervised: bool) -> Result<(), Failure> {
        if supervised {
            return self.run_once().await;
        }
        let stopped = Self::stop_signal(self.policy);
        let step = self.first_server(&stopped).await?;
        self.serve_step(step, stopped).await
    }

    pub async fn run_once(&self) -> Result<(), Failure> {
        let (stopped, announcement) = Self::quiet_stop_signal(self.policy);
        let (project, application) = self.source.application(&self.request)?;
        let options = self.options(&application, None);
        kwyckr::cache::ensure_runtime()?;
        let started = self
            .source
            .start(&project, &options, &application, stopped.clone())
            .await;
        Self::serve_started(started, self.policy, (stopped, announcement)).await
    }

    async fn serve_started(
        started: Result<B::Server, Failure>,
        policy: ServingPolicy,
        stop: (watch::Receiver<bool>, SignalsAnnouncement),
    ) -> Result<(), Failure> {
        let (stopped, announcement) = stop;
        match started {
            Ok(server) => Self::serve_announced(server, policy, stopped, announcement).await,
            Err(failure) if StartStopped::is(&failure) => Ok(()),
            Err(failure) => Err(failure),
        }
    }

    pub fn check(&self) -> Result<(), Failure> {
        self.source.application(&self.request).map(drop)
    }

    async fn first_server(
        &self,
        stopped: &watch::Receiver<bool>,
    ) -> Result<StartStep<B::Server>, Failure> {
        let mut step = StartStep::Retry(None);
        while let StartStep::Retry(error_page) = step {
            step = self
                .next_step(error_page.map(|page| *page), stopped.clone())
                .await?;
        }
        Ok(step)
    }

    async fn next_step(
        &self,
        error_page: Option<ErrorPageServer>,
        stopped: watch::Receiver<bool>,
    ) -> Result<StartStep<B::Server>, Failure> {
        let mut error_page = error_page;
        let started = self.start(&mut error_page, stopped.clone()).await;
        self.after_start(started, error_page, stopped).await
    }

    async fn after_start(
        &self,
        started: Result<B::Server, Failure>,
        error_page: Option<ErrorPageServer>,
        stopped: watch::Receiver<bool>,
    ) -> Result<StartStep<B::Server>, Failure> {
        match started {
            Ok(server) => Ok(StartStep::Serve(Box::new(server))),
            Err(failure) if StartStopped::is(&failure) => Ok(StartStep::Stopped),
            Err(failure) if BindRefusal::is(&failure) => Err(failure),
            Err(failure) => self.show_problem(error_page, &failure, stopped).await,
        }
    }

    async fn show_problem(
        &self,
        error_page: Option<ErrorPageServer>,
        failure: &Failure,
        stopped: watch::Receiver<bool>,
    ) -> Result<StartStep<B::Server>, Failure> {
        self.print_problem(failure);
        let mut page = self.error_page(error_page, failure).await?;
        let waited = Self::waited(&mut page, stopped).await;
        Self::after_wait(waited, page).await
    }

    async fn serve_step(
        &self,
        step: StartStep<B::Server>,
        stopped: watch::Receiver<bool>,
    ) -> Result<(), Failure> {
        match step {
            StartStep::Serve(server) => {
                ServeLoop::run(*server, self.policy, Self::stopped(stopped)).await
            }
            StartStep::Retry(_) | StartStep::Stopped => Ok(()),
        }
    }

    async fn start(
        &self,
        error_page: &mut Option<ErrorPageServer>,
        stop: watch::Receiver<bool>,
    ) -> Result<B::Server, Failure> {
        let (project, application) = self.source.application(&self.request)?;
        let reused_port = Self::page_port(error_page.as_ref());
        let options = self.options(&application, reused_port);
        let untested = self.untested(project.root()).await;
        Self::stop_page(error_page.take()).await;
        kwyckr::cache::ensure_runtime()?;
        let server = self
            .source
            .start(&project, &options, &application, stop)
            .await?;
        self.show_untested(&server, untested);
        self.advice.start_once();
        Ok(server)
    }

    fn options(
        &self,
        application: &ApplicationConfig,
        reused_port: Option<u16>,
    ) -> DevServerOptions {
        let host = application.host().unwrap_or(Self::LOOPBACK);
        let requested = application.port().unwrap_or(self.default_port);
        let port = Self::chosen_port(requested, reused_port);
        DevServerOptions {
            native: self.native.clone(),
            ..self.dev_options(host, port).server_options()
        }
    }

    fn page_port(page: Option<&ErrorPageServer>) -> Option<u16> {
        page.map(|page| page.address().port())
    }

    fn chosen_port(requested: u16, reused_port: Option<u16>) -> u16 {
        if requested == Self::ANY_PORT {
            return reused_port.unwrap_or(requested);
        }
        requested
    }

    fn dev_options(&self, host: IpAddr, port: u16) -> DevOptions<'_> {
        DevOptions {
            host,
            port,
            allow_non_loopback: self.request.allow_non_loopback,
            output: &self.output,
            policy: self.policy,
        }
    }

    async fn untested(&self, root: &Path) -> Option<Failure> {
        if !self.policy.needs_coverage() {
            return None;
        }
        self.source.require_tested(root).await.err()
    }

    fn print_problem(&self, failure: &Failure) {
        let located = failure.clone().located(&self.request.project);
        TerminalText::error_block(&located.to_string());
    }

    fn show_untested(&self, server: &B::Server, untested: Option<Failure>) {
        if let Some(failure) = untested {
            self.print_problem(&failure);
            B::show_start_diagnostics(server, &failure);
        }
    }

    async fn error_page(
        &self,
        running: Option<ErrorPageServer>,
        failure: &Failure,
    ) -> Result<ErrorPageServer, Failure> {
        let page = match running {
            Some(page) => page,
            None => self.bind_error_page().await?,
        };
        page.show(failure);
        Ok(page)
    }

    async fn bind_error_page(&self) -> Result<ErrorPageServer, Failure> {
        let host = HostChoice::resolve(self.request.host.as_deref(), &[])?;
        let port = self.request.port.unwrap_or(self.default_port);
        let options = self.dev_options(host.address(), port).server_options();
        let page = ErrorPageServer::bind(&self.request.project, &options).await?;
        ProductOutput::line(&format!(
            "{} at {}",
            ServingPolicy::ready_label(self.policy.command),
            host.url(page.address())
        ));
        ProductOutput::line("Showing the project's problems until it builds; watching sources.");
        let _flush_result = ProductOutput::writer().flush();
        self.advice.start_once();
        Ok(page)
    }

    async fn waited(
        page: &mut ErrorPageServer,
        stopped: watch::Receiver<bool>,
    ) -> Option<ErrorPageWait> {
        tokio::select! {
            waited = page.wait_for_change() => Some(waited),
            () = Self::stopped(stopped) => None,
        }
    }

    async fn after_wait(
        waited: Option<ErrorPageWait>,
        page: ErrorPageServer,
    ) -> Result<StartStep<B::Server>, Failure> {
        match waited {
            Some(ErrorPageWait::SourcesChanged) => Ok(StartStep::Retry(Some(Box::new(page)))),
            Some(ErrorPageWait::ToolUpdated(tool_restart)) => {
                page.stop().await;
                Err(SelfRestart::replace_process(&tool_restart))
            }
            None => {
                page.stop().await;
                Ok(StartStep::Stopped)
            }
        }
    }

    async fn stop_page(page: Option<ErrorPageServer>) {
        if let Some(page) = page {
            page.stop().await;
        }
    }

    async fn serve_announced(
        server: B::Server,
        policy: ServingPolicy,
        stopped: watch::Receiver<bool>,
        announcement: SignalsAnnouncement,
    ) -> Result<(), Failure> {
        announcement.announce();
        ServeLoop::run(server, policy, Self::stopped(stopped)).await
    }

    fn stop_signal(policy: ServingPolicy) -> watch::Receiver<bool> {
        let (stopped, announcement) = Self::quiet_stop_signal(policy);
        announcement.announce();
        stopped
    }

    fn quiet_stop_signal(policy: ServingPolicy) -> (watch::Receiver<bool>, SignalsAnnouncement) {
        let (sender, stopped) = watch::channel(false);
        let (signals, announcement) = ShutdownSignals::install_unannounced(policy.command);
        tokio::spawn(async move {
            signals.wait().await;
            let _sent = sender.send(true);
        });
        (stopped, announcement)
    }

    async fn stopped(mut stopped: watch::Receiver<bool>) {
        let _stopped_or_closed = stopped.wait_for(|value| *value).await;
    }
}
