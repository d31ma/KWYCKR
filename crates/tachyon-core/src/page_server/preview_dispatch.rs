use super::{AssetCachePolicy, ServerResponse, StaticFiles};
use axum::body::Body;
use axum::extract::State;
use axum::http::{Request, Response, StatusCode};
use std::sync::Arc;
use tower_http::services::ServeDir;

#[derive(Clone, Debug)]
pub(crate) struct PreviewDispatch {
    pub(crate) files: ServeDir,
    pub(crate) page_routes: Arc<Vec<String>>,
    pub(crate) asset_cache: AssetCachePolicy,
}

impl PreviewDispatch {
    pub(crate) async fn serve(State(state): State<Self>, request: Request<Body>) -> Response<Body> {
        let public = state.asset_cache.is_public_asset(&request);
        let response = StaticFiles::serve(&state.files, &state.page_routes, request)
            .await
            .unwrap_or_else(|| {
                ServerResponse::text(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Cannot serve the preview bundle.",
                )
            });
        AssetCachePolicy::mark(public, response)
    }
}
