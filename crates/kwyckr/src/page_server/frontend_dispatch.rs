use super::backend_forwarder::BackendForwarder;
use super::declared_route::DeclaredRoute;
use super::file_framing::FileFraming;
use super::frontend_middleware::FrontendMiddleware;
use super::frontend_target::FrontendTarget;
use super::operator_path::OperatorPath;
use super::shutdown_cut::ShutdownCut;
use super::{AssetCachePolicy, HotUpdateHub, LiveReload, StaticFiles};
use crate::http_methods::HttpMethods;
use crate::internal_headers::InternalHeaders;
use axum::body::Body;
use axum::extract::State;
use axum::http::header::VARY;
use axum::http::{HeaderValue, Request, Response, StatusCode};
use std::sync::Arc;
use tokio_util::sync::CancellationToken;
use tower_http::services::ServeDir;
use yckr_core::routing::RouteMatch;
use yckr_serve::middleware_outcome::MiddlewareOutcome;
use yckr_serve::producer_tasks::ProducerTasks;
use yckr_serve::route_verbs::RouteVerbs;
use yckr_serve::server_response::ServerResponse;
use yckr_serve::topic_paths::TopicPaths;
use yckr_source::page_navigation::PageNavigation;

#[derive(Clone)]
pub(crate) struct FrontendDispatch {
    pub(crate) routes: Arc<Vec<DeclaredRoute>>,
    pub(crate) page_routes: Arc<Vec<String>>,
    pub(crate) files: ServeDir,
    pub(crate) asset_cache: AssetCachePolicy,
    pub(crate) forwarder: BackendForwarder,
    pub(crate) framing: FileFraming,
    pub(crate) middleware: FrontendMiddleware,
    pub(crate) watch: bool,
    pub(crate) hot_updates: HotUpdateHub,
    pub(crate) producers: ProducerTasks,
    pub(crate) cancellation: CancellationToken,
}

impl FrontendDispatch {
    const STOPPING: &'static str = "The server is stopping.";

    pub(crate) async fn handle(
        State(dispatch): State<Self>,
        request: Request<Body>,
    ) -> Response<Body> {
        let path = request.uri().path().to_owned();
        let target = dispatch.target(&path, &request);
        let store = dispatch.backend_file_store(target, &path, &request);
        let mut response = dispatch.serve_target(target, &path, request).await;
        InternalHeaders::remove_from_answer(response.headers_mut());
        dispatch
            .framing
            .apply(store.as_deref(), response.headers_mut());
        response
    }

    fn backend_file_store(
        &self,
        target: FrontendTarget,
        path: &str,
        request: &Request<Body>,
    ) -> Option<String> {
        let forwarded = [FrontendTarget::Backend, FrontendTarget::SharedBackend].contains(&target);
        if !forwarded {
            return None;
        }
        self.file_store(path, request)
    }

    fn file_store(&self, path: &str, request: &Request<Body>) -> Option<String> {
        let (entries, _) = self.find_route(path)?;
        let wanted = RouteVerbs::wanted(HttpMethods::protocol(request.method())?);
        let entry = entries
            .into_iter()
            .find(|entry| entry.mapping.verb == wanted)?;
        entry.mapping.file_answer.clone()
    }

    fn target(&self, path: &str, request: &Request<Body>) -> FrontendTarget {
        if self.is_watched(path) {
            return FrontendTarget::Watched;
        }
        self.operator_or_rest(path, request)
    }

    fn operator_or_rest(&self, path: &str, request: &Request<Body>) -> FrontendTarget {
        if OperatorPath::is_operator(path) {
            return FrontendTarget::File;
        }
        self.topic_or_rest(path, request)
    }

    fn is_watched(&self, path: &str) -> bool {
        let watched = [
            HotUpdateHub::LIVE_ENDPOINT,
            HotUpdateHub::HOT_ENDPOINT,
            HotUpdateHub::DIAGNOSTICS_ENDPOINT,
        ]
        .contains(&path);
        [watched, self.watch] == [true, true]
    }

