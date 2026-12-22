use super::DevServerOptions;
use super::ListenerRetry;
use super::backend_absence::BackendAbsence;
use super::backend_forwarder::BackendForwarder;
use super::backend_link::BackendLink;
use super::backend_switch::BackendSwitch;
use super::backend_target::BackendTarget;
use super::declared_route::DeclaredRoute;
use super::file_framing::FileFraming;
use super::frontend_dispatch::FrontendDispatch;
use super::frontend_links::FrontendLinks;
use super::frontend_middleware::FrontendMiddleware;
use super::frontend_runtime::FrontendRuntime;
use super::lingering_listener::LingeringListener;
use super::page_routes::PageRoutes;
use super::site_address::SiteAddress;
use super::site_output::SiteOutput;
use super::{
    AccessLog, AssetCachePolicy, CrossOrigin, ForwardedHeaders, HostGuard, HotUpdateHub,
    StaticFiles, WatchPlan, WatchSetup, WatchTask,
};
use crate::backend_secret::BackendSecret;
use crate::tool_restart::ToolRestart;
use crate::{ApplicationConfig, BuildResult, Failure, Project};
use axum::Router;
use axum::serve::ListenerExt as _;
use std::future::{Future, IntoFuture};
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpListener;
use yckr_serve::server_drain::ServerDrain;
use yckr_serve::server_listener::ServerListener;
use yckr_serve::server_response::ServerResponse;
use yckr_serve::stop_window::StopWindow;

pub struct FrontendServer {
    listener: Option<TcpListener>,
    application: Option<Router>,
    address: SocketAddr,
    public_host: crate::ServerHost,
    build: Option<BuildResult>,
    runtime: FrontendRuntime,
    tool_restart: Option<ToolRestart>,
    hot_updates: HotUpdateHub,
    backend: BackendSwitch,
}

impl FrontendServer {
    pub async fn bind(
        project: &Project,
        options: &DevServerOptions,
        application: &ApplicationConfig,
        links: FrontendLinks,
    ) -> Result<Self, Failure> {
        SiteAddress::validate_exposure(options)?;
        let (build, output_directory) = SiteOutput::prepare(project, options).await?;
        let (listener, address) =
            ListenerRetry::bind(options.host, options.port, SiteAddress::SERVER_NAME).await?;
        let hot_updates = WatchSetup::hot_updates(project, options, build.as_ref());
        let tool_restart = WatchSetup::tool_restart(options);
        let rebuild_first = WatchSetup::rebuilds_first(options, build.as_ref());
        let plan = WatchPlan {
            rebuild_first,
            tool_restart: tool_restart.clone(),
            discovery: links.discovery,
        };
        let watcher = WatchTask::start(project, options, &hot_updates, plan)?;
        let runtime = FrontendRuntime::new(watcher);
        let dispatch = Self::dispatch(
            project,
            options,
            &output_directory,
            (links.backend, links.absence, &hot_updates, &runtime),
        );
        let backend = dispatch.forwarder.switch();
        let router = Self::router(dispatch, project, options, application);
        Ok(Self {
            listener: Some(listener),
            application: Some(router),
            address,
            public_host: SiteAddress::public_host(options, application),
            build,
            runtime,
            tool_restart,
            hot_updates,
            backend,
        })
    }

    pub fn check_exposure(options: &DevServerOptions) -> Result<(), Failure> {
        SiteAddress::validate_exposure(options)
    }

    #[must_use]
    pub fn drain_grace() -> Duration {
        ServerDrain::drain_grace(None)
    }

    #[must_use]
    pub fn backend_switch(&self) -> BackendSwitch {
        self.backend.clone()
    }

    #[must_use]
    pub const fn address(&self) -> SocketAddr {
        self.address
    }

    #[must_use]
    pub fn url(&self) -> String {
        self.public_host.url(self.address)
    }

    #[must_use]
    pub const fn build(&self) -> Option<&BuildResult> {
        self.build.as_ref()
    }

    #[must_use]
    pub fn tool_restart(&self) -> Option<ToolRestart> {
        self.tool_restart.clone()
    }

    pub fn show_start_diagnostics(&self, failure: &Failure) {
        self.hot_updates.publish_start_diagnostics(failure);
    }

