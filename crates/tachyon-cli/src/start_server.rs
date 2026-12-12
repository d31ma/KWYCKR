use crate::local_backend::LocalBackend;
use crate::local_start::LocalStart;
use kwyckr_cli::DevServing;
use std::future::Future;
use std::sync::{Arc, Mutex};
use tachyon_core::{
    ApplicationConfig, BackendAbsence, BuildResult, DevServer, DevServerOptions, Failure,
    FrontendLinks, FrontendServer, PreparedDiscovery, Project, ToolRestart,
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
            backend: Some(link),
            discovery: Arc::new(PreparedDiscovery),
            absence: BackendAbsence::Restarting,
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
        self.frontend
            .run_until_stopping(shutdown, |window| backend.stop_within(window))
            .await
    }

    #[cfg(test)]
    fn test_handles(&self) -> (Arc<Mutex<Option<AbortHandle>>>, tachyon_core::BackendSwitch) {
        (Arc::clone(&self.current), self.frontend.backend_switch())
    }
}

impl DevServing for StartServer {
    fn url(&self) -> String {
        Self::url(self)
    }

    fn build(&self) -> Option<&BuildResult> {
        Self::build(self)
    }

    fn tool_restart(&self) -> Option<ToolRestart> {
        None
    }

    fn run_until<F>(self, shutdown: F) -> impl Future<Output = Result<(), Failure>> + Send
    where
        F: Future<Output = ()> + Send + 'static,
    {
        Self::run_until(self, shutdown)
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
        const HELPER: &'static str =
            "start_server::tests::the_in_process_backend_restarts_in_this_process";
        const ENFORCEMENT: &'static str = "YON_EGRESS_ENFORCEMENT";
        const PROXY: &'static str = "proxy";

        fn helper_command() -> std::process::Command {
            let mut command =
                std::process::Command::new(std::env::current_exe().expect("test binary"));
            command.args([Self::HELPER, "--exact", "--ignored", "--nocapture"]);
            if cfg!(windows) {
                command.env(Self::ENFORCEMENT, Self::PROXY);
            }
            command
        }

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

    #[test]
    fn a_stopped_in_process_backend_is_started_again_and_the_next_request_works() {
        let output = RestartProject::helper_command()
            .output()
            .expect("run the helper test");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{stdout}{stderr}");
        assert!(stdout.contains("1 passed"), "{stdout}");
    }

    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "run by a_stopped_in_process_backend_is_started_again_and_the_next_request_works"]
    async fn the_in_process_backend_restarts_in_this_process() {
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
            .load_application_for_server(&tachyon_core::ServerOverrides {
                host: Some(options.host.into()),
                port: Some(options.port),
                ..tachyon_core::ServerOverrides::default()
            })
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
