use super::backend_forwarder::BackendForwarder;
use super::declared_route::DeclaredRoute;
use super::frontend_middleware::FrontendMiddleware;
use super::frontend_target::FrontendTarget;
use super::{AssetCachePolicy, HotUpdateHub, StaticFiles};
use crate::http_methods::HttpMethods;
use crate::server::{MiddlewareOutcome, RouteVerbs, ServerResponse, TopicHub};
use axum::body::Body;
use axum::extract::State;
use axum::http::header::VARY;
use axum::http::{HeaderValue, Request, Response, StatusCode};
use dyckr::routing::{RouteMatch, match_route};
use dyckr_source::page_navigation::PageNavigation;
use std::sync::Arc;
use tower_http::services::ServeDir;

#[derive(Clone)]
pub(crate) struct FrontendDispatch {
    pub(crate) routes: Arc<Vec<DeclaredRoute>>,
    pub(crate) page_routes: Arc<Vec<String>>,
    pub(crate) files: ServeDir,
    pub(crate) asset_cache: AssetCachePolicy,
    pub(crate) forwarder: BackendForwarder,
    pub(crate) middleware: FrontendMiddleware,
    pub(crate) watch: bool,
}

impl FrontendDispatch {
    pub(crate) async fn handle(
        State(dispatch): State<Self>,
        request: Request<Body>,
    ) -> Response<Body> {
        let path = request.uri().path().to_owned();
        let target = dispatch.target(&path, &request);
        dispatch.serve_target(target, &path, request).await
    }

    fn target(&self, path: &str, request: &Request<Body>) -> FrontendTarget {
        if path.starts_with(TopicHub::ENDPOINT) {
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

    fn find_route(&self, path: &str) -> Option<(Vec<&DeclaredRoute>, RouteMatch)> {
        let patterns = self.routes.iter().map(|route| route.route.as_str());
        let matched = match_route(patterns, path)?;
        let entries: Vec<&DeclaredRoute> = self
            .routes
            .iter()
            .filter(|route| route.route == matched.route)
            .collect();
        let found = !entries.is_empty();
        found.then_some((entries, matched))
    }

    fn found_target(
        &self,
        found: Option<(Vec<&DeclaredRoute>, RouteMatch)>,
        request: &Request<Body>,
    ) -> FrontendTarget {
        match found {
            None => FrontendTarget::File,
            Some((entries, matched)) => self.mapped_target(&entries, &matched, request),
        }
    }

    fn mapped_target(
        &self,
        entries: &[&DeclaredRoute],
        matched: &RouteMatch,
        request: &Request<Body>,
    ) -> FrontendTarget {
        let socket = entries.iter().any(|entry| entry.mapping.socket.is_some());
        if socket {
            return FrontendTarget::Backend;
        }
        self.http_target(entries, matched, request)
    }

    fn http_target(
        &self,
        entries: &[&DeclaredRoute],
        matched: &RouteMatch,
        request: &Request<Body>,
    ) -> FrontendTarget {
        let shared = self.page_routes.contains(&matched.route);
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
            FrontendTarget::Backend => self.forwarder.forward(request).await,
            FrontendTarget::SharedBackend => self.forwarder.forward_shared_path(request).await,
            own => self.serve_own_with_middleware(own, path, request).await,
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
            return ServerResponse::live_script();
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
        let response = StaticFiles::serve(&self.files, &self.page_routes, request).await;
        Self::static_answer(response)
    }

    fn static_answer(response: Option<Response<Body>>) -> Response<Body> {
        response.unwrap_or_else(|| {
            ServerResponse::text(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Cannot serve generated output.",
            )
        })
    }
}