    pub async fn run_until<F>(self, shutdown: F) -> Result<(), Failure>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        self.run_until_stopping(shutdown, |_window| async { Ok(()) })
            .await
    }

    pub async fn run_until_stopping<F, S, B>(
        self,
        shutdown: F,
        stop_backend: S,
    ) -> Result<(), Failure>
    where
        F: Future<Output = ()> + Send + 'static,
        S: FnOnce(StopWindow) -> B,
        B: Future<Output = Result<(), Failure>>,
    {
        let grace = ServerDrain::drain_grace(None);
        self.run_until_stopping_with_grace(shutdown, grace, stop_backend)
            .await
    }

    pub async fn run_until_stopping_with_grace<F, S, B>(
        mut self,
        shutdown: F,
        grace: Duration,
        stop_backend: S,
    ) -> Result<(), Failure>
    where
        F: Future<Output = ()> + Send + 'static,
        S: FnOnce(StopWindow) -> B,
        B: Future<Output = Result<(), Failure>>,
    {
        self.runtime.start();
        let parts = self.listener.take().zip(self.application.take());
        let (served, backend, window) =
            Self::serve(parts, &self.runtime, (shutdown, grace), stop_backend).await;
        self.backend.close_pool();
        self.runtime.shutdown_until(window.deadline).await;
        ServerListener::served_result(served).and(backend)
    }

    fn dispatch(
        project: &Project,
        options: &DevServerOptions,
        output_directory: &Path,
        live: (
            Option<BackendLink>,
            BackendAbsence,
            &HotUpdateHub,
            &FrontendRuntime,
        ),
    ) -> FrontendDispatch {
        let (backend, absence, hot_updates, runtime) = live;
        let pages =
            PageRoutes::with_app_pages(PageRoutes::of_project(project), project, output_directory);
        let target = backend
            .map(|link| BackendTarget::new(link.port, BackendSecret::from_text(link.secret)));
        let forwarder = BackendForwarder::with(target, absence);
        let page_hosts = yckr_core::safety::DeclaredHosts::tac(&project.capability());
        FrontendDispatch {
            framing: FileFraming::for_project(&project.capability(), &page_hosts),
            routes: Arc::new(DeclaredRoute::discover(project)),
            page_routes: Arc::new(pages),
            files: StaticFiles::directory(output_directory, !options.watch),
            asset_cache: AssetCachePolicy::new((!options.watch).then_some(output_directory)),
            middleware: FrontendMiddleware::new(&forwarder, project.middleware().is_some()),
            forwarder,
            watch: options.watch,
            hot_updates: hot_updates.clone(),
            producers: runtime.producers.clone(),
            cancellation: runtime.cancellation.clone(),
        }
    }

    fn router(
        dispatch: FrontendDispatch,
        project: &Project,
        options: &DevServerOptions,
        application: &ApplicationConfig,
    ) -> Router {
        let page_hosts = yckr_core::safety::DeclaredHosts::tac(&project.capability());
        let guard =
            HostGuard::for_project(options.host, &project.capability(), application.hosts());
        let edge = ForwardedHeaders::new(application.trusted_proxies().clone());
        let cross = CrossOrigin::new(&SiteAddress::app_origins(options, application));
        let routes = Router::new()
            .fallback(axum::routing::any(FrontendDispatch::handle).with_state(dispatch));
        let routes = guard.protect(cross.protect(routes));
        AccessLog::wrap(
            ServerResponse::defensive_headers(edge.protect(routes), &page_hosts),
            project.root(),
        )
    }

    async fn serve<F, S, B>(
        parts: Option<(TcpListener, Router)>,
        runtime: &FrontendRuntime,
        shutdown: (F, Duration),
        stop_backend: S,
    ) -> (Option<std::io::Result<()>>, Result<(), Failure>, StopWindow)
    where
        F: Future<Output = ()> + Send + 'static,
        S: FnOnce(StopWindow) -> B,
        B: Future<Output = Result<(), Failure>>,
    {
        let (shutdown, grace) = shutdown;
        let Some((listener, router)) = parts else {
            let window = StopWindow::after_grace(grace);
            return (None, stop_backend(window).await, window);
        };
        let draining = runtime.cancellation.clone();
        let served = axum::serve(
            LingeringListener::new(listener).tap_io(|_stream| {}),
            router.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .with_graceful_shutdown(async move {
            draining.cancelled().await;
        })
        .into_future();
        tokio::pin!(served);
        tokio::pin!(shutdown);
        tokio::select! {
            result = &mut served => {
                let window = StopWindow::after_grace(grace);
                (Some(result), stop_backend(window).await, window)
            }
            () = &mut shutdown => Self::drain(&mut served, runtime, grace, stop_backend).await,
            () = runtime.cancellation.cancelled() => {
                Self::drain(&mut served, runtime, grace, stop_backend).await
            }
        }
    }

    async fn drain<S, B, F>(
        served: &mut S,
        runtime: &FrontendRuntime,
        grace: Duration,
        stop_backend: B,
    ) -> (Option<std::io::Result<()>>, Result<(), Failure>, StopWindow)
    where
        S: Future<Output = std::io::Result<()>> + Unpin,
        B: FnOnce(StopWindow) -> F,
        F: Future<Output = Result<(), Failure>>,
    {
        let window = StopWindow::after_grace(grace);
        runtime.producers.close();
        runtime.cancellation.cancel();
        let drained = tokio::time::timeout_at(window.grace_end, &mut *served)
            .await
            .ok();
        let stopping = stop_backend(window);
        let (served, backend) = Self::settled(drained, served, stopping, window).await;
        (served, backend, window)
    }

    async fn settled<S, F>(
        drained: Option<std::io::Result<()>>,
        served: &mut S,
        stopping: F,
        window: StopWindow,
    ) -> (Option<std::io::Result<()>>, Result<(), Failure>)
    where
        S: Future<Output = std::io::Result<()>> + Unpin,
        F: Future<Output = Result<(), Failure>>,
    {
        let Some(result) = drained else {
            let late = tokio::time::timeout_at(window.settle_end(), &mut *served);
            let (late, backend) = tokio::join!(late, stopping);
            return (late.ok(), backend);
        };
        (Some(result), stopping.await)
    }
}