    fn topic_or_rest(&self, path: &str, request: &Request<Body>) -> FrontendTarget {
        if path.starts_with(TopicPaths::ENDPOINT) {
            return FrontendTarget::Backend;
        }
        self.framework_or_route(path, request)
    }

    fn framework_or_route(&self, path: &str, request: &Request<Body>) -> FrontendTarget {
        if self.is_framework(path) {
            return FrontendTarget::Framework;
        }
        self.route_target(path, request)
    }

    fn is_framework(&self, path: &str) -> bool {
        let live_script = [path == HotUpdateHub::LIVE_SCRIPT_ENDPOINT, self.watch];
        live_script == [true, true] || HotUpdateHub::is_endpoint(path)
    }

    fn route_target(&self, path: &str, request: &Request<Body>) -> FrontendTarget {
        let found = self.find_route(path);
        self.found_target(found, request)
    }

    fn find_route(&self, path: &str) -> Option<(Vec<&DeclaredRoute>, String)> {
        let pattern = self.found_pattern(path)?;
        let entries: Vec<&DeclaredRoute> = self
            .routes
            .iter()
            .filter(|route| route.route == pattern)
            .collect();
        let found = !entries.is_empty();
        found.then_some((entries, pattern))
    }

    fn found_pattern(&self, path: &str) -> Option<String> {
        let patterns = self.routes.iter().map(|route| route.route.as_str());
        let found = RouteMatch::find(patterns, path)?;
        Some(found.map_or_else(|refusal| refusal.route, |matched| matched.route))
    }

    fn found_target(
        &self,
        found: Option<(Vec<&DeclaredRoute>, String)>,
        request: &Request<Body>,
    ) -> FrontendTarget {
        match found {
            None => FrontendTarget::File,
            Some((entries, pattern)) => self.mapped_target(&entries, &pattern, request),
        }
    }

    fn mapped_target(
        &self,
        entries: &[&DeclaredRoute],
        pattern: &str,
        request: &Request<Body>,
    ) -> FrontendTarget {
        let socket = entries.iter().any(|entry| entry.mapping.socket.is_some());
        if socket {
            return FrontendTarget::Backend;
        }
        self.http_target(entries, pattern, request)
    }

    fn http_target(
        &self,
        entries: &[&DeclaredRoute],
        pattern: &str,
        request: &Request<Body>,
    ) -> FrontendTarget {
        let shared = self.page_routes.iter().any(|route| route == pattern);
        let page = [shared, Self::asks_for_page(entries, request)] == [true, true];
        FrontendTarget::of_http_route(shared, page)
    }

    fn asks_for_page(entries: &[&DeclaredRoute], request: &Request<Body>) -> bool {
        let navigation = Self::is_page_navigation(request);
        let reads = PageNavigation::reads(request.method().as_str());
        let unmatched = !Self::has_verb(entries, request);
        navigation || [reads, unmatched] == [true, true]
    }

    fn has_verb(entries: &[&DeclaredRoute], request: &Request<Body>) -> bool {
        let Some(method) = HttpMethods::protocol(request.method()) else {
            return true;
        };
        let wanted = RouteVerbs::wanted(method);
        entries.iter().any(|entry| entry.mapping.verb == wanted)
    }

    fn is_page_navigation(request: &Request<Body>) -> bool {
        let headers = request.headers();
        let accept = headers
            .get(axum::http::header::ACCEPT)
            .and_then(|accept| accept.to_str().ok());
        let fetch_mode = headers
            .get(PageNavigation::FETCH_MODE)
            .map(HeaderValue::as_bytes);
        PageNavigation::is_navigation(request.method().as_str(), accept, fetch_mode)
    }

