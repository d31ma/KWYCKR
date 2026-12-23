use crate::backend_choice::BackendChoice;
use crate::backend_source::BackendSource;
use crate::client_results::ClientResults;
use crate::host_choice::HostChoice;
use crate::launcher_link::LauncherLink;
use crate::link_plan::LinkPlan;
use crate::linked_server::LinkedServer;
use crate::serve_request::ServeRequest;
use crate::stop_request::StopRequest;
use kwyckr::KwyckrCode;
use kwyckr::TerminalText;
use kwyckr::method_coverage::RecordedCalls;
use kwyckr::{ApplicationConfig, DevServerOptions, Failure, Project, ProjectDiscovery};
use std::future::Future;
use std::path::Path;
use tokio::sync::watch;
use yckr_cli::coverage_gate::CoverageGate;
use yckr_cli::{CliFailure, CommandWords};

pub struct LinkedBackend {
    plan: LinkPlan,
}

impl LinkedBackend {
    const UNTESTED: u16 = 2023;
    const NO_CLIENT_TESTS: &'static str = "Note: This project has no client tests, so preview did not check that every public method was tested.";

    #[must_use]
    pub const fn new(choice: BackendChoice, launcher: LauncherLink) -> Self {
        Self {
            plan: LinkPlan { choice, launcher },
        }
    }

    fn tested(project: &Path) -> Result<(), Failure> {
        if kwyckr::client_tests::units(project, ClientResults::REALM).is_empty() {
            TerminalText::error_line(Self::NO_CLIENT_TESTS);
            return Ok(());
        }
        Self::recorded(project)
    }

    fn recorded(project: &Path) -> Result<(), Failure> {
        let calls = RecordedCalls::read_current(project).ok_or_else(Self::missing_record)?;
        CoverageGate::refuse_untested(project, calls)
    }

    fn missing_record() -> Failure {
        CliFailure::coded(
            KwyckrCode::from_number(Self::UNTESTED),
            "This project has no current coverage record, so kwyckr preview cannot check that every public method was tested.",
            "Run yckr --kw test first: yckr --kw preview needs the coverage record that yckr --kw test writes.",
        )
    }
}

impl BackendSource for LinkedBackend {
    type Server = LinkedServer;

    const TOOL: &'static str = CommandWords::YCKR.frontend;

    fn application(&self, request: &ServeRequest) -> Result<(Project, ApplicationConfig), Failure> {
        let host = HostChoice::checked(request.host.as_deref(), request.allow_non_loopback)?;
        let project = ProjectDiscovery::discover(&request.project)?;
        let overrides = yckr_source::application::ServerOverrides {
            host,
            port: request.port,
            profiles: request.profiles.clone(),
        };
        let application = project.load_application_for_server(&overrides)?;
        Ok((project, application))
    }

    fn require_tested(&self, project: &Path) -> impl Future<Output = Result<(), Failure>> + Send {
        std::future::ready(Self::tested(project))
    }

    fn start(
        &self,
        project: &Project,
        options: &DevServerOptions,
        application: &ApplicationConfig,
        stop: watch::Receiver<bool>,
    ) -> impl Future<Output = Result<Self::Server, Failure>> + Send {
        StopRequest::race(
            LinkedServer::start(&self.plan, project, options, application),
            stop,
        )
    }

    fn supervised(&self) -> bool {
        self.plan.launcher.life.supervised()
    }

    fn show_start_diagnostics(server: &Self::Server, failure: &Failure) {
        server.show_start_diagnostics(failure);
    }
}
