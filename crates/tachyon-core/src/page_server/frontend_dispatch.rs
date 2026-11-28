use super::backend_forwarder::BackendForwarder;
use super::declared_route::DeclaredRoute;
use super::{AssetCachePolicy, HotUpdateHub, StaticFiles};
use crate::http_methods::HttpMethods;
use crate::server::{RouteVerbs, ServerResponse, TopicHub};
use axum::body::Body;
use axum::extract::State;
use axum::http::header::{CONTENT_LENGTH, VARY};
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
    pub(crate) watch: bool,
}

impl FrontendDispatch {
    pub(crate) async fn handle(
        State(dispatch): State<Self>,
        request: Request<Body>,
    ) -> Response<Body> {
        let path = request.uri().path().to_owned();
        dispatch.serve_path(&path, request).await
    }

    async fn serve_path(&self, path: &str, request: Request<Body>) -> Response<Body> {
        if path.starts_with(TopicHub::ENDPOINT) {
            return self.forwarder.forward(request).await;
        }
        let answer = self.framework_answer(path);
        self.serve_unless_answered(answer, path, request).await
    }

    fn framework_answer(&self, path: &str) -> Option<Response<Body>> {
        if path == HotUpdateHub::LIVE_SCRIPT_ENDPOINT && self.watch {
            Some(ServerResponse::live_script())
        } else if HotUpdateHub::is_endpoint(path) {
            Some(ServerResponse::text(StatusCode::NOT_FOUND, "Not found."))
        } else {
            None
        }
    }

    async fn serve_unless_answered(
        &self,
        answer: Option<Response<Body>>,
        path: &str,
        request: Request<Body>,
    ) -> Response<Body> {
        match answer {
            Some(response) => response,
            None => self.serve_route_or_file(path, request).await,
        }
    }

    async fn serve_route_or_file(&self, path: &str, request: Request<Body>) -> Response<Body> {
        let found = self.find_route(path);
        self.serve_found(found, request).await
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

    async fn serve_found(
        &self,
        found: Option<(Vec<&DeclaredRoute>, RouteMatch)>,
        request: Request<Body>,
    ) -> Response<Body> {
        match found {
            None => self.clone().serve_public_static(request).await,
            Some((entries, matched)) => self.serve_mapped(&entries, &matched, request).await,
        }
    }

    async fn serve_mapped(
        &self,
        entries: &[&DeclaredRoute],
        matched: &RouteMatch,
        request: Request<Body>,
    ) -> Response<Body> {
        let socket = entries.iter().any(|entry| entry.mapping.socket.is_some());
        if socket {
            return self.forwarder.forward(request).await;
        }
        self.serve_http_route(entries, matched, request).await
    }

    async fn serve_http_route(
        &self,
        entries: &[&DeclaredRoute],
        matched: &RouteMatch,
        request: Request<Body>,
    ) -> Response<Body> {
        let shared = self.page_routes.contains(&matched.route);
        let page = [shared, Self::asks_for_page(entries, &request)] == [true, true];
        let response = self.page_or_forward(page, request).await;
        let response = Self::with_shared_path_vary(shared, response);
        Self::with_length_last([shared, page] == [true, false], response)
    }

    fn with_length_last(forwarded_shared: bool, mut response: Response<Body>) -> Response<Body> {
        if !forwarded_shared {
            return response;
        }
        let headers = response.headers_mut();
        let length = headers.remove(CONTENT_LENGTH);
        headers.extend(length.map(|value| (CONTENT_LENGTH, value)));
        response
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

    async fn page_or_forward(&self, page: bool, request: Request<Body>) -> Response<Body> {
        if page {
            return self.clone().serve_static(request).await;
        }
        self.forwarder.forward(request).await
    }

    fn with_shared_path_vary(shared: bool, mut response: Response<Body>) -> Response<Body> {
        let vary = HeaderValue::from_static(PageNavigation::SHARED_PATH_VARY);
        response
            .headers_mut()
            .extend(shared.then_some((VARY, vary)));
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
