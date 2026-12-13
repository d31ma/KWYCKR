use crate::dev_serving::DevServing;
use crate::frontend_discovery::FrontendDiscovery;
use crate::frontend_life::FrontendLife;
use crate::launcher_link::LauncherLink;
use crate::link_plan::LinkPlan;
use crate::linked_peer::LinkedPeer;
use crate::peer_link::PeerLink;
use crate::status_poll::StatusPoll;
use crate::status_watch::StatusWatch;
use kwyckr::{
    ApplicationConfig, BackendAbsence, BuildResult, DevServerOptions, Failure, FrontendLinks,
    FrontendServer, Project, ToolRestart,
};
use std::future::Future;
use std::path::Path;
use std::sync::Arc;
use yckr_cli::CommandWords;
use yckr_cli::utils::TerminalLine;
use yckr_contracts::PRODUCT_VERSION;

pub struct LinkedServer {
    frontend: FrontendServer,
    poll: StatusPoll,
    launcher: LauncherLink,
}

impl LinkedServer {
    pub async fn start(
        plan: &LinkPlan,
        project: &Project,
        options: &DevServerOptions,
        application: &ApplicationConfig,
    ) -> Result<Self, Failure> {
        let root = project.root();
        let frontend =
            FrontendServer::bind(project, options, application, Self::links(root)).await?;
        let launcher = plan.launcher.clone();
        launcher.life.bound_at(frontend.url());
        let peer = plan.choice.find(root).await;
        let link = Self::link(&frontend, peer, root, &launcher.life);
        let poll = StatusPoll::start(StatusWatch {
            switch: frontend.backend_switch(),
            answering: link.is_some(),
            follow: plan
                .choice
                .follow(root, link.is_none(), Arc::clone(&launcher.life)),
            life: Arc::clone(&launcher.life),
            link,
        });
        Ok(Self {
            frontend,
            poll,
            launcher,
        })
    }

    pub fn show_start_diagnostics(&self, failure: &Failure) {
        self.frontend.show_start_diagnostics(failure);
    }

    fn links(root: &Path) -> FrontendLinks {
        FrontendLinks {
            backend: None,
            discovery: Arc::new(FrontendDiscovery),
            absence: BackendAbsence::Missing {
                hint: format!(
                    "The backend is not answering. Under {} it starts again by itself, so try again in a moment. If you started it yourself, start it again: {} serve {}",
                    CommandWords::YCKR.both,
                    CommandWords::YCKR.backend,
                    root.display()
                ),
            },
        }
    }

    fn link(
        frontend: &FrontendServer,
        peer: Option<LinkedPeer>,
        root: &Path,
        life: &FrontendLife,
    ) -> Option<PeerLink> {
        let Some(peer) = peer else {
            life.no_backend();
            TerminalLine::error(&format!(
                "yckr: kwyckr {PRODUCT_VERSION} ready at {}, no backend: start it with {} serve {}",
                frontend.url(),
                CommandWords::YCKR.backend,
                root.display()
            ));
            return None;
        };
        Some(Self::linked(frontend, peer, life))
    }

    fn linked(frontend: &FrontendServer, peer: LinkedPeer, life: &FrontendLife) -> PeerLink {
        frontend
            .backend_switch()
            .point_to_address(peer.address, peer.secret.text().to_owned());
        TerminalLine::error(&format!(
            "yckr: kwyckr {PRODUCT_VERSION} ready at {}, linked to kyckr {} at {}",
            frontend.url(),
            peer.status.version,
            peer.address
        ));
        life.linked(&peer.status.version, peer.address, FrontendLife::LINKED_TO);
        PeerLink {
            address: peer.address,
            secret: peer.secret,
        }
    }

    async fn served<F>(self, shutdown: F) -> Result<(), Failure>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let Self {
            frontend,
            poll,
            launcher,
        } = self;
        let stopped = launcher.clone().stopped(shutdown);
        let result = tokio::select! {
            result = frontend.run_until(stopped) => result,
            () = launcher.grace_elapsed() => Ok(()),
        };
        drop(poll);
        result
    }
}

impl DevServing for LinkedServer {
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
        self.served(shutdown)
    }
}
