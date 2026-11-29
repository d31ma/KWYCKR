use crate::local_backend::LocalBackend;
use crate::local_start::LocalStart;
use std::future::Future;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tachyon_core::{
    ApplicationConfig, BuildResult, DevServer, DevServerOptions, Failure, FrontendLinks,
    FrontendServer, PreparedDiscovery, Project,
};
use tokio::task::AbortHandle;

pub(crate) struct StartServer {
    frontend: FrontendServer,
    first: DevServer,
    start: LocalStart,
    current: Arc<Mutex<Option<AbortHandle>>>,
}

impl StartServer {
    pub(crate) async fn bind(
        project: &Project,
        options: &DevServerOptions,
        application: ApplicationConfig,
    ) -> Result<Self, Failure> {
        FrontendServer::check_exposure(options)?;
        let start = LocalStart::new(project.clone(), application.clone());
        let (first, link) = start.bind().await?;
        let links = FrontendLinks {
            backend: link,
            discovery: Arc::new(PreparedDiscovery),
        };
        let frontend = FrontendServer::bind(project, options, &application, links).await?;
        Ok(Self {
            frontend,
            first,
            start,
            current: Arc::new(Mutex::new(None)),
        })
    }

    pub(crate) fn url(&self) -> String {
        self.frontend.url()
    }

    pub(crate) const fn build(&self) -> Option<&BuildResult> {
        self.frontend.build()
    }

    pub(crate) async fn run_until<F>(self, shutdown: F) -> Result<(), Failure>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let switch = self.frontend.backend_switch();
        let backend = LocalBackend::watch(self.first, self.start, switch, self.current);
        let signalled = Arc::new(OnceLock::new());
        let noted = Arc::clone(&signalled);
        let signal = async move {
            shutdown.await;
            let _first = noted.set(Instant::now());
        };
        let served = self.frontend.run_until(signal).await;
        let left = Self::remaining_grace(signalled.get().copied());
        let stopped = backend.stop_within(left).await;
        served.and(stopped)
    }

    fn remaining_grace(signalled: Option<Instant>) -> Duration {
        let grace = FrontendServer::drain_grace();
        signalled.map_or(grace, |at| grace.saturating_sub(at.elapsed()))
    }

    #[cfg(test)]
    fn test_handles(&self) -> (Arc<Mutex<Option<AbortHandle>>>, tachyon_core::BackendSwitch) {
        (Arc::clone(&self.current), self.frontend.backend_switch())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use super::StartServer;
    use crate::local_backend::LocalBackend;
    use std::time::Duration;
    use tachyon_core::{DevServerOptions, PageChecks, PreparedProject};
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
    use tokio::net::TcpStream;

    struct RestartProject;

    impl RestartProject {
        const CONTROLLER: &'static str = "@RequestRoute(\"/items\")\n@Public\nclass ItemsController {\n  @GetRoute\n  getItems() { return [1, 2] }\n}\n";

        fn create() -> tempfile::TempDir {
            let root = tempfile::tempdir().expect("project");
            for (relative, text) in [
                ("client/pages/tac.html", "<test-view1 />"),
                (
                    "client/components/test/view1/tac.html",
                    "<main>Ready</main>",
                ),
                ("server/controllers/ItemsController.js", Self::CONTROLLER),
            ] {
                let path = root.path().join(relative);
                std::fs::create_dir_all(path.parent().expect("parent")).expect("folders");
                std::fs::write(path, text).expect("file");
            }
            root
        }

        async fn status(port: u16) -> String {
            let Ok(mut stream) = TcpStream::connect(("127.0.0.1", port)).await else {
                return String::from("no connection");
            };
            let request = "GET /items HTTP/1.1\r\nHost: localhost\r\nAccept: application/json\r\nSec-Fetch-Mode: cors\r\nConnection: close\r\n\r\n";
            stream.write_all(request.as_bytes()).await.expect("write");
            let mut answer = String::new();
            let _read = stream.read_to_string(&mut answer).await;
            answer.lines().next().unwrap_or_default().to_owned()
        }

        async fn new_backend(
            switch: &tachyon_core::BackendSwitch,
            first: Option<u16>,
        ) -> Option<u16> {
            for _ in 0..200 {
                let now = switch.port();
                if now.is_some() && now != first {
                    return now;
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            switch.port()
        }

        async fn status_after_restart(port: u16) -> String {
            for _ in 0..200 {
                let status = Self::status(port).await;
                if status == "HTTP/1.1 200 OK" {
                    return status;
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            Self::status(port).await
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_stopped_in_process_backend_is_started_again_and_the_next_request_works() {
        let root = RestartProject::create();
        let project = PreparedProject::discover(root.path(), &PageChecks)
            .expect("project")
            .into_project();
        let options = DevServerOptions {
            port: 0,
            watch: false,
            ..DevServerOptions::default()
        };
        let application = project
            .load_application_for_server(Some(options.host.into()), Some(options.port))
            .expect("application");
        let server = StartServer::bind(&project, &options, application)
            .await
            .expect("ty start binds");
        let (current, switch) = server.test_handles();
        let port = server.frontend.address().port();
        let first_backend = switch.port();
        let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
        let running = tokio::spawn(server.run_until(async move {
            let _stopped = stopped.await;
        }));
        assert_eq!(
            RestartProject::status_after_restart(port).await,
            "HTTP/1.1 200 OK"
        );
        LocalBackend::stop_current_for_test(&current);
        let restarted_backend = RestartProject::new_backend(&switch, first_backend).await;
        let after = RestartProject::status(port).await;
        let _sent = stop.send(());
        let finished = running.await.expect("ty start task");
        assert_eq!(after, "HTTP/1.1 200 OK");
        assert_ne!(restarted_backend, first_backend, "a new backend took over");
        assert!(
            restarted_backend.is_some(),
            "the switch points at the new backend"
        );
        assert!(finished.is_ok(), "{finished:?}");
    }
}
