#![allow(clippy::expect_used)]

use super::{
    BackendAbsence, BackendLink, DevServerOptions, FrontendLinks, FrontendServer, RebuildDiscovery,
};
use crate::{Failure, Project, ProjectDiscovery};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::oneshot;
use yckr_source::application::ServerOverrides;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct TestSite;

impl RebuildDiscovery for TestSite {
    fn discover(&self, root: &Path) -> Result<Project, Failure> {
        ProjectDiscovery::discover(root)
    }
}

impl TestSite {
    const ANSWER_LIMIT: Duration = Duration::from_mins(1);
    const MISSING_BACKEND: &'static str = "Start the backend first.";

    pub(super) fn write(root: &Path, relative: &str, contents: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        std::fs::write(path, contents).expect("file");
    }

    pub(super) fn options(watch: bool) -> DevServerOptions {
        DevServerOptions {
            port: 0,
            watch,
            ..DevServerOptions::default()
        }
    }

    pub(super) async fn bind(
        root: &Path,
        options: &DevServerOptions,
    ) -> Result<FrontendServer, Failure> {
        Self::bind_linked(root, options, None).await
    }

    pub(super) async fn bind_linked(
        root: &Path,
        options: &DevServerOptions,
        backend: Option<BackendLink>,
    ) -> Result<FrontendServer, Failure> {
        FrontendServer::check_exposure(options)?;
        let project = ProjectDiscovery::discover(root)?;
        let overrides = ServerOverrides {
            host: Some(options.host.into()),
            port: Some(options.port),
            ..ServerOverrides::default()
        };
        let application = project.load_application_for_server(&overrides)?;
        FrontendServer::bind(&project, options, &application, Self::links(backend)).await
    }

    pub(super) fn serve(server: FrontendServer) -> oneshot::Sender<()> {
        let (stop, stopped) = oneshot::channel::<()>();
        tokio::spawn(server.run_until(async {
            let _stopped = stopped.await;
        }));
        stop
    }

    pub(super) async fn exchange(port: u16, raw: &str) -> String {
        let mut stream = TcpStream::connect(("127.0.0.1", port))
            .await
            .expect("connect");
        stream.write_all(raw.as_bytes()).await.expect("write");
        let mut answer = Vec::new();
        tokio::time::timeout(Self::ANSWER_LIMIT, stream.read_to_end(&mut answer))
            .await
            .expect("answer within the deadline")
            .expect("read");
        String::from_utf8_lossy(&answer).into_owned()
    }

    pub(super) async fn ask(port: u16, path: &str, host: &str, headers: &str) -> String {
        let raw =
            format!("GET {path} HTTP/1.1\r\nHost: {host}\r\n{headers}Connection: close\r\n\r\n");
        Self::exchange(port, &raw).await
    }

    pub(super) fn header(answer: &str, name: &str) -> Option<String> {
        let head = answer.split("\r\n\r\n").next()?;
        head.lines().skip(1).find_map(|line| {
            let (field, value) = line.split_once(':')?;
            field
                .eq_ignore_ascii_case(name)
                .then(|| value.trim().to_owned())
        })
    }

    pub(super) fn status(answer: &str) -> &str {
        answer.split(' ').nth(1).unwrap_or_default()
    }

    fn links(backend: Option<BackendLink>) -> FrontendLinks {
        FrontendLinks {
            backend,
            discovery: Arc::new(Self),
            absence: BackendAbsence::Missing {
                hint: String::from(Self::MISSING_BACKEND),
            },
        }
    }
}
