use crate::backend_choice::BackendChoice;
use crate::dev_serving::DevServing;
use crate::frontend_discovery::FrontendDiscovery;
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
use tachyon_contracts::PRODUCT_VERSION;

pub struct LinkedServer {
    frontend: FrontendServer,
    poll: StatusPoll,
}

impl LinkedServer {
    pub async fn start(
        choice: &BackendChoice,
        project: &Project,
        options: &DevServerOptions,
        application: &ApplicationConfig,
    ) -> Result<Self, Failure> {
        let root = project.root();
        let frontend =
            FrontendServer::bind(project, options, application, Self::links(root)).await?;
        let peer = choice.find(root).await;
        let link = Self::link(&frontend, peer, root);
        let poll = StatusPoll::start(StatusWatch {
            switch: frontend.backend_switch(),
            answering: link.is_some(),
            follow: choice.follow(root, link.is_none()),
            link,
        });
        Ok(Self { frontend, poll })
    }

    pub fn show_start_diagnostics(&self, failure: &Failure) {
        self.frontend.show_start_diagnostics(failure);
    }

    fn links(root: &Path) -> FrontendLinks {
        FrontendLinks {
            backend: None,
            discovery: Arc::new(FrontendDiscovery),
            absence: BackendAbsence::Missing {
                hint: format!("Start the backend: kyckr serve {}", root.display()),
            },
        }
    }

    fn link(frontend: &FrontendServer, peer: Option<LinkedPeer>, root: &Path) -> Option<PeerLink> {
        let Some(peer) = peer else {
            eprintln!(
                "yckr: kwyckr {PRODUCT_VERSION} ready at {}, no backend: start it with kyckr serve {}",
                frontend.url(),
                root.display()
            );
            return None;
        };
        Some(Self::linked(frontend, peer))
    }

    fn linked(frontend: &FrontendServer, peer: LinkedPeer) -> PeerLink {
        frontend
            .backend_switch()
            .point_to_address(peer.address, peer.secret.text().to_owned());
        eprintln!(
            "yckr: kwyckr {PRODUCT_VERSION} ready at {}, linked to kyckr {} at {}",
            frontend.url(),
            peer.status.version,
            peer.address
        );
        PeerLink {
            address: peer.address,
            secret: peer.secret,
        }
    }

    async fn served<F>(self, shutdown: F) -> Result<(), Failure>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let Self { frontend, poll } = self;
        let result = frontend.run_until(shutdown).await;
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