    async fn serve_target(
        &self,
        target: FrontendTarget,
        path: &str,
        request: Request<Body>,
    ) -> Response<Body> {
        match target {
            FrontendTarget::Watched => self.serve_watched(path, request).await,
            FrontendTarget::Backend => self.cut_on_shutdown(self.forwarder.forward(request).await),
            FrontendTarget::SharedBackend => {
                self.cut_on_shutdown(self.forwarder.forward_shared_path(request).await)
            }
            own => self.serve_own_with_middleware(own, path, request).await,
        }
    }

    fn cut_on_shutdown(&self, response: Response<Body>) -> Response<Body> {
        ShutdownCut::event_stream(response, &self.cancellation)
    }

    async fn serve_watched(&self, path: &str, request: Request<Body>) -> Response<Body> {
        let asked = FrontendMiddleware::asked(&request);
        let response = self.watched_answer(path, &request);
        self.middleware.after(&asked, response).await
    }

    fn watched_answer(&self, path: &str, request: &Request<Body>) -> Response<Body> {
        match path {
            HotUpdateHub::LIVE_ENDPOINT => {
                ServerResponse::text(StatusCode::OK, &self.hot_updates.sequence().to_string())
            }
            HotUpdateHub::HOT_ENDPOINT => {
                self.hot_updates
                    .stream(request, &self.producers, &self.cancellation)
            }
            _ => self.hot_updates.diagnostics_response(),
        }
    }

    async fn serve_own_with_middleware(
        &self,
        target: FrontendTarget,
        path: &str,
        request: Request<Body>,
    ) -> Response<Body> {
        let asked = FrontendMiddleware::asked(&request);
        let outcome = self.middleware.before(&asked).await;
        let response = self
            .serve_unless_responded(outcome, target, path, request)
            .await;
        self.middleware.after(&asked, response).await
    }

    async fn serve_unless_responded(
        &self,
        outcome: MiddlewareOutcome,
        target: FrontendTarget,
        path: &str,
        request: Request<Body>,
    ) -> Response<Body> {
        match outcome {
            MiddlewareOutcome::Respond(response) => response,
            MiddlewareOutcome::Continue => self.serve_own(target, path, request).await,
        }
    }

    async fn serve_own(
        &self,
        target: FrontendTarget,
        path: &str,
        request: Request<Body>,
    ) -> Response<Body> {
        match target {
            FrontendTarget::Framework => self.framework_answer(path),
            FrontendTarget::SharedPage => {
                Self::with_shared_path_vary(self.clone().serve_static(request).await)
            }
            _ => self.clone().serve_public_static(request).await,
        }
    }

    fn framework_answer(&self, path: &str) -> Response<Body> {
        let live_script = [path == HotUpdateHub::LIVE_SCRIPT_ENDPOINT, self.watch];
        if live_script == [true, true] {
            return HotUpdateHub::live_script();
        }
        ServerResponse::text(StatusCode::NOT_FOUND, "Not found.")
    }

    fn with_shared_path_vary(mut response: Response<Body>) -> Response<Body> {
        let vary = HeaderValue::from_static(PageNavigation::SHARED_PATH_VARY);
        response.headers_mut().append(VARY, vary);
        response
    }

    async fn serve_public_static(self, request: Request<Body>) -> Response<Body> {
        let public = self.asset_cache.is_public_asset(&request);
        let response = self.serve_static(request).await;
        AssetCachePolicy::mark(public, response)
    }

    async fn serve_static(self, request: Request<Body>) -> Response<Body> {
        let first_build = self.hot_updates.first_build();
        if first_build.finished_before(&self.cancellation).await {
            return self.serve_built_file(request).await;
        }
        ServerResponse::text(StatusCode::SERVICE_UNAVAILABLE, Self::STOPPING)
    }

    async fn serve_built_file(self, request: Request<Body>) -> Response<Body> {
        let response = StaticFiles::serve(&self.files, &self.page_routes, request).await;
        let script_tag = self.watch.then(|| self.hot_updates.script_tag());
        LiveReload::static_answer(response, script_tag).await
    }
}
